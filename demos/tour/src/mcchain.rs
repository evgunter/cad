//! **The chain's Monte-Carlo density sheet** — an angular error at
//! four joints, and what it does to the link that has to reach the
//! target.
//!
//! Same document as [`crate::chaintol`] (both take it from
//! [`crate::chain`]), same study: σ = 0.01 rad at every joint,
//! independently. That cell measures what the CERTIFIED lane can say
//! about it. This one draws the population the advisory number is a
//! summary of, and its subject is the one Ev asked for: the dispersion
//! GROWS down the chain, because joint `j`'s error is a rotation of
//! everything below it and the last link has the longest lever.
//!
//! The growth is a prediction, not an impression. With one law at
//! every joint the lateral spread at pin `k` is `L·σ·sqrt(Σ (k−j)²)`
//! over the joints above it, which is `1 : 2.24 : 3.74 : 5.48` for
//! four links — and the cell prints the MEASURED spread beside it, so
//! the sheet's fan is checked against arithmetic rather than admired.
//!
//! # What is actually drawn, and what is not
//!
//! **Every polygon on the sheet is the outline of a bar the kernel
//! built**, walked off that body's own cap face: its outer loop's
//! half-edges in traversal order, each half-edge's start vertex read
//! back through `topo::readback::vertex_point`, projected to the
//! sketch plane. Not the placement the parameters imply, and not a
//! re-derivation of the forward kinematics — if the placement chain
//! moved a link somewhere else, the sheet would draw it there.
//! Likewise every pin is a `Surface::Cylinder` read off the body that
//! sample built, exactly as [`crate::mcplate`]'s holes are.
//!
//! The TARGET pin is drawn once, because it is a literal in the
//! document and does not vary: it is the datum the tip's position is
//! measured against, and a target that moved would be a different
//! study.
//!
//! # Why a second sheet module rather than one generalised drawing
//!
//! [`crate::mcplate`] is untouched by this unit, which is the unit's
//! own scope line and not an accident of laziness: its sheet is a
//! COMMITTED artifact that has to stay byte-identical, and a shared
//! drawing module would put every future edit to this cell's layout
//! one refactor away from moving the plate's pixels. What the two
//! would actually share is `esc`, `text` and a metres-to-pixels map —
//! about sixty lines — while their subjects share nothing: the plate
//! draws two circles per sample at one scale and dimensions a web;
//! this draws four walked polygons and five pins per sample, at a
//! forty-eight millimetre extent, and dimensions a spread per joint.
//! Two modules, and the duplication named rather than hidden.
//!
//! # The claim the picture makes, and how it is checked
//!
//! Not "samples from the same laws" — **this run's samples**. Each one
//! comes from `mc::sample_offsets(doc, analyzed, config, i)`, and the cell
//! then holds itself to it. Two checks, and what each one can see is
//! worth stating exactly, because the review measured it:
//!
//! 1. **The MEASURE.** The cell reduces its own replay's tip-position
//!    readings through the lane's own `analysis::summarize` — the
//!    function that produced the report, not a transcription of it —
//!    and requires the mean, the spread and both extremes to equal
//!    `monte_carlo`'s bit for bit. Measured granularity: a `+1` or
//!    `+10` ulp change to one sample's position is absorbed by the
//!    reduction's own rounding; `+1000` ulp (`1.08e-16` m) reds. So
//!    this says the cell replayed the lane's draws and read the same
//!    measure, not that every drawn value is right.
//! 2. **The DRAWN COORDINATES.** The four reductions above never touch
//!    them: the bars' corners and the pins' centres are 10,752 values
//!    per run, and a one-millimetre displacement of every one of them
//!    passed check 1 and the growth assertion alike. So the sheet is
//!    parsed BACK: every `<polygon>` and every pin dot is read out of
//!    the finished SVG, run through the inverse of the panel map it
//!    was drawn with, and required to be the replay's own coordinate
//!    to within the precision the file was written at
//!    ([`check_drawn`]). That is the projector, tested through its
//!    output.
//!
//! If either differs the tour fails here rather than shipping a
//! picture of a different population.
//!
//! # What was awkward to write, stated rather than smoothed over
//!
//! Per `memories/demo-purpose.md`:
//!
//! 1. **A link's outline has no read-back door.** There is
//!    `readback::face_pose` for a face's frame and
//!    `readback::vertex_point` for a vertex, and nothing in between:
//!    "give me this planar face's boundary points" is assembled here
//!    out of `face.outer`, `Body::get_loop`, `LoopBoundary::Cycle`,
//!    `Body::loop_cycle`, `Body::get_half_edge` and the vertex door —
//!    six calls and a hand-written traversal, at the demo layer, to
//!    ask a solid modeller where the corners of a rectangle went.
//!    [`crate::uvdump`] walks the same six for its chart images.
//! 2. **Which face is the cap is the consumer's problem.** The bars
//!    are placed by rotations about `+z`, so a cap's normal is `±z`
//!    and every side's lies in the sketch plane — two classes that are
//!    exactly known, not measured. The cell separates them at `|n_z| >
//!    1/2`, which is a classification of a known dichotomy rather than
//!    a tolerance decision, and says so here because an unexplained
//!    float threshold in a demo is indistinguishable from one.
//! 3. **A per-sample replay is a full rebuild** — [`crate::mcplate`]'s
//!    note, with a longer document under it: a changed joint angle
//!    changes the content key of every node below it, which for this
//!    chain is most of the chain.
//! 4. **The advisory lane carries no census.** `monte_carlo` reduces
//!    each draw to measures and assertion verdicts, and the `⊔`
//!    census — the door that says two links interpenetrate — is not
//!    among them, so this cell replays every draw and runs the check
//!    registry on it itself (`work/sym/the-advisory-lane-counts-no-interference.md`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use pncad::analysis::{
    AnalysisPolicy, DEFAULT_SAMPLES, McConfig, analyzed_box, monte_carlo, sample_offsets, summarize,
};
use pncad::document::{
    CancelToken, EvalOptions, Evaluation, RecipeNodeId, ValuePayload, VarId, evaluate,
};
use pncad::geom::Surface;
use pncad::geom_core::Tol;
use pncad::tolerance::DEFAULT_EPS;
use pncad::topo::{Body, LoopBoundary};

use crate::chain::{
    CERTIFIED_PIN_BOX, Chain, JOINT_SIGMA, JointCensus, LINK_HEIGHT, LINK_LENGTH, LINKS,
    PIN_RADIUS, POSITION_BOUND, bent, census, joint_name, pin_axis, study,
};

/// Metres to millimetres, for every printed number.
const MM: f64 = 1e3;

// ---- the sheet's geometry, in px --------------------------------

const SHEET_W: f64 = 1120.0;
const SHEET_H: f64 = 936.0;
const WIDE_W: f64 = 1088.0;
const WIDE_H: f64 = 230.0;
const ZOOM_W_PX: f64 = 380.0;
const ZOOM_H_PX: f64 = 340.0;
const MARGIN_X: f64 = 16.0;
const WIDE_Y: f64 = 148.0;
const ZOOM_Y: f64 = WIDE_Y + WIDE_H + 60.0;
/// Where the per-joint table starts, in px from the left.
const TABLE_X: f64 = MARGIN_X + ZOOM_W_PX + 40.0;
/// Where the per-joint table's columns start, in px from `TABLE_X`.
const COL_X: [f64; 7] = [0.0, 40.0, 104.0, 210.0, 352.0, 414.0, 480.0];

