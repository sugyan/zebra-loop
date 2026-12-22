//! The writers of the pinned test data of the product.
//!
//! Some tests of the product compare it with values that the lab computed. The
//! product does not depend on the lab, so the values are kept in data files next
//! to those tests. This crate has one module and one binary for each file, named
//! after the product crate that reads it; `file` returns the complete file, and
//! the binary prints it. It uses the lab crates only, so that the values stay
//! independent of the code that they check.

pub mod sampler;
pub mod solver;
