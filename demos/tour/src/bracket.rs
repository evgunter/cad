//! **The bracket** — an L outline with one r = 0.5 tangent fillet at
//! its inner corner, extruded 0.75, as a recipe DOCUMENT.
//!
//! The outline is written once, in the PATHS algebra, and lifted into
//! a `Node::Profile` by [`LoopProgram::from_recorded`] — the seam
//! between the two authoring surfaces, and the spelling Python's
//! `Node.profile(outline)` takes. Profile, extrude, then the trim and
//! the break below (datum, split, chamfer): that is the document the
//! gallery writes, and the body the tour renders is its last node's
//! value.
//!
//! **Oracle**: `V = 0.75 · (5 + r²(1 − π/4))`. The L is two 1-wide
//! legs of length 3 sharing a unit square, area 5, and rounding the
//! reflex corner ADDS the region between the corner and the arc.
//!
//! # The wall: the leg ends, trimmed flush and broken by name
//!
//! What this part wants next is both leg ends trimmed flush to ONE
//! plane, `x + y = 2.75`, and the cut edges broken. In the document
//! that is three nodes: the plane itself, a [`Node::Datum`] set up in
//! the bracket's space by values on its axes, since it lies on no face
//! of the part; [`Node::Split`] along the datum's `xy`, whose `below`
//! output is the corner piece (the offcuts are `above`); and
//! [`Node::Chamfer`] reading that output, on its section chords.
//!
//! The split builds, and [`split_and_break`] asserts what it builds:
//! the halves partition the body (each offcut is a trapezoid prism of
//! area `(3 − 2.75) + 1/2`), and because the plane crosses BOTH legs
//! each cap face is crossed twice, so each of the corner piece's four
//! cap chords is named by its ends — `[SectionEdge, Fragment(Ends)]` —
//! and a selector reaches them by role path alone.
//!
//! The chamfer builds: each chord's band ends where it meets a side
//! wall of its leg, cut off in that wall's plane in a chord at 45° to
//! it, and the corner piece loses `4·(d²/2)·√2`, which the scene
//! asserts; the offcuts' chords chamfer the same way, each inside its
//! own solid. The fillet builds too, each band cut off in an arc of the
//! side wall's elliptic section of its cylinder, at `4·(1 − π/4)·r²·√2`
//! on either half. Both section faces' whole rims chamfer too, which
//! the scene asserts and renders. Each corner of a section face is a
//! turn, two of its three edges requested, whose dihedrals differ — a
//! right angle at the cap chord, 45° or 135° at the section edge on the
//! side wall — so one band's foot on the side wall's cap edge is
//! further, and that band runs past the mitre, cut off by the other's
//! face there: the overrun (`crates/sweep/README.md`, "Where a straight
//! band ends, and where it turns").
//!
//! The outline's decimal-via ancestor lives on as the large-K lint's
//! litmus fixture (`tools/k-lint/tests/litmus.rs`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, SQRT_2};
use std::error::Error;

use pncad::document::pose::{PoseRole, RoleRead};
use pncad::document::{Coord, Operand, Placed, Recording, TargetAxis, VarId};
use pncad::geom_core::Tol;
use pncad::prelude::{
    AuthoredNode, Dimension, Doc, EntityKind, Evaluation, Formula, LoopProgram, NamePat, Node,
    ProfileProgram, RecipeNodeId, SegPat, SegTag, Selector, SplitHalf, StableName, Start, p2,
    select, start,
};
use pncad::profile::ClosedLoop;
use pncad::topo::{Body, mass_properties};

use crate::world::{body_of, evaluated, prism, turn, with_product};
use crate::{SceneBody, TourStop, View};

/// The fillet's radius at the inner corner.
const R: f64 = 0.5;
/// The extrusion depth.
const DEPTH: f64 = 0.75;
/// The trim plane is `x + y = CUT`: past both fillet tangent points
/// (`x + y = 2.5`) and short of both leg ends (`x + y = 3`), so it
/// crosses each leg once and the fillet not at all.
const CUT: f64 = 2.75;
/// The setback the walls' blends ask for.
const SETBACK: f64 = 0.1;

