//! Memory shared with the X server (MIT-SHM, #292): the window's pixels are
//! drawn here and the server reads them from here, without a copy through
//! the socket. Text³ makes it: where the descriptor does not get through
//! (X11 over ssh), the server answers with an error.

use std::os::fd::OwnedFd;

/// Pixels in memory that another program reads.
#[derive(Debug)]
pub struct SharedPixels {
    map: memmap2::MmapMut,
    len: usize,
}

/// Memory without a file that can never become smaller.
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn memory(bytes: u64) -> std::io::Result<std::fs::File> {
    use std::os::fd::{AsRawFd as _, FromRawFd as _};
    // SAFETY: the name ends in a zero; the result is checked below.
    #[allow(unsafe_code)]
    let fd = unsafe {
        libc::memfd_create(
            c"text3-window".as_ptr(),
            libc::MFD_CLOEXEC | libc::MFD_ALLOW_SEALING,
        )
    };
    if fd < 0 {
        return Err(std::io::Error::last_os_error());
    }
    // SAFETY: a descriptor just made, owned by nothing else.
    #[allow(unsafe_code)]
    let file = unsafe { std::fs::File::from_raw_fd(fd) };
    file.set_len(bytes)?;
    // SAFETY: a command with a number on a descriptor held open.
    #[allow(unsafe_code)]
    let sealed = unsafe {
        libc::fcntl(
            file.as_raw_fd(),
            libc::F_ADD_SEALS,
            libc::F_SEAL_SHRINK | libc::F_SEAL_SEAL,
        )
    };
    if sealed < 0 {
        return Err(std::io::Error::last_os_error());
    }
    Ok(file)
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
fn memory(_: u64) -> std::io::Result<std::fs::File> {
    Err(std::io::ErrorKind::Unsupported.into())
}

impl SharedPixels {
    /// Room for `len` pixels, and the descriptor to give to the reader.
    ///
    /// # Errors
    /// `len` is 0 or too large, or the system cannot make such memory.
    pub fn new(len: usize) -> std::io::Result<(Self, OwnedFd)> {
        let bytes = len
            .checked_mul(4)
            .filter(|b| *b > 0)
            .ok_or(std::io::ErrorKind::InvalidInput)?;
        let file = memory(bytes as u64)?;
        // SAFETY: the memory holds `bytes` and is sealed against shrinking.
        // The reader gets it to read only, and the caller draws only when
        // the reader has answered that it is done.
        #[allow(unsafe_code)]
        let map = unsafe { memmap2::MmapOptions::new().len(bytes).map_mut(&file)? };
        Ok((Self { map, len }, file.into()))
    }

    /// The pixels.
    pub fn pixels(&mut self) -> &mut [u32] {
        // SAFETY: a mapping starts at a page, aligned for u32, and holds
        // `len` of them (`new`); every bit pattern is a u32; the borrow of
        // `self` keeps the mapping alive and unshared within this program.
        #[allow(unsafe_code)]
        unsafe {
            std::slice::from_raw_parts_mut(self.map.as_mut_ptr().cast::<u32>(), self.len)
        }
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "freebsd")))]
mod tests {
    use super::SharedPixels;

    #[test]
    fn pixels_reach_the_other_side_which_cannot_shrink_them() {
        assert!(SharedPixels::new(0).is_err());
        assert!(SharedPixels::new(usize::MAX).is_err());
        let (mut shared, fd) = SharedPixels::new(4).unwrap();
        shared.pixels()[3] = 0x0403_0201;
        let other = std::fs::File::from(fd);
        let mut got = [0u8; 16];
        std::os::unix::fs::FileExt::read_exact_at(&other, &mut got, 0).unwrap();
        assert_eq!(got[12..], 0x0403_0201_u32.to_ne_bytes());
        assert!(other.set_len(4).is_err());
    }
}
