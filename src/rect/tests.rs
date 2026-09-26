use super::*;

#[test]
fn test_integer_conversion_rounds_edges() {
    let rect = Rect::<i32>::from_f32(Rect::new(0.4, 0.6, 10.4, 10.0));
    assert_eq!((rect.x, rect.y, rect.w, rect.h), (0, 1, 11, 10));
}

#[test]
fn test_float_conversion_is_exact() {
    let rect = Rect::<f32>::from_f32(Rect::new(0.1, 0.2, 10.3, 20.7));
    assert_eq!((rect.x, rect.y, rect.w, rect.h), (0.1, 0.2, 10.3, 20.7));
}

#[test]
fn test_conversions_agree() {
    let source = Rect::new(11.5, -0.5, 10.0, 10.0);
    let from_f32 = Rect::<i32>::from_f32(source);
    let from: Rect<i32> = source.into();
    let to_i16 = source.to_i16();
    assert_eq!((from_f32.x, from_f32.y), (12, 0));
    assert_eq!((from.x, from.y), (12, 0));
    assert_eq!((to_i16.x, to_i16.y), (12, 0));
}