fn len(v: f64) -> Formula {
    Formula::literal(v, Dimension::Length).expect("a length")
}
/// The outline, in the PATHS algebra.
///
/// `fillet` computes the tangent points `(1.5, 1)` and `(1, 1.5)` and
/// declares both joints tangent. The corner `(1, 1)` is never
/// authored: `toward` fixes each RAY exactly (an `.angle(PI)` would
/// carry `sin(PI) = 1.22e-16` into both trim vertices), and the
/// filleted side ends at its far vertex through `.to(p)`.
fn outline(tol: Tol) -> ClosedLoop<f64> {
    start(p2(0.0, 0.0))
        .line_to(p2(3.0, 0.0), tol)
        .expect("bracket base")
        .line_to(p2(3.0, 1.0), tol)
        .expect("bracket riser")
        .toward(-1.0, 0.0, tol)
        .expect("west, exactly")
        .fillet(R, tol)
        .expect("bracket fillet fits")
        .toward(0.0, 1.0, tol)
        .expect("north, exactly")
        .to(p2(1.0, 3.0), tol)
        .expect("the filleted side ends at its far vertex")
        .line_to(p2(0.0, 3.0), tol)
        .expect("bracket top")
        .line_to(Start, tol)
        .expect("bracket seam")
}

/// The bracket's recipe and its extrude node.
fn scene_doc(tol: Tol) -> (Doc<ProfileProgram>, RecipeNodeId) {
    build_doc(tol).unwrap_or_else(|err| panic!("the bracket's document is refused: {err}"))
}

fn build_doc(tol: Tol) -> Result<(Doc<ProfileProgram>, RecipeNodeId), Box<dyn Error>> {
    let empty = Doc::empty_derived("bracket", tol);
    let mut rec = Recording::start(&empty, tol);
    let outline = LoopProgram::from_recorded(&outline(tol).program)?;
    let body = prism(&mut rec, [outline], len(DEPTH))?;
    Ok((rec.finish()?.doc, body))
}

/// This scene's recipe, as a document the GUI can open: the bracket,
/// trimmed flush at `x + y = CUT`, its corner piece's four cap chords
/// chamfered by name, placed in the world.
pub fn gallery_document(tol: Tol) -> Doc<ProfileProgram> {
    let (doc, body) = scene_doc(tol);
    let trimmed = trimmed_and_broken(&doc, body, tol);
    with_product(&trimmed.doc, trimmed.chamfer, tol)
}

/// The trim and the break, as nodes over the bracket's extrude.
struct Trimmed {
    doc: Doc<ProfileProgram>,
    split: RecipeNodeId,
    chords: Vec<StableName>,
    chamfer: RecipeNodeId,
}

/// The split's `half` output.
fn half(split: RecipeNodeId, half: SplitHalf) -> Operand {
    Operand::output(split, half.port())
}

/// The cap chords of a half, each named by its two end vertices under
/// the cap face it lies in. Selected in the half's read: a name tells
/// apart only what its variable holds, so the half is the read's.
fn chord_selector() -> Selector {
    Selector::of(NamePat::of_kind(EntityKind::Edge).path(vec![
        SegPat::tag(SegTag::SectionEdge),
        SegPat::tag(SegTag::Fragment),
    ]))
}

/// The read of the split's `half`.
fn half_read(doc: &Doc<ProfileProgram>, split: RecipeNodeId, half: SplitHalf) -> VarId {
    doc.output(split, half.port())
        .expect("a split defines a port per half")
}

/// [`Node::Split`] along `x + y = CUT`, and [`Node::Chamfer`] on the
/// corner piece's four cap chords.
fn trimmed_and_broken(doc: &Doc<ProfileProgram>, body: RecipeNodeId, tol: Tol) -> Trimmed {
    build_trim(doc, body, tol).unwrap_or_else(|err| panic!("the bracket's trim is refused: {err}"))
}

