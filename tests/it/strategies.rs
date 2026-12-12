//! Shared proptest strategies, kept small enough that products never
//! overflow an `i64`.

use pleccative::{Fold, Heisenberg, History, Ledger};
use proptest::prelude::*;

/// A single signed step.
pub fn step() -> impl Strategy<Value = i64> {
    -50_i64..=50
}

/// A history of up to eight steps.
pub fn history() -> impl Strategy<Value = History<i64>> {
    prop::collection::vec(step(), 0..8).prop_map(History::from)
}

/// Any fold element: a value with an arbitrary signed pleccative.
pub fn fold() -> impl Strategy<Value = Fold<i64>> {
    (step(), step()).prop_map(|(value, pleccative)| Fold::new(value, pleccative))
}

/// Any ledger with non-negative columns.
pub fn ledger() -> impl Strategy<Value = Ledger<i64>> {
    (0_i64..=50, 0_i64..=50).prop_map(|(credits, debits)| Ledger::new(credits, debits))
}

/// Any Heisenberg element reachable from a history.
pub fn heisenberg() -> impl Strategy<Value = Heisenberg<i64>> {
    history().prop_map(|history| history.heisenberg())
}
