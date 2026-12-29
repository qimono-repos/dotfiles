use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::path::Path;

use crate::{Storage, BLOCK};

/// A real card on Linux, for example `/dev/sda`, or a disk image file.
#[derive(Debug)]
pub struct DeviceCard {
    file: File,
    blocks: u64,
    is_device: bool,
}

impl DeviceCard {
    /// Opens `path` for the test.
    ///
    /// A device is opened for exclusive use, so Linux refuses one that is
    /// mounted or used as swap.
    ///
    /// # Errors
    ///
    /// - `ResourceBusy` if the device is in use.
    /// - `PermissionDenied` without the rights to it: run it with `sudo`.
    /// - `Unsupported` for a device on another system than Linux.
    pub fn open(path: &Path) -> io::Result<Self> {
        let kind = fs::metadata(path)?.file_type();
        let is_device = !kind.is_file();
        let mut options = OpenOptions::new();
        options.read(true).write(true);
        if is_device {
            exclusive(&mut options, &kind)?;
        }
        let mut file = options.open(path)?;
        let bytes = file.seek(SeekFrom::End(0))?;
        Ok(DeviceCard {
            file,
            blocks: bytes / BLOCK as u64,
            is_device,
        })
    }

    fn go_to(&mut self, index: u64) -> io::Result<()> {
        self.file
            .seek(SeekFrom::Start(index * BLOCK as u64))
            .map(|_| ())
    }
}

#[cfg(target_os = "linux")]
fn exclusive(options: &mut OpenOptions, kind: &fs::FileType) -> io::Result<()> {
    use std::os::unix::fs::{FileTypeExt, OpenOptionsExt};
    /// `O_EXCL`: on a block device, fail with `EBUSY` if it is in use (open(2)).
    const O_EXCL: i32 = 0o200;
    if !kind.is_block_device() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "not a disk or a disk image",
        ));
    }
    options.custom_flags(O_EXCL);
    Ok(())
}

#[cfg(not(target_os = "linux"))]
fn exclusive(_: &mut OpenOptions, _: &fs::FileType) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "real cards are read on Linux only; here, use a disk image or --demo",
    ))
}

impl Storage for DeviceCard {
    fn blocks(&self) -> u64 {
        self.blocks
    }

    fn read(&mut self, index: u64, buf: &mut [u8]) -> io::Result<()> {
        self.go_to(index)?;
        self.file.read_exact(buf)
    }

    fn write(&mut self, index: u64, buf: &[u8]) -> io::Result<()> {
        self.go_to(index)?;
        self.file.write_all(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.file.sync_all()?;
        if self.is_device {
            // Without this, the next read comes from memory and every card passes.
            fs::write("/proc/sys/vm/drop_caches", "3")?;
        }
        Ok(())
    }
}
