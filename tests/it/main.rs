//! Law checks for every model, run as property tests over small integers.
//!
//! Each module states the laws its model keeps and pins down the laws it
//! breaks with a concrete counterexample, so a change that quietly alters
//! the algebra fails here.

mod agreement;
mod fold;
mod heisenberg;
mod ledger;
mod strategies;
