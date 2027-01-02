//! **The two-hole plate's DOCUMENT** — ERROR-DESIGN's worked example,
//! authored once and read by two cells.
//!
//! It lives here rather than inside either cell because the two are
//! about the same part and must stay about the same part:
//! [`crate::tolerance`] runs the certified and advisory lanes over it
//! and narrates the numbers, and [`crate::mcplate`] draws the
//! population the advisory lane averages over. A second transcription
//! of the plate would let the picture and the report drift into being
//! about two different studies, which is the one failure a density
//! picture cannot survive.
//!
//! **The study's document does not cut its holes**: the web is read
//! off the holes' own walls (each hole placed on the blank), and the document places the
//! blank, so its product is a slab with no holes. A user would write
//! the holes one of two natural ways, and both stop short of the
//! study:
//!
//! - **cut**: the blank minus the two hole extrudes, [`cut_plate`].
//!   It certifies over a wide move of the spacing with the radii held,
//!   which is how [`crate::tolerance`] asks how far a hole may move,
//!   and no leaf of the study. What holds it back looks to be the two
//!   bores' radii, equal as drawn: the build records that they are, and
//!   with one drawn smaller the study certifies. Why it compares them
//!   was not traced
//!   (`work/tally/a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound.md`).
//!   It places the cut part, which is its product;
//! - **sketched**: one extrude of a profile with the two circles as
//!   inner loops. No boolean, so no tie: it certifies whole boxes up to
//!   `1e-2` of the study, and 0 of 512 leaves over the real study
//!   (`work/profile/inner-loop-circles-bound-the-plate-study-at-arc-span.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::error::Error;

use pncad::document::{
    AssertionRelation, Claim, Dimension, Distribution, DocumentId, EditError, Formula, FreeVar,
    LoopProgram, MeasurePrimitive, Node, ProfileDoc, ProfileProgram, RecipeNodeId, Recording,
    SitedRef, VarDecl, VarId, VarName,
};
use pncad::geom_core::Tol;
use pncad::select::{
    EntityKind, GeomPred, NamePat, SegPat, SegTag, Selector, SurfaceKindSet, select_where,
};

use crate::world::{evaluated, prism, product_in_world, seat};

/// The plate's length along the line of the holes, in metres (8 mm).
pub const PLATE_LENGTH: f64 = 8.0e-3;
/// The plate's thickness, in metres (1 mm).
const THICKNESS: f64 = 1.0e-3;
/// The nominal hole spacing, in metres (3.1 mm).
pub const SPACING: f64 = 3.1e-3;
/// The nominal hole radius, in metres (1.25 mm).
pub const RADIUS: f64 = 1.25e-3;
/// The nominal web: `SPACING − 2·RADIUS` = 0.6 mm.
pub const WEB: f64 = SPACING - 2.0 * RADIUS;

/// The study the machinist writes down: ±0.05 mm on each hole's centre, so
/// ±0.1 mm on the spacing…
pub const CENTRE_HALF_WIDTH: f64 = 5.0e-5;
/// …σ = 0.01 mm on each radius…
pub const RADIUS_SIGMA: f64 = 1.0e-5;
/// …and the web asserted at least 0.1 mm under its nominal.
pub const WEB_BOUND: f64 = WEB - 1.0e-4;

/// How far each radius reaches in the analyzed box: ±3σ, the default
/// [`pncad::analysis::AnalysisPolicy`]'s quantile of a normal.
pub const RADIUS_REACH: f64 = 3.0 * RADIUS_SIGMA;
/// How far the web can fall below its nominal over the whole study: the
/// two centres close in by [`CENTRE_HALF_WIDTH`] each, and each radius
/// takes its own reach.
pub const WEB_SWING: f64 = 2.0 * CENTRE_HALF_WIDTH + 2.0 * RADIUS_REACH;

/// **The widest box of this plate that certifies whole, as a fraction
/// of the real study**: 0.625, where the box's worst corner stands
/// exactly on the web's floor.
///
/// Derived, because the plate certifies up to its real change and no
/// less: the web is affine in the three sizes, so over the fraction `s`
/// its least value is `WEB − s·WEB_SWING`, and past `WEB_BOUND` the
/// requirement fails at a corner. [`crate::tolerance`] drives both
/// sides of it.
pub const CERTIFIABLE_FRACTION: f64 = (WEB - WEB_BOUND) / WEB_SWING;

/// The web over that box, its least and its greatest, in metres. The
/// density sheet prints them, and [`crate::tolerance`] holds them to the
/// certified leaf.
pub fn certified_web() -> (f64, f64) {
    let swing = CERTIFIABLE_FRACTION * WEB_SWING;
    (WEB - swing, WEB + swing)
}

