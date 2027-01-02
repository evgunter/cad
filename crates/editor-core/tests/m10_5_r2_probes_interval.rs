//! **R2's independent probes of the M10-5 clearance engine** (PR #1638
//! at 9f143595).
//!
//! Everything here is derived from `docs/M10-5-SPEC.md` and
//! `docs/ERROR-DESIGN.md` E7 rather than from the shipped suite, on
//! geometry the shipped suite does not use: a COMB — an E-shaped prism
//! with two internal slots of different widths — plus a probe block
//! that sits inside one of those slots.
//!
//! The comb is chosen because it has what neither the dumbbell nor the
//! hexagon has: several non-adjacent pairs at several different real
//! distances inside ONE body, a non-convex planar CAP face whose
//! bounding rectangle covers ground the face does not, and a
//! macroscopic question ("is every internal gap at least c?") a user
//! would actually ask.
//!
//! # Rows that pinned a FINDING rather than a contract
//!
//! Five rows below were named `..._r2_finding` and asserted the CURRENT
//! behaviour where R2 believed the contract said otherwise. Each went
//! red when the defect it described was fixed, which was the point: the
//! finding is a gate, not a note in a review that scrolls away. All five
//! have since gone red and been FLIPPED — each now pins the fixed
//! contract, and its doc comment states what the finding was and what
//! replaced it. The last was the acceptance's own vacuity
//! (`self_intersection_over_a_sound_body_examines_every_face_pair`),
//! flipped by SELFX.
//!
//! **A clearance is metric** (ERROR-DESIGN E7, *Self-intersection
//! scope*): scopes that meet read 0 on the cell they share. So the
//! comb's internal gaps are asked between two scopes that do not meet —
//! the walls facing `+x` across the slots against the walls facing
//! `−x` ([`slot_walls`]) — and "is the comb embedded at all" is the
//! injectivity question, `self_intersection`.
//!
//! The basename carries `interval` because the suite's subject is the
//! certified scalar.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use std::collections::BTreeMap;

use editor_core::UnitSym;
use editor_core::analysis::{AnalysisPolicy, BoxAxis, ParamBox, analyzed_box};
use editor_core::clearance::{
    Budgets, CellBudget, CellReceipt, ClearanceBound, ClearanceConfig, ClearanceQuery,
    ClearanceRefusal, ClearanceReport, ClearanceVerdict, EngineRefusal, FaceScope, MonotoneOracle,
    NoTangents, Pruning, Selection, Which, clearance_at_dials, clearance_over_at_dials,
    self_intersection,
};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    CapEnd, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc,
    ProfileProgram, RecipeNodeId, VarName,
};
use geom_core::k_stats::decide;
use geom_core::{Band, Margin, Sign, Tol};

use fixture::{Recorder, len};

// ------------------------------------------------------------ authoring

/// The analysis box's half-width. Same ceiling the shipped suite hit
/// (issue 1191's class): a wider box and no node builds at `Interval`.
fn half() -> f64 {
    Tol::witness().eps() / 64.0
}

fn name(n: &'static str) -> VarName {
    VarName::from_static(n)
}

fn box_of(doc: &ProfileDoc, axis: &str) -> ParamBox {
    let mut axes = BTreeMap::new();
    axes.insert(
        doc.var_named(axis).expect("the fixture declares the axis"),
        BoxAxis::Varying {
            lo: -half(),
            hi: half(),
        },
    );
    ParamBox::from_axes(axes)
}

fn declare(r: &mut Recorder, axis: &'static str, nominal: f64) {
    r.push(DocEdit::DeclareVar {
        name: name(axis),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: nominal,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half(),
                hi: half(),
            }),
        }),
    });
}

/// A copy of `input` slid by `(dx, dy, dz)` along its own axes
/// ([`crate::m10_5_clearance_interval::slid_by`]).
fn translated(
    r: &mut Recorder,
    target: RecipeNodeId,
    input: RecipeNodeId,
    dx: Formula,
    dy: Formula,
    dz: Formula,
) -> RecipeNodeId {
    crate::m10_5_clearance_interval::slid_by(r, target, input, [dx, dy, dz])
}

fn extruded(r: &mut Recorder, points: &[(f64, f64)], depth: f64) -> RecipeNodeId {
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon(points.iter().copied())
                .expect("finite corners")
                .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(depth),
        slide: editor_core::straight(),
    })
}

/// **The comb** — an E on its back, extruded 1 m, placed by a document
/// parameter.
///
/// Twelve outer-loop segments, indices as the extrude mints them:
///
/// ```text
///   seg9  seg7        seg5  seg3
///     |     |           |     |
///  ___|     |___________|     |___   y = 2 tops
/// |   |     |           |     |   |
/// |   |_____|           |_____|   |  y = 0.5 slot floors (seg8, seg4)
/// |     0.5                1.0    |  ← slot A width, slot B width
/// |_______________________________|  y = 0 (seg0)
/// x=0   0.5 1.0       1.5   2.5  3.0
/// ```
///
/// The two pairs that matter, and their true separations:
/// (seg7, seg9) at 0.5 m — slot A's walls — and (seg3, seg5) at 1.0 m —
/// slot B's. Neither pair touches, so each is decided by distance.
/// Nothing else in the body is closer than 0.5: the bottom face (seg0)
/// stands 0.5 below each slot floor (seg4, seg8).
///
/// So `min gap over the body = 0.5`, from FOUR distinct non-adjacent
/// pairs — which makes "is every internal gap at least c?" a real
/// question with a real answer, at three different bounds.
fn comb() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let mut r = Recorder::new();
    declare(&mut r, "place", 0.0);
    let solid = extruded(
        &mut r,
        &[
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 2.0),
            (2.5, 2.0),
            (2.5, 0.5),
            (1.5, 0.5),
            (1.5, 2.0),
            (1.0, 2.0),
            (1.0, 0.5),
            (0.5, 0.5),
            (0.5, 2.0),
            (0.0, 2.0),
        ],
        1.0,
    );
    let placed = translated(
        &mut r,
        solid,
        solid,
        Formula::named(name("place"), Dimension::Length),
        Formula::zero(Dimension::Length),
        Formula::zero(Dimension::Length),
    );
    (r.doc, solid, placed)
}

/// **The comb's two slot scopes**: the walls facing `+x` across a slot
/// (seg9 at `x = 0.5`, seg5 at `x = 1.5`) and the walls facing `−x`
/// (seg7 at `x = 1.0`, seg3 at `x = 2.5`). No wall of one meets a wall
/// of the other, so the clearance between them is measured: slot A
/// (seg9, seg7) and the middle tooth (seg5, seg7) at 0.5, slot B (seg5,
/// seg3) at 1.0, and (seg9, seg3) at 2.0. Its least gap is the comb's
/// least internal one, 0.5.
fn slot_walls(doc: &ProfileDoc, minted: RecipeNodeId) -> (Selection, Selection) {
    (
        named(
            minted,
            vec![wall_name(doc, minted, 9), wall_name(doc, minted, 5)],
        ),
        named(
            minted,
            vec![wall_name(doc, minted, 7), wall_name(doc, minted, 3)],
        ),
    )
}

