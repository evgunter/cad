//! **A clearance is an assertion decided by the sweep** (ERROR-DESIGN
//! E3's clearance amendment, E7; DESIGN `[assertions]`).
//!
//! What this suite claims, in the order the rows make the claims:
//!
//! 1. A lower bound the neck violates is `Violated` with a pair of face
//!    points closer than it, verified at `f64`.
//! 2. An upper bound the neck meets is proved by a pair within it, and
//!    one it exceeds is `Exceeded`: every pair certified clear of it.
//! 3. A band, and `= c`, are ONE sweep: the receipt counts each face
//!    pair once, not once per bound.
//! 4. A bound that is not a distance refuses typed — the verdict's third
//!    state, never a poisoned node.
//! 5. At a point scalar the assertion reads that third state, naming the
//!    certifying lane, and the document still builds.
//! 6. Over a tolerance box, `drive::assertion_at` answers per certified
//!    leaf, each lower bound's pair stood at the leaf's midpoint, and an
//!    upper bound that holds over part of the box only is decided per
//!    leaf by the drive's bisection — never at one point for the whole.
//! 7. An upper bound over a parameter box is universal: it is `Within`
//!    only when one pair of face stations is within it at EVERY point of
//!    the box, `Exceeded` when no pair is within it at any, and
//!    otherwise refused `box_dependent` — the drive's cue to bisect.
//! 8. Scopes that meet are 0 apart at every realization, read off
//!    topology: an upper bound between them is `Within` over any box,
//!    and a lower bound above 0 is `Violated` by the meeting pair.
//!
//! # The fixture, and why it is the dumbbell
//!
//! Two blobs joined by a neck whose two facing walls sit at `y = 0.8`
//! and `y = 1.2`, so the true clearance between them is exactly `0.4` —
//! a number written into the geometry rather than measured out of it.
//! The two walls share no vertex, so the pair is decided by subdivision
//! rather than read off shared topology; they are two faces of ONE body.
//!
//! # The box-dependent fixture
//!
//! Two unit blocks whose facing walls stand `0.4 + gap` apart, `gap` a
//! document parameter over a MACROSCOPIC box (`±0.05`): a rigid
//! translation replays at any width, so its clearance runs from 0.35 to
//! 0.45 across the box and `≤ 0.42` holds over part of it only. It is
//! the fixture rows 6 and 7 need, because the dumbbell's neck does not
//! move with its parameter and so cannot tell a point from a box.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::analysis::{AnalysisPolicy, ParamBox, analyzed_box};
use editor_core::clearance::{ClearanceRefusal, ClearanceReport, ClearanceVerdict, EngineRefusal};
use editor_core::drive::{DriveConfig, drive};
use editor_core::{
    AssertionVerdict, CancelToken, ClearanceBounds, Dimension, Distribution, DocEdit, EvalOptions,
    Formula, FreeVar, LoopProgram, Node, NodeResult, ProfileDoc, ProfileProgram, RecipeNodeId,
    SitedRef, SlotId, UnitSym, ValuePayload, VarName,
};
use geom_core::Tol;

use fixture::{Recorder, len};

/// The true clearance between the neck walls, by construction.
const NECK_GAP: f64 = 0.4;

fn name(n: &'static str) -> VarName {
    VarName::from_static(n)
}

/// The analysis half-width, in metres — M10-5's, for M10-5's reason.
fn half() -> f64 {
    Tol::witness().eps() / 64.0
}

/// The dumbbell, and one clearance assertion over its two neck walls
/// per entry of `bounds`, in order.
///
/// Authored through the public doors a user has: the walls by the names
/// the extrude minted, the requirement as one node over them.
fn dumbbell(bounds: &[ClearanceBounds<f64>]) -> Dumbbell {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("place"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half(),
                hi: half(),
            }),
        }),
    });
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon(
                [
                    (0.0, 0.0),
                    (2.0, 0.0),
                    (2.0, 0.8),
                    (3.0, 0.8),
                    (3.0, 0.0),
                    (5.0, 0.0),
                    (5.0, 2.0),
                    (3.0, 2.0),
                    (3.0, 1.2),
                    (2.0, 1.2),
                    (2.0, 2.0),
                    (0.0, 2.0),
                ]
                .into_iter(),
            )
            .expect("finite corners"),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(2.0),
    });
    // A rigid translation by the document parameter: identity rotation,
    // so every stored direction passes through the interval lane
    // exactly (M10-5's finding, and the reason its fixtures are placed
    // rather than sized).
    let placed = crate::m10_5_clearance_interval::slid_by(
        &mut r,
        solid,
        solid,
        [
            Formula::named(name("place"), Dimension::Length),
            Formula::zero(Dimension::Length),
            Formula::zero(Dimension::Length),
        ],
    );
    let wall = |r: &Recorder, seg: u32| {
        SitedRef::new(
            placed,
            fixture::fname(solid, fixture::wall(&r.doc, solid, seg)),
        )
    };
    let assertions = bounds
        .iter()
        .map(|b| {
            let (a, w) = (wall(&r, 2), wall(&r, 9));
            let b = b.try_map(|&c| Ok::<_, core::convert::Infallible>(len(c)));
            let Ok(b) = b;
            r.insert(Node::clearance(a, w, b))
        })
        .collect();
    Dumbbell {
        doc: r.doc,
        assertions,
        walls: Vec::new(),
    }
}

/// The half-width of [`facing`]'s `gap`, in metres.
const SPREAD: f64 = 0.05;

/// Two unit blocks whose facing walls stand `0.4 + gap` apart, `gap`
/// uniform over `±SPREAD`, and one clearance assertion between the two
/// facing walls per entry of `bounds`, in order.
fn facing(bounds: &[ClearanceBounds<f64>]) -> Dumbbell {
    facing_in(Recorder::new(), bounds)
}

/// [`facing`], recorded after whatever `r` already holds.
fn facing_in(mut r: Recorder, bounds: &[ClearanceBounds<f64>]) -> Dumbbell {
    use crate::m10_5_clearance_interval::{extruded, translated};
    r.push(DocEdit::DeclareVar {
        name: name("gap"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -SPREAD,
                hi: SPREAD,
            }),
        }),
    });
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let a = extruded(&mut r, &square, 1.0);
    let by = Formula::add(
        len(1.0 + NECK_GAP),
        Formula::named(name("gap"), Dimension::Length),
    )
    .expect("a length plus a length");
    let b = translated(&mut r, a, by);
    let assertions = bounds
        .iter()
        .map(|bound| {
            let Ok(bound) = bound.try_map(|&c| Ok::<_, core::convert::Infallible>(len(c)));
            // The first block's `x = 1` wall (its profile's segment 1)
            // and the second's `x = 0` wall (segment 3), read off the
            // placed copy.
            let wall = |at: RecipeNodeId, seg: u32| {
                SitedRef::new(at, fixture::fname(a, fixture::wall(&r.doc, a, seg)))
            };
            r.insert(Node::clearance(wall(a, 1), wall(b, 3), bound))
        })
        .collect();
    let selection = |at: RecipeNodeId, seg: u32| editor_core::clearance::Selection {
        at,
        body: 0,
        faces: editor_core::clearance::FaceScope::Named(vec![fixture::fname(
            a,
            fixture::wall(&r.doc, a, seg),
        )]),
    };
    let walls = vec![selection(a, 1), selection(b, 3)];
    Dumbbell {
        doc: r.doc,
        assertions,
        walls,
    }
}

/// A box over [`facing`]'s `gap`, `[lo, hi]` as offsets from its nominal.
fn gap_box(doc: &ProfileDoc, lo: f64, hi: f64) -> ParamBox {
    let gap = doc.var_named("gap").expect("the fixture declares it");
    ParamBox::from_axes(
        [(gap, editor_core::analysis::BoxAxis::Varying { lo, hi })]
            .into_iter()
            .collect(),
    )
}

/// The document and its assertions' ids, in the order they were asked.
struct Dumbbell {
    doc: ProfileDoc,
    assertions: Vec<RecipeNodeId>,
    /// The two seats as the engine's selections, where the fixture
    /// names them ([`facing`]).
    walls: Vec<editor_core::clearance::Selection>,
}

