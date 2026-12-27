//! **The four-link chain's DOCUMENT** — an angular error at every
//! joint, authored once and read by both of its cells.
//!
//! It lives beside [`crate::plate`] and for the same reason: the
//! picture and the certified table must be about the same part.
//! [`crate::mcchain`] draws the population the advisory lane averages
//! over; [`crate::chaintol`] measures what the certified lane can say
//! about it. A second transcription of the chain would let the two
//! drift into being about two different studies.
//!
//! # The kinematics, and the door that expresses it
//!
//! Joint `k` carries a parameter `joint_k` at [`Dimension::Angle`],
//! and joint `k`'s error has to move links `k..n` — that is what
//! "down the chain" means. The document says so STRUCTURALLY: link 1
//! is a copy of the bar placed in the world, its spin `joint_1`; link
//! `k` is a copy placed against link `k-1`'s copy, its start cap mated
//! to the parent's, slid one link length along it and spun by
//! `joint_k`. So link `k`'s placement reads link `k-1`'s, the
//! sub-chain downstream of a joint is literally downstream of that
//! joint's placement, and nothing here transcribes a forward-kinematic
//! sum.
//!
//! A value is charted on the two bodies' own frames: a spin turns the
//! copy about its own origin, which is the bar's joint end, and a slide
//! moves that origin along the parent's own axes. That is exactly a
//! joint: "rotate by `joint_k` about the joint, then step one link
//! length along the parent".
//!
//! # What the chain is made of
//!
//! Four bars of one length and one section, and a PIN at every joint
//! plus one at the tip — the shape a real chain has, and the reason
//! the sheet can read a joint's position off a built body exactly:
//! a pin's `Surface::Cylinder` carries its centre, the way the
//! plate's holes do. The pins are separate extrudes rather than
//! bores, which is [`crate::plate`]'s own convention: the study is
//! about where the pins ARE, and a boolean between a bar and its pin
//! would add a subject the study does not have.
//!
//! The TARGET is a fixed pin at the chain's nominal tip — the mating
//! hole the last link has to reach. It carries no parameter, so it is
//! the datum the tip's position is measured against, and the measure
//! is the distance between the two pins' axes: a true-position error,
//! nominally zero, first order in every joint.
//!
//! # One joint, as it is made
//!
//! The study's links are bars, butted end to end, because it asks only
//! where the pins stand. [`joint`] is the part itself: a link plate with
//! a round end and a bore at each pin, and a pin standing through the
//! first bore. It claims that the pin clears the bore by
//! [`RUNNING_CLEARANCE`], and [`fit_narration`] asks that of the sizes as
//! drawn and of every size the shop may cut. The two are drawn on one
//! axis, so what is claimed is the RADIAL PLAY of the fit, and not that a
//! pin in service never touches: it leans to one side and does.
//!
//! # What was awkward to write, stated rather than smoothed over
//!
//! Per `memories/demo-purpose.md`, the awkwardness is the finding:
//!
//! 1. **There is no joint in the vocabulary.** A revolute joint is a
//!    copy placed against its parent's copy plus three values, and the
//!    spin's sense is the chart's: about the mated caps' outward
//!    normal `−z`, so a turn of `joint_k` about `+z` is written
//!    `−joint_k` — except at the base, where the "place part" gesture
//!    flips the start cap onto the world's `+z` and `joint_1` is written
//!    as it is.
//! 2. **The measure cannot reach the tip end face's centre.** The
//!    closed form that gives a CENTRE exactly is cylinder × cylinder
//!    (`eval::measure`'s `distance`, the axis distance); a planar end
//!    face arrives as a plane carrier, whose point-plane distance is
//!    the chain's REACH — second order in the joint errors, so it
//!    barely disperses — and the face's own corner vertices have no
//!    exact selector, only the DECIDED `GeomPred::PlaneDistance`,
//!    which would be re-decided on every one of 512 replays. Hence
//!    the pins: they make the quantity the study is about reachable
//!    through an exact door, and they are what a chain has anyway.
//! 3. **The selection door needs an evaluation mid-authoring** — the
//!    plate's note, unchanged: the document is evaluated once here,
//!    before the measure, purely to ask each pin for its cylindrical
//!    face's name.
//! 4. **Asking the census alone means switching the registry's other
//!    residents off by hand** ([`census`]): `ChecksConfig` has no
//!    one-resident spelling, and the full registry costs a replay per
//!    evaluation for rows this study does not read.
//! 5. **The clearance is claimed between two walls, not two bodies.**
//!    "The pin clears the link" is the natural sentence, and it holds as
//!    drawn. Over the shop's whole tolerances only the two walls answer,
//!    in one pair of cells: the bodies spend the pair budget and refuse
//!    (`work/clear/a-lower-bounds-box-dependent-refusal-gives-the-drive-no-cue.md`).
//! 6. **An extrude's wall has no name builder**, so [`joint`] spells the
//!    bore's as a `StableName` by hand, where a revolve's band has one
//!    (`work/borders/meridian-edge-has-no-minting-builder.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use pncad::analysis::{
    AnalysisPolicy, ClearanceMemo, ClearanceOutcome, DriveConfig, analyzed_box, assertion_at,
    clearances_at_nominal, drive,
};
use pncad::document::{
    AssertionRelation, CancelToken, ClearanceBounds, Coord, Dimension, Distribution, DocEdit,
    DocumentId, EvalOptions, Evaluation, Formula, FreeVar, LoopProgram, MeasurePrimitive, Node,
    Operand, ProfileDoc, ProfileProgram, RecipeNodeId, SitedRef, TargetAxis, VarName, apply,
    evaluate,
};
use pncad::geom::Surface;
use pncad::geom_core::Tol;
use pncad::prelude::{ArrivesTangent, AuthoredNode, StableName, p2, start};
use pncad::profile::End;
use pncad::select::{
    EntityKind, GeomPred, NamePat, RoleSeg, Selector, SurfaceKindSet, select_where,
};
use pncad::topo::{Body, SurfaceKey};

