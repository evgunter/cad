//! Delta probes for PR 9004 at 7a06d9b81. Public items only.
//! Of the first report's P1..P11: P1, P2, P3, P6 (the tilt), P7 (the line
//! form) and P8 (`of_closed_face`) no longer compile, because what they
//! drove is gone. What is left is below.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use std::sync::Arc;

use crate::claim::{self, All, SomeRefused};
use crate::{KnownPoint, Reach};
use geom::cover::{Cover, ParamWindow};
use geom::{Curve3, Frame, Surface};
use geom_core::{Band, Point3, Tol, UnitVec3, Vec3};

const NAMES: [&str; 2] = ["review_far", "review_floor"];
fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}
fn p(x: f64, y: f64, z: f64) -> Point3<f64> {
    Point3::new(x, y, z)
}
fn plane(o: Point3<f64>, n: Vec3<f64>) -> Surface<f64> {
    let axis = n.normalize();
    Surface::Plane { frame: Frame::new(o, axis, axis.orthonormal_basis().0) }
}
fn line(a: Point3<f64>, b: Point3<f64>) -> (Curve3<f64>, (f64, f64)) {
    let (dir, len) = UnitVec3::chord(b - a);
    (Curve3::line(a, dir), (0.0, len))
}
fn polygon(vs: &[Point3<f64>]) -> Arc<Reach<f64>> {
    let edges: Vec<_> = (0..vs.len()).map(|i| line(vs[i], vs[(i + 1) % vs.len()])).collect();
    let cover = edges
        .iter()
        .map(|(c, (t0, t1))| c.cover_over(ParamWindow::new(*t0, *t1)).unwrap())
        .reduce(Cover::hull)
        .unwrap()
        .convex();
    let refs: Vec<_> = edges.iter().map(|(c, s)| (c, *s)).collect();
    Arc::new(Reach::of_face_region(cover, vs, &refs))
}
fn seg(z0: f64, z1: f64) -> Arc<Reach<f64>> {
    Arc::new(Reach::of_cover(Cover::segment(p(0.0, 0.0, z0), p(0.0, 0.0, z1)).unwrap()))
}
fn ground() -> Surface<f64> {
    plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0))
}

/// P4 (first report m1). Any point is a known point, by a caller's
/// numbers: still so, by decision D4 (the fence is a reason at the call).
#[test]
fn d_p4_any_point_is_known() {
    let q = p(7.0, 8.0, 9.0);
    let by_vertex = Reach::of_face_region(Cover::points(vec![p(0.0, 0.0, 0.0)]).unwrap(), &[q], &[]);
    let k: KnownPoint<f64> = by_vertex.known()[0];
    let some = claim::some_as(&by_vertex, k, &ground(), "review_some", band()).unwrap();
    eprintln!("D-P4 SomeNonzero at a point no geometry holds: side {:?} floor {}", some.side(), some.floor());
    let nan = Reach::of_face_region(Cover::points(vec![p(0.0, 0.0, 0.0)]).unwrap(), &[p(f64::NAN, 0.0, 0.0)], &[]);
    eprintln!("D-P4 a non-finite vertex is listed as known: {:?}", nan.known()[0].point());
}

/// P5 (first report m2). Containment at the boundary: monotone now.
#[test]
fn d_p5_containment_at_the_boundary() {
    let face = polygon(&[p(0.0, 0.0, 0.0), p(1.0, 0.0, 0.0), p(1.0, 1.0, 0.5), p(0.0, 1.0, 0.5)]);
    let against = plane(p(0.0, 0.0, -1.0), Vec3::new(0.0, 0.0, 1.0));
    let Ok(All::Nonzero(apart)) = claim::all_as(&face, &against, NAMES, band()) else { panic!() };
    let mut seen = Vec::new();
    for dz in [-3e-15, -1e-15, -3e-16, 0.0, 1e-15, 2.5e-15, 3.0e-15, 5e-15, 1e-3] {
        let part = polygon(&[p(0.0, 0.0, dz), p(1.0, 0.0, dz), p(1.0, 0.5, 0.25), p(0.0, 0.5, 0.25)]);
        let over = apart.over(&part).is_some();
        eprintln!("D-P5 part's low edge at z = {dz:e}: over = {over}");
        seen.push((dz, over));
    }
    // 1 + dz rounds to 1 for |dz| below half an ulp of 1, so -3e-16 passes
    // as the boundary itself: the stand-off read, not the comparison.
    for (dz, over) in seen {
        assert_eq!(over, 1.0 + dz >= 1.0, "dz = {dz:e}");
    }
}