/// The tip panel's window WIDTH, in metres: how much of the part the
/// zoom shows, centred on the NOMINAL tip. Sized to hold the whole
/// cloud plus the 1 mm position band with room to read it.
const ZOOM_WINDOW: f64 = 8.0e-3;

/// Per-sample stroke opacity, chosen so a column the fan visits a
/// dozen times reads as grey and one it visits once is nearly
/// invisible — a density, not a silhouette.
const SAMPLE_ALPHA: f64 = 0.04;

/// The floor, in px, each side of a certified box is drawn at — see
/// `Panel::certified_box` for why it has one.
const CERTIFIED_MIN_PX: f64 = 5.0;

/// The certified boxes' stroke; [`check_certified`] finds them by it.
const CERTIFIED_STROKE: &str = "#0f766e";

/// Which sides of the TIP's certified box, at `px_per_m`, are drawn at
/// the [`CERTIFIED_MIN_PX`] floor rather than to scale. The tip's box is
/// the largest, so a side floored there is floored at every pin.
fn floored_sides(px_per_m: f64) -> &'static str {
    let (dx, dy) = CERTIFIED_PIN_BOX[LINKS];
    match (
        2.0 * dx * px_per_m < CERTIFIED_MIN_PX,
        2.0 * dy * px_per_m < CERTIFIED_MIN_PX,
    ) {
        (true, true) => "both sides",
        (true, false) => "the side along the chain",
        (false, true) => "the side across the chain",
        (false, false) => "neither side",
    }
}

/// **Does the published certified box apply to THIS run?**
///
/// [`CERTIFIED_PIN_BOX`] is measured at the compiled default ε and
/// pinned there (`demo-tour certified`), so the sheet draws it only at
/// that ε: at another ε it is a measurement this run did not take.
///
/// Answered by the ε and not by the certified lane, because this cell
/// is the ADVISORY half and draws without driving the certified one.
fn certified_box_applies(tol: Tol) -> bool {
    tol.eps() == DEFAULT_EPS
}

/// The radius, in px, of the dot that marks one pin's axis point.
/// Named because [`check_drawn`] finds those circles by it — it is the
/// one radius on the sheet that is a literal rather than a scaled
/// length, so `r="1.3"` identifies a drawn pin centre and nothing
/// else.
const PIN_DOT_PX: f64 = 1.3;

/// One sample, as the sheet needs it: the bars and pins the kernel
/// built, and the tip position it measured.
struct Sample {
    /// Per link, its cap face's corners in the sketch plane, in the
    /// loop's own traversal order.
    bars: Vec<Vec<(f64, f64)>>,
    /// Per joint pin (base first, tip last), its centre — the stored
    /// `Cylinder`'s axis point of the body that sample built.
    pins: Vec<(f64, f64)>,
    /// The tip-position `Measure`'s value at this sample.
    position: f64,
    /// Each joint's angle at this sample (its nominal plus the draw),
    /// joint 1 first, in radians.
    joints: Vec<f64>,
    /// What the product's `⊔` census reported at this sample
    /// ([`census`]).
    census: JointCensus,
}

/// The body a node evaluated to.
fn body_at(ev: &Evaluation<f64>, id: RecipeNodeId, tol: Tol) -> Body<f64> {
    let payload = &ev.value(id).expect("the node evaluated").payload;
    match payload.one_body() {
        Some(Some(b)) => pncad::topo::Body::clone(&crate::world::in_its_space(b, tol)),
        _ => panic!("a placed link evaluates to a body, got {payload:?}"),
    }
}

/// **The bar's outline, walked off the body it was built into.** The
/// cap face — the one whose normal is `±z`, at the lower `z` of the
/// two — then its outer loop's cycle, then each half-edge's start
/// vertex, projected to the sketch plane.
fn bar_outline(body: &Body<f64>) -> Vec<(f64, f64)> {
    let mut cap: Option<(f64, Vec<(f64, f64)>)> = None;
    for (fk, face) in body.faces() {
        let Ok(Surface::Plane { frame, .. }) = body.face_surface(fk) else {
            continue;
        };
        let (origin, normal) = (frame.origin(), frame.axis());
        // The caps' normal is `+z` or `-z` and every side's lies in the
        // sketch plane, so this separates two exactly-known classes.
        if normal.z.abs() <= 0.5 {
            continue;
        }
        let lp = body.get_loop(face.outer).expect("the face's outer loop");
        let LoopBoundary::Cycle { first } = lp.boundary else {
            panic!("a bar's cap face bounds a cycle, not a lone vertex");
        };
        let cycle = body.loop_cycle(first).expect("the cap's loop closes");
        let corners: Vec<(f64, f64)> = cycle
            .iter()
            .map(|hek| {
                let he = body.get_half_edge(*hek).expect("a live half-edge");
                let p = pncad::topo::readback::vertex_point(body, he.start)
                    .expect("a corner vertex has a stored point");
                (p.x, p.y)
            })
            .collect();
        if cap.as_ref().is_none_or(|(z, _)| origin.z < *z) {
            cap = Some((origin.z, corners));
        }
    }
    let (_, corners) = cap.expect("an extruded bar has a cap face");
    assert_eq!(
        corners.len(),
        4,
        "the bar's cap is the extruded rectangle, four corners"
    );
    corners
}

/// The whole replay: sample `i`'s draws placed by an ordinary value
/// edit, the document evaluated there, and every bar, pin and the
/// tip's position read back out of it.
fn replay(base: &Chain, samples: usize, config: &McConfig, tol: Tol) -> Vec<Sample> {
    let analyzed = analyzed_box(&base.doc, &AnalysisPolicy::default());
    let nominal: BTreeMap<VarId, f64> = analyzed
        .varying()
        .map(|(var, p)| (var, p.nominal))
        .collect();
    assert_eq!(
        nominal.len(),
        base.bars.len(),
        "the study's only varying parameters are its joints"
    );

    (0..samples)
        .map(|i| {
            let offsets = sample_offsets(&base.doc, &analyzed, config, i)
                .expect("the study's laws are sampleable");
            // Each joint at its nominal plus this sample's draw, the
            // value `monte_carlo` evaluated it at.
            let joints: Vec<f64> = (1..=base.bars.len())
                .map(|k| {
                    let var = base
                        .doc
                        .var_named(joint_name(k).as_str())
                        .expect("every joint is declared");
                    nominal[&var] + offsets[&var]
                })
                .collect();
            let (doc, ev) = bent(base, &joints, tol);
            let bars = base
                .bars
                .iter()
                .map(|id| bar_outline(&body_at(&ev, *id, tol)))
                .collect();
            let pins = base
                .pins
                .iter()
                .map(|id| pin_axis(&body_at(&ev, *id, tol)))
                .collect();
            let position = match &ev
                .value(base.measure)
                .expect("the measure evaluated")
                .payload
            {
                ValuePayload::Measure { value, .. } => *value,
                other => panic!("the tip-position node is a measure, got {other:?}"),
            };
            Sample {
                bars,
                pins,
                position,
                census: census(base, &doc, &ev, tol),
                joints,
            }
        })
        .collect()
}

