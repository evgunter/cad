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

use pncad::document::{
    AssertionRelation, CancelToken, Dimension, Distribution, DocEdit, DocumentId, EvalOptions,
    Evaluation, Formula, FreeVar, LoopProgram, MeasurePrimitive, Node, ProfileDoc, ProfileProgram,
    RecipeNodeId, SitedRef, VarId, VarName, apply, evaluate,
};
use pncad::geom_core::Tol;
use pncad::prelude::AuthoredNode;
use pncad::select::{
    EntityKind, GeomPred, NamePat, SegPat, SegTag, Selector, SurfaceKindSet, select_where,
};

/// The plate's length along the line of the holes, in metres (8 mm).
pub const PLATE_LENGTH: f64 = 8.0e-3;
/// The nominal hole spacing, in metres (3.1 mm).
pub const SPACING: f64 = 3.1e-3;
/// The nominal hole radius, in metres (1.25 mm).
pub const RADIUS: f64 = 1.25e-3;
/// The nominal web: `SPACING − 2·RADIUS` = 0.6 mm.
pub const WEB: f64 = SPACING - 2.0 * RADIUS;

/// The study the machinist writes down: ±0.05 mm on the hole spacing…
pub const SPACING_HALF_WIDTH: f64 = 5.0e-5;
/// …σ = 0.01 mm on each radius…
pub const RADIUS_SIGMA: f64 = 1.0e-5;
/// …and the web asserted at least 0.1 mm under its nominal.
pub const WEB_BOUND: f64 = WEB - 1.0e-4;

/// How far each radius reaches in the analyzed box: ±3σ, the default
/// [`pncad::analysis::AnalysisPolicy`]'s quantile of a normal.
pub const RADIUS_REACH: f64 = 3.0 * RADIUS_SIGMA;
/// How far the web can fall below its nominal over the whole study: the
/// spacing's half-width moves each hole, and each radius takes its own
/// reach.
pub const WEB_SWING: f64 = 2.0 * SPACING_HALF_WIDTH + 2.0 * RADIUS_REACH;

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

fn param(n: &'static str) -> Formula {
    Formula::named(VarName::from_static(n), Dimension::Length)
}

fn insert(doc: &mut ProfileDoc, node: AuthoredNode, tol: Tol) -> RecipeNodeId {
    let applied = apply(
        doc,
        &DocEdit::InsertNode {
            node: Box::new(node),
            fresh: Vec::new(),
        },
        tol,
    )
    .expect("the insert applies");
    *doc = applied.doc;
    applied.record.minted.expect("an insert mints an id")
}

fn declare(
    doc: &mut ProfileDoc,
    n: &'static str,
    value: f64,
    distribution: Distribution,
    tol: Tol,
) {
    let applied = apply(
        doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static(n),
            def: pncad::document::VarDecl::Free(FreeVar::continuous_with(
                Dimension::Length,
                value,
                distribution,
            )),
        },
        tol,
    )
    .expect("the parameter applies");
    *doc = applied.doc;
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
/// the one [`crate::tolerance`]'s stop 1 analyzes, [`crate::mcplate`]
/// draws, and the gallery writes.
pub fn real_study(tol: Tol) -> Plate {
    plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol)
}

/// The real study's document, as the GUI opens it.
pub fn gallery_document(tol: Tol) -> ProfileDoc {
    real_study(tol).doc
}

