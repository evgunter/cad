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
            &slab((-9.0, 0.0), 2.0_f64.atan()),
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

fn repose_map() -> geom_core::Affine3<f64> {
    let r = geom_core::Affine3::rotation_about_axis(
        geom_core::Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 2.0, 3.0).normalize(),
        0.7,
    );
    geom_core::Affine3::from_parts(r.linear, r.translation + Vec3::new(0.3, -0.45, 0.6))
}

fn measure(r: &Result<BooleanResult<f64>, topo::BooleanError>, want: f64, nodes: [geom_core::Point3<f64>; 2]) -> String {
    let tol = Tol::witness();
    let out = match r {
        Ok(BooleanResult::Body(out)) => out,
        Ok(BooleanResult::Empty) => return format!("Empty (want {want:.6})"),
        other => return answer(other),
    };
    let body = &out.body;
    let m = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol)).unwrap();
    let verr = m.enclosure.volume - want;
    let vok = verr.abs() <= m.enclosure.volume_pad + 1e-9;
    let valence = |v| body.half_edges().filter(|(_, h)| h.start == v).count();
    let at = |n: geom_core::Point3<f64>| {
        body.vertex_points()
            .filter(|(_, p)| (*p - n).norm() < 1e-9)
            .map(|(v, _)| valence(v))
            .collect::<Vec<_>>()
    };
    let kinds: Vec<String> = out
        .contacts()
        .rows()
        .iter()
        .map(|c| {
            let k = format!("{:?}", c.record.kind());
            k.split('(').next().unwrap().to_string()
        })
        .collect();
    let keys = |n: geom_core::Point3<f64>| {
        let near: Vec<_> = body
            .vertex_points()
            .filter(|(_, p)| (*p - n).norm() < 1e-9)
            .map(|(v, _)| v)
            .collect();
        body.vertices()
            .filter(|(v, _)| near.contains(v))
            .map(|(_, v)| format!("{:?}", v.point))
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    };
    let t3 = topo::validate_geometric(body, tol).is_ok();
    let t3p = match topo::validate_pseudomanifold(body, out.contacts(), tol) {
        Ok(_) => "ok".to_string(),
        Err(e) => format!("{:?}", e.iter().map(|x| format!("{x:?}").chars().take(60).collect::<String>()).collect::<Vec<_>>()),
    };
    format!(
        "vol {} ({verr:+.2e}) solids={} nodes={:?}/{:?} keys={}/{} records={kinds:?} t3={t3} t3'={t3p}",
        if vok { "OK" } else { "BAD" },
        body.solids().count(),
        at(nodes[0]),
        at(nodes[1]),
        keys(nodes[0]),
        keys(nodes[1]),
    )
}

#[test]
#[ignore = "probe"]
fn probe_the_class_measured() {
    let tol = Tol::witness();
    let s5 = 5.0_f64.sqrt();
    let rods = |vs: [f64; 3]| {
        vec![
            ("through", across(&rod(-4.0, 4.0)), 8.0 * PI, vs[0]),
            ("cap+", across(&rod(0.0, 4.0)), 4.0 * PI, vs[1]),
            ("cap-", across(&rod(-4.0, 0.0)), 4.0 * PI, vs[2]),
        ]
    };
    let only = std::env::var("PROBE_POSE").ok();
    let mouth_s = 3.0 * PI - 8.0 / 3.0;
    let foot_s = 3.0 * PI + 8.0 / 3.0;
    let mut mouth_partners = rods([mouth_s, mouth_s / 2.0, mouth_s / 2.0]);
    mouth_partners.push(("foot about y", foot_y(), 40.0 + 4.0 * PI, 20.0 + PI / 2.0 - 4.0 / 3.0));
    mouth_partners.push(("oblique rod", oblique_rod(), 4.0 * PI, 1.5 * PI - 5.0 / 3.0));
    let poses: Vec<(&str, Body<f64>, f64, Vec<(&str, Body<f64>, f64, f64)>)> = vec![
        ("mouth", square_mouth(), 108.0 - 3.0 * PI, mouth_partners),
        ("foot", foot(), 108.0 + 3.0 * PI, rods([foot_s, foot_s / 2.0, foot_s / 2.0])),
        (
            "steep mouth",
            steep_mouth(),
            324.0 - 3.0 * s5 * PI,
            vec![("cap+ (opposite gaps)", across(&rod(0.0, 4.0)), 4.0 * PI, 0.0)],
        ),
        ("steep end", steep_end(), 3.0 * s5 * PI, rods([8.0 / 3.0, 1.0 / 3.0, 7.0 / 3.0])),
        (
            "steep foot",
            steep_foot(),
            972.0 + 3.0 * s5 * PI,
            rods([4.0 * PI + 8.0 / 3.0, 4.0 * PI, 8.0 / 3.0]),
        ),
    ];
    let place = repose_map();
    for (name, x, vx, partners) in poses {
        if only.as_deref().is_some_and(|o| o != name) {
            continue;
        }
        for (pname, y, vy, sh) in partners {
            for (posed, x, y, nodes) in [
                ("direct", x.clone(), y.clone(), [geom_core::Point3::new(1.0, 0.0, 0.0), geom_core::Point3::new(-1.0, 0.0, 0.0)]),
                ("re-posed", repose(&x), repose(&y), [place.transform_point(geom_core::Point3::new(1.0, 0.0, 0.0)), place.transform_point(geom_core::Point3::new(-1.0, 0.0, 0.0))]),
            ] {
                let (x, y) = (fin(x), fin(y));
                for (op, r, want) in [
                    ("x∪y", topo::union(&x, &y, tol), vx + vy - sh),
                    ("y∪x", topo::union(&y, &x, tol), vx + vy - sh),
                    ("x∩y", topo::intersect(&x, &y, tol), sh),
                    ("y∩x", topo::intersect(&y, &x, tol), sh),
                    ("x∖y", topo::subtract(&x, &y, tol), vx - sh),
                    ("y∖x", topo::subtract(&y, &x, tol), vy - sh),
                ] {
                    eprintln!("{name} / {pname} / {posed} / {op}: {}", measure(&r, want, nodes));
                }
            }
        }
    }
}