/// One joint pin's dispersion over the run, in metres.
struct Spread {
    /// The pin's index along the chain: 0 is the base pin, `LINKS` the
    /// tip.
    index: usize,
    /// The nominal position, which is where the pin sits with every
    /// joint at zero.
    nominal: (f64, f64),
    /// σ of the LATERAL deviation — the component across the chain's
    /// nominal axis, which is what "dispersed" means here.
    sigma_y: f64,
    /// The lateral deviation's extremes.
    lo: f64,
    hi: f64,
}

/// The per-pin spreads, measured over the replay.
fn spreads(samples: &[Sample]) -> Vec<Spread> {
    let pins = samples[0].pins.len();
    (0..pins)
        .map(|index| {
            let nominal = (index as f64 * LINK_LENGTH, 0.0);
            let ys: Vec<f64> = samples.iter().map(|s| s.pins[index].1).collect();
            let (_, sigma_y, lo, hi) = summarize(&ys);
            Spread {
                index,
                nominal,
                sigma_y,
                lo,
                hi,
            }
        })
        .collect()
}

/// The tour's chain density cell: the replay, the bit-equality check
/// against the lane's own report, the narration, and the sheet.
///
/// Returns the SVG so the caller owns where it lands.
pub fn narration(tol: Tol) -> String {
    let base = study(LINKS, tol);
    let analyzed = analyzed_box(&base.doc, &AnalysisPolicy::default());
    let config = McConfig {
        samples: DEFAULT_SAMPLES,
        parallel: false,
        ..McConfig::default()
    };

    let report = monte_carlo(
        &base.doc,
        &analyzed,
        &config,
        &pncad::document::Stop::default(),
        tol,
    )
    .expect("the nominal builds");
    let row = report
        .measures
        .iter()
        .find(|m| m.node == base.measure)
        .expect("the tip-position measure has a row");
    let assertion = report
        .assertions
        .iter()
        .find(|a| a.node == base.assertion)
        .expect("the position assertion has a row");

    let samples = replay(&base, config.samples, &config, tol);
    let positions: Vec<f64> = samples.iter().map(|s| s.position).collect();
    let (mean, sigma, min, max) = summarize(&positions);

    // **The picture is this run's population, checked rather than
    // claimed.** Four bitwise equalities: the replay drew what the
    // lane drew, evaluated where the lane evaluated, and read what the
    // lane read.
    for (ours, theirs, what) in [
        (mean, row.mean, "mean"),
        (sigma, row.sigma, "sigma"),
        (min, row.min, "min"),
        (max, row.max, "max"),
    ] {
        assert_eq!(
            ours.to_bits(),
            theirs.to_bits(),
            "the drawn population's {what} must equal the MC report's bit for bit \
             ({ours:e} vs {theirs:e}) — otherwise the sheet is a picture of a \
             different run"
        );
    }

    let spreads = spreads(&samples);
    // **The claim the sheet is FOR, asserted.** Links each placed
    // against a fixed base rather than against their parent would put
    // every joint's error on its own link only, and the fan would be the same width at every pin;
    // this is the runtime value that would make that false.
    for pair in spreads[1..].windows(2) {
        assert!(
            pair[1].sigma_y > pair[0].sigma_y,
            "the dispersion must GROW down the chain — pin {} spreads {:e} m and pin {} \
             spreads {:e} m, which is not more. A joint that moved only its own link \
             would look exactly like this.",
            pair[0].index + 1,
            pair[0].sigma_y,
            pair[1].index + 1,
            pair[1].sigma_y
        );
    }
    println!(
        "   {} samples replayed from the MC lane's own draws (seed {:#x}); the replay's \
         tip-position mean, sigma, min and max equal `monte_carlo`'s BIT FOR BIT through \
         the lane's own reduction, so this cell replayed THIS run's draws — and every \
         drawn coordinate on the sheet was read back out of the finished SVG and matched \
         to the replay, so the fan is a picture of them and not of something else",
        config.samples, config.seed
    );
    println!(
        "   study: {LINKS} links of {:.0} mm, σ = {JOINT_SIGMA} rad ({:.3}°) at every joint, \
         independently",
        LINK_LENGTH * MM,
        JOINT_SIGMA.to_degrees()
    );
    // Pin 1 is the base joint: it sits at the world origin under every
    // draw, so its row would be four zeros and a ratio against itself.
    for s in spreads.iter().skip(1) {
        println!(
            "   pin {} (x = {:5.1} mm): lateral σ {:.4} mm, range [{:+.4}, {:+.4}] mm \
             — {:.2}× pin 2's, the accumulation law says {:.2}×",
            s.index + 1,
            s.nominal.0 * MM,
            s.sigma_y * MM,
            s.lo * MM,
            s.hi * MM,
            ratio(s.sigma_y, spreads[1].sigma_y),
            ratio(predicted_sigma(s.index), predicted_sigma(1)),
        );
    }
    println!(
        "   tip position against the target: mean {:.4} mm, sigma {:.4} mm, range \
         [{:.4}, {:.4}] mm, asserted <= {:.4} mm",
        mean * MM,
        sigma * MM,
        min * MM,
        max * MM,
        POSITION_BOUND * MM
    );
    println!(
        "   advisory yield: {} of {} samples hold, {} violate ({:.2}% violated, decided), \
         {} undecided",
        assertion.holds,
        config.samples,
        assertion.violated,
        assertion.violation_fraction().unwrap_or(f64::NAN) * 100.0,
        assertion.unevaluated
    );
    interference(&base, &samples, tol);
    println!(
        "   {:.4}% of the samples fell outside the analyzed box — the empirical twin of \
         the accounting's tail, and the reason the advisory lane exists: the certified \
         answer says nothing about them",
        report.outside_box * 100.0
    );

    sheet(
        &samples,
        &spreads,
        mean,
        sigma,
        min,
        max,
        &report,
        assertion.holds,
        assertion.violated,
        certified_box_applies(tol),
        &config,
        tol,
    )
}

