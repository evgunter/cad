//! **Degenerate loops that DO carry a meridian**, so
//! `walk::require_a_meridian` admits them, measured for what
//! `tessellate` then answers. They are the known edge of that guard:
//! it asks whether a meridian traversal exists, and these loops have
//! one.
//!
//! The zero-width loops that used to be measured here — meridians only,
//! all on one column — are refused typed by the walk's other premise, on
//! the EDGES their iso sides open
//! ([`mesh::TessellateError::SingleColumnCurvedFace`]), and their rows
//! live with that guard's class in `loops_with_no_rim.rs`. What is left
//! here is the one shape the meridian guard admits and nothing else
//! refuses structurally:
//!
//! * **A rim-only cap wearing a spur** — a meridian strut from the rim
//!   toward the pole, walked up and back.
//!
//! **A cap wearing a strut stands outside `tessellate`'s contract.** The
//! strut is a scaffolding edge (`EdgeCurveSpec::arc_of_circle`), not the
//! face's wrap edge, and its tip is a valence-1 vertex: `topo::validate`
//! passes the body and `topo::validate_closed` refuses it
//! (`ScaffoldingStrutVertex`), whether the strut stops short of the pole
//! or reaches it. `mesh::tessellate` asks for "a closed solid at rest
//! (tier 2, with tier-3 geometry)" and does not re-validate, and the
//! census where it joins the patches names this very input, a tier-1
//! scaffolding strut, as a broken precondition of its assertion
//! (`tessellate::joined`'s docs). So the strut's cells are no promise
//! about a valid body. They record what the lanes answer today on a body
//! tier 2 refuses, kept until mesh's door refuses a strut typed
//! (`work/tesslane/mesh-walk-refuses-a-face-holding-a-lone-ring.md`
//! carries that unit and its conditions):
//!
//! * the meridian guard admits the strutted loop, which is the one claim
//!   about the guard;
//! * the strut that stops short leaves the pole interior, and its answer
//!   changes cell by cell (the row's doc has the scan). A STEP file
//!   stating it never reaches this lane: import makes the pole the
//!   tip of one wrap edge, the seamed statement
//!   (`step-import/tests/chart_singularity_vertex.rs`).
//!
//! **The valid body is the seamed cap**: the same shape with a WRAP edge
//! from rim to pole and back (`the_one_face_ball::wrap_tip_hemisphere`,
//! tier-3 valid). It is what a strut reaching the pole only looks like,
//! and it is the body the row holds to "meshes watertight".
//!
//! Every outcome here is read where debug assertions run, which is
//! every profile this workspace builds; the census is a `debug_assert`,
//! so the rows are gated on it.
#![cfg(debug_assertions)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use common::witness_bodies::one_circle_cut;
use core::f64::consts::FRAC_PI_2;
use geom::SurfaceKind;
use geom::{Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::{Point3, Tol, Vec3};
use topo::Body;
use topo::construction::Construct;
use topo::construction::MevSite;

fn unit_sphere() -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// The same great circle by latitude: `eval(t) = (cos t, 0, sin t)`.
fn meridian_by_latitude() -> Curve3<f64> {
    Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

/// What `tessellate` answers for `body`, reduced to the part that is a
/// disposition: the refusal's variant, the panic's opening words, or —
/// for a mesh — whether the first face on a `kind` surface emitted
/// anything and which `check_mesh` verdict the whole mesh gets. Payload
/// numbers are dropped on purpose: they move with δ and ε, and the rows
/// pin dispositions.
fn disposition(body: &Body<f64>, kind: SurfaceKind, delta: f64) -> String {
    let tol = Tol::witness();
    let answered = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        mesh::tessellate(body, delta, tol)
    }));
    let word = |debug: String| {
        debug
            .split([' ', '(', '{'])
            .next()
            .unwrap_or_default()
            .to_owned()
    };
    match answered {
        Err(payload) => {
            let said = payload
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| payload.downcast_ref::<&str>().map(|s| (*s).to_owned()))
                .unwrap_or_default();
            format!("panic: {}", said.chars().take(13).collect::<String>())
        }
        Ok(Err(refusal)) => format!("refused: {}", word(format!("{refusal:?}"))),
        Ok(Ok(mesh)) => {
            let emitted = mesh
                .patches
                .iter()
                .find(|p| body.face_surface(p.face).unwrap().kind() == kind)
                .is_some_and(|p| !p.triangles.is_empty());
            let verdict = match mesh::validate::check_mesh(&mesh) {
                Ok(()) => "watertight".to_owned(),
                Err(e) => word(format!("{e:?}")),
            };
            format!(
                "mesh: {kind:?} face {}, {verdict}",
                if emitted { "emitted" } else { "EMPTY" }
            )
        }
    }
}

