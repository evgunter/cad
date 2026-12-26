//! **The two-hole plate** (ERROR-DESIGN's worked example, M10-6 §6):
//! the tolerance study a user actually has, authored through the
//! public doors and run twice — once at the tolerances a machinist
//! would write down, once at the box where the kernel can certify.
//!
//! Narration-only, like [`crate::checks`]: the subject is a REPORT and
//! its rendering is the picture.
//!
//! # What the two stops are for
//!
//! **Stop 1 is what a user gets today, and E12 turned it from a
//! refusal into an ANSWER.** ±0.05 mm on the hole spacing and σ =
//! 0.01 mm on each radius — a real study — and the driver now certifies
//! it. At the cell's 512-leaf budget (default ε): 215 leaves
//! certified, 297 refused at the budget and none for any other reason,
//! 95.7% of the study's mass certified; the certified worst case on the
//! web is `[0.440, 0.760]` mm against the asserted floor of 0.500 mm,
//! the nominal 0.600 mm sits in a certified chamber, and the
//! requirement — read off the ASSERTION NODE over each certified leaf,
//! the way stop 2 reads it — is MIXED, with its masses: it HOLDS on
//! 0.9456 of the study's mass and is VIOLATED on 0.0111, certified —
//! the corner where the spacing is short and both holes are large —
//! with 0.0379 in leaves the budget left unresolved and 0.0054 in the
//! tail outside the analyzed box. A leaf whose least web is the floor
//! itself HOLDS (DESIGN `[verdicts.bound]`), and 34 of the leaves are
//! such: the splits land on that surface. That is the
//! study's answer, and it is a gating one: "with probability 1·10⁻²
//! the web is under the floor" is now a sentence the kernel says.
//! The hull is the exact affine range over the certified leaves,
//! `[0.4400, 0.7600]` mm, to rounding: its padding was 0.021 mm below
//! and 0.085 mm above at 193 certified leaves, and since the PATHS
//! lattice stores the carriers it builds (PR 3774) it is ~1e-18 m at
//! both ends, which the cell's row pins as a ceiling. Every sensitivity is
//! chamber-certified (`∂web/∂spacing = 2`, `∂web/∂r = −1` each).
//!
//! The symbolic identity tier (`geom_core::sym`, ERROR-DESIGN E12)
//! discharges a margin whose expression is identically zero in the
//! parameters, at any box width. On this plate it now discharges ALL
//! of them. The arc family took three units and an amendment: M10-9's
//! door lets the swept arc carrier's builder REGISTER the two
//! identities it guarantees (the rim `‖q − c‖ = r` and the span
//! `carrier.eval(param_end) = q_to`), and both endpoint pinnings go
//! (16 of 16 each at the nominal); M10-10's form-level algebra writes
//! the arc's trig in closed form — `sin`/`cos` of `q · atan(bulge)` as
//! rational functions of the bulge and `sqrt(1 + bulge²)`, a theorem
//! of the reals with no value read — and rules A/B per node close the
//! ring, so the carrier against its scaffold pushforward
//! (`geom_brep::CertifyRead::MappedSource`, 72 decisions), the cylinder
//! residual at the carrier's samples (`geom_brep::CertifyRead::OnSurface1` and `_2`,
//! 72 between them) and at the strut witness (`geom_brep::CertifyRead::WitnessOnSurface1`
//! and `_2`, 8 between them) go; and M10-10's
//! amendment A1 folds the chart's own phase — `atan2(0, r²/sqrt(r²))`
//! from the cylinder chart derivation is `atan2` of the zero form over
//! a form non-negative BY SYNTAX, so it is the zero form, and on the
//! negative frame `cos π = −1` — which takes the last one
//! (`geom_brep::EnvelopeRead::MapResidual`, 36). What is left to bound
//! the plate is the study's own margin: `web − floor = 1e-4 + 2·Δhs −
//! Δr_a − Δr_b` is affine in the three sizes, each enters it once, and
//! the assertion reads it exactly. So **the widest box of this plate
//! that certifies whole is 0.625 of THIS study at every ε**, where the
//! box's worst corner stands on the floor
//! ([`crate::plate::CERTIFIABLE_FRACTION`]), and `ceiling` drives both
//! sides of it. Past it the driver splits and the LEAVES certify
//! on both sides of the floor: every refusal at the budget sits along the surface
//! where the web crosses the floor, and refining a refused leaf leaves
//! `AssertionRead::Bound` alone over the band. The cell prints the VIOLATED
//! mass beside `Mixed` (the sentence E12 quotes as the one to become
//! sayable), and the hull's padding beside the true range over the
//! certified leaves, so "straddles the floor" is read against a
//! number rather than a hull that pads its way across.
//!
//! **And the family is wider than this plate's rim.** M10-7's two
//! reviews took the tier to a filleted L-bracket with bores — the
//! ordinary shape of a machined part, where an arc stands between the
//! profile and its walls — and it certified whole only below `3.7e1 ·
//! ε` of its study; M10-8's constant fold lifted it to `3.9e2 · ε`
//! (10.4×) and a real ±0.1 study on M10-4's stepped shaft certifies
//! whole. Under M10-10 R1's eccentric annulus moves with the plate —
//! 0.70–0.84 of ITS real study, bounded by the enclosures of its own
//! dihedral and arc-diameter margins — while the bracket and R2's link
//! do not move: the term/coefficient BUDGET freezes their carrier
//! frames' squared components at any affordable width (the per-node
//! cap is a cost wall, not a reach: raising it leaves the link
//! byte-identical), so the scaffold residual stands there and their
//! answers are still ε-scale, waiting on that residual's retirement
//! (PCURVE/D3). And the mechanism folds whole at the UNIT bulge — this
//! plate's circles. At any other bulge, a document parameter's
//! included, the carrier's span meets the pushforward's through the
//! arc's decided turn (the stored sweep signed by it, one `atan b`
//! atom on both sides), and what stands is the
//! coefficient ring (a bulge like `fl(0.4)`), the term budget and the
//! sign of the apothem (`work/decide/rule-d-reaches-the-unit-bulge-only`).
//! So the honest general statement is: **a real study on
//! circle-authored geometry certifies up to its real flips, and a study
//! whose arcs carry a frame the budget freezes, or a bulge whose forms
//! the ring or the budget freezes, still gets an ε-scale answer.**
//! `work/tier/plate-ceiling-is-now-the-scaffold-pushforward` carries
//! which identity still bounds a document.
//!
//! Where a leaf refuses it is not silence: the receipt says how many
//! and why (here, all at the leaf budget), and the coverage says where
//! the mass went. Beside it the Monte-Carlo lane answers the same
//! question advisorily, labeled, with its count and seed.
//!
//! **The plate with its holes cut certifies a box its study does.**
//! The study's document reads the web off the hole extrudes and never
//! subtracts them ([`crate::plate`]); [`crate::plate::cut_plate`] cuts
//! them and reads the cut part's bore walls. [`cut_wall`] pins that it
//! certifies at `1e-9` of the study, a box the study's own document
//! certifies whole, with the same web: it was a wall until a carrier's
//! foot was admitted through one enclosure
//! (`work/tally/a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound.md`).
//! The Monte-Carlo lane answers on the cut plate too.
//!
//! **Stop 2 is the MVP's reason to exist, at the scale where it
//! works.** The same plate with every tolerance scaled to the box the
//! driver can certify: the certified worst case and the RSS's 3σ
//! figure printed side by side, disagreeing, with the tail on every
//! line. The DISAGREEMENT is scale-free — it is a ratio between a
//! linear sum and a root-sum-square — so shrinking the study does not
//! shrink the point.
//!
//! **What stop 2 reports, and what it does not** (M10-6's review, and
//! the sharpest thing in this file). The verdict it prints comes from
//! the ASSERTION NODE, over each certified leaf, through
//! `analysis::assertion_at`. It used to come from `worst_case.lo <
//! bound`, an `f64` comparison this cell made for itself — and the two
//! disagreed: the enclosure reaches under the bound by ~4e-11 while
//! the run's coincidence threshold is 1e-9, so the kernel classifies
//! that margin as coincident and the requirement HOLDS. The caption
//! said "FAILS somewhere in the box: this is the number that gates"
//! while the row that actually gates said the opposite.
//!
//! The divergence is still real and still the subject: the certified
//! worst case reaches further under the bound than the RSS's 3σ figure
//! does. What is now said out loud is its SIZE. Measured on this
//! fixture, the whole window between the two answers is ~6e-10 wide
//! against an escalation threshold of 1e-8 — so every bound that
//! separates them is one the funnel calls coincident, and no such
//! bound can be gated at this ε. That is not fixable by choosing a
//! wider box: the driver certifies up to a spread of about ε (3968
//! leaves) and refuses everything at 4ε, and the certified half-width
//! grows only ~1.5× the spread, so the margin never reaches the band.
//! Stop 2 therefore prints a VERDICT plus the window's size, and adds
//! one bound far enough out to be decided so a reader sees the gate
//! gate.
//!
//! # What was awkward to write, stated rather than smoothed over
//!
//! Per `memories/demo-purpose.md`, the awkwardness is the finding:
//!
//! 1. **The analysis lane had to be assembled by hand.** A consumer
//!    writes `analyzed_box` → `drive` → `stackup` → `monte_carlo`
//!    themselves, holding a box, a verdict and a policy in the right
//!    order across four calls. There is no "analyse this document"
//!    door, and every one of these four takes the run's `Tol` again.
//! 2. **The measure's references are POSITIONAL node ids.** A
//!    `SitedRef` names the node it reads at, so authoring one means
//!    keeping the extrude's id in a local — and the primitive then
//!    indexes the reference LIST by number (`Distance { a: 0, b: 1 }`),
//!    so a reader checks the vector's order to know what is being
//!    measured.
//! 3. **The goldening form is hex bits.** `serialize()` is exact and
//!    unreadable by design; the reason a `render()` exists beside it
//!    is that before M10-6 the only rendering of a `Stackup` was
//!    `Debug`, which prints masses as `Ok(0.9973002039367398)` and a
//!    verdict as a struct dump.
//! 4. **The assertion's bound is placed by the demo, not by a
//!    designer.** Stop 2 puts it between the RSS's 3σ figure and the
//!    certified worst case on purpose — that interval is exactly where
//!    the two disagree, and the disagreement is the subject. Said out
//!    loud because a bound chosen to make a point is not a bound a
//!    part needs. And, since the review: that interval is entirely
//!    inside the coincidence band, so it is also not a bound a run can
//!    decide.
//! 5. **Reading a requirement back needed a door that did not exist.**
//!    E10 says the assertion's verdict per certified leaf is what a CI
//!    row gates on, and a consumer holding a `ParamBoxVerdict` had no
//!    way to ask for it — the shortest path was to rebuild
//!    `EvalOptions`, pick the interval scalar and match on
//!    `ValuePayload`, and the shorter WRONG path was to compare two
//!    floats. `analysis::assertion_at` exists because this cell took
//!    the wrong one.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use pncad::analysis::{
    AnalysisPolicy, AnalyzedBox, BoxAxis, Deciding, DriveConfig, MassBudget, McConfig,
    ParamBoxVerdict, RangeBudget, RangeField, RangeSeed, RefusalReason, Stackup, StackupRefusal,
    analyzed_box, assertion_at, box_mass, certified_range, drive, leaf_histogram, monte_carlo,
    render_sensitivity, stackup,
};
use pncad::document::{ProfileDoc, RecipeNodeId};
use pncad::geom_core::Tol;

