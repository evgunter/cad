//! **The teapot** — a pot with its spout and its handle joined to it,
//! and its lid, from one document.
//!
//! - **The pot** is one revolved meridian hollowed by `Node::Shell`,
//!   opened at the mouth disc.
//! - **The spout** is one `Node::Loft` through seven round annuli
//!   standing along a circular arc. It bends, tapers and thins as it
//!   goes, so no revolve or extrude reaches it, and a sweep carries its
//!   section rigidly. The bend is a variable of the document
//!   ([`SPOUT_BEND`]).
//! - **The handle** is one `Node::Tube` window whose roots are set into
//!   the pot's wall ([`HANDLE_OVER`]).
//! - **The teapot** is one `Node::Union` of the three.
//! - **The lid** is a second revolve, a solid knob on a dome, with its
//!   three rims rolled in one request. It is drawn lifted off the mouth:
//!   an exploded view, with no mate.
//!
//! `tests/teapot.rs` holds each part to its closed form, and the joins
//! to their operands.
//!
//! GAP (work/splice/the-joined-teapots-spout-bore-is-plugged-by-the-belly-wall.md):
//! the pot's wall closes the spout's bore, so this teapot does not pour.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, TAU};
use std::collections::BTreeMap;

use pncad::document::{
    Axis3, Bodies, CancelToken, Coord, Dimension, Doc, DocEdit, EvalOptions, Evaluation, Formula,
    FreeVar, LoftMatch, LoftSection, LoopProgram, Node, Operand, Pose2Def, ProfileProgram,
    RecipeNodeId, SketchAxis, StationMove, TargetAxis, TubeWindow, VarDecl, VarName, apply,
    evaluate, parse_formula,
};
use pncad::geom_core::{Point3, Tol, Vec3};
use pncad::prelude::{AuthoredNode, StableName, Start, p2, start};
use pncad::profile::{ArcSweep, Center, ClosedLoop};
use pncad::select::{ProfilePieces, band, band_rim};
use pncad::topo::readback::euler_counts;
use pncad::topo::{AtRestBody, ContactRecords};
use pncad::topo::{Opening, OpeningMode};

use crate::{SceneBody, TourStop, View};

// ---- the pot ----

/// The radius of the foot, the cylinder the pot stands on.
pub const R_FOOT: f64 = 4.0 / 64.0;
/// The radius of the belly, a sphere about `(0, Y_BELLY_C)`.
pub const R_BELLY: f64 = 5.0 / 64.0;
/// The mouth's radius, which the lid's dome also stands on.
pub const R_NECK: f64 = 3.0 / 64.0;
/// Where the foot ends and the belly begins.
const Y_FOOT: f64 = 1.0 / 64.0;
/// The belly's centre. The belly's two ends are 3-4-5 points about it.
pub const Y_BELLY_C: f64 = 4.0 / 64.0;
/// The mouth's plane.
pub const Y_MOUTH: f64 = 8.0 / 64.0;
/// The wall's thickness.
pub const WALL: f64 = 1.0 / 128.0;

// ---- the lid ----

/// How far above the mouth the lid is drawn.
pub const LIFT: f64 = 1.0 / 32.0;
/// The lid's underside.
pub const LID_BASE: f64 = Y_MOUTH + LIFT;
/// The flange's outer radius, overhanging the mouth. The skirt from here
/// to the dome's foot is steeper than the dome is there (3 against
/// 12/5), so that the two meet in a ridge, which a roll takes material
/// off.
pub const R_FLANGE: f64 = 14.0 / 256.0;
/// Where the skirt ends and the dome begins.
pub const Y_FLANGE: f64 = LID_BASE + 6.0 / 256.0;
/// The dome's centre. Its two ends are 5-12-13 points about it.
pub const DOME_C: f64 = LID_BASE + 1.0 / 256.0;
/// The knob's radius.
pub const R_KNOB: f64 = 5.0 / 256.0;
/// Where the dome ends and the knob begins.
pub const Y_KNOB: f64 = LID_BASE + 13.0 / 256.0;
/// The knob's top.
pub const Y_TOP: f64 = LID_BASE + 18.0 / 256.0;
/// The radius that the lid's three rims are rolled at.
pub const ROLL: f64 = 2.0 / 256.0;

// ---- the spout ----