/// Evaluates over a box at the caller's scalar, through the public door.
fn eval_over<T: editor_core::test_support::AnyEvaluate>(
    doc: &ProfileDoc,
    box_: Option<ParamBox>,
) -> editor_core::Evaluation<T> {
    let opts = EvalOptions {
        param_box: box_.map(std::sync::Arc::new),
        ..EvalOptions::default()
    };
    editor_core::test_support::evaluate_any::<T>(
        doc,
        None,
        &CancelToken::new(),
        &opts,
        Tol::witness(),
    )
}

/// The clearance report an evaluation holds for `assertion`.
fn report_of<T: editor_core::EvalScalar>(
    ev: &editor_core::Evaluation<T>,
    assertion: RecipeNodeId,
) -> ClearanceReport {
    let Some(NodeResult::Ok(value)) = ev.result(assertion) else {
        panic!("the assertion evaluated: {:?}", ev.result(assertion));
    };
    let ValuePayload::Assertion(AssertionVerdict::Clearance(report)) = &value.payload else {
        panic!("a clearance assertion's value is the sweep's report");
    };
    (**report).clone()
}

/// The report of one assertion of `bounds` over the dumbbell, at
/// `Interval` over no box.
fn nominal(bounds: ClearanceBounds<f64>) -> ClearanceReport {
    let f = dumbbell(&[bounds]);
    report_of(
        &eval_over::<geom_core::Interval>(&f.doc, None),
        f.assertions[0],
    )
}

/// **Row 1**: `clearance ≥ 0.5` over walls 0.4 apart is violated, and
/// the pair it names is two face points the `f64` rebuild puts closer
/// than the bound — at the gap itself, the walls being parallel.
#[test]
fn a_lower_bound_the_neck_breaks_is_violated_by_a_verified_pair() {
    let report = nominal(ClearanceBounds::AtLeast(0.5));
    let ClearanceVerdict::Violated(w) = report.verdict() else {
        panic!("0.5 above a 0.4 gap is violated: {}", report.render());
    };
    let d = w.geometry.distance;
    assert!(d < 0.5, "the pair is closer than the bound: {d}");
    assert!(
        (d - NECK_GAP).abs() < 1e-9,
        "two points of parallel walls 0.4 apart are 0.4 apart: {d}"
    );
    let span = w.geometry.b_point - w.geometry.a_point;
    assert!(
        (span.norm() - d).abs() < 1e-12,
        "the distance is the points' own: {span:?} against {d}"
    );
    assert!(
        w.param.offsets.is_empty(),
        "over no box the pair stands at the nominal: {:?}",
        w.param.offsets
    );
    assert!(report.receipt().holds(), "{:?}", report.receipt());
    // The control: under the gap, the same pair is clear.
    assert_eq!(
        nominal(ClearanceBounds::AtLeast(0.3)).verdict(),
        &ClearanceVerdict::Holds,
        "0.3 under a 0.4 gap holds"
    );
}

/// **A clearance against a placed copy moves neither body**
/// (`[placement.frame]`): [`facing`]'s second block is a translated copy
/// of the first, so the two seats are one body in two frames. The sweep
/// reads each seat off that body as it stands, the copy's carriers
/// through the relative motion (`topo::clearance::Side::windows_at`), and its
/// verifier reads the `f64` rebuild's the same way: the evaluation maps
/// no body, and the walls still read `0.4 + gap` apart, so `≥ 0.5` is
/// violated by a pair at the gap and `≥ 0.3` holds.
///
/// *Breaks if* a clearance seat is read by moving its body
/// (`Framed::read_in`: a rigid map counted), or its window's carrier is
/// read without its side's motion (the copy's wall read where the block
/// stands, on the first block's own wall: a pair at 1, not 0.4).
#[test]
fn a_clearance_against_a_placed_copy_maps_no_body() {
    let ask = |bound| {
        let f = facing(&[bound]);
        let before = editor_core::EvalCounters::on_this_thread();
        let ev = eval_over::<geom_core::Interval>(&f.doc, None);
        let counted = editor_core::EvalCounters::on_this_thread().since(before);
        (report_of(&ev, f.assertions[0]), counted)
    };
    let (report, counted) = ask(ClearanceBounds::AtLeast(0.5));
    let ClearanceVerdict::Violated(w) = report.verdict() else {
        panic!("0.5 above a 0.4 gap is violated: {}", report.render());
    };
    let d = w.geometry.distance;
    assert!(
        (d - NECK_GAP).abs() < 1e-9,
        "the copy's wall is read where the copy stands, 0.4 off: {d}"
    );
    assert_eq!(
        counted.rigid_maps, 0,
        "the clearance maps neither seat's body: {counted:?}"
    );
    let (report, counted) = ask(ClearanceBounds::AtLeast(0.3));
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "0.3 under a 0.4 gap holds: {}",
        report.render()
    );
    assert_eq!(
        counted.rigid_maps, 0,
        "nor over a holding bound: {counted:?}"
    );
}

/// **Row 2**: `clearance ≤ 0.5` is proved by a pair within it, and
/// `clearance ≤ 0.3` is exceeded — no pair of the walls is within it.
#[test]
fn an_upper_bound_is_proved_by_a_pair_and_exceeded_by_none() {
    let report = nominal(ClearanceBounds::AtMost(0.5));
    let ClearanceVerdict::Within(w) = report.verdict() else {
        panic!("a 0.4 gap is within 0.5: {}", report.render());
    };
    let d = w.geometry.distance;
    assert!(d <= 0.5, "the proving pair is within the bound: {d}");
    assert!(report.receipt().holds(), "{:?}", report.receipt());
    let exceeded = nominal(ClearanceBounds::AtMost(0.3));
    assert_eq!(
        exceeded.verdict(),
        &ClearanceVerdict::Exceeded,
        "a 0.4 gap exceeds 0.3: {}",
        exceeded.render()
    );
    assert_eq!(
        exceeded.receipt().within,
        0,
        "no cell pair lies within an exceeded bound"
    );
}

/// **Row 3**: a band and `= c` are one sweep. `= 0.45` reaches the
/// neck walls under both of its bounds, and asked as one assertion its
/// receipt counts their one face pair once — two searches would count
/// it twice — while its answer is both bounds': a pair closer than
/// 0.45 violates it. A band around the gap holds, proved by a pair.
#[test]
fn a_band_and_an_equality_run_one_fused_sweep() {
    let lower = nominal(ClearanceBounds::AtLeast(0.45));
    let upper = nominal(ClearanceBounds::AtMost(0.45));
    let equal = nominal(ClearanceBounds::Equal(0.45));
    assert_eq!(lower.receipt().candidates, 1, "{}", lower.render());
    assert_eq!(upper.receipt().candidates, 1, "{}", upper.render());
    assert_eq!(
        equal.receipt().candidates,
        1,
        "`= 0.45` examines the wall pair once, as one bound does: {:?}",
        equal.receipt()
    );
    assert!(
        equal.receipt().splits <= lower.receipt().splits.max(upper.receipt().splits),
        "one subdivision serves both bounds: equal {:?}, lower {:?}, upper {:?}",
        equal.receipt(),
        lower.receipt(),
        upper.receipt()
    );
    let ClearanceVerdict::Violated(_) = equal.verdict() else {
        panic!(
            "= 0.45 over a 0.4 gap has a pair closer: {}",
            equal.render()
        );
    };
    assert_eq!(
        nominal(ClearanceBounds::Equal(0.35)).verdict(),
        &ClearanceVerdict::Exceeded,
        "= 0.35 over a 0.4 gap has no pair within it"
    );
    let band = nominal(ClearanceBounds::Within { lo: 0.3, hi: 0.5 });
    let ClearanceVerdict::Within(w) = band.verdict() else {
        panic!("0.3 ≤ 0.4 ≤ 0.5 holds: {}", band.render());
    };
    assert!(
        (0.3..=0.5).contains(&w.geometry.distance),
        "{}",
        band.render()
    );
    assert_eq!(band.receipt().candidates, 1, "{:?}", band.receipt());
}

