//! The ledger is a commutative ring that forgets order.

use pleccative::Ledger;
use proptest::prelude::*;

use crate::strategies::{history, ledger};

proptest! {
    /// Addition commutes and associates.
    #[test]
    fn addition_is_commutative_and_associative(a in ledger(), b in ledger(), c in ledger()) {
        prop_assert_eq!(a + b, b + a);
        prop_assert_eq!((a + b) + c, a + (b + c));
    }

    /// Multiplication commutes, associates and distributes.
    #[test]
    fn multiplication_is_a_commutative_ring_product(a in ledger(), b in ledger(), c in ledger()) {
        prop_assert_eq!(a * b, b * a);
        prop_assert_eq!((a * b) * c, a * (b * c));
        prop_assert_eq!(c * (a + b), c * a + c * b);
    }

    /// Gross input equals the surviving value plus both members of every
    /// cancelled pair.
    #[test]
    fn mass_is_conserved(history in history()) {
        let gross: i64 = history.steps().iter().map(|step| step.abs()).sum();
        let ledger = history.ledger();

        prop_assert_eq!(gross, ledger.value().abs() + 2 * ledger.pleccative_count());
    }
}

/// The order of a history is invisible to the ledger.
#[test]
fn order_is_forgotten() {
    assert_eq!(
        Ledger::from(5) + Ledger::from(-5),
        Ledger::from(-5) + Ledger::from(5)
    );
}

/// Self-cancellation leaves a pleccative, not zero.
#[test]
fn x_minus_x_is_a_pleccative() {
    assert_eq!(Ledger::from(6) - Ledger::from(6), Ledger::pleccative(6));
}

/// Pleccatives multiply with a factor of two: `p2 · p3 = p12`.
#[test]
fn pleccatives_multiply() {
    assert_eq!(
        Ledger::pleccative(2) * Ledger::pleccative(3),
        Ledger::pleccative(12)
    );
}
