//! Find the real size of an SD card.
//!
//! A counterfeit card says it is bigger than it is. Beyond its real flash it
//! does one of two things with your data:
//!
//! ```text
//! card says 8 blocks, real flash is 4
//!
//! drops:   write block 5 ---> nowhere
//! wraps:   write block 5 ---> block 1, over what was there
//! ```
//!
//! A card that wraps fools a simple check. Write block 5, read block 5, and the
//! right data comes back, from block 1. So [`measure`] looks for wrapping first,
//! and only then searches for the last block that keeps its data.
//!
//! Each block that is tested is saved first and written back afterwards.
//!
//! # Limits
//!
//! - Wrapping is found when the card wraps at a power of two, which is what an
//!   address with missing high bits does.
//! - One worn out block in the middle can make a card look smaller than it is.
//! - A card with its own large write cache could still look bigger than it is.
//!
//! `f3probe` stays the reference. A 64 GB card takes fewer than 80 writes of 1 MiB.

use std::fmt;
use std::io;

mod device;
mod sim;

pub use device::DeviceCard;
pub use sim::{Beyond, SimCard};

/// Bytes in one block: 1 MiB.
pub const BLOCK: usize = 1024 * 1024;

/// Something made of blocks of [`BLOCK`] bytes: a card, or a pretend one.
pub trait Storage {
    /// How many blocks it says it has.
    fn blocks(&self) -> u64;

    /// Reads block `index` into `buf`.
    ///
    /// # Errors
    ///
    /// Any error of the device.
    fn read(&mut self, index: u64, buf: &mut [u8]) -> io::Result<()>;

    /// Writes `buf` into block `index`.
    ///
    /// # Errors
    ///
    /// Any error of the device.
    fn write(&mut self, index: u64, buf: &[u8]) -> io::Result<()>;

    /// Sends pending writes to the card and forgets cached reads, so that the
    /// next read asks the card itself.
    ///
    /// # Errors
    ///
    /// Any error of the device.
    fn flush(&mut self) -> io::Result<()>;
}

/// What kind of card it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// It keeps data up to the last block.
    Genuine,
    /// Beyond its real size, data is lost.
    Drops,
    /// Beyond its real size, data lands on top of earlier blocks.
    Wraps,
}

impl Verdict {
    /// The verdict in one word, for reports and scripts.
    pub fn as_str(self) -> &'static str {
        match self {
            Verdict::Genuine => "genuine",
            Verdict::Drops => "drops",
            Verdict::Wraps => "wraps",
        }
    }
}

/// The result of [`measure`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Report {
    /// Blocks the card says it has.
    pub claimed: u64,
    /// Blocks that really keep data.
    pub real: u64,
    /// What happens beyond the real size.
    pub verdict: Verdict,
}

impl Report {
    /// The report as an EDN map, which Clojure and Babashka read directly.
    ///
    /// # Examples
    ///
    /// ```
    /// use card_check::{Report, Verdict};
    ///
    /// let report = Report { claimed: 8, real: 4, verdict: Verdict::Wraps };
    /// assert_eq!(report.to_edn(), "{:claimed-mib 8 :real-mib 4 :verdict :wraps}");
    /// ```
    pub fn to_edn(&self) -> String {
        format!(
            "{{:claimed-mib {} :real-mib {} :verdict :{}}}",
            self.claimed,
            self.real,
            self.verdict.as_str()
        )
    }
}

/// Why a card could not be measured.
#[derive(Debug)]
pub enum CheckError {
    /// It has fewer than four blocks.
    TooSmall,
    /// It does not keep data even in its first blocks.
    Dead,
    /// The test worked, and the saved data could not be written back.
    NotRestored {
        /// The block that lost its data.
        block: u64,
        /// What the device answered.
        source: io::Error,
    },
}

impl fmt::Display for CheckError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CheckError::TooSmall => write!(f, "smaller than 4 MiB, too small to measure"),
            CheckError::Dead => write!(f, "does not keep data even at the start"),
            CheckError::NotRestored { block, source } => {
                write!(f, "could not write back the data of MiB {block}: {source}")
            }
        }
    }
}

