//! The fold is a class-2 loop: alternative, not associative.

use pleccative::Fold;
use proptest::prelude::*;

use crate::strategies::fold;

proptest! {
    /// Both one-sided inverses really are inverses.
    #[test]
    fn inverses_cancel(x in fold()) {
        let zero = Fold::from(0);

        prop_assert_eq!(x.left_inverse() + x, zero);
        prop_assert_eq!(x + x.right_inverse(), zero);
    }

    /// `x + (x + y) = (x + x) + y`.
    #[test]
    fn left_alternative(x in fold(), y in fold()) {
        prop_assert_eq!(x + (x + y), (x + x) + y);
    }

    /// `(y + x) + x = y + (x + x)`.
    #[test]
    fn right_alternative(x in fold(), y in fold()) {
        prop_assert_eq!((y + x) + x, y + (x + x));
    }

    /// Pure pleccatives commute and associate with everything.
    #[test]
    fn pleccatives_are_central(size in -50_i64..=50, x in fold(), y in fold()) {
        let c = Fold::pleccative(size);

        prop_assert_eq!(c + x, x + c);
        prop_assert_eq!((c + x) + y, c + (x + y));
        prop_assert_eq!((x + c) + y, x + (c + y));
        prop_assert_eq!((x + y) + c, x + (y + c));
    }

    /// The dual-number product distributes over the fold on both sides.
    #[test]
    fn product_distributes(x in fold(), a in fold(), b in fold()) {
        prop_assert_eq!(x * (a + b), x * a + x * b);
        prop_assert_eq!((a + b) * x, a * x + b * x);
    }

    /// Negation is an automorphism.
    #[test]
    fn negation_is_an_automorphism(x in fold(), y in fold()) {
        prop_assert_eq!(-(x + y), -x + -y);
    }
}

/// The rule as stated.
#[test]
fn the_rule() {
    assert_eq!(Fold::from(5) + Fold::from(-5), Fold::pleccative(5));
    assert_eq!(Fold::from(-5) + Fold::from(5), Fold::pleccative(-5));
}

/// The smallest associativity failure.
#[test]
fn not_associative() {
    let (a, b, c) = (Fold::from(5), Fold::from(-5), Fold::from(5));

    assert_eq!((a + b) + c, Fold::new(5, 5));
    assert_eq!(a + (b + c), Fold::new(5, -5));
}

/// Left and right inverses differ.
#[test]
fn inverses_differ() {
    let five = Fold::from(5);

    assert_eq!(five.left_inverse(), Fold::new(-5, 5));
    assert_eq!(five.right_inverse(), Fold::new(-5, -5));
}

/// The flexible law fails, which rules out Bol and Moufang loops.
#[test]
fn not_flexible() {
    let (x, y) = (Fold::from(-2), Fold::from(1));

    assert_ne!(x + (y + x), (x + y) + x);
}

/// Pleccatives are nilpotent under the product.
#[test]
fn pleccatives_square_to_zero() {
    assert_eq!(Fold::pleccative(5) * Fold::pleccative(5), Fold::from(0));
}
