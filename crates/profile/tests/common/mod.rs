//! Shared fixtures and helpers for the profile integration suites.
//!
//! Fixtures are built at `f64` and lifted to other scalars via
//! [`lift`]; geometry that must sit at an ε-relative margin takes the
//! run's ε explicitly so the multi-ε CI rows genuinely re-exercise the
//! bands. The run tolerance comes from `Tol::witness().get()` — one read
//! per test process, and the crate's suites all run inside the one
//! aggregated `all` binary, so the geom-core global-state discipline is
//! satisfied by a single process-wide read.
#![allow(dead_code)] // one instance per binary; no single consumer uses all of it
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

pub mod plane_differential;

use geom_core::Tol;
use geom_core::{Arc2, Point2, Real};
use profile::RawLoop;
use profile::{
    ArcData, ArcSweep, Center, ClosedLoop, ConstructedLoop, CornerReason, CornerRefusal, End,
    FilletLeg, FilletLegCarrier, LegFit, Open, OverrunLegs, PathError, Profile, ProfileLoop,
    Segment, SketchPlane, Start, Target, start, test_support::bulge_loop,
};

/// The quarter tangent `tan(Δθ/4)` a stored segment's sweep reads as —
/// zero for a line: the bulge the segment would be written with. It is
/// DERIVED from the stored sweep, so it rounds away from an authored
/// bulge (`1` comes back `0.9999999999999999`); a comparison of stored
/// bits belongs on [`segment_bits`].
pub fn quarter_tan(segment: &Segment<f64>) -> f64 {
    match segment {
        Segment::Line => 0.0,
        Segment::Arc(arc) => arc.quarter_tan(),
        &profile::Segment::Ellipse(_) => profile::test_support::no_ellipse_arc(),
    }
}

/// Every stored field of a segment, spelled bit for bit: the kind, and
/// an arc's centre, radius and sweep.
pub fn segment_bits<T: Real>(segment: &Segment<T>) -> String {
    format!("{segment:?}")
}

/// **The one accessor**: a refusal's corner entries, in the order the
/// kernel reported them (nearest the bracketing anchors first), or the
/// EMPTY SLICE for a refusal that is not the envelope.
///
/// Total on purpose, so the searching helpers below and the sweep rows
/// that ask "did some corner refuse this way" can call it on an
/// arbitrary refusal. A row that needs the SHAPE asserts it — the
/// length, and which corner each entry names — and every such
/// assertion carries the refusal in its message, so an empty slice
/// reads as the wrong refusal rather than as a silent zero.
pub fn corners<T: Real>(err: &PathError<T>) -> &[CornerRefusal<T>] {
    match err.refusal() {
        PathError::NoCornerOfPair { corners, .. } => corners,
        _ => &[],
    }
}

/// **The largest radius a near-half-turn refusal names**, where the
/// refusal has such an entry (`CornerReason::NearHalfTurn`): `Some(None)`
/// where it names none.
pub fn half_turn_radius<T: Real>(err: &PathError<T>) -> Option<Option<f64>> {
    corners(err).iter().find_map(|c| match &c.reason {
        CornerReason::NearHalfTurn { radius, .. } => Some(radius.as_ref().map(|named| {
            let (profile::HalfTurnRadius::LargestThatFits(told)
            | profile::HalfTurnRadius::AtMost(told)) = named;
            // The number the sentence prints, as a person types it back.
            let shown = geom_core::Tell::told_in(told, geom_core::Notation::CANONICAL).to_string();
            shown
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<f64>().ok())
                .unwrap_or_else(|| panic!("a number in metres: {shown}"))
        })),
        _ => None,
    })
}

/// **What the half-turn class takes from grid A at this ε row**:
/// `(incoming, outgoing, refusals)`, its anchor-fit entries by side and
/// the authorings that built and now refuse. At the least ε a fillet
/// within about 33° of a half turn refuses `NearHalfTurn`
/// (`profile::Gate::FilletHalfTurn`); at the wider rows the run's rounding reach
/// covers every grid-A corner. Pinned per row, measured on the commit
/// that adds the class.
pub fn grid_a_half_turn() -> (usize, usize, usize) {
    match test_utils::eps_row(tol().eps()).as_str() {
        "least" => (HALF_TURN_IN, HALF_TURN_OUT, HALF_TURN_REFUSALS),
        _ => (0, 0, 0),
    }
}

/// Grid A's anchor-fit entries the half-turn class takes at the least ε, on
/// the incoming and the outgoing leg, and the authorings it newly
/// refuses ([`grid_a_half_turn`]).
const HALF_TURN_IN: usize = 69;
const HALF_TURN_OUT: usize = 93;
const HALF_TURN_REFUSALS: usize = 75;

/// **A request followed through the half-turn class**: the request at
/// radius `r`; where its fillet turns so nearly a half turn that the
/// run's rounding reach does not place it (`CornerReason::NearHalfTurn`:
/// at the least ε, within about 33° of a half turn), the refusal's two
/// levers in turn: the largest radius it names, which the decided-tangent
/// arm builds where the legs hold it, then a radius well below, `r`
/// halved until the fillet turns clear of the half turn.
pub fn through_the_half_turn<B>(
    r: f64,
    mut build: impl FnMut(f64) -> Result<B, PathError<f64>>,
) -> Result<B, PathError<f64>> {
    let first = build(r);
    let Err(e) = &first else { return first };
    let Some(largest) = half_turn_radius(e) else {
        return first;
    };
    if let Some(largest) = largest
        && let Ok(built) = build(largest)
    {
        return Ok(built);
    }
    let mut below = 0.5 * r;
    for _ in 0..8 {
        match build(below) {
            Err(e) if half_turn_radius(&e).is_some() => below *= 0.5,
            built => return built,
        }
    }
    build(below)
}

/// **A radius just under an existence bound**, `0.99·bound`, followed
/// through the half-turn class ([`through_the_half_turn`]).
pub fn below_the_bound<B>(
    bound: f64,
    build: impl FnMut(f64) -> Result<B, PathError<f64>>,
) -> Result<B, PathError<f64>> {
    through_the_half_turn(0.99 * bound, build)
}

/// **Which corners the refusal is about, exactly.**
///
/// Asserts the envelope's LENGTH and each entry's point, in the order
/// reported. A row whose subject is attribution — which corner refused,
/// and whether the other one is listed beside it — has to say both: an
/// existential "some entry refused this way" passes on an envelope that
/// names the wrong corner, which is the defect the envelope exists to
/// remove.
#[track_caller]
pub fn assert_corners(err: &PathError<f64>, want: &[(f64, f64)], what: &str) {
    let got: Vec<(f64, f64)> = corners(err).iter().map(|c| (c.at.x, c.at.y)).collect();
    assert_eq!(
        got.len(),
        want.len(),
        "{what}: the envelope lists {got:?}, not {want:?} — refusal {err:?}"
    );
    for (i, (g, w)) in got.iter().zip(want).enumerate() {
        let off = (g.0 - w.0).hypot(g.1 - w.1);
        let scale = w.0.hypot(w.1).max(1.0);
        assert!(
            off <= 1e-9 * scale,
            "{what}: entry {i} names {g:?}, not {w:?} (off by {off}) — refusal {err:?}"
        );
    }
}

/// Whether ANY entry of the envelope refused for the named shape.
pub fn any_reason<T: Real>(err: &PathError<T>, pred: impl Fn(&CornerReason) -> bool) -> bool {
    corners(err).iter().any(|c| pred(&c.reason))
}

pub use geom_core::test_support::told;

/// One leg of an anchor-fit entry as the numbers its payload was built
/// from ([`told`]).
#[derive(Clone, Debug, PartialEq)]
pub struct LegNumbers {
    pub carrier: FilletLegCarrier,
    pub setback: f64,
    pub available: f64,
}

impl From<&LegFit> for LegNumbers {
    fn from(leg: &LegFit) -> Self {
        Self {
            carrier: leg.carrier.clone(),
            setback: told(&leg.setback),
            available: told(&leg.available),
        }
    }
}

/// A radius lever as the numbers it was built from: the largest radius
/// that fits, and the far edge of the radii that end at the anchor.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeverNumbers {
    pub boundary: f64,
    pub exact_fit_edge: f64,
}

impl From<&geom_core::Told> for LeverNumbers {
    fn from(lever: &geom_core::Told) -> Self {
        Self {
            boundary: told(lever),
            exact_fit_edge: lever.pinned_edge().unwrap_or(f64::NAN),
        }
    }
}