fn build_trim(
    doc: &Doc<ProfileProgram>,
    body: RecipeNodeId,
    tol: Tol,
) -> Result<Trimmed, Box<dyn Error>> {
    let mut rec = Recording::start(doc, tol);
    // The plane `x + y = CUT`, set up as a datum in the bracket's space:
    // its `z` turned a quarter turn about `y` onto `+x` and an eighth
    // about `z` onto `x + y`, its origin slid `CUT` along `x`.
    let values = vec![
        (Coord::spin(TargetAxis::Y), turn(4, false)),
        (Coord::spin(TargetAxis::Z), turn(8, false)),
        (Coord::slide(TargetAxis::X), len(CUT)),
    ];
    let datum = rec.insert(Node::datum(body, Placed::unmated(values).bundle()))?;
    let tool = RoleRead::through(Operand::output(datum, 0), PoseRole::Xy);
    let split = rec.insert(Node::Split {
        target: body.into(),
        tool,
    })?;
    let chords = select(
        &evaluated(rec.doc(), tol),
        half_read(rec.doc(), split, SplitHalf::Below),
        &chord_selector(),
    )?;
    let corner = half(split, SplitHalf::Below);
    let chamfer = rec.insert(Node::chamfer(corner, len(SETBACK), chords.clone()))?;
    Ok(Trimmed {
        doc: rec.finish()?.doc,
        split,
        chords,
        chamfer,
    })
}

/// The split's `half`, read off its value at the half's port.
fn half_at(ev: &Evaluation<f64>, split: RecipeNodeId, half: SplitHalf) -> Body<f64> {
    ev.value(split)
        .expect("the split evaluated")
        .payload
        .output_body(u32::from(half.port()))
        .unwrap_or_else(|e| panic!("the {half:?} half holds material: {e}"))
        .body()
        .clone()
}

fn volume(body: &Body<f64>, tol: Tol) -> f64 {
    mass_properties(&crate::booleans::at_rest(body, tol), tol, crate::printed())
        .expect("certified mass properties")
        .enclosure
        .volume
}

/// The volume of what `node` makes, inserted into `doc`.
fn volume_with(doc: &Doc<ProfileProgram>, node: AuthoredNode, tol: Tol) -> f64 {
    let mut rec = Recording::start(doc, tol);
    let made = rec.insert(node).expect("the insert applies");
    volume(&body_of(&evaluated(rec.doc(), tol), made, tol), tol)
}

fn assert_volume(what: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() <= 1e-9 * want,
        "{what}: V = {got}, closed form {want}"
    );
}

/// The bracket, evaluated at the K-telemetry scalar: the same document
/// the tour renders.
#[cfg(feature = "probe")]
pub(crate) fn probe_body(tol: Tol) -> Body<pncad::geom_core::k_stats::Probe> {
    let (doc, body) = scene_doc(tol);
    let ev = pncad::document::evaluate::<pncad::geom_core::k_stats::Probe>(
        &doc,
        None,
        &pncad::document::CancelToken::new(),
        &pncad::document::EvalOptions::default(),
        tol,
    )
    .expect("nothing stops the run");
    body_of(&ev, body, tol)
}

