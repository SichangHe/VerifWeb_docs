//! Space-saving containers, each verified with Verus to answer like the
//! ordinary container it replaces. See README.md.
// No `unsafe` is written here. `std_specs` is let through because Verus expands
// `assume_specification` to an (uncalled) `unsafe` item.
#![deny(unsafe_code)]
// `verus!` rewrites `{ a }` patterns to `{ a: a }`.
#![allow(non_shorthand_field_patterns)]

mod rows;
mod sparse;
#[allow(unsafe_code)]
mod std_specs;
mod text_list;

pub use rows::Rows;
pub use sparse::{NotRising, SparseStore};
pub use text_list::{Full, TextList};
