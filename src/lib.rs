//! The crate's internal API, used by the binary, the integration tests, and `xtask` (spec 05 §1).

#![deny(unsafe_code)]

pub mod app;
pub mod cli;
pub mod corpus;
pub mod json;
pub mod print;
pub mod render;
pub mod scan;
pub mod term;

/// Third-party license notices, embedded at build time (spec 15 §4).
pub const CREDITS: &str = include_str!(concat!(env!("OUT_DIR"), "/notices.md"));
