//! **A block that leans beside a round hole certifies over its box**: a
//! plate with a round hole, and a block in the plate's material beside the
//! hole, its upright edges leaning by a parameter and drawn square.
//!
//! Each upright edge runs along the hole's axis at the nominal and at no
//! other member, and stands clear of the wall at every one. Red where an
//! edge beside a wall is asked first whether it runs along its axis: no box
//! that holds the nominal decides that, however narrow.
//!
//! *Not yet*: a block that pierces the plate certifies over no box, on which
//! side of its leaning wall a sector enters
//! (`work/boxfinish/a-cut-against-a-leaned-wall-refuses-over-a-box-on-which-side-a-sector-enters.md`),
//! and neither does one with a leaning wall whose plane cuts the hole's
//! cylinder past the wall's end
//! (`work/boxfinish/a-leaning-wall-whose-plane-cuts-a-holes-cylinder-is-asked-whether-it-runs-along-it.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{insert, len, slid, step};
use crate::m10_3_driver_interval::uniform;

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    Bodies, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram,
    UnitSym, VarName,
};
use geom_core::Tol;

/// The block's outline. The corner at `(0.25, 0.25)` is 0.05 off the hole's
/// wall, within the wall's own bounding box, and the plane of each side
/// stands clear of the hole's cylinder.
const CORNERS: [(f64, f64); 3] = [(0.25, 0.25), (0.7, 0.04), (0.04, 0.7)];

/// The plate `[-1, 1]²`, `0.4` high, with a hole of radius `0.3` about its
/// middle, and the block over [`CORNERS`] from `0.1` to `0.3`
/// inside it, its top slid along `x` by `0 ± half`: their union, or the plate
/// less the block.
fn beside_a_hole(half: f64, union: bool) -> ProfileDoc {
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
                distribution: Some(uniform(half)),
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
    insert(doc, node).0
}

#[test]
fn a_block_leaning_beside_a_round_hole_certifies_whole_in_one_leaf() {
    let mut open = Vec::new();
    for half in [1e-6, 1e-4] {
        for union in [false, true] {
            let doc = beside_a_hole(half, union);
            let v = drive(
                &doc,
                &analyzed_box(&doc, &AnalysisPolicy::default()),
                &DriveConfig {
                    max_leaves: 8,
                    ..DriveConfig::default()
                },
                &editor_core::Stop::default(),
                Tol::witness(),
            )
            .unwrap_or_else(|e| panic!("within {half}: the drive runs: {e:?}"));
            let why = |reason| -> String { format!("{reason:?}").chars().take(300).collect() };
            let refused: Vec<String> = v.refused().iter().map(|l| why(&l.reason)).collect();
            if (v.certified().len(), refused.len()) != (1, 0) {
                open.push((half, union, v.certified().len(), refused));
            }
        }
    }
    assert!(open.is_empty(), "{open:#?}");
}
