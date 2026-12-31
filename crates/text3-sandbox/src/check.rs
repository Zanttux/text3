//! The checks made on a module before the engine sees it.
//!
//! tinywasm bounds memory and fuel while a module runs, but not what loading
//! it costs: a table of millions of elements is allocated at once, and some
//! steps of its parser take time with the square of a count. This module
//! reads the file first (WebAssembly Core Specification 2.0, binary format),
//! refuses what is beyond the limits and allows only the 2.0 features, so
//! that garbage collection, exceptions, tail calls, threads, 64-bit and
//! multiple memories never reach the engine.

use wasmparser::{
    Encoding, FuncToValidate, FuncValidatorAllocations, FunctionBody, Operator, Parser, Payload,
    ValidPayload, Validator, ValidatorResources, WasmFeatures,
};

use crate::text::clean;
use crate::{Error, Limits};

const PAGE: u64 = 1 << 16;

fn invalid(limits: &Limits, error: &wasmparser::BinaryReaderError) -> Error {
    Error::Invalid(clean(&error.to_string(), limits.message_chars))
}

fn at_most(count: u64, limit: usize, what: &'static str) -> Result<(), Error> {
    if count > limit as u64 {
        return Err(Error::TooComplex(what));
    }
    Ok(())
}

/// Checks `bytes`; `true` when the code has an instruction whose work grows
/// with a size it is given (a bulk memory or table operation).
pub(crate) fn check(bytes: &[u8], limits: &Limits) -> Result<bool, Error> {
    let bad = |error: wasmparser::BinaryReaderError| invalid(limits, &error);
    let mut validator = Validator::new_with_features(WasmFeatures::WASM2);
    let mut allocations = FuncValidatorAllocations::default();
    // Parameter count of each type, for the locals of each function.
    let mut params: Vec<usize> = Vec::new();
    let mut bulk = false;

    for payload in Parser::new(0).parse_all(bytes) {
        let payload = payload.map_err(bad)?;
        // Counts first: the validator and the engine reserve room by them.
        match &payload {
            Payload::Version { encoding, .. } if *encoding != Encoding::Module => {
                return Err(Error::Invalid("not a module".into()));
            }
            Payload::TypeSection(s) => at_most(s.count().into(), limits.items, "types")?,
            Payload::FunctionSection(s) => {
                at_most(s.count().into(), limits.functions, "functions")?;
            }
            Payload::GlobalSection(s) => at_most(s.count().into(), limits.items, "globals")?,
            Payload::ExportSection(s) => at_most(s.count().into(), limits.items, "exports")?,
            Payload::ElementSection(s) => {
                at_most(s.count().into(), limits.items, "element segments")?;
            }
            Payload::DataSection(s) => at_most(s.count().into(), limits.items, "data segments")?,
            Payload::ImportSection(s) => {
                if let Some(import) = s.clone().into_imports().next() {
                    let import = import.map_err(bad)?;
                    let name = format!("{}.{}", import.module, import.name);
                    return Err(Error::Import(clean(&name, limits.message_chars)));
                }
            }
            Payload::StartSection { .. } => return Err(Error::StartFunction),
            Payload::TableSection(s) => {
                at_most(s.count().into(), 1, "tables")?;
                for table in s.clone() {
                    let initial = table.map_err(bad)?.ty.initial;
                    at_most(initial, limits.table_elements, "table")?;
                }
            }
            Payload::MemorySection(s) => {
                for memory in s.clone() {
                    let pages = memory.map_err(bad)?.initial;
                    let size = pages.saturating_mul(PAGE);
                    at_most(size, limits.memory_bytes, "memory")?;
                }
            }
            _ => {}
        }
        let valid = validator.payload(&payload).map_err(bad)?;
        if let Payload::TypeSection(section) = &payload {
            for ty in section.clone().into_iter_err_on_gc_types() {
                let ty = ty.map_err(bad)?;
                at_most(ty.params().len() as u64, limits.params, "parameters")?;
                at_most(ty.results().len() as u64, limits.results, "results")?;
                params.push(ty.params().len());
            }
        }
        if let ValidPayload::Func(function, body) = valid {
            allocations = check_function(function, &body, &params, allocations, limits, &mut bulk)?;
        }
    }
    Ok(bulk)
}

fn check_function(
    function: FuncToValidate<ValidatorResources>,
    body: &FunctionBody<'_>,
    params: &[usize],
    allocations: FuncValidatorAllocations,
    limits: &Limits,
    bulk: &mut bool,
) -> Result<FuncValidatorAllocations, Error> {
    let bad = |error: wasmparser::BinaryReaderError| invalid(limits, &error);
    // The index was validated with the function section.
    let mut locals = params.get(function.ty as usize).copied().unwrap_or(0) as u64;
    for local in body.get_locals_reader().map_err(bad)? {
        let (count, _) = local.map_err(bad)?;
        locals = locals.saturating_add(count.into());
        at_most(locals, limits.locals, "locals")?;
    }
    let mut validator = function.into_validator(allocations);
    validator
        .read_locals(&mut body.get_binary_reader())
        .map_err(bad)?;
    let mut depth = 0u64;
    let mut operators = body.get_operators_reader().map_err(bad)?;
    while !operators.eof() {
        let (operator, at) = operators.read_with_offset().map_err(bad)?;
        match &operator {
            Operator::Block { .. } | Operator::Loop { .. } | Operator::If { .. } => {
                depth += 1;
                at_most(depth, limits.nesting, "nesting")?;
            }
            Operator::End => depth = depth.saturating_sub(1),
            Operator::BrTable { targets } => {
                at_most(targets.len().into(), limits.branch_targets, "branch table")?;
            }
            Operator::MemoryCopy { .. }
            | Operator::MemoryFill { .. }
            | Operator::MemoryInit { .. }
            | Operator::TableCopy { .. }
            | Operator::TableFill { .. }
            | Operator::TableInit { .. } => *bulk = true,
            _ => {}
        }
        validator.op(at, &operator).map_err(bad)?;
        // One instruction adds at most `limits.results` values.
        let height = validator.operand_stack_height();
        at_most(height.into(), limits.operands, "operands")?;
    }
    operators.finish().map_err(bad)?;
    Ok(validator.into_allocations())
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::check;
    use crate::Limits;

    /// The answer decides how often a run looks at Cancel and the clock.
    #[test]
    fn a_bulk_operation_is_seen() {
        let bulk = |text: &str| check(&wat::parse_str(text).unwrap(), &Limits::default());
        assert_eq!(bulk(include_str!("../tests/probes/fill.wat")), Ok(true));
        assert_eq!(bulk(include_str!("../tests/probes/up.wat")), Ok(true));
        assert_eq!(bulk(include_str!("../tests/probes/loop.wat")), Ok(false));
        for op in [
            "(memory.init $d (i32.const 0) (i32.const 0) (i32.const 0))",
            "(table.fill (i32.const 0) (ref.null func) (i32.const 0))",
            "(table.copy (i32.const 0) (i32.const 0) (i32.const 0))",
            "(table.init $e (i32.const 0) (i32.const 0) (i32.const 0))",
        ] {
            let module = format!(
                r#"(module (memory 1) (table 1 funcref) (data $d "x") (elem $e func)
                  (func {op}))"#
            );
            assert_eq!(bulk(&module), Ok(true), "{op}");
        }
    }
}
