//! Review probe for PR 10303: booleans through the public API, with what
//! each result measures, meshes and exports as. Compiles at the merge base
//! and at the reviewed head alike (it names nothing the PR renamed).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{ball_poled, ball_poled_z, brick, extruded, finished, revolved_about_y, sketch_at};
use topo::{AtRestBody, Body};

pub fn tol() -> Tol {
    Tol::witness()
}

pub fn fin(what: &str, b: Body<f64>) -> AtRestBody<f64> {
    finished(what, b, tol())
}

pub fn turned(b: &Body<f64>, about: Vec3<f64>, angle: f64, by: Vec3<f64>) -> Body<f64> {
    let rot = Affine3::rotation_about_axis(Point3::origin(), about, angle);
    let b = topo::transform_rigid(b, &geom_core::test_support::rigid(&rot, tol())).unwrap();
    topo::transform_rigid(&b, &geom_core::RigidMotion::translation(by).unwrap()).unwrap()
}

/// A rod along z: centre (cx, cy), radius r, from z0 over h; its rim in `arcs` arcs.
pub fn rod(cx: f64, cy: f64, r: f64, z0: f64, h: f64, arcs: usize) -> Body<f64> {
    let lp: profile::ProfileLoop<f64> = if arcs <= 1 {
        profile::circle(Point2::new(cx, cy), r, tol()).unwrap().into()
    } else {
        profile::circle_split(Point2::new(cx, cy), r, arcs, 0.0, tol()).unwrap().into()
    };
    extruded(sketch_at(z0), vec![lp], h, tol())
}

pub fn torus(big: f64, small: f64) -> Body<f64> {
    revolved_about_y(
        vec![(Point2::new(big, -small), 1.0), (Point2::new(big, small), 1.0)],
        sweep::Revolution::Full,
        tol(),
    )
}

pub fn cone() -> Body<f64> {
    revolved_about_y(
        vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(1.0, 0.0), 0.0), (Point2::new(0.0, 2.0), 0.0)],
        sweep::Revolution::Full,
        tol(),
    )
}

pub fn ball(r: f64, c: (f64, f64, f64)) -> Body<f64> {
    ball_poled_z(r, Vec3::new(c.0, c.1, c.2), tol())
}

pub fn ball_y(r: f64, c: (f64, f64, f64)) -> Body<f64> {
    ball_poled(r, Vec3::new(c.0, c.1, c.2), Vec3::new(0.0, 1.0, 0.0), tol())
}

pub fn scenarios() -> Vec<(&'static str, Body<f64>, Body<f64>)> {
    let x = Vec3::unit_x();
    let y = Vec3::unit_y();
    let o = Vec3::new(0.0, 0.0, 0.0);
    let q = core::f64::consts::FRAC_PI_2;
    vec![
        ("ball,rod-through", ball(1.0, (0.0, 0.0, 0.0)), rod(0.1, 0.0, 0.3, -2.0, 4.0, 1)),
        ("ball,rod-split-rim", ball(1.0, (0.0, 0.0, 0.0)), rod(0.1, 0.0, 0.3, -2.0, 4.0, 2)),
        ("ball,rod-blind(open arcs)", ball(1.0, (0.0, 0.0, 0.0)), rod(0.9, 0.0, 0.3, 0.2, 2.0, 1)),
        ("ball,rod-blind-3arcs", ball(1.0, (0.0, 0.0, 0.0)), rod(0.9, 0.0, 0.3, 0.2, 2.0, 3)),
        ("ball,rod-offaxis-inside-end", ball(1.0, (0.0, 0.0, 0.0)), rod(0.2, 0.1, 0.25, 0.3, 3.0, 1)),
        ("ball-y,rod-through", ball_y(1.0, (0.0, 0.0, 0.0)), rod(0.1, 0.05, 0.3, -2.0, 4.0, 1)),
        ("ball,ball", ball(1.0, (0.0, 0.0, 0.0)), ball(0.7, (0.8, 0.1, 0.2))),
        ("rod,rod-cross", rod(0.0, 0.0, 0.5, -1.0, 2.0, 1), turned(&rod(0.0, 0.0, 0.3, -1.5, 3.0, 1), y, q, o)),
        ("rod,rod-cross-offset", rod(0.0, 0.0, 0.5, -1.0, 2.0, 1), turned(&rod(0.0, 0.0, 0.3, -1.5, 3.0, 1), y, q, Vec3::new(0.0, 0.3, 0.1))),
        ("rod,rod-blind-cross", rod(0.0, 0.0, 0.5, -1.0, 2.0, 1), turned(&rod(0.0, 0.0, 0.3, 0.0, 1.5, 1), y, q, Vec3::new(0.0, 0.1, 0.0))),
        ("cone,ball", turned(&cone(), y, q, o), ball(0.4, (0.9, 0.6, 0.0))),
        ("cone,ball-big", cone(), ball(0.6, (0.5, 0.9, 0.1))),
        ("cone,rod", cone(), turned(&rod(0.0, 0.0, 0.2, -2.0, 4.0, 1), x, 0.3, Vec3::new(0.3, 0.8, 0.0))),
        ("torus,ball", torus(2.0, 0.5), ball(0.8, (2.2, 0.1, 0.0))),
        ("torus,rod", torus(2.0, 0.5), rod(2.0, 0.0, 0.2, -1.5, 3.0, 1)),
        ("torus,rod-skew", torus(2.0, 0.5), turned(&rod(0.0, 0.0, 0.2, -1.5, 3.0, 1), x, 0.4, Vec3::new(2.1, 0.05, 0.0))),
        ("ball,brick", ball(1.0, (0.0, 0.0, 0.0)), brick::<f64>((0.3, 2.0), (-0.4, 0.5), (-0.2, 2.0), tol())),
        ("rod,ball-small-on-wall", rod(0.0, 0.0, 0.5, -1.0, 2.0, 1), ball(0.3, (0.5, 0.0, 0.1))),
        ("ball,rod-shallow", ball(1.0, (0.0, 0.0, 0.0)), rod(0.96, 0.0, 0.1, -1.0, 2.0, 1)),
        ("ball,rod-near-tangent", ball(1.0, (0.0, 0.0, 0.0)), rod(0.69, 0.0, 0.3, -2.0, 4.0, 1)),
        ("lofted-cylinder,ball-on-axis", sweep::test_support::lofted_cylinder(2.0, tol()), ball(1.5, (0.0, 0.0, 2.0))),
        ("lofted-cylinder,ball-off-axis", sweep::test_support::lofted_cylinder(2.0, tol()), ball(0.6, (0.8, 0.1, 1.0))),
    ]
}