/// The spout's length along its spine.
pub const SPOUT_LEN: f64 = 8.0 / 64.0;
/// The spout's bend, from its root's direction to its tip's: the value
/// the document's `spout_bend` starts at.
pub const SPOUT_BEND: f64 = FRAC_PI_4;
/// The spout's outer radius at the root, and at the tip.
pub const SPOUT_R0: f64 = 6.0 / 256.0;
pub const SPOUT_R1: f64 = 3.0 / 256.0;
/// The bore's radius over the outer radius, the same all along, so the
/// wall thins with the spout.
pub const SPOUT_BORE: f64 = 3.0 / 4.0;
/// How many steps the spine is cut into: a section at each end of each.
pub const SPOUT_STEPS: u32 = 6;
/// Where the spout's root stands, inside the belly.
pub const SPOUT_ROOT: Point3<f64> = Point3 {
    x: -1.0 / 32.0,
    y: 3.0 / 64.0,
    z: 0.0,
};
/// The direction the spout leaves its root in.
pub const SPOUT_DIR: Vec3<f64> = Vec3 {
    x: -0.8,
    y: 0.6,
    z: 0.0,
};

// ---- the handle ----

/// The handle's spine radius.
pub const HANDLE_R: f64 = 6.0 / 256.0;
/// The handle's tube radius: half the pot's wall, so that a root can end
/// inside the wall.
pub const HANDLE_TUBE: f64 = WALL / 2.0;
/// The centre of the handle's spine, on the belly's outside.
const HANDLE_C: [f64; 3] = [R_BELLY, Y_BELLY_C, 0.0];
/// How far each end of the handle runs past the half turn, in radians:
/// far enough that its root is wholly under the belly's outside, and
/// short of the inside.
pub const HANDLE_OVER: f64 = 0.24;

/// The scene's chord budget.
pub const DELTA: f64 = 2e-4;

fn len(v: f64) -> Formula {
    Formula::literal(v, Dimension::Length).expect("a finite length")
}

fn ang(v: f64) -> Formula {
    Formula::literal(v, Dimension::Angle).expect("a finite angle")
}

/// The pot's meridian: base, foot, belly, mouth, and back down the axis.
fn pot_meridian(tol: Tol) -> ClosedLoop<f64> {
    start(p2(0.0, 0.0))
        .line_to(p2(R_FOOT, 0.0), tol)
        .expect("the base")
        .line_to(p2(R_FOOT, Y_FOOT), tol)
        .expect("the foot")
        .arc_to(
            Center {
                c: p2(0.0, Y_BELLY_C),
                winding: ArcSweep::Ccw,
                p: p2(R_NECK, Y_MOUTH),
            },
            tol,
        )
        .expect("the belly")
        .line_to(p2(0.0, Y_MOUTH), tol)
        .expect("the mouth")
        .line_to(Start, tol)
        .expect("the axis")
}

/// Which segment of [`pot_meridian`] is the mouth, counted from 0 in the
/// order they are drawn.
//
// GAP (work/profile/a-drawn-steps-segment-has-no-name-its-author-gives.md):
// a step cannot be given a name as it is drawn, so the author counts.
const MOUTH: usize = 3;

/// The lid's meridian: underside, skirt, dome, knob, and back down the
/// axis.
fn lid_meridian(tol: Tol) -> ClosedLoop<f64> {
    start(p2(0.0, LID_BASE))
        .line_to(p2(R_FLANGE, LID_BASE), tol)
        .expect("the underside")
        .line_to(p2(R_NECK, Y_FLANGE), tol)
        .expect("the skirt")
        .arc_to(
            Center {
                c: p2(0.0, DOME_C),
                winding: ArcSweep::Ccw,
                p: p2(R_KNOB, Y_KNOB),
            },
            tol,
        )
        .expect("the dome")
        .line_to(p2(R_KNOB, Y_TOP), tol)
        .expect("the knob's side")
        .line_to(p2(0.0, Y_TOP), tol)
        .expect("the knob's top")
        .line_to(Start, tol)
        .expect("the axis")
}

/// The vertices of [`lid_meridian`] whose rims are rolled: the flange's
/// edge, the dome's foot and the knob's top, counted as [`MOUTH`] is.
pub const LID_RIMS: [usize; 3] = [1, 2, 4];

