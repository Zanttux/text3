//! What a module and one call of it may use.

use std::time::Duration;

/// The limits of the sandbox. The defaults are what a text command gets;
/// tests pass smaller ones.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Limits {
    /// Size of the module file. Parsing is neither metered nor cancellable,
    /// so this and the counts below are what bound it. Default 4 MiB.
    pub module_bytes: usize,
    /// Linear memory of one call. Default 64 MiB.
    pub memory_bytes: usize,
    /// Elements of the module's one table. Default 100,000.
    pub table_elements: usize,
    /// Size of the text given to a command. Default 16 MiB.
    pub input_bytes: usize,
    /// Size of the text a command gives back, at most. Default 32 MiB.
    pub output_bytes: usize,
    /// The text given back is also at most this many times the input ...
    /// Default 8.
    pub output_per_input: usize,
    /// ... plus this. Default 64 KiB.
    pub output_extra: usize,
    /// Characters kept of the module's error message, and of any other
    /// text of the module's inside an [`Error`](crate::Error). Default 500.
    pub message_chars: usize,
    /// Call frames. The value stacks are the engine's fixed defaults
    /// (36k 32-bit, 32k 64-bit and 4k 128-bit values). Default 1,000.
    pub call_depth: usize,
    /// Instructions of one call, `alloc` included, to within 1,024. One
    /// instruction is one unit, also a bulk memory or table operation.
    /// Default 4,000,000,000.
    pub fuel: u64,
    /// Wall-clock time of one call, `alloc` included. Looked at between
    /// slices of fuel, as is [`Cancel`](crate::Cancel). Default 10 s.
    pub time: Duration,
    /// Functions in the module. Default 10,000.
    pub functions: usize,
    /// Locals of one function, parameters included. Default 4,096.
    pub locals: usize,
    /// Blocks, loops and ifs inside each other. Default 1,024.
    pub nesting: usize,
    /// Values on one function's operand stack. Without it a 4 MiB module
    /// took over 500 MB to check. Default 65,535.
    pub operands: usize,
    /// Targets of one `br_table`. Default 4,096.
    pub branch_targets: usize,
    /// Parameters of one function type. Default 64.
    pub params: usize,
    /// Results of one function type. Default 16.
    pub results: usize,
    /// Types, globals, exports, element segments and data segments, each.
    /// Default 1,000.
    pub items: usize,
}

impl Default for Limits {
    fn default() -> Self {
        Self {
            module_bytes: 4 << 20,
            memory_bytes: 64 << 20,
            table_elements: 100_000,
            input_bytes: 16 << 20,
            output_bytes: 32 << 20,
            output_per_input: 8,
            output_extra: 64 << 10,
            message_chars: 500,
            call_depth: 1_000,
            fuel: 4_000_000_000,
            time: Duration::from_secs(10),
            functions: 10_000,
            locals: 4_096,
            nesting: 1_024,
            operands: 65_535,
            branch_targets: 4_096,
            params: 64,
            results: 16,
            items: 1_000,
        }
    }
}