/// **The D3 fixture**: an L-shaped prism and a small block parked in
/// the L's NOTCH, straddling the L's `z = 0` cap plane.
///
/// The L is the unit square with the corner `x > 0.4, y > 0.4` cut
/// away, extruded 1 m. Its bottom cap is therefore an L-shaped planar
/// face whose carrier WINDOW is the whole `[0, 1] × [0, 1]` rectangle —
/// including the notch, where the face has no material at all.
///
/// The block occupies `x ∈ [0.85, 0.95]`, `y ∈ [0.85, 0.95]`,
/// `z ∈ [-0.05, 0.05]`: deep in the notch and straddling `z = 0`. So
///
/// - the true distance from the block to the L's bottom CAP FACE is
///   0.45 m — the reach from `x = 0.85` back to the material at
///   `x = 0.4`;
/// - the distance from the block to that cap's WINDOW is 0, because the
///   window covers the notch and the block crosses its plane.
///
/// An L small enough that the subdivision can actually resolve the
/// difference inside the shipped pair budget, which the comb's 3 × 2
/// cap is not.
fn ell_with_a_block_in_the_notch() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let mut r = Recorder::new();
    declare(&mut r, "place", 0.0);
    let solid = extruded(
        &mut r,
        &[
            (0.0, 0.0),
            (1.0, 0.0),
            (1.0, 0.4),
            (0.4, 0.4),
            (0.4, 1.0),
            (0.0, 1.0),
        ],
        1.0,
    );
    let probe = extruded(
        &mut r,
        &[(0.85, 0.85), (0.95, 0.85), (0.95, 0.95), (0.85, 0.95)],
        0.1,
    );
    let placed = translated(
        &mut r,
        solid,
        probe,
        Formula::named(name("place"), Dimension::Length),
        Formula::zero(Dimension::Length),
        len(-0.05),
    );
    (r.doc, solid, placed)
}

/// Two unit blocks whose facing walls stand `gap` apart, `gap` a
/// literal rather than a parameter so the fixture's separation is
/// exactly the number in its name.
fn blocks_apart(gap: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let mut r = Recorder::new();
    declare(&mut r, "place", 0.0);
    let a = extruded(
        &mut r,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        1.0,
    );
    let b = translated(
        &mut r,
        a,
        a,
        len(1.0 + gap),
        Formula::zero(Dimension::Length),
        Formula::zero(Dimension::Length),
    );
    let _ = translated(
        &mut r,
        a,
        a,
        Formula::named(name("place"), Dimension::Length),
        Formula::zero(Dimension::Length),
        Formula::zero(Dimension::Length),
    );
    (r.doc, a, b)
}

fn wall_name(
    doc: &editor_core::ProfileDoc,
    node: RecipeNodeId,
    seg: u32,
) -> editor_core::StableName {
    fixture::fname(node, fixture::wall(doc, node, seg))
}

fn cap_name(doc: &editor_core::ProfileDoc, node: RecipeNodeId) -> editor_core::StableName {
    fixture::fname(
        node,
        editor_core::test_support::cap_role(doc, node, CapEnd::Start, geom_core::Tol::witness()),
    )
}

fn named(at: RecipeNodeId, names: Vec<editor_core::StableName>) -> Selection {
    Selection {
        at,
        body: 0,
        faces: FaceScope::Named(names),
    }
}

/// The distance between a violation witness's own two points,
/// recomputed here from the report's public fields.
fn witness_distance(report: &ClearanceReport) -> f64 {
    let ClearanceVerdict::Violated(v) = report.verdict() else {
        panic!("expected a violation, got {}", report.verdict().label());
    };
    let (a, b) = (
        crate::fixture::pair(v).a_point,
        crate::fixture::pair(v).b_point,
    );
    let (dx, dy, dz) = (a.x - b.x, a.y - b.y, a.z - b.z);
    (dx * dx + dy * dy + dz * dz).sqrt()
}

fn cfg(pairs: usize, depth: u32) -> ClearanceConfig {
    ClearanceConfig {
        budgets: Budgets {
            max_cell_depth: depth,
            max_cell_pairs: pairs,
        },
        pruning: Pruning::Off,
    }
}

fn at_least(c: f64, config: ClearanceConfig) -> ClearanceQuery<'static> {
    ClearanceQuery {
        stop: crate::fixture::no_stop(),
        bound: ClearanceBound::at_least(c),
        tol: Tol::witness(),
        config,
        oracle: &NoTangents,
        resolver: None,
        symbolic: editor_core::drive::SymbolicDials::default(),
    }
}

fn strict(config: ClearanceConfig) -> ClearanceQuery<'static> {
    ClearanceQuery {
        stop: crate::fixture::no_stop(),
        bound: ClearanceBound::StrictlyPositive,
        tol: Tol::witness(),
        config,
        oracle: &NoTangents,
        resolver: None,
        symbolic: editor_core::drive::SymbolicDials::default(),
    }
}

// ------------------------------ 1. the macroscopic question, end to end

/// **The e2e a consumer actually asks**, on the comb: is every internal
/// gap at least `c`? Asked between the two slot scopes
/// ([`slot_walls`]), which do not meet. Three bounds, three answers,
/// and the answers are the geometry's.
///
/// `c = 0.3` is under both slots and both floor clearances → `Holds`.
/// `c = 0.7` is over slot A (0.5) and under slot B (1.0) → `Violated`.
/// `c = 1.5` is over everything → `Violated`.
///
/// The receipt holds on every one, and the discharge-width fold is
/// printed so a reader can see what the certificate cost.
#[test]
fn the_combs_internal_gaps_answer_at_three_bounds() {
    let (doc, minted, _placed) = comb();
    let (plus, minus) = slot_walls(&doc, minted);
    let leaf = box_of(&doc, "place");
    for (c, expected) in [(0.3, "Holds"), (0.7, "Violated"), (1.5, "Violated")] {
        let report = clearance_at_dials(&doc, &leaf, &plus, &minus, &at_least(c, cfg(65_536, 40)));
        assert!(
            report.receipt().holds(),
            "receipt broken at c = {c}: {}",
            report.serialize()
        );
        assert_eq!(
            report.verdict().label(),
            expected,
            "the comb's minimum internal gap is 0.5 m: at c = {c} {}",
            report.serialize()
        );
        println!(
            "[r2 e2e] c = {c}: {} receipt = {:?} widths = {:?}",
            report.verdict().label(),
            report.receipt(),
            report.widths()
        );
    }
}

