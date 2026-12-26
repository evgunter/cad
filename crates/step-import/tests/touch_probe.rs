//! Probe (temporary).
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
use sweep::Revolution;
use sweep::test_support as ts;
use topo::{AtRestBody, BooleanError, BooleanResult};

use crate::common::at_rest;

fn tol() -> Tol {
    Tol::witness()
}

fn rod(r: f64, half: f64, about: Vec3<f64>, angle: f64, by: Vec3<f64>) -> AtRestBody<f64> {
    let corners = [(0.0, -half), (r, -half), (r, half), (0.0, half)]
        .iter()
        .map(|&(x, y)| (Point2::new(x, y), 0.0))
        .collect();
    let rod = at_rest(&ts::revolved_about_y(corners, Revolution::Full, tol()));
    let turn = Affine3::rotation_about_axis(Point3::origin(), about, angle);
    [turn, Affine3::translation(by)]
        .iter()
        .fold(rod, |body, step| {
            let step = geom_core::test_support::rigid(step, tol());
            at_rest(&topo::transform_rigid(&body, &step).unwrap())
        })
}
fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    ts::finished("a block", ts::brick::<f64>(x, y, z, tol()), tol())
}
fn trip(what: &str, made: Result<BooleanResult<f64>, BooleanError>) -> Option<AtRestBody<f64>> {
    let made = match made {
        Ok(BooleanResult::Body(b)) => b.body,
        Ok(_) => {
            println!("## {what}: EMPTY");
            return None;
        }
        Err(e) => {
            println!(
                "## {what}: NATIVE REFUSES {}",
                format!("{e:?}").chars().take(300).collect::<String>()
            );
            return None;
        }
    };
    println!(
        "## {what}: native solids={} f={} e={} v={} records={} bar={:?}",
        made.solids().count(),
        made.faces().count(),
        made.edges().count(),
        made.vertices().count(),
        made.records().rows().len(),
        made.bar()
    );
    for r in made.records().rows() {
        println!(
            "     nrec {}",
            format!("{r:?}").chars().take(200).collect::<String>()
        );
    }
    let text =
        step_export::step_string(&made, &step_export::StepOptions::default(), tol()).unwrap();
    match import_step(&text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid {
            body, coincidences, ..
        }) => {
            println!(
                "   IMPORTS solids={} f={} e={} v={} records={} rows={} bar={:?}",
                body.solids().count(),
                body.faces().count(),
                body.edges().count(),
                body.vertices().count(),
                body.records().rows().len(),
                coincidences.len(),
                body.bar()
            );
        }
        Ok(_) => println!("   wireframe"),
        Err(StepImportError::TierInvalid { solid, errors, .. }) => {
            println!("   REFUSES solid={solid:?} n={}", errors.len());
            for e in errors {
                println!(
                    "     - {}",
                    format!("{e:?}").chars().take(420).collect::<String>()
                );
            }
        }
        Err(e) => println!(
            "   REFUSES {}",
            e.render().chars().take(300).collect::<String>()
        ),
    }
    Some(made)
}
const X: Vec3<f64> = Vec3::new(1.0, 0.0, 0.0);
const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);
const O: Vec3<f64> = Vec3::new(0.0, 0.0, 0.0);

