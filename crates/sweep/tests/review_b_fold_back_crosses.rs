//! Review-B probe (EMBEDCHART fold-back, PR 8073): a pair near a
//! stops-row corner that crosses must not read `Embedded`. A small brick
//! void is inserted (by carried evidence, unchecked) across one end of
//! the wedge cavity's hyperbola; each of its faces is asked against the
//! cavity's cap and cone there.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Interval, Point2, Sign, Tol, Vec2};
use profile::{Profile, SketchPlane};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::boolean::voids::{VoidContainment, VoidEvidence, insert_void};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};
use topo::{Body, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

fn hollow(r0: f64, r1: f64, h: f64, turn: f64, t: f64) -> Body<f64> {
    let lp = profile::test_support::bulge_loop(
        [(0.0, 0.0), (r0, 0.0), (r1, h), (0.0, h)]
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![lp]).validate(tol()).unwrap();
    let axis = RevolveAxis { origin: Point2::new(0.0, 0.0), dir: Vec2::new(0.0, 1.0) };
    let operand = sweep::test_support::taken::<f64>(
        revolve(&profile, axis, Revolution::Partial(turn), tol()).unwrap().body,
        tol(),
    )
    .unwrap();
    topo::shell(&operand, t, tol()).map(|s| s.body).unwrap().into_body()
}

fn run(what: &str, r0: f64, r1: f64, h: f64, turn: f64, t: f64, s: f64, off: [f64; 3]) {
    let body = hollow(r0, r1, h, turn, t);
    // Every hyperbola end, with its cap and cone.
    let mut ends = Vec::new();
    for (_, e) in body.edges() {
        let nurbs = body
            .get_curve_geom(e.curve)
            .and_then(|c| c.certified())
            .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Nurbs(_)));
        if !nurbs {
            continue;
        }
        let face = |he| body.get_loop(body.get_half_edge(he).unwrap().parent_loop).unwrap().face;
        let (fa, fb) = (face(e.he_plus), face(e.he_minus));
        for he in [e.he_plus, e.he_minus] {
            let v = body.get_half_edge(he).unwrap().start;
            let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            ends.push((p, fa, fb));
        }
    }
    let band = Band::linear(tol()).unwrap();
    let mut crosses = 0;
    let mut embedded_bad = Vec::new();
    for (i, &(p, fa, fb)) in ends.iter().enumerate() {
        let c = [p.x + off[0], p.y + off[1], p.z + off[2]];
        let void: Body<f64> = sweep::test_support::brick(
            (c[0] - s, c[0] + s),
            (c[1] - s, c[1] + s),
            (c[2] - s, c[2] + s),
            tol(),
        );
        let mut dst = body.clone();
        let (solid, _) = dst.solids().next().unwrap();
        let evidence = VoidEvidence {
            shells: void.shells().map(|(k, _)| (k, VoidContainment::Carried { sign: Sign::Positive })).collect(),
        };
        let before: Vec<FaceKey> = dst.faces().map(|(k, _)| k).collect();
        insert_void(&mut dst, solid, void, &evidence).expect("inserted");
        let brick_faces: Vec<FaceKey> = dst.faces().map(|(k, _)| k).filter(|k| !before.contains(k)).collect();
        let g = topo::geometric(&dst, tol()).expect("geometric facts");
        let mut all = brick_faces.clone();
        all.extend([fa, fb]);
        let whole = topo::clearance::embedded(&g, all, band, Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 }).verdict;
        println!("[probe] {what} end {i} all six brick faces with cap and cone: {whole:?}");
        assert!(!matches!(whole, Embedding::Embedded), "{what} end {i}: a brick across the corner is not Embedded");
        for &bf in &brick_faces {
            for (name, f) in [("cap/cone a", fa), ("cap/cone b", fb)] {
                let v = topo::clearance::embedded(
                    &g,
                    vec![f, bf],
                    band,
                    Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 },
                )
                .verdict;
                println!("[probe] {what} end {i} {name} {f:?} x brick {bf:?}: {v:?}");
                if matches!(v, Embedding::Crosses { .. }) {
                    crosses += 1;
                }
                if matches!(v, Embedding::Embedded) {
                    embedded_bad.push((i, name, f, bf));
                }
            }
        }
    }
    println!("[probe] {what}: {} ends, {crosses} Crosses, Embedded pairs {embedded_bad:?}", ends.len());
    let _ = Interval::from_bounds(0.0, 0.0);
}

