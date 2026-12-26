//! Corpus document **axis_projection** — two faces of one revolve met
//! by a later boolean, each through a copy of it.
//!
//! One meridian, a bushing with a spigot below and a socket above,
//! revolved a full turn about its own `y`: a through bore `ρ = 1/4`, a
//! spigot `ρ ≤ 1/2`, `y ∈ [0, 1/2]` under a body `ρ ≤ 1`,
//! `y ∈ [1/2, 3/2]`, whose top is sunk by a socket `ρ ≤ 1/2` half a
//! unit deep. A copy of the revolve is placed in its space by one mate,
//! its own `axis` output on the revolve's, slid one unit up it and spun
//! off the seam, so its spigot fills the revolve's socket; the two are
//! unioned. The union glues the revolve's socket wall to the copy's
//! spigot wall: two faces of the one revolve, compared through the
//! revolve's axis read twice.
//!
//! No mass pin: the body is revolved, so its volume is `π`-valued.

use editor_core::{
    Coord, Dimension, DocEdit, Formula, FreeVar, Node, ProgramStep, ProgramTarget, SlotId,
    TargetAxis, VarDecl, VarName,
};

use crate::fixture::{ang, len, len2};

use super::{CorpusDoc, PlacePart, Recorder, placed_in, revolved};

/// The through bore's radius, meters.
pub const BORE_R: f64 = 0.25;
/// The spigot's and the socket's radius, meters.
pub const SPIGOT_R: f64 = 0.5;
/// The body's radius, meters.
pub const BODY_R: f64 = 1.0;
/// The spigot's length and the socket's depth, meters.
pub const SPIGOT_L: f64 = 0.5;
/// The bushing's height from the spigot's foot to the body's top,
/// meters.
pub const HEIGHT: f64 = 1.5;
/// The copy's slide up the revolve's axis, meters: the body's height
/// less the spigot, so the copy's spigot fills the socket.
pub const SLIDE: f64 = 1.0;
/// The copy's spin about the revolve's axis, radians: off the seam the
/// revolve starts at.
pub const SPIN: f64 = 0.3;

/// The variable [`one_bore`]'s bore reads at both its ends.
pub const BORE: &str = "bore";

/// The axis-projection corpus document.
pub fn document() -> CorpusDoc {
    bored(
        "axis_projection",
        (len(BORE_R), len(BORE_R)),
        Recorder::new(),
    )
}

/// **The scene with the bore's upper end `top_r` wide**, its lower end
/// where it was. Beside the registry.
pub fn with_the_bore_open_to(top_r: f64) -> CorpusDoc {
    bored(
        "axis_projection_open_bore",
        (len(BORE_R), len(top_r)),
        Recorder::new(),
    )
}

/// **The scene with the bore's two ends reading one variable**
/// ([`BORE`]). Beside the registry.
pub fn one_bore() -> CorpusDoc {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static(BORE),
        def: VarDecl::Free(FreeVar::continuous(Dimension::Length, BORE_R)),
    });
    let bore = || Formula::named(VarName::from_static(BORE), Dimension::Length);
    bored("axis_projection_one_bore", (bore(), bore()), r)
}

/// The scene with the bore's lower and upper ends at `foot` and `mouth`
/// from the axis.
fn bored(name: &'static str, (foot, mouth): (Formula, Formula), mut r: Recorder) -> CorpusDoc {
    let to = |x, y| ProgramTarget::Point(len2([x, y]).into());
    let bushing = revolved(
        &mut r,
        vec![
            ProgramStep::Start([foot, len(0.0)].into()),
            ProgramStep::LineTo(to(SPIGOT_R, 0.0)),
            ProgramStep::LineTo(to(SPIGOT_R, SPIGOT_L)),
            ProgramStep::LineTo(to(BODY_R, SPIGOT_L)),
            ProgramStep::LineTo(to(BODY_R, HEIGHT)),
            ProgramStep::LineTo(to(SPIGOT_R, HEIGHT)),
            ProgramStep::LineTo(to(SPIGOT_R, HEIGHT - SPIGOT_L)),
            ProgramStep::LineTo(ProgramTarget::Point([mouth, len(HEIGHT - SPIGOT_L)].into())),
            ProgramStep::LineTo(ProgramTarget::Start),
        ],
    );
    let placed = editor_core::Placed {
        mates: vec![crate::fixture::same(bushing.axis(), bushing.axis())],
        values: vec![
            (Coord::slide(TargetAxis::Y), len(SLIDE)),
            (Coord::SPIN, ang(SPIN)),
        ],
    };
    let copy = placed_in(&mut r, &bushing.body(), bushing.body(), placed);
    let whole = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![
            editor_core::BodyRead::plain(bushing.body()),
            copy.into(),
        ]),
    });
    r.place_part(whole);

    CorpusDoc {
        name,
        about: "two copies of one bushing stacked spigot in socket along its own axis, unioned",
        edits: Some(r.edits),
        doc: r.doc,
        result: Some(whole),
        pin: None, // revolved: π-valued
        // The revolve turns its full turn again: the profile is reused.
        bump: DocEdit::SetParam {
            node: bushing.revolve,
            slot: SlotId::RevolveAngle,
            value: Formula::turn_over(1).expect("a full turn").into(),
            fresh: Vec::new(),
        },
        bump_root: bushing.revolve,
    }
}
