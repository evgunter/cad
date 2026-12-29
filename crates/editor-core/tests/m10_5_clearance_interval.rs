//! **The E7 clearance engine** — the trichotomy, the receipt, the
//! witness, the metric pairing, the accelerator seam, and the VERBS
//! acceptance fixtures.
//!
//! **A clearance is metric** (ERROR-DESIGN E7, *Self-intersection
//! scope*): two scopes that meet — one face in both, or two faces that
//! share an edge or a vertex — are at distance 0, named on the shared
//! cell. So a row about the walk between two faces of one body names
//! each face as its own scope, and the body against itself reads 0.
//!
//! Everything here goes through the public doors a consumer has:
//! `clearance` / `self_intersection` / `clearance_at_dials` for the answer,
//! the report's own accessors for what it says, `drive` for a leaf that
//! was actually certified. Nothing reaches past them.
//!
//! # Why every fixture's parameter is a rigid PLACEMENT
//!
//! Two facts about the substrate shape these fixtures, and both are
//! findings rather than preferences.
//!
//! A parameter that feeds an extrude's own magnitude widens that
//! extrude's certification predicates — identities whose enclosure is
//! `[0, c·w]` over a box of width `w` — so above a small fraction of ε
//! the node does not BUILD at the interval scalar and there is no
//! geometry to measure. That is the driver's own measured limit, and
//! issue 1191's class.
//!
//! Every carrier is measured in its STORED chart. A planar face's
//! `u_ref` is the in-plane direction its construction handed
//! `newell_plane`: an extruded wall's is its profile segment's
//! direction, a cap's the sketch's `x` axis. The `refines` door
//! refuses a chart that halving cannot narrow, whatever made it wide.
//!
//! A rigid translation keeps the rest clean: its rotation is the
//! identity, so every stored direction passes through exactly. At plain
//! `Interval` it does not lift the width ceiling — a transform
//! re-certifies its mapped edges against their carriers, and that
//! identity widens with the box like every other — so every box here is
//! ε-scaled. The drive's symbolic lane (E12) is what lifts it: a
//! translation's re-certification identities are identically zero in
//! the parameters there, so a translated pair replays over a
//! MACROSCOPIC box through `drive::assertion_at` and the drive
//! certifies it (`m10_6_clearance_assertion_interval`'s box-dependent
//! fixture, at `±0.05`). These rows ask the plain lane, and keep ε.
//!
//! One consequence is worth stating rather than leaving to be inferred.
//! The monotonicity accelerator's value is to collapse an axis whose
//! own width is what leaves a margin undecided, and at ε scale no
//! parameter-driven width comes near a clearance margin: on today's
//! kernel there is no buildable fixture on which the pruning can change
//! an outcome. The rows below therefore check what is checkable — that
//! the pruning restricts the box to exactly the facet its oracle names,
//! and that removing it changes no verdict — and the demonstration that
//! it BUYS something waits on the widening class (issue 1191).
//!
//! # The measured limit, and where it comes from
//!
//! The cost of a query is NOT monotone in the bound, and the shape has
//! three regimes rather than two. `the_cost_curve_is_measured_at_both_ends`
//! executes all three; what follows is why they are where they are.
//!
//! A `Violated` verdict has two routes. The ENCLOSURE route needs a
//! cell pair whose separation enclosure is definitely below the bound —
//! every point of one cell within `c` of every point of the other. For
//! two flat walls a true gap `g` apart, a cell pair of diameter `w`
//! encloses separations up to about `√(g² + w²)`, so that route only
//! opens once `w² ≲ c² − g²`, and since the subdivision halves `w` per
//! split its depth is logarithmic in the slack and its cost exponential
//! in it. The EXHIBIT route needs no narrow enclosure at all: one pair
//! of points, rebuilt at `f64` and decided at the same funnel site. The
//! engine probes for one at the root of every indeterminate pair, and
//! the sweep STOPS at the first verified witness. So:
//!
//! - **A bound the geometry breaks is cheap and FLAT.** Whether it is
//!   broken by a millimetre or by a metre, the answer costs a handful
//!   of cell pairs, and the frontier the sweep never reached is
//!   accounted `abandoned` rather than `refused`
//!   (`early_exit_accounts_for_what_it_did_not_examine`).
//! - **A bound that holds is cheap when the proximity tree or a
//!   support along a direction can separate the pair, and expensive
//!   when neither can.** The hexagon's slanted opposite flats are 2 m
//!   apart where their boxes are 1.155 m apart, so the tree excludes
//!   nothing, and the support along a flat's normal separates them at
//!   the root. The tube's coaxial walls are curved, so every cell is
//!   classified. That is what a budget buys.
//! - **The frontier is what no budget settles.** A bound sitting inside
//!   a pair's own separation range leaves cell pairs straddling it at
//!   every depth; the run spends the whole dial and refuses, priced.
//!
//! Two consequences a reader should not have to infer. The cost is
//! ORDER-DEPENDENT in the violated regime — which witness is found
//! first depends on the level-synchronous frontier's order, which is
//! fixed (D9) but is a property of the schedule, not of the geometry —
//! and the numbers printed by that row are facts about these fixtures,
//! not a baseline anything should be held to.
//!
//! # Which refusal arms have a row, and which cannot
//!
//! A clearance refusal is one of FOURTEEN classes: nine the engine
//! raises (`EngineRefusal`, inside `ClearanceRefusal::Engine`) and five
//! the document door does. Rows below cover
//! `Budget(Pairs)`,
//! `Budget(Depth)`, `Selection` (two shapes), `NotADistance` and
//! `EmptyScope`; `NothingCertified` is covered by the adopted probe
//! suites, and `Unsupported` by its named class
//! (`m10_5_r2_probes_interval.rs`): every carrier these fixtures build,
//! a loft's walls included, has a window, and so does every free-form
//! face (`topo/tests/clearance_windows_on_a_spline_chart.rs`). The
//! injectivity question's own two — `Uncertified` and
//! `CollapsedChart` — are pinned at the engine
//! (`sweep/tests/self_intersection_proves_injectivity.rs`), and
//! `RecordedContact` needs a body that carries a contact record, which
//! these fixtures do not build.
//! FIVE refusal shapes have NO row, and the reason
//! is the same for each: they are not reachable on any document these
//! fixtures can build.
//!
//! - `Sliver` needs the deciding enclosure to sit WHOLLY inside the
//!   band — a margin that is in the band and an enclosure narrower than
//!   the band around it, at metre-scale geometry.
//! - `Budget(Resolution)` needs a cell whose midpoint lands on its own
//!   endpoint: sixty-odd halvings, past the depth dial's 40.
//! - `PoisonEnclosure` needs a margin that comes back `Invalid`, which
//!   on a carrier that evaluated means a NaI the substrate does not
//!   produce here.
//! - `ToleranceHasNoBand` needs a `Tol` whose linear band does not
//!   construct, which no constructor in the tree hands out.
//! - `WitnessUnverified` needs the `f64` rebuild to disagree with the
//!   interval classification on a pair the interval side called
//!   definite.
//!
//! Absence of a row is not evidence the arm is dead code — each is
//! constructed at exactly one site of the engine or the door and reachable in
//! principle — but it IS a gap, stated here rather than papered over.
//!
//! The basename carries `interval` because the suite's subject is the
//! certified scalar.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use std::collections::BTreeMap;

use crate::fixture::clearance;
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
    Dimension, Distribution, DocEdit, Formula, FreeVar, LoopProgram, Node, ProfileDoc,
    ProfileProgram, RecipeNodeId, VarName,
};
use geom_core::{Sign, Tol};

use fixture::{Recorder, len};

/// The analysis box's half-width, in metres.
///
/// See the module header: at plain `Interval` no node's replay survives
/// a wider one, because every certification predicate it runs is an
/// identity whose enclosure grows with the box. The drive's symbolic
/// lane replays a translated pair over a macroscopic box.
fn half() -> f64 {
    Tol::witness().eps() / 64.0
}

fn name(n: &'static str) -> VarName {
    VarName::from_static(n)
}

