//! Review probes.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::common::operands::about_y;
use crate::line_contact_support::{circle, circle_at, records_of, rect, tol};
use core::f64::consts::PI;
use geom_core::{Affine3, Point3, UnitVec3, Vec3};
use profile::{ProfileLoop, SketchPlane};
use sweep::test_support::{extruded, sketch_from_axes};
use topo::{AtRestBody, Body, BooleanResult, Built};

type Got = Result<BooleanResult<f64>, topo::BooleanError>;
fn done(b: Body<f64>) -> AtRestBody<f64> {
    topo::finish(Built::of(b), tol()).unwrap()
}
fn prism(l: Vec<ProfileLoop<f64>>, z: f64, h: f64) -> AtRestBody<f64> {
    done(extruded(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, z)),
        l,
        h,
        tol(),
    ))
}
fn boss_l(l: Vec<ProfileLoop<f64>>, x: f64, z: f64) -> AtRestBody<f64> {
    let plane = sketch_from_axes(
        Point3::new(x, 0.0, z),
        Vec3::unit_y(),
        Vec3::unit_z(),
        tol(),
    );
    done(extruded(plane, l, 1.0, tol()))
}
fn show(what: &str, got: Got) -> Option<AtRestBody<f64>> {
    match got {
        Ok(BooleanResult::Body(r)) => {
            let v = topo::validate_pseudomanifold(&r.body, r.body.records(), tol());
            println!(
                "## {what}: BUILDS solids={} t3p={}",
                r.body.solids().count(),
                match v {
                    Ok(_) => "ok".into(),
                    Err(e) => format!("{e:?}").chars().take(300).collect::<String>(),
                }
            );
            for l in records_of(&r.body) {
                println!("     {l}");
            }
            Some(r.body)
        }
        Ok(_) => {
            println!("## {what}: EMPTY");
            None
        }
        Err(e) => {
            println!(
                "## {what}: REFUSES {}",
                format!("{e:?}").chars().take(260).collect::<String>()
            );
            None
        }
    }
}
fn split(what: &str, b: &AtRestBody<f64>, o: Point3<f64>, n: UnitVec3<f64>) {
    let plane = topo::splitting::SplitPlane {
        origin: o,
        normal: n,
    };
    match topo::split(b, &plane, tol()) {
        Ok(cut) => {
            for (s, side) in [("above", cut.above.body()), ("below", cut.below.body())] {
                println!("## {what} split {s}:");
                if let Some(b) = side {
                    for l in records_of(b) {
                        println!("     {l}");
                    }
                }
            }
        }
        Err(e) => println!(
            "## {what} split REFUSES {}",
            format!("{e:?}").chars().take(260).collect::<String>()
        ),
    }
}
fn tests(name: &str, t: &AtRestBody<f64>) {
    let big = || rect(-5.0, -5.0, 5.0, 5.0);
    for (w, z, h) in [
        ("top", 0.6, 1.0),
        ("thin", 0.45, 0.1),
        ("thick", 0.25, 0.5),
        ("bottom", -1.0, 1.4),
    ] {
        let tool = prism(vec![big()], z, h);
        let less = show(&format!("{name} less {w}"), topo::subtract(t, &tool, tol()));
        show(
            &format!("{name} meet {w}"),
            topo::intersect(t, &tool, tol()),
        );
        show(
            &format!("{w} meet {name}"),
            topo::intersect(&tool, t, tol()),
        );
        if let Some(l) = less {
            let bite = prism(vec![rect(0.9, 0.05, 1.1, 0.5)], 0.1, 0.8);
            show(
                &format!("{name} less {w} less bite"),
                topo::subtract(&l, &bite, tol()),
            );
            let bite = prism(vec![rect(0.9, -0.1, 1.1, 0.12)], 0.12, 0.15);
            show(
                &format!("{name} less {w} less lower end"),
                topo::subtract(&l, &bite, tol()),
            );
        }
    }
    // cuts through the end's own point
    let c = PI / 4.0;
    let rect_y = |lo: f64, hi: f64| rect(0.5, lo, 1.5, hi);
    show(
        &format!("{name} less y>0 half round the end"),
        topo::subtract(t, &prism(vec![rect_y(0.0, 0.2)], 0.7, 0.2), tol()),
    );
    show(
        &format!("{name} less block from the end up"),
        topo::subtract(t, &prism(vec![rect_y(-0.1, 0.12)], 0.8, 0.5), tol()),
    );
    show(
        &format!("{name} less block to just past the end"),
        topo::subtract(t, &prism(vec![rect_y(-0.1, 0.12)], 0.8 - 1e-3, 0.5), tol()),
    );
    let nz = |y: f64, z: f64| UnitVec3::squared(Vec3::new(0.0, y, z));
    split(
        &format!("{name} oblique through the end"),
        t,
        Point3::new(1.0, 0.0, 0.8),
        nz(c.sin(), c.cos()),
    );
    split(
        &format!("{name} along the line"),
        t,
        Point3::new(1.0, 0.0, 0.0),
        nz(1.0, 0.0),
    );
    split(
        &format!("{name} oblique"),
        t,
        Point3::new(1.0, 0.0, 0.5),
        nz(c.sin(), c.cos()),
    );
}