/// The first entry refusing with the enclosing class, as its payload.
pub fn enclosing<T: Real>(
    err: &PathError<T>,
) -> Option<(Option<FilletLeg>, f64, f64, Option<f64>)> {
    corners(err).iter().find_map(|c| match &c.reason {
        CornerReason::EnclosesLegCarrier {
            side,
            carrier_radius,
            offset_radius,
            largest_tangent_radius,
        } => Some((
            *side,
            told(carrier_radius),
            told(offset_radius),
            largest_tangent_radius.as_ref().map(told),
        )),
        _ => None,
    })
}

/// **The leg a census keyed on one leg reads**: the overrun leg whose
/// setback outruns its extent by more, ties to the incoming leg. The
/// payload carries both legs; this is the one a single-leg sentence
/// would have named, and the census suites that measure that number
/// read it here.
pub fn worse_leg(legs: &[LegFit; 2], overrun: OverrunLegs) -> (FilletLeg, LegNumbers) {
    let legs = [LegNumbers::from(&legs[0]), LegNumbers::from(&legs[1])];
    let margin = |l: &LegNumbers| l.available - l.setback;
    match overrun {
        OverrunLegs::One(FilletLeg::Outgoing) => (FilletLeg::Outgoing, legs[1].clone()),
        OverrunLegs::Both if margin(&legs[1]) < margin(&legs[0]) => {
            (FilletLeg::Outgoing, legs[1].clone())
        }
        OverrunLegs::One(FilletLeg::Incoming) | OverrunLegs::Both => {
            (FilletLeg::Incoming, legs[0].clone())
        }
    }
}

/// The first entry refusing on the anchor fit, as its worse leg's
/// numbers ([`worse_leg`]).
pub fn anchor_fit<T: Real>(err: &PathError<T>) -> Option<(FilletLeg, FilletLegCarrier, f64, f64)> {
    corners(err).iter().find_map(|c| match &c.reason {
        CornerReason::AnchorOutsideTrimmedExtent { legs, overrun, .. } => {
            let (side, leg) = worse_leg(legs, *overrun);
            Some((side, leg.carrier, leg.setback, leg.available))
        }
        _ => None,
    })
}

/// An anchor-fit entry's payload: both legs, which of them overrun, and
/// the radius lever.
pub type AnchorFitPayload = ([LegNumbers; 2], OverrunLegs, Option<LeverNumbers>);

fn payload(
    legs: &[LegFit; 2],
    overrun: OverrunLegs,
    lever: Option<&geom_core::Told>,
) -> AnchorFitPayload {
    (
        [LegNumbers::from(&legs[0]), LegNumbers::from(&legs[1])],
        overrun,
        lever.map(LeverNumbers::from),
    )
}

/// The first anchor-fit entry's whole payload: both legs and the radius
/// at the anchor.
pub fn anchor_fit_payload<T: Real>(err: &PathError<T>) -> Option<AnchorFitPayload> {
    corners(err).iter().find_map(|c| match &c.reason {
        CornerReason::AnchorOutsideTrimmedExtent {
            legs,
            overrun,
            radius_at_anchor,
        } => Some(payload(legs, *overrun, radius_at_anchor.as_ref())),
        _ => None,
    })
}

/// Whether some corner of the envelope refused with the enclosing
/// class.
pub fn is_enclosing<T: Real>(err: &PathError<T>) -> bool {
    enclosing(err).is_some()
}

/// The run's tolerance (env-driven; the multi-ε matrix parameterizes
/// it).
/// The K funnel name this suite's authored frame axes are decided
/// under. One name for both, because which axis a refusal names is the
/// refusal's own field.
pub const FRAME_AXIS_SITE: geom_core::test_support::StandIn =
    geom_core::test_support::StandIn::Reading;

/// A frame witness from an authored pair — the mint every plane in
/// this suite goes through, spelled once.
///
/// # Panics
///
/// If the band cannot be formed, or if the pair spans no plane.
pub fn frame_of(
    o: geom_core::Point3<f64>,
    u: geom_core::Vec3<f64>,
    v: geom_core::Vec3<f64>,
) -> geom_core::RigidMotion<f64> {
    geom_core::RigidMotion::gram_schmidt(
        o,
        u,
        v,
        FRAME_AXIS_SITE,
        geom_core::Band::linear(tol()).expect("the witness band"),
    )
    .expect("the pair spans a plane")
}

pub fn tol() -> Tol {
    Tol::witness()
}

/// tan(π/8) = √2 − 1: the bulge of a counterclockwise quarter-circle
/// arc.
pub fn quarter_bulge() -> f64 {
    std::f64::consts::SQRT_2 - 1.0
}

/// Lifts an `f64` profile to any scalar (exact embedding per
/// `Real::from_f64`).
///
/// The plane is minted `xy` at `T`, not carried from `p`'s: every
/// caller's profile is on `xy`.
pub fn lift<T: Real>(p: &Profile<f64>) -> Profile<T> {
    Profile::new(
        SketchPlane::xy(),
        p.loops
            .iter()
            .map(|lp| lp.fixture_at(T::from_f64))
            .collect(),
    )
}

/// A fixture profile carried to the guided door the way the evaluator
/// carries a document: each loop lifted to its program
/// ([`profile::lift`]), replayed at `f64` recording its structure, and
/// replayed at `T` guided by that record. Returns the pass-1 profile
/// (the recorded `f64` replays, which is what `validate_recording`
/// records the canonical structure of) and the guided profile at `T`.
///
/// Guided validation takes only loops a guided replay constructed
/// ([`profile::ConstructedProfile`]), so a fixture reaches it through its
/// program; the pass-1 profile, not the fixture, is the one its record
/// describes, because the lift's `Center` writer re-derives an arc's
/// sweep and can move bits.
pub fn replayed<T: profile::ArcCarrierScalar>(
    p: &Profile<f64>,
) -> (
    profile::ConstructedProfile<f64>,
    profile::ConstructedProfile<T>,
) {
    let mut recorded = Vec::with_capacity(p.loops.len());
    let mut guided = Vec::with_capacity(p.loops.len());
    for (li, lp) in p.loops.iter().enumerate() {
        let program = profile::lift(lp, tol()).unwrap_or_else(|e| panic!("loop {li} lifts: {e:?}"));
        let (rec, structure) = profile::replay_recording(&program, tol())
            .unwrap_or_else(|e| panic!("loop {li} replays at f64: {e:?}"));
        let lifted: Vec<profile::Step<T>> =
            program.iter().map(|s| s.fixture_at(T::from_f64)).collect();
        guided.push(
            profile::replay_guided(&lifted, &structure, tol())
                .unwrap_or_else(|e| panic!("loop {li} replays guided: {e:?}")),
        );
        recorded.push(rec);
    }
    (
        profile::ConstructedProfile::new(p.plane, recorded),
        profile::ConstructedProfile::new(plane_at(p.plane), guided),
    )
}

/// **An `f64` fixture plane minted at `T`**: its placement's twelve
/// entries, as point values at `T`, admitted by the suites' own door
/// ([`geom_core::test_support::rigid`]). A frame crosses no scalar
/// upward; a fixture holding one as numbers mints it again.
pub fn plane_at<T: geom_core::Decide>(plane: SketchPlane<f64>) -> SketchPlane<T> {
    SketchPlane::from_frame(geom_core::test_support::rigid(
        &plane.placement().map(T::from_f64),
        tol(),
    ))
}

/// Replays a recorded `f64` program at `T`, at the suite tolerance: each
/// step lifted through `Step`'s walk, the exact
/// embedding.
pub fn try_replay_at<T: profile::ArcCarrierScalar>(
    program: &[profile::Step<f64>],
) -> Result<ConstructedLoop<T>, profile::ReplayError<T>> {
    let lifted: Vec<profile::Step<T>> = program.iter().map(|s| s.fixture_at(T::from_f64)).collect();
    profile::replay(&lifted, tol())
}

/// A loop from `(x, y, bulge)` triples.
pub fn chain(vs: &[(f64, f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(
        vs.iter()
            .map(|&(x, y, bulge)| (Point2::new(x, y), bulge))
            .collect(),
    )
}

/// A single-loop profile on the world xy-plane.
pub fn profile(loops: Vec<ProfileLoop<f64>>) -> Profile<f64> {
    Profile::new(SketchPlane::xy(), loops)
}

/// An axis-aligned rectangle, counterclockwise from `(x0, y0)`.
pub fn rect(x0: f64, y0: f64, w: f64, h: f64) -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(x0, y0),
        Point2::new(x0 + w, y0),
        Point2::new(x0 + w, y0 + h),
        Point2::new(x0, y0 + h),
    ])
}

/// The L-profile (counterclockwise hexagon).
pub fn l_profile() -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(2.0, 0.0),
        Point2::new(2.0, 1.0),
        Point2::new(1.0, 1.0),
        Point2::new(1.0, 2.0),
        Point2::new(0.0, 2.0),
    ])
}

