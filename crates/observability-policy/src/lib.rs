//! Authorization, capability and resource budget contracts; no operating-system authorization enforcement implemented.
#![no_std]
#![forbid(unsafe_code)]

/// Whether a production backend has been qualified by this crate.
pub const PRODUCTION_QUALIFIED: bool = false;