/// The same three bounds through the DRIVER-level fold, which is the
/// door a report would call: every certified leaf, the drive's own
/// accounting carried through, and the receipt still a forest.
#[test]
fn the_leaf_fold_answers_the_same_question_over_a_real_drive() {
    let (doc, minted, _placed) = comb();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let verdict = drive(
        &doc,
        &analyzed,
        &DriveConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the comb builds at its nominal");
    assert!(
        !verdict.certified().is_empty(),
        "the drive certifies something to fold over: {}",
        verdict.serialize()
    );
    let (plus, minus) = slot_walls(&doc, minted);
    for (c, expected) in [(0.3, "Holds"), (0.7, "Violated")] {
        let fold = clearance_over_at_dials(
            &doc,
            &analyzed,
            &verdict,
            &plus,
            &minus,
            &at_least(c, cfg(65_536, 40)),
        );
        assert_eq!(fold.verdict.label(), expected, "at c = {c}");
        assert!(fold.receipt.holds(), "{:?}", fold.receipt);
        assert_eq!(fold.leaves.len(), verdict.certified().len());
        assert_eq!(&fold.drive_accounting, verdict.accounting());
        println!(
            "[r2 e2e] fold at c = {c}: {} over {} leaves, receipt = {:?}",
            fold.verdict.label(),
            fold.leaves.len(),
            fold.receipt
        );
    }
}

/// **Witness honesty, recomputed independently.** The violation the
/// comb's slot A produces at `c = 0.7` carries two `f64` points; their
/// distance, recomputed here from the report's own fields, must be the
/// distance the report states AND must itself violate the bound.
#[test]
fn the_combs_violation_witness_re_verifies_from_its_own_points() {
    let (doc, minted, _placed) = comb();
    let left = named(minted, vec![wall_name(&doc, minted, 9)]);
    let right = named(minted, vec![wall_name(&doc, minted, 7)]);
    let report = clearance_at_dials(
        &doc,
        &box_of(&doc, "place"),
        &left,
        &right,
        &at_least(0.7, cfg(65_536, 40)),
    );
    let ClearanceVerdict::Violated(v) = report.verdict() else {
        panic!(
            "slot A is 0.5 wide and the bound is 0.7: {}",
            report.serialize()
        );
    };
    let mine = witness_distance(&report);
    assert_eq!(
        mine,
        crate::fixture::pair(v).distance,
        "the reported distance IS the distance between the reported points"
    );
    assert!(
        mine < 0.7,
        "the witness must violate the bound it witnesses: {mine}"
    );
    // Slot A's walls are 0.5 apart, so any real pair of points on them
    // is at least that far apart — the witness is a configuration the
    // geometry admits.
    assert!(
        mine >= 0.5 - 1.0e-9,
        "the witness is a real configuration on this pair: {mine}"
    );
    // **FIXED, and this is now the pin.** The witness used to be the two
    // cells' MIDPOINTS — a point pair merely inside the bound, while
    // `GeometryWitness`'s own field doc claimed "the closest-point pair
    // the f64 rebuild found". `verify_witness` now searches a station
    // lattice across both cells and keeps the closest pair it finds, and
    // on this pair — two flat walls 0.5 apart — that attains the true
    // closest approach.
    //
    // What is pinned is attainment ON THIS FIXTURE, not a general
    // minimisation guarantee: the search is a bounded lattice, so on a
    // curved pair it returns a near pair rather than the infimum. The
    // field doc and the module door say exactly that; this row is what
    // keeps them honest about the flat case.
    println!("[r2 witness] closest possible on this pair = 0.5, witness reports {mine}");
    assert!(
        mine <= 0.5 + 1.0e-9,
        "the reported pair attains the closest approach these two flat walls \
         admit: {mine} against 0.5"
    );
    assert!(
        crate::fixture::pair(v).a != crate::fixture::pair(v).b,
        "a face is never at a distance from itself"
    );
}

// --------------- 2. the BVH prune decides, and disagrees with the funnel

/// **R2's first falsification of claim 2/D4, FIXED — this row is now
/// its pin.**
///
/// The engine used to have two thresholds for "strictly positive", not
/// one. The funnel's is the band: `ClearanceRead::SelfGap` classifies a
/// separation `d` with `|d| ≤ ε` as `Sign::Zero`, and the site's own
/// doc says a definite `Zero` *is the violation the check exists to
/// find*. The BVH's was a raw `separation_lo(query) > pad` with
/// `pad = c = 0`, so ANY positive box separation pruned the pair before
/// the funnel saw it — a window of width ε in which the engine answered
/// `Holds` on a configuration its own funnel calls a violation, and in
/// which moving two bodies FURTHER APART by less than one tolerance
/// flipped `Violated` to `Holds`.
///
/// The admission threshold now carries the funnel's band, so the whole
/// window is handed over rather than decided by the accelerator. This
/// row walks it at both ends: gap 0 and gap ε/2 reach the funnel and
/// get the same answer from it, which is the violation `decide` says it
/// is.
#[test]
fn a_sub_epsilon_gap_reaches_the_funnel_that_calls_it_a_violation() {
    let eps = Tol::witness().eps();
    let band = Band::linear(Tol::witness()).expect("a linear band");
    // What the engine's OWN funnel says about a separation of ε/2 at
    // the strictly-positive site: it is a violation.
    assert!(
        decide(topo::ClearanceRead::SelfGap, Margin::of(eps / 2.0), band)
            .is_ok_and(|sign| sign == Sign::Zero),
        "the funnel classifies a sub-ε separation as a coincidence, and \
         ClearanceRead::SelfGap reads a definite Zero as the violation"
    );

    // Gap 0: the boxes touch, `separation_lo` is 0, and the pair
    // reaches the funnel.
    let (doc, a, b) = blocks_apart(0.0);
    let touching = clearance_at_dials(
        &doc,
        &box_of(&doc, "place"),
        &Selection::body_of(a),
        &Selection::body_of(b),
        &strict(cfg(4_096, 24)),
    );
    assert!(
        touching.receipt().candidates > 0,
        "the control: a coincidence reaches the funnel: {}",
        touching.serialize()
    );
    assert_eq!(
        touching.verdict().label(),
        "Violated",
        "the control: a coincidence is reported, not certified strictly positive: {}",
        touching.serialize()
    );

    // Gap ε/2: strictly further apart, still a coincidence at the run's
    // tolerance — and it gets the SAME answer, which is the point. The
    // ε-wide window between the two thresholds is gone.
    let (doc, a, b) = blocks_apart(eps / 2.0);
    let pruned = clearance_at_dials(
        &doc,
        &box_of(&doc, "place"),
        &Selection::body_of(a),
        &Selection::body_of(b),
        &strict(cfg(4_096, 24)),
    );
    assert!(
        pruned.receipt().candidates > 0,
        "a sub-ε separation is admitted rather than decided by the accelerator: {}",
        pruned.serialize()
    );
    assert_eq!(
        pruned.verdict().label(),
        "Violated",
        "and the funnel calls it what `decide` above calls it: {}",
        pruned.serialize()
    );
    // The two ends of the ε-window answer alike: no tolerance-scale
    // movement flips the verdict.
    assert_eq!(touching.verdict().label(), pruned.verdict().label());
}

/// **R2's second falsification, FIXED — this row is now its pin.**
///
/// The strictly-positive VIOLATION arm used to have no reachable path.
/// The margin at `ClearanceRead::SelfGap` is `d − 0`, and `d` is an
/// interval NORM, so its enclosure is never negative: `Sign::Negative`
/// — the arm every other bound reaches a violation through — cannot
/// occur. The only remaining route was `Sign::Zero`, which at
/// `Decide for Interval` requires the WHOLE enclosure inside `[-ε, ε]`,
/// which in turn demands both domain cells be shrunk below the run's ε:
/// thirty halvings per axis, four axes, on every pair. Two bodies that
/// INTERPENETRATE — as gross a self-intersection as geometry admits —
/// could not be reported `Violated`; the engine spent its budget and
/// refused.
///
/// The engine now runs an EXHIBIT arm beside the enclosure arm: it
/// rebuilds the cell pair at `f64`, searches for a close pair on it, and
/// decides at the same funnel site. A configuration that really is
/// coincident produces a witness in one cell, so an interpenetration is
/// reported rather than refused, at any budget.
///
/// What the witness reports is a COINCIDENCE — two points within ε of
/// each other on the two surfaces — and that is the witness intended: a
/// violating pair, never a penetration depth (ERROR-DESIGN E3). A
/// consumer learns "these faces touch", and how much material the two
/// share is the census's question.
#[test]
fn an_interpenetration_is_reported_violated_not_refused() {
    // Two unit blocks overlapping by half their width.
    let (doc, a, b) = blocks_apart(-1.5);
    let (sa, sb) = (Selection::body_of(a), Selection::body_of(b));
    for pairs in [4_096usize, 16_384, 65_536] {
        let report = clearance_at_dials(
            &doc,
            &box_of(&doc, "place"),
            &sa,
            &sb,
            &strict(cfg(pairs, 40)),
        );
        let r = report.receipt();
        assert!(r.holds(), "{r:?}");
        assert!(
            r.candidates > 0,
            "interpenetrating boxes are never pruned: {r:?}"
        );
        assert_eq!(
            r.violated,
            1,
            "exactly one cell pair of an interpenetration is classified before the \
             sweep stops at {pairs} pairs: {}",
            report.serialize()
        );
        let ClearanceVerdict::Violated(v) = report.verdict() else {
            panic!(
                "gross interpenetration answers Violated at {pairs} pairs: {}",
                report.serialize()
            );
        };
        // The residue: the witness is a coincidence, not a depth. The
        // two reported points are within the run's ε of each other even
        // though the bodies overlap by 0.5 m.
        assert!(
            crate::fixture::pair(v).distance <= Tol::witness().eps(),
            "the witness is a coincidence: {}",
            crate::fixture::pair(v).distance
        );
        // Cheap at every budget, because the sweep stops at the witness.
        assert!(
            r.discharged + r.violated + r.refused <= 8,
            "and it costs a handful of cells whatever the budget: {r:?}"
        );
    }
}

/// **FLIPPED by SELFX.** The finding was a vacuity on the shipped
/// acceptance's own shape: `self_intersection` over a sound prism
/// examined ZERO pairs, because the wedge rule removed every pair that
/// shared a vertex and the proximity prune removed every other one, so
/// the claim-6 row passed without the funnel classifying anything.
///
/// Now the question proves the boundary injective, and every face pair
/// is examined, a face against itself included: each of the comb's 14
/// planar faces is discharged against itself by kind, the touching
/// pairs (a wall and its neighbours, the caps) are certified by a local
/// certificate, and only pairs that do not touch are left to distance.
#[test]
fn self_intersection_over_a_sound_body_examines_every_face_pair() {
    let (doc, minted, _placed) = comb();
    let report = self_intersection(
        &doc,
        &box_of(&doc, "place"),
        &Selection::body_of(minted),
        &editor_core::Stop::default(),
        Tol::witness(),
    );
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "{}",
        report.serialize()
    );
    let r = report.receipt();
    assert!(r.holds(), "{r:?}");
    assert_eq!(r.by_kind, 14, "every face against itself, by kind: {r:?}");
    assert!(r.certified > 0, "the touching pairs certified: {r:?}");
    assert_ne!(r, CellReceipt::default());
}

