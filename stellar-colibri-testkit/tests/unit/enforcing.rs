//! Check both sides of the embedded host ABI, including failure isolation.
use super::*;
use crate::env::soroban::invoke::guest;
use crate::env::{StellarEnv, bytes, digest, xdr::*};

fn upload() -> wire::Call {
    let code = include_bytes!("../../../examples/contract/contract/counter.wasm");
    let key = LedgerKey::ContractCode(LedgerKeyContractCode {
        hash: Hash(digest(code)),
    });
    let resources = SorobanResources {
        footprint: LedgerFootprint {
            read_write: crate::env::list(vec![key]),
            ..Default::default()
        },
        instructions: 2_000_000,
        write_bytes: 2048,
        ..Default::default()
    };
    let state = StellarEnv::new();
    let s = state.state();
    let net = s.book.settings();
    wire::Call {
        ledger: s.book.info(s.network_id(), &net).into(),
        instructions: resources.instructions,
        memory: net.tx_memory_limit,
        cpu_costs: bytes(&net.cpu_cost_params),
        memory_costs: bytes(&net.memory_cost_params),
        function: bytes(&HostFunction::UploadContractWasm(
            code.to_vec().try_into().unwrap(),
        )),
        resources: bytes(&resources),
        restored: vec![],
        source: bytes(&AccountId::default()),
        auth: vec![],
        entries: vec![(None, None)],
        seed: [0; 32],
    }
}

fn direct(req: &wire::Call) -> wire::Reply {
    postcard::from_bytes(&guest::execute(&postcard::to_allocvec(req).unwrap())).unwrap()
}

#[test]
fn recording_and_enforcing_hosts_agree_on_the_uploaded_contract() {
    let mut req = upload();
    let native = direct(&req).result.unwrap();
    let isolated = execute(&req);
    assert_eq!(isolated.cpu, 1_660_788);
    assert_eq!(isolated.memory, 1_453_065);
    assert_eq!(
        postcard::to_allocvec(&native).unwrap(),
        postcard::to_allocvec(&isolated.result.unwrap()).unwrap()
    );

    // Reload the deployed code so the module cache is used on the next request.
    let code = native.changes[0].encoded_new_value.clone().unwrap();
    let ttl = native.changes[0].live_until.unwrap();
    req.entries[0] = (Some(code.clone()), Some((ttl, code.len() as u32)));
    let cached = direct(&req);
    assert_eq!(cached.result.unwrap().value, native.value);
    req.instructions = 1;
    assert!(matches!(direct(&req).result, Err(wire::Failure::Budget)));
    assert!(matches!(execute(&req).result, Err(wire::Failure::Budget)));
}

#[test]
fn failures_remain_local_to_the_invocation() {
    let mut req = upload();
    let mut malformed = upload();
    malformed.cpu_costs.clear();
    assert!(matches!(
        execute(&malformed).result,
        Err(wire::Failure::Trapped)
    ));
    req.function = bytes(&HostFunction::InvokeContract(InvokeContractArgs::default()));
    let source = bytes(&LedgerEntry::default());
    req.entries[0] = (Some(source), None);
    assert!(matches!(direct(&req).result, Err(wire::Failure::Trapped)));
    assert!(execute(&upload()).result.is_ok());
}

#[test]
fn javascript_imports_are_inert() {
    use soroban_wasmi::{Func, FuncType};
    let mut store = Store::new(MODULE.engine(), ());
    let import = Func::new(&mut store, FuncType::new([], []), unavailable);
    assert!(import.call(&mut store, &[], &mut []).is_err());
}

#[test]
fn invalid_wasm_in_an_imported_entry_or_call_produces_a_host_error() {
    let mut req = upload();
    let bad = LedgerEntry {
        data: LedgerEntryData::ContractCode(ContractCodeEntry {
            code: vec![1, 2, 3].try_into().unwrap(),
            ..Default::default()
        }),
        ..Default::default()
    };
    req.entries[0] = (Some(bytes(&bad)), Some((10_000, 100)));
    assert!(matches!(direct(&req).result, Err(wire::Failure::Trapped)));
    req.entries[0] = (None, None);
    req.function = bytes(&HostFunction::UploadContractWasm(
        vec![1, 2, 3].try_into().unwrap(),
    ));
    let reply = direct(&req);
    assert!(reply.result.is_err());
    assert!(!reply.diagnostics.is_empty());
}

#[test]
fn guest_buffer_round_trips_an_encoded_upload() {
    use crate::env::soroban::invoke::buffer;
    let request = postcard::to_allocvec(&upload()).unwrap();
    let ptr = buffer::reserve(request.len() as u32);
    buffer::BUFFER.with_borrow_mut(|v| {
        assert_eq!(v.as_mut_ptr() as u32, ptr);
        v.copy_from_slice(&request);
    });
    let packed = buffer::execute();
    buffer::BUFFER.with_borrow(|v| {
        assert_eq!(packed >> 32, v.len() as u64);
        assert_eq!(packed as u32, v.as_ptr() as u32);
        let result: wire::Reply = postcard::from_bytes(v).unwrap();
        assert!(result.result.is_ok());
    });
}
