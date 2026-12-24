//! **A carrier flat at a knot of its own** crosses a plane on either side
//! of the knot: the corner rail of a loft whose sections swell to its
//! middle and shrink back. Its slope there is zero but for rounding, and
//! the crossings stand where it is steep.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Vec3};

use crate::curve_face::cross;
use crate::curve_pair::Span;

/// How far out the rail reaches at its knot.
const TOP: f64 = 1.4;

/// How far off a wide box's corner stands on its own face.
const WIDE: f64 = 20.0;

/// The rail out from `x = 1` to [`TOP`] and back over `z` in `[0, 3]`, its
/// one knot at the middle, its second half's control point `off` further
/// out than its first's.
fn rail(off: f64) -> Curve3<f64> {
    let knots = vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0];
    let control = [(1.0, 0.0), (TOP, 0.75), (TOP + off, 2.25), (1.0, 3.0)];
    let net = NurbsCurve3::new(
        KnotVector::clamped(knots, 2).unwrap(),
        control.map(|(x, z)| Point3::new(x, 0.0, z)).to_vec(),
        vec![1.0; 4],
    );
    Curve3::Nurbs(Arc::new(net.unwrap()))
}

/// The plane `x = c`, its frame's origin `reach` metres off along each of
/// the plane's axes: the slope's rounding goes by that reach.
fn upright(c: f64, reach: f64) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(Point3::new(c, reach, reach), Vec3::unit_x(), Vec3::unit_y()),
    }
}

/// The offsets a rail is read at: none, a few units of rounding, a few ε.
fn offsets(zero: f64) -> Vec<f64> {
    let ulp = f64::EPSILON;
    let sizes = [
        ulp,
        2.0 * ulp,
        8.0 * ulp,
        64.0 * ulp,
        0.3 * zero,
        3.0 * zero,
    ];
    let signed = sizes.iter().flat_map(|&d| [d, -d]);
    core::iter::once(0.0).chain(signed).collect()
}

/// **The plane meets the rail twice**, once on each half, on the plane
/// within ε (`x = TOP − (TOP − 1)(1 − 2t)²`),
/// wherever it stands between the rail's ends and its top.
///
/// Red against: a piece refused for a slope that rounding leaves no sign at
/// the knot alone.
#[test]
fn a_rail_flat_at_its_knot_is_crossed_twice() {
    for zero in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        for off in offsets(zero) {
            let carrier = rail(off);
            let span = Span::new(&carrier, (0.0, 1.0));
            for c in [1.05, 1.2, 1.3, 1.39] {
                let what = format!("ε {zero:e}, {off:e} off, x = {c}");
                let found = cross(&span, &upright(c, WIDE), band)
                    .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let mut at: Vec<f64> = found.meetings.iter().map(|m| m.place.value()).collect();
                at.sort_by(f64::total_cmp);
                assert_eq!(at.len(), 2, "{what}: {at:?}");
                assert!(at[0] < 0.5 && 0.5 < at[1], "{what}: {at:?}");
                for t in at {
                    let x = TOP - (TOP - 1.0) * (1.0 - 2.0 * t).powi(2);
                    assert!((x - c).abs() <= zero + off.abs(), "{what}: x = {x} at {t}");
                }
            }
        }
    }
}

/// **The plane that touches the rail at its knot is no crossing**: it
/// refuses, or is read as one meeting at the knot; and one past the band
/// beyond it meets nothing.
///
/// Red against: a halving that runs down to the knot and settles there
/// with the touch lost.
#[test]
fn a_plane_touching_the_rail_at_its_knot_is_not_missed() {
    for zero in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        for off in offsets(zero) {
            let carrier = rail(off);
            let span = Span::new(&carrier, (0.0, 1.0));
            for gap in [0.0, 0.3 * zero, -0.3 * zero] {
                let answer = cross(&span, &upright(TOP + 0.5 * off + gap, WIDE), band);
                let what = format!("ε {zero:e}, {off:e} off, {gap:e} out: {answer:?}");
                match &answer {
                    Ok(found) => {
                        assert_eq!(found.meetings.len(), 1, "{what}");
                        let t = found.meetings[0].place.value();
                        assert!((t - 0.5).abs() < 4.0 * zero.sqrt(), "{what}");
                    }
                    Err(refusal) => {
                        let holds = |w: (f64, f64)| w.0 <= 0.5 && 0.5 <= w.1;
                        assert!(refusal.windows.iter().any(|w| holds(w.window)), "{what}");
                    }
                }
            }
            let past = cross(&span, &upright(TOP + off.abs() + 20.0 * zero, WIDE), band);
            assert!(
                past.is_ok_and(|f| f.meetings.is_empty()),
                "ε {zero:e}, {off:e} off"
            );
        }
    }
}

/// **Which sign rounding gives the slope at the knot decides nothing**: the
/// rail flat there exactly, and flat there to a unit of rounding either
/// way, are answered alike, crossing by crossing and window by window,
/// however far off the plane's own numbers stand.
///
/// Red against: a halving with one condition where the row keeps a sign,
/// and another where it does not.
#[test]
fn a_rail_is_read_alike_whatever_sign_rounding_gives_its_flat_end() {
    let alike = |a: f64, b: f64| (a - b).abs() < 1e-6;
    for zero in [1e-6, 1e-9, 1e-12] {
        let band = Band::new(zero, 10.0 * zero).unwrap();
        for reach in [WIDE, 3000.0] {
            let [level, up, down] = [0.0, f64::EPSILON, -f64::EPSILON].map(|off| {
                let carrier = rail(off);
                let span = Span::new(&carrier, (0.0, 1.0));
                match cross(&span, &upright(1.2, reach), band) {
                    Ok(f) => (f.meetings, Vec::new()),
                    Err(e) => (e.found, e.windows),
                }
            });
            for other in [up, down] {
                let what = format!("ε {zero:e}, reach {reach}: {level:?} and {other:?}");
                assert_eq!(level.0.len(), other.0.len(), "{what}");
                assert_eq!(level.1.len(), other.1.len(), "{what}");
                for (a, b) in level.0.iter().zip(&other.0) {
                    assert!(alike(a.place.value(), b.place.value()), "{what}");
                }
                for (a, b) in level.1.iter().zip(&other.1) {
                    let same = alike(a.window.0, b.window.0) && alike(a.window.1, b.window.1);
                    assert!(same, "{what}");
                }
            }
        }
    }
}