/// The leaf box: one axis at [`half`] around the nominal.
pub(crate) fn box_of(doc: &ProfileDoc, axis: &str) -> ParamBox {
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

/// Declares one continuous parameter with a uniform distribution of
/// half-width [`half`].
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

/// **A copy of `body` placed against `target`, slid by `by` along
/// `target`'s own x, y and z** — the lengths written as given, so a
/// parameter among them drives the copy, with no rotation, so every
/// stored direction passes through exactly and the placed body's
/// charts are as clean as the literal one's. The mate is the one
/// [`editor_core::test_support::placed_against`] writes at a probe translation
/// (each body's own planar face on its own xy, the target's slid along
/// its normal), its numbers replaced by `by`'s with the signs the probe
/// read. Returns the placement, whose output is the copy.
///
/// # Panics
///
/// If either body offers no planar face on its own xy, or the probe's
/// numbers are not written as the probe's lengths.
pub(crate) fn slid_by(
    r: &mut Recorder,
    target: RecipeNodeId,
    body: RecipeNodeId,
    by: [Formula; 3],
) -> RecipeNodeId {
    use editor_core::{BodyRead, Coord, Operand, TargetAxis, pose::PoseDef};
    let target_read = fixture::body_read(&r.doc, target.into());
    let read = fixture::body_read(&r.doc, body.into());
    let probe = [1.0, 2.0, 4.0];
    let mut placed = editor_core::test_support::placed_against(
        &r.doc,
        &target_read,
        &read,
        &editor_core::test_support::shift(probe),
        Tol::witness(),
    );
    let signed = |written: &Formula, n: f64, to: &Formula| {
        if *written == len(n) {
            to.clone()
        } else if *written == len(-n) {
            Formula::neg(to.clone()).expect("a length negates")
        } else {
            panic!("the probe's {n} is written as ±{n}: {written:?}")
        }
    };
    let Some(editor_core::Mate {
        to:
            editor_core::pose::RoleRead {
                read: Operand::Pose(def),
                role: None,
            },
        ..
    }) = placed.mates.first_mut()
    else {
        panic!("a plane mate to a pose: {:?}", placed.mates)
    };
    let PoseDef::Slide { by: along, .. } = &mut **def else {
        panic!("the target's plane slid along its normal: {def:?}")
    };
    *along = signed(along, probe[2], &by[2]);
    for (coord, value) in &mut placed.values {
        match coord {
            Coord::Slide(Some(TargetAxis::X)) => *value = signed(value, probe[0], &by[0]),
            Coord::Slide(Some(TargetAxis::Y)) => *value = signed(value, probe[1], &by[1]),
            _ => {}
        }
    }
    let placement = r.insert(crate::fixture::stood(BodyRead::plain(read)));
    r.write(placement, placed);
    placement
}

/// A copy of `input` slid by `by` along its own +x ([`slid_by`]).
pub(crate) fn translated(r: &mut Recorder, input: RecipeNodeId, by: Formula) -> RecipeNodeId {
    slid_by(
        r,
        input,
        input,
        [
            by,
            Formula::zero(Dimension::Length),
            Formula::zero(Dimension::Length),
        ],
    )
}

/// A prism over a literal polygon, extruded a literal depth.
pub(crate) fn extruded(r: &mut Recorder, points: &[(f64, f64)], depth: f64) -> RecipeNodeId {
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

/// **The VERBS acceptance fixture** — issue 1055's own dumbbell, placed
/// by a document parameter.
///
/// Two 2×2 blobs joined by a neck whose two facing walls sit at
/// `y = 0.8` and `y = 1.2`, so the neck GAP is `0.4`: exactly the
/// measured instance in issue 1055, a body that shells to a
/// self-intersecting cavity at `t = 0.3` because two 0.3 walls need 0.6
/// of neck and have 0.4.
///
/// The two neck walls share no cell of the boundary, so they do not
/// meet and the walk measures them: this pair is precisely the one a
/// wall-clearance certificate has to see.
fn dumbbell() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let mut r = Recorder::new();
    declare(&mut r, "place", 0.0);
    let solid = extruded(
        &mut r,
        &[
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
        ],
        2.0,
    );
    let placed = translated(
        &mut r,
        solid,
        Formula::named(name("place"), Dimension::Length),
    );
    (r.doc, solid, placed)
}

/// The dumbbell's two NECK walls, by the names the extrude minted:
/// outer-loop segments 2 and 9 are the `y = 0.8` and `y = 1.2` faces.
///
/// Selecting them by name is what keeps the acceptance rows' cost
/// honest AND small: one candidate pair, the one the certificate is
/// about, rather than every pair of a fourteen-face body. Each wall is
/// its own scope: one scope holding both would meet itself, and read 0.
fn neck_walls(
    doc: &editor_core::ProfileDoc,
    minted_at: RecipeNodeId,
    read_at: RecipeNodeId,
) -> (Selection, Selection) {
    let wall = |k: u32| Selection {
        at: read_at,
        body: 0,
        faces: FaceScope::Named(vec![fixture::fname(
            minted_at,
            fixture::wall(doc, minted_at, k),
        )]),
    };
    (wall(2), wall(9))
}

/// The hexagon's two OPPOSITE flats, by the names the extrude minted.
/// Slanted, so their axis-aligned boxes are 2/sqrt(3) apart where the
/// faces are 2 m apart — the pair the tree cannot exclude, and the
/// support along a flat's normal discharges.
/// Each flat is its own scope, as [`neck_walls`]'.
fn opposite_flats(doc: &editor_core::ProfileDoc, minted: RecipeNodeId) -> (Selection, Selection) {
    let flat = |k: u32| Selection {
        at: minted,
        body: 0,
        faces: FaceScope::Named(vec![fixture::fname(minted, fixture::wall(doc, minted, k))]),
    };
    (flat(0), flat(3))
}

/// **The hexagon family**: a regular hexagonal prism of unit apothem —
/// opposite flats exactly 2 m apart, the walls one apart from each
/// other `2/√3 ≈ 1.155` — placed by the same parameter.
///
/// Its walls are NOT axis-aligned: a slanted pair's boxes are far
/// closer than the faces are, so the tree cannot exclude the pair and
/// the boxes alone discharge it only by refining.
fn hexagon() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let radius = 1.0 / (core::f64::consts::PI / 6.0).cos();
    let corners: Vec<(f64, f64)> = (0..6)
        .map(|k| {
            let t = core::f64::consts::PI / 3.0 * f64::from(k);
            (radius * t.cos(), radius * t.sin())
        })
        .collect();
    let mut r = Recorder::new();
    declare(&mut r, "place", 0.0);
    let solid = extruded(&mut r, &corners, 1.0);
    let placed = translated(
        &mut r,
        solid,
        Formula::named(name("place"), Dimension::Length),
    );
    (r.doc, solid, placed)
}

/// **The tube**: the annulus between radii `0.5` and `1` about the
/// origin, extruded `0.2` and placed by the same parameter as the other
/// fixtures. Its two walls are coaxial cylinders `0.5` apart that share
/// nothing. A cylinder cell's support along any direction is its box's,
/// so a bound under the gap holds only by refining: this is the fixture
/// where the inner subdivision earns its keep.
pub(crate) fn tube() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let mut r = Recorder::new();
    declare(&mut r, "place", 0.0);
    let circle = |radius: f64| LoopProgram::Circle {
        centre: [len(0.0), len(0.0)],
        radius: len(radius),
    };
    let p = r.insert(Node::Profile(ProfileProgram {
        loops: vec![circle(1.0).into(), circle(0.5).into()],
        ids: Vec::new(),
        on: None,
    }));
    let solid = r.insert(Node::Extrude {
        profile: p.into(),
        distance: len(0.2),
        slide: editor_core::straight(),
    });
    let placed = translated(
        &mut r,
        solid,
        Formula::named(name("place"), Dimension::Length),
    );
    (r.doc, solid, placed)
}

/// The tube's outer and inner walls, each its own scope, by the names
/// the extrude minted.
pub(crate) fn tube_walls(doc: &ProfileDoc, minted: RecipeNodeId) -> (Selection, Selection) {
    let wall = |l: usize| Selection {
        at: minted,
        body: 0,
        faces: FaceScope::Named(vec![fixture::fname(
            minted,
            editor_core::RoleSeg::Lateral(fixture::piece(doc, minted, l, 0).into()),
        )]),
    };
    (wall(0), wall(1))
}

