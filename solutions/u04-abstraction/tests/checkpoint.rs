use u04_abstraction::*;

#[test]
fn rect_area_and_describe() {
    let r = Rect { w: 3.0, h: 4.0 };
    assert_eq!(r.area(), 12.0);
    assert_eq!(Sq(2.0).describe(), "area=4.00");
    assert_eq!(r.describe(), "area=12.00");
}

#[test]
fn dyn_total() {
    let sq = Sq(2.0);
    let r = Rect { w: 3.0, h: 4.0 };
    let items: Vec<&dyn Area> = vec![&sq, &r];
    assert_eq!(total_dyn(&items), 16.0);
}

#[test]
fn bounds_bigger() {
    assert_eq!(bigger(3, 7), 7);
    assert_eq!(bigger("a", "b"), "b");
}

#[test]
fn counter_closure() {
    let mut c = make_counter();
    assert_eq!(c(), 1);
    assert_eq!(c(), 2);
    assert_eq!(c(), 3);
}

#[test]
fn adapters() {
    assert_eq!(doubled_evens(&[1, 2, 3, 4]), vec![6, 8]);
    assert_eq!(total_len(&["a", "bb", "ccc"]), 6);
}
