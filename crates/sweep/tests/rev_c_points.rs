//! What `BodyMaterial::place` answers over a wide point, one solid deciding
//! and another undecided (a review of PR 11074).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::k_stats::Bracket;
use geom_core::{Band, Decide, Interval, Point3, Real, Tol};
use topo::{AtRestPolicy, Body, SolidContainment};

type B3 = [(f64, f64); 3];
fn body<T: Decide + AtRestPolicy>(of: &[B3]) -> Body<T> {
    let tol = Tol::witness();
    let mut all = sweep::test_support::brick::<T>(of[0][0], of[0][1], of[0][2], tol);
    for b in &of[1..] {
        topo::graft_disjoint_all_keyed(
            &mut all,
            &sweep::test_support::brick::<T>(b[0], b[1], b[2], tol),
        )
        .unwrap();
    }
    all
}

/// A point box on `a`'s top over its whole width, and half inside `b`: at
/// x < 0.5 the point is on the boundary, at x > 0.5 inside.
#[test]
fn a_wide_point_on_one_solid_and_part_inside_another() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let a: B3 = [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)];
    let b: B3 = [(0.5, 2.0), (-1.0, 2.0), (-1.0, 2.0)];
    for of in [[a, b], [b, a]] {
        let f = body::<f64>(&of);
        for x in [0.3, 0.7] {
            let q = Point3::new(x, 0.5, 1.0);
            println!(
                "@@f64 {x}: {:?}",
                topo::test_support::point_in_solid_both_ways(&f, &[q], band, tol)
            );
        }
        let i = body::<Interval>(&of);
        let q = Point3::new(
            Interval::from_bounds(0.3, 0.7),
            Interval::from_f64(0.5),
            Interval::from_f64(1.0),
        );
        let br = Bracket::open();
        let got = topo::BodyMaterial::of(&i).unwrap().place(q, band, tol);
        let rec = br.finish();
        println!(
            "@@Interval [.3,.7] place: {got:?} escalations left {}",
            rec.escalations.len()
        );
        let br = Bracket::open();
        let got = topo::test_support::point_in_solid_both_ways(&i, &[q], band, tol);
        let rec = br.finish();
        println!(
            "@@Interval both ways: {got:?} escalations left {}",
            rec.escalations.len()
        );
        assert_ne!(
            got[0].1,
            Ok(SolidContainment::OnBoundary),
            "part of the box is inside b"
        );
    }
}