/// **The parametric-clearance fixture**: a unit block and a copy of it
/// translated so their two facing walls stand `gap` apart, with `gap` a
/// document parameter.
///
/// This is the fixture whose ANSWER moves with the parameter: over a
/// ±0.05 box around a 0.4 nominal the separation encloses [0.35, 0.45],
/// so a bound below that band holds, one above it is violated, and one
/// INSIDE it is the case no domain subdivision can settle — which is
/// where the monotonicity accelerator earns its place.
fn facing_blocks(gap: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let mut r = Recorder::new();
    declare(&mut r, "gap", gap);
    let a = extruded(
        &mut r,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        1.0,
    );
    let by = Formula::add(len(1.0), Formula::named(name("gap"), Dimension::Length))
        .expect("1 m + a length is a length");
    let b = translated(&mut r, a, by);
    (r.doc, a, b)
}

/// The distance between a violation witness's two points, recomputed
/// HERE rather than read off the report — the suite's own independent
/// check that a witness is a real configuration.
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

/// **A bound no reading of the tube's walls decides**: past their 0.5
/// gap by half the band's escalation (DESIGN `[verdicts.bound]`), so the
/// cell pairs at the walls' closest approach stay undecided at every
/// depth and the walk spends whatever dial it is given. The gap itself
/// holds at the root.
fn in_band_past_the_gap() -> f64 {
    in_doubt_from(0.5)
}

/// A query at a bound and a config, with no accelerator.
fn query(c: f64, config: ClearanceConfig) -> ClearanceQuery<'static> {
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

// -------------------------------------------------------- trichotomy

/// **VERBS acceptance, arm 1**: a generous bound holds over the whole
/// leaf, and the receipt accounts for every candidate pair.
///
/// It holds with NOTHING subdivided, and that is worth stating: the
/// dumbbell's walls are axis-aligned, so each face's interval box IS
/// its face, the tree's certified separation bound is exact, and the
/// pair is answered before the engine refines it. The pruning is a
/// certificate here rather than a heuristic — and
/// `a_slanted_pair_the_tree_cannot_exclude_is_discharged_at_its_root`
/// is the row where it is not enough and the support along a direction
/// does the work.
///
/// The question is the two neck walls, each its own scope. The whole
/// body against itself is a different question now: its scopes meet,
/// so it reads 0 on the cell they share, whatever the bound.
#[test]
fn a_generous_wall_clearance_holds_over_the_dumbbell() {
    let (doc, minted, _at) = dumbbell();
    let whole = Selection::body_of(minted);
    let itself = clearance(
        &doc,
        &box_of(&doc, "place"),
        &whole,
        &whole,
        0.2,
        Tol::witness(),
    );
    assert_eq!(
        itself.verdict().label(),
        "Violated",
        "the body against itself meets itself: {}",
        itself.serialize()
    );
    assert_eq!(witness_distance(&itself), 0.0, "{}", itself.serialize());
    let (wa, wb) = neck_walls(&doc, minted, minted);
    let report = clearance(&doc, &box_of(&doc, "place"), &wa, &wb, 0.2, Tol::witness());
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "{}",
        report.serialize()
    );
    assert_eq!(report.verdict().holds(), Some(true));
    let r = report.receipt();
    assert!(r.holds(), "receipt identity: {r:?}");
    assert_eq!(r.violated, 0);
    assert_eq!(r.refused, 0);
    assert_eq!(r.splits, 0, "{}", report.serialize());
    assert_eq!(r.discharged, r.candidates);
}

/// **VERBS acceptance, arm 2**: the bound issue 1055's shell verb asks
/// about — two 0.3 walls need 0.6 of neck — is violated, and the
/// witness re-verifies at `f64` independently of the report.
#[test]
fn the_bound_the_neck_breaks_is_violated_with_a_verified_witness() {
    let (doc, minted, _at) = dumbbell();
    let (wa, wb) = neck_walls(&doc, minted, minted);
    let report = clearance(&doc, &box_of(&doc, "place"), &wa, &wb, 0.6, Tol::witness());
    let ClearanceVerdict::Violated(v) = report.verdict() else {
        panic!("expected a violation at c = 0.6: {}", report.serialize());
    };
    assert_eq!(report.verdict().holds(), Some(false));
    // The report's own number and the suite's recomputation from its
    // two points agree — and both are under the bound, at the neck's
    // true gap.
    let recomputed = witness_distance(&report);
    assert!(
        (recomputed - crate::fixture::pair(v).distance).abs() <= 1e-12,
        "the report's distance {} is not the distance between its own points {recomputed}",
        crate::fixture::pair(v).distance
    );
    // A witness is A violating configuration, not the extremal one:
    // the engine reports the first cell pair its deterministic walk
    // proves violating, which is somewhere across the neck rather than
    // at the neck's own closest approach.
    assert!(recomputed < 0.6, "a witness under the bound: {recomputed}");
    assert!(
        recomputed >= 0.4 - 1e-9,
        "and no closer than the geometry allows: {recomputed}"
    );
    assert!(
        crate::fixture::pair(v).a != crate::fixture::pair(v).b,
        "a pair of distinct faces"
    );
    let r = report.receipt();
    assert!(r.holds(), "receipt identity under a violation: {r:?}");
    assert!(r.violated > 0);
}

/// A lower bound that two faces `gap` apart fall short of by half the
/// band's escalation: past it, where alone a claim is in doubt
/// (`[verdicts.bound]`).
pub(crate) fn in_doubt_from(gap: f64) -> f64 {
    let step = geom_core::Band::linear(Tol::witness())
        .expect("the witness tolerance forms a band")
        .escalate();
    gap + 0.5 * step
}

/// **VERBS acceptance, arm 3**: a starved budget refuses, priced and
/// named — never a silent partial and never a false certificate.
///
/// The question has to be one the engine cannot ANSWER cheaply, which
/// since the exhibit arm landed is no longer "find a violation": a
/// violation is witnessed at the root and costs one cell, and neither
/// is a bound at or under the walls' gap: the tube's coaxial walls are
/// 0.5 m apart, the root reads that off their depths about the axis, and
/// 0.5 m holds in one cell. What still costs is a bound in the band past
/// the gap ([`in_band_past_the_gap`]).
#[test]
fn a_starved_cell_budget_refuses_typed() {
    let (doc, minted, _at) = tube();
    let (fa, fb) = tube_walls(&doc, minted);
    let q = query(
        in_band_past_the_gap(),
        ClearanceConfig {
            budgets: Budgets {
                max_cell_pairs: 1,
                ..ClearanceConfig::default().budgets
            },
            ..ClearanceConfig::default()
        },
    );
    let report = clearance_at_dials(&doc, &box_of(&doc, "place"), &fa, &fb, &q);
    match report.verdict() {
        ClearanceVerdict::Refused(ClearanceRefusal::Engine {
            refusal:
                EngineRefusal::Budget {
                    stop: CellBudget::Pairs { max_cell_pairs },
                    ..
                },
            ..
        }) => assert_eq!(*max_cell_pairs, 1),
        other => panic!("expected a priced budget refusal, got {other:?}"),
    }
    let r = report.receipt();
    assert!(r.holds(), "receipt identity under budget exhaustion: {r:?}");
    assert!(r.refused > 0, "the refusal is counted, not dropped");
}

/// The depth budget is its own arm, and widening the pair budget does
/// not move it.
#[test]
fn a_starved_cell_depth_refuses_on_its_own_axis() {
    let (doc, minted, _at) = tube();
    let (fa, fb) = tube_walls(&doc, minted);
    let q = query(
        in_band_past_the_gap(),
        ClearanceConfig {
            budgets: Budgets {
                max_cell_depth: 0,
                ..ClearanceConfig::default().budgets
            },
            ..ClearanceConfig::default()
        },
    );
    let report = clearance_at_dials(&doc, &box_of(&doc, "place"), &fa, &fb, &q);
    match report.verdict() {
        ClearanceVerdict::Refused(ClearanceRefusal::Engine {
            refusal:
                EngineRefusal::Budget {
                    stop: CellBudget::Depth { max_cell_depth },
                    ..
                },
            ..
        }) => assert_eq!(*max_cell_depth, 0),
        other => panic!("expected a depth refusal, got {other:?}"),
    }
    assert!(report.receipt().holds());
}