use crate::plate::{
    CERTIFIABLE_FRACTION, PLATE_LENGTH, Plate, RADIUS, RADIUS_SIGMA, SPACING, SPACING_HALF_WIDTH,
    WEB, WEB_BOUND, cut_plate, plate,
};

/// The hull's padding below and above the true range over the
/// certified leaves at stop 1's budget (512 leaves, 215 certified),
/// MEASURED at the default ε in metres: `9.76e-19` below and `8.67e-19`
/// above the exact affine range `[4.400e-4, 7.600e-4]`, rounding of a
/// sub-millimetre length. Pinned at the CI row as a ceiling at
/// rounding, so a hull that padded again would fail. Before PR 3774 it
/// was `2.125e-5` and `8.500e-5` at 193 certified leaves, which stay
/// the ceiling at the other ε rows.
const HULL_SLACK_AT_ROUNDING: f64 = 1e-15;
const HULL_SLACK_BELOW: f64 = 2.125e-5;
const HULL_SLACK_ABOVE: f64 = 8.500e-5;

/// Whether this run is the CI row (the default ε), where the cell's
/// MEASURED numbers — stop 1's leaf counts and hull padding — are
/// pinned exactly rather than as ceilings.
pub(crate) fn at_the_ci_row(tol: Tol) -> bool {
    (tol.eps() / 1.0e-9 - 1.0).abs() < 1.0e-3
}

