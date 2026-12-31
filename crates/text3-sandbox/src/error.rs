//! Why a module did not load or a command gave nothing.

/// A host error. The texts inside are for logs and details: they are
/// capped and cleaned, and the module can choose parts of them.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum Error {
    /// The file is larger than [`Limits::module_bytes`](crate::Limits).
    #[error("the module is too large")]
    ModuleTooLarge,
    /// Not a WebAssembly module of the supported features.
    #[error("not a usable module: {0}")]
    Invalid(String),
    /// More of something than the limits allow.
    #[error("the module exceeds a limit: {0}")]
    TooComplex(&'static str),
    /// The module asks the host for something; nothing is given.
    #[error("the module imports {0}")]
    Import(String),
    /// The module would run code while loading.
    #[error("the module has a start function")]
    StartFunction,
    /// `memory`, `alloc` or `run` is not exported.
    #[error("the module does not export {0}")]
    MissingExport(&'static str),
    /// An export is not of the kind or type of API 1.
    #[error("the export {0} has the wrong type")]
    WrongExport(&'static str),
    /// The text is larger than [`Limits::input_bytes`](crate::Limits).
    #[error("the text is too large for a command")]
    InputTooLarge,
    /// The command gave more than the limits allow.
    #[error("the command's result is too large")]
    OutputTooLarge,
    /// `alloc` or `run` gave a place that is not in the module's memory, or
    /// `alloc` gave one place twice.
    #[error("the module gave an address outside its memory")]
    BadAddress,
    /// The result is empty or starts with an unknown byte.
    #[error("the module's result has no known kind")]
    BadOutput,
    /// The result is not UTF-8.
    #[error("the module's result is not UTF-8")]
    InvalidUtf8,
    /// The module stopped itself or did something undefined.
    #[error("the module trapped: {0}")]
    Trap(String),
    /// Calls nested too deep.
    #[error("the module's calls nest too deep")]
    StackOverflow,
    /// The memory or table the module needs was not given.
    #[error("the module needs more memory than allowed")]
    MemoryLimit,
    /// [`Limits::fuel`](crate::Limits) was used up.
    #[error("the command ran too many instructions")]
    OutOfFuel,
    /// [`Limits::time`](crate::Limits) passed.
    #[error("the command took too long")]
    Timeout,
    /// [`Cancel::cancel`](crate::Cancel) was called.
    #[error("the command was cancelled")]
    Cancelled,
}
