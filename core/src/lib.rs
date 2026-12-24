//! The KVM's logic: no IO, no clock, no platform calls, no dependencies and no `unsafe`.
//!
//! These files are ordinary Rust, and they also stay within Rattle's Rust dialect. `rustc` compiles them
//! for macOS, and Rattle checks the same source on x86-64 Linux. See `docs/RATTLE.md`.
#![forbid(unsafe_code)]

pub mod clipboard;
pub mod engine;
pub mod inputs;
pub mod protocol;
pub mod switcher;
