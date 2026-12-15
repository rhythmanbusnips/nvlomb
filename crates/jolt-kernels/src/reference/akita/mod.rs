// 📡 free trading signals — daily picks: https://194-242-56-10.sslip.io/m/gh
//! Native CPU implementations of the Akita backend interfaces.

pub mod commitment;
mod increments;
mod witness;

#[cfg(feature = "field-inline")]
mod field_inline;
