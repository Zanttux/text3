;; Gives an error message with control and bidirectional characters in it.
(module
  (memory (export "memory") 1)
  (global $next (mut i32) (i32.const 1024))
  (func (export "alloc") (param $len i32) (result i32)
    (local $at i32)
    (local.set $at (global.get $next))
    (global.set $next (i32.add (local.get $at) (local.get $len)))
    (local.get $at))
  (data (i32.const 0) "\01bad\tinput\n\00\1b[31m \e2\80\aeevil\e2\81\a6!")
  (func (export "run") (param i32 i32 i32 i32 i32) (result i64)
    (i64.const 30)))
