//! **The clevis** — half a part authored, and [`Node::Mirror`] making
//! the other half (D10 `[repetition]`, `docs/MIRROR-DESIGN.md` P4).
//!
//! A clevis is a foot with two ears standing on it, a pin bore through
//! both, and each ear carries a hub on its OUTSIDE face. The part is
//! symmetric about the plane between the ears, and the way a modeller
//! writes a part symmetric about a plane is to author one side and
//! mirror it:
//!
//! - **the half**: the foot from its mid-plane out (`Node::Extrude` of
//!   a rectangle); one ear, sketched on a plane [`GAP`] out from there,
//!   its sides drawn down to the foot's top and its top a half-circle
//!   about the pin; and its hub, a circle sketched on the ear's outer
//!   face. All three are unioned;
//! - **the mirror**: `Node::mirror(half, plane)`, the plane the foot's
//!   own start cap read as a plane (`PoseDef::Plane`), which is the
//!   part's mid-plane;
//! - **the part**: the half and its image unioned, the mirror face read
//!   twice gone into the interior, and one bore drilled through both
//!   ears and both hubs.
//!
//! A copy of the half slid across the plane would not make this part:
//! its hub would stand in the gap. The stop checks that the part is
//! symmetric about the plane, vertex for vertex, which such a copy is
//! not. (The half is itself symmetric under `x → −x`, so a copy turned
//! half a turn about `y` would make it too; the mirror is the spelling
//! that says what the part is.)
//!
//! **The ear is drawn up to the foot, and not to a number.** Its outline
//! runs onto the trace of the foot's top (`pncad::trace`, D10
//! "Constructing a coincidence"), so where the ear meets the foot is
//! read off the foot at every evaluation. The foot's height is the
//! document's one variable, and the stop thins the foot from
//! [`FOOT_H`] to [`FOOT_THIN`] in one edit: the pin stays at [`PIN_Y`],
//! and the ears reach down to the new top. An ear whose foot was typed
//! at [`FOOT_H`] would hang above it.
//!
//! **Oracle**: the foot is `2 × 0.5 × 2`, each ear stands `1 + π/8` in
//! area above it and `1/4` thick, each hub is a disc of radius `3/8`
//! and `1/8` proud, and the bore of radius `1/4` runs through `3/8` of
//! ear and hub on each side, so `V = 2.5 + 13π/256`. The half alone,
//! undrilled, is `1.25 + 25π/512`, and so is its image. The same areas
//! at the thinned foot give `V = 1.8 + 13π/256` ([`part_volume`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use pncad::document::pose::{PoseDef, RoleRead};
use pncad::document::{
    Bodies, CancelToken, Dimension, Doc, DocEdit, EvalOptions, Evaluation, Formula, FreeValue,
    FreeVar, LoopProgram, Node, OnFace, Operand, Placed, ProfileProgram, ProgramTarget,
    RecipeNodeId, TraceCrossing, TracePassage, TraceSense, VarDecl, VarName, apply, draw_on_face,
    evaluate,
};
use pncad::geom_brep::OutwardNormal;
use pncad::geom_core::Tol;
use pncad::prelude::{AuthoredNode, StableName};
use pncad::profile::ArcSweep;
use pncad::select::{
    CapEnd, EntityKind, NamePat, SegPat, SegTag, Selector, all_faces, face_frame, select,
};
use pncad::topo::{Body, mass_properties};
use pncad::trace::{Chain, drawn_profile};

use crate::{SceneBody, TourStop, View};

/// The foot's half-depth: the half runs `0 ≤ z ≤ FOOT`.
const FOOT: f64 = 1.0;
/// The foot's half-width: it spans `−FOOT_X ≤ x ≤ FOOT_X`.
const FOOT_X: f64 = 1.0;
/// The foot's height as drawn, and the thinner one the stop edits it to:
/// its top is where the ear stands.
const FOOT_H: f64 = 0.5;
const FOOT_THIN: f64 = 0.3;
/// Where the ear's inner face stands: the gap between the ears is
/// `2·GAP`.
const GAP: f64 = 0.5;
/// The ear's thickness.
const EAR: f64 = 0.25;
/// The ear's half-width, and so the radius of its half-circle top.
const EAR_R: f64 = 0.5;
/// The hub's radius and how far it stands proud of the ear.
const HUB_R: f64 = 0.375;
const HUB: f64 = 0.125;
/// The pin bore's radius, about the ear's arc centre `(0, PIN_Y)`.
const BORE_R: f64 = 0.25;
const PIN_Y: f64 = 1.5;
/// How far the bore runs past each hub.
const BORE_PAST: f64 = 0.125;

fn len(v: f64) -> Formula {
    Formula::literal(v, Dimension::Length).expect("a length")
}

