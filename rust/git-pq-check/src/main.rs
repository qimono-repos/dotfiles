//! Command line of `git-pq-check`. It changes nothing on the machine.

use std::env;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use git_pq_check::{read_handshake, wanted_settings, Handshake, Version, KEX, MIN_SSH};

const USAGE: &str = "usage: git-pq-check [--edn] [--offline] [--host HOST]

Checks that Git on this machine speaks post-quantum only. Changes nothing.

  --edn        print one EDN map, for Clojure and Babashka
  --offline    skip the real connection
  --host HOST  connect to HOST instead of github.com

Exit code: 0 all pass, 1 something failed, 2 wrong usage.
To install and configure: scripts/git-pq/README.md";

/// One line of the report.
struct Check {
    /// Short name, also the EDN key.
    name: String,
    /// `Ok` with what was found, or `Err` with what is wrong.
    outcome: Result<String, String>,
}

fn main() -> ExitCode {
    let (mut edn, mut offline, mut host) = (false, false, "github.com".to_string());
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match (arg.as_str(), arg.as_str() == "--host") {
            ("--edn", _) => edn = true,
            ("--offline", _) => offline = true,
            ("-h" | "--help", _) => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            (_, true) => match args.next().filter(|h| !h.starts_with('-')) {
                Some(h) => host = h,
                None => return usage_error(),
            },
            _ => return usage_error(),
        }
    }

    let checks = run_checks(if offline { None } else { Some(&host) });
    let passed = checks.iter().all(|c| c.outcome.is_ok());
    if edn {
        println!("{}", to_edn(&checks, passed));
    } else {
        for check in &checks {
            match &check.outcome {
                Ok(found) => println!("PASS  {}: {found}", check.name),
                Err(wrong) => println!("FAIL  {}: {wrong}", check.name),
            }
        }
        println!(
            "{}",
            match (passed, offline) {
                (true, false) => "Git is post-quantum only.",
                (true, true) => "The settings are right. The connection was not tested.",
                _ => "Git is not quantum-ready. See scripts/git-pq/README.md",
            }
        );
    }
    if passed {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}

fn usage_error() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn run_checks(host: Option<&str>) -> Vec<Check> {
    let mut checks = Vec::new();
    let mut add = |name: &str, outcome| {
        checks.push(Check {
            name: name.into(),
            outcome,
        })
    };

    let git = output("git", &["--version"]).and_then(|text| Version::find(&text));
    add(
        "git",
        match git {
            Some(v) if v.is_patched_git() => Ok(v.to_string()),
            Some(v) => Err(format!("{v} lacks the 2026-11-10 security fixes")),
            None => Err("not found".into()),
        },
    );

    let ssh = find_ssh();
    add(
        "ssh",
        match &ssh {
            Some((path, v)) if *v >= MIN_SSH => Ok(format!("{v} at {}", path.display())),
            Some((path, v)) => Err(format!(
                "{v} at {}, and {MIN_SSH} is the minimum",
                path.display()
            )),
            None => Err("not found".into()),
        },
    );
    let overrides: Vec<_> = ["GIT_SSH_COMMAND", "GIT_SSH"]
        .into_iter()
        .filter(|name| env::var_os(name).is_some_and(|value| !value.is_empty()))
        .collect();
    add(
        "environment",
        if overrides.is_empty() {
            Ok("nothing overrides core.sshCommand".into())
        } else {
            Err(format!(
                "{} overrides core.sshCommand",
                overrides.join(" and ")
            ))
        },
    );

    let Some((path, _)) = ssh else {
        return checks;
    };
    for (key, wanted) in wanted_settings(&path.to_string_lossy()) {
        let current = output("git", &["config", "--global", "--get", key]).unwrap_or_default();
        add(
            key,
            if current.trim() == wanted {
                Ok(wanted)
            } else {
                Err(format!("is '{}', expected '{wanted}'", current.trim()))
            },
        );
    }
    if let Some(host) = host {
        let kex = format!("KexAlgorithms={KEX}");
        let login = format!("git@{host}");
        let log = output(
            &path,
            &[
                "-v",
                "-o",
                "BatchMode=yes",
                "-o",
                "ConnectTimeout=15",
                "-o",
                &kex,
                "-T",
                &login,
            ],
        )
        .unwrap_or_default();
        add(
            "connection",
            match read_handshake(&log) {
                Handshake::PostQuantum => Ok(format!("{host} agreed on {KEX}")),
                Handshake::Refused => Err(format!("{host} does not offer {KEX}")),
                Handshake::Unknown => Err(format!(
                    "no proof from {host}. ssh said: {}",
                    log.lines().last().unwrap_or("nothing")
                )),
            },
        );
    }
    checks
}

/// Standard output and error of a program together, or `None` if it did not start.
fn output(program: impl AsRef<std::ffi::OsStr>, args: &[&str]) -> Option<String> {
    let done = Command::new(program).args(args).output().ok()?;
    let mut text = String::from_utf8_lossy(&done.stdout).into_owned();
    text.push_str(&String::from_utf8_lossy(&done.stderr));
    Some(text)
}

/// The `ssh` Git should run: the first one that is new enough, else the first one.
fn find_ssh() -> Option<(PathBuf, Version)> {
    let found: Vec<_> = ssh_places()
        .into_iter()
        .filter(|path| path.is_file())
        .filter_map(|path| {
            let version = Version::find(&output(&path, &["-V"])?)?;
            Some((path, version))
        })
        .collect();
    found
        .iter()
        .find(|(_, version)| *version >= MIN_SSH)
        .or(found.first())
        .cloned()
}

/// Where to look: the same places, in the same order, as the scripts.
fn ssh_places() -> Vec<PathBuf> {
    if !cfg!(windows) {
        // The first one on the PATH, as the shell would choose.
        return on_path("ssh").into_iter().collect();
    }
    let mut places = Vec::new();
    if let Some(programs) = env::var_os("ProgramFiles") {
        for folder in ["OpenSSH", "OpenSSH-Win64"] {
            places.push(Path::new(&programs).join(folder).join("ssh.exe"));
        }
    }
    // <Git>\cmd\git.exe has its ssh in <Git>\usr\bin
    if let Some(root) = on_path("git.exe")
        .as_deref()
        .and_then(|git| git.ancestors().nth(2))
    {
        places.push(root.join("usr").join("bin").join("ssh.exe"));
    }
    places
}

fn on_path(program: &str) -> Option<PathBuf> {
    env::split_paths(&env::var_os("PATH")?)
        .map(|folder| folder.join(program))
        .find(|path| path.is_file())
}

fn to_edn(checks: &[Check], passed: bool) -> String {
    // Debug quoting escapes quotes and backslashes the way EDN strings need.
    let rows: Vec<_> = checks
        .iter()
        .map(|c| {
            let (ok, detail) = match &c.outcome {
                Ok(text) => (true, text),
                Err(text) => (false, text),
            };
            format!(
                "{{:check {:?} :pass {ok} :detail {:?}}}",
                c.name,
                detail.replace(|ch: char| ch.is_control(), " ")
            )
        })
        .collect();
    format!("{{:pass {passed} :checks [{}]}}", rows.join(" "))
}