/// **Row 4**: a negative bound is not a distance, and a reversed band
/// is empty. The assertion answers the third state, typed, and its node
/// is no failure.
#[test]
fn a_bound_that_is_not_a_distance_refuses_as_the_third_state() {
    let report = nominal(ClearanceBounds::AtLeast(-0.1));
    let ClearanceVerdict::Refused(ClearanceRefusal::NotADistance { c }) = report.verdict() else {
        panic!("a negative bound refuses: {}", report.render());
    };
    assert_eq!(*c, -0.1);
    assert_eq!(report.verdict().holds(), None, "the third state is no pass");
    assert_eq!(report.receipt().candidates, 0, "nothing was swept");
    // A band whose lower end is above its upper is no question either:
    // swept, it would read `Violated` and name the neck for a mistake in
    // the bound.
    let reversed = nominal(ClearanceBounds::Within { lo: 0.5, hi: 0.3 });
    let ClearanceVerdict::Refused(ClearanceRefusal::EmptyBand { lo, hi }) = reversed.verdict()
    else {
        panic!("a reversed band refuses: {}", reversed.render());
    };
    assert_eq!((*lo, *hi), (0.5, 0.3));
    assert_eq!(reversed.receipt().candidates, 0, "nothing was swept");
}

/// **Row 5**: at `f64` the document builds and the assertion reads the
/// third state, naming the lane that certifies it.
#[test]
fn a_point_scalar_reads_the_third_state_naming_the_certifying_lane() {
    let f = dumbbell(&[ClearanceBounds::AtLeast(0.3)]);
    let ev = eval_over::<f64>(&f.doc, None);
    let failed: Vec<_> = f
        .doc
        .ids()
        .iter()
        .filter_map(|&id| ev.node_error(id))
        .collect();
    assert!(failed.is_empty(), "the document builds at f64: {failed:?}");
    let report = report_of(&ev, f.assertions[0]);
    let ClearanceVerdict::Refused(refusal @ ClearanceRefusal::NeedsCertifyingLane { scalar }) =
        report.verdict()
    else {
        panic!("f64 cannot certify: {}", report.render());
    };
    assert_eq!(*scalar, "f64");
    let said = refusal.to_string();
    assert!(
        said.contains("the interval lane") && said.contains("Recourse"),
        "the refusal names the certifying lane: {said}"
    );
}

