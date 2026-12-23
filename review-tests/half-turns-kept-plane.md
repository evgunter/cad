```rust
/// A half disc that touches the axis, revolved by a half turn, keeps one
/// plane across the axis. That plane is one plane only where the angle is
/// the half turn, so under a typed angle it names that Zero.
#[test]
fn a_half_turns_kept_plane_names_the_angle_it_was_joined_on() {
    let planes = |theta: fn() -> S| {
        with_deferred_session(budget(), SymRules::shipped(), SymRetry::none(), || {
            let z = S::from_f64(0.0);
            let body = revolved_about_y_at::<S>(
                vec![
                    (Point2::new(S::from_f64(0.0), p("e", 0.0)), z),
                    (Point2::new(p("c", 1.0), p("e", 0.0)), z),
                    (Point2::new(p("c", 1.0), p("g", 2.0)), z),
                    (Point2::new(S::from_f64(0.0), p("g", 2.0)), z),
                ],
                Revolution::Partial(theta()),
                Tol::witness(),
            );
            let mut free: Vec<bool> = body
                .described_surfaces()
                .filter(|(_, s)| matches!(s, Surface::Plane { .. }))
                .map(|(_, s)| rests_or_why(Rests::of_all(s)).is_ok())
                .collect();
            free.sort();
            free
        })
        .0
    };
    assert_eq!(planes(|| p("t", std::f64::consts::PI)), [false, true, true]);
    assert_eq!(planes(<S as Real>::pi), [true, true, true]);
}
```
