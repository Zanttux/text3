//! The computer's time zone offset, for Convert Timestamp (Local) (#926).

/// Seconds the local time zone is east of UTC at the Unix time `secs`
/// (daylight saving included), or 0 when the system cannot tell.
pub fn local_utc_offset(secs: i64) -> i32 {
    imp::offset(secs).unwrap_or(0)
}

#[cfg(unix)]
mod imp {
    #[allow(unsafe_code)]
    pub fn offset(secs: i64) -> Option<i32> {
        let t = libc::time_t::try_from(secs).ok()?;
        // SAFETY: `tm` is a plain C struct that localtime_r fully fills in
        // on success, and both pointers are valid for the call. The call
        // is thread safe (it keeps no static result).
        let tm = unsafe {
            let mut tm: libc::tm = std::mem::zeroed();
            if libc::localtime_r(&t, &mut tm).is_null() {
                return None;
            }
            tm
        };
        i32::try_from(tm.tm_gmtoff).ok()
    }
}

#[cfg(windows)]
mod imp {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Time::{
        FileTimeToSystemTime, SystemTimeToFileTime, SystemTimeToTzSpecificLocalTime,
    };

    fn to_ticks(f: &FILETIME) -> i64 {
        (i64::from(f.dwHighDateTime) << 32) | i64::from(f.dwLowDateTime)
    }

    #[allow(unsafe_code)]
    pub fn offset(secs: i64) -> Option<i32> {
        // FILETIME counts 100 ns from 1601-01-01; 11 644 473 600 s before 1970.
        let ticks = secs.checked_add(11_644_473_600)?.checked_mul(10_000_000)?;
        if ticks < 0 {
            return None;
        }
        let utc = FILETIME {
            dwLowDateTime: ticks as u32,
            dwHighDateTime: (ticks >> 32) as u32,
        };
        // SAFETY: plain structs of integers, zero is a valid value, and
        // every pointer is valid for its call; a null time zone means the
        // current one.
        unsafe {
            let (mut su, mut sl) = (std::mem::zeroed(), std::mem::zeroed());
            let mut back: FILETIME = std::mem::zeroed();
            if FileTimeToSystemTime(&utc, &mut su) == 0
                || SystemTimeToTzSpecificLocalTime(std::ptr::null(), &su, &mut sl) == 0
                || SystemTimeToFileTime(&sl, &mut back) == 0
            {
                return None;
            }
            i32::try_from((to_ticks(&back) - ticks) / 10_000_000).ok()
        }
    }
}

#[cfg(not(any(unix, windows)))]
mod imp {
    pub fn offset(_secs: i64) -> Option<i32> {
        None
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn offset_is_a_sane_zone() {
        for t in [0, 1_798_192_800, 1_782_000_000] {
            let o = super::local_utc_offset(t);
            assert!((-14 * 3600..=14 * 3600).contains(&o), "{o}");
            assert_eq!(o % 900, 0, "whole quarter hours");
        }
    }
}
