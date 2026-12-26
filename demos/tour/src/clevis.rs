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
//!   ears and both hubs;
//! - **the pin**: a round bar on the bore's axis, through both ears and
//!   proud of both hubs.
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
//! read off the foot at every evaluation. The foot's height is a
//! variable of the document, and the stop thins the foot from
//! [`FOOT_H`] to [`FOOT_THIN`] in one edit: the pin stays at [`PIN_Y`],
//! and the ears reach down to the new top. An ear whose foot was typed
//! at [`FOOT_H`] would hang above it.
//!
//! **The document claims that the pin fits** (`Node::clearance`): the
//! pin and the part, as whole bodies, stay `play` apart at the least,
//! so the one sentence covers both ears. The stop asks it at both
//! heights of the foot ([`fit`]), of the sizes as drawn:
//! [`crate::chain::joint`] asks it of every size a shop may cut.
//! `tests/clevis.rs` moves `play` both ways: all but a ten-thousandth of
//! the gap, [`GAP_ROUND`], holds, and as much play as the bore has
//! radius is violated by a pair of points nearer than that.
//!
//! GAP (work/clear/a-claim-a-little-past-the-gap-between-two-bodies-as-drawn-refuses-by-budget.md):
//! a claim a little past the gap ought to be violated too, and so ought
//! the claim over a pin too fat for its bore. Each refuses, a minute
//! later, for want of budget.
//!
//! **Oracle**: the foot is `2 × 0.5 × 2`, each ear stands `1 + π/8` in
//! area above it and `1/4` thick, each hub is a disc of radius `3/8`
//! and `1/8` proud, and the bore of radius `1/4` runs through `3/8` of
//! ear and hub on each side, so `V = 2.5 + 13π/256`. The half alone,
//! undrilled, is `1.25 + 25π/512`, and so is its image. The same areas
//! at the thinned foot give `V = 1.8 + 13π/256` ([`part_volume`]). The
//! pin is a cylinder, held to its volume and to where its ends stand.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use pncad::analysis::{ClearanceMemo, ClearanceOutcome, clearances_at_nominal};
use pncad::document::pose::{PoseDef, RoleRead};
use pncad::document::{
    Bodies, CancelToken, ClearanceBounds, Dimension, Doc, DocEdit, EditError, EvalOptions,
    Evaluation, Formula, FreeValue, FreeVar, LoopProgram, Node, OnFace, Operand, Placed,
    ProfileProgram, ProgramTarget, RecipeNodeId, Recording, Stop, TraceCrossing, TracePassage,
    TraceSense, VarDecl, VarName, apply, straight,
};
use pncad::geom_brep::OutwardNormal;
use pncad::geom_core::Tol;
use pncad::prelude::{AuthoredNode, StableName};
use pncad::profile::ArcSweep;
use pncad::select::{
    CapEnd, EntityKind, NamePat, SegPat, SegTag, Selector, all_faces, face_frame, select,
};
use pncad::topo::Body;
use pncad::trace::{Chain, drawn_profile};

use crate::booleans::volume;
use crate::world::{evaluated, held_of, slides};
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
pub const BORE_R: f64 = 0.25;
const PIN_Y: f64 = 1.5;
/// How far the bore's tool runs past each hub.
const BORE_PAST: f64 = 0.125;
/// Where a hub's outer face stands, out from the mid-plane.
const HUB_FACE: f64 = GAP + EAR + HUB;
/// The pin's radius, and how far it stands proud of each hub, which is
/// where a retaining ring goes.
const PIN_R: f64 = 15.0 / 64.0;
const PIN_PROUD: f64 = 0.25;
/// The gap all round the pin, on the bore's axis.
pub const GAP_ROUND: f64 = BORE_R - PIN_R;
/// **The requirement on the fit**: the least play that lets the pin turn
/// in its bore, read with the two on one axis. A pin in service leans to
/// one side and touches.
const PLAY: f64 = 1.0 / 128.0;

fn len(v: f64) -> Formula {
    Formula::literal(v, Dimension::Length).expect("a length")
}

