//! Histories: every step kept, evaluated into any of the models.

use alloc::vec::Vec;

use crate::{Fold, Heisenberg, Ledger, Scalar};

/// An ordered list of signed steps, the complete record that every model
/// summarises.
///
/// The ledger and Heisenberg results do not depend on bracketing, so
/// there is one of each. The fold does, so a history offers the two
/// extreme bracketings.
///
/// # Examples
///
/// ```
/// use pleccative::History;
///
/// let history: History<i64> = [5, -5, 5].into_iter().collect();
///
/// assert_eq!(history.fold_left().to_string(), "5 + p5");
/// assert_eq!(history.fold_right().to_string(), "5 - p5");
/// assert_eq!(history.ledger().to_string(), "5 + p5");
/// assert_eq!(history.heisenberg().orientation(), 0.0);
/// ```
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct History<T> {
    /// The steps in the order they happened.
    steps: Vec<T>,
}

impl<T: Scalar> History<T> {
    /// An empty history.
    #[must_use]
    pub const fn new() -> Self {
        Self { steps: Vec::new() }
    }

    /// Appends a step.
    pub fn push(&mut self, step: T) {
        self.steps.push(step);
    }

    /// The steps in the order they happened.
    #[must_use]
    pub fn steps(&self) -> &[T] {
        &self.steps
    }

    /// The fold of `((s₁ + s₂) + s₃) + …`, starting from zero.
    #[must_use]
    pub fn fold_left(&self) -> Fold<T> {
        self.steps
            .iter()
            .fold(Fold::from_value(T::ZERO), |total, &step| {
                total + Fold::from_value(step)
            })
    }

    /// The fold of `s₁ + (s₂ + (s₃ + …))`, ending at zero.
    #[must_use]
    pub fn fold_right(&self) -> Fold<T> {
        self.steps
            .iter()
            .rev()
            .fold(Fold::from_value(T::ZERO), |total, &step| {
                Fold::from_value(step) + total
            })
    }

    /// Credits and debits of the whole history.
    #[must_use]
    pub fn ledger(&self) -> Ledger<T> {
        self.steps
            .iter()
            .map(|&step| Ledger::from_value(step))
            .sum()
    }

    /// Credits, debits and signed area of the whole history.
    #[must_use]
    pub fn heisenberg(&self) -> Heisenberg<T> {
        self.steps
            .iter()
            .map(|&step| Heisenberg::from_value(step))
            .sum()
    }
}

impl<T> FromIterator<T> for History<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        Self {
            steps: iter.into_iter().collect(),
        }
    }
}

impl<T> Extend<T> for History<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        self.steps.extend(iter);
    }
}

impl<T> From<Vec<T>> for History<T> {
    fn from(steps: Vec<T>) -> Self {
        Self { steps }
    }
}
