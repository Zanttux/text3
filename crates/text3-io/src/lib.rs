//! Byte-exact file loading and atomic saving.
//!
//! Rules enforced here:
//! - Decoding is strict. Invalid input is reported, never replaced, so a
//!   later save cannot silently corrupt bytes.
//! - Text keeps its original line endings; this crate never rewrites them.
//! - Saving writes a temporary file in the target directory, flushes it and
//!   atomically renames it over the target.
//! - Saving refuses to overwrite a file that changed on disk since it was
//!   loaded, unless the caller explicitly opts in.

#[cfg(any(target_os = "linux", target_os = "android", target_os = "macos"))]
mod attrs;
/// Elsewhere a replaced file keeps only its mode and owner.
#[cfg(not(any(target_os = "linux", target_os = "android", target_os = "macos")))]
mod attrs {
    pub(crate) struct Kept;

    impl Kept {
        pub(crate) fn of(
            _: &std::fs::File,
            _: Option<crate::TextEncoding>,
        ) -> std::io::Result<Self> {
            Ok(Self)
        }

        pub(crate) fn has_list(&self) -> bool {
            false
        }

        pub(crate) fn give(
            &self,
            _: &std::fs::File,
            old: std::fs::Permissions,
        ) -> std::io::Result<std::fs::Permissions> {
            Ok(old)
        }
    }
}
mod cut;
mod encoding;
mod file;
mod fnv;
pub mod git;
pub mod gitindex;
pub mod history;
pub mod logfile;
pub mod recovery;

pub use cut::{CutSave, CutState, cut_saves};
pub use encoding::{
    DecodeError, EncodeError, EncodedLen, LEGACY, TextEncoding, decode, decode_again, decode_as,
    encode, guess, guess_head, is_confident,
};
pub use file::{
    Fingerprint, LoadError, LoadInfo, Loaded, SaveError, SaveMode, Written, export, load, load_as,
    load_into, load_with_bytes, new_partial, open_loadable, read_file, read_settled,
    replace_with_flushed, resolve_target, save, save_replacing, write_atomic, write_new,
};