/// **Row 6**: the drive's per-leaf answer, over a box the clearance
/// depends on. `≥ 0.3` holds over every leaf; `≥ 0.5` is violated over
/// every leaf by a pair at the leaf's midpoint (a violation is
/// existential: one point of the leaf breaks the bound); and `≤ 0.42`,
/// which the walls meet only where `gap ≤ 0.02`, is `Within` only over
/// leaves wholly below that, `Exceeded` only over leaves wholly above
/// it — the drive bisects on the leaves it cannot decide, so the box is
/// cut, and no leaf answers for a point it does not contain.
#[test]
fn the_drive_answers_each_certified_leaf_through_the_assertion() {
    let f = facing(&[
        ClearanceBounds::AtLeast(0.3),
        ClearanceBounds::AtLeast(0.5),
        ClearanceBounds::AtMost(0.42),
    ]);
    let analyzed = analyzed_box(&f.doc, &AnalysisPolicy::default());
    // Six halvings: leaves 0.1/64 wide, so the leaf at the crossing is
    // the drive's to refuse rather than thirty halvings' worth of work.
    let config = DriveConfig {
        max_depth: 6,
        ..DriveConfig::default()
    };
    let verdict = drive(
        &f.doc,
        &analyzed,
        &config,
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the witness build succeeds");
    let gap = f.doc.var_named("gap").expect("the fixture declares it");
    let (mut within, mut exceeded) = (0, 0);
    // Where the walls stand 0.42 apart, as an offset of `gap`.
    let crossing = 0.42 - NECK_GAP;
    let straddles = |axis: &editor_core::analysis::BoxAxis| {
        let (lo, hi) = axis.span();
        lo <= crossing + 1e-6 && crossing - 1e-6 <= hi
    };
    assert!(
        verdict
            .refused()
            .iter()
            .all(|leaf| straddles(leaf.box_.get(gap).expect("the leaf varies `gap`"))),
        "the drive refuses only the leaves the crossing runs through: {:?}",
        verdict
            .refused()
            .iter()
            .map(|leaf| (leaf.box_.get(gap), &leaf.reason))
            .collect::<Vec<_>>()
    );
    for leaf in verdict.certified() {
        let at = |assertion| match editor_core::drive::assertion_at(
            &f.doc,
            assertion,
            &leaf.box_,
            verdict.symbolic(),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the replay is not stopped")
        {
            Some(AssertionVerdict::Clearance(report)) => *report,
            other => panic!("a clearance's verdict over a leaf: {other:?}"),
        };
        let axis = leaf.box_.get(gap).expect("the leaf varies `gap`");
        let held = at(f.assertions[0]);
        assert_eq!(
            held.verdict(),
            &ClearanceVerdict::Holds,
            "{}",
            held.render()
        );
        let broken = at(f.assertions[1]);
        let ClearanceVerdict::Violated(w) = broken.verdict() else {
            panic!("0.5 is violated over every leaf: {}", broken.render());
        };
        assert_eq!(
            w.param.offsets,
            vec![(gap, axis.midpoint())],
            "the pair stands at the leaf's midpoint"
        );
        let upper = at(f.assertions[2]);
        match upper.verdict() {
            ClearanceVerdict::Within(_) => {
                within += 1;
                assert!(
                    axis.span().1 <= crossing + 1e-9,
                    "`≤ 0.42` is proved only over a leaf whose every point has the walls \
                     within 0.42: {axis:?}, {}",
                    upper.render()
                );
            }
            ClearanceVerdict::Exceeded => {
                exceeded += 1;
                assert!(
                    axis.span().0 >= crossing - 1e-9,
                    "`≤ 0.42` is exceeded only over a leaf with no point within it: {axis:?}"
                );
            }
            // The band at the crossing: no box decides it.
            ClearanceVerdict::Refused(_) if straddles(axis) => {}
            other => panic!(
                "a certified leaf off the crossing decides `≤ 0.42`: {axis:?} {:?}",
                other.label()
            ),
        }
    }
    assert!(
        within > 0 && exceeded > 0,
        "the drive cuts the box at the crossing: {within} within, {exceeded} exceeded, {} \
         refused",
        verdict.refused().len()
    );
}

/// **Row 7**: an upper bound over a box is universal. Over `gap ∈
/// ±0.05` the walls stand 0.35 to 0.45 apart: `≤ 0.46` holds at every
/// point (one pair of face stations is within it throughout), while `≤
/// 0.42` holds at the box's midpoint and fails at its upper end, so it
/// is no verdict over the box — it refuses `box_dependent`, naming the
/// pair's reach. Over the sub-box `[0.04, 0.05]` it is exceeded, over
/// `[-0.05, -0.04]` proved, and over no box (the nominal, 0.4 apart)
/// proved.
#[test]
fn an_upper_bound_over_a_box_is_proved_at_every_point_or_not_at_all() {
    // Through the drive's own door: the box replays on its lane.
    let over = |lo: f64, hi: f64, bounds: ClearanceBounds<f64>| {
        let f = facing(&[bounds]);
        match editor_core::drive::assertion_at(
            &f.doc,
            f.assertions[0],
            &gap_box(&f.doc, lo, hi),
            editor_core::drive::SymbolicDials::default(),
            &editor_core::Stop::default(),
            Tol::witness(),
        )
        .expect("the replay is not stopped")
        {
            Some(AssertionVerdict::Clearance(report)) => *report,
            other => panic!("a clearance's verdict over the box: {other:?}"),
        }
    };
    let wide = over(-SPREAD, SPREAD, ClearanceBounds::AtMost(0.46));
    let ClearanceVerdict::Within(w) = wide.verdict() else {
        panic!(
            "0.45 at most is within 0.46 at every point: {}",
            wide.render()
        );
    };
    assert!(w.geometry.distance <= 0.46, "{}", wide.render());
    let pointwise = over(-SPREAD, SPREAD, ClearanceBounds::AtMost(0.42));
    let ClearanceVerdict::Refused(ClearanceRefusal::Engine {
        refusal: EngineRefusal::BoxDependent { separation, .. },
        ..
    }) = pointwise.verdict()
    else {
        panic!(
            "≤ 0.42 holds at the midpoint and fails at gap = 0.05, so it is no verdict over the \
             box: {}",
            pointwise.render()
        );
    };
    assert!(
        separation.0 <= 0.42 && separation.1 > 0.42,
        "the pair's reach straddles the bound: {separation:?}"
    );
    assert_eq!(
        pointwise.verdict().holds(),
        None,
        "the third state is no pass"
    );
    assert_eq!(
        over(0.04, SPREAD, ClearanceBounds::AtMost(0.42)).verdict(),
        &ClearanceVerdict::Exceeded,
        "0.44 to 0.45 apart exceeds 0.42 everywhere"
    );
    let ClearanceVerdict::Within(_) = over(-SPREAD, -0.04, ClearanceBounds::AtMost(0.42)).verdict()
    else {
        panic!("0.35 to 0.36 apart is within 0.42 everywhere");
    };
    let f = facing(&[ClearanceBounds::AtMost(0.42)]);
    let nominal = report_of(
        &eval_over::<geom_core::Interval>(&f.doc, None),
        f.assertions[0],
    );
    let ClearanceVerdict::Within(_) = nominal.verdict() else {
        panic!("0.4 apart is within 0.42: {}", nominal.render());
    };
}

/// **Row 8**: the dials door's facet pruning serves a bound with no
/// upper end only. An oracle that proves the walls' separation
/// non-decreasing in `gap` collapses the box to `gap = lo` — the facet
/// of SMALLEST separation, where `≥ c` is read — and there `≤ 0.42`
/// would read proved for the whole box on one facet's evidence. With an
/// upper end in the question the box is examined whole, so the answer
/// is the unpruned one: the box decides `≤ 0.42` in part only.
#[test]
fn facet_pruning_answers_an_upper_bound_as_the_whole_box_does() {
    use editor_core::clearance::{
        ClearanceBound, ClearanceConfig, ClearanceQuery, MonotoneOracle, Pruning,
    };
    struct Widening;
    impl MonotoneOracle for Widening {
        fn monotone_in(&self, _param: editor_core::VarId) -> Option<geom_core::Sign> {
            Some(geom_core::Sign::Positive)
        }
    }
    let f = facing(&[]);
    let leaf = gap_box(&f.doc, -SPREAD, SPREAD);
    let ask = |bound: ClearanceBound, pruning: Pruning| {
        let query = ClearanceQuery {
            config: ClearanceConfig {
                pruning,
                ..ClearanceConfig::default()
            },
            oracle: &Widening,
            ..ClearanceQuery::at_dials(bound, crate::fixture::no_stop(), Tol::witness())
        };
        editor_core::clearance::clearance_at_dials(&f.doc, &leaf, &f.walls[0], &f.walls[1], &query)
    };
    let upper = ClearanceBound::AtMost(geom_core::Interval::from_bounds(0.42, 0.42));
    let (pruned, whole) = (ask(upper, Pruning::Facets), ask(upper, Pruning::Off));
    assert_eq!(
        pruned.verdict().label(),
        whole.verdict().label(),
        "{}",
        pruned.render()
    );
    let ClearanceVerdict::Refused(ClearanceRefusal::Engine {
        refusal: EngineRefusal::BoxDependent { .. },
        ..
    }) = pruned.verdict()
    else {
        panic!("the box decides ≤ 0.42 in part only: {}", pruned.render());
    };
    // The lower bound IS pruned: its facet is the one it is read at.
    let lower = ClearanceBound::at_least(0.3);
    assert_eq!(
        ask(lower, Pruning::Facets).verdict(),
        &ClearanceVerdict::Holds
    );
}

/// **Row 9**: the dials door's fold over a drive keeps an upper bound's
/// proof. Every certified leaf proves `≤ 0.46` (the walls are 0.35 to
/// 0.45 apart over the whole box), and the fold answers `Within` with
/// the first leaf's pair — not `Holds`, which is the lower bound's
/// verdict and carries no pair.
#[test]
fn the_fold_keeps_an_upper_bounds_proving_pair() {
    use editor_core::clearance::{ClearanceBound, ClearanceQuery, clearance_over_at_dials};
    let f = facing(&[]);
    let analyzed = analyzed_box(&f.doc, &AnalysisPolicy::default());
    let verdict = drive(
        &f.doc,
        &analyzed,
        &DriveConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the witness build succeeds");
    assert!(!verdict.certified().is_empty(), "the drive certifies");
    let fold = clearance_over_at_dials(
        &f.doc,
        &analyzed,
        &verdict,
        &f.walls[0],
        &f.walls[1],
        &ClearanceQuery::at_dials(
            ClearanceBound::AtMost(geom_core::Interval::from_bounds(0.46, 0.46)),
            crate::fixture::no_stop(),
            Tol::witness(),
        ),
    );
    let ClearanceVerdict::Within(w) = &fold.verdict else {
        panic!("every leaf proves ≤ 0.46: {:?}", fold.verdict.label());
    };
    assert!(w.geometry.distance <= 0.46, "{:?}", w.geometry);
}

/// **Row 10**: a file saved before the clearance assertion, holding the
/// retired `min_clearance` measure, refuses by name and says what
/// replaced it — not as an unknown variant.
#[test]
fn a_file_holding_the_retired_measure_refuses_naming_its_replacement() {
    let f = facing(&[]);
    let seat = |s: &editor_core::clearance::Selection| {
        let editor_core::clearance::FaceScope::Named(names) = &s.faces else {
            unreachable!("the fixture names one wall")
        };
        SitedRef::new(s.at, names[0].clone())
    };
    let (doc, _) = fixture::measure_node(
        &f.doc,
        editor_core::MeasurePrimitive::Distance { a: 0, b: 1 },
        vec![seat(&f.walls[0]), seat(&f.walls[1])],
    );
    let text = editor_core::persist::save(&doc, Tol::witness()).expect("the document saves");
    let needle = "\"Distance\": {";
    assert_eq!(
        text.matches(needle).count(),
        1,
        "one distance measure: {text}"
    );
    let retired = text.replace(needle, "\"MinClearance\": {");
    let Err(refusal) = editor_core::persist::load(&retired, Tol::witness()) else {
        panic!("a retired measure does not load");
    };
    let said = refusal.to_string();
    assert!(
        said.contains("min_clearance measure is retired") && said.contains("clearance assertion"),
        "the refusal names the measure and its replacement: {said}"
    );
}

/// **Row 11**: an assertion's wire form is one claim or the other. A
/// file whose clearance assertion also carries a value claim's key
/// refuses by name, rather than reading one claim and dropping the
/// other's field.
#[test]
fn a_saved_assertion_mixing_two_claims_refuses_by_name() {
    let f = facing(&[ClearanceBounds::AtLeast(0.3)]);
    let text = editor_core::persist::save(&f.doc, Tol::witness()).expect("the document saves");
    let needle = "\"Assertion\": {";
    assert_eq!(text.matches(needle).count(), 1, "one assertion: {text}");
    // The clearance alone loads.
    editor_core::persist::load(&text, Tol::witness()).expect("a clearance assertion loads");
    let mixed = text.replace(needle, "\"Assertion\": {\"relation\": \"AtLeast\",");
    let Err(refusal) = editor_core::persist::load(&mixed, Tol::witness()) else {
        panic!("a mixed claim does not load");
    };
    let said = refusal.to_string();
    assert!(
        said.contains("nothing of the other"),
        "the refusal names the two claims' fields: {said}"
    );
}

/// **The pin**: a cylinder of radius `0.5 + r`, `r` uniform over
/// `±SPREAD`, extruded `1`, so its carrier itself moves with the box.
/// One clearance assertion per `(a, b, bound)`, each side named by
/// `seat`: its lateral wall, or a cap.
fn pin(asked: &[(PinSeat, PinSeat, ClearanceBounds<f64>)]) -> Dumbbell {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("r"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -SPREAD,
                hi: SPREAD,
            }),
        }),
    });
    let radius = Formula::add(len(0.5), Formula::named(name("r"), Dimension::Length))
        .expect("a length plus a length");
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::Circle {
            centre: [len(0.0), len(0.0)],
            radius,
        }],
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(Node::Extrude {
        profile: profile.into(),
        distance: len(1.0),
    });
    let seat = |r: &Recorder, s: PinSeat| {
        let role = match s {
            PinSeat::Wall => {
                editor_core::RoleSeg::Lateral(fixture::piece(&r.doc, solid, 0, 0).into())
            }
            PinSeat::Cap(end) => editor_core::RoleSeg::Cap(end),
        };
        SitedRef::new(solid, fixture::fname(solid, role))
    };
    let assertions = asked
        .iter()
        .map(|(a, b, bound)| {
            let Ok(bound) = bound.try_map(|&c| Ok::<_, core::convert::Infallible>(len(c)));
            let (a, b) = (seat(&r, *a), seat(&r, *b));
            r.insert(Node::clearance(a, b, bound))
        })
        .collect();
    Dumbbell {
        doc: r.doc,
        assertions,
        walls: Vec::new(),
    }
}

