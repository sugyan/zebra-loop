//! The logic solver.
//!
//! - `naive`: a second implementation of every technique, written from its
//!   definition without a thought for speed. The other files compare the steps of
//!   the crate with it, reasons included.
//! - `soundness`: every technique alone, against all loops of small boards and
//!   along walks towards a known solution.
//! - `consistency`: traces, `solvable`, `rating` and `next_step` against each
//!   other; more clues, more marks and another order of the steps.
//! - `examples`: hand-built positions, one or more per technique.
//! - `row_count`: the number of lines in a row against every loop of small boards.
//! - `hint`: hints on the way to a solution and off it.
//! - `sentences`: every place and number of a reason is in the sentence about it.
//! - `what_if`: the marks that the reason of a what-if keeps lead to its conflict.
//! - `lab`: the marks reached against those of the research code.
//! - `json`: the serde forms.
//! - `analysis_hooks`, `bottleneck`: what the feature `analysis-hooks` adds.

#[cfg(feature = "analysis-hooks")]
mod analysis_hooks;
#[cfg(feature = "analysis-hooks")]
mod bottleneck;
#[path = "../common/mod.rs"]
mod common;
mod consistency;
mod examples;
mod hint;
#[cfg(feature = "serde")]
mod json;
mod lab;
mod naive;
mod picture;
mod row_count;
mod sentences;
mod soundness;
mod support;
mod what_if;