/// A pipe a unit high, of radii 1 and 0.5, each circle two arcs, placed by
/// a document parameter: its two outer walls meet along two seams, and its
/// two inner ones, and no first cell certifies such a pair.
fn pipe() -> (ProfileDoc, RecipeNodeId) {
    let mut r = Recorder::new();
    declare(&mut r, "place", 0.0);
    let circle = |radius: f64| LoopProgram::CircleSplit {
        centre: [len(0.0), len(0.0)].into(),
        radius: len(radius),
        n: 2,
        phase: Formula::zero(Dimension::Angle),
    };
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![circle(1.0).into(), circle(0.5).into()],
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(1.0),
        slide: editor_core::straight(),
    });
    translated(
        &mut r,
        solid,
        solid,
        Formula::named(name("place"), Dimension::Length),
        Formula::zero(Dimension::Length),
        Formula::zero(Dimension::Length),
    );
    (r.doc, solid)
}

/// The door's self-intersection question of `of`, with no depth to split
/// in.
fn asked_with_no_depth(doc: &ProfileDoc, of: &Selection) -> ClearanceReport {
    let stop = editor_core::Stop::default();
    let shipped = ClearanceConfig::default();
    let query = ClearanceQuery {
        config: ClearanceConfig {
            budgets: Budgets {
                max_cell_depth: 0,
                ..shipped.budgets
            },
            ..shipped
        },
        ..ClearanceQuery::strictly_positive(&stop, Tol::witness())
    };
    clearance_at_dials(doc, &box_of(doc, "place"), of, of, &query)
}

/// Whether `report` refuses a pair of two faces for want of a split: a
/// touching pair the certificate could not part whole, or a pair that
/// shares nothing, for its depth.
fn refuses_to_split(report: &ClearanceReport) -> bool {
    let ClearanceVerdict::Refused(ClearanceRefusal::Engine { refusal, .. }) = report.verdict()
    else {
        return false;
    };
    match refusal {
        EngineRefusal::Uncertified {
            a,
            b,
            spent: Some(0),
            ..
        }
        | EngineRefusal::Budget {
            stop: CellBudget::Depth { max_cell_depth: 0 },
            a,
            b,
        } => a != b,
        _ => false,
    }
}