/// Which face of [`pin`] a side names.
#[derive(Debug, Clone, Copy)]
enum PinSeat {
    Wall,
    Cap(editor_core::CapEnd),
}

/// **Row 12**: scopes that MEET are at distance 0 at every realization,
/// read off topology, over a box as over none. The pin's wall against
/// itself, and the wall against a cap it shares its rim with, prove
/// `≤ 0` and `≤ 0.01` over `r ±0.05` and `r ±1e-4`, where the carrier
/// moves with the box — no enclosure of one station read twice is
/// asked to show it. A lower bound above 0 between the same scopes is
/// violated by the meeting pair itself. Two caps that do NOT meet stay
/// a metric question: 1 apart, `≤ 0` is exceeded.
#[test]
fn scopes_that_meet_are_within_any_upper_bound_over_a_box() {
    use editor_core::CapEnd;
    let over = |f: &Dumbbell, k: usize, half: Option<f64>| -> ClearanceReport {
        match half {
            Some(h) => {
                let at = f.doc.var_named("r").expect("the fixture declares it");
                let leaf = ParamBox::from_axes(
                    [(
                        at,
                        editor_core::analysis::BoxAxis::Varying { lo: -h, hi: h },
                    )]
                    .into_iter()
                    .collect(),
                );
                match editor_core::drive::assertion_at(
                    &f.doc,
                    f.assertions[k],
                    &leaf,
                    editor_core::drive::SymbolicDials::default(),
                    &editor_core::Stop::default(),
                    Tol::witness(),
                )
                .expect("the replay is not stopped")
                {
                    Some(AssertionVerdict::Clearance(report)) => *report,
                    other => panic!("a clearance's verdict over the box: {other:?}"),
                }
            }
            None => report_of(
                &eval_over::<geom_core::Interval>(&f.doc, None),
                f.assertions[k],
            ),
        }
    };
    let (wall, top, bottom) = (
        PinSeat::Wall,
        PinSeat::Cap(CapEnd::End),
        PinSeat::Cap(CapEnd::Start),
    );
    let asked = [
        (wall, wall, ClearanceBounds::AtMost(0.0)),
        (wall, wall, ClearanceBounds::AtMost(0.01)),
        (wall, wall, ClearanceBounds::Equal(0.0)),
        (wall, top, ClearanceBounds::AtMost(0.0)),
        (wall, wall, ClearanceBounds::AtLeast(0.1)),
        (wall, top, ClearanceBounds::AtLeast(0.1)),
        (top, bottom, ClearanceBounds::AtMost(0.0)),
    ];
    let f = pin(&asked);
    for half in [Some(SPREAD), Some(1e-4), None] {
        for (k, (a, b, bound)) in asked.iter().enumerate() {
            let report = over(&f, k, half);
            let what = format!("{a:?} against {b:?}, {bound:?}, over ±{half:?}");
            match (a, b, bound) {
                (PinSeat::Cap(_), PinSeat::Cap(_), _) => assert_eq!(
                    report.verdict(),
                    &ClearanceVerdict::Exceeded,
                    "{what}: two caps 1 apart share nothing: {}",
                    report.render()
                ),
                (_, _, ClearanceBounds::AtLeast(_)) => {
                    let ClearanceVerdict::Violated(w) = report.verdict() else {
                        panic!("{what}: meeting scopes are 0 apart: {}", report.render());
                    };
                    assert!(
                        w.geometry.distance < 1e-9,
                        "{what}: the meeting pair is the shared point: {:?}",
                        w.geometry
                    );
                }
                _ => {
                    let ClearanceVerdict::Within(w) = report.verdict() else {
                        panic!(
                            "{what}: topology fixes the distance at 0 at every realization: {}",
                            report.render()
                        );
                    };
                    assert!(
                        w.geometry.distance < 1e-9,
                        "{what}: proved by the shared point: {:?}",
                        w.geometry
                    );
                }
            }
        }
    }
}

/// The dumbbell asserting `bound`, with a free length `idle` no body
/// reads; `idle`; and the document's `Interval` evaluation over a box of
/// The dumbbell under `bound`, beside a declared `idle` no body reads:
/// the document, its assertion and `idle`.
fn idle_doc(bound: ClearanceBounds<f64>) -> (ProfileDoc, RecipeNodeId, editor_core::VarId) {
    let f = dumbbell(&[bound]);
    let (doc, _) = fixture::step(
        f.doc,
        DocEdit::DeclareVar {
            name: name("idle"),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value: 1.0,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: None,
            }),
        },
    );
    let idle = doc.var_named("idle").expect("declared");
    (doc, f.assertions[0], idle)
}

/// A box of `idle` alone, as offsets from its nominal.
fn idle_box(idle: editor_core::VarId, (lo, hi): (f64, f64)) -> ParamBox {
    let axes = [(idle, editor_core::analysis::BoxAxis::Varying { lo, hi })];
    ParamBox::from_axes(axes.into_iter().collect())
}

/// The dumbbell under `bound` beside `idle`, and its evaluation over a
/// box of `idle`, as offsets from its nominal, over `prior`.
#[allow(clippy::type_complexity)]
fn idle_boxes(
    bound: ClearanceBounds<f64>,
) -> (
    RecipeNodeId,
    editor_core::VarId,
    impl Fn(
        (f64, f64),
        Option<&editor_core::Evaluation<geom_core::Interval>>,
    ) -> editor_core::Evaluation<geom_core::Interval>,
) {
    let (doc, assertion, idle) = idle_doc(bound);
    let over = move |span: (f64, f64),
                     prior: Option<&editor_core::Evaluation<geom_core::Interval>>| {
        let opts = EvalOptions {
            param_box: Some(std::sync::Arc::new(idle_box(idle, span))),
            ..EvalOptions::default()
        };
        editor_core::evaluate(&doc, prior, &CancelToken::new(), &opts, Tol::witness())
    };
    (assertion, idle, over)
}

