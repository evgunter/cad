//! VERBS-RING review probe (reviewer lane r1): naming totality for
//! the WIRE-outer + hole composition — `m4_pr3_names.rs` covers the
//! lamina outer + hole ring; this covers the axis-touching outer
//! whose holes still insert as lamina cavities. `check_total` runs
//! inside `name_revolve`, so a hole entity the emitter missed fails
//! the evaluation itself; the row also pins the hole's names landing
//! under loop index 1.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, EntityKind, EvalOptions, Evaluation, MeridianEnd, ProfileDoc, ProfileEdgeRef,
    RecipeNodeId, RoleSeg, band, band_rim, meridian_vertex,
};
use fixture::{ang, insert, minted, on_frame, revolve_about, table};
use geom_core::Tol;

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(
        doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    )
}

fn pe(doc: &editor_core::ProfileDoc, node: RecipeNodeId, l: u32, s: u32) -> ProfileEdgeRef {
    crate::fixture::piece(doc, node, l as usize, s as usize)
}

fn pv(
    doc: &editor_core::ProfileDoc,
    node: RecipeNodeId,
    l: u32,
    v: u32,
) -> editor_core::ProfileVertexRef {
    crate::fixture::vpiece(doc, node, l as usize, v as usize)
}

#[test]
fn full_wire_holed_revolve_names_totally() {
    let doc = ProfileDoc::empty_derived("ring_r1_names_probe", Tol::witness());
    let (doc, p) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![
            // Outer touches the axis along its left edge (wire
            // case); the hole is strictly off-axis.
            vec![(0.0, 0.0), (2.0, 0.0), (2.0, 3.0), (0.0, 3.0)],
            vec![(0.5, 1.0), (1.5, 1.0), (1.5, 2.0), (0.5, 2.0)],
        ],
    );
    let (doc, rev) = insert(
        doc,
        revolve_about(
            p,
            (0.0, 0.0),
            crate::fixture::along_y(),
            ang(std::f64::consts::TAU),
        ),
    );
    let ev = run(&doc);
    // Totality: `check_total` ran inside name_revolve — reaching a
    // table at all means every body entity is named.
    let t = table(&ev, rev);
    // The hole's entities land under loop index 1, seam-meridian
    // taxonomy (holes are lamina even under a wire outer).
    for s in 0..4 {
        assert!(t.lookup(&band(rev, pe(&doc, rev, 1, s))).is_some());
        assert!(t.lookup(&band_rim(rev, pv(&doc, rev, 1, s))).is_some());
        // A seam meridian on a cylinder only; the hole's sides
        // alternate between cylinders and plane annuli.
        let has = |s: u32| {
            t.lookup(&minted(
                EntityKind::Edge,
                rev,
                RoleSeg::Meridian(MeridianEnd::Seam, pe(&doc, rev, 1, s).into()),
            ))
            .is_some()
        };
        assert_ne!(has(s), has((s + 1) % 4), "hole side {s}");
        assert!(
            t.lookup(&meridian_vertex(
                MeridianEnd::Seam,
                rev,
                pv(&doc, rev, 1, s)
            ))
            .is_some()
        );
    }
    // And the wire outer names one band per off-axis side (loop 0), its
    // cylinder's seam the one meridian, the axis side none.
    for s in 0..3 {
        assert!(
            t.lookup(&band(rev, pe(&doc, rev, 0, s))).is_some(),
            "outer side {s}"
        );
    }
    assert!(t.lookup(&band(rev, pe(&doc, rev, 0, 3))).is_none());
    assert!(
        t.lookup(&minted(
            EntityKind::Edge,
            rev,
            RoleSeg::Meridian(MeridianEnd::Seam, pe(&doc, rev, 0, 1).into()),
        ))
        .is_some(),
        "the outer cylinder's seam"
    );
}

/// **A half turn names its one cap once, by its start role**: the
/// axis-touching square revolved through π ends with the merge that makes
/// its two caps one face (`sweep::RevolvedKind::Partial`'s `closing_merge`).
/// `check_total` runs inside `name_revolve`, so a table at all means
/// every entity of the merged body is named; the one cap answers to
/// `RevolveCap(Start)` and `RevolveCap(End)` binds nothing, and the
/// axis side, inside the cap, names no edge
/// (`work/refs/a-half-revolves-end-roles-name-nothing-once-its-caps-are-one.md`).
#[test]
fn a_half_turn_names_its_one_cap_by_its_start_role() {
    let doc = ProfileDoc::empty_derived("ring_r1_names_probe_half", Tol::witness());
    let (doc, p) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (2.0, 0.0), (2.0, 3.0), (0.0, 3.0)]],
    );
    let (doc, rev) = insert(
        doc,
        revolve_about(
            p,
            (0.0, 0.0),
            crate::fixture::along_y(),
            ang(std::f64::consts::PI),
        ),
    );
    let ev = run(&doc);
    let t = table(&ev, rev);
    let region = editor_core::test_support::swept_region(
        &doc,
        rev,
        editor_core::CapEnd::Start,
        geom_core::Tol::witness(),
    );
    let cap = |m| {
        t.lookup(&minted(
            EntityKind::Face,
            rev,
            RoleSeg::RevolveCap(m, region.clone()),
        ))
    };
    assert!(
        cap(MeridianEnd::Start).is_some(),
        "the one cap, by its start role"
    );
    assert!(
        cap(MeridianEnd::End).is_none(),
        "the end role names nothing"
    );
    for s in 0..3 {
        assert!(
            t.lookup(&band(rev, pe(&doc, rev, 0, s))).is_some(),
            "side {s}'s wall"
        );
    }
    assert!(
        t.lookup(&minted(
            EntityKind::Edge,
            rev,
            RoleSeg::AxisEdge(pe(&doc, rev, 0, 3).into()),
        ))
        .is_none(),
        "the axis side lies inside the one cap"
    );
}
