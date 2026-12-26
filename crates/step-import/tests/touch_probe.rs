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

fn said(b: &AtRestBody<f64>) -> String {
    let mut at = std::collections::BTreeMap::<String, usize>::new();
    for (_, v) in b.vertices() {
        *at.entry(format!("{:?}", v.point)).or_default() += 1;
    }
    let ties: usize = at
        .values()
        .filter(|n| **n > 1)
        .map(|n| n * (n - 1) / 2)
        .sum();
    let mut kinds = std::collections::BTreeMap::<&str, usize>::new();
    for r in b.records().rows() {
        let s = format!("{r:?}");
        let c = s.matches("Vertex(").count() * 100
            + s.matches("Edge(").count() * 10
            + s.matches("Face(").count();
        *kinds
            .entry(match c {
                200 => "VV",
                110 => "VE",
                101 => "VF",
                20 => "EE",
                11 => "EF",
                2 => "FF",
                _ => "??",
            })
            .or_default() += 1;
    }
    let v = topo::test_support::pinned_volume("probe", b, tol()).volume;
    let p3 = topo::validate_pseudomanifold(b, b.records(), tol())
        .err()
        .map_or(0, |e| e.len());
    format!(
        "s{} f{} e{} v{} vol={v:.8} ties={ties} rec={kinds:?} {:?} p3'={p3}",
        b.solids().count(),
        b.faces().count(),
        b.edges().count(),
        b.vertices().count(),
        b.bar()
    )
}
fn short(s: String) -> String {
    let s: String = s.chars().take(110).collect();
    s
}
fn of(r: Result<BooleanResult<f64>, BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(b)) => {
            format!("{} decisions={}", said(&b.body), b.coincidences.len())
        }
        Ok(_) => "EMPTY".into(),
        Err(e) => format!("REFUSES {}", short(format!("{e:?}"))),
    }
}
fn plane(p: Point3<f64>, n: Vec3<f64>) -> topo::SplitPlane<f64> {
    topo::test_support::split_plane(p, n, tol())
}
fn answers(b: &AtRestBody<f64>, tools: &[(&str, AtRestBody<f64>)]) -> Vec<(String, String)> {
    let t = tol();
    let guard = |f: &dyn Fn() -> String| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).unwrap_or_else(|_| "PANIC".into())
    };
    let mut out = vec![("itself".to_string(), said(b))];
    for (n, k) in tools {
        out.push((format!("- {n}"), guard(&|| of(topo::subtract(b, k, t)))));
        out.push((format!("{n} -"), guard(&|| of(topo::subtract(k, b, t)))));
        out.push((format!("u {n}"), guard(&|| of(topo::union(b, k, t)))));
        out.push((format!("n {n}"), guard(&|| of(topo::intersect(b, k, t)))));
    }
    out.push(("u self".into(), guard(&|| of(topo::union(b, b, t)))));
    out.push(("n self".into(), guard(&|| of(topo::intersect(b, b, t)))));
    out.push(("- self".into(), guard(&|| of(topo::subtract(b, b, t)))));
    for (n, p) in [
        ("z=0", plane(Point3::origin(), Vec3::new(0.0, 0.0, 1.0))),
        ("x=0", plane(Point3::origin(), Vec3::new(1.0, 0.0, 0.0))),
        (
            "x=.2",
            plane(Point3::new(0.2, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0)),
        ),
        ("y=0", plane(Point3::origin(), Vec3::new(0.0, 1.0, 0.0))),
        (
            "y=.1",
            plane(Point3::new(0.0, 0.1, 0.0), Vec3::new(0.0, 1.0, 0.0)),
        ),
    ] {
        out.push((
            format!("split {n}"),
            guard(&|| match topo::split(b, &p, t) {
                Ok(r) => {
                    let side = |p: &topo::SplitPart<f64>| p.body().map_or("none".to_string(), said);
                    let unread: usize = r.made.iter().map(|m| m.unread.len()).sum();
                    format!(
                        "[{}] [{}] rows={} unread={unread}",
                        side(&r.above),
                        side(&r.below),
                        r.coincidences.len()
                    )
                }
                Err(e) => format!("REFUSES {}", short(format!("{e:?}"))),
            }),
        ));
    }
    out.push((
        "shell .05".into(),
        guard(
            &|| match topo::shell(b, 0.05, t, geom_core::WorkAllowance::ONE) {
                Ok(r) => said(&r.body),
                Err(e) => format!("REFUSES {}", short(format!("{e:?}"))),
            },
        ),
    ));
    let text = step_export::step_string(b, &step_export::StepOptions::default(), t).unwrap();
    out.push((
        "again".into(),
        match import_step(&text, &ImportOptions::default(), t) {
            Ok(StepImport::Solid { body, findings, .. }) => {
                format!("{} findings={}", said(&body), findings.len())
            }
            Ok(_) => "wire".into(),
            Err(e) => format!("REFUSES {}", short(e.render())),
        },
    ));
    out
}

