//! **The two-hole plate** (ERROR-DESIGN's worked example, M10-6 §6):
//! the tolerance study a user actually has, authored through the public
//! doors. It answers four questions, and prints what each one costs or
//! misses.
//!
//! Narration-only, like [`crate::checks`]: the subject is a REPORT and
//! its rendering is the picture.
//!
//! # Does the web keep its floor over the shop's tolerances?
//!
//! `real_study`: ±0.05 mm on where each hole's centre stands, σ = 0.01 mm on each
//! radius, and a web of 0.600 mm that must stay at least 0.500 mm. At
//! the default ε and a budget of 512 leaves, 215 certify and 297 are
//! refused, all by the budget, along the surface where the web crosses
//! the floor. The certified worst case is `[0.440, 0.760]` mm. The
//! requirement, read off the ASSERTION NODE over each certified leaf,
//! is MIXED: it HOLDS on 0.9456 of the study's mass and is VIOLATED on
//! 0.0111, the corner where the spacing is short and both holes are
//! large. The budget leaves 0.0379 unresolved, and 0.0054 is the tail
//! outside the analyzed box. A leaf whose least web is the floor itself
//! HOLDS (DESIGN `[verdicts.bound]`), and 34 are such, because the
//! splits land on that surface.
//!
//! The web is affine in the three sizes, so the cell knows the true
//! range over the certified leaves and prints the hull's padding beside
//! it: a hull that padded its way across the floor would not be the
//! study's answer.
//!
//! # How much of the study certifies in one piece?
//!
//! `ceiling`: 0.625 of each tolerance
//! ([`crate::plate::CERTIFIABLE_FRACTION`]), at every ε. The symbolic
//! tier (ERROR-DESIGN E12) proves each of the plate's certification
//! identities at any width, so what is left to bound a box is the
//! study's own margin, `web − floor = 1e-4 + 2·Δhs − Δr_a − Δr_b`. Each
//! size enters it once, the assertion reads it exactly, and at 0.625
//! the box's worst corner stands on the floor.
//!
//! That is a fact about this plate and not about every part: a document
//! with an identity that the tier does not prove certifies over a box a
//! few hundred ε wide
//! (`work/tier/plate-ceiling-is-now-the-scaffold-pushforward.md`).
//!
//! # Why is the certified worst case not the RSS's?
//!
//! `rss_against_worst_case`: the same holes, σ = 0.01 mm on each radius,
//! bored on a jig that puts each centre within ±0.005 mm, and a web that
//! must stay at least 0.550 mm. Three sizes vary, and the web falls by
//! 0.010 + 0.030 + 0.030 mm when each is at its worst at once:
//!
//! - **the certified worst case** adds the three, and reaches 0.530 mm;
//! - **the RSS** adds their squares, because independent sizes seldom
//!   all go wrong together, and its 3σ figure is 0.554 mm.
//!
//! So the RSS says that the floor holds. The certified lane finds the
//! corner of the box where it fails, with the spacing short and both
//! holes large, and says how much of the study's mass is proven to stand
//! there. Both are right: the corner is 1/54 of the box, and far less of
//! the parts. Only the second is a proof, so only it gates (ERROR-DESIGN
//! E11).
//!
//! The disagreement needs sizes whose box is wider than their spread. A
//! uniform size's 3σ is wider than its box, so over the first study,
//! where the spacing's uniform ±0.05 mm leads, the RSS reaches further
//! down than the worst case does.
//!
//! The verdict comes from the assertion node, through
//! `analysis::assertion_at`, and never from `worst_case.lo < bound`:
//! that is an `f64` comparison, of two numbers that may differ by less
//! than ε. A corner whose depth under the floor is inside the escalation
//! band stays unresolved, as it does here at ε = 1e-6.
//!
//! # How far may the holes move?
//!
//! `spacing_range` asks `certified_range` of the plate with its holes
//! cut ([`crate::plate::cut_plate`]). The study's own document reads
//! the web off the hole extrudes and never subtracts them; `cut_wall`
//! holds the two to one web, over a box that both certify.
//!
//! Beside each certified answer the Monte-Carlo lane answers the same
//! question advisorily, labeled, with its count and seed.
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
//!    is that `Debug` prints masses as `Ok(0.9973002039367398)` and a
//!    verdict as a struct dump.
//! 4. **The assertion's bound is placed by the demo, not by a
//!    designer.** The second study's 0.550 mm stands between the RSS's
//!    3σ figure and the certified worst case on purpose: that interval is
//!    where the two disagree, and the disagreement is the subject.
//! 5. **"How much of the study meets the requirement" is a loop.** The
//!    drive hands back leaves, `assertion_at` answers one leaf, and
//!    `box_mass` prices one axis, so `requirement_over_leaves` walks the
//!    first, multiplies the third, and brings its own threads
//!    (`work/doctail/a-requirements-masses-over-a-drive-are-summed-by-its-reader.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use pncad::analysis::{
    AnalysisPolicy, AnalyzedBox, AssertionVerdict, BoxAxis, Deciding, DriveConfig, MassBudget,
    McConfig, ParamBox, ParamBoxVerdict, RangeBudget, RangeField, RangeSeed, RefusalReason,
    Stackup, StackupRefusal, analyzed_box, assertion_at, box_mass, certified_range, drive,
    leaf_histogram, monte_carlo, render_sensitivity, stackup,
};
use pncad::document::{ProfileDoc, RecipeNodeId};
use pncad::geom_core::{Interval, Tol};

