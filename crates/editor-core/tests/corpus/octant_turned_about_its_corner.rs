//! The **octant_turned_about_its_corner** scene: an octant of a ball
//! and its copy beside it. Beside the registry, read by
//! `coincidence_door.rs` alone.
//!
//! A quarter disc stands with its corner at the origin. Its arc leaves
//! `(reach, 0)` straight up and sweeps a quarter turn at the radius
//! `ball`, so the arc's centre is `(reach - ball, 0)`. The disc is
//! revolved a quarter about the upright line through the corner, and a
//! copy turned a quarter about the corner is united with it. The turn
//! lays the copy's axis across the first's, so the two round walls are
//! one surface only while the arc's centre is on the axis, `reach` and
//! `ball` agreeing: off it they are two sheets, one across the other.

use editor_core::{
    BodyRead, Coord, Dimension, DocEdit, Formula, FreeVar, Node, Operand, Pose2Def, ProgramArcData,
    ProgramStep, ProgramTarget, RecipeNodeId, SketchAxis, SlotId, TargetAxis, VarDecl, VarName,
};

use super::{CorpusDoc, PlacePart, Recorder, placed_in};

/// The disc's reach along its level side, meters.
pub const REACH: f64 = 0.5;

/// The scene, its octant and the turned copy, the arc's radius at the
/// variable `ball`: `"reach"`, the reach's own, or another of value `at`.
pub fn swept_at(ball: &'static str, at: f64) -> (CorpusDoc, [RecipeNodeId; 2]) {
    let mut r = Recorder::new();
    for (name, value) in [("reach", REACH), (ball, at)] {
        if r.doc.var_named(name).is_none() {
            r.push(DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, value)),
            });
        }
    }
    let read = |name| Formula::named(VarName::from_static(name), Dimension::Length);
    let zero = || Formula::zero(Dimension::Length);
    let quarter = || Formula::turn_over(4).expect("a quarter turn");
    let profile = r.insert(Node::Profile(editor_core::ProfileProgram {
        loops: vec![
            editor_core::LoopProgram::Chain(vec![
                ProgramStep::Start([zero(), zero()].into()),
                ProgramStep::LineTo(ProgramTarget::Point([read("reach"), zero()].into())),
                ProgramStep::Angle(quarter()),
                ProgramStep::ArcTo(ProgramArcData::Sweep {
                    r: read(ball),
                    side: profile::ArcSide::Left,
                    angle: quarter(),
                }),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let octant = r.insert(Node::Revolve {
        profile: profile.into(),
        axis: Pose2Def::moved(
            SketchAxis::Y,
            [zero(), zero()],
            Formula::zero(Dimension::Angle),
        )
        .into(),
        angle: quarter(),
    });
    let body = || Operand::output(octant, 0);
    let turned = placed_in(
        &mut r,
        &body(),
        body(),
        editor_core::Placed {
            mates: Vec::new(),
            values: [TargetAxis::X, TargetAxis::Y, TargetAxis::Z]
                .into_iter()
                .map(|axis| (Coord::slide(axis), zero()))
                .chain([
                    (
                        Coord::Spin(Some(TargetAxis::X)),
                        Formula::zero(Dimension::Angle),
                    ),
                    (
                        Coord::Spin(Some(TargetAxis::Y)),
                        Formula::zero(Dimension::Angle),
                    ),
                    (Coord::Spin(Some(TargetAxis::Z)), quarter()),
                ])
                .collect(),
        },
    );
    let whole = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![BodyRead::plain(body()), turned.into()]),
    });
    r.place_part(whole);
    let cd = CorpusDoc {
        name: "octant_turned_about_its_corner",
        about: "an octant of a ball and its copy turned a quarter about the corner, unioned",
        edits: Some(r.edits),
        doc: r.doc,
        result: Some(whole),
        pin: None, // revolved: π-valued
        bump: DocEdit::SetParam {
            node: octant,
            slot: SlotId::RevolveAngle,
            value: quarter().into(),
            fresh: Vec::new(),
        },
        bump_root: octant,
    };
    (cd, [octant, turned])
}