/// **A drive's node store serves a clearance only at its own box**: two
/// leaves on one store over two boxes of `idle`, which no body reads,
/// so every lane key of the violated clearance is one over both and only
/// the rebuild's point tells them apart. The second leaf's pair stands
/// at its own box's midpoint, as a leaf with no store reports it.
///
/// Mutant: the store keying a clearance as any other node (no node read
/// as reading the rebuild, `eval::reads_the_rebuild` false) serves the
/// first leaf's verdict, pair at `+0.15`, to the second.
#[test]
fn a_drives_store_serves_a_clearance_only_at_its_own_box() {
    let tol = Tol::witness();
    let (doc, assertion, idle) = idle_doc(ClearanceBounds::AtLeast(0.5));
    let store = editor_core::eval::testing::Store::<geom_core::Interval>::new(
        &doc,
        &EvalOptions::default(),
        None,
    );
    let point = |ev: &editor_core::Evaluation<geom_core::Interval>| {
        let report = report_of(ev, assertion);
        let ClearanceVerdict::Violated(w) = report.verdict() else {
            panic!("0.5 above a 0.4 gap is violated: {}", report.render());
        };
        w.param.offsets.clone()
    };
    let first = store.serve(&doc, &idle_box(idle, (0.1, 0.2)), tol);
    let second = store.serve(&doc, &idle_box(idle, (0.3, 0.4)), tol);
    let fresh = editor_core::evaluate::<geom_core::Interval>(
        &doc,
        None,
        &CancelToken::new(),
        &EvalOptions {
            param_box: Some(std::sync::Arc::new(idle_box(idle, (0.3, 0.4)))),
            ..EvalOptions::default()
        },
        tol,
    );
    assert_ne!(point(&first), point(&fresh), "the two midpoints differ");
    assert!(second.reused > 0, "the second leaf was served the bodies");
    assert_eq!(
        point(&second),
        point(&fresh),
        "the served leaf's pair stands at its own box's midpoint"
    );
}

/// **A clearance over a prior of another box, neither box about the
/// nominal, stands at its own box's midpoint**: `≥ 0.5` violated over
/// `idle ∈ [+0.1, +0.2]` and again, over that run as its prior, over
/// `[+0.3, +0.4]`. Both rebuilds stand off the nominal, so every key of
/// the lane is the same in both runs, the assertion's among them: the
/// rebuild's POINT is all that tells the runs apart, and the second
/// run's pair stands at `+0.35`. (A prior box about the nominal is
/// rebuilt in the first pass's form, whose profile keys apart from the
/// second's, so there the seats' keys move too and the row would see
/// nothing.) Red if a prior verdict that cites a point is served at
/// another: the second run reports `+0.15`, no point of its box.
#[test]
fn a_clearance_over_a_prior_of_another_off_nominal_box_stands_at_its_own_midpoint() {
    let (assertion, idle, over) = idle_boxes(ClearanceBounds::AtLeast(0.5));
    let point = |ev: &editor_core::Evaluation<geom_core::Interval>| {
        let report = report_of(ev, assertion);
        let ClearanceVerdict::Violated(w) = report.verdict() else {
            panic!("0.5 above a 0.4 gap is violated: {}", report.render());
        };
        w.param.offsets.clone()
    };
    let key = |ev: &editor_core::Evaluation<geom_core::Interval>| {
        ev.value(assertion).map(|v| v.content_key)
    };
    let prior = over((0.1, 0.2), None);
    let fresh = over((0.3, 0.4), None);
    assert_eq!(point(&fresh).len(), 1, "one axis");
    assert_eq!(point(&fresh)[0].0, idle);
    assert_ne!(
        point(&prior),
        point(&fresh),
        "the two boxes' midpoints differ, or the row sees nothing"
    );
    assert_eq!(
        key(&prior),
        key(&fresh),
        "and nothing else does: the assertion's key is the same over both"
    );
    let served = over((0.3, 0.4), Some(&prior));
    assert_eq!(
        point(&served),
        point(&fresh),
        "over the prior, the pair stands at this run's box's midpoint"
    );
    assert_eq!(
        report_of(&served, assertion).verdict(),
        report_of(&fresh, assertion).verdict(),
        "and the verdict is the fresh run's, whole"
    );
    assert_eq!(
        served.recomputed, 1,
        "the assertion alone is decided again: the bodies read no boxed variable"
    );
}

/// **A clearance that holds is served across boxes of a variable no
/// body reads**: `≥ 0.3` over a 0.4 gap holds, citing no pair, so its
/// verdict reads nothing of where the rebuild stood. Over
/// `idle ∈ [+0.1, +0.2]` and again, over that run as its prior, over
/// `[+0.3, +0.4]`: nothing is recomputed, and the verdict is the fresh
/// run's. Red if a clearance's key, or its memo, holds the rebuild's
/// point for a verdict that cites none: the sweep then runs once per
/// leaf of every box a prior is served across.
#[test]
fn a_holding_clearance_is_served_across_boxes_of_a_variable_no_body_reads() {
    let (assertion, _, over) = idle_boxes(ClearanceBounds::AtLeast(0.3));
    let prior = over((0.1, 0.2), None);
    let fresh = over((0.3, 0.4), None);
    assert_eq!(
        report_of(&fresh, assertion).verdict(),
        &ClearanceVerdict::Holds,
        "0.3 under a 0.4 gap holds"
    );
    let served = over((0.3, 0.4), Some(&prior));
    assert_eq!(
        report_of(&served, assertion).verdict(),
        report_of(&fresh, assertion).verdict(),
        "the served verdict is the fresh one"
    );
    assert_eq!(served.recomputed, 0, "and no node is decided again");
}