#[test]
fn touch_probe() {
    let t = tol();
    println!("eps {:e}", t.eps());
    let q = core::f64::consts::FRAC_PI_2;
    let a = rod(0.5, 1.5, X, q, O);
    for (n, ang) in [("90", 0.0), ("45", q / 2.0)] {
        let b = rod(0.5, 2.5, X, ang, O);
        trip(&format!("rod - rod {n}"), topo::subtract(&a, &b, t));
    }
    // seams elsewhere: tool turned about the other axis
    let bz = rod(0.5, 2.5, Z, q, O);
    trip("rod(z) - rod(x)", topo::subtract(&a, &bz, t));
    // two blocks along an edge / corner, by union
    let u = block((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    trip(
        "blocks on an edge",
        topo::union(&u, &block((1.0, 2.0), (1.0, 2.0), (0.0, 1.0)), t),
    );
    trip(
        "blocks on part of an edge",
        topo::union(&u, &block((1.0, 2.0), (1.0, 2.0), (0.3, 1.7)), t),
    );
    trip(
        "blocks at a corner",
        topo::union(&u, &block((1.0, 2.0), (1.0, 2.0), (1.0, 2.0)), t),
    );
    // after a cut
    let p = block((0.0, 2.0), (0.0, 2.0), (0.0, 1.0));
    let c1 = topo::subtract(&p, &block((1.0, 3.0), (-1.0, 1.0), (-1.0, 2.0)), t);
    if let Some(c1) = trip("plate less a quadrant", c1) {
        trip(
            "plate less two opposite quadrants",
            topo::subtract(&c1, &block((-1.0, 1.0), (1.0, 3.0), (-1.0, 2.0)), t),
        );
    }
    // one solid touching itself along an edge
    let w = block((-1.0, 3.0), (-1.0, 3.0), (0.0, 1.0));
    if let Some(h1) = trip(
        "plate, one square hole",
        topo::subtract(&w, &block((0.0, 1.0), (0.0, 1.0), (-1.0, 2.0)), t),
    ) {
        trip(
            "plate, two square holes at a corner",
            topo::subtract(&h1, &block((1.0, 2.0), (1.0, 2.0), (-1.0, 2.0)), t),
        );
    }
    // plate cut by two round holes that touch
    let plate = block((-2.0, 2.0), (-1.0, 1.0), (0.0, 0.5));
    if let Some(h1) = trip(
        "plate, one round hole",
        topo::subtract(&plate, &rod(0.4, 2.0, X, q, Vec3::new(-0.4, 0.0, 0.0)), t),
    ) {
        trip(
            "plate, two round holes that touch",
            topo::subtract(&h1, &rod(0.4, 2.0, X, q, Vec3::new(0.4, 0.0, 0.0)), t),
        );
    }
    // round hole tangent to the plate's side
    trip(
        "plate, hole tangent to its side",
        topo::subtract(&plate, &rod(0.4, 2.0, X, q, Vec3::new(0.0, 0.6, 0.0)), t),
    );
    trip(
        "two rods side by side",
        topo::union(&a, &rod(0.5, 1.5, X, q, Vec3::new(1.0, 0.0, 0.0)), t),
    );
    trip(
        "rod on a block",
        topo::union(&block((-1.0, 1.0), (-1.5, -0.5), (-1.0, 1.0)), &a, t),
    );
    trip(
        "two crossed rods, unequal",
        topo::subtract(&rod(0.4, 1.5, X, q, O), &rod(0.5, 2.5, X, 0.0, O), t),
    );
    trip(
        "block split by a rod of its half width",
        topo::subtract(
            &block((-0.5, 0.5), (-2.0, 2.0), (-2.0, 2.0)),
            &rod(0.5, 3.0, X, q, O),
            t,
        ),
    );
    trip(
        "ball less rod",
        topo::subtract(
            &at_rest(&ts::ball_poled_z(0.5, O, t)),
            &rod(0.5, 2.0, X, q, O),
            t,
        ),
    );
}

fn native_door(what: &str, body: topo::Body<f64>) -> Option<topo::AtRestBody<f64>> {
    match topo::finish_assembled(topo::Assembled::of_solids(body), tol()) {
        Ok(topo::Censused {
            body,
            rows,
            findings,
        }) => {
            println!(
                "## {what}: NATIVE DOOR builds bar={:?} records={} rows={} findings={}",
                body.bar(),
                body.records().rows().len(),
                rows.len(),
                findings.len()
            );
            for f in &findings {
                println!(
                    "     f {:?} {} solids={:?}",
                    f.family(),
                    format!("{f:?}").chars().take(150).collect::<String>(),
                    topo::census_finding_solids(&body, f)
                );
            }
            Some(body)
        }
        Err(e) => {
            println!(
                "## {what}: NATIVE DOOR REFUSES {:?}",
                e.as_slice()
                    .iter()
                    .map(|f| format!("{f:?}").chars().take(200).collect::<String>())
                    .collect::<Vec<_>>()
            );
            None
        }
    }
}
fn import_of(what: &str, b: &topo::AtRestBody<f64>) {
    let text = step_export::step_string(b, &step_export::StepOptions::default(), tol()).unwrap();
    match import_step(&text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid {
            body, coincidences, ..
        }) => println!(
            "   {what} IMPORTS solids={} records={} rows={}",
            body.solids().count(),
            body.records().rows().len(),
            coincidences.len()
        ),
        Ok(_) => println!("   wire"),
        Err(StepImportError::TierInvalid { solid, errors, .. }) => {
            println!("   {what} REFUSES solid={solid:?} n={}", errors.len());
            for e in errors.iter().take(4) {
                println!(
                    "     - {}",
                    format!("{e:?}").chars().take(200).collect::<String>()
                );
            }
        }
        Err(e) => println!(
            "   {what} REFUSES {}",
            e.render().chars().take(300).collect::<String>()
        ),
    }
}
fn two(a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> topo::Body<f64> {
    let mut x: topo::Body<f64> = (**a).clone();
    topo::graft_disjoint(&mut x, b).unwrap();
    x
}
#[test]
fn native_probe() {
    let t = tol();
    let e = t.eps();
    println!("eps {e:e}");
    let q = core::f64::consts::FRAC_PI_2;
    let a = rod(0.5, 1.5, X, q, O);
    let go = |w: &str, b: topo::Body<f64>| {
        if let Some(b) = native_door(w, b) {
            import_of(w, &b);
        }
    };
    if let Ok(BooleanResult::Body(r)) = topo::subtract(&a, &rod(0.5, 2.5, X, 0.0, O), t) {
        go("rod halves", (*r.body).clone());
    }
    go(
        "two rods side by side",
        two(&a, &rod(0.5, 1.5, X, q, Vec3::new(1.0, 0.0, 0.0))),
    );
    go(
        "two rods overlapping",
        two(&a, &rod(0.5, 1.5, X, q, Vec3::new(0.9, 0.0, 0.0))),
    );
    let u = block((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
    let g = 3.0 * e;
    go(
        "blocks, corner gap 3 eps",
        two(&u, &block((1.0 + g, 2.0), (1.0 + g, 2.0), (1.0 + g, 2.0))),
    );
    go(
        "blocks, edge gap 3 eps",
        two(&u, &block((1.0 + g, 2.0), (1.0 + g, 2.0), (0.0, 1.0))),
    );
    go(
        "blocks, edge gap 30 eps",
        two(
            &u,
            &block((1.0 + 30.0 * e, 2.0), (1.0 + 30.0 * e, 2.0), (0.0, 1.0)),
        ),
    );
    go(
        "blocks overlapping",
        two(&u, &block((0.5, 2.0), (0.5, 2.0), (0.5, 2.0))),
    );
}