/// The scene's document, and the nodes its bodies are read off.
pub struct Recipe {
    pub doc: Doc<ProfileProgram>,
    /// The pot, solid.
    pub solid_pot: RecipeNodeId,
    /// The pot, hollowed and opened at its mouth.
    pub pot: RecipeNodeId,
    /// The lid before its rims are rolled.
    pub sharp_lid: RecipeNodeId,
    pub lid: RecipeNodeId,
    /// The spout on its own axes, and placed against the pot.
    pub spout_loft: RecipeNodeId,
    pub spout: RecipeNodeId,
    /// The handle, placed against the pot.
    pub handle: RecipeNodeId,
    /// The pot, the spout and the handle in one union.
    pub teapot: RecipeNodeId,
}

// GAP (work/doctail/an-insert-has-a-typed-door-its-minted-id-refusals-predate.md):
// one node inserted has no typed door for its id, so this expects one.
pub fn insert(doc: &mut Doc<ProfileProgram>, node: AuthoredNode, tol: Tol) -> RecipeNodeId {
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

/// The variables the document declares.
const SPOUT_VARS: [(&str, Dimension, f64); 2] = [
    ("spout_bend", Dimension::Angle, SPOUT_BEND),
    ("spout_radius", Dimension::Length, SPOUT_LEN / SPOUT_BEND),
];

/// A formula that may read [`SPOUT_VARS`].
fn over_spout_vars(src: &str) -> Formula {
    let scope: BTreeMap<_, _> = SPOUT_VARS
        .map(|(name, dim, _)| (VarName::from_static(name), dim))
        .into();
    parse_formula(src, &scope).expect("the spout's formulas parse")
}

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

/// `meridian` turned all the way round its own `y` axis.
fn revolved(doc: &mut Doc<ProfileProgram>, meridian: &ClosedLoop<f64>, tol: Tol) -> RecipeNodeId {
    let meridian = LoopProgram::from_recorded(&meridian.program).expect("a recording lifts");
    let profile = profile(doc, vec![meridian], tol);
    let zero = Formula::zero(Dimension::Length);
    insert(
        doc,
        Node::Revolve {
            profile: profile.into(),
            axis: Pose2Def::moved(
                SketchAxis::Y,
                [zero.clone(), zero],
                Formula::zero(Dimension::Angle),
            )
            .into(),
            angle: ang(TAU),
        },
        tol,
    )
}

/// The pieces of the meridian that `revolve` turns, which its walls and
/// rims are named by.
pub fn pieces_of(doc: &Doc<ProfileProgram>, revolve: RecipeNodeId, tol: Tol) -> ProfilePieces {
    let Some(Node::Revolve { profile, .. }) = doc.node(revolve) else {
        panic!("node {} is a revolve", revolve.0);
    };
    let Some(Node::Profile(program)) = doc.operation_of(*profile).and_then(|p| doc.node(p)) else {
        panic!("a revolve's operand is a profile");
    };
    program
        .pieces(&doc.var_env::<f64>(), tol)
        .expect("the meridian replays")
}

/// The name of the pot's mouth.
pub fn mouth(doc: &Doc<ProfileProgram>, solid_pot: RecipeNodeId, tol: Tol) -> StableName {
    let piece = pieces_of(doc, solid_pot, tol)
        .edge(0, MOUTH)
        .expect("the meridian's mouth");
    band(solid_pot, piece)
}

/// The name of the lid's rim at `vertex` of its meridian.
pub fn lid_rim(
    doc: &Doc<ProfileProgram>,
    sharp_lid: RecipeNodeId,
    vertex: usize,
    tol: Tol,
) -> StableName {
    let piece = pieces_of(doc, sharp_lid, tol)
        .vertex(0, vertex)
        .expect("the meridian's vertex");
    band_rim(sharp_lid, piece)
}

/// **The spout, on its own axes**: a loft through annuli standing square
/// to a circular arc, which leaves the first section along its `z` and
/// bends toward its `y`.
///
/// Section `i` is the first one turned `i/6` of `spout_bend` about the
/// arc's centre, which lies `spout_radius` up the first section's `y`:
/// slide the centre to the origin, spin, and slide back. So an edit of
/// `spout_bend` runs the spout further round the same arc, and makes it
/// longer.
//
// GAP (work/doctail/a-formula-divides-by-a-plain-number-only.md): a spout
// of one length however it bends has the radius `spout_length` over
// `spout_bend`, which no formula says, so the radius is the variable.
pub fn spout_loft(doc: &mut Doc<ProfileProgram>, tol: Tol) -> RecipeNodeId {
    for (name, dim, value) in SPOUT_VARS {
        let declare = DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::Free(FreeVar::continuous(dim, value)),
        };
        *doc = apply(doc, &declare, tol)
            .expect("the spout's variables declare")
            .doc;
    }
    let annulus = |doc: &mut Doc<ProfileProgram>, i: u32| {
        let t = f64::from(i) / f64::from(SPOUT_STEPS);
        let outer = SPOUT_R1.mul_add(t, SPOUT_R0 * (1.0 - t));
        let loops = [outer, outer * SPOUT_BORE]
            .map(|r| LoopProgram::circle(0.0, 0.0, r).expect("a finite radius"));
        profile(doc, loops.into(), tol)
    };
    let slide = |by| StationMove::Slide {
        along: Axis3::Y,
        by: over_spout_vars(by),
    };
    let first = annulus(doc, 0);
    let then = (1..=SPOUT_STEPS)
        .map(|i| LoftSection {
            id: None,
            profile: annulus(doc, i).into(),
            station: vec![
                slide("-spout_radius"),
                StationMove::Spin {
                    about: Axis3::X,
                    by: over_spout_vars(&format!("-spout_bend * {i}/{SPOUT_STEPS}")),
                },
                slide("spout_radius"),
            ],
        })
        .collect();
    insert(
        doc,
        Node::Loft {
            first: first.into(),
            then,
            points: Default::default(),
            matching: LoftMatch::InOrder,
            v_degree: Formula::count(3),
            first_id: None,
        },
        tol,
    )
}

