//! Complex pleccatives: the fold over the complex plane.

use core::fmt;
use core::ops::{Add, Mul, Neg, Sub};

use num_complex::Complex64;

/// A complex value plus a complex pleccative.
///
/// The fold's rule only uses lengths, so it carries over to the plane: the
/// pairs that cancel when `w` is added to `z` become half the length wasted
/// by not pointing the same way, pointing along `z`.
///
/// ```text
/// κ(z, w) = (z / |z|) · ½(|z| + |w| − |z + w|)
/// ```
///
/// On the real line this is exactly [`Fold`](crate::Fold). The magnitude is
/// the Gromov product of metric geometry. The pleccative part is a second
/// complex plane, not the imaginary axis: `3 + 4i` built as the sum `3 + 4i`
/// walks 7 to get 5 away and carries `p1`, while the number `3 + 4i` given
/// directly carries none.
///
/// The complex fold is a weaker loop than the real one: the left
/// alternative law still holds, the right alternative law does not.
///
/// # Examples
///
/// ```
/// use num_complex::Complex64;
/// use pleccative::ComplexFold;
///
/// let sum = ComplexFold::from(Complex64::new(3.0, 0.0)) + ComplexFold::from(Complex64::new(0.0, 4.0));
/// assert_eq!(sum.value, Complex64::new(3.0, 4.0));
/// assert!((sum.pleccative - Complex64::new(1.0, 0.0)).norm() < 1e-12);
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ComplexFold {
    /// The complex number this element nets to.
    pub value: Complex64,
    /// The complex pleccative: its length counts cancelled pairs, its
    /// direction is the direction of the operand that came first.
    pub pleccative: Complex64,
}

/// Losses smaller than this fraction of the operands' total length are
/// rounding error and are dropped, so that collinear sums stay exact.
const RELATIVE_TOLERANCE: f64 = 1e-12;

impl ComplexFold {
    /// Creates an element from its value and pleccative.
    #[must_use]
    pub const fn new(value: Complex64, pleccative: Complex64) -> Self {
        Self { value, pleccative }
    }

    /// A complex number with no pleccative.
    #[must_use]
    pub const fn from_value(value: Complex64) -> Self {
        Self::new(value, Complex64::new(0.0, 0.0))
    }

    /// Multiplies by an ordinary complex number.
    #[must_use]
    pub fn scale(self, factor: Complex64) -> Self {
        Self::new(factor * self.value, factor * self.pleccative)
    }
}

/// Half the triangle-inequality shortfall of `lhs + rhs`, pointing along
/// `lhs`.
fn cancellation(lhs: Complex64, rhs: Complex64) -> Complex64 {
    let (left, right) = (lhs.norm(), rhs.norm());
    let lost = (left + right - (lhs + rhs).norm()) / 2.0;

    if left <= 0.0 || lost <= RELATIVE_TOLERANCE * (left + right) {
        return Complex64::new(0.0, 0.0);
    }

    lhs / left * lost
}

impl From<Complex64> for ComplexFold {
    fn from(value: Complex64) -> Self {
        Self::from_value(value)
    }
}

impl From<f64> for ComplexFold {
    fn from(value: f64) -> Self {
        Self::from_value(Complex64::new(value, 0.0))
    }
}

impl Add for ComplexFold {
    type Output = Self;

    /// The fold rule over the plane; not associative.
    fn add(self, rhs: Self) -> Self {
        Self::new(
            self.value + rhs.value,
            self.pleccative + rhs.pleccative + cancellation(self.value, rhs.value),
        )
    }
}

impl Neg for ComplexFold {
    type Output = Self;

    /// Flips the value and the pleccative.
    fn neg(self) -> Self {
        Self::new(-self.value, -self.pleccative)
    }
}

impl Sub for ComplexFold {
    type Output = Self;

    /// Adds the negation.
    fn sub(self, rhs: Self) -> Self {
        self + -rhs
    }
}

impl Mul for ComplexFold {
    type Output = Self;

    /// The dual-number product; pleccatives are nilpotent.
    fn mul(self, rhs: Self) -> Self {
        Self::new(
            self.value * rhs.value,
            self.value * rhs.pleccative + self.pleccative * rhs.value,
        )
    }
}

impl fmt::Display for ComplexFold {
    /// Writes `value + p(pleccative)`, leaving out a zero pleccative.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.pleccative.norm() <= 0.0 {
            return write!(f, "{}", self.value);
        }

        write!(f, "{} + p({})", self.value, self.pleccative)
    }
}
