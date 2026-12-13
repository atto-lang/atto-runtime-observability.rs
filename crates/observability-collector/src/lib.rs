//! Bounded aggregation of authorized application-generated events; no live ingestion implemented.
#![no_std]
#![forbid(unsafe_code)]

/// Whether a production backend has been qualified by this crate.
pub const PRODUCTION_QUALIFIED: bool = false;