/// **The links' interference, as the product's `⊔` census reports
/// it** ([`census`]): at nominal no two bars share material, and at
/// every draw bent deep enough for the census to decide, the two bars
/// at that joint do.
///
/// The census reports more than the joints, and the cell says all of
/// it: every pin is a solid inside the bars it joins, and the tip pin
/// one inside its target, so those overlaps stand at nominal and at
/// every draw (`tests/gallery.rs` pins their count at nominal). The
/// joint count is the subset between two bars.
///
/// **What is asserted, and from what depth.** Bent by `θ`, the deepest
/// corner of each bar sits about `(LINK_HEIGHT / 2)·|sin θ|` inside
/// the other. The census decides a side from a margin, and a margin
/// inside the run's ambiguity band, `(ε, K·ε)`, is undecided by
/// design; past its upper end it is not. So a joint whose wedge is
/// deeper than TWICE `K·ε` must be reported — the factor two keeps
/// the corner's depth, read off a placement composed through rounded
/// trigonometry, clear of the band's edge — and a shallower one is
/// counted and not asserted either way. A draw where the census could
/// not look somewhere asserts nothing about its joints either: a
/// could-not-look finding names no pair, so a joint missing there is
/// undecided, not clear.
///
/// At the default ε that floor is a bend of about 1.3e-5 rad, which
/// nearly every draw passes; at ε = 1e-6 it is about 1.3σ, so a few
/// hundred of the 1 536 joint draws are asserted; at 1e-12 all of them
/// are. Each joint must be asserted at least once whatever the ε, or
/// the row has asserted nothing about it and says so by failing.
fn interference(base: &Chain, samples: &[Sample], tol: Tol) {
    let ev: Evaluation<f64> = evaluate(
        &base.doc,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        tol,
    )
    .expect("nothing stops the run");
    let at_nominal = census(base, &base.doc, &ev, tol);
    assert!(
        at_nominal.overlapping.is_empty(),
        "at nominal every joint is straight and its two bars share no material, yet the \
         census reports joints {:?} overlapping",
        at_nominal.overlapping
    );
    let floor = 2.0 * tol.k() * tol.eps();
    let joints = 2..=base.bars.len();
    let mut found = vec![0usize; base.bars.len() + 1];
    let mut asserted = vec![0usize; base.bars.len() + 1];
    let mut shallow = 0usize;
    let mut blind = 0usize;
    for (i, sample) in samples.iter().enumerate() {
        let looked = sample.census.could_not_look == 0;
        blind += usize::from(!looked);
        for k in joints.clone() {
            let overlaps = sample.census.overlapping.contains(&k);
            found[k] += usize::from(overlaps);
            let depth = 0.5 * LINK_HEIGHT * sample.joints[k - 1].sin().abs();
            if depth <= floor {
                shallow += 1;
                continue;
            }
            if !looked {
                continue;
            }
            asserted[k] += 1;
            assert!(
                overlaps,
                "sample {i}: joint {k} bends {:e} rad, a wedge {depth:e} m deep (past the \
                 {floor:e} m floor), and the census, which looked everywhere, does not \
                 report its two links overlapping",
                sample.joints[k - 1]
            );
        }
    }
    for k in joints.clone() {
        assert!(
            asserted[k] > 0,
            "joint {k}: no draw was both deeper than the {floor:e} m floor and fully looked \
             at, so this cell asserted nothing about it at ε = {:e}",
            tol.eps()
        );
    }
    let others: Vec<usize> = samples.iter().map(|s| s.census.other_overlaps).collect();
    println!(
        "   interference (the product's ⊔ census, at rest): at nominal it reports {} \
         overlap(s), none between two bars — the pins inside the bars they join and the \
         tip pin inside its target, separate solids by the document's own convention — \
         and {} place(s) it could not look",
        at_nominal.other_overlaps, at_nominal.could_not_look
    );
    println!(
        "   per sample: {}..={} pin overlaps as at nominal; the census could not look \
         somewhere in {blind} of {} samples; the two bars at joint {} share material \
         ({} of them asserted, deeper than {floor:e} m and looked at; {shallow} joint \
         draws shallower than that). A clearance assertion between two links cannot say \
         this: the distance between them is zero whether they touch or overlap",
        others.iter().min().copied().unwrap_or(0),
        others.iter().max().copied().unwrap_or(0),
        samples.len(),
        joints
            .clone()
            .map(|k| format!("{k} in {} samples", found[k]))
            .collect::<Vec<_>>()
            .join(", joint "),
        joints
            .map(|k| asserted[k].to_string())
            .collect::<Vec<_>>()
            .join(" + "),
    );
}

/// The lateral σ the accumulation law predicts at pin `index`, in
/// metres: joint `j` turns everything below it, so pin `index` picks
/// up `(index − j)` link lengths of lever from joint `j + 1`.
fn predicted_sigma(index: usize) -> f64 {
    let quadrature: f64 = (0..index).map(|j| ((index - j) as f64).powi(2)).sum();
    LINK_LENGTH * JOINT_SIGMA * quadrature.sqrt()
}

fn ratio(a: f64, b: f64) -> f64 {
    if b == 0.0 { f64::NAN } else { a / b }
}

// ---- the sheet ---------------------------------------------------

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;")
}

fn text(out: &mut String, x: f64, y: f64, size: f64, fill: &str, weight: &str, s: &str) {
    let _ = writeln!(
        out,
        r##"<text x="{x:.1}" y="{y:.1}" font-family="DejaVu Sans, Helvetica, sans-serif" font-size="{size}" font-weight="{weight}" fill="{fill}">{}</text>"##,
        esc(s)
    );
}

/// One panel: a framed window on the part, at its own scale, centred
/// where the panel's subject is.
struct Panel {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
    /// The window's centre in metres — the chain is 48 mm long and its
    /// tip is at one end of it, so the two panels do NOT share a
    /// centre the way the plate's do.
    centre: (f64, f64),
    /// The window's half-width in metres.
    half_w: f64,
}

impl Panel {
    /// One scale for both axes, deliberately: a panel that stretched x
    /// against y would turn the fan into a shape the geometry does not
    /// have.
    fn px_per_m(&self) -> f64 {
        self.w / (2.0 * self.half_w)
    }

    /// The inverse of [`Panel::map`] — px back to metres, used by
    /// [`check_drawn`] to read the sheet's own marks as part
    /// coordinates. Written as the inverse rather than derived from a
    /// stored forward result on purpose: a projector that maps wrongly
    /// has to disagree with it.
    fn unmap(&self, px: f64, py: f64) -> (f64, f64) {
        let s = self.px_per_m();
        (
            (px - self.x - self.w / 2.0) / s + self.centre.0,
            (self.y + self.h / 2.0 - py) / s + self.centre.1,
        )
    }

    fn map(&self, mx: f64, my: f64) -> (f64, f64) {
        let s = self.px_per_m();
        // +y is up in the part and down in SVG, so the vertical axis
        // flips here and nowhere else.
        (
            self.x + self.w / 2.0 + (mx - self.centre.0) * s,
            self.y + self.h / 2.0 - (my - self.centre.1) * s,
        )
    }

    /// The panel's own clip id — one per panel, derived from its y so
    /// the two can never collide.
    fn clip_id(&self) -> String {
        format!("panel{}", self.y as i64)
    }