/// The document's length called `name`.
fn named(name: &'static str) -> Formula {
    Formula::named(VarName::from_static(name), Dimension::Length)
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

/// One loop, drawn on the document's own `xy`.
fn profile(outline: LoopProgram<Formula>) -> AuthoredNode {
    Node::Profile(ProfileProgram {
        loops: vec![outline.into()],
        ids: Vec::new(),
        on: None,
    })
}

/// `profile` extruded `distance` up its `z`.
fn extrude(profile: RecipeNodeId, distance: f64) -> AuthoredNode {
    Node::Extrude {
        profile: profile.into(),
        distance: len(distance),
        slide: straight(),
    }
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
    LoopProgram::circle(0.0, PIN_Y, r).expect("finite")
}

/// The clevis's recipe, and the nodes the stop reads.
pub struct Recipe {
    pub doc: Doc<ProfileProgram>,
    ear: RecipeNodeId,
    half: RecipeNodeId,
    image: RecipeNodeId,
    part: RecipeNodeId,
    pin: RecipeNodeId,
}

/// The clevis and its pin, as first drawn.
///
/// # Errors
///
/// The edit door's refusal.
pub fn document(tol: Tol) -> Result<Recipe, EditError> {
    let empty = Doc::empty_derived("clevis", tol);
    let mut rec = Recording::start(&empty, tol);
    for (name, value) in [("foot", FOOT_H), ("play", PLAY)] {
        let free = FreeVar::continuous(Dimension::Length, value);
        rec.declare(VarName::from_static(name), VarDecl::Free(free))?;
    }

    // `[-FOOT_X, FOOT_X] × [0, foot]`.
    // GAP (work/doctail/a-rectangle-known-by-its-edges-has-no-door.md):
    // `LoopProgram::rectangle` takes numbers, so one whose height is a
    // formula is written as the variant, its centre halved by hand.
    let rectangle = LoopProgram::Rectangle {
        centre: [
            Formula::zero(Dimension::Length),
            Formula::div(
                named("foot"),
                Formula::scalar(2.0).expect("a finite number"),
            )
            .expect("a length over a number"),
        ],
        width: len(2.0 * FOOT_X),
        height: named("foot"),
    };
    let foot = rec.insert(profile(rectangle))?;
    let foot = rec.insert(extrude(foot, FOOT))?;
    // The two faces of the foot that the rest is built on: its top, and
    // the start cap, the part's mid-plane.
    let ev = evaluated(rec.doc(), tol);
    let (top, mid_plane) = (top_of(&ev, foot), cap(&ev, foot, CapEnd::Start));

    // The ear, sketched where it stands: on a plane `GAP` out from the
    // foot's mid-plane, its sides drawn down to the foot's top.
    let out = Placed::unmated(slides([0.0, 0.0, GAP]));
    let ear_plane = rec.insert(Node::datum(foot, out.bundle()))?;
    let ear = drawn_profile(
        Operand::output(ear_plane, 0),
        vec![Operand::select(foot, vec![top])],
        vec![ear_outline()],
    )
    .expect("the ear's arguments are lengths and numbers");
    let ear = rec.insert(ear)?;
    let ear = rec.insert(extrude(ear, EAR))?;

    // The hub, sketched on the ear's outer face.
    let outer = cap(&evaluated(rec.doc(), tol), ear, CapEnd::End);
    let hub = rec.draw_on_face(
        ear.into(),
        outer,
        vec![about_the_pin(HUB_R).into()],
        OnFace::nearest(),
        (&EvalOptions::default(), &CancelToken::new()),
    )?;
    let hub = rec.insert(extrude(hub, HUB))?;
    let half = rec.insert(Node::Union {
        members: Bodies::spelled(vec![foot.into(), ear.into(), hub.into()]),
    })?;

    // The mirror plane is the foot's start cap, read as a plane: the
    // part's mid-plane.
    // GAP (work/selfref/a-face-read-as-a-plane-has-no-constructor.md):
    // "this face as a plane" is spelled as its whole operand tree, as
    // `assembly.rs`'s own `fn plane` spells it for a mate's head.
    let plane = RoleRead::plain(Operand::Pose(Box::new(PoseDef::Plane {
        face: Operand::select(foot, vec![mid_plane]),
    })));
    let image = rec.insert(Node::mirror(half, plane))?;
    let whole = rec.insert(Node::Union {
        members: Bodies::spelled(vec![half.into(), image.into()]),
    })?;

    // A round bar about the pin's axis, through both ears and `past`
    // each hub: the bore is one, and so is the pin.
    let space = Operand::Var(rec.doc().node_space(foot).expect("the foot is in a space"));
    let mut bar = |r: f64, past: f64| -> Result<RecipeNodeId, EditError> {
        let long = 2.0 * (HUB_FACE + past);
        let round = rec.insert(profile(about_the_pin(r)))?;
        let round = rec.insert(extrude(round, long))?;
        let centred = Placed::unmated(slides([0.0, 0.0, -long / 2.0]));
        rec.insert(Node::place(round, space.clone(), centred.bundle()))
    };
    let (bore, pin) = (bar(BORE_R, BORE_PAST)?, bar(PIN_R, PIN_PROUD)?);
    let part = rec.insert(Node::Subtract {
        from: whole.into(),
        tool: bore.into(),
    })?;

    // The fit, claimed of the two whole bodies: the pin comes no nearer
    // to the clevis than `play`, in either ear.
    let play = ClearanceBounds::AtLeast(named("play"));
    rec.insert(Node::clearance(pin, part, play))?;
    Ok(Recipe {
        doc: rec.finish()?.doc,
        ear,
        half,
        image,
        part,
        pin,
    })
}

/// `doc` with the length `name` set to `value`: one edit.
///
/// # Errors
///
/// The edit door's refusal.
pub fn with_length(
    doc: &Doc<ProfileProgram>,
    name: &'static str,
    value: f64,
    tol: Tol,
) -> Result<Doc<ProfileProgram>, EditError> {
    let edit = DocEdit::SetVarValue {
        var: VarName::from_static(name).into(),
        value: FreeValue::Continuous(value),
    };
    Ok(apply(doc, &edit, tol)?.doc)
}

/// **"Has the pin the play that `doc` asks for?"**, at the sizes as
/// drawn.
///
/// # Panics
///
/// If the run is stopped, which nothing here does.
pub fn fit(doc: &Doc<ProfileProgram>, tol: Tol) -> ClearanceOutcome {
    let answers =
        clearances_at_nominal(doc, &mut ClearanceMemo::new(), None, &Stop::default(), tol)
            .expect("nothing stops the run");
    let [only] = &answers[..] else {
        panic!("the document makes one claim: {answers:?}")
    };
    only.answer.clone()
}

/// This scene's recipe, as a document the GUI can open: the clevis and
/// its pin, placed in the world.
pub fn gallery_document(tol: Tol) -> Doc<ProfileProgram> {
    let r = document(tol).expect("the clevis is written");
    let part = crate::world::place_in_world(&r.doc, r.part, tol);
    let pin = crate::world::place_in_world(&part.doc, r.pin, tol);
    let made = [part.placement, pin.placement].map(Operand::Node);
    crate::world::set_product(&pin.doc, &made, tol)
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

/// The clevis and its pin at the values `doc` holds, with every body the
/// stop reads at its closed form for a foot `foot` high.
fn checked(r: &Recipe, doc: &Doc<ProfileProgram>, foot: f64, tol: Tol) -> Evaluation<f64> {
    let ev = evaluated(doc, tol);
    let read = |id| volume(held_of(&ev, id, tol).at_f64(), tol);
    // Alone, since an ear sunk into the foot makes the same half.
    assert_volume("the ear", read(r.ear), ear_volume(foot));
    assert_volume("the half", read(r.half), half_volume(foot));
    assert_volume("the mirror image", read(r.image), half_volume(foot));
    assert_volume("the clevis", read(r.part), part_volume(foot));
    let part = held_of(&ev, r.part, tol);
    assert_eq!(part.solids().count(), 1, "the ears stand on the foot");
    assert_symmetric_about_the_mid_plane(&part);

    // The pin stands about the ears' own axis, as far past the one hub
    // as past the other.
    let end = HUB_FACE + PIN_PROUD;
    assert_volume("the pin", read(r.pin), PI * PIN_R * PIN_R * 2.0 * end);
    let pin = held_of(&ev, r.pin, tol);
    let stands: Vec<_> = pin.vertex_points().map(|(_, p)| p).collect();
    assert_eq!(stands.len(), 4, "the pin's vertices, two to each end");
    for (x, z) in [(-PIN_R, -end), (-PIN_R, end), (PIN_R, -end), (PIN_R, end)] {
        assert!(
            stands
                .iter()
                .any(|p| (p.x - x).hypot(p.y - PIN_Y).hypot(p.z - z) <= 1e-12),
            "the pin has no vertex at ({x}, {PIN_Y}, {z}): {stands:?}"
        );
    }
    ev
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

/// The clevis's stop: the drilled part, and the pin in it.
pub fn stop(tol: Tol) -> TourStop {
    let r = document(tol).expect("the clevis is written");
    let ev = checked(&r, &r.doc, FOOT_H, tol);
    assert_eq!(fit(&r.doc, tol), ClearanceOutcome::Holds, "the pin's play");
    // The foot thinned: one edit, and each ear reaches down to the new
    // top while its bore stays where it was, and the pin in it.
    let thinned = with_length(&r.doc, "foot", FOOT_THIN, tol).expect("the foot's height edits");
    checked(&r, &thinned, FOOT_THIN, tol);
    assert_eq!(
        fit(&thinned, tol),
        ClearanceOutcome::Holds,
        "the pin's play over a thinned foot"
    );
    let (want, thin) = (part_volume(FOOT_H), part_volume(FOOT_THIN));
    let body = |id| crate::world::body_of(&ev, id, tol);
    TourStop {
        name: "clevis",
        caption: String::new(),
        montage: true,
        story: "clevis: half a foot, one ear sketched down to the foot's top and its hub \
                sketched on the ear's outer face, Node::Mirror across the foot's own \
                mid-plane face for the other side, unioned and bored through both; and its pin \
                through both ears, whose play in the bore the document claims",
        ops: "Profile -> Extrude (half foot); Datum (the ear's sketch plane) -> \
              trace::drawn_profile (onto the foot's top) -> Extrude (ear); draw_on_face -> \
              Extrude (hub); Union (the half) -> Node::Mirror (plane = the foot's start cap, \
              PoseDef::Plane) -> Union -> Subtract (one pin bore); Profile -> Extrude -> Place (the \
              pin); Node::clearance (pin, part); then DocEdit::SetVarValue on the foot's \
              height",
        delta: 1e-2,
        note: Some(format!(
            "the half and its mirror image each V = 1.25 + 25π/512; the part V = {want:.9} = \
             2.5 + 13π/256 (gated 1e-9 relative); every vertex's reflection across the \
             mid-plane is a vertex too, both hubs standing outward. The foot thinned from \
             {FOOT_H} to {FOOT_THIN} in one edit, the ears still stand on it: one solid, \
             V = {thin:.9} = {:.1} + 13π/256, where ears drawn to y = {FOOT_H} would hang \
             {:.1} above it. The pin has at least {PLAY} of play in both ears, of the \
             {GAP_ROUND} there is, at either foot",
            thin - 13.0 * PI / 256.0,
            FOOT_H - FOOT_THIN
        )),
        view: View {
            elev: 28.0,
            azim: -50.0,
            up: 'y',
        },
        bodies: vec![
            SceneBody::plain("clevis", [0.62, 0.48, 0.80], body(r.part))
                .named(&ev, r.part)
                .of_node(&ev, r.part, tol),
            SceneBody::plain("clevis_pin", [0.78, 0.80, 0.84], body(r.pin))
                .named(&ev, r.pin)
                .of_node(&ev, r.pin, tol),
        ],
    }
}
