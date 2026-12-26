//! **The duct adapter**: a square duct joined to a round pipe, hollow
//! and open at both ends, as ONE loft.
//!
//! Four sections, each an outline with its bore as a hole: the square
//! twice, the circle twice. So the loft makes the square collar that
//! meets the duct, the transition, and the round collar that meets the
//! pipe.
//!
//! **The match is `LoftMatch::Wrap`**: a square and a circle have no
//! vertices to pair, so points join where the two outlines face the same
//! way. Each side of the square then runs to one point of the circle, a
//! flat triangle, and each corner fans over a quarter of it, a piece of
//! a cone. That is how such a part is folded from sheet. The other match
//! between unlike sections, `LoftMatch::Struts`, has the author list
//! every seam, and is for a part whose seams have to be somewhere else.
//!
//! **The v-degree is 1**: each slab is ruled straight between its two
//! sections, which keeps the collars prisms, and a wall that comes to a
//! corner builds at no other degree.
//!
//! **Oracle** ([`transition`]): nothing of the loft's is read. Between
//! two convex sections in parallel planes `wrap` gives their convex hull,
//! whose slice at a fraction `t` of the height is the square shrunk by
//! `1 − t` and grown all round by `t·r`.
//!
//! **What the scene could not say**: the wall as `Node::Shell` of the
//! solid loft, which is what a person tries first ([`wall_probe`]). The
//! holes give the same open part with another wall. A bore 3 mm in from
//! the outline is 3 mm of wall in a section's plane. Square to the
//! surface it is 2.96 mm on the flat triangles, for their slope, and
//! 3.78 mm at the square end of the corner cones: there the bore's corner
//! is a mitre, which stands `√2` times 3 mm in along the diagonal.
//!
//! **The size** is a small port's, and partly for speed: the larger the
//! wrap, the slower it builds at the least ε
//! (`work/loftmatch/random-loft-row-runs-for-minutes-at-the-least-eps-in-one-foot-search.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use std::error::Error;

use pncad::document::{
    Axis3, Dimension, Doc, EditError, Formula, LoftMatch, LoftSection, LoopProgram, Node,
    NodeErrorKind, ProfileDoc, ProfileProgram, RecipeNodeId, Recording, StationMove,
};
use pncad::geom_brep::OffsetFitError;
use pncad::geom_brep::offset_meters::MeterError;
use pncad::geom_core::Tol;
use pncad::quantity::Length;
use pncad::select::{EntityKind, NamePat, SegPat, SegTag, Selector, select};
use pncad::topo::{ReplaceFaceError, Settle, ShellError, mass_properties};

use crate::world::{body_of, evaluated, with_product};
use crate::{SceneBody, TourStop, View};

/// The square duct's side, outside.
const SIDE: f64 = 0.1;
/// The pipe's radius, outside.
const RADIUS: f64 = 0.04;
/// The wall, measured in a section's plane.
const WALL: f64 = 0.003;
/// How far each collar runs.
const COLLAR: f64 = 0.02;
/// The transition's height.
const HEIGHT: f64 = 0.06;

fn len(v: f64) -> Formula {
    Formula::literal(v, Dimension::Length).expect("a length")
}

/// The adapter's loft through sections drawn by `square` and `round`,
/// each a list of loops: the outline, then its holes.
// GAP (work/pydoor/rust-document-authoring-has-no-profile-frame-or-insert-sugar.md):
// a profile of loops and a loft's sections are written out as structs,
// ids and all, where Python has `Node.profile` and `Node.loft`.
fn loft(
    rec: &mut Recording<'_, ProfileProgram>,
    square: Vec<LoopProgram<Formula>>,
    round: Vec<LoopProgram<Formula>>,
) -> Result<RecipeNodeId, EditError> {
    let mut profile = |loops: Vec<LoopProgram<Formula>>| {
        let drawn = ProfileProgram {
            loops: loops.into_iter().map(Into::into).collect(),
            ids: Vec::new(),
            on: None,
        };
        rec.insert(Node::Profile(drawn))
    };
    let (square, round) = (profile(square)?, profile(round)?);
    let at = |profile: RecipeNodeId, z: f64| LoftSection {
        profile: profile.into(),
        station: vec![StationMove::Slide {
            along: Axis3::Z,
            by: len(z),
        }],
        id: None,
    };
    rec.insert(Node::Loft {
        first: square.into(),
        first_id: None,
        then: vec![
            at(square, COLLAR),
            at(round, COLLAR + HEIGHT),
            at(round, COLLAR + HEIGHT + COLLAR),
        ],
        matching: LoftMatch::Wrap,
        v_degree: Formula::count(1),
    })
}

