//! Application state for Text³, independent of the GUI toolkit.

pub mod appearance;
pub mod benchprobe;
pub mod bookmarks;
pub mod cli;
pub mod completion;

/// A store build (`--features store`): the Mac App Store app (#79) and
/// the Microsoft Store MSIX (`scripts/make-msix.py`). Updates come from the
/// store and the store sets the system defaults. For what only the Mac
/// App Store's sandbox needs, use [`MAC_STORE`].
pub const STORE: bool = cfg!(feature = "store");

/// The Mac App Store build: [`STORE`] on macOS, which runs in the App
/// Sandbox (file access through bookmarks, Export as PDF not yet checked
/// there). The Microsoft Store MSIX is a full-trust app with no file
/// sandbox, so these limits never apply to it (#687).
pub const MAC_STORE: bool = STORE && cfg!(target_os = "macos");
pub mod counts;
pub mod cpuraster;
pub mod cutsave;
pub mod damage;
pub mod defaults;
pub mod diskcheck;
pub mod editor;
pub mod editorconfig;
#[cfg(feature = "extension-code")]
pub mod extcode;
pub mod extinstall;
pub mod fileops;
pub mod filesearch;
pub mod foldertree;
pub mod fonts;
pub mod fuzzy;
pub mod gitignore;
pub mod gitmarks;
pub mod goto;
pub mod images;
pub mod keymap;
pub mod languages;
pub mod linemarks;
pub mod macros;
pub mod migrate;
pub mod npp_shortcuts;
pub mod pairs;
pub mod panes;
pub mod print;
pub mod purchase;
pub mod recent;
pub mod recipe_save;
pub mod recipes;
pub mod recovery;
pub mod replacefiles;
pub mod screenfit;
pub mod session;
pub mod settings;
pub mod settings_file;
pub mod shellreg;
#[cfg(all(unix, not(target_vendor = "apple")))]
pub mod softpaint;
pub mod spell;
pub mod startprobe;
pub mod support;
pub mod syntax;
mod tags;
pub mod toolbar;
pub mod update;
pub mod workspace;
pub mod x11gpu;
#[cfg(all(unix, not(target_vendor = "apple"), not(target_os = "android")))]
pub mod xlost;
pub mod zipread;

pub use editor::{Command, Editor, SaveOutcome};
