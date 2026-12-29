use std::collections::HashMap;
use std::io;

use crate::{Storage, BLOCK};

/// What a [`SimCard`] does with a write beyond its real size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beyond {
    /// The data disappears and reads give zeros.
    Drops,
    /// The data lands on block `index % real`.
    Wraps,
}

/// A pretend card in memory, for tests and demonstrations.
///
/// Only written blocks take memory, so a 64 GB card fits anywhere.
///
/// # Examples
///
/// ```
/// use card_check::{Beyond, SimCard, Storage, BLOCK};
///
/// # fn main() -> std::io::Result<()> {
/// let mut card = SimCard::new(8, 4, Beyond::Wraps);
/// card.write(5, &vec![1; BLOCK])?;
///
/// let mut buf = vec![0; BLOCK];
/// card.read(1, &mut buf)?;
/// assert_eq!(buf[0], 1); // block 5 landed on block 1
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct SimCard {
    claimed: u64,
    real: u64,
    beyond: Beyond,
    flash: HashMap<u64, Vec<u8>>,
    writes: usize,
}

impl SimCard {
    /// A card that claims `claimed` blocks and has `real` of them.
    pub fn new(claimed: u64, real: u64, beyond: Beyond) -> Self {
        SimCard {
            claimed,
            real,
            beyond,
            flash: HashMap::new(),
            writes: 0,
        }
    }

    /// How many blocks have been written so far.
    pub fn writes(&self) -> usize {
        self.writes
    }

    /// The real block behind `index`, if there is one.
    fn locate(&self, index: u64) -> Option<u64> {
        match self.beyond {
            _ if index < self.real => Some(index),
            Beyond::Wraps if self.real > 0 => Some(index % self.real),
            _ => None,
        }
    }
}

impl Storage for SimCard {
    fn blocks(&self) -> u64 {
        self.claimed
    }

    fn read(&mut self, index: u64, buf: &mut [u8]) -> io::Result<()> {
        match self.locate(index).and_then(|i| self.flash.get(&i)) {
            Some(data) => buf.copy_from_slice(data),
            None => buf.fill(0),
        }
        Ok(())
    }

    fn write(&mut self, index: u64, buf: &[u8]) -> io::Result<()> {
        debug_assert_eq!(buf.len(), BLOCK);
        self.writes += 1;
        if let Some(i) = self.locate(index) {
            self.flash.insert(i, buf.to_vec());
        }
        Ok(())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}