pub fn len(v: f64) -> Formula {
    Formula::literal(v, Dimension::Length).expect("finite length")
}

/// The plate, its two holes, the web measure and the assertion — the
/// worked example, as one of [`plate`] (the study's document, holes
/// left as extrudes) or [`cut_plate`] (the holes cut).
///
/// The two tolerances are passed separately rather than scaled from
/// one number: their RATIO is what decides whether the RSS and the
/// certified worst case disagree, so it is a modelling choice and not a
/// scale.
pub struct Plate {
    /// The document itself.
    pub doc: ProfileDoc,
    /// The web, `distance(wall_a, wall_b) − r_a − r_b`: the variable
    /// the assertion reads, defined over the distance measure's output
    /// and the two radii.
    pub web: VarId,
    /// The `Assertion` over it. Read by [`crate::tolerance`].
    pub assertion: RecipeNodeId,
    /// The two holes placed on the blank, in the order their centres run along
    /// `−x` then `+x`. Carried because a cell that DRAWS the study
    /// needs the built bodies and not only the summary over them.
    pub holes: [RecipeNodeId; 2],
}

/// **The real study**: the plate the machinist's numbers describe —
/// the one that [`crate::tolerance`] analyzes, [`crate::mcplate`] draws,
/// and the gallery writes.
pub fn real_study(tol: Tol) -> Plate {
    plate(CENTRE_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol)
}

/// The real study's document, as the GUI opens it.
pub fn gallery_document(tol: Tol) -> ProfileDoc {
    real_study(tol).doc
}

/// The study's document: the blank and the two hole extrudes, the web
/// read off the holes' own walls.
pub fn plate(centre_half_width: f64, radius_sigma: f64, bound: f64, tol: Tol) -> Plate {
    scene_doc(centre_half_width, radius_sigma, bound, false, tol)
}

/// **The plate with its holes cut**, one of its two natural spellings
/// (the other, inner-loop circles in one extrude, is the module doc's):
/// the holes subtracted from the blank by two `Boolean(Subtract)`s, and
/// the web read off the cut part's bore walls. Not the study's
/// document: the certified drive certifies its box at `1e-9` of the
/// study, with the study's web (pinned in [`crate::tolerance`]), but no
/// leaf of the real study
/// (`work/tally/a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound.md`). It places the cut part, and the
/// web measure reading that part does not keep it out of the product
/// (pinned in [`crate::gallery`]).
pub fn cut_plate(centre_half_width: f64, radius_sigma: f64, bound: f64, tol: Tol) -> Plate {
    scene_doc(centre_half_width, radius_sigma, bound, true, tol)
}

/// The document [`build_doc`] writes.
fn scene_doc(centre_half_width: f64, radius_sigma: f64, bound: f64, cut: bool, tol: Tol) -> Plate {
    build_doc(centre_half_width, radius_sigma, bound, cut, tol)
        .unwrap_or_else(|err| panic!("the plate's document is refused: {err}"))
}

