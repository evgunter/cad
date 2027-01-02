//! **A body cut twice certifies over its box** (ERROR-DESIGN E6): a slab
//! on a slanted quadrilateral, one corner of it toleranced, cut level, and
//! its lower half cut upright.
//!
//! The second cut crosses the lower half's floor and its section at points
//! that stand over each other, so that they share a coordinate of the cut
//! in truth and are computed apart. Red where the split orders crossings of
//! different faces: rounding orders the two at `f64` and the box proves
//! them tied, so the records part and the leaf is refused at any width.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, plane_on, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileDoc, ProfileProgram,
    SplitHalf, UnitSym, VarName,
};
use geom_core::Tol;

/// The slab of height `h` on the quadrilateral `corners`, its third corner
/// at `x = w ± half`, cut level at `z`, and the lower half cut upright at
/// `x`.
fn cut_twice(corners: [(f64, f64); 4], half: f64, h: f64, (z, x): (f64, f64)) -> ProfileDoc {
    let name = || VarName::from_static("w");
    let doc = ProfileDoc::empty_derived("cut-twice", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: corners[2].0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let mut outline = corners.map(|(x, y)| [len(x), len(y)]);
    outline[2][0] = Formula::named(name(), Dimension::Length);
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![LoopProgram::polygon_expr(outline).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, slab) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(h),
            slide: editor_core::straight(),
        },
    );
    let tool = plane_on(&doc, slab, [0.0, 0.0, z], [0.0, 0.0, 1.0]);
    let (doc, level) = insert(
        doc,
        Node::Split {
            target: slab.into(),
            tool,
        },
    );
    let low = doc
        .output(level, SplitHalf::Below.port())
        .expect("a split defines a port per half");
    let tool = plane_on(&doc, low, [x, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (doc, _) = insert(
        doc,
        Node::Split {
            target: Operand::Var(low).into(),
            tool,
        },
    );
    doc
}

/// Pinned red at ε 1e-9, where the box reads the edge's entering a face
/// as `Negative` and the nominal as `Zero`, so no leaf certifies at
/// `w = 1.13 ± 1e-3`: since PR 9980 the cut of a corner is moved over the
/// box and not at the nominal. Its fix is
/// `work/pointlink/a-corner-is-divided-by-a-direction-that-the-kernel-draws.md`.
/// At 1e-6 and the least ε the row runs as written, and passes.
#[test]
fn a_slab_cut_level_and_then_upright_certifies_whole_in_one_leaf() {
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-9],
        "a_slab_cut_level_and_then_upright_certifies_whole_in_one_leaf",
        &[
            "w = 1.13 ± 1e-3",
            "FlipCrossing",
            "geom_brep::EntersRead::Enters",
            "from: Zero, to: Negative",
        ],
        a_slab_cut_level_and_then_upright_certifies_whole_in_one_leaf_row,
    );
}

fn a_slab_cut_level_and_then_upright_certifies_whole_in_one_leaf_row() {
    // The slab's right side, back corner and left side, its height, and the
    // two cuts' places: poses whose tied crossings round apart at `f64`.
    for (a, b, c, w, h, cuts) in [
        (-0.21, 0.9, 1.1, 1.13, 0.7, (0.3, 0.37)),
        (0.33, 1.07, 0.93, 1.05, 0.859, (0.4776, 0.415)),
        (0.07, 0.77, 1.23, 0.83, 1.3, (0.61, 0.59)),
        (0.29, 1.19, 0.71, 1.17, 0.9, (0.41, 0.71)),
    ] {
        for half in [1e-6, 1e-3] {
            let label = format!("w = {w} ± {half:e}");
            let doc = cut_twice([(0.0, 0.0), (1.0, a), (w, b), (0.0, c)], half, h, cuts);
            let v = drive(
                &doc,
                &analyzed_box(&doc, &AnalysisPolicy::default()),
                &DriveConfig {
                    max_leaves: 32,
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                Tol::witness(),
            )
            .unwrap_or_else(|e| panic!("{label}: the drive runs: {e:?}"));
            let refused: Vec<String> = v
                .refused()
                .iter()
                .map(|l| format!("{:?}", l.reason).chars().take(300).collect())
                .collect();
            assert_eq!(
                (v.certified().len(), refused),
                (1, Vec::new()),
                "{label}: the leaves that certify, and why the others do not"
            );
        }
    }
}