impl std::error::Error for CheckError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            CheckError::NotRestored { source, .. } => Some(source),
            _ => None,
        }
    }
}

/// Measures the real size of `card` and puts its data back.
///
/// `seed` makes the test data. Use a new one each time, so that the data of an
/// earlier run can never pass for a fresh write.
///
/// # Errors
///
/// - [`CheckError::TooSmall`] and [`CheckError::Dead`] say nothing can be measured.
/// - [`CheckError::NotRestored`] means one block of the card's data is gone.
///
/// # Examples
///
/// A card sold as 64 GB with 32 GB inside, simulated:
///
/// ```
/// use card_check::{measure, Beyond, SimCard, Verdict};
///
/// # fn main() -> Result<(), card_check::CheckError> {
/// let mut card = SimCard::new(65_536, 32_768, Beyond::Wraps);
/// let report = measure(&mut card, 7)?;
/// assert_eq!(report.real, 32_768);
/// assert_eq!(report.verdict, Verdict::Wraps);
/// # Ok(())
/// # }
/// ```
pub fn measure<S: Storage>(card: &mut S, seed: u64) -> Result<Report, CheckError> {
    let claimed = card.blocks();
    if claimed < 4 {
        return Err(CheckError::TooSmall);
    }
    if !keeps(card, 1, seed)? {
        return Err(CheckError::Dead);
    }
    let wrap = find_wrap(card, claimed, seed)?;
    let limit = wrap.unwrap_or(claimed);

    let real = if keeps(card, limit - 1, seed)? {
        limit
    } else {
        // Block `good` keeps data and block `bad` does not: halve the gap.
        let (mut good, mut bad) = (1, limit - 1);
        while bad - good > 1 {
            let middle = good + (bad - good) / 2;
            if keeps(card, middle, seed)? {
                good = middle;
            } else {
                bad = middle;
            }
        }
        good + 1
    };
    let verdict = if real == claimed {
        Verdict::Genuine
    } else if wrap.is_some() {
        Verdict::Wraps
    } else {
        Verdict::Drops
    };
    Ok(Report {
        claimed,
        real,
        verdict,
    })
}

/// Whether block `index` gives back what is written to it.
fn keeps<S: Storage>(card: &mut S, index: u64, seed: u64) -> Result<bool, CheckError> {
    let mut saved = vec![0; BLOCK];
    if card.read(index, &mut saved).is_err() {
        return Ok(false);
    }
    let kept = write_then_read(card, index, &pattern(seed, index)).unwrap_or(false);
    let restored = card.write(index, &saved).and_then(|()| card.flush());
    match restored {
        // A block that keeps nothing had nothing to lose.
        Err(source) if kept => Err(CheckError::NotRestored {
            block: index,
            source,
        }),
        _ => Ok(kept),
    }
}

fn write_then_read<S: Storage>(card: &mut S, index: u64, data: &[u8]) -> io::Result<bool> {
    let mut back = vec![0; BLOCK];
    card.write(index, data)?;
    card.flush()?;
    card.read(index, &mut back)?;
    Ok(back == data)
}

/// The power of two at which the card starts again from block 0, if it does.
///
/// ```text
/// block 1 holds a mark
/// write block 1 + 2, 1 + 4, 1 + 8 ...
/// the first one that changes the mark is the wrap
/// ```
fn find_wrap<S: Storage>(card: &mut S, claimed: u64, seed: u64) -> Result<Option<u64>, CheckError> {
    let fail = |source| CheckError::NotRestored { block: 1, source };
    let mut saved = vec![0; BLOCK];
    card.read(1, &mut saved).map_err(|_| CheckError::Dead)?;
    let mark = pattern(seed, 1);
    let mut found = None;
    if write_then_read(card, 1, &mark).unwrap_or(false) {
        let mut step = 2;
        while step + 1 < claimed && found.is_none() {
            if overwrites_block_1(card, step + 1, &mark, seed)? {
                found = Some(step);
            }
            step *= 2;
        }
    }
    // Last, because on a card that wraps the other writes landed here.
    card.write(1, &saved).map_err(fail)?;
    card.flush().map_err(fail)?;
    Ok(found)
}