/// The trim and the break: asserts what the split builds, the chamfer
/// of the corner piece's four cap chords, and of both section faces'
/// whole rims, at their closed forms; answers the sentence the stop's
/// note carries and the body it renders.
fn split_and_break(trimmed: &Trimmed, body: RecipeNodeId, tol: Tol) -> Broken {
    let Trimmed {
        doc,
        split,
        chords,
        chamfer,
    } = trimmed;
    let (split, chamfer) = (*split, *chamfer);
    // The offcuts are the split's other output, read for the walls.
    let (corner, offcuts) = (half(split, SplitHalf::Below), half(split, SplitHalf::Above));
    let ev = evaluated(doc, tol);

    // The halves partition the body: each offcut is a trapezoid of
    // parallel sides 3 − CUT and 4 − CUT across a unit-wide leg.
    let whole = volume(&body_of(&ev, body, tol), tol);
    let off = volume(&half_at(&ev, split, SplitHalf::Above), tol);
    let kept = volume(&half_at(&ev, split, SplitHalf::Below), tol);
    assert_volume("the offcuts", off, 2.0 * DEPTH * ((3.0 - CUT) + 0.5));
    assert_volume("the halves' sum", off + kept, whole);

    // A cap crossed twice: each chord is named by its two end
    // vertices, under the cap face it lies in.
    let edges = |path: Vec<SegPat>| Selector::of(NamePat::of_kind(EntityKind::Edge).path(path));
    assert_eq!(
        chords.len(),
        4,
        "two legs x two caps, each chord named by its ends: {chords:?}"
    );
    let mut rim = [
        chords.clone(),
        select(
            &ev,
            half_read(doc, split, SplitHalf::Below),
            &edges(vec![SegPat::tag(SegTag::SectionEdge)]),
        )
        .expect("a pattern that can match here"),
    ]
    .concat();
    rim.sort();
    assert_eq!(rim.len(), 8, "two section faces, four edges each: {rim:?}");
    let off_chords = select(
        &ev,
        half_read(doc, split, SplitHalf::Above),
        &chord_selector(),
    )
    .expect("a pattern that can match here");

    // Each chord's chamfer, ending on the leg's two parallel side walls
    // a unit apart, is a right-angle prism of section d²/2 that a 45°
    // chord crosses in √2 — exact while the strip stays short of the
    // fillet's tangent points, d·√2 < CUT − 2.5. Each end is cut off in
    // its side wall, oblique to the chord.
    let delta_v = 4.0 * SETBACK * SETBACK / 2.0 * SQRT_2;
    let broken = volume(&body_of(&ev, chamfer, tol), tol);
    assert_volume("the chamfered corner piece", broken, kept - delta_v);
    // The offcuts' chords likewise: two solids, each chord's band carved
    // inside its own and cut off at its leg's side walls.
    let off_chamfer = Node::chamfer(offcuts.clone(), len(SETBACK), off_chords.clone());
    let off_broken = volume_with(doc, off_chamfer, tol);
    assert_volume("the chamfered offcuts", off_broken, off - delta_v);

    // Filleted, each band's section is the region between a right
    // dihedral and its ball, over the same √2 between parallel walls;
    // each end is an arc of the wall's ellipse, `r / cos 45°` long.
    let delta_f = 4.0 * (1.0 - PI / 4.0) * SETBACK * SETBACK * SQRT_2;
    let fillet = Node::fillet(corner.clone(), len(SETBACK), chords.clone());
    let filleted = volume_with(doc, fillet, tol);
    assert_volume("the filleted corner piece", filleted, kept - delta_f);
    let off_fillet = Node::fillet(offcuts, len(SETBACK), off_chords);
    let off_filleted = volume_with(doc, off_fillet, tol);
    assert_volume("the filleted offcuts", off_filleted, off - delta_f);

    // Both section faces' whole rims: each corner of a section face is
    // a turn whose dihedrals differ — a right angle at the cap chord,
    // 45° or 135° at the section edge — so the band whose foot on the
    // side wall's cap edge is further runs past the mitre, cut off by
    // the other band's face there (the overrun).
    let mut rec = Recording::start(doc, tol);
    let rims = rec
        .insert(Node::chamfer(corner, len(SETBACK), rim))
        .expect("the rims' chamfer applies");
    let rims_doc = rec.finish().expect("its one edit applied").doc;
    let rimmed = volume(&body_of(&evaluated(&rims_doc, tol), rims, tol), tol);
    assert_volume(
        "the corner piece, both section faces' rims chamfered",
        rimmed,
        kept - 2.0 * rim_taken(SETBACK),
    );
    Broken {
        note: format!(
            "split at the datum plane x + y = {CUT}: offcuts V = {off:.6}, corner piece \
             V = {kept:.6}, sum = whole; its four cap chords, named by their ends, chamfer at \
             d = {SETBACK} to V = {broken:.6} (less 4·(d²/2)·√2), as the offcuts' do to \
             V = {off_broken:.6}; filleted at r = {SETBACK}, each band cut off in an elliptic \
             arc, they reach V = {filleted:.6} and {off_filleted:.6} (less 4·(1 − π/4)·r²·√2); \
             and both section faces' whole rims chamfer to V = {rimmed:.6}, each corner's far \
             band cut off past its mitre by the near band's side wall (the overrun)"
        ),
        doc: rims_doc,
        rims,
    }
}