#[test]
fn boss() {
    for (seam, sn) in [(0.0, "off"), (PI / 2.0, "on")] {
        let d = prism(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0);
        let b = boss_l(vec![circle((0.0, 0.0), 0.3, seam)], 1.0, 0.5);
        for (o, p, q) in [("d+b", &d, &b), ("b+d", &b, &d)] {
            let name = format!("boss/{sn}/{o}");
            show(&format!("{name} less"), topo::subtract(p, q, tol()));
            show(&format!("{name} meet"), topo::intersect(p, q, tol()));
            if let Some(t) = show(&name, topo::union(p, q, tol())) {
                tests(&name, &t);
            }
        }
    }
}
#[test]
fn rods() {
    // a short rod beside a disc: two parallel cylinders, the rims square to the line
    let d = prism(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0);
    for (seam, sn) in [(PI / 2.0, "off"), (0.0, "on")] {
        let b = prism(vec![circle((1.3, 0.0), 0.3, seam)], 0.2, 0.6);
        for (o, p, q) in [("d+b", &d, &b), ("b+d", &b, &d)] {
            let name = format!("rod/{sn}/{o}");
            if let Some(t) = show(&name, topo::union(p, q, tol())) {
                tests(&name, &t);
            }
        }
    }
    // a rod inside a bore, tangent internally
    let ring = prism(
        vec![
            rect(-3.0, -3.0, 3.0, 3.0),
            circle((0.0, 0.0), 1.0, PI / 2.0),
        ],
        0.0,
        1.0,
    );
    let b = prism(vec![circle((0.7, 0.0), 0.3, PI / 2.0)], 0.2, 0.6);
    for (o, p, q) in [("r+b", &ring, &b), ("b+r", &b, &ring)] {
        let name = format!("inner/{o}");
        if let Some(t) = show(&name, topo::union(p, q, tol())) {
            tests(&name, &t);
        }
    }
}
/// Holes in the face at the line, and walls split into several.
#[test]
fn trims() {
    let hole = |z: f64, r: f64| boss_l(vec![circle((0.0, 0.0), r, 0.3)], 0.5, z);
    let b = boss_l(vec![circle((0.0, 0.0), 0.3, 0.0)], 1.0, 0.5);
    let d = prism(
        vec![circle_at((0.0, 0.0), 1.0, &[-1.0, 1.0, 2.5])],
        0.0,
        1.0,
    );
    for (w, z, r) in [
        ("hole at the upper end", 0.8, 0.05),
        ("hole mid", 0.5, 0.05),
        ("hole its rim at the end", 0.75, 0.05),
        ("hole at 0.95", 0.95, 0.02),
    ] {
        let Some(h) = show(
            &format!("{w} drill"),
            topo::subtract(&d, &hole(z, r), tol()),
        ) else {
            continue;
        };
        show(&format!("{w} d+b"), topo::union(&h, &b, tol()));
        show(&format!("{w} b+d"), topo::union(&b, &h, tol()));
    }
    // disc top inside the boss; at the end; band beside.
    for h in [0.5, 0.8, 0.8 + 3e-9, 0.8 - 3e-9, 0.8 + 1e-6, 0.8 - 1e-6] {
        let d = prism(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, h);
        show(&format!("disc h={h:.9} d+b"), topo::union(&d, &b, tol()));
        show(&format!("disc h={h:.9} b+d"), topo::union(&b, &d, tol()));
    }
    // a bored boss whose bore's rim is tangent to / near / across the ruling
    let d = prism(vec![circle((0.0, 0.0), 1.0, PI / 2.0)], 0.0, 1.0);
    for s in [
        0.0, 1e-10, -1e-10, 1e-9, -1e-9, 1e-6, -1e-6, -3e-5, 3e-5, -0.02, 0.02,
    ] {
        let b = boss_l(
            vec![
                circle((0.0, 0.0), 0.3, 0.0),
                circle((0.1 + s, 0.0), 0.1, PI / 2.0),
            ],
            1.0,
            0.5,
        );
        show(&format!("bore s={s:e} d+b"), topo::union(&d, &b, tol()));
        show(&format!("bore s={s:e} b+d"), topo::union(&b, &d, tol()));
    }
}
#[test]
fn puck() {
    let lay = Affine3::translation(Vec3::new(0.0, 0.25, 0.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -PI / 2.0);
    let rod = done(
        topo::transform_rigid(
            &about_y(tol(), (0.0, 0.25), (-1.5, 1.5), None, 0.7, 0.0),
            &geom_core::test_support::rigid(&lay, tol()),
        )
        .unwrap(),
    );
    for turn in [None, Some(1.5 * PI)] {
        let p = done(about_y(tol(), (0.0, 1.0), (-0.3, 0.0), turn, 0.4, 0.0));
        for (o, a, b) in [("p+r", &p, &rod), ("r+p", &rod, &p)] {
            let name = format!("puck/{turn:?}/{o}");
            let Some(t) = show(&name, topo::union(a, b, tol())) else {
                continue;
            };
            for x in [-0.2, 0.3] {
                let tool = prism(vec![rect(x, -5.0, x + 0.15, 5.0)], -5.0, 10.0);
                show(
                    &format!("{name} less slab {x}"),
                    topo::subtract(&t, &tool, tol()),
                );
                split(
                    &format!("{name} at {x}"),
                    &t,
                    Point3::new(x, 0.0, 0.0),
                    UnitVec3::exact_x(),
                );
            }
        }
    }
}