/// **A clearance assertion the box leaves undecided is split on what
/// its bodies read, and a variable beside it changes nothing.** `≤ 0.42`
/// over `gap ± 0.05` is box-dependent, the drive's cue; `other`,
/// declared before `gap` and as wide relative to its own span, feeds a
/// slab of its own. The op reads its `f64` rebuild through its two
/// seats alone, so the assertion answers the same over either half of
/// `other`, and no leaf is cut there.
///
/// Red when `drive::bisect` admits every varying axis: the root's tie
/// goes to `other`.
#[test]
fn an_undecided_clearance_is_not_split_on_a_variable_beside_it() {
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("other"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 1.0,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform {
                lo: -half(),
                hi: half(),
            }),
        }),
    });
    let f = facing_in(r, &[ClearanceBounds::AtMost(0.42)]);
    let (doc, square) = fixture::insert(
        f.doc,
        Node::Profile(ProfileProgram {
            loops: vec![crate::m10_3_driver_interval::unit_square()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let (doc, _) = fixture::insert(
        doc,
        Node::Extrude {
            profile: square.into(),
            distance: Formula::named(name("other"), Dimension::Length),
        },
    );
    let (other, gap) = (
        doc.var_named("other").expect("declared"),
        doc.var_named("gap").expect("declared"),
    );
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let root = ParamBox::of(&analyzed);

    // The assertion's state over each half of `other`, `gap` whole.
    let (lo, hi) = root.split(other).expect("other splits");
    let state = |box_: &ParamBox| match editor_core::drive::assertion_at(
        &doc,
        f.assertions[0],
        box_,
        editor_core::drive::SymbolicDials::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the replay is not stopped")
    {
        Some(AssertionVerdict::Clearance(report)) => report.verdict().holds(),
        other => panic!("a clearance's verdict over the box: {other:?}"),
    };
    assert_eq!(
        (state(&root), state(&lo), state(&hi)),
        (None, None, None),
        "undecided over the box and over each half of the variable beside it"
    );

    let v = drive(
        &doc,
        &analyzed,
        &DriveConfig {
            max_leaves: 4,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the nominal builds");
    assert!(v.receipt().splits >= 1, "{:?}", v.receipt());
    let span = |b: &ParamBox, var| b.get(var).expect("an axis").span();
    let boxes: Vec<&ParamBox> = v
        .certified()
        .iter()
        .map(|l| &l.box_)
        .chain(v.refused().iter().map(|l| &l.box_))
        .collect();
    assert!(
        boxes.iter().all(|b| span(b, other) == span(&root, other)),
        "a leaf was split on the variable beside the assertion"
    );
    assert!(
        boxes.iter().any(|b| span(b, gap) != span(&root, gap)),
        "the splits are on the variable the seats read"
    );
}

/// **Half the width of the box over `t`**: the largest power of two
/// under a quarter of ε, so `t·t/(2s)` encloses `[0, 2s]` over
/// `t ∈ [0, 2s]` to the bit, and the box is narrow enough that an
/// extrude by `1 + t` metres certifies its walls' ends over all of it
/// (at `2⁻⁶` it does not: the end's margin straddles the band).
fn half_width(tol: Tol) -> f64 {
    let mut s = 1.0;
    while s >= tol.eps() / 4.0 {
        s /= 2.0;
    }
    s
}

/// A unit square extruded `1 + by(t)` metres for a free scalar `t`
/// (nominal 0), a copy of it slid up 1.4 m so its bottom stands 0.4 m
/// above the first's nominal top, and `clearance ≥ 0.5` between
/// the first's top cap and the second's bottom cap: the document, the
/// first extrude (whose `Distance` slot holds `by`), and the assertion.
fn stacked(by: Formula, tol: Tol) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    use crate::m10_5_clearance_interval::{extruded, slid_by};
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("t"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Scalar,
            value: 0.0,
            display_unit: UnitSym::canonical_for(Dimension::Scalar),
            distribution: Some(Distribution::Uniform {
                lo: 0.0,
                hi: 2.0 * half_width(tol),
            }),
        }),
    });
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let a = extruded(&mut r, &square, 1.0);
    r.push(DocEdit::SetParam {
        node: a,
        slot: SlotId::Distance,
        value: depth(by).into(),
        fresh: Vec::new(),
    });
    // A copy of the first, slid up 1.4 m, so the two caps are of one
    // space: its bottom stands 0.4 m above the first's nominal top.
    let b = slid_by(
        &mut r,
        a,
        a,
        [
            Formula::zero(Dimension::Length),
            Formula::zero(Dimension::Length),
            len(1.0 + NECK_GAP),
        ],
    );
    let assertion = r.insert(Node::clearance(
        fixture::cap_ref(a, editor_core::CapEnd::End),
        SitedRef::new(
            b,
            fixture::fname(a, editor_core::RoleSeg::Cap(editor_core::CapEnd::Start)),
        ),
        ClearanceBounds::AtLeast(len(0.5)),
    ));
    (r.doc, a, assertion)
}

/// `1 m + 1 m · by`.
fn depth(by: Formula) -> Formula {
    let metres = Formula::mul(len(1.0), by).expect("a length times a scalar");
    Formula::add(len(1.0), metres).expect("a length plus a length")
}

/// `t` itself.
fn t() -> Formula {
    Formula::named(name("t"), Dimension::Scalar)
}

/// `t·t/(2s)`: over `t ∈ [0, 2s]` it encloses `[0, 2s]` as `t` does, to
/// the bit; at the nominal `t = 0` it is 0 as `t` is; at the box's
/// midpoint `t = s` it is `s/2`, where `t` is `s`.
fn t_squared_over_two_s(tol: Tol) -> Formula {
    let squared = Formula::mul(t(), t()).expect("a scalar times a scalar");
    let two_s = Formula::scalar(2.0 * half_width(tol)).expect("finite");
    Formula::div(squared, two_s).expect("over a scalar")
}

/// The box `t ∈ [0, 2s]`, as offsets from its nominal 0.
fn t_box(doc: &ProfileDoc, tol: Tol) -> ParamBox {
    let t = doc.var_named("t").expect("the fixture declares it");
    let hi = 2.0 * half_width(tol);
    ParamBox::from_axes(
        [(t, editor_core::analysis::BoxAxis::Varying { lo: 0.0, hi })]
            .into_iter()
            .collect(),
    )
}

/// **Two documents that differ only in one slot's expression, of one
/// enclosure over the box and one nominal, are not one clearance
/// verdict**: a block extruded `1 + t` metres, its expression then
/// edited to `1 + t·t/(2s)` (`DocEdit::SetExpression`), under a block
/// standing 0.4 m above its nominal top, `clearance ≥ 0.5` between the
/// two caps, over `t ∈ [0, 2s]`. Every lane key is the same over both
/// (the slot's enclosure and nominal agree to the bit), and so is the
/// rebuild's point (the box's midpoint, `t = s`), but the `f64` rebuild
/// there tops the block at `1 + s` in the first and `1 + s/2` in the
/// second. The second document's verdict over the first's evaluation as
/// its prior is the one a fresh run reports: its pair `0.4 − s/2` apart.
#[test]
fn an_expression_of_one_enclosure_and_nominal_is_not_served_another_rebuilds_pair() {
    let tol = Tol::witness();
    let s = half_width(tol);
    let (first, a, assertion) = stacked(t(), tol);
    // The user's edit: the one slot's expression replaced by another.
    let (second, _) = fixture::step(
        first.clone(),
        DocEdit::SetExpression {
            path: editor_core::ExprPath {
                node: a,
                slot: SlotId::Distance,
                path: vec![],
            },
            expr: depth(t_squared_over_two_s(tol)),
        },
    );
    let over = |doc: &ProfileDoc, prior: Option<&editor_core::Evaluation<geom_core::Interval>>| {
        editor_core::evaluate::<geom_core::Interval>(
            doc,
            prior,
            &CancelToken::new(),
            &EvalOptions {
                param_box: Some(std::sync::Arc::new(t_box(doc, tol))),
                ..EvalOptions::default()
            },
            tol,
        )
    };
    let distance = |ev: &editor_core::Evaluation<geom_core::Interval>| {
        let report = report_of(ev, assertion);
        let ClearanceVerdict::Violated(w) = report.verdict() else {
            panic!("0.5 above a gap near 0.4 is violated: {}", report.render());
        };
        w.geometry.distance
    };
    let key = |ev: &editor_core::Evaluation<geom_core::Interval>| {
        ev.value(assertion).map(|v| (v.content_key, v.naming_key))
    };
    let prior = over(&first, None);
    let fresh = over(&second, None);
    eprintln!(
        "first: distance {} key {:?}; second fresh: distance {} key {:?}",
        distance(&prior),
        key(&prior),
        distance(&fresh),
        key(&fresh)
    );
    assert!(
        (distance(&prior) - (NECK_GAP - s)).abs() < s / 8.0,
        "the first rebuild's top stands at 1 + s"
    );
    assert!(
        (distance(&fresh) - (NECK_GAP - s / 2.0)).abs() < s / 8.0,
        "the second rebuild's at 1 + s/2"
    );
    let served = over(&second, Some(&prior));
    eprintln!(
        "second over the first: distance {} key {:?} reused {} recomputed {}",
        distance(&served),
        key(&served),
        served.reused,
        served.recomputed
    );
    assert_eq!(
        report_of(&served, assertion).verdict(),
        report_of(&fresh, assertion).verdict(),
        "over the first document's run, the second's verdict is its own"
    );
    assert_eq!(
        served.recomputed, 1,
        "the clearance alone is decided again: the bodies are served"
    );
}

/// **A clearance citing a pair is served over a run of the same
/// document at the same box**: the stacked blocks at `1 + t`, violated
/// over `t ∈ [0, 2s]`, evaluated again with the first run as its prior.
/// The rebuild stands at the same point and builds the same seats, so
/// every node is served, the clearance among them, and the verdict is
/// the first run's. Red if the guard over a served pair asks more than
/// the point and the seats' rebuild keys (for instance a key that never
/// agrees between two runs): the assertion is then decided again.
#[test]
fn a_clearance_citing_a_pair_is_served_over_its_own_run() {
    let tol = Tol::witness();
    let (doc, _, assertion) = stacked(t(), tol);
    let opts = EvalOptions {
        param_box: Some(std::sync::Arc::new(t_box(&doc, tol))),
        ..EvalOptions::default()
    };
    let first =
        editor_core::evaluate::<geom_core::Interval>(&doc, None, &CancelToken::new(), &opts, tol);
    let ClearanceVerdict::Violated(_) = report_of(&first, assertion).verdict() else {
        panic!("0.5 above a gap of 0.4 is violated, citing a pair");
    };
    let again = editor_core::evaluate::<geom_core::Interval>(
        &doc,
        Some(&first),
        &CancelToken::new(),
        &opts,
        tol,
    );
    assert_eq!(again.recomputed, 0, "no node is decided again");
    assert_eq!(again.reused, first.order.len(), "every node is served");
    assert_eq!(
        report_of(&again, assertion).verdict(),
        report_of(&first, assertion).verdict()
    );
}

/// Two unit blocks, the second a copy of the first slid up by the
/// length `g`, a variable DEFINED over the free scalar `t` (nominal
/// `nominal`); `clearance ≥ 5` between the first's top cap and the
/// copy's bottom cap (the first seat is the copy's where `copy_first`),
/// so the verdict is violated at every point and cites a pair: the
/// document and the assertion.
fn slid_by_a_defined_gap(nominal: f64, g: Formula, copy_first: bool) -> (ProfileDoc, RecipeNodeId) {
    use crate::m10_5_clearance_interval::{extruded, slid_by};
    let mut r = Recorder::new();
    r.push(DocEdit::DeclareVar {
        name: name("t"),
        def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Scalar,
            value: nominal,
            display_unit: UnitSym::canonical_for(Dimension::Scalar),
            distribution: None,
        }),
    });
    r.push(DocEdit::DeclareVar {
        name: name("g"),
        def: editor_core::VarDecl::defined(g),
    });
    let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)];
    let a = extruded(&mut r, &square, 1.0);
    let b = slid_by(
        &mut r,
        a,
        a,
        [
            Formula::zero(Dimension::Length),
            Formula::zero(Dimension::Length),
            Formula::named(name("g"), Dimension::Length),
        ],
    );
    let top = fixture::cap_ref(a, editor_core::CapEnd::End);
    let bottom = SitedRef::new(
        b,
        fixture::fname(a, editor_core::RoleSeg::Cap(editor_core::CapEnd::Start)),
    );
    let (first, second) = if copy_first {
        (bottom, top)
    } else {
        (top, bottom)
    };
    let assertion = r.insert(Node::clearance(
        first,
        second,
        ClearanceBounds::AtLeast(len(5.0)),
    ));
    (r.doc, assertion)
}