/// The nominal link length, in metres (12 mm) — one joint pin to the
/// next.
pub const LINK_LENGTH: f64 = 12.0e-3;
/// The bar's section height, in metres (3 mm).
pub const LINK_HEIGHT: f64 = 3.0e-3;
/// The bar's thickness, in metres (2 mm) — the extrude distance, and
/// the one dimension the sheet does not draw.
pub const LINK_THICKNESS: f64 = 2.0e-3;
/// The joint pin's radius, in metres (0.8 mm).
pub const PIN_RADIUS: f64 = 0.8e-3;

/// The joint pin's length, in metres (6 mm): it stands through the link,
/// proud on both sides, where the next links go.
pub const PIN_LENGTH: f64 = 3.0 * LINK_THICKNESS;
/// The link's bore radius, in metres (0.85 mm): a running fit on the
/// pin, 0.05 mm all round as drawn.
pub const BORE_RADIUS: f64 = 0.85e-3;
/// The shop's tolerance on each of the two radii: ±0.01 mm.
pub const RADIUS_TOLERANCE: f64 = 1.0e-5;
/// **The requirement on the fit: the pin clears its bore by at least
/// 0.03 mm**, the least radial play that lets it turn. It is all there
/// is with the bore at its smallest and the pin at its largest.
///
/// Radial play is read with the two axes on one line. A pin in service
/// leans to one side of its bore and touches it.
pub const RUNNING_CLEARANCE: f64 = 3.0e-5;

/// How many links the demo's chain has. Ev's request says "4ish"; the
/// certified table runs the same document at 1, 2, 3 and 4.
pub const LINKS: usize = 4;

/// **The study: σ = 0.01 rad (0.57°) on every joint, independently.**
///
/// ONE law at every joint, because the joints are one design of joint:
/// a study with four different σ would be about a chain someone built
/// out of four different parts, and the thing being shown — that the
/// SAME error, four times, disperses more and more — would be
/// confounded with it.
///
/// Normal rather than the machinist's uniform ±, which is what
/// [`crate::plate`]'s spacing carries. Two reasons, both about this
/// study rather than about taste. A joint's angular error is the sum
/// of many small independent ones (the pin's fit in each of the two
/// bores, the bores' own positions, the faces they were cut against),
/// so the normal is the honest shape and its accumulation law is the
/// one the picture is about: the lateral spread at pin `k` is
/// `L·σ·sqrt(Σ_{j<k} (k−j)²)`, which grows as `1 : 2.24 : 3.74 :
/// 5.48` over four links and is a prediction the sheet's own numbers
/// check. And the analyzed box of a normal is ±3σ, so a tail stays
/// OUTSIDE the box — the trade E11 names, which a uniform's box (the
/// whole support) would have quietly retired.
pub const JOINT_SIGMA: f64 = 1.0e-2;