/// **The door's self-intersection question ends at its first
/// finding.** The pipe asked with no depth to split in: the first pair that
/// would split refuses, naming its two faces, and the question ends there,
/// one cell pair refused and the rest abandoned. The two outer walls, asked
/// alone, refuse, and so do the two inner ones, so more than one pair of
/// the pipe would. Red where the walk reads on past a refusal: every such
/// pair refuses in its turn.
#[test]
fn self_intersection_ends_at_its_first_refusal() {
    let (doc, minted) = pipe();
    for circle in [0, 1] {
        let wall = |arc: usize| {
            let piece = fixture::piece(&doc, minted, circle, arc);
            fixture::fname(minted, editor_core::RoleSeg::Lateral(piece.into()))
        };
        let alone = asked_with_no_depth(&doc, &named(minted, vec![wall(0), wall(1)]));
        assert!(refuses_to_split(&alone), "{circle}: {}", alone.serialize());
    }
    let report = asked_with_no_depth(&doc, &Selection::body_of(minted));
    assert!(refuses_to_split(&report), "{}", report.serialize());
    let r = report.receipt();
    assert!(r.holds(), "{r:?}");
    assert_eq!(r.refused, 1, "one finding: {r:?}");
    assert!(r.abandoned > 0, "the rest unread: {r:?}");
}

/// **The comb holds with no depth to split in.** Its outline is a simple
/// polygon of square corners, so its extrusion is embedded, and no two of
/// its parts that do not touch stand closer than 0.5 (each slot, tooth and
/// gap between tops is 0.5 or wider, and the slot floors stand 0.5 over the
/// base). Every face is bounded by lines, so of two that share an
/// edge one is read off the other's plane at its vertices, in the first
/// cell. Red where such a pair has to split.
#[test]
fn the_comb_holds_with_no_depth() {
    let (doc, minted, _placed) = comb();
    let report = asked_with_no_depth(&doc, &Selection::body_of(minted));
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "{}",
        report.serialize()
    );
}

// ------------------------------ 3. D3: a witness outside the trimmed face

/// **Deviation D3, as a number — FLIPPED, and now the contract.** The
/// L's bottom cap is L-shaped and its WINDOW is still the bounding
/// square, which still covers the notch. What changed is what the
/// engine does with the notch: the cap's window now carries the face's
/// boundary in its own chart, every cell that boundary certifies empty
/// of face is discharged vacuously, and no lattice station out in the
/// notch is a witness candidate.
///
/// So the block parked in the notch — 0.45 m from the FACE, 0 m from
/// the WINDOW — no longer breaks a bound of 0.3, which is what the two
/// faces always satisfied. The finding this row pinned (a witness
/// whose `(u, v)` lands where the body has no material) was fixed by
/// TRIM-3 PR-2; the receipt pinned below is the row's grip on WHY,
/// because a `Holds` bought by a smaller budget, a pruned candidate or
/// a drop rule that dropped the whole window would look the same.
#[test]
fn a_violation_witness_cannot_land_where_the_face_is_not() {
    let (doc, ell, block_node) = ell_with_a_block_in_the_notch();
    let cap = named(ell, vec![cap_name(&doc, ell)]);
    let block = Selection::body_of(block_node);
    let report = clearance_at_dials(
        &doc,
        &box_of(&doc, "place"),
        &cap,
        &block,
        &at_least(0.3, cfg(65_536, 40)),
    );
    println!(
        "[r2 D3] L cap vs the block in the notch at c = 0.3: decided {:?}, {}",
        report.decided(),
        report.serialize()
    );
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "the cap's material is 0.45 m from the block, so 0.3 holds on the faces: {}",
        report.serialize()
    );
    assert!(report.receipt().holds());
    // **`outside > 0` was the wrong pin and this is why.** It is
    // monotone the wrong way: a region reading with its sides inverted
    // certifies the MATERIAL outside, drops the straddling root pair
    // vacuously, and reports `candidates=6 discharged=6 outside=6
    // splits=0` — also `Holds`, also `outside > 0`. What separates
    // "dropped the notch" from "dropped everything" is that the sweep
    // went on to SUBDIVIDE and then discharge pairs at the funnel:
    // `discharged` strictly above `outside`, and splits on the board.
    let r = report.receipt();
    assert!(
        r.outside <= r.discharged,
        "`outside` is a sub-count of `discharged`: {r:?}"
    );
    assert!(
        r.splits > 0 && r.discharged > r.outside,
        "the notch cells were proven empty of face and the REST was subdivided and \
         discharged at the funnel — a drop rule that dropped everything would report \
         splits = 0 and discharged == outside: {}",
        report.serialize()
    );
    assert_eq!(
        (r.candidates, r.discharged, r.splits, r.outside),
        (6, 30, 24, 18),
        "the measured receipt, pinned so a drop rule that drops more or fewer cells than \
         the notch's says so. RE-BASELINED from (6, 18, 12, 6) when cells came to be \
         decided off the face's edges in model space: a notch cell drops once the ball \
         about its centre clears the L's edges, which takes a split more than the \
         rectangle did: {}",
        report.serialize()
    );
    assert!(
        report.decided() > 0,
        "the faces' regions were read: some cell was decided against its face: {}",
        report.serialize()
    );
}

/// The other direction of D3, which is the one soundness rests on: a
/// bound the WINDOW satisfies is a bound the FACES satisfy. The block's
/// real 0.45 m stand-off from the L's `x = 0.4` wall certifies at a
/// bound under it.
#[test]
fn holds_over_the_window_is_holds_over_the_face() {
    let (doc, ell, block_node) = ell_with_a_block_in_the_notch();
    // The L's notch wall at x = 0.4 (outer-loop segment 2 runs
    // (1.0, 0.4) → (0.4, 0.4); segment 3 runs (0.4, 0.4) → (0.4, 1.0)).
    let wall = named(ell, vec![wall_name(&doc, ell, 3)]);
    let block = Selection::body_of(block_node);
    let report = clearance_at_dials(
        &doc,
        &box_of(&doc, "place"),
        &wall,
        &block,
        &at_least(0.2, cfg(65_536, 40)),
    );
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "the block stands 0.45 m from the notch wall: {}",
        report.serialize()
    );
    assert!(report.receipt().holds());
}

// ------------------------------------ 4. totality and the receipt identity

/// **Trichotomy totality on a fixture the shipped sweep does not use**,
/// over the full product of bounds, pair budgets and depth budgets —
/// including the degenerate corners the shipped sweep leaves out: a
/// zero pair budget, a zero depth budget, `c = 0` and a `c` past the
/// whole body.
///
/// Every run lands in exactly one arm and every receipt is a forest.
#[test]
fn every_configuration_lands_in_one_arm_with_a_holding_receipt() {
    let (doc, minted, _placed) = comb();
    let sel = Selection::body_of(minted);
    let leaf = box_of(&doc, "place");
    let mut seen: BTreeMap<&'static str, usize> = BTreeMap::new();
    for c in [0.0, 0.05, 0.5, 0.75, 4.0] {
        for pairs in [0usize, 1, 7, 512] {
            for depth in [0u32, 1, 6] {
                let report =
                    clearance_at_dials(&doc, &leaf, &sel, &sel, &at_least(c, cfg(pairs, depth)));
                let r = report.receipt();
                assert!(
                    r.holds(),
                    "receipt broken at c = {c}, pairs = {pairs}, depth = {depth}: {}",
                    report.serialize()
                );
                let label = report.verdict().label();
                assert!(["Holds", "Violated", "Refused"].contains(&label));
                *seen.entry(label).or_default() += 1;
            }
        }
    }
    println!("[r2] arms reached: {seen:?}");
    assert!(
        seen.len() >= 2,
        "the sweep is not vacuous — it reaches more than one arm: {seen:?}"
    );
}

