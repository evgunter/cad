//! **A head on a washer, read along an axis a hair off their normal**
//! (`geom_brep::EdgeCurve::cover_span`): the two faces meet along the
//! head's rim, so no direction parts them, and over a whole box of tilts
//! the gap between their covers is decided at most zero.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Bounds, Decide, Interval, Point2, Real, Tol, Vec3};
use topo::{AtRestPolicy, Body, FaceKey};

/// A full revolve about `y` of `x ∈ [inner, outer]`, `y ∈ [lo, hi]`.
fn ring<T: Decide + AtRestPolicy>(
    (inner, outer): (f64, f64),
    (lo, hi): (f64, f64),
    at: impl Fn(f64) -> T,
) -> Body<T> {
    let corner = |x: f64, y: f64| (Point2::new(at(x), at(y)), at(0.0));
    sweep::test_support::revolved_about_y_at(
        vec![
            corner(inner, lo),
            corner(outer, lo),
            corner(outer, hi),
            corner(inner, hi),
        ],
        sweep::Revolution::Full,
        Tol::witness(),
    )
}

/// The one face `pick` names by its carrier.
fn face<T: Decide + AtRestPolicy>(
    body: &Body<T>,
    pick: impl Fn(&geom::Surface<T>) -> bool,
) -> FaceKey {
    let mut found = body
        .faces()
        .map(|(k, _)| k)
        .filter(|&k| pick(body.face_surface(k).unwrap()));
    let one = found.next().expect("a face on the carrier");
    assert!(found.next().is_none(), "one face on the carrier");
    one
}

/// The gap along `d` between the head's wall and the washer's top.
fn gap<T: Decide + AtRestPolicy + geom_brep::ScalarLanes + Bounds>(
    at: impl Fn(f64) -> T + Copy,
    d: Vec3<T>,
) -> T {
    let band = Band::linear(Tol::witness()).unwrap();
    let washer = ring((0.25, 0.75), (0.0, 1.0), at);
    let head = ring((0.0, 0.5), (1.0, 1.25), at);
    let wall = face(&head, |s| matches!(s, geom::Surface::Cylinder { .. }));
    let top = face(&washer, |s| {
        matches!(s, geom::Surface::Plane { frame }
            if (frame.origin().y - at(1.0)).hi().abs() < 1e-9)
    });
    let (xl, xh) = head.face_cover(wall, band).unwrap().range_along(d);
    let (yl, yh) = washer.face_cover(top, band).unwrap().range_along(d);
    (yl - xh).max(xl - yh)
}

/// Every rim here is one closed edge with its seam along `x`, the way the
/// axis tilts. A member's gap at tilt `δ` is `−(3/4 + 1/2)·|δ|`: zero at
/// none and below it elsewhere, so the box's is `[−5a/4, 0]`. Red where a
/// closed rim is covered by the window `[0, 2π]`: the greatest reads
/// `3a/4`, and the reading is undecided.
#[test]
fn a_head_on_a_washer_has_no_gap_over_a_box_of_tilts() {
    let a = 6.7e-6;
    for t in [-a, 0.0, 0.5 * a, a] {
        let g = gap(|x| x, Vec3::new(t, -1.0, 0.0));
        assert!((g + 1.25 * t.abs()).abs() < 1e-15, "tilt {t:e} reads {g:e}");
    }
    let iv = Interval::from_f64;
    let g = gap(
        iv,
        Vec3::new(Interval::from_bounds(-a, a), iv(-1.0), iv(0.0)),
    );
    assert!(
        g.lo() <= -1.25 * a && g.lo() >= -1.25 * a - 1e-14 && g.hi() >= 0.0 && g.hi() < 1e-14,
        "over the box the gap reads {g:?}"
    );
}
