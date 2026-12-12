//! The number types pleccative arithmetic runs on.

use core::fmt::{Debug, Display};
use core::ops::{Add, Mul, Neg, Sub};

/// A signed number type that the pleccative models can be built over.
///
/// Implemented for every signed primitive integer and for [`f32`] and
/// [`f64`]. With integers every operation in this crate is exact, because
/// counting cancelled pairs never needs division.
pub trait Scalar:
    Copy
    + PartialOrd
    + Debug
    + Display
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Neg<Output = Self>
{
    /// The additive identity.
    const ZERO: Self;

    /// The absolute value.
    ///
    /// For integers this overflows on the minimum value, like the
    /// type's own `abs`.
    #[must_use]
    fn magnitude(self) -> Self;

    /// Converts to [`f64`], rounding when the value has no exact
    /// [`f64`] representation.
    #[must_use]
    fn to_f64(self) -> f64;

    /// The smaller of `self` and `other`; `self` when they compare equal or
    /// are unordered (a NaN).
    #[must_use]
    fn min_of(self, other: Self) -> Self {
        if other < self { other } else { self }
    }

    /// Whether the value is strictly greater than zero.
    #[must_use]
    fn is_above_zero(self) -> bool {
        self > Self::ZERO
    }

    /// Whether the value is strictly less than zero.
    #[must_use]
    fn is_below_zero(self) -> bool {
        self < Self::ZERO
    }

    /// Whether `self` and `other` lie strictly on opposite sides of zero.
    #[must_use]
    fn has_opposite_sign_to(self, other: Self) -> bool {
        (self.is_above_zero() && other.is_below_zero())
            || (self.is_below_zero() && other.is_above_zero())
    }
}

/// Implements [`Scalar`] for types that convert to [`f64`] without loss.
macro_rules! lossless_scalar {
    ($($ty:ty => $zero:expr),* $(,)?) => {$(
        impl Scalar for $ty {
            const ZERO: Self = $zero;

            fn magnitude(self) -> Self {
                self.abs()
            }

            fn to_f64(self) -> f64 {
                f64::from(self)
            }
        }
    )*};
}

/// Implements [`Scalar`] for integer types wider than an [`f64`] mantissa.
macro_rules! lossy_scalar {
    ($($ty:ty),* $(,)?) => {$(
        impl Scalar for $ty {
            const ZERO: Self = 0;

            fn magnitude(self) -> Self {
                self.abs()
            }

            #[expect(
                clippy::cast_precision_loss,
                reason = "documented as rounding; only used for the orientation ratio"
            )]
            fn to_f64(self) -> f64 {
                self as f64
            }
        }
    )*};
}

lossless_scalar!(i8 => 0, i16 => 0, i32 => 0, f32 => 0.0, f64 => 0.0);
lossy_scalar!(i64, i128, isize);
