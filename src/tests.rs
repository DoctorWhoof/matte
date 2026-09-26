use super::*;
use Align::*;
use Edge::*;

#[test]
fn test_gaps_stay_equal_when_rounding() {
    let mut root = Frame::<i32>::new(Rect::new(0, 0, 110, 50));
    root.set_scale(1.5);
    let mut columns = vec![];
    for _ in 0..3 {
        root.push_edge(Left, 19, |column| columns.push(column.rect()));
    }
    let gaps: Vec<i32> = columns
        .windows(2)
        .map(|pair| pair[1].x - pair[0].right())
        .collect();
    assert_eq!(gaps, [6, 6]);
}

#[test]
fn test_rounded_row_ends_at_the_edge() {
    let mut root = Frame::<f32>::new(Rect::new(0.0, 0.0, 109.0, 50.0));
    let width = root.divide_width(4);
    let mut columns: Vec<Rect<i32>> = vec![];
    for _ in 0..4 {
        root.push_edge(Left, width, |column| columns.push(column.rect().into()));
    }
    assert_eq!(columns.len(), 4);
    assert_eq!(columns[3].right(), 105);
}

#[test]
fn test_centering_ignores_frame_position() {
    let centered_x = |root_x: i32| {
        let mut root = Frame::<i32>::new(Rect::new(root_x, 0, 100, 50));
        let mut x = 0;
        root.push_size(TopCenter, 11, 10, |child| x = child.rect().x - root_x);
        x
    };
    assert_eq!(centered_x(0), centered_x(1));
}

#[test]
fn test_child_padding_is_the_margin() {
    let mut root = Frame::<f32>::new(Rect::new(0.0, 0.0, 200.0, 100.0));
    root.set_gap(0.0);
    let mut padding = 0.0;
    root.push_edge(Left, 50.0, |child| {
        padding = child.cursor().x - child.rect().x
    });
    assert_eq!(padding, root.get_margin());
}

#[test]
fn test_padding_scales_for_root_and_children() {
    let mut root = Frame::<f32>::new(Rect::new(0.0, 0.0, 200.0, 100.0));
    root.set_scale(2.0);
    let root_padding = root.cursor().x - root.rect().x;
    let mut child_padding = 0.0;
    root.push_edge(Left, 40.0, |child| {
        child_padding = child.cursor().x - child.rect().x
    });
    assert_eq!(root_padding, 8.0);
    assert_eq!(child_padding, 8.0);
}

#[test]
fn test_single_column_respects_scale() {
    let mut root = Frame::<f32>::new(Rect::new(0.0, 0.0, 200.0, 100.0));
    root.set_scale(2.0);
    assert_eq!(root.divide_height(1), 42.0);
    let width = root.divide_width(1);
    assert_eq!(width, 92.0);
    let mut placed = 0;
    root.push_edge(Left, width, |_| placed += 1);
    assert_eq!(placed, 1);
}

#[test]
fn test_divided_width_fills_scaled_row() {
    let mut root = Frame::<i32>::new(Rect::new(0, 0, 110, 50));
    root.set_scale(1.1);
    let width = root.divide_width(2);
    assert_eq!(width, 44);
    let mut placed = 0;
    for _ in 0..2 {
        root.push_edge(Left, width, |_| placed += 1);
    }
    assert_eq!(placed, 2);
}

#[test]
fn test_narrow_frames_fit_on_every_edge() {
    let mut root = Frame::<f32>::new(Rect::new(0.0, 0.0, 200.0, 100.0));
    let mut placed = 0;
    for edge in [Left, Right, Top, Bottom] {
        root.push_edge(edge, 3.0, |_| placed += 1);
    }
    assert_eq!(placed, 4);
}

#[test]
fn test_aggressive_drops_overflowing_frames() {
    let mut root = Frame::<f32>::new(Rect::new(0.0, 0.0, 100.0, 50.0));
    let mut placed = 0;
    root.push_edge(Left, 93.9, |_| placed += 1);
    root.push_edge(Left, 92.0, |_| placed += 1);
    assert_eq!(placed, 1);
}

#[test]
fn test_oversized_right_frame_ignores_position() {
    let placed = |x: f32| {
        let mut root = Frame::<f32>::new(Rect::new(x, 0.0, 100.0, 50.0));
        let mut placed = false;
        root.push_edge(Right, 150.0, |_| placed = true);
        placed
    };
    assert!(!placed(0.0));
    assert!(!placed(500.0));
}

#[test]
fn test_scaled_child_uses_its_scale() {
    let mut root = Frame::<f32>::new(Rect::new(0.0, 0.0, 100.0, 50.0));
    root.fitting = Fitting::Scale;
    let mut scale = 0.0;
    root.push_size(LeftTop, 200.0, 100.0, |child| scale = child.get_scale());
    assert_eq!(scale, 0.42);
}

#[test]
fn test_place_offsets_follow_scale() {
    let mut root = Frame::<f32>::new(Rect::new(0.0, 0.0, 200.0, 100.0));
    root.set_scale(2.0);
    let mut placed = (0.0, 0.0, 0.0, 0.0);
    root.place(LeftTop, 10.0, 5.0, 20.0, 10.0, |child| {
        let rect = child.rect();
        placed = (rect.x, rect.y, rect.w, rect.h)
    });
    assert_eq!(placed, (28.0, 18.0, 40.0, 20.0));
}

#[test]
fn test_set_margin_keeps_earlier_children() {
    let mut root = Frame::<f32>::new(Rect::new(0.0, 0.0, 200.0, 100.0));
    let mut rows = vec![];
    root.push_edge(Top, 20.0, |row| rows.push(row.rect().y));
    root.set_margin(8.0);
    root.push_edge(Top, 20.0, |row| rows.push(row.rect().y));
    assert_eq!(rows, [4.0, 32.0]);
}
