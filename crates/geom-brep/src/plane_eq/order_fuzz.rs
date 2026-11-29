//! **The one-plane reading is a symmetric function of the pair, and
//! the pair door's bound is the bound it says**: counterexample
//! searches over plane pairs (module rows below).

#![allow(clippy::unwrap_used, clippy::panic)]

test_utils::gated_to![
    "crates/geom-brep/src/plane_eq.rs",
    "crates/geom-brep/src/carrier_eq.rs",
];

use super::{PlaneDesc, plane_ladder};
use crate::carrier_eq::{CarrierDesc, ConsumedExtent, pair_door_reading};
use geom_core::{Band, Decide, Interval, Point3, Real, Tol, Vec3};
use test_utils::fuzz::Rng;

fn unit(rng: &mut Rng) -> Vec3<f64> {
    loop {
        let v = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        let n = v.norm();
        if n > 0.1 && n < 1.0 {
            return v / n;
        }
    }
}

fn perp(n: Vec3<f64>) -> Vec3<f64> {
    let a = if n.x.abs() < 0.9 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    let u = n.cross(a);
    u / u.norm()
}

/// A pair near the band over a ball of radius `r`, both planes meeting
/// the ball: the first within `0.6·r` of the centre, the second tilted
/// by up to `2·z/r` about an in-plane axis through a point within
/// `0.3·r` of the first's foot each way and offset by up to `2.5·z`,
/// each origin stated up to a thousand radii along its plane, the
/// second's normal flipped half the time.
fn pose(rng: &mut Rng, r: f64, z: f64) -> ([PlaneDesc<f64>; 2], Point3<f64>) {
    let c = Point3::new(
        rng.range(-10.0, 10.0),
        rng.range(-10.0, 10.0),
        rng.range(-10.0, 10.0),
    );
    let n1 = unit(rng);
    let foot1 = c + n1 * rng.range(-0.6 * r, 0.6 * r);
    let u = perp(n1);
    let ang = rng.range(0.0, std::f64::consts::TAU);
    let axis = u * ang.cos() + n1.cross(u) * ang.sin();
    let tilt = rng.range(-2.0, 2.0) * z / r;
    let side = axis.cross(n1);
    let n2 = n1 * tilt.cos() + side * tilt.sin();
    let n2 = n2 / n2.norm();
    let pivot = foot1 + axis * rng.range(-0.3 * r, 0.3 * r) + side * rng.range(-0.3 * r, 0.3 * r);
    let off = rng.range(-2.5, 2.5) * z;
    let flip = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
    let far = [0.0, 1.0, 30.0, 1e3][rng.below(4)] * r;
    (
        [
            PlaneDesc {
                origin: foot1 + perp(n1) * rng.range(-far, far),
                normal: n1,
            },
            PlaneDesc {
                origin: pivot + n2 * off + perp(n2) * far,
                normal: n2 * flip,
            },
        ],
        c,
    )
}

/// The ladder's and the pair door's readings of `a` against `b`, as
/// printed: verdicts and margins to the bit.
fn readings<T: Decide>(
    a: &PlaneDesc<T>,
    b: &PlaneDesc<T>,
    extent: &ConsumedExtent<T>,
    band: Band,
) -> String {
    format!(
        "{:?} | {:?}",
        plane_ladder(a, b, extent, band),
        pair_door_reading(
            &CarrierDesc::Plane(*a),
            &CarrierDesc::Plane(*b),
            extent,
            band
        )
    )
}

/// **Exchanging the two planes changes nothing**: over poses within a
/// few bands of one plane, at radii from twenty bands to `1e3`, the
/// ladder's and the pair door's readings are the same to the bit with
/// the planes exchanged, at `f64` and (every seventh pose, so at every
/// radius) at `Interval`: the verdict, the relation and every margin.
/// Red where one mirror offset alone is read: the two orders' margins
/// part at second order in the tilt, and the verdict with them at the
/// band's edge.
#[test]
fn a_plane_pair_reads_alike_in_either_order() {
    let band = Band::linear(Tol::witness()).unwrap();
    let z = band.zero();
    let mut rng = test_utils::fuzz::start("plane-pair-order");
    for case in 0..test_utils::fuzz::scaled(20_000) {
        let r = ([20.0, 1e3, 1e6, 1e9, 1e12][case % 5] * z).min(1e3);
        let ([a, b], c) = pose(&mut rng, r, z);
        let extent = ConsumedExtent::new(crate::ExtentBall::fixture(c, r));
        assert_eq!(
            readings(&a, &b, &extent, band),
            readings(&b, &a, &extent, band),
            "f64, case {case}, R {r:e}: {a:?} {b:?} about {c:?}; {}",
            test_utils::fuzz::replay()
        );
        if case % 7 == 0 {
            let lift = |p: &PlaneDesc<f64>| PlaneDesc {
                origin: Point3::new(
                    Interval::from_f64(p.origin.x),
                    Interval::from_f64(p.origin.y),
                    Interval::from_f64(p.origin.z),
                ),
                normal: Vec3::new(
                    Interval::from_f64(p.normal.x),
                    Interval::from_f64(p.normal.y),
                    Interval::from_f64(p.normal.z),
                ),
            };
            let (ai, bi) = (lift(&a), lift(&b));
            let extent = ConsumedExtent::new(crate::ExtentBall::fixture(
                Point3::new(
                    Interval::from_f64(c.x),
                    Interval::from_f64(c.y),
                    Interval::from_f64(c.z),
                ),
                Interval::from_f64(r),
            ));
            assert_eq!(
                readings(&ai, &bi, &extent, band),
                readings(&bi, &ai, &extent, band),
                "Interval, case {case}, R {r:e}: {a:?} {b:?} about {c:?}; {}",
                test_utils::fuzz::replay()
            );
        }
    }
}

