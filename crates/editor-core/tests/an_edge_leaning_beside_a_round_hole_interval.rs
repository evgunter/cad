//! **An edge that leans beside a round hole is not asked whether it runs
//! along the hole**: a plate with a round hole, and a block in the plate's
//! material beside the hole, its upright edges leaning by a parameter and
//! drawn square.
//!
//! The edge nearest the hole runs along its axis at the nominal and at no
//! other member, and stands clear of the wall at every one. Red where an edge
//! beside a wall is asked first whether it runs along its axis: no box that
//! holds the nominal decides that, however narrow.
//!
//! *Not yet*: the document certifies over no box, since each leaning side is
//! asked the same of the hole's cylinder
//! (`work/boxfinish/a-leaning-wall-beside-a-round-hole-is-asked-whether-it-runs-along-it.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::fixture::{insert, len, slid, step};

use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::test_support::evaluate;
use editor_core::{
    Bodies, CancelToken, Dimension, DocEdit, EvalOptions, Formula, FreeVar, LoopProgram, Node,
    ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, VarName,
};
use geom_core::{Interval, Sym, Tol};

/// The block's outline. The corner at `(0.25, 0.25)` is 0.05 off the hole's
/// wall, within the wall's own bounding box, and the plane of each side
/// stands clear of the hole's cylinder.
const CORNERS: [(f64, f64); 3] = [(0.25, 0.25), (0.7, 0.04), (0.04, 0.7)];

/// The plate `[-1, 1]²`, `0.4` high, with a hole of radius `0.3` about its
/// middle, and the block over [`CORNERS`] from `0.1` to `0.3`
/// inside it, its top slid along `x` by the variable `lean`, drawn at zero: their union, or the plate
/// less the block.
fn beside_a_hole(union: bool) -> (ProfileDoc, RecipeNodeId) {
    let name = || VarName::from_static("lean");
    let doc = ProfileDoc::empty_derived("leaning-beside-a-hole", Tol::witness());
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name(),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 0.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: None,
            }),
        },
    );
    let square = |half: f64| {
        let corners = [(-half, -half), (half, -half), (half, half), (-half, half)];
        LoopProgram::polygon_expr(corners.map(|(x, y)| [len(x), len(y)]))
    };
    let corners = CORNERS.map(|(x, y)| [len(x), len(y)]);
    let prism = |doc, loops, height, slide| {
        let (doc, profile) = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops,
                ids: Vec::new(),
                on: None,
            }),
        );
        insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(height),
                slide,
            },
        )
    };
    let hole = LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius: len(0.3),
    };
    let outline = vec![square(1.0), hole];
    let (doc, plate) = prism(doc, outline, 0.4, editor_core::straight());
    let lean = [Formula::named(name(), Dimension::Length), len(0.0)];
    let (doc, block) = prism(doc, vec![LoopProgram::polygon_expr(corners)], 0.2, lean);
    let (doc, block) = slid(doc, plate, block, [0.0, 0.0, 0.1]);
    let node = if union {
        Node::Union {
            members: Bodies::spelled(vec![plate.into(), block.into()]),
        }
    } else {
        Node::Subtract {
            from: plate.into(),
            tool: Bodies::spelled(vec![block.into()]),
        }
    };
    insert(doc, node)
}

#[test]
fn an_edge_leaning_beside_a_round_hole_leaves_no_question_of_its_own_open() {
    let (tol, cancel) = (Tol::witness(), CancelToken::new());
    let drift = geom_brep::EdgeFacePose::AxisParallel.erased();
    for half in [1e-6, 1e-4] {
        for union in [false, true] {
            let (doc, node) = beside_a_hole(union);
            let lean = doc.var_named("lean").expect("the variable");
            let axis = BoxAxis::Varying {
                lo: -half,
                hi: half,
            };
            let opts = EvalOptions {
                param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(
                    lean, axis,
                )])))),
                ..EvalOptions::default()
            };
            let dials = SymbolicDials::default();
            let (boxed, _) = geom_core::sym::with_session_retry(
                dials.budget(),
                dials.rules,
                dials.retry,
                || evaluate::<Sym<Interval>>(&doc, None, &cancel, &opts, tol),
            );
            let built = boxed
                .usable(node)
                .unwrap_or_else(|why| panic!("{why}: {:?}", boxed.node_error(node)));
            let open: Vec<_> = built
                .escalations
                .iter()
                .map(|e| e.source.predicate)
                .collect();
            assert!(
                !open.contains(&Some(drift)),
                "within {half}, union {union}: {open:?}"
            );
        }
    }
}