/// The rim-only cap above `z = ½` closed by its disc, with a meridian
/// strut added from the rim's `t = 0` vertex up to latitude `tip`,
/// inside the sphere face — so that face's loop is the two rim arcs and
/// the strut walked up and back.
fn cap_with_a_spur(tip: f64) -> Body<f64> {
    let tol = Tol::witness();
    let z = 0.5_f64;
    let rim = Curve3::circle(
        Point3::new(0.0, 0.0, z),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture((1.0 - z * z).sqrt()),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let disc = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, z),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
    };
    let mut body = one_circle_cut(&rim, unit_sphere(), Some(disc));
    let foot = rim.eval(0.0);
    let (cap, _) = body
        .faces()
        .find(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Sphere { .. })))
        .unwrap();
    let outer = body.get_face(cap).unwrap().outer;
    let topo::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the cap's loop is a cycle")
    };
    let at = body
        .loop_cycle(first)
        .unwrap()
        .into_iter()
        .find(|&h| {
            let he = body.get_half_edge(h).unwrap();
            let v = body.get_vertex(he.start).unwrap();
            (*body.get_point(v.point).unwrap() - foot).norm() < 1e-9
        })
        .unwrap();
    let strut = meridian_by_latitude();
    body.mev(
        MevSite::Fan { he1: at, he2: at },
        strut.eval(tip),
        EdgeCurveSpec::arc_of_circle(strut, z.asin(), tip).unwrap(),
        tol,
    )
    .unwrap();
    body
}

/// **A strutted cap outside the contract and the valid seamed cap, at
/// two δ each: four cells, pinned as what they answer today.** The module
/// docs say what the strutted body is (`topo::validate_closed` refuses
/// it) and why its cells are no promise.
///
/// * The guard admits both loops: each has a meridian, so no answer is
///   `MeridianFreeCurvedFace`. That is the row's one claim about a guard.
/// * The VALID seamed cap (a wrap edge from rim to pole and back,
///   tier-3 valid) meshes watertight at both δ. These two cells are a
///   promise: a valid body, meshed.
/// * The strut that stops SHORT of the pole refuses `Triangulation` at
///   these two δ.
///   **That is two cells of a face whose answer changes at the
///   neighbouring δ.** Over tips 0.02 to 1.0 short of the pole and δ 0.3
///   to 10⁻³ (96 cells, dev, default ε) the face refuses `Triangulation`
///   at 65, and at 31 its sphere face certifies and the join's census
///   panics ("chord segment … is an edge of N face triangles"), which is
///   the broken precondition that census' doc names and not a defect of
///   a valid body.
///
///   How the refusal comes about says what the body is. The walk reads
///   the strut as a column, so the face's polygon is no box: the
///   triangulation's hull has sides that are no constraint. The
///   correction puts a point at such a side's middle; where rounding
///   leaves it a hair inside, the hull side stays, with the point as the
///   apex of a sliver on it, and that sliver asks for the same middle
///   again: a point at a vertex already there, which the lane refuses
///   (`mesh::correction`, "A point that cannot be inserted"). A valid
///   rectangle face's hull is its polygon, every side a constraint, and
///   an interior side with a point beside its middle is flipped away.
///
///   The same scan read otherwise before, and the history is why two
///   cells are no promise: on main, with no correction on this lane, 75
///   `CertificateExceeded` and 21 panics; with the correction as first
///   built (a point at an existing vertex skipped and asked again each
///   round), 61 `CertificateExceeded`, 2 `UnresolvedWinding` and 33
///   panics. Nothing but a certificate ever stood between this body and
///   that census, and a certificate is no guard. No scan is committed: a
///   row that pinned a panic is not wanted, and one that forbade it
///   cannot pass until the door refuses the strut.
#[test]
fn a_strutted_cap_outside_the_contract_and_the_valid_seamed_cap_answer_as_pinned() {
    let seamed = crate::the_one_face_ball::wrap_tip_hemisphere();
    assert_eq!(
        topo::validate_geometric(&seamed, Tol::witness()),
        Ok(()),
        "the seamed cap is tier-3 valid"
    );
    let strutted = cap_with_a_spur(FRAC_PI_2 - 0.3);
    assert!(
        topo::validate(&strutted).is_ok() && topo::validate_closed(&strutted).is_err(),
        "the strutted cap is tier-1 valid and tier 2 refuses it"
    );
    let measured: Vec<(&str, f64, String)> = [
        ("a strut short of the pole", strutted),
        ("the valid seamed cap", seamed),
    ]
    .into_iter()
    .flat_map(|(name, body)| {
        [0.01, 0.1].map(|delta| (name, delta, disposition(&body, SurfaceKind::Sphere, delta)))
    })
    .collect();
    for (name, delta, got) in &measured {
        assert_ne!(
            got.as_str(),
            "refused: MeridianFreeCurvedFace",
            "{name}, δ = {delta}: the loop carries a meridian"
        );
    }
    let want = [
        ("a strut short of the pole", 0.01, "refused: Triangulation"),
        ("a strut short of the pole", 0.1, "refused: Triangulation"),
        (
            "the valid seamed cap",
            0.01,
            "mesh: Sphere face emitted, watertight",
        ),
        (
            "the valid seamed cap",
            0.1,
            "mesh: Sphere face emitted, watertight",
        ),
    ];
    let got: Vec<(&str, f64, &str)> = measured
        .iter()
        .map(|(name, delta, d)| (*name, *delta, d.as_str()))
        .collect();
    assert_eq!(got, want);
}
