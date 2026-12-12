//! The Heisenberg monoid: credits, debits and the signed area of the history.

use core::fmt;
use core::iter::Sum;
use core::ops::{Add, Mul, Neg, Sub};

use crate::format::{PleccativeSign, write_with_pleccative};
use crate::{Ledger, Scalar};

/// Credits, debits and the signed area swept by the order they came in.
///
/// Draw a history as a staircase: each positive step moves right, each
/// negative step moves up. The straight chord from start to end and the
/// staircase enclose an area; steps below the chord count positive, above it
/// negative. That signed area is what remembers *which side came first*,
/// while addition stays associative:
///
/// ```text
/// (a, b, w) + (c, d, v) = (a + c, b + d, w + v + (a·d − b·c))
/// ```
///
/// The third coordinate is stored doubled ([`Heisenberg::twice_area`]) so
/// that integer histories stay exact.
///
/// `5 + -5` and `-5 + 5` both have five cancelled pairs, with orientation
/// `+1` and `-1`: these are the `+p5` and `-p5` of the original rule. The
/// price is that orientation is continuous, between `-1` and `+1`, and
/// pleccatives no longer add by size: `+p5 + +p5` has ten pairs at
/// orientation `½`, not `+p10`.
///
/// Credits and debits only ever grow, so this is a monoid, not a group:
/// `x - x` is not zero. It is the positive part of the Heisenberg group,
/// and its third coordinate is the Lévy area of the history.
///
/// # Examples
///
/// ```
/// use pleccative::Heisenberg;
///
/// let a = Heisenberg::from(5) + Heisenberg::from(-5);
/// let b = Heisenberg::from(-5) + Heisenberg::from(5);
/// assert_eq!(a.ledger(), b.ledger());
/// assert_eq!((a.orientation(), b.orientation()), (1.0, -1.0));
///
/// // Brackets never matter.
/// let (x, y, z) = (Heisenberg::from(3), Heisenberg::from(-2), Heisenberg::pleccative(4));
/// assert_eq!((x + y) + z, x + (y + z));
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Heisenberg<T> {
    /// Total of all positive steps. Never negative when built through this
    /// crate's constructors and operators.
    pub credits: T,
    /// Total of all negative steps, as a magnitude. Never negative when built
    /// through this crate's constructors and operators.
    pub debits: T,
    /// Twice the signed area between the staircase of the history and its
    /// chord. Its magnitude is at most `credits · debits`.
    pub twice_area: T,
}

impl<T: Scalar> Heisenberg<T> {
    /// Creates an element from raw coordinates.
    ///
    /// Elements reachable from histories have non-negative columns and
    /// `|twice_area| <= credits · debits`; other values are accepted but do
    /// not correspond to any history.
    #[must_use]
    pub const fn new(credits: T, debits: T, twice_area: T) -> Self {
        Self {
            credits,
            debits,
            twice_area,
        }
    }

    /// A single step of an ordinary number; it sweeps no area.
    #[must_use]
    pub fn from_value(value: T) -> Self {
        let Ledger { credits, debits } = Ledger::from_value(value);

        Self::new(credits, debits, T::ZERO)
    }

    /// The pleccative of the rule as stated: `+p|size|` is `|size|` followed
    /// by `-|size|` when `size` is positive, and `-p|size|` is the reverse
    /// order when `size` is negative.
    #[must_use]
    pub fn pleccative(size: T) -> Self {
        let up = Self::from_value(size.magnitude());
        let down = Self::from_value(-size.magnitude());

        if size.is_below_zero() {
            down + up
        } else {
            up + down
        }
    }

    /// The ordinary number this element nets to: credits minus debits.
    #[must_use]
    pub fn value(self) -> T {
        self.credits - self.debits
    }

    /// How many pairs cancelled: the smaller column.
    #[must_use]
    pub fn pleccative_count(self) -> T {
        self.credits.min_of(self.debits)
    }

    /// The signed area itself, `twice_area / 2`, as an [`f64`].
    #[must_use]
    pub fn area(self) -> f64 {
        self.twice_area.to_f64() / 2.0
    }

    /// Where the history sits between "all positives first" (`+1`) and "all
    /// negatives first" (`-1`): `twice_area / (credits · debits)`.
    ///
    /// Zero when nothing cancelled.
    #[must_use]
    pub fn orientation(self) -> f64 {
        let span = (self.credits * self.debits).to_f64();
        if span == 0.0 {
            return 0.0;
        }

        self.twice_area.to_f64() / span
    }

    /// Forgets the area, keeping credits and debits.
    #[must_use]
    pub fn ledger(self) -> Ledger<T> {
        Ledger::new(self.credits, self.debits)
    }

    /// Stretches the history by `factor`: every step is multiplied by it.
    ///
    /// Areas grow with the square of the factor. A negative factor also
    /// swaps the two axes, which reverses the orientation. Note that
    /// `x.scale(2)` is in general not `x + x`, which has its own area.
    #[must_use]
    pub fn scale(self, factor: T) -> Self {
        if factor.is_below_zero() {
            return (-self).scale(-factor);
        }

        Self::new(
            factor * self.credits,
            factor * self.debits,
            factor * factor * self.twice_area,
        )
    }
}

impl<T: Scalar> From<T> for Heisenberg<T> {
    fn from(value: T) -> Self {
        Self::from_value(value)
    }
}

impl<T: Scalar> From<Heisenberg<T>> for Ledger<T> {
    fn from(element: Heisenberg<T>) -> Self {
        element.ledger()
    }
}

impl<T: Scalar> Add for Heisenberg<T> {
    type Output = Self;

    /// Concatenates two histories: columns add, and the area gains the
    /// rectangle term `a·d − b·c`.
    fn add(self, rhs: Self) -> Self {
        let swept = self.credits * rhs.debits - self.debits * rhs.credits;

        Self::new(
            self.credits + rhs.credits,
            self.debits + rhs.debits,
            self.twice_area + rhs.twice_area + swept,
        )
    }
}

impl<T: Scalar> Neg for Heisenberg<T> {
    type Output = Self;

    /// Flips the sign of every step: the axes swap and the area reverses.
    fn neg(self) -> Self {
        Self::new(self.debits, self.credits, -self.twice_area)
    }
}

impl<T: Scalar> Sub for Heisenberg<T> {
    type Output = Self;

    /// Adds the negation; `x - x` is a pleccative, not zero.
    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl<T: Scalar> Mul<T> for Heisenberg<T> {
    type Output = Self;

    /// Same as [`Heisenberg::scale`].
    fn mul(self, factor: T) -> Self {
        self.scale(factor)
    }
}

impl<T: Scalar> Sum for Heisenberg<T> {
    fn sum<I: Iterator<Item = Self>>(iter: I) -> Self {
        iter.fold(Self::from_value(T::ZERO), Add::add)
    }
}

impl<T: Scalar> fmt::Display for Heisenberg<T> {
    /// Writes the value and pleccative, then the orientation when anything
    /// cancelled, such as `4 + p5 @ -0.333`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let count = self.pleccative_count();
        write_with_pleccative(f, self.value(), count, PleccativeSign::Unsigned)?;

        if count.is_above_zero() {
            write!(f, " @ {:+.3}", self.orientation())?;
        }

        Ok(())
    }
}
