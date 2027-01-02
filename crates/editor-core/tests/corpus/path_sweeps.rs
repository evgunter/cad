//! Corpus document **path_sweeps** — a unit square swept along an L and
//! along an S (DESIGN `[variables.kinds]`, a path sweep).
//!
//! The L runs two along its heading, turns a quarter turn left on a
//! tangent arc of radius three, and runs two more. The S runs one, turns
//! a quarter turn left and a quarter turn right on tangent arcs of
//! radius three, and runs one more. Each sweep's heading is `0`, so each
//! path's left is its profile's `+x`: a left turn bends toward it and a
//! right turn away. The S's square stands five along `y` so the two
//! bodies stand apart.
//!
//! Each line leg is an extrude of the square and each arc leg a revolve:
//! the two sides of the square parallel to the bend's plane are one plane
//! face each along the whole path, and the two across it are a plane or
//! a cylinder per leg.
//!
//! No mass pin: an arc leg's volume is `π`-valued.

use editor_core::{
    DocEdit, Formula, LoopProgram, Node, ProfileProgram, ProgramArcData, ProgramStep,
    ProgramTarget, RecipeNodeId, SlotId,
};

use crate::fixture::{ang, len, len2};

use super::{CorpusDoc, PlacePart, Recorder};

/// The unit square about `(0, y)`.
fn square(r: &mut Recorder, y: f64) -> RecipeNodeId {
    r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon([
                (-0.5, y - 0.5),
                (0.5, y - 0.5),
                (0.5, y + 0.5),
                (-0.5, y + 0.5),
            ])
            .unwrap()
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    }))
}

/// A path from the origin along `x`, its legs `steps`.
fn path(r: &mut Recorder, steps: Vec<ProgramStep<Formula>>) -> RecipeNodeId {
    let mut chain = vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::Angle(ang(0.0)),
    ];
    chain.extend(steps);
    r.insert(Node::Path(ProfileProgram {
        loops: vec![LoopProgram::Chain(chain).into()],
        ids: Vec::new(),
        on: None,
    }))
}

/// A tangent arc onto `(x, y)`.
fn arc_onto(x: f64, y: f64) -> [ProgramStep<Formula>; 2] {
    [
        ProgramStep::Tangent,
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point(len2([x, y]).into()),
        }),
    ]
}

/// The path-sweeps corpus document.
pub fn document() -> CorpusDoc {
    let mut r = Recorder::new();
    let l_square = square(&mut r, 0.0);
    let l_path = path(
        &mut r,
        [ProgramStep::Line(len(2.0))]
            .into_iter()
            .chain(arc_onto(5.0, 3.0))
            .chain([ProgramStep::Tangent, ProgramStep::Line(len(2.0))])
            .collect(),
    );
    let l = r.insert(Node::Sweep {
        section: l_square.into(),
        motion: editor_core::SweepMotion::Path {
            path: l_path.into(),
            heading: ang(0.0),
        },
    });
    let s_square = square(&mut r, 5.0);
    let s_path = path(
        &mut r,
        [ProgramStep::Line(len(1.0))]
            .into_iter()
            .chain(arc_onto(4.0, 3.0))
            .chain(arc_onto(7.0, 6.0))
            .chain([ProgramStep::Tangent, ProgramStep::Line(len(1.0))])
            .collect(),
    );
    let s = r.insert(Node::Sweep {
        section: s_square.into(),
        motion: editor_core::SweepMotion::Path {
            path: s_path.into(),
            heading: ang(0.0),
        },
    });
    r.place_part(l);
    r.place_part(s);

    CorpusDoc {
        name: "path_sweeps",
        about: "a unit square swept along an L and along an S of tangent arcs",
        edits: Some(r.edits),
        doc: r.doc,
        result: Some(l),
        pin: None, // an arc leg's volume is π-valued
        // The S bends the other way: the L is reused.
        bump: DocEdit::SetParam {
            node: s,
            slot: SlotId::Heading,
            value: Formula::turn_over(2).expect("a half turn").into(),
            fresh: Vec::new(),
        },
        bump_root: s,
    }
}