fn native_tee(a: &AtRestBody<f64>) -> AtRestBody<f64> {
    topo::finish_assembled(topo::Assembled::of_solids((**a).clone()), tol())
        .unwrap()
        .body
}
fn body_of(r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(b)) => b.body,
        _ => panic!("a body"),
    }
}
fn compare(which: &str) {
    let t = tol();
    let q = core::f64::consts::FRAC_PI_2;
    let a = rod(0.5, 1.5, X, q, O);
    let made = match which {
        "halves90" => body_of(topo::subtract(&a, &rod(0.5, 2.5, X, 0.0, O), t)),
        "halves45" => body_of(topo::subtract(&a, &rod(0.5, 2.5, X, q / 2.0, O), t)),
        "halvesz" => body_of(topo::subtract(&a, &rod(0.5, 2.5, Z, q, O), t)),
        "side" => body_of(topo::union(
            &a,
            &rod(0.5, 1.5, X, q, Vec3::new(1.0, 0.0, 0.0)),
            t,
        )),
        "onblock" => body_of(topo::union(
            &block((-1.0, 1.0), (-1.5, -0.5), (-1.0, 1.0)),
            &a,
            t,
        )),
        "blocks" => body_of(topo::union(
            &block((0.0, 0.5), (0.0, 0.5), (0.0, 0.5)),
            &block((0.5, 1.0), (0.5, 1.0), (0.0, 0.5)),
            t,
        )),
        _ => panic!(),
    };
    let text = step_export::step_string(&made, &step_export::StepOptions::default(), t).unwrap();
    let Ok(StepImport::Solid {
        body: back,
        findings,
        ..
    }) = import_step(&text, &ImportOptions::default(), t)
    else {
        panic!("comes back")
    };
    println!(
        "#### {which} eps {:e}: import findings={}",
        t.eps(),
        findings.len()
    );
    let tools = [
        ("far end", block((-1.0, 1.0), (-1.0, 1.0), (1.2, 3.0))),
        ("at the touch", block((0.4, 0.7), (-0.1, 0.1), (-0.13, 0.1))),
        ("across", block((0.2, 2.0), (-2.0, 2.0), (-2.0, 2.0))),
        ("around", block((-3.0, 3.0), (-3.0, 3.0), (-3.0, 3.0))),
        ("through", block((-0.1, 0.1), (-0.1, 0.1), (-1.0, 1.0))),
        ("apart", block((5.0, 6.0), (5.0, 6.0), (5.0, 6.0))),
    ];
    let (n, m, i) = (
        answers(&made, &tools),
        answers(&native_tee(&made), &tools),
        answers(&back, &tools),
    );
    let mut same = 0;
    for ((x, y), z) in n.iter().zip(&m).zip(&i) {
        if x.1 == z.1 {
            same += 1;
            println!("  same      {}: {}", x.0, short(x.1.clone()));
            continue;
        }
        println!(
            "  DIFFERS   {}\n      native {}\n      assemb {}\n      import {}",
            x.0, x.1, y.1, z.1
        );
    }
    println!("  {same} of {} the same", n.len());
}
#[test]
fn cmp_halves90() {
    compare("halves90");
}
#[test]
fn cmp_halves45() {
    compare("halves45");
}
#[test]
fn cmp_halvesz() {
    compare("halvesz");
}
#[test]
fn cmp_side() {
    compare("side");
}
#[test]
fn cmp_onblock() {
    compare("onblock");
}
#[test]
fn cmp_blocks() {
    compare("blocks");
}

/// dm1's findings by kind.
#[test]
fn dm1_kinds() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/wild/stepcode/dm1-id-214.stp");
    let text = std::fs::read_to_string(path).unwrap();
    let kind = |f: &topo::ValidationError| {
        let s = format!("{f:?}");
        s.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == ' ' || c == '{' || c == ':'))
            .next()
            .unwrap()
            .chars()
            .take(70)
            .collect::<String>()
    };
    let (body, list) = match import_step(&text, &ImportOptions::default(), tol()) {
        Ok(StepImport::Solid { body, findings, .. }) => (Some(body), findings),
        Err(StepImportError::TierInvalid { solid, errors, .. }) => {
            println!("REFUSES solid={solid:?}");
            (None, errors)
        }
        other => panic!(
            "{}",
            format!("{other:?}").chars().take(300).collect::<String>()
        ),
    };
    let mut n = std::collections::BTreeMap::<String, usize>::new();
    for f in &list {
        *n.entry(kind(f)).or_default() += 1;
    }
    println!("dm1 eps {:e}: {} findings {n:#?}", tol().eps(), list.len());
    if let Some(b) = body {
        println!(
            "imports: solids={} f={} e={} v={} records={} bar={:?}",
            b.solids().count(),
            b.faces().count(),
            b.edges().count(),
            b.vertices().count(),
            b.records().rows().len(),
            b.bar()
        );
    }
}