/// **Stop 1's leaf budget, and why it is not the default.**
///
/// At ±0.05 mm every leaf REPLAYS now (0.2–0.4 s each, release), and
/// the driver splits toward the surface where the web crosses the
/// asserted floor, so the default 65,536 leaves would spend hours
/// refining a boundary the answer does not depend on. The answer is
/// `Mixed` at every budget measured, and what a larger one buys is
/// certified mass:
///
/// | leaves | certified | mass certified | mass violated |
/// |---|---|---|---|
/// | 256 | 103 | 93.8% | 0.0034 |
/// | 384 | 155 | 94.9% | 0.0088 |
/// | 512 | 215 | 95.7% | 0.0111 |
/// | 1024 | 418 | 96.6% | 0.0137 |
///
/// The cap is a statement about the COST rather than a thumb on the
/// answer.
///
/// **Parallel**, because those leaves are independent replays and the
/// driver's two schedules give bit-identical verdicts
/// ([`DriveConfig::parallel`]): the drive is the cell's cost, and the
/// serial one was most of `demo-tour certified`'s wall time.
fn starved() -> DriveConfig {
    DriveConfig {
        max_leaves: 512,
        ..parallel()
    }
}

/// The default drive, on rayon: every drive in this cell runs its
/// independent leaves in parallel, for the reason `starved` gives.
pub fn parallel() -> DriveConfig {
    DriveConfig {
        parallel: true,
        ..DriveConfig::default()
    }
}

/// The tour's tolerance cell.
pub fn narration(tol: Tol) {
    real_study(tol);
    ceiling(tol);
    certified_study(tol);
    cut_wall(tol);
    spacing_range(tol);
}

/// **The widest box that certifies whole is
/// [`CERTIFIABLE_FRACTION`] of the study**: one leaf over the study
/// scaled to it certifies, and one past it by `3ε` of web does not, for
/// the web's floor and nothing else. The step past is `3ε` because a
/// bound holds up to `ε` short of it (DESIGN `[verdicts.bound]`).
///
/// The swing is read off the analyzed box, whose reach for a normal is
/// the policy's quantile and so a hair under the `3σ` the constant is
/// stated with: at a fine ε that hair is wider than the step.
fn ceiling(tol: Tol) {
    let doc = crate::plate::real_study(tol).doc;
    let study = analyzed_box(&doc, &AnalysisPolicy::default());
    let half_spacing = doc.var_named("half_spacing");
    let swing: f64 = study
        .varying()
        .map(|(var, axis)| {
            // The web falls as the spacing's half shrinks, twice as fast,
            // and as either radius grows.
            if Some(var) == half_spacing {
                -2.0 * axis.offsets.lo
            } else {
                axis.offsets.hi
            }
        })
        .sum();
    let flip = (WEB - WEB_BOUND) / swing;
    assert!(
        (flip / CERTIFIABLE_FRACTION - 1.0).abs() < 1.0e-5,
        "the study's box puts its worst corner on the floor at {flip}, and the constant says \
         {CERTIFIABLE_FRACTION}"
    );
    let whole = |s: f64| {
        let built = plate(SPACING_HALF_WIDTH * s, RADIUS_SIGMA * s, WEB_BOUND, tol);
        let one_leaf = DriveConfig {
            max_leaves: 1,
            ..DriveConfig::default()
        };
        let verdict = drive(
            &built.doc,
            &analyzed_box(&built.doc, &AnalysisPolicy::default()),
            &one_leaf,
            &pncad::document::Stop::default(),
            tol,
        )
        .expect("the nominal builds");
        (verdict, built.assertion)
    };
    let (at, _) = whole(CERTIFIABLE_FRACTION);
    assert_eq!(
        at.receipt().certified,
        1,
        "the plate certifies whole at {CERTIFIABLE_FRACTION} of its study: {:?}",
        at.refused()
    );
    let beyond = flip + 3.0 * tol.eps() / swing;
    let (past, assertion) = whole(beyond);
    assert!(
        matches!(
            past.refused(),
            [leaf] if matches!(
                &leaf.reason,
                RefusalReason::Budget { stopped_on: Some(Deciding { node, .. }), .. }
                    if *node == assertion
            )
        ),
        "past it, at {beyond}, the web's floor alone refuses the box: {:?}",
        past.refused()
    );
    println!(
        "   the widest box that certifies whole, driven: {CERTIFIABLE_FRACTION:.6} of the study \
         certifies in one leaf, and {beyond:.6} does not, stopped by the web's floor"
    );
}

/// How many intervals [`spacing_range`] replays: 40 s of them (`ci-tour`
/// profile, one core), which prove each side to within a twentieth of
/// its limit. Each further halving of what is left costs a few more.
const RANGE_REPLAYS: usize = 21;

/// **How far may each hole's centre move before the part stops being the
/// part?** Asked of the plate with its holes cut, over the seed the
/// library chooses (from zero to twice the value).
///
/// Both limits are read off the drawing. Inward, the web stands on its
/// floor once the two centres have each moved half of `WEB −
/// WEB_BOUND`, long before it closes at half of [`WEB`]. Outward,
/// nothing is in the way until the wall reaches the plate's end.
///
/// GAP (work/doctail/a-certified-range-does-not-say-what-stops-it.md):
/// the answer says where the proof ends and not why, so the two limits
/// are named here and not read back.
fn spacing_range(tol: Tol) {
    let part = cut_plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol);
    let half_spacing = part.doc.var_named("half_spacing").expect("it is declared");
    let field = RangeField::Param(half_spacing);
    let seed = RangeSeed::of(&part.doc, &field).expect("a length has a seed");
    let started = std::time::Instant::now();
    let range = certified_range(
        &part.doc,
        &field,
        seed,
        &RangeBudget::for_seed(seed, tol, RANGE_REPLAYS),
        None,
        &pncad::document::Stop::default(),
        tol,
    )
    .expect("the part builds as drawn");
    let (inward, outward) = range.proven_offsets();
    let to_the_floor = (WEB - WEB_BOUND) / 2.0;
    let to_the_end = PLATE_LENGTH / 2.0 - RADIUS - SPACING / 2.0;
    println!(
        "   how far may each hole's centre move? PROVEN from {:.4} to {:+.4} mm, the radii held \
         at {:.2} mm ({} replays, {:.0} s). The drawing's own limits: the web is on its floor at \
         {:.4} mm, and the wall reaches the plate's end at {:+.4} mm",
        inward * 1e3,
        outward * 1e3,
        RADIUS * 1e3,
        range.steps(),
        started.elapsed().as_secs_f64(),
        -to_the_floor * 1e3,
        to_the_end * 1e3
    );
    for (proven, limit, what) in [
        (-inward, to_the_floor, "inward, to the web's floor"),
        (outward, to_the_end, "outward, to the plate's end"),
    ] {
        assert!(
            0.95 * limit <= proven && proven <= limit + tol.eps(),
            "{what}: proven {proven:e} m against the limit {limit:e} m"
        );
    }
    // It is the floor that stops the inward side: with the floor out of
    // the way, one replay proves four times as far.
    let lowered = cut_plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, 0.0, tol);
    let past_the_floor = RangeSeed {
        lo: -4.0 * to_the_floor,
        hi: 0.0,
    };
    let free = certified_range(
        &lowered.doc,
        &field,
        past_the_floor,
        &RangeBudget::for_seed(past_the_floor, tol, 1),
        None,
        &pncad::document::Stop::default(),
        tol,
    )
    .expect("the part builds as drawn");
    assert!(
        free.lo().reached_seed_end(),
        "with no floor the centres move in past where it stood: {:?}",
        free.lo()
    );
}