/// The spout's place on the pot: its bend turned into the pot's `xy`,
/// its root's direction turned from the pot's `y` onto [`SPOUT_DIR`],
/// and its root slid to [`SPOUT_ROOT`].
fn spout_place() -> Vec<(Coord<Operand>, Formula)> {
    let mut place = vec![
        (Coord::spin(TargetAxis::X), crate::world::turn(4, true)),
        (Coord::spin(TargetAxis::Y), crate::world::turn(4, true)),
        (
            Coord::spin(TargetAxis::Z),
            ang((-SPOUT_DIR.x).atan2(SPOUT_DIR.y)),
        ),
    ];
    place.extend(crate::world::slides([
        SPOUT_ROOT.x,
        SPOUT_ROOT.y,
        SPOUT_ROOT.z,
    ]));
    place
}

pub fn build_doc(tol: Tol) -> Recipe {
    let mut doc: Doc<ProfileProgram> = Doc::empty_derived("teapot", tol);

    let solid_pot = revolved(&mut doc, &pot_meridian(tol), tol);
    let open = Opening::of([mouth(&doc, solid_pot, tol)], OpeningMode::Flat);
    let pot = insert(
        &mut doc,
        Node::shell(Operand::output(solid_pot, 0), len(WALL), Some(open)),
        tol,
    );

    let sharp_lid = revolved(&mut doc, &lid_meridian(tol), tol);
    let rims = LID_RIMS.map(|v| lid_rim(&doc, sharp_lid, v, tol)).to_vec();
    let lid = insert(
        &mut doc,
        Node::fillet(Operand::output(sharp_lid, 0), len(ROLL), rims),
        tol,
    );

    let spout_loft = spout_loft(&mut doc, tol);
    let against_the_pot = |doc: &Doc<ProfileProgram>, body, place| {
        crate::world::against(doc, Operand::output(solid_pot, 0), body, place, tol)
    };
    let placed = against_the_pot(&doc, spout_loft, spout_place());
    let (mut doc, spout) = (placed.doc, placed.placement);

    let half = FRAC_PI_2 + HANDLE_OVER;
    let tube = insert(
        &mut doc,
        Node::Tube {
            major_radius: len(HANDLE_R),
            window: TubeWindow::Arc {
                t0: ang(-half),
                t1: ang(half),
            },
            minor_radius: len(HANDLE_TUBE),
        },
        tol,
    );
    let placed = against_the_pot(&doc, tube, crate::world::slides(HANDLE_C));
    let (mut doc, handle) = (placed.doc, placed.placement);

    let teapot = insert(
        &mut doc,
        Node::Union {
            members: Bodies::spelled(vec![pot.into(), spout.into(), handle.into()]),
        },
        tol,
    );

    Recipe {
        doc,
        solid_pot,
        pot,
        sharp_lid,
        lid,
        spout_loft,
        spout,
        handle,
        teapot,
    }
}