/// **The requirement: the tip pin within 1 mm of the target.** A
/// true-position tolerance, the shape a real assembly drawing states
/// it in. Sized so the advisory lane says something: at [`JOINT_SIGMA`]
/// the tip's lateral σ is `L·σ·sqrt(30)` = 0.657 mm, so a 1 mm band is
/// neither always met nor never met.
pub const POSITION_BOUND: f64 = 1.0e-3;

/// **The certified enclosure of each joint pin's centre over the WHOLE
/// study** — `(half-width along the chain, half-width across it)`, in
/// metres, pin 1 (the base) first.
///
/// MEASURED by [`crate::chaintol`] over the analyzed box, `±3σ` at
/// every joint, in one leaf, and pinned there: the whole study
/// certifies at every link count, so this is not a narrowed box but the
/// study itself. It is the certified half of the picture Ev asked for,
/// drawn by [`crate::mcchain`] beside the advisory cloud, and named here
/// so a number a picture is built around is not a literal buried in the
/// drawing code; it is ungated because the sheet is drawn in a default
/// build.
///
/// **The across-the-chain half-widths run 1 : 3 : 6 : 10**, the lever
/// sum at pin `k`, `k(k−1)/2` — the WORST CASE, every joint at its own
/// extreme at once — while the advisory σ at the same pins runs
/// `1 : 2.24 : 3.74 : 5.48`, the quadrature sum. That gap between a
/// linear sum and a root-sum-square is E11's subject, and on this
/// document it is visible on the sheet. The enclosures are TIGHT, not
/// padded: pin 2's `3.599e-4` m is `L · sin 3σ` to the digits measured.
/// Along the chain they are microns: the sheet draws each side under
/// `mcchain`'s pixel floor AT that floor, centred on the pin, says in
/// its legend which sides are floored, and prints the true half-widths
/// in its table.
pub const CERTIFIED_PIN_BOX: [(f64, f64); LINKS + 1] = [
    (0.0, 0.0),
    (5.399512198630413e-6, 3.599432427966454e-4),
    (2.6992701871137587e-5, 1.0795058087348878e-3),
    (7.555916129959456e-5, 2.1580401500059846e-3),
    (1.6185420901621006e-4, 3.5945756733878806e-3),
];

/// **The pin's axis, read off the body the kernel built** — ONE rule,
/// used by every cell that reads a pin back.
///
/// The rule is not "the first cylindrical face" or "the last" or "and
/// they had better agree numerically": a pin extrude has exactly one
/// cylindrical SURFACE, and the seam may split it across more than one
/// face. So the faces are gathered by their surface KEY, the keys are
/// required to be one, and that surface's stored origin is the answer.
/// That is exact at every scalar — it compares arena keys, never
/// coordinates — which is what lets the density sheet (`f64`) and the
/// certified cell (`Sym<Interval>`) share it. Three spellings of this
/// used to sit in three modules, two of them with rules that would
/// have disagreed on a seam-split cylinder.
///
/// The face NAME the measure's reference is sited at is a different
/// question, answered by the selection door in [`chain`]: any face on
/// that cylinder names the same carrier, which is exactly what this
/// function's one-surface assertion establishes.
pub fn pin_axis<T: pncad::geom_core::Real>(body: &Body<T>) -> (T, T) {
    let mut found: Option<(SurfaceKey, (T, T))> = None;
    for (fk, face) in body.faces() {
        let Ok(Surface::Cylinder { frame, .. }) = body.face_surface(fk) else {
            continue;
        };
        let origin = frame.origin();
        match found {
            Some((key, _)) => assert_eq!(
                key, face.surface,
                "a pin extrude's cylindrical faces lie on ONE surface; two surface keys here \
                 means this body is not a pin"
            ),
            None => found = Some((face.surface, (origin.x, origin.y))),
        }
    }
    found.expect("a pin extrude has a cylindrical wall").1
}