fn build_doc(
    centre_half_width: f64,
    radius_sigma: f64,
    bound: f64,
    cut: bool,
    tol: Tol,
) -> Result<Plate, Box<dyn Error>> {
    let empty = ProfileDoc::empty(DocumentId::derive("pncad-demo-tolerance"), tol);
    let mut rec = Recording::start(&empty, tol);
    let mut size = |name: &'static str, value: f64, distribution: Distribution| {
        let size = FreeVar::continuous_with(Dimension::Length, value, distribution);
        let id = rec.declare(VarName::from_static(name), VarDecl::Free(size))?;
        // GAP (work/pydoor/rust-document-authoring-has-no-profile-frame-or-insert-sugar.md):
        // a declared variable has to be told its dimension to be read.
        Ok::<_, EditError>(Formula::var(id, Dimension::Length))
    };
    // Each hole's centre stands half the spacing from the middle, and
    // the half carries a UNIFORM tolerance, the machinist's ±: the
    // spacing varies by twice it.
    let centre = Distribution::Uniform {
        lo: -centre_half_width,
        hi: centre_half_width,
    };
    let half_spacing = size("half_spacing", SPACING / 2.0, centre)?;
    // The two radii: INDEPENDENT normals. Independent because they are
    // two names (PL6), which is what makes the RSS's root-sum-square
    // differ from the worst case's linear sum.
    let radius = Distribution::Normal {
        sigma: radius_sigma,
    };
    let radius_a = size("hole_a_r", RADIUS, radius)?;
    let radius_b = size("hole_b_r", RADIUS, radius)?;

    // The plate itself is a literal rectangle: the study is about the
    // holes, and a parameter nothing measures would be noise in the
    // stackup's per-parameter table.
    let outline = LoopProgram::rectangle(0.0, 0.0, PLATE_LENGTH, 4.0e-3)?;
    let blank = prism(&mut rec, [outline], len(THICKNESS))?;

    // Each hole is its own construction, drawn about its own origin;
    // its copy placed on the blank's own frame is the hole in the
    // blank's space, which the cut and the measure read. A copy carries
    // its hole's names as they are, so the names a cut carries in are
    // the holes' own, minted at their extrudes.
    let drawn_a = hole(
        &mut rec,
        Formula::neg(half_spacing.clone())?,
        radius_a.clone(),
    )?;
    let drawn_b = hole(&mut rec, half_spacing, radius_b.clone())?;
    let hole_a = seat(&mut rec, drawn_a, blank, Vec::new())?.copy;
    let hole_b = seat(&mut rec, drawn_b, blank, Vec::new())?.copy;

    // Where each bore wall is read, and the name that picks it there.
    // The holes run the plate's full depth, so each hole's caps lie
    // flush on the blank's: the cut glues those continuations on their
    // decided zero (D10). On the cut part a hole's wall records the
    // `tool` read that its own cut took it through. A cut passes on the
    // names of the body that it cuts, so the second adds nothing to the
    // first hole's.
    let face = || NamePat::of_kind(EntityKind::Face);
    let from = |inner: NamePat| face().seg(SegPat::tag(SegTag::From).of([inner]));
    let (part, sites) = if cut {
        let mut subtract = |from: RecipeNodeId, tool: RecipeNodeId| {
            rec.insert(Node::Subtract {
                from: from.into(),
                tool: tool.into(),
            })
        };
        let drilled = subtract(blank, hole_a)?;
        let part = subtract(drilled, hole_b)?;
        (
            part,
            [
                (part, from(face().node(drawn_a))),
                (part, from(face().node(drawn_b))),
            ],
        )
    } else {
        (blank, [(hole_a, face()), (hole_b, face())])
    };
    product_in_world(&mut rec, part)?;

    // The wall names come from the SELECTION door, the way a user gets
    // them: evaluate what is built so far, then ask for each hole's
    // cylindrical face.
    let ev = evaluated(rec.doc(), tol);
    let params = rec.doc().var_env::<f64>();
    let wall = |(at, lineage): (RecipeNodeId, NamePat)| {
        let faces = select_where(
            &ev,
            at,
            &Selector::of(lineage),
            &[GeomPred::SurfaceKind(SurfaceKindSet::just(
                pncad::prelude::SurfaceKind::Cylinder,
            ))],
            &params,
            tol,
        )
        .expect("the surface-kind atom is exact");
        // A circle extrudes to two half walls of one cylinder, and the
        // measure reads its axis: either serves.
        let [half, _] = faces.as_slice() else {
            panic!("a hole's wall is two half cylinders: {faces:?}")
        };
        SitedRef::new(at, half.clone())
    };

    // web = distance(wall_a, wall_b) − r_a − r_b. The distance between
    // two parallel cylinder faces is their AXIS distance (the closed
    // form's own contract), so the subtraction of the radii is the
    // author's arithmetic and not a hidden convention.
    let [a, b] = sites.map(wall);
    let measured = rec.measure(&[MeasurePrimitive::Distance { a, b }])?;
    let web = Formula::sub(
        Formula::var(measured.outputs[0], Dimension::Length),
        Formula::add(radius_a, radius_b)?,
    )?;
    let web = rec.declare(VarName::from_static("web"), VarDecl::defined(web))?;
    let assertion = rec.insert(Node::Assertion(Claim::Value {
        value: Formula::var(web, Dimension::Length),
        bound: len(bound),
        relation: AssertionRelation::AtLeast,
    }))?;
    Ok(Plate {
        doc: rec.finish()?.doc,
        web,
        assertion,
        holes: [hole_a, hole_b],
    })
}

/// A hole through the plate's thickness, drawn on its own `xy`.
fn hole(
    rec: &mut Recording<'_, ProfileProgram>,
    centre: Formula,
    radius: Formula,
) -> Result<RecipeNodeId, EditError> {
    let circle = LoopProgram::Circle {
        centre: [centre, Formula::zero(Dimension::Length)],
        radius,
    };
    prism(rec, [circle], len(THICKNESS))
}
