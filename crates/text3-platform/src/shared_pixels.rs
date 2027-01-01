//! Memory shared with the X server (MIT-SHM, #292): the window's pixels are
//! drawn here and the server reads them from here, without a copy through
//! the socket.

use std::os::fd::OwnedFd;

/// Pixels in a segment the X server made.
#[derive(Debug)]
pub struct SharedPixels {
    map: memmap2::MmapMut,
    len: usize,
}

impl SharedPixels {
    /// Map the first `len` pixels of `segment`.
    ///
    /// # Errors
    /// The segment is smaller than that, or cannot be mapped.
    pub fn map(segment: OwnedFd, len: usize) -> std::io::Result<Self> {
        let file = std::fs::File::from(segment);
        let bytes = len
            .checked_mul(4)
            .filter(|b| *b > 0 && file.metadata().is_ok_and(|m| m.len() >= *b as u64))
            .ok_or(std::io::ErrorKind::InvalidInput)?;
        // SAFETY: the segment holds `bytes` (checked), and the X server that
        // made it for this program does not shrink it. The server only reads
        // it, and the caller draws only when the server has answered that it
        // is done reading.
        #[allow(unsafe_code)]
        let map = unsafe { memmap2::MmapOptions::new().len(bytes).map_mut(&file)? };
        Ok(Self { map, len })
    }

    /// The pixels.
    pub fn pixels(&mut self) -> &mut [u32] {
        // SAFETY: a mapping starts at a page, aligned for u32, and holds
        // `len` of them (`map`); every bit pattern is a u32; the borrow of
        // `self` keeps the mapping alive and unshared within this program.
        #[allow(unsafe_code)]
        unsafe {
            std::slice::from_raw_parts_mut(self.map.as_mut_ptr().cast::<u32>(), self.len)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::SharedPixels;

    #[test]
    fn pixels_reach_the_other_side_and_a_small_segment_is_refused() {
        let file = tempfile::tempfile().unwrap();
        file.set_len(16).unwrap();
        let other: std::fs::File = file.try_clone().unwrap();
        assert!(SharedPixels::map(file.try_clone().unwrap().into(), 5).is_err());
        assert!(SharedPixels::map(file.try_clone().unwrap().into(), 0).is_err());
        let mut shared = SharedPixels::map(file.into(), 4).unwrap();
        shared.pixels()[3] = 0x0403_0201;
        let mut got = [0u8; 16];
        std::os::unix::fs::FileExt::read_exact_at(&other, &mut got, 0).unwrap();
        assert_eq!(got[12..], 0x0403_0201_u32.to_ne_bytes());
    }
}