/// **The tube's gap answers each bound as the band reads it** (DESIGN
/// `[verdicts.bound]`). The coaxial walls are 0.5 apart, read exactly at
/// the root by their depths about the axis.
///
/// - `≥ 0.5`: holds at the root, with no split.
/// - `≤ 0.5 − 3·zero`, the gap past the bound inside the band: no
///   verdict, a refusal (the walk is held to depth 2).
/// - `≤ 0.5 − 2·escalate`: exceeded.
///
/// The edges of the reading (exactly `zero` past the bound, and an ulp
/// further) are `geom_core::k_stats`'
/// `a_claim_on_a_bound_turns_at_the_bands_zero`.
#[test]
fn the_tubes_gap_answers_each_bound_as_the_band_reads_it() {
    let (doc, minted, _at) = tube();
    let (outer, inner) = tube_walls(&doc, minted);
    let leaf = box_of(&doc, "place");
    let band = geom_core::Band::linear(Tol::witness()).expect("the witness tolerance forms a band");
    let at = |c: f64| geom_core::Interval::from_bounds(c, c);
    let run = |bound: ClearanceBound| {
        clearance_at_dials(
            &doc,
            &leaf,
            &outer,
            &inner,
            &ClearanceQuery {
                config: ClearanceConfig {
                    budgets: Budgets {
                        max_cell_depth: 2,
                        ..ClearanceConfig::default().budgets
                    },
                    ..ClearanceConfig::default()
                },
                ..ClearanceQuery::at_dials(bound, crate::fixture::no_stop(), Tol::witness())
            },
        )
    };
    let gap = run(ClearanceBound::AtLeast(at(0.5)));
    assert_eq!(
        gap.verdict(),
        &ClearanceVerdict::Holds,
        "at least the gap: {}",
        gap.render()
    );
    assert_eq!(gap.receipt().splits, 0, "at the root: {}", gap.render());
    let in_band = run(ClearanceBound::AtMost(at(0.5 - 3.0 * band.zero())));
    assert!(
        matches!(in_band.verdict(), ClearanceVerdict::Refused(_)),
        "the gap past the bound in the band gets no verdict: {}",
        in_band.render()
    );
    let past = run(ClearanceBound::AtMost(at(0.5 - 2.0 * band.escalate())));
    assert_eq!(
        past.verdict(),
        &ClearanceVerdict::Exceeded,
        "the gap past the bound by more than the band: {}",
        past.render()
    );
}

/// **Trichotomy totality**: across a sweep of bounds and budgets every
/// run lands in exactly one arm and its receipt holds.
///
/// The sweep's blind spot: it varies the BOUND and the two budgets over
/// one fixture, so it says nothing about carriers the fixture does not
/// build (a sphere, a torus, a free-form patch) or about a selection
/// that does not resolve. Those are the table rows below.
#[test]
fn every_run_lands_in_exactly_one_arm_with_a_holding_receipt() {
    let (doc, minted, _at) = dumbbell();
    let (wa, wb) = neck_walls(&doc, minted, minted);
    let leaf = box_of(&doc, "place");
    for c in [0.0, 0.1, 0.39, 0.6, 5.0] {
        for pairs in [4, 64, 4_096] {
            let q = query(
                c,
                ClearanceConfig {
                    budgets: Budgets {
                        max_cell_pairs: pairs,
                        ..ClearanceConfig::default().budgets
                    },
                    ..ClearanceConfig::default()
                },
            );
            let report = clearance_at_dials(&doc, &leaf, &wa, &wb, &q);
            let r = report.receipt();
            assert!(
                r.holds(),
                "receipt broken at c = {c}, pairs = {pairs}: {}",
                report.serialize()
            );
            let labels = ["Holds", "Violated", "Refused"];
            assert!(labels.contains(&report.verdict().label()));
        }
    }
}

/// **The support does the work the tree cannot.**
///
/// Two opposite walls of the hexagon are 2 m apart, but they are
/// SLANTED, so their axis-aligned boxes come within 2/√3 ≈ 1.155 of
/// each other. A 1.5 m bound therefore survives the tree — the boxes
/// are closer than that — and the boxes alone discharge it only on
/// cells small against the slack. The flats' supports along a flat's
/// normal read their 2 m exactly, so the pair is discharged at its
/// root. For an axis-aligned pair the two numbers coincide and the tree
/// answers alone, which is what the dumbbell rows show.
#[test]
fn a_slanted_pair_the_tree_cannot_exclude_is_discharged_at_its_root() {
    let (doc, minted, _at) = hexagon();
    let (fa, fb) = opposite_flats(&doc, minted);
    let report = clearance(&doc, &box_of(&doc, "place"), &fa, &fb, 1.5, Tol::witness());
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "opposite flats are 2 m apart: {}",
        report.serialize()
    );
    let r = report.receipt();
    assert!(r.holds());
    assert_eq!(r.candidates, 1, "the named pair, not excluded: {r:?}");
    assert_eq!(
        (r.splits, r.discharged),
        (0, 1),
        "and answered at its root rather than refined: {r:?}"
    );
}

// -------------------------------------------- the self-intersection

/// A sound prism's boundary is certified injective: every face pair is
/// examined, a face against itself included. The pairs that do not
/// touch are strictly positive apart; the side walls touch their
/// neighbours and both caps at distance exactly zero, and each of those
/// is discharged by a local certificate rather than read as a
/// violation.
#[test]
fn a_sound_prism_certifies_its_boundary_injective() {
    for (doc, at) in [
        {
            let (d, m, _) = hexagon();
            (d, m)
        },
        {
            let (d, m, _) = dumbbell();
            (d, m)
        },
    ] {
        let sel = Selection::body_of(at);
        let report = self_intersection(
            &doc,
            &box_of(&doc, "place"),
            &sel,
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
        assert!(r.holds());
        assert_eq!(r.violated, 0);
        assert_eq!(r.refused, 0);
        assert!(r.certified > 0, "the touching pairs certified: {r:?}");
    }
}

/// **The strict question between two different selections of one body
/// reads the one verdict on both.** Two neighbouring flats of the
/// hexagon, each its own scope: they touch along the wall edge they
/// share, and the pair is certified across it on what tier 3 decided
/// about that edge, read into both sides' windows. Red if either side
/// is read bare: the pair then refuses, naming a face "read with no
/// tier-3 verdict".
#[test]
fn two_selections_of_one_body_are_asked_on_its_one_verdict() {
    let (doc, minted, _) = hexagon();
    let flat = |k: u32| Selection {
        at: minted,
        body: 0,
        faces: FaceScope::Named(vec![fixture::fname(minted, fixture::wall(&doc, minted, k))]),
    };
    let stop = editor_core::Stop::default();
    let report = editor_core::clearance::clearance_at_dials(
        &doc,
        &box_of(&doc, "place"),
        &flat(0),
        &flat(1),
        &ClearanceQuery::strictly_positive(&stop, Tol::witness()),
    );
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "{}",
        report.serialize()
    );
    let r = report.receipt();
    assert!(
        r.holds() && r.certified > 0,
        "the two flats certify across their edge: {r:?}"
    );
}

// ------------------------------------------- the parametric question

/// A bound BELOW the whole parameter band holds over the whole box.
#[test]
fn a_bound_under_the_parameter_band_holds() {
    let (doc, a, b) = facing_blocks(0.4);
    let (sa, sb) = (Selection::body_of(a), Selection::body_of(b));
    let report = clearance(&doc, &box_of(&doc, "gap"), &sa, &sb, 0.3, Tol::witness());
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "the gap is at least 0.35 everywhere in the box: {}",
        report.serialize()
    );
    assert!(report.receipt().holds());
}