/// Whether writing block `index` changes the mark in block 1.
fn overwrites_block_1<S: Storage>(
    card: &mut S,
    index: u64,
    mark: &[u8],
    seed: u64,
) -> Result<bool, CheckError> {
    let mut saved = vec![0; BLOCK];
    if card.read(index, &mut saved).is_err() {
        return Ok(false);
    }
    let wrote = card
        .write(index, &pattern(seed, index))
        .and_then(|()| card.flush());
    let mut first = vec![0; BLOCK];
    let changed = card.read(1, &mut first).is_ok() && first != mark;
    let restored = card.write(index, &saved).and_then(|()| card.flush());
    match (wrote, restored) {
        (Ok(()), Err(source)) => Err(CheckError::NotRestored {
            block: index,
            source,
        }),
        _ => Ok(changed),
    }
}

/// Test data that is different for each seed and block (the SplitMix64 generator).
fn pattern(seed: u64, index: u64) -> Vec<u8> {
    let mut state = seed ^ index.wrapping_mul(0x9E37_79B9_7F4A_7C15);
    let mut data = Vec::with_capacity(BLOCK);
    while data.len() < BLOCK {
        state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        data.extend_from_slice(&(z ^ (z >> 31)).to_le_bytes());
    }
    data
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What `scripts/sd-real-capacity.sh` asks of a block.
    fn simple_check(card: &mut SimCard, index: u64) -> bool {
        write_then_read(card, index, &pattern(3, index)).unwrap()
    }

    #[test]
    fn a_genuine_card_keeps_its_last_block() {
        for size in [4, 5, 1000, 60_000] {
            let report = measure(&mut SimCard::new(size, size, Beyond::Drops), 1).unwrap();
            assert_eq!((report.real, report.verdict), (size, Verdict::Genuine));
        }
    }

    #[test]
    fn a_card_that_drops_is_measured_to_the_block() {
        for real in [2, 3, 1024, 29_800, 30_517, 59_999] {
            let report = measure(&mut SimCard::new(60_000, real, Beyond::Drops), 1).unwrap();
            assert_eq!((report.real, report.verdict), (real, Verdict::Drops));
        }
    }

    #[test]
    fn a_card_that_wraps_fools_the_simple_check_and_not_this_one() {
        let mut card = SimCard::new(60_000, 16_384, Beyond::Wraps);
        assert!(simple_check(&mut card, 59_999), "it looks like it keeps it");
        let report = measure(&mut card, 1).unwrap();
        assert_eq!((report.real, report.verdict), (16_384, Verdict::Wraps));
    }

    #[test]
    fn the_data_on_the_card_is_the_same_afterwards() {
        for (real, beyond) in [
            (60_000, Beyond::Drops),
            (16_384, Beyond::Drops),
            (16_384, Beyond::Wraps),
        ] {
            let mut card = SimCard::new(60_000, real, beyond);
            let mine: Vec<u64> = (0..12).chain([4097, 8193, 16_383]).collect();
            for &i in &mine {
                card.write(i, &pattern(99, i)).unwrap();
            }
            measure(&mut card, 1).unwrap();
            for &i in &mine {
                let mut now = vec![0; BLOCK];
                card.read(i, &mut now).unwrap();
                assert!(now == pattern(99, i), "block {i} changed ({beyond:?})");
            }
        }
    }

    #[test]
    fn a_dead_card_and_a_tiny_one_are_errors() {
        let dead = measure(&mut SimCard::new(60_000, 0, Beyond::Drops), 1);
        assert!(matches!(dead, Err(CheckError::Dead)));
        let tiny = measure(&mut SimCard::new(3, 3, Beyond::Drops), 1);
        assert!(matches!(tiny, Err(CheckError::TooSmall)));
    }

    #[test]
    fn it_needs_few_writes() {
        let mut card = SimCard::new(60_000, 29_800, Beyond::Drops);
        measure(&mut card, 1).unwrap();
        assert!(card.writes() < 80, "{} writes", card.writes());
    }
}
