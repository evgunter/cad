//! The **ball_turned_in_place** scene: a ball in its own socket, turned.
//! Beside the registry, read by `coincidence_door.rs` alone.
//!
//! A half disc revolved about its own diameter is cut from a block, and
//! a copy of it turned about its centre is united with what is left. The
//! copy's axis is not the socket's, so the two spherical faces are one
//! surface only because each is a ball: only while the arc's centre
//! stands on the axis it is revolved about.

use editor_core::{DocEdit, Formula, Node, ProgramArcData, ProgramStep, ProgramTarget, SlotId};

use crate::fixture::{ang, len2};

use super::{CorpusDoc, PlacePart, Recorder, placed_in, revolved};

/// The ball's radius, meters.
pub const R: f64 = 0.5;
/// The turn of the copy about the world's z, radians: about its centre,
/// across its axis.
pub const TURN: f64 = 0.3;

/// The scene with its half disc's arc drawn as `arc` states it, from
/// `(0, -R)` to the target it is given.
pub fn drawn(
    arc: impl FnOnce(ProgramTarget<Formula>) -> ProgramArcData<Formula>,
) -> (CorpusDoc, super::Revolved, editor_core::RecipeNodeId) {
    let mut r = Recorder::new();
    let ball = revolved(
        &mut r,
        vec![
            ProgramStep::At(len2([0.0, -R])),
            ProgramStep::ArcTo(arc(ProgramTarget::Point(len2([0.0, R])))),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    let turned = |r: &mut Recorder| {
        placed_in(
            r,
            &ball.body(),
            ball.body(),
            editor_core::Placed {
                mates: Vec::new(),
                values: crate::fixture::turned_to(
                    [0.0; 3],
                    &[(editor_core::TargetAxis::Z, ang(TURN))],
                ),
            },
        )
    };
    let copy = turned(&mut r);
    let variant = std::env::var("BALL_SCENE").unwrap_or_default();
    let whole = match variant.as_str() {
        "inter" => r.insert(Node::Intersect {
            members: editor_core::Bodies::spelled(vec![
                editor_core::BodyRead::plain(ball.body()),
                copy.into(),
            ]),
        }),
        "fill" | "dimple" => {
            let top = if variant == "fill" { 1.0 } else { 0.0 };
            let to = |x, y| ProgramTarget::Point(len2([x, y]));
            let block = revolved(
                &mut r,
                vec![
                    ProgramStep::At(len2([0.0, -1.0])),
                    ProgramStep::LineTo(to(1.0, -1.0)),
                    ProgramStep::LineTo(to(1.0, top)),
                    ProgramStep::LineTo(to(0.0, top)),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ],
            );
            let tool = placed_in(&mut r, &ball.body(), block.body(), editor_core::stand());
            let socket = r.insert(Node::Subtract {
                from: tool.into(),
                tool: editor_core::Bodies::spelled(vec![editor_core::BodyRead::plain(ball.body())]),
            });
            r.insert(Node::Union {
                members: editor_core::Bodies::spelled(vec![socket.into(), copy.into()]),
            })
        }
        _ => r.insert(Node::Union {
            members: editor_core::Bodies::spelled(vec![
                editor_core::BodyRead::plain(ball.body()),
                copy.into(),
            ]),
        }),
    };
    r.place_part(whole);
    let cd = CorpusDoc {
        name: "ball_turned_in_place",
        about: "a ball and a copy of it turned about its centre, unioned",
        edits: Some(r.edits),
        doc: r.doc,
        result: Some(whole),
        pin: None, // revolved: π-valued
        bump: DocEdit::SetParam {
            node: ball.revolve,
            slot: SlotId::RevolveAngle,
            value: Formula::turn_over(1).expect("a full turn").into(),
            fresh: Vec::new(),
        },
        bump_root: ball.revolve,
    };
    (cd, ball, copy)
}