/// The study's document: the blank and the two hole extrudes, the web
/// read off the holes' own walls.
pub fn plate(spacing_half_width: f64, radius_sigma: f64, bound: f64, tol: Tol) -> Plate {
    author(spacing_half_width, radius_sigma, bound, false, tol)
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
pub fn cut_plate(spacing_half_width: f64, radius_sigma: f64, bound: f64, tol: Tol) -> Plate {
    author(spacing_half_width, radius_sigma, bound, true, tol)
}

fn author(spacing_half_width: f64, radius_sigma: f64, bound: f64, cut: bool, tol: Tol) -> Plate {
    let mut doc = ProfileDoc::empty(DocumentId::derive("pncad-demo-tolerance"), tol);
    // The hole spacing: a UNIFORM tolerance, the machinist's ±.
    declare(
        &mut doc,
        "half_spacing",
        SPACING / 2.0,
        Distribution::Uniform {
            lo: -spacing_half_width,
            hi: spacing_half_width,
        },
        tol,
    );
    // The two radii: INDEPENDENT normals. Independent because they are
    // two names (PL6), which is what makes the RSS's root-sum-square
    // differ from the worst case's linear sum — the whole subject of
    // stop 2.
    for n in ["hole_a_r", "hole_b_r"] {
        declare(
            &mut doc,
            n,
            RADIUS,
            Distribution::Normal {
                sigma: radius_sigma,
            },
            tol,
        );
    }

    // The plate itself is a literal rectangle: the study is about the
    // holes, and a parameter nothing measures would be noise in the
    // stackup's per-parameter table.
    let plate_profile = insert(
        &mut doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::rectangle(0.0, 0.0, PLATE_LENGTH, 4.0e-3)
                    .expect("finite plate sides")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let blank = insert(
        &mut doc,
        Node::Extrude {
            profile: plate_profile.into(),
            distance: len(1.0e-3),
            slide: pncad::document::straight(),
        },
        tol,
    );

    let hole = |doc: &mut ProfileDoc, centre: Formula, radius: &'static str, tol| {
        let profile = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::Circle {
                        centre: [centre, Formula::zero(Dimension::Length)].into(),
                        radius: param(radius),
                    }
                    .into(),
                ],
                ids: Vec::new(),
                on: None,
            }),
            tol,
        );
        insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0e-3),
                slide: pncad::document::straight(),
            },
            tol,
        )
    };
    let hole_a = hole(
        &mut doc,
        Formula::neg(param("half_spacing")).expect("a length"),
        "hole_a_r",
        tol,
    );
    let hole_b = hole(&mut doc, param("half_spacing"), "hole_b_r", tol);
    // Each hole is its own construction, drawn about its own origin;
    // its copy placed on the blank's own frame is the hole in the
    // blank's space, which the cut and the measure read.
    let mut on_blank = |hole: RecipeNodeId| {
        let placed = crate::world::against(&doc, blank, hole, Vec::new(), tol);
        doc = placed.doc;
        placed.placement
    };
    // A copy carries its hole's names as they are, so the names a cut
    // carries in are the holes' own, minted at their extrudes.
    let (minted_a, minted_b) = (hole_a, hole_b);
    let (hole_a, hole_b) = (on_blank(hole_a), on_blank(hole_b));

    // The holes run the plate's full depth, so each hole's caps lie
    // flush on the blank's: the cut glues those continuations on their
    // decided zero (D10).
    let eval_here = |doc: &ProfileDoc| -> Evaluation<f64> {
        evaluate(doc, None, &CancelToken::new(), &EvalOptions::default(), tol)
            .expect("nothing stops the run")
    };
    let subtract = |doc: &mut ProfileDoc, a: RecipeNodeId, b: RecipeNodeId| {
        insert(
            doc,
            Node::Subtract {
                from: a.into(),
                tool: b.into(),
            },
            tol,
        )
    };
    // Where each bore wall is read, and the name that picks it there.
    // On the cut part a hole's wall records the `tool` read that its own
    // cut took it through. A cut passes on the names of the body that it
    // cuts, so the second adds nothing to the first hole's.
    let face = || NamePat::of_kind(EntityKind::Face);
    let from = |inner: NamePat| face().seg(SegPat::tag(SegTag::From).of([inner]));
    let (placed, sites) = if cut {
        let drilled = subtract(&mut doc, blank, hole_a);
        let part = subtract(&mut doc, drilled, hole_b);
        (
            part,
            [
                (part, from(face().node(minted_a))),
                (part, from(face().node(minted_b))),
            ],
        )
    } else {
        (blank, [(hole_a, face()), (hole_b, face())])
    };
    let placement = crate::world::place_in_world(&doc, placed, tol);
    doc = crate::world::set_product(
        &placement.doc,
        &[pncad::document::Operand::Node(placement.placement)],
        tol,
    );

    // The wall names come from the SELECTION door, the way a user gets
    // them: evaluate what is built so far, then ask for each hole's
    // cylindrical face.
    let ev = eval_here(&doc);
    let wall = |(at, lineage): (RecipeNodeId, NamePat)| {
        let mut faces = select_where(
            &ev,
            at,
            &Selector::of(lineage),
            &[GeomPred::SurfaceKind(SurfaceKindSet::just(
                pncad::prelude::SurfaceKind::Cylinder,
            ))],
            &doc.var_env::<f64>(),
            tol,
        )
        .expect("the surface-kind atom is exact");
        faces.sort();
        assert!(!faces.is_empty(), "each hole has a cylindrical wall");
        SitedRef::new(at, faces.remove(0))
    };

    // web = distance(wall_a, wall_b) − r_a − r_b. The distance between
    // two parallel cylinder faces is their AXIS distance (the closed
    // form's own contract), so the subtraction of the radii is the
    // author's arithmetic and not a hidden convention.
    // The two references are read BEFORE the insert borrows the
    // document mutably — the borrow checker's way of saying that a
    // measure's references are resolved against a document that
    // already exists, which is exactly the E3 contract.
    let [site_a, site_b] = sites;
    let primitive = MeasurePrimitive::Distance {
        a: wall(site_a),
        b: wall(site_b),
    };
    let measure = insert(&mut doc, Node::measure(&primitive), tol);
    let distance = doc.output(measure, 0).expect("a measure defines its value");
    let web = Formula::sub(
        Formula::var(distance, Dimension::Length),
        Formula::add(param("hole_a_r"), param("hole_b_r")).expect("Length + Length"),
    )
    .expect("Length − Length");
    let assertion = insert(
        &mut doc,
        Node::Assertion(pncad::document::Claim::Value {
            value: web,
            bound: len(bound),
            relation: AssertionRelation::AtLeast,
        }),
        tol,
    );
    let Some(Node::Assertion(pncad::document::Claim::Value { value: web, .. })) =
        doc.node(assertion)
    else {
        unreachable!("the assertion was inserted one line above")
    };
    let web = *web;
    Plate {
        doc,
        web,
        assertion,
        holes: [hole_a, hole_b],
    }
}