/// **What the product's `⊔` census reports at one evaluation**, sorted
/// by what it is about ([`census`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JointCensus {
    /// The joints whose two bars the census found sharing material:
    /// joint `k` (2 to the link count; joint 1 is the base, which has no
    /// parent link) is here when bar `k − 1` and bar `k` overlap. An
    /// overlap the kernel decided but could not bound
    /// ([`pncad::document::Overlap::Unlocalized`]) is still an overlap,
    /// and counts.
    pub overlapping: std::collections::BTreeSet<usize>,
    /// Every other interference finding: each pin inside the bars it
    /// joins and the tip pin inside its target, which the document
    /// builds as separate solids on purpose (the module header's "What
    /// the chain is made of"; `tests/gallery.rs` pins their count at
    /// nominal).
    pub other_overlaps: usize,
    /// The findings where the census could not look
    /// ([`pncad::document::CheckEvidence::AtRest`]). Such a finding
    /// names the census it was taken over and not a pair of copies, so
    /// it cannot be put on a joint: while it is non-zero, a joint
    /// missing from [`Self::overlapping`] is undecided, not clear.
    pub could_not_look: usize,
}

/// **Every joint at `angles`** (joint 1 first, radians): the study's
/// document moved there by ordinary value edits, and evaluated.
pub fn bent(chain: &Chain, angles: &[f64], tol: Tol) -> (ProfileDoc, Evaluation<f64>) {
    assert_eq!(angles.len(), chain.bars.len(), "one angle per joint");
    let mut doc = chain.doc.clone();
    for (k, &angle) in (1..).zip(angles) {
        let var = doc
            .var_named(joint_name(k).as_str())
            .expect("every joint is declared");
        doc = apply(
            &doc,
            &DocEdit::SetVarValue {
                var: var.into(),
                value: pncad::document::FreeValue::Continuous(angle),
            },
            tol,
        )
        .expect("a joint moves to an angle")
        .doc;
    }
    let ev: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    )
    .expect("nothing stops the run");
    (doc, ev)
}

/// **The product's `⊔` census at one evaluation, read per joint.**
///
/// The census is the door that says two links interpenetrate. Adjacent
/// bars butt end to end, so at a straight joint they share a face and
/// no material, and at a bent one each bar's end corner is inside the
/// other's material. A clearance assertion cannot tell those two
/// apart: it reads the distance between the two point sets, which is
/// zero for both.
///
/// Only the at-rest resident runs (`run_checks`' other residents are
/// switched off one by one: there is no one-resident spelling). The
/// reason is cost: the unproven-coincidence resident replays the
/// document to prove its contact rows, on every one of the density
/// cell's draws, and answers a question this study does not ask.
pub fn census(chain: &Chain, doc: &ProfileDoc, ev: &Evaluation<f64>, tol: Tol) -> JointCensus {
    use pncad::document::{Advisory, CheckEvidence, ChecksConfig, Severity, Stop, run_checks};
    let census_only = ChecksConfig {
        connectedness: Advisory::Off,
        unproven_coincidence: Advisory::Off,
        unused: Advisory::Off,
        at_rest: Severity::Warn,
    };
    let report = run_checks(doc, ev, &census_only, &Stop::default(), tol)
        .unwrap_or_else(|e| panic!("the at-rest check runs: {}", e.spoken(doc)));
    let link = |copy: RecipeNodeId| chain.bars.iter().position(|&bar| bar == copy);
    let mut read = JointCensus {
        overlapping: std::collections::BTreeSet::new(),
        other_overlaps: 0,
        could_not_look: 0,
    };
    for finding in &report.findings {
        match &finding.evidence {
            CheckEvidence::Interference { finding } => {
                match (link(finding.a.node), link(finding.b.node)) {
                    // Links `i` and `i + 1` (0-based) meet at joint `i + 2`.
                    (Some(i), Some(j)) if i.abs_diff(j) == 1 => {
                        read.overlapping.insert(i.max(j) + 1);
                    }
                    (Some(i), Some(j)) => panic!(
                        "the census reports links {} and {} overlapping; they share no \
                         joint, and this reader has no row for links that fold back onto \
                         each other",
                        i + 1,
                        j + 1
                    ),
                    _ => read.other_overlaps += 1,
                }
            }
            CheckEvidence::AtRest { .. } => read.could_not_look += 1,
            _ => {}
        }
    }
    read
}