#[test]
fn review_b_a_brick_across_the_wedges_hyperbola_end() {
    // Centered on the end: every brick face either crosses or misses.
    run("wedge centered", 4.0 / 64.0, 2.0 / 64.0, 8.0 / 64.0, core::f64::consts::FRAC_PI_2, 1.0 / 128.0, 0.002, [0.0; 3]);
}

#[test]
fn review_b_a_brick_across_the_frustums_hyperbola_end() {
    run("frustum centered", 1.0, 0.5, 2.0, 3.0 * core::f64::consts::FRAC_PI_2, 0.05, 0.02, [0.0; 3]);
}

/// A brick whose one face at `y = y_v + d` (`d` toward the cavity's
/// inside) cuts the cap and the cone both, just inside the corner at the
/// hyperbola's end: that face crosses each, so neither pair is Embedded.
fn through_the_corner(what: &str, r0: f64, r1: f64, h: f64, turn: f64, t: f64, s: f64, d: f64) {
    let body = hollow(r0, r1, h, turn, t);
    let band = Band::linear(tol()).unwrap();
    let mut bad = Vec::new();
    let mut n = 0;
    for (_, e) in body.edges() {
        let nurbs = body
            .get_curve_geom(e.curve)
            .and_then(|c| c.certified())
            .is_some_and(|c| matches!(c.carrier(), geom::Curve3::Nurbs(_)));
        if !nurbs {
            continue;
        }
        let face = |he| body.get_loop(body.get_half_edge(he).unwrap().parent_loop).unwrap().face;
        let (fa, fb) = (face(e.he_plus), face(e.he_minus));
        for he in [e.he_plus, e.he_minus] {
            let v = body.get_half_edge(he).unwrap().start;
            let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            let up = p.y < h / 2.0;
            let y0 = if up { p.y + d } else { p.y - d };
            let (ylo, yhi) = if up { (y0, y0 + 2.0 * s) } else { (y0 - 2.0 * s, y0) };
            let void: Body<f64> = sweep::test_support::brick(
                (p.x - s, p.x + s),
                (ylo, yhi),
                (p.z - s, p.z + s),
                tol(),
            );
            let mut dst = body.clone();
            let (solid, _) = dst.solids().next().unwrap();
            let evidence = VoidEvidence {
                shells: void.shells().map(|(k, _)| (k, VoidContainment::Carried { sign: Sign::Positive })).collect(),
            };
            let before: Vec<FaceKey> = dst.faces().map(|(k, _)| k).collect();
            insert_void(&mut dst, solid, void, &evidence).expect("inserted");
            let cut: Vec<FaceKey> = dst
                .faces()
                .map(|(k, _)| k)
                .filter(|k| !before.contains(k))
                .filter(|&k| match dst.face_surface(k) {
                    Ok(geom::Surface::Plane { frame }) => {
                        let nrm = dst.face_surface(k).unwrap().normal(0.0, 0.0);
                        nrm.y.abs() > 0.999 && (frame.origin().y - y0).abs() < 1e-12
                    }
                    _ => false,
                })
                .collect();
            assert_eq!(cut.len(), 1, "{what}: one face at y0");
            let g = topo::geometric(&dst, tol()).expect("geometric facts");
            for f in [fa, fb] {
                let v = topo::clearance::embedded(
                    &g,
                    vec![f, cut[0]],
                    band,
                    Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 },
                )
                .verdict;
                n += 1;
                println!("[corner] {what} vertex at {p:?}, {f:?} x the cutting face: {v:?}");
                if matches!(v, Embedded) {
                    bad.push((p, f));
                }
            }
        }
    }
    println!("[corner] {what}: {n} asks, Embedded: {bad:?}");
    assert!(bad.is_empty(), "{what}: a face cutting the corner reads Embedded: {bad:?}");
}

use Embedding::Embedded;

#[test]
fn review_b_a_face_cutting_the_wedges_corner_crosses() {
    for d in [1e-3, 1e-5] {
        through_the_corner("wedge", 4.0 / 64.0, 2.0 / 64.0, 8.0 / 64.0, core::f64::consts::FRAC_PI_2, 1.0 / 128.0, 0.004, d);
    }
}

#[test]
fn review_b_a_face_cutting_the_frustums_corner_crosses() {
    for d in [1e-2, 1e-4] {
        through_the_corner("frustum", 1.0, 0.5, 2.0, 3.0 * core::f64::consts::FRAC_PI_2, 0.05, 0.05, d);
    }
}
