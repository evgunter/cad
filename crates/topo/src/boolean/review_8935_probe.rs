//! REVIEW PROBE for PR 8935 (never merged): the face-pair door's plane
//! arm, read over the faces, against a dense sampling of the faces.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{PairVerdict, seated_pair_decided};
use crate::Seat;
use crate::test_support_fixtures::prism_z;
use geom_core::{Band, Point3, RigidMotion, Tol, UnitVec3, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
    fn range(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.next()
    }
}

fn inside(poly: &[(f64, f64)], (x, y): (f64, f64)) -> bool {
    let mut c = false;
    let n = poly.len();
    for i in 0..n {
        let (xi, yi) = poly[i];
        let (xj, yj) = poly[(i + n - 1) % n];
        if (yi > y) != (yj > y) && x < (xj - xi) * (y - yi) / (yj - yi) + xi {
            c = !c;
        }
    }
    c
}

/// Points of the polygon at height z: its corners and a grid inside it.
fn samples(poly: &[(f64, f64)], z: f64) -> Vec<Point3<f64>> {
    let mut out: Vec<_> = poly.iter().map(|&(x, y)| Point3::new(x, y, z)).collect();
    let (mut x0, mut x1, mut y0, mut y1) = (f64::MAX, f64::MIN, f64::MAX, f64::MIN);
    for &(x, y) in poly {
        x0 = x0.min(x);
        x1 = x1.max(x);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    let k = 40;
    for i in 0..=k {
        for j in 0..=k {
            let p = (
                x0 + (x1 - x0) * f64::from(i) / f64::from(k),
                y0 + (y1 - y0) * f64::from(j) / f64::from(k),
            );
            if inside(poly, p) {
                out.push(Point3::new(p.0, p.1, z));
            }
        }
    }
    out
}

/// An L-shaped (non-convex) profile, scaled.
fn ell(s: f64, cx: f64, cy: f64) -> Vec<(f64, f64)> {
    [
        (0.0, 0.0),
        (2.0, 0.0),
        (2.0, 0.6),
        (0.6, 0.6),
        (0.6, 2.0),
        (0.0, 2.0),
    ]
    .iter()
    .map(|&(x, y)| (cx + s * x, cy + s * y))
    .collect()
}

/// **Every One the door reads on two planar faces holds every sampled
/// point of each face within the band of the other's plane**, aligned and
/// opposed, the second face seated through a turn (so the gap is pulled
/// back through the motion's transpose). Counts the Ones read at a
/// sampled sup in (0.9ε, ε]: the class the PR loosened.
#[test]
fn review_8935_door_ones_hold_every_sampled_face_point_in_band() {
    let band = band();
    let e = band.zero();
    let mut rng = Lcg(0x8935);
    let (mut ones, mut near, mut undecided, mut apart, mut worst) = (0, 0, 0, 0, 0.0f64);
    let mut apart_in_band = 0;
    for trial in 0..400 {
        let opposed = trial % 2 == 1;
        let pa = ell(
            rng.range(0.5, 3.0),
            rng.range(-1.0, 0.0),
            rng.range(-1.0, 0.0),
        );
        let pb = ell(
            rng.range(0.5, 3.0),
            rng.range(-1.0, 0.0),
            rng.range(-1.0, 0.0),
        );
        let a = prism_z::<f64>(&pa, 0.0, 1.0, Tol::witness());
        let b = prism_z::<f64>(&pb, 0.0, 1.0, Tol::witness());
        let reach = 6.0;
        let theta = rng.range(-2.5, 2.5) * e / reach;
        let phi = rng.range(0.0, std::f64::consts::TAU);
        let axis = UnitVec3::new(Vec3::new(phi.cos(), phi.sin(), 0.0), "probe axis", band).unwrap();
        let d = rng.range(-1.5, 1.5) * e;
        let pivot = Vec3::new(rng.range(-2.0, 2.0), rng.range(-2.0, 2.0), 0.0);
        // b's face plane at z = zb in its own frame; moved to z = 1 + d.
        let (fb, zb) = if opposed {
            (b.bottom_face, 0.0)
        } else {
            (b.top_face, 1.0)
        };
        let spin = rng.range(0.0, std::f64::consts::TAU);
        let up = UnitVec3::new(Vec3::new(0.0, 0.0, 1.0), "z", band).unwrap();
        // A turn about z (in the face's plane, a pure relabelling of the
        // face) then a tilt about `axis` through `pivot`, then the lift.
        let m = RigidMotion::translation(Vec3::new(0.0, 0.0, 1.0 + d - zb) + pivot)
            .unwrap()
            .compose(RigidMotion::rotation(axis, theta).unwrap())
            .unwrap()
            .compose(RigidMotion::translation(-pivot).unwrap())
            .unwrap()
            .compose(RigidMotion::rotation(up, spin).unwrap())
            .unwrap();
        let read = seated_pair_decided(
            (Seat::own(&a.body), a.top_face),
            (Seat::at(&b.body, m), fb),
            band,
        );
        // The second plane in the reading frame.
        let o2 = m.transform_point(Point3::new(0.0, 0.0, zb));
        let n2 = m.transform_vec(Vec3::new(0.0, 0.0, 1.0));
        let mut sup = 0.0f64;
        for p in samples(&pa, 1.0) {
            sup = sup.max(n2.dot(p - o2).abs() / n2.norm());
        }
        for p in samples(&pb, zb) {
            let q = m.transform_point(p);
            sup = sup.max((q.z - 1.0).abs());
        }
        match read {
            Ok(Ok(PairVerdict::One(v))) => {
                ones += 1;
                assert_eq!(
                    v.aligned(),
                    !opposed,
                    "trial {trial}: the verdict's orientation"
                );
                assert!(
                    sup <= e * (1.0 + 1e-9),
                    "trial {trial}: One with a face point {:.4}ε off the other plane \
                     (θ={theta:e}, d={d:e}, opposed={opposed})",
                    sup / e
                );
                worst = worst.max(sup / e);
                if sup > 0.9 * e {
                    near += 1;
                }
            }
            Ok(Ok(PairVerdict::Apart(_))) => {
                apart += 1;
                if sup <= e {
                    apart_in_band += 1;
                }
            }
            Ok(Ok(PairVerdict::TwoKinds)) => panic!("two planes read two kinds"),
            Ok(Err(_)) => undecided += 1,
            Err(unread) => panic!("trial {trial}: unread {unread:?}"),
        }
    }
    eprintln!(
        "REVIEW8935 ones={ones} near(0.9..1]={near} undecided={undecided} apart={apart} apart_in_band={apart_in_band} \
         worst_one={worst:.4}ε"
    );
    assert!(near > 0, "the probe reached the loosened class");
}

/// **A disc's rim is read on its whole arc at the door.** A unit disc
/// planted in a brick's top (one vertex, at angle 0), against a small
/// square seated `0.4ε` above it and tilted `0.7ε` per unit about `x`:
/// each plane datum is within the band, and the rim at angle 90° stands
/// `1.1ε` off the square's plane, while the disc's one vertex stands
/// `0.4ε` off it and the square's corners within `0.6ε` of the disc's.
/// The door must not read the pair One. Red where the boundary reader
/// reads only lines and vertices.
#[test]
fn review_8935_a_disc_rim_off_the_other_plane_is_not_one() {
    use crate::test_support_fixtures::plant_disc_face;
    let band = band();
    let e = band.zero();
    let p = prism_z::<f64>(
        &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
        0.0,
        1.0,
        Tol::witness(),
    );
    let mut a = p.body;
    let outer = a.get_face(p.top_face).unwrap().outer;
    let crate::LoopBoundary::Cycle { first } = a.get_loop(outer).unwrap().boundary else {
        panic!("a cycle");
    };
    let disc = plant_disc_face(
        &mut a,
        first,
        Point3::new(2.0, 2.0, 1.0),
        1.0,
        Tol::witness(),
    )
    .face;
    let sq = prism_z::<f64>(
        &[(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)],
        0.0,
        1.0,
        Tol::witness(),
    );
    let (d, theta) = (0.4 * e, 0.7 * e);
    let xaxis = UnitVec3::new(Vec3::new(1.0, 0.0, 0.0), "x", band).unwrap();
    let m = RigidMotion::translation(Vec3::new(2.0, 2.0, d + 1.0))
        .unwrap()
        .compose(RigidMotion::rotation(xaxis, theta).unwrap())
        .unwrap()
        .compose(RigidMotion::translation(Vec3::new(0.0, 0.0, -1.0)).unwrap())
        .unwrap();
    let o2 = m.transform_point(Point3::new(0.0, 0.0, 1.0));
    let n2 = m.transform_vec(Vec3::new(0.0, 0.0, 1.0));
    let rim = (0..360)
        .map(|k| {
            let t = f64::from(k).to_radians();
            let x = Point3::new(2.0 + t.cos(), 2.0 + t.sin(), 1.0);
            n2.dot(x - o2).abs()
        })
        .fold(0.0, f64::max);
    let read = seated_pair_decided(
        (Seat::own(&a), disc),
        (Seat::at(&sq.body, m), sq.top_face),
        band,
    );
    eprintln!("REVIEW8935 disc: rim {:.4}ε, read {read:?}", rim / e);
    assert!(rim > e, "the rim stands past the band");
    assert!(
        !matches!(read, Ok(Ok(PairVerdict::One(_)))),
        "the door read One with the rim {:.4}ε off: {read:?}",
        rim / e
    );
}
