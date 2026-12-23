//! **A parted edge's crossing is stored with its tangent**
//! (`topo::boolean`'s slit, `crossing_named`), read off a finished body at
//! a dual over either base.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{
    Affine3, Bounds, Decide, Dual, Interval, Point2, Point3, Real, TangentSlot, Tol, Vec3,
};
use sweep::test_support::{at_rest, revolved_about_y_at};
use topo::boolean::{BooleanResult, subtract};
use topo::{AtRestPolicy, Body};

/// The unit bore of a tube about `y` over the heights `[0, 1]`, less a
/// full-turn keel that meets the bore along its circle at height 1/2, the
/// keel turned by `1 + p` about the axis and raised by `p`.
fn cut<T: Decide + Bounds + AtRestPolicy + core::fmt::Debug>(p: T) -> Body<T> {
    let (tol, c) = (Tol::witness(), T::from_f64);
    let ring = |points: &[(f64, f64)]| {
        let points = points
            .iter()
            .map(|&(x, y)| (Point2::new(c(x), c(y)), T::zero()))
            .collect();
        revolved_about_y_at::<T>(points, sweep::Revolution::Full, tol)
    };
    let tube = ring(&[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)]);
    let keel = ring(&[(1.0, 0.5), (1.2, 0.7), (1.2, 0.3)]);
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), c(1.0) + p);
    let turn = geom_core::test_support::rigid(&turn, tol);
    let keel = topo::transform_rigid(&keel, &turn).unwrap();
    let rise = Affine3::translation(Vec3::new(T::zero(), p, T::zero()));
    let rise = geom_core::test_support::rigid(&rise, tol);
    let keel = topo::transform_rigid(&keel, &rise).unwrap();
    match subtract(&at_rest(&tube, tol), &at_rest(&keel, tol), tol) {
        Ok(BooleanResult::Body(out)) => (*out.body).clone(),
        other => panic!("the keel's cut builds: {other:?}"),
    }
}

/// Every parameter `body` stores for an end at `(1, 1/2, 0)`, where the
/// bore's seam ruling crosses the keel's circle, with whether it is the
/// ruling's.
fn at_the_crossing<T: Decide + Bounds + AtRestPolicy>(body: &Body<T>) -> Vec<(bool, T)> {
    let mut out = Vec::new();
    for (key, _) in body.edges() {
        let edge = body.edge(key).unwrap();
        let curve = edge.certified().unwrap();
        let (t0, t1) = curve.params();
        for t in [t0, t1] {
            let p = curve.carrier().eval(t);
            let near = |x: T, y: f64| (x.lo() - y).abs() < 1e-7 && (x.hi() - y).abs() < 1e-7;
            if near(p.x, 1.0) && near(p.y, 0.5) && near(p.z, 0.0) {
                out.push((curve.carrier().as_line().is_some(), t));
            }
        }
    }
    out
}

/// **The bore's ruling and the keel's circle are parted where they cross,
/// each at a parameter that carries its tangent**: the circle's falls by
/// one as the keel turns under the ruling, and the ruling's height rises
/// with the keel. The slit's two sides of the circle are both read. Red
/// where the slit hands on either parameter with no tangent, or `meet`
/// does.
#[test]
fn a_parted_edges_crossing_moves_with_the_model() {
    let slot = TangentSlot(0);
    let over_f64: Vec<_> = at_the_crossing(&cut(Dual::variable(0.0)))
        .into_iter()
        .map(|(ruling, t)| (ruling, t.slot(slot).unwrap()))
        .map(|(ruling, x)| (ruling, (x, x)))
        .collect();
    let over_interval: Vec<_> = at_the_crossing(&cut(Dual::variable(Interval::zero())))
        .into_iter()
        .map(|(ruling, t)| (ruling, t.slot(slot).unwrap()))
        .map(|(ruling, x)| (ruling, (x.lo(), x.hi())))
        .collect();
    for (scalar, read) in [("f64", over_f64), ("Interval", over_interval)] {
        assert!(
            read.iter().filter(|(ruling, _)| *ruling).count() == 2
                && read.iter().filter(|(ruling, _)| !ruling).count() == 4,
            "over {scalar}: two pieces of the ruling, two of each side: {read:?}"
        );
        for (ruling, (lo, hi)) in read {
            let want = if ruling { 1.0 } else { -1.0 };
            assert!(
                (lo - want).abs() < 1e-7 && (hi - want).abs() < 1e-7,
                "over {scalar}: {lo}..{hi}, not {want}, ruling {ruling}"
            );
        }
    }
}
