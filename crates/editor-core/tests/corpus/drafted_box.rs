//! Corpus document **drafted_box**: a box whose four side walls are
//! drafted through `Node::Draft` from its base, so its top is the
//! smaller. The smallest document that holds a draft.
//!
//! The bump moves the draft's angle, which mints and retires nothing, so
//! every name of the box resolves after it. The volume is the integral
//! of the section `(W − 2zτ)(D − 2zτ)` over the height, `τ` the angle's
//! tangent, which `a_draft_is_a_document_node.rs` holds; `τ` is no dyadic
//! number, so the document carries no [`MassPin`](super::MassPin).
//!
//! It sits beside [`super::documents`], as [`super::cup`] does and for
//! its reason: a dual has no draft door.

use super::{CorpusDoc, PlacePart, Recorder};
use crate::fixture::{ang, desc, fname, len, plane, wall};
use editor_core::pose::{PoseRole, RoleRead};
use editor_core::{CapEnd, DocEdit, Node, Operand, SlotId};

/// The box's sides and height, metres.
const SIDES: [f64; 3] = [0.75, 0.5, 0.5];

/// The document.
pub fn document() -> CorpusDoc {
    let mut r = Recorder::new();
    let [w, d, h] = SIDES;
    let profile = r.insert(Node::Profile(desc(vec![vec![
        (0.0, 0.0),
        (w, 0.0),
        (w, d),
        (0.0, d),
    ]])));
    let block = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(h),
        slide: editor_core::straight(),
    });
    let walls = (0..4)
        .map(|i| fname(block, wall(&r.doc, block, i)))
        .collect();
    let face = |end| {
        plane(Operand::select(
            Operand::output(block, 0),
            vec![fname(
                block,
                editor_core::test_support::cap_role(&r.doc, block, end, geom_core::Tol::witness()),
            )],
        ))
    };
    let draft = r.insert(Node::draft(
        block,
        walls,
        face(CapEnd::Start),
        RoleRead::through(face(CapEnd::End), PoseRole::Normal),
        ang(2_f64.to_radians()),
    ));
    r.place_part(draft);

    CorpusDoc {
        name: "drafted_box",
        about: "a box with its four side walls drafted two degrees from its base",
        edits: Some(r.edits),
        doc: r.doc,
        result: Some(draft),
        pin: None,
        bump: DocEdit::SetParam {
            node: draft,
            slot: SlotId::DraftAngle,
            value: ang(3_f64.to_radians()).into(),
            fresh: Vec::new(),
        },
        bump_root: draft,
    }
}
