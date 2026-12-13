//! Optional Linux eBPF integration boundary; no loader, probes, privileged actions or live collection implemented.
#![no_std]
#![forbid(unsafe_code)]

/// Whether a production backend has been qualified by this crate.
pub const PRODUCTION_QUALIFIED: bool = false;
