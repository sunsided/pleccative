//! The ledger: credits and debits that are never netted against each other.

use core::fmt;
use core::iter::Sum;
use core::ops::{Add, Mul, Neg, Sub};

use crate::Scalar;
use crate::format::{PleccativeSign, write_with_pleccative};

/// A pair of credits and debits kept in separate columns.
///
/// Adding never cancels: `5 + -5` is five credits and five debits, which has
/// value zero and five cancelled pairs, written `p5`. The order of the steps
/// is forgotten, so `+p5` and `-p5` are the same thing.
///
/// Algebraically this is the split-complex numbers `R[e]/(e² - 1)`, with
/// `e` a minus sign that refuses to simplify: addition is componentwise and
/// multiplication is `(a, b)·(c, d) = (ac + bd, ad + bc)`. It is a
/// commutative ring. The pleccatives are the multiples of `1 + e`, which is
/// exactly what [`Ledger::value`] maps to zero.
///
/// Two ledgers are equal when both columns are equal, so `p5 != 0`.
///
/// # Examples
///
/// ```
/// use pleccative::Ledger;
///
/// let x = Ledger::from(7) + Ledger::from(-5);
/// assert_eq!(x.value(), 2);
/// assert_eq!(x.pleccative_count(), 5);
/// assert_eq!(x.to_string(), "2 + p5");
///
/// // Pleccatives multiply: p2 · p3 = p12.
/// assert_eq!(Ledger::pleccative(2) * Ledger::pleccative(3), Ledger::pleccative(12));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Ledger<T> {
    /// Total of all positive amounts. Never negative when built through this
    /// crate's constructors and operators.
    pub credits: T,
    /// Total of all negative amounts, stored as a magnitude. Never negative
    /// when built through this crate's constructors and operators.
    pub debits: T,
}

impl<T: Scalar> Ledger<T> {
    /// Creates a ledger from raw columns.
    ///
    /// Both columns should be zero or positive; a negative column is
    /// accepted but has no meaning in the model.
    #[must_use]
    pub const fn new(credits: T, debits: T) -> Self {
        Self { credits, debits }
    }

    /// The ledger of a single ordinary number: a credit if it is positive,
    /// a debit if it is negative.
    #[must_use]
    pub fn from_value(value: T) -> Self {
        if value.is_below_zero() {
            Self::new(T::ZERO, -value)
        } else {
            Self::new(value, T::ZERO)
        }
    }

    /// The pure pleccative `p|size|`: `|size|` credits and `|size|` debits.
    ///
    /// The ledger has no orientation, so the sign of `size` is ignored.
    #[must_use]
    pub fn pleccative(size: T) -> Self {
        let size = size.magnitude();

        Self::new(size, size)
    }

    /// The ordinary number this ledger nets to: credits minus debits.
    #[must_use]
    pub fn value(self) -> T {
        self.credits - self.debits
    }

    /// How many pairs cancelled: the smaller column.
    #[must_use]
    pub fn pleccative_count(self) -> T {
        self.credits.min_of(self.debits)
    }

    /// Total absolute amount that went in: credits plus debits.
    ///
    /// Always equals `|value| + 2 · pleccative_count`, whatever the order of the
    /// steps that built the ledger.
    #[must_use]
    pub fn gross(self) -> T {
        self.credits + self.debits
    }
}

impl<T: Scalar> From<T> for Ledger<T> {
    fn from(value: T) -> Self {
        Self::from_value(value)
    }
}

impl<T: Scalar> Add for Ledger<T> {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self::new(self.credits + rhs.credits, self.debits + rhs.debits)
    }
}

impl<T: Scalar> Neg for Ledger<T> {
    type Output = Self;

    /// Swaps credits and debits.
    fn neg(self) -> Self {
        Self::new(self.debits, self.credits)
    }
}

impl<T: Scalar> Sub for Ledger<T> {
    type Output = Self;

    /// Adds the negation: `x - x` is the pleccative of `x`'s gross amount,
    /// not zero.
    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl<T: Scalar> Mul for Ledger<T> {
    type Output = Self;

    /// The split-complex product: credit times credit and debit times debit
    /// are credits, mixed products are debits.
    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.credits * rhs.credits + self.debits * rhs.debits,
            self.credits * rhs.debits + self.debits * rhs.credits,
        )
    }
}

impl<T: Scalar> Sum for Ledger<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::from_value(T::ZERO), Add::add)
    }
}

impl<T: Scalar> fmt::Display for Ledger<T> {
    /// Writes the value and an unsigned pleccative, such as `2 + p5`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_with_pleccative(
            f,
            self.value(),
            self.pleccative_count(),
            PleccativeSign::Unsigned,
        )
    }
}