use crate::plate::{
    CERTIFIABLE_FRACTION, PLATE_LENGTH, Plate, RADIUS, RADIUS_SIGMA, SPACING, SPACING_HALF_WIDTH,
    WEB, WEB_BOUND, cut_plate, plate,
};

/// The most the hull may exceed the true range over the certified
/// leaves, in metres: rounding of a sub-millimetre length at the
/// default ε (measured `9.76e-19` below and `8.67e-19` above), and
/// looser ceilings at the other ε rows.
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
fn parallel() -> DriveConfig {
    DriveConfig {
        parallel: true,
        ..DriveConfig::default()
    }
}

/// The tour's tolerance cell.
pub fn narration(tol: Tol) {
    real_study(tol);
    ceiling(tol);
    rss_against_worst_case(tol);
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
        (verdict, built)
    };
    let (at, built) = whole(CERTIFIABLE_FRACTION);
    assert_eq!(
        at.receipt().certified,
        1,
        "the plate certifies whole at {CERTIFIABLE_FRACTION} of its study: {:?}",
        at.refused()
    );
    // The web over that leaf is the pair of ends the density sheet
    // prints, to the quantile's hair.
    let web = stackup(
        &built.doc,
        built.web,
        &analyzed_box(&built.doc, &AnalysisPolicy::default()),
        &at,
        None,
        true,
        None,
        &pncad::document::Stop::default(),
        tol,
    )
    .expect("a certified leaf answers")
    .worst_case;
    let (least, greatest) = crate::plate::certified_web();
    assert!(
        (web.lo - least).abs() < 1.0e-9 && (web.hi - greatest).abs() < 1.0e-9,
        "the leaf encloses the web in {web:?}, and the sheet prints [{least:e}, {greatest:e}]"
    );
    let beyond = flip + 3.0 * tol.eps() / swing;
    let (past, Plate { assertion, .. }) = whole(beyond);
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
        "   the widest box that certifies whole, driven: {CERTIFIABLE_FRACTION:.6} of each \
         tolerance certifies in one leaf, with the web in [{:.6}, {:.6}] mm, and {beyond:.6} does \
         not, stopped by the web's floor",
        web.lo * 1e3,
        web.hi * 1e3
    );
}