/// This scene's recipe, as a document the GUI can open: the teapot and
/// its lid, each placed in the world where it stands.
pub fn gallery_document(tol: Tol) -> Doc<ProfileProgram> {
    let r = build_doc(tol);
    let teapot = crate::world::place_in_world(&r.doc, r.teapot, tol);
    let lid = crate::world::place_in_world(&teapot.doc, r.lid, tol);
    let product = [teapot.placement, lid.placement].map(Operand::Node);
    crate::world::set_product(&lid.doc, &product, tol)
}

pub fn eval(doc: &Doc<ProfileProgram>, tol: Tol) -> Evaluation<f64> {
    evaluate::<f64>(doc, None, &CancelToken::new(), &EvalOptions::default(), tol)
        .expect("nothing stops the run")
}

/// The body `node` evaluated to, in its space, and the contacts it holds.
fn finished_at(
    ev: &Evaluation<f64>,
    node: RecipeNodeId,
    tol: Tol,
) -> (AtRestBody<f64>, ContactRecords) {
    let value = ev
        .value(node)
        .unwrap_or_else(|| panic!("node {} refuses: {:?}", node.0, ev.node_error(node)));
    match value.payload.one_body() {
        Some(Some(b)) => (
            crate::world::in_its_space(b, tol).at_f64().clone(),
            b.holding().records().clone(),
        ),
        _ => panic!("expected a body, got {:?}", value.payload),
    }
}

/// The body `node` evaluated to, in its space.
pub fn body_at(ev: &Evaluation<f64>, node: RecipeNodeId, tol: Tol) -> AtRestBody<f64> {
    finished_at(ev, node, tol).0
}

/// The scene's document, evaluated.
pub fn evaluated(tol: Tol) -> (Recipe, Evaluation<f64>) {
    let r = build_doc(tol);
    let ev = eval(&r.doc, tol);
    (r, ev)
}

pub fn stops(tol: Tol) -> Vec<TourStop> {
    let (r, ev) = evaluated(tol);
    let (teapot, contacts) = finished_at(&ev, r.teapot, tol);
    // The spout's bore is closed by the pot's wall, so the handle's is
    // the one loop.
    assert_eq!(
        (teapot.solids().count(), euler_counts(&teapot).h()),
        (1, Ok(1)),
        "the pot, the spout and the handle are one solid of genus 1"
    );
    let lid = body_at(&ev, r.lid, tol);

    vec![TourStop {
        name: "teapot",
        caption: "The teapot, and its lid lifted off".to_string(),
        montage: true,
        story: "a pot with its spout and its handle, and its lid, from one document. The pot \
                is a revolved meridian hollowed by one shell and opened at its mouth; it is \
                drawn see-through, because no camera sees a cavity through an opaque wall. \
                The spout is a loft that bends, tapers and thins, the handle a bent tube \
                with its roots set into the wall, and one union joins all three. The lid is \
                drawn lifted: an exploded view, and no mate",
        ops: "Profile -> Revolve -> Shell(the mouth) for the pot; Profile x7 -> Loft \
              for the spout and Tube for the handle, each placed against the pot; \
              Union(pot, spout, handle). Profile -> Revolve -> Fillet(three rims) \
              for the lid",
        delta: DELTA,
        note: Some(format!(
            "the wall is {} mm thick, and the spout bends {} degrees: one variable of the \
             document, `spout_bend`. The joined teapot is one solid of {} faces",
            WALL * 1e3,
            SPOUT_BEND.to_degrees(),
            teapot.faces().count(),
        )),
        // The spout, the handle and the pot's axis all lie in the world's
        // z = 0 plane, so a camera near -z sees a teapot's silhouette.
        // Ten degrees off it, and 22 up, the rims read as ellipses and
        // the lid's lift is still a gap.
        view: View {
            elev: 22.0,
            azim: -100.0,
            up: 'y',
        },
        bodies: vec![
            SceneBody::seamed(
                "teapotvessel",
                [0.72, 0.70, 0.66],
                teapot.into_body(),
                contacts,
            )
            .transparent(45)
            .named(&ev, r.teapot)
            .of_node(&ev, r.teapot, tol),
            SceneBody::plain("teapotlid", [0.58, 0.64, 0.72], lid.into_body())
                .named(&ev, r.lid)
                .of_node(&ev, r.lid, tol),
        ],
    }]
}
