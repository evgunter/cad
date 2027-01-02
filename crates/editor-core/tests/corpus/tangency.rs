//! Corpus document **declared_tangency** — D1's profile tangency as a
//! recipe: a profile whose tangency is CONSTRUCTED by the fillet
//! constructor (which constructs the two tangent joints it creates)
//! alongside one whose tangency is constructed BY HAND (the #100
//! bracket: a line meeting a quarter arc exactly tangentially at
//! `(1.5,1)` and `(1,1.5)`, spelled with `.tangent()`).
//!
//! The same bracket with its joints left to the data, no constructor
//! making them, builds all the same: validation decides them Zero and
//! records them for the `unproven-coincidence` lint
//! (`profile/tests/tangent_joints.rs`). The corpus carries the
//! constructed side, which records nothing.
//!
//! Vocabulary: Profile (arc-bearing, fillet-constructed and
//! hand-declared), Extrude, `InsertNode`, `SetParam`.
//!
//! No exact mass pin: both bodies carry a quarter arc, so their
//! volumes involve `π` and are not dyadic (the bracket's cross
//! section is `5.25 − π/16`). They are pinned on tier-1 + closed
//! validity, and on the corpus-wide "every node evaluates green"
//! obligation — which is what makes this document a #101 regression
//! net at every ε row.
//!
//! D2 bump: the hand-declared bracket's extrude `Distance`.

use super::PlacePart;
use editor_core::{
    DocEdit, LoopProgram, Node, ProfileProgram, ProgramArcData, ProgramStep, ProgramTarget, SlotId,
};

use crate::fixture::{len, len2, scl};

use super::{CorpusDoc, Recorder};

/// The declared-tangency corpus document.
pub fn document() -> CorpusDoc {
    let mut r = Recorder::new();

    // (a) Tangency BY CONSTRUCTION: the chain fillet form (v4 — the
    // G1 exact-director spelling: `toward` components are exact, so
    // the ray carries no sin_cos dirt; the trims are the algebra's own
    // closed forms).
    let filleted = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([3.0, 0.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([3.0, 1.0]).into())),
        ProgramStep::Toward {
            dx: scl(-1.0),
            dy: scl(0.0),
        },
        ProgramStep::Fillet(len(0.5)),
        ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(1.0),
        },
        ProgramStep::FarEndTo(len2([1.0, 3.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 3.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let fillet_p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![filleted.into()],
        ids: Vec::new(),
        on: None,
    }));
    let fillet_body = r.insert(Node::Extrude {
        profile: fillet_p.into(),
        distance: len(0.5),
        slide: editor_core::straight(),
    });

    // (b) Tangency BY HAND: the #100 bracket. The quarter arc leaving
    // (1.5,1) is exactly tangent to the line arriving there and to
    // the line leaving (1,1.5) — joints 3 and 4, both declared.
    // Bulge of a 90° arc is tan(90°/4) = √2 − 1.
    let bracket = LoopProgram::Chain(vec![
        ProgramStep::Start(len2([0.0, 0.0]).into()),
        ProgramStep::LineTo(ProgramTarget::Point(len2([3.0, 0.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([3.0, 1.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Point(len2([1.5, 1.0]).into())),
        // The declared-tangent quarter arc and the declared-tangent
        // straight leg out of it: `.tangent()` DECLARES joints 3 and 4
        // structurally (the hand-set `tangent_joints = vec![3, 4]` of
        // the retired form). The arc's bulge is now the tangent-arc
        // derivation (tan(−π/8)) rather than the hand literal
        // −(√2 − 1) — the W1 ulp class, a numbered deviation.
        ProgramStep::Tangent,
        ProgramStep::ArcTo(ProgramArcData::End {
            target: ProgramTarget::Point(len2([1.0, 1.5]).into()),
        }),
        ProgramStep::Tangent,
        // The declared-tangent straight leg rides the inherited
        // direction: authored as its LENGTH (the (1,1.5) → (1,3) run).
        ProgramStep::Line(len(1.5)),
        ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, 3.0]).into())),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]);
    let tangent_p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![bracket.into()],
        ids: Vec::new(),
        on: None,
    }));
    let tangent_body = r.insert(Node::Extrude {
        profile: tangent_p.into(),
        distance: len(0.25),
        slide: editor_core::straight(),
    });
    r.place_part(fillet_body);
    // Placed on a parallel plane 4 up, so the two bodies never
    // interact.
    r.in_world(
        tangent_body,
        &editor_core::test_support::shift([0.0, 0.0, 4.0]),
    );

    CorpusDoc {
        name: "declared_tangency",
        about: "#101: fillet-constructed joints + a hand-declared line/arc tangency",
        edits: Some(r.edits),
        doc: r.doc,
        result: Some(tangent_body),
        pin: None, // arcs: not dyadic (module docs)
        bump: DocEdit::SetParam {
            node: tangent_body,
            slot: SlotId::Distance,
            value: len(0.5).into(),
            fresh: Vec::new(),
        },
        bump_root: tangent_body,
    }
}
