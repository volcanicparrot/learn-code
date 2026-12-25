use u17_gui_games::*;

#[test]
fn vec_math() {
    let a = Vec2 { x: 0.0, y: 0.0 };
    let b = Vec2 { x: 10.0, y: 20.0 };
    assert_eq!(a.lerp(b, 0.5), Vec2 { x: 5.0, y: 10.0 });
    assert_eq!(a.add(Vec2 { x: 1.0, y: 2.0 }).scale(3.0), Vec2 { x: 3.0, y: 6.0 });
}

#[test]
fn steps_f32_trap() {
    let mut acc = 0.0f32;
    // 0.05 / (1/60) ≈ 3.0 on paper — f32 remainder falls just short: 2 steps.
    assert_eq!(fixed_step(&mut acc, 0.05, 1.0 / 60.0), 2);
    let mut acc2 = 0.0f32;
    assert_eq!(fixed_step(&mut acc2, 0.02, 1.0 / 60.0), 1);
}