/// A circle as two counterclockwise semicircular arcs, split
/// horizontally (vertices at (cx ± r, cy)).
pub fn circle_h(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    chain(&[(cx - r, cy, 1.0), (cx + r, cy, 1.0)])
}

/// A circle as two counterclockwise semicircular arcs, split
/// vertically (vertices at (cx, cy ± r)) — used when a fixture needs
/// the points (cx ± r, cy) free of vertices.
pub fn circle_v(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    chain(&[(cx, cy - r, 1.0), (cx, cy + r, 1.0)])
}

/// A rounded rectangle: straight sides, counterclockwise quarter-arc
/// corners of radius `r`.
pub fn rounded_rect(w: f64, h: f64, r: f64) -> ProfileLoop<f64> {
    let b = quarter_bulge();
    // Every joint is an exact quarter-arc/side tangency.
    chain(&[
        (r, 0.0, 0.0),
        (w - r, 0.0, b),
        (w, r, 0.0),
        (w, h - r, b),
        (w - r, h, 0.0),
        (r, h, b),
        (0.0, h - r, 0.0),
        (0.0, r, b),
    ])
}

/// The demo bracket's filleted-corner shape: an L with one r = 0.5
/// tangent fillet, authored through the PATHS algebra (which constructs
/// its two tangent joints) — the mixed fixture (2 tangent joints of 7),
/// as a table ([`bracket_constructed`] keeps the provenance).
///
/// The fillet's corner is never authored: the incoming ray leaves
/// (3, 1) toward −x, the arrival side runs +y and ends at its own
/// anchor (1, 3), and the r = 0.5 arc is inserted at the carriers'
/// intersection, trimming both to T₁ = (1.5, 1) and T₂ = (1, 1.5).
pub fn bracket() -> ProfileLoop<f64> {
    bracket_constructed().into_loop()
}

/// [`bracket`], keeping the joints its fillet constructed.
pub fn bracket_constructed() -> ConstructedLoop<f64> {
    let closed = start(Point2::new(0.0, 0.0))
        .line_to(Point2::new(3.0, 0.0), Tol::witness())
        .expect("bottom side")
        .line_to(Point2::new(3.0, 1.0), Tol::witness())
        .expect("right side")
        .toward(-1.0, 0.0, Tol::witness())
        .expect("the incoming ray leaves (3, 1) toward −x")
        .fillet(0.5, Tol::witness())
        .expect("r = 0.5 is a positive radius")
        .toward(0.0, 1.0, Tol::witness())
        .expect("the arrival side runs +y")
        .to(Point2::new(1.0, 3.0), Tol::witness())
        .expect("the bracket fillet fits both legs")
        .line_to(Point2::new(0.0, 3.0), Tol::witness())
        .expect("top side")
        .line_to(Start, Tol::witness())
        .expect("the straight seam closes");
    pinned_constructed(closed)
}

/// A lens (lune): a semicircular arc out and a shallower arc back —
/// the legal two-vertex loop with distinct carriers.
pub fn lens() -> ProfileLoop<f64> {
    // Out: counterclockwise semicircle (apex below the chord);
    // back: clockwise quarter arc (apex also below, shallower).
    chain(&[(0.0, 0.0, 1.0), (2.0, 0.0, -quarter_bulge())])
}

/// The annulus: circle outer + concentric circle hole.
pub fn annulus() -> Profile<f64> {
    profile(vec![circle_h(0.0, 0.0, 2.0), circle_h(0.0, 0.0, 1.0)])
}

/// Bowtie: a self-crossing quadrilateral (segments 0 and 2 cross).
pub fn bowtie() -> ProfileLoop<f64> {
    ProfileLoop::polygon([
        Point2::new(0.0, 0.0),
        Point2::new(1.0, 1.0),
        Point2::new(1.0, 0.0),
        Point2::new(0.0, 1.0),
    ])
}

/// Internally tangent circle-in-circle hole: exact tangency at (1, 0),
/// interior to arcs of both loops (both circles split vertically).
pub fn tangent_hole() -> Profile<f64> {
    profile(vec![circle_v(0.0, 0.0, 1.0), circle_v(0.5, 0.0, 0.5)])
}

/// An arc kissing a line: the top arc of this profile dips down and
/// touches the bottom segment tangentially at (2, 0), interior to
/// both.
pub fn arc_kisses_line() -> Profile<f64> {
    profile(vec![chain(&[
        (0.0, 0.0, 0.0),
        (4.0, 0.0, 0.0),
        (4.0, 3.0, 0.0),
        (3.0, 3.0, -3.0),
        (1.0, 3.0, 0.0),
        (0.0, 3.0, 0.0),
    ])])
}

/// A near-tangent circle-in-circle hole: the internal clearance
/// d − |r₁ − r₂| is exactly −5ε — inside the ambiguity band (ε, Kε), so
/// validation must escalate rather than guess.
pub fn near_tangent_hole(eps: f64) -> Profile<f64> {
    profile(vec![
        circle_v(0.0, 0.0, 1.0),
        circle_v(0.5 - 5.0 * eps, 0.0, 0.5),
    ])
}

/// **The v2 differential pin** (LIB-SWITCH §3d, PROFILES-V2 §V1): the
/// program a chain RECORDED as it lowered replays — through the driver,
/// hence through the same typed binders — to a BIT-IDENTICAL loop.
///
/// Every closing verb in the corpus funnels through here, so the pin
/// covers every typed chain the suites author rather than a sampled
/// subset: wrap the chain's result and keep asserting whatever the test
/// was already asserting on the loop.
pub fn pinned(closed: ClosedLoop<f64>) -> ProfileLoop<f64> {
    pinned_constructed(closed).into_loop()
}

/// [`pinned`], keeping the joints the chain's constructors made.
pub fn pinned_constructed(closed: ClosedLoop<f64>) -> ConstructedLoop<f64> {
    let replayed = match profile::replay(&closed.program, Tol::witness()) {
        Ok(lp) => lp,
        Err(e) => panic!("the recorded program refused at replay: {e}"),
    };
    assert_bit_identical(&closed.loop_, &replayed);
    assert_spans_partition(&closed);
    assert_pieces_name_one_segment_each(&closed);
    closed.loop_
}

/// **Every segment is exactly one piece, and no piece is two
/// segments**: one piece per segment of the loop, each naming a step
/// of the program, no two alike — which is what lets a `{ step, role }`
/// locator denote one wall. A step whose role list the lowering can
/// draw twice would land here, over the whole corpus.
pub fn assert_pieces_name_one_segment_each(closed: &ClosedLoop<f64>) {
    let pieces = &closed.structure.pieces;
    assert_eq!(
        pieces.len(),
        closed.loop_.vertices().len(),
        "one piece per segment"
    );
    for (k, p) in pieces.iter().enumerate() {
        assert!(
            p.step < closed.program.len(),
            "segment {k}'s piece names step {}, past the program's {} steps",
            p.step,
            closed.program.len()
        );
        if let Some(j) = pieces[..k].iter().position(|q| q == p) {
            panic!("segments {j} and {k} are both {p}: a locator on it would denote two walls");
        }
    }
    assert_runs_ride_their_carriers(closed);
}

