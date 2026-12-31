;; Has a start function, which would run at load. Probe, ours.
(module
  (memory (export "memory") 1)
  (global $next (mut i32) (i32.const 1024))
  (func (export "alloc") (param $len i32) (result i32)
    (local $at i32)
    (local.set $at (global.get $next))
    (global.set $next (i32.add (local.get $at) (local.get $len)))
    (local.get $at))
  (func $start (loop $again (br $again)))
  (start $start)
  (func (export "run") (param i32 i32 i32 i32 i32) (result i64)
    (i64.const 0)))
