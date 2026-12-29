//! **A cone face is on one half of the cone that its file states.** STEP's
//! `conical_surface` is the double cone, and the kernel's cone is the half
//! that its axis runs into (`docs/DESIGN.md` `[surfaces]`), so import gives
//! each face the half that its bounds are on: the one the file's axis runs
//! into or the other, and one of each where two faces cite one entity.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::Surface;
use geom_core::Tol;
use step_import::{ImportOptions, StepImport, import_step};
use topo::Body;

use crate::common::step_text::Text;

/// The slope of the double cone, whose apex is the origin.
const SLOPE: f64 = 0.5;

/// A solid of revolution about `z`, millimetres: discs at `±30`, and between
/// them walls through the `rings`, each `(z, r)` from the bottom up. A wall
/// is the cylinder between two rings of one radius, and between two others
/// it cites the one `CONICAL_SURFACE` of the file, stated on the half that
/// `opens` along `z`.
fn turned(rings: &[(f64, f64)], opens: f64) -> String {
    let (up, x) = ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let mut t = Text::default();
    let place = t.frame([0.0, 0.0, 20.0 * opens], [0.0, 0.0, opens], x);
    let cone = t.add(format!(
        "CONICAL_SURFACE('',#{place},{:?},{:?})",
        20.0 * SLOPE,
        SLOPE.atan()
    ));
    let edges: Vec<usize> = rings
        .iter()
        .map(|&(z, r)| {
            let (v, c) = (t.vertex([r, 0.0, z]), t.circle([0.0, 0.0, z], up, x, r));
            t.edge(v, v, c)
        })
        .collect();
    let mut faces = Vec::new();
    for (pair, ring) in edges.windows(2).zip(rings.windows(2)) {
        let wall = if ring[0].1 == ring[1].1 && ring[0].0.abs() < 30.0 {
            let f = t.frame([0.0; 3], up, x);
            t.add(format!("CYLINDRICAL_SURFACE('',#{f},{:?})", ring[0].1))
        } else {
            cone
        };
        faces.push(t.face_loops(wall, &[&[(pair[0], true)], &[(pair[1], false)]], true));
    }
    for (at, forward) in [(0, false), (rings.len() - 1, true)] {
        let f = t.frame([0.0, 0.0, rings[at].0], up, x);
        let plane = t.add(format!("PLANE('',#{f})"));
        faces.push(t.face_sensed(plane, &[(edges[at], forward)], forward));
    }
    t.solid(&faces, "1.E-07")
}

/// The height over the apex of each cone face's lowest corner, along its
/// cone's own axis, with that axis's `z`.
fn cones(body: &Body<f64>) -> Vec<(f64, f64)> {
    let mut out = Vec::new();
    for (face, record) in body.faces() {
        let Ok(Surface::Cone(cone)) = body.face_surface(face) else {
            continue;
        };
        let mut low = f64::INFINITY;
        for (at, _, _) in body.face(face).unwrap().loops() {
            let topo::LoopBoundary::Cycle { first } = body.get_loop(at).unwrap().boundary else {
                continue;
            };
            for he in body.loop_cycle(first).unwrap() {
                let v = body.get_half_edge(he).unwrap().start;
                let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                low = low.min((p - cone.apex()).dot(cone.axis()));
            }
        }
        assert!(record.sense.same_sense(), "a wall's material is inside it");
        out.push((low, cone.axis().z));
    }
    out.sort_by(|a, b| a.1.total_cmp(&b.1));
    out
}

/// **Two faces that cite one `CONICAL_SURFACE` from its two sides are on two
/// cones**, a spool whose neck is a cylinder between them, whichever half
/// the file states: each cone's axis runs from the apex they share into its
/// own wall, and the body measures the closed form.
#[test]
fn two_faces_of_one_double_cone_are_on_a_half_each() {
    let tol = Tol::witness();
    let rings = [(-30.0, 15.0), (-10.0, 5.0), (10.0, 5.0), (30.0, 15.0)];
    for opens in [1.0, -1.0] {
        let text = turned(&rings, opens);
        let StepImport::Solid { body, .. } = import_step(&text, &ImportOptions::default(), tol)
            .unwrap_or_else(|e| panic!("opens {opens}: imports: {}", e.render()))
        else {
            panic!("opens {opens}: imports as a solid");
        };
        assert_eq!(topo::validate_geometric(&body, tol), Ok(()));
        let cones = cones(&body);
        assert_eq!(cones.len(), 2, "opens {opens}: {cones:?}");
        for ((low, axis), want) in cones.into_iter().zip([-1.0, 1.0]) {
            assert!((axis - want).abs() < 1e-15, "opens {opens}: axis {axis}");
            assert!((low - 0.010).abs() < 1e-12, "opens {opens}: from {low}");
        }
        let want = PI * (2.0 * 20.0 / 3.0 * (25.0 + 75.0 + 225.0) + 25.0 * 20.0) * 1e-9;
        let got = topo::test_support::pinned_volume("the spool", &body, tol).volume;
        assert!((got - want).abs() < 1e-9 * want, "{got} m³, not {want}");
    }
}

/// **A face that runs through the apex from one half to the other is
/// refused**, naming the face and both halves: the file has to state it as
/// two.
#[test]
fn a_face_on_both_halves_is_refused() {
    let text = turned(&[(-30.0, 15.0), (30.0, 15.0)], 1.0);
    let said = match import_step(&text, &ImportOptions::default(), Tol::witness()) {
        Ok(_) => panic!("a face on both halves of a cone imports"),
        Err(e) => e.render(),
    };
    assert!(said.contains("both halves of a cone"), "{said}");
}
