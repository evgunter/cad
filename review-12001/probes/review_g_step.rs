//! Reviewer probe: results of two equally wide leaned posts through STEP and the mesher.
#![allow(clippy::all, clippy::pedantic, missing_docs)]
use geom_core::{Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane};
use std::f64::consts::PI;
use step_export::{StepOptions, step_string};
use step_import::{ImportOptions, StepImport, import_step};
use sweep::{Extrusion, extrude};
use topo::AtRestBody;
fn post(l: [f64; 2], t: f64, lo: f64, h: f64, r: f64) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let (s, c) = t.sin_cos();
    let (x, y) = (l[0] * lo, l[1] * lo);
    let ring = bulge_loop(vec![
        (Point2::new(x + r * c, y + r * s), 1.0),
        (Point2::new(x - r * c, y - r * s), 1.0),
    ]);
    let p = Profile::new(SketchPlane::xy_at(Point3::new(0.0, 0.0, lo)), vec![ring])
        .validate(tol)
        .unwrap();
    extrude(&p, Extrusion::Vector(Vec3::new(l[0] * h, l[1] * h, h)), tol)
        .unwrap()
        .body
}
fn vol(b: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let e = topo::mass_properties(b, tol, topo::test_support::pinned_resolution(tol))
        .unwrap()
        .enclosure;
    (e.volume, e.volume_pad)
}
#[test]
fn wire() {
    let tol = Tol::witness();
    let (mut ok, mut bad) = (0, 0);
    for [one, two] in [
        [[0.0, 0.0], [0.5, 0.0]],
        [[0.0, 0.0], [0.3, 0.4]],
        [[-0.3, 0.2], [0.5, 0.1]],
        [[0.2, 0.0], [0.7, 0.0]],
    ] {
        let node = f64::atan2(two[1] - one[1], two[0] - one[0]) + 0.5 * PI;
        for (t1, t2) in [(0.7, 1.1), (node, 0.3), (node, node)] {
            let (a, b) = (post(one, t1, -1.5, 3.5, 1.0), post(two, t2, -1.5, 3.5, 1.0));
            for (op, r) in [
                ("union", topo::union(&a, &b, tol)),
                ("meet", topo::intersect(&a, &b, tol)),
                ("cut", topo::subtract(&a, &b, tol)),
                ("rcut", topo::subtract(&b, &a, tol)),
            ] {
                let what = format!("{one:?} {two:?} {t1} {t2} {op}");
                let r = r.unwrap().body().unwrap().body.clone();
                let text = match step_string(&r, &StepOptions::default(), tol) {
                    Ok(t) => t,
                    Err(e) => {
                        bad += 1;
                        println!("EXPORT {what}: {e:?}");
                        continue;
                    }
                };
                let back = match import_step(&text, &ImportOptions::default(), tol) {
                    Ok(StepImport::Solid { body, .. }) => body,
                    Ok(_) => panic!(),
                    Err(e) => {
                        bad += 1;
                        println!(
                            "IMPORT {what}: {}",
                            format!("{e:?}").chars().take(400).collect::<String>()
                        );
                        continue;
                    }
                };
                let (v, w) = (vol(&r), vol(&back));
                let n = |b: &AtRestBody<f64>| {
                    (
                        b.solids().count(),
                        b.faces().count(),
                        b.edges().count(),
                        b.vertices().count(),
                    )
                };
                let m = mesh::tessellate(&back, 5e-3, tol)
                    .map_err(|e| format!("{e:?}"))
                    .and_then(|m| {
                        mesh::validate::check_mesh(&m)
                            .map_err(|e| format!("{e:?}"))
                            .map(|_| ())
                    });
                if (v.0 - w.0).abs() > v.1 + w.1 + 1e-9 || n(&r) != n(&back) || m.is_err() {
                    bad += 1;
                    println!("DIFF {what}: {v:?} {w:?} {:?} {:?} {m:?}", n(&r), n(&back));
                } else {
                    ok += 1;
                }
            }
        }
    }
    println!("ok {ok} bad {bad}");
}
