//! Execute the pinned protocol host in its own feature graph. The outer Rust
//! environment continues to use the recording host for RPC simulations.
use super::wire;
use soroban_wasmi::{Caller, Engine, Linker, Module, Store, Value, core::Trap};
use std::sync::LazyLock;

static MODULE: LazyLock<Module> = LazyLock::new(|| {
    let binary = include_bytes!("protocol30.wasm");
    Module::new(&Engine::default(), &binary[..]).expect("pinned enforcing host")
});

fn unavailable(_: Caller<'_, ()>, _: &[Value], _: &mut [Value]) -> Result<(), Trap> {
    Err(Trap::new("enforcing host does not use browser APIs"))
}

fn imports(module: &Module) -> Linker<()> {
    let mut linker = Linker::new(module.engine());
    // Bindgen also exports its JS startup and error hooks. The numerical ABI
    // uses neither. Give the guest no external I/O, clock or randomness.
    for i in module.imports() {
        let ty = i.ty().func().expect("host only imports bindgen functions");
        linker
            .func_new(i.module(), i.name(), ty.clone(), unavailable)
            .expect("unique host imports");
    }
    linker
}

fn exchange(bytes: &[u8]) -> Result<wire::Reply, Trap> {
    // Share compiled code only. Every invocation starts with fresh linear memory.
    let mut store = Store::new(MODULE.engine(), ());
    let instance = imports(&MODULE)
        .instantiate(&mut store, &MODULE)
        .expect("pinned host imports")
        .ensure_no_start(&mut store)
        .expect("no initialization code");
    let memory = instance
        .get_memory(&store, "memory")
        .expect("linear memory");
    let reserve = instance
        .get_typed_func::<u32, u32>(&store, "reserve")
        .expect("reserve ABI");
    let execute = instance
        .get_typed_func::<(), u64>(&store, "execute")
        .expect("execute ABI");
    let packed = reserve
        .call(&mut store, bytes.len() as u32)
        .and_then(|ptr| {
            memory
                .write(&mut store, ptr as usize, bytes)
                .expect("reserved host buffer");
            execute.call(&mut store, ())
        })?;
    let start = packed as u32 as usize;
    let len = (packed >> 32) as usize;
    let reply = &memory.data(&store)[start..start + len];
    Ok(postcard::from_bytes(reply).expect("private host response"))
}

pub(super) fn execute(call: &wire::Call) -> wire::Reply {
    let bytes = postcard::to_allocvec(call).expect("private host invocation");
    // A trap in the isolated instance produces no committed writes or partial
    // host counters. The caller still records a failed host invocation.
    exchange(&bytes).unwrap_or_else(|_| wire::Reply {
        cpu: 0,
        memory: 0,
        diagnostics: Vec::new(),
        result: Err(wire::Failure::Trapped),
    })
}

#[cfg(test)]
#[path = "../../../../tests/unit/enforcing.rs"]
mod tests;