// GAP (work/doctail/an-insert-has-a-typed-door-its-minted-id-refusals-predate.md):
// one node inserted has no typed door for its id, so this expects one.
fn insert(doc: &mut Doc<ProfileProgram>, node: AuthoredNode, tol: Tol) -> RecipeNodeId {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        tol,
    )
    .expect("the edit applies");
    *doc = applied.doc;
    applied.record.minted.expect("insert mints an id")
}

fn eval(doc: &Doc<ProfileProgram>, tol: Tol) -> Evaluation<f64> {
    evaluate::<f64>(doc, None, &CancelToken::new(), &EvalOptions::default(), tol)
        .expect("nothing stops the run")
}

/// The foot's height, read by name: the one number of the part that the
/// stop edits.
fn foot_height() -> Formula {
    Formula::named(VarName::from_static("foot"), Dimension::Length)
}

/// The one `end` cap of the extrude `sweep`.
fn cap(ev: &Evaluation<f64>, sweep: RecipeNodeId, end: CapEnd) -> StableName {
    let cap =
        Selector::of(NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(end)));
    let mut caps = select(ev, sweep, &cap);
    assert_eq!(caps.len(), 1, "an extrude has one {end:?} cap: {caps:?}");
    caps.remove(0)
}

/// The foot's top: its one face whose outward normal is `+y`.
//
// GAP (work/refs/an-extrudes-side-wall-has-no-name-door.md): "the wall
// over the rectangle's top side" has no name door, so every face's
// normal is read.
fn top_of(ev: &Evaluation<f64>, foot: RecipeNodeId) -> StableName {
    let mut tops = all_faces(ev, foot);
    tops.retain(|name| {
        let pose = face_frame(ev, foot, name).expect("each face of the foot is a plane");
        OutwardNormal::from_chart(pose.axis, pose.sense).vec().y > 0.5
    });
    assert_eq!(tops.len(), 1, "a box has one top: {tops:?}");
    tops.remove(0)
}

/// A profile of `loops`, drawn on the document's own `xy`.
fn profile(
    doc: &mut Doc<ProfileProgram>,
    loops: Vec<LoopProgram<Formula>>,
    tol: Tol,
) -> RecipeNodeId {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: None,
        }),
        tol,
    )
}

/// `profile` extruded `distance` up its `z`.
fn extrude(
    doc: &mut Doc<ProfileProgram>,
    profile: RecipeNodeId,
    distance: f64,
    tol: Tol,
) -> RecipeNodeId {
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(distance),
            slide: pncad::document::straight(),
        },
        tol,
    )
}

/// The ear's outline, tracing the foot's top as face 0: down one side
/// from the pin's height until it enters the foot, along the foot's
/// top, up the other side, and over a half-circle about the pin's
/// centre, tangent to both.
fn ear_outline() -> Chain {
    let scalar = |v| Formula::scalar(v).expect("a finite number");
    Chain::at(len(-EAR_R), len(PIN_Y))
        .toward(scalar(0.0), scalar(-1.0))
        .onto_trace(
            0,
            TraceCrossing::first(TracePassage::Enter),
            TraceSense::Against,
        )
        .line_to(ProgramTarget::AtX(len(EAR_R)))
        .line_to(ProgramTarget::Point([len(EAR_R), len(PIN_Y)]))
        .tangent()
        .arc_about(
            [Formula::zero(Dimension::Length), len(PIN_Y)],
            ArcSweep::Ccw,
            ProgramTarget::StartArriving,
        )
}

/// The circle of radius `r` about the pin's centre.
fn about_the_pin(r: f64) -> LoopProgram<Formula> {
    LoopProgram::Circle {
        centre: [Formula::zero(Dimension::Length), len(PIN_Y)],
        radius: len(r),
    }
}

/// The clevis's recipe, and the nodes the stop reads.
struct Recipe {
    doc: Doc<ProfileProgram>,
    ear: RecipeNodeId,
    half: RecipeNodeId,
    image: RecipeNodeId,
    part: RecipeNodeId,
}