    /// Open the panel's clipped group. **Load-bearing rather than
    /// tidy**: the tip panel's window is five millimetres across and a
    /// bar drawn on it is twelve, so without a clip the fan runs off
    /// the sheet.
    fn open(&self, out: &mut String) {
        let _ = writeln!(out, r##"<g clip-path="url(#{})">"##, self.clip_id());
    }

    fn close(out: &mut String) {
        out.push_str("</g>\n");
    }

    fn frame(&self, out: &mut String, title: &str, subtitle: &str) {
        let _ = writeln!(
            out,
            r##"<clipPath id="{}"><rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}"/></clipPath>"##,
            self.clip_id(),
            self.x,
            self.y,
            self.w,
            self.h
        );
        let _ = writeln!(
            out,
            r##"<rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" fill="#ffffff" stroke="#c9c9c9" stroke-width="1"/>"##,
            self.x, self.y, self.w, self.h
        );
        text(out, self.x, self.y - 30.0, 15.0, "#1a1a1a", "bold", title);
        text(
            out,
            self.x,
            self.y - 12.0,
            11.5,
            "#555555",
            "normal",
            subtitle,
        );
    }

    /// Every sample's link outlines, at the density opacity — the fan
    /// itself.
    fn fan(&self, out: &mut String, samples: &[Sample]) {
        let _ = writeln!(
            out,
            r##"<g fill="none" stroke="#1f4e9c" stroke-width="0.8" stroke-opacity="{SAMPLE_ALPHA}">"##
        );
        for sample in samples {
            for corners in &sample.bars {
                let pts: Vec<String> = corners
                    .iter()
                    .map(|&(mx, my)| {
                        let (px, py) = self.map(mx, my);
                        format!("{px:.2},{py:.2}")
                    })
                    .collect();
                let _ = writeln!(out, r##"<polygon points="{}"/>"##, pts.join(" "));
            }
        }
        out.push_str("</g>\n");
    }

    /// Every sample's pins, at the density opacity.
    fn pin_cloud(&self, out: &mut String, samples: &[Sample], pins: std::ops::Range<usize>) {
        let s = self.px_per_m();
        let _ = writeln!(
            out,
            r##"<g fill="none" stroke="#7c2d92" stroke-width="0.8" stroke-opacity="{SAMPLE_ALPHA}">"##
        );
        for sample in samples {
            for &(cx, cy) in &sample.pins[pins.clone()] {
                let (px, py) = self.map(cx, cy);
                let _ = writeln!(
                    out,
                    r##"<circle cx="{px:.3}" cy="{py:.3}" r="{:.3}"/>"##,
                    PIN_RADIUS * s
                );
            }
        }
        out.push_str("</g>\n");
        // …and its CENTRE, which is the quantity the study is about.
        // On the tip panel five hundred overlapping pin circles are one
        // blob; the axis points are the scatter inside it.
        let _ = writeln!(
            out,
            r##"<g fill="#7c2d92" fill-opacity="{:.3}" stroke="none">"##,
            SAMPLE_ALPHA * 6.0
        );
        for sample in samples {
            for &(cx, cy) in &sample.pins[pins.clone()] {
                let (px, py) = self.map(cx, cy);
                let _ = writeln!(
                    out,
                    r##"<circle cx="{px:.3}" cy="{py:.3}" r="{PIN_DOT_PX}"/>"##
                );
            }
        }
        out.push_str("</g>\n");
    }

    /// The nominal chain — every joint at zero — crisp, so the fan has
    /// something to be a fan AROUND.
    ///
    /// `bars` is off on a panel whose window is narrower than one bar,
    /// where a twelve-millimetre rectangle draws as a single edge
    /// across the whole panel; the pins are always drawn, because they
    /// are the thing every other mark on the sheet is measured from.
    fn nominal(&self, out: &mut String, bars: bool, links: usize) {
        let h = LINK_HEIGHT / 2.0;
        let s = self.px_per_m();
        if bars {
            for k in 0..links {
                let (x0, y0) = self.map(k as f64 * LINK_LENGTH, h);
                let (x1, y1) = self.map((k + 1) as f64 * LINK_LENGTH, -h);
                let _ = writeln!(
                    out,
                    r##"<rect x="{x0:.2}" y="{y0:.2}" width="{:.2}" height="{:.2}" fill="none" stroke="#c2410c" stroke-width="1.1" stroke-dasharray="4 3"/>"##,
                    x1 - x0,
                    y1 - y0
                );
            }
        }
        for k in 0..=links {
            let (px, py) = self.map(k as f64 * LINK_LENGTH, 0.0);
            let _ = writeln!(
                out,
                r##"<circle cx="{px:.3}" cy="{py:.3}" r="{:.3}" fill="none" stroke="#c2410c" stroke-width="1.1" stroke-dasharray="4 3"/>"##,
                PIN_RADIUS * s
            );
        }
    }

    /// The target pin and the position band around it — the
    /// requirement, drawn where it is asserted.
    fn target(&self, out: &mut String, bound: f64) {
        let s = self.px_per_m();
        let (px, py) = self.map(LINKS as f64 * LINK_LENGTH, 0.0);
        let _ = writeln!(
            out,
            r##"<circle cx="{px:.3}" cy="{py:.3}" r="{:.3}" fill="none" stroke="#15803d" stroke-width="1.6"/>"##,
            PIN_RADIUS * s
        );
        let _ = writeln!(
            out,
            r##"<circle cx="{px:.3}" cy="{py:.3}" r="{:.3}" fill="none" stroke="#15803d" stroke-width="1.2" stroke-dasharray="6 4"/>"##,
            bound * s
        );
    }

    /// The spread at one joint, DIMENSIONED: the measured lateral
    /// range as a bar with end ticks, labeled with its σ.
    fn spread_dim(&self, out: &mut String, s: &Spread) {
        let (x, y_hi) = self.map(s.nominal.0, s.hi);
        let (_, y_lo) = self.map(s.nominal.0, s.lo);
        let _ = writeln!(
            out,
            r##"<line x1="{x:.1}" y1="{y_hi:.1}" x2="{x:.1}" y2="{y_lo:.1}" stroke="#7c2d92" stroke-width="1.2"/>"##
        );
        for y in [y_hi, y_lo] {
            let _ = writeln!(
                out,
                r##"<line x1="{:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="#7c2d92" stroke-width="1.2"/>"##,
                x - 5.0,
                x + 5.0
            );
        }
        // The label rides the panel's top edge rather than the bar's
        // end: at the first joint the whole range is sixteen pixels
        // tall, and a label pinned to it would sit on the nominal.
        text(
            out,
            x - 30.0,
            self.y + 20.0,
            11.5,
            "#7c2d92",
            "bold",
            &format!("σ {:.3} mm", s.sigma_y * MM),
        );
    }

    /// **The CERTIFIED enclosure at one joint**, over the whole study —
    /// the other half of E11's trade, drawn to the same scale as the
    /// cloud it sits beside.
    ///
    /// Each side under [`CERTIFIED_MIN_PX`] is drawn at that floor,
    /// centred on the nominal pin, so a box this sheet cannot resolve
    /// is still visible AS a box; the legend says which sides are
    /// floored ([`floored_sides`]) and the table prints the true
    /// half-widths.
    fn certified_box(&self, out: &mut String, index: usize, applies: bool) {
        let (dx, dy) = CERTIFIED_PIN_BOX[index];
        if dy == 0.0 || !applies {
            return;
        }
        let s = self.px_per_m();
        let (cx, cy) = self.map(index as f64 * LINK_LENGTH, 0.0);
        let w = (2.0 * dx * s).max(CERTIFIED_MIN_PX);
        let h = (2.0 * dy * s).max(CERTIFIED_MIN_PX);
        let _ = writeln!(
            out,
            r##"<rect x="{:.2}" y="{:.2}" width="{w:.2}" height="{h:.2}" fill="none" stroke="{CERTIFIED_STROKE}" stroke-width="1.8"/>"##,
            cx - w / 2.0,
            cy - h / 2.0,
        );
    }

    /// A scale bar, so a panel's zoom ratio is readable off the sheet
    /// rather than only stated in the caption.
    fn scale_bar(&self, out: &mut String, metres: f64, label: &str) {
        let s = self.px_per_m();
        let w = metres * s;
        let (x, y) = (self.x + 14.0, self.y + self.h - 16.0);
        let _ = writeln!(
            out,
            r##"<line x1="{x:.1}" y1="{y:.1}" x2="{:.1}" y2="{y:.1}" stroke="#1a1a1a" stroke-width="2"/>"##,
            x + w
        );
        text(out, x, y - 6.0, 11.0, "#1a1a1a", "normal", label);
    }
}

#[allow(clippy::too_many_arguments)]
fn sheet(
    samples: &[Sample],
    spreads: &[Spread],
    mean: f64,
    sigma: f64,
    min: f64,
    max: f64,
    report: &pncad::analysis::McReport,
    holds: usize,
    violated: usize,
    certified: bool,
    config: &McConfig,
    tol: Tol,
) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{SHEET_W}" height="{SHEET_H}" viewBox="0 0 {SHEET_W} {SHEET_H}">"##
    );
    let _ = writeln!(
        out,
        r##"<rect width="{SHEET_W}" height="{SHEET_H}" fill="#fbfbfb"/>"##
    );