fn square(side: f64) -> LoopProgram<Formula> {
    LoopProgram::rectangle(0.0, 0.0, side, side).expect("a finite square")
}

fn circle(radius: f64) -> LoopProgram<Formula> {
    LoopProgram::circle(0.0, 0.0, radius).expect("a finite circle")
}

/// The adapter's recipe, and its loft.
fn scene_doc(tol: Tol) -> (ProfileDoc, RecipeNodeId) {
    build_doc(tol).unwrap_or_else(|err| panic!("the adapter's document is refused: {err}"))
}

fn build_doc(tol: Tol) -> Result<(ProfileDoc, RecipeNodeId), Box<dyn Error>> {
    let empty = Doc::empty_derived("duct_adapter", tol);
    let mut rec = Recording::start(&empty, tol);
    let adapter = loft(
        &mut rec,
        vec![square(SIDE), square(SIDE - 2.0 * WALL)],
        vec![circle(RADIUS), circle(RADIUS - WALL)],
    )?;
    Ok((rec.finish()?.doc, adapter))
}

/// This scene's recipe, as a document the GUI can open: the adapter,
/// placed in the world.
pub fn gallery_document(tol: Tol) -> ProfileDoc {
    let (doc, adapter) = scene_doc(tol);
    with_product(&doc, adapter, tol)
}

/// The volume between a square of side `a` and a circle of radius `r`, a
/// height `h` apart. At a fraction `t` of the height the slice is a
/// square of side `(1 − t)a` grown all round by `tr`, whose area is
/// `(1 − t)²a² + 4(1 − t)a·tr + πt²r²`, so its mean over `t` is
/// `(a² + 2ar + πr²)/3`.
fn transition(a: f64, r: f64, h: f64) -> f64 {
    h * (a * a + 2.0 * a * r + PI * r * r) / 3.0
}

/// The adapter filled in, `a` across its square and `r` its radius: the
/// two collars, prisms both, and the [`transition`] between them.
fn filled(a: f64, r: f64) -> f64 {
    COLLAR * (a * a + PI * r * r) + transition(a, r, HEIGHT)
}

/// The solid adapter's recipe with its shell, open at both ends.
fn shelled_doc(tol: Tol) -> Result<(ProfileDoc, RecipeNodeId), Box<dyn Error>> {
    let empty = Doc::empty_derived("duct_adapter_shelled", tol);
    let mut rec = Recording::start(&empty, tol);
    let solid = loft(&mut rec, vec![square(SIDE)], vec![circle(RADIUS)])?;
    let ends = Selector::of(NamePat::of_kind(EntityKind::Face).seg(SegPat::tag(SegTag::Cap)));
    let ends = select(&evaluated(rec.doc(), tol), solid, &ends);
    assert_eq!(ends.len(), 2, "a loft has two caps; got {ends:?}");
    let shelled = rec.insert(Node::shell(solid, len(WALL), ends))?;
    Ok((rec.finish()?.doc, shelled))
}