pub fn describe(body: &AtRestBody<f64>) -> String {
    let t = tol();
    let counts = format!("{:?}", topo::test_support::arena_counts(body));
    let mass = match topo::mass_properties(body, t, topo::test_support::pinned_resolution(t)) {
        Ok(m) => format!("vol {:.9} area {:.9} stop {:?}", m.enclosure.volume, m.enclosure.surface_area, m.stop),
        Err(e) => format!("MASS-ERR {}", short(&format!("{e:?}"))),
    };
    let mesh = match mesh::tessellate(body, 1e-3, t) {
        Ok(m) => {
            let tris: usize = m.patches.iter().map(|p| p.triangles.len()).sum();
            format!("tris {} meshvol {:.6} check {}", tris, mesh::validate::signed_volume(&m), match mesh::validate::check_mesh(&m) { Ok(()) => "ok".to_owned(), Err(e) => short(&format!("{e:?}")) })
        }
        Err(e) => format!("MESH-ERR {}", short(&format!("{e:?}"))),
    };
    let step = match step_export::step_string(body, &step_export::StepOptions::default(), t) {
        Ok(text) => match step_import::import_step(&text, &step_import::ImportOptions::default(), t) {
            Ok(step_import::StepImport::Solid { body, .. }) => {
                match topo::mass_properties(&body, t, topo::test_support::pinned_resolution(t)) {
                    Ok(m) => format!("step {}b reimport vol {:.9}", text.len(), m.enclosure.volume),
                    Err(e) => format!("step {}b reimport MASS-ERR {}", text.len(), short(&format!("{e:?}"))),
                }
            }
            Ok(_) => format!("step {}b reimport not-a-solid", text.len()),
            Err(e) => format!("step {}b REIMPORT-ERR {}", text.len(), short(&format!("{e:?}"))),
        },
        Err(e) => format!("STEP-ERR {}", short(&format!("{e:?}"))),
    };
    format!("{counts} | {mass} | {mesh} | {step}")
}

pub fn short(s: &str) -> String {
    let s: String = s.chars().filter(|c| *c != '\n').collect();
    s.chars().take(160).collect()
}

pub type Op = fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<topo::boolean::BooleanResult<f64>, topo::boolean::BooleanError>;

pub fn ops() -> [(&'static str, Op); 3] {
    [
        ("union", |a, b, t| topo::boolean::union(a, b, t)),
        ("subtract", |a, b, t| topo::boolean::subtract(a, b, t)),
        ("intersect", |a, b, t| topo::boolean::intersect(a, b, t)),
    ]
}

/// One op, with panics caught, as a result line and the body.
pub fn run(op: Op, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> (String, Option<AtRestBody<f64>>) {
    use geom_brep::Certified;
    use geom_brep::locus_certificate::counts;
    let then = (counts::of(Certified::Locus), counts::of(Certified::Row));
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| op(a, b, tol())));
    let now = (counts::of(Certified::Locus), counts::of(Certified::Row));
    let counted = format!("locus r/d {}/{} row r/d {}/{}", now.0.0 - then.0.0, now.0.1 - then.0.1, now.1.0 - then.1.0, now.1.1 - then.1.1);
    let (line, body) = run_inner(got);
    (format!("{counted} | {line}"), body)
}

fn run_inner(got: std::thread::Result<Result<topo::boolean::BooleanResult<f64>, topo::boolean::BooleanError>>) -> (String, Option<AtRestBody<f64>>) {
    match got {
        Ok(Ok(r)) => match r {
            topo::boolean::BooleanResult::Body(b) => {
                let d = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| describe(&b.body)))
                    .unwrap_or_else(|_| "DESCRIBE-PANIC".to_owned());
                (format!("Ok {d}"), Some(b.body))
            }
            topo::boolean::BooleanResult::Empty => ("Ok EMPTY".to_owned(), None),
        },
        Ok(Err(e)) => (format!("ERR {}", short(&format!("{e:?}"))), None),
        Err(p) => {
            let msg = p.downcast_ref::<String>().cloned().or_else(|| p.downcast_ref::<&str>().map(|s| (*s).to_owned())).unwrap_or_default();
            (format!("PANIC {}", short(&msg)), None)
        }
    }
}
