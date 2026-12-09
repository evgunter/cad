//! Probe: the rim-star class at every op.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use crate::common::germ_pair::{repose, spin};
use geom_core::{Tol, Vec3};
use sweep::test_support::finished;
use topo::{Body, BooleanResult};

const PHI: f64 = 0.4;

fn rod(z0: f64, z1: f64) -> Body<f64> {
    use sweep::{ExtrudeSide, Extrusion, extrude};
    let tol = Tol::witness();
    let lp = profile::circle(geom_core::Point2::new(0.0, 0.0), 1.0, tol).unwrap();
    let plane = profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, z0));
    let p = profile::Profile::new(plane, vec![lp.into()])
        .validate(tol)
        .unwrap();
    let b = extrude(
        &p,
        Extrusion::Distance {
            depth: z1 - z0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body;
    spin(&b, Vec3::new(0.0, 0.0, 1.0), PHI)
}

fn across(b: &Body<f64>) -> Body<f64> {
    spin(b, Vec3::new(1.0, 0.0, 0.0), -PI / 2.0)
}

fn body(r: Result<BooleanResult<f64>, topo::BooleanError>, what: &str) -> Body<f64> {
    r.unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .body()
        .expect("a body")
        .body
        .clone()
        .into_body()
}

fn brick(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    finished("brick", sweep::test_support::brick::<f64>(x, y, z, tol), tol)
}

/// A slab `[−3,3]×[−9,9]×z` turned about `x` so its face `z = 0` is
/// `z = tan(a)·y`.
fn slab(z: (f64, f64), a: f64) -> topo::AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        "slab",
        spin(
            &sweep::test_support::brick::<f64>((-3.0, 3.0), (-9.0, 9.0), z, tol),
            Vec3::new(1.0, 0.0, 0.0),
            a,
        ),
        tol,
    )
}

fn fin(b: Body<f64>) -> topo::AtRestBody<f64> {
    finished("x", b, Tol::witness())
}

pub(crate) fn square_mouth() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::subtract(&brick((-3.0, 3.0), (-3.0, 3.0), (0.0, 3.0)), &fin(rod(-1.0, 4.0)), tol),
        "mouth",
    )
}

pub(crate) fn foot() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::union(&brick((-3.0, 3.0), (-3.0, 3.0), (-3.0, 0.0)), &fin(rod(0.0, 3.0)), tol),
        "foot",
    )
}

pub(crate) fn steep_mouth() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::subtract(&slab((0.0, 3.0), 2.0_f64.atan()), &fin(rod(-9.0, 9.0)), tol),
        "steep mouth",
    )
}

pub(crate) fn steep_end() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::intersect(&slab((0.0, 3.0), 2.0_f64.atan()), &fin(rod(-9.0, 9.0)), tol),
        "steep end",
    )
}

pub(crate) fn steep_foot() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::union(
            &slab((-3.0, 0.0), 2.0_f64.atan()),
            &fin(body(
                topo::intersect(&slab((-1.5, 3.0), 2.0_f64.atan()), &fin(rod(-9.0, 9.0)), tol),
                "sunk rod",
            )),
            tol,
        ),
        "steep foot",
    )
}

/// A foot about `y`: a plate `y ∈ [−2, 0]` and a rod about `y` over `[0, 4]`.
pub(crate) fn foot_y() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::union(
            &brick((-2.5, 2.5), (-2.0, 0.0), (-2.0, 2.0)),
            &fin(across(&rod(0.0, 4.0))),
            tol,
        ),
        "foot about y",
    )
}

/// A rod about `y` over `[−4, 4]` cut obliquely by `z = y/2`, keeping `z ≤ y/2`.
pub(crate) fn oblique_rod() -> Body<f64> {
    let tol = Tol::witness();
    body(
        topo::intersect(&slab((-3.0, 0.0), 0.5_f64.atan()), &fin(across(&rod(-4.0, 4.0))), tol),
        "oblique rod",
    )
}

fn answer(r: &Result<BooleanResult<f64>, topo::BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(out)) => format!(
            "ok solids={} V={} E={} F={}",
            out.body.solids().count(),
            out.body.vertices().count(),
            out.body.edges().count(),
            out.body.faces().count()
        ),
        Ok(other) => format!("ok {other:?}"),
        Err(topo::BooleanError::NodeUnbuilt { why, .. }) => format!("NodeUnbuilt({why:?})"),
        Err(topo::BooleanError::ClassificationInvariant { what }) => format!("INV {what}"),
        Err(e) => format!("ERR {:?} {}", e.kind(), format!("{e:?}").chars().take(300).collect::<String>()),
    }
}

#[test]
#[ignore = "probe"]
fn probe_the_class() {
    let tol = Tol::witness();
    let poses: Vec<(&str, Body<f64>, Vec<(&str, Body<f64>)>)> = vec![
        (
            "mouth",
            square_mouth(),
            vec![
                ("through", across(&rod(-4.0, 4.0))),
                ("cap+", across(&rod(0.0, 4.0))),
                ("cap-", across(&rod(-4.0, 0.0))),
            ],
        ),
        (
            "foot",
            foot(),
            vec![
                ("through", across(&rod(-4.0, 4.0))),
                ("cap+", across(&rod(0.0, 4.0))),
                ("cap-", across(&rod(-4.0, 0.0))),
            ],
        ),
        (
            "steep mouth",
            steep_mouth(),
            vec![("cap+ (opposite gaps)", across(&rod(0.0, 4.0)))],
        ),
        (
            "steep end",
            steep_end(),
            vec![
                ("through", across(&rod(-4.0, 4.0))),
                ("cap+", across(&rod(0.0, 4.0))),
                ("cap-", across(&rod(-4.0, 0.0))),
            ],
        ),
        (
            "steep foot",
            steep_foot(),
            vec![
                ("through", across(&rod(-4.0, 4.0))),
                ("cap+", across(&rod(0.0, 4.0))),
                ("cap-", across(&rod(-4.0, 0.0))),
            ],
        ),
        ("mouth", square_mouth(), vec![("foot about y", foot_y()), ("oblique rod", oblique_rod())]),
    ];
    for (name, x, partners) in poses {
        for (pname, y) in partners {
            for (posed, x, y) in [("direct", x.clone(), y.clone()), ("re-posed", repose(&x), repose(&y))] {
                let (x, y) = (fin(x), fin(y));
                for (op, r) in [
                    ("x∪y", topo::union(&x, &y, tol)),
                    ("y∪x", topo::union(&y, &x, tol)),
                    ("x∩y", topo::intersect(&x, &y, tol)),
                    ("y∩x", topo::intersect(&y, &x, tol)),
                    ("x∖y", topo::subtract(&x, &y, tol)),
                    ("y∖x", topo::subtract(&y, &x, tol)),
                ] {
                    eprintln!("{name} / {pname} / {posed} / {op}: {}", answer(&r));
                }
            }
        }
    }
}