/// `1 m · by + 1.4 m`.
fn gap_of(by: Formula) -> Formula {
    let metres = Formula::mul(len(1.0), by).expect("a length times a scalar");
    Formula::add(metres, len(1.0 + NECK_GAP)).expect("a length plus a length")
}

/// **The construction at a box of ordinary width, at `T`**: the gap
/// `g` defined `first` over `t`, then redefined `second`
/// (`DocEdit::DefineVar`), over `t ∈ nominal + [0, width]`. Returns
/// whether every key agreed over the two documents' fresh runs.
fn redefined_gap_is_its_own_verdict<T>(
    (nominal, width): (f64, f64),
    (first, second): (Formula, Formula),
    copy_first: bool,
) -> bool
where
    T: editor_core::test_support::AnyEvaluate + editor_core::EvalScalar,
{
    let tol = Tol::witness();
    let (one, assertion) = slid_by_a_defined_gap(nominal, gap_of(first), copy_first);
    let (two, _) = fixture::step(
        one.clone(),
        DocEdit::DefineVar {
            var: editor_core::VarRef::Name(name("g")),
            def: editor_core::VarDecl::defined(gap_of(second)),
            fresh: Vec::new(),
        },
    );
    let over = |doc: &ProfileDoc, prior: Option<&editor_core::Evaluation<T>>| {
        let t = doc.var_named("t").expect("the fixture declares it");
        let leaf = ParamBox::from_axes(
            [(
                t,
                editor_core::analysis::BoxAxis::Varying { lo: 0.0, hi: width },
            )]
            .into_iter()
            .collect(),
        );
        editor_core::test_support::evaluate_any::<T>(
            doc,
            prior,
            &CancelToken::new(),
            &EvalOptions {
                param_box: Some(std::sync::Arc::new(leaf)),
                ..EvalOptions::default()
            },
            tol,
        )
    };
    let distance = |ev: &editor_core::Evaluation<T>| {
        let report = report_of(ev, assertion);
        let ClearanceVerdict::Violated(w) = report.verdict() else {
            panic!("5 above a gap under 3 is violated: {}", report.render());
        };
        w.geometry.distance
    };
    let keys = |ev: &editor_core::Evaluation<T>| {
        ev.order
            .iter()
            .map(|&id| ev.value(id).map(|v| (v.content_key, v.naming_key)))
            .collect::<Vec<_>>()
    };
    let prior = over(&one, None);
    let fresh = over(&two, None);
    let served = over(&two, Some(&prior));
    eprintln!(
        "first {} · second fresh {} · second over the first {} (reused {}, recomputed {}) · keys agree {}",
        distance(&prior),
        distance(&fresh),
        distance(&served),
        served.reused,
        served.recomputed,
        keys(&prior) == keys(&fresh),
    );
    assert_eq!(
        report_of(&served, assertion).verdict(),
        report_of(&fresh, assertion).verdict(),
        "over the first document's run, the second's verdict is its own"
    );
    keys(&prior) == keys(&fresh)
}

/// `t`, and `t·t/w`: over `t ∈ [0, w]` both enclose `[0, w]`, both are
/// 0 at the nominal, and at the midpoint they are `w/2` and `w/4`.
fn linear_and_square(w: f64) -> (Formula, Formula) {
    let squared = Formula::mul(t(), t()).expect("a scalar times a scalar");
    let over = Formula::div(squared, Formula::scalar(w).expect("finite")).expect("over a scalar");
    (t(), over)
}

/// `t`, and `4 − 3/t`: over `t ∈ [1, 3]` both enclose `[1, 3]`, both
/// are 1 at the nominal, and at the midpoint they are 2 and 2.5 (the
/// unit's own example).
fn linear_and_reciprocal() -> (Formula, Formula) {
    let four = Formula::scalar(4.0).expect("finite");
    let three = Formula::scalar(3.0).expect("finite");
    let over = Formula::div(three, t()).expect("over a scalar");
    (
        t(),
        Formula::sub(four, over).expect("a scalar less a scalar"),
    )
}

/// **A gap redefined to another of one enclosure and nominal, over a
/// box half a metre wide, is not served the first definition's pair**:
/// the changed body is the SECOND seat's alone. Red where a served pair
/// is held to the point alone, and where it is held to the first seat's
/// rebuild alone.
#[test]
fn a_gap_redefined_at_an_ordinary_width_is_not_served_the_first_pair_second_seat() {
    let agreed = redefined_gap_is_its_own_verdict::<geom_core::Interval>(
        (0.0, 0.5),
        linear_and_square(0.5),
        false,
    );
    assert!(agreed, "the construction: every key agrees over the two");
}

/// The same with the copy at the FIRST seat. Red where a served pair is
/// held to the point alone, and where it is held to the second seat's
/// rebuild alone.
#[test]
fn a_gap_redefined_at_an_ordinary_width_is_not_served_the_first_pair_first_seat() {
    let agreed = redefined_gap_is_its_own_verdict::<geom_core::Interval>(
        (0.0, 0.5),
        linear_and_square(0.5),
        true,
    );
    assert!(agreed, "the construction: every key agrees over the two");
}

/// **The unit's own example, `t` against `4 − 3/t` over `t ∈ [1, 3]`**:
/// the two enclose alike to the bit (3/1 and 3/3 are exact), and the
/// rebuilds stand half a metre apart. Red where a served pair is held
/// to the point alone.
#[test]
fn the_units_own_example_is_not_served_the_first_pair() {
    let agreed = redefined_gap_is_its_own_verdict::<geom_core::Interval>(
        (1.0, 2.0),
        linear_and_reciprocal(),
        false,
    );
    assert!(agreed, "the construction: every key agrees over the two");
}

/// **At the symbolic scalar over `Interval` the two definitions key
/// apart**, so the redefined gap's bodies are built again and no prior
/// pair is offered to the guard. Red where a value's key at the symbolic
/// scalar stops holding its expression.
#[test]
fn a_gap_redefined_at_the_symbolic_scalar_is_its_own_verdict() {
    let agreed = redefined_gap_is_its_own_verdict::<geom_core::Sym<geom_core::Interval>>(
        (0.0, 0.5),
        linear_and_square(0.5),
        false,
    );
    assert!(!agreed, "at the symbolic scalar a key holds its expression");
}