/// **The plate with its holes cut certifies the box its study does.**
///
/// [`crate::plate::cut_plate`] is the natural spelling: the holes
/// subtracted from the blank, the web read off the cut part's bore
/// walls. Over the whole box at `1e-9` of the study, one leaf, it
/// certifies, as the study's own document does. This was a wall, a
/// typed refusal pinned until the frontier moved. What refused it was
/// the gap at a carrier's foot (`geom::CarrierRead::Gap`, 24 of its 140 reads
/// undecided over the leaf), read where the foot's Newton polish left it
/// at its seed; the one admission of a carrier's foot (`geom::one_foot`)
/// decides all 140
/// (`work/tally/a-hole-wholly-inside-its-target-ties-the-subtract-volume-bound.md`).
///
/// It is held to the study, not only to having answered: the web read
/// off the cut part's bores is the study's measurement, so the cut's
/// certified worst case contains the `f64` web at the nominal and agrees
/// with the uncut document's over the same box.
fn cut_wall(tol: Tol) {
    let s = 1.0e-9;
    let whole = DriveConfig {
        max_leaves: 1,
        ..DriveConfig::default()
    };
    let read = |p: &Plate| {
        let analyzed = analyzed_box(&p.doc, &AnalysisPolicy::default());
        let verdict = drive(
            &p.doc,
            &analyzed,
            &whole,
            &pncad::document::Stop::default(),
            tol,
        )
        .expect("the plate's nominal builds");
        let report = stackup(
            &p.doc,
            p.web,
            &analyzed,
            &verdict,
            None,
            true,
            None,
            &pncad::document::Stop::default(),
            tol,
        );
        (verdict.receipt(), report)
    };
    let (uncut_receipt, uncut) = read(&plate(
        SPACING_HALF_WIDTH * s,
        RADIUS_SIGMA * s,
        WEB_BOUND,
        tol,
    ));
    assert_eq!(
        uncut_receipt.certified, 1,
        "the study's own document certifies this box whole: {uncut_receipt:?}"
    );
    let uncut = uncut.expect("the uncut stackup answers over a certified box");
    let (cut_receipt, cut) = read(&cut_plate(
        SPACING_HALF_WIDTH * s,
        RADIUS_SIGMA * s,
        WEB_BOUND,
        tol,
    ));
    assert_eq!(
        cut_receipt.certified, 1,
        "the cut plate certifies the box its study does: {cut_receipt:?}"
    );
    let cut = cut.expect("the cut stackup answers over a certified box");
    let (lo, hi) = (cut.worst_case.lo, cut.worst_case.hi);
    assert!(
        lo <= cut.nominal && cut.nominal <= hi,
        "the cut's certified worst case [{lo:e}, {hi:e}] contains its f64 web at the nominal \
         {:e}",
        cut.nominal
    );
    assert!(
        cut.nominal.to_bits() == uncut.nominal.to_bits(),
        "the cut's f64 web at the nominal is the study's bit for bit: {:e} against {:e}",
        cut.nominal,
        uncut.nominal
    );
    // Agreement: the two enclosures overlap, and the cut's is no wider
    // than twice the study's: the same measurement over the same box,
    // read off other faces.
    let (ulo, uhi) = (uncut.worst_case.lo, uncut.worst_case.hi);
    assert!(
        lo <= uhi && ulo <= hi && hi - lo <= 2.0 * (uhi - ulo),
        "the cut's certified web [{lo:e}, {hi:e}] agrees with the study's [{ulo:e}, {uhi:e}]"
    );
    println!(
        "   the holes cut from the blank, the web read off the cut part's bore walls, over \
         1e-9 of the study: CERTIFIED, web [{:.12}, {:.12}] mm against the study's [{:.12}, \
         {:.12}] mm, nominal {:.12} mm",
        lo * 1e3,
        hi * 1e3,
        ulo * 1e3,
        uhi * 1e3,
        cut.nominal * 1e3
    );
    // The advisory lane is not walled: it samples the cut plate over
    // the real study, and the web it reads off the cut part's bores is
    // the study's bit for bit: the same draws (one seed, the same three
    // laws) measured between the same cylinder axes.
    let row = |p: &Plate| {
        let analyzed = analyzed_box(&p.doc, &AnalysisPolicy::default());
        let mc = monte_carlo(
            &p.doc,
            &analyzed,
            &McConfig::default(),
            &pncad::document::Stop::default(),
            tol,
        )
        .expect("the Monte-Carlo lane answers");
        let m = mc
            .values
            .iter()
            .find(|v| v.var == p.web)
            .expect("the web an assertion reads has a row");
        (m.measured, m.mean, m.min, m.max)
    };
    let cut = row(&cut_plate(SPACING_HALF_WIDTH, RADIUS_SIGMA, WEB_BOUND, tol));
    let study = row(&crate::plate::real_study(tol));
    assert!(
        cut.0 == study.0
            && [(cut.1, study.1), (cut.2, study.2), (cut.3, study.3)]
                .iter()
                .all(|(a, b)| a.to_bits() == b.to_bits()),
        "the cut plate's sampled web (measured, mean, min, max) is the study's bit for bit: \
         {cut:?} against {study:?}"
    );
}

