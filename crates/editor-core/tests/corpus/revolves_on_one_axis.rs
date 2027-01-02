//! Corpus document **revolves_on_one_axis** — two revolves made
//! coaxial by reading one pair of variables.
//!
//! Two rings, each a rectangle revolved a full turn about the profile's
//! `y` axis slid by `(ax, ay)`, both revolves' axis lines reading the
//! document variables `ax` and `ay`. The first ring is
//! `ρ ∈ [1/4, 1/2]`, `y ∈ [0, 1]`; the second, the same radii over
//! `y ∈ [1, 3/2]`, stands where it is in the first's space, on its top.
//! The two are unioned: the union glues the second's base to the first's
//! top, and reads the two bores and the two walls on one carrier each.
//!
//! No mass pin: both rings are revolved, so their volumes are
//! `π`-valued.

use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, Operand, ProfileProgram, ProgramStep,
    ProgramTarget, RecipeNodeId, VarDecl, VarName,
};

use crate::fixture::{ang, len};

use super::{CorpusDoc, PlacePart, Recorder, placed_in};

/// The axis's point in the profile plane, meters.
pub const AXIS_AT: (f64, f64) = (0.5, 0.0);
/// The rings' bore and outer radii, meters.
pub const RADII: (f64, f64) = (0.25, 0.5);
/// The first ring's height and the second's, meters.
pub const HEIGHTS: (f64, f64) = (1.0, 0.5);

/// The variable [`with_the_seat_reading_one`]'s heights read.
pub const SEAT: &str = "seat";

/// A ring `ρ ∈ RADII` between the heights `lo` and `hi`, each at the
/// bore and at the wall, revolved about the axis the variables `ax` and
/// `ay` place.
fn ring(r: &mut Recorder, [lo, hi]: [[Formula; 2]; 2]) -> RecipeNodeId {
    let (inner, outer) = RADII;
    let x = |rho: f64| AXIS_AT.0 + rho;
    let to = |rho, y| ProgramTarget::Point([len(x(rho)), y].into());
    let ([lo_bore, lo_wall], [hi_bore, hi_wall]) = (lo, hi);
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::Chain(vec![
                ProgramStep::Start([len(x(inner)), lo_bore].into()),
                ProgramStep::LineTo(to(outer, lo_wall)),
                ProgramStep::LineTo(to(outer, hi_wall)),
                ProgramStep::LineTo(to(inner, hi_bore)),
                ProgramStep::LineTo(ProgramTarget::Start),
            ])
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let var = |name| Formula::named(VarName::from_static(name), Dimension::Length);
    r.insert(Node::Revolve {
        profile: profile.into(),
        axis: editor_core::Pose2Def::moved(
            editor_core::SketchAxis::X,
            [var("ax"), var("ay")],
            crate::fixture::along_y(),
        )
        .into(),
        angle: ang(std::f64::consts::TAU),
    })
}

/// The revolves-on-one-axis corpus document.
pub fn document() -> CorpusDoc {
    seated("revolves_on_one_axis", [[false; 2]; 2])
}

/// **The scene with some of the four ends of its glued pair reading one
/// height** ([`SEAT`]): the first ring's top and the second's base, each
/// at the bore and at the wall. Beside the registry.
pub fn with_the_seat_reading_one(reads: [[bool; 2]; 2]) -> CorpusDoc {
    seated("revolves_on_one_axis_seat", reads)
}

/// The scene, `reads` as [`with_the_seat_reading_one`] takes it.
fn seated(name: &'static str, reads: [[bool; 2]; 2]) -> CorpusDoc {
    let mut r = Recorder::new();
    for (name, value) in [("ax", AXIS_AT.0), ("ay", AXIS_AT.1)] {
        r.push(DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, value)),
        });
    }
    if reads.iter().flatten().any(|&reads| reads) {
        r.push(DocEdit::DeclareVar {
            name: VarName::from_static(SEAT),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, HEIGHTS.0)),
        });
    }
    let [top, base] = reads.map(|ends| {
        ends.map(|reads| match reads {
            true => Formula::named(VarName::from_static(SEAT), Dimension::Length),
            false => len(HEIGHTS.0),
        })
    });
    let level = |y| [len(y), len(y)];
    let first = ring(&mut r, [level(0.0), top]);
    let second = ring(&mut r, [base, level(HEIGHTS.0 + HEIGHTS.1)]);
    let stacked = placed_in(
        &mut r,
        &Operand::output(first, 0),
        Operand::output(second, 0),
        editor_core::stand(),
    );
    let whole = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![
            editor_core::BodyRead::plain(Operand::output(first, 0)),
            stacked.into(),
        ]),
    });
    r.place_part(whole);

    CorpusDoc {
        name,
        about: "two rings whose revolves read one pair of axis variables, stacked and unioned",
        edits: Some(r.edits),
        doc: r.doc,
        result: Some(whole),
        pin: None, // revolved: π-valued
        // The second ring turns its full turn again: the first is
        // reused.
        bump: DocEdit::SetParam {
            node: second,
            slot: editor_core::SlotId::RevolveAngle,
            value: Formula::turn_over(1).expect("a full turn").into(),
            fresh: Vec::new(),
        },
        bump_root: second,
    }
}
