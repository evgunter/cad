//! **R1 review instrument for SHELL-5 (PR #2159): the single-shell
//! differential.** Prints a deterministic dump of every single-shell
//! operand the shell verb takes in this crate's own fixture vocabulary
//! (sealed and opened, planar and revolved), so the SAME file compiled
//! at the merge base and at the PR head can be diffed line by line.
//! It asserts nothing beyond "the fixture builds"; the diff is the
//! verdict.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::{corners, prism};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{Body, FaceKey};

use crate::common::shell_operands::{tube, vessel};
use sweep::test_support::finished;

fn revolved(pts: &[(f64, f64)]) -> Body<f64> {
    let lp = bulge_loop(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect());
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("the meridian is a valid profile");
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Full,
        Tol::witness(),
    )
    .expect("the meridian revolves")
    .body
    .into_body()
}

/// Faces whose plane has the given unit normal (chart normal, not
/// outward) and plane constant `n·x = c`.
fn planes_where(body: &Body<f64>, n: (f64, f64, f64), c: f64) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| {
            matches!(body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if (frame.axis().x - n.0).abs() < 1e-9 && (frame.axis().y - n.1).abs() < 1e-9
                        && (frame.axis().z - n.2).abs() < 1e-9
                        && (frame.origin().x * n.0 + frame.origin().y * n.1 + frame.origin().z * n.2 - c).abs() < 1e-9)
        })
        .map(|(k, _)| k)
        .collect()
}

fn dump(label: &str, out: &Result<topo::Shelled<f64>, topo::ShellError<f64>>) {
    match out {
        Err(e) => println!(
            "[dump] {label}: Err {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
        Ok(s) => {
            let b = &s.body;
            println!(
                "[dump] {label}: solids={} shells={} faces={} edges={} vertices={}",
                b.solids().count(),
                b.shells().count(),
                b.faces().count(),
                b.edges().count(),
                b.vertices().count()
            );
            for (k, sh) in b.shells() {
                println!(
                    "[dump] {label}: shell {k:?} solid={:?} faces={:?}",
                    sh.solid, sh.faces
                );
            }
            for (k, f) in b.faces() {
                println!(
                    "[dump] {label}: face {k:?} shell={:?} sense={} rings={} surface={:?}",
                    f.shell,
                    f.sense.same_sense(),
                    f.rings.len(),
                    b.face_surface(k)
                );
            }
            for (k, e) in b.edges() {
                println!(
                    "[dump] {label}: edge {k:?} curve={:?}",
                    b.get_curve_geom(e.curve)
                );
            }
            for (k, p) in b.vertex_points() {
                println!("[dump] {label}: vertex {k:?} point={p:?}");
            }
            let n = &s.naming;
            println!(
                "[dump] {label}: naming outer={:?} inner={:?} inner_edges={:?} inner_vertices={:?} rims={:?} dead={:?}",
                n.outer, n.inner, n.inner_edges, n.inner_vertices, n.rims, n.dead
            );
            // A body tier 3 refuses prints its refusal (and its tier-3 line
            // below) and is not measured.
            match topo::finish(topo::Built::of(topo::Body::clone(b)), Tol::witness()) {
                Err(errors) => println!("[dump] {label}: not at rest {errors:?}"),
                Ok(finished) => match topo::mass_properties(
                    &finished,
                    Tol::witness(),
                    topo::test_support::pinned_resolution(Tol::witness()),
                ) {
                    Ok(p) => println!(
                        "[dump] {label}: volume={:?} area={:?}",
                        p.enclosure.volume, p.enclosure.surface_area
                    ),
                    Err(e) => println!("[dump] {label}: props Err {e:?}"),
                },
            }
            println!(
                "[dump] {label}: tier3={:?}",
                topo::validate_geometric(b, Tol::witness())
            );
            crate::common::pcurve_rows::print_rows(label, b);
        }
    }
}

/// The corpus. Run with `--nocapture`, grep `[dump]`, diff across trees.
#[test]
fn r1_dump_single_shell_corpus() {
    let tol = Tol::witness();
    let boxy = prism(
        corners(&[(0.0, 0.0), (2.0, 0.0), (2.0, 3.0), (0.0, 3.0)]),
        4.0,
        Tol::witness(),
    );
    let ell = prism(
        corners(&[
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 1.0),
            (1.0, 1.0),
            (1.0, 3.0),
            (0.0, 3.0),
        ]),
        2.0,
        Tol::witness(),
    );
    let vessel = vessel(1.0, 2.0);
    let tube = tube(0.6, 1.0, 2.0);
    // A bellied pot: a meridian with a sphere-like belly is what the
    // teapot tour scene is made of; here a cone + cylinder + caps
    // stands in (the meridian is a polyline, so every wall is exact).
    let pot = revolved(&[(0.0, 0.0), (0.8, 0.0), (1.2, 1.0), (1.0, 2.0), (0.0, 2.0)]);

    dump(
        "box sealed",
        &topo::shell(
            &finished("the operand", boxy.clone(), tol),
            0.25,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );
    dump(
        "ell sealed",
        &topo::shell(
            &finished("the operand", ell.clone(), tol),
            0.2,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );
    dump(
        "vessel sealed",
        &topo::shell(
            &finished("the operand", vessel.clone(), tol),
            0.2,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );
    dump(
        "tube sealed",
        &topo::shell(
            &finished("the operand", tube.clone(), tol),
            0.1,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );
    dump(
        "pot sealed",
        &topo::shell(
            &finished("the operand", pot.clone(), tol),
            0.15,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );

    let top = planes_where(&boxy, (0.0, 0.0, 1.0), 4.0);
    dump(
        "box opened top",
        &crate::common::shell_flat(
            &finished("the operand", boxy.clone(), tol),
            0.25,
            &top,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );
    let bottom = planes_where(&boxy, (0.0, 0.0, -1.0), 0.0);
    let mut both = top.clone();
    both.extend(bottom);
    dump(
        "box opened top+bottom",
        &crate::common::shell_flat(
            &finished("the operand", boxy.clone(), tol),
            0.25,
            &both,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );
    let ell_top = planes_where(&ell, (0.0, 0.0, 1.0), 2.0);
    dump(
        "ell opened top",
        &crate::common::shell_flat(
            &finished("the operand", ell.clone(), tol),
            0.2,
            &ell_top,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );
    let vessel_top = planes_where(&vessel, (0.0, 1.0, 0.0), 2.0);
    dump(
        "vessel opened top",
        &crate::common::shell_flat(
            &finished("the operand", vessel.clone(), tol),
            0.2,
            &vessel_top,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );
    let pot_top = planes_where(&pot, (0.0, 1.0, 0.0), 2.0);
    dump(
        "pot opened top",
        &crate::common::shell_flat(
            &finished("the operand", pot.clone(), tol),
            0.15,
            &pot_top,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );
    let tube_top = planes_where(&tube, (0.0, 1.0, 0.0), 2.0);
    dump(
        "tube opened top",
        &crate::common::shell_flat(
            &finished("the operand", tube.clone(), tol),
            0.1,
            &tube_top,
            tol,
            geom_core::WorkAllowance::ONE,
        ),
    );
}