/// A bound ABOVE the whole band is violated, with a witness the `f64`
/// rebuild confirms at the box's own midpoint gap.
#[test]
fn a_bound_over_the_parameter_band_is_violated() {
    let (doc, a, b) = facing_blocks(0.4);
    let (sa, sb) = (Selection::body_of(a), Selection::body_of(b));
    let report = clearance(&doc, &box_of(&doc, "gap"), &sa, &sb, 0.5, Tol::witness());
    assert_eq!(
        report.verdict().holds(),
        Some(false),
        "the gap is at most 0.45 everywhere in the box: {}",
        report.serialize()
    );
    let d = witness_distance(&report);
    assert!(d < 0.5, "the witness is under the bound: {d}");
    // **And no closer than the midpoint gap allows, UP TO THE BOX'S OWN
    // WIDTH** — which is a correction to what this row used to claim.
    //
    // The rebuild does evaluate at the leaf's midpoint, where the gap is
    // its nominal 0.4. But the two cells it searches are cells of the
    // CARRIER WINDOW, and a window is derived from a boundary enclosure
    // taken over the whole parameter box: it is a superset of the face
    // by about the box's own width. So a station can sit that far
    // outside the face it belongs to, and the witness distance can
    // undershoot the midpoint gap by the same order. Measured: 0.4 −
    // 3.125e-8 at ε = 1e-6, where the box is ε/32 = 3.125e-8 wide.
    //
    // The slack is therefore expressed in the BOX's width and not as an
    // absolute constant. The old `1e-9` held only because the box is
    // ε-relative and ε is usually 1e-9 or finer; at the 1e-6 row of the
    // matrix it reported a real property of the window superset as a
    // defect (found by an eps=1e-6 pin, 2026-09-03).
    let slack = 4.0 * half();
    assert!(
        d >= 0.4 - slack,
        "and no closer than the midpoint gap allows, up to the window superset's own \
         widening ({slack}): {d}"
    );
    assert!(report.receipt().holds());
}

// ---------------------------------------------------------- refusals

/// A name that does not resolve to a face of the selected body refuses
/// typed rather than silently dropping it.
#[test]
fn a_selection_that_is_not_a_face_refuses_naming_itself() {
    let (doc, _minted, at) = hexagon();
    let sel = Selection {
        at,
        body: 0,
        faces: FaceScope::Named(vec![fixture::ename(at, fixture::wall(&doc, at, 0))]),
    };
    let whole = Selection::body_of(at);
    let report = crate::fixture::dials_clearance(
        &doc,
        &box_of(&doc, "place"),
        &sel,
        &whole,
        editor_core::clearance::ClearanceBound::at_least(0.1),
        Tol::witness(),
    );
    match report.verdict() {
        ClearanceVerdict::Refused(ClearanceRefusal::Selection(_)) => {}
        other => panic!("expected a selection refusal, got {other:?}"),
    }
}

/// A node the document does not carry has no faces, and the engine says
/// so rather than answering about nothing.
#[test]
fn a_node_that_does_not_exist_refuses_at_the_selection() {
    let (doc, _minted, _at) = hexagon();
    let sel = Selection::body_of(RecipeNodeId::new(0, 9999));
    let report = crate::fixture::dials_clearance(
        &doc,
        &box_of(&doc, "place"),
        &sel,
        &sel,
        editor_core::clearance::ClearanceBound::at_least(0.1),
        Tol::witness(),
    );
    match report.verdict() {
        ClearanceVerdict::Refused(ClearanceRefusal::Selection(_)) => {}
        other => panic!("expected a selection refusal, got {other:?}"),
    }
}

// -------------------------------------------------------- determinism

/// D9 across repeats: the same question over the same document answers
/// the same bits, on a run of several thousand cell pairs.
#[test]
fn the_answer_is_deterministic_across_repeats() {
    let (tube, tube_minted, _tube_at) = tube();
    let (fa, fb) = tube_walls(&tube, tube_minted);
    let (doc, minted, _at) = dumbbell();
    let (wa, wb) = neck_walls(&doc, minted, minted);
    let leaf = box_of(&doc, "place");
    // The stable answer is the claim, and the run that has to be stable
    // is the EXPENSIVE one: thousands of cell pairs classified in a
    // level-synchronous order that must not drift. A bound at or under
    // the walls' 0.5 gap is answered at the root, off the walls' depths,
    // so the run is a bound in the band past it, refined until 4,096
    // pairs are spent.
    let deep = |tube: &ProfileDoc| {
        clearance_at_dials(
            tube,
            &leaf,
            &fa,
            &fb,
            &query(
                in_band_past_the_gap(),
                ClearanceConfig {
                    budgets: Budgets {
                        max_cell_pairs: 4096,
                        ..ClearanceConfig::default().budgets
                    },
                    ..ClearanceConfig::default()
                },
            ),
        )
    };
    let first = deep(&tube);
    let r = first.receipt();
    assert!(
        matches!(
            first.verdict(),
            ClearanceVerdict::Refused(ClearanceRefusal::Engine {
                refusal: EngineRefusal::Budget {
                    stop: CellBudget::Pairs { .. },
                    ..
                },
                ..
            })
        ),
        "a bound in the band past the gap is refined to the budget: {}",
        first.serialize()
    );
    assert!(
        r.splits > 1_000,
        "the determinism row runs over thousands of cell pairs: {r:?}"
    );
    for _ in 0..3 {
        assert_eq!(deep(&tube).serialize(), first.serialize());
    }
    // And a violated run is stable too, witness and all — the goldening
    // form carries the witness's points and chart, so a drift in WHERE
    // the witness sits is visible here rather than silent.
    let violated = clearance(&doc, &leaf, &wa, &wb, 0.6, Tol::witness());
    assert_eq!(violated.verdict().label(), "Violated");
    for _ in 0..3 {
        assert_eq!(
            clearance(&doc, &leaf, &wa, &wb, 0.6, Tol::witness()).serialize(),
            violated.serialize()
        );
    }
}

// ----------------------------------------------------- the accelerator

/// An oracle that certifies one axis' monotonicity — the SEAM's test
/// implementor, standing in for the tangent seed door until it lands.
///
/// The claim is honest for [`facing_blocks`]: the two blocks' facing
/// walls stand exactly `gap` apart, so the separation is strictly
/// increasing in that parameter and its minimum over the leaf is at the
/// axis' lower end.
struct GapIncreasing(editor_core::VarId);

impl GapIncreasing {
    /// The oracle over `doc`'s `gap`.
    fn of(doc: &ProfileDoc) -> Self {
        Self(doc.var_named("gap").expect("the fixture declares gap"))
    }
}

impl MonotoneOracle for GapIncreasing {
    fn monotone_in(&self, param: editor_core::VarId) -> Option<Sign> {
        (param == self.0).then_some(Sign::Positive)
    }
}

fn gap_run(
    doc: &ProfileDoc,
    sa: &Selection,
    sb: &Selection,
    c: f64,
    pruning: Pruning,
    oracle: &dyn MonotoneOracle,
) -> ClearanceReport {
    let q = ClearanceQuery {
        stop: crate::fixture::no_stop(),
        bound: ClearanceBound::at_least(c),
        tol: Tol::witness(),
        config: ClearanceConfig {
            pruning,
            budgets: Budgets {
                max_cell_pairs: 4_096,
                ..ClearanceConfig::default().budgets
            },
        },
        oracle,
        resolver: None,
        symbolic: editor_core::drive::SymbolicDials::default(),
    };
    clearance_at_dials(doc, &box_of(doc, "gap"), sa, sb, &q)
}

/// **The accelerator is removable**: on the bounds the engine answers
/// definitely, the verdict is the same with the pruning off.
#[test]
fn pruning_does_not_change_a_definite_verdict() {
    let (doc, a, b) = facing_blocks(0.4);
    let (sa, sb) = (Selection::body_of(a), Selection::body_of(b));
    for (c, expected) in [(0.3, "Holds"), (0.5, "Violated")] {
        let off = gap_run(&doc, &sa, &sb, c, Pruning::Off, &NoTangents);
        let on = gap_run(&doc, &sa, &sb, c, Pruning::Facets, &GapIncreasing::of(&doc));
        assert_eq!(off.verdict().label(), expected, "{}", off.serialize());
        assert_eq!(on.verdict().label(), expected, "{}", on.serialize());
        assert_eq!(off.verdict().holds(), on.verdict().holds());
    }
}

