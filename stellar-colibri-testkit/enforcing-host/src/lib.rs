//! Isolate the enforcing host from the dependency features used for preflight.
#[path = "../../src/env/soroban/invoke/buffer.rs"]
mod buffer;
#[path = "../../src/env/soroban/invoke/guest.rs"]
mod guest;
#[path = "../../src/env/soroban/invoke/wire.rs"]
mod wire;
pub use buffer::{execute, reserve};
