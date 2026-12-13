//! Reserved Rust CLI component; argument parsing must use flags-2-env before a CLI is exposed.
#![no_std]
#![forbid(unsafe_code)]

/// Whether a production backend has been qualified by this crate.
pub const PRODUCTION_QUALIFIED: bool = false;