/// **The pruning fires, and what it does is exactly what it says**: a
/// run with the accelerator over the box equals, bit for bit, a run
/// WITHOUT it over the facet the oracle names.
///
/// That equality is the whole content of the mechanism, and it is
/// checkable without a box wide enough for the saving to show (the
/// module header states why there is none).
#[test]
fn pruning_restricts_the_box_to_the_facet_it_names() {
    let (doc, a, b) = facing_blocks(0.4);
    let (sa, sb) = (Selection::body_of(a), Selection::body_of(b));
    let mut facet_axes = BTreeMap::new();
    facet_axes.insert(
        doc.var_named("gap").expect("declared"),
        BoxAxis::Varying {
            lo: -half(),
            hi: -half(),
        },
    );
    let facet = ParamBox::from_axes(facet_axes);
    let q = |pruning, oracle: &'static dyn MonotoneOracle| ClearanceQuery {
        stop: crate::fixture::no_stop(),
        bound: ClearanceBound::at_least(0.5),
        tol: Tol::witness(),
        config: ClearanceConfig {
            pruning,
            budgets: Budgets {
                max_cell_pairs: 4_096,
                ..ClearanceConfig::default().budgets
            },
        },
        oracle,
        resolver: None,
        symbolic: editor_core::drive::SymbolicDials::default(),
    };
    let on = clearance_at_dials(
        &doc,
        &box_of(&doc, "gap"),
        &sa,
        &sb,
        &q(
            Pruning::Facets,
            Box::leak(Box::new(GapIncreasing::of(&doc))),
        ),
    );
    let at_facet = clearance_at_dials(&doc, &facet, &sa, &sb, &q(Pruning::Off, &NoTangents));
    assert_eq!(
        on.serialize(),
        at_facet.serialize(),
        "the accelerator did not restrict the box to the facet its oracle named"
    );
}

/// **E9 live**: an oracle that certifies nothing forfeits exactly the
/// pruning. `Pruning::Facets` with [`NoTangents`] is `Pruning::Off`,
/// bit for bit — which is what "a degraded tangent forfeits the pruning
/// and NOTHING else" means at this seam.
#[test]
fn a_degraded_tangent_forfeits_the_pruning_and_nothing_else() {
    let (doc, a, b) = facing_blocks(0.4);
    let (sa, sb) = (Selection::body_of(a), Selection::body_of(b));
    assert_eq!(
        gap_run(&doc, &sa, &sb, 0.4, Pruning::Facets, &NoTangents).serialize(),
        gap_run(&doc, &sa, &sb, 0.4, Pruning::Off, &NoTangents).serialize()
    );
}

// -------------------------------------------------- the driver's leaf

/// The engine runs INSIDE a leaf the driver actually certified, and the
/// fold carries the drive's own accounting through unaltered — the
/// honest denominator for every sentence a report writes about the
/// answer.
#[test]
fn a_driver_certified_leaf_carries_the_certificate() {
    let (doc, minted, _at) = dumbbell();
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let verdict = drive(
        &doc,
        &analyzed,
        &DriveConfig::default(),
        &editor_core::Stop::default(),
        Tol::witness(),
    )
    .expect("the dumbbell builds at its nominal");
    assert!(
        !verdict.certified().is_empty(),
        "the driver certifies this box: {}",
        verdict.serialize()
    );
    let (wa, wb) = neck_walls(&doc, minted, minted);
    let fold = clearance_over_at_dials(
        &doc,
        &analyzed,
        &verdict,
        &wa,
        &wb,
        &ClearanceQuery::at_dials(
            ClearanceBound::at_least(0.2),
            crate::fixture::no_stop(),
            Tol::witness(),
        ),
    );
    assert_eq!(fold.verdict, ClearanceVerdict::Holds);
    assert!(fold.receipt.holds(), "{:?}", fold.receipt);
    assert_eq!(fold.leaves.len(), verdict.certified().len());
    assert!(
        fold.leaves
            .iter()
            .all(|l| l.verdict == ClearanceVerdict::Holds),
        "every leaf's own answer is kept, and every one of them holds"
    );
    assert_eq!(&fold.drive_accounting, verdict.accounting());
    // The certified mass is priced by what THIS question said about it:
    // every leaf held, so it all lands in the holds column and the
    // unresolved share is the drive's own.
    let holds = fold.mass.holds.clone().expect("the box prices");
    let certified = verdict
        .accounting()
        .certified
        .clone()
        .expect("the drive prices it too");
    assert!(
        (holds - certified).abs() <= 1e-12,
        "the holds column is the drive's certified mass: {holds} vs {certified}"
    );
    assert!(fold.mass.violated.clone().expect("prices") == 0.0);
    assert!(fold.mass.refused.is_empty());
}

/// **A leaf is replayed on the lane the drive certified it on.** The
/// two-hole plate at `1e4·ε` of its real study certifies in one leaf
/// only with the symbolic rules on (`m10_10_the_plate_needs_no_door`),
/// so its replay at the pair with every rule off
/// ([`SymbolicDials::rules_off`](editor_core::drive::SymbolicDials::rules_off)) is not the build the leaf's
/// verdict is about. The fold over that leaf answers the holes'
/// clearance, and so does the per-leaf door asked at the drive's tier;
/// the same leaf replayed with the rules off does not hold.
#[test]
fn the_fold_replays_a_leaf_on_the_drives_own_lane() {
    let tol = Tol::witness();
    let s = 1.0e4 * tol.eps();
    let plate = crate::m10_7_plate::plate_with_holes(5.0e-5 * s, 1.0e-5 * s, tol);
    let analyzed = analyzed_box(&plate.doc, &AnalysisPolicy::default());
    let verdict = drive(
        &plate.doc,
        &analyzed,
        &DriveConfig {
            max_depth: 0,
            max_leaves: 1,
            ..DriveConfig::default()
        },
        &editor_core::Stop::default(),
        tol,
    )
    .expect("the plate builds at its nominal");
    let [leaf] = verdict.certified() else {
        panic!(
            "the tier certifies the whole box in one leaf: {}",
            verdict.serialize()
        );
    };
    let [a, b] = plate.holes.map(Selection::body_of);
    let query = ClearanceQuery::at_dials(
        ClearanceBound::at_least(0.3e-3),
        crate::fixture::no_stop(),
        tol,
    );
    let fold = clearance_over_at_dials(&plate.doc, &analyzed, &verdict, &a, &b, &query);
    assert_eq!(
        fold.verdict,
        ClearanceVerdict::Holds,
        "the holes clear 0.3 mm over the leaf, read on its own lane"
    );
    let rules_off = clearance_at_dials(
        &plate.doc,
        &leaf.box_,
        &a,
        &b,
        &ClearanceQuery::at_dials(
            ClearanceBound::at_least(0.3e-3),
            crate::fixture::no_stop(),
            tol,
        )
        .certified_at(editor_core::drive::SymbolicDials::rules_off()),
    );
    assert_eq!(
        *clearance_at_dials(
            &plate.doc,
            &leaf.box_,
            &a,
            &b,
            &query.certified_at(verdict.symbolic())
        )
        .verdict(),
        ClearanceVerdict::Holds,
        "the per-leaf door at the drive's tier answers as the fold does"
    );
    assert_ne!(
        *rules_off.verdict(),
        ClearanceVerdict::Holds,
        "a symbolic-tier leaf replayed with the rules off is not the build it certified"
    );
    // The same fold under a canceled stop refuses as canceled, and
    // prices no leaf: the cancel stopped it before its one leaf's answer.
    let cancel = editor_core::CancelToken::new();
    cancel.cancel();
    let canceled = editor_core::Stop::canceled_by(&cancel);
    let stopped = clearance_over_at_dials(
        &plate.doc,
        &analyzed,
        &verdict,
        &a,
        &b,
        &ClearanceQuery::at_dials(ClearanceBound::at_least(0.3e-3), &canceled, tol),
    );
    assert_eq!(
        stopped.verdict,
        ClearanceVerdict::Refused(ClearanceRefusal::Stopped(editor_core::Stopped::Canceled)),
        "a canceled fold refuses as canceled"
    );
    assert!(stopped.leaves.is_empty(), "and answers no leaf");
}

// --------------------------------------------------- the honest limit

