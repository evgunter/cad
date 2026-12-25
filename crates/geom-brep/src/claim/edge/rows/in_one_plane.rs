//! Two edges in one plane that is not the face's, as two rims on the top of
//! a plate are to the walls they bound.

use core::f64::consts::FRAC_PI_2;

use super::*;

/// What a reading came to, in a word.
fn word(read: Result<EdgeSide<f64>, EdgeSideRefusal>) -> String {
    match read {
        Ok(EdgeSide::Clear(clear)) => format!("{:?}", clear.side()),
        Ok(EdgeSide::Over(_)) => "Over".into(),
        other => format!("{other:?}"),
    }
}

/// Reads both ways about, and demands they answer alike: the one side of
/// the first against the second, or over it.
fn both(
    what: &str,
    (surface, n): (&Surface<f64>, Vec3<f64>),
    (a, b): (&Edge, &Edge),
    want: Option<NonzeroSign>,
) {
    let named = |side: Option<NonzeroSign>| side.map_or("Over".into(), |s| format!("{s:?}"));
    let turned = want.map(NonzeroSign::flip);
    assert_eq!(word(read_on(surface, n, a, b)), named(want), "{what}");
    assert_eq!(
        word(read_on(surface, n, b, a)),
        named(turned),
        "{what}, the other first"
    );
}

/// **Every pair of kinds in one plane**, tangent at the origin and bending
/// down `y` there, the second more gently or not at all: read on planes
/// through the tangent at each lean from square to their own to along it.
/// The gap opens down `y`, which every such face but the square one shows
/// on one side.
#[test]
fn a_gap_in_one_plane_is_a_side_at_every_lean_but_none() {
    let bent = || arc(0.0, 3.0, 0.3);
    let oval = || ellipse(0.0, (0.3, 0.29), 0.8);
    let wide = || ellipse(0.0, (1.0, 0.7), 0.8);
    let free = || parabola(0.0, 1.0, 0.7);
    let straight = || line(0.0, 1.0);
    let pairs = [
        ("a circle and a line", bent(), straight()),
        ("two circles", bent(), arc(0.0, 1.0, 0.7)),
        ("an ellipse and a line", wide(), straight()),
        ("a circle and an ellipse", bent(), wide()),
        ("two ellipses", oval(), wide()),
        ("a spline and a line", free(), straight()),
        ("a circle and a spline", bent(), free()),
        ("an ellipse and a spline", oval(), free()),
        ("two splines", parabola(0.0, 3.0, 0.3), free()),
    ];
    for (what, a, b) in &pairs {
        for lean in [
            0.0_f64, 1e-4, 0.1, 1.0, 5.0, 20.0, 29.0, 31.0, 59.0, 61.0, 90.0,
        ] {
            for way in [1.0, -1.0] {
                let t = (way * lean).to_radians();
                let n = Vec3::new(0.0, t.cos(), t.sin());
                let want = (lean > 0.0).then_some(if way > 0.0 {
                    NonzeroSign::Negative
                } else {
                    NonzeroSign::Positive
                });
                let on = plane(Point3::origin(), n);
                both(
                    &format!("{what} at {}°", way * lean),
                    (&on, n),
                    (a, b),
                    want,
                );
            }
        }
    }
}

/// **Between over and beside is the band**: on a plane face the gap shows by
/// one lean as far as the edge runs. Where the widest of it shows a tenth of
/// the zero the edge is over the other, at three times the zero the reading
/// refuses, and at a hundred times it is on the side.
#[test]
fn a_gap_that_shows_in_the_band_is_neither_over_nor_beside() {
    let bent = || arc(0.0, 3.0, 0.3);
    let widest = (1.0 - 0.9_f64.cos()) / 3.0;
    let wide = || ellipse(0.0, (1.0, 0.7), 0.8);
    for (what, a, b, widest) in [
        ("a circle and a line", bent(), line(0.0, 1.0), widest),
        (
            "a spline and a line",
            parabola(0.0, 1.0, 0.7),
            line(0.0, 1.0),
            0.2,
        ),
        ("two ellipses", ellipse(0.0, (0.3, 0.29), 0.8), wide(), 0.1),
    ] {
        for (shows, want) in [(0.1, "Over"), (3.0, "Err"), (100.0, "Negative")] {
            let lean = shows * ZERO / widest;
            let n = Vec3::new(0.0, lean.cos(), lean.sin());
            let got = word(read_on(&plane(Point3::origin(), n), n, &a, &b));
            assert!(got.contains(want), "{what}, showing {shows}: {got}");
        }
    }
}