/// **The pair door's bound is the largest distance between the planes
/// over the ball, to within what it says.** Random planes at any tilt,
/// each meeting a ball of radius `1e-4` to `1e4` and its origin stated
/// up to a thousand radii along it. The exact largest distance from a
/// point of either plane's disc in the ball to the other plane is
/// `|e| + ρ·sin` for that plane's mirror offset `e` and disc radius
/// `ρ`: the bound is no less than it, exceeds it by no more than
/// `sin·(R − ρ)` for the smaller disc, and is the same number in both
/// orders. Red where the swing is dropped or the smaller mirror offset
/// read for the larger (below the exact distance), and where the offset
/// is doubled (above the slack).
#[test]
fn the_plane_bound_is_the_largest_distance_to_within_its_slack() {
    let mut rng = test_utils::fuzz::start("plane-pair-bound");
    for case in 0..test_utils::fuzz::scaled(30_000) {
        let r = rng.log_uniform(1e-4, 1e4);
        let c = Point3::new(
            rng.range(-100.0, 100.0),
            rng.range(-100.0, 100.0),
            rng.range(-100.0, 100.0),
        );
        let plane = |rng: &mut Rng| {
            let n = unit(rng);
            let d = rng.range(-r, r);
            let far = rng.log_uniform(1e-3, 1e3) * r;
            (
                PlaneDesc {
                    origin: c + n * d + perp(n) * far,
                    normal: n,
                },
                d,
            )
        };
        let ((a, da), (b, db)) = (plane(&mut rng), plane(&mut rng));
        let ball = crate::ExtentBall::fixture(c, r);
        let upper = |x: &PlaneDesc<f64>, y: &PlaneDesc<f64>| {
            crate::carrier_eq::plane_pair_bound(x, y, ball)
        };
        let got = upper(&a, &b);
        let what = format!(
            "case {case}, R {r:e}: {a:?} {b:?} about {c:?}; {}",
            test_utils::fuzz::replay()
        );
        assert_eq!(got.to_bits(), upper(&b, &a).to_bits(), "one bound: {what}");
        let sin = a.normal.cross(b.normal).norm();
        let exact = [(&a, da, &b), (&b, db, &a)]
            .map(|(p, d, q)| {
                let foot = c + p.normal * d;
                q.normal.dot(foot - q.origin).abs() + (r * r - d * d).sqrt() * sin
            })
            .into_iter()
            .fold(0.0, f64::max);
        let least_disc = (r * r - da.abs().max(db.abs()).powi(2)).sqrt();
        let slack = sin * (r - least_disc);
        let rounding = 1e-9 * r;
        assert!(
            exact <= got + rounding && got <= exact + slack + rounding,
            "the bound {got:e} against the exact distance {exact:e} and a slack of {slack:e}: {what}"
        );
    }
}

/// **A plane that does not meet the extent's ball is the kernel's
/// defect, checked where an enclosure reads it.** At `Interval`, two
/// copies of one plane ten thousand radii from the ball's centre: the
/// debug check refuses the extent.
#[test]
#[cfg(debug_assertions)]
#[should_panic(expected = "does not meet the extent's ball")]
fn a_plane_off_the_extents_ball_is_refused_in_debug_at_interval() {
    let k = Interval::from_f64;
    let far = PlaneDesc {
        origin: Point3::new(k(0.0), k(0.0), k(1e4)),
        normal: Vec3::new(k(0.0), k(0.0), k(1.0)),
    };
    let extent = ConsumedExtent::new(crate::ExtentBall::fixture(
        Point3::new(k(0.0), k(0.0), k(0.0)),
        k(1.0),
    ));
    let band = Band::linear(Tol::witness()).unwrap();
    let _ = plane_ladder(&far, &far, &extent, band);
}
