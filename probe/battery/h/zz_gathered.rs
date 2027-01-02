//! NEVER MERGE: the gathered copies of `a_gather_records_its_gate_once_at_every_taker`, kept for a tree without that file.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture::{self, Recorder, len, square};
use editor_core::{
    Bodies, Dimension, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc, ProfileProgram,
    RecipeNodeId, TargetAxis, UnitSym, VarName,
};

/// A block: a square of half-side 5 mm about `(cx, 0)`, extruded 1 cm.
fn block(r: &mut Recorder, cx: f64) -> RecipeNodeId {
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon(square(cx, 0.0, 0.005))
                .expect("finite corners")
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(0.01),
        slide: editor_core::straight(),
    })
}

/// Two blocks united, holding no contact record.
pub(crate) fn united(r: &mut Recorder) -> RecipeNodeId {
    let a = block(r, 0.0);
    let b = block(r, 0.004);
    let b = r.against(a, b, &geom_core::RigidMotion::identity());
    r.insert(Node::Union {
        members: Bodies::spelled(vec![a.into(), b.into()]),
    })
}

/// The gathered copies of `member`, `theta` uniform over `±half` about 0, and
/// `takers` unions each of the gather alone. Returns the document, the
/// gather and the takers.
pub(crate) fn gathered(
    member: fn(&mut Recorder) -> RecipeNodeId,
    half: f64,
    takers: usize,
) -> (ProfileDoc, RecipeNodeId, Vec<RecipeNodeId>) {
    gathered_at(member, 0.0, half, takers)
}

/// [`gathered`] with `theta` at `at`, the document's member there.
fn gathered_at(
    member: fn(&mut Recorder) -> RecipeNodeId,
    at: f64,
    half: f64,
    takers: usize,
) -> (ProfileDoc, RecipeNodeId, Vec<RecipeNodeId>) {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("theta"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Angle,
            value: at,
            display_unit: UnitSym::canonical_for(Dimension::Angle),
            distribution: Some(editor_core::Distribution::Uniform {
                lo: -half,
                hi: half,
            }),
        }),
    });
    let member = member(&mut r);
    r.in_world_by(
        member,
        fixture::turned_to(
            [0.03, 0.0, 0.0],
            &[(
                TargetAxis::Z,
                Formula::named(VarName::from_static("theta"), Dimension::Angle),
            )],
        ),
    );
    r.in_world_by(member, fixture::turned_to([-0.03, 0.0, 0.0], &[]));
    r.assemble_world_copies();
    let gather = r
        .doc
        .product()
        .and_then(|var| r.doc.operation_of(var))
        .expect("the product is a gather");
    let takers = (0..takers)
        .map(|_| {
            r.insert(Node::Union {
                members: Bodies::spelled(vec![gather.into()]),
            })
        })
        .collect();
    (r.doc, gather, takers)
}