/// **A fillet's run lies on its own side's carrier**: a run in on the
/// incoming side's, a run out on the arrival side's. A segment on any
/// other carrier is the piece of the step that drew it, so a run off
/// its carrier is a later step's segment credited to the fillet: a name
/// on it would move to whatever the fillet's run becomes once that step
/// is dropped.
///
/// A run meets its fillet's arc at one vertex `s`, where the side's
/// carrier is tangent to the arc. So a ray side's run is straight, on
/// the arc's tangent line at `s` and along it in the arc's travel
/// sense, and an arc side's run lies on the one circle tangent there
/// that the side's spec also pins: its centre, its radius and side, or
/// a point it passes through, and winds the way that circle's centre
/// sits from the fillet arc. The run's far end, its apex and its two
/// quarter points are measured from that circle, never the run's own
/// circle rebuilt from its chord, and the largest of their misses is
/// compared against the run's escalation threshold Kε — the point
/// deviation production's `PendingRunOut::rides` decides, in the same
/// convention (the apex is `Arc2::apex`'s), and for the same
/// reason: it rounds at ε·R whatever the run's length, and samples a
/// quarter turn apart see a long arc whose ends alone look right.
pub fn assert_runs_ride_their_carriers(closed: &ClosedLoop<f64>) {
    use profile::{
        ArcArrival, ArcData, ArcSide, FilletFrom, FilletTo, PieceRole, Segment, Step, Target,
    };
    let tol = Tol::witness();
    let reach = tol.k() * tol.eps();
    let pieces = &closed.structure.pieces;
    let verts = closed.loop_.vertices();
    let segs: Vec<_> = closed
        .loop_
        .segments()
        .iter()
        .map(|s| s.segment())
        .collect();
    let n = verts.len();
    for (k, p) in pieces.iter().enumerate() {
        // The incoming and arrival carriers per fillet verb: `None` is
        // a ray, `Some` the fused verb's authored arc spec.
        let sides = match &closed.program[p.step] {
            Step::Fillet { .. } => (None, None),
            Step::FilletArc { spec, .. } => (None, Some(*spec)),
            Step::ArcFillet { spec, .. } => (Some(*spec), None),
            Step::ArcFilletArc { spec, spec2, .. } => (Some(*spec), Some(*spec2)),
            Step::FilletOne(fillet) => (
                match fillet.from() {
                    FilletFrom::Ahead => None,
                    FilletFrom::Arc(spec) => Some(spec),
                },
                match fillet.to() {
                    FilletTo::Line(_) => None,
                    FilletTo::Arc(ArcArrival::Center { c, winding, target }) => {
                        Some(ArcData::Center { c, winding, target })
                    }
                    FilletTo::Arc(ArcArrival::Radius { r, side, .. }) => {
                        Some(ArcData::Radius { r, side })
                    }
                    FilletTo::Arc(ArcArrival::Via { q, .. }) => Some(ArcData::Via {
                        q,
                        target: Target::Start,
                    }),
                },
            ),
            _ => continue,
        };
        // The side's carrier, the fillet arc's segment, and the vertex
        // the run shares with it.
        let (carrier, arc_at, s) = match p.role {
            PieceRole::RunIn => (sides.0, (k + 1) % n, verts[(k + 1) % n]),
            PieceRole::RunOut => (sides.1, (k + n - 1) % n, verts[k]),
            PieceRole::Leg | PieceRole::Arc | PieceRole::Piece(_) => continue,
        };
        assert_eq!(
            pieces[arc_at],
            profile::Piece {
                step: p.step,
                role: PieceRole::Arc,
            },
            "segment {k} is {p}, so segment {arc_at} beside it is that fillet's arc"
        );
        let Segment::Arc(Arc2 {
            centre: fc,
            sweep: fs,
            ..
        }) = segs[arc_at]
        else {
            panic!("segment {arc_at} is {p}'s fillet arc but is straight");
        };
        // The arc's unit tangent at `s`, in its travel sense, and its
        // left normal. A run leaves or reaches `s` along that tangent.
        let (rx, ry) = (s.x - fc.x, s.y - fc.y);
        let rl = rx.hypot(ry);
        let (tx, ty) = (-ry / rl * fs.signum(), rx / rl * fs.signum());
        let (lx, ly) = (-ty, tx);
        let other = if p.role == PieceRole::RunIn {
            verts[k]
        } else {
            verts[(k + 1) % n]
        };
        let what = format!("segment {k} is {p}");
        match (carrier, segs[k]) {
            // An `End` whose target is on the heading's line authors
            // that ray.
            (
                None
                | Some(ArcData::End {
                    target: Target::Point(_),
                }),
                Segment::Line,
            ) => {
                let across = tx * (other.y - s.y) - ty * (other.x - s.x);
                assert!(
                    across.abs() <= reach,
                    "{what} but leaves its ray's line by {across:e} (Kε = {reach:e})"
                );
                // The ray is a half-line: a run in reaches `s` along
                // it, a run out leaves `s` along it.
                let (ox, oy) = (other.x - s.x, other.y - s.y);
                let ahead = if p.role == PieceRole::RunIn {
                    -(tx * ox + ty * oy)
                } else {
                    tx * ox + ty * oy
                };
                assert!(
                    ahead > 0.0,
                    "{what} but runs backward along its ray's line ({ahead:e})"
                );
            }
            (Some(spec), Segment::Arc(Arc2 { sweep, .. })) => {
                // The side's circle: the one tangent to the fillet arc
                // at `s` that the spec also pins, with its centre at
                // `s + λ·left` — its centre, its radius and side, or a
                // point it passes through.
                let through = |q: Point2<f64>| {
                    let (qx, qy) = (q.x - s.x, q.y - s.y);
                    (qx * qx + qy * qy) / (2.0 * (lx * qx + ly * qy))
                };
                let lambda = match spec {
                    ArcData::Center { c, .. } => {
                        let (cx, cy) = (c.x - s.x, c.y - s.y);
                        let along = tx * cx + ty * cy;
                        assert!(
                            along.abs() <= reach,
                            "{what} but its side's centre {c:?} is {along:e} off the fillet \
                             arc's normal (Kε = {reach:e})"
                        );
                        lx * cx + ly * cy
                    }
                    ArcData::Radius { r, side, .. }
                    | ArcData::Sweep { r, side, .. }
                    | ArcData::ArcLen { r, side, .. } => {
                        let left = side == ArcSide::Left;
                        assert_eq!(sweep > 0.0, left, "{what} but winds against {side:?}");
                        if left { r } else { -r }
                    }
                    ArcData::Via { q, .. }
                    | ArcData::End {
                        target: Target::Point(q),
                    } => through(q),
                    ArcData::Bulge {
                        target: Target::Point(q),
                        b,
                    } => {
                        assert_eq!(sweep > 0.0, b > 0.0, "{what} but winds against b = {b}");
                        through(q)
                    }
                    ArcData::Bulge { target, .. } | ArcData::End { target } => {
                        panic!("{what}: {spec:?} at a {target:?} target authors no side")
                    }
                };
                // A centre on the fillet arc's left winds the side's
                // circle counter-clockwise in the arc's travel sense.
                assert_eq!(
                    sweep > 0.0,
                    lambda > 0.0,
                    "{what} but winds against its side's circle {spec:?} (λ = {lambda:e})"
                );
                let (cx, cy, radius) = (s.x + lambda * lx, s.y + lambda * ly, lambda.abs());
                let apex = |a: Point2<f64>, e: Point2<f64>, b: f64| {
                    let (hx, hy) = ((e.x - a.x) / 2.0, (e.y - a.y) / 2.0);
                    Point2::new(a.x + hx + hy * b, a.y + hy - hx * b)
                };
                let (a, e, bulge) = (
                    verts[k],
                    verts[(k + 1) % n],
                    quarter_tan(&closed.loop_.segments()[k].segment()),
                );
                let mid = apex(a, e, bulge);
                let quarter = bulge / (1.0 + (1.0 + bulge * bulge).sqrt());
                let samples = [
                    ("end", other),
                    ("apex", mid),
                    ("first quarter", apex(a, mid, quarter)),
                    ("last quarter", apex(mid, e, quarter)),
                ];
                let misses = samples.map(|(at, q)| (at, (q.x - cx).hypot(q.y - cy) - radius));
                let off = misses.iter().fold(0.0f64, |w, (_, m)| w.max(m.abs()));
                assert!(
                    off <= reach,
                    "{what} but is {off:e} off its side's circle {spec:?} (Kε = {reach:e}): \
                     {misses:?}"
                );
            }
            (carrier, seg) => panic!(
                "{what} but is {seg:?} while that side's carrier is {}",
                match carrier {
                    None => "a ray".to_owned(),
                    Some(spec) => format!("the circle of {spec:?}"),
                }
            ),
        }
    }
}

/// Per authored step of `closed`, the span of segments it owns
/// (`ReplayStructure::spans`).
///
/// # Panics
///
/// Where the record lays one step's pieces apart, which no replay
/// records.
pub fn owned_spans(closed: &ClosedLoop<f64>) -> Vec<profile::StepSpan> {
    closed
        .structure
        .spans()
        .unwrap_or_else(|| panic!("each step's pieces lie together: {:?}", closed.structure))
}