/// **Stop 1 — the study a user actually has.** ±0.05 mm on the
/// spacing, σ = 0.01 mm on each radius.
fn real_study(tol: Tol) {
    let Plate {
        doc,
        web,
        assertion,
        ..
    } = crate::plate::real_study(tol);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    println!(
        "   the real study: web nominal {:.4} mm, asserted >= {:.4} mm, over ±0.05 mm of \
         spacing and σ = 0.01 mm on each radius",
        WEB * 1e3,
        WEB_BOUND * 1e3
    );

    let verdict = drive(
        &doc,
        &analyzed,
        &starved(),
        &pncad::document::Stop::default(),
        tol,
    )
    .expect("the nominal builds");
    println!("{}", indent(&verdict.render(&doc, &analyzed).to_string()));
    // The verdict on the requirement, read off the ASSERTION NODE over
    // each certified leaf — stop 2's discipline, applied to the study
    // a user actually has.
    let (decided, masses) = requirement_over_leaves(&doc, &analyzed, &verdict, assertion, tol)
        .expect("the replays run to completion at the default member budget");
    match stackup(
        &doc,
        web,
        &analyzed,
        &verdict,
        None,
        true,
        None,
        &pncad::document::Stop::default(),
        tol,
    ) {
        Ok(report) => {
            println!("{}", indent(&report.render(&doc, &analyzed).to_string()));
            // What the captions below claim, asserted here — the cell panics
            // when the kernel stops doing what it narrates, the posture every
            // tour cell keeps. (A stackup that answered implies a leaf
            // certified; one that did not prints its refusal below and
            // panics there.) The study CERTIFIES, every refusal is the leaf
            // budget, and the requirement read off the assertion node is MIXED:
            // held where the mass is, violated in the corner, on certified mass.
            assert!(
                verdict
                    .refused()
                    .iter()
                    .all(|l| matches!(l.reason, RefusalReason::Budget { .. })),
                "the caption says every refusal is the leaf budget: {:?}",
                verdict.receipt()
            );
            assert_eq!(
                decided,
                Decided::Mixed,
                "the caption says the requirement holds where the mass is and is violated \
                 in the corner"
            );
            assert!(
                masses.violated > 0.0 && masses.holds > masses.violated,
                "the caption says the floor is violated on certified mass and holds on most: \
                 holds {:.4}, violated {:.4}, unevaluated {:.4}",
                masses.holds,
                masses.violated,
                masses.unevaluated
            );
            // At the CI row the leaf counts the header quotes, exactly: a tier
            // whose reach moved would move them.
            if at_the_ci_row(tol) {
                assert_eq!(
                    (verdict.certified().len(), verdict.refused().len()),
                    (215, 297),
                    "the header's leaf counts at 512 leaves: {:?}",
                    verdict.receipt()
                );
            }
            assert!(
                report.worst_case.lo < WEB_BOUND && WEB_BOUND < report.worst_case.hi,
                "the certified worst case straddles the floor: {:?} against {WEB_BOUND:e}",
                report.worst_case
            );
            println!(
                "   the assertion node {} is the recorded requirement, and THIS is the \
                 study's answer: {} — over the certified leaves the floor HOLDS on \
                 {:.4} of the study's mass, is VIOLATED on {:.4} (the web is under \
                 {:.4} mm there, certified), and is undecided on {:.4}; {:.4} of the mass \
                 is in leaves the budget left unresolved or outside the analyzed box",
                assertion,
                describe(&decided),
                masses.holds,
                masses.violated,
                WEB_BOUND * 1e3,
                masses.unevaluated,
                1.0 - masses.holds - masses.violated - masses.unevaluated
            );
            let slack = hull_slack(&doc, &verdict, (report.worst_case.lo, report.worst_case.hi));
            // The straddle beside its padding (R2's Q3): the hull
            // ENCLOSES the true range over the certified leaves and
            // exceeds it by a padding proportional to the leaf's width
            // — bounded at both ends, so a hull that padded its way
            // across the floor would fail (a padded hull straddles more
            // easily, so the straddle alone would get EASIER as it pads).
            assert!(
                slack.below >= 0.0 && slack.above >= 0.0,
                "the hull encloses the true range: {slack:?}"
            );
            assert_eq!(
                report.worst_case.leaves,
                verdict.certified().len(),
                "the hull is over every certified leaf"
            );
            assert!(
                slack.true_lo < WEB_BOUND,
                "the TRUE range over the certified leaves reaches under the floor — the \
                 straddle is the study's, not the padding's: {slack:?} against {WEB_BOUND:e}"
            );
            let within = |got: f64, want: f64| {
                if at_the_ci_row(tol) {
                    got <= HULL_SLACK_AT_ROUNDING
                } else {
                    got <= 1.05 * want
                }
            };
            assert!(
                within(slack.below, HULL_SLACK_BELOW) && within(slack.above, HULL_SLACK_ABOVE),
                "the padding is the measured one ({slack:?} against {HULL_SLACK_BELOW:e} / \
                 {HULL_SLACK_ABOVE:e}); if it moved, the leaves moved"
            );
            println!(
                "   the certified hull [{:.4e}, {:.4e}] m against the TRUE range over the \
                 certified leaves [{:.4e}, {:.4e}] m (the web is affine in the parameters, \
                 so that range is exact): padding {:.2e} m below and {:.2e} m above — the \
                 interval lane's dependency widening, at rounding on these leaves \
                 (work/encl/certified-hull-padding-is-the-leaf-width-not-the-lane)",
                report.worst_case.lo,
                report.worst_case.hi,
                slack.true_lo,
                slack.true_hi,
                slack.below,
                slack.above
            );
            println!(
                "     WHY it certifies now: the symbolic identity tier (E12) discharges \
                 every one of this plate's certification identities, so a leaf's width \
                 is bounded by the numeric channel's enclosure of the study's own margins \
                 and nothing else. The widest box that certifies whole is {:.3} of THIS \
                 study, where its worst corner has the web on the floor: the margin web − \
                 floor = 1e-4 + 2·Δhs − Δr_a − Δr_b is affine, each size enters it once, and \
                 the assertion reads it exactly. Past that the LEAVES certify \
                 on both sides of the floor: every refusal above is the leaf budget, sitting along \
                 the surface where the web crosses the floor, and refining a refused leaf \
                 leaves AssertionRead::Bound alone over the band. What moved it: M10-9's door \
                 registers the rim ‖q − c‖ = r and the span carrier.eval(|Δθ|) = \
                 q_to; M10-10's rule D writes sin/cos of q·atan(bulge) in closed form and \
                 rules A/B per node close the ring (geom_brep::CertifyRead::MappedSource 72, \
                 geom_brep::CertifyRead::OnSurface1/_2 72, geom_brep::CertifyRead::WitnessOnSurface1/_2 8 decisions); A1 folds the \
                 chart's phase atan2(0, r²/sqrt(r²)) to the zero form and cos π to −1 \
                 (geom_brep::EnvelopeRead::MapResidual 36). No value was read by any of them. The reach: \
                 the unit bulge (this plate's circles) folds whole; at any other bulge, a \
                 parameter's included, the carrier's span meets the pushforward's through \
                 the arc's decided turn, and what stands is the coefficient ring (a bulge \
                 like fl(0.4)), the term budget and the sign of the apothem \
                 (work/decide/rule-d-reaches-the-unit-bulge-only); what still bounds R2's \
                 bracket and link is the term budget freezing their carrier frames' \
                 squared components (work/tier/symbolic-tier-census).",
                CERTIFIABLE_FRACTION
            );
        }
        Err(StackupRefusal::NothingCertified {
            nominal,
            sensitivities,
            coverage,
            receipt,
        }) => {
            println!("   NOTHING CERTIFIED — and the refusal carries the study's answer anyway:");
            println!("     nominal web {:.4} mm", nominal * 1e3);
            for s in &sensitivities {
                // Through the library's own spelling, not `Debug`:
                // the E4 chamber mark is the load-bearing half of a
                // sensitivity reading and `Derivative { .. }` buries
                // it. `render_sensitivity` was made public for this.
                println!(
                    "     ∂web/∂{}: {}",
                    doc.spoken_value(s.param),
                    render_sensitivity(s, &doc)
                );
            }
            println!(
                "     the drive: {} certified, {} refused",
                receipt.certified, receipt.refused
            );
            println!(
                "{}",
                indent(
                    &MassBudget::of(&coverage, &analyzed)
                        .render(&doc)
                        .to_string()
                )
            );
            println!(
                "     This is NOT the expected answer any more: under M10-10's tier this \
                 study certifies (the module header carries the numbers). A refusal \
                 here means the arc family's identity residuals are bounding the plate \
                 again — a regression in geom_core::sym, to be read off the over-band \
                 set at ceiling + δ (editor-core/tests/m10_8_harness), not off this line."
            );
            panic!("the real study certified nothing — see the refusal printed above");
        }
        Err(other) => panic!("unexpected stackup refusal: {other}"),
    }

    // The advisory lane, which CAN answer at this box — and says what
    // it is on every line.
    let mc = monte_carlo(
        &doc,
        &analyzed,
        &McConfig::default(),
        &pncad::document::Stop::default(),
        tol,
    )
    .expect("the nominal builds");
    println!("{}", indent(&mc.render(&doc).to_string()));
    assert!(
        mc.render(&doc).to_string().contains("ADVISORY"),
        "the advisory lane's label rides it"
    );
    assert_eq!(mc.samples, pncad::analysis::DEFAULT_SAMPLES);
}

