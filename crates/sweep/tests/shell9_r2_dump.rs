//! **SHELL-9 review lane R2 — the cache-row differential instrument.**
//! Applied uncommitted to BOTH trees (the merge base and the head) and
//! run with `--nocapture`; `grep '^\[r2rows\]' | sort` on each side,
//! diffed line by line. Every stored pcurve row of every body `shell`
//! and `shell_open` build over R2's own corpus.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::block;
use topo::{Body, FaceKey};

use super::common::bulge;
use super::common::latitude_seam::two_arc_sphere;
use super::common::shell_operands::{tube, vessel};
use super::shell7_common::{revolved, tol, tube_torus, tube_torus_hollow};
use super::shell8_common::beside;
use sweep::test_support::finished;

/// Every stored row of `body` under the `[r2rows]` tag, then its count
/// and its tier-3 verdict. NOT `common::pcurve_rows::print_rows`: a
/// different dump (no face column, a tier-3 line) this suite diffs.
fn rows(label: &str, body: &Body<f64>) {
    let mut n = 0;
    for (he, cache) in body.pcurves() {
        n += 1;
        println!(
            "[r2rows] {label}: he {he:?} params {:?} pcurve {:?} joint {:?}",
            cache.params(),
            cache.pcurve(),
            body.joint(he)
        );
    }
    println!("[r2rows] {label}: {n} rows");
    println!(
        "[r2rows] {label}: tier3 {:?}",
        topo::validate_geometric(body, tol())
    );
}

fn shelled(label: &str, body: &Body<f64>, t: f64, open: &[FaceKey]) {
    // A hand-split operand is construction state (tier 3's check 11):
    // the gate's refusal is the dump's line for it.
    let operand = match topo::finish(topo::Built::of(body.clone()), tol()) {
        Ok(operand) => operand,
        Err(e) => {
            println!("[r2rows] {label}: not at rest {e:?}");
            return;
        }
    };
    match crate::common::shell_flat(&operand, t, open, tol(), geom_core::WorkAllowance::ONE) {
        Ok(s) => rows(label, &s.body),
        Err(e) => println!(
            "[r2rows] {label}: Err {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
}

fn sphere_zone_vase(r: f64, h: f64) -> Body<f64> {
    let c = Point2::new(0.0, h / 2.0);
    revolved(
        bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (
                Point2::new(r, 0.0),
                bulge(Point2::new(r, 0.0), Point2::new(r, h), c),
            ),
            (Point2::new(r, h), 0.0),
            (Point2::new(0.0, h), 0.0),
        ]),
        Revolution::Full,
    )
}

fn cone_frustum(r0: f64, r1: f64, h: f64) -> Body<f64> {
    revolved(
        bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r0, 0.0), 0.0),
            (Point2::new(r1, h), 0.0),
            (Point2::new(0.0, h), 0.0),
        ]),
        Revolution::Full,
    )
}

fn cap_at_y(body: &Body<f64>, y: f64) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if (frame.origin().y - y).abs() < 1e-9 && frame.axis().x.abs() < 1e-9 && frame.axis().z.abs() < 1e-9
            )
        })
        .map(|(k, _)| k)
        .collect()
}

#[test]
fn r2_dump_the_corpus() {
    let _ = Tol::witness();
    let sphere = two_arc_sphere();
    shelled("two-arc sphere", &sphere, 0.05, &[]);

    let vase = sphere_zone_vase(1.0, 1.5);
    shelled("sphere-zone vase", &vase, 0.1, &[]);
    shelled("sphere-zone vase opened", &vase, 0.1, &cap_at_y(&vase, 1.5));

    let frustum = cone_frustum(1.0, 0.5, 2.0);
    shelled("cone frustum", &frustum, 0.05, &[]);
    shelled(
        "cone frustum opened",
        &frustum,
        0.05,
        &cap_at_y(&frustum, 2.0),
    );

    let d = vessel(1.0, 2.0);
    shelled("drum", &d, 0.1, &[]);

    let tt = tube_torus(2.0, 0.5);
    shelled("tube torus solid", &tt, 0.1, &[]);
    let tth = tube_torus_hollow(2.0, 0.5, 0.1);
    shelled("tube torus hollow", &tth, 0.02, &[]);

    let b = block(2.0, 3.0, 4.0, Tol::witness());
    shelled("box", &b, 0.25, &[]);
    let v = vessel(1.0, 2.0);
    shelled("vessel", &v, 0.2, &[]);
    shelled("vessel opened", &v, 0.2, &cap_at_y(&v, 2.0));
    let u = tube(0.6, 1.0, 2.0);
    shelled("tube", &u, 0.1, &[]);
    shelled("tube opened", &u, 0.1, &cap_at_y(&u, 2.0));
    let hollow = topo::shell(
        &finished("the operand", v.clone(), tol()),
        0.2,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("hollows")
    .body;
    shelled("hollow vessel again", &hollow, 0.05, &[]);

    let pair = beside(
        &block(2.0, 2.0, 2.0, Tol::witness()),
        &vessel(1.0, 2.0),
        6.0,
    );
    shelled("box beside vessel", &pair, 0.2, &[]);
    shelled(
        "box beside vessel opened",
        &pair,
        0.2,
        &cap_at_y(&pair, 2.0),
    );

    let dsplit = {
        let mut d2 = vessel(1.0, 2.0);
        let edges: Vec<_> = d2.edges().map(|(k, _)| k).collect();
        let seam = edges
            .into_iter()
            .find(|e| super::shell7_common::same_surface(&d2, *e));
        if let Some(e) = seam {
            let _ = super::shell7_common::split_mid(&mut d2, e);
        }
        d2
    };
    println!(
        "[r2rows] drum seam split operand: tier3 {:?}",
        topo::validate_geometric(&dsplit, tol())
    );
    shelled("drum seam split unminted", &dsplit, 0.1, &[]);
}
