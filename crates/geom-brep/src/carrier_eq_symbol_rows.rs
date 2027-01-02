//! **What the carriers' own data prove of two carriers in the symbols**
//! ([`crate::carrier_eq::pair_door_reading`], the reading the replay
//! proves a row on): every pair here is one carrier by its numbers, and proven
//! only where no value of the variables parts the two.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::sym::deferred::{discharge, with_deferred_session};
use geom_core::{
    Band, ParamSymbol, Point3, Real as _, Sym, SymBudget, SymRetry, SymRules, Tol, UnitVec3, Vec3,
};

use crate::carrier_eq::pair_door_reading;
use crate::{CarrierDesc, CarrierRelation, CarrierVerdict, ConsumedExtent, ExtentBall};

type S = Sym<f64>;

fn var(name: &str, at: f64) -> S {
    Sym::param(ParamSymbol::new(test_utils::symbol_id(name)), at)
}

/// The relation the pair reads and whether the symbols prove it; `None`
/// where it reads as no one carrier.
fn read(pair: impl FnOnce() -> [CarrierDesc<S>; 2]) -> Option<(CarrierRelation, bool)> {
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 64,
    };
    with_deferred_session(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
        let i = S::from_f64;
        let [a, b] = pair();
        let frame = geom::Frame::new(
            Point3::new(i(0.3), i(0.2), i(0.7)),
            Vec3::new(i(0.0), i(0.0), i(1.0)),
            Vec3::new(i(1.0), i(0.0), i(0.0)),
        );
        let ball = ExtentBall::of_cover(&geom::cover::Cover::sphere(&frame, i(1.5)).unwrap());
        let band = Band::linear(Tol::witness()).unwrap();
        match pair_door_reading(&a, &b, &ConsumedExtent::new(ball), band)
            .ok()?
            .verdict()
        {
            CarrierVerdict::Holds { relation, margin } => Some((relation, discharge(margin))),
            _ => None,
        }
    })
    .0
}

fn axis(flip: bool) -> UnitVec3<S> {
    let i = S::from_f64;
    let z = if flip { -1.0 } else { 1.0 };
    UnitVec3::along(Vec3::new(i(0.0), i(0.0), i(z)))
}

/// The axis `z` turned by the variable `name`, zero by its value.
fn leaning(name: &str) -> UnitVec3<S> {
    let (s, c) = var(name, 0.0).sin_cos();
    UnitVec3::along(Vec3::new(s, S::from_f64(0.0), c))
}

fn at(x: S) -> Point3<S> {
    Point3::new(x, S::from_f64(0.0), S::from_f64(0.0))
}

fn sphere(x: S, radius: S, outward: bool) -> CarrierDesc<S> {
    CarrierDesc::Sphere {
        center: at(x),
        radius,
        outward,
    }
}

fn cone(x: S, axis: UnitVec3<S>, half_angle: S, outward: bool) -> CarrierDesc<S> {
    CarrierDesc::Cone {
        apex: at(x),
        axis,
        slope: geom::ConeSlope::fixture_half_angle(half_angle),
        outward,
    }
}

fn torus(x: S, axis: UnitVec3<S>, major: S, minor: S, outward: bool) -> CarrierDesc<S> {
    CarrierDesc::Torus {
        center: at(x),
        axis,
        ring: geom::RingTorus::fixture(major, minor, Tol::witness()),
        outward,
    }
}

fn plane(x: S, normal: UnitVec3<S>) -> CarrierDesc<S> {
    CarrierDesc::Plane(crate::PlaneDesc {
        origin: Point3::new(S::from_f64(0.0), S::from_f64(0.0), x),
        normal: normal.get(),
    })
}

