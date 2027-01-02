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
    pub(crate) struct Kept(Option<std::fs::Permissions>);

    impl Kept {
        pub(crate) fn none() -> Self {
            Self(None)
        }

        pub(crate) fn mode_only(mode: std::fs::Permissions) -> Self {
            Self(Some(mode))
        }

        pub(crate) fn has_list(&self) -> bool {
            false
        }

        pub(crate) fn give(
            &self,
            _: &std::fs::File,
            old: std::fs::Permissions,
        ) -> std::io::Result<std::fs::Permissions> {
            Ok(self.0.clone().unwrap_or(old))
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

pub use cut::{CutReport, CutSave, CutState, cut_saves};
pub use encoding::{
    DecodeError, EncodeError, EncodedLen, LEGACY, TextEncoding, decode, decode_again, decode_as,
    encode, guess, guess_head, is_confident,
};
#[cfg(target_os = "macos")]
pub use file::system_swap_would_widen;
pub use file::{
    Fingerprint, LoadError, LoadInfo, Loaded, SaveError, SaveMode, Written, export, load, load_as,
    load_into, load_with_bytes, new_partial, open_loadable, read_file, read_settled,
    remove_old_temporaries, replace_with_flushed, replacement_permissions, resolve_target, save,
    save_replacing, write_atomic, write_linked, write_new,
};
