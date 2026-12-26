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
//!   a rectangle), one ear sketched in the PATHS algebra (a line, a
//!   half-circle top) and seated flush on the foot's top, its hub seated
//!   flush on the ear's outer face, all three unioned;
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
//! **Oracle**: the foot is `2 × 0.5 × 2`, each ear stands `1 + π/8` in
//! area above it and `1/4` thick, each hub is a disc of radius `3/8`
//! and `1/8` proud, and the bore of radius `1/4` runs through `3/8` of
//! ear and hub on each side, so `V = 2.5 + 13π/256`. The half alone,
//! undrilled, is `1.25 + 25π/512`, and so is its image.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use pncad::document::pose::{PoseDef, RoleRead};
use pncad::document::{
    Bodies, CancelToken, Dimension, Doc, DocEdit, EvalOptions, Evaluation, Formula, LoopProgram,
    Node, Operand, ProfileProgram, RecipeNodeId, apply, evaluate,
};
use pncad::geom_core::Tol;
use pncad::prelude::{AuthoredNode, Open, Start, p2};
use pncad::profile::{ClosedLoop, End};
use pncad::select::{CapEnd, EntityKind, NamePat, SegPat, SegTag, Selector, select};
use pncad::topo::{Body, mass_properties};

use crate::{SceneBody, TourStop, View};

/// The foot's half-depth: the half runs `0 ≤ z ≤ FOOT`.
const FOOT: f64 = 1.0;
/// The foot's half-width: it spans `−FOOT_X ≤ x ≤ FOOT_X`.
const FOOT_X: f64 = 1.0;
/// The foot's height: its top, `y = FOOT_H`, is where the ear stands.
const FOOT_H: f64 = 0.5;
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

/// A profile of `loops`, drawn on the document's own `xy`.
fn profile(
    doc: &mut Doc<ProfileProgram>,
    loops: Vec<LoopProgram<Formula>>,
    tol: Tol,
) -> RecipeNodeId {
    insert(
        doc,
        Node::Profile(ProfileProgram {
            loops: loops.into_iter().map(Into::into).collect(),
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

/// The ear's outline: up from the foot's top, over a half-circle about
/// the pin's centre tangent to both sides, and back down.
fn ear_outline(tol: Tol) -> ClosedLoop<f64> {
    Open.at(p2(-EAR_R, FOOT_H))
        .line_to(p2(EAR_R, FOOT_H), tol)
        .expect("the ear's foot")
        .line_to(p2(EAR_R, PIN_Y), tol)
        .expect("the ear's side")
        .tangent()
        .arc_to(
            End {
                p: p2(-EAR_R, PIN_Y),
            },
            tol,
        )
        .expect("the ear's top, a half-circle about the pin")
        .tangent()
        .line_to(Start, tol)
        .expect("the ear's other side")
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
    half: RecipeNodeId,
    image: RecipeNodeId,
    part: RecipeNodeId,
}

fn document(tol: Tol) -> Recipe {
    let mut doc: Doc<ProfileProgram> = Doc::empty_derived("clevis", tol);
    // `[-FOOT_X, FOOT_X] × [0, FOOT_H]`.
    let rectangle =
        LoopProgram::rectangle(0.0, FOOT_H / 2.0, 2.0 * FOOT_X, FOOT_H).expect("finite");
    let foot = profile(&mut doc, vec![rectangle], tol);
    let foot = extrude(&mut doc, foot, FOOT, tol);

    let ear = LoopProgram::from_recorded(&ear_outline(tol).program).expect("a recording lifts");
    let ear = profile(&mut doc, vec![ear], tol);
    let ear = extrude(&mut doc, ear, EAR, tol);
    let seated = crate::world::against(&doc, foot, ear, crate::world::slides([0.0, 0.0, GAP]), tol);
    let (mut doc, ear) = (seated.doc, seated.placement);

    let hub = profile(&mut doc, vec![about_the_pin(HUB_R)], tol);
    let hub = extrude(&mut doc, hub, HUB, tol);
    let seated = crate::world::against(
        &doc,
        foot,
        hub,
        crate::world::slides([0.0, 0.0, GAP + EAR]),
        tol,
    );
    let (mut doc, hub) = (seated.doc, seated.placement);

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
    let start = Selector::of(
        NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap).side(CapEnd::Start)),
    );
    let cap = select(&eval(&doc, tol), foot, &start);
    assert_eq!(
        cap.len(),
        1,
        "an extruded prism has one start cap; got {cap:?}"
    );
    let plane = RoleRead::plain(Operand::Pose(Box::new(PoseDef::Plane {
        face: Operand::select(foot, cap),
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
    let r = document(tol);
    let ev = eval(&r.doc, tol);
    let half = 1.25 + 25.0 * PI / 512.0;
    assert_volume("the half", volume(&body_at(&ev, r.half, tol), tol), half);
    assert_volume(
        "the mirror image",
        volume(&body_at(&ev, r.image, tol), tol),
        half,
    );
    let body = body_at(&ev, r.part, tol);
    let want = 2.5 + 13.0 * PI / 256.0;
    assert_volume("the clevis", volume(&body, tol), want);
    assert_symmetric_about_the_mid_plane(&body);
    TourStop {
        name: "clevis",
        caption: String::new(),
        montage: true,
        story: "clevis: one ear and its outside hub authored on half a foot, Node::Mirror across \
                the foot's own mid-plane face for the other, unioned and bored through both",
        ops: "Profile -> Extrude (half foot); PATHS -> Profile -> Extrude -> Place (ear); \
              Profile -> Extrude -> Place (hub); Union (the half) -> Node::Mirror (plane = the \
              foot's start cap, PoseDef::Plane) -> Union -> Subtract (one pin bore)",
        delta: 1e-2,
        note: Some(format!(
            "the half and its mirror image each V = 1.25 + 25π/512; the part V = {want:.9} = \
             2.5 + 13π/256 (gated 1e-9 relative); every vertex's reflection across the \
             mid-plane is a vertex too, both hubs standing outward"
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