/// D3 at the last subnormal: `at_least` reads a difference of one
/// subnormal as Zero, so "exactly" is exact to 4.9e-324.
#[test]
fn d_p12_exact_to_the_last_subnormal() {
    let tiny = f64::from_bits(1);
    let on = seg(0.0, 0.0);
    let Ok(All::Zero(zero)) = claim::all_as(&on, &ground(), NAMES, band()) else { panic!() };
    for (z0, z1) in [(0.0, 0.0), (-tiny, 0.0), (0.0, tiny), (-2.0 * tiny, 0.0), (0.0, 2.0 * tiny), (-3.0 * tiny, 0.0)] {
        eprintln!("D-P12 claim range [0, 0]; part [{z0:e}, {z1:e}]: over = {}", zero.over(&seg(z0, z1)).is_some());
    }
}

/// P10 (first report m4). The margin an `AllNonzero` holds.
/// P11 (N2). The band is held and read back.
#[test]
fn d_p10_margin_and_p11_band() {
    let face = polygon(&[p(0.0, 0.0, 1.0), p(1.0, 0.0, 1.0), p(1.0, 1.0, 3.0), p(0.0, 1.0, 3.0)]);
    let Ok(All::Nonzero(apart)) = claim::all_as(&face, &ground(), NAMES, band()) else { panic!() };
    eprintln!("D-P10 stand-offs 1..3: floor {} margin {:?}", apart.floor(), apart.margin());
    let Ok(All::Nonzero(loose)) = claim::all_as(&face, &ground(), NAMES, Band::rounding()) else { panic!() };
    eprintln!("D-P11 decided at Band::rounding(): band() reads {:?}", loose.band());
    assert_eq!(loose.band(), Band::rounding());
    assert_eq!(apart.band(), band());
    // What the mutants D1, D2, D3 change and no row reads:
    let k = face.known()[0];
    let at = apart.at(k).unwrap();
    assert_eq!(at.band(), band(), "at hands on the claim's band");
    assert!(at.against().shares_content_by(&ground(), |a, b| a == b), "and its carrier");
    let part = polygon(&[p(0.0, 0.0, 1.5), p(1.0, 0.0, 1.5), p(1.0, 1.0, 2.0)]);
    let moved = apart.over(&part).unwrap();
    assert!(Arc::ptr_eq(moved.reach(), &part), "over holds the part as its reach");
    assert!(moved.at(k).is_none(), "and no longer answers at the old reach's point");
}

/// The floor a claim holds beside the range end it came from.
#[test]
fn d_p13_the_floor_and_the_range_end() {
    let mut worst = 0.0f64;
    let mut rng = 0x9e3779b97f4a7c15u64;
    let mut next = || {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        (rng >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut above = 0;
    for _ in 0..20000 {
        let lo = 0.1 + 10.0 * next();
        let hi = lo + 10.0 * next();
        let Ok(All::Nonzero(c)) = claim::all_as(&seg(lo, hi), &ground(), NAMES, band()) else { panic!() };
        if c.floor() > lo {
            above += 1;
            worst = worst.max(c.floor() - lo);
        }
    }
    eprintln!("D-P13 floor above the range's low end in {above} of 20000 segments, by at most {worst:e}");
}

/// Refusals a signed carrier gives a non-finite point.
#[test]
fn d_p14_no_distance() {
    let lost = Reach::of_face_region(Cover::points(vec![p(0.0, 0.0, 1.0)]).unwrap(), &[p(f64::INFINITY, 0.0, 0.0)], &[]);
    let got = claim::some_as(&lost, lost.known()[0], &ground(), "review_some", band());
    eprintln!("D-P14 a point at infinity: {}", match got { Err(SomeRefused::NoDistance) => "NoDistance".into(), other => format!("{other:?}") });
}
