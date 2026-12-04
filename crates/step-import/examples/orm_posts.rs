//! ORM measurement M1 (throwaway; never lands): one solid, a base box
//! with two separate posts whose tops are parallel planes a step `s`
//! apart, built through `sweep::extrude` and `topo::union`, exported at
//! default options and re-imported.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    clippy::print_stderr,
    clippy::panic
)]

use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Point2, Point3, Tol};
use profile::{ConstructedProfile, Open, SketchPlane, Start};
use step_export::{StepOptions, step_string};
use step_import::{ImportOptions, NormalizationKind, StepImport, import_step};
use topo::{AtRestBody, Body, FaceKey};

fn boxed(x: (f64, f64), y: (f64, f64), z0: f64, depth: f64, tol: Tol) -> AtRestBody<f64> {
    let closed = Open
        .at(Point2::new(x.0, y.0))
        .line_to(Point2::new(x.1, y.0), tol)
        .unwrap()
        .line_to(Point2::new(x.1, y.1), tol)
        .unwrap()
        .line_to(Point2::new(x.0, y.1), tol)
        .unwrap()
        .line_to(Start, tol)
        .unwrap();
    let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, z0));
    let vp = ConstructedProfile::new(plane, vec![closed.into()])
        .validate(tol)
        .unwrap();
    sweep::extrude(
        &vp,
        sweep::Extrusion::Distance {
            depth,
            side: sweep::ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body
}

/// The faces every vertex of which stands above `z`, each with its
/// lowest and highest vertex `z`.
fn tops(body: &Body<f64>, z: f64) -> Vec<(FaceKey, f64, f64)> {
    let mut by: BTreeMap<FaceKey, (f64, f64)> = BTreeMap::new();
    for (v, p) in body.vertex_points() {
        for f in body.faces_of_vertex(v).unwrap_or_default() {
            let e = by.entry(f).or_insert((f64::INFINITY, f64::NEG_INFINITY));
            e.0 = e.0.min(p.z);
            e.1 = e.1.max(p.z);
        }
    }
    by.into_iter()
        .filter(|&(_, (lo, _))| lo > z)
        .map(|(f, (lo, hi))| (f, lo, hi))
        .collect()
}

/// Whether some edge has `a` on one side and `b` on the other.
fn share_an_edge(body: &Body<f64>, a: FaceKey, b: FaceKey) -> bool {
    body.half_edges().any(|(he, _)| {
        body.face_of_half_edge(he) == Some(a)
            && body.mate(he).and_then(|m| body.face_of_half_edge(m)) == Some(b)
    })
}

fn describe(what: &str, body: &Body<f64>) {
    let faces = body.faces().count();
    let records: BTreeSet<_> = body.faces().map(|(_, f)| f.surface).collect();
    let solids = body.solids().count();
    let t = tops(body, 1.5);
    let top_records: BTreeSet<_> = t
        .iter()
        .map(|&(f, _, _)| body.get_face(f).unwrap().surface)
        .collect();
    println!(
        "  {what}: solids={solids} faces={faces} surface_records={} top_faces={} top_records={}",
        records.len(),
        t.len(),
        top_records.len()
    );
    for &(f, lo, hi) in &t {
        let face = body.get_face(f).unwrap();
        println!(
            "    top face {f:?}: record={:?} sense={} kind={} z-2 in [{:e}, {:e}]",
            face.surface,
            face.sense,
            body.face_surface(f).unwrap().kind().name(),
            lo - 2.0,
            hi - 2.0
        );
    }
    if let [a, b] = t[..] {
        println!(
            "    the two tops share an edge: {}",
            share_an_edge(body, a.0, b.0)
        );
    }
}

fn import(what: &str, text: &str, options: &ImportOptions, tol: Tol) {
    eprintln!("ORM M1 import {what}");
    match import_step(text, options, tol) {
        Ok(StepImport::Solid {
            body,
            eps_in,
            normalizations,
            ..
        }) => {
            println!("  import[{what}]: Ok solid, eps_in={eps_in:e}");
            for n in &normalizations {
                if let NormalizationKind::OneRecord {
                    kept,
                    joined,
                    moved_by,
                } = n.kind
                {
                    println!(
                        "    OneRecord join reported: face #{} kept #{kept} joined #{joined} moved_by={moved_by:e}",
                        n.face
                    );
                }
            }
            describe("imported", &body.into_body());
        }
        Ok(other) => println!("  import[{what}]: Ok, not a solid: {other:?}"),
        Err(e) => {
            println!("  import[{what}]: Err");
            println!("    debug : {e:?}");
            println!("    render: {}", e.render().replace('\n', "\n            "));
        }
    }
}

fn main() {
    let tol = Tol::witness();
    let (eps, k) = (tol.eps(), tol.k());
    println!("run: eps={eps:e} K={k}");
    let out = std::env::args().nth(1);
    for (label, mult) in [("0", 0.0), ("0.5eps", 0.5), ("5eps", 5.0), ("50eps", 50.0)] {
        let s = mult * eps;
        println!("== s = {label} = {s:e} m");
        let base = boxed((0.0, 4.0), (0.0, 2.0), 0.0, 1.0, tol);
        let post_a = boxed((0.5, 1.5), (0.5, 1.5), 1.0, 1.0, tol);
        let post_b = boxed((2.5, 3.5), (0.5, 1.5), 1.0, (2.0 + s) - 1.0, tol);
        eprintln!("ORM M1 build s={label}");
        let one = match topo::union(&base, &post_a, tol) {
            Ok(r) => r,
            Err(e) => {
                println!("  native: union(base, post A) Err: {e:?}");
                continue;
            }
        };
        let one = &one.body().expect("a body").body;
        let two = match topo::union(one, &post_b, tol) {
            Ok(r) => r,
            Err(e) => {
                println!("  native: union(base+A, post B) Err\n    debug : {e:?}\n    display: {e}");
                continue;
            }
        };
        let built = two.body().expect("a body");
        println!(
            "  native: Ok (kind {:?}, coincidences decided {})",
            built.kind,
            built.coincidences.len()
        );
        let built = &built.body;
        describe("native", built);
        let text = match step_string(built, &StepOptions::default(), tol) {
            Ok(t) => t,
            Err(e) => {
                println!("  export: Err {e:?}");
                continue;
            }
        };
        let unc: Vec<&str> = text
            .lines()
            .filter(|l| l.contains("UNCERTAINTY_MEASURE_WITH_UNIT"))
            .collect();
        println!(
            "  export: Ok, {} bytes, PLANE entities={}, ADVANCED_FACE={}, uncertainty: {unc:?}",
            text.len(),
            text.matches("= PLANE(").count(),
            text.matches("= ADVANCED_FACE(").count()
        );
        if let Some(dir) = &out {
            std::fs::write(format!("{dir}/posts_s{label}.step"), &text).unwrap();
        }
        import("default", &text, &ImportOptions::default(), tol);
        if label == "5eps" {
            for eps_in in [1e-12, 1e-10, 2e-9, 1e-8, 1e-6] {
                import(
                    &format!("eps_in={eps_in:e}"),
                    &text,
                    &ImportOptions {
                        eps_in: Some(eps_in),
                    },
                    tol,
                );
            }
        }
    }
}
