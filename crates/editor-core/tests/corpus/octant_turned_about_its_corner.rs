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
    let steps = vec![
        ProgramStep::At([zero(), zero()]),
        ProgramStep::LineTo(ProgramTarget::Point([read("reach"), zero()])),
        ProgramStep::Angle(quarter()),
        ProgramStep::ArcTo(ProgramArcData::Sweep {
            r: read(ball),
            side: profile::ArcSide::Left,
            angle: quarter(),
        }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    beside_its_turn(&[("reach", REACH), (ball, at)], steps, TargetAxis::Z)
}

/// **A quarter of a turned knob and its copy turned a quarter about the
/// knob's own axis.** Its rim is a torus's wall and its shoulder, from the
/// rim's top to the neck, a cone's; the copy stands on the knob's axis, so
/// each wall and its copy are one surface whatever the variables are.
pub fn knob_beside_its_turn() -> CorpusDoc {
    let vars = KNOB;
    beside_its_turn(&vars, knob_steps(&[]), TargetAxis::Y).0
}

const KNOB: [(&str, f64); 4] = [
    ("reach", REACH),
    ("tube", 0.2),
    ("neck", 0.1),
    ("tall", 0.4),
];

/// The knob's name for `name`, or its own twin of it where `own` lists it.
fn owned(name: &'static str, own: &[&'static str]) -> &'static str {
    if !own.contains(&name) {
        return name;
    }
    match name {
        "reach" => "reach2",
        "tube" => "tube2",
        "neck" => "neck2",
        _ => "tall2",
    }
}

fn knob_steps(own: &[&'static str]) -> Vec<ProgramStep<Formula>> {
    let read = |name| read(owned(name, own));
    vec![
        ProgramStep::At([zero(), zero()]),
        ProgramStep::LineTo(ProgramTarget::Point([read("reach"), zero()])),
        ProgramStep::Angle(quarter()),
        ProgramStep::ArcTo(ProgramArcData::Sweep {
            r: read("tube"),
            side: profile::ArcSide::Left,
            angle: quarter(),
        }),
        ProgramStep::LineTo(ProgramTarget::Point([read("neck"), read("tall")])),
        ProgramStep::LineTo(ProgramTarget::Point([zero(), read("tall")])),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

/// The knob beside a second one of the same numbers, whose variables in
/// `own` are its own.
pub fn knob_beside_another(own: &[&'static str]) -> CorpusDoc {
    let twins: Vec<_> = KNOB.iter().map(|&(n, v)| (owned(n, own), v)).collect();
    let vars: Vec<_> = KNOB.iter().copied().chain(twins).collect();
    beside(&vars, knob_steps(&[]), Some(knob_steps(own)), TargetAxis::Y).0
}

fn read(name: &'static str) -> Formula {
    Formula::named(VarName::from_static(name), Dimension::Length)
}

fn zero() -> Formula {
    Formula::zero(Dimension::Length)
}

fn quarter() -> Formula {
    Formula::turn_over(4).expect("a quarter turn")
}

/// The profile `steps` draws, revolved a quarter about the upright line
/// through the corner, united with its copy turned a quarter about `turn`
/// through the corner.
fn beside_its_turn(
    vars: &[(&'static str, f64)],
    steps: Vec<ProgramStep<Formula>>,
    turn: TargetAxis,
) -> (CorpusDoc, [RecipeNodeId; 2]) {
    beside(vars, steps, None, turn)
}

/// [`beside_its_turn`], the turned body the revolve of `second` where given.
fn beside(
    vars: &[(&'static str, f64)],
    steps: Vec<ProgramStep<Formula>>,
    second: Option<Vec<ProgramStep<Formula>>>,
    turn: TargetAxis,
) -> (CorpusDoc, [RecipeNodeId; 2]) {
    let mut r = Recorder::new();
    for &(name, value) in vars {
        if r.doc.var_named(name).is_none() {
            r.push(DocEdit::DeclareVar {
                name: VarName::from_static(name),
                def: VarDecl::Free(FreeVar::continuous(Dimension::Length, value)),
            });
        }
    }
    let mut swept = |steps| {
        let profile = r.insert(Node::Profile(editor_core::ProfileProgram {
            loops: vec![editor_core::LoopProgram::Chain(steps)],
            ids: Vec::new(),
            on: None,
        }));
        r.insert(Node::Revolve {
            profile: profile.into(),
            axis: Pose2Def::moved(
                SketchAxis::Y,
                [zero(), zero()],
                Formula::zero(Dimension::Angle),
            )
            .into(),
            angle: quarter(),
        })
    };
    let octant = swept(steps);
    let twin = second.map_or(octant, &mut swept);
    let body = || Operand::output(octant, 0);
    let turned = placed_in(
        &mut r,
        &body(),
        Operand::output(twin, 0),
        editor_core::Placed {
            mates: Vec::new(),
            values: [TargetAxis::X, TargetAxis::Y, TargetAxis::Z]
                .into_iter()
                .map(|axis| (Coord::slide(axis), zero()))
                .chain([TargetAxis::X, TargetAxis::Y, TargetAxis::Z].map(|axis| {
                    let by = if axis == turn {
                        quarter()
                    } else {
                        Formula::zero(Dimension::Angle)
                    };
                    (Coord::Spin(Some(axis)), by)
                }))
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
