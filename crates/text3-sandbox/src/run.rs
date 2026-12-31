//! The engine: the only place that names its types.

use std::time::Instant;

use tinywasm::engine::{Config, StackConfig};
use tinywasm::{
    Engine, ExecProgress, ExternItem, FromWasmValues, FunctionTyped, IntoWasmValues, Memory,
    ModuleInstance, ResourceLimiter, Store, Trap,
};

use crate::text::clean;
use crate::{Cancel, Context, Error, Limits, LineEnding, Outcome};

/// Instructions between two looks at [`Cancel`] and the clock.
const SLICE: u64 = 1024;
/// The same for a module with bulk operations: one instruction there can
/// fill all of memory, so the looks are as close as the engine makes them
/// (it counts fuel every 128 instructions).
const BULK_SLICE: u64 = 128;

type Alloc = FunctionTyped<i32, i32>;
type Run = FunctionTyped<(i32, i32, i32, i32, i32), i64>;

/// Memory and table growth of one instance.
struct Ceiling {
    memory_bytes: usize,
    table_elements: usize,
}

impl ResourceLimiter for Ceiling {
    fn memory_growing(&self, _: usize, desired: usize, _: Option<usize>) -> Result<bool, Trap> {
        Ok(desired <= self.memory_bytes)
    }

    fn table_growing(&self, _: usize, desired: usize, _: Option<usize>) -> Result<bool, Trap> {
        Ok(desired <= self.table_elements)
    }
}

/// One fresh instance with its exports.
struct Instance {
    store: Store,
    memory: Memory,
    alloc: Alloc,
    run: Run,
}

/// What is left for one call.
struct Budget<'a> {
    fuel: u64,
    slice: u64,
    start: Instant,
    limits: &'a Limits,
    cancel: &'a Cancel,
}

impl Budget<'_> {
    fn check(&self) -> Result<(), Error> {
        if self.cancel.is_cancelled() {
            return Err(Error::Cancelled);
        }
        if self.start.elapsed() >= self.limits.time {
            return Err(Error::Timeout);
        }
        Ok(())
    }

    fn call<P: IntoWasmValues, R: FromWasmValues>(
        &mut self,
        function: &FunctionTyped<P, R>,
        store: &mut Store,
        params: P,
    ) -> Result<R, Error> {
        self.check()?;
        let mut execution = function
            .call_resumable(store, params)
            .map_err(|e| engine_error(&e, self.limits))?;
        loop {
            self.check()?;
            if self.fuel == 0 {
                return Err(Error::OutOfFuel);
            }
            let slice = self.fuel.min(self.slice);
            self.fuel -= slice;
            // `slice` is at most `SLICE`.
            let progress = execution
                .resume_with_fuel(slice as u32)
                .map_err(|e| engine_error(&e, self.limits))?;
            if let ExecProgress::Completed(result) = progress {
                return Ok(result);
            }
        }
    }
}

fn engine_error(error: &tinywasm::Error, limits: &Limits) -> Error {
    match error {
        tinywasm::Error::Trap(Trap::CallStackOverflow | Trap::ValueStackOverflow) => {
            Error::StackOverflow
        }
        tinywasm::Error::Trap(Trap::OutOfMemory) => Error::MemoryLimit,
        tinywasm::Error::Trap(trap) => Error::Trap(clean(&trap.to_string(), limits.message_chars)),
        other => Error::Invalid(clean(&other.to_string(), limits.message_chars)),
    }
}

/// A parsed module.
pub(crate) struct Module {
    module: tinywasm::Module,
    slice: u64,
}

impl std::fmt::Debug for Module {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Module").finish_non_exhaustive()
    }
}

impl Module {
    /// `bytes` have passed [`crate::check`].
    pub(crate) fn parse(bytes: &[u8], bulk: bool, limits: &Limits) -> Result<Self, Error> {
        let module = tinywasm::parse_bytes(bytes)
            .map_err(|e| Error::Invalid(clean(&e.to_string(), limits.message_chars)))?;
        let module = Self {
            module,
            slice: if bulk { BULK_SLICE } else { SLICE },
        };
        // An instance made and dropped: the exports are checked at load.
        module.instantiate(limits)?;
        Ok(module)
    }

    /// A new instance. No code of the module runs: a start function is
    /// refused at load and would not be run here either.
    fn instantiate(&self, limits: &Limits) -> Result<Instance, Error> {
        let config = Config::new()
            .with_call_stack(StackConfig::fixed(limits.call_depth))
            .with_resource_limiter(Ceiling {
                memory_bytes: limits.memory_bytes,
                table_elements: limits.table_elements,
            });
        let mut store = Store::new(Engine::new(config));
        let instance = ModuleInstance::instantiate_no_start(&mut store, &self.module, None)
            .map_err(|e| engine_error(&e, limits))?;
        let export = |name| {
            instance
                .extern_item(name)
                .map_err(|_| Error::MissingExport(name))
        };
        let ExternItem::Memory(memory) = export("memory")? else {
            return Err(Error::WrongExport("memory"));
        };
        export("alloc")?;
        let alloc = instance
            .func(&store, "alloc")
            .map_err(|_| Error::WrongExport("alloc"))?;
        export("run")?;
        let run = instance
            .func(&store, "run")
            .map_err(|_| Error::WrongExport("run"))?;
        Ok(Instance {
            store,
            memory,
            alloc,
            run,
        })
    }

