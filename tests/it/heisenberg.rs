//! The Heisenberg monoid is associative and remembers order.

use pleccative::{Heisenberg, History};
use proptest::prelude::*;

use crate::strategies::{heisenberg, history, step};

proptest! {
    /// Brackets never matter.
    #[test]
    fn addition_is_associative(a in heisenberg(), b in heisenberg(), c in heisenberg()) {
        prop_assert_eq!((a + b) + c, a + (b + c));
    }

    /// Scaling distributes over addition.
    #[test]
    fn scaling_distributes(a in heisenberg(), b in heisenberg(), factor in -5_i64..=5) {
        prop_assert_eq!((a + b).scale(factor), a.scale(factor) + b.scale(factor));
    }

    /// The area never exceeds the full rectangle, so orientation stays in
    /// `[-1, 1]`.
    #[test]
    fn orientation_is_bounded(history in history()) {
        let element = history.heisenberg();

        prop_assert!(element.twice_area.abs() <= element.credits * element.debits);
        prop_assert!((-1.0..=1.0).contains(&element.orientation()));
    }

    /// Reversing a history reverses its orientation and keeps its ledger.
    #[test]
    fn reversal_flips_the_area(history in history()) {
        let reversed: History<i64> = history.steps().iter().rev().copied().collect();
        let (forward, backward) = (history.heisenberg(), reversed.heisenberg());

        prop_assert_eq!(forward.ledger(), backward.ledger());
        prop_assert_eq!(forward.twice_area, -backward.twice_area);
    }

    /// The pleccative constructor is the cancelling pair, first step first.
    #[test]
    fn pleccative_is_the_cancelling_pair(size in step()) {
        prop_assert_eq!(Heisenberg::pleccative(size), Heisenberg::from(size) + Heisenberg::from(-size));
    }
}

/// The two orders of `5` and `-5` are told apart by the sign of the area.
#[test]
fn order_shows_in_the_area() {
    let up_first = Heisenberg::from(5) + Heisenberg::from(-5);
    let down_first = Heisenberg::from(-5) + Heisenberg::from(5);

    assert_eq!(up_first.twice_area, 25);
    assert_eq!(down_first.twice_area, -25);
}

/// Pleccatives do not add by size: `+p5 + +p5` sits at orientation ½.
#[test]
fn pleccatives_do_not_add_by_size() {
    let twice = Heisenberg::pleccative(5) + Heisenberg::pleccative(5);

    assert_eq!(twice.pleccative_count(), 10);
    assert!((twice.orientation() - 0.5).abs() < f64::EPSILON);
    assert_ne!(twice, Heisenberg::pleccative(10));
}