/// **The per-step segment span partitions the loop**: one span per
/// authored step, the non-empty ones in program order, meeting
/// end-to-start and covering every segment exactly once.
///
/// Rides the same blanket funnel as the differential above, so it holds
/// over every typed chain the suites author rather than a sampled few.
///
/// **What it can and cannot catch, measured.** On a CHAIN the cover and
/// the count are true by construction: each step's span is the drawn
/// pieces it owns, read off the record's pieces, and the replay asserts
/// their count is the chain's own. What it catches there is an owner's
/// pieces drawn out of program order. A mutant that credits every
/// step with its NEIGHBOUR's segments passes, and the row that reds on
/// it is `editor-core/tests/edit_step_segments.rs`'s attribution
/// section, which reads each step's own authored geometry. A carrier
/// form's spans are read off its schedule the same way, and its count
/// is checked where the record is made. So what is left to catch is a
/// record paired with a loop it was not read against: the closed
/// loop's program, record and loop travel together from here, and a
/// re-pairing that broke the partition would land here on the whole
/// corpus rather than on whichever suite noticed.
pub fn assert_spans_partition(closed: &ClosedLoop<f64>) {
    let spans = owned_spans(closed);
    assert_eq!(
        spans.len(),
        closed.program.len(),
        "one span per authored step"
    );
    let n = closed.loop_.vertices().len();
    let mut next = 0;
    for (j, span) in spans.iter().enumerate().filter(|(_, s)| !s.is_empty()) {
        assert_eq!(
            span.start(),
            next,
            "step {j}'s span starts where the last step owning a segment left off"
        );
        next = span.end();
    }
    assert_eq!(
        next, n,
        "the spans cover every segment of the {n}-segment loop"
    );
}

/// Bit-level loop identity: vertex count, every coordinate and bulge by
/// `to_bits`, and the constructed joints.
pub fn assert_bit_identical(lowered: &ConstructedLoop<f64>, replayed: &ConstructedLoop<f64>) {
    assert_eq!(
        lowered.vertices().len(),
        replayed.vertices().len(),
        "vertex count: lowered vs replayed"
    );
    for (i, (a, b)) in lowered
        .vertices()
        .iter()
        .zip(replayed.vertices())
        .enumerate()
    {
        assert_eq!(a.x.to_bits(), b.x.to_bits(), "vertex {i} x");
        assert_eq!(a.y.to_bits(), b.y.to_bits(), "vertex {i} y");
        assert_eq!(
            segment_bits(&lowered.segments()[i].segment()),
            segment_bits(&replayed.segments()[i].segment()),
            "segment {i}"
        );
    }
    assert_eq!(
        lowered.constructed_joints(),
        replayed.constructed_joints(),
        "constructed tangent joints"
    );
}