    text(
        &mut out,
        MARGIN_X,
        30.0,
        19.0,
        "#1a1a1a",
        "bold",
        "the four-link chain: one joint error, four times, and where the tip ends up",
    );
    text(
        &mut out,
        MARGIN_X,
        50.0,
        12.0,
        "#444444",
        "normal",
        &format!(
            "{} Monte-Carlo samples, seed {:#x}  \u{2014}  ADVISORY (E11.1): every number here is an estimate over draws, and none of it gates",
            config.samples, config.seed
        ),
    );
    text(
        &mut out,
        MARGIN_X,
        70.0,
        12.0,
        "#444444",
        "normal",
        &format!(
            "study: {LINKS} links of {:.0} mm, each joint an independent normal at \u{03c3} = {} rad ({:.2}\u{00b0})  \u{2014}  tip asserted within {:.2} mm of the target",
            LINK_LENGTH * MM,
            JOINT_SIGMA,
            JOINT_SIGMA.to_degrees(),
            POSITION_BOUND * MM
        ),
    );
    text(
        &mut out,
        MARGIN_X,
        90.0,
        12.0,
        "#444444",
        "normal",
        &format!(
            "tip position over the draws: mean {:.4} mm, \u{03c3} {:.4} mm, range [{:.4}, {:.4}] mm  \u{2014}  {:.2}% of draws fell outside the analyzed box",
            mean * MM,
            sigma * MM,
            min * MM,
            max * MM,
            report.outside_box * 100.0
        ),
    );

    let wide = Panel {
        x: MARGIN_X,
        y: WIDE_Y,
        w: WIDE_W,
        h: WIDE_H,
        centre: (LINKS as f64 * LINK_LENGTH / 2.0, 0.0),
        half_w: (LINKS as f64 * LINK_LENGTH + 8.0e-3) / 2.0,
    };
    wide.frame(
        &mut out,
        "the whole chain",
        &format!(
            "{:.0} px/mm \u{2014} all {} samples, every link outline walked off the body that sample built; the bar at each joint is that joint's MEASURED lateral range",
            wide.px_per_m() / MM,
            samples.len(),
        ),
    );
    wide.open(&mut out);
    wide.fan(&mut out, samples);
    wide.pin_cloud(&mut out, samples, 0..LINKS + 1);
    wide.nominal(&mut out, true, LINKS);
    wide.target(&mut out, POSITION_BOUND);
    for s in spreads.iter().skip(1) {
        wide.spread_dim(&mut out, s);
        wide.certified_box(&mut out, s.index, certified);
    }
    Panel::close(&mut out);
    wide.scale_bar(&mut out, 1.0e-2, "10 mm");

    let zoom = Panel {
        x: MARGIN_X,
        y: ZOOM_Y,
        w: ZOOM_W_PX,
        h: ZOOM_H_PX,
        centre: (LINKS as f64 * LINK_LENGTH, 0.0),
        half_w: ZOOM_WINDOW / 2.0,
    };
    zoom.frame(
        &mut out,
        "the tip, magnified",
        &format!(
            "{:.0} px/mm \u{2014} the same {} samples' tip pins against the target and its {:.2} mm band",
            zoom.px_per_m() / MM,
            samples.len(),
            POSITION_BOUND * MM
        ),
    );
    zoom.open(&mut out);
    // The tip PIN only. The last link's outline is twelve millimetres
    // long on a seven-millimetre window, so drawing it here would fill
    // the panel with the one thing the panel is not about.
    zoom.pin_cloud(&mut out, samples, LINKS..LINKS + 1);
    zoom.nominal(&mut out, false, LINKS);
    zoom.certified_box(&mut out, LINKS, certified);
    zoom.target(&mut out, POSITION_BOUND);
    Panel::close(&mut out);
    zoom.scale_bar(&mut out, 1.0e-3, "1 mm");

    // The growth, as a table beside the zoom: the measured ratio and
    // the one the accumulation law predicts, so the fan is checked
    // rather than admired.
    let tx = TABLE_X;
    text(
        &mut out,
        tx,
        ZOOM_Y + 4.0,
        14.0,
        "#1a1a1a",
        "bold",
        "the dispersion down the chain, measured against the accumulation law",
    );
    text(
        &mut out,
        tx,
        ZOOM_Y + 26.0,
        12.0,
        "#555555",
        "normal",
        &format!(
            "joint j turns links j..{LINKS}, so pin k carries (k\u{2212}j) link lengths of lever from joint j \u{2014} the quadrature sum below"
        ),
    );
    let head = [
        "pin",
        "x",
        "lateral \u{03c3}",
        "measured range",
        "\u{00d7} pin 2",
        "law",
        "CERTIFIED \u{00b1}",
    ];
    for (c, label) in head.iter().enumerate() {
        text(
            &mut out,
            tx + COL_X[c],
            ZOOM_Y + 54.0,
            12.0,
            "#555555",
            "bold",
            label,
        );
    }
    for (i, s) in spreads.iter().skip(1).enumerate() {
        let row = [
            format!("{}", s.index + 1),
            format!("{:.0} mm", s.nominal.0 * MM),
            format!("{:.4} mm", s.sigma_y * MM),
            format!("[{:+.3}, {:+.3}] mm", s.lo * MM, s.hi * MM),
            format!("{:.2}\u{00d7}", ratio(s.sigma_y, spreads[1].sigma_y)),
            format!(
                "{:.2}\u{00d7}",
                ratio(predicted_sigma(s.index), predicted_sigma(1))
            ),
            if certified {
                format!("{:.3e} m", CERTIFIED_PIN_BOX[s.index].1)
            } else {
                "\u{2014}".to_string()
            },
        ];
        for (c, cell) in row.iter().enumerate() {
            text(
                &mut out,
                tx + COL_X[c],
                table_row_y(i),
                12.0,
                "#1a1a1a",
                "normal",
                cell,
            );
        }
    }
    let foot = ZOOM_Y + 78.0 + spreads.len() as f64 * 22.0;
    text(
        &mut out,
        tx,
        foot + 6.0,
        12.0,
        "#1a1a1a",
        "normal",
        &format!(
            "tip against the target: mean {:.4} mm, \u{03c3} {:.4} mm, worst {:.4} mm",
            mean * MM,
            sigma * MM,
            max * MM
        ),
    );
    text(
        &mut out,
        tx,
        foot + 26.0,
        12.0,
        "#1a1a1a",
        "normal",
        &format!(
            "advisory yield against the {:.2} mm band: {} of {} hold, {} violate",
            POSITION_BOUND * MM,
            holds,
            samples.len(),
            violated
        ),
    );