    pub(crate) fn run(
        &self,
        command: u32,
        input: &str,
        context: &Context<'_>,
        cancel: &Cancel,
        limits: &Limits,
    ) -> Result<(Outcome, u64), Error> {
        if input.len() > limits.input_bytes || i32::try_from(input.len()).is_err() {
            return Err(Error::InputTooLarge);
        }
        let context = context_lines(context);
        let mut budget = Budget {
            fuel: limits.fuel,
            slice: self.slice,
            start: Instant::now(),
            limits,
            cancel,
        };
        budget.check()?;
        let mut instance = self.instantiate(limits)?;

        let input_at = instance.alloc(&mut budget, input.len())?;
        let context_at = instance.alloc(&mut budget, context.len())?;
        // One address for both would have the context overwrite the text.
        if input_at < context_at + context.len() as u64
            && context_at < input_at + input.len() as u64
        {
            return Err(Error::BadAddress);
        }
        instance.write(input_at, input.as_bytes(), limits)?;
        instance.write(context_at, context.as_bytes(), limits)?;

        // Addresses and lengths cross as the i32 of the same bits.
        let params = (
            command as i32,
            input_at as u32 as i32,
            input.len() as i32,
            context_at as u32 as i32,
            context.len() as i32,
        );
        let packed = budget.call(&instance.run, &mut instance.store, params)? as u64;
        let used = limits.fuel - budget.fuel;
        let outcome = instance.outcome(packed >> 32, packed & 0xffff_ffff, input.len(), limits)?;
        Ok((outcome, used))
    }
}

impl Instance {
    fn memory_len(&self, limits: &Limits) -> Result<u64, Error> {
        let len = self.memory.len(&self.store);
        len.map(|len| len as u64)
            .map_err(|e| engine_error(&e, limits))
    }

    /// Asks the module for `len` bytes and checks that they are its memory.
    fn alloc(&mut self, budget: &mut Budget<'_>, len: usize) -> Result<u64, Error> {
        let at = budget.call(&self.alloc, &mut self.store, len as i32)?;
        let at = u64::from(at as u32);
        // Both are below 2^32: no overflow.
        if at + len as u64 > self.memory_len(budget.limits)? {
            return Err(Error::BadAddress);
        }
        Ok(at)
    }

    fn write(&mut self, at: u64, bytes: &[u8], limits: &Limits) -> Result<(), Error> {
        self.memory
            .copy_from_slice(&mut self.store, at as usize, bytes)
            .map_err(|e| engine_error(&e, limits))
    }

    fn read(&self, at: u64, len: u64, limits: &Limits) -> Result<Vec<u8>, Error> {
        self.memory
            .read_vec(&self.store, at as usize, len as usize)
            .map_err(|e| engine_error(&e, limits))
    }

    /// The result at `at`, `len` bytes, both below 2^32. Nothing is copied
    /// before its size is checked.
    fn outcome(
        &self,
        at: u64,
        len: u64,
        input_len: usize,
        limits: &Limits,
    ) -> Result<Outcome, Error> {
        if at + len > self.memory_len(limits)? {
            return Err(Error::BadAddress);
        }
        if len == 0 {
            return Err(Error::BadOutput);
        }
        let kind = self.read(at, 1, limits)?;
        let (at, len) = (at + 1, len - 1);
        match kind.first() {
            Some(0) => {
                let relative = input_len
                    .saturating_mul(limits.output_per_input)
                    .saturating_add(limits.output_extra);
                if len > limits.output_bytes.min(relative) as u64 {
                    return Err(Error::OutputTooLarge);
                }
                String::from_utf8(self.read(at, len, limits)?)
                    .map(Outcome::Text)
                    .map_err(|_| Error::InvalidUtf8)
            }
            Some(1) => {
                // No more bytes than the characters kept can take.
                let kept = len.min(limits.message_chars.saturating_mul(4) as u64);
                let bytes = self.read(at, kept, limits)?;
                let text = match std::str::from_utf8(&bytes) {
                    Ok(text) => text,
                    // Cut inside a character.
                    Err(e) if kept < len && e.error_len().is_none() => {
                        std::str::from_utf8(&bytes[..e.valid_up_to()])
                            .map_err(|_| Error::InvalidUtf8)?
                    }
                    Err(_) => return Err(Error::InvalidUtf8),
                };
                Ok(Outcome::Message(clean(text, limits.message_chars)))
            }
            _ => Err(Error::BadOutput),
        }
    }
}

fn context_lines(context: &Context<'_>) -> String {
    // A line break in a language name would add a line.
    let language: String = context
        .language
        .chars()
        .filter(|c| !c.is_control())
        .collect();
    let line_ending = match context.line_ending {
        LineEnding::Lf => "lf",
        LineEnding::CrLf => "crlf",
        LineEnding::Cr => "cr",
    };
    format!(
        "language={language}\nline_ending={line_ending}\ntab_width={}\n",
        context.tab_width
    )
}
