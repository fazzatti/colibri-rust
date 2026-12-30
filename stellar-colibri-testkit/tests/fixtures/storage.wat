;; Rebuild with wasm-tools parse storage.wat -o storage.wasm
;; Protocol 27 guest. "l" is Soroban's ledger module and storage type 1 is persistent.
(module
  (@custom "contractenvmetav0" "\00\00\00\00\00\00\00\1b\00\00\00\00")
  (import "l" "_" (func $put (param i64 i64 i64) (result i64)))
  (import "l" "2" (func $del (param i64 i64) (result i64)))
  (memory (export "memory") 1)
  (func (export "put") (param $key i64) (param $value i64) (result i64)
    local.get $key local.get $value i64.const 1 call $put)
  (func (export "del") (param $key i64) (result i64)
    local.get $key i64.const 1 call $del)
)