fn document(tol: Tol) -> Recipe {
    let mut doc: Doc<ProfileProgram> = Doc::empty_derived("clevis", tol);
    doc = apply(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static("foot"),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, FOOT_H)),
        },
        tol,
    )
    .expect("the foot's height declares")
    .doc;
    // `[-FOOT_X, FOOT_X] × [0, foot]`.
    // GAP (work/doctail/a-rectangle-known-by-its-edges-has-no-door.md):
    // `LoopProgram::rectangle` takes numbers, so one whose height is a
    // formula is written as the variant, its centre halved by hand.
    let rectangle = LoopProgram::Rectangle {
        centre: [
            Formula::zero(Dimension::Length),
            Formula::div(
                foot_height(),
                Formula::scalar(2.0).expect("a finite number"),
            )
            .expect("a length over a number"),
        ],
        width: len(2.0 * FOOT_X),
        height: foot_height(),
    };
    let foot = profile(&mut doc, vec![rectangle], tol);
    let foot = extrude(&mut doc, foot, FOOT, tol);
    // The two faces of the foot that the rest is built on: its top, and
    // the start cap, the part's mid-plane.
    let ev = eval(&doc, tol);
    let (top, mid_plane) = (top_of(&ev, foot), cap(&ev, foot, CapEnd::Start));

    // The ear, sketched where it stands: on a plane `GAP` out from the
    // foot's mid-plane, its sides drawn down to the foot's top.
    let out = Placed::unmated(crate::world::slides([0.0, 0.0, GAP]));
    let ear_plane = insert(&mut doc, Node::datum(foot, out.bundle()), tol);
    let ear = drawn_profile(
        Operand::output(ear_plane, 0),
        vec![Operand::select(foot, vec![top])],
        vec![ear_outline()],
    )
    .expect("the ear's arguments are lengths and numbers");
    let ear = insert(&mut doc, ear, tol);
    let ear = extrude(&mut doc, ear, EAR, tol);

    // The hub, sketched on the ear's outer face.
    let outer = cap(&eval(&doc, tol), ear, CapEnd::End);
    let drawn = draw_on_face(
        &doc,
        ear.into(),
        outer,
        vec![about_the_pin(HUB_R)],
        OnFace::nearest(),
        &EvalOptions::default(),
        &CancelToken::new(),
        tol,
    )
    .expect("the hub is drawn on the ear's outer face");
    doc = drawn.doc;
    let hub = extrude(&mut doc, drawn.profile, HUB, tol);

    let half = insert(
        &mut doc,
        Node::Union {
            members: Bodies::spelled(vec![foot.into(), ear.into(), hub.into()]),
        },
        tol,
    );

    // The mirror plane is the foot's start cap, read as a plane: the
    // part's mid-plane.
    // GAP (work/selfref/a-face-read-as-a-plane-has-no-constructor.md):
    // "this face as a plane" is spelled as its whole operand tree, as
    // `assembly.rs`'s own `fn plane` spells it for a mate's head.
    let plane = RoleRead::plain(Operand::Pose(Box::new(PoseDef::Plane {
        face: Operand::select(foot, vec![mid_plane]),
    })));
    let image = insert(&mut doc, Node::mirror(half, plane), tol);
    let whole = insert(
        &mut doc,
        Node::Union {
            members: Bodies::spelled(vec![half.into(), image.into()]),
        },
        tol,
    );

    // One bore through both ears and both hubs, from past one hub to
    // past the other.
    let bore = profile(&mut doc, vec![about_the_pin(BORE_R)], tol);
    let through = 2.0 * (GAP + EAR + HUB + BORE_PAST);
    let bore = extrude(&mut doc, bore, through, tol);
    let seated = crate::world::against(
        &doc,
        foot,
        bore,
        crate::world::slides([0.0, 0.0, -through / 2.0]),
        tol,
    );
    let (mut doc, bore) = (seated.doc, seated.placement);
    let part = insert(
        &mut doc,
        Node::Subtract {
            from: whole.into(),
            tool: bore.into(),
        },
        tol,
    );
    Recipe {
        doc,
        ear,
        half,
        image,
        part,
    }
}

/// This scene's recipe, as a document the GUI can open: the clevis,
/// placed in the world.
pub fn gallery_document(tol: Tol) -> Doc<ProfileProgram> {
    let r = document(tol);
    let placed = crate::world::place_in_world(&r.doc, r.part, tol);
    crate::world::set_product(&placed.doc, &[Operand::Node(placed.placement)], tol)
}

fn body_at(ev: &Evaluation<f64>, id: RecipeNodeId, tol: Tol) -> Body<f64> {
    let payload = &ev.value(id).expect("the node evaluated").payload;
    match payload.one_body() {
        Some(Some(b)) => pncad::topo::Body::clone(&crate::world::in_its_space(b, tol)),
        _ => panic!("expected a body, got {payload:?}"),
    }
}

fn volume(body: &Body<f64>, tol: Tol) -> f64 {
    mass_properties(&crate::booleans::at_rest(body, tol), tol, crate::printed())
        .expect("certified mass properties")
        .enclosure
        .volume
}

fn assert_volume(what: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-9 * want,
        "{what}: V = {got}, closed form {want}"
    );
}

