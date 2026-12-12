//! The fold: the rule as stated, with a signed pleccative and a
//! non-associative addition.

#[cfg(feature = "complex")]
pub mod complex;

use core::fmt;
use core::ops::{Add, Mul, Neg, Sub};

use crate::Scalar;
use crate::format::{PleccativeSign, write_with_pleccative};

/// An ordinary value plus a signed pleccative.
///
/// Addition follows the original rule literally: when the two operands have
/// opposite signs, the pairs that cancel become a pleccative signed by the
/// *first* operand.
///
/// ```text
/// (r, p) + (s, q) = (r + s, p + q + κ(r, s))
/// κ(r, s) = sgn(r) · min(|r|, |s|)   when r and s have opposite signs, else 0
/// ```
///
/// So `5 + -5 = +p5` and `-5 + 5 = -p5`. The cost is associativity:
/// `(5 + -5) + 5 = 5 + p5` but `5 + (-5 + 5) = 5 - p5`. No associative
/// structure can keep a single signed pleccative with this rule, so the
/// result of a sum depends on how it is bracketed, much like floating-point
/// summation. For that reason `Fold` does not implement
/// [`Sum`](core::iter::Sum); use [`History::fold_left`](crate::History::fold_left)
/// or [`History::fold_right`](crate::History::fold_right) to say which.
///
/// What survives, all proved over the reals:
///
/// - `0` is a two-sided identity and every equation `a + x = b` and
///   `x + a = b` has exactly one solution: this is a *loop*.
/// - The pure pleccatives are central: they commute and associate with
///   everything. Dividing them out leaves the ordinary numbers, which makes
///   the fold a centrally nilpotent loop of class 2.
/// - Both alternative laws hold: `x + (x + y) = (x + x) + y` and
///   `(y + x) + x = y + (x + x)`.
/// - The product `(r, p)·(s, q) = (rs, rq + ps)` distributes over this
///   addition on both sides. In it pleccatives are nilpotent: `p·p = 0`.
///
/// What fails: the flexible law, the inverse properties, and so the Bol and
/// Moufang laws. Left and right inverses differ, see
/// [`Fold::left_inverse`] and [`Fold::right_inverse`].
///
/// # Examples
///
/// ```
/// use pleccative::Fold;
///
/// let five = Fold::from(5);
/// let minus_five = Fold::from(-5);
///
/// assert_eq!((five + minus_five).to_string(), "+p5");
/// assert_eq!((minus_five + five).to_string(), "-p5");
/// assert_eq!(((five + minus_five) + five).to_string(), "5 + p5");
/// assert_eq!((five + (minus_five + five)).to_string(), "5 - p5");
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Fold<T> {
    /// The ordinary number this element nets to.
    pub value: T,
    /// The signed pleccative: positive when the cancelled pairs were met
    /// coming from the positive side.
    pub pleccative: T,
}

impl<T: Scalar> Fold<T> {
    /// Creates an element from its value and signed pleccative.
    #[must_use]
    pub const fn new(value: T, pleccative: T) -> Self {
        Self { value, pleccative }
    }

    /// An ordinary number, with no pleccative.
    #[must_use]
    pub fn from_value(value: T) -> Self {
        Self::new(value, T::ZERO)
    }

    /// A pure pleccative: `+p|size|` for positive `size`, `-p|size|` for
    /// negative `size`.
    #[must_use]
    pub fn pleccative(size: T) -> Self {
        Self::new(T::ZERO, size)
    }

    /// The element `y` with `y + self = 0`.
    ///
    /// Differs from [`Fold::right_inverse`] whenever the value is nonzero:
    /// for `5` it is `-5 + p5`.
    #[must_use]
    pub fn left_inverse(self) -> Self {
        Self::new(-self.value, self.value - self.pleccative)
    }

    /// The element `y` with `self + y = 0`; for `5` it is `-5 - p5`.
    #[must_use]
    pub fn right_inverse(self) -> Self {
        Self::new(-self.value, -self.value - self.pleccative)
    }

    /// Multiplies by an ordinary number. Same as `Fold::from(factor) * self`.
    #[must_use]
    pub fn scale(self, factor: T) -> Self {
        Self::new(factor * self.value, factor * self.pleccative)
    }
}

/// Pairs that cancel when `rhs` is added to `lhs`, signed by `lhs`.
fn cancellation<T: Scalar>(lhs: T, rhs: T) -> T {
    if !lhs.has_opposite_sign_to(rhs) {
        return T::ZERO;
    }

    let pairs = lhs.magnitude().min_of(rhs.magnitude());
    if lhs.is_above_zero() { pairs } else { -pairs }
}

impl<T: Scalar> From<T> for Fold<T> {
    fn from(value: T) -> Self {
        Self::from_value(value)
    }
}

impl<T: Scalar> Add for Fold<T> {
    type Output = Self;

    /// The rule as stated; not associative, see [`Fold`].
    fn add(self, rhs: Self) -> Self {
        Self::new(
            self.value + rhs.value,
            self.pleccative + rhs.pleccative + cancellation(self.value, rhs.value),
        )
    }
}

impl<T: Scalar> Neg for Fold<T> {
    type Output = Self;

    /// Flips both the value and the pleccative. This is an automorphism of
    /// the loop but not an inverse: `x + -x` is a pleccative.
    fn neg(self) -> Self {
        Self::new(-self.value, -self.pleccative)
    }
}

impl<T: Scalar> Sub for Fold<T> {
    type Output = Self;

    /// Adds the negation, so `5 - 5 = +p5`.
    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl<T: Scalar> Mul for Fold<T> {
    type Output = Self;

    /// The dual-number product, the only one of the form
    /// `(rs, rq + ps + c·pq)` that distributes over the fold's addition.
    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.value * rhs.value,
            self.value * rhs.pleccative + self.pleccative * rhs.value,
        )
    }
}

impl<T: Scalar> fmt::Display for Fold<T> {
    /// Writes the value and signed pleccative, such as `5 - p5` or `+p5`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write_with_pleccative(f, self.value, self.pleccative, PleccativeSign::Signed)
    }
}
