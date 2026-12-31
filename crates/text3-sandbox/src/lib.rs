//! Runs a text command of a WebAssembly module in a sandbox (extensions,
//! API 1: docs/adr/0007-extensions.md, Amendment 2).
//!
//! The module comes from a stranger. It imports nothing, so it reaches only
//! the bytes the host writes into its memory; what it costs is bounded by
//! [`Limits`]; every number it gives back is checked before it is used.
//!
//! API 1: the module exports `memory`, `alloc(len: i32) -> i32` and
//! `run(command: i32, input: i32, input_len: i32, context: i32,
//! context_len: i32) -> i64`. The context is UTF-8 `key=value` lines. `run`
//! returns the result's address in the high 32 bits and its length in the
//! low 32; the result's first byte is 0 for the new text and 1 for an error
//! message.

mod check;
mod error;
mod limits;
mod run;
mod text;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

pub use error::Error;
pub use limits::Limits;

/// What a command gave.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    /// The new text.
    Text(String),
    /// The module's error message, cleaned and capped. It is the module's
    /// text, never to be shown as the app's own.
    Message(String),
}

/// The line ending of the file the text is from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LineEnding {
    Lf,
    CrLf,
    Cr,
}

/// What a command is told about the text, and no more.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Context<'a> {
    /// The language id, such as `rust`.
    pub language: &'a str,
    pub line_ending: LineEnding,
    pub tab_width: u32,
}

/// Ends a running call from another thread. All clones are one token.
#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<AtomicBool>);

impl Cancel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn cancel(&self) {
        self.0.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }
}

/// A loaded module. Loading runs none of its code.
#[derive(Debug)]
pub struct Sandbox {
    module: run::Module,
    limits: Limits,
}

impl Sandbox {
    /// Checks and parses a module.
    ///
    /// # Errors
    ///
    /// The module is too large or too complex, is not valid, imports
    /// anything, has a start function or lacks an export of API 1.
    pub fn load(bytes: &[u8], limits: Limits) -> Result<Self, Error> {
        if bytes.len() > limits.module_bytes {
            return Err(Error::ModuleTooLarge);
        }
        let bulk = check::check(bytes, &limits)?;
        let module = run::Module::parse(bytes, bulk, &limits)?;
        Ok(Self { module, limits })
    }

    /// Runs `command` on `input` in a new instance of the module: nothing is
    /// kept from one call to the next. Takes up to [`Limits::time`], so not
    /// on the interface thread.
    ///
    /// # Errors
    ///
    /// A limit was reached, the call was cancelled, the module trapped or
    /// its result is not one of API 1. A panic of the engine is not caught.
    pub fn run(
        &self,
        command: u32,
        input: &str,
        context: &Context<'_>,
        cancel: &Cancel,
    ) -> Result<Outcome, Error> {
        self.run_within(command, input, context, cancel, &self.limits)
            .map(|(outcome, _)| outcome)
    }

    /// [`Self::run`] under `limits` in place of those of [`Self::load`], and
    /// the fuel it used, in whole slices. For several calls that share one
    /// budget: each is given what is left.
    ///
    /// # Errors
    ///
    /// As [`Self::run`].
    pub fn run_within(
        &self,
        command: u32,
        input: &str,
        context: &Context<'_>,
        cancel: &Cancel,
        limits: &Limits,
    ) -> Result<(Outcome, u64), Error> {
        self.module.run(command, input, context, cancel, limits)
    }
}
