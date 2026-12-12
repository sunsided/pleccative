//! The models agree on everything except what each one chose to forget.

use proptest::prelude::*;

use crate::strategies::history;

proptest! {
    /// All models net to the same ordinary value.
    #[test]
    fn values_agree(history in history()) {
        let value: i64 = history.steps().iter().sum();

        prop_assert_eq!(history.ledger().value(), value);
        prop_assert_eq!(history.heisenberg().value(), value);
        prop_assert_eq!(history.fold_left().value, value);
        prop_assert_eq!(history.fold_right().value, value);
    }

    /// Heisenberg forgets down to the ledger.
    #[test]
    fn heisenberg_refines_the_ledger(history in history()) {
        prop_assert_eq!(history.heisenberg().ledger(), history.ledger());
    }

    /// A fold's pleccative never exceeds the number of pairs that cancelled.
    #[test]
    fn fold_pleccative_is_bounded_by_the_ledger(history in history()) {
        let pairs = history.ledger().pleccative_count();

        prop_assert!(history.fold_left().pleccative.abs() <= pairs);
        prop_assert!(history.fold_right().pleccative.abs() <= pairs);
    }
}
