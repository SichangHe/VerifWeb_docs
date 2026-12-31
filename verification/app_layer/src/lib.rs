//! Verified app layer over verilith-server. See `README.md`.
//!
//! - [`dispatch`]: the verified dispatcher and its specification.
//! - [`app`]: the trusted glue that plugs the dispatcher into verilith-server.
#![cfg_attr(not(verus_keep_ghost), allow(unused_variables, unused_imports, dead_code))]
pub mod dispatch;
pub mod fields;

#[cfg(not(verus_keep_ghost))]
pub mod app;
