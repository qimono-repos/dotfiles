//! Check that Git on this machine speaks post-quantum only (FUNDAMENTO P3).
//!
//! Git does no key agreement itself. The `ssh` it runs does, so the check is
//! about both programs, the settings that join them, and one real connection:
//!
//! ```text
//! git ---> core.sshCommand ---> ssh ---[ ML-KEM + X25519 ]---> github.com
//!  |                             |
//!  has the security fixes        OpenSSH 10 or newer
//! ```
//!
//! This crate only looks. `scripts/git-pq/git-quantum-ready.sh` and its
//! PowerShell twin install and configure.

use std::fmt;

/// The only key agreement Git may use: ML-KEM-768 together with X25519.
pub const KEX: &str = "mlkem768x25519-sha256";

/// The first OpenSSH we accept.
pub const MIN_SSH: Version = Version(10, 0, 0);

/// For each Git series, the release with the 2026-11-10 security fixes.
///
/// A test keeps this list equal to the ones in the Bash and PowerShell scripts.
pub const PATCHED_GIT: [Version; 7] = [
    Version(2, 50, 2),
    Version(2, 51, 3),
    Version(2, 52, 1),
    Version(2, 53, 1),
    Version(2, 54, 1),
    Version(2, 55, 1),
    Version(2, 56, 1),
];

/// A version number: major, minor, patch.
///
/// # Examples
///
/// Versions compare as numbers, so 2.9 is older than 2.10:
///
/// ```
/// use git_pq_check::Version;
///
/// assert!(Version(2, 9, 0) < Version(2, 10, 0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(pub u32, pub u32, pub u32);

impl Version {
    /// Finds the first version number in `text`. A missing patch is 0.
    ///
    /// # Examples
    ///
    /// ```
    /// use git_pq_check::Version;
    ///
    /// let windows = "git version 2.56.1.windows.2";
    /// assert_eq!(Version::find(windows), Some(Version(2, 56, 1)));
    /// assert_eq!(Version::find("OpenSSH_10.2p1, OpenSSL 3.5.4"), Some(Version(10, 2, 0)));
    /// assert_eq!(Version::find("command not found"), None);
    /// ```
    pub fn find(text: &str) -> Option<Version> {
        text.split(|c: char| !c.is_ascii_digit() && c != '.')
            .find_map(|word| {
                let mut numbers = word.split('.').map(str::parse);
                let major = numbers.next()?.ok()?;
                let minor = numbers.next()?.ok()?;
                let patch = numbers.next().and_then(Result::ok).unwrap_or(0);
                Some(Version(major, minor, patch))
            })
    }

    /// Whether this Git has the 2026-11-10 security fixes.
    ///
    /// # Examples
    ///
    /// ```
    /// use git_pq_check::Version;
    ///
    /// assert!(Version(2, 55, 1).is_patched_git());
    /// assert!(!Version(2, 56, 0).is_patched_git()); // newer number, no fix
    /// assert!(Version(2, 57, 0).is_patched_git());
    /// ```
    pub fn is_patched_git(self) -> bool {
        PATCHED_GIT
            .iter()
            .find(|fixed| (fixed.0, fixed.1) == (self.0, self.1))
            .map_or(self >= Version(2, 57, 0), |fixed| self >= *fixed)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

/// The global Git settings that must hold, as key and value.
///
/// `ssh` is the path of the client Git must run. HTTPS is switched off because
/// Git cannot refuse a server that has no post-quantum key agreement.
///
/// # Examples
///
/// ```
/// let settings = git_pq_check::wanted_settings("/usr/bin/ssh");
/// assert_eq!(
///     settings[0].1,
///     "'/usr/bin/ssh' -o KexAlgorithms=mlkem768x25519-sha256"
/// );
/// ```
pub fn wanted_settings(ssh: &str) -> [(&'static str, String); 6] {
    [
        (
            "core.sshCommand",
            format!("'{}' -o KexAlgorithms={KEX}", ssh.replace('\\', "/")),
        ),
        ("protocol.https.allow", "never".into()),
        ("protocol.http.allow", "never".into()),
        ("protocol.git.allow", "never".into()),
        ("protocol.ssh.allow", "always".into()),
        (
            "url.git@github.com:.insteadOf",
            "https://github.com/".into(),
        ),
    ]
}

/// What a real connection showed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handshake {
    /// The server agreed on [`KEX`].
    PostQuantum,
    /// The server does not offer [`KEX`].
    Refused,
    /// No answer that proves one or the other.
    Unknown,
}

/// Reads the output of `ssh -v`.
///
/// # Examples
///
/// ```
/// use git_pq_check::{read_handshake, Handshake};
///
/// let log = "debug1: kex: algorithm: mlkem768x25519-sha256\r\n";
/// assert_eq!(read_handshake(log), Handshake::PostQuantum);
///
/// let log = "Unable to negotiate: no matching key exchange method found.";
/// assert_eq!(read_handshake(log), Handshake::Refused);
/// ```
pub fn read_handshake(log: &str) -> Handshake {
    let agreed = log
        .lines()
        .filter_map(|line| line.split_once("kex: algorithm: "))
        .any(|(_, name)| name.trim() == KEX);
    if agreed {
        Handshake::PostQuantum
    } else if log.contains("no matching key exchange method") {
        Handshake::Refused
    } else {
        Handshake::Unknown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All `2.x.y` numbers on the script line that holds the list.
    fn list_in(script: &str, name: &str) -> Vec<Version> {
        script
            .lines()
            .find(|line| line.starts_with(name))
            .expect("the script defines the list")
            .split(|c: char| !c.is_ascii_digit() && c != '.')
            .filter_map(Version::find)
            .collect()
    }

    #[test]
    fn the_scripts_have_the_same_patched_versions() {
        let bash = include_str!("../../../scripts/git-pq/git-quantum-ready.sh");
        let powershell = include_str!("../../../scripts/git-pq/git-quantum-ready.ps1");
        assert_eq!(list_in(bash, "PATCHED_SERIES="), PATCHED_GIT);
        assert_eq!(list_in(powershell, "$PatchedSeries ="), PATCHED_GIT);
    }

    #[test]
    fn old_git_is_not_patched() {
        for old in [
            Version(1, 9, 0),
            Version(2, 43, 0),
            Version(2, 50, 1),
            Version(2, 56, 0),
        ] {
            assert!(!old.is_patched_git(), "{old}");
        }
        assert!(Version(3, 0, 0).is_patched_git());
    }

    #[test]
    fn a_classical_agreement_is_not_a_pass() {
        let log = "debug1: kex: algorithm: curve25519-sha256";
        assert_eq!(read_handshake(log), Handshake::Unknown);
        let lookalike = "debug1: kex: algorithm: mlkem768x25519-sha256-old";
        assert_eq!(read_handshake(lookalike), Handshake::Unknown);
    }

    #[test]
    fn windows_paths_use_forward_slashes() {
        let settings = wanted_settings(r"C:\Program Files\OpenSSH\ssh.exe");
        assert!(settings[0]
            .1
            .starts_with("'C:/Program Files/OpenSSH/ssh.exe' "));
    }
}