/// **What chamfering one section face's whole rim at `d` takes from its
/// leg.** In the face's own frame — `u` across it from the side wall
/// `y = 0` (which meets it at 45°) toward `y = 1` (at 135°), `z` up, `w`
/// into the leg — the leg is `w ≥ 0`, `w ≤ u ≤ √2 + w`, `0 ≤ z ≤
/// DEPTH`, and the four chamfer planes, each through its edge's two
/// trimlines `d` in on either face, keep `z + w ≥ d`, `DEPTH − z + w ≥
/// d`, `u + (√2 − 1)·w ≥ d` and `√2 − u + (√2 + 1)·w ≥ d`. The cap
/// chords' planes read `z` alone and the section edges' `u` alone, so at
/// depth `w < d` the kept slice is a rectangle, `DEPTH − 2d + 2w` tall
/// and `√2 − 2d + 2√2·w` wide until both side planes leave the side
/// walls at `w = d/√2`, then `√2` wide; from `w = d` on nothing is
/// taken. The chamfer takes `∫₀ᵈ (DEPTH·√2 − slice) dw`. At each corner
/// the two planes' line is the mitre, and the far plane's trace on the
/// side wall past it is the overrun.
fn rim_taken(d: f64) -> f64 {
    let (p, q, t) = (DEPTH - 2.0 * d, SQRT_2 - 2.0 * d, d / SQRT_2);
    let narrow = p * q * t + (SQRT_2 * p + q) * t * t + 4.0 * SQRT_2 / 3.0 * t * t * t;
    let full = SQRT_2 * (p * (d - t) + d * d - t * t);
    DEPTH * SQRT_2 * d - narrow - full
}

/// The trim and the break's narration, and the corner piece with both
/// section faces' whole rims chamfered, which the stop renders.
struct Broken {
    note: String,
    doc: Doc<ProfileProgram>,
    rims: RecipeNodeId,
}

/// The bracket's stop: the document's corner piece, both section faces'
/// whole rims chamfered.
pub fn stop(tol: Tol) -> TourStop {
    let (doc, node) = scene_doc(tol);
    let ev = evaluated(&doc, tol);
    assert_volume(
        "the bracket",
        volume(&body_of(&ev, node, tol), tol),
        DEPTH * (5.0 + R * R * (1.0 - PI / 4.0)),
    );
    let trimmed = trimmed_and_broken(&doc, node, tol);
    let Broken { note, doc, rims } = split_and_break(&trimmed, node, tol);
    let ev = evaluated(&doc, tol);
    let body = body_of(&ev, rims, tol);
    TourStop {
        name: "bracket",
        caption: String::new(),
        montage: true,
        story: "L-bracket with a filleted inner corner (polyline + tangent arc profile), trimmed \
                flush and its cut edges chamfered",
        ops: "PATHS algebra (toward/fillet/far-end anchor) -> LoopProgram::from_recorded -> \
              Node::Profile -> Node::Extrude -> Node::Datum (the trim plane) -> Node::Split \
              -> Node::Chamfer",
        delta: 1e-2,
        note: Some(note),
        view: View {
            elev: 32.0,
            azim: -55.0,
            up: 'z',
        },
        bodies: vec![
            SceneBody::plain("bracket", [0.36, 0.56, 0.86], body)
                .named(&ev, rims)
                .of_node(&ev, rims, tol),
        ],
    }
}
