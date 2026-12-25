//! **No leaf certifies beside a member that refuses, where a block's edge ends
//! on a drum's rim at a shallow angle.** The edge leaves the rim by a hundredth
//! of a radian, so a drum a fraction of the band's zero wider has it cross the
//! rim again, tens of zeros from its end. The cut at such a radius refuses or
//! leaves readings open, and at the nominal it builds with none.
//!
//! What holds the leaf is not said here: the edge crosses the rim's two faces
//! where it crosses the rim, so more than one reader meets the second crossing,
//! and each may come to be read otherwise.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{against, desc, insert, len, step};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, BodyRead, CancelToken, Dimension, DocEdit, EvalOptions, Formula, FreeVar, LoopProgram,
    Node, Operand, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, VarName,
};
use geom_core::Tol;

/// The band's zero.
fn zero() -> f64 {
    geom_core::Band::linear(Tol::witness()).unwrap().zero()
}

/// A drum of radius `0.5 + p`, its radius free by `half` either way, less a
/// block whose corner is on the rim at the nominal, turned about the edge that
/// ends there so that no face of it lies along one of the drum's.
fn cut(p: f64, half: f64) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived("a-block-on-a-drums-rim", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("radius"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.5 + p,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(uniform(half)),
            }),
        },
    );
    let circle = LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius: Formula::named(VarName::from_static("radius"), Dimension::Length),
    };
    let extrude = |doc, profile: RecipeNodeId, by| {
        let node = Node::Extrude {
            profile: profile.into(),
            distance: len(by),
            slide: editor_core::straight(),
        };
        insert(doc, node)
    };
    let (doc, disc) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: vec![circle],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, drum) = extrude(doc, disc, 1.0);
    let side = desc(vec![vec![(-1.0, 0.0), (0.0, 0.0), (0.0, 0.3), (-1.0, 0.3)]]);
    let (doc, side) = insert(doc, Node::Profile(side));
    let (doc, block) = extrude(doc, side, 0.3);
    // The edge's way, a hundredth off the rim's tangent and a ten-thousandth
    // out of its plane, and the block turned about it.
    let unit = |v: [f64; 3]| v.map(|x| x / (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt());
    let cross = |a: [f64; 3], b: [f64; 3]| {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    };
    let along = unit([1.0, 0.01, 1e-4]);
    let level = unit([-along[1], along[0], 0.0]);
    let up = cross(along, level);
    let (s, c) = 0.7_f64.sin_cos();
    let across = core::array::from_fn(|i| c * level[i] + s * up[i]);
    let at = editor_core::Frame {
        columns: [along, across, cross(along, across)],
        translation: [0.0, -0.5, 1.0],
    };
    let (doc, placed) = against(doc, drum, block, &at);
    let one = |node| BodyRead::plain(Operand::Node(node));
    let node = Node::Subtract {
        from: one(drum),
        tool: Bodies::spelled(vec![one(placed)]),
    };
    insert(doc, node)
}

/// Whether the cut builds at the radius `0.5 + p` with nothing left open.
fn settles(p: f64) -> bool {
    let (doc, node) = cut(p, zero());
    let ev = evaluate::<f64>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    ev.usable(node).is_ok_and(|b| b.escalations.is_empty())
}

/// Each box is one leaf, so a certificate is the whole box's, and it holds a
/// member that does not settle.
#[test]
fn no_leaf_certifies_beside_a_member_that_refuses() {
    assert!(settles(0.0), "the nominal builds with nothing open");
    for half in [0.8 * zero(), 0.2 * zero()] {
        assert!(!settles(half), "± {half:e}: the wide end does not");
        let (doc, _) = cut(0.0, half);
        let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
        let config = DriveConfig {
            max_leaves: 1,
            ..DriveConfig::default()
        };
        let stop = editor_core::Stop::default();
        let driven = drive(&doc, &analyzed, &config, &stop, Tol::witness()).unwrap();
        assert_eq!(driven.receipt().certified, 0, "± {half:e}");
    }
}
