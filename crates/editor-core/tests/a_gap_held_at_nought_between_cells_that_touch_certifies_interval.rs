//! **A gap held at nought between two cells that touch certifies over a box
//! that does not move the touch**, in one leaf: two ridges that cross, a corner
//! on a corner, and a corner on the middle of an edge, each asked both ways
//! round.
//!
//! The gap is read by the least of a segment about the touch
//! (`topo`'s `EdgeLink::lowest_on`). A point at the apex has no place in a sector of
//! the link there, and every member of the box is refused it alike; the reading
//! goes past that and answers. Red where the refusal leaves a word on the
//! record: the witness leaves it too, and the drive is refused before any leaf.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    AssertionRelation, CapEnd, Claim, Dimension, Distribution, DocEdit, Formula, FreeVar,
    LoopProgram, MeasurePrimitive, Node, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg,
    SitedRef, Stop, UnitSym, VarDecl, VarName,
};
use geom_core::Tol;

use crate::fixture::{
    Recorder, ename, in_world, insert, len, measure_node, place, value_of, vname, vpiece,
};

/// What touches the block's upright edge or its top corner.
#[derive(Clone, Copy, Debug)]
enum Touch {
    /// A ridge that crosses the edge at its middle.
    Ridge,
    /// A block's corner on the edge's middle.
    CornerOnEdge,
    /// A block's corner on the top corner.
    CornerOnCorner,
}

fn extruded(r: &mut Recorder, outline: LoopProgram<Formula>, height: f64) -> RecipeNodeId {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![outline.into()],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(height),
        slide: editor_core::straight(),
    })
}

/// The block `[p, 3] × [1, 3] × [0, 1]`, `p` 1 and within `within` of it, and
/// what touches it at `x = y = 3`; the gap of the two cells, asked of the
/// block's first or, `turned`, of the other's, held at nought.
fn touching(touch: Touch, turned: bool, within: f64) -> ProfileDoc {
    let mut r = Recorder::new();
    let far = VarName::from_static("p");
    r.push(DocEdit::DeclareVar {
        name: far.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -within,
                hi: within,
            }),
        }),
    });
    let far = Formula::named(far, Dimension::Length);
    let outline = LoopProgram::polygon_expr([
        [far.clone(), len(1.0)],
        [len(3.0), len(1.0)],
        [len(3.0), len(3.0)],
        [far, len(3.0)],
    ]);
    let block = extruded(&mut r, outline, 1.0);
    let (outline, height) = match touch {
        Touch::Ridge => (vec![(0.0, 0.0), (1.0, -0.3), (1.0, 0.3)], 2.0),
        Touch::CornerOnEdge | Touch::CornerOnCorner => {
            (vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.0)
        }
    };
    let other = extruded(&mut r, LoopProgram::polygon(outline).unwrap(), height);
    let (doc, at_block) = place(r.doc, block);
    let to = match touch {
        // Its edge along the block's `y`, crossing the upright one.
        Touch::Ridge => editor_core::rotate_by_turns_then_translate(
            [1.0, 0.0, 0.0],
            geom_core::Turns::new(1, 4).unwrap(),
            [3.0, 4.0, 0.5],
            crate::fixture::band(),
        )
        .unwrap(),
        Touch::CornerOnEdge => editor_core::test_support::shift([3.0, 3.0, 0.5]),
        Touch::CornerOnCorner => editor_core::test_support::shift([3.0, 3.0, 1.0]),
    };
    let (doc, at_other) = in_world(doc, other, &to);
    let (mine, its) = (vpiece(&doc, block, 0, 2), vpiece(&doc, other, 0, 0));
    let one = match touch {
        Touch::Ridge | Touch::CornerOnEdge => ename(block, RoleSeg::LateralEdge(mine)),
        Touch::CornerOnCorner => vname(block, RoleSeg::CapVertex(CapEnd::End, mine)),
    };
    let two = match touch {
        Touch::Ridge => ename(other, RoleSeg::LateralEdge(its)),
        Touch::CornerOnEdge | Touch::CornerOnCorner => {
            vname(other, RoleSeg::CapVertex(CapEnd::Start, its))
        }
    };
    let mut pair = vec![SitedRef::new(at_block, one), SitedRef::new(at_other, two)];
    if turned {
        pair.reverse();
    }
    let gap = MeasurePrimitive::Gap { outer: 0, inner: 1 };
    let (doc, gap) = measure_node(&doc, gap, pair);
    let value = value_of(&doc, gap);
    let held = Claim::Value {
        value,
        bound: len(0.0),
        relation: AssertionRelation::Equal,
    };
    insert(doc, Node::Assertion(held)).0
}

#[test]
fn a_gap_held_at_nought_where_two_cells_touch_certifies_in_one_leaf() {
    for touch in [Touch::Ridge, Touch::CornerOnEdge, Touch::CornerOnCorner] {
        for turned in [false, true] {
            for within in [1e-9, 1e-3] {
                let doc = touching(touch, turned, within);
                let config = DriveConfig {
                    max_leaves: 1,
                    max_depth: 0,
                    ..DriveConfig::default()
                };
                let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
                let what = format!("{touch:?}, turned {turned}, ±{within:e}");
                let driven = drive(&doc, &analyzed, &config, &Stop::default(), Tol::witness())
                    .unwrap_or_else(|why| panic!("{what}: {why:?}"));
                let (receipt, why) = (driven.receipt(), driven.refused().first());
                assert_eq!(receipt.certified, 1, "{what}: {receipt:?} {why:?}");
            }
        }
    }
}