/// **The measured cost curve, executed rather than described.**
///
/// The shape is U-shaped in the bound, and neither half of it is the
/// "logarithmic depth, exponential cost" sentence an earlier draft of
/// this unit carried:
///
/// - **A violated bound is CHEAP and flat.** The sweep stops at the
///   first verified witness and the exhibit arm finds one at the root,
///   so every bound the geometry breaks costs a handful of cell pairs
///   whether it is broken by a millimetre or by a metre.
/// - **A held bound is cheap where the tree, the faces' depths or a
///   support can separate the pair at its root** — the tube's coaxial
///   walls below are 0.5 m apart, their depths about the axis say so,
///   and a bound at or under that holds in one cell.
/// - **The frontier between them is what no budget settles**: a bound
///   in the band past the pair's own separation leaves cell pairs whose
///   enclosures reach past it by less than the band at every depth, and
///   those refuse. A bound at the separation itself holds
///   (DESIGN `[verdicts.bound]`).
///
/// No row here shows the engine's limit on a bound that is true with
/// room: every such bound on these fixtures is answered at the root,
/// and the frontier below is a bound in the band past the separation
/// (`work/embed/nested-tori-a-thin-gap-apart-spend-the-pair-budget-on-box-distance.md`
/// says what fixture would show one).
///
/// Nothing here is a baseline to preserve: the counts are a fact about
/// these fixtures. What is asserted is the shape — and each assertion
/// can go red on the claim above it, which the previous row's
/// `cells == previous.max(cells)` could not.
#[test]
fn the_cost_curve_is_measured_at_both_ends() {
    let (doc, minted, _at) = dumbbell();
    let (wa, wb) = neck_walls(&doc, minted, minted);
    let leaf = box_of(&doc, "place");
    let mut violated_cells = Vec::new();
    for c in [0.9, 0.8, 0.7, 0.6, 0.5, 0.41] {
        let report = clearance(&doc, &leaf, &wa, &wb, c, Tol::witness());
        let r = report.receipt();
        assert!(r.holds(), "{r:?}");
        assert_eq!(
            report.verdict().holds(),
            Some(false),
            "the neck's 0.4 gap breaks every bound in this row: c = {c}, {}",
            report.serialize()
        );
        let cells = r.discharged + r.violated + r.refused;
        println!(
            "[limit] violated at c = {c}: cells = {cells}, splits = {}, abandoned = {}",
            r.splits, r.abandoned
        );
        violated_cells.push(cells);
    }
    // Flat AND cheap: the slack between the bound and the 0.4 gap spans
    // more than a factor of fifty across that row, and the cost does
    // not move with it.
    assert!(
        violated_cells.iter().all(|&n| n <= 8),
        "a witnessed violation costs a handful of cells at any slack: {violated_cells:?}"
    );

    // The second regime: a bound that HOLDS. The tube's coaxial walls
    // are 0.5 m apart, which no box and no support along a direction
    // shows at the root and the walls' depths about their axis do.
    let (tube, minted, _at) = tube();
    let (fa, fb) = tube_walls(&tube, minted);
    let leaf = box_of(&doc, "place");
    let held = clearance(&tube, &leaf, &fa, &fb, 0.2, Tol::witness());
    let hr = held.receipt();
    assert_eq!(
        held.verdict(),
        &ClearanceVerdict::Holds,
        "{}",
        held.serialize()
    );
    assert!(hr.holds());
    let held_cells = hr.discharged + hr.violated + hr.refused;
    println!(
        "[limit] held at the root at c = 0.2: cells = {held_cells}, splits = {}, widths = {:?}",
        hr.splits,
        held.widths()
    );
    assert!(
        held_cells <= 8,
        "a bound the walls' depths clear costs a handful of cells, as a witnessed one does: \
         {held_cells} against {violated_cells:?}"
    );
    // And it is flat in the slack too, down to a bound at the gap itself,
    // past any the band could put in doubt.
    let near = clearance(&tube, &leaf, &fa, &fb, 0.5, Tol::witness());
    assert_eq!(
        (near.verdict(), near.receipt().splits),
        (&ClearanceVerdict::Holds, 0),
        "{}",
        near.serialize()
    );

    // The third regime, and the one no budget settles: a bound in the
    // band past the walls' own separation. The cell pairs at the closest
    // approach reach past it by less than the band at EVERY depth, so it
    // spends the whole dial and refuses, priced.
    let frontier = clearance(
        &tube,
        &leaf,
        &fa,
        &fb,
        in_band_past_the_gap(),
        Tol::witness(),
    );
    let fr = frontier.receipt();
    assert!(fr.holds());
    match frontier.verdict() {
        ClearanceVerdict::Refused(ClearanceRefusal::Engine {
            refusal: EngineRefusal::Budget { .. },
            ..
        }) => {}
        other => panic!("expected the frontier to exhaust its budget, got {other:?}"),
    }
    let frontier_cells = fr.discharged + fr.violated + fr.refused;
    println!(
        "[limit] the frontier in the band past c = 0.5: cells = {frontier_cells}, splits = {}, widths = {:?}",
        fr.splits,
        frontier.widths()
    );
    assert!(
        frontier_cells > 100 * held_cells,
        "the frontier costs orders more than either resolvable end: {frontier_cells} \
         against {held_cells}"
    );
    let w = frontier.widths();
    let (widest, narrowest) = (w.widest.unwrap_or(0.0), w.narrowest.unwrap_or(0.0));
    assert!(
        narrowest * 4.0 < widest,
        "and it discharges across a range of cell sizes rather than at one: {w:?}"
    );
}

/// **What the receipt says when the sweep stops early**, which is the
/// one place the identity's SHAPE is visible: a verified violation
/// leaves a frontier unexamined, and those cell pairs are `abandoned` —
/// never folded into `refused`, which would claim they were tried.
#[test]
fn early_exit_accounts_for_what_it_did_not_examine() {
    let (doc, minted, _at) = dumbbell();
    let sel = Selection::body_of(minted);
    let report = clearance(
        &doc,
        &box_of(&doc, "place"),
        &sel,
        &sel,
        0.6,
        Tol::witness(),
    );
    let r = report.receipt();
    assert_eq!(report.verdict().label(), "Violated");
    assert!(
        r.holds(),
        "the identity holds with the abandoned column: {r:?}"
    );
    assert!(
        r.abandoned > 0,
        "a whole-body query stops with candidates still unexamined: {r:?}"
    );
    assert_eq!(
        r.discharged + r.violated + r.refused + r.abandoned,
        r.splits + r.candidates,
        "spelled out: the four buckets cover the forest's leaves"
    );
    // A query that runs to completion abandons nothing: the two neck
    // walls, which do not meet.
    let (wa, wb) = neck_walls(&doc, minted, minted);
    let held = clearance(&doc, &box_of(&doc, "place"), &wa, &wb, 0.2, Tol::witness());
    assert_eq!(held.verdict(), &ClearanceVerdict::Holds);
    assert_eq!(held.receipt().abandoned, 0, "{:?}", held.receipt());
}

/// **The doors that refuse before any subdivision**: a bound that is
/// not a distance, and a scope that names nothing. Both used to burn a
/// whole budget and come back `Budget`, which is the wrong name for
/// either.
#[test]
fn the_query_door_refuses_a_bound_that_is_not_a_distance() {
    let (doc, minted, _at) = dumbbell();
    let sel = Selection::body_of(minted);
    let leaf = box_of(&doc, "place");
    // A bound that is no number at all is no literal a document holds:
    // the formula refuses it before any assertion is authored.
    for c in [f64::NAN, f64::INFINITY] {
        assert!(
            editor_core::Formula::literal(c, editor_core::Dimension::Length).is_err(),
            "c = {c} is refused as a literal"
        );
    }
    // A negative one is a length the document holds and the assertion
    // refuses as no distance, before any cell pair is read.
    let report = clearance(&doc, &leaf, &sel, &sel, -1.0, Tol::witness());
    match report.verdict() {
        ClearanceVerdict::Refused(ClearanceRefusal::NotADistance { .. }) => {}
        other => panic!("expected NotADistance for c = -1, got {other:?}"),
    }
    assert_eq!(report.receipt(), CellReceipt::default());
    let empty = Selection {
        at: minted,
        body: 0,
        faces: FaceScope::Named(Vec::new()),
    };
    match crate::fixture::dials_clearance(
        &doc,
        &leaf,
        &empty,
        &sel,
        editor_core::clearance::ClearanceBound::at_least(0.2),
        Tol::witness(),
    )
    .verdict()
    {
        ClearanceVerdict::Refused(ClearanceRefusal::Engine {
            refusal: EngineRefusal::EmptyScope { side: Which::First },
            ..
        }) => {}
        other => panic!("expected EmptyScope, got {other:?}"),
    }
}

