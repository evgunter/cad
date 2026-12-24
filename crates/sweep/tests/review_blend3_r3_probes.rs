//! **Review probes for the spine-kind recourse (unit 3), adopted into
//! the fix.** Each row executes a real request and reads the rendered
//! refusal, or the carve, against the wording that reaches the caller.
//!
//! Both rows arrived as the review's evidence that two sentences
//! under-described their doors, and both are kept with their asserts
//! turned round the moment the wording was fixed: what they measured
//! as a defect they now hold as the contract.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use sweep::blend::{
    BlendError, FILLET3_ASSEMBLY_RECOURSE, FILLET3_GEOMETRY_RECOURSE, FILLET3_SPINE_KIND_RECOURSE,
    PairMiss, arm_roster, fillet_edges,
};
use sweep::test_support::{ROD_FILLET, crowned_post, rod_creases, rod_with_flat};
use topo::{Body, EdgeKey, validate_geometric};

fn tol() -> geom_core::Tol {
    geom_core::Tol::witness()
}

fn surfaces_of(body: &Body<f64>, e: EdgeKey) -> (Surface<f64>, Surface<f64>) {
    let ed = body.get_edge(e).unwrap();
    let surface = |he| {
        let h = body.get_half_edge(he).unwrap();
        let f = body.get_loop(h.parent_loop).unwrap().face;
        body.face_surface(f).cloned().unwrap()
    };
    (surface(ed.he_plus), surface(ed.he_minus))
}

/// **C2 / Q5 — a coaxial rim the table does not trace is refused on
/// KIND, and the sentence says so.** The crowned post's shoulder is one
/// sheet of a spindle torus, which meets the cone below it and the flat
/// above it in latitude circles about their one axis. So the symmetry
/// hypothesis holds and the door still refuses, on kind, because
/// `Meridian::trace` has no row for the sheet, with the arm roster as
/// payload.
///
/// That is why the sentence leads with its KINDS and only then names the
/// two families: a wording that led with "a rim between two coaxial
/// surfaces of revolution" would endorse the configuration this row just
/// had refused.
#[test]
fn the_spine_kind_sentence_refuses_a_coaxial_spindle_rim_on_kind() {
    let post = crowned_post(tol());
    let s = sweep::test_support::finished("the crowned post", post.body.clone(), tol());
    for corner in [2, 3] {
        let e = post.one_edge_rim(0, corner);
        let (a, b) = surfaces_of(&s, e);
        let axis = |x: &Surface<f64>| match x {
            Surface::Spindle { frame, .. }
            | Surface::Cone { frame, .. }
            | Surface::Plane { frame } => frame.axis(),
            other => panic!("corner {corner}: an unexpected support {other:?}"),
        };
        assert!(
            [&a, &b]
                .iter()
                .any(|x| matches!(x, Surface::Spindle { .. })),
            "corner {corner}: the shoulder is a spindle sheet"
        );
        assert!(
            axis(&a).cross(axis(&b)).norm() < 1e-12,
            "corner {corner}: coaxial surfaces of revolution"
        );
        let err = fillet_edges(&s, &[e], 0.05, tol())
            .map(|_| ())
            .expect_err("the spindle rim refuses");
        let BlendError::SpineUnsupported { supports, miss, .. } = err.error else {
            panic!("refused as spine-unsupported, got {:?}", err.error)
        };
        assert_eq!(miss, PairMiss::Kinds, "refused on KIND, nothing measured");
        assert_eq!(
            supports,
            arm_roster(),
            "refused on KIND — the pair roster, not the coaxiality hypothesis"
        );
        let text = err.render(geom_brep::recourse::Reading::Build);
        assert!(text.contains(FILLET3_SPINE_KIND_RECOURSE));
        // The kind clause is the sentence's first `;`-delimited segment.
        let kind_clause = FILLET3_SPINE_KIND_RECOURSE
            .split(';')
            .next()
            .expect("the sentence's kind clause is its first ;-delimited segment");
        for kind in ["plane", "sphere", "cylinder", "cone", "torus"] {
            assert!(
                kind_clause.contains(kind),
                "it names the kinds the arm table traces, {kind} among them:\n{text}"
            );
        }
    }
}

/// **C3 / C5 / C4 — the ruled family's own door, followed as a caller
/// would, and named by all three sentences that describe it.** "A
/// ruling shared by two supports that are each a plane or a cylinder"
/// read by a caller with a rod is the cylinder–plane crease, not a
/// cube edge; it carves through `fillet_edges`, tier-3 valid.
///
/// The same carve is described by two SIBLING sentences, and both
/// under-described it: the assembly sentence's open clause named only
/// plane–plane links at trivalent corners, and the geometry sentence
/// said the surgery reads "planes (for a fillet's rim, also a sphere
/// cap)" — narrower than the cylinder supports and the transverse-cap
/// termination this one carve exercises. Both now name it, and this
/// row is what holds them to it.
#[test]
fn the_ruled_crease_carves_and_all_three_sentences_name_it() {
    let rod = rod_with_flat(tol());
    let creases = rod_creases(&rod);
    assert_eq!(creases.len(), 2, "two cylinder–plane creases");
    for &e in &creases {
        let (a, b) = surfaces_of(&rod, e);
        assert!(
            matches!(
                (&a, &b),
                (Surface::Cylinder { .. }, Surface::Plane { .. })
                    | (Surface::Plane { .. }, Surface::Cylinder { .. })
            ),
            "a cylinder–plane crease"
        );
    }
    let out = fillet_edges(
        &sweep::test_support::at_rest(&rod, tol()),
        &creases,
        ROD_FILLET,
        tol(),
    )
    .unwrap_or_else(|e| {
        panic!(
            "the ruled crease carves, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        )
    });
    validate_geometric(&out.body, tol()).expect("tier 3");
    // The assembly sentence's OPEN clause — its first `;`-delimited
    // segment — must name this termination, not only the plane–plane
    // link at a trivalent corner.
    let open_clause = FILLET3_ASSEMBLY_RECOURSE.split(';').next().unwrap();
    for want in ["cylinder", "ruling", "TRANSVERSE CAPS"] {
        assert!(
            open_clause.contains(want),
            "the assembly sentence's open clause must name the ruled chain ({want:?} \
             missing): {open_clause}"
        );
    }
    // And the geometry sentence must name the support kinds the
    // surgery actually reads, cylinder among them.
    for want in ["cylinder", "cone", "sphere", "plane"] {
        assert!(
            FILLET3_GEOMETRY_RECOURSE.contains(want),
            "the geometry sentence must name the {want} support the surgery reads: \
             {FILLET3_GEOMETRY_RECOURSE}"
        );
    }
}
