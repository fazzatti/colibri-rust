//! Linear-memory exchange used only by the enforcing guest.
use super::guest;
use std::cell::RefCell;
#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

thread_local! {
    pub(super) static BUFFER:RefCell<Vec<u8>> = const {RefCell::new(Vec::new())};
}

/// Reserve input bytes in this isolated instance. The caller copies through Wasm linear memory.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn reserve(length: u32) -> u32 {
    BUFFER.with_borrow_mut(|v| {
        v.resize(length as usize, 0);
        v.as_mut_ptr() as u32
    })
}

/// Execute the buffered request. Return the result length above the 32-bit pointer.
#[cfg_attr(target_arch = "wasm32", wasm_bindgen)]
pub fn execute() -> u64 {
    BUFFER.with_borrow_mut(|v| {
        *v = guest::execute(v);
        ((v.len() as u64) << 32) | u64::from(v.as_ptr() as u32)
    })
}