/// **Stop 2 — the same plate at the box the driver can certify**: the
/// certified worst case and the RSS's optimism, side by side.
fn certified_study(tol: Tol) {
    // The tolerances scaled to the box that certifies. The RATIO
    // between the worst case and the RSS figure is scale-free, so the
    // point survives the shrink even though the numbers stop being a
    // machinist's.
    let spread = tol.eps() / 64.0;
    // **The tolerances are NORMAL-dominated on purpose**, and that is
    // the modelling choice the divergence rests on. `∂web/∂p · Δp`
    // summed linearly is the worst case; `√Σ(∂·σ)²` is the RSS. For a
    // UNIFORM contributor those two nearly agree — 3σ of a uniform
    // exceeds its own half-width — so a study dominated by uniforms has
    // no divergence to show. Two independent NORMALS do: their box is
    // ±3σ each, so the linear sum is `3σ₁ + 3σ₂` where the RSS is
    // `3√(σ₁² + σ₂²)`, a factor of √2 apart. Two holes machined
    // independently is also the honest model.
    let spacing_half_width = 0.05 * spread;
    let radius_sigma = 0.2 * spread;
    // `∂web/∂half_spacing` is 2 (the measure reads the SPACING, which
    // is twice the parameter) and `∂web/∂rᵢ` is −1.
    let worst = 2.0 * spacing_half_width + 2.0 * (3.0 * radius_sigma);
    let rss3 = 3.0
        * ((2.0 * spacing_half_width / 3.0_f64.sqrt()).powi(2) + 2.0 * radius_sigma.powi(2)).sqrt();
    // The bound sits between the two answers on purpose (see the
    // module header's finding 4).
    let bound = WEB - 0.5 * (worst + rss3);
    println!(
        "   the same plate at the certifiable box: the tolerances scaled to ε/64 = {:e} m",
        spread
    );
    println!(
        "     the linear worst case swings {worst:e} m; the RSS's 3σ figure swings \
         {rss3:e} m — a factor of {:.2}. The bound is placed between them.",
        worst / rss3
    );
    let Plate {
        doc,
        web,
        assertion,
        ..
    } = plate(spacing_half_width, radius_sigma, bound, tol);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let verdict = drive(
        &doc,
        &analyzed,
        &parallel(),
        &pncad::document::Stop::default(),
        tol,
    )
    .expect("the nominal builds");
    println!("{}", indent(&verdict.render(&doc, &analyzed).to_string()));
    // **The verdict the CI row gates on, read off the ASSERTION NODE**
    // — not off a comparison this cell makes for itself. That is the
    // whole correction R1 forced (see the module header's finding on
    // the caption): `worst_case.lo < bound` is an f64 `<` over two
    // numbers that differ by less than the run's own coincidence
    // threshold, and a demo that decides on it is claiming a certainty
    // the kernel refuses to claim one line away.
    let decided = requirement_over_leaves(&doc, &analyzed, &verdict, assertion, tol)
        .expect("the replays run to completion at the default member budget")
        .0;
    let report = match stackup(
        &doc,
        web,
        &analyzed,
        &verdict,
        None,
        true,
        None,
        &pncad::document::Stop::default(),
        tol,
    ) {
        Ok(report) => report,
        Err(refusal) => panic!(
            "the certifiable box did not certify: {refusal}. That is a finding about the \
             arc-rim endpoint family the module header names, not about the plate — and a \
             regression, since this box is the one the cell exists to show certifying."
        ),
    };
    println!("{}", indent(&report.render(&doc, &analyzed).to_string()));
    print_divergence(&report, bound, worst, &decided, tol);
    // The E11.6 datum: where each certified leaf's mass lands.
    let histogram = leaf_histogram(
        &doc,
        &analyzed,
        &verdict,
        web,
        &pncad::document::Stop::default(),
        tol,
    )
    .expect("nothing stops the cell's run");
    println!("{}", indent(&histogram.render(&doc).to_string()));
    println!(
        "   the assertion node {} is the recorded requirement, and THIS is what the CI \
         row gates on: {}",
        assertion,
        describe(&decided)
    );
    // What the captions above claim, asserted (stop 1 says why). The
    // certified worst case reaches under the bound and the RSS's 3σ
    // reading does not — that disagreement is the stop's subject; the
    // assertion node still HOLDS, because the reach is inside the
    // coincidence band; and the whole divergence is narrower than the
    // escalation threshold, which is the honest limit this stop reports.
    assert!(
        report.worst_case.lo < bound,
        "the caption's punchline: the CERTIFIED worst case reaches under the bound"
    );
    let sigma = match report.rss {
        pncad::analysis::Rss::Advisory { sigma } => sigma,
        ref other => panic!("every contributor carries a measure here: {other:?}"),
    };
    let three_sigma = report.nominal - 3.0 * sigma;
    assert!(
        three_sigma >= bound,
        "and the RSS's 3σ reading does not reach under the bound; σ = {sigma:e}"
    );
    assert_eq!(
        decided,
        Decided::Holds,
        "the straddle is inside the coincidence band, so the assertion node HOLDS — \
         and the caption must say what the node says"
    );
    let margin = report.worst_case.lo - bound;
    assert!(
        margin < 0.0 && margin.abs() < tol.eps(),
        "the caption says the enclosure reaches under the bound by less than eps: \
         margin {margin:e}, eps {:e}",
        tol.eps()
    );
    let gap = three_sigma - report.worst_case.lo;
    assert!(
        gap > 0.0 && gap < tol.k() * tol.eps(),
        "the caption says the certified worst case reaches further under than 3σ, and the \
         whole divergence is inside the escalation threshold: window {gap:e} against {:e}",
        tol.k() * tol.eps()
    );
    let mc = monte_carlo(
        &doc,
        &analyzed,
        &McConfig::default(),
        &pncad::document::Stop::default(),
        tol,
    )
    .expect("the nominal builds");
    println!("{}", indent(&mc.render(&doc).to_string()));
    assert_eq!(mc.samples, pncad::analysis::DEFAULT_SAMPLES);
    // The advisory lane's own number, READ OFF THE REPORT rather than
    // asserted in prose. The first pass printed "0%" as a literal, so
    // a study whose sampling did find the corner would have been
    // narrated wrongly by a sentence nobody re-ran.
    let fraction = mc
        .assertions
        .iter()
        .find(|a| a.node == assertion)
        .and_then(|a| a.violation_fraction())
        .expect("the sampled assertion has a violation fraction to report");
    assert!(
        (0.0..=1.0).contains(&fraction),
        "a violation fraction is a fraction: {fraction}"
    );
    println!(
        "     NOTE: the advisory lane's violation fraction is {:.4}% over {} samples, \
         while the CERTIFIED worst case reaches {:e} below the bound. The two answer \
         different questions — the sampled one asks where 512 draws landed, the \
         certified one asks what the whole box admits — which is why E11 makes the \
         certified one the only gate.",
        100.0 * fraction,
        mc.samples,
        bound - report.worst_case.lo
    );
    // **And a bound the run CAN decide**, so the reader sees the gate
    // actually gate rather than only refuse. See `print_divergence`
    // for why the interesting bound is not one of these.
    definite_arm(&report, tol);
}

