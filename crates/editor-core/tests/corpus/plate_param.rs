//! **`plate_param` — the parametric acceptance scene** (LIB-SWITCH §7,
//! PROFILES-V2 §V8).
//!
//! The switch's whole point, in one document: a profile whose geometry
//! is an EXPRESSION, so a document parameter drives it. Every other
//! corpus profile is literal-authored; this one is the first where
//! editing a `FreeVar` changes a profile's shape.
//!
//! Shape: a rectangular plate with two round holes, unioned with a
//! small tab (the tab is there so the incremental probe has a sibling
//! branch to reuse — it carries no parametric weight). The holes'
//! radius is `Formula::named("hole_r")`, SHARED between both loops, so one
//! parameter edit moves two loops at once — the sharing V2's
//! expression layer exists for.
//!
//! The rows this document exists to serve live in
//! `tests/switch_plate_param.rs`:
//!
//! - edit `hole_r` → re-evaluate → NEW geometry (the volume moves, and
//!   moves by the right amount);
//! - `hole_r` → 0 → the driver refuses `NonpositiveCircleRadius`, and
//!   the node's typed error NAMES the loop and the step;
//! - `hole_r` → large enough that the holes overlap each other and the
//!   plate wall → the VALIDATE ladder refuses (a different door from
//!   the replay one);
//! - a refusing radius written INTO the program passes the door, which
//!   judges only what is wrong at every value, and the evaluation
//!   names the loop and the step, as for `hole_r` → 0.

use super::PlacePart;
use editor_core::{
    Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileProgram, ProgramStep,
    ProgramTarget, SlotId, VarName,
};

use crate::fixture::len;

use super::{CorpusDoc, Recorder};

/// The document parameter that drives both holes.
pub const HOLE_R: &str = "hole_r";

/// The radius the document is authored at.
pub const HOLE_R_VALUE: f64 = 0.25;

/// The plate's extent (x0, x1, y0, y1) and thickness.
pub const PLATE: (f64, f64, f64, f64) = (0.0, 4.0, 0.0, 2.0);
/// The plate's extrusion depth.
pub const PLATE_DEPTH: f64 = 0.5;
/// Where the two holes sit. The 1.2 m separation is chosen so that a
/// radius exists (0.8) at which the two holes overlap EACH OTHER while
/// both still clear the plate walls — the acceptance suite's
/// validate-refusal row wants exactly one reason to refuse.
pub const HOLE_CENTRES: [(f64, f64); 2] = [(1.0, 1.0), (2.2, 1.0)];

/// The hole radius, as the shared parameter reference.
pub fn hole_radius() -> Formula {
    Formula::named(VarName::from_static(HOLE_R), Dimension::Length)
}

/// One hole loop: a circle whose radius is the shared parameter.
pub fn hole_loop(centre: (f64, f64)) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [len(centre.0), len(centre.1)].into(),
        radius: hole_radius(),
    }
}

/// The plate outline, authored as an explicit chain rather than through
/// `LoopProgram::polygon`, so the document also exercises a hand-built
/// `Chain` beside the carrier forms.
pub fn outline() -> LoopProgram<Formula> {
    let (x0, x1, y0, y1) = PLATE;
    LoopProgram::Chain(vec![
        ProgramStep::Start([len(x0), len(y0)].into()),
        ProgramStep::LineTo(ProgramTarget::Point([len(x1), len(y0)].into())),
        ProgramStep::LineTo(ProgramTarget::Point([len(x1), len(y1)].into())),
        ProgramStep::LineTo(ProgramTarget::Point([len(x0), len(y1)].into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ])
}

/// The parametric plate profile: outline first, then the two holes.
pub fn plate_profile() -> ProfileProgram<Formula> {
    ProfileProgram {
        loops: vec![
            outline().into(),
            hole_loop(HOLE_CENTRES[0]).into(),
            hole_loop(HOLE_CENTRES[1]).into(),
        ],
        ids: Vec::new(),
        on: None,
    }
}

pub fn document() -> CorpusDoc {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static(HOLE_R),
        def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, HOLE_R_VALUE)),
    });

    let plate_p = r.insert(Node::Profile(plate_profile()));
    let plate = r.insert(Node::Extrude {
        profile: plate_p.into(),
        distance: len(PLATE_DEPTH),
        slide: editor_core::straight(),
    });

    // A plain tab on its own branch: the incremental probe bumps this
    // side, so the parametric side is what gets REUSED. It is placed
    // against the plate with its foot strictly INSIDE the plate's slab
    // and its footprint crossing the plate's +x/+y walls transversally,
    // so the union has no coincident faces to refuse.
    let tab_p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon([(3.5, 1.75), (4.5, 1.75), (4.5, 2.5), (3.5, 2.5)])
                .expect("finite tab corners")
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let tab = r.insert(Node::Extrude {
        profile: tab_p.into(),
        distance: len(0.25),
        slide: editor_core::straight(),
    });

    let placed_tab = r.against(
        plate,
        tab,
        &editor_core::test_support::shift([0.0, 0.0, 0.125]),
    );
    let union = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![plate.into(), placed_tab.into()]),
    });

    r.place_part(union);

    CorpusDoc {
        name: "plate_param",
        about: "the parametric scene: a plate whose two hole radii are one FreeVar",
        edits: Some(r.edits),
        doc: r.doc,
        result: Some(union),
        pin: None,
        bump: DocEdit::SetParam {
            node: tab,
            slot: SlotId::Distance,
            value: len(0.625).into(),
            fresh: Vec::new(),
        },
        bump_root: tab,
    }
}