/// **A loft's walls have windows.** Each wall is bounded by its chart's
/// own isos, so it is the whole patch and the engine answers about it:
/// the loft's boundary is injective — its faces are apart wherever they
/// do not meet, and certified where they do.
/// A NURBS face that is not its whole patch has a window too, its knot
/// domain (`topo/tests/clearance_windows_on_a_spline_chart.rs`).
#[test]
fn a_lofts_walls_have_windows_and_its_boundary_is_injective() {
    let mut r = Recorder::new();
    declare(&mut r, "place", 0.0);
    let mut profiles = Vec::new();
    for (z, scale) in [(0.0, 1.0), (1.0, 1.6), (2.0, 1.0)] {
        let profile = r.insert(Node::Profile(fixture::desc(vec![vec![
            (0.0, 0.0),
            (2.0 * scale, 0.0),
            (2.0 * scale, 1.0 * scale),
            (0.0, 1.0 * scale),
        ]])));
        profiles.push((profile, z));
    }
    let (first, _) = profiles[0];
    let loft = r.insert(Node::Loft {
        first: first.into(),
        then: profiles[1..]
            .iter()
            .map(|&(profile, z)| editor_core::LoftSection {
                id: None,
                profile: profile.into(),
                station: vec![editor_core::StationMove::Slide {
                    along: editor_core::Axis3::Z,
                    by: len(z),
                }],
            })
            .collect(),
        points: Default::default(),
        matching: editor_core::LoftMatch::InOrder,
        v_degree: Formula::count(2),
        first_id: None,
    });
    let doc = r.doc;
    let sel = Selection::body_of(loft);
    let report = clearance_at_dials(
        &doc,
        &box_of(&doc, "place"),
        &sel,
        &sel,
        &ClearanceQuery::strictly_positive(crate::fixture::no_stop(), Tol::witness()),
    );
    assert_eq!(
        report.verdict(),
        &ClearanceVerdict::Holds,
        "the loft's boundary is injective: {}",
        report.serialize()
    );
}

/// **A band is one subdivision** (the fused sweep). The tube's walls
/// are 0.5 apart, and the walk's radial reading (`topo::clearance`'s
/// depths about a curved carrier's locus) reads two coaxial
/// walls' gap exactly at the root, so a bound the gap keeps is answered
/// there. The two bounds here are each passed by less than the
/// escalation band: `≤ 0.5 − escalate/4`, and `≥` a bound that varies
/// over the run up to `0.5 + escalate/2` (a lower bound that starts at or
/// under the upper, so the band is not empty). Each is undecided at every
/// cell pair until a split would cut a cell a seventh time,
/// where each refuses. Asked as one
/// band, the sweep splits as often as either bound alone, not as often
/// as both together.
#[test]
fn a_band_costs_the_larger_of_its_bounds_not_their_sum() {
    let (doc, minted, _) = tube();
    let (outer, inner) = tube_walls(&doc, minted);
    let leaf = box_of(&doc, "place");
    let run = |bound: ClearanceBound| {
        clearance_at_dials(
            &doc,
            &leaf,
            &outer,
            &inner,
            &ClearanceQuery {
                config: ClearanceConfig {
                    budgets: Budgets {
                        max_cell_depth: 6,
                        ..ClearanceConfig::default().budgets
                    },
                    ..ClearanceConfig::default()
                },
                ..ClearanceQuery::at_dials(bound, crate::fixture::no_stop(), Tol::witness())
            },
        )
    };
    let at = |c: f64| geom_core::Interval::from_bounds(c, c);
    let step = geom_core::Band::linear(Tol::witness())
        .expect("the witness tolerance forms a band")
        .escalate();
    let lo = geom_core::Interval::from_bounds(0.45, 0.5 + 0.5 * step);
    let hi = 0.5 - 0.25 * step;
    let lower = run(ClearanceBound::AtLeast(lo));
    let upper = run(ClearanceBound::AtMost(at(hi)));
    let band = run(ClearanceBound::Within { lo, hi: at(hi) });
    for (what, report) in [("lower", &lower), ("upper", &upper), ("band", &band)] {
        assert!(
            matches!(
                report.verdict(),
                ClearanceVerdict::Refused(ClearanceRefusal::Engine {
                    refusal: EngineRefusal::Budget {
                        stop: CellBudget::Depth { .. },
                        ..
                    },
                    ..
                })
            ),
            "the {what} bound runs out of depth: {}",
            report.render()
        );
    }
    let splits = |r: &ClearanceReport| r.receipt().splits;
    assert!(
        splits(&lower) > 0 && splits(&upper) > 0,
        "the fixture's point: each bound costs splits of its own ({} and {})",
        splits(&lower),
        splits(&upper)
    );
    assert_eq!(
        splits(&band),
        splits(&lower).max(splits(&upper)),
        "a band splits as its costlier bound does: lower {}, upper {}, band {}",
        splits(&lower),
        splits(&upper),
        splits(&band)
    );
}

/// **A band whose upper bound answers at the root splits as its lower
/// bound alone**: the pose main asked of the tube before the claims' door
/// (a lower bound in the band past the 0.5 gap, `>= 0.5 + escalate/2`,
/// and an upper bound the gap keeps, `<= 0.5 + 3*escalate/4`), asked of
/// this door. The lower bound and the band run out of depth, the upper
/// bound is proved at the root with no split, and the band splits as
/// often as its lower bound alone.
#[test]
fn a_band_whose_upper_bound_answers_at_the_root_splits_as_its_lower_alone() {
    let (doc, minted, _) = tube();
    let (outer, inner) = tube_walls(&doc, minted);
    let leaf = box_of(&doc, "place");
    let run = |bound: ClearanceBound| {
        clearance_at_dials(
            &doc,
            &leaf,
            &outer,
            &inner,
            &ClearanceQuery {
                config: ClearanceConfig {
                    budgets: Budgets {
                        max_cell_depth: 6,
                        ..ClearanceConfig::default().budgets
                    },
                    ..ClearanceConfig::default()
                },
                ..ClearanceQuery::at_dials(bound, crate::fixture::no_stop(), Tol::witness())
            },
        )
    };
    let at = |c: f64| geom_core::Interval::from_bounds(c, c);
    let step = geom_core::Band::linear(Tol::witness())
        .expect("the witness tolerance forms a band")
        .escalate();
    let (lo, hi) = (0.5 + 0.5 * step, 0.5 + 0.75 * step);
    let lower = run(ClearanceBound::AtLeast(at(lo)));
    let upper = run(ClearanceBound::AtMost(at(hi)));
    let band = run(ClearanceBound::Within {
        lo: at(lo),
        hi: at(hi),
    });
    for (what, report) in [("lower", &lower), ("band", &band)] {
        assert!(
            matches!(
                report.verdict(),
                ClearanceVerdict::Refused(ClearanceRefusal::Engine {
                    refusal: EngineRefusal::Budget {
                        stop: CellBudget::Depth { .. },
                        ..
                    },
                    ..
                })
            ),
            "the {what} bound runs out of depth: {}",
            report.render()
        );
    }
    assert!(
        matches!(upper.verdict(), ClearanceVerdict::Within(_)),
        "the pair at the gap proves the upper bound: {}",
        upper.render()
    );
    let splits = |r: &ClearanceReport| r.receipt().splits;
    assert!(
        splits(&lower) > 0,
        "the fixture's point: the lower bound costs splits ({})",
        splits(&lower)
    );
    assert_eq!(
        splits(&upper),
        0,
        "the upper bound is answered at the root: {}",
        upper.render()
    );
    assert_eq!(
        splits(&band),
        splits(&lower),
        "a band splits as its lower bound alone: lower {}, band {}",
        splits(&lower),
        splits(&band)
    );
}