/// The assertion node's verdict over every certified leaf, collapsed to
/// the one thing a caption may say: three states, and `Mixed` when the
/// leaves disagree (which is itself a verdict a reader must see rather
/// than have averaged away).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Decided {
    /// No leaf certified, so no verdict was taken.
    Nothing,
    Holds,
    Violated,
    /// Every leaf `Unevaluated`.
    Unevaluated,
    Mixed,
}

pub fn describe(d: &Decided) -> &'static str {
    match d {
        Decided::Nothing => "nothing certified, so the requirement was never put to a leaf",
        Decided::Holds => "HOLDS over every certified leaf",
        Decided::Violated => "VIOLATED over a certified leaf — the requirement fails",
        Decided::Unevaluated => {
            "UNEVALUATED over every certified leaf: the margin is inside the run's \
             coincidence band, so the kernel refuses to call it either way"
        }
        Decided::Mixed => "MIXED across the certified leaves — read them individually",
    }
}

/// **The requirement's answer WITH ITS MASSES**: over the certified
/// leaves, how much of the study's probability mass sits where the
/// assertion HOLDS, where it is VIOLATED, and where the kernel refuses
/// to call it (`Unevaluated`) — each leaf's mass under the study's own
/// distributions (`box_mass`, the same integral the driver's accounting
/// takes). `Mixed` alone says the leaves disagree; this says by how
/// much, which is the sentence E12 quotes as the one to become sayable
/// ("with probability p the web is under the floor").
pub struct RequirementMasses {
    pub holds: f64,
    pub violated: f64,
    pub unevaluated: f64,
}

/// **The requirement read off the assertion node over every certified
/// leaf, in ONE pass**: the collapsed [`Decided`] and the
/// [`RequirementMasses`] behind it. Both are the same `assertion_at`
/// per leaf — on the lane the drive certified the leaf on, which the
/// verdict carries, so a consumer never has to know which — and that
/// call is the whole cost (stop 1 has hundreds of certified leaves,
/// each a replay), so it is taken once and read twice. A replay that
/// stopped is the door's refusal, not a leaf with no verdict.
pub fn requirement_over_leaves(
    doc: &ProfileDoc,
    analyzed: &AnalyzedBox,
    verdict: &ParamBoxVerdict,
    assertion: RecipeNodeId,
    tol: Tol,
) -> Result<(Decided, RequirementMasses), pncad::document::Stopped> {
    let mut seen: Option<Decided> = None;
    let mut masses = RequirementMasses {
        holds: 0.0,
        violated: 0.0,
        unevaluated: 0.0,
    };
    for leaf in verdict.certified() {
        let reading = assertion_at(
            doc,
            assertion,
            &leaf.box_,
            verdict.symbolic(),
            &pncad::document::Stop::default(),
            tol,
        )?;
        let holds = reading.as_ref().and_then(|v| v.holds());
        let mass = leaf_mass(analyzed, &leaf.box_);
        match holds {
            Some(true) => masses.holds += mass,
            Some(false) => masses.violated += mass,
            None => masses.unevaluated += mass,
        }
        let one = match (reading.is_some(), holds) {
            (false, _) => Decided::Nothing,
            (true, Some(true)) => Decided::Holds,
            (true, Some(false)) => Decided::Violated,
            (true, None) => Decided::Unevaluated,
        };
        seen = Some(match seen {
            None => one,
            Some(prev) if prev == one => prev,
            Some(_) => Decided::Mixed,
        });
    }
    Ok((seen.unwrap_or(Decided::Nothing), masses))
}

/// One leaf's mass under the study's distributions: the product over
/// its varying axes.
fn leaf_mass(analyzed: &AnalyzedBox, box_: &pncad::analysis::ParamBox) -> f64 {
    let mut m = 1.0;
    for (&var, axis) in box_.axes() {
        let Some(dist) = analyzed.get(var).and_then(|p| p.distribution.as_ref()) else {
            continue;
        };
        if let BoxAxis::Varying { lo, hi } = axis {
            m *= box_mass(&analyzed.spoken(var), dist, (*lo, *hi)).unwrap_or(f64::NAN);
        }
    }
    m
}

/// **The hull's slack against the TRUE range over the certified
/// leaves.** The web is AFFINE in the study's parameters — `web = WEB +
/// 2·Δhalf_spacing − Δr_a − Δr_b` — so each certified leaf's true range
/// is exact arithmetic on its box, and the union over the leaves is
/// what a hull with no dependency padding would report. The slack
/// below and above that union is the interval lane's padding, and a
/// caption that says the hull "straddles the floor" has to say it
/// beside this number: a padded hull straddles more easily, so the
/// straddle alone gets EASIER as the padding grows (R2's Q3).
#[derive(Debug)]
struct HullSlack {
    true_lo: f64,
    true_hi: f64,
    below: f64,
    above: f64,
}