    let legend_y = ZOOM_Y + ZOOM_H_PX + 26.0;
    text(
        &mut out,
        MARGIN_X,
        legend_y,
        12.0,
        "#1f4e9c",
        "bold",
        &format!(
            "blue: one outline per sample per link, at {SAMPLE_ALPHA} opacity \u{2014} each walked off the cap face of the body that sample built"
        ),
    );
    text(
        &mut out,
        MARGIN_X,
        legend_y + 17.0,
        12.0,
        "#7c2d92",
        "bold",
        "purple: the joint pins, each a Surface::Cylinder read off that body, with its axis point as a dot; the bars are the measured lateral ranges",
    );
    text(
        &mut out,
        MARGIN_X,
        legend_y + 34.0,
        12.0,
        "#c2410c",
        "bold",
        "dashed orange: the nominal chain, every joint at zero.   dashed green: the target pin and the asserted position band",
    );
    // One clause per line: a legend line runs off a 1120 px sheet at
    // about 170 characters, and what runs off is not on the sheet.
    let (teal_bold, teal_notes) = if certified {
        (
            "teal: the CERTIFIED enclosure per joint \u{2014} exact over the whole study, \u{00b1}3\u{03c3} at every joint, and silent outside it."
                .to_string(),
            [
                "\u{2014} across the chain it grows 1 : 3 : 6 : 10, the WORST-CASE lever sum; the advisory \u{03c3} grows 1 : 2.24 : 3.74 : 5.48, the quadrature sum."
                    .to_string(),
                format!(
                    "\u{2014} any side under {CERTIFIED_MIN_PX} px is drawn at {CERTIFIED_MIN_PX} px about its pin (on the whole chain: {}); the table has the true half-widths.",
                    floored_sides(wide.px_per_m())
                ),
            ],
        )
    } else {
        (
            format!(
                "CERTIFIED: no enclosure is drawn here. The published enclosures are measured at the default \u{03b5}; this run is at \u{03b5} = {:e}.",
                tol.eps()
            ),
            [
                "\u{2014} the tour's chaintol cell (demo-tour certified) measures them there and pins them."
                    .to_string(),
                "\u{2014} at another \u{03b5} they are a measurement this run did not take."
                    .to_string(),
            ],
        )
    };
    text(
        &mut out,
        MARGIN_X,
        legend_y + 55.0,
        12.0,
        "#0f766e",
        "bold",
        &teal_bold,
    );
    for (i, note) in teal_notes.iter().enumerate() {
        text(
            &mut out,
            MARGIN_X,
            legend_y + 72.0 + i as f64 * 17.0,
            12.0,
            "#0f766e",
            "normal",
            note,
        );
    }
    text(
        &mut out,
        MARGIN_X,
        legend_y + 72.0 + teal_notes.len() as f64 * 17.0,
        12.0,
        "#1a1a1a",
        "normal",
        &format!(
            "ADVISORY: draws from the WHOLE distribution, tail included{}. Its numbers summarize these {} chains \u{2014} which is what the panels are.",
            if certified {
                ", past the certified box's \u{00b1}3\u{03c3} per joint".to_string()
            } else {
                String::new()
            },
            samples.len()
        ),
    );

    out.push_str("</svg>\n");
    check_drawn(&out, samples, &wide, &zoom);
    check_certified(&out, &wide, &zoom, certified);
    out
}

// ---- the projector, checked through its own output ---------------

/// Every `f64` attribute of one element, by name, out of the emitted
/// text. Deliberately a scan of the STRING the tour is about to write
/// rather than of a structure it kept: the thing being checked is what
/// lands in the file.
fn attr(el: &str, key: &str) -> f64 {
    let at = el
        .find(key)
        .unwrap_or_else(|| panic!("the element carries `{key}`: {el}"))
        + key.len();
    let rest = &el[at..];
    let end = rest.find('"').expect("the attribute closes");
    rest[..end]
        .parse()
        .unwrap_or_else(|e| panic!("`{key}` is a number in `{el}`: {e}"))
}

/// Each occurrence of `open` in `svg`, as the text up to the next `"/>`.
fn elements<'a>(svg: &'a str, open: &str) -> Vec<&'a str> {
    let mut out = Vec::new();
    let mut rest = svg;
    while let Some(at) = rest.find(open) {
        let from = &rest[at..];
        let end = from.find("/>").expect("the element closes");
        out.push(&from[..end]);
        rest = &from[end..];
    }
    out
}