#[test]
fn the_carriers_data_prove_one_carrier_only_where_no_variable_parts_them() {
    use CarrierRelation::{SameOpposite, SameOriented};
    let zero = || S::from_f64(0.0);
    let (r, q) = (|| var("r", 0.5), || var("q", 0.5));
    let (big, wide) = (|| var("big", 2.0), || var("wide", 2.0));
    let slid = || var("slid", 0.0);
    let one = Some((SameOriented, true));
    let by_value = Some((SameOriented, false));
    type Pair = Box<dyn Fn() -> [CarrierDesc<S>; 2]>;
    type Row = (&'static str, Pair, Option<(CarrierRelation, bool)>);
    let rows: Vec<Row> = vec![
        (
            "one sphere",
            Box::new(move || [sphere(slid(), r(), true), sphere(slid(), r(), true)]),
            one,
        ),
        (
            "a sphere and its cavity",
            Box::new(move || [sphere(zero(), r(), true), sphere(zero(), r(), false)]),
            Some((SameOpposite, true)),
        ),
        (
            "spheres of two radii",
            Box::new(move || [sphere(zero(), r(), true), sphere(zero(), q(), true)]),
            by_value,
        ),
        (
            "spheres of two centres",
            Box::new(move || [sphere(slid(), r(), true), sphere(zero(), r(), true)]),
            by_value,
        ),
        (
            "spheres of far radii",
            Box::new(move || [sphere(zero(), r(), true), sphere(zero(), big(), true)]),
            None,
        ),
        (
            "one cone",
            Box::new(move || {
                [
                    cone(slid(), axis(false), r(), true),
                    cone(slid(), axis(false), r(), true),
                ]
            }),
            one,
        ),
        (
            "cones of two angles",
            Box::new(move || {
                [
                    cone(zero(), axis(false), r(), true),
                    cone(zero(), axis(false), q(), true),
                ]
            }),
            by_value,
        ),
        (
            "cones of two apexes",
            Box::new(move || {
                [
                    cone(slid(), axis(false), r(), true),
                    cone(zero(), axis(false), r(), true),
                ]
            }),
            by_value,
        ),
        (
            "cones of two axes",
            Box::new(move || {
                [
                    cone(zero(), axis(false), r(), true),
                    cone(zero(), leaning("lean"), r(), true),
                ]
            }),
            by_value,
        ),
        (
            "a cone and its bore",
            Box::new(move || {
                [
                    cone(zero(), axis(false), r(), true),
                    cone(zero(), axis(false), r(), false),
                ]
            }),
            Some((SameOpposite, true)),
        ),
        (
            "a cone under its reversed axis",
            Box::new(move || {
                [
                    cone(zero(), axis(false), r(), true),
                    cone(zero(), axis(true), r(), true),
                ]
            }),
            one,
        ),
        (
            "one torus",
            Box::new(move || {
                [
                    torus(slid(), axis(false), big(), r(), true),
                    torus(slid(), axis(false), big(), r(), true),
                ]
            }),
            one,
        ),
        (
            "tori of two rings",
            Box::new(move || {
                [
                    torus(zero(), axis(false), big(), r(), true),
                    torus(zero(), axis(false), wide(), r(), true),
                ]
            }),
            by_value,
        ),
        (
            "tori of two tubes",
            Box::new(move || {
                [
                    torus(zero(), axis(false), big(), r(), true),
                    torus(zero(), axis(false), big(), q(), true),
                ]
            }),
            by_value,
        ),
        (
            "tori of two axes",
            Box::new(move || {
                [
                    torus(zero(), axis(false), big(), r(), true),
                    torus(zero(), leaning("lean"), big(), r(), true),
                ]
            }),
            by_value,
        ),
        (
            "a torus and its cavity",
            Box::new(move || {
                [
                    torus(zero(), axis(false), big(), r(), true),
                    torus(zero(), axis(false), big(), r(), false),
                ]
            }),
            Some((SameOpposite, true)),
        ),
        (
            "a torus under its reversed axis",
            Box::new(move || {
                [
                    torus(zero(), axis(false), big(), r(), true),
                    torus(zero(), axis(true), big(), r(), true),
                ]
            }),
            one,
        ),
        (
            "one plane",
            Box::new(move || [plane(slid(), axis(false)), plane(slid(), axis(false))]),
            one,
        ),
        (
            "one plane faced both ways",
            Box::new(move || [plane(slid(), axis(false)), plane(slid(), axis(true))]),
            Some((SameOpposite, true)),
        ),
        (
            "two planes of one height by value",
            Box::new(move || [plane(slid(), axis(false)), plane(zero(), axis(false))]),
            by_value,
        ),
        (
            "two planes of two leans",
            Box::new(move || [plane(zero(), axis(false)), plane(zero(), leaning("lean"))]),
            by_value,
        ),
        (
            "a sphere and a cone",
            Box::new(move || {
                [
                    sphere(zero(), r(), true),
                    cone(zero(), axis(false), r(), true),
                ]
            }),
            None,
        ),
    ];
    let wrong: Vec<_> = rows
        .iter()
        .map(|(what, pair, want)| (what, read(pair), want))
        .filter(|(_, got, want)| got != *want)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **No datum and no side is summed away**: pairs whose parting one datum
/// could trade against another or a side could hide, each proven only where
/// the two are one surface at every value.
#[test]
fn no_datum_and_no_side_is_summed_away() {
    use CarrierRelation::SameOriented;
    let zero = || S::from_f64(0.0);
    let (r, big) = (|| var("r", 0.5), || var("big", 2.0));
    let s = || var("slid", 0.0);
    let by_value = Some((SameOriented, false));
    type Pair = Box<dyn Fn() -> [CarrierDesc<S>; 2]>;
    type Row = (&'static str, Pair, Option<(CarrierRelation, bool)>);
    let rows: Vec<Row> = vec![
        (
            "tori of two centres",
            Box::new(move || {
                [
                    torus(s(), axis(false), big(), r(), true),
                    torus(zero(), axis(false), big(), r(), true),
                ]
            }),
            by_value,
        ),
        (
            "tori trading ring for tube",
            Box::new(move || {
                [
                    torus(zero(), axis(false), big() + s(), r() - s(), true),
                    torus(zero(), axis(false), big(), r(), true),
                ]
            }),
            by_value,
        ),
        (
            "spheres tangent inside, the centre's slide the radius's",
            Box::new(move || [sphere(s(), r() - s(), true), sphere(zero(), r(), true)]),
            by_value,
        ),
        (
            "spheres tangent inside, the other side",
            Box::new(move || {
                [
                    sphere(zero() - s(), r() + s(), true),
                    sphere(zero(), r(), true),
                ]
            }),
            by_value,
        ),
        (
            "cones trading apex for angle",
            Box::new(move || {
                [
                    cone(s(), axis(false), r() + s(), true),
                    cone(zero(), axis(false), r(), true),
                ]
            }),
            by_value,
        ),
        (
            "cones of leaning reversed axes",
            Box::new(move || {
                [
                    cone(zero(), axis(true), r(), true),
                    cone(zero(), leaning("lean"), r(), true),
                ]
            }),
            by_value,
        ),
        (
            "planes whose slide is squared",
            Box::new(move || [plane(s() * s(), axis(false)), plane(zero(), axis(false))]),
            by_value,
        ),
        (
            "one plane, its height spelled two ways",
            Box::new(move || {
                [
                    plane((s() + r()) * (s() - r()), axis(false)),
                    plane(s() * s() - r() * r(), axis(false)),
                ]
            }),
            Some((SameOriented, true)),
        ),
    ];
    let wrong: Vec<_> = rows
        .iter()
        .map(|(w, p, want)| (w, read(p), want))
        .filter(|(_, g, w)| g != *w)
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A ball past the budget hides no proof**: the centre and reach of the
/// ball are read only against the normals' cross product, so where that is
/// zero in the symbols a ball whose own form outgrows the budget still
/// proves one plane, cone or torus.
#[test]
fn a_ball_past_the_budget_still_proves_one_carrier() {
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 64,
    };
    let i = S::from_f64;
    // (x0 + … + x39)² holds 820 terms.
    let huge = || {
        let sum = (0..40).fold(i(0.0), |all, k| all + var(&format!("x{k}"), 0.01));
        sum * sum
    };
    type Pair = Box<dyn Fn() -> [CarrierDesc<S>; 2]>;
    let (h, r, big) = (|| var("h", 0.2), || var("r", 0.5), || var("big", 2.0));
    let pairs: Vec<(&str, Pair)> = vec![
        (
            "plane",
            Box::new(move || {
                [
                    plane(h() + r(), leaning("lean")),
                    plane(r() + h(), leaning("lean")),
                ]
            }),
        ),
        (
            "cone",
            Box::new(move || {
                [
                    cone(h(), leaning("lean"), r(), true),
                    cone(h(), leaning("lean"), r(), true),
                ]
            }),
        ),
        (
            "torus",
            Box::new(move || {
                [
                    torus(h(), leaning("lean"), big(), r(), true),
                    torus(h(), leaning("lean"), big(), r(), true),
                ]
            }),
        ),
    ];
    for (what, pair) in pairs {
        let proven =
            with_deferred_session(budget, SymRules::shipped(), SymRetry::kept_atom(), || {
                let [a, b] = pair();
                let frame = geom::Frame::new(
                    Point3::new(huge(), i(0.2), huge()),
                    Vec3::new(i(0.0), i(0.0), i(1.0)),
                    Vec3::new(i(1.0), i(0.0), i(0.0)),
                );
                let ball = ExtentBall::of_cover(
                    &geom::cover::Cover::sphere(&frame, i(1.0) + huge()).unwrap(),
                );
                let band = Band::linear(Tol::witness()).unwrap();
                match pair_door_reading(&a, &b, &ConsumedExtent::new(ball), band)
                    .unwrap()
                    .verdict()
                {
                    CarrierVerdict::Holds { margin, .. } => discharge(margin),
                    other => panic!("{what}: {other:?}"),
                }
            })
            .0;
        assert!(proven, "{what}");
    }
}