/// The census corpus: closed chains whose union covers every declared
/// verb. Each is authored through the typed surface, so its recorded
/// program is the table's own output.
pub fn coverage_corpus() -> Vec<ClosedLoop<f64>> {
    use profile::{ArcLen, ArcSide, Bulge, Center, Radius, Stretched, Sweep, Via};
    use std::f64::consts::{FRAC_1_SQRT_2, FRAC_PI_2, FRAC_PI_8, PI};

    // 1. The fused entry verb, the plain binders and the straight legs.
    let fused = Open
        .arc_fillet(
            Center {
                c: Point2::new(0.0, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(5.0, 0.0),
            },
            0.5,
            Tol::witness(),
        )
        .unwrap()
        .at(Point2::new(0.0, 3.0), Tol::witness())
        .unwrap()
        .toward(-1.0, 0.0, Tol::witness())
        .unwrap()
        .line(3.0, Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();

    // 2. An endpoint-free sharp leg, ray extension, an arc arrival and
    //    the mid-chain Radius arc extension.
    let walk = start(Point2::new(0.0, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .arc_to(
            Sweep {
                r: 2.0,
                side: ArcSide::Left,
                angle: 0.6,
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .fillet(0.2, Tol::witness())
        .unwrap()
        .at(Point2::new(4.0, 3.0), Tol::witness())
        .unwrap()
        .toward(0.0, 1.0, Tol::witness())
        .unwrap()
        .fillet_arc(
            0.25,
            Center {
                c: Point2::new(2.0, 6.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(2.0, 9.0),
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .arc_fillet(
            Radius {
                r: 3.0,
                side: ArcSide::Left,
            },
            0.25,
            Tol::witness(),
        )
        .unwrap()
        .at(Point2::new(1.0, 4.0), Tol::witness())
        .unwrap()
        .toward(0.0, -1.0, Tol::witness())
        .unwrap()
        .line(3.0, Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();

    // 3. `.turn(δ)` at the corners. Each δ is far from both 0 (which
    //    refuses — `.tangent()` is its recourse) and ±π (the reverse
    //    class), so substituting any other director moves real geometry
    //    and the round-trip reddens on the first vertex it reaches.
    let turned = start(Point2::new(0.0, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .line(3.0, Tol::witness())
        .unwrap()
        .turn(FRAC_PI_2, Tol::witness())
        .unwrap()
        .line(3.0, Tol::witness())
        .unwrap()
        .turn(FRAC_PI_2, Tol::witness())
        .unwrap()
        .line(3.0, Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();

    // 4. The seam-fillet close: mid-side anchors, every corner filleted
    //    including the one under the entry vertex, which `.to(Start)`
    //    retrims.
    let seam = start(Point2::new(1.5, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .fillet(0.5, Tol::witness())
        .unwrap()
        .at(Point2::new(3.0, 1.5), Tol::witness())
        .unwrap()
        .angle(FRAC_PI_2, Tol::witness())
        .unwrap()
        .fillet(0.5, Tol::witness())
        .unwrap()
        .at(Point2::new(1.5, 3.0), Tol::witness())
        .unwrap()
        .angle(PI, Tol::witness())
        .unwrap()
        .fillet(0.5, Tol::witness())
        .unwrap()
        .at(Point2::new(0.0, 1.5), Tol::witness())
        .unwrap()
        .angle(-FRAC_PI_2, Tol::witness())
        .unwrap()
        .fillet(0.5, Tol::witness())
        .unwrap()
        .to(Start, Tol::witness())
        .unwrap();

    // 5. The constructed tangent joint and the unique tangent arc.
    let tangent_arc = start(Point2::new(0.0, 0.0))
        .line_to(Point2::new(2.0, 0.0), Tol::witness())
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: Point2::new(3.0, 1.0),
            },
            Tol::witness(),
        )
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();

    // 6. Two quarter arcs on one carrier — the half-disc equator —
    //    the second through the lattice's own constructed-joint
    //    spelling, `.tangent().arc_to(End { p })`.
    let subdivided = start(Point2::new(0.0, -0.5))
        .arc_to(
            Bulge {
                p: Point2::new(0.5, 0.0),
                b: FRAC_PI_8.tan(),
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: Point2::new(0.0, 0.5),
            },
            Tol::witness(),
        )
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();

    // 7. The far-end anchor: the arrival side ENDS at its authored point.
    let far_end = start(Point2::new(0.0, 0.0))
        .line_to(Point2::new(3.0, 0.0), Tol::witness())
        .unwrap()
        .line_to(Point2::new(3.0, 1.0), Tol::witness())
        .unwrap()
        .toward(-1.0, 0.0, Tol::witness())
        .unwrap()
        .fillet(0.5, Tol::witness())
        .unwrap()
        .toward(0.0, 1.0, Tol::witness())
        .unwrap()
        .to(Point2::new(1.0, 3.0), Tol::witness())
        .unwrap()
        .line_to(Point2::new(0.0, 3.0), Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();

    // 8. The fused verb with an ARC arrival, closing on the far lobe.
    let tip = 0.75f64.sqrt();
    let eye = Open
        .arc_fillet_arc(
            Center {
                c: Point2::new(-0.5, 0.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(0.0, -tip),
            },
            0.25,
            Center {
                c: Point2::new(0.5, 0.0),
                winding: ArcSweep::Ccw,
                p: Start,
            },
            Tol::witness(),
        )
        .unwrap();

    // 9. The DECLARED cusp: the lune between two internally tangent
    //    circles, cut on the y axis so the region is the one lip —
    //    the cross-section of D1's kissing-cylinders figure. The
    //    junction at the kiss is authored by `.cusp()`, which reverses
    //    the arriving ray exactly; every other corner is a right
    //    angle, so nothing but the cusp is declared.
    let lune = start(Point2::new(0.0, 4.0))
        .angle(-FRAC_PI_2, Tol::witness())
        .unwrap()
        .line(2.0, Tol::witness())
        .unwrap()
        .turn(FRAC_PI_2, Tol::witness())
        .unwrap()
        .arc_to(
            End {
                p: Point2::new(0.0, 0.0),
            },
            Tol::witness(),
        )
        .unwrap()
        .cusp()
        .arc_to(End { p: Start }, Tol::witness())
        .unwrap();

    // 12. The two arc modes the chains above never reach: the
    //     endpoint-free `ArcLen` leg off a directed tip (the extent
    //     authored as a length rather than a swept angle), and the
    //     three-point `Via` leg off the bare point it lands on.
    let mode_legs = start(Point2::new(0.0, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .arc_to(
            ArcLen {
                r: 2.0,
                side: ArcSide::Left,
                len: 1.2,
            },
            Tol::witness(),
        )
        .unwrap()
        .arc_to(
            Via {
                q: Point2::new(2.0, 1.5),
                p: Point2::new(3.0, 0.5),
            },
            Tol::witness(),
        )
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();

    // 13. The DECLARED point-target continuation and its structural
    //     CLOSER: a square whose every side is subdivided at one
    //     interior vertex — four corners said on eight — with the seam
    //     cut at a corner and the last side crossing it. Each
    //     subdivision names the point it lands on and is checked
    //     against the ray it declared; the closer names `Start`. This
    //     is the shape the ruling was for, and the only chain here in
    //     which a straight run crosses the seam.
    let subdivided_square = start(Point2::new(0.0, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .line(1.0, Tol::witness())
        .unwrap()
        .tangent()
        .line_to(Point2::new(2.0, 0.0), Tol::witness())
        .unwrap()
        .turn(FRAC_PI_2, Tol::witness())
        .unwrap()
        .line(1.0, Tol::witness())
        .unwrap()
        .tangent()
        .line_to(Point2::new(2.0, 2.0), Tol::witness())
        .unwrap()
        .turn(FRAC_PI_2, Tol::witness())
        .unwrap()
        .line(1.0, Tol::witness())
        .unwrap()
        .tangent()
        .line_to(Point2::new(0.0, 2.0), Tol::witness())
        .unwrap()
        .turn(FRAC_PI_2, Tol::witness())
        .unwrap()
        .line(1.0, Tol::witness())
        .unwrap()
        .tangent()
        .line_to(Start, Tol::witness())
        .unwrap();

    // 14. The DECLARED STRAIGHT ARRIVAL at the seam (BOOL-12): Ev's
    //     D-shape, whose entry sits at a SUBDIVISION point of its one
    //     straight side. The closing leg declares both facts — its own
    //     departure continues the run, and its arrival continues the
    //     entry's first side — and each is checked, never inferred.
    let d_shape = start(Point2::new(0.0, 0.0))
        .angle(FRAC_PI_2, Tol::witness())
        .unwrap()
        .line(2.0, Tol::witness())
        .unwrap()
        .arc_to(
            Bulge {
                p: Point2::new(0.0, -2.0),
                b: 1.0,
            },
            Tol::witness(),
        )
        .unwrap()
        .line_to(Point2::new(0.0, -1.0), Tol::witness())
        .unwrap()
        .tangent()
        .line_to(Start.arrives_tangent(), Tol::witness())
        .unwrap();

    // 15. The DECLARED G1 ARRIVAL at the seam (BOOL-12): a stadium,
    //     tangent at all four joints. The closing cap's departure
    //     tangency CONSTRUCTS the arc and its arrival tangency is
    //     CHECKED, so the seam joint carries a declared flag the verify
    //     layer re-checks.
    let stadium = start(Point2::new(0.0, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .line(2.0, Tol::witness())
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: Point2::new(2.0, 2.0),
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .line(2.0, Tol::witness())
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: Start.arrives_tangent(),
            },
            Tol::witness(),
        )
        .unwrap();

    // 16. The fused verb with a RADIUS ARRIVAL: the one chain here
    //     whose three radius arguments each draw a segment of their
    //     own — the incoming `Sweep` carrier, the fillet, and the
    //     arrival `Radius` carrier. It is the only shape that reaches
    //     the `Carrier2` emission role at all (`Sweep` and `ArcLen`
    //     are not admissible arrival specs, and `Via` and `Center`
    //     carry no radius), so without it the guided fence replays
    //     every verb and two of the three roles.
    let radius_arrival = start(Point2::new(0.0, 0.0))
        .angle(0.0, Tol::witness())
        .unwrap()
        .line(4.0, Tol::witness())
        .unwrap()
        .tangent()
        .arc_fillet_arc(
            Sweep {
                r: 2.0,
                side: ArcSide::Left,
                angle: 0.6,
            },
            0.25,
            Radius {
                r: 3.0,
                side: ArcSide::Left,
            },
            Tol::witness(),
        )
        .unwrap()
        .at(Point2::new(2.0, 6.0))
        .toward(-1.0, 0.0, Tol::witness())
        .unwrap()
        .tangent()
        .line(2.0, Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();

    // 17. The arc known by how it ARRIVES (`arc_onto`): Ev's `B`,
    //     entered at the spine's foot. The upper bump's departure is
    //     known; the lower bump's arrival is, and it closes at the
    //     sharp seam with no departure angle written.
    let b_shape = start(Point2::new(0.0, 0.0))
        .toward(0.0, 1.0, Tol::witness())
        .unwrap()
        .line(2.0, Tol::witness())
        .unwrap()
        .toward(1.0, 0.0, Tol::witness())
        .unwrap()
        .arc_to(
            End {
                p: Point2::new(0.25, 1.0),
            },
            Tol::witness(),
        )
        .unwrap()
        .arc_onto(Start.arrives(profile::toward(-1.0, 0.0)), Tol::witness())
        .unwrap();

    // 18. The tangent closer the token SUPPLIES: a `D` whose cap leaves
    //     a corner and arrives along the entry's own direction.
    let d_cap = start(Point2::new(0.0, 0.0))
        .toward(0.0, 1.0, Tol::witness())
        .unwrap()
        .line(2.0, Tol::witness())
        .unwrap()
        .line_to(Point2::new(1.0, 2.0), Tol::witness())
        .unwrap()
        .arc_onto(Start.arrives_tangent(), Tol::witness())
        .unwrap();

    // 10/11/12. The complete-loop program forms.
    let circle = profile::circle(Point2::new(1.0, 2.0), 0.75, Tol::witness()).unwrap();
    let split = profile::circle_split(Point2::new(0.0, 0.0), 1.0, 5, 0.3, Tol::witness()).unwrap();
    let rectangle = profile::rectangle(Point2::new(-0.5, 1.25), 3.0, 0.75, Tol::witness()).unwrap();

    // 20. An ellipse arc between sharp corners, and one closing at the
    //     entry, a turn each way.
    let along = geom_core::Vec2::new(1.0, 0.0);
    let elliptic = start(Point2::new(-2.0, 0.0))
        .line_to(Point2::new(2.0, 0.0), Tol::witness())
        .unwrap()
        .ellipse_to(
            Stretched {
                c: Point2::new(0.0, 0.0),
                along,
                factor: 2.0,
                winding: ArcSweep::Ccw,
                p: Point2::new(0.0, 1.0),
            },
            Tol::witness(),
        )
        .unwrap()
        .line_to(Point2::new(0.0, 3.0), Tol::witness())
        .unwrap()
        .line_to(Point2::new(-3.0, 2.0), Tol::witness())
        .unwrap()
        .ellipse_to(
            Stretched {
                c: Point2::new(-3.0, 0.0),
                along,
                factor: 0.5,
                winding: ArcSweep::Cw,
                p: Start,
            },
            Tol::witness(),
        )
        .unwrap();

    // 21. A whole ellipse, its first semi-axis the shorter.
    let oval = profile::ellipse(
        Point2::new(0.25, -1.0),
        geom_core::Vec2::new(3.0, 4.0),
        0.75,
        2.0,
        Tol::witness(),
    )
    .unwrap();

    // 22. A stadium whose caps are the arcs along the heading to a point
    //     and home, and a D whose arc closes at a sharp seam.
    let capped = start(Point2::new(0.0, 0.0))
        .line_to(Point2::new(3.0, 0.0), Tol::witness())
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: Point2::new(3.0, 2.0),
            },
            Tol::witness(),
        )
        .unwrap()
        .tangent()
        .line(3.0, Tol::witness())
        .unwrap()
        .tangent()
        .arc_to(
            End {
                p: Start.arrives_tangent(),
            },
            Tol::witness(),
        )
        .unwrap();
    let d_by_end = start(Point2::new(0.0, 0.0))
        .line_to(Point2::new(0.0, -2.0), Tol::witness())
        .unwrap()
        .toward(1.0, 0.0, Tol::witness())
        .unwrap()
        .arc_to(End { p: Start }, Tol::witness())
        .unwrap();

    // 23. The stadium with its caps' arcs written by their own data, each
    //     checked against a bound direction, to a point and home.
    let tol = Tol::witness();
    let capped_by_data = start(Point2::new(0.0, 0.0))
        .line_to(Point2::new(3.0, 0.0), tol)
        .unwrap()
        .tangent()
        .arc_to(
            Center {
                c: Point2::new(3.0, 1.0),
                winding: ArcSweep::Ccw,
                p: Point2::new(4.0, 1.0),
            },
            tol,
        )
        .unwrap()
        .tangent()
        .arc_to(
            Via {
                q: Point2::new(3.0 + FRAC_1_SQRT_2, 1.0 + FRAC_1_SQRT_2),
                p: Point2::new(3.0, 2.0),
            },
            tol,
        )
        .unwrap()
        .tangent()
        .line(3.0, tol)
        .unwrap()
        .tangent()
        .arc_to(
            Bulge {
                p: Start.arrives_tangent(),
                b: 1.0,
            },
            tol,
        )
        .unwrap();

    // 24. Two legs known by one coordinate of their ends, an `x` and a
    //     `y`, on headings that lie along neither axis.
    let by_coordinates = start(Point2::new(0.0, 0.0))
        .toward(4.0, 1.0, Tol::witness())
        .unwrap()
        .line_to(profile::AtX(2.0), Tol::witness())
        .unwrap()
        .toward(-1.0, 4.0, Tol::witness())
        .unwrap()
        .line_to(profile::AtY(3.0), Tol::witness())
        .unwrap()
        .line_to(Start, Tol::witness())
        .unwrap();

    vec![
        fused,
        walk,
        turned,
        seam,
        tangent_arc,
        subdivided,
        far_end,
        eye,
        lune,
        mode_legs,
        subdivided_square,
        d_shape,
        stadium,
        radius_arrival,
        b_shape,
        d_cap,
        circle,
        split,
        rectangle,
        elliptic,
        oval,
        capped,
        d_by_end,
        capped_by_data,
        by_coordinates,
        rounded_square(),
    ]
}

/// **PATHS-DESIGN §3's rounded square**, its sides at `±2` and its
/// radius a half: each pose fixes one side's line, and the last fillet
/// closes on the first side's midpoint.
pub fn rounded_square() -> ClosedLoop<f64> {
    use profile::{Ahead, Line, path::program::toward};
    let (t, r) = (Tol::witness(), 0.5);
    let side = |x, y, dx, dy| Line::along((Point2::new(x, y), toward(dx, dy)));
    profile::start(Point2::new(0.0, -2.0))
        .toward(1.0, 0.0, t)
        .unwrap()
        .fillet_one(Ahead, r, side(2.0, 0.0, 0.0, 1.0), t)
        .unwrap()
        .tangent()
        .fillet_one(Ahead, r, side(0.0, 2.0, -1.0, 0.0), t)
        .unwrap()
        .tangent()
        .fillet_one(Ahead, r, side(-2.0, 0.0, 0.0, -1.0), t)
        .unwrap()
        .tangent()
        .fillet_one(Ahead, r, Line::ends_at(Start.arrives_tangent()), t)
        .unwrap()
}

// ------------------------------------------------------------------
// The arc-carrier fillet grids and the anchor-fit readers: FILLET-ATTR's
// grid A and the line×arc grid, homed once so a suite that walks them
// reads the same authorings by the same ordinals.
// ------------------------------------------------------------------

/// **The arc about `centre` from `from`, turning by `sweep`, in each of
/// the three modes that fix their own departure**, ending at `target`,
/// which stands where the arc does.
pub fn self_aiming_arcs(
    centre: Point2<f64>,
    from: Point2<f64>,
    sweep: f64,
    target: Target<f64>,
) -> [ArcData<f64>; 3] {
    let d = from - centre;
    let (sin, cos) = (sweep / 2.0).sin_cos();
    [
        ArcData::Bulge {
            target,
            b: (sweep / 4.0).tan(),
        },
        ArcData::Via {
            q: Point2::new(
                centre.x + cos * d.x - sin * d.y,
                centre.y + sin * d.x + cos * d.y,
            ),
            target,
        },
        ArcData::Center {
            c: centre,
            winding: if sweep > 0.0 {
                ArcSweep::Ccw
            } else {
                ArcSweep::Cw
            },
            target,
        },
    ]
}

/// The point `angle` radians round the circle of radius `r` about
/// `centre`.
pub fn on_circle(centre: Point2<f64>, r: f64, angle: f64) -> Point2<f64> {
    Point2::new(centre.x + r * angle.cos(), centre.y + r * angle.sin())
}

/// **Grid A's authoring** (PR 1895's parameters): the corner at the
/// origin, each carrier of radius `r_c` winding `tau` with the corner at
/// angle `a` about its centre, each far anchor `delta` radians from the
/// corner along its own leg, filleted at `r`. `case` is
/// `[a_in, r_in, tau_in, delta_in, a_out, r_out, tau_out, delta_out]`.
pub fn arc_arc(case: [f64; 8], r: f64) -> Result<ProfileLoop<f64>, PathError<f64>> {
    let [
        a_in,
        r_in,
        tau_in,
        delta_in,
        a_out,
        r_out,
        tau_out,
        delta_out,
    ] = case;
    let c1 = Point2::new(-r_in * a_in.cos(), -r_in * a_in.sin());
    let c2 = Point2::new(-r_out * a_out.cos(), -r_out * a_out.sin());
    let head = on_circle(c1, r_in, a_in - tau_in * delta_in);
    let next = on_circle(c2, r_out, a_out + tau_out * delta_out);
    let w = |t: f64| if t > 0.0 { ArcSweep::Ccw } else { ArcSweep::Cw };
    let closed = Open
        .arc_fillet_arc(
            Center {
                c: c1,
                winding: w(tau_in),
                p: head,
            },
            r,
            Center {
                c: c2,
                winding: w(tau_out),
                p: next,
            },
            Tol::witness(),
        )?
        .line_to(Start, Tol::witness())?;
    Ok(closed.loop_.into_loop())
}

/// **Grid A**, PR 1895's grid verbatim: R_in in {0.2, 0.4, 0.15}, R_out
/// in {0.2, 0.15, 0.5}, tau in {+1, -1} on both sides, corner angle 0.4k
/// for k = 1..7, deltas in {0.3, 0.95π} × {0.3, 0.95π/2, 2.6} with 2.6
/// on both, r = 0.05m for m = 1..8 — 18 144 authorings, each visited
/// with its ordinal (from 1), its case, its radius and its outcome. The
/// ordinal is how a row names an authoring, so the enumeration order
/// here is part of the fixture.
pub fn grid_a(
    mut visit: impl FnMut(usize, [f64; 8], f64, &Result<ProfileLoop<f64>, PathError<f64>>),
) -> usize {
    let mut n = 0_usize;
    for r_in in [0.2, 0.4, 0.15] {
        for r_out in [0.2, 0.15, 0.5] {
            for tau_in in [1.0, -1.0] {
                for tau_out in [1.0, -1.0] {
                    for k in 1..=7 {
                        let a_out = 0.4 * f64::from(k);
                        for delta_in in [0.3, 0.95 * core::f64::consts::PI, 2.6] {
                            for delta_out in [0.3, 0.95 * core::f64::consts::PI / 2.0, 2.6] {
                                for m in 1..=8 {
                                    n += 1;
                                    let case = [
                                        0.0, r_in, tau_in, delta_in, a_out, r_out, tau_out,
                                        delta_out,
                                    ];
                                    let r = 0.05 * f64::from(m);
                                    visit(n, case, r, &arc_arc(case, r));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    n
}

/// **What answers once a grid-A corner's anchor fit is satisfied and
/// the loop still does not build**, by name; `None` for any other
/// refusal. Two reads come after the fit:
///
/// - the CLOSER (`line_to(Start)`): at a wide ε its junction can
///   classify in-band or tangent, a fact about the closing junction;
/// - the fillet's own stored joint, where the arc leg's remnant past
///   the fillet is short enough to be stored as its chord. That chord
///   turns from the fillet by half its sweep over its own length, about
///   four times its sagitta, and where that reads in band the door
///   escalates on `profile::Gate::PathFilletJointTurn`.
///
/// Neither is the fillet corner's fit, whose gates classify on the
/// exact band.
pub fn past_the_corner(e: &PathError<f64>) -> Option<&'static str> {
    match e.refusal() {
        PathError::Escalated { source, .. }
            if matches!(
                source.decided::<profile::Gate>(),
                Some(
                    profile::Gate::PathJunctionSide
                        | profile::Gate::PathJunctionTurn
                        | profile::Gate::PathFilletJointTurn
                )
            ) =>
        {
            Some(source.predicate.name())
        }
        PathError::JunctionTurnWithinTolerance { .. } => Some("JunctionTurnWithinTolerance"),
        _ => None,
    }
}

/// The least ε a CI row runs at ([`test_utils::least_eps`]), where grid
/// A's anchor-fit census is read whole: no overrun on the grid lies inside
/// that row's band. A child handed an ε the run refuses would read its
/// census at the default ε instead, so the ε is the file's own.
fn least_row_eps() -> f64 {
    test_utils::least_eps()
}

/// The environment [`child_grid_a_anchor_fits`] reads.
const GRID_A_CHILD_OUT: &str = "PROFILE_GRID_A_ANCHOR_FITS_OUT";

/// **Grid A's anchor-fit entries this row's band takes, by side**:
/// `(incoming, outgoing, refusals)`, the last the authorings whose
/// refusals they were. A leg's run is decided on the band validation
/// reads a segment's length on, which widens with ε, so a refusal whose
/// candidates' runs a setback overruns by less than K·ε is, at this row,
/// an in-band `profile::Gate::FilletLegFit` escalation instead, and its anchor-fit
/// entries leave the census. Computed, not pinned: grid A's entries are
/// read whole at [`least_row_eps`] in a child process, and those of the
/// authorings that escalate on `profile::Gate::FilletLegFit` at this row are counted.
pub fn grid_a_overruns_inside_the_band() -> (usize, usize, usize) {
    let out =
        std::env::temp_dir().join(format!("profile_grid_a_anchor_fits_{}", std::process::id()));
    let probe = match module_path!().split_once("::") {
        Some((_, m)) => format!("{m}::child_grid_a_anchor_fits"),
        None => "child_grid_a_anchor_fits".to_string(),
    };
    let status = std::process::Command::new(std::env::current_exe().expect("test exe path"))
        .args([probe.as_str(), "--exact", "--nocapture"])
        .env("CAD_TOLERANCE_EPS", format!("{:e}", least_row_eps()))
        .env("CAD_AMBIGUITY_K", format!("{}", tol().k()))
        .env(GRID_A_CHILD_OUT, &out)
        .status()
        .expect("the child spawns");
    assert!(
        status.success(),
        "the grid-A child at ε = {:e} failed",
        least_row_eps()
    );
    let read = std::fs::read_to_string(&out).expect("the child wrote");
    std::fs::remove_file(&out).expect("the child's file is removed");
    let mut taken = std::collections::BTreeSet::new();
    grid_a(|n, _, _, res| {
        if let Err(e) = res
            && let PathError::Escalated { source, .. } = e.refusal()
            && source.predicate == profile::Gate::FilletLegFit.erased()
        {
            taken.insert(n);
        }
    });
    let (mut incoming, mut outgoing) = (0, 0);
    let mut refusals = std::collections::BTreeSet::new();
    for line in read.lines() {
        let (n, side) = line.split_once(' ').expect("an authoring and a side");
        let n: usize = n.parse().expect("an authoring");
        if taken.contains(&n) {
            refusals.insert(n);
            match side {
                "in" => incoming += 1,
                "out" => outgoing += 1,
                other => panic!("no side {other:?}"),
            }
        }
    }
    (incoming, outgoing, refusals.len())
}

/// CHILD MODE (no-op unless [`GRID_A_CHILD_OUT`] is set): writes every
/// grid-A anchor-fit entry at THIS process's ε, one `authoring side`
/// per line ([`grid_a_overruns_inside_the_band`]).
#[test]
fn child_grid_a_anchor_fits() {
    let Ok(out) = std::env::var(GRID_A_CHILD_OUT) else {
        return;
    };
    let mut lines = Vec::new();
    grid_a(|n, _, _, res| {
        if let Err(e) = res {
            for (_, side, _, _) in anchor_fit_entries(e) {
                let side = match side {
                    FilletLeg::Incoming => "in",
                    FilletLeg::Outgoing => "out",
                };
                lines.push(format!("{n} {side}"));
            }
        }
    });
    std::fs::write(out, lines.join("\n")).expect("the child's file is writable");
}

/// How many grid-A recourse entries [`past_the_corner`] answers at the
/// run's ε row, pinned per row so a fillet answer cannot slide into
/// that bucket unnoticed. A row CI does not gate has no pin.
pub fn past_the_corner_pin() -> Option<usize> {
    match test_utils::eps_row(tol().eps()).as_str() {
        "1e-6" => Some(16),
        "1e-9" => Some(4),
        "least" => Some(0),
        _ => None,
    }
}

/// **The line×arc authoring**: a ray from `(sx·R/2, 0)` east onto the
/// circle of radius `big_r` about the origin, anchored `ang` radians
/// round it, filleted at `r` and closed back to the start. The derived
/// corner is `(R, 0)`.
pub fn line_arc(
    big_r: f64,
    sx: f64,
    winding: ArcSweep,
    ang: f64,
    r: f64,
) -> Result<ProfileLoop<f64>, PathError<f64>> {
    start(Point2::new(sx * big_r / 2.0, 0.0))
        .toward(1.0, 0.0, Tol::witness())?
        .fillet_arc(
            r,
            Center {
                c: Point2::new(0.0, 0.0),
                winding,
                p: on_circle(Point2::new(0.0, 0.0), big_r, ang),
            },
            Tol::witness(),
        )?
        .line_to(Start, Tol::witness())
        .map(|c| c.loop_.into_loop())
}

/// **The line×arc grid**: R ∈ {2, 1, 0.5}, sx ∈ {0.2, 0.8, 1.4, 1.9},
/// both windings, anchor angle ∈ {0.3, 1.0, 2.0, 2.9}, r = 0.05mR for
/// m = 1..10 — 960 authorings, visited in that order with their
/// outcome.
pub fn line_arc_grid(mut visit: impl FnMut(&Result<ProfileLoop<f64>, PathError<f64>>)) -> usize {
    let mut n = 0_usize;
    for big_r in [2.0, 1.0, 0.5] {
        for sx in [0.2, 0.8, 1.4, 1.9] {
            for winding in [ArcSweep::Ccw, ArcSweep::Cw] {
                for ang in [0.3, 1.0, 2.0, 2.9] {
                    for m in 1..=10 {
                        n += 1;
                        visit(&line_arc(
                            big_r,
                            sx,
                            winding,
                            ang,
                            0.05 * f64::from(m) * big_r,
                        ));
                    }
                }
            }
        }
    }
    n
}

/// Every anchor-fit entry of a refusal, in envelope order, as
/// `(corner, side, setback, available)` of its worse leg
/// ([`worse_leg`]); empty for any other refusal.
pub fn anchor_fit_entries(err: &PathError<f64>) -> Vec<(Point2<f64>, FilletLeg, f64, f64)> {
    corners(err)
        .iter()
        .filter_map(|c| match &c.reason {
            CornerReason::AnchorOutsideTrimmedExtent { legs, overrun, .. } => {
                let (side, leg) = worse_leg(legs, *overrun);
                Some((c.at, side, leg.setback, leg.available))
            }
            _ => None,
        })
        .collect()
}

/// The anchor-fit entry at the corner `at` (to 1e-9), as its worse
/// leg's `(side, carrier, setback, available)`; a row asserting a
/// corner's numbers names the corner, so a wrong-corner entry reads as
/// the wrong refusal rather than as the wrong number.
pub fn anchor_fit_at(
    err: &PathError<f64>,
    at: (f64, f64),
) -> (FilletLeg, FilletLegCarrier, f64, f64) {
    corners(err)
        .iter()
        .find(|c| (c.at.x - at.0).abs() < 1e-9 && (c.at.y - at.1).abs() < 1e-9)
        .and_then(|c| match &c.reason {
            CornerReason::AnchorOutsideTrimmedExtent { legs, overrun, .. } => {
                let (side, leg) = worse_leg(legs, *overrun);
                Some((side, leg.carrier, leg.setback, leg.available))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("no anchor-fit entry at {at:?} in {err:?}"))
}

/// The anchor-fit entry at the corner `at` (to 1e-9), as its whole
/// payload: both legs and the radius at the anchor.
pub fn anchor_fit_payload_at(err: &PathError<f64>, at: (f64, f64)) -> AnchorFitPayload {
    corners(err)
        .iter()
        .find(|c| (c.at.x - at.0).abs() < 1e-9 && (c.at.y - at.1).abs() < 1e-9)
        .and_then(|c| match &c.reason {
            CornerReason::AnchorOutsideTrimmedExtent {
                legs,
                overrun,
                radius_at_anchor,
            } => Some(payload(legs, *overrun, radius_at_anchor.as_ref())),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no anchor-fit entry at {at:?} in {err:?}"))
}

/// Two `f64`s within 1e-9 — the tolerance a measured payload number is
/// pinned at.
pub fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

/// [`plane_differential::still_there`] on every row named, which are every test of
/// the file `$source` is the text of.
macro_rules! every_plane_row {
    ($known:expr, $source:expr, $($row:ident),* $(,)?) => {
        $crate::common::plane_differential::names_every_test($source, &[$(stringify!($row)),*]);
        $($crate::common::plane_differential::still_there($known, stringify!($row), $row);)*
    };
}
pub(crate) use every_plane_row;
