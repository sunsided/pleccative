//! Arithmetic that remembers cancellation.
//!
//! In ordinary arithmetic `5 + -5 = 0` forgets that five positive and five
//! negative units annihilated. A *pleccative* is that forgotten zero: `p5`
//! counts five cancelled pairs. Whether it also remembers *which side came
//! first* is where the choices start, and no single choice keeps everything:
//! a signed pleccative cannot live in an associative group (see the crate
//! README for the proof). This crate implements the three consistent ways out.
//!
//! | Type | Remembers | Gives up | Known as |
//! |---|---|---|---|
//! | [`Ledger`] | how many pairs cancelled | order: `+p5 == -p5` | split-complex numbers |
//! | [`Heisenberg`] | pairs, plus the signed area of the history | inverses, and a single `±` sign | positive Heisenberg monoid |
//! | [`Fold`] | pairs, signed by the side that came first | associativity of `+` | a class-2 nilpotent loop |
//!
//! A [`History`] keeps every step and evaluates into any of them.
//!
//! ```mermaid
//! graph LR
//!     H[History] -->|sum| He[Heisenberg]
//!     H -->|fold_left / fold_right| F[Fold]
//!     He -->|forget area| L[Ledger]
//!     H -->|sum| L
//! ```
//!
//! All three work on any [`Scalar`]: the signed integers and floats. With
//! integers every operation is exact; a pleccative never needs a fraction.
//!
//! # Examples
//!
//! ```
//! use pleccative::{Fold, Heisenberg, Ledger};
//!
//! // The rule as stated: the sign records which side came first.
//! assert_eq!(Fold::from(5) + Fold::from(-5), Fold::pleccative(5));
//! assert_eq!(Fold::from(-5) + Fold::from(5), Fold::pleccative(-5));
//!
//! // ...at the price of associativity.
//! let (a, b, c) = (Fold::from(5), Fold::from(-5), Fold::from(5));
//! assert_ne!((a + b) + c, a + (b + c));
//!
//! // The ledger forgets the order and keeps the count.
//! assert_eq!(Ledger::from(5) + Ledger::from(-5), Ledger::from(-5) + Ledger::from(5));
//!
//! // Heisenberg keeps both and stays associative; order lives in the area.
//! let up_then_down = Heisenberg::from(5) + Heisenberg::from(-5);
//! assert_eq!(up_then_down.pleccative_count(), 5);
//! assert_eq!(up_then_down.orientation(), 1.0);
//! ```
//!
//! Integer arithmetic overflows exactly like the underlying type: it panics in
//! debug builds and wraps in release builds.
#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

mod format;

pub mod fold;
pub mod heisenberg;
pub mod history;
pub mod ledger;
pub mod scalar;

pub use fold::Fold;
pub use heisenberg::Heisenberg;
pub use history::History;
pub use ledger::Ledger;
pub use scalar::Scalar;

#[cfg(feature = "complex")]
pub use fold::complex::ComplexFold;
