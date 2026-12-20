//! Kani harnesses import release sources by path. No stubbed arithmetic,
//! reduced wire types or alternate implementations in the proof build.
#![cfg(kani)]
#![forbid(unsafe_code)]

#[path = "../../stellar-colibri-verify/src/core/compare.rs"]
mod compare;
#[path = "../../stellar-colibri/src/kernel.rs"]
mod kernel;
#[path = "../../stellar-colibri/src/plugins/channel/leasing.rs"]
mod leasing;
#[path = "../../stellar-colibri/src/streamer/progress.rs"]
mod progress;

mod amounts;
mod artifacts;
mod auth;
mod channels;
mod fees;
mod positions;
mod streams;