/// The volume of the ear on a foot `foot` high: its rectangle from the
/// foot's top to the pin, and the half-circle above.
fn ear_volume(foot: f64) -> f64 {
    EAR * (2.0 * EAR_R * (PIN_Y - foot) + PI * EAR_R * EAR_R / 2.0)
}

/// The volume of the half, undrilled, with its foot `foot` high: the
/// foot, the ear and the hub.
fn half_volume(foot: f64) -> f64 {
    2.0 * FOOT_X * foot * FOOT + ear_volume(foot) + PI * HUB_R * HUB_R * HUB
}

/// The volume of the bored part with its foot `foot` high: two halves,
/// less the bore through both ears and both hubs.
fn part_volume(foot: f64) -> f64 {
    2.0 * half_volume(foot) - 2.0 * PI * BORE_R * BORE_R * (EAR + HUB)
}

/// The clevis at the values `r.doc` holds, with every body the stop
/// reads at its closed form for a foot `foot` high.
fn checked(r: &Recipe, foot: f64, tol: Tol) -> (Evaluation<f64>, Body<f64>) {
    let ev = eval(&r.doc, tol);
    let read = |id| volume(&body_at(&ev, id, tol), tol);
    // Alone, since an ear sunk into the foot makes the same half.
    assert_volume("the ear", read(r.ear), ear_volume(foot));
    assert_volume("the half", read(r.half), half_volume(foot));
    assert_volume("the mirror image", read(r.image), half_volume(foot));
    let body = body_at(&ev, r.part, tol);
    assert_volume("the clevis", volume(&body, tol), part_volume(foot));
    assert_eq!(body.solids().count(), 1, "the ears stand on the foot");
    assert_symmetric_about_the_mid_plane(&body);
    (ev, body)
}

/// Every vertex of `body` has its reflection across `z = 0` among
/// them, to `1e-12`: a hub on each ear's outside, where a copy of the
/// half slid across the plane would put one in the gap.
fn assert_symmetric_about_the_mid_plane(body: &Body<f64>) {
    let points: Vec<_> = body.vertex_points().map(|(_, p)| p).collect();
    for p in &points {
        assert!(
            points.iter().any(|q| (q.x - p.x).abs() <= 1e-12
                && (q.y - p.y).abs() <= 1e-12
                && (q.z + p.z).abs() <= 1e-12),
            "the clevis has a vertex at {p:?} and none at its reflection across z = 0"
        );
    }
}

/// The clevis's stop: the drilled part.
pub fn stop(tol: Tol) -> TourStop {
    let mut r = document(tol);
    let (ev, body) = checked(&r, FOOT_H, tol);
    // The foot thinned: one edit, and each ear reaches down to the new
    // top while its pin stays where it was.
    let edit = DocEdit::SetVarValue {
        var: VarName::from_static("foot").into(),
        value: FreeValue::Continuous(FOOT_THIN),
    };
    r.doc = apply(&r.doc, &edit, tol)
        .expect("the foot's height edits")
        .doc;
    checked(&r, FOOT_THIN, tol);
    let (want, thin) = (part_volume(FOOT_H), part_volume(FOOT_THIN));
    TourStop {
        name: "clevis",
        caption: String::new(),
        montage: true,
        story: "clevis: half a foot, one ear sketched down to the foot's top and its hub \
                sketched on the ear's outer face, Node::Mirror across the foot's own \
                mid-plane face for the other side, unioned and bored through both",
        ops: "Profile -> Extrude (half foot); Datum (the ear's sketch plane) -> \
              trace::drawn_profile (onto the foot's top) -> Extrude (ear); draw_on_face -> \
              Extrude (hub); Union (the half) -> Node::Mirror (plane = the foot's start cap, \
              PoseDef::Plane) -> Union -> Subtract (one pin bore); then DocEdit::SetVarValue \
              on the foot's height",
        delta: 1e-2,
        note: Some(format!(
            "the half and its mirror image each V = 1.25 + 25π/512; the part V = {want:.9} = \
             2.5 + 13π/256 (gated 1e-9 relative); every vertex's reflection across the \
             mid-plane is a vertex too, both hubs standing outward. The foot thinned from \
             {FOOT_H} to {FOOT_THIN} in one edit, the ears still stand on it: one solid, \
             V = {thin:.9} = {:.1} + 13π/256, where ears drawn to y = {FOOT_H} would hang \
             {:.1} above it",
            thin - 13.0 * PI / 256.0,
            FOOT_H - FOOT_THIN
        )),
        view: View {
            elev: 28.0,
            azim: -50.0,
            up: 'y',
        },
        bodies: vec![
            SceneBody::plain("clevis", [0.62, 0.48, 0.80], body)
                .named(&ev, r.part)
                .of_node(&ev, r.part, tol),
        ],
    }
}
