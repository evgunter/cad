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
            loops: vec![LoopProgram::polygon_expr(outline)],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, slab) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(h),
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
