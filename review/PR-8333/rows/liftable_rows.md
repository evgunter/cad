## Rows the fix pass can lift

`seat_r` is `census::self_touch_curved::seat` with the post's radius and
height as parameters (`R` → `rr`, `H` → `hh`, `UP` → `0.4 * hh`).
R1 to R5 restate probes I ran, with an assertion in place of the
probe's print; the rows as printed here were not compiled verbatim.

```rust
// R1 (M1). Green on 2417cd6b9a, red on the head.
#[test]
fn a_box_edge_off_a_wall_rests_whatever_the_posts_shortest_edge() {
    let c = Point3::new(0.3, 0.2, 0.0);
    for h in [1.0, 1e-2, 1e-4] {
        // 3e-7 m off the wall at the edge's tip: thirty escalation widths.
        let d = 1e-6;
        let edges = [[d * 0.3, 0.3, 0.0], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
        let (body, corner, ties) = seat_r(0.8, h, c, Seat::Corner, edges);
        let (_, verdict) = read(&body, corner, &ties);
        assert!(matches!(verdict, TouchVerdict::Rest(_)), "h = {h}: {verdict:?}");
    }
}

// R2 (M2). `Ok` on 2417cd6b9a, `Err(Curved(Unreadable))` on the head.
#[test]
fn a_touch_inside_a_face_with_no_edge_reads_its_tangent_plane() {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let mut body = Body::<f64>::new();
    let seed = body.mvfs(Point3::new(0.0, 0.0, 1.0), true).unwrap();
    let carrier = body.add_surface(geom::Surface::Sphere {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(1.0, tol),
    });
    body.set_face_surface(
        seed.face,
        crate::euler::FaceSurface::Shared { key: carrier, sense: true },
    )
    .unwrap();
    let geo = snapshot(&body);
    let p = Point3::new(1.0, 0.0, 0.0);
    assert!(tangent_sectors(&body, &geo, seed.face, p, &[Held::Inside], band).is_ok());
}

// R3 (finding 6). Red on the head: the mid reads Negative at delta 1e-6.
#[test]
fn a_wedges_mid_lies_on_the_wedges_plane() {
    let band = Band::new(1e-9, 1.5e-9).unwrap();
    let m = Vec3::new(1.0, 2.0, 3.0).normalize();
    let u0 = Vec3::new(2.0, -1.0, 0.0).normalize();
    let v = m.cross(u0);
    let arm = LeverBounds::Exact(fixture_lever(1e3));
    for delta in [1e-3f64, 1e-6, 1e-8] {
        let ang = core::f64::consts::PI - delta;
        let u1 = u0 * ang.cos() + v * ang.sin();
        let (a, b) = (Dir::at(UnitVec3::squared(u0), arm), Dir::at(UnitVec3::squared(u1), arm));
        let side = Picture::side(Picture::mid(a, b), Point3::origin(), m, Reading::plain(band));
        assert!(!matches!(side, Ok(Sign::Positive | Sign::Negative)), "delta {delta:e}: {side:?}");
    }
}

// R4 (finding 7). Compiles and prints `Rest` on the head.
#[test]
fn a_link_of_points_takes_no_horn() {
    let band = Band::new(1e-9, 1.5e-9).unwrap();
    let p = Point3::origin();
    let bound = Bound {
        edge: crate::entity::EdgeKey::default(),
        line: false,
        circle: false,
        bend: Vec3::new(0.0, 1.0, 0.0),
    };
    let d = Dir::row(Vec3::new(1.0, 0.0, 0.0));
    let horn = Horn { outward: Vec3::new(0.0, 0.0, 1.0), apex: p, ends: [(d, bound), (d, bound)] };
    let link: Link<f64> = Link::of_tangent(p, vec![TangentPiece::Horn(horn)]).unwrap();
    assert!(!rest::one_material(&link, band).is_rest());
}

// R5 (finding 11). Prints what each rule reads; no assertion is owed
// until one rule is chosen.
#[test]
fn the_slack_rule_and_the_gap_rule_on_one_reading() {
    let band = Band::new(1e-9, 1.5e-9).unwrap();
    let arm = LeverBounds::Exact(fixture_lever(1.0));
    let d = Dir::at(UnitVec3::squared(Vec3::new(1.0, 0.0, 0.9e-9)), arm);
    let slack = Picture::side(d, Point3::origin(), Vec3::new(0.0, 0.0, 1.0), Reading::tied(band, 1e-9));
    let gap = geom_brep::decide_at_lever_off(
        ("link_plane", "link_plane_straddle"), arm, Some(2e-9),
        |l| geom_core::Margin::of(0.9e-9 * l.length()), band,
    );
    assert_eq!(slack.ok(), Some(Sign::Zero));
    assert!(gap.is_err());
}

// R6, R7 (finding 4; written after the sweep, NOT run against the mutants).
#[test]
fn a_drawn_direction_takes_the_lesser_arm_whichever_parent_is_long() {
    let (long, short) = (at(1.0, 0.0, 1e3), at(-1.0, 0.0, 1.0));
    for (a, b) in [(long, short), (short, long)] {
        let d = Dir::drawn(UnitVec3::squared(Vec3::new(0.0, 1.0, 0.0)), a, b);
        assert!(matches!(d.arm(), LeverBounds::Exact(l) if l.length() == 1.0));
    }
}
#[test]
fn a_lead_is_levered_at_the_lesser_of_its_two_arms() {
    let rd = Reading::plain(band());
    let (long, short) = (at(1.0, 0.0, 1e3), at(5e-10, 1.0, 1.0));
    assert_eq!(Picture::ahead(long, Point3::origin(), short, rd).ok(), Some(Sign::Zero));
}
```