/// **What the sheet actually drew, read back out of it and compared to
/// the replay.**
///
/// The four-reduction bit-equality above says the cell replayed the
/// lane's draws and read the same MEASURE. It says nothing about the
/// 10,752 coordinates the sheet is made of: the review planted a
/// one-millimetre displacement of every drawn tip pin and of a bar
/// corner, and it passed that check and the growth assertion alike.
/// This is the check that reds on it.
///
/// Every `<polygon>` on the sheet is a bar outline on the wide panel,
/// in sample-major and link-minor order; every `r="{PIN_DOT_PX}"`
/// circle is a pin's axis point, the wide panel's `links + 1` per
/// sample first and then the tip panel's one. Each is run back through
/// [`Panel::unmap`] and required to be the replay's own coordinate to
/// within the precision it was written at — the polygons at two
/// decimals of px, the dots at three — which at these scales is
/// `2.6e-7` m and `2.1e-8` m. A millimetre is four orders of magnitude
/// outside that.
///
/// **It covers the whole sheet's geometry and nothing else**: the
/// 8,192 bar corners and the 2,560 pin centres, the panel maps, the
/// ordering and the count. It does not read the legend, the axes, the
/// nominal, the target or the certified boxes — those are literals,
/// not draws from the population; [`check_certified`] reads the
/// certified boxes and the text that restates them.
///
/// **Both arms were run against the defect that motivated them.** A
/// one-millimetre displacement of every drawn pin reds here with
/// `sample 0's pin 1 was DRAWN at (-1.5e-8, 1.0000e-3) m and the
/// replay built it at (0e0, 0e0) m`; a one-millimetre displacement of
/// one corner of every bar reds with `sample 0's link 0 was DRAWN at
/// (-3.6250e-5, -4.9978e-4) m and the replay built it at
/// (-3.6300e-5, -1.4996e-3) m`. The residual `1.5e-8` m in the first
/// is the write-back precision, four orders inside the slack.
fn check_drawn(svg: &str, samples: &[Sample], wide: &Panel, zoom: &Panel) {
    // Half an emitted unit, in metres, with one unit of slack for the
    // formatter's rounding and the inverse map's.
    let slack = |panel: &Panel, decimals: i32| 1.5 * 0.1f64.powi(decimals) / panel.px_per_m();

    let polys = elements(svg, "<polygon points=\"");
    assert_eq!(
        polys.len(),
        samples.len() * LINKS,
        "the sheet draws one outline per sample per link and nothing else does"
    );
    let bar_slack = slack(wide, 2);
    for (i, sample) in samples.iter().enumerate() {
        for (k, corners) in sample.bars.iter().enumerate() {
            let el = polys[i * LINKS + k];
            let at = el.find('"').expect("the points attribute opens") + 1;
            let end = el[at..].find('"').expect("the points attribute closes") + at;
            let drawn: Vec<(f64, f64)> = el[at..end]
                .split_whitespace()
                .map(|p| {
                    let (x, y) = p.split_once(',').expect("a point is `x,y`");
                    (
                        x.parse().expect("a finite x"),
                        y.parse().expect("a finite y"),
                    )
                })
                .collect();
            assert_eq!(drawn.len(), corners.len(), "sample {i}, link {k}");
            for (d, c) in drawn.iter().zip(corners) {
                let (mx, my) = wide.unmap(d.0, d.1);
                assert!(
                    (mx - c.0).abs() <= bar_slack && (my - c.1).abs() <= bar_slack,
                    "sample {i}'s link {k} was DRAWN at ({mx:e}, {my:e}) m and the replay \
                     built it at ({:e}, {:e}) m — the sheet is a picture of something other \
                     than this run",
                    c.0,
                    c.1
                );
            }
        }
    }

    let dots: Vec<&str> = elements(svg, r##"<circle cx=""##)
        .into_iter()
        .filter(|el| el.contains(&format!(r##"r="{PIN_DOT_PX}""##)))
        .collect();
    let pins = samples[0].pins.len();
    assert_eq!(
        dots.len(),
        samples.len() * (pins + 1),
        "the wide panel dots every pin and the tip panel dots the tip"
    );
    for (i, sample) in samples.iter().enumerate() {
        for (k, centre) in sample.pins.iter().enumerate() {
            let checks = [
                (wide, dots[i * pins + k], slack(wide, 3)),
                // …and the tip again, on the zoom panel, at its own
                // scale: the two panels' maps are separate arithmetic
                // and a defect in either has to show.
                (zoom, dots[samples.len() * pins + i], slack(zoom, 3)),
            ];
            for (panel, el, tol) in checks.into_iter().take(if k + 1 == pins { 2 } else { 1 }) {
                let (mx, my) = panel.unmap(attr(el, r##"cx=""##), attr(el, r##"cy=""##));
                assert!(
                    (mx - centre.0).abs() <= tol && (my - centre.1).abs() <= tol,
                    "sample {i}'s pin {} was DRAWN at ({mx:e}, {my:e}) m and the replay built \
                     it at ({:e}, {:e}) m",
                    k + 1,
                    centre.0,
                    centre.1
                );
            }
        }
    }
}

/// The baseline, in px, of the per-joint table's `i`-th row (pin 2 first).
fn table_row_y(i: usize) -> f64 {
    ZOOM_Y + 78.0 + i as f64 * 22.0
}

/// The text content of the `<text>` element written at `(x, y)`, if any.
fn text_at(svg: &str, x: f64, y: f64) -> Option<&str> {
    let open = format!(r##"<text x="{x:.1}" y="{y:.1}""##);
    let from = &svg[svg.find(&open)?..];
    let body = &from[from.find('>')? + 1..];
    Some(&body[..body.find("</text>")?])
}

/// **The certified overlay, read back out of the sheet**: the boxes
/// [`check_drawn`] leaves alone, and the table's restatement of
/// [`CERTIFIED_PIN_BOX`].
///
/// - every pin past the base gets one box per panel that draws it (the
///   wide panel all [`LINKS`], the tip panel the tip), and none at all
///   when the box does not apply;
/// - each box is centred on its nominal pin, each side is at least
///   [`CERTIFIED_MIN_PX`], and a side above the floor is drawn to
///   scale — so a box that collapses to a zero-height rect reds here;
/// - the table's certified column reads back, in metres, as the pinned
///   half-width to its printed precision, and is never zero.
fn check_certified(svg: &str, wide: &Panel, zoom: &Panel, certified: bool) {
    let stroke = format!(r##"stroke="{CERTIFIED_STROKE}""##);
    let boxes: Vec<&str> = elements(svg, "<rect x=\"")
        .into_iter()
        .filter(|el| el.contains(&stroke))
        .collect();
    if !certified {
        assert!(
            boxes.is_empty(),
            "a certified box is drawn at an ε the published box does not apply to"
        );
        return;
    }
    // The wide panel's pins 2..=LINKS+1 first, then the tip panel's tip.
    let expected: Vec<(&Panel, usize)> = (1..=LINKS)
        .map(|k| (wide, k))
        .chain(std::iter::once((zoom, LINKS)))
        .collect();
    assert_eq!(
        boxes.len(),
        expected.len(),
        "one certified box per pin on the whole chain, and one at the tip"
    );
    // Half a written unit at two decimals, with a unit of slack.
    let px_slack = 0.015;
    for (el, &(panel, k)) in boxes.iter().zip(&expected) {
        let (x, y, w, h) = (
            attr(el, r##"x=""##),
            attr(el, r##"y=""##),
            attr(el, r##"width=""##),
            attr(el, r##"height=""##),
        );
        let s = panel.px_per_m();
        let (dx, dy) = CERTIFIED_PIN_BOX[k];
        for (side, drawn, half) in [("along", w, dx), ("across", h, dy)] {
            let want = (2.0 * half * s).max(CERTIFIED_MIN_PX);
            assert!(
                (drawn - want).abs() <= px_slack,
                "pin {}'s certified box is drawn {drawn} px {side} the chain; its half-width \
                 {half:e} m at {s:.0} px/m draws {want} px (floored at {CERTIFIED_MIN_PX})",
                k + 1
            );
        }
        let (mx, my) = panel.unmap(x + w / 2.0, y + h / 2.0);
        let tol = px_slack / s;
        assert!(
            (mx - k as f64 * LINK_LENGTH).abs() <= tol && my.abs() <= tol,
            "pin {}'s certified box is centred at ({mx:e}, {my:e}) m, not on the nominal pin",
            k + 1
        );
    }

    for (k, &(_, pinned)) in CERTIFIED_PIN_BOX.iter().enumerate().skip(1) {
        let cell = text_at(svg, TABLE_X + COL_X[6], table_row_y(k - 1))
            .unwrap_or_else(|| panic!("the table has a certified cell for pin {}", k + 1));
        let printed: f64 = cell
            .strip_suffix(" m")
            .and_then(|v| v.parse().ok())
            .unwrap_or_else(|| panic!("pin {}'s certified cell `{cell}` is a length in m", k + 1));
        assert!(
            printed > 0.0 && (printed / pinned - 1.0).abs() <= 1.0e-3,
            "pin {}'s certified cell prints `{cell}` against the pinned {pinned:e} m",
            k + 1
        );
    }
}