/// The parameter name of joint `k` (`k` is 1-based, joint 1 at the
/// base). One spelling, read by the document, the sheet and the
/// certified table alike.
pub fn joint_name(k: usize) -> VarName {
    VarName::new(format!("joint_{k}")).expect("joint_<k> is one identifier")
}

fn len(v: f64) -> Formula {
    Formula::literal(v, Dimension::Length).expect("finite length")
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
    name: VarName,
    dimension: Dimension,
    value: f64,
    distribution: Distribution,
    tol: Tol,
) {
    let applied = apply(
        doc,
        &DocEdit::DeclareVar {
            name,
            def: pncad::document::VarDecl::Free(FreeVar::continuous_with(
                dimension,
                value,
                distribution,
            )),
        },
        tol,
    )
    .expect("the parameter applies");
    *doc = applied.doc;
}

/// The chain, its pins, the target, the position measure and the
/// assertion — authored the way a user would.
pub struct Chain {
    /// The document itself.
    pub doc: ProfileDoc,
    /// The tip-position `Measure` node — `distance(tip pin, target)`.
    pub measure: RecipeNodeId,
    /// The `Assertion` over it. Read by [`crate::chaintol`].
    pub assertion: RecipeNodeId,
    /// The placed bars, base first. Carried because a cell that DRAWS
    /// the study needs the built bodies and not only the summary over
    /// them.
    pub bars: Vec<RecipeNodeId>,
    /// The placed joint pins, base first: `links + 1` of them, pin `k`
    /// at the base of link `k` and the last at the tip.
    pub pins: Vec<RecipeNodeId>,
}

/// **The study** at `links` links: [`JOINT_SIGMA`] on every joint and
/// [`POSITION_BOUND`] on the tip. At [`LINKS`] it is the chain
/// [`crate::mcchain`] replays and the gallery writes;
/// [`crate::chaintol`]'s table walks it from one link up.
pub fn study(links: usize, tol: Tol) -> Chain {
    chain(links, JOINT_SIGMA, POSITION_BOUND, tol)
}

/// **The study without its product**, which [`crate::chaintol`] drives: the
/// links, their pins, the target and the assertion between the last two. The
/// product joins solids that stand in one another, the pins in the bars and at
/// the nominal the target in the tip pin, so over a box that holds the nominal
/// it is not one shape (that module's header).
pub fn study_without_its_product(links: usize, tol: Tol) -> Chain {
    let mut chain = study(links, tol);
    chain.doc = crate::world::without_product(&chain.doc, tol);
    chain
}

/// The study's document at [`LINKS`] links, as the GUI opens it.
pub fn gallery_document(tol: Tol) -> ProfileDoc {
    study(LINKS, tol).doc
}

