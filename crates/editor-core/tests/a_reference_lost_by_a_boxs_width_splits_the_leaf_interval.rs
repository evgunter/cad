//! **A triangle's corner that a rectangle slides past certifies on both sides
//! of it.** Where a vertex's edges leave the other solid is read along an arc
//! to one reference after another, and a wide box loses the first by its width
//! alone. The leaf that did is split, and its halves read as the witness does.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{against, insert, len, step};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, ParamBoxVerdict, drive};
use editor_core::{
    Bodies, BodyRead, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node,
    Operand, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, VarDecl, VarName,
};
use geom_core::{RigidMotion, Tol};

fn block(doc: ProfileDoc, corners: Vec<[Formula; 2]>) -> (ProfileDoc, RecipeNodeId) {
    let loops = vec![LoopProgram::polygon_expr(corners).into()];
    let (doc, profile) = insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
    );
    let body = Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    };
    insert(doc, body)
}

/// The triangle (0, 0), (2, 0), (2, 2) and the rectangle `x` from `1 + t` to
/// `2 + t`, `y` from 2 to 2.5, both 1 high, joined or the second cut from the
/// first, `t` within `half` of `at`. The triangle's corner lies on the
/// rectangle's edge.
fn document(at: f64, half: f64, join: bool) -> ProfileDoc {
    let name = || VarName::from_static("t");
    let doc = ProfileDoc::empty_derived("a_reference_lost", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name(),
            def: VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: at,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(Distribution::Uniform {
                    lo: -half,
                    hi: half,
                }),
            }),
        },
    );
    let slid = |x| Formula::add(len(x), Formula::named(name(), Dimension::Length)).unwrap();
    let triangle = [[0.0, 0.0], [2.0, 0.0], [2.0, 2.0]].map(|c| c.map(len));
    let rectangle =
        [[1.0, 2.0], [2.0, 2.0], [2.0, 2.5], [1.0, 2.5]].map(|[x, y]| [slid(x), len(y)]);
    let (doc, a) = block(doc, triangle.into());
    let (doc, b) = block(doc, rectangle.into());
    let (doc, b) = against(doc, a, b, &RigidMotion::identity());
    let read = |node| BodyRead::plain(Operand::Node(node));
    let node = if join {
        Node::Union {
            members: Bodies::spelled(vec![read(a), read(b)]),
        }
    } else {
        Node::Subtract {
            from: read(a),
            tool: Bodies::spelled(vec![read(b)]),
        }
    };
    insert(doc, node).0
}

fn driven(at: f64, half: f64, join: bool) -> ParamBoxVerdict {
    let doc = document(at, half, join);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = DriveConfig {
        max_leaves: 8,
        parallel: false,
        ..DriveConfig::default()
    };
    let stop = editor_core::Stop::default();
    drive(&doc, &analyzed, &config, &stop, Tol::witness()).expect("the witness builds")
}

/// Red where the lost reference is gone past without a word: the leaf's record
/// parts from its witness's with nothing open, so it is refused unsplit, and no
/// leaf certifies.
#[test]
fn a_leaf_that_lost_a_reference_is_split_until_the_whole_box_certifies() {
    let left: Vec<String> = [(0.25, 0.1, true), (0.0015, 1e-3, false)]
        .into_iter()
        .filter_map(|(at, half, join)| {
            let verdict = driven(at, half, join);
            let (certified, refused) = (verdict.certified().len(), verdict.refused());
            let reasons: Vec<_> = refused.iter().map(|leaf| &leaf.reason).collect();
            (certified == 0 || !refused.is_empty())
                .then(|| format!("{at} ± {half}, join {join}: {certified} certified, {reasons:?}"))
        })
        .collect();
    assert!(left.is_empty(), "{left:#?}");
}