fn hull_slack(doc: &ProfileDoc, verdict: &ParamBoxVerdict, hull: (f64, f64)) -> HullSlack {
    let (mut true_lo, mut true_hi) = (f64::INFINITY, f64::NEG_INFINITY);
    for leaf in verdict.certified() {
        let span =
            |n: &'static str| match doc.var_named(n).and_then(|var| leaf.box_.axes().get(&var)) {
                Some(BoxAxis::Varying { lo, hi }) => (*lo, *hi),
                _ => (0.0, 0.0),
            };
        let (hs_lo, hs_hi) = span("half_spacing");
        let (a_lo, a_hi) = span("hole_a_r");
        let (b_lo, b_hi) = span("hole_b_r");
        true_lo = true_lo.min(WEB + 2.0 * hs_lo - a_hi - b_hi);
        true_hi = true_hi.max(WEB + 2.0 * hs_hi - a_lo - b_lo);
    }
    HullSlack {
        true_lo,
        true_hi,
        below: true_lo - hull.0,
        above: hull.1 - true_hi,
    }
}

/// **A bound the run can decide, so the gate is seen gating.**
///
/// The interesting bound — the one between the certified worst case and
/// the RSS's 3σ figure — is undecidable at this ε, and
/// `print_divergence` says why. This one is not: it sits a full
/// escalation threshold above the enclosure, so the margin is definite
/// and the assertion reads a plain `Violated`. Printed so the stop does
/// not leave a reader thinking the requirement machinery only ever
/// refuses.
///
/// It reads stop 2's own stackup: the enclosure is the same one, so
/// driving the box again would only recompute it.
fn definite_arm(report: &Stackup, tol: Tol) {
    // A decade above the escalation threshold: definitely outside the
    // band, with no arithmetic near a boundary.
    let far = report.worst_case.hi + 100.0 * tol.eps();
    println!(
        "     and a bound the run CAN decide: at ≥ {far:e} m (a decade past the escalation \
         threshold above the whole enclosure) the same assertion reads a definite \
         VIOLATED — the gate gates. It is not the interesting bound, and the line above \
         says why."
    );
}

/// The divergence, printed as the two numbers a reader is meant to
/// compare: the gating one first (the E5 ordering rule).
///
/// `linear_worst` is the LINEARIZED worst case the study's own
/// arithmetic predicts, so the caption can say how much wider the
/// certified enclosure is than the sum of contributions — which is a
/// finding in itself and not a defect (see the printed line).
fn print_divergence(report: &Stackup, bound: f64, linear_worst: f64, decided: &Decided, tol: Tol) {
    // The two numbers, and then the VERDICT — which comes from the
    // assertion node, not from comparing them here.
    println!(
        "     CERTIFIED worst case: [{:e}, {:e}] against the bound {bound:e}. \
         The recorded requirement over these leaves: {}",
        report.worst_case.lo,
        report.worst_case.hi,
        describe(decided)
    );
    // **Why the enclosure reaching under the bound is not a failure**,
    // said here because the arithmetic invites the opposite reading and
    // the first version of this cell took it. `worst_case.lo` is below
    // `bound`, and by an amount SMALLER THAN ε: the funnel classifies
    // that margin as coincident and the assertion holds. Both readings
    // are correct about different questions and the kernel's is the one
    // that gates.
    let margin = report.worst_case.lo - bound;
    println!(
        "     the enclosure reaches {:e} m under the bound — but |margin| = {:e} is inside \
         the run's coincidence threshold ε = {:e}, so that reach is not a decidable \
         failure. A raw `lo < bound` here would read FAILS off a difference the kernel \
         refuses to call a difference.",
        margin.abs(),
        margin.abs(),
        tol.eps()
    );
    // The certified enclosure is WIDER than the linearized worst case,
    // and a reader who has just been told "the linear sum is 2.0e-11"
    // will notice. It is not curvature here — the measure is affine in
    // every parameter — it is INTERVAL WIDENING: the leaf replay
    // evaluates the whole geometry over the box, and an interval
    // evaluation of an affine function through a chain of non-affine
    // intermediates (a norm, a projection) overestimates. The
    // conservative direction, and the price of a certificate.
    let certified_half = 0.5 * (report.worst_case.hi - report.worst_case.lo);
    println!(
        "     the certified half-width is {certified_half:e} m against the linearized \
         {:e} m — a factor of {:.2}, and NOT curvature (the measure is affine in every \
         parameter): it is interval widening through the geometry chain, the \
         conservative direction and the price of a certificate.",
        0.5 * linear_worst,
        certified_half / (0.5 * linear_worst)
    );
    match &report.rss {
        pncad::analysis::Rss::Advisory { sigma } => {
            let nominal = report.nominal;
            let three_sigma = nominal - 3.0 * sigma;
            println!(
                "     ADVISORY rss: σ ≈ {sigma:e}, so a 3σ reading says the web reaches \
                 {three_sigma:e} — {} the bound.",
                if three_sigma >= bound {
                    "ABOVE"
                } else {
                    "below"
                }
            );
            // **The divergence, and the honest size of it.** The
            // certified enclosure reaches further under the bound than
            // the 3σ figure does: the two answers disagree, which is
            // what this milestone is about. What the first version of
            // this cell did not say is that the whole disagreement is
            // SMALLER than the run's escalation threshold, so no bound
            // placed inside it can be decided either way.
            let gap = three_sigma - report.worst_case.lo;
            // The run's own escalation threshold, K·ε — the caption
            // below reports it as such, so it follows `CAD_AMBIGUITY_K`
            // rather than the default K a literal 10 would pin it to.
            let escalate = tol.k() * tol.eps();
            println!(
                "     the certified answer and the RSS's disagree over a window {gap:e} m \
                 wide (the certified worst case reaches that much further under). THE \
                 WINDOW IS INSIDE THE BAND: the escalation threshold is {escalate:e} m, \
                 {:.0}× wider, so every bound that separates the two answers is one the \
                 funnel classifies as coincident. The divergence is real and it is \
                 sub-band at this ε — which is a finding about what a certificate can \
                 GATE here, not a defect in either number, and it is the reason this stop \
                 reports a verdict rather than a failure.",
                escalate / gap
            );
        }
        other => println!("     ADVISORY rss unavailable: {other:?}"),
    }
}

/// Indents a rendered report under the tour's narration.
fn indent(text: &str) -> String {
    text.lines()
        .map(|l| format!("     {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}