/// The chain document at `links` links, with `joint_sigma` on every
/// joint and `bound` on the tip's position.
///
/// `links` is a parameter of the AUTHOR, not of the document: the
/// certified table walks 1, 2, 3 and 4 links to watch a cost and a
/// refusal move, and a chain of `n` links is a different document
/// rather than the same one at a different value.
pub fn chain(links: usize, joint_sigma: f64, bound: f64, tol: Tol) -> Chain {
    assert!(links >= 1, "a chain has at least one link");
    let mut doc = ProfileDoc::empty(DocumentId::derive("pncad-demo-chain"), tol);
    for k in 1..=links {
        declare(
            &mut doc,
            joint_name(k),
            Dimension::Angle,
            0.0,
            Distribution::Normal { sigma: joint_sigma },
            tol,
        );
    }

    // The three shapes the chain is built from, each authored ONCE at
    // the origin of a link's own frame and then placed. Literal
    // rectangles and circles: the study is about the JOINTS, and a
    // parameter nothing measures would be noise in the per-parameter
    // table.
    let bar_profile = insert(
        &mut doc,
        Node::Profile(ProfileProgram {
            loops: vec![
                // From the joint at 0 to the next at `LINK_LENGTH`.
                LoopProgram::rectangle(LINK_LENGTH / 2.0, 0.0, LINK_LENGTH, LINK_HEIGHT)
                    .expect("finite bar sides")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
        tol,
    );
    let bar = insert(
        &mut doc,
        Node::Extrude {
            profile: bar_profile.into(),
            distance: len(LINK_THICKNESS),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let pin_along = |doc: &mut ProfileDoc, x: Formula, tol| {
        let profile = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: vec![
                    LoopProgram::Circle {
                        centre: [x, Formula::zero(Dimension::Length)],
                        radius: len(PIN_RADIUS),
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
                distance: len(LINK_THICKNESS),
                slide: pncad::document::straight(),
            },
            tol,
        )
    };
    let base_pin = pin_along(&mut doc, Formula::zero(Dimension::Length), tol);
    let tip_pin = pin_along(&mut doc, len(LINK_LENGTH), tol);

    // **The joints.** Link `k` stands in the world turned about the
    // world's `z` by `θ_k = joint_1 + … + joint_k`, its own origin at
    // link `k-1`'s tip: `Σ_{i<k} LINK_LENGTH·(cos θ_i, sin θ_i)`. Its
    // values are on the world's axes, each reading the joint variables,
    // so joint `j` turns links `j..n` and leaves links `1..j` where they
    // were.
    let theta = |k: usize| {
        (1..=k)
            .map(|j| Formula::named(joint_name(j), Dimension::Angle))
            .reduce(|a, b| Formula::add(a, b).expect("angles add"))
            .expect("a link has a joint")
    };
    let along = |k: usize, trig: fn(Formula) -> Result<Formula, _>| {
        (1..k).fold(Formula::zero(Dimension::Length), |sum, i| {
            let step = Formula::mul(len(LINK_LENGTH), trig(theta(i)).expect("an angle's ratio"))
                .expect("a length times a ratio");
            Formula::add(sum, step).expect("lengths add")
        })
    };
    let link_values = |k: usize| {
        vec![
            (Coord::Spin(Some(TargetAxis::Z)), theta(k)),
            (Coord::slide(TargetAxis::X), along(k, Formula::cos)),
            (Coord::slide(TargetAxis::Y), along(k, Formula::sin)),
        ]
    };
    let mut bars: Vec<RecipeNodeId> = Vec::with_capacity(links);
    for k in 1..=links {
        let placed = crate::world::in_world_by(&doc, bar, link_values(k), tol);
        doc = placed.doc;
        bars.push(placed.placement);
    }
    // Pin `k` sits at the base of link `k`, so it stands where link `k`
    // does, by the same values; the last pin is link `links`'s TIP pin,
    // one shape over.
    let mut pins: Vec<RecipeNodeId> = Vec::with_capacity(links + 1);
    for k in 1..=links {
        let shapes: &[RecipeNodeId] = if k == links {
            &[base_pin, tip_pin]
        } else {
            &[base_pin]
        };
        for &shape in shapes {
            let placed = crate::world::in_world_by(&doc, shape, link_values(k), tol);
            doc = placed.doc;
            pins.push(placed.placement);
        }
    }

    // The target: the mating pin at the chain's nominal tip, fixed in
    // the world where it is drawn.
    let target = pin_along(&mut doc, len(links as f64 * LINK_LENGTH), tol);
    let placed = crate::world::place_in_world(&doc, target, tol);
    let target = placed.placement;
    // What the document makes: the links, their pins and the target.
    let made: Vec<pncad::document::Operand> = bars
        .iter()
        .chain(&pins)
        .chain([&target])
        .map(|&copy| pncad::document::Operand::Node(copy))
        .collect();
    doc = crate::world::set_product(&placed.doc, &made, tol);

    // The wall names come from the SELECTION door, the way a user gets
    // them: evaluate what is built so far, then ask each pin for its
    // cylindrical face.
    let ev: Evaluation<f64> = evaluate(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    )
    .expect("nothing stops the run");
    let wall = |node: RecipeNodeId| {
        let mut faces = select_where(
            &ev,
            node,
            &Selector::of(NamePat::of_kind(EntityKind::Face)),
            &[GeomPred::SurfaceKind(SurfaceKindSet::just(
                pncad::prelude::SurfaceKind::Cylinder,
            ))],
            &doc.var_env::<f64>(),
            tol,
        )
        .expect("the surface-kind atom is exact");
        faces.sort();
        assert!(!faces.is_empty(), "a pin extrude has a cylindrical wall");
        // WHICH face does not matter: they lie on one cylinder, which
        // is [`pin_axis`]'s asserted rule, and a measure's carrier is
        // the surface and not the face. Sorted first so the choice is
        // the same on every run.
        SitedRef::new(node, faces.remove(0))
    };

    // The tip's TRUE POSITION: the distance between the tip pin's axis
    // and the target's. The closed form for two cylinder faces is
    // their AXIS distance (its own contract), and both axes are `+z`,
    // so this is the tip pin's in-plane deviation from where the
    // drawing says it goes — no author's arithmetic on top of it.
    // The two references are read BEFORE the insert borrows the
    // document mutably — the borrow checker's way of saying that a
    // measure's references are resolved against a document that
    // already exists.
    let position = MeasurePrimitive::Distance {
        a: wall(*pins.last().expect("a chain has a tip pin")),
        b: wall(target),
    };
    let measure = insert(&mut doc, Node::measure(&position), tol);
    let position = doc.output(measure, 0).expect("a measure defines its value");
    let assertion = insert(
        &mut doc,
        Node::Assertion(pncad::document::Claim::Value {
            value: Formula::var(position, Dimension::Length),
            bound: len(bound),
            relation: AssertionRelation::AtMost,
        }),
        tol,
    );
    Chain {
        doc,
        measure,
        assertion,
        bars,
        pins,
    }
}

/// One joint of the chain as it is made: a link plate with a bore at
/// each end, and a pin standing through the first.
pub struct Joint {
    /// The document itself.
    pub doc: ProfileDoc,
    /// The `Assertion` that the pin clears the plate.
    pub assertion: RecipeNodeId,
}

/// **The pin in its bore, and the least gap round it that `least`
/// asks for.**
///
/// The two radii are the document's variables, each with its shop
/// tolerance, so the one claim can be read at the drawn sizes and over
/// every size the shop may cut.
pub fn joint(least: f64, tol: Tol) -> Joint {
    let mut doc = ProfileDoc::empty(DocumentId::derive("pncad-demo-chain-joint"), tol);
    let radius = |doc: &mut ProfileDoc, name: &'static str, value: f64| {
        let name = VarName::from_static(name);
        let either_way = Distribution::Uniform {
            lo: -RADIUS_TOLERANCE,
            hi: RADIUS_TOLERANCE,
        };
        declare(doc, name.clone(), Dimension::Length, value, either_way, tol);
        Formula::named(name, Dimension::Length)
    };
    let bore_r = radius(&mut doc, "bore_r", BORE_RADIUS);
    let pin_r = radius(&mut doc, "pin_r", PIN_RADIUS);

    let circle = |x: f64, radius: &Formula| LoopProgram::Circle {
        centre: [len(x), Formula::zero(Dimension::Length)],
        radius: radius.clone(),
    };
    // A profile of `loops` and its extrude.
    let solid = |doc: &mut ProfileDoc, loops: Vec<LoopProgram<Formula>>, height: f64| {
        let profile = insert(
            doc,
            Node::Profile(ProfileProgram {
                loops: loops.into_iter().map(Into::into).collect(),
                ids: Vec::new(),
                on: None,
            }),
            tol,
        );
        let extrude = insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(height),
                slide: pncad::document::straight(),
            },
            tol,
        );
        (profile, extrude)
    };
    let outline =
        LoopProgram::from_recorded(&link_outline(tol).program).expect("a recording lifts");
    let link = solid(
        &mut doc,
        vec![outline, circle(0.0, &bore_r), circle(LINK_LENGTH, &bore_r)],
        LINK_THICKNESS,
    );
    let pin = solid(&mut doc, vec![circle(0.0, &pin_r)], PIN_LENGTH);
    // The wall swept from a profile's loop `loop_`, a circle and so one
    // piece.
    let wall = |doc: &ProfileDoc, (profile, extrude): (RecipeNodeId, RecipeNodeId), loop_| {
        let Some(Node::Profile(program)) = doc.node(profile) else {
            unreachable!("the profile was inserted above")
        };
        let piece = program
            .pieces(&doc.var_env::<f64>(), tol)
            .expect("the profile replays")
            .edge(loop_, 0)
            .expect("a circle is one piece");
        StableName {
            kind: EntityKind::Face,
            node: extrude,
            path: vec![RoleSeg::Lateral(piece.into())],
        }
    };
    let (bore_wall, pin_wall) = (wall(&doc, link, 1), wall(&doc, pin, 0));
    // The pin stands through the link, proud of both its faces alike.
    let mut stand = |(_, body): (RecipeNodeId, RecipeNodeId), z: f64| {
        let placed =
            crate::world::in_world_by(&doc, body, crate::world::slides([0.0, 0.0, z]), tol);
        doc = placed.doc;
        placed.placement
    };
    let link = stand(link, 0.0);
    let pin = stand(pin, (LINK_THICKNESS - PIN_LENGTH) / 2.0);
    doc = crate::world::set_product(&doc, &[link, pin].map(Operand::Node), tol);

    let assertion = insert(
        &mut doc,
        Node::clearance(
            SitedRef::new(pin, pin_wall),
            SitedRef::new(link, bore_wall),
            ClearanceBounds::AtLeast(len(least)),
        ),
        tol,
    );
    Joint { doc, assertion }
}

/// **"Has the pin at least this much play in its bore?"**, asked of
/// the sizes as drawn and then of every size the shop may cut.
pub fn fit_narration(tol: Tol) {
    let Joint { doc, assertion } = joint(RUNNING_CLEARANCE, tol);
    let stop = pncad::document::Stop::default();
    let drawn = clearances_at_nominal(&doc, &mut ClearanceMemo::new(), None, &stop, tol)
        .expect("nothing stops the run");
    assert!(
        matches!(&drawn[..], [only] if only.answer == ClearanceOutcome::Holds),
        "the pin clears its bore as drawn: {drawn:?}"
    );
    let whole = DriveConfig {
        max_leaves: 1,
        ..DriveConfig::default()
    };
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let verdict = drive(&doc, &analyzed, &whole, &stop, tol).expect("the joint builds as drawn");
    let [leaf] = verdict.certified() else {
        panic!(
            "the joint is one build at every size: {:?}",
            verdict.refused()
        );
    };
    let answer = assertion_at(&doc, assertion, &leaf.box_, verdict.symbolic(), &stop, tol)
        .expect("nothing stops the run")
        .expect("the claim is an assertion");
    assert_eq!(
        answer.holds(),
        Some(true),
        "the pin clears its bore at every size: {answer:?}"
    );
    println!(
        "   the pin (r {:.2} mm) in its bore (r {:.2} mm): radial play of at least {:.3} mm as drawn, \
         and CERTIFIED so for every pair of radii within ±{:.2} mm",
        PIN_RADIUS * 1e3,
        BORE_RADIUS * 1e3,
        RUNNING_CLEARANCE * 1e3,
        RADIUS_TOLERANCE * 1e3
    );
}

/// The link plate's outline: two half-circles about the two pin
/// centres, and the straights between them.
fn link_outline(tol: Tol) -> pncad::profile::ClosedLoop<f64> {
    let r = LINK_HEIGHT / 2.0;
    start(p2(0.0, -r))
        .line_to(p2(LINK_LENGTH, -r), tol)
        .expect("the lower straight")
        .tangent()
        .arc_to(
            End {
                p: p2(LINK_LENGTH, r),
            },
            tol,
        )
        .expect("the far end, a half-circle about its pin")
        .tangent()
        .line_to(p2(0.0, r), tol)
        .expect("the upper straight")
        .tangent()
        .arc_to(End { p: ArrivesTangent }, tol)
        .expect("the near end, a half-circle about its pin")
}