/// The same totality for the STRICT question, which the shipped sweep
/// never varies over budgets at all.
#[test]
fn the_strict_question_is_total_over_budgets_too() {
    let (doc, a, b) = blocks_apart(0.0);
    let (sa, sb) = (Selection::body_of(a), Selection::body_of(b));
    let leaf = box_of(&doc, "place");
    for pairs in [0usize, 1, 3, 64, 4_096] {
        for depth in [0u32, 2, 12] {
            let report = clearance_at_dials(&doc, &leaf, &sa, &sb, &strict(cfg(pairs, depth)));
            assert!(
                report.receipt().holds(),
                "receipt broken at pairs = {pairs}, depth = {depth}: {}",
                report.serialize()
            );
            assert!(["Holds", "Violated", "Refused"].contains(&report.verdict().label()));
        }
    }
}

/// A single-face selection against itself. It used to be a query with
/// no candidate pair at all, answering `Holds` at an empty receipt; a
/// clearance is metric now, so the face meets itself and the two scopes
/// are 0 apart, read off the topology at the root — `Violated` at 0,
/// with the receipt holding and the rest of the frontier abandoned.
#[test]
fn a_single_face_against_itself_meets_itself_and_reads_zero() {
    let (doc, minted, _placed) = comb();
    let one = named(minted, vec![wall_name(&doc, minted, 0)]);
    let report = clearance_at_dials(
        &doc,
        &box_of(&doc, "place"),
        &one,
        &one,
        &at_least(1.0, cfg(65_536, 40)),
    );
    let ClearanceVerdict::Violated(v) = report.verdict() else {
        panic!("a face against itself is 0 apart: {}", report.serialize());
    };
    assert_eq!(
        crate::fixture::pair(v).distance,
        0.0,
        "{}",
        report.serialize()
    );
    assert_eq!(
        crate::fixture::pair(v).a,
        crate::fixture::pair(v).b,
        "on the face itself"
    );
    assert!(report.receipt().holds());
    assert_eq!(report.receipt().splits, 0, "decided at the root");
}

/// A bound that is not a number. `c = NaN` must not be a silent pass
/// and must not hang: the engine has to land in the trichotomy like
/// every other input.
#[test]
fn a_bound_that_is_not_a_number_still_lands_in_the_trichotomy() {
    let (doc, minted, _placed) = comb();
    let sel = Selection::body_of(minted);
    for c in [f64::NAN, f64::INFINITY, -1.0] {
        let report = clearance_at_dials(
            &doc,
            &box_of(&doc, "place"),
            &sel,
            &sel,
            &at_least(c, cfg(256, 8)),
        );
        assert!(
            report.receipt().holds(),
            "receipt broken at c = {c}: {}",
            report.serialize()
        );
        println!("[r2] c = {c} → {}", report.verdict().label());
        assert!(["Holds", "Violated", "Refused"].contains(&report.verdict().label()));
    }
}

// ------------------------------------------- 5. the accelerator seam

/// An oracle that claims monotonicity in a parameter the separation is
/// NOT monotone in — the seam's contract says the claim is the
/// implementor's and the engine cannot check it, so this is what an
/// M10-4 seed getting it wrong looks like from here.
struct AlwaysDecreasing;

impl MonotoneOracle for AlwaysDecreasing {
    fn monotone_in(&self, _param: editor_core::VarId) -> Option<Sign> {
        Some(Sign::Negative)
    }
}

/// **The accelerator is removable**, on the comb, at every bound the
/// engine answers definitely: `Pruning::Off` and `Pruning::Facets` with
/// a truthful oracle agree on the VERDICT.
///
/// The comb's separations do not move with a rigid placement, so
/// `Sign::Zero` (constant) is the honest claim for its one parameter,
/// and both facet choices are then legitimate.
#[test]
fn the_accelerator_changes_no_verdict_on_the_comb() {
    struct Constant;
    impl MonotoneOracle for Constant {
        fn monotone_in(&self, _param: editor_core::VarId) -> Option<Sign> {
            Some(Sign::Zero)
        }
    }
    let (doc, minted, _placed) = comb();
    let sel = Selection::body_of(minted);
    let leaf = box_of(&doc, "place");
    for c in [0.3, 0.7, 1.5] {
        let off = clearance_at_dials(&doc, &leaf, &sel, &sel, &at_least(c, cfg(4_096, 20)));
        let on = clearance_at_dials(
            &doc,
            &leaf,
            &sel,
            &sel,
            &ClearanceQuery {
                stop: crate::fixture::no_stop(),
                bound: ClearanceBound::at_least(c),
                tol: Tol::witness(),
                config: ClearanceConfig {
                    pruning: Pruning::Facets,
                    ..cfg(4_096, 20)
                },
                oracle: &Constant,
                resolver: None,
                symbolic: editor_core::drive::SymbolicDials::default(),
            },
        );
        assert_eq!(
            off.verdict().label(),
            on.verdict().label(),
            "the accelerator moved a verdict at c = {c}: {} vs {}",
            off.serialize(),
            on.serialize()
        );
        assert_eq!(off.verdict().holds(), on.verdict().holds());
    }
}

/// **E9's forfeit, on my own fixture**: `Facets` with an oracle that
/// certifies nothing is `Off`, bit for bit.
#[test]
fn no_tangents_forfeits_the_pruning_and_nothing_else_on_the_comb() {
    let (doc, minted, _placed) = comb();
    let sel = Selection::body_of(minted);
    let leaf = box_of(&doc, "place");
    for c in [0.3, 0.7] {
        let off = clearance_at_dials(&doc, &leaf, &sel, &sel, &at_least(c, cfg(4_096, 20)));
        let forfeited = clearance_at_dials(
            &doc,
            &leaf,
            &sel,
            &sel,
            &ClearanceQuery {
                stop: crate::fixture::no_stop(),
                bound: ClearanceBound::at_least(c),
                tol: Tol::witness(),
                config: ClearanceConfig {
                    pruning: Pruning::Facets,
                    ..cfg(4_096, 20)
                },
                oracle: &NoTangents,
                resolver: None,
                symbolic: editor_core::drive::SymbolicDials::default(),
            },
        );
        assert_eq!(off.serialize(), forfeited.serialize(), "at c = {c}");
    }
}