/// How many intervals [`spacing_range`] replays: under a minute of them
/// on one core (the cell prints its own time), which prove each side to within a twentieth of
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
/// certifies, as the study's own document does.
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
        "   the real study: web nominal {:.4} mm, asserted >= {:.4} mm, over ±0.05 mm on \
         each hole's centre and σ = 0.01 mm on each radius",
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
    // each certified leaf.
    let answers = answers_over_leaves(&doc, &verdict, assertion, tol)
        .expect("the replays run to completion at the default member budget");
    let (decided, masses) = requirement_over_leaves(&analyzed, &verdict, &answers);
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
            // The header says which way the RSS errs on this study.
            assert!(
                three_sigma_low(&report) < report.worst_case.lo,
                "a uniform size leads this study, so the RSS reaches further down than the \
                 worst case: {:?}",
                report.rss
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
            answers_are_the_sums(&doc, &verdict, assertion, &answers, WEB_BOUND, tol);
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
                "     WHY it certifies: the symbolic identity tier (E12) proves every one of this \
                 plate's certification identities at any width, so a leaf is bounded by the \
                 study's own margin and nothing else: web − floor = 1e-4 + 2·Δhs − Δr_a − Δr_b, \
                 which is affine and which the assertion reads exactly. One leaf certifies {:.3} \
                 of each tolerance, where its worst corner has the web on the floor. Past that \
                 the LEAVES certify on both sides of the floor, and every refusal above is the \
                 leaf budget, along the surface where the web crosses it.",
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
                "     This is NOT the expected answer: this study certifies (the module \
                 header carries the numbers). A refusal here means the arc family's identity \
                 residuals are bounding the plate \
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

/// The second study's tolerance on where each hole's centre stands: a
/// jig's ±0.005 mm.
const JIG_HALF_WIDTH: f64 = 5.0e-6;
/// The second study's floor for the web, in metres (0.55 mm).
const JIG_FLOOR: f64 = 5.5e-4;

/// **The plate bored on a jig**: [`RADIUS_SIGMA`] on each radius,
/// [`JIG_HALF_WIDTH`] on each centre, and a web of at least
/// [`JIG_FLOOR`].
pub fn jig_study(tol: Tol) -> Plate {
    plate(JIG_HALF_WIDTH, RADIUS_SIGMA, JIG_FLOOR, tol)
}

/// The jig study's leaf budget. The driver halves the box towards the
/// floor, and these are the fewest leaves at which a whole leaf of the
/// corner lies under it. A larger budget moves mass out of the
/// unresolved column and changes no answer.
const JIG_LEAVES: usize = 41;

/// The web that the RSS's 3σ figure reaches down to.
fn three_sigma_low(report: &Stackup) -> f64 {
    match report.rss {
        pncad::analysis::Rss::Advisory { sigma } => report.nominal - 3.0 * sigma,
        ref other => panic!("every contributor carries a measure here: {other:?}"),
    }
}

/// **Stop 2 — the certified worst case and the RSS's 3σ figure, side by
/// side**,
/// over [`jig_study`], with a floor that stands between them.
///
/// The web is affine in the three sizes, so every answer here is known
/// without the kernel, and each is held to that: the two figures to the
/// sums above, each leaf's verdict to the web's range over it, and the
/// leaves under the floor to the share of the box that the floor cuts
/// off.
pub fn rss_against_worst_case(tol: Tol) {
    // What each size takes off the web at its worst, and its standard
    // deviation there: a uniform's is its half-width over √3.
    let (centres, radius) = (2.0 * JIG_HALF_WIDTH, 3.0 * RADIUS_SIGMA);
    let least = WEB - (centres + 2.0 * radius);
    let rss_least =
        WEB - 3.0 * ((centres / 3.0_f64.sqrt()).powi(2) + 2.0 * RADIUS_SIGMA.powi(2)).sqrt();
    println!(
        "   the plate bored on a jig: ±{:.3} mm on each hole's centre, σ = {:.2} mm on each \
         radius, web asserted >= {:.4} mm",
        JIG_HALF_WIDTH * 1e3,
        RADIUS_SIGMA * 1e3,
        JIG_FLOOR * 1e3
    );
    let Plate {
        doc,
        web,
        assertion,
        ..
    } = jig_study(tol);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let stop = pncad::document::Stop::default();
    let budget = DriveConfig {
        max_leaves: JIG_LEAVES,
        ..parallel()
    };
    let verdict = drive(&doc, &analyzed, &budget, &stop, tol).expect("the nominal builds");
    println!("{}", indent(&verdict.render(&doc, &analyzed).to_string()));
    let answers = answers_over_leaves(&doc, &verdict, assertion, tol)
        .expect("the replays run to completion at the default member budget");
    let (decided, masses) = requirement_over_leaves(&analyzed, &verdict, &answers);
    let report = stackup(&doc, web, &analyzed, &verdict, None, true, None, &stop, tol)
        .unwrap_or_else(|refusal| panic!("most of the box certifies: {refusal}"));
    println!("{}", indent(&report.render(&doc, &analyzed).to_string()));

    let three_sigma = three_sigma_low(&report);
    // The analyzed box is a normal's quantile, a hair under 3σ.
    let hair = 1.0e-9;
    assert!(
        (three_sigma - rss_least).abs() < hair,
        "the RSS's 3σ figure is the root-sum-square: {three_sigma:e} m against {rss_least:e} m"
    );
    assert!(
        three_sigma > JIG_FLOOR && least < JIG_FLOOR,
        "the floor stands between the two answers"
    );
    answers_are_the_sums(&doc, &verdict, assertion, &answers, JIG_FLOOR, tol);
    let corner_is_under = the_floor_cuts_off_its_share(&doc, &verdict, &answers);
    if corner_is_under {
        assert_eq!(
            decided,
            Decided::Mixed,
            "the floor fails at the corner alone"
        );
        assert!(
            (report.worst_case.lo - least).abs() < hair,
            "the certified worst case is the linear sum: {:e} m against {least:e} m",
            report.worst_case.lo
        );
    } else {
        assert_eq!(
            decided,
            Decided::Holds,
            "the corner is unresolved, and the rest holds"
        );
    }
    println!(
        "     ADVISORY rss: at 3σ the web reaches {:.4} mm, ABOVE the {:.4} mm floor. It adds \
         the sizes' squares, for independent sizes seldom all go wrong together.",
        three_sigma * 1e3,
        JIG_FLOOR * 1e3
    );
    let unresolved = 1.0 - masses.holds - masses.violated;
    if corner_is_under {
        println!(
            "     CERTIFIED worst case: the web reaches {:.4} mm, BELOW the floor. It adds the \
             sizes themselves, for the box admits all three at their worst at once.",
            report.worst_case.lo * 1e3
        );
        println!(
            "   the assertion node {assertion} is the recorded requirement, and THIS gates: {}. \
             The floor is proven to hold on {:.4} of the study's mass and to fail on {:.1e} of \
             it, the corner with the spacing short and both holes large; {:.4} is in leaves the \
             budget left or in the tail outside the box. The RSS is no proof that the floor \
             holds, and here it does not.",
            describe(&decided),
            masses.holds,
            masses.violated,
            unresolved
        );
    } else {
        println!(
            "     CERTIFIED: the corner of the box reaches {:.4} mm by the linear sum, and at \
             this ε it is not decided: the escalation threshold, {:.4} mm, is wider than the \
             corner's leaf is deep under the floor. The floor is proven to hold on {:.4} of the \
             study's mass, and {:.4} is unresolved.",
            least * 1e3,
            tol.k() * tol.eps() * 1e3,
            masses.holds,
            unresolved
        );
    }

    // The E11.6 datum: where each certified leaf's mass lands.
    let histogram =
        leaf_histogram(&doc, &analyzed, &verdict, web, &stop, tol).expect("nothing stops the run");
    println!("{}", indent(&histogram.render(&doc).to_string()));
    let mc =
        monte_carlo(&doc, &analyzed, &McConfig::default(), &stop, tol).expect("the nominal builds");
    println!("{}", indent(&mc.render(&doc).to_string()));
    let sampled = mc
        .assertions
        .iter()
        .find(|a| a.node == assertion)
        .expect("the sampled assertion has a row");
    println!(
        "     {} of {} draws fell under the floor: a sample may or may not meet the corner, and \
         proves nothing about it either way",
        sampled.violated, mc.samples
    );
}

/// Rounding of a sub-millimetre length, in metres.
const ROUNDING: f64 = 1.0e-15;

/// **Each leaf answers as the web's own range over it says** (`web_over`,
/// arithmetic on the box and no kernel). The floor holds over a leaf
/// whose least web is no more than ε short of it. It fails over one whose
/// greatest is past the escalation threshold `K·ε` under it. A leaf that
/// is neither crosses the floor, and only such a leaf is left to the
/// budget, stopped by the assertion node.
fn answers_are_the_sums(
    doc: &ProfileDoc,
    verdict: &ParamBoxVerdict,
    assertion: RecipeNodeId,
    answers: &[Answer],
    floor: f64,
    tol: Tol,
) {
    let by_hand = |(lo, hi): (f64, f64)| {
        if lo >= floor - tol.eps() - ROUNDING {
            Some(true)
        } else {
            (hi < floor - tol.k() * tol.eps()).then_some(false)
        }
    };
    for (leaf, answer) in verdict.certified().iter().zip(answers) {
        let web = web_over(doc, &leaf.box_);
        let answer = answer.as_ref().and_then(|v| v.holds());
        assert!(
            answer.is_some() && answer == by_hand(web),
            "the web over this leaf is {web:?} m against {floor:e} m, and the node answers \
             {answer:?}"
        );
    }
    for leaf in verdict.refused() {
        let web = web_over(doc, &leaf.box_);
        let crosses = matches!(
            &leaf.reason,
            RefusalReason::Budget { stopped_on: Some(Deciding { node, .. }), .. }
                if *node == assertion
        );
        assert!(
            crosses && by_hand(web).is_none(),
            "the budget leaves only what crosses the floor: {web:?} m against {floor:e} m, {:?}",
            leaf.reason
        );
    }
}

/// **The floor cuts 1/54 off the jig study's box**, and the leaves say
/// so: the ones under the floor hold no more of it than that, and with
/// the ones left to the budget no less. Answers whether the box's worst
/// corner is in a leaf proven under the floor.
///
/// The share is a tetrahedron's. The corner is 0.02 mm under the floor,
/// and the web's three terms span 0.02, 0.06 and 0.06 mm over the box, so
/// it is `0.02³ / 6` of `0.02 · 0.06 · 0.06`.
fn the_floor_cuts_off_its_share(
    doc: &ProfileDoc,
    verdict: &ParamBoxVerdict,
    answers: &[Answer],
) -> bool {
    let root = verdict.root();
    let share = |leaf: &ParamBox| {
        leaf.varying()
            .map(|(var, lo, hi)| (hi - lo) / root.get(var).map_or(f64::NAN, BoxAxis::width))
            .product::<f64>()
    };
    let under: Vec<&ParamBox> = verdict
        .certified()
        .iter()
        .zip(answers)
        .filter(|(_, answer)| answer.as_ref().and_then(|v| v.holds()) == Some(false))
        .map(|(leaf, _)| &leaf.box_)
        .collect();
    let proven: f64 = under.iter().map(|leaf| share(leaf)).sum();
    let left: f64 = verdict.refused().iter().map(|leaf| share(&leaf.box_)).sum();
    assert!(
        proven <= 1.0 / 54.0 && 1.0 / 54.0 <= proven + left,
        "the floor cuts 1/54 off the box: {proven} is proven under it and {left} is left"
    );
    let corner = web_over(doc, root).0;
    under
        .iter()
        .any(|leaf| web_over(doc, leaf).0 - corner < ROUNDING)
}

/// The assertion node's verdict over every certified leaf, collapsed to
/// the one thing a caption may say: three states, and `Mixed` when the
/// leaves disagree (which is itself a verdict a reader must see rather
/// than have averaged away).
#[derive(Debug, Clone, Copy, PartialEq)]
enum Decided {
    /// No leaf certified, so no verdict was taken.
    Nothing,
    Holds,
    Violated,
    /// Every leaf `Unevaluated`.
    Unevaluated,
    Mixed,
}

fn describe(d: &Decided) -> &'static str {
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
struct RequirementMasses {
    holds: f64,
    violated: f64,
    unevaluated: f64,
}

/// What the assertion node answered over one leaf.
type Answer = Option<AssertionVerdict<Interval>>;

/// **The assertion node's answer over each certified leaf**, in the
/// drive's order: one `assertion_at` a leaf, on the lane the drive
/// certified it on, which the verdict carries. Each is a replay, and
/// stop 1 has hundreds, so they run on every core. A replay that stopped
/// is the door's refusal, not a leaf with no verdict.
fn answers_over_leaves(
    doc: &ProfileDoc,
    verdict: &ParamBoxVerdict,
    assertion: RecipeNodeId,
    tol: Tol,
) -> Result<Vec<Answer>, pncad::document::Stopped> {
    let cores = std::thread::available_parallelism().map_or(1, usize::from);
    let each = verdict.certified().len().div_ceil(cores).max(1);
    std::thread::scope(|scope| {
        let runs: Vec<_> = verdict
            .certified()
            .chunks(each)
            .map(|leaves| {
                scope.spawn(move || {
                    leaves
                        .iter()
                        .map(|leaf| {
                            assertion_at(
                                doc,
                                assertion,
                                &leaf.box_,
                                verdict.symbolic(),
                                &pncad::document::Stop::default(),
                                tol,
                            )
                        })
                        .collect::<Vec<_>>()
                })
            })
            .collect();
        runs.into_iter()
            .flat_map(|run| run.join().expect("a replay does not panic"))
            .collect()
    })
}

/// **The requirement read off the assertion node over every certified
/// leaf**: the collapsed [`Decided`] and the [`RequirementMasses`] behind
/// it.
fn requirement_over_leaves(
    analyzed: &AnalyzedBox,
    verdict: &ParamBoxVerdict,
    answers: &[Answer],
) -> (Decided, RequirementMasses) {
    let mut seen: Option<Decided> = None;
    let mut masses = RequirementMasses {
        holds: 0.0,
        violated: 0.0,
        unevaluated: 0.0,
    };
    for (leaf, reading) in verdict.certified().iter().zip(answers) {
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
    (seen.unwrap_or(Decided::Nothing), masses)
}

/// One leaf's mass under the study's distributions: the product over
/// its varying axes.
fn leaf_mass(analyzed: &AnalyzedBox, box_: &ParamBox) -> f64 {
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

/// The web's exact range over a box of the plate's three sizes, by
/// hand: `WEB + 2·Δhalf_spacing − Δr_a − Δr_b`, each at the end that
/// serves.
fn web_over(doc: &ProfileDoc, sizes: &ParamBox) -> (f64, f64) {
    let span = |n: &'static str| match doc.var_named(n).and_then(|var| sizes.get(var)) {
        Some(BoxAxis::Varying { lo, hi }) => (*lo, *hi),
        _ => (0.0, 0.0),
    };
    let (hs, a, b) = (span("half_spacing"), span("hole_a_r"), span("hole_b_r"));
    (WEB + 2.0 * hs.0 - a.1 - b.1, WEB + 2.0 * hs.1 - a.0 - b.0)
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
    let (true_lo, true_hi) = verdict
        .certified()
        .iter()
        .map(|leaf| web_over(doc, &leaf.box_))
        .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), (a, b)| {
            (lo.min(a), hi.max(b))
        });
    HullSlack {
        true_lo,
        true_hi,
        below: true_lo - hull.0,
        above: hull.1 - true_hi,
    }
}

/// Indents a rendered report under the tour's narration.
fn indent(text: &str) -> String {
    text.lines()
        .map(|l| format!("     {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}