/// **The rims of two shafts through a plate, leaning alike and touching**:
/// each an ellipse in the plate's top, read on either shaft's wall as the
/// wall's own rim and the other's leave the touch. Where the shafts lean
/// across the line of their centres the walls stand square to the top there
/// and the rims part over each other; elsewhere the walls lean too, and the
/// other rim is on one side.
#[test]
fn the_rims_of_two_leaning_shafts_part_on_either_wall() {
    let lean = 0.3_f64;
    let full = core::f64::consts::TAU;
    let up = Vec3::unit_z();
    // A thousandth the size, the walls turn by more than they lean before the
    // rims are far enough apart to read.
    for (scale, inside) in [(1.0, true), (1.0, false), (1e-3, true), (1e-3, false)] {
        let (big_r, r) = (0.3 * scale, 0.1 * scale);
        for turn in [
            0.0_f64, 0.01, 0.03, 0.05, 0.1, 0.3, 1.0, FRAC_PI_2, 2.5, 4.0,
        ] {
            // The axes lean by `lean` toward `turn` past `y`; the shafts'
            // centres are along `x`, where their sections touch.
            let toward = Vec3::new(-turn.sin(), turn.cos(), 0.0);
            let axis = up * lean.cos() - toward * lean.sin();
            let across = up.cross(toward);
            // The section of a shaft about `centre`: longer along `toward`.
            let shaft = |centre: Point3<f64>, r: f64| {
                let frame = geom::Frame::new(centre, up, toward);
                let conic =
                    geom::Ellipse::new(frame, Size::fixture(r / lean.cos()), Size::fixture(r));
                let wall = Surface::Cylinder {
                    frame: geom::Frame::new(centre, axis, across),
                    radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
                };
                (Curve3::Ellipse(conic), wall)
            };
            // Shafts of one shape touch on the line of their centres.
            let (big, wall) = shaft(Point3::origin(), big_r);
            let toward_x = Vec3::unit_x();
            let (u, v) = (toward_x.dot(toward) * lean.cos(), toward_x.dot(across));
            let out = big_r / u.hypot(v);
            let touch = Point3::new(out, 0.0, 0.0);
            let ratio = r / big_r;
            let gap = if inside { 1.0 - ratio } else { 1.0 + ratio };
            let (small, other) = shaft(Point3::new(out * gap, 0.0, 0.0), r);
            let at = |rim: &Curve3<f64>| {
                let t = (0..=720)
                    .map(|k| full * f64::from(k) / 720.0)
                    .min_by(|a, b| {
                        let far = |t: f64| (rim.eval(t) - touch).norm();
                        far(*a).total_cmp(&far(*b))
                    })
                    .unwrap();
                (0..60).fold(t, |t, _| {
                    let d = rim.deriv(t);
                    t - (rim.eval(t) - touch).dot(d) / d.dot(d)
                })
            };
            // Both leave the touch the way of `y`.
            let leaving = |rim: &Curve3<f64>| {
                let t = at(rim);
                let ahead = rim.deriv(t).y > 0.0;
                EdgeRun {
                    carrier: rim.clone(),
                    params: if ahead { (t, t + full) } else { (t - full, t) },
                    from: if ahead { SpanEnd::Start } else { SpanEnd::Stop },
                }
            };
            let (a, b) = (leaving(&big), leaving(&small));
            for (whose, face, centre) in [
                ("the big one's", &wall, Point3::origin()),
                ("the small one's", &other, Point3::new(out * gap, 0.0, 0.0)),
            ] {
                let spoke = touch - centre;
                let n = (spoke - axis * spoke.dot(axis)).normalize();
                // The big rim lies toward `x` of a small one inside it, which
                // bends the tighter, and away from it of one outside.
                let left = n.cross(a.heading(a.outward().0));
                let lean = if inside { left.x } else { -left.x };
                let want = if lean.abs() < 1e-9 {
                    None
                } else if lean > 0.0 {
                    Some(NonzeroSign::Positive)
                } else {
                    Some(NonzeroSign::Negative)
                };
                let what = format!("{scale} m, inside {inside}, turned {turn}, on {whose} wall");
                // A wall that leans this little turns through its lean
                // before the gap shows on it, and the rims are over each
                // other or on the one side.
                let slight = (0.005..if scale < 1.0 { 0.2 } else { 0.04 }).contains(&turn);
                let over = word(read_on(face, n, &a, &b)) == "Over";
                let want = want.filter(|_| !(slight && over));
                both(&what, (face, n), (&a, &b), want);
            }
        }
    }
}

/// **A ball resting on a ring's tube, along a circle**: on the tube, a
/// straight run along the touch and the ball's great circle, which bends
/// off it straight along the tube's normal. They part over each other
/// where they first stand clear; the tube has turned by the straight run's
/// end, where the same gap would lie beside it.
#[test]
fn a_balls_great_circle_leaves_over_the_touch_along_a_ring() {
    let touch = Point3::new(1.6, 0.0, 0.3);
    let way = -Vec3::unit_y();
    let ball = Edge {
        carrier: Curve3::circle(
            Point3::new(0.0, 0.0, 1.5),
            Vec3::new(0.6, 0.0, 0.8),
            Size::fixture(2.0),
            Vec3::unit_y(),
        ),
        params: (-FRAC_PI_2 - 0.9, -FRAC_PI_2),
        from: SpanEnd::Stop,
    };
    let ring = Surface::Torus {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
    };
    let n = Vec3::new(-0.8, 0.0, 0.6);
    for length in [1.0, 0.3, 1e-2, 1e-3] {
        let run = EdgeRun::along(touch, geom_core::UnitVec3::squared(way), length);
        both(&format!("{length} m"), (&ring, n), (&run, &ball), None);
    }
}