/// **The seam's soundness question**, asked the way the trait's own doc
/// invites: the engine cannot check the claim, so a WRONG `Some(sign)`
/// silently restricts the box to a facet the minimum is not on.
///
/// On this fixture the separations do not move with the parameter, so a
/// wrong sign costs nothing and the verdicts agree — which is what the
/// row asserts. The finding it evidences is not a red here: it is that
/// nothing in the engine, the suite, or the seam's type can tell a
/// truthful oracle from `AlwaysDecreasing`, and on a fixture where the
/// separation DID move with the parameter the wrong facet would be the
/// wrong answer, reported as a certificate.
#[test]
fn a_lying_oracle_is_indistinguishable_at_the_seam() {
    let (doc, minted, _placed) = comb();
    let sel = Selection::body_of(minted);
    let leaf = box_of(&doc, "place");
    let truthful = clearance_at_dials(&doc, &leaf, &sel, &sel, &at_least(0.7, cfg(4_096, 20)));
    let lying = clearance_at_dials(
        &doc,
        &leaf,
        &sel,
        &sel,
        &ClearanceQuery {
            stop: crate::fixture::no_stop(),
            bound: ClearanceBound::at_least(0.7),
            tol: Tol::witness(),
            config: ClearanceConfig {
                pruning: Pruning::Facets,
                ..cfg(4_096, 20)
            },
            oracle: &AlwaysDecreasing,
            resolver: None,
            symbolic: editor_core::drive::SymbolicDials::default(),
        },
    );
    assert_eq!(
        truthful.verdict().label(),
        lying.verdict().label(),
        "on a rigid placement the facet choice cannot matter — which is \
         exactly why this fixture cannot detect a wrong claim"
    );
}

// ---------------------------------------------------- 6. D9 determinism