/// **Wall 1**: the solid adapter hollowed by `Node::Shell`, open at both
/// ends, attempted and pinned by its refusal. The tour's suite runs it
/// (`tests/adapter.rs`) and not the walk: at the least ε it takes 15 s
/// (`work/loftmatch/random-loft-row-runs-for-minutes-at-the-least-eps-in-one-foot-search.md`).
// GAP (work/shell/offset-derive-meets-an-undefined-normal-at-a-collapsed-side.md):
// the shell moves a wall along its normal, and a wall that runs to a
// point, as each of the transition's does, has none there.
pub fn wall_probe(tol: Tol) {
    let (doc, shelled) = shelled_doc(tol)
        .unwrap_or_else(|err| panic!("the shelled adapter's document is refused: {err}"));
    let ev = evaluated(&doc, tol);
    let outcome = match (ev.value(shelled), ev.node_error(shelled)) {
        (Some(_), _) => Ok(()),
        (None, Some(refused)) => Err(&refused.kind),
        (None, None) => panic!("the shell neither evaluated nor refused"),
    };
    crate::walls::wall(
        "duct_adapter",
        1,
        "the solid adapter shelled, both ends open",
        outcome,
        |e| {
            let NodeErrorKind::Shell(e) = e else {
                return false;
            };
            let ShellError::Face { error, .. } = &**e else {
                return false;
            };
            matches!(
                **error,
                ReplaceFaceError::Fit {
                    error: OffsetFitError::Meter(MeterError::NormalFloor { .. }),
                    ..
                }
            )
        },
        "write the wall as the shell of the solid loft",
    );
}

/// The adapter's stop.
pub fn stop(tol: Tol) -> TourStop {
    let (doc, adapter) = scene_doc(tol);
    let ev = evaluated(&doc, tol);
    let body = body_of(&ev, adapter, tol);

    // Read to a mean 10 nm over the walls, or to ε where that is coarser,
    // so the enclosure is some 3e-6 of the part at the default ε.
    let want = filled(SIDE, RADIUS) - filled(SIDE - 2.0 * WALL, RADIUS - WALL);
    let finest = Length::from_meters(tol.eps().max(1e-8));
    let got = mass_properties(
        &crate::booleans::at_rest(&body, tol),
        tol,
        Settle::Resolution(finest).within(crate::BUDGET),
    )
    .expect("the adapter has a volume")
    .enclosure;
    assert!(
        got.volume_pad <= finest.meters() * got.surface_area
            && (got.volume - want).abs() <= got.volume_pad,
        "the adapter's V = {} ± {} does not hold the derived {want}, or is read too wide to say",
        got.volume,
        got.volume_pad
    );

    TourStop {
        name: "duct_adapter",
        caption: "duct_adapter (square to round, one loft)".to_string(),
        montage: true,
        story: "a 100 mm square duct joined to an 80 mm round pipe: a square collar, a transition \
                and a round collar, open at both ends, all ONE loft through four sections. Each \
                section carries the bore as its hole, 3 mm in from the outline, so the wall is \
                3 mm in a section's plane and not quite that square to a sloping surface. A square \
                and a circle have no vertices to pair, so the loft WRAPS them: points join where \
                the outlines face the same way, which makes each side of the square a flat \
                triangle and each corner a piece of a cone, as such a part is folded from sheet",
        ops: "a document: two Node::Profile (square + square hole, circle + circle hole) -> \
              Node::Loft(square, square, circle, circle; LoftMatch::Wrap, v_degree 1)",
        // GAP (work/tesslane/a-wall-ruled-to-one-point-meshes-far-finer-than-its-certificate-needs.md,
        // work/tesslane/a-cone-and-a-spline-cylinder-keep-the-rows-a-cylinder-face-no-longer-lays.md):
        // 51,120 triangles at this deviation, most of them on flat walls and
        // cones, where a few hundred would do.
        delta: 5e-4,
        note: Some(format!(
            "V = {want:.6e} m^3, derived with nothing of the loft's: a square of side a wrapped \
             to a circle of radius r over a height h is h(a^2 + 2ar + pi r^2)/3, the two collars \
             are prisms, and the bore is the same part 3 mm in. Square to the surface the wall is \
             2.96 mm on the flat triangles and 3.78 mm at the square end of the corner cones, \
             where the bore's corner is a mitre"
        )),
        view: View {
            elev: 28.0,
            azim: -60.0,
            up: 'z',
        },
        bodies: vec![
            SceneBody::plain("duct_adapter", [0.62, 0.66, 0.70], body)
                .named(&ev, adapter)
                .of_node(&ev, adapter, tol),
        ],
    }
}
