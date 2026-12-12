//! Shared text form for values that carry a pleccative part.

use core::fmt;

use crate::Scalar;

/// How the sign of a pleccative part is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PleccativeSign {
    /// The pleccative is signed: `+p5` and `-p5` differ.
    Signed,
    /// The pleccative has no sign: it is always shown as `p5`.
    Unsigned,
}

/// Writes `value`, followed by its pleccative part if there is one.
///
/// Produces `3`, `+p5`, `-p5`, `p5`, `3 + p5` or `-3 - p5`, so that the text
/// reads as the sum it stands for.
pub(crate) fn write_with_pleccative<T: Scalar>(
    f: &mut fmt::Formatter<'_>,
    value: T,
    pleccative: T,
    sign: PleccativeSign,
) -> fmt::Result {
    let size = pleccative.magnitude();
    let negative = sign == PleccativeSign::Signed && pleccative.is_below_zero();

    if !size.is_above_zero() {
        return write!(f, "{value}");
    }

    let has_value = value.is_above_zero() || value.is_below_zero();
    match (has_value, sign, negative) {
        (false, PleccativeSign::Unsigned, _) => write!(f, "p{size}"),
        (false, PleccativeSign::Signed, false) => write!(f, "+p{size}"),
        (false, PleccativeSign::Signed, true) => write!(f, "-p{size}"),
        (true, _, false) => write!(f, "{value} + p{size}"),
        (true, _, true) => write!(f, "{value} - p{size}"),
    }
}
