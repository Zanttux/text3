;; Gives back the command id as a digit and then the context. Probe, ours.
(module
  (memory (export "memory") 1)
  (global $next (mut i32) (i32.const 1024))
  (func (export "alloc") (param $len i32) (result i32)
    (local $at i32)
    (local.set $at (global.get $next))
    (global.set $next (i32.add (local.get $at) (local.get $len)))
    (local.get $at))
  (func (export "run") (param $command i32) (param $in i32) (param $len i32)
                       (param $context i32) (param $context_len i32) (result i64)
    (i32.store8 (i32.const 8192) (i32.const 0))
    (i32.store8 (i32.const 8193) (i32.add (i32.const 48) (local.get $command)))
    (memory.copy (i32.const 8194) (local.get $context) (local.get $context_len))
    (i64.or
      (i64.shl (i64.const 8192) (i64.const 32))
      (i64.extend_i32_u (i32.add (local.get $context_len) (i32.const 2))))))
