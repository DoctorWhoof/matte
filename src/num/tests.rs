use super::*;

#[test]
fn test_unsigned_rounding() {
    // basic rounding
    assert_eq!(u32::from_f32(3.4), 3);
    assert_eq!(u32::from_f32(3.6), 4);
    assert_eq!(u32::from_f32(4.0), 4);

    assert_eq!(u32::from_f32(2.5), 3);
    assert_eq!(u32::from_f32(3.5), 4);
    assert_eq!(u32::from_f32(4.5), 5);
    assert_eq!(u32::from_f32(5.5), 6);

    // negative values get clamped to 0
    assert_eq!(u32::from_f32(-1.5), 0);
    assert_eq!(u32::from_f32(-0.1), 0);

    // edge cases
    assert_eq!(u16::from_f32(0.4), 0);
    assert_eq!(u16::from_f32(0.5), 1);
    assert_eq!(u16::from_f32(1.5), 2);
}

#[test]
fn test_signed_rounding() {
    // basic rounding
    assert_eq!(i32::from_f32(3.4), 3);
    assert_eq!(i32::from_f32(3.6), 4);
    assert_eq!(i32::from_f32(-3.4), -3);
    assert_eq!(i32::from_f32(-3.6), -4);

    assert_eq!(i32::from_f32(2.5), 3);
    assert_eq!(i32::from_f32(3.5), 4);
    assert_eq!(i32::from_f32(4.5), 5);
    assert_eq!(i32::from_f32(5.5), 6);
    assert_eq!(i32::from_f32(-2.5), -2);
    assert_eq!(i32::from_f32(-3.5), -3);
    assert_eq!(i32::from_f32(-4.5), -4);
    assert_eq!(i32::from_f32(-5.5), -5);

    // edge cases
    assert_eq!(i16::from_f32(0.4), 0);
    assert_eq!(i16::from_f32(0.5), 1);
    assert_eq!(i16::from_f32(1.5), 2);
    assert_eq!(i16::from_f32(-0.4), 0);
    assert_eq!(i16::from_f32(-0.5), 0);
    assert_eq!(i16::from_f32(-1.5), -1);
    assert_eq!(i32::from_f32(0.49999997), 0);
    assert_eq!(i32::from_f32(8388609.0), 8388609);
}

#[test]
fn test_float_passthrough() {
    // Float types should pass through unchanged
    assert_eq!(f32::from_f32(3.7), 3.7);
    assert_eq!(f32::from_f32(-2.3), -2.3);
    assert_eq!(f64::from_f32(1.5), 1.5);
}

#[test]
fn test_to_f32_conversion() {
    assert_eq!(42u32.to_f32(), 42.0);
    assert_eq!((-17i32).to_f32(), -17.0);
    assert_eq!(3.14f32.to_f32(), 3.14);
}

#[test]
fn test_rounding_follows_position() {
    for value in [-2.5, -1.5, -0.5, 0.5, 1.5, 2.5, 3.49, 3.51] {
        for offset in [-3, -1, 1, 2, 7] {
            assert_eq!(
                i32::from_f32(value + offset as f32),
                i32::from_f32(value) + offset
            );
        }
    }
}

#[test]
fn test_float_unary_negation() {
    // Test that Float trait supports unary negation
    fn negate_float<T: Float>(value: T) -> T {
        -value
    }

    // Test with f32
    assert_eq!(negate_float(3.14f32), -3.14f32);
    assert_eq!(negate_float(-2.5f32), 2.5f32);
    assert_eq!(negate_float(0.0f32), -0.0f32);

    // Test with f64
    assert_eq!(negate_float(2.71828f64), -2.71828f64);
    assert_eq!(negate_float(-1.414f64), 1.414f64);
    assert_eq!(negate_float(0.0f64), -0.0f64);

    // Test in generic context with other Num operations
    fn compute_with_negation<T: Float>(x: T, y: T) -> T {
        let neg_x = -x;
        let neg_y = -y;
        neg_x + neg_y + T::ONE
    }

    assert_eq!(compute_with_negation(2.0f32, 3.0f32), -4.0f32);
    assert_eq!(compute_with_negation(1.5f64, 2.5f64), -3.0f64);
}

#[test]
fn test_float_mathematical_functions() {
    // Test floor - rounds down
    assert_eq!(3.7f32.floor(), 3.0);
    assert_eq!((-3.7f32).floor(), -4.0);
    assert_eq!(5.0f64.floor(), 5.0); // Already integer

    // Test ceil - rounds up
    assert_eq!(3.2f32.ceil(), 4.0);
    assert_eq!((-3.2f64).ceil(), -3.0);
    assert_eq!(5.0f32.ceil(), 5.0); // Already integer

    // Test round - rounds to nearest (0.5 rounds away from zero)
    assert_eq!(3.4f32.round(), 3.0);
    assert_eq!(3.5f32.round(), 4.0);
    assert_eq!((-3.5f64).round(), -4.0);

    // Test in generic context
    fn test_generic_math<T: Float>(x: T) -> (T, T, T) {
        (x.floor(), x.ceil(), x.round())
    }

    let (f, c, r) = test_generic_math(3.7f32);
    assert_eq!(f, 3.0);
    assert_eq!(c, 4.0);
    assert_eq!(r, 4.0);
}

#[test]
fn test_saturation() {
    // Out-of-range values clamp to the type's limits, NaN becomes 0
    assert_eq!(u8::from_f32(300.0), u8::MAX);
    assert_eq!(i8::from_f32(-300.0), i8::MIN);
    assert_eq!(i16::from_f32(f32::INFINITY), i16::MAX);
    assert_eq!(u32::from_f32(f32::NAN), 0);
    assert_eq!(i32::from_f32(f32::NAN), 0);
}