/// **D9 across SCHEDULES.** The clearance engine has no parallel path
/// of its own — `Sweep::run` is a sequential stack walk and
/// `clearance_over_at_dials` a sequential fold — so the only schedule that can
/// move is the DRIVER's, which decides the leaf set and its order. The
/// fold's answer must be the same over a parallel drive and a
/// sequential one, receipt and widths included.
#[test]
fn the_fold_is_the_same_over_a_parallel_and_a_sequential_drive() {
    let (doc, minted, _placed) = comb();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let sel = Selection::body_of(minted);
    let run = |parallel: bool| {
        let verdict = drive(
            &doc,
            &analyzed,
            &DriveConfig {
                parallel,
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the comb builds at its nominal");
        let fold = clearance_over_at_dials(
            &doc,
            &analyzed,
            &verdict,
            &sel,
            &sel,
            &at_least(0.7, cfg(4_096, 20)),
        );
        (
            fold.verdict.label().to_owned(),
            fold.receipt,
            fold.leaves.len(),
            fold.widths,
        )
    };
    assert_eq!(run(true), run(false));
}

/// **A fold over a drive that certified NOTHING used to answer
/// `Holds`; FIXED, and this row is now its pin.**
///
/// `LeafFold::verdict` started at `Holds` and was only ever moved by a
/// leaf, so a drive whose every leaf refused handed a consumer
/// `verdict.holds() == Some(true)` over zero examined leaves — against
/// the tree's own convention that nothing collapses a refusal into a
/// silent pass (`ClearanceVerdict::holds` returns `None` for a refusal
/// for exactly that reason).
///
/// The door now refuses `NothingCertified` over an empty leaf set,
/// carrying the count of leaves the DRIVE refused so the consumer can
/// see why there was nothing to answer over.
#[test]
fn a_fold_over_zero_certified_leaves_refuses_by_name() {
    let (doc, minted, _placed) = comb();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    // A zero-leaf budget: the root leaf is refused and nothing is
    // certified (the driver's own documented `max_leaves = 0` corner).
    let verdict = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: 0,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the comb builds at its nominal");
    if !verdict.certified().is_empty() {
        println!("[r2] the zero-leaf drive still certified; row is evidence-only here");
        return;
    }
    let sel = Selection::body_of(minted);
    let fold = clearance_over_at_dials(
        &doc,
        &analyzed,
        &verdict,
        &sel,
        &sel,
        &at_least(0.7, cfg(4_096, 20)),
    );
    assert_eq!(fold.leaves.len(), 0);
    let ClearanceVerdict::Refused(ClearanceRefusal::NothingCertified { refused_leaves }) =
        &fold.verdict
    else {
        panic!(
            "a certificate over nothing is refused by name: {:?}",
            fold.verdict
        );
    };
    assert!(
        *refused_leaves > 0,
        "and it says how many leaves the drive refused: {refused_leaves}"
    );
    assert_eq!(
        fold.verdict.holds(),
        None,
        "`holds()` — the accessor a consumer gates on — is not a pass"
    );
    assert_eq!(fold.mass.holds, Ok(0.0), "no mass held: {:?}", fold.mass);
    assert!(
        fold.mass.unresolved().expect("the box prices") > 0.99,
        "and the certificate covers none of the parameter box: {:?}",
        fold.mass
    );
    println!(
        "[r2] zero-leaf fold: verdict = {}, leaves = {}, accounting = {:?}",
        fold.verdict.label(),
        fold.leaves.len(),
        fold.drive_accounting
    );
}

/// Determinism is not just repeat-stability: the answer must not depend
/// on WHICH equivalent spelling of the selection produced it. The same
/// two faces named in the other order must give the same verdict and
/// the same receipt.
#[test]
fn the_answer_does_not_depend_on_the_order_names_are_written_in() {
    let (doc, minted, _placed) = comb();
    let forward = named(
        minted,
        vec![wall_name(&doc, minted, 7), wall_name(&doc, minted, 9)],
    );
    let reverse = named(
        minted,
        vec![wall_name(&doc, minted, 9), wall_name(&doc, minted, 7)],
    );
    let leaf = box_of(&doc, "place");
    let a = clearance_at_dials(
        &doc,
        &leaf,
        &forward,
        &forward,
        &at_least(0.7, cfg(4_096, 20)),
    );
    let b = clearance_at_dials(
        &doc,
        &leaf,
        &reverse,
        &reverse,
        &at_least(0.7, cfg(4_096, 20)),
    );
    assert_eq!(a.serialize(), b.serialize());
}

// -------------------------------------- 7. the refusal arms with no rows

/// **`EngineRefusal::Unsupported` has no row in the shipped suite**,
/// though §3 of the spec requires the behaviour and the suite's own
/// comment promises "the table rows below". This is that row, on the
/// carrier class the fixture library can actually build: a cylindrical
/// face is admitted, so the refusal has to be reached another way —
/// through a selection naming a face of a body the fold does not carry.
///
/// What it pins is the direction: a carrier the engine cannot window
/// must produce a NAMED class, never a skip and never a sample.
#[test]
fn the_unsupported_arm_names_its_carrier_class_when_it_fires() {
    // Every carrier this fixture library builds (plane) is admitted, so
    // the row asserts the reachable half: the refusal type carries a
    // named class and a face, and `name()` is stable for goldening —
    // the engine's, and the document door's, which forwards it.
    let refusal = EngineRefusal::Unsupported {
        carrier: "a face whose carrier does not certify",
        face: topo::entity::FaceKey::default(),
        side: Which::First,
    };
    assert_eq!(refusal.name(), "unsupported");
    let at = RecipeNodeId::new(0, 0);
    let refusal = ClearanceRefusal::Engine {
        refusal,
        sides: [(at, 0), (at, 0)],
    };
    assert_eq!(
        refusal.name(),
        "unsupported",
        "the door forwards the engine's class"
    );
    // And the engine's own admission door refuses rather than skipping:
    // a comb face that IS admitted produces a window, so the contrast
    // is that no code path drops a face silently — every face of a
    // selection reaches `window_of`, which either windows it or refuses
    // the whole query.
    let (doc, minted, _placed) = comb();
    let report = self_intersection(
        &doc,
        &box_of(&doc, "place"),
        &Selection::body_of(minted),
        &editor_core::Stop::default(),
        Tol::witness(),
    );
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "{}",
        report.serialize()
    );
}

/// **The pair budget is enforced at admission, and the refusal is
/// PRICED rather than a partial answer.** A budget of one pair on a
/// body with many candidates must refuse, and the receipt must still
/// account for every candidate.
#[test]
fn a_one_pair_budget_refuses_and_still_accounts_for_every_candidate() {
    let (doc, minted, _placed) = comb();
    let sel = Selection::body_of(minted);
    let report = clearance_at_dials(
        &doc,
        &box_of(&doc, "place"),
        &sel,
        &sel,
        &at_least(1.5, cfg(1, 40)),
    );
    let r = report.receipt();
    assert!(r.holds(), "{r:?}");
    assert!(r.candidates > 1, "the fixture really has many pairs: {r:?}");
    assert!(
        matches!(
            report.verdict(),
            ClearanceVerdict::Refused(ClearanceRefusal::Engine {
                refusal: EngineRefusal::Budget { .. },
                ..
            }) | ClearanceVerdict::Violated(_)
        ),
        "a starved budget is priced, never silence: {}",
        report.serialize()
    );
}

/// The verdict-combination order, exercised where it matters: a run
/// that contains BOTH a definite violation and a priced refusal reports
/// the violation, and the receipt shows both.
#[test]
fn a_violation_outranks_a_refusal_and_the_receipt_shows_both() {
    let (doc, minted, _placed) = comb();
    let sel = Selection::body_of(minted);
    let report = clearance_at_dials(
        &doc,
        &box_of(&doc, "place"),
        &sel,
        &sel,
        &at_least(1.5, cfg(4_096, 40)),
    );
    let r = report.receipt();
    assert!(r.holds(), "{r:?}");
    if r.refused > 0 && r.violated > 0 {
        assert_eq!(
            report.verdict().label(),
            "Violated",
            "a finding outranks an unknown: {}",
            report.serialize()
        );
    }
    println!("[r2] combination-order receipt: {r:?}");
}

// -------------------------------------------- 8. the measured limit

/// **The cost claim, re-measured on the comb.** R2 found the PR body's
/// "logarithmic depth, exponential cost" sentence — which reads as
/// monotone, tighter bound more work — false, and it was: the curve was
/// U-shaped, because a bound above the pair's FURTHEST separation was a
/// definite violation at the ROOT while a bound just below it spent the
/// whole 65 536-pair budget.
///
/// **Both the sentence and the middle of the U are now gone**, and this
/// row is the pin on what replaced them. The sweep stops at the first
/// VERIFIED witness, and the exhibit arm finds one at the root of any
/// pair the geometry really does bring within the bound. So the
/// violated regime is FLAT AND CHEAP: every bound slot A breaks costs
/// one classified cell pair, whether it is broken by a millimetre or by
/// a metre and a half.
///
/// What a budget still buys is the FRONTIER, measured as the last point
/// of this row: a bound the pair's own closest approach is past by a
/// length in the sliver band is undecided at every depth, and that is the
/// run that exhausts the dial and refuses, priced.
#[test]
fn the_cost_curve_is_flat_where_the_bound_is_broken() {
    let (doc, minted, _placed) = comb();
    // Two scopes, one wall each: a scope asked against itself meets
    // itself and reads 0 off topology, which is not slot A's gap.
    let left = named(minted, vec![wall_name(&doc, minted, 7)]);
    let right = named(minted, vec![wall_name(&doc, minted, 9)]);
    let leaf = box_of(&doc, "place");
    let mut costs = Vec::new();
    for c in [2.0, 1.5, 1.0, 0.8, 0.6] {
        let report = clearance_at_dials(&doc, &leaf, &left, &right, &at_least(c, cfg(65_536, 40)));
        let r = report.receipt();
        assert!(r.holds());
        assert_eq!(
            report.verdict().holds(),
            Some(false),
            "slot A's 0.5 m gap breaks every bound in this row: c = {c}, {}",
            report.serialize()
        );
        let cells = r.discharged + r.violated + r.refused;
        println!(
            "[r2 limit] c = {c}: cells = {cells}, splits = {}, widths = {:?}",
            r.splits,
            report.widths()
        );
        costs.push((c, cells));
    }
    assert!(
        costs.iter().all(|&(_, cells)| cells == 1),
        "every broken bound costs one classified cell pair, across a slack range \
         of more than thirty to one: {costs:?}"
    );

    // At the closest approach itself the bound holds, in one cell.
    let kept = clearance_at_dials(&doc, &leaf, &left, &right, &at_least(0.5, cfg(65_536, 40)));
    assert_eq!(kept.verdict(), &ClearanceVerdict::Holds);
    assert_eq!(kept.receipt().splits, 0, "{}", kept.render());

    // The frontier: the pair's closest approach past `c` by a length in
    // the band. Nothing is ever definitely under it, nothing ever clears
    // it, and the run spends the whole dial before refusing, priced.
    let c = crate::m10_5_clearance_interval::in_doubt_from(0.5);
    let frontier = clearance_at_dials(&doc, &leaf, &left, &right, &at_least(c, cfg(65_536, 40)));
    let fr = frontier.receipt();
    assert!(fr.holds(), "{fr:?}");
    let frontier_cells = fr.discharged + fr.violated + fr.refused;
    println!(
        "[r2 limit] the frontier at c = {c}: cells = {frontier_cells}, splits = {}, \
         widths = {:?}",
        fr.splits,
        frontier.widths()
    );
    assert!(
        matches!(
            frontier.verdict(),
            ClearanceVerdict::Refused(ClearanceRefusal::Engine {
                refusal: EngineRefusal::Budget { .. },
                ..
            })
        ),
        "the frontier is where a budget is actually spent: {}",
        frontier.serialize()
    );
    assert!(
        frontier_cells > 1_000,
        "and it costs orders more than either resolvable end: {frontier_cells} \
         against {costs:?}"
    );
}
