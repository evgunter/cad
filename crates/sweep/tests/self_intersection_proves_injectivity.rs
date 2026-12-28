//! **Self-intersection proves the boundary injective** (ERROR-DESIGN's
//! *Self-intersection scope*): the engine examines every face pair, a
//! face against itself included, decides a touching cell pair by a local
//! certificate and a non-touching one by distance.
//!
//! Each row runs `topo::clearance`'s sweep on a built body at the strict
//! bound, one body against itself, and names the failure it goes red
//! under:
//!
//! - a 370° flat ribbon wall is `Violated` — red if a normal-cone rule
//!   (its normals are all one vector) replaced the monotone arm;
//! - the carvetail fold is `Violated`, its witness at `v ≈ ½`;
//! - a cone, a pyramid and an embedded triangle loft `Hold`, every pair
//!   examined and the touching ones certified — red if the global drop
//!   of vertex-sharing pairs returned;
//! - a declared wedge-0 kiss refuses typed, naming the second-order arm
//!   and the kiss;
//! - `clearance ≥ c` between scopes sharing an edge is `Violated` at 0,
//!   on the shared cell, and their minimum separation is `[0, 0]`;
//! - large curved bodies certify within the default budget, their
//!   cell-pair counts printed;
//! - a windowed tube holds across its caps' circles, where each cap's
//!   two semicircles meet on the walls' seams;
//! - a three-arc disc's filleted rim holds across the joints of its
//!   band's foot parallel, as built, turned and far from the origin, and
//!   two such discs through each other at a joint read `Violated`;
//! - lofts whose walls reach every extreme in one half of an axis are
//!   admitted and decided: the arc spine past a full turn, the closed
//!   spine and the carvetail loft read `Violated`, and the arc spine
//!   short of a full turn runs past the pair budget;
//! - kernel-built oblique cuts, whose arcs meet seam lines at corners,
//!   hold, some certificates read through a corner, and SHELL-4's vessel
//!   holds, on one receipt at both scalars as an axis-aligned body; a
//!   folded cut reads `Violated` off its corners;
//! - the cylinder–cylinder tee refuses typed at a vertex its junction
//!   shares with a cap and nothing else;
//! - of the three bodies the shell's cavity gate asks, the corpus pot
//!   and the cone frustum's cavity hold at both scalars, and the klein
//!   elbow's cavity refuses typed at a spiric cap edge;
//! - a lens-walled body's cap refuses typed at the depth budget against a wall
//!   at the lens tip, while a twisted loft's seams and the half-turn
//!   helix's caps hold against their walls;
//! - a two-arc lune's hollow holds, its cavity's sphere read beside its
//!   caps' circles in the caps' poses, turned six ways, moved at random,
//!   and hollowed after a turn; balls crossing or touching its posed
//!   sphere read `Violated` and balls clear of it hold; with its seam on
//!   the equator or off it, it holds across the seam at both scalars.
//!
//! Every row builds its body twice, by the same generic builders: at
//! `f64`, whose verdict and receipt the row pins, and at `Interval`, the
//! certifying scalar the shell gate and the document door ask at, which
//! must read the same verdict class ([`same_class`]) — `Holds`,
//! `Violated`, or the same refusal arm. The bodies that reach a sphere's
//! pose at both scalars are the lens of two spheres
//! ([`a_lens_of_two_spheres_holds_at_both_scalars_read_in_its_poses`])
//! and the two-arc lune's hollow
//! ([`a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement`]),
//! which is assembled at construction state at either scalar
//! (`common::latitude_seam::split_hollow`, its hand-cut seam being one
//! face by check 12) and read on tier 3's facts less check 12's
//! ([`geometric`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::TAU;
use geom_core::scalar_map::Included as _;
use topo::LeafBody as _;

use geom::{NurbsCurve3, Surface};
use geom_core::k_stats::decide;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Band, Bounds, CertifiedBounds, Decide, Interval, Margin, Point2, Point3, Real, Sign, Tol,
};
use profile::{End, Open, Profile, ProfileLoop, RawLoop, SketchPlane, Start, ValidatedProfile};
use std::collections::BTreeSet;
use sweep::test_support::revolved_about_y_at;
use sweep::{Extrusion, Revolution, RevolveAxis, extrude, revolve, sweep_body};
use topo::clearance::{
    BoundReport, BoundVerdict, Budgets, Candidate, CellBudget, CellReceipt, CertificateArm,
    ClearanceBound, DEFAULT_MAX_CELL_DEPTH, EngineRefusal, SharedCell, Side, Sweep, Which,
    min_separation,
};
use topo::{Body, FaceKey, LoopBoundary, VertexKey};

use crate::common::{arc_spine_places, bulge, normal_start_place, quad};
use crate::revolve_common::donut_profile;

/// The at-rest gate's whole-query budget.
const BUDGET: usize = topo::clearance::GATE_MAX_CELL_PAIRS;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The scalars a row builds its body at.
pub(crate) trait Scalar:
    Decide
    + Bounds
    + CertifiedBounds
    + topo::CertifiedPolicy
    + topo::AtRestPolicy<Finished = topo::AtRestBody<Self>>
    + topo::validate::ConstructionFacts
{
}
impl<
    T: Decide
        + Bounds
        + CertifiedBounds
        + topo::CertifiedPolicy
        + topo::AtRestPolicy<Finished = topo::AtRestBody<T>>
        + topo::validate::ConstructionFacts,
> Scalar for T
{
}

/// The middle of `x`'s bracket: `x` itself at `f64`.
fn mid<T: Bounds>(x: T) -> f64 {
    0.5 * (x.lo() + x.hi())
}

/// `loops` on the `xy` sketch plane, lifted to `T` and validated.
fn validated<T: Scalar>(loops: &[ProfileLoop<f64>]) -> ValidatedProfile<T> {
    Profile::new(SketchPlane::xy(), lifted(loops))
        .validate(tol())
        .unwrap()
}

/// Sketch loops lifted to `T`.
fn lifted<T: Real>(loops: &[ProfileLoop<f64>]) -> Vec<ProfileLoop<T>> {
    loops.iter().map(|l| l.fixture_at(T::from_f64)).collect()
}

/// A sketch plane lifted to `T`.
fn plane_at<T: Scalar>(place: &SketchPlane<f64>) -> SketchPlane<T> {
    SketchPlane::from_frame(geom_core::test_support::rigid(
        &place.placement().map(T::from_f64),
        tol(),
    ))
}

/// The sketch `y` axis, at `T`.
fn axis_y<T: Real>() -> RevolveAxis<T> {
    let a = crate::revolve_common::axis_y();
    RevolveAxis {
        origin: a.origin.map(T::from_f64),
        dir: a.dir.map(T::from_f64),
    }
}

/// The extrusion to the signed offset `d` along the sketch normal, at `T`.
fn to_offset<T: Real>(d: f64) -> Extrusion<T> {
    match crate::common::to_offset(d) {
        Extrusion::Distance { depth, side, .. } => Extrusion::straight(T::from_f64(depth), side),
        other => panic!("an offset is a distance: {other:?}"),
    }
}

/// A verified witness: two faces, a point on each (its bracket's middle),
/// and the upper end of their distance's bracket.
#[derive(Debug, Clone, Copy)]
struct Witness {
    a: FaceKey,
    b: FaceKey,
    pa: Point3<f64>,
    pb: Point3<f64>,
    d: f64,
}

fn surface<T: Real>(body: &Body<T>, f: FaceKey) -> Surface<T> {
    body.face_surface(f).unwrap().clone()
}

/// **The witness check**: the closest pair of the two cells' on-face
/// stations, evaluated afresh on the stored surfaces, decided at the
/// bound's own site.
fn verify<T: Scalar>(
    body: &Body<T>,
    bound: ClearanceBound,
) -> impl FnMut(Candidate<'_, '_, T>) -> Result<Witness, String> + '_ {
    move |candidate| {
        let (fa, fb) = candidate.faces();
        let (sa, sb) = (surface(body, fa), surface(body, fb));
        let (la, lb) = candidate.on_face_stations();
        let at = T::from_f64;
        let mut best: Option<(Witness, T)> = None;
        for &(au, av) in &la {
            let pa = sa.eval(at(au), at(av));
            for &(bu, bv) in &lb {
                let pb = sb.eval(at(bu), at(bv));
                let d = (pa - pb).norm();
                if best.is_none_or(|(w, _)| d.hi() < w.d) {
                    let w = Witness {
                        a: fa,
                        b: fb,
                        pa: pa.map(mid),
                        pb: pb.map(mid),
                        d: d.hi(),
                    };
                    best = Some((w, d));
                }
            }
        }
        let (w, d) = best.ok_or("no station")?;
        let definite = match decide(
            bound.predicate(),
            Margin::of(d - at(bound.lower().map_or(0.0, |lo| lo.lo()))),
            band(),
        ) {
            Ok(Sign::Negative) => true,
            Ok(Sign::Zero) => !bound.reads_one_sided(),
            _ => false,
        };
        if definite {
            Ok(w)
        } else {
            Err(format!("the closest station pair is {} apart", w.d))
        }
    }
}

/// **The injectivity question** over `faces` of `body` (every face when
/// `None`), at the default depth and `budget`.
fn injective<T: Scalar>(
    body: &Body<T>,
    faces: Option<Vec<FaceKey>>,
    budget: usize,
) -> BoundReport<Witness> {
    injective_on(&geometric(body), faces, budget)
}

/// A hand-built sheet tier 3's local battery refuses, with a first
/// finding whose text holds `finding`, on fixture facts
/// ([`topo::Geometric::fixture`]: none of tier 3's, no class and
/// no pole): construction state that is no body, which is all it can be
/// asked on. Red the day tier 3 passes it or refuses it another way.
fn sheet<'b, T: Scalar>(body: &'b Body<T>, finding: &str) -> topo::Geometric<'b, T> {
    match topo::geometric(body, tol()) {
        Ok(_) => panic!("tier 3 passes this sheet: ask it on its verdict"),
        Err(findings) => {
            let first = format!("{:?}", findings.first());
            assert!(
                first.contains(finding),
                "tier 3 refuses this sheet first with {first}, not {finding}"
            );
        }
    }
    topo::Geometric::fixture(body)
}

/// [`injective`] on the facts `of` holds for its body: tier 3's, or a
/// hand-built body's fixture facts ([`topo::Geometric::fixture`]).
fn injective_on<T: Scalar>(
    of: &topo::Geometric<'_, T>,
    faces: Option<Vec<FaceKey>>,
    budget: usize,
) -> BoundReport<Witness> {
    let body = of.body();
    let faces = faces.unwrap_or_else(|| body.faces().map(|(k, _)| k).collect());
    let windows = Side::windows_of(of, faces, Which::First).expect("every face has a window");
    let sweep = Sweep {
        bound: ClearanceBound::StrictlyPositive,
        band: band(),
        budgets: Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: budget,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    };
    let report = sweep.run(
        &windows,
        &windows,
        true,
        verify(body, ClearanceBound::StrictlyPositive),
    );
    assert!(
        report.receipt.holds(),
        "the receipt adds up: {:?}",
        report.receipt
    );
    report
}

/// A face pair count: every unordered pair, a face against itself
/// included.
fn pairs(n: usize) -> usize {
    n * (n + 1) / 2
}

/// The vertices of `f`'s loops.
fn vertices_of<T: Real>(body: &Body<T>, f: FaceKey) -> BTreeSet<VertexKey> {
    body.face(f)
        .unwrap()
        .loops()
        .map(|(lk, _, _)| lk)
        .flat_map(|l| match body.get_loop(l).unwrap().boundary {
            LoopBoundary::Empty { vertex } => vec![vertex],
            LoopBoundary::Cycle { first } => body
                .loop_cycle(first)
                .unwrap()
                .into_iter()
                .map(|he| body.get_half_edge(he).unwrap().start)
                .collect(),
        })
        .collect()
}

/// **The face pairs of `body` that share a vertex**, read off its
/// topology: every one touches, and on a body that holds each is
/// certified at least once — the cells holding the shared point always
/// touch, and a touching pair is discharged only by a certificate.
fn touching_pairs<T: Real>(body: &Body<T>) -> BTreeSet<(FaceKey, FaceKey)> {
    let faces: Vec<(FaceKey, BTreeSet<VertexKey>)> = body
        .faces()
        .map(|(k, _)| (k, vertices_of(body, k)))
        .collect();
    let mut out = BTreeSet::new();
    for (i, (f, a)) in faces.iter().enumerate() {
        for (g, b) in faces.iter().skip(i + 1) {
            if !a.is_disjoint(b) {
                out.insert((*f.min(g), *f.max(g)));
            }
        }
    }
    out
}

/// **Holds, every pair examined, and the touching ones certified ACROSS
/// faces**: the receipt has a root for every face pair the tree admits,
/// each face against itself discharged by kind or examined, and at least
/// one cross-face certificate for EACH face pair of `body` that shares
/// a vertex ([`touching_pairs`]). The per-pair floor is what goes red
/// if the sweep stops examining any one pair that shares a cell: the
/// monotone self-pairs a free-form face certifies, and the other pairs'
/// certificates, are no part of it.
fn assert_holds<T: Real>(what: &str, report: &BoundReport<Witness>, body: &Body<T>) {
    let r = report.receipt;
    let faces = body.faces().count();
    let touching = touching_pairs(body);
    println!(
        "[selfx] {what}: {:?} {r:?} {:?} touching pairs = {}",
        report.verdict,
        report.widths,
        touching.len()
    );
    assert!(
        matches!(report.verdict, BoundVerdict::Holds),
        "{what} is embedded: {r:?}"
    );
    assert!(
        r.candidates <= pairs(faces) && r.candidates >= faces + touching.len(),
        "{what}: every face against itself and every touching pair, and the pairs the tree \
         admits: {r:?}"
    );
    assert!(
        !touching.is_empty(),
        "{what}: the row is about touching faces"
    );
    let dropped = uncertified(report, &touching);
    assert!(
        dropped.is_empty(),
        "{what}: every face pair sharing a vertex is certified across faces, and these \
         {} of {} are not: {dropped:?} (certified across: {:?})",
        dropped.len(),
        touching.len(),
        report.across
    );
}

/// The pairs of `touching` the report certifies across nowhere.
fn uncertified(
    report: &BoundReport<Witness>,
    touching: &BTreeSet<(FaceKey, FaceKey)>,
) -> Vec<(FaceKey, FaceKey)> {
    touching
        .iter()
        .filter(|p| report.across.get(p).is_none_or(|&n| n == 0))
        .copied()
        .collect()
}

/// A verdict's class: `Holds`, `Violated`, or the refusal's arm — an
/// uncertified pair's certificate arm and the kind of cell it shares.
fn class<W>(verdict: &BoundVerdict<W>) -> String {
    match verdict {
        BoundVerdict::Holds => "Holds".to_owned(),
        BoundVerdict::Violated(_) => "Violated".to_owned(),
        BoundVerdict::Crossed(_) => "Crossed".to_owned(),
        BoundVerdict::Within(_) => "Within".to_owned(),
        BoundVerdict::Exceeded => "Exceeded".to_owned(),
        BoundVerdict::Refused(EngineRefusal::Uncertified { shared, arm, .. }) => {
            let cell = match shared {
                SharedCell::Vertex(_) => "vertex",
                SharedCell::Edge(_) => "edge",
                SharedCell::Face(_) => "face",
            };
            format!("Uncertified {arm:?} at a {cell}")
        }
        BoundVerdict::Refused(other) => {
            let named = format!("{other:?}");
            named
                .split(|c: char| !c.is_alphanumeric())
                .next()
                .unwrap_or_default()
                .to_owned()
        }
    }
}

/// **The row at `Interval` reads `f64`'s verdict class**, both receipts
/// printed.
fn same_class(what: &str, float: &BoundReport<Witness>, interval: &BoundReport<Witness>) {
    println!(
        "[rimscalar] {what}: f64 {} {:?} cornered = {} | Interval {} {:?} cornered = {}",
        class(&float.verdict),
        float.receipt,
        float.cornered,
        class(&interval.verdict),
        interval.receipt,
        interval.cornered
    );
    assert_eq!(
        class(&interval.verdict),
        class(&float.verdict),
        "{what}: the Interval body reads the f64 body's verdict class: {:?}",
        interval.verdict
    );
}

/// **The body holds at both scalars** ([`assert_holds`]), over every face,
/// in one verdict class; the `f64` report and the `Interval` one, for a
/// row's own pins.
fn holds_at_both(
    what: &str,
    float: Body<f64>,
    interval: Body<Interval>,
) -> [BoundReport<Witness>; 2] {
    let report = injective(&float, None, BUDGET);
    let twin = injective(&interval, None, BUDGET);
    same_class(what, &report, &twin);
    assert_holds(what, &report, &float);
    assert_holds(&format!("{what} at Interval"), &twin, &interval);
    [report, twin]
}

/// **A body of one face holds**, its self-pair discharged by kind: what
/// [`assert_holds`] reads of a body with no touching pair to examine (a
/// full revolve's ball, one sphere face). Red if it does not hold, if a
/// pair refuses, or if a face's self-pair is not discharged by kind.
fn holds_alone<T: Real>(what: &str, report: &BoundReport<Witness>, body: &Body<T>) {
    let r = report.receipt;
    assert!(
        matches!(report.verdict, BoundVerdict::Holds),
        "{what} is embedded: {r:?}"
    );
    assert_eq!(body.faces().count(), 1, "{what} is one face");
    assert_eq!(
        (r.candidates, r.refused, r.by_kind),
        (1, 0, 1),
        "{what}: its one face against itself, discharged by kind: {r:?}"
    );
}

// ------------------------------------------------------------ fixtures

/// A helix of `turns` revolutions, radius 1, `pitch` per revolution,
/// interpolated through 32 points a turn.
fn helix(turns: f64, pitch: f64) -> NurbsCurve3<f64> {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let n = ((32.0 * turns).ceil() as usize).max(32);
    let pts: Vec<Point3<f64>> = (0..=n)
        .map(|k| {
            let s = f64::from(u32::try_from(k).unwrap()) / f64::from(u32::try_from(n).unwrap());
            let a = TAU * turns * s;
            Point3::new(a.cos(), a.sin(), pitch * turns * s)
        })
        .collect();
    NurbsCurve3::<f64>::interpolate(&pts, 3).unwrap()
}

/// The wall of a sweep whose centre point is highest.
fn top_wall<T: Scalar>(lofted: &sweep::Lofted<T, Body<T>>) -> FaceKey {
    let centre = |f: FaceKey| {
        let s = surface(&lofted.body, f);
        let Surface::Nurbs(net) = &s else {
            panic!("a swept wall is NURBS")
        };
        let ((u0, u1), (v0, v1)) = (net.knot_values_u().domain(), net.knot_values_v().domain());
        let half = T::from_f64(0.5);
        mid(s.eval(half * (u0 + u1), half * (v0 + v1)).z)
    };
    lofted.side_faces[0]
        .iter()
        .flatten()
        .flatten()
        .flatten()
        .copied()
        .max_by(|&a, &b| centre(a).total_cmp(&centre(b)))
        .unwrap()
}

// ---------------------------------------------------------- the rows

/// **A 370° flat ribbon reads `Violated`.** A thin rectangle swept 370°
/// round a planar circle: its top wall is one NURBS face, flat, every
/// normal the same vector, lying over itself across the last 10°. A
/// normal-cone rule would discharge that face against itself at the
/// root; the monotone arm cannot, since the wall turns through 370°, so
/// the face splits until its two passes over the overlap are cells that
/// do not touch, and the distance test finds them coincident.
#[test]
fn a_370_degree_flat_ribbon_reads_violated() {
    fn ribbon<T: Scalar>() -> (BoundReport<Witness>, FaceKey) {
        let path = helix(370.0 / 360.0, 0.0);
        let place = plane_at(&normal_start_place(&path));
        let profile = lifted(&quad([
            (-0.1, -0.02),
            (0.1, -0.02),
            (0.1, 0.02),
            (-0.1, 0.02),
        ]));
        let swept =
            sweep::test_support::sweep_body_construction::<T>(&profile, place, &path, 48, 3, tol())
                .expect("the ribbon sweeps");
        let wall = top_wall(&swept);
        (injective(&swept.body, Some(vec![wall]), BUDGET), wall)
    }
    let (report, wall) = ribbon::<f64>();
    same_class("the ribbon", &report, &ribbon::<Interval>().0);
    println!("[selfx] ribbon: {:?} {:?}", report.verdict, report.receipt);
    let BoundVerdict::Violated(w) = report.verdict else {
        panic!("the ribbon overlaps itself: {:?}", report.verdict)
    };
    assert_eq!((w.a, w.b), (wall, wall), "one wall against itself");
    let azimuth = |p: Point3<f64>| p.y.atan2(p.x).to_degrees();
    for p in [w.pa, w.pb] {
        assert!(
            (-1.0..=11.0).contains(&azimuth(p)),
            "the witness lies where the wall passes twice: {w:?}"
        );
    }
    assert!(
        report.receipt.splits > 0,
        "the wall against itself was not discharged at its root: {:?}",
        report.receipt
    );
}

/// **The carvetail loft**: two pentagons at `z = 0` and `z = 1`,
/// lofted at `v_degree = 1`; joint 1 turns +170° in one section and
/// −170° in the other, so the ruled edges at its joints turn from convex
/// to concave along their length and tier 3 refuses the body
/// (`MixedDihedral`). It is asked on [`carved`]'s fixture facts.
fn carvetail<T: Scalar>() -> sweep::Lofted<T, Body<T>> {
    let places = [0.0, 1.0].map(|z| plane_at(&SketchPlane::xy_at(Point3::new(0.0, 0.0, z))));
    sweep::test_support::loft_body_unparted::<T>(&carvetail_sections(), &places, 1, tol())
        .expect("the carvetail's walls build")
}

/// [`carvetail`]'s two pentagons.
fn carvetail_sections<T: Scalar>() -> [Vec<ProfileLoop<T>>; 2] {
    let pent = |pts: [(f64, f64); 5]| {
        lifted(&[ProfileLoop::polygon(
            pts.iter().map(|&(x, y)| Point2::new(x, y)),
        )])
    };
    [
        pent([
            (0.0, 0.0),
            (2.0, 0.0),
            (0.03, 0.347),
            (-2.0, 1.0),
            (-2.0, -1.0),
        ]),
        pent([
            (0.0, 0.0),
            (2.0, 0.0),
            (0.03, -0.347),
            (3.0, -3.0),
            (3.0, 3.0),
        ]),
    ]
}

/// The [`carvetail`] body's fixture facts ([`sheet`]): tier 3 refuses
/// it first for a ruled edge whose dihedral changes sign along it, the
/// fold the body is built to hold.
fn carved<T: Scalar>(lofted: &sweep::Lofted<T, Body<T>>) -> topo::Geometric<'_, T> {
    sheet(&lofted.body, "MixedDihedral")
}

/// **The carvetail fold is refused on its two walls, at their seam, at
/// the pair budget, or before the walk by a part of one wall within the
/// band of the other, and never read as holding.** In the [`carvetail`]
/// loft wall 0 is the
/// plane `y = 0` over `0 ≤ x ≤ 2`, and wall 1 is the ruled patch
/// `(2 − 1.97 s, 0.347 s (1 − 2t), t)`, whose `y` changes sign at `t = ½`
/// for every `s > 0`. So wall 1 crosses wall 0 transversally along the
/// segment `z = ½`, `0.03 ≤ x ≤ 2`, from their seam at `(2, 0, ½)` into
/// wall 0's interior: a crossing off the seam, not only a wedge inverted
/// at it. The two walls share that seam, so their
/// cells are read by distance only to clear them; the crossing is
/// neither cleared nor certified, at both scalars. Where tier 3 reads the
/// seam an end (ε = 1e-6) the second-order arm refuses the pair
/// `Uncertified` at the seam; where it reads a crease the walk halves the
/// pair under the per-cell floor until the pair budget refuses the two
/// walls (`Budget { Pairs }`, the cost
/// `work/embed/a-routed-pair-the-certificate-never-certifies-walks-to-the-pair-budget.md`).
/// The change of side (`topo::injective::shown_to_cross`) does not
/// convict it: the crossed wall is NURBS, not a plane or a cylinder, so
/// no side of it is read
/// (`work/embed/a-crossing-between-free-form-faces-that-meet-has-no-side-to-read.md`).
#[test]
fn the_carvetail_fold_is_refused_at_its_seam_the_pair_budget_or_a_part_in_the_band_and_never_holds()
{
    fn fold<T: Scalar>() -> (sweep::Lofted<T, Body<T>>, Vec<FaceKey>) {
        let lofted = carvetail::<T>();
        // Walls 0 and 1: the two whose boundary holds the seam over (2, 0).
        let on_seam = |f: FaceKey| {
            let s = surface(&lofted.body, f);
            let Surface::Nurbs(net) = &s else {
                return false;
            };
            let ((u0, u1), (v0, _)) = (net.knot_values_u().domain(), net.knot_values_v().domain());
            [u0, u1].iter().any(|&u| {
                let p = s.eval(u, v0).map(mid);
                (p.x - 2.0).abs() < 1e-9 && p.y.abs() < 1e-9
            })
        };
        let walls: Vec<FaceKey> = lofted.side_faces[0]
            .iter()
            .flatten()
            .flatten()
            .flatten()
            .copied()
            .filter(|&f| on_seam(f))
            .collect();
        assert_eq!(walls.len(), 2, "two walls share the seam at (2, 0)");
        (lofted, walls)
    }
    let (lofted, walls) = fold::<f64>();
    let report = injective_on(&carved(&lofted), Some(walls.clone()), BUDGET);
    let (twin, twin_walls) = fold::<Interval>();
    same_class(
        "the fold",
        &report,
        &injective_on(&carved(&twin), Some(twin_walls), BUDGET),
    );
    println!("[selfx] fold: {:?} {:?}", report.verdict, report.receipt);
    let seam = lofted
        .body
        .edges()
        .map(|(k, _)| k)
        .find(|&k| {
            let [f, g] = topo::edge_faces(&lofted.body, k);
            walls.contains(&f) && walls.contains(&g) && f != g
        })
        .expect("the two walls share the seam");
    // The seam's class decides the reading: at ε = 1e-6 tier 3 reads the
    // seam an end, which the second-order arm refuses at the seam; at
    // 1e-9 and 1e-12 a crease, whose pair walks to the pair budget.
    match report.verdict {
        BoundVerdict::Refused(EngineRefusal::Uncertified {
            a,
            b,
            shared: SharedCell::Edge(at),
            arm: CertificateArm::SecondOrder,
            spent: None,
        }) if tol().eps() >= 1e-7 => assert!(
            walls.contains(&a) && walls.contains(&b) && a != b && at == seam,
            "the fold is refused on its two walls {walls:?} at their seam {seam:?}: {a:?} {b:?} {at:?}"
        ),
        BoundVerdict::Refused(EngineRefusal::Budget {
            stop: CellBudget::Pairs { .. },
            a,
            b,
        }) if tol().eps() < 1e-7 => assert!(
            walls.contains(&a) && walls.contains(&b) && a != b,
            "the fold is refused on its two walls {walls:?}: {a:?} {b:?}"
        ),
        // Or, before the walk, by name: a part of one wall off the seam
        // found within the band of the other (the fold lays them within
        // rounding of each other), the asks' finding.
        BoundVerdict::Refused(EngineRefusal::Sliver {
            a,
            b,
            near: Some(part),
            ..
        }) => assert!(
            walls.contains(&a) && walls.contains(&b) && a != b && part.length.1 < tol().eps(),
            "the fold is refused by a part of one wall in the band of the other: {a:?} {b:?} {part:?}"
        ),
        other => panic!(
            "the fold at ε = {:e} is refused on its two walls as its seam's class reads: {other:?}",
            tol().eps()
        ),
    }
}

/// **A revolved ball holds**: a half disc revolved a full turn about
/// its diameter is one sphere face, its one meridian walked out and
/// back, and it holds at both scalars. Cut into two lunes sharing their
/// two meridians and both poles, it holds again. Whole, the lunes meet
/// only on what they share, which the one-chart reading reads off their
/// whole windows (`topo`'s `clearance::one_sphere`), so nothing need
/// split. With one shared meridian cut at the equator, that reading
/// stops at the vertex in the meridian's middle, and each lune is read in
/// its own half turn, where the pair splits: so that body holds only
/// after it splits. Red if it holds without a split: a lune was then read
/// as holding nothing in its own window, on an extent off its sheet.
#[test]
fn a_revolved_ball_holds_and_its_lunes_are_read_in_their_own_windows() {
    fn ball<T: Scalar>() -> Body<T> {
        let p = |y: f64, b: f64| (Point2::new(0.0, y).map(T::from_f64), T::from_f64(b));
        revolved_about_y_at(vec![p(-1.0, 1.0), p(1.0, 0.0)], Revolution::Full, tol())
    }
    let (float, interval) = (ball::<f64>(), ball::<Interval>());
    let (report, twin) = (
        injective(&float, None, BUDGET),
        injective(&interval, None, BUDGET),
    );
    same_class("the one-face ball", &report, &twin);
    holds_alone("the one-face ball", &report, &float);
    holds_alone("the one-face ball at Interval", &twin, &interval);
    let mut lunes = ball::<f64>();
    crate::seam_region_common::two_lunes(&mut lunes, tol());
    let report = injective(&lunes, None, BUDGET);
    assert_holds("the two lunes", &report, &lunes);
    let meridian = lunes.edges().next().expect("a meridian").0;
    let (t0, t1) = lunes
        .get_curve_geom(lunes.get_edge(meridian).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap()
        .params();
    use topo::construction::Construct as _;
    lunes
        .split_edge(meridian, 0.5 * (t0 + t1), tol())
        .expect("the meridian is cut at the equator");
    // Tier 3 refuses the cut for its joinable vertex alone.
    let cut = sheet(&lunes, "JoinableVertexAtRest");
    let report = injective_on(&cut, None, BUDGET);
    assert_holds("the two lunes, a meridian cut", &report, &lunes);
    assert!(report.receipt.splits > 0, "{:?}", report.receipt);
}

/// **The two lunes of a large ball hold, read whole**: radii `180` and
/// `900`, the second near the session box. At the least ε the slack the
/// one-chart reading grants an angle spans two and ten tolerances there
/// (`topo`'s `injective::chart_slack`), but the lunes' own rows and joints
/// round within a float or two of each other and of the poles, which is
/// within the tolerance. Red at the least ε if the reading declines by the
/// slack and not by the angle that it concedes.
#[test]
fn the_two_lunes_of_a_large_ball_hold() {
    for r in [180.0, 900.0] {
        let p = |y: f64, b: f64| (Point2::new(0.0, y), b);
        let mut lunes: Body<f64> =
            revolved_about_y_at(vec![p(-r, 1.0), p(r, 0.0)], Revolution::Full, tol());
        crate::seam_region_common::two_lunes(&mut lunes, tol());
        let report = injective(&lunes, None, BUDGET);
        assert_holds("the two lunes of a large ball", &report, &lunes);
        assert_eq!(report.receipt.splits, 0, "R = {r}: {:?}", report.receipt);
    }
}

/// **The one-chart reading takes its concession at the ball's own
/// radius.** Three large balls, each turned about its axis and then cut
/// into its two lunes, so that the two rows of the cut's meridian are
/// stored a few floats apart. All hold. At the least ε such a gap can be
/// wider than the band at these radii, so some pair is split and holds on
/// its halves; at a wider ε each is read whole. Whether one ball splits is
/// its rows' rounding, so the row asks that one of the three does.
///
/// *Breaks if* the reading is given the radius 1, or none: at the least ε every
/// pair is then read whole too.
#[test]
fn large_turned_balls_are_read_at_their_own_radius() {
    use geom_core::{Affine3, Vec3};
    let mut splits = 0;
    for (r, turn) in [
        (460.133_862_604_475_5, -2.545_685_692_760_056_6),
        (600.0, 0.4259),
        (600.0, 2.4407),
    ] {
        let p = |y: f64, b: f64| (Point2::new(0.0, y), b);
        let ball: Body<f64> =
            revolved_about_y_at(vec![p(-r, 1.0), p(r, 0.0)], Revolution::Full, tol());
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 1.0, 0.0), turn);
        let turn = geom_core::test_support::rigid(&turn, tol());
        let mut lunes = topo::transform_rigid(&ball, &turn).unwrap();
        crate::seam_region_common::two_lunes(&mut lunes, tol());
        let report = injective(&lunes, None, BUDGET);
        assert_holds("the two lunes of a large turned ball", &report, &lunes);
        splits += report.receipt.splits;
    }
    assert_eq!(
        splits > 0,
        tol().eps() <= test_utils::least_eps(),
        "{splits} splits"
    );
}

/// **The flat cone**: the triangle `(0,0) (1,0) (0,k·ε)` revolved a full
/// turn about `y`, in the sketch plane turned by `turn` (as built when
/// `None`). The cone and the disc share the base circle and part at
/// about `k·ε` rad all the way round.
fn flat_cone<T: Scalar>(
    k: f64,
    turn: Option<([f64; 3], f64)>,
) -> Result<Body<T>, sweep::RevolveError> {
    let place = turn.map_or_else(SketchPlane::xy, |(about, angle)| {
        let m = sweep::test_support::turn_about([0.0; 3], about, angle);
        SketchPlane::from_frame(geom_core::test_support::rigid(&m.map(T::from_f64), tol()))
    });
    let h = k * tol().eps();
    let loops = [ProfileLoop::polygon(
        [(0.0, 0.0), (1.0, 0.0), (0.0, h)].map(|(x, y)| Point2::new(x, y)),
    )];
    let profile = Profile::new(place, lifted::<T>(&loops))
        .validate(tol())
        .expect("the flat triangle is a profile");
    revolve(&profile, axis_y(), Revolution::Full, tol()).map(|r| r.body.into_body())
}

/// The turns the flat cone rows ask.
const FLAT_CONE_TURNS: [([f64; 3], f64); 4] = [
    ([0.0, 0.0, 1.0], 0.3),
    ([1.0, 0.0, 0.0], 0.7),
    ([1.0, 2.0, 3.0], 0.9),
    ([3.0, -1.0, 2.0], -1.3),
];

/// **A flat cone on its base disc holds in every pose**: [`flat_cone`] at
/// `k = 100`, parting from its disc at about `1e-7` rad, as built and in
/// each of [`FLAT_CONE_TURNS`], at `f64` and `Interval`. The cone's
/// departure off the disc's plane is read in the carrier's frame, so it
/// decides turned as it does as built. Red if the rate is read in world
/// coordinates again: two of the turns then walk to the pair budget
/// (65 533 splits) and the other two hold after 63 splits (measured with
/// the world jets met with their centred form), where read in the frame
/// the turns take 31, 23, 52 and 52 and as built 0. `k = 100`
/// is about the thinnest cone the revolve builds at `Interval` in every
/// one of these turns (95 builds, 90 is refused in one): thinner, the
/// contact reader refuses the profile
/// ([`a_flat_cone_thinner_than_the_contact_reader_reads_is_refused_at_interval_turned`]).
#[test]
fn a_flat_cone_on_its_base_holds_in_every_pose() {
    let cone = |turn| {
        (
            flat_cone::<f64>(100.0, turn).expect("the flat cone revolves"),
            flat_cone::<Interval>(100.0, turn).expect("the flat cone revolves at Interval"),
        )
    };
    let (float, interval) = cone(None);
    holds_at_both("the flat cone as built", float, interval);
    for turn in FLAT_CONE_TURNS {
        let (float, interval) = cone(Some(turn));
        holds_at_both(
            &format!("the flat cone turned by {turn:?}"),
            float,
            interval,
        );
    }
}

/// **A flat cone thinner than the contact reader reads is refused at
/// `Interval` turned**: [`flat_cone`] at `k = 25`, turned by `0.3` about
/// `z`, refuses at its profile as a sliver join, its rim vertex's touch
/// (`geom_brep::ContactRead::Touch`) undecided, though it parts from its disc at about
/// `2.5e-8` rad, past the band. At `f64` it builds and holds in every one
/// of [`FLAT_CONE_TURNS`]. The refusal is
/// `work/embedsmooth/a-turned-flat-cone-at-interval-is-refused-sliverjoin-by-the-contact-readers-touch.md`'s;
/// this row is red the day the reader decides it, and the flat cone row
/// above then wants its fixture back at this width.
#[test]
fn a_flat_cone_thinner_than_the_contact_reader_reads_is_refused_at_interval_turned() {
    match flat_cone::<Interval>(25.0, Some(FLAT_CONE_TURNS[0])) {
        Err(sweep::RevolveError::SliverJoin { escalation, .. }) => assert_eq!(
            escalation.diag().predicate,
            Some(geom_brep::ContactRead::Touch.erased()),
            "refused under the contact reader's touch"
        ),
        Err(other) => panic!(
            "refused another way: {}",
            other.render(geom_brep::recourse::Reading::Build)
        ),
        Ok(_) => panic!("the 25ε cone builds turned at Interval: re-pin it and the row above"),
    }
    for turn in FLAT_CONE_TURNS {
        let float = flat_cone::<f64>(25.0, Some(turn)).expect("the 25ε cone builds at f64");
        let report = injective(&float, None, BUDGET);
        assert_holds(&format!("the 25ε cone turned by {turn:?}"), &report, &float);
    }
}

/// **Half bodies of revolution hold in every pose**: a cone, a quarter
/// ball and a torus tube's half, each revolved a half turn about `y`, so
/// each has two plane end faces whose normals are square to the axis.
/// Across the meridian side an end face shares with the curved wall, the
/// wall leaves the end face's plane along its tangential leg, so the
/// departure's sign is `n·S_u`'s, read in the carrier's frame. Asked as
/// built, turned by `0.7` about `(2, 3, 6)/7` and by `0.3` about `z`, at
/// `f64` and `Interval`. Red if the tangential leg's sign is wrong (the
/// departures then contradict the end faces' turn) or the legs' `cos`
/// and `sin` are swapped (a departure at a vertex is then not certified):
/// the walk refuses either way.
#[test]
fn half_bodies_of_revolution_hold_in_every_pose() {
    use core::f64::consts::PI;
    fn half<T: Scalar>(kind: &str, pose: usize) -> Body<T> {
        let p =
            |x: f64, y: f64, b: f64| (Point2::new(T::from_f64(x), T::from_f64(y)), T::from_f64(b));
        let verts = match kind {
            "cone" => vec![p(0.0, 0.0, 0.0), p(1.1, 0.0, 0.0), p(0.0, 0.9, 0.0)],
            "ball" => vec![
                p(0.0, 0.0, 0.0),
                p(1.0, 0.0, (PI / 8.0).tan()),
                p(0.0, 1.0, 0.0),
            ],
            _ => vec![p(0.9, 0.0, 0.0), p(1.7, 0.0, 1.0)],
        };
        let body = revolved_about_y_at::<T>(verts, Revolution::Partial(T::from_f64(PI)), tol());
        let m = match pose {
            0 => return body,
            1 => geom_core::Affine3::rotation_about_axis(
                Point3::new(0.3, -0.2, 0.1),
                geom_core::Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
                0.7,
            ),
            _ => geom_core::Affine3::rotation_about_axis(
                Point3::new(0.0, 0.0, 0.0),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                0.3,
            ),
        };
        let rigid = geom_core::scalar_map::MapScalar::walked(
            &geom_core::test_support::rigid(&m, tol()),
            &geom_core::lift::Stated(T::from_f64),
        );
        topo::transform_rigid(&body, &rigid).expect("the half body turns")
    }
    for kind in ["cone", "ball", "torus"] {
        for pose in 0..3 {
            holds_at_both(
                &format!("the half {kind} in pose {pose}"),
                half::<f64>(kind, pose),
                half::<Interval>(kind, pose),
            );
        }
    }
}

/// **A cone holds**: the triangle `(0,0) (1,0) (0,1)` revolved a full
/// turn about `y` — one cone face, its meridian walked out from the apex
/// and back, sharing its closed rim with the base disc.
#[test]
fn a_revolved_cone_holds() {
    fn cone<T: Scalar>() -> Body<T> {
        let profile = validated::<T>(&[ProfileLoop::polygon(
            [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)].map(|(x, y)| Point2::new(x, y)),
        )]);
        revolve(&profile, axis_y(), Revolution::Full, tol())
            .unwrap()
            .body
            .into_body()
    }
    holds_at_both("the cone", cone::<f64>(), cone::<Interval>());
}

/// **The box `2 × 1` at depth `h = 1 ± 1e-2` holds at `Sym<Interval>`**:
/// a family, each plane the engine builds through a shared edge built
/// from that edge's own stored direction at the lane scalar.
#[test]
fn a_box_family_holds_at_sym_interval() {
    use geom_core::sym::with_session_rules;
    use geom_core::{ParamSymbol, Sym, SymBudget, SymRules};
    use sweep::ExtrudeSide;
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let ((), _) = with_session_rules(budget, SymRules::shipped(), || {
        let h: S = Sym::param(
            ParamSymbol::new(test_utils::symbol_id("h")),
            Interval::from_bounds(1.0 - 1e-2, 1.0 + 1e-2),
        );
        let profile = validated::<S>(&quad([(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]));
        let body = Body::clone(
            &extrude(&profile, Extrusion::straight(h, ExtrudeSide::Along), tol())
                .expect("the family extrudes")
                .body,
        );
        let report = injective(&body, None, BUDGET);
        assert_holds("the box at h = 1 ± 1e-2", &report, &body);
    });
}

/// **A pyramid holds**: a square base and an apex — four planar faces
/// meeting at the apex, two of each pair of opposite ones sharing only
/// that vertex.
#[test]
fn a_pyramid_holds() {
    fn pyramid<T: Scalar>() -> Body<T> {
        use topo::test_support::meeting::{Pose, posed_pyramid_at};
        posed_pyramid_at::<T>(
            &[
                [0.0, 0.0, 0.0],
                [1.0, 0.0, 0.0],
                [1.0, 1.0, 0.0],
                [0.0, 1.0, 0.0],
            ],
            [0.5, 0.5, 0.8],
            &Pose::rest(),
            tol(),
        )
        .into_body()
    }
    holds_at_both("the pyramid", pyramid::<f64>(), pyramid::<Interval>());
}

/// **An embedded triangle loft holds**: every wall shares a seam with
/// both others and a rim with each cap.
#[test]
fn an_embedded_triangle_loft_holds() {
    fn loft<T: Scalar>() -> Body<T> {
        let tri = |s: f64, turn: f64| {
            let p = |a: f64| Point2::new(s * (a + turn).cos(), s * (a + turn).sin());
            lifted(&[ProfileLoop::polygon(
                [0.0, TAU / 3.0, 2.0 * TAU / 3.0].map(p),
            )])
        };
        let sections = [tri(1.0, 0.0), tri(0.6, 0.3)];
        let places = [0.0, 1.0].map(|z| plane_at(&SketchPlane::xy_at(Point3::new(0.0, 0.0, z))));
        sweep::test_support::loft_body_construction::<T>(
            &sections,
            &places,
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        )
        .expect("the triangles loft")
        .body
    }
    holds_at_both("the triangle loft", loft::<f64>(), loft::<Interval>());
}

/// The lune between the internally tangent circles `(0,1) r 1` and
/// `(0,2) r 2`, `.cusp()` at the kiss.
fn lune() -> ProfileLoop<f64> {
    Open.at(Point2::new(0.0, 4.0))
        .angle(-core::f64::consts::FRAC_PI_2, tol())
        .unwrap()
        .line(2.0, tol())
        .unwrap()
        .turn(core::f64::consts::FRAC_PI_2, tol())
        .unwrap()
        .arc_to(
            End {
                p: Point2::new(0.0, 0.0),
            },
            tol(),
        )
        .unwrap()
        .cusp()
        .arc_to(End { p: Start }, tol())
        .unwrap()
        .into()
}

/// **A declared wedge-0 kiss holds by the second-order arm**: the lune
/// between the internally tangent circles `(0,1) r 1` and `(0,2) r 2`,
/// `.cusp()` at the kiss, extruded. The two walls meet along the kiss
/// strut with their outward normals opposed, so no first-order separator
/// parts them; they part at second order (relative curvature `1/2`). As
/// built at both scalars, and at `f64` in the program's poses.
#[test]
fn a_declared_wedge_0_kiss_holds_by_the_second_order_arm() {
    fn kiss<T: Scalar>() -> Body<T> {
        extrude(&validated::<T>(&[lune()]), to_offset(1.0), tol())
            .unwrap()
            .body
            .into_body()
    }
    holds_at_both("the kiss", kiss::<f64>(), kiss::<Interval>());
    crate::band_open_mixed_chain::embedded_in_every_pose(
        "the kiss",
        sweep::test_support::finished(
            "the kiss",
            extrude(&validated::<f64>(&[lune()]), to_offset(1.0), tol())
                .unwrap()
                .body,
            tol(),
        ),
    );
}

/// **A wedge-0 kiss between two spline walls holds by the quadric midway
/// between them**: the [`lune`] lofted between two sections, whose walls
/// are splines, so neither has a carrier to be read off. The two circles
/// `x² + y² = 2y` and `x² + y² = 4y` meet at the origin alone. In the
/// program's poses with the sections equal, and as built with the second
/// moved and turned, whose seam leans and whose walls' common normal turns
/// along it.
/// Refused at the root without the quadric.
///
/// At `Interval` no such loft is built to ask: an arc's weight is wider
/// than a point there, which the wall's door refuses. Red the day it
/// builds, to be asked here as well.
#[test]
fn a_lofted_wedge_0_kiss_holds_by_the_quadric_between_its_walls() {
    let loft = |top: SketchPlane<f64>| {
        let sections = [vec![lune()], vec![lune()]];
        sweep::loft_body::<f64>(
            &sections,
            &[SketchPlane::xy(), top],
            &sweep::LoftMatch::InOrder,
            1,
            tol(),
        )
        .expect("the lune lofts")
        .body
    };
    let up = SketchPlane::xy_at(Point3::new(0.0, 0.0, 1.0));
    let turned = SketchPlane::from_frame(geom_core::test_support::rigid(
        &(geom_core::Affine3::translation(geom_core::Vec3::new(0.3, 0.1, 1.0))
            * geom_core::Affine3::rotation_about_axis(
                Point3::origin(),
                geom_core::Vec3::new(0.0, 0.0, 1.0),
                0.2,
            )),
        tol(),
    ));
    crate::band_open_mixed_chain::embedded_in_every_pose("the lofted kiss", loft(up));
    let leaning = loft(turned).into_body();
    let report = injective(&leaning, None, BUDGET);
    println!("[selfx] leaning kiss: {:?}", report.receipt);
    assert_holds("the leaning kiss", &report, &leaning);
    let interval = sweep::test_support::loft_body_construction::<Interval>(
        &[lifted(&[lune()]), lifted(&[lune()])],
        &[SketchPlane::xy(), up].map(|p| plane_at(&p)),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    );
    assert!(
        format!("{:?}", interval.err()).contains("CarrierWeightNotAPoint"),
        "an arc loft builds at Interval: ask it as the f64 one is asked"
    );
}

/// **`clearance ≥ c` between scopes that share an edge is violated at
/// 0, on the shared cell**: two walls of an extruded square, each its
/// own scope. Their minimum separation is `[0, 0]`, naming the edge.
#[test]
fn clearance_between_scopes_sharing_an_edge_is_violated_at_zero() {
    fn walls<T: Scalar>() -> (Body<T>, FaceKey, FaceKey) {
        let profile = validated::<T>(&quad([(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]));
        let built = extrude(&profile, to_offset(1.0), tol()).unwrap();
        let walls = built.side_faces();
        let (fa, fb) = (walls[0][0], walls[0][1]);
        (built.body.into_body(), fa, fb)
    }
    fn apart<T: Scalar>(
        body: &Body<T>,
        fa: FaceKey,
        fb: FaceKey,
    ) -> (BoundReport<Witness>, Option<SharedCell>) {
        let side = |f| Side {
            body,
            faces: vec![f],
        };
        let (sa, sb) = (side(fa), side(fb));
        let (wa, wb) = (
            sa.windows(Which::First).unwrap(),
            sb.windows(Which::Second).unwrap(),
        );
        let bound = ClearanceBound::at_least(0.1);
        let sweep = Sweep {
            bound,
            band: band(),
            budgets: Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: BUDGET,
                max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        let mut met = None;
        let report = sweep.run(&wa, &wb, true, |candidate| {
            met = candidate.meeting();
            verify(body, bound)(candidate)
        });
        assert!(report.receipt.holds(), "{:?}", report.receipt);
        (report, met)
    }
    let (body, fa, fb) = walls::<f64>();
    let (report, met) = apart(&body, fa, fb);
    let (twin, ta, tb) = walls::<Interval>();
    same_class(
        "the scopes sharing an edge",
        &report,
        &apart(&twin, ta, tb).0,
    );
    let BoundVerdict::Violated(w) = report.verdict else {
        panic!(
            "two walls sharing an edge are 0 apart: {:?}",
            report.verdict
        )
    };
    assert!(w.d < 1e-12, "the witness is at 0: {w:?}");
    assert!(
        matches!(met, Some(SharedCell::Edge(_))),
        "named on the shared edge: {met:?}"
    );
    assert_eq!(
        topo::ClearanceRead::Margin,
        ClearanceBound::at_least(0.1).predicate()
    );
    let side = |f| Side {
        body: &body,
        faces: vec![f],
    };
    let m = min_separation(&side(fa), &side(fb), true, band(), Budgets::MIN_SEPARATION).unwrap();
    assert_eq!((m.lo(), m.hi()), (0.0, Some(0.0)), "{}", m.render());
    let meets = m.meets().expect("the scopes meet");
    assert!(matches!(meets.shared, SharedCell::Edge(_)), "{meets:?}");
}

// ---------------------------------------------- large curved bodies

/// **A full torus certifies by kind**: one face, `R = 2 > r = 1/2`.
#[test]
fn a_full_torus_certifies_by_kind() {
    fn torus<T: Scalar>() -> Body<T> {
        revolve(
            &validated::<T>(&[donut_profile()]),
            axis_y(),
            Revolution::Full,
            tol(),
        )
        .unwrap()
        .body
        .into_body()
    }
    let body = torus::<f64>();
    for report in holds_at_both("the torus", body.clone(), torus::<Interval>()) {
        assert_eq!(
            report.receipt.by_kind,
            body.faces().count(),
            "every torus face against itself discharged by kind, R > r decided: {:?}",
            report.receipt
        );
    }
}

/// The football of the spindle sheet `(R, 1)`, its centre `by` up the
/// axis ([`crate::revolve_common::football`]), revolved whole: two sheet
/// faces, each a π-band between meridians ending at both apexes.
fn football<T: Scalar>(big: f64, by: f64) -> Body<T> {
    let lp = crate::revolve_common::football(big, 1.0, by);
    revolve(&validated::<T>(&[lp]), axis_y(), Revolution::Full, tol())
        .unwrap()
        .body
        .into_body()
}

/// A horn's needle tip ([`crate::revolve_common::needle_tip`]), its arc
/// an eighth of the circle from the cusp, so it meets its disc at 45°,
/// not tangent.
fn needle<T: Scalar>() -> Body<T> {
    let lp = crate::revolve_common::needle_tip(core::f64::consts::FRAC_PI_4);
    revolve(&validated::<T>(&[lp]), axis_y(), Revolution::Full, tol())
        .unwrap()
        .body
        .into_body()
}

/// The spindle-sheet faces of `body`.
fn sheet_faces<T: Real>(body: &Body<T>) -> usize {
    body.faces()
        .filter(|&(k, _)| matches!(surface(body, k), Surface::Spindle { .. }))
        .count()
}

/// **Bodies on a spindle sheet hold at both scalars, each sheet face
/// against itself by kind**: the lemon and the apple, each one sheet
/// face from apex to apex, read at each apex as their chart's collapsed
/// side; and a horn's needle, its one sheet face reaching the horn's
/// cusp from one side only, so that no two of its points meet but at
/// the cusp, the chart's collapsed side (`topo::injective`'s premise
/// for discharging a horn's self-pair by kind). Red if a sheet face has
/// no window, if its self-pair is not discharged by kind, if a cell at
/// an apex is read as anything but the collapsed side, or if any of the
/// three does not hold.
#[test]
fn bodies_on_a_spindle_sheet_hold_by_kind_at_both_scalars() {
    for (what, float, interval) in [
        ("the lemon", football(-0.5, 0.0), football(-0.5, 0.0)),
        ("the apple", football(0.4, 0.0), football(0.4, 0.0)),
    ] {
        let (float, interval): (Body<f64>, Body<Interval>) = (float, interval);
        assert_eq!(sheet_faces(&float), 1, "{what} is one spindle sheet face");
        let (report, twin) = (
            injective(&float, None, BUDGET),
            injective(&interval, None, BUDGET),
        );
        same_class(what, &report, &twin);
        holds_alone(what, &report, &float);
        holds_alone(&format!("{what} at Interval"), &twin, &interval);
    }
    // The needle's sheet face meets its other face, so its touching pair
    // is read too, and its sheet face against itself is discharged by kind.
    let float = needle::<f64>();
    let sheets = sheet_faces(&float);
    assert_eq!(sheets, 1, "the needle is built on one spindle sheet face");
    for report in holds_at_both("the needle", float, needle::<Interval>()) {
        assert!(
            report.receipt.by_kind >= sheets,
            "the needle: its sheet face against itself discharged by kind: {:?}",
            report.receipt
        );
    }
}

/// **A revolved sheet is decided once, at its wall**: the revolve's wall
/// classifier mints the lemon's and the apple's sheet
/// (`geom::SpindleSheet`) on the run's band, its tube and then its three
/// ends each under its own row once, and the at-rest check and the
/// injectivity walk over the body decide none of them again. Two readings
/// of "decide": by name, the mint's four rows; by value, under any row,
/// the sphere end's and the horn end's margins `R` and `R − r`, spelled
/// as a reader spells them, at `f64` and at the `Interval` tier 3 reads
/// (`geom_core::k_stats::margin_watch`, bit for bit, within four ulps).
///
/// Its limits. A re-decision spelled otherwise, or read at an enclosure
/// wider than four ulps, escapes the watch; the injective arm has its own row at its door
/// (`topo`'s `a_spindle_sheet_is_injective_by_its_kind_and_decides_no_sheet`),
/// as has the chart arm's tube (`a_sheets_tube_arm_is_its_held_tube`).
/// Neither the tube `r` nor the far end's `R + r` is watched: they are the
/// radius of the sheet's meridian circles and of its equator, which a
/// reading of a point on them classifies (`geom_brep::PlacementRead::ChartPlacement` reads
/// the apple's equator at `1.4`). A re-decision of either alone is caught
/// here only under its own row; every retired reader decided the four
/// ends in order, so it classifies `R` and `R − r` after them.
///
/// Mutant: tier 3's retired range check, or the injective arm's, restored
/// under any row classifies a watched margin.
#[test]
fn a_revolved_sheet_is_decided_once_at_its_wall() {
    use geom_core::k_stats::{Bracket, margin_watch};
    let ends = [
        geom::SpindleEnd::Tube.erased(),
        geom::SpindleEnd::Far.erased(),
        geom::SpindleEnd::Sphere.erased(),
        geom::SpindleEnd::Horn.erased(),
    ];
    let rows = |log: Bracket| -> Vec<geom_core::Predicate> {
        log.finish()
            .verdicts
            .iter()
            .map(|v| v.predicate)
            .filter(|p| ends.contains(p))
            .collect()
    };
    for (what, big) in [("the lemon", -0.5), ("the apple", 0.4)] {
        let log = Bracket::open();
        let body = football::<f64>(big, 0.0);
        assert_eq!(rows(log), ends, "{what}: its wall decides its sheet once");
        let log = Bracket::open();
        // Each margin and the floats within four ulps of it: tier 3 reads
        // the body at `Interval` through a certified lift, whose bounds
        // sit an ulp or two outside the `f64` values.
        let near = |x: f64| {
            (1..=4).fold(vec![x], |mut out, k| {
                let (mut up, mut down) = (x, x);
                for _ in 0..k {
                    (up, down) = (up.next_up(), down.next_down());
                }
                out.extend([up, down]);
                out
            })
        };
        let watch = margin_watch::watch(&[near(big), near(big - 1.0)].concat());
        assert_eq!(topo::validate_geometric(&body, tol()), Ok(()), "{what}");
        holds_alone(what, &injective(&body, None, BUDGET), &body);
        let hits = watch.finish();
        assert_eq!(
            rows(log),
            [] as [geom_core::Predicate; 0],
            "{what}: an end decided again"
        );
        assert!(
            hits.is_empty(),
            "{what}: the sheet's range decided again: {hits:?}"
        );
    }
}

/// **The point door places a sheet face's interior**, at both scalars:
/// on the lemon and the apple, each one sheet face from apex to apex
/// (a full revolve's one band), a station short of its wrap edge and of
/// the apexes is `In` on that face, at every azimuth round the turn.
/// Red if a sheet's interior is unplaced or placed `Out` anywhere round
/// the turn.
#[test]
fn the_point_door_places_a_sheet_faces_interior_at_both_scalars() {
    fn placed<T: Scalar>(what: &str, big: f64) {
        let body = football::<T>(big, 0.0);
        let sheets: Vec<FaceKey> = body
            .faces()
            .map(|(k, _)| k)
            .filter(|&k| matches!(surface(&body, k), Surface::Spindle { .. }))
            .collect();
        let [sheet] = sheets[..] else {
            panic!("{what}: one sheet face, not {}", sheets.len());
        };
        let apex = geom::sheet_apex(big, 1.0).v;
        for u in [0.4, 1.5, 2.7, 3.6, 4.7, 5.9] {
            for v in [-0.95, -0.5, 0.0, 0.5, 0.95].map(|f| f * apex) {
                let got = topo::cell_region::station_region(&body, sheet, (u, v), band());
                assert!(
                    matches!(got, Some(topo::FaceContainment::In)),
                    "{what}: ({u}, {v}) is in the sheet face: {got:?}"
                );
            }
        }
    }
    for (what, big) in [("the lemon", -0.5), ("the apple", 0.4)] {
        placed::<f64>(&format!("{what} at f64"), big);
        placed::<Interval>(&format!("{what} at Interval"), big);
    }
}

/// `body`'s verdict door within a small budget, at `T`: a crossing
/// read `Crosses` where `crosses`, and never `Embedded` in any case.
/// Where the walk offers no pair whose stations coincide it refuses on
/// its budget: it probes a straddling pair only at a candidate's root
/// and at the depth floor
/// (`work/embedwalk/the-verdict-door-probes-a-crossing-only-at-a-candidates-root-and-the-depth-floor.md`).
fn crosses_at_both(what: &str, crosses: bool, float: &Body<f64>, interval: &Body<Interval>) {
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 1024,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    for (scalar, report) in [
        ("f64", embedding_within(float, budgets)),
        ("Interval", embedding_within(interval, budgets)),
    ] {
        let verdict = &report.verdict;
        assert!(
            !matches!(verdict, topo::clearance::Embedding::Embedded),
            "{what} cross at {scalar}: {report:?}"
        );
        assert!(
            !crosses || matches!(verdict, topo::clearance::Embedding::Crosses(_)),
            "{what} read their crossing at {scalar}: {report:?}"
        );
    }
}

/// A football of `R = first` and a copy of `R = copy` built `by` up its
/// axis, grafted in as a solid of its own: nothing in M is shared.
fn footballs_through<T: Scalar>(first: f64, copy: f64, by: f64) -> Body<T> {
    let mut folded = football::<T>(first, 0.0);
    topo::graft_disjoint(&mut folded, &football::<T>(copy, by)).expect("the copy grafts");
    folded
}

/// **Two footballs through one another never read embedded**, at both
/// scalars and through the verdict door: the football and a copy built
/// `by` up its axis, so their sheets meet on a circle. Moved `0.3` the
/// circle is near the sheets' widest; moved `1.2` the lemons' circle is
/// at `v = ±0.64`, about `0.61 v*`, on the first's upper half and the
/// copy's lower. The lemons moved `1.2` read the crossing; the others
/// refuse on the budget. Red if any reads `Embedded`, or the lemons
/// moved `1.2` read anything but `Crosses`.
#[test]
fn footballs_through_one_another_never_read_embedded() {
    for (big, by, crosses) in [(-0.5, 0.3, false), (-0.5, 1.2, true), (0.4, 1.2, false)] {
        crosses_at_both(
            &format!("the footballs of R = {big} moved {by}"),
            crosses,
            &footballs_through(big, big, by),
            &footballs_through(big, big, by),
        );
    }
}

/// **Footballs crossing a hair from an apex never read embedded**, at
/// both scalars: a football and a copy moved up its axis by just short
/// of the sum of their apex heights, so their sheets meet on a small
/// circle beside the first's upper apex and the copy's lower one. Each
/// reads `Crosses` where its circle stands farther than the band's
/// escalation from both apexes, and at least one case does at every ε.
/// Red if a sheet's window falls short of its apexes by more than the
/// nearest such circle stands from them.
///
/// Within the escalation of an apex the point door places no station of
/// the circle (its vertex contact is indeterminate there), so the
/// verifier has no witness to confirm and the case is held only to never
/// read `Embedded`.
#[test]
fn footballs_crossing_beside_an_apex_never_read_embedded() {
    let h = |big: f64| crate::revolve_common::half_length(big, 1.0);
    let mut read = 0;
    for (first, copy, short) in [
        (-0.5, -0.5, 1e-3),
        (-0.5, -0.9, 1e-3),
        (-0.9, -0.5, 1e-4),
        (-0.9, -0.5, 1e-5),
    ] {
        let by = (h(first) + h(copy)) * (1.0 - short);
        let (off, apex) = meeting_off_the_apexes(first, copy, by);
        let clear = off > band().escalate();
        read += usize::from(clear);
        crosses_at_both(
            &format!("footballs of R = {first} and {copy} moved {by}, meeting {off:e} off {apex}"),
            clear,
            &footballs_through(first, copy, by),
            &footballs_through(first, copy, by),
        );
    }
    assert!(
        read > 0,
        "no case's crossing stands clear of the band's escalation {:e}, so none is asked to read `Crosses`",
        band().escalate()
    );
}

/// How far the circle where [`footballs_through`]`(first, copy, by)`
/// meets stands from the nearer of the first's upper apex and the
/// copy's lower one, and which that is: the meridians' crossing on the
/// positive side, each the unit circle about `(R, 0)` and `(R, by)`.
fn meeting_off_the_apexes(first: f64, copy: f64, by: f64) -> (f64, &'static str) {
    let h = |big: f64| crate::revolve_common::half_length(big, 1.0);
    let (dx, dy) = (copy - first, by);
    let d = dx.hypot(dy);
    let off = (1.0 - (d / 2.0).powi(2)).sqrt() / d;
    let (x, y) = ((first + copy) / 2.0 + dy * off, by / 2.0 - dx * off);
    let (upper, lower) = (x.hypot(y - h(first)), x.hypot(y - (by - h(copy))));
    if upper <= lower {
        (upper, "the first's upper apex")
    } else {
        (lower, "the copy's lower apex")
    }
}

/// **A windowed tube holds across its caps' circles at both scalars**
/// (the tour's `tube_along_arc` wedge: `R = 2`, `r = 1/2`, the spine
/// from `1/4` to `7/4` rad). Each cap is a disc on two semicircles,
/// which meet where the two half-tube walls' seams land. A cap cell at
/// such a vertex has no presentation, so the pair is decided by the
/// cap's carrier against the wall alone, whose side on the shared
/// meridian is read off the meridian's closed form: the centred form's
/// error there shrinks only with the cell's length squared, and the
/// pair ran to the depth floor.
#[test]
fn a_windowed_tubes_caps_hold_against_its_walls_at_both_scalars() {
    fn tube<T: Scalar>() -> Body<T> {
        let at = T::from_f64;
        sweep::tube_along_arc(
            sweep::test_support::tube_frame(
                Point3::new(at(0.0), at(0.0), at(0.0)),
                geom_core::Vec3::new(at(0.0), at(1.0), at(0.0)),
                geom_core::Vec3::new(at(1.0), at(0.0), at(0.0)),
                tol(),
            ),
            at(2.0),
            sweep::TubeWindow::Arc {
                t0: at(0.25),
                t1: at(1.75),
            },
            at(0.5),
            tol(),
        )
        .expect("the wedge builds")
        .body
        .into_body()
    }
    holds_at_both("the windowed tube", tube(), tube());
}

/// **A stepped ring's floor holds against its end caps**: an L section
/// revolved three quarters of a turn about `y`. The step's floor is an
/// annulus, and its line edge on each end cap meets the floor's two rim
/// arcs. At the step's wall the cap is a reflex corner of two lines,
/// which no presentation reads, so the floor is presented through its
/// line–arc corner and the cap's plane separates it.
#[test]
fn a_stepped_rings_floor_holds_against_its_end_caps() {
    fn ring<T: Scalar>() -> Body<T> {
        let profile = validated::<T>(&[ProfileLoop::polygon(
            [
                (1.0, 0.0),
                (2.0, 0.0),
                (2.0, 1.0),
                (1.5, 1.0),
                (1.5, 0.5),
                (1.0, 0.5),
            ]
            .map(|(x, y)| Point2::new(x, y)),
        )]);
        let turn = Revolution::Partial(T::from_f64(1.5 * core::f64::consts::PI));
        revolve(&profile, axis_y(), turn, tol())
            .unwrap()
            .body
            .into_body()
    }
    holds_at_both("the stepped ring", ring(), ring());
}

/// `body` with tier 3's facts on it, which the question takes
/// ([`topo::geometric`]): a body tier 3's local battery refuses is not
/// asked, and the row that built it fails naming the findings. A body
/// split by hand across one surface (the two-arc lune's seam), which the
/// battery refuses for check 12 at exactly the edges the merge kills and
/// for nothing else, is asked on the facts the battery kept
/// ([`topo::test_support::geometric_but_mergeable`]).
fn geometric<T: Scalar>(body: &Body<T>) -> topo::Geometric<'_, T> {
    topo::geometric(body, tol()).unwrap_or_else(|_| {
        topo::test_support::geometric_but_mergeable(body, tol()).unwrap_or_else(|findings| {
            panic!("tier 3's local battery refuses this body, so it is not asked: {findings:?}")
        })
    })
}

/// The verdict door over every face of `body`, at the default budgets.
fn embedding<T: Scalar + geom_core::Certifies>(body: &Body<T>) -> topo::clearance::EmbeddingReport {
    embedding_within(
        body,
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    )
}

/// The verdict door over every face of `body`, within `budgets`.
fn embedding_within<T: Scalar + geom_core::Certifies>(
    body: &Body<T>,
    budgets: Budgets,
) -> topo::clearance::EmbeddingReport {
    topo::clearance::embedded(
        &geometric(body),
        body.faces().map(|(k, _)| k).collect(),
        band(),
        budgets,
    )
}

/// [`a_stepped_rings_floor_holds_against_its_end_caps`]' ring, at rest.
fn stepped_ring<T: Scalar>() -> topo::AtRestBody<T> {
    let profile = validated::<T>(&[ProfileLoop::polygon(
        [
            (1.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.5, 1.0),
            (1.5, 0.5),
            (1.0, 0.5),
        ]
        .map(|(x, y)| Point2::new(x, y)),
    )]);
    let turn = Revolution::Partial(T::from_f64(1.5 * core::f64::consts::PI));
    sweep::test_support::taken::<T>(
        revolve(&profile, axis_y(), turn, tol()).unwrap().body,
        tol(),
    )
    .expect("the ring is a finished body")
}

/// **The stepped ring is embedded with its thin cells read, where it
/// stands, turned and placed far off.** Its annuli meet the end caps on
/// radial lines, and a cell across such a line from its annulus reaches
/// it by rounding: the annulus's part of the cell is a rectangle with no
/// width, or one of rounding's, presented on the line. The cap's plane
/// separates it, read at the reach of the two faces. The same body turned
/// rigidly about a generic axis, and placed a hundred units from the
/// origin, reads the same, at both scalars. Red if a rectangle's own
/// width is what its departure is levered at, in any pose.
#[test]
fn a_stepped_ring_is_embedded_with_its_thin_cells_read_in_every_pose() {
    use geom_core::{Affine3, Vec3};
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let poses = [
        ("as built", Affine3::translation(Vec3::new(0.0, 0.0, 0.0))),
        (
            "turned about a generic axis",
            Affine3::rotation_about_axis(Point3::origin(), axis, 0.7),
        ),
        (
            "a hundred units off",
            Affine3::translation(Vec3::new(60.0, -80.0, 0.0)),
        ),
    ];
    for (pose, map) in poses {
        let float = moved(&stepped_ring::<f64>(), &map).into_body();
        let twin = moved(&stepped_ring::<Interval>(), &map).into_body();
        for (scalar, report) in [("f64", embedding(&float)), ("Interval", embedding(&twin))] {
            println!("[remeter] the stepped ring {pose} at {scalar}: {report:?}");
            assert!(
                matches!(report.verdict, topo::clearance::Embedding::Embedded),
                "the stepped ring {pose} at {scalar} is embedded: {report:?}"
            );
        }
    }
}

/// **Two stepped rings through one another cross.** The ring and a copy
/// moved `0.3` along `z`, grafted in as a solid of its own: the copy's
/// faces pass through the first ring's beside the radial lines whose
/// cells the row above reads, and its end caps lie in the first ring's.
/// The two solids share nothing in M, so nothing a departure reads can
/// part them. Red if the verdict is anything but a crossing, at either
/// scalar.
#[test]
fn two_stepped_rings_through_one_another_cross() {
    fn folded<T: Scalar>() -> Body<T> {
        use geom_core::{Affine3, Vec3};
        let ring = stepped_ring::<T>();
        let mut folded = ring.clone().into_body();
        let over = Affine3::translation(Vec3::new(0.0, 0.0, 0.3)).map(T::from_f64);
        let rigid = geom_core::test_support::rigid(&over, tol());
        let copy = topo::transform_rigid(&ring, &rigid).unwrap();
        topo::graft_disjoint(&mut folded, &copy).expect("the copy grafts");
        folded
    }
    for (scalar, report) in [
        ("f64", embedding(&folded::<f64>())),
        ("Interval", embedding(&folded::<Interval>())),
    ] {
        println!("[remeter] two stepped rings at {scalar}: {report:?}");
        assert!(
            matches!(report.verdict, topo::clearance::Embedding::Crosses(_)),
            "the two rings cross at {scalar}: {report:?}"
        );
    }
}

/// A cone that owns its apex, cut through its axis: the triangle
/// `(0, 0), (1.1, 0), (0, 0.9)` revolved half a turn about `y`, at rest.
/// Its cone face meets each cut plane along a ruling from the apex.
fn half_cone<T: Scalar>() -> topo::AtRestBody<T> {
    half_cone_of(1.1)
}

/// [`half_cone`] of another base radius.
fn half_cone_of<T: Scalar>(radius: f64) -> topo::AtRestBody<T> {
    let profile = validated::<T>(&[ProfileLoop::polygon(
        [(0.0, 0.0), (radius, 0.0), (0.0, 0.9)].map(|(x, y)| Point2::new(x, y)),
    )]);
    let turn = Revolution::Partial(T::from_f64(core::f64::consts::PI));
    sweep::test_support::taken::<T>(
        revolve(&profile, axis_y(), turn, tol()).unwrap().body,
        tol(),
    )
    .expect("the half cone is a finished body")
}

/// The verdict door over every face of a finished body, reading the
/// facts it carries ([`topo::AtRestBody::geometric`]).
fn embedding_of_finished<T: Scalar + geom_core::Certifies>(
    body: &topo::AtRestBody<T>,
) -> topo::clearance::EmbeddingReport {
    topo::clearance::embedded(
        &body.geometric(),
        body.faces().map(|(k, _)| k).collect(),
        band(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    )
}

/// `body` in a named pose, by the finished body's own move doors, so the
/// facts it carries are the ones its finish kept and none is read again.
fn in_named_pose<T: Scalar>(body: topo::AtRestBody<T>, pose: &str) -> topo::AtRestBody<T> {
    use geom_core::{Affine3, Vec3};
    use topo::FinishedBody;
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let rigid = |m: Affine3<f64>| geom_core::test_support::rigid(&m.map(T::from_f64), tol());
    match pose {
        "as built" => body,
        "turned about a generic axis" => body
            .moved(
                &rigid(Affine3::rotation_about_axis(Point3::origin(), axis, 0.7)),
                tol(),
            )
            .expect("a turn keeps it finished"),
        "a hundred units off" => body
            .moved(
                &rigid(Affine3::translation(Vec3::new(60.0, -80.0, 0.0))),
                tol(),
            )
            .expect("a placement in the box keeps it finished"),
        "mirrored" => {
            let across = topo::Reflection::across(
                Point3::new(0.1, -0.2, 0.3).map(T::from_f64),
                axis.map(T::from_f64),
                tol(),
            )
            .unwrap();
            body.mirrored(&across, tol())
                .expect("a mirror keeps it finished")
        }
        _ => unreachable!("{pose}"),
    }
}

/// The poses a body row is read in.
const FOUR_POSES: [&str; 4] = [
    "as built",
    "turned about a generic axis",
    "mirrored",
    "a hundred units off",
];

/// **A stepped ring holds in every pose on the facts it carries.** The
/// ring's creases, its seams and its narrow faces' runs are tier 3's,
/// kept at its finish; turned, mirrored and placed a hundred units out
/// by the finished body's own move doors, it is asked on those facts and
/// none is read again. At both scalars.
///
/// Red if a class or a run is not a fact of the shape up to isometry: a
/// mirror swaps an edge's two sides and turns its walk about, and a run
/// read off coordinates would move with a placement.
#[test]
fn a_stepped_ring_holds_in_every_pose_on_its_carried_facts() {
    for pose in FOUR_POSES {
        for (scalar, report) in [
            (
                "f64",
                embedding_of_finished(&in_named_pose(stepped_ring::<f64>(), pose)),
            ),
            (
                "Interval",
                embedding_of_finished(&in_named_pose(stepped_ring::<Interval>(), pose)),
            ),
        ] {
            println!("[verdict-read] the stepped ring {pose} at {scalar}: {report:?}");
            assert!(
                matches!(report.verdict, topo::clearance::Embedding::Embedded),
                "the stepped ring {pose} at {scalar} is embedded: {report:?}"
            );
        }
    }
}

/// **A rod cut short and a stub across it at a right angle are embedded
/// in every pose**, each of their four booleans. The rod of radius 1
/// about `z`, its axis stored a hundred units long and cut to the brick
/// `[−2, 2]³`, and the stub of radius 1 along `y` from `½` to `2`, both
/// seams turned `0.4` about their axes, so no coordinate of either is on
/// the dyadic grid; the stub's walls meet the rod's in two ellipses. A
/// rod wall's cell beside a ruling, the ellipse through it and no vertex
/// in reach, is read by the ruling, the ellipse decided on its face side
/// (`injective::beside_line`); a cell at a ruling's corner with the other
/// ellipse through it by the corner (`injective::corner_beside`).
/// At `f64` only: the booleans build at the point scalar.
///
/// Red if a cell holding two walls and no vertex is left `Local`
/// (`beside_curve`'s last arm), as it was: the pair splits to the floor
/// and the body refuses.
#[test]
fn a_cut_rod_and_a_right_angle_stub_are_embedded_in_every_pose() {
    use crate::common::germ_pair::{cyl, spin};
    let t = tol();
    let phi = 0.4;
    let z = geom_core::Vec3::new(0.0, 0.0, 1.0);
    let rod = spin(&cyl(1.0, 1e2), z, phi);
    let cutter = sweep::test_support::finished(
        "the cutter",
        sweep::test_support::brick::<f64>((-2.0, 2.0), (-2.0, 2.0), (-2.0, 2.0), t),
        t,
    );
    let rod = sweep::test_support::finished("the rod", rod, t);
    let cut = topo::intersect(&rod, &cutter, t).expect("the cut rod");
    let cut = cut.body().expect("the cut is a body").body.clone();
    let stub = {
        let lp = profile::circle(Point2::new(0.0, 0.0), 1.0, t).unwrap();
        let plane = SketchPlane::xy_at(Point3::new(0.0, 0.0, 0.5));
        let profile = Profile::new(plane, vec![lp.into()]).validate(t).unwrap();
        let depth = Extrusion::straight(1.5, sweep::ExtrudeSide::Along);
        let body = extrude(&profile, depth, t).unwrap().body;
        spin(
            &spin(&body, z, phi),
            geom_core::Vec3::new(1.0, 0.0, 0.0),
            -core::f64::consts::FRAC_PI_2,
        )
    };
    let (a, b) = (
        sweep::test_support::finished("the cut rod", cut, t),
        sweep::test_support::finished("the stub", stub, t),
    );
    for (op, built) in [
        ("∪", topo::union(&a, &b, t)),
        ("∩", topo::intersect(&a, &b, t)),
        ("rod ∖ stub", topo::subtract(&a, &b, t)),
        ("stub ∖ rod", topo::subtract(&b, &a, t)),
    ] {
        let body = built
            .unwrap_or_else(|e| panic!("{op} builds: {e:?}"))
            .body()
            .unwrap_or_else(|| panic!("{op} is a body"))
            .body
            .clone();
        let body = sweep::test_support::finished(op, body, t);
        for pose in FOUR_POSES {
            let report = embedding_of_finished(&in_named_pose(body.clone(), pose));
            println!("[converging-walls] the rod and stub {op} {pose}: {report:?}");
            assert!(
                matches!(report.verdict, topo::clearance::Embedding::Embedded),
                "the rod and stub {op} {pose} is embedded: {report:?}"
            );
        }
    }
}

/// The stepped ring's shape with no coordinate on the dyadic grid: its
/// inner radius `0.7`, its floor at `0.13`, its step a third up, turned
/// through `1.3π`.
fn stepped_ring_off_the_grid<T: Scalar>() -> topo::AtRestBody<T> {
    let third = 1.0 / 3.0;
    let profile = validated::<T>(&[ProfileLoop::polygon(
        [
            (0.7, 0.13),
            (1.9, 0.13),
            (1.9, 1.13),
            (1.9 - third, 1.13),
            (1.9 - third, 0.13 + third),
            (0.7, 0.13 + third),
        ]
        .map(|(x, y)| Point2::new(x, y)),
    )]);
    let turn = Revolution::Partial(T::from_f64(1.3 * core::f64::consts::PI));
    sweep::test_support::taken::<T>(
        revolve(&profile, axis_y(), turn, tol()).unwrap().body,
        tol(),
    )
    .expect("the ring is a finished body")
}

/// A stepped drum on its axis, no coordinate on the dyadic grid: radius
/// `0.7` up to a third above its floor at `0.13`, a third from there to
/// `1.13`, turned the whole way round. Its caps are discs and its step
/// an annulus, each bounded by whole circles.
fn stepped_drum_off_the_grid<T: Scalar>() -> topo::AtRestBody<T> {
    let third = 1.0 / 3.0;
    let profile = validated::<T>(&[ProfileLoop::polygon(
        [
            (0.0, 0.13),
            (0.7, 0.13),
            (0.7, 0.13 + third),
            (third, 0.13 + third),
            (third, 1.13),
            (0.0, 1.13),
        ]
        .map(|(x, y)| Point2::new(x, y)),
    )]);
    sweep::test_support::taken::<T>(
        revolve(&profile, axis_y(), Revolution::Full, tol())
            .unwrap()
            .body,
        tol(),
    )
    .expect("the drum is a finished body")
}

/// **Bodies built off the dyadic grid hold in every pose.** The
/// stepped ring and a stepped drum, built at `0.7`, `0.13` and thirds
/// so that no stored coordinate is exact, as built, turned, mirrored
/// and placed a hundred units out, at both scalars. The drum's caps are
/// discs, which span their rims (a rim crosses a half-plane on the axis
/// once), and its step is an annulus, which does not; each face's run
/// is read from enclosures that are nowhere a point. Each wall of the
/// drum is one cylinder face, so no pair of faces meets across a wall's
/// seam.
///
/// Red if a run, a class or a crossing's side is decided by a stored
/// value agreeing with another rather than by an enclosure.
#[test]
fn bodies_built_off_the_dyadic_grid_hold_in_every_pose() {
    use topo::clearance::Embedding;
    for pose in FOUR_POSES {
        for (what, scalar, report) in [
            (
                "ring",
                "f64",
                embedding_of_finished(&in_named_pose(stepped_ring_off_the_grid::<f64>(), pose)),
            ),
            (
                "ring",
                "Interval",
                embedding_of_finished(&in_named_pose(
                    stepped_ring_off_the_grid::<Interval>(),
                    pose,
                )),
            ),
            (
                "drum",
                "f64",
                embedding_of_finished(&in_named_pose(stepped_drum_off_the_grid::<f64>(), pose)),
            ),
            (
                "drum",
                "Interval",
                embedding_of_finished(&in_named_pose(
                    stepped_drum_off_the_grid::<Interval>(),
                    pose,
                )),
            ),
        ] {
            println!("[verdict-read] the off-grid {what} {pose} at {scalar}: {report:?}");
            assert!(
                matches!(report.verdict, Embedding::Embedded),
                "the off-grid {what} {pose} at {scalar} is embedded: {report:?}"
            );
        }
    }
}

/// A unit plate with one top edge bevelled: the bevel `width` wide,
/// falling from the top at the angle `phi`, extruded one unit.
fn bevelled_plate<T: Scalar>(width: f64, phi: f64) -> Result<Body<T>, String> {
    let drop = width * phi.tan();
    let profile = Profile::new(
        SketchPlane::xy(),
        lifted::<T>(&[ProfileLoop::polygon(
            [
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 1.0 - drop),
                (1.0 - width, 1.0),
                (0.0, 1.0),
            ]
            .map(|(x, y)| Point2::new(x, y)),
        )]),
    )
    .validate(tol())
    .map_err(|e| format!("the profile: {e:?}"))?;
    let built = extrude(&profile, to_offset(1.0), tol()).map_err(|e| format!("extrude: {e:?}"))?;
    sweep::test_support::taken::<T>(built.body, tol())
        .map(topo::AtRestBody::into_body)
        .map_err(|e| format!("the finish: {e:?}"))
}

/// **No body is built whose bevel is inside the band at its own
/// width, and one past it holds.** The plate's bevel, `1e-4` wide,
/// falling from the top at an angle whose sine times that width is:
/// - half the band: through the profile door it is refused at the
///   junction between the top and the bevel (`PathJunctionTurn`, its
///   turn in band);
/// - three times the band: built, and embedded.
///
/// The certificate signs the bevel against the top by its side, at any
/// width (the unit row
/// `a_strip_inside_the_band_is_certified_by_its_side_at_a_wide_wedge`).
/// A face in the band at its far side is a knife edge's, which no
/// profile door builds: `topo`'s `near_run_bodies` builds them by Euler
/// operators, and the asks beside what two faces share refuse them.
///
/// Red if a bevel inside the band builds, or if the built one is not
/// embedded.
#[test]
fn a_bevel_inside_the_band_is_not_built_and_one_past_it_holds() {
    let k = band().escalate();
    let width = 1e-4;
    let inside = bevelled_plate::<f64>(width, 0.5 * k / width);
    assert!(
        inside
            .as_ref()
            .is_err_and(|e| e.contains("PathJunctionTurn")),
        "a bevel inside the band is refused at the profile door: {:?}",
        inside.map(|_| "built")
    );
    let body = bevelled_plate::<f64>(width, 3.0 * k / width).expect("a bevel past the band");
    let report = embedding(&body);
    assert!(
        matches!(report.verdict, topo::clearance::Embedding::Embedded),
        "{report:?}"
    );
}

/// **A cone that owns its apex, cut through its axis, holds in every
/// pose.** Tier 3 classes each ruling a convex crease and keeps one
/// extent for it (the narrower face's run from the ruling's line, 0.70
/// against the cone's 1.39), which does not shrink toward the apex as
/// the cone's curvature radius does; the apex is the vertex tier 3
/// placed it at, by key, and the cells at its collapsed side are read
/// there. As built, turned, mirrored and a hundred units out, at both
/// scalars.
///
/// Red if a pose refuses while another holds, if the apex is found by
/// anything but the verdict's key, or if a ruling's extent is read off
/// the cone's own cell.
#[test]
fn a_cone_cut_through_its_axis_holds_at_its_apex_in_every_pose() {
    for pose in FOUR_POSES {
        for (scalar, report) in [
            (
                "f64",
                embedding_of_finished(&in_named_pose(half_cone::<f64>(), pose)),
            ),
            (
                "Interval",
                embedding_of_finished(&in_named_pose(half_cone::<Interval>(), pose)),
            ),
        ] {
            println!("[verdict-read] the half cone {pose} at {scalar}: {report:?}");
            assert!(
                matches!(report.verdict, topo::clearance::Embedding::Embedded),
                "the half cone {pose} at {scalar} is embedded: {report:?}"
            );
        }
    }
}

/// **Two half cones through one another cross.** The half cone and a
/// copy moved `0.2` along `x`, grafted in as a solid of its own: the
/// copy's cone face and cut planes pass through the first's beside its
/// rulings and its apex, where the row above reads tier 3's classes and
/// extents. Nothing a departure reads parts two solids, so the verdict
/// is a crossing. The door finds it at the walk's root, before any cell
/// is split or signed (measured on PR 8840's fix pass): the two shells
/// share no cell, so they are parted by distance alone, and the row
/// guards that they are never read embedded, not any certificate arm.
/// Red if it is anything else, at either scalar.
#[test]
fn two_half_cones_through_one_another_cross() {
    fn folded<T: Scalar>() -> Body<T> {
        use geom_core::{Affine3, Vec3};
        let cone = half_cone::<T>();
        let mut folded = cone.clone().into_body();
        let over = Affine3::translation(Vec3::new(0.2, 0.0, 0.0)).map(T::from_f64);
        let rigid = geom_core::test_support::rigid(&over, tol());
        let copy = topo::transform_rigid(&cone, &rigid).unwrap();
        topo::graft_disjoint(&mut folded, &copy).expect("the copy grafts");
        folded
    }
    for (scalar, report) in [
        ("f64", embedding(&folded::<f64>())),
        ("Interval", embedding(&folded::<Interval>())),
    ] {
        println!("[verdict-read] two half cones at {scalar}: {report:?}");
        assert!(
            matches!(report.verdict, topo::clearance::Embedding::Crosses(_)),
            "the two half cones cross at {scalar}: {report:?}"
        );
    }
}

/// **Half cones through one another cross at every opening**, near the
/// least ε, where the lattice holds no common point and the search for
/// one ([`topo::clearance`]'s `coincidence`) decides whether the crossing
/// is seen. Two pairs of stations, mirror images, stand exactly as near
/// each other there: one leads to the crossing and one stalls off the
/// face. Red where the search starts from the first of them alone, whose
/// choice is then a rounding's: near the least ε eleven of the twelve
/// run out of cells.
#[test]
fn half_cones_through_one_another_cross_at_every_opening() {
    fn folded<T: Scalar>(radius: f64) -> Body<T> {
        use geom_core::{Affine3, Vec3};
        let cone = half_cone_of::<T>(radius);
        let mut folded = cone.clone().into_body();
        let over = Affine3::translation(Vec3::new(0.2, 0.0, 0.0)).map(T::from_f64);
        let rigid = geom_core::test_support::rigid(&over, tol());
        let copy = topo::transform_rigid(&cone, &rigid).unwrap();
        topo::graft_disjoint(&mut folded, &copy).expect("the copy grafts");
        folded
    }
    let budgets = || Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 4096,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    let mut missed = Vec::new();
    for i in 0..6 {
        let radius = 1.1 + 0.07 * f64::from(i);
        for (scalar, report) in [
            ("f64", embedding_within(&folded::<f64>(radius), budgets())),
            (
                "Interval",
                embedding_within(&folded::<Interval>(radius), budgets()),
            ),
        ] {
            if !matches!(report.verdict, topo::clearance::Embedding::Crosses(_)) {
                missed.push(format!("radius {radius} at {scalar}: {:?}", report.verdict));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

/// **A quarter ball holds with its caps read at each pole**: a half
/// disc revolved a quarter turn about its diameter. Each cap is a lens,
/// the diameter and the semicircle meeting at both poles, so a cell
/// holding the whole cap is not presented, and one holding a single pole
/// is read through its corner there.
#[test]
fn a_quarter_balls_lens_caps_hold_read_at_each_pole() {
    fn lune<T: Scalar>() -> Body<T> {
        let p = |y: f64, b: f64| (Point2::new(0.0, y).map(T::from_f64), T::from_f64(b));
        revolved_about_y_at(
            vec![p(-0.3, 0.0), p(0.3, -1.0)],
            Revolution::Partial(T::from_f64(core::f64::consts::FRAC_PI_2)),
            tol(),
        )
    }
    holds_at_both("the quarter ball", lune(), lune());
}

/// **The two-arc lune** of `torax_axial`, at `T`: a half disc of radius
/// 0.3 revolved a quarter turn about its diameter, its arc split at the
/// latitude `phi` by a seam cut by hand (the revolve ends with the merge
/// that makes the run one wall). Two faces of one sphere either side of
/// the seam: construction state, which tier 3 refuses at rest (check 12)
/// and which `injective` reads.
fn two_arc_lune<T: Scalar>(phi: f64) -> Body<T> {
    use crate::common::latitude_seam::latitude_on_partial_wall_at;
    let r = 0.3_f64;
    let quarter = -(core::f64::consts::PI / 8.0).tan();
    let at = |a: f64| Point2::new(r * a.cos(), r * a.sin());
    let arcs = if phi == 0.0 {
        vec![
            (Point2::new(0.0, -r), 0.0),
            (Point2::new(0.0, r), quarter),
            (at(0.0), quarter),
        ]
    } else {
        vec![(Point2::new(0.0, -r), 0.0), (Point2::new(0.0, r), -1.0)]
    };
    let profile = validated::<T>(&[profile::test_support::bulge_loop(arcs)]);
    let mut body = revolve(
        &profile,
        axis_y(),
        Revolution::Partial(T::from_f64(core::f64::consts::FRAC_PI_2)),
        tol(),
    )
    .expect("the lune revolves")
    .body
    .into_body();
    let sphere = body
        .faces()
        .find(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Sphere { .. })))
        .expect("the sphere wall")
        .1
        .surface;
    latitude_on_partial_wall_at(&mut body, sphere, at(phi), core::f64::consts::FRAC_PI_2);
    body
}

/// **The two-arc lune as the revolve builds it**, at `T`: the half disc
/// of [`two_arc_lune`] split at the equator, revolved a quarter turn,
/// and no seam cut: the revolve's closing merge makes the two quarter
/// arcs' walls one sphere face, so the body is finished and `shell`
/// takes it.
fn door_lune<T: Scalar>() -> Body<T> {
    let r = 0.3_f64;
    let quarter = -(core::f64::consts::PI / 8.0).tan();
    let profile = validated::<T>(&[profile::test_support::bulge_loop(vec![
        (Point2::new(0.0, -r), 0.0),
        (Point2::new(0.0, r), quarter),
        (Point2::new(r, 0.0), quarter),
    ])]);
    revolve(
        &profile,
        axis_y(),
        Revolution::Partial(T::from_f64(core::f64::consts::FRAC_PI_2)),
        tol(),
    )
    .expect("the lune revolves")
    .body
    .into_body()
}

/// **The lune the revolve builds hollows at `Interval`.** The two-arc
/// lune's profile revolved a quarter turn is one sphere face now (the
/// revolve's closing merge glues the two quarter arcs' walls), with no
/// latitude seam, and `shell` at `Interval` hollows it by 0.05 to a
/// tier-3-valid body of two shells. The seamed lune whose `Interval`
/// shell refused at `Departure` (EMBEDCORNER's
/// `a-lunes-cavity-refuses-its-shell-at-interval`) is construction state
/// since check 12, which `shell` does not take; this is what an
/// `Interval` hollow of the same profile does today. Red if it refuses.
#[test]
fn the_revolve_built_lune_hollows_at_interval() {
    let solid = door_lune::<Interval>();
    let shelled = topo::shell(
        &sweep::test_support::finished("the lune", solid, tol()),
        Interval::from_f64(0.05),
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| panic!("the Interval shell hollows the lune: {e:?}"));
    let out = Body::clone(&shelled.body);
    assert_eq!(out.shells().count(), 2, "outer and cavity");
    assert_eq!(
        topo::validate_geometric(&out, tol()),
        Ok(()),
        "tier 3 at Interval"
    );
}

/// **The two-arc lune's hollow** by `t`: the hollow `shell` builds of
/// [`two_arc_lune`], assembled by hand at construction state
/// (`common::latitude_seam::split_hollow`), since `shell` takes a
/// finished operand and the seam's two faces are not one (check 12).
/// The rows that read it are the injectivity walk's over the cavity's
/// sphere halves either side of the seam, which `injective` reads on any
/// body.
fn two_arc_lune_hollow<T: Scalar>(phi: f64, t: f64) -> Body<T> {
    crate::common::latitude_seam::split_hollow(&two_arc_lune::<T>(phi), T::from_f64(t))
}

/// **A two-arc lune's hollow holds, its cavity's sphere read in its
/// caps' poses**: a half disc whose arc is split at the equator,
/// revolved a quarter turn about its diameter, its equator seam cut by
/// hand (`torax_axial`'s two-arc lune), then hollowed by 0.05 at
/// construction state (`common::latitude_seam::split_hollow`: the seam's
/// two faces are one by check 12, so `shell` does not take it). The
/// cavity's caps stand 0.05 off the axis, in the planes `x = 0.05` and
/// `z = −0.05`, so each meets the cavity's sphere in a circle off the
/// sphere's axis, which its stored chart has no coordinate line for.
/// Each sphere face is read beside a cap's circle in the chart about
/// that cap's normal, where the circle is a parallel and the equator a
/// meridian. Red if no pose reads them: the cavity's sphere halves then
/// refuse `Uncertified` across the equator, and each cap against each
/// sphere half beside its circle.
#[test]
fn a_two_arc_lunes_hollow_holds_its_cavity_read_in_its_caps_poses() {
    use crate::common::latitude_seam::latitude_on_partial_wall;
    use profile::test_support::bulge_loop;
    let r = 0.3_f64;
    let quarter_arc = -(core::f64::consts::PI / 8.0).tan();
    let profile = Profile::new(
        SketchPlane::xy(),
        vec![bulge_loop(vec![
            (Point2::new(0.0, -r), 0.0),
            (Point2::new(0.0, r), quarter_arc),
            (Point2::new(r, 0.0), quarter_arc),
        ])],
    )
    .validate(tol())
    .expect("the two-arc lune's cross-section validates");
    let mut body = revolve(
        &profile,
        axis_y(),
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        tol(),
    )
    .expect("the two-arc lune revolves")
    .body
    .into_body();
    let sphere = body
        .faces()
        .find(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Sphere { .. })))
        .expect("the sphere wall")
        .1
        .surface;
    latitude_on_partial_wall(
        &mut body,
        sphere,
        Point2::new(r, 0.0),
        core::f64::consts::FRAC_PI_2,
    );
    // `shell` takes a finished operand, which the hand-cut seam is not
    // (check 12): the hollow it builds, assembled by hand.
    let hollow = crate::common::latitude_seam::split_hollow(&body, 0.05);
    let spheres = hollow
        .faces()
        .filter(|(k, _)| matches!(hollow.face_surface(*k), Ok(Surface::Sphere { .. })))
        .count();
    assert_eq!(spheres, 4, "two sphere halves outside, two in the cavity");
    let report = injective(&hollow, None, BUDGET);
    assert_holds("the two-arc lune's hollow", &report, &hollow);
}

/// **The two-arc lune holds at both scalars, its seam at the equator or
/// off it**: [`two_arc_lune`] solid, its arc split at the latitudes 0,
/// 0.4 and −0.3. Off the equator the seam is a small circle, a meridian
/// of neither cap's pose. Red if a lune refuses at either scalar, or
/// the two read different classes.
#[test]
fn a_two_arc_lune_holds_at_both_scalars() {
    for phi in [0.0, 0.4, -0.3] {
        holds_at_both(
            &format!("the lune split at {phi}"),
            two_arc_lune(phi),
            two_arc_lune(phi),
        );
    }
}

/// **The two-arc lune's hollow holds at both scalars, in every
/// placement, its seam on or off the equator**: the hollow assembled at
/// construction state ([`two_arc_lune_hollow`]), split at the latitudes
/// 0, 0.4 and −0.3 and hollowed by 0.05, asked as built (its radius 0.3,
/// shell 0.05 and off-equator latitudes already off the dyadic grid),
/// turned about a generic axis, a hundred units out, moved by a
/// non-dyadic offset and mirrored across a generic plane, each placement
/// moved as a body.
///
/// On the equator, at `Interval`, a cap stuck at one pole of its lens
/// meets a cavity sphere half stuck at the other, each in a cell holding
/// both: the pair is split, and a cell pair at either pole is certified
/// by the stuck face's carrier over the other face presented there. Off
/// the equator the seam is a small circle, a parallel of the stored chart
/// and a meridian of neither cap's pose; at each end it meets a cavity
/// cap's circle, a parallel of that cap's pose alone. The stored chart
/// reads such a corner by the seam's parallel, the cap's circle read off
/// its carrier by the chart's own inverse and decided to leave the
/// parallel onto the face's side.
///
/// Red if two parts stuck at different vertices are refused without a
/// split (the `Interval` shell's own certificate then refuses
/// `CavityUncertified`), or, off the equator, if the seam's corner is
/// read by no chart (the cavity's two sphere halves then refuse
/// `Departure` across the seam).
#[test]
fn a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement() {
    use geom_core::{Affine3, Vec3};
    use topo::clearance::Embedding;
    fn placed<T: Scalar + geom_core::Certifies>(phi: f64, scalar: &str) {
        let hollow = two_arc_lune_hollow::<T>(phi, 0.05);
        let moved = |m: &Affine3<f64>| {
            let rigid = geom_core::test_support::rigid(m, tol()).fixture_at(T::from_f64);
            topo::transform_rigid(&hollow, &rigid).expect("the hollow moves")
        };
        let turned = moved(&Affine3::rotation_about_axis(
            Point3::new(0.3, -0.2, 0.1),
            Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
            0.7,
        ));
        let out = moved(&Affine3::translation(Vec3::new(60.0, -70.0, 40.0)));
        let off_grid = moved(&Affine3::translation(Vec3::new(
            1.0 / 3.0,
            -1.0 / 7.0,
            1.0 / 11.0,
        )));
        let mirrored = mirrored_across(
            &hollow,
            [0.2, 0.1, -0.3],
            [3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0],
        );
        for (pose, body) in [
            ("as built", hollow),
            ("turned", turned),
            ("a hundred units out", out),
            ("moved off the dyadic grid", off_grid),
            ("mirrored", mirrored),
        ] {
            let report = door(&body, DEFAULT_MAX_CELL_DEPTH, BUDGET);
            assert!(
                matches!(report.verdict, Embedding::Embedded),
                "the hollow split at {phi}, {pose}, at {scalar}: embedded: {:?} {:?}",
                report.verdict,
                report.receipt
            );
        }
    }
    for phi in [0.0, 0.4, -0.3] {
        placed::<f64>(phi, "f64");
        placed::<Interval>(phi, "Interval");
    }
}

/// The two-arc lune's hollow with a ball of radius 0.02 grafted into its
/// wall, the ball's sphere `depth` past the cavity's sphere (radius 0.25)
/// along `dir`: a crossing where `depth` is positive, a gap where it is
/// negative, a tangency at an interior point of the cavity's sphere face
/// at zero.
fn lune_with_a_ball<T: Scalar>(dir: [f64; 3], depth: f64) -> Body<T> {
    let mut body = two_arc_lune_hollow::<T>(0.0, 0.05);
    let n = (dir[0] * dir[0] + dir[1] * dir[1] + dir[2] * dir[2]).sqrt();
    let rho = 0.02;
    let k = (0.25 + rho - depth) / n;
    let p = |y: f64, bulge: f64| (Point2::new(T::zero(), T::from_f64(y)), T::from_f64(bulge));
    let ball = topo::transform_rigid(
        &revolved_about_y_at::<T>(vec![p(-rho, 1.0), p(rho, 0.0)], Revolution::Full, tol()),
        &geom_core::RigidMotion::translation(
            geom_core::Vec3::new(dir[0] * k, dir[1] * k, dir[2] * k).map(T::from_f64),
        )
        .expect("a translation"),
    )
    .expect("the ball moves");
    topo::graft_disjoint_all_keyed(&mut body, &ball).expect("the ball grafts");
    body
}

/// A direction onto the cavity's sphere at `(x, y)`, below the equator
/// plane `z = 0`.
fn onto_the_cavity(x: f64, y: f64) -> [f64; 3] {
    [x, y, -(0.0625_f64 - x * x - y * y).sqrt()]
}

/// **A ball crossing the lune's posed cavity sphere is never read
/// embedded**: [`lune_with_a_ball`] just past the cavity cap `x = 0.05`,
/// off the equator, where the cavity's sphere is read in the cap's pose,
/// crossing by 5e-2, 1e-3 and 1e-6; and straddling the cap's circle
/// itself, by 1e-2 and 1e-4; and touching it, tangent at an interior
/// point of the sphere face. The ask ends at its first finding, so a
/// placement is told the crossing or a refusal met before it. Measured
/// at ε = 1e-9, 1e-6 and 1e-12: the straddle by 1e-2 reads `Violated`
/// at each, and so does the crossing by 5e-2 except at 1e-6; the
/// shallower crossings, the straddle by 1e-4 and the touch run out of
/// depth on the ball's face against the cavity's first. Red if a pose
/// reads a crossing or a touch embedded, or if no placement is told the
/// crossing, which would say no pose reads one. At both scalars.
#[test]
fn a_ball_crossing_or_touching_the_lunes_posed_cavity_sphere_reads_violated() {
    never_embedded::<f64>("f64");
    never_embedded::<Interval>("Interval");
}

/// [`a_ball_crossing_or_touching_the_lunes_posed_cavity_sphere_reads_violated`]
/// at one scalar.
fn never_embedded<T: Scalar>(scalar: &str) {
    let near = onto_the_cavity(0.06, 0.1);
    let on_circle = onto_the_cavity(0.05, 0.1);
    let mut told = 0;
    for (dir, depth) in [
        (near, 5e-2),
        (near, 1e-3),
        (near, 1e-6),
        (on_circle, 1e-2),
        (on_circle, 1e-4),
        (near, 0.0),
    ] {
        let body = lune_with_a_ball::<T>(dir, depth);
        let report = injective(&body, None, BUDGET);
        println!("{scalar}: {dir:?} by {depth:e}: {:?}", report.verdict);
        assert!(
            matches!(
                report.verdict,
                BoundVerdict::Violated(_) | BoundVerdict::Refused(_)
            ),
            "{scalar}: {dir:?} by {depth:e}: {:?}",
            report.verdict
        );
        told += usize::from(matches!(report.verdict, BoundVerdict::Violated(_)));
    }
    assert!(told > 0, "{scalar}: some placement is told the crossing");
}

/// **A ball clear of the lune's posed cavity sphere holds**:
/// [`lune_with_a_ball`] just past the cavity cap `x = 0.05`, short of the
/// cavity's sphere by 5e-3 and 1e-4. Red if a pose's extent or touch
/// drops a gap.
#[test]
fn a_ball_clear_of_the_lunes_posed_cavity_sphere_holds() {
    for gap in [5e-3, 1e-4] {
        let dir = onto_the_cavity(0.06, 0.1);
        holds_at_both(
            &format!("a gap of {gap:e}"),
            lune_with_a_ball(dir, -gap),
            lune_with_a_ball(dir, -gap),
        );
    }
}

/// **A ball less two tilted half-spaces holds, its larger cap read in a
/// pose**: the unit ball less the slabs above `z = 0.3` turned about `x`
/// by 0.5 and by −0.9, whose circles meet on the sphere. The boolean
/// charts the sphere face about one circle's axis, so the other is off
/// it, and the face — the sphere less both small caps — holds a pole of
/// that circle's pose: the circle lifts to an arc of a parallel, the
/// loop wraps the azimuth, and the pose grants the face no extent
/// ([`topo::test_support::posed_extents_holding`]); its cells are read on
/// the rectangle's own sheet. Red if a pose grants the face an extent,
/// or the ball refuses.
#[test]
fn a_ball_less_two_tilted_half_spaces_holds_its_larger_cap_read_in_a_pose() {
    let p = |y: f64, bulge: f64| (Point2::new(0.0, y), bulge);
    let fin = |b| sweep::test_support::finished("the cut", b, tol());
    let mut body =
        revolved_about_y_at::<f64>(vec![p(-1.0, 1.0), p(1.0, 0.0)], Revolution::Full, tol());
    for angle in [0.5, -0.9] {
        let slab = lune_moved(
            &sweep::test_support::brick((-3.0, 3.0), (-3.0, 3.0), (0.3, 3.0), tol()),
            [1.0, 0.0, 0.0],
            angle,
            [0.0; 3],
        );
        let cut = topo::boolean::subtract(&fin(body), &fin(slab), tol()).expect("the ball is cut");
        body = Body::clone(&cut.body().expect("a body").body);
    }
    let cap = body
        .faces()
        .find(|(k, _)| matches!(body.face_surface(*k), Ok(Surface::Sphere { .. })))
        .expect("the sphere face")
        .0;
    let poses = topo::test_support::posed_extents_holding(&body, cap, [1.0, 0.0, 0.0], band())
        .expect("the face lifts");
    assert!(
        !poses.is_empty() && poses.iter().all(Option::is_none),
        "a pose about an off-axis circle, granting no extent: {poses:?}"
    );
    assert_holds("the larger cap", &injective(&body, None, BUDGET), &body);
}

/// **A lune's cap pushed through another's reads `Violated`**: two
/// two-arc lune hollows in one body, the second moved 0.1 along `x`, so
/// its cap `z = 0` runs through the first's cavity and wall. Within one
/// lune neither cap can be pushed through the other: a revolve past a
/// turn is refused (`FullRangeAngle`) and the shell builds no cavity
/// whose caps cross. Red if the crossing reads embedded.
#[test]
fn a_lunes_cap_pushed_through_anothers_reads_violated() {
    fn crossed<T: Scalar>(scalar: &str) {
        let hollow = two_arc_lune_hollow::<T>(0.0, 0.05);
        let mut body = Body::clone(&hollow);
        let other = topo::transform_rigid(
            &hollow,
            &geom_core::RigidMotion::translation(
                geom_core::Vec3::new(0.1, 0.0, 0.0).map(T::from_f64),
            )
            .expect("a translation"),
        )
        .expect("the lune moves");
        topo::graft_disjoint_all_keyed(&mut body, &other).expect("the lunes graft");
        let report = injective(&body, None, BUDGET);
        assert!(
            matches!(report.verdict, BoundVerdict::Violated(_)),
            "{scalar}: the caps cross: {:?}",
            report.verdict
        );
    }
    crossed::<f64>("f64");
    crossed::<Interval>("Interval");
}

/// **A sphere face's poses are built once per ask**: the walk over the
/// two-arc lune's hollow reads thousands of cells of its cavity's sphere
/// halves in their caps' poses, and each face builds each pose's lifted
/// boundary, its extent included, once (`Windows::posed_builds`): no more
/// than the two cap circles' poses per face, whatever the cells. Red if
/// a pose is rebuilt per cell, as it was when a cell's store held it.
#[test]
fn a_sphere_faces_poses_are_built_once_per_ask() {
    let body = two_arc_lune_hollow::<f64>(0.0, 0.05);
    let of = geometric(&body);
    let windows = Side::windows_of(&of, body.faces().map(|(k, _)| k).collect(), Which::First)
        .expect("every face has a window");
    let sweep = Sweep {
        bound: ClearanceBound::StrictlyPositive,
        band: band(),
        budgets: Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    };
    let report = sweep.run(
        &windows,
        &windows,
        true,
        verify(&body, ClearanceBound::StrictlyPositive),
    );
    assert!(
        matches!(report.verdict, BoundVerdict::Holds),
        "{:?}",
        report.verdict
    );
    let builds = windows.posed_builds();
    assert!(
        builds.iter().all(|&(_, n)| n <= 2),
        "each face builds each pose once: {builds:?} over {} cells discharged",
        report.receipt.discharged
    );
    assert!(
        builds.iter().filter(|&&(_, n)| n > 0).count() >= 2,
        "the cavity's sphere halves are posed: {builds:?}"
    );
}

/// Two unit balls `dx` apart along `x`, intersected: a lens of two
/// spheres meeting in a circle about the `x` axis, off both spheres'
/// stored axis `y`.
fn two_ball_lens<T: Scalar>(dx: f64) -> Body<T> {
    let p = |y: f64, bulge: f64| (Point2::new(0.0, y).map(T::from_f64), T::from_f64(bulge));
    let ball =
        || revolved_about_y_at::<T>(vec![p(-1.0, 1.0), p(1.0, 0.0)], Revolution::Full, tol());
    let moved = topo::transform_rigid(
        &ball(),
        &geom_core::RigidMotion::translation(geom_core::Vec3::new(
            T::from_f64(dx),
            T::zero(),
            T::zero(),
        ))
        .expect("a translation"),
    )
    .expect("the ball moves");
    let fin = |b| sweep::test_support::finished("the ball", b, tol());
    let lens = topo::boolean::intersect(&fin(ball()), &fin(moved), tol()).expect("the balls meet");
    Body::clone(&lens.body().expect("a body").body)
}

/// **A lens of two spheres holds at both scalars, read in its circle's
/// poses**: [`two_ball_lens`] at `dx` 0.7, 1 and 1.3. Each sphere face is
/// bounded by the circle about `x`, which neither sphere's stored chart
/// reads as a line, so its cells beside the circle are read in the
/// circle's pose. At `Interval` the row shows the walk reaches a pose:
/// its windows build one (`Windows::posed_builds` above zero), which
/// says a cell asked for it, not which cells a pose answered. The one
/// body of these rows that reaches a pose at the `Interval` scalar. Red
/// if either scalar refuses, they differ in class, or the `Interval`
/// walk builds no pose.
#[test]
fn a_lens_of_two_spheres_holds_at_both_scalars_read_in_its_poses() {
    for dx in [0.7, 1.0, 1.3] {
        holds_at_both(
            &format!("the lens {dx} apart"),
            two_ball_lens(dx),
            two_ball_lens(dx),
        );
        let body = two_ball_lens::<Interval>(dx);
        let of = geometric(&body);
        let windows = Side::windows_of(&of, body.faces().map(|(k, _)| k).collect(), Which::First)
            .expect("every face has a window");
        let sweep = Sweep {
            bound: ClearanceBound::StrictlyPositive,
            band: band(),
            budgets: Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: BUDGET,
                max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        let _ = sweep.run(
            &windows,
            &windows,
            true,
            verify(&body, ClearanceBound::StrictlyPositive),
        );
        let built: usize = windows.posed_builds().iter().map(|&(_, n)| n).sum();
        assert!(
            built > 0,
            "the lens {dx} apart: the Interval walk builds a pose"
        );
    }
}

/// The six turns the two-arc lune's hollow was refused under before a
/// pose granted its extent: about `y` by 0.1, 0.7 and 2.0, about `x` by
/// 0.3, about `(1, 1, 1)` by 1.0 and about `z` by 1.2.
const LUNE_TURNS: [([f64; 3], f64); 6] = [
    ([0.0, 1.0, 0.0], 0.1),
    ([0.0, 1.0, 0.0], 0.7),
    ([0.0, 1.0, 0.0], 2.0),
    ([1.0, 0.0, 0.0], 0.3),
    ([1.0, 1.0, 1.0], 1.0),
    ([0.0, 0.0, 1.0], 1.2),
];

/// `body` turned about `axis` by `angle`, then moved by `by`.
fn lune_moved(body: &Body<f64>, axis: [f64; 3], angle: f64, by: [f64; 3]) -> Body<f64> {
    let a = geom_core::UnitVec3::new(
        geom_core::Vec3::new(axis[0], axis[1], axis[2]),
        geom_core::test_support::StandIn::Reading,
        band(),
    )
    .expect("a turn axis");
    let turned = topo::transform_rigid(
        body,
        &geom_core::RigidMotion::rotation(a, angle).expect("a turn"),
    )
    .expect("the lune turns");
    topo::transform_rigid(
        &turned,
        &geom_core::RigidMotion::translation(geom_core::Vec3::new(by[0], by[1], by[2]))
            .expect("a translation"),
    )
    .expect("the lune moves")
}

/// **Every face point a sphere face's pose grants an extent for lies in
/// it**: points of the face's sphere along a Fibonacci spiral of 2,000
/// directions, those [`topo::curved_face_containment`] places inside the
/// face, each read in every pose that grants the face an extent
/// ([`topo::test_support::posed_extents_holding`]). Panics on a point an
/// extent leaves out; returns how many (point, pose) readings it made, so
/// a row that granted nothing is seen to.
fn posed_extents_hold_its_points(what: &str, body: &Body<f64>) -> usize {
    let mut read = 0;
    for (fk, _) in body.faces() {
        let Ok(Surface::Sphere { frame, radius }) = body.face_surface(fk) else {
            continue;
        };
        let center = frame.origin();
        let n = 2000;
        for i in 0..n {
            #[allow(clippy::cast_precision_loss)]
            let (z, t) = (
                1.0 - (2.0 * i as f64 + 1.0) / n as f64,
                i as f64 * core::f64::consts::PI * (3.0 - 5.0_f64.sqrt()),
            );
            let w = (1.0 - z * z).sqrt();
            let q = [
                center.x + radius.get() * w * t.cos(),
                center.y + radius.get() * w * t.sin(),
                center.z + radius.get() * z,
            ];
            let inside = topo::curved_face_containment(
                body,
                fk,
                geom_core::Point3::new(q[0], q[1], q[2]),
                band(),
            );
            if !matches!(inside, Ok(Some(topo::FaceContainment::In))) {
                continue;
            }
            let holds = topo::test_support::posed_extents_holding(body, fk, q, band())
                .unwrap_or_else(|| panic!("{what}: face {fk:?} lifts"));
            for (j, h) in holds.into_iter().enumerate() {
                match h {
                    Some(true) => read += 1,
                    Some(false) => panic!(
                        "{what}: face {fk:?}'s pose {j} grants an extent leaving out its point {q:?}"
                    ),
                    None => {}
                }
            }
        }
    }
    read
}

/// **The two-arc lune's hollow holds turned six ways, and its poses'
/// extents hold its faces**: the hollow of
/// [`a_two_arc_lunes_hollow_holds_its_cavity_read_in_its_caps_poses`]
/// turned by each of [`LUNE_TURNS`], each of which it refused under
/// before a pose granted its extent (`Uncertified` at the root, a cell
/// beside a cap's circle read `Local` at every depth). The extent is what
/// reads the cells beside the circle from outside the face `Missed`. Red
/// if a pose's extent is not granted, leaves out a face point, or a turn
/// refuses.
///
/// To grant no extent is a sound answer, and whether one is granted hangs
/// on a last bit
/// (`work/oneround/stored-latitude-circles-a-few-ulps-off-their-sphere-fall-back-to-the-cell-in-a-pose.md`).
/// The six turns are ones that grant it, so that the extents are read at
/// all. One that stops granting is no defect of the extent.
#[test]
fn a_two_arc_lunes_hollow_holds_turned_six_ways() {
    let hollow = two_arc_lune_hollow::<f64>(0.0, 0.05);
    assert!(
        posed_extents_hold_its_points("the hollow", &hollow) > 0,
        "the hollow's poses grant an extent"
    );
    for (axis, angle) in LUNE_TURNS {
        let what = format!("the hollow turned about {axis:?} by {angle}");
        let body = lune_moved(&hollow, axis, angle, [0.0; 3]);
        assert!(
            posed_extents_hold_its_points(&what, &body) > 0,
            "{what}: an extent is granted"
        );
        assert_holds(&what, &injective(&body, None, BUDGET), &body);
        let twin = lune_twin_turned(&two_arc_lune_hollow::<Interval>(0.0, 0.05), axis, angle);
        assert_holds(
            &format!("{what} at Interval"),
            &injective(&twin, None, BUDGET),
            &twin,
        );
    }
}

/// `body` at `Interval`, turned about `axis` through the origin by
/// `angle`: the motion stated at `f64` and lifted as [`moved`] lifts it,
/// the body moved as construction state (the lune's seam keeps it from
/// rest).
fn lune_twin_turned(body: &Body<Interval>, axis: [f64; 3], angle: f64) -> Body<Interval> {
    let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
    let m = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        geom_core::Vec3::new(axis[0] / n, axis[1] / n, axis[2] / n),
        angle,
    );
    let rigid = geom_core::test_support::rigid(&m, tol()).included::<geom_core::Interval>();
    topo::transform_rigid(body, &rigid).expect("the lune's twin moves")
}

/// **The two-arc lune hollowed after it is turned holds**: the solid
/// lune turned about `(1, 1, 1)` by 1.0, then hollowed, so the cavity's
/// caps and circles are built in the turned pose rather than carried
/// into it; the certificate's analogue of re-posing the shell's input.
/// Red if the cavity built off every axis plane refuses where the
/// carried one holds, or a pose's extent leaves out a face point. That
/// one is granted is not asked: to grant none is a sound answer, and
/// rounding decides it here
/// (`work/oneround/stored-latitude-circles-a-few-ulps-off-their-sphere-fall-back-to-the-cell-in-a-pose.md`).
/// `f64`; the `Interval` twin's axial door refuses before any certificate
/// is asked, pinned at its exit below.
#[test]
fn a_two_arc_lune_turned_then_hollowed_holds() {
    let solid = lune_moved(&two_arc_lune::<f64>(0.0), [1.0, 1.0, 1.0], 1.0, [0.0; 3]);
    // The hollow `shell` builds, assembled at construction state: the
    // hand-cut seam's two faces are one by check 12.
    let hollow = crate::common::latitude_seam::split_hollow(&solid, 0.05);
    posed_extents_hold_its_points("the re-posed hollow", &hollow);
    assert_holds(
        "the re-posed hollow",
        &injective(&hollow, None, BUDGET),
        &hollow,
    );
    // At `Interval` the turned lune is not hollowed: the axial door's
    // offset of a face refuses, its axial pole's margin an enclosure
    // through zero (`work/shell/a-turned-lunes-shell-refuses-at-interval-on-its-offsets-axial-pole.md`),
    // asked of the twin at construction state as `split_hollow` asks it.
    // Red the day it builds: the twin is then asked as the `f64` hollow.
    let mut twin = lune_twin_turned(&two_arc_lune::<Interval>(0.0), [1.0, 1.0, 1.0], 1.0);
    let moves = crate::common::charts::hollow_moves(&twin, Interval::from_f64(0.05));
    let refused = topo::offset_charts_together(&mut twin, &moves, band(), tol());
    assert!(
        matches!(&refused, Err(error) if format!("{error:?}").contains(topo::OffsetAxialRead::Pole.key())),
        "the Interval axial door refuses at its offset's axial pole: {:?}",
        refused.err()
    );
}

/// **The two-arc lune's hollow holds under a seeded sweep of rigid
/// motions**: 24 draws of a turn about a uniform axis by a uniform angle
/// and a move within 2 of the origin, each read for its poses' extents
/// and certified. Pinned; `CAD_FUZZ_SEED` explores. Red on any draw that
/// refuses or whose extent leaves out a face point. `f64` alone, for its
/// cost: the hollow's `Interval` twin is asked in the fixed placements
/// of [`a_two_arc_lunes_hollow_holds_at_both_scalars_in_every_placement`]
/// and [`a_two_arc_lunes_hollow_holds_turned_six_ways`].
#[test]
fn a_two_arc_lunes_hollow_holds_moved_at_random() {
    let hollow = two_arc_lune_hollow::<f64>(0.0, 0.05);
    let mut rng = test_utils::fuzz::pinned_sweep("the lune's rigid motions", 0x6c75_6e65);
    for draw in 0..test_utils::fuzz::scaled(24) {
        let axis = loop {
            let a = [0; 3].map(|_| rng.range(-1.0, 1.0));
            let n = a.iter().map(|x| x * x).sum::<f64>();
            if (0.01..=1.0).contains(&n) {
                break a;
            }
        };
        let angle = rng.range(0.0, TAU);
        let by = [0; 3].map(|_| rng.range(-2.0, 2.0));
        let what = format!(
            "draw {draw}: turned about {axis:?} by {angle}, moved by {by:?} ({})",
            test_utils::fuzz::replay()
        );
        let body = lune_moved(&hollow, axis, angle, by);
        posed_extents_hold_its_points(&what, &body);
        assert_holds(&what, &injective(&body, None, BUDGET), &body);
    }
}

/// Balls of radius `r` about `c`, united in turn.
fn balls_united(balls: &[(f64, [f64; 3])]) -> Body<f64> {
    let ball = |r: f64, c: [f64; 3]| {
        let p = |y: f64, bulge: f64| (Point2::new(0.0, y), bulge);
        let b = revolved_about_y_at::<f64>(vec![p(-r, 1.0), p(r, 0.0)], Revolution::Full, tol());
        topo::transform_rigid(
            &b,
            &geom_core::RigidMotion::translation(geom_core::Vec3::new(c[0], c[1], c[2]))
                .expect("a translation"),
        )
        .expect("the ball moves")
    };
    let fin = |b| sweep::test_support::finished("the ball", b, tol());
    balls[1..]
        .iter()
        .fold(ball(balls[0].0, balls[0].1), |cur, &(r, c)| {
            Body::clone(
                &topo::boolean::union(&fin(cur), &fin(ball(r, c)), tol())
                    .expect("the balls unite")
                    .body()
                    .expect("a body")
                    .body,
            )
        })
}

/// The unit ball meeting every half-space `p·n ≥ d`, `n` the `z` axis
/// turned about `x` by `a` and then about `y` by `spin`, for each
/// `(d, a, spin)`.
fn ball_in_half_spaces(slabs: &[(f64, f64, f64)]) -> Body<f64> {
    let p = |y: f64, bulge: f64| (Point2::new(0.0, y), bulge);
    let fin = |b| sweep::test_support::finished("the cut", b, tol());
    let ball = revolved_about_y_at::<f64>(vec![p(-1.0, 1.0), p(1.0, 0.0)], Revolution::Full, tol());
    slabs.iter().fold(ball, |cur, &(d, a, spin)| {
        let slab = lune_moved(
            &lune_moved(
                &sweep::test_support::brick((-3.0, 3.0), (-3.0, 3.0), (d, 3.0), tol()),
                [1.0, 0.0, 0.0],
                a,
                [0.0; 3],
            ),
            [0.0, 1.0, 0.0],
            spin,
            [0.0; 3],
        );
        Body::clone(
            &topo::boolean::intersect(&fin(cur), &fin(slab), tol())
                .expect("the ball is cut")
                .body()
                .expect("a body")
                .body,
        )
    })
}

/// **A ball's corner of two circles tangent at it holds within a small
/// walk**: the unit ball less two blocks on the two sides of the plane
/// `y = 0`, whose tops meet along `y` in the line that touches the ball at
/// `V = (1, 0, 0)`. The ball's face runs through `V` from one top's circle
/// onto the other's, straight on, and `y = 0`'s wall between the tops meets
/// the ball there at `V` alone. In a pose where one circle is a coordinate
/// line the corner's side of it is a rounding, either way
/// (`topo`'s `injective::LineCorner::Convex`). Each pose holds, within a
/// ceiling of its measured split count (measured + 25% + 8), far from the
/// splits a corner read at no depth takes. Red if one refuses, or walks to
/// the depth floor.
#[test]
fn a_balls_corner_of_two_tangent_circles_holds_within_a_small_walk() {
    let fin = |b| sweep::test_support::finished("the cut", b, tol());
    let less = |body: Body<f64>, block: Body<f64>| {
        Body::clone(
            &topo::boolean::subtract(&fin(body), &fin(block), tol())
                .expect("the ball is cut")
                .body()
                .expect("a body")
                .body,
        )
    };
    let p = |y: f64, bulge: f64| (Point2::new(0.0, y), bulge);
    let ball = revolved_about_y_at::<f64>(vec![p(-1.0, 1.0), p(1.0, 0.0)], Revolution::Full, tol());
    let flat = sweep::test_support::brick((-3.0, 3.0), (-3.0, 0.0), (-3.0, 0.0), tol());
    // The other top, turned about the line that touches the ball at `V`.
    let turn = -0.4_f64;
    let tilted = lune_moved(
        &sweep::test_support::brick((-4.0, 3.0), (0.0, 3.0), (-3.0, 0.0), tol()),
        [0.0, 1.0, 0.0],
        turn,
        [1.0 - turn.cos(), 0.0, turn.sin()],
    );
    let cut = less(less(ball, flat), tilted);
    for (what, axis, angle, measured) in [
        ("as built", [0.0, 0.0, 1.0], 0.0, 178),
        ("turned about z", [0.0, 0.0, 1.0], 0.37, 190),
        ("turned", [0.3, -0.7, 0.2], 2.3, 210),
    ] {
        let r = injective(&lune_moved(&cut, axis, angle, [0.0; 3]), None, BUDGET);
        assert!(
            matches!(r.verdict, BoundVerdict::Holds),
            "{what}: holds: {:?}",
            r.verdict
        );
        assert!(
            r.receipt.splits <= measured + measured / 4 + 8,
            "{what}: {} splits, measured {measured}: {:?}",
            r.receipt.splits,
            r.receipt
        );
    }
}

/// **Sphere bodies off each other's axes hold within a small walk**:
/// five unions of balls whose waists are circles off both spheres' axes,
/// and a spherical triangle and a lens cut from the unit ball by tilted
/// half-spaces. Each holds, within a ceiling of its measured split count
/// (measured + 25% + 8). A full revolve's ball is one band, with no
/// meridian two of its faces share, and the walk proves each body.
/// Beside a waist circle each sphere is read in the circle's pose, where
/// the circle is a parallel and the other sphere's carrier is read along
/// it, not by its stored row's enclosures, along which no carrier is
/// read: read by the row, the first union costs nearly twice its
/// ceiling. Red if any refuses, or costs more than its ceiling.
#[test]
fn off_axis_sphere_bodies_hold_within_a_small_walk() {
    type Balls = Vec<(f64, [f64; 3])>;
    let unions: [(&str, Balls, usize); 5] = [
        (
            "head x 0.1",
            vec![(1.0, [0.0; 3]), (0.8, [0.1, 1.4, 0.0])],
            129,
        ),
        (
            "head (0.2, 0.15)",
            vec![(1.0, [0.0; 3]), (0.8, [0.2, 1.4, 0.15])],
            223,
        ),
        (
            "small head x 0.3",
            vec![(1.0, [0.0; 3]), (0.4, [0.3, 1.1, 0.0])],
            174,
        ),
        (
            "three balls",
            vec![
                (1.0, [0.0; 3]),
                (0.8, [0.3, 1.4, 0.0]),
                (0.5, [0.5, 2.3, 0.1]),
            ],
            335,
        ),
        (
            "side by side",
            vec![(1.0, [0.0; 3]), (0.9, [1.5, 0.2, 0.1])],
            223,
        ),
    ];
    let ceiling = |measured: usize| measured + measured / 4 + 8;
    let holds = |what: &str, r: &BoundReport<Witness>, measured: usize| {
        assert!(
            matches!(r.verdict, BoundVerdict::Holds),
            "{what}: holds: {:?}",
            r.verdict
        );
        assert!(
            r.receipt.splits <= ceiling(measured),
            "{what}: {} splits, measured {measured}: {:?}",
            r.receipt.splits,
            r.receipt
        );
    };
    for (what, balls, measured) in unions {
        holds(
            what,
            &injective(&balls_united(&balls), None, BUDGET),
            measured,
        );
    }
    holds(
        "the triangle",
        &injective(
            &ball_in_half_spaces(&[(0.2, 0.9, 0.0), (0.2, 0.9, 2.1), (0.2, 0.9, -2.1)]),
            None,
            BUDGET,
        ),
        260,
    );
    holds(
        "the lens",
        &injective(
            &ball_in_half_spaces(&[(0.3, 0.9, 0.0), (0.3, -0.9, 0.0)]),
            None,
            BUDGET,
        ),
        107,
    );
}

/// The unit cube with the three edges at `(1, 1, 1)` filleted at
/// `0.25`: its corner's ball is an octant charted with a pole at one of
/// its corners.
fn filleted_cube_corner<T: Scalar>() -> Body<T> {
    let cube = sweep::test_support::cube::<T>(1.0, tol());
    let at_corner: Vec<topo::EdgeKey> = cube
        .edges()
        .map(|(k, _)| k)
        .filter(|&e| {
            let (s, t) = cube.edge_vertices(e).unwrap();
            [s, t].into_iter().any(|v| {
                let p = *cube.get_point(cube.get_vertex(v).unwrap().point).unwrap();
                [p.x, p.y, p.z]
                    .into_iter()
                    .all(|c| (mid(c) - 1.0).abs() < 1e-9)
            })
        })
        .collect();
    assert_eq!(at_corner.len(), 3, "three edges meet at the corner");
    sweep::blend::fillet_edges(
        &sweep::test_support::at_rest(&cube, tol()),
        &at_corner,
        T::from_f64(0.25),
        tol(),
    )
    .map_err(|e| e.error)
    .expect("the corner fillets")
    .body
    .into_body()
}

/// **A pole-cornered ball's window, with its cap outset, holds its
/// face**: [`filleted_cube_corner`]'s ball, as built and turned about a
/// generic axis, at both scalars. Its window narrows `u` to about the
/// octant's quarter turn and ends `v` past the pole at its corner, and
/// carries a cap outset. Every sampled point of the octant lies in the
/// window. Every point of the sphere within the outset of the pole, at
/// every azimuth, lies in the enclosure of each cell whose `v` reaches
/// the pole, from the window's whole to thin wedges; the cell's image
/// alone holds the pole but misses some of those points, which is the
/// control: red if the outset is dropped, or if the window ends short of
/// the pole.
#[test]
fn a_pole_cornered_balls_window_with_its_cap_outset_holds_its_face() {
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom_core::{Affine3, Vec3};
    fn read<T: Scalar>(what: &str, body: &Body<T>) {
        let ball = body
            .faces()
            .map(|(k, _)| k)
            .find(|&k| kind(body, k) == "sphere")
            .expect("the corner's ball");
        let Ok(Surface::Sphere { frame, radius }) = body.face(ball).unwrap().surface() else {
            unreachable!("a sphere face");
        };
        let at = |p: Point3<T>| Point3::new(mid(p.x), mid(p.y), mid(p.z));
        let dir = |v: geom_core::Vec3<T>| Vec3::new(mid(v.x), mid(v.y), mid(v.z));
        let (c, k, x) = (at(frame.origin()), dir(frame.axis()), dir(frame.u_ref()));
        let y = k.cross(x);
        let r = mid(radius.get());
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let windows = Side { body, faces }
            .windows(Which::First)
            .unwrap_or_else(|e| panic!("{what}: windows: {e:?}"));
        let caps = windows.caps();
        let [(face, north, outset)] = caps[..] else {
            panic!("{what}: one capped window, the ball's: {caps:?}");
        };
        assert_eq!(face, ball, "{what}: the cap is the ball's");
        assert!(outset > 0.0 && outset < 1e-6, "{what}: outset {outset}");
        let (_, wu, wv) = windows
            .rects()
            .into_iter()
            .find(|w| w.0 == ball)
            .expect("the ball's window");
        assert!(
            wu.1 - wu.0 < PI,
            "{what}: u narrowed to about a quarter turn: {wu:?}"
        );
        assert!(
            if north {
                wv.1 > FRAC_PI_2
            } else {
                wv.0 < -FRAC_PI_2
            },
            "{what}: v ends past the pole: {wv:?}"
        );
        let pole = if north { c + k * r } else { c - k * r };
        let pd = if north { k } else { -k };
        // The octant: the ball's directions from its centre spanned by
        // those to its three corners, each weight at least zero.
        let corners: Vec<Vec3<f64>> = body
            .face(ball)
            .unwrap()
            .loops()
            .flat_map(|(lk, _, _)| {
                let LoopBoundary::Cycle { first } = body.get_loop(lk).unwrap().boundary else {
                    unreachable!("the ball's loop is a cycle");
                };
                body.loop_cycle(first).unwrap()
            })
            .map(|he| {
                let v = body.get_half_edge(he).unwrap().start;
                let p = at(*body.get_point(body.get_vertex(v).unwrap().point).unwrap());
                (p - c) * (1.0 / r)
            })
            .collect();
        let [e0, e1, e2] = corners[..] else {
            panic!("{what}: the ball has three corners: {corners:?}");
        };
        let mut sampled = 0;
        for i in 0..=8 {
            for j in 0..=8 {
                for l in 0..=8 {
                    let n = e0 * f64::from(i) + e1 * f64::from(j) + e2 * f64::from(l);
                    if n.norm() == 0.0 {
                        continue;
                    }
                    let n = n * (1.0 / n.norm());
                    let p = c + n * r;
                    // A point within the outset of the pole is the cap's,
                    // which the cells' outset holds (below), not the chart.
                    if (p - pole).norm() <= outset {
                        continue;
                    }
                    let d = p - c;
                    let v = (d.dot(k) / r).clamp(-1.0, 1.0).asin();
                    let u = d.dot(y).atan2(d.dot(x));
                    let u = u + ((wu.0 - u) / TAU).ceil() * TAU;
                    assert!(
                        u <= wu.1 && wv.0 <= v && v <= wv.1,
                        "{what}: the octant's point {p:?} at ({u}, {v}) lies outside {wu:?} × {wv:?}"
                    );
                    sampled += 1;
                }
            }
        }
        assert!(sampled > 200, "{what}: {sampled} points sampled");
        let holds = |e: &Point3<Interval>, p: Point3<f64>| {
            [(e.x, p.x), (e.y, p.y), (e.z, p.z)]
                .into_iter()
                .all(|(i, x)| i.lo() <= x && x <= i.hi())
        };
        let top = |h: f64| {
            if north {
                (wv.1 - h, wv.1)
            } else {
                (wv.0, wv.0 + h)
            }
        };
        let um = geom::mid_param(wu.0, wu.1);
        let mut missed = 0;
        for (u, v) in [
            (wu, wv),
            ((wu.0, um), top(0.125)),
            ((um, wu.1), top(1e-6)),
            ((wu.0, wu.0 + 1e-3 * (wu.1 - wu.0)), top(1e-9)),
        ] {
            let (enc, image) = windows
                .cell_enclosures(ball, u, v)
                .expect("the ball's window");
            assert!(
                holds(&image, pole),
                "{what}: the image of {u:?} × {v:?} holds the pole"
            );
            for t in [0.25, 0.5, 0.999] {
                let theta = 2.0 * (t * outset / (2.0 * r)).asin();
                for m in 0..32 {
                    let phi = TAU * f64::from(m) / 32.0;
                    let q =
                        c + (pd * theta.cos() + (x * phi.cos() + y * phi.sin()) * theta.sin()) * r;
                    assert!(
                        holds(&enc, q),
                        "{what}: the cap's point {q:?}, {t} of the outset off the pole, \
                         lies outside the cell {u:?} × {v:?} widened: {enc:?}"
                    );
                    missed += usize::from(!holds(&image, q));
                }
            }
        }
        assert!(
            missed > 0,
            "{what}: the control: some cap point lies outside a cell's image alone"
        );
    }
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(0.48, -0.6, 0.64),
        1.0,
    );
    let at_rest = |b: Body<f64>| sweep::test_support::finished("the corner", b, tol());
    let built = filleted_cube_corner::<f64>();
    read("the corner", &built);
    read(
        "the corner, turned",
        &moved(&at_rest(built), &turn).into_body(),
    );
    let at_rest = |b: Body<Interval>| sweep::test_support::finished("the corner", b, tol());
    let built = filleted_cube_corner::<Interval>();
    read("the corner at Interval", &built);
    read(
        "the corner at Interval, turned",
        &moved(&at_rest(built), &turn).into_body(),
    );
}

/// **A ball face reaching both poles keeps the whole turn**: the
/// quarter ball (a half circle revolved a quarter turn about its
/// diameter), whose one sphere face runs pole to pole. Its parallel's
/// radius falls to the floor at both ends of its latitude, so no `u`
/// narrower than a turn holds it under the slack, and the window takes
/// the whole turn with no cap outset.
#[test]
fn a_ball_face_reaching_both_poles_keeps_the_whole_turn() {
    let p = |y: f64, b: f64| (Point2::new(0.0, y), b);
    let lune: Body<f64> = revolved_about_y_at(
        vec![p(-0.3, 0.0), p(0.3, -1.0)],
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        tol(),
    );
    let faces: Vec<FaceKey> = lune.faces().map(|(k, _)| k).collect();
    let windows = Side { body: &lune, faces }
        .windows(Which::First)
        .expect("the quarter ball's windows");
    assert!(windows.caps().is_empty(), "no cap: {:?}", windows.caps());
    let mut balls = 0;
    for (face, u, v) in windows.rects() {
        if kind(&lune, face) == "sphere" {
            balls += 1;
            assert!(
                u.1 - u.0 >= TAU,
                "the ball face keeps the whole turn: {u:?}"
            );
            assert!(
                v.0 < -core::f64::consts::FRAC_PI_2 && v.1 > core::f64::consts::FRAC_PI_2,
                "the ball face's v ends past both poles: {v:?}"
            );
        }
    }
    assert_eq!(balls, 1, "the quarter ball has one ball face");
}

/// **The bracket filleted a hair short of its bands' crossing is
/// embedded in every pose**: [`band_mixed_corner`]'s bored bracket,
/// every edge filleted at `0.249`, `0.002` short of where its plate's
/// top and bottom bands cross, at `f64` within the default budget, in
/// each of [`FOUR_POSES`] and off the dyadic grid. Each pair of its
/// corner balls, one above the other `0.002` apart, crosses along a
/// circle on neither face; with a ball's window its whole sphere the
/// walk split toward that circle and ran out of pairs. Each ball's
/// window now ends at its face, with a cap outset at its pole.
///
/// Turned about a generic axis it holds by the walk's per-cell depth
/// floor alone (`topo::clearance`'s `at_depth_budget`). Mirrored, the plate's
/// side-wall planes are not presented beside their tangent lines with
/// their fillet bands, and no first-order separator parts a pair across
/// a seam: each is read at second order, the plane's carrier against the
/// band curving off it (`topo::injective`'s `seam_parted`). Red if that
/// reading is withdrawn: the mirrored pose then runs out of pairs on the
/// side wall `25v1`.
///
/// [`band_mixed_corner`]: crate::band_mixed_corner
#[test]
fn the_bracket_a_hair_short_of_its_bands_crossing_is_embedded_in_every_pose() {
    use crate::band_mixed_corner::{boreless, every_edge};
    use geom_core::{Affine3, Vec3};
    let bore =
        sweep::test_support::cylinder_of_arcs_at(2, 0.3, Point2::new(3.0, 2.0), -0.5, 1.5, tol());
    let bored = sweep::test_support::realized(
        topo::boolean::BooleanOp::Subtract,
        &boreless::<f64>(),
        &bore,
        tol(),
    );
    let body = rounded("the bracket", &bored, &every_edge(&bored), 0.249)
        .expect("the bracket fillets at 0.249");
    let off_grid = moved(
        &body,
        &Affine3::translation(Vec3::new(0.1, 1.0 / 3.0, 1.0 / 7.0)),
    );
    let mut wrong = Vec::new();
    for (pose, posed) in FOUR_POSES
        .into_iter()
        .map(|pose| (pose, in_named_pose(body.clone(), pose)))
        .chain([("off the dyadic grid", off_grid)])
    {
        let of = posed.geometric();
        let got = door_on(&of, posed.faces().map(|(k, _)| k).collect());
        println!("the bracket at 0.249, {pose}: {got}");
        if got != "Embedded" {
            wrong.push(format!("{pose}: {got}"));
        }
    }
    assert!(wrong.is_empty(), "the bracket at 0.249: {wrong:#?}");
}

/// **A filleted cube corner's ball holds against the faces it touches
/// at its pole**: the unit cube with the three edges at `(1, 1, 1)`
/// filleted. The corner's sphere is charted with a pole at the vertex
/// it shares with one face alone, tangent to it there, so neither
/// carrier separates the pair; a plane through the vertex does, the
/// sphere read across the pole as a collapsed side of its chart.
#[test]
fn a_filleted_corners_ball_holds_against_a_face_at_its_pole() {
    holds_at_both(
        "the filleted corner",
        filleted_cube_corner(),
        filleted_cube_corner(),
    );
    let body: &Body<f64> = &filleted_cube_corner::<f64>();
    let ball = body
        .faces()
        .map(|(k, _)| k)
        .find(|&k| kind(body, k) == "sphere")
        .expect("the corner's ball");
    let alone: Vec<FaceKey> = body
        .faces()
        .map(|(k, _)| k)
        .filter(|&k| {
            kind(body, k) == "plane" && touching_pairs(body).contains(&(k.min(ball), k.max(ball)))
        })
        .collect();
    assert_eq!(
        alone.len(),
        3,
        "the ball touches the three faces at its corners"
    );
}

/// **A long helical sweep certifies within the default budget**: a
/// square tube two turns round a helix of pitch 0.4, its four walls
/// sharing helical seams. Each wall's enclosure extremes lie in one
/// half of an axis, so it is admitted by the other half narrowing.
#[test]
fn a_long_helical_sweep_certifies_within_the_default_budget() {
    fn helical<T: Scalar>() -> Body<T> {
        let path = helix(2.0, 0.4);
        let place = plane_at(&normal_start_place(&path));
        let profile = lifted(&quad([
            (-0.08, -0.08),
            (0.08, -0.08),
            (0.08, 0.08),
            (-0.08, 0.08),
        ]));
        sweep::test_support::sweep_body_construction::<T>(&profile, place, &path, 65, 3, tol())
            .expect("the helix sweeps")
            .body
    }
    holds_at_both("the helical sweep", helical::<f64>(), helical::<Interval>());
}

// ------------------------------------- walls one half of an axis spans

/// A loft face's role: `top`, `bottom`, or `wall j` of the outer loop.
fn role<T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>> + Real>(
    lofted: &sweep::Lofted<T, Body<T>>,
    f: FaceKey,
) -> String {
    if f == lofted.top {
        return "top".into();
    }
    if f == lofted.bottom {
        return "bottom".into();
    }
    lofted.side_faces[0]
        .iter()
        .position(|seg| seg.iter().flatten().any(|w| *w == Some(f)))
        .map_or_else(|| format!("{f:?}"), |j| format!("wall {j}"))
}

/// **The body's every face has a window, and the sweep reads one
/// verdict class at `f64` and at `Interval`** within `budget` pairs:
/// the `f64` report, for the row's pins.
fn decided_at_both(
    what: &str,
    float: &sweep::Lofted<f64, Body<f64>>,
    interval: &sweep::Lofted<Interval, Body<Interval>>,
    budget: usize,
) -> BoundReport<Witness> {
    let report = injective(&float.body, None, budget);
    let twin = injective(&interval.body, None, budget);
    same_class(what, &report, &twin);
    if let BoundVerdict::Violated(w) = &report.verdict {
        println!(
            "[selfx] {what}: {} x {} at {:?} | {:?}",
            role(float, w.a),
            role(float, w.b),
            w.pa,
            report.receipt
        );
    }
    report
}

/// A 0.1 square lofted at `f64` along [`arc_spine_places`] at 17
/// stations, `v`-degree 3, its carriers held at `T` as points
/// ([`sweep::test_support::f64_body_held_as_points_construction`]).
fn arc_spine<T: Scalar + geom_core::PlaneUnitTarget>(curl: f64) -> sweep::Lofted<T, Body<T>> {
    let square = quad([(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)]);
    let sections: Vec<_> = (0..17).map(|_| square.clone()).collect();
    sweep::test_support::f64_body_held_as_points_construction::<T>(
        &sections,
        &arc_spine_places(curl, 17),
        3,
        tol(),
    )
    .expect("the arc spine body builds")
}

/// The station-angle of a point on the arc spine, folded into one turn.
fn arc_angle(p: Point3<f64>) -> f64 {
    p.x.atan2(1.0 - p.z).rem_euclid(TAU)
}

/// **An arc spine past a full turn reads `Violated`, a wall against
/// itself where the arc passes twice.** The walls reach every extreme
/// of `x` and `z` at the profile's `-0.05` edge, so each is admitted by
/// its upper `u` half narrowing; at 9 and 13 rad the sweep then finds a
/// wall over itself.
#[test]
fn an_arc_spine_past_a_full_turn_reads_violated() {
    for (curl, first_pass) in [(9.0, 1.0..=2.0), (13.0, 4.0..=5.0)] {
        let what = format!("the {curl} rad arc spine");
        let lofted = arc_spine::<f64>(curl);
        let report = decided_at_both(&what, &lofted, &arc_spine::<Interval>(curl), BUDGET);
        let BoundVerdict::Violated(w) = report.verdict else {
            panic!("{what} overlaps itself: {:?}", report.verdict)
        };
        assert_eq!(w.a, w.b, "{what}: one face against itself: {w:?}");
        assert!(
            role(&lofted, w.a).starts_with("wall"),
            "{what}: a wall: {w:?}"
        );
        let station = arc_angle(w.pa) / (curl / 16.0);
        assert!(
            first_pass.contains(&station) && arc_angle(w.pa) < curl - TAU,
            "{what}: the witness lies where the arc passes twice, between stations \
             {first_pass:?} on its first pass: station {station}, {w:?}"
        );
    }
}

/// **An arc spine short of a full turn holds within the default
/// budget.** Its walls are admitted as the 9 and 13 rad ones are, and
/// each carries interior knots a few ulps off a bisection point, which
/// the monotone arm reads through ([`walls_hold_against_themselves`]).
#[test]
fn an_arc_spine_short_of_a_full_turn_holds() {
    for curl in [3.5, 6.0] {
        let what = format!("the {curl} rad arc spine");
        let report = decided_at_both(
            &what,
            &arc_spine::<f64>(curl),
            &arc_spine::<Interval>(curl),
            BUDGET,
        );
        assert!(
            matches!(report.verdict, BoundVerdict::Holds),
            "{what}: holds within the default budget: {:?}",
            report.verdict
        );
    }
}

/// **A closed spine reads `Violated`, top against bottom where its ends
/// meet**: a 0.5 square swept round a radius-3 circle at 9 stations. The
/// two caps lie on one plane at `(3, 0, 0)`.
#[test]
fn a_closed_spine_reads_violated_top_against_bottom() {
    fn closed<T: Scalar>() -> sweep::Lofted<T, Body<T>> {
        let pts: Vec<Point3<f64>> = (0..=32)
            .map(|k| {
                let a = TAU * f64::from(k % 32) / 32.0;
                Point3::new(3.0 * a.cos(), 3.0 * a.sin(), 0.0)
            })
            .collect();
        let path = NurbsCurve3::<f64>::interpolate(&pts, 3).unwrap();
        let place = plane_at(&normal_start_place(&path));
        let profile = lifted(&quad([
            (-0.25, -0.25),
            (0.25, -0.25),
            (0.25, 0.25),
            (-0.25, 0.25),
        ]));
        sweep::test_support::sweep_body_construction::<T>(&profile, place, &path, 9, 3, tol())
            .expect("the closed spine sweeps")
    }
    let lofted = closed::<f64>();
    let report = decided_at_both("the closed spine", &lofted, &closed::<Interval>(), BUDGET);
    let BoundVerdict::Violated(w) = report.verdict else {
        panic!("the closed spine meets itself: {:?}", report.verdict)
    };
    let mut caps = [role(&lofted, w.a), role(&lofted, w.b)];
    caps.sort();
    assert_eq!(caps, ["bottom", "top"], "the two caps: {w:?}");
    assert!(
        (w.pa.x - 3.0).abs() < 0.3 && w.pa.y.abs() < 1e-6 && w.pa.z.abs() <= 0.25 + 1e-6,
        "the witness is on the plane the caps share: {w:?}"
    );
}

/// **The carvetail loft reads `Violated` over the whole body**: the fold
/// of [`the_carvetail_fold_is_refused_at_its_seam_the_pair_budget_or_a_part_in_the_band_and_never_holds`], every
/// face asked on [`carved`]'s fixture facts. Wall 0 crosses wall 3.
#[test]
fn the_carvetail_loft_reads_violated_over_every_face() {
    let lofted = carvetail::<f64>();
    let twin = carvetail::<Interval>();
    let report = injective_on(&carved(&lofted), None, BUDGET);
    same_class(
        "the carvetail loft",
        &report,
        &injective_on(&carved(&twin), None, BUDGET),
    );
    let BoundVerdict::Violated(w) = report.verdict else {
        panic!("the carvetail loft crosses itself: {:?}", report.verdict)
    };
    let mut walls = [role(&lofted, w.a), role(&lofted, w.b)];
    walls.sort();
    assert_eq!(walls, ["wall 0", "wall 3"], "{w:?}");
}

/// **The four crossing lofts refuse at their door at `f64`**, the at-rest
/// gate naming the two faces by role (`[topology.tiers]`): each 9 and 13
/// rad arc spine a wall against itself, the closed spine its top cap
/// against its bottom cap, and the swung notch wall 0 against the wall it
/// passes through.
#[test]
fn the_crossing_lofts_refuse_at_their_door_naming_their_faces() {
    use sweep::{LoftError, LoftedFace};
    fn met(what: &str, built: Result<sweep::Lofted<f64>, LoftError>) -> [LoftedFace; 2] {
        match built {
            Err(LoftError::SelfIntersecting { meeting, .. }) => {
                let mut faces = [meeting[0].face, meeting[1].face];
                faces.sort_by_key(|f| format!("{f:?}"));
                faces
            }
            other => panic!("{what} refuses as self-intersecting: {other:?}"),
        }
    }
    let wall = |segment| LoftedFace::Wall {
        loop_index: 0,
        segment,
        sub_arc: 0,
        slab: 0,
    };
    let square = quad([(-0.05, -0.05), (0.05, -0.05), (0.05, 0.05), (-0.05, 0.05)]);
    for curl in [9.0, 13.0] {
        let what = format!("the {curl} rad arc spine");
        let sections: Vec<_> = (0..17).map(|_| lifted::<f64>(&square)).collect();
        let places: Vec<_> = arc_spine_places(curl, 17).iter().map(plane_at).collect();
        let [a, b] = met(
            &what,
            sweep::loft_body(&sections, &places, &sweep::LoftMatch::InOrder, 3, tol()),
        );
        assert!(
            a == b && matches!(a, LoftedFace::Wall { .. }),
            "{what}: one wall against itself: {a:?}, {b:?}"
        );
    }
    let pts: Vec<Point3<f64>> = (0..=32)
        .map(|k| {
            let a = TAU * f64::from(k % 32) / 32.0;
            Point3::new(3.0 * a.cos(), 3.0 * a.sin(), 0.0)
        })
        .collect();
    let path = NurbsCurve3::<f64>::interpolate(&pts, 3).unwrap();
    let ring = lifted::<f64>(&quad([
        (-0.25, -0.25),
        (0.25, -0.25),
        (0.25, 0.25),
        (-0.25, 0.25),
    ]));
    let closed = sweep::sweep_body(
        &ring,
        plane_at(&normal_start_place(&path)),
        &path,
        9,
        3,
        tol(),
    );
    assert_eq!(
        met("the closed spine", closed),
        [LoftedFace::Bottom, LoftedFace::Top],
        "the closed spine: its caps"
    );
    // The swung notch: a notched pentagon lofted to a swung one, both
    // simple and wound alike, each corner turning the same way at every
    // height, so tiers 1 and 2 pass where the carvetail's fold through a
    // corner is refused by main's dihedral checks first. Wall 0 passes
    // through walls 2 and 3 between heights 0.27 and 0.96, and the door
    // names wall 2.
    let pent = |pts: [(f64, f64); 5]| {
        lifted::<f64>(&[ProfileLoop::polygon(
            pts.iter().map(|&(x, y)| Point2::new(x, y)),
        )])
    };
    let swung = sweep::loft_body(
        &[
            pent([(0.0, 0.0), (4.0, 0.0), (4.0, 3.0), (2.0, 1.0), (0.0, 3.0)]),
            pent([
                (-0.5, 3.5),
                (0.25, -3.5),
                (6.0, 2.5),
                (0.25, -3.0),
                (3.5, 2.0),
            ]),
        ],
        &[0.0, 1.0].map(|z| plane_at(&SketchPlane::xy_at(Point3::new(0.0, 0.0, z)))),
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    );
    assert_eq!(
        met("the swung notch", swung),
        [wall(0), wall(2)],
        "the swung notch: wall 0 against wall 2"
    );
}

/// Each interior `v` knot of `wall`'s surface that lies within four ulps
/// of the dyadic `m/2^d` (`d ≤ 6`) nearest it without being on it: the
/// bisection lands on `m/2^d`, and a cell ending there meets the next
/// span over those few ulps.
fn knots_ulps_off_a_split<T: Scalar>(body: &Body<T>, wall: FaceKey) -> Vec<f64> {
    let Surface::Nurbs(net) = surface(body, wall) else {
        panic!("a loft wall is a spline")
    };
    net.knot_values_v()
        .values()
        .iter()
        .map(|k| k.lo())
        .filter(|&k| {
            let split = (k * 64.0).round() / 64.0;
            k != split && k.to_bits().abs_diff(split.to_bits()) <= 4
        })
        .collect()
}

/// **Each wall against itself holds where its knots sit ulps off its
/// splits**: `body`'s walls, each alone, at the default budget; the
/// count of those examined with such a knot. A derivative enclosure
/// read off a cell's few-ulp meet with a span reads that meet's rounding
/// as slope, never shrinks along the line, and the monotone arm splits
/// the line until the budget refuses.
fn walls_hold_against_themselves<T: Scalar>(
    what: &str,
    body: &Body<T>,
    walls: &[FaceKey],
) -> usize {
    let mut examined = 0;
    for &wall in walls {
        let report = injective(body, Some(vec![wall]), BUDGET);
        println!(
            "[sliver] {what}: {wall:?} {} deepest {} {:?}",
            class(&report.verdict),
            report.widths.deepest,
            report.receipt
        );
        assert!(
            matches!(report.verdict, BoundVerdict::Holds),
            "{what}: a wall against itself holds within the default budget, got {} {:?}",
            class(&report.verdict),
            report.receipt
        );
        if !knots_ulps_off_a_split(body, wall).is_empty() {
            examined += 1;
        }
    }
    examined
}

/// **An arc-spine loft's walls hold against themselves at the curls
/// whose chord-length knots round a few ulps off `k/16`**: 3.2, 3.4,
/// 3.5, 3.6 and 6.0 rad, at both scalars.
#[test]
fn arc_spine_walls_with_knots_ulps_off_their_splits_hold_against_themselves() {
    for curl in [3.2, 3.4, 3.5, 3.6, 6.0] {
        let float = arc_spine::<f64>(curl);
        let walls: Vec<FaceKey> = float
            .side_faces
            .iter()
            .flatten()
            .flatten()
            .flatten()
            .flatten()
            .copied()
            .collect();
        let what = format!("the {curl} rad arc spine");
        assert!(
            walls_hold_against_themselves(&what, &float.body, &walls) > 0,
            "{what}: the row examines a wall with a knot a few ulps off a split point"
        );
        let twin = arc_spine::<Interval>(curl);
        let walls: Vec<FaceKey> = twin
            .side_faces
            .iter()
            .flatten()
            .flatten()
            .flatten()
            .flatten()
            .copied()
            .collect();
        let what = format!("{what} at Interval");
        assert!(
            walls_hold_against_themselves(&what, &twin.body, &walls) > 0,
            "{what}: the row examines a wall with a knot a few ulps off a split point"
        );
    }
}

/// **The tour's S-duct walls hold against themselves**: the square swept
/// along the tour's `skinned` S path (two quarter arcs of radius 2, 17
/// points, cubic) at 13 stations. A regression row for a body the tour
/// renders, not a sliver row: its interior knots are `k/12` with `½`
/// exact, so none sits ulps off a split point.
#[test]
fn the_s_duct_walls_hold_against_themselves() {
    fn duct<T: Scalar>() -> sweep::Lofted<T, Body<T>> {
        let (r, h) = (2.0, 0.25);
        let quarter = core::f64::consts::FRAC_PI_2;
        let points: Vec<Point3<f64>> = (0..=8)
            .map(|k| {
                let th = quarter * f64::from(k) / 8.0;
                Point3::new(0.0, r * (1.0 - th.cos()), r * th.sin())
            })
            .chain((1..=8).map(|k| {
                let ph = quarter * f64::from(k) / 8.0;
                Point3::new(0.0, r + r * ph.sin(), 2.0 * r - r * ph.cos())
            }))
            .collect();
        let path = NurbsCurve3::interpolate(&points, 3).expect("the S path interpolates");
        let place = plane_at(&normal_start_place(&path));
        let profile = lifted(&quad([(-h, -h), (h, -h), (h, h), (-h, h)]));
        sweep::test_support::sweep_body_construction::<T>(&profile, place, &path, 13, 3, tol())
            .expect("the S path sweeps")
    }
    let float = duct::<f64>();
    let walls: Vec<FaceKey> = float
        .side_faces
        .iter()
        .flatten()
        .flatten()
        .flatten()
        .flatten()
        .copied()
        .collect();
    walls_hold_against_themselves("the S duct", &float.body, &walls);
    let twin = duct::<Interval>();
    let walls: Vec<FaceKey> = twin
        .side_faces
        .iter()
        .flatten()
        .flatten()
        .flatten()
        .flatten()
        .copied()
        .collect();
    walls_hold_against_themselves("the S duct at Interval", &twin.body, &walls);
}

/// **A big thin-walled cylinder shell**: the tube `r ∈ [0.96, 1]`, two
/// high, revolved a full turn — two walls 0.04 apart that share
/// nothing, and two annular caps.
#[test]
fn a_big_thin_walled_cylinder_shell_certifies_within_the_default_budget() {
    fn shell<T: Scalar>() -> Body<T> {
        let p = |x, y| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero());
        revolved_about_y_at(
            vec![p(0.96, 0.0), p(1.0, 0.0), p(1.0, 2.0), p(0.96, 2.0)],
            Revolution::Full,
            tol(),
        )
    }
    holds_at_both("the thin shell", shell::<f64>(), shell::<Interval>());
}

/// **Two nested tori a thin gap apart hold at their roots.** The hollow
/// torus `R = 2`, tube radius `0.45`, wall `0.025`, as a shelled torus's
/// cavity is: four faces, each of the inner torus's two sharing nothing
/// with each of the outer's. Each of those four pairs is read apart
/// off the outer torus's whole carrier, so what is split is the two
/// pairs of halves that touch. Red where a pair that shares nothing is
/// separated by the cells' boxes and supports alone: the four spend the
/// default budget between them, and the body refuses for pairs.
#[test]
fn two_nested_tori_a_thin_gap_apart_hold_at_their_roots() {
    fn hollow<T: Scalar>() -> Body<T> {
        let at = T::from_f64;
        sweep::tube_along_arc_hollow(
            sweep::test_support::tube_frame(
                Point3::new(at(0.0), at(0.0), at(0.0)),
                geom_core::Vec3::new(at(0.0), at(1.0), at(0.0)),
                geom_core::Vec3::new(at(1.0), at(0.0), at(0.0)),
                tol(),
            ),
            at(2.0),
            sweep::TubeWindow::Full,
            at(0.45),
            at(0.025),
            tol(),
        )
        .expect("the hollow torus builds")
        .body
        .into_body()
    }
    let float = hollow::<f64>();
    assert_eq!(float.faces().count(), 4, "two tori, each in two halves");
    for report in holds_at_both("the nested tori", float, hollow::<Interval>()) {
        assert!(
            report.receipt.splits < BUDGET / 16,
            "the nested tori split under a sixteenth of the default budget: {:?}",
            report.receipt
        );
    }
}

/// **A conical wall and a toroidal wall `0.05` thick**, each revolved a
/// full turn: the meridian band between two lines `30°` off the axis
/// and `0.05` apart, capped by two annuli, as the klein bulb's flare;
/// and the band between two arcs about a centre off the axis, radii
/// `0.8 ∓ 0.025`, closed by two radial lines, as its rim. Each wall's
/// two faces share nothing. Both hold at both scalars, each splitting
/// under a quarter of the default budget. The conical wall's faces
/// have no depth that parts them, so the supports along a direction
/// decide them, in about 3,100 splits: red where the support test reads
/// an analytic cell by its box, since two slanted patches' boxes
/// overlap until the cells are about as small as the gap, which costs
/// about 39,000. The toroidal wall's faces are apart in their core's
/// depth and discharge at their root; it splits about 200 times, on
/// the pairs that touch, and under 512: red where that root is split
/// (6,647 splits).
#[test]
fn a_conical_and_a_toroidal_wall_hold_within_the_default_budget() {
    fn conical<T: Scalar>() -> Body<T> {
        let (s, c) = (30f64.to_radians().sin(), 30f64.to_radians().cos());
        let (slant, across) = (1.6, 0.05 / c);
        let p = |x: f64, y: f64| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero());
        revolved_about_y_at(
            vec![
                p(0.4, 2.0),
                p(0.4 + slant * s, 2.0 - slant * c),
                p(0.4 + across + slant * s, 2.0 - slant * c),
                p(0.4 + across, 2.0),
            ],
            Revolution::Full,
            tol(),
        )
    }
    fn toroidal<T: Scalar>() -> Body<T> {
        let centre = Point2::new(1.6, 1.0);
        let at = |r: f64, a: f64| {
            let a = a.to_radians();
            Point2::new(centre.x + r * a.cos(), centre.y + r * a.sin())
        };
        let (outer, inner) = (0.825, 0.775);
        let (o0, o1, i1, i0) = (
            at(outer, 120.0),
            at(outer, 240.0),
            at(inner, 240.0),
            at(inner, 120.0),
        );
        let p = |q: Point2<f64>, b: f64| (q.map(T::from_f64), T::from_f64(b));
        revolved_about_y_at(
            vec![
                p(o0, bulge(o0, o1, centre)),
                p(o1, 0.0),
                p(i1, bulge(i1, i0, centre)),
                p(i0, 0.0),
            ],
            Revolution::Full,
            tol(),
        )
    }
    for (what, ceiling, reports) in [
        (
            "the conical wall",
            BUDGET / 4,
            holds_at_both("the conical wall", conical::<f64>(), conical::<Interval>()),
        ),
        (
            "the toroidal wall",
            512,
            holds_at_both(
                "the toroidal wall",
                toroidal::<f64>(),
                toroidal::<Interval>(),
            ),
        ),
    ] {
        for report in &reports {
            assert!(
                report.receipt.splits < ceiling,
                "{what} splits under {ceiling}: {:?}",
                report.receipt
            );
        }
    }
}

// ------------------------------------------- a face across its seam

/// **A cylinder face across its chart's seam, pierced by a planar face
/// it shares an edge with, is refused on the two at that edge and never
/// `Holds`.** The wall is the unit
/// cylinder over `u ∈ [β, α + 2π]`, `β = 4`, `α = 0.2`, so its chart
/// window crosses `u = 0`. A planar flap hangs off its `α` strut along
/// the chord toward the ruling at `u = 5` and past it: the flap crosses
/// the wall there, a coincidence of two points of M on no cell the two
/// faces share.
///
/// The wall and the flap touch on the strut, so the pair is a
/// departure question. A presentation that read the wall's lines in
/// the order they come, and wrapped each toward the rectangle the last
/// one left, presented the wall as the sliver `(0, α)` and certified the
/// pair at its root — `Holds` over a body that crosses itself. The wall
/// is presented on the one sheet of its own span a cell meets, and a
/// cell that meets two is split, so the crossing is reached. The two
/// share the strut, so the cells about the crossing are read by distance
/// only to clear them; the angle reading does not certify them, and a
/// pair of their cells about the crossing is shown to cross by a change
/// of side: the wall and the flap are told `Crossed`, with the side change.
/// Red too if such a pair is certified without being asked: it then
/// `Holds`.
#[test]
fn a_seam_crossing_cylinder_pierced_by_a_face_on_its_edge_never_holds() {
    fn pierced<T: Scalar>() -> (Body<T>, FaceKey, FaceKey) {
        use geom_brep::EdgeCurveSpec;
        use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
        use topo::test_support::{CylFrame, CylKey, cyl_wall_sheet_keyed, plane, set_sheet_sense};

        let (alpha, beta) = (0.2, 4.0);
        let frame = CylFrame::canonical(1.0);
        let mut body = Body::<T>::new();
        let (wall, _) = cyl_wall_sheet_keyed(
            &mut body,
            frame,
            CylKey::Bare,
            (beta, alpha + TAU),
            (0.0, 1.0),
            tol(),
        );
        topo::mint_pcurves(&mut body, tol()).unwrap();
        set_sheet_sense(&mut body, wall, geom_brep::FaceSense::ALONG, tol());

        // The `α` strut, and its half-edge on the wall's twin across it.
        let at = |u: f64, v: f64| frame.at::<T>(u, v);
        let vertex_at = |body: &Body<T>, p: Point3<T>| {
            body.vertices()
                .find(|(_, x)| (*body.get_point(x.point).unwrap() - p).norm().hi() < 1e-12)
                .unwrap()
                .0
        };
        let (s_lo, s_hi) = (
            vertex_at(&body, at(alpha, 0.0)),
            vertex_at(&body, at(alpha, 1.0)),
        );
        let on_wall = |body: &Body<T>, he| {
            body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
                .unwrap()
                .face
                == wall
        };
        let strut = body
            .edges()
            .find(|&(k, _)| {
                let ends = <[_; 2]>::from(body.edge_vertices(k).unwrap());
                ends.contains(&s_lo) && ends.contains(&s_hi)
            })
            .unwrap()
            .1
            .clone();
        let h_s = [strut.he_plus, strut.he_minus]
            .into_iter()
            .find(|&he| !on_wall(&body, he))
            .unwrap();
        let h = body.get_half_edge(h_s).unwrap().clone();
        let s0 = h.start;
        let h_next = h.next;
        let s1 = body.get_half_edge(h_next).unwrap().start;
        let point = |body: &Body<T>, v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let (q0, q1) = (point(&body, s0), point(&body, s1));
        // The flap's far side: the chord from the strut toward the ruling at
        // `u = 5`, carried 1.3 times as far, at each end's height.
        let past = |q: Point3<T>| {
            let toward = at(5.0, mid(q.z));
            q + (toward - q) * T::from_f64(1.3)
        };
        let (a0, a1) = (past(q0), past(q1));

        let strut1 = body
            .mev_line(
                MevSite::Fan {
                    he1: h_next,
                    he2: h_next,
                },
                a1,
                tol(),
            )
            .unwrap();
        let strut0 = body
            .mev_line(MevSite::Fan { he1: h_s, he2: h_s }, a0, tol())
            .unwrap();
        let flap = body
            .mef(
                MefSite::Chords {
                    he1: strut0.he_minus,
                    he2: strut1.he_minus,
                },
                EdgeCurveSpec::line_between(a0, a1),
                FaceSurface::New {
                    surface: plane(&[a0, q0, q1, a1], tol()),
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol(),
            )
            .unwrap()
            .face;
        topo::mint_pcurves(&mut body, tol()).unwrap();
        (body, wall, flap)
    }
    // The sheet and its flap are construction state tier 3 refuses, so
    // the pair is asked on fixture facts, which hold no class. Its seed face is still pending, and tier 3's first
    // word on a body with a pending face is the session box's: the face
    // has no surface described yet (`NotDescribed`).
    let (body, wall, flap) = pierced::<f64>();
    let report = injective_on(
        &sheet(&body, "NotDescribed"),
        Some(vec![wall, flap]),
        BUDGET,
    );
    let (twin, tw, tf) = pierced::<Interval>();
    same_class(
        "the seam-crossing wall and its flap",
        &report,
        &injective_on(&sheet(&twin, "NotDescribed"), Some(vec![tw, tf]), BUDGET),
    );
    println!(
        "[selfx] the seam-crossing wall and its flap: {:?} {:?}",
        report.verdict, report.receipt
    );
    let BoundVerdict::Crossed(side_change) = report.verdict else {
        panic!(
            "the flap crosses the wall at u = 5 and is told so by a change of side: {:?} {:?}",
            report.verdict, report.receipt
        )
    };
    let (a, b) = side_change.faces;
    assert!(
        (a, b) == (wall, flap) || (a, b) == (flap, wall),
        "the side change is the wall's {wall:?} and the flap's {flap:?}: {side_change:?}"
    );
}

// ------------------------------------------- a two-line corner in pieces

/// **The flush union of two cubes** of side `s`, the lower with its low
/// corner at `at`, the upper standing on it, moved over by half a side
/// along `x` (the other way where `mirrored`) and a quarter along `y`:
/// one solid. The upper cube's corner lands inside the lower one's top
/// edge and the lower one's top edge inside the upper's bottom edge, so
/// each of those two walls has a vertex in the middle of a straight run
/// of its boundary and the two meet at that vertex alone; the lower
/// cube's top face is reflex there.
fn flush_union_op<T: Scalar>(
    at: [f64; 3],
    s: f64,
    mirrored: bool,
) -> Result<topo::BooleanResult<T>, topo::BooleanError> {
    use sweep::test_support::{brick, finished};
    let [x, y, z] = at;
    let over = if mirrored { -0.5 * s } else { 0.5 * s };
    let lower = finished(
        "the lower cube",
        brick::<T>((x, x + s), (y, y + s), (z, z + s), tol()),
        tol(),
    );
    let upper = finished(
        "the upper cube",
        brick::<T>(
            (x + over, x + over + s),
            (y + 0.25 * s, y + 1.25 * s),
            (z + s, z + 2.0 * s),
            tol(),
        ),
        tol(),
    );
    topo::union(&lower, &upper, tol())
}

/// [`flush_union_op`], built.
fn flush_union<T: Scalar>(at: [f64; 3], s: f64, mirrored: bool) -> topo::AtRestBody<T> {
    built(flush_union_op(at, s, mirrored))
}

/// **The same union of two extruded squares turned by `phi` in their
/// sketch plane**, about the origin: every side wall's chart runs along
/// a turned edge, and the reflex top face's corner is turned in its own
/// chart.
fn flush_union_of_turned_profiles<T: Scalar>(phi: f64) -> topo::AtRestBody<T> {
    use sweep::test_support::{finished, prism_at};
    let (c, s) = (phi.cos(), phi.sin());
    let square = |x: f64, y: f64, z0: f64| {
        let corner = |u: f64, v: f64| {
            (
                Point2::new(T::from_f64(c * u - s * v), T::from_f64(s * u + c * v)),
                T::zero(),
            )
        };
        let verts = vec![
            corner(x, y),
            corner(x + 1.0, y),
            corner(x + 1.0, y + 1.0),
            corner(x, y + 1.0),
        ];
        finished(
            "a turned square's prism",
            prism_at(verts, T::from_f64(z0), T::one(), tol()),
            tol(),
        )
    };
    built(topo::union(
        &square(0.1, 0.2, 0.0),
        &square(0.6, 0.45, 1.0),
        tol(),
    ))
}

/// The body is embedded at both scalars, through the verdict door and
/// by its receipt ([`holds_at_both`]).
fn embedded_at_both(
    what: &str,
    float: topo::AtRestBody<f64>,
    interval: topo::AtRestBody<Interval>,
) {
    use topo::clearance::Embedding;
    let (float, interval) = (float.into_body(), interval.into_body());
    assert_eq!(
        embedding(&float).verdict,
        Embedding::Embedded,
        "{what}: the door"
    );
    assert_eq!(
        embedding(&interval).verdict,
        Embedding::Embedded,
        "{what}: the door at Interval"
    );
    holds_at_both(what, float, interval);
}

/// A generic turn: 0.7 rad about the axis `(2, 3, 6)/7` through a point
/// off every face.
fn generic_turn() -> geom_core::Affine3<f64> {
    geom_core::Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        geom_core::Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    )
}

/// **A flush union holds across its straight and its reflex corners, at
/// a dyadic placement.** Each wall's cell at the split vertex is two
/// pieces, and the two walls depart piece pair by piece pair.
///
/// What this row and the nine holding rows after it pin is the reading
/// as a whole: each is red on the landing branch without it (measured
/// with this file copied onto `8d34076a9e`: a two-line corner read by
/// its leans, both zero on the walls and negative on the top face,
/// refuses `Uncertified { Departure }` at the vertex or runs out of
/// depth). None of them sees a rule of the pieces on its own (which
/// piece pairs are asked, a piece's zero): those are pinned by
/// `injective::presentation_rows` and by
/// [`a_flap_through_a_reflex_face_off_its_ray_never_holds`].
#[test]
fn a_flush_union_holds_across_its_straight_corners() {
    embedded_at_both(
        "the flush union",
        flush_union::<f64>([0.0; 3], 1.0, false),
        flush_union::<Interval>([0.0; 3], 1.0, false),
    );
}

/// **The same union off the dyadic grid**: built at `(0.1, 0.2, 0.3)`,
/// where no chart operation on its edges is exact. Red on a reading
/// that needs the leans exactly zero, and on the departure metered at
/// a cell's width (the L-shaped top face's cell across a shared edge is
/// a strip a rounding wide there).
#[test]
fn a_flush_union_built_off_the_dyadic_grid_holds() {
    let at = [0.1, 0.2, 0.3];
    embedded_at_both(
        "the flush union built at (0.1, 0.2, 0.3)",
        flush_union::<f64>(at, 1.0, false),
        flush_union::<Interval>(at, 1.0, false),
    );
}

/// **With sides 0.7**, built at `(0.1, 0.2, 0.3)`.
#[test]
fn a_flush_union_of_side_0_7_holds() {
    let at = [0.1, 0.2, 0.3];
    embedded_at_both(
        "the flush union of side 0.7",
        flush_union::<f64>(at, 0.7, false),
        flush_union::<Interval>(at, 0.7, false),
    );
}

/// **Moved by `(1/3, 10.1, -7.7)`**: the placement at which a reading by
/// exact leans held at `f64` and refused at `Interval`.
#[test]
fn a_flush_union_moved_off_the_dyadic_grid_holds() {
    let by = geom_core::Affine3::translation(geom_core::Vec3::new(1.0 / 3.0, 10.1, -7.7));
    embedded_at_both(
        "the flush union moved by (1/3, 10.1, -7.7)",
        moved(&flush_union::<f64>([0.0; 3], 1.0, false), &by),
        moved(&flush_union::<Interval>([0.0; 3], 1.0, false), &by),
    );
}

/// **At the session box's wall**, built several hundred units out on
/// every axis. At the tightest band the `Interval` union itself does not
/// build there: the Boolean escalates at `topo::ContainRead::Edge`, its
/// contact edge's enclosure (1.5e-12 m at 700 units) wider than the
/// band's zero
/// (`work/censusread/a-flush-union-at-the-session-boxs-wall-does-not-build-at-interval-at-the-tightest-eps.md`).
/// That is the Boolean's refusal, not this reading's: the row then says
/// so and asserts the `f64` body alone.
#[test]
fn a_flush_union_at_the_session_boxs_wall_holds() {
    // Pinned red at 1e-12: the `Interval` union escalates a minted edge's
    // `geom_brep::CertifyRead::EndpointEnd` there
    // (`work/censusread/a-flush-union-at-the-session-boxs-wall-does-not-build-at-interval-at-the-tightest-eps.md`).
    // The sample and the bound are this kernel's, and move with the planes'
    // rounding.
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[test_utils::least_eps()],
        "the flush union at the wall",
        &[
            "the op builds: Err(Euler(DescriptionUncertified { edge: Minted",
            "error: Escalated { check: EndpointEnd, sample: 8",
            "hi: 2.8421709430404007e-12",
            "predicate: Some(\"geom_brep::CertifyRead::EndpointEnd\")",
        ],
        a_flush_union_at_the_session_boxs_wall_holds_row,
    );
}

/// The row [`a_flush_union_at_the_session_boxs_wall_holds`] runs, under its pin.
fn a_flush_union_at_the_session_boxs_wall_holds_row() {
    let at = [700.3, -600.7, 500.1];
    let interval = match flush_union_op::<Interval>(at, 1.0, false) {
        Err(e)
            if tol().eps() < 1e-11
                && format!("{e:?}").contains("predicate: Some(\"topo::ContainRead::Edge\")") =>
        {
            println!(
                "SKIPPED at ε {:e}: the flush union at the wall does not build at Interval: {e:?}",
                tol().eps()
            );
            let float = flush_union::<f64>(at, 1.0, false).into_body();
            assert_eq!(
                embedding(&float).verdict,
                topo::clearance::Embedding::Embedded,
                "the flush union at the wall, f64 alone: the door"
            );
            let report = injective(&float, None, BUDGET);
            assert_holds("the flush union at the wall, f64 alone", &report, &float);
            return;
        }
        op => built(op),
    };
    embedded_at_both(
        "the flush union at the wall",
        flush_union::<f64>(at, 1.0, false),
        interval,
    );
}

/// **Turned about a generic axis.** A straight corner's two edges are
/// then two stored lines a rounding off one line, convex or reflex by
/// that rounding. Red on a reading by the leans' signs, which the
/// rounding decides either way (measured on the landing branch without
/// the pieces: the turned walls split at their vertex down to the depth
/// floor).
#[test]
fn a_turned_flush_union_holds() {
    let at = [0.1, 0.2, 0.3];
    embedded_at_both(
        "the turned flush union",
        moved(&flush_union::<f64>(at, 1.0, false), &generic_turn()),
        moved(&flush_union::<Interval>(at, 1.0, false), &generic_turn()),
    );
}

/// **Its mirror image, turned**: the upper cube moved the other way.
#[test]
fn a_mirrored_turned_flush_union_holds() {
    let at = [0.1, 0.2, 0.3];
    embedded_at_both(
        "the mirrored flush union, turned",
        moved(&flush_union::<f64>(at, 1.0, true), &generic_turn()),
        moved(&flush_union::<Interval>(at, 1.0, true), &generic_turn()),
    );
}

/// `b` mirrored across the plane through `(0.1, -0.2, 0.4)` normal to
/// `(1, 2, 3)`, at rest: the mirror door carries no stored pcurve row,
/// and the finish completes the image's.
fn mirrored_across_a_generic_plane<T: Scalar>(b: &topo::AtRestBody<T>) -> topo::AtRestBody<T> {
    use sweep::test_support::finished;
    let at = T::from_f64;
    let reflection = topo::Reflection::across(
        Point3::new(at(0.1), at(-0.2), at(0.4)),
        geom_core::Vec3::new(at(1.0), at(2.0), at(3.0)),
        tol(),
    )
    .expect("a plane with a normal");
    finished(
        "the mirror image",
        topo::mirror_body(b, &reflection, tol()).expect("the body mirrors"),
        tol(),
    )
}

/// **Mirrored across a generic plane**, by the mirror door.
#[test]
fn a_flush_union_mirrored_across_a_generic_plane_holds() {
    let at = [0.1, 0.2, 0.3];
    embedded_at_both(
        "the flush union's mirror image",
        mirrored_across_a_generic_plane(&flush_union::<f64>(at, 1.0, false)),
        mirrored_across_a_generic_plane(&flush_union::<Interval>(at, 1.0, false)),
    );
}

/// **A hundred units out**, moved off the grid on every axis.
#[test]
fn a_flush_union_a_hundred_units_out_holds() {
    let by = geom_core::Affine3::translation(geom_core::Vec3::new(100.3, -99.7, 100.1));
    embedded_at_both(
        "the flush union a hundred units out",
        moved(&flush_union::<f64>([0.1, 0.2, 0.3], 1.0, false), &by),
        moved(&flush_union::<Interval>([0.1, 0.2, 0.3], 1.0, false), &by),
    );
}

/// **With the profiles turned in their sketch plane**, so each face is
/// turned in its own chart ([`flush_union_of_turned_profiles`]).
#[test]
fn a_flush_union_of_profiles_turned_in_their_sketch_plane_holds() {
    embedded_at_both(
        "the flush union of turned profiles",
        flush_union_of_turned_profiles::<f64>(0.37),
        flush_union_of_turned_profiles::<Interval>(0.37),
    );
}

/// **The flush union with a triangle hung from one of its vertices**:
/// the vertex at `v`, the face the flap is asked against (the one at
/// the vertex normal to axis `target`), the horizontal or upright face
/// whose loop the two struts hang in (normal to `strut`, so the target
/// keeps its two edges at the vertex), and the flap's two far points.
/// The body, the target face and the flap.
fn flapped<T: Scalar>(
    v: [f64; 3],
    target: usize,
    strut: usize,
    far: [[f64; 3]; 2],
) -> (Body<T>, FaceKey, FaceKey) {
    use geom_brep::EdgeCurveSpec;
    use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
    use topo::test_support::plane;

    let mut body = flush_union::<T>([0.0; 3], 1.0, false).into_body();
    let at = |[x, y, z]: [f64; 3]| Point3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z));
    let v_at = at(v);
    let v = body
        .vertices()
        .find(|(_, x)| (*body.get_point(x.point).unwrap() - v_at).norm().hi() < 1e-12)
        .unwrap()
        .0;
    // The half-edges that start at the vertex, each with its face and
    // the axis its face's plane is normal to.
    let face_of = |body: &Body<T>, he| {
        body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
            .unwrap()
            .face
    };
    let normal_to = |body: &Body<T>, f: FaceKey| {
        let Surface::Plane { frame } = surface(body, f) else {
            panic!("a brick's face is a plane");
        };
        let n = frame.axis();
        [mid(n.x), mid(n.y), mid(n.z)]
            .iter()
            .position(|c| c.abs() > 0.5)
            .unwrap()
    };
    let starts: Vec<_> = body
        .edges()
        .flat_map(|(_, e)| [e.he_plus, e.he_minus])
        .filter(|&he| body.get_half_edge(he).unwrap().start == v)
        .collect();
    let on = |axis: usize| {
        starts
            .iter()
            .copied()
            .find(|&he| normal_to(&body, face_of(&body, he)) == axis)
            .unwrap()
    };
    let face = face_of(&body, on(target));
    let h = on(strut);
    let (a0, a1) = (at(far[0]), at(far[1]));
    let fan = MevSite::Fan { he1: h, he2: h };
    let strut0 = body.mev_line(fan, a0, tol()).unwrap();
    let strut1 = body.mev_line(fan, a1, tol()).unwrap();
    let flap = body
        .mef(
            MefSite::Chords {
                he1: strut0.he_minus,
                he2: strut1.he_minus,
            },
            EdgeCurveSpec::line_between(a0, a1),
            FaceSurface::New {
                surface: plane(&[a0, v_at, a1], tol()),
                sense: geom_brep::FaceSense::ALONG,
            },
            tol(),
        )
        .unwrap()
        .face;
    topo::mint_pcurves(&mut body, tol()).unwrap();
    (body, face, flap)
}

/// The face and the flap of [`flapped`] cross: told so at both scalars,
/// `Violated` where distance finds a coincidence first, `Crossed` where
/// the change of side does (`topo::injective::shown_to_cross`, read on a
/// pair the certificate splits beside the shared vertex).
fn a_flap_crosses(what: &str, v: [f64; 3], target: usize, strut: usize, far: [[f64; 3]; 2]) {
    // The flap on its struts is construction state tier 3 refuses
    // (scaffold edges at rest), so the pair is asked on fixture facts,
    // which hold no class.
    let (body, face, flap) = flapped::<f64>(v, target, strut, far);
    let report = injective_on(
        &sheet(&body, "ScaffoldAtRest"),
        Some(vec![face, flap]),
        BUDGET,
    );
    let (twin, tf, tfl) = flapped::<Interval>(v, target, strut, far);
    let ireport = injective_on(&sheet(&twin, "ScaffoldAtRest"), Some(vec![tf, tfl]), BUDGET);
    same_class(what, &report, &ireport);
    println!("[pieces] {what}: {:?} {:?}", report.verdict, report.receipt);
    for r in [&report, &ireport] {
        assert!(
            matches!(
                r.verdict,
                BoundVerdict::Violated(_) | BoundVerdict::Crossed(_)
            ),
            "{what}: the flap crosses the face at the vertex: {:?} {:?}",
            r.verdict,
            r.receipt
        );
    }
}

/// **A flap through a wall's run at its vertex never holds.** On the
/// flush union's wall `x = 1`, whose top edge the vertex `(1, 0.25, 1)`
/// splits, hangs a triangle from that vertex to `(1.3, 0.15, 0.2)` and
/// `(0.7, 0.35, 0.2)`. It shares the vertex alone with the wall and
/// crosses it along the segment from the vertex down to `(1, 0.25, 0.2)`.
///
/// This is the negative row of a straight corner as a whole, and it
/// does NOT turn on a rule of the pieces: the crossing lies exactly on
/// the ray that cuts the corner, which both pieces hold, and it runs on
/// clear of the vertex, where it is found whatever the vertex's cells
/// read. It stays a crossing with one piece pair asked for all, with the
/// carrier arm reading one piece, and with either piece dropped
/// (measured `Violated`; since a pair of faces that share a vertex alone
/// is the certificate's beside it, PR 9557, it reads `Crossed`). The row that turns on those is
/// [`a_flap_through_a_reflex_face_off_its_ray_never_holds`].
#[test]
fn a_flap_through_a_run_at_its_vertex_never_holds() {
    a_flap_crosses(
        "the wall and the flap through its run",
        [1.0, 0.25, 1.0],
        0,
        2,
        [[1.3, 0.15, 0.2], [0.7, 0.35, 0.2]],
    );
}

/// **A flap through the reflex top face, off its ray, never holds.** The
/// lower cube's top face is L-shaped, reflex at `(0.5, 0.25, 1)`. A
/// triangle from that vertex to `(0.4, 0.05, 1.3)` and `(0.5, 0.05, 0.7)`
/// crosses it toward `-y`, inside one piece of the corner and off the
/// ray. Every cell pair at the vertex has to refuse for the walk to
/// reach the crossing: a wrong certificate there hides it, and the pair
/// then runs out of depth with no witness.
///
/// Told `Crossed` by a change of side in a cell beside the vertex.
/// Red (`Refused(Budget { Depth })` in place of a crossing, measured)
/// if one piece pair parted certifies the face pair, if a carrier that
/// signs one piece of the other face certifies it, or if either piece
/// of a two-piece corner is dropped.
#[test]
fn a_flap_through_a_reflex_face_off_its_ray_never_holds() {
    a_flap_crosses(
        "the reflex top face and the flap toward -y",
        [0.5, 0.25, 1.0],
        2,
        0,
        [[0.4, 0.05, 1.3], [0.5, 0.05, 0.7]],
    );
}

// ------------------------------- a vertex on one line of a wall's edges

/// **A half rod with a block under its flat face**: the half disc
/// `x² + y² ≤ r²`, `y ≥ 0` over `z ∈ [0, 2]`, united with the block
/// `[x0, r] × [-d, 0] × [z0, z1]`. The block's corners `(r, 0, z0)` and
/// `(r, 0, z1)` land on the wall's ruling `x = r`, `y = 0`, so that line
/// of the wall is three edges, and the wall meets each of the block's
/// two horizontal faces, at its corner, at one of those vertices alone.
fn half_rod_on_a_block_at<T: Scalar>(
    r: f64,
    x0: f64,
    d: f64,
    (z0, z1): (f64, f64),
) -> topo::AtRestBody<T> {
    use sweep::test_support::{brick, finished, prism_at};
    let at = T::from_f64;
    let half = finished(
        "the half rod",
        prism_at(
            vec![
                (Point2::new(at(-r), T::zero()), T::zero()),
                (Point2::new(at(r), T::zero()), T::one()),
            ],
            T::zero(),
            at(2.0),
            tol(),
        ),
        tol(),
    );
    let block = finished(
        "the block",
        brick::<T>((x0, r), (-d, 0.0), (z0, z1), tol()),
        tol(),
    );
    built(topo::union(&half, &block, tol()))
}

/// [`half_rod_on_a_block_at`] on the dyadic grid: radius 1, the block
/// `[0, 1] × [-1, 0] × [0.5, 1.5]`.
fn half_rod_on_a_block<T: Scalar>() -> topo::AtRestBody<T> {
    half_rod_on_a_block_at(1.0, 0.0, 1.0, (0.5, 1.5))
}

/// `b` mirrored across the plane through `point` with normal `normal`,
/// its rows completed. `topo::mirror_body` carries no pcurve row, so the
/// image's rows are completed as the finish completes them
/// (`topo::test_support::completed`), which is how every row of this
/// file holds a mirrored body: without them no chart face is read and
/// every pair refuses.
fn mirrored_across<T: Scalar>(b: &Body<T>, point: [f64; 3], normal: [f64; 3]) -> Body<T> {
    let across = topo::Reflection::across(
        Point3::new(point[0], point[1], point[2]).map(T::from_f64),
        geom_core::Vec3::new(normal[0], normal[1], normal[2]).map(T::from_f64),
        tol(),
    )
    .unwrap();
    let mirrored =
        topo::test_support::completed(topo::mirror_body(b, &across, tol()).unwrap(), tol())
            .expect("the mirror image's rows complete");
    assert!(
        mirrored.pcurves().next().is_some(),
        "the mirror image holds its rows"
    );
    mirrored
}

/// `b` mirrored across the plane through `(0.1, -0.2, 0.4)` with normal
/// `(1, 2, 3)`: a mirror across no axis plane.
fn mirrored_generically<T: Scalar>(b: &Body<T>) -> Body<T> {
    mirrored_across(b, [0.1, -0.2, 0.4], [1.0, 2.0, 3.0])
}

/// The cylinder wall of `body`, and the faces that share a vertex with
/// it and no edge.
fn wall_and_the_faces_at_a_vertex_alone<T: Scalar>(body: &Body<T>) -> (FaceKey, Vec<FaceKey>) {
    let wall = body
        .faces()
        .map(|(k, _)| k)
        .find(|&k| matches!(surface(body, k), Surface::Cylinder { .. }))
        .unwrap();
    let face_of = |he| {
        body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
            .unwrap()
            .face
    };
    let halves: Vec<_> = body
        .edges()
        .flat_map(|(_, e)| [(e.he_plus, e.he_minus), (e.he_minus, e.he_plus)])
        .collect();
    let on_wall: BTreeSet<VertexKey> = halves
        .iter()
        .filter(|&&(h, _)| face_of(h) == wall)
        .map(|&(h, _)| body.get_half_edge(h).unwrap().start)
        .collect();
    let across: BTreeSet<FaceKey> = halves
        .iter()
        .filter(|&&(h, _)| face_of(h) == wall)
        .map(|&(_, mate)| face_of(mate))
        .collect();
    let alone: BTreeSet<FaceKey> = halves
        .iter()
        .filter(|&&(h, _)| on_wall.contains(&body.get_half_edge(h).unwrap().start))
        .map(|&(h, _)| face_of(h))
        .filter(|f| *f != wall && !across.contains(f))
        .collect();
    (wall, alone.into_iter().collect())
}

/// A rigid turn about a generic axis, and a placement a hundred units
/// from the origin.
fn turned_and_far() -> [(&'static str, Option<geom_core::Affine3<f64>>); 3] {
    use geom_core::{Affine3, Vec3};
    [
        ("as built", None),
        (
            "turned about a generic axis",
            Some(Affine3::rotation_about_axis(
                Point3::new(0.3, -0.2, 0.1),
                Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
                0.7,
            )),
        ),
        (
            "a hundred units off",
            Some(Affine3::translation(Vec3::new(100.0, -100.0, 100.0))),
        ),
    ]
}

/// `b` in one of [`turned_and_far`]'s poses.
fn in_pose<T: Scalar>(b: topo::AtRestBody<T>, m: Option<&geom_core::Affine3<f64>>) -> Body<T> {
    match m {
        Some(m) => moved(&b, m).into_body(),
        None => b.into_body(),
    }
}

/// **The wall of a half rod holds against each block face that meets it
/// at one vertex in the middle of its ruling**, as built, at `f64`: the
/// per-PR row of
/// [`a_wall_holds_against_a_face_at_a_vertex_mid_ruling`], which runs
/// the poses, the off-grid build, `Interval` and the whole body in the
/// slow set. Red if a shared vertex on one side of a wall's cell, at no
/// corner of it, has no zero.
#[test]
fn a_wall_holds_against_a_face_at_a_vertex_mid_ruling_as_built() {
    let body = half_rod_on_a_block::<f64>().into_body();
    let (wall, alone) = wall_and_the_faces_at_a_vertex_alone(&body);
    assert_eq!(alone.len(), 2, "two faces share one vertex with the wall");
    for f in alone {
        let report = injective(&body, Some(vec![wall, f]), BUDGET);
        assert!(
            matches!(report.verdict, BoundVerdict::Holds),
            "the wall against {f:?}: {:?} {:?}",
            report.verdict,
            report.receipt
        );
    }
}

/// **A wall holds against a face that meets it at one vertex in the
/// middle of its ruling**, at both scalars: the half rod's wall against
/// each of the block's two horizontal faces, whose corner is on the
/// ruling, and the whole body, at the verdict door too. Two builds, one
/// on the dyadic grid and one off it (radius 0.7, the block
/// `[0.13, 0.7] × [-0.61, 0] × [0.3, 1.7]`), each as built, turned about
/// a generic axis and a hundred units off.
///
/// The wall's cell at the vertex has the ruling as its side, zero under
/// a plane through the ruling's line, and the block's face leaves its
/// corner to that plane's other side.
///
/// Red if a shared vertex on one side of a wall's cell, at no corner of
/// it, has no zero: the wall is not presented in any cell holding the
/// vertex, and the pair refuses `Uncertified { Departure }` at the
/// vertex at the depth budget. Red on the off-grid build alone if the
/// two edges of the ruling that meet at the vertex, whose stored ends
/// there are `0.3` and `0.30000000000000004`, are not read as one line
/// across their joint: the `f64` wall is then not covered at the vertex
/// and never reaches its zero, while the `Interval` one, whose two ends
/// are brackets that overlap, holds.
#[test]
fn a_wall_holds_against_a_face_at_a_vertex_mid_ruling() {
    use topo::clearance::Embedding;

    type Build<T> = fn() -> topo::AtRestBody<T>;
    let builds: [(&str, Build<f64>, Build<Interval>); 2] = [
        ("on the grid", half_rod_on_a_block, half_rod_on_a_block),
        (
            "off the grid",
            || half_rod_on_a_block_at(0.7, 0.13, 0.61, (0.3, 1.7)),
            || half_rod_on_a_block_at(0.7, 0.13, 0.61, (0.3, 1.7)),
        ),
    ];
    for (grid, float, twin) in builds {
        for (pose, m) in turned_and_far() {
            let what = format!("{grid}, {pose}");
            let float = in_pose(float(), m.as_ref());
            let twin = in_pose(twin(), m.as_ref());
            let (wall, alone) = wall_and_the_faces_at_a_vertex_alone(&float);
            let (twin_wall, twin_alone) = wall_and_the_faces_at_a_vertex_alone(&twin);
            assert_eq!(
                (alone.len(), twin_alone.len()),
                (2, 2),
                "{what}: the block's two horizontal faces meet the wall at a vertex alone"
            );
            for (f, g) in alone.into_iter().zip(twin_alone) {
                let report = injective(&float, Some(vec![wall, f]), BUDGET);
                let at_interval = injective(&twin, Some(vec![twin_wall, g]), BUDGET);
                same_class(
                    &format!("{what}: the wall and a face at its ruling's vertex"),
                    &report,
                    &at_interval,
                );
                assert!(
                    matches!(report.verdict, BoundVerdict::Holds) && report.receipt.certified > 0,
                    "{what}: {:?} {:?}",
                    report.verdict,
                    report.receipt
                );
            }
            assert_eq!(
                embedding_of(&float),
                Embedding::Embedded,
                "{what}: the verdict door, at f64"
            );
            holds_at_both(&what, float, twin);
        }
    }
}

// --------------------------- a vertex in the middle of a wall's circle

/// **A rod standing on a half rod's flat face**: the half disc
/// `x² + y² ≤ r²`, `y ≥ 0` over `z ∈ [0, h]`, united with the rod of the
/// same radius about the same axis over `z ∈ [z0, z1]`, `0 < z0 < h < z1`,
/// its circle two arcs meeting at azimuths `θ` and `θ + π`. The rod's
/// foot circle at `z0` passes through the flat face's two upper corners
/// `(±r, 0, z0)`, each in the middle of one of its arcs, and each of the
/// rod's two wall faces meets the flat face at one of those vertices
/// alone; at each, one of the corner's edges runs along the foot
/// circle's plane into the circle.
fn rod_on_a_half_rod_at<T: Scalar>(
    r: f64,
    theta: f64,
    h: f64,
    (z0, z1): (f64, f64),
) -> topo::AtRestBody<T> {
    use sweep::test_support::{finished, prism_at};
    let at = T::from_f64;
    let half = finished(
        "the half rod",
        prism_at(
            vec![
                (Point2::new(at(-r), T::zero()), T::zero()),
                (Point2::new(at(r), T::zero()), T::one()),
            ],
            T::zero(),
            at(h),
            tol(),
        ),
        tol(),
    );
    let (c, s) = (r * theta.cos(), r * theta.sin());
    let rod = finished(
        "the rod",
        prism_at(
            vec![
                (Point2::new(at(c), at(s)), T::one()),
                (Point2::new(at(-c), at(-s)), T::one()),
            ],
            at(z0),
            at(z1 - z0),
            tol(),
        ),
        tol(),
    );
    built(topo::union(&rod, &half, tol()))
}

/// [`rod_on_a_half_rod_at`] on the dyadic grid: radius 1, the half rod to
/// `z = 2`, the rod over `[1, 3]`, its arcs meeting at azimuths `1.3` and
/// `1.3 + π`.
fn rod_on_a_half_rod<T: Scalar>() -> topo::AtRestBody<T> {
    rod_on_a_half_rod_at(1.0, 1.3, 2.0, (1.0, 3.0))
}

/// [`rod_on_a_half_rod_at`] off the grid: radius 0.7, the half rod to
/// `z = 1.3`, the rod over `[0.61, 2.2]`, its arcs meeting at `1.1`.
fn rod_on_a_half_rod_off_the_grid<T: Scalar>() -> topo::AtRestBody<T> {
    rod_on_a_half_rod_at(0.7, 1.1, 1.3, (0.61, 2.2))
}

/// The pairs of faces of `body` that share a vertex and no edge, one of
/// them a cylinder's: in [`rod_on_a_half_rod_at`] three, the rod's two
/// wall faces (one to each arc) against the flat face among them.
fn cylinder_pairs_at_a_vertex_alone<T: Scalar>(body: &Body<T>) -> Vec<(FaceKey, FaceKey)> {
    use std::collections::BTreeMap;
    let mut edges: BTreeMap<FaceKey, BTreeSet<topo::EdgeKey>> = BTreeMap::new();
    let mut vertices: BTreeMap<FaceKey, BTreeSet<VertexKey>> = BTreeMap::new();
    for (k, e) in body.edges() {
        for he in [e.he_plus, e.he_minus] {
            let half = body.get_half_edge(he).unwrap();
            let face = body.get_loop(half.parent_loop).unwrap().face;
            edges.entry(face).or_default().insert(k);
            vertices.entry(face).or_default().insert(half.start);
        }
    }
    let cylinder = |f: FaceKey| matches!(surface(body, f), Surface::Cylinder { .. });
    let faces: Vec<FaceKey> = vertices.keys().copied().collect();
    let mut pairs = Vec::new();
    for (i, &f) in faces.iter().enumerate() {
        for &g in &faces[i + 1..] {
            let alone =
                !vertices[&f].is_disjoint(&vertices[&g]) && edges[&f].is_disjoint(&edges[&g]);
            if alone && (cylinder(f) || cylinder(g)) {
                pairs.push((f, g));
            }
        }
    }
    pairs
}

/// **The rod's wall holds against the half rod's flat face at a vertex
/// in the middle of its foot circle**, as built, at `f64`: the per-PR
/// row of [`a_wall_holds_against_a_face_at_a_vertex_mid_circle`], which
/// runs the poses, the off-grid build and `Interval` in the slow set.
/// Red if a shared vertex in the middle of a circle side has no zero, or
/// if nothing holding the whole circle is offered to sign it.
#[test]
fn a_wall_holds_against_a_face_at_a_vertex_mid_circle_as_built() {
    let body = rod_on_a_half_rod::<f64>().into_body();
    let pairs = cylinder_pairs_at_a_vertex_alone(&body);
    assert!(
        !pairs.is_empty(),
        "the rod's wall meets the flat face at vertices alone"
    );
    for (f, g) in pairs {
        let report = injective(&body, Some(vec![f, g]), BUDGET);
        assert!(
            matches!(report.verdict, BoundVerdict::Holds) && report.receipt.certified > 0,
            "the wall against the flat face: {:?} {:?}",
            report.verdict,
            report.receipt
        );
    }
}

/// **A wall holds against a face that meets it at one vertex in the
/// middle of its circle**, at both scalars: the rod's wall against the
/// half rod's flat face ([`rod_on_a_half_rod_at`]), whose corner at each
/// vertex has one edge down the half rod's wall and one along the foot
/// circle's plane, into the circle. On the dyadic grid and off it, each
/// as built, turned about a generic axis, a hundred units off and
/// mirrored across a generic plane.
///
/// The wall's cell at the vertex has the circle as its side. The
/// circle's plane holds the corner's edge along it and does not part
/// them; a sphere through the circle, centred below it on the axis,
/// has the wall outside and the corner inside.
///
/// Red if a circle's side through a shared vertex names no zero (the
/// wall's cell is then read by value, which cannot be strict at a point
/// the separator vanishes on, and the pair refuses
/// `Uncertified { Departure }` at the depth budget), or if no separator
/// but the circle's plane is offered.
#[test]
fn a_wall_holds_against_a_face_at_a_vertex_mid_circle() {
    type Build<T> = fn() -> topo::AtRestBody<T>;
    let builds: [(&str, Build<f64>, Build<Interval>); 2] = [
        ("on the grid", rod_on_a_half_rod, rod_on_a_half_rod),
        (
            "off the grid",
            rod_on_a_half_rod_off_the_grid,
            rod_on_a_half_rod_off_the_grid,
        ),
    ];
    for (grid, float, twin) in builds {
        let mut poses: Vec<(String, Body<f64>, Body<Interval>)> = turned_and_far()
            .into_iter()
            .map(|(pose, m)| {
                (
                    format!("{grid}, {pose}"),
                    in_pose(float(), m.as_ref()),
                    in_pose(twin(), m.as_ref()),
                )
            })
            .collect();
        poses.push((
            format!("{grid}, mirrored across a generic plane"),
            mirrored_generically(&float().into_body()),
            mirrored_generically(&twin().into_body()),
        ));
        for (what, float, twin) in poses {
            let pairs = cylinder_pairs_at_a_vertex_alone(&float);
            let twin_pairs = cylinder_pairs_at_a_vertex_alone(&twin);
            assert!(
                !pairs.is_empty() && pairs.len() == twin_pairs.len(),
                "{what}: faces meet a wall at vertices alone, alike at both scalars: {pairs:?} {twin_pairs:?}"
            );
            for ((f, g), (tf, tg)) in pairs.into_iter().zip(twin_pairs) {
                let report = injective(&float, Some(vec![f, g]), BUDGET);
                let at_interval = injective(&twin, Some(vec![tf, tg]), BUDGET);
                same_class(
                    &format!("{what}: the wall and the face at its circle's vertices"),
                    &report,
                    &at_interval,
                );
                assert!(
                    matches!(report.verdict, BoundVerdict::Holds) && report.receipt.certified > 0,
                    "{what}: {:?} {:?}",
                    report.verdict,
                    report.receipt
                );
            }
            holds_at_both(&what, float, twin);
        }
    }
}

/// **The ring and the block hold mirrored across a plane that is no
/// axis plane**, at both scalars and at the verdict door: the ring a
/// milliradian short of a turn, and the half rod on its block on the
/// dyadic grid and off it, the block's wall against each face it meets
/// at one vertex in the middle of its ruling too. Mirrored across an axis
/// plane they hold as well. With
/// [`a_wall_holds_against_a_face_at_a_vertex_mid_ruling`] and
/// [`a_ring_a_milliradian_short_of_a_full_turn_holds_across_its_gap`]
/// (as built, turned, a hundred units off) this is the fourth pose.
///
/// What each leg rests on, each of which refused once:
///
/// - **The rim rows are coordinate lines.** The mirror's image derives
///   its rows again, and a rim circle's row once kept a rounding in its
///   axial channel at `f64` and read as no coordinate line
///   (`work/pcert/a-cylinder-rim-on-a-turned-frame-stores-a-rounding-in-its-axial-channel-at-f64.md`).
/// - **The ring's wall meets one copy of its extent.** Its extent in the
///   angle ends a rounding past a whole turn, `9.8e-15`, inside the slack
///   `sheets` reads an extent with (`1.1e-14`)
///   (`work/embedchart/an-extent-short-of-a-turn-enclosed-a-rounding-past-it-meets-its-own-copy.md`).
/// - **The block's wall is signed apart from the face at the vertex** by
///   the plane through its ruling, the wall's side through the vertex
///   against the face's corner point, at `Interval` as at `f64`
///   (`work/embedchart/a-generic-mirror-refuses-at-interval-a-body-that-holds-at-f64.md`).
///
/// [`a_flap_through_the_mirrored_rings_wall_never_holds`] is the negative
/// beside it. Red if a mirrored body is asked with no rows: every chart
/// face is then unread and every pair refuses.
#[test]
fn the_ring_and_the_block_hold_mirrored_across_a_generic_plane() {
    use topo::clearance::Embedding;

    type Build<T> = fn() -> topo::AtRestBody<T>;
    let blocks: [(&str, Build<f64>, Build<Interval>); 2] = [
        ("on the grid", half_rod_on_a_block, half_rod_on_a_block),
        (
            "off the grid",
            || half_rod_on_a_block_at(0.7, 0.13, 0.61, (0.3, 1.7)),
            || half_rod_on_a_block_at(0.7, 0.13, 0.61, (0.3, 1.7)),
        ),
    ];
    for (grid, float, twin) in blocks {
        let block = mirrored_generically(&float().into_body());
        let block_twin = mirrored_generically(&twin().into_body());
        let (wall, alone) = wall_and_the_faces_at_a_vertex_alone(&block);
        let (twin_wall, twin_alone) = wall_and_the_faces_at_a_vertex_alone(&block_twin);
        assert_eq!(alone.len(), 2, "{grid}: two faces at a vertex alone");
        for (f, g) in alone.into_iter().zip(twin_alone) {
            for (scalar, verdict) in [
                (
                    "f64",
                    class(&injective(&block, Some(vec![wall, f]), BUDGET).verdict),
                ),
                (
                    "Interval",
                    class(&injective(&block_twin, Some(vec![twin_wall, g]), BUDGET).verdict),
                ),
            ] {
                assert_eq!(
                    verdict, "Holds",
                    "{grid}, {scalar}: the mirrored wall against a face at the vertex"
                );
            }
        }
        assert_eq!(
            embedding_of(&block),
            Embedding::Embedded,
            "{grid}: the mirrored block at the verdict door"
        );
        holds_at_both(&format!("the mirrored block, {grid}"), block, block_twin);
    }
    let ring = mirrored_generically(&near_full_ring::<f64>().into_body());
    assert_eq!(
        embedding_of(&ring),
        Embedding::Embedded,
        "the mirrored ring at the verdict door"
    );
    holds_at_both(
        "the mirrored ring",
        ring,
        mirrored_generically(&near_full_ring::<Interval>().into_body()),
    );
    for (what, body) in [
        ("the block", half_rod_on_a_block::<f64>().into_body()),
        ("the ring", near_full_ring::<f64>().into_body()),
    ] {
        assert_eq!(
            embedding_of(&mirrored_across(&body, [0.1, -0.2, 0.4], [1.0, 0.0, 0.0])),
            Embedding::Embedded,
            "{what}, mirrored across an axis plane"
        );
    }
}

/// **A flap through a wall of the mirrored ring never holds**, at
/// either scalar, through the inner wall and through the outer one. From
/// a vertex of [`near_full_ring`] on a wall's upper rim, where the wall
/// starts, hangs a triangle whose far edge crosses that wall: from
/// `(0.5, 1, 0)` to `(0.7, 0.5, 0.3)` and `(0.2, 0.5, 0.3)`, through the
/// inner wall at `(0.4, 0.5, 0.3)`; from `(1, 1, 0)` to
/// `(1.3, 0.5, 0.4)` and `(0.7, 0.5, 0.4)`, through the outer wall at
/// `(0.917, 0.5, 0.4)`. The body is then mirrored across the generic
/// plane. The negative beside the mirrored ring's hold at `Interval`
/// ([`the_ring_and_the_block_hold_mirrored_across_a_generic_plane`]),
/// whose inner wall against its upper cap is the pair that was not
/// presented before: red if a wall, presented where its extent's copy a
/// turn back is missed, is certified against a face that passes through
/// it.
#[test]
fn a_flap_through_the_mirrored_rings_wall_never_holds() {
    type P = (f64, f64, f64);
    fn flapped<T: Scalar>(r: f64, from: P, to: [P; 2]) -> (Body<T>, FaceKey, FaceKey) {
        use geom_brep::EdgeCurveSpec;
        use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
        use topo::test_support::plane;

        let mut body = near_full_ring::<T>().into_body();
        let at =
            |x: f64, y: f64, z: f64| Point3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z));
        let v_at = at(from.0, from.1, from.2);
        let v = body
            .vertices()
            .find(|(_, x)| (*body.get_point(x.point).unwrap() - v_at).norm().hi() < 1e-12)
            .unwrap()
            .0;
        let wall = body
            .faces()
            .map(|(k, _)| k)
            .find(|&f| match surface(&body, f) {
                Surface::Cylinder { radius, .. } => (mid(radius.get()) - r).abs() < 1e-9,
                _ => false,
            })
            .unwrap();
        let face_of = |body: &Body<T>, he| {
            body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
                .unwrap()
                .face
        };
        // The struts hang in the ring's upper cap, so the wall keeps its
        // edges at the vertex.
        let cap = |body: &Body<T>, f: FaceKey| match surface(body, f) {
            Surface::Plane { frame } => mid(frame.axis().y).abs() > 0.5,
            _ => false,
        };
        let h = body
            .edges()
            .flat_map(|(_, e)| [e.he_plus, e.he_minus])
            .find(|&he| {
                body.get_half_edge(he).unwrap().start == v && cap(&body, face_of(&body, he))
            })
            .unwrap();
        let [a0, a1] = to.map(|(x, y, z)| at(x, y, z));
        let fan = MevSite::Fan { he1: h, he2: h };
        let strut0 = body.mev_line(fan, a0, tol()).unwrap();
        let strut1 = body.mev_line(fan, a1, tol()).unwrap();
        let flap = body
            .mef(
                MefSite::Chords {
                    he1: strut0.he_minus,
                    he2: strut1.he_minus,
                },
                EdgeCurveSpec::line_between(a0, a1),
                FaceSurface::New {
                    surface: plane(&[a0, v_at, a1], tol()),
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol(),
            )
            .unwrap()
            .face;
        (mirrored_generically(&body), wall, flap)
    }
    let grafts: [(&str, f64, P, [P; 2]); 2] = [
        (
            "the inner wall",
            0.5,
            (0.5, 1.0, 0.0),
            [(0.7, 0.5, 0.3), (0.2, 0.5, 0.3)],
        ),
        (
            "the outer wall",
            1.0,
            (1.0, 1.0, 0.0),
            [(1.3, 0.5, 0.4), (0.7, 0.5, 0.4)],
        ),
    ];
    for (which, r, from, to) in grafts {
        // The flap on its struts is construction state tier 3 refuses
        // (scaffold edges at rest), asked on fixture facts.
        let (body, wall, flap) = flapped::<f64>(r, from, to);
        let (twin, tw, tf) = flapped::<Interval>(r, from, to);
        let (of, twin_of) = (
            sheet(&body, "ScaffoldAtRest"),
            sheet(&twin, "ScaffoldAtRest"),
        );
        for (scalar, pair, whole) in [
            (
                "f64",
                injective_on(&of, Some(vec![wall, flap]), BUDGET),
                injective_on(&of, None, BUDGET),
            ),
            (
                "Interval",
                injective_on(&twin_of, Some(vec![tw, tf]), BUDGET),
                injective_on(&twin_of, None, BUDGET),
            ),
        ] {
            println!(
                "[clip-vertex] the mirrored ring, {which} {wall:?} and the flap through it, {scalar}: pair {} | whole {}",
                class(&pair.verdict),
                class(&whole.verdict)
            );
            for (what, report) in [("the pair", &pair), ("the whole body", &whole)] {
                assert!(
                    !matches!(report.verdict, BoundVerdict::Holds),
                    "{which}, {scalar}, {what}: the flap passes through the wall: {:?} {:?}",
                    report.verdict,
                    report.receipt
                );
            }
        }
    }
}

/// **A ring revolved a milliradian short of a full turn**: the
/// rectangle `[0.5, 1] × [0, 1]` revolved `τ − 10⁻³` about `y`. Each
/// wall starts at one end face and stops at the other, the two a
/// millimetre apart at the outer wall, so a cell at a wall's end has the
/// wall's start, an edge and two vertices it shares with the first end
/// face, in reach of its ball at every depth and a turn away in its
/// chart.
fn near_full_ring<T: Scalar>() -> topo::AtRestBody<T> {
    let lp = profile::test_support::bulge_loop(
        [(0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0)]
            .iter()
            .map(|&(x, y)| (Point2::new(x, y).map(T::from_f64), T::zero()))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    sweep::test_support::finished(
        "the ring",
        revolve(
            &profile,
            axis_y(),
            Revolution::Partial(T::from_f64(TAU - 1e-3)),
            tol(),
        )
        .unwrap()
        .body
        .into_body(),
        tol(),
    )
}

/// **A ring a milliradian short of a full turn holds across its gap**,
/// at both scalars, as built, turned about a generic axis and a hundred
/// units off, and is embedded at the verdict door. A wall's cell at its
/// end holds no point of the cell it shares with the first end face:
/// its zero names none of the rectangle, and the separator's value over
/// the whole rectangle signs it. Red if a shared vertex in reach that
/// the rectangle's clips do not place refuses the cell: every smaller
/// cell at the wall's end reaches it again, and the pair ends at the
/// depth budget, `Uncertified { Departure }` across the wall's first
/// ruling.
#[test]
fn a_ring_a_milliradian_short_of_a_full_turn_holds_across_its_gap() {
    use topo::clearance::Embedding;

    for (pose, m) in turned_and_far() {
        let float = in_pose(near_full_ring::<f64>(), m.as_ref());
        let twin = in_pose(near_full_ring::<Interval>(), m.as_ref());
        assert_eq!(
            embedding_of(&float),
            Embedding::Embedded,
            "{pose}: the verdict door"
        );
        holds_at_both(&format!("the near-full ring, {pose}"), float, twin);
    }
}

/// **A flap through a wall at a vertex in the middle of its ruling never
/// holds.** From the vertex `(1, 0, 0.5)` of [`half_rod_on_a_block`],
/// where the wall's ruling is split, hangs a triangle to
/// `(1.3, 0.4, 0.9)` and `(0.6, 0.4, 0.9)`. It shares the vertex alone
/// with the wall and passes through it along a curve from the vertex up
/// to `(0.917, 0.4, 0.9)`. The wall's side at the vertex is zero under a
/// plane through the ruling, and no such plane has the triangle on its
/// other side. The crossing is found, `Crossed` where the certificate
/// shows the flap changing sides of the wall beside the vertex they share
/// alone, `Violated` where distance reads it. Red if the ruling's side is
/// read as zero under a plane that does not hold it, or its sign is read
/// without the flap's.
#[test]
fn a_flap_through_a_wall_at_its_rulings_vertex_never_holds() {
    fn flapped<T: Scalar>() -> (Body<T>, FaceKey, FaceKey) {
        use geom_brep::EdgeCurveSpec;
        use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
        use topo::test_support::plane;

        let mut body = half_rod_on_a_block::<T>().into_body();
        let at =
            |x: f64, y: f64, z: f64| Point3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z));
        let v_at = at(1.0, 0.0, 0.5);
        let v = body
            .vertices()
            .find(|(_, x)| (*body.get_point(x.point).unwrap() - v_at).norm().hi() < 1e-12)
            .unwrap()
            .0;
        let (wall, _) = wall_and_the_faces_at_a_vertex_alone(&body);
        let face_of = |body: &Body<T>, he| {
            body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
                .unwrap()
                .face
        };
        // The struts hang in the block's horizontal face, so the wall
        // keeps its two edges at the vertex.
        let horizontal = |body: &Body<T>, f: FaceKey| match surface(body, f) {
            Surface::Plane { frame } => mid(frame.axis().z).abs() > 0.5,
            _ => false,
        };
        let h = body
            .edges()
            .flat_map(|(_, e)| [e.he_plus, e.he_minus])
            .find(|&he| {
                body.get_half_edge(he).unwrap().start == v && horizontal(&body, face_of(&body, he))
            })
            .unwrap();
        let (a0, a1) = (at(1.3, 0.4, 0.9), at(0.6, 0.4, 0.9));
        let fan = MevSite::Fan { he1: h, he2: h };
        let strut0 = body.mev_line(fan, a0, tol()).unwrap();
        let strut1 = body.mev_line(fan, a1, tol()).unwrap();
        let flap = body
            .mef(
                MefSite::Chords {
                    he1: strut0.he_minus,
                    he2: strut1.he_minus,
                },
                EdgeCurveSpec::line_between(a0, a1),
                FaceSurface::New {
                    surface: plane(&[a0, v_at, a1], tol()),
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol(),
            )
            .unwrap()
            .face;
        topo::mint_pcurves(&mut body, tol()).unwrap();
        (body, wall, flap)
    }
    // The flap on its struts is construction state tier 3 refuses
    // (scaffold edges at rest), so the pair is asked on fixture facts,
    // which hold no class.
    let (body, wall, flap) = flapped::<f64>();
    let report = injective_on(
        &sheet(&body, "ScaffoldAtRest"),
        Some(vec![wall, flap]),
        BUDGET,
    );
    let (twin, tw, tf) = flapped::<Interval>();
    same_class(
        "the wall and the flap through it",
        &report,
        &injective_on(&sheet(&twin, "ScaffoldAtRest"), Some(vec![tw, tf]), BUDGET),
    );
    println!(
        "[clip-vertex] the wall and the flap through it: {:?} {:?}",
        report.verdict, report.receipt
    );
    assert!(
        matches!(
            report.verdict,
            BoundVerdict::Violated(_) | BoundVerdict::Crossed(_)
        ),
        "the flap passes through the wall above the vertex: {:?} {:?}",
        report.verdict,
        report.receipt
    );
}

// ------------------------------------------- curved shared edges

/// The surface kind of `f`, by name.
fn kind<T: Real>(body: &Body<T>, f: FaceKey) -> &'static str {
    match surface(body, f) {
        Surface::Plane { .. } => "plane",
        Surface::Cylinder { .. } => "cylinder",
        Surface::Torus { .. } => "torus",
        Surface::Sphere { .. } => "sphere",
        _ => "other",
    }
}

/// **A filleted drum certifies across its fillet.** The extruded unit
/// disc, its top rim filleted at `0.3`: a torus band between the top
/// plane and the wall's two halves. The band meets the plane on a whole
/// circle tangentially — on the plane's chart no straight line, so the
/// plane is presented by the region inside the circle's chart curve,
/// and no carrier separates two faces that are tangent; the graph of the
/// circle does. It meets each half of the wall on an arc of one circle,
/// a coordinate line of both charts, which the circle's plane separates;
/// where the arcs meet, the band's side runs on past the shared arc
/// onto the next. Holds, every face pair sharing a vertex certified
/// across. Red if the curved presentation, the graph separator read on
/// a curved side, the conic's plane as a separator, or a zero side read
/// past the shared cell, is withdrawn.
#[test]
fn a_filleted_drum_certifies_across_its_fillet() {
    fn filleted<T: Scalar>() -> Body<T> {
        use sweep::blend::fillet_edges;

        let drum = sweep::test_support::taken::<T>(
            extrude(&disc::<T>(), to_offset(2.0), tol()).unwrap().body,
            tol(),
        )
        .expect("the drum is a finished body");
        let rim: Vec<topo::EdgeKey> = drum
            .edges()
            .filter(|(_, e)| {
                matches!(
                    drum.get_curve_geom(e.curve).unwrap().certified().map(|g| g.carrier().clone()),
                    Some(geom::Curve3::Circle(the_circle @ geom::Circle { .. })) if (mid(the_circle.frame().origin().z) - 2.0).abs() < 1e-9
                )
            })
            .map(|(k, _)| k)
            .collect();
        fillet_edges(&drum, &rim, T::from_f64(0.3), tol())
            .map_err(|e| e.error)
            .expect("the rim fillets")
            .body
            .into_body()
    }
    let body: &Body<f64> = &filleted::<f64>();
    let report = injective(body, None, BUDGET);
    assert_holds("the filleted drum", &report, body);
    // At `Interval` too: the band's window is its own chart rectangle,
    // so no cell past the band's end reaches the circle it shares with the
    // top plane.
    let interval_body = filleted::<Interval>();
    let twin = injective(&interval_body, None, BUDGET);
    assert_holds("the filleted drum at Interval", &twin, &interval_body);
    let torus = body
        .faces()
        .map(|(k, _)| k)
        .find(|&k| kind(body, k) == "torus")
        .expect("a torus band");
    for (k, _) in body.faces() {
        if matches!(kind(body, k), "cylinder")
            || (kind(body, k) == "plane" && {
                let Surface::Plane { frame, .. } = surface(body, k) else {
                    unreachable!()
                };
                let (origin, normal) = (frame.origin(), frame.axis());
                (origin.z - 2.0).abs() < 1e-9 || normal.z.abs() < 1e-9
            })
        {
            let pair = (k.min(torus), k.max(torus));
            if touching_pairs(body).contains(&pair) {
                assert!(
                    report.across.get(&pair).is_some_and(|&n| n > 0),
                    "the band against its {} neighbour is certified across",
                    kind(body, k)
                );
            }
        }
    }
}

/// **The three-arc disc, its top rim filleted**: the disc of radius
/// `0.5` and height `1` whose circle is authored as three equal arcs,
/// its top rim filleted at `0.1`. The band is one torus face whose foot
/// parallel is three arcs, joined at the wall's three seams, at azimuths
/// `0`, `2π/3` and `4π/3`. `Err` where the fillet refuses it, which at
/// `Interval` and ε = 1e-12 it does (its pcurve envelope escalates).
fn filleted_arc_disc<T: Scalar>() -> Result<topo::AtRestBody<T>, String> {
    use sweep::blend::fillet_edges;
    use sweep::test_support::{arc_polygon, finished, prism_at};
    let at = T::from_f64;
    let verts = arc_polygon(3, 0.5, Point2::new(0.0, 0.0))
        .into_iter()
        .map(|(p, bulge)| (p.map(at), at(bulge)))
        .collect();
    let disc = finished(
        "the disc",
        prism_at(verts, T::zero(), T::one(), tol()),
        tol(),
    );
    let rim: Vec<topo::EdgeKey> = disc
        .edges()
        .filter(|(_, e)| {
            matches!(
                disc.get_curve_geom(e.curve).unwrap().certified().map(|g| g.carrier().clone()),
                Some(geom::Curve3::Circle(the_circle @ geom::Circle { .. })) if (mid(the_circle.frame().origin().z) - 1.0).abs() < 1e-9
            )
        })
        .map(|(k, _)| k)
        .collect();
    assert_eq!(rim.len(), 3, "the rim is three arcs");
    fillet_edges(&disc, &rim, at(0.1), tol())
        .map(|blended| blended.body)
        .map_err(|e| format!("{:?}", e.error))
}

/// A pose of [`filleted_arc_disc`].
#[derive(Clone, Copy)]
enum Pose {
    AsBuilt,
    /// Moved rigidly.
    Moved(geom_core::Affine3<f64>),
    /// Mirrored across the plane through a point with a normal.
    Mirrored([f64; 3], [f64; 3]),
}

/// [`filleted_arc_disc`] in `pose`; `Err` where it, or its pose, is not
/// built.
fn posed_arc_disc<T: Scalar>(pose: Pose) -> Result<Body<T>, String> {
    let home = filleted_arc_disc::<T>()?;
    let at = T::from_f64;
    match pose {
        Pose::AsBuilt => Ok(home.into_body()),
        Pose::Moved(m) => {
            let rigid = geom_core::test_support::rigid(&m.map(at), tol());
            T::finish(
                topo::Built::of(topo::transform_rigid(&home, &rigid).unwrap()),
                tol(),
            )
            .map(topo::AtRestBody::into_body)
            .map_err(|e| format!("{e:?}"))
        }
        Pose::Mirrored(p, n) => {
            let across = topo::Reflection::across(
                Point3::new(at(p[0]), at(p[1]), at(p[2])),
                geom_core::Vec3::new(at(n[0]), at(n[1]), at(n[2])),
                tol(),
            )
            .map_err(|e| format!("{e:?}"))?;
            // The mirror image's rows completed, as its finish completes them.
            let image = topo::mirror_body(&home.into_body(), &across, tol())
                .map_err(|e| format!("{e:?}"))?;
            topo::test_support::completed(image, tol()).map_err(|e| format!("{e:?}"))
        }
    }
}

/// A rigid turn of one radian about a generic axis through a point off
/// the origin, a placement a hundred units from the origin, and a
/// mirror across a generic plane.
fn generic_poses() -> [(&'static str, Pose); 4] {
    use geom_core::{Affine3, Vec3};
    [
        ("as built", Pose::AsBuilt),
        (
            "turned about a generic axis",
            Pose::Moved(Affine3::rotation_about_axis(
                Point3::new(0.3, -0.2, 0.1),
                Vec3::new(0.48, -0.6, 0.64),
                1.0,
            )),
        ),
        (
            "a hundred units from the origin",
            Pose::Moved(Affine3::translation(Vec3::new(60.0, -80.0, 0.0))),
        ),
        (
            "mirrored across a generic plane",
            Pose::Mirrored([0.3, -0.2, 0.1], [0.48, -0.6, 0.64]),
        ),
    ]
}

/// **Whether an `Interval` twin's refusal is the one this file skips
/// on**: at ε = 1e-12, a pcurve envelope that escalates where the body
/// is built or finished
/// (`work/onehome/the-plain-sphere-witness-escalates-its-pcurve-envelope-at-1e-12-since-the-rigid-motion`).
/// Any other refusal, or that one at another ε, is a failure.
fn envelope_at_the_tightest_eps(refusal: &str) -> bool {
    band().zero() < 1e-11 && refusal.contains(geom_brep::EnvelopeRead::Envelope.key())
}

/// **A rim band whose foot parallel is split at the wall's seams holds
/// across the joints.** On the band's chart the parallel is three edges
/// of one line, each ending at the vertex the next starts at. Their
/// stored ends at a joint are two readings of one point (equal at one
/// joint of the body as built, an ulp apart at another), and in a frame
/// that is not the chart's their rows hold the parallel's own value a
/// rounding apart (mirrored across a generic plane: `0` and `4.0e-16`).
/// A cell beside the line across a joint is covered by the two edges
/// together: below the parallel it holds none of the band, above it the
/// parallel is its side. Holds at `f64` as built, turned about a generic
/// axis, a hundred units from the origin and mirrored across a generic
/// plane. Red if a side is read against one edge of its line alone (the
/// wall against the band then runs out of depth at a joint), if two
/// edges are joined only where their stored ends agree, or if two rows
/// are one line only where their values agree (the mirrored pose).
///
/// **At `Interval` it holds in the same four poses.** The wall's
/// cylinders are walked over their whole turn, so where a joint sits at
/// a dyadic fraction of it (`0` as built) the cell just past the joint
/// holds the wall as its ruling's enclosure alone, a rectangle with no
/// width across its zero side. Red if that rectangle's heading is read
/// toward its middle, which lies on the edge: the plane through the
/// ruling is then oriented by rounding, and the walls refuse across it
/// as built and a hundred units out.
/// At ε = 1e-12 the twin's pcurve envelope escalates
/// ([`envelope_at_the_tightest_eps`]) and that half is skipped, said.
#[test]
fn a_three_arc_discs_filleted_rim_holds_across_its_joints() {
    for (what, pose) in generic_poses() {
        let what = format!("the three-arc disc's filleted rim, {what}");
        let body = posed_arc_disc::<f64>(pose).expect("the f64 body builds");
        let report = injective(&body, None, BUDGET);
        assert_holds(&what, &report, &body);
        println!("[joint] {what}: {:?}", report.receipt);
        match posed_arc_disc::<Interval>(pose) {
            Ok(twin) => {
                let report = injective(&twin, None, BUDGET);
                assert_holds(&format!("{what} at Interval"), &report, &twin);
            }
            Err(refusal) if envelope_at_the_tightest_eps(&refusal) => {
                println!("SKIPPED: {what} at Interval, its twin unbuilt: {refusal}");
            }
            Err(refusal) => panic!("{what}: the Interval twin builds: {refusal}"),
        }
    }
}

/// **Two filleted discs through each other at a joint read violated.**
/// The second, grafted in as a solid of its own, is moved `0.5` along
/// `x` and `0.95` up, so its bottom plane cuts the first's band at
/// `z = 0.95`, through the azimuth `0` where the band's foot parallel
/// has a joint. Faces of two solids share nothing, so the crossing is
/// decided by distance; the row pins that the joint reading leaves a
/// crossing beside a joint to be found. A crossing of two faces that
/// share the joint is no kernel operation's to build; the joint's own
/// guards are `injective`'s unit rows. In one class at `Interval` where
/// the twin builds ([`filleted_arc_disc`]).
#[test]
fn two_filleted_discs_through_each_other_at_a_joint_read_violated() {
    fn folded_at<T: Scalar>() -> Result<Body<T>, String> {
        use geom_core::{Affine3, Vec3};
        let disc = filleted_arc_disc::<T>()?;
        let mut folded = disc.clone().into_body();
        let over = Affine3::translation(Vec3::new(0.5, 0.0, 0.95)).map(T::from_f64);
        let rigid = geom_core::test_support::rigid(&over, tol());
        let copy = topo::transform_rigid(&disc, &rigid).unwrap();
        topo::graft_disjoint(&mut folded, &copy).expect("the copy grafts");
        Ok(folded)
    }
    let folded = folded_at::<f64>().expect("the f64 body builds");
    let report = injective(&folded, None, BUDGET);
    match folded_at::<Interval>() {
        Ok(twin) => same_class("the folded discs", &report, &injective(&twin, None, BUDGET)),
        Err(refusal) if envelope_at_the_tightest_eps(&refusal) => println!(
            "SKIPPED: the folded discs are asked at f64 alone, their Interval twin unbuilt: {refusal}"
        ),
        Err(refusal) => panic!("the folded discs' Interval twin builds: {refusal}"),
    }
    let BoundVerdict::Violated(w) = report.verdict else {
        panic!("the two discs cross: {:?}", report.verdict)
    };
    assert!(w.d < 1e-9, "a coincidence: {w:?}");
}

/// The unit disc on the `xy` sketch plane, at `T`.
fn disc<T: Scalar>() -> ValidatedProfile<T> {
    let disc = profile::circle(Point2::new(T::zero(), T::zero()), T::one(), tol()).unwrap();
    Profile::new(SketchPlane::xy(), vec![disc.into()])
        .validate(tol())
        .unwrap()
}

/// The certified carrier of edge `e`, where it is an ellipse.
fn is_ellipse<T: Real>(body: &Body<T>, e: topo::EdgeKey) -> bool {
    matches!(
        body.get_curve_geom(body.get_edge(e).unwrap().curve)
            .unwrap()
            .certified()
            .map(|g| g.carrier().clone()),
        Some(geom::Curve3::Ellipse(..))
    )
}

/// `b` moved rigidly by `m`, at rest.
fn moved<T: Scalar>(b: &topo::AtRestBody<T>, m: &geom_core::Affine3<f64>) -> topo::AtRestBody<T> {
    use sweep::test_support::finished;
    // The motion stated at `f64` and lifted as the type lifts a stated
    // frame (its polar enclosure at `Interval`).
    let rigid = geom_core::test_support::rigid(m, tol()).fixture_at(T::from_f64);
    finished("moved", topo::transform_rigid(b, &rigid).unwrap(), tol())
}

/// [`moved`], its rows completed and not finished: for a body the finish
/// refuses, whose question a row asks itself.
fn moved_unfinished<T: Scalar>(b: &Body<T>, m: &geom_core::Affine3<f64>) -> Body<T> {
    let rigid = geom_core::test_support::rigid(m, tol()).fixture_at(T::from_f64);
    let turned = topo::transform_rigid(b, &rigid).expect("the body moves");
    topo::test_support::completed(turned, tol()).expect("the moved body's rows complete")
}

/// The box `(-50, 50)² × (-100, top)`, at rest: a half-space below
/// `z = top` within reach of every body here.
fn slab<T: Scalar>(top: f64) -> topo::AtRestBody<T> {
    use sweep::test_support::{brick, finished};
    finished(
        "the slab",
        brick::<T>((-50.0, 50.0), (-50.0, 50.0), (-100.0, top), tol()),
        tol(),
    )
}

/// The body a boolean built.
fn built<T: topo::AtRestPolicy<Finished = topo::AtRestBody<T>> + Real>(
    r: Result<topo::BooleanResult<T>, topo::BooleanError>,
) -> topo::AtRestBody<T> {
    match r {
        Ok(topo::BooleanResult::Body(b)) => b.body,
        other => panic!("the op builds: {other:?}"),
    }
}

/// [`built`], the operator's finish not asking the embedding question
/// ([`topo::test_support::built_unasked`]).
fn built_unasked<T: Scalar>(
    op: impl FnOnce() -> Result<topo::BooleanResult<T>, topo::BooleanError>,
) -> Body<T> {
    let body: Result<_, topo::BooleanError> = topo::test_support::built_unasked(|| Ok(built(op())));
    body.expect("the op builds")
}

/// The radius-1 rod `prism_at` builds round the `z` axis over `z`: a
/// disc of two half-circle arcs, extruded.
fn rod<T: Scalar>((z0, z1): (f64, f64)) -> topo::AtRestBody<T> {
    use sweep::test_support::finished;
    let at = T::from_f64;
    let rod = sweep::test_support::prism_at(
        vec![
            (Point2::new(at(-1.0), T::zero()), T::one()),
            (Point2::new(T::one(), T::zero()), T::one()),
        ],
        at(z0),
        at(z1 - z0),
        tol(),
    );
    finished("the rod", rod, tol())
}

// ------------------------------------------------ the corners of a node

/// A radius-`r` rod about `z` over `z ∈ [−h, h]`, its profile's two
/// arcs meeting at azimuths `phi` and `phi + π`.
fn round_rod<T: Scalar>(r: f64, h: f64, phi: f64) -> topo::AtRestBody<T> {
    use sweep::test_support::{finished, prism_at};
    let at = T::from_f64;
    let (c, s) = (r * phi.cos(), r * phi.sin());
    let rod = prism_at(
        vec![
            (Point2::new(at(c), at(s)), T::one()),
            (Point2::new(at(-c), at(-s)), T::one()),
        ],
        at(-h),
        at(2.0 * h),
        tol(),
    );
    finished("the rod", rod, tol())
}

/// **Two equal rods whose axes meet**, `A` about `z` and `B` about `z`
/// turned `theta` about `x`, radius `r`, each long enough to pass
/// through the other, their seams at azimuth `0.4` off the nodes `±r·x̂`.
/// At each node the walls are tangent and their section's two
/// ellipses cross, so `∩` and `∪` have four faces alternating between
/// the walls there, each pair of them meeting along one arc or at the
/// node alone, and `∖` has two solids each pinched to a lens there: one
/// face of each wall between the same two arcs.
fn node_operations<T: Scalar>(r: f64, theta: f64) -> [(&'static str, topo::AtRestBody<T>); 3] {
    use geom_core::{Affine3, Vec3};
    let h = 4.0 * r;
    let a = round_rod::<T>(r, h, 0.4);
    let b = moved(
        &round_rod::<T>(r, h, 0.4),
        &Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 0.0, 0.0), theta),
    );
    [
        ("∩", built(topo::intersect(&a, &b, tol()))),
        ("∪", built(topo::union(&a, &b, tol()))),
        ("∖", built(topo::subtract(&a, &b, tol()))),
    ]
}

/// **A ruling across an ellipse, united**: the radius-1 rod from
/// `z = −1` to `2`, its seams at `±x`, less the half-space under the
/// plane `z = 0.5 + 0.2·x`, so each wall face is bounded below by an
/// arc of one ellipse; and with it the prism over the square `(1, 0)`,
/// `(0.6, 0.4)`, `(0.2, 0)`, `(0.6, −0.4)` turned `turn` about `z`, from
/// `z = 0` to `1`, its edge at `(cos turn, sin turn)` on the wall and
/// running out through the cut plane. The ruling splits the ellipse
/// where it crosses it, so in the union a wall face and the cap share
/// both arcs of the ellipse that meet there, at a straight angle.
fn a_ruling_across_united<T: Scalar>(turn: f64) -> topo::AtRestBody<T> {
    use geom_core::{Affine3, Vec3};
    use sweep::test_support::{corners, finished, prism_at};
    let tilt = Affine3::translation(Vec3::new(0.0, 0.0, 0.5))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), -(0.2_f64).atan());
    let tube = built(topo::subtract(
        &rod::<T>((-1.0, 2.0)),
        &moved(&slab::<T>(0.0), &tilt),
        tol(),
    ));
    let (s, c) = turn.sin_cos();
    let square: Vec<(f64, f64)> = [(1.0, 0.0), (0.6, 0.4), (0.2, 0.0), (0.6, -0.4)]
        .iter()
        .map(|&(x, y)| (c * x - s * y, s * x + c * y))
        .collect();
    let prism = finished(
        "the prism",
        prism_at(corners(&square), T::zero(), T::one(), tol()),
        tol(),
    );
    built(topo::union(&tube, &prism, tol()))
}

/// **A wall and a cap sharing two arcs of one ellipse at a straight
/// angle hold** ([`a_ruling_across_united`], turned `0.3` and `0.5`), at
/// both scalars, as built, turned about a generic axis, a hundred units
/// off, moved off the dyadic grid and mirrored across a generic plane.
/// The wall's corner of the two arcs is read as one run through their
/// vertex, and the cap, pinched there with four walls (the two arcs and
/// the two lines where the prism's faces leave it), is read as that run
/// with each line told by how it leaves the vertex onto the cap's side.
/// Red if a corner whose two edges are both shared is read on no chart,
/// or if a corner of two with straight walls beside that end at its
/// vertex is read by no presentation.
#[test]
fn a_wall_and_a_cap_sharing_two_arcs_of_one_ellipse_hold() {
    use geom_core::{Affine3, Vec3};
    for turn in [0.3, 0.5] {
        let (float, twin) = (
            a_ruling_across_united::<f64>(turn),
            a_ruling_across_united::<Interval>(turn),
        );
        let mut poses: Vec<(String, Body<f64>, Body<Interval>)> = turned_and_far()
            .into_iter()
            .chain([(
                "moved off the dyadic grid",
                Some(Affine3::translation(Vec3::new(
                    1.0 / 3.0,
                    -1.0 / 7.0,
                    1.0 / 11.0,
                ))),
            )])
            .map(|(pose, m)| {
                (
                    format!("turn {turn}, {pose}"),
                    in_pose(float.clone(), m.as_ref()),
                    in_pose(twin.clone(), m.as_ref()),
                )
            })
            .collect();
        poses.push((
            format!("turn {turn}, mirrored across a generic plane"),
            mirrored_generically(&float.clone().into_body()),
            mirrored_generically(&twin.clone().into_body()),
        ));
        for (what, float, twin) in poses {
            assert_holds(&what, &injective(&float, None, BUDGET), &float);
            assert_holds(&what, &injective(&twin, None, BUDGET), &twin);
        }
    }
}

/// **A flap through the pinched cap at its vertex never holds**, at
/// either scalar. On [`a_ruling_across_united`] turned `0.3`, the cap
/// holds four walls at the vertex `V` where the prism's edge leaves the
/// rod's wall: the ellipse's two arcs and the two lines of the prism's
/// faces. From `V`, on a prism face, hangs a triangle on two struts,
/// one `0.3` above the cap and `0.3` along it into one of its sectors,
/// between the arc and the line, the other as far below and back, so
/// the flap crosses the cap along a segment `0.01` long from `V`, and
/// the crossing is found only at the vertex. The flap shares `V` alone with the
/// cap, which is read there as the ellipse through `V` with the lines
/// beside it. Found crossing at both scalars, beside `V`: a pair of
/// faces that share a vertex alone is the certificate's there, which
/// shows the flap changing sides of the cap (`Crossed`); a distance
/// reading would answer `Violated`. Red if the cap is certified at its pinched vertex against a face that
/// passes through it there, or if the crossing is not found.
#[test]
fn a_flap_through_a_pinched_cap_at_its_vertex_never_holds() {
    fn flapped<T: Scalar>() -> (Body<T>, FaceKey, FaceKey) {
        use geom_brep::EdgeCurveSpec;
        use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
        use topo::test_support::plane;

        let turn = 0.3_f64;
        let mut body = a_ruling_across_united::<T>(turn).into_body();
        let (s, c) = turn.sin_cos();
        let v_at = [c, s, 0.5 + 0.2 * c];
        let point = |body: &Body<T>, v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let v = body
            .vertices()
            .map(|(k, _)| k)
            .find(|&k| {
                let p = point(&body, k);
                let d = [mid(p.x) - v_at[0], mid(p.y) - v_at[1], mid(p.z) - v_at[2]];
                d.iter().map(|x| x * x).sum::<f64>() < 1e-12
            })
            .expect("the cap's pinched vertex");
        let face_of = |body: &Body<T>, he| {
            body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
                .unwrap()
                .face
        };
        let normal_z = |body: &Body<T>, f: FaceKey| match surface(body, f) {
            Surface::Plane { frame } => Some(mid(frame.axis().z).abs()),
            _ => None,
        };
        let starts: Vec<_> = body
            .edges()
            .flat_map(|(_, e)| [e.he_plus, e.he_minus])
            .filter(|&he| body.get_half_edge(he).unwrap().start == v)
            .collect();
        let cap = starts
            .iter()
            .map(|&he| face_of(&body, he))
            .find(|&f| normal_z(&body, f).is_some_and(|z| z > 0.5))
            .expect("the cap");
        let h = starts
            .iter()
            .copied()
            .find(|&he| normal_z(&body, face_of(&body, he)).is_some_and(|z| z < 0.5))
            .expect("a prism face at the vertex");
        // Into the sector between the arc and the line: 67.5 degrees from
        // the inward radial toward the rod's tangent.
        let (inward, tangent) = ((-c, -s), (-s, c));
        let (ci, si) = (67.5_f64.to_radians().cos(), 67.5_f64.to_radians().sin());
        let d = (
            ci * inward.0 + si * tangent.0,
            ci * inward.1 + si * tangent.1,
        );
        // On the cap's plane `0.3` along `d` and `0.3` above it, and
        // through the point `0.01` along `d` to as far below it.
        let at = |along: f64, dz: f64| {
            let (x, y) = (v_at[0] + along * d.0, v_at[1] + along * d.1);
            Point3::new(
                T::from_f64(x),
                T::from_f64(y),
                T::from_f64(0.5 + 0.2 * x + dz),
            )
        };
        let p = point(&body, v);
        let (a0, a1) = (at(0.3, 0.3), at(2.0 * 0.01 - 0.3, -0.3));
        let fan = MevSite::Fan { he1: h, he2: h };
        let strut0 = body.mev_line(fan, a0, tol()).unwrap();
        let strut1 = body.mev_line(fan, a1, tol()).unwrap();
        let flap = body
            .mef(
                MefSite::Chords {
                    he1: strut0.he_minus,
                    he2: strut1.he_minus,
                },
                EdgeCurveSpec::line_between(a0, a1),
                FaceSurface::New {
                    surface: plane(&[a0, p, a1], tol()),
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol(),
            )
            .unwrap()
            .face;
        topo::mint_pcurves(&mut body, tol()).unwrap();
        (body, cap, flap)
    }
    let (body, cap, flap) = flapped::<f64>();
    let (twin, tc, tf) = flapped::<Interval>();
    let (of, twin_of) = (
        sheet(&body, "ScaffoldAtRest"),
        sheet(&twin, "ScaffoldAtRest"),
    );
    for (scalar, report) in [
        ("f64", injective_on(&of, Some(vec![cap, flap]), BUDGET)),
        (
            "Interval",
            injective_on(&twin_of, Some(vec![tc, tf]), BUDGET),
        ),
    ] {
        println!(
            "[pinched flap] {scalar}: {:?} {:?}",
            report.verdict, report.receipt
        );
        assert!(
            matches!(
                report.verdict,
                BoundVerdict::Violated(_) | BoundVerdict::Crossed(_)
            ),
            "{scalar}: the flap passes through the cap: {:?} {:?}",
            report.verdict,
            report.receipt
        );
    }
}

/// **A node's corners hold**, at both scalars: the
/// equal rods with meeting axes ([`node_operations`]), on the dyadic
/// grid at a right angle and off it (radius 0.7, `1.1` rad), each as
/// built, turned about a generic axis, a hundred units off and mirrored
/// across a generic plane.
///
/// `∩` and `∪` hold at both scalars: at a node, two faces of
/// one wall meet at the node alone, each the quadrant of its two arcs
/// there, parted by a plane through it; two of different walls meet
/// along one arc, each read by that arc through the node with the other
/// decided onto its side, and parted by the arc's ellipse's plane. `∖`
/// is [`a_nodes_lens_is_parted_by_its_pencil`]'s, so no leg here masks
/// it.
///
/// `∪` at `Interval` holds too. On the grid each rod's seam line meets
/// the other's on a section ellipse, and two faces of different walls
/// meet at that point alone; a cell of one past that corner, where the
/// carriers cross, is placed off its face by `cell_region` once the
/// ellipse arc beside it is read clear piece by piece
/// (`containment::arc_distance_floor`). Red there if a wall's
/// extent reaches past its seam line by its rows' looser end enclosures
/// (`clearance::extent_of`), or off the grid mirrored, where a rod's cap
/// and its own wall meet across the rim, if the rim arc's end at the
/// seam line is read through its map alone, a rounding off the line's
/// held value
/// (`work/embedchart/a-crosss-cap-and-wall-refuse-across-their-rim-at-interval.md`).
///
/// Red if either corner is read by no presentation, or if two arcs of
/// the node's two different ellipses are read as one conic (`injective`'s
/// `one_stated_conic`): the `f64` body then refuses `Departure` at an
/// edge.
#[test]
fn a_nodes_corners_hold() {
    let builds = [
        ("on the grid", 1.0, core::f64::consts::FRAC_PI_2),
        ("off the grid", 0.7, 1.1),
    ];
    for (grid, r, theta) in builds {
        let floats = node_operations::<f64>(r, theta);
        let twins = node_operations::<Interval>(r, theta);
        for ((op, float), (_, twin)) in floats.into_iter().zip(twins) {
            if op == "∖" {
                continue;
            }
            let mut poses: Vec<(String, Body<f64>, Body<Interval>)> = turned_and_far()
                .into_iter()
                .map(|(pose, m)| {
                    (
                        format!("{grid}, {op}, {pose}"),
                        in_pose(float.clone(), m.as_ref()),
                        in_pose(twin.clone(), m.as_ref()),
                    )
                })
                .collect();
            poses.push((
                format!("{grid}, {op}, mirrored across a generic plane"),
                mirrored_generically(&float.clone().into_body()),
                mirrored_generically(&twin.clone().into_body()),
            ));
            for (what, float, twin) in poses {
                holds_at_both(&what, float, twin);
            }
        }
    }
}

/// **A node's lens is parted by its pencil**, at both scalars, in every
/// build and pose of [`a_nodes_corners_hold`]. `∖` is two solids touching
/// at the nodes, each asked alone, as the question is asked of a solid.
/// Its lens at each node, a face of each wall between the same two arcs,
/// is tangent there and parted by the pencil: on one wall's face the
/// other wall's quadric is the product of the two arcs' planes, each
/// signed at first order. Each solid holds at `f64` in every pose. At
/// `Interval` a solid holds, or refuses `Uncertified { Departure }`
/// across a cap's rim, a cap against its own rod's wall
/// (`work/embedchart/a-crosss-cap-and-wall-refuse-across-their-rim-at-interval.md`):
/// red when that is read, and then the pin goes. Some solid holds at
/// `Interval`, so the lens is parted there too. Red if a lens refuses at
/// second order (as it does where two arcs of different ellipses are read
/// as one conic), or a solid refuses under another name.
#[test]
fn a_nodes_lens_is_parted_by_its_pencil() {
    let mut lens_at_interval = 0;
    for (grid, r, theta) in [
        ("on the grid", 1.0, core::f64::consts::FRAC_PI_2),
        ("off the grid", 0.7, 1.1),
    ] {
        let lens = |ops: [(&'static str, topo::AtRestBody<f64>); 3]| {
            ops.into_iter().find(|(op, _)| *op == "∖").map(|(_, b)| b)
        };
        let float = lens(node_operations::<f64>(r, theta)).expect("the lens");
        let twin = node_operations::<Interval>(r, theta)
            .into_iter()
            .find(|(op, _)| *op == "∖")
            .map(|(_, b)| b)
            .expect("the lens");
        let mut poses: Vec<(String, Body<f64>, Body<Interval>)> = turned_and_far()
            .into_iter()
            .map(|(pose, m)| {
                (
                    format!("{grid}, {pose}"),
                    in_pose(float.clone(), m.as_ref()),
                    in_pose(twin.clone(), m.as_ref()),
                )
            })
            .collect();
        poses.push((
            format!("{grid}, mirrored across a generic plane"),
            mirrored_generically(&float.clone().into_body()),
            mirrored_generically(&twin.clone().into_body()),
        ));
        for (what, float, twin) in poses {
            // Every pair of a solid's faces sharing a vertex, the two lens
            // pairs at each node among them, is certified across.
            each_solid_holds(&what, &float);
            for (solid, _) in twin.solids() {
                let what = format!("{what}, solid {solid:?}");
                let faces = twin.faces_of_solid(solid).unwrap();
                let at_interval = injective(&twin, Some(faces), BUDGET);
                match at_interval.verdict {
                    BoundVerdict::Holds => lens_at_interval += 1,
                    BoundVerdict::Refused(EngineRefusal::Uncertified {
                        a,
                        b,
                        shared: SharedCell::Edge(_),
                        arm: CertificateArm::Departure,
                        ..
                    }) => assert!(
                        [a, b]
                            .iter()
                            .any(|&f| matches!(surface(&twin, f), Surface::Plane { .. })),
                        "{what} at Interval: refuses across a cap's rim: {:?}",
                        at_interval.verdict
                    ),
                    other => {
                        panic!("{what} at Interval: holds or refuses across a cap's rim: {other:?}")
                    }
                }
            }
        }
    }
    assert!(
        lens_at_interval > 0,
        "some solid of the lens holds at Interval"
    );
}

/// **The bodies whose walls share one arc at a node**: two rods of radius
/// `r` whose axes meet, `x`'s about `z` and `y`'s about `z` turned `theta`
/// about `x`, where `x` ends its wall at the plane face `z = 0` through
/// both nodes `±r·x̂`. `y` less `x`'s foot on a plate, and `y` met with
/// the square mouth of `x`'s bore in a brick, each with `y` whole and
/// cut to one side of the node. In every solid at a node one wall's
/// other edge at the node is `x`'s circle in `z = 0` and the other's is its
/// own section with that plane, so the walls share one ellipse there and
/// their second is no edge.
///
/// Each is the operator's result with its finish not asking the embedding
/// question ([`built_unasked`]), which the row does: the gate refuses one at
/// `Interval`
/// (`work/embedcorner/a-plane-and-its-own-wall-refuse-across-their-edge-at-a-node-at-interval.md`),
/// which the row lists.
fn one_arc_node_bodies<T: Scalar>(r: f64, theta: f64) -> Vec<(&'static str, Body<T>)> {
    use geom_core::{Affine3, Vec3};
    let brick = |x: (f64, f64), y: (f64, f64), z: (f64, f64)| {
        let at = |(a, b): (f64, f64)| (a * r, b * r);
        sweep::test_support::finished(
            "the brick",
            sweep::test_support::brick::<T>(at(x), at(y), at(z), tol()),
            tol(),
        )
    };
    let wide = (-6.0, 6.0);
    let about_z = || round_rod::<T>(r, 4.0 * r, 0.4);
    let above = built(topo::intersect(
        &about_z(),
        &brick(wide, wide, (0.0, 3.0)),
        tol(),
    ));
    let foot = built(topo::union(
        &brick((-3.0, 3.0), (-3.0, 3.0), (-3.0, 0.0)),
        &above,
        tol(),
    ));
    let mouth = built(topo::subtract(
        &brick((-3.0, 3.0), (-3.0, 3.0), (0.0, 3.0)),
        &about_z(),
        tol(),
    ));
    let turned = |b: &topo::AtRestBody<T>| {
        moved(
            b,
            &Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), theta),
        )
    };
    let whole = turned(&about_z());
    let half = turned(&built(topo::intersect(
        &about_z(),
        &brick(wide, wide, (-6.0, 0.0)),
        tol(),
    )));
    vec![
        (
            "the rod less the foot",
            built_unasked(|| topo::subtract(&whole, &foot, tol())),
        ),
        (
            "the half rod less the foot",
            built_unasked(|| topo::subtract(&half, &foot, tol())),
        ),
        (
            "the mouth met with the rod",
            built_unasked(|| topo::intersect(&mouth, &whole, tol())),
        ),
        (
            "the mouth met with the half rod",
            built_unasked(|| topo::intersect(&mouth, &half, tol())),
        ),
    ]
}

/// **A node where the walls share one arc is parted by its pencil**, at
/// both scalars ([`one_arc_node_bodies`]), at a right angle and off it
/// (radius 0.7, `1.1` rad), as built, turned about a generic axis, a
/// hundred units off and mirrored across a generic plane: each solid holds,
/// and every pair of its faces that touch is certified across, the walls'
/// pair among them. The second plane of the pencil is no edge's and is read
/// off the two carriers (`injective::arc_pencil`). Red if a wall pair is
/// asked of no pencil: it then refuses `Departure` across the shared arc,
/// at the walk's depth floor.
///
/// At `Interval` the bodies of [`ACROSS_THE_PLANES_EDGE`] refuse across the
/// edge of their plane face and the wall beside it, a pair this reading is
/// not asked of. Red when any of them holds, or another refuses so.
#[test]
fn a_node_of_one_shared_arc_is_parted_by_its_pencil() {
    let mut refused = Vec::new();
    for (grid, r, theta, solids) in [
        (
            "at a right angle",
            1.0,
            core::f64::consts::FRAC_PI_2,
            [2, 1, 2, 1],
        ),
        ("off it", 0.7, 1.1, [3, 2, 2, 1]),
    ] {
        let floats = one_arc_node_bodies::<f64>(r, theta);
        let twins = one_arc_node_bodies::<Interval>(r, theta);
        for (((op, float), (_, twin)), solids) in floats.into_iter().zip(twins).zip(solids) {
            let mut poses: Vec<(String, Body<f64>, Body<Interval>)> = turned_and_far()
                .into_iter()
                .map(|(pose, m)| {
                    (
                        format!("{grid}, {op}, {pose}"),
                        m.map_or_else(|| float.clone(), |m| moved_unfinished(&float, &m)),
                        m.map_or_else(|| twin.clone(), |m| moved_unfinished(&twin, &m)),
                    )
                })
                .collect();
            poses.push((
                format!("{grid}, {op}, mirrored across a generic plane"),
                mirrored_generically(&float),
                mirrored_generically(&twin),
            ));
            for (what, float, twin) in poses {
                assert_eq!(float.solids().count(), solids, "{what}: its solids");
                each_solid_holds(&what, &float);
                if refuses_across_a_planes_edge(&twin) {
                    refused.push(what);
                } else {
                    each_solid_holds(&format!("{what} at Interval"), &twin);
                }
            }
        }
    }
    assert_eq!(
        refused, ACROSS_THE_PLANES_EDGE,
        "the bodies that refuse across the plane's edge at Interval"
    );
}

/// The bodies of [`one_arc_node_bodies`] that refuse at `Interval` across
/// the edge of their plane face and the wall beside it
/// (`work/embedcorner/a-plane-and-its-own-wall-refuse-across-their-edge-at-a-node-at-interval.md`).
const ACROSS_THE_PLANES_EDGE: &[&str] = &[
    "at a right angle, the rod less the foot, as built",
    "at a right angle, the rod less the foot, turned about a generic axis",
];

/// Whether some solid of `body` refuses `Departure` across an edge of a
/// plane face and a cylinder wall, asked alone.
fn refuses_across_a_planes_edge<T: Scalar>(body: &Body<T>) -> bool {
    body.solids().any(|(solid, _)| {
        let faces = body.faces_of_solid(solid).unwrap();
        matches!(
            injective(body, Some(faces), BUDGET).verdict,
            BoundVerdict::Refused(EngineRefusal::Uncertified {
                a,
                b,
                shared: SharedCell::Edge(_),
                arm: CertificateArm::Departure,
                ..
            }) if [(a, b), (b, a)].iter().any(|&(p, w)| {
                matches!(surface(body, p), Surface::Plane { .. })
                    && matches!(surface(body, w), Surface::Cylinder { .. })
            })
        )
    })
}

/// Each solid of `body` holds, asked alone, and every pair of its faces
/// that touch is certified across.
fn each_solid_holds<T: Scalar>(what: &str, body: &Body<T>) {
    for (solid, _) in body.solids() {
        let faces = body.faces_of_solid(solid).unwrap();
        let report = injective(body, Some(faces.clone()), BUDGET);
        assert!(
            matches!(report.verdict, BoundVerdict::Holds),
            "{what}, solid {solid:?} is embedded: {:?}",
            report.verdict
        );
        let touching: BTreeSet<_> = touching_pairs(body)
            .into_iter()
            .filter(|(a, b)| faces.contains(a) && faces.contains(b))
            .collect();
        let dropped = uncertified(&report, &touching);
        assert!(
            dropped.is_empty(),
            "{what}, solid {solid:?}: these touching pairs are not certified across: {dropped:?}"
        );
    }
}

/// **The kernel-built oblique cut**: the extruded unit disc over
/// `z ∈ [0, 2]` less the half-space below the plane through `(0, 0, 1)`
/// tilted `π/7` about `y`. The extrusion splits its wall in halves, so
/// the cut is two open arcs of one ellipse, meeting the halves' seam
/// lines at two vertices.
fn oblique_cut<T: Scalar>() -> topo::AtRestBody<T> {
    use core::f64::consts::PI;
    use geom_core::{Affine3, Vec3};

    let drum = sweep::test_support::taken::<T>(
        extrude(&disc::<T>(), to_offset(2.0), tol()).unwrap().body,
        tol(),
    )
    .expect("the drum is a finished body");
    let tilt = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 1.0), Vec3::unit_y(), PI / 7.0);
    built(topo::subtract(&drum, &moved(&slab(1.0), &tilt), tol()))
}

/// **A kernel-built oblique cut holds across its curved corners**
/// ([`oblique_cut`]). Where an arc of the cut meets a seam line, each
/// wall half has a corner whose sides are the arc and the line: a cell
/// holding it is presented through the vertex — by the ellipse's chart
/// curve continued past it against the cut plane, by the seam line
/// continued past it against the other half. Holds, every face pair
/// sharing a vertex certified across, and some of those certificates
/// read a corner. Red if the corner presentation is withdrawn (the cut
/// refuses `Uncertified { Departure }` at the corners), or if a wall
/// half whose loop holds an arc is left without its extent (its seam
/// lines are then placed nowhere and the caps refuse beside them).
#[test]
fn a_kernel_built_oblique_cut_holds_across_its_curved_corners() {
    let cut = oblique_cut::<f64>();
    let arcs = cut.edges().filter(|&(k, _)| is_ellipse(&cut, k)).count();
    assert_eq!(arcs, 2, "two open arcs of the cut");
    for report in holds_at_both(
        "the oblique cut",
        cut.into_body(),
        oblique_cut::<Interval>().into_body(),
    ) {
        // A floor, not a count: more certificates read a corner where the
        // walk splits finer, and fewer (none, with the corner presentation
        // withdrawn) is what this row guards. A wall half, a cylinder's,
        // read from both ends of its arc (`injective::far_through`)
        // certifies whole, so fewer pairs certify at a corner (six, at the
        // count this floor was taken at).
        assert!(
            report.cornered >= 6,
            "the corners are certified by the corner presentation: {}",
            report.cornered
        );
    }
}

/// [`rod`] over `z` less the half-space below the plane through the
/// origin tilted `π/5` about `y`: like [`oblique_cut`], two open arcs of
/// an ellipse meeting the rod's two seam lines.
fn rod_less_a_tilted_slab<T: Scalar>(z: (f64, f64)) -> topo::AtRestBody<T> {
    use core::f64::consts::PI;
    use geom_core::{Affine3, Vec3};
    let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), PI / 5.0);
    built(topo::subtract(&rod(z), &moved(&slab(0.0), &tilt), tol()))
}

/// **The rod less a slab tilted `π/5` holds across its curved corners**
/// ([`rod_less_a_tilted_slab`] over `z ∈ [−3, 3]`). Red as the oblique
/// cut's row is.
#[test]
fn a_rod_less_a_tilted_slab_holds_across_its_curved_corners() {
    let z = (-3.0, 3.0);
    let [float, interval] = holds_at_both(
        "the rod less the tilted slab",
        rod_less_a_tilted_slab(z).into_body(),
        rod_less_a_tilted_slab(z).into_body(),
    );
    // Not a count: how many certificates read a corner follows the split
    // rule's order of axes, which the turn rule moves (13 and 18 before
    // it, 10 and 10 under it, 12 and 14 under a floor a hair higher).
    // None, with the corner presentation withdrawn, is what this row
    // guards.
    for (what, cornered) in [("f64", float.cornered), ("Interval", interval.cornered)] {
        assert!(
            cornered > 0,
            "the corners are read through at {what}: {cornered}"
        );
    }
}

/// **A rod taller than a turn holds too** ([`rod_less_a_tilted_slab`]
/// over `z ∈ [−6, 6]`): each wall half's chart extent is a superset over
/// its arc, more than `2π` tall along the rod's axis. Red if a superset
/// that wide is refused on the axis that is not periodic, which leaves
/// the halves' seam lines placed nowhere.
#[test]
fn a_rod_taller_than_a_turn_less_a_tilted_slab_holds() {
    let z = (-6.0, 6.0);
    holds_at_both(
        "the tall rod less the tilted slab",
        rod_less_a_tilted_slab(z).into_body(),
        rod_less_a_tilted_slab(z).into_body(),
    );
}

/// **SHELL-4's vessel holds**: `vessel(1.0, 2.0)`, a rectangle with a
/// side on the axis revolved a full turn — one wall and two discs,
/// whose rims are open half-circles. Each disc's two half-rims meet at
/// a vertex as one circle, a corner of no angle the plane's chart reads
/// as two arcs. Holds at both scalars, nothing refused, on one receipt:
/// the wall reads the rims as coordinate lines, so the pairs certify off
/// the wall's presentation by the disc's carrier, reading no corner. At
/// `Interval` the rims' axial terms on the wall's chart are enclosures of
/// zero, which the pcurve derivation decides zero at
/// `geom_brep::ChartClass::CylinderAxial`, as it decides an `f64` rounding off
/// zero on a cylinder whose axis is not a coordinate axis. Red if it
/// does not: the wall then reads each rim as a curve through its corners
/// (`cornered` 8).
#[test]
fn shell_4s_vessel_holds() {
    use crate::common::shell_operands::vessel_at;
    let [float, interval] = holds_at_both("the vessel", vessel_at(1.0, 2.0), vessel_at(1.0, 2.0));
    assert_eq!(
        interval.receipt, float.receipt,
        "the vessel at Interval reads the f64 receipt"
    );
    for (report, at) in [(&float, "f64"), (&interval, "Interval")] {
        assert_eq!(
            report.receipt.refused, 0,
            "the vessel at {at} refuses nothing: {:?}",
            report.receipt
        );
        assert_eq!(
            report.cornered, 0,
            "the vessel at {at} reads no corner: {:?}",
            report.receipt
        );
    }
}

/// **A drum's cavity whose cap is one plane in three faces holds**: the
/// drum's cap ring is cut at half its radius
/// (`common::latitude_seam::collinear_cap_drum`), and the axial door's
/// cavity keeps it, a disc bounded by two half-circles of one circle,
/// stored on opposite axes, between two half-annuli. No carrier
/// separates the coplanar faces, and the circle's own plane is theirs;
/// each half-annulus against the disc is certified by the graph
/// separator, the disc read on through each vertex along its other
/// half-circle. Red, `Uncertified` on the disc across a half-circle, if
/// that corner is not read. Construction state (check 12 refuses the
/// split cap at rest), which `injective` reads.
#[test]
fn a_drum_cavitys_cap_disc_on_two_half_circles_holds() {
    use crate::common::latitude_seam::{collinear_cap_drum, split_cavity};
    let cavity = split_cavity(&collinear_cap_drum(), 0.05);
    let report = injective(&cavity, None, BUDGET);
    assert_holds("the drum's cavity", &report, &cavity);
    assert_eq!(report.receipt.refused, 0, "{:?}", report.receipt);
}

/// **A two-arc sphere's cavity holds across its poles**: a sphere in
/// four faces, two lunes over each side of a latitude seam
/// (`common::latitude_seam::two_arc_sphere`), and the axial door's
/// cavity of it. Each pair of lunes shares both halves of a great
/// circle and a pole vertex, and each meridian's pcurve ends an ulp
/// short of the north pole's latitude. A lune holds its pole vertex, so
/// its extent reaches the latitude, and a cell at the pole is read
/// through the pole's collapsed side. Red, out of pairs on the two
/// northern lunes, where the cell is clipped to the stored extent. Built
/// at `f64` alone, as the drum's cavity above is: the fixture and the
/// door's cavity are `f64` bodies. Construction state, as the drum's
/// (check 12 refuses the hand-cut latitude at rest), which `injective`
/// reads.
#[test]
fn a_two_arc_spheres_cavity_holds_across_its_poles() {
    use crate::common::latitude_seam::{split_cavity, two_arc_sphere};
    let cavity = split_cavity(&two_arc_sphere(), 0.05);
    let report = injective(&cavity, None, BUDGET);
    assert_holds("the two-arc sphere's cavity", &report, &cavity);
    assert_eq!(report.receipt.refused, 0, "{:?}", report.receipt);
    assert!(report.receipt.splits < 1_000, "{:?}", report.receipt);
}

/// **The drum the cavity above is cut from holds**: a full revolve, its
/// wall one band and its caps whole discs, so it has no half-annulus
/// cells beside a half-circle for the walk to run out of depth on, the
/// case `work/embedcorner/a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth.md`
/// is about (its witness is the radius-0.7 drum below, whose half-circles
/// are drawn by hand). Red if the drum refuses.
#[test]
fn the_collinear_cap_drum_itself_runs_out_of_depth_off_its_half_circle() {
    use crate::common::latitude_seam::collinear_cap_drum;
    let drum = collinear_cap_drum();
    let report = injective(&drum, None, BUDGET);
    assert_holds("the collinear-cap drum", &report, &drum);
}

/// The drum of radius `r` and height `h` whose top cap carries a ring at
/// `r/2` drawn by hand (`common::latitude_seam::ring_on_cap_at`): a disc
/// and an annulus on one plane, across one closed circle. Construction
/// state: the merge glues the two, so tier 3 refuses it at rest (check
/// 12), and its rows ask it on tier 3's facts less check 12's
/// ([`geometric`]), posed as a body ([`in_named_pose_split`]).
fn ring_drum<T: Scalar>(r: f64, h: f64) -> Body<T> {
    use crate::common::latitude_seam::ring_on_cap_at;
    use sweep::test_support::corners;
    let mut drum = revolved_about_y_at(
        corners::<T>(&[(0.0, 0.0), (r, 0.0), (r, h), (0.0, h)]),
        Revolution::Full,
        Tol::witness(),
    );
    ring_on_cap_at(&mut drum, h, r, r / 2.0);
    drum
}

/// [`in_named_pose`] of a body at construction state: the same motions,
/// by the body's move doors (`topo::transform_rigid`, and the mirror
/// door with the image's rows completed, [`mirrored_across`]).
fn in_named_pose_split<T: Scalar>(body: Body<T>, pose: &str) -> Body<T> {
    use geom_core::{Affine3, Vec3};
    let axis = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
    let moved = |m: Affine3<f64>| {
        let rigid = geom_core::test_support::rigid(&m.map(T::from_f64), tol());
        topo::transform_rigid(&body, &rigid).expect("the body moves")
    };
    match pose {
        "as built" => body,
        "turned about a generic axis" => {
            moved(Affine3::rotation_about_axis(Point3::origin(), axis, 0.7))
        }
        "a hundred units off" => moved(Affine3::translation(Vec3::new(60.0, -80.0, 0.0))),
        "mirrored" => mirrored_across(&body, [0.1, -0.2, 0.3], [axis.x, axis.y, axis.z]),
        _ => unreachable!("{pose}"),
    }
}

/// The verdict door over every face of `body`, at the default budgets,
/// on tier 3's facts less check 12's where the body is split by hand
/// ([`geometric`]).
fn embedding_of_split<T: Scalar + geom_core::Certifies>(
    body: &Body<T>,
) -> topo::clearance::EmbeddingReport {
    topo::clearance::embedded(
        &geometric(body),
        body.faces().map(|(k, _)| k).collect(),
        band(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    )
}

/// **A drum whose cap's ring is tangent to its disc's window holds in
/// every pose**: the drum of radius 0.7 ([`ring_drum`]), whose disc's
/// window is the ring's bounding square and whose annulus's halvings land
/// a rounding outside it, at `±0.35000000000000003`. Along each side of
/// that square an annulus cell lies beside the ring without the ring
/// meeting it, within its reach, and is read by the ring's run over its
/// columns, the gap between them spanned
/// (`work/embedcorner/a-cell-whose-side-lies-a-rounding-off-a-curved-edge-reads-local-at-every-depth.md`).
/// As built, turned, mirrored and a hundred units out, at both scalars;
/// no coordinate of the ring is dyadic. Red, out of depth at the four
/// tangent points, if a run must meet the cell it is read in.
#[test]
fn a_drum_whose_ring_is_tangent_to_its_discs_window_holds_in_every_pose() {
    use topo::clearance::Embedding;
    for pose in FOUR_POSES {
        for (scalar, report) in [
            (
                "f64",
                embedding_of_split(&in_named_pose_split(ring_drum::<f64>(0.7, 2.0), pose)),
            ),
            (
                "Interval",
                embedding_of_split(&in_named_pose_split(ring_drum::<Interval>(0.7, 2.0), pose)),
            ),
        ] {
            assert!(
                matches!(report.verdict, Embedding::Embedded),
                "the radius-0.7 ring drum {pose} at {scalar} is embedded: {report:?}"
            );
        }
    }
}

/// **Every drum of the ring family holds in every pose**: the radii and
/// heights whose windows land their halvings a rounding off the ring
/// ([`ring_drum`]). Those that ran out of depth beside their ring (0.3,
/// 1.1, 0.9 and 1.3; 0.7 is the row above) are asked as built, turned,
/// mirrored and a hundred units out at both scalars. Those whose halvings
/// land on the ring (1 at two heights, and 2) are asked as built at `f64`,
/// where they held already. Red if any of them runs out of depth beside
/// its ring.
#[test]
fn every_drum_of_the_ring_family_holds_in_every_pose() {
    use topo::clearance::Embedding;
    let held =
        |r: f64, h: f64, pose: &str, scalar: &str, report: topo::clearance::EmbeddingReport| {
            assert!(
                matches!(report.verdict, Embedding::Embedded),
                "the ring drum r = {r}, h = {h} {pose} at {scalar} is embedded: {report:?}"
            );
        };
    for (r, h) in [(1.0, 2.0), (1.0, 1.3), (2.0, 3.0)] {
        held(
            r,
            h,
            "as built",
            "f64",
            embedding_of_split(&ring_drum::<f64>(r, h)),
        );
    }
    for (r, h) in [(0.3, 0.9), (1.1, 2.3), (0.9, 1.7), (1.3, 2.0)] {
        for pose in FOUR_POSES {
            let f = embedding_of_split(&in_named_pose_split(ring_drum::<f64>(r, h), pose));
            held(r, h, pose, "f64", f);
            let i = embedding_of_split(&in_named_pose_split(ring_drum::<Interval>(r, h), pose));
            held(r, h, pose, "Interval", i);
        }
    }
}

/// **A cylinder–cylinder tee builds at both scalars, and its injectivity
/// holds where two arcs of its ellipse meet.** At `Interval`
/// the union builds at every ε, as the `f64` body: as many faces, edges
/// and vertices, and a volume enclosure that brackets the `f64` volume.
/// Two radius-1 rods on crossing axes, one mitred by
/// their bisector plane (`crossing_equal_rods`' pair at spins `(0, 0)`,
/// `B` from `x = 0.2`), united. Rod `B` starts at `x = 0.2`, so the
/// junction never reaches the node plane `x = 0`: it ends where `B`'s
/// cap circle meets the mitre plane, at `(0.2, ±0.98, 0.2)`, and `A`'s
/// seam line meets it at `(1, 0, 1)`. A plane's or a wall's corner of a
/// straight edge and the ellipse at a vertex its pair shares alone is
/// read as its quadrant, so `B`'s wall against the mitre at
/// `(0.2, ±0.98, 0.2)` and the walls' diagonal halves at `(1, 0, 1)`
/// certify, their quadrants strictly apart across a plane through the
/// vertex. `A`'s wall halves against the mitre across its ellipse
/// certify too: each face's corner of two arcs of that one ellipse is
/// read on through the vertex. So are `A`'s wall halves against `B`'s cap
/// at `(0.2, ±0.98, 0.2)`, a vertex they share alone, where `A`'s wall's
/// corner is the ellipse's two arcs, a straight angle no quadrant holds,
/// and no plane through the vertex parts the wall from the cap: they are
/// parted by the graph separator over the ellipse through the vertex, the
/// cap read as its quadrant. Every touching pair holds, asked alone. The
/// report names no arm per pair, so which arm parts them is not asserted
/// here: the graph separator's listing of the vertex is the one change
/// that lets them certify, and without it this row is red.
#[test]
fn a_cylinder_cylinder_tee_builds_and_its_injectivity_holds_where_two_arcs_of_its_ellipse_meet() {
    fn tee_at<T: Scalar>() -> Result<topo::BooleanResult<T>, topo::BooleanError> {
        use core::f64::consts::{FRAC_PI_2, PI};
        use geom_core::{Affine3, Vec3};
        let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), -PI / 4.0);
        let a = built(topo::subtract(
            &rod((-3.0, 3.0)),
            &moved(&slab(0.0), &tilt),
            tol(),
        ));
        let onto_x = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
        let b = moved(&rod((0.2, 3.0)), &onto_x);
        topo::union(&a, &b, tol())
    }
    // At `Interval` the union builds, the ruled region's span reading the
    // rim's parameter within half a turn of its middle (`Period::near`).
    match tee_at::<Interval>() {
        Ok(topo::BooleanResult::Body(iv)) => {
            // The same body as the `f64` lane's: as many faces, edges and
            // vertices, and a volume bracket that holds the `f64` body's
            // pinned volume. Its closed-form faces' sum is no wider than
            // 1e-9 of that. Its quadrature faces' share is allowed what the
            // question allows: a resolution is a length, the mean
            // displacement of the surface that the volume may be out by, so
            // the half-width is that length times the area. A walk that
            // stops short of its resolution is red here.
            use geom_core::test_support::RawEnds as _;
            fn counts<T: Real>(b: &Body<T>) -> (usize, usize, usize) {
                (b.faces().count(), b.edges().count(), b.vertices().count())
            }
            let f = built(tee_at::<f64>());
            assert_eq!(
                counts(&iv.body),
                counts(&f),
                "the tee: Interval f/e/v against f64"
            );
            let want = topo::test_support::pinned_volume("the tee", &f, tol()).volume;
            let m = topo::mass_properties(
                &iv.body,
                tol(),
                topo::test_support::pinned_resolution(tol()),
            )
            .expect("interval props");
            let bracket = m.enclosure.volume_bracket();
            let (lo, hi) = (bracket.lo(), bracket.hi());
            let closed = m.enclosure.closed.volume;
            let asked = topo::test_support::pinned_len(tol()) * m.enclosure.surface_area;
            assert!(
                lo <= want
                    && want <= hi
                    && closed.hi() - closed.lo() <= 1e-9 * want.abs().max(1.0)
                    && m.enclosure.volume_pad <= asked,
                "the tee: Interval volume [{lo}, {hi}] against f64 {want}, its closed sum \
                 {closed:?} no wider than 1e-9 of it and its quadrature's ± {} within {asked:e}",
                m.enclosure.volume_pad
            );
        }
        other => panic!(
            "the tee's union builds at Interval: {:?}",
            other.map(|_| ())
        ),
    }
    let built = built(tee_at::<f64>());
    let tee: &Body<f64> = &built;
    let report = injective(tee, None, BUDGET);
    println!(
        "[corner] tee: cornered = {} {:?} {:?}",
        report.cornered, report.verdict, report.receipt
    );
    assert!(
        matches!(report.verdict, BoundVerdict::Holds),
        "the tee holds: {:?}",
        report.verdict
    );
    assert_eq!(report.receipt.refused, 0, "{:?}", report.receipt);
    assert!(
        report.receipt.splits < 640,
        "the tee splits a few hundred cells, 465 when pinned: {:?}",
        report.receipt
    );
    // Every touching pair holds asked alone: A's wall halves against B's
    // cap at a vertex alone, the wall halves against the mitre across its
    // ellipse, and every other pair at a vertex alone or across an edge.
    for (a, b) in touching_pairs(tee) {
        let alone = injective(tee, Some(vec![a, b]), BUDGET);
        assert!(
            matches!(alone.verdict, BoundVerdict::Holds),
            "{a:?} ({}) against {b:?} ({}) holds alone: {:?}",
            kind(tee, a),
            kind(tee, b),
            alone.verdict
        );
    }
    assert!(
        report
            .across
            .iter()
            .any(|(&(a, b), &n)| kind(tee, a) == "plane" && kind(tee, b) == "plane" && n > 0),
        "the mitre against B's cap is certified across their line: {:?}",
        report.across
    );
}

/// **The crossing rods' booleans are embedded in every pose where a
/// corner of two curves meets a face at a vertex alone.** `A` the rod
/// about `z` mitred by the plane `z = x`, `B` the rod along `x` from
/// `x0`, as the tee above, and their union, intersection and both
/// differences, in each of [`FOUR_POSES`] and built off the grid (both
/// rods' seams turned `0.4` about their axes and `B` from `x0 = 0.3`),
/// at both scalars. Where `B`'s cap circle meets the mitre plane, at
/// `(x0, ±√(1 − x0²), x0)`, the pair `A`'s wall and `B`'s cap share
/// that vertex alone: the cap's corner is its arc and its chord on the
/// mitre, a half-disc's corner, read as its quadrant
/// (`injective::vertex_corner`), and the wall's is two arcs of the
/// mitre's ellipse at a straight angle, read as one run through the
/// vertex where the two are not one conic as one value, which an
/// `Interval` body's and an edge copy's never are
/// (`injective::alone_run`). Every body builds and is embedded, the two
/// at `Interval` mirrored included. Red if either corner is read by
/// nothing, as both were (sixteen of the forty refused at the vertex),
/// if the narrow quadrant's lean is dropped, which no separator through
/// the ellipse's tangent parts from the wall, or, mirrored at
/// `Interval`, if a rim's end at a seam ruling is read through its map
/// alone, a rounding off the ruling's held value
/// (`work/embedchart/a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it.md`).
#[test]
fn the_crossing_rods_booleans_are_embedded_in_every_pose_at_a_vertex_alone() {
    use core::f64::consts::{FRAC_PI_2, PI};
    use geom_core::{Affine3, Vec3};
    fn operands<T: Scalar>(x0: f64, spin: f64) -> (topo::AtRestBody<T>, topo::AtRestBody<T>) {
        let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), -PI / 4.0);
        let spun = |b: topo::AtRestBody<T>| {
            if spin == 0.0 {
                b
            } else {
                moved(
                    &b,
                    &Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), spin),
                )
            }
        };
        let a = built(topo::subtract(
            &spun(rod((-3.0, 3.0))),
            &moved(&slab(0.0), &tilt),
            tol(),
        ));
        let onto_x = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
        let b = moved(&spun(rod((x0, 3.0))), &onto_x);
        (a, b)
    }
    fn ops<T: Scalar>(x0: f64, spin: f64) -> Vec<(&'static str, Option<topo::AtRestBody<T>>)> {
        let (a, b) = operands::<T>(x0, spin);
        let body = |r: Result<topo::BooleanResult<T>, topo::BooleanError>| match r {
            Ok(topo::BooleanResult::Body(b)) => Some(b.body),
            _ => None,
        };
        vec![
            ("A ∪ B", body(topo::union(&a, &b, tol()))),
            ("A ∩ B", body(topo::intersect(&a, &b, tol()))),
            ("A ∖ B", body(topo::subtract(&a, &b, tol()))),
            ("B ∖ A", body(topo::subtract(&b, &a, tol()))),
        ]
    }
    fn verdicts<T: Scalar + geom_core::Certifies>(
        scalar: &'static str,
    ) -> Vec<(
        &'static str,
        &'static str,
        &'static str,
        topo::clearance::EmbeddingReport,
    )> {
        let mut out = Vec::new();
        for (op, body) in ops::<T>(0.2, 0.0) {
            let body = body.unwrap_or_else(|| panic!("{op} builds at {scalar}"));
            for pose in FOUR_POSES {
                let report = embedding_of_finished(&in_named_pose(body.clone(), pose));
                out.push((op, pose, scalar, report));
            }
        }
        for (op, body) in ops::<T>(0.3, 0.4) {
            let body = body.unwrap_or_else(|| panic!("{op} off the grid builds at {scalar}"));
            out.push((op, "off the grid", scalar, embedding_of_finished(&body)));
        }
        out
    }
    let mut rows = verdicts::<f64>("f64");
    rows.extend(verdicts::<Interval>("Interval"));
    assert_eq!(rows.len(), 40, "four ops in five poses at both scalars");
    let bad: Vec<String> = rows
        .iter()
        .filter(|(.., report)| !matches!(report.verdict, topo::clearance::Embedding::Embedded))
        .map(|(op, pose, scalar, report)| format!("{op} {pose} at {scalar}: {:?}", report.verdict))
        .collect();
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// **A folded oblique cut reads `Violated` off its corners.** Two
/// [`oblique_cut`]s in one body, the second moved `0.3` along `x` and
/// grafted in as a solid of its own: the caps and walls pass through
/// each other. Faces of the two solids share nothing in M, so every
/// crossing pair is decided by distance, and the first is found before
/// any corner is read; the witness is clear of every vertex where an arc
/// meets a seam line. The row pins that the corner reading leaves a fold
/// off its corners to be found; it cannot go red for a lax corner guard.
/// A fold through a corner cell is a crossing of two faces that share
/// the corner, which no kernel operation builds — the booleans and sweeps
/// build embedded bodies, and a graft's solids share nothing — so the
/// corner guards' folds are `injective`'s
/// `a_fold_through_a_reflex_corner_is_not_certified` and
/// `a_fold_past_a_line_that_crosses_back_is_not_certified`, at the door
/// the sweep calls.
#[test]
fn a_folded_oblique_cut_reads_violated_off_its_corners() {
    fn folded_at<T: Scalar>() -> Body<T> {
        use geom_core::{Affine3, Vec3};
        let cut = oblique_cut::<T>();
        let mut folded = cut.clone().into_body();
        let over = Affine3::translation(Vec3::new(0.3, 0.0, 0.0)).map(T::from_f64);
        let rigid = geom_core::test_support::rigid(&over, tol());
        let copy = topo::transform_rigid(&cut, &rigid).unwrap();
        topo::graft_disjoint(&mut folded, &copy).expect("the copy grafts");
        folded
    }
    let folded = folded_at::<f64>();
    let report = injective(&folded, None, BUDGET);
    same_class(
        "the folded cut",
        &report,
        &injective(&folded_at::<Interval>(), None, BUDGET),
    );
    println!(
        "[corner] folded cut: {:?} {:?}",
        report.verdict, report.receipt
    );
    let BoundVerdict::Violated(w) = report.verdict else {
        panic!("the two cuts cross: {:?}", report.verdict)
    };
    assert!(w.d < 1e-9, "a coincidence: {w:?}");
    let corners: Vec<Point3<f64>> = folded
        .edges()
        .filter(|&(k, _)| is_ellipse(&folded, k))
        .flat_map(|(_, e)| [e.he_plus, e.he_minus])
        .map(|he| {
            let v = folded.get_half_edge(he).unwrap().start;
            *folded
                .get_point(folded.get_vertex(v).unwrap().point)
                .unwrap()
        })
        .collect();
    assert_eq!(corners.len(), 8, "four arcs, two corners each");
    for p in [w.pa, w.pb] {
        let off = corners
            .iter()
            .map(|c| (p - *c).norm())
            .fold(f64::INFINITY, f64::min);
        assert!(off > 0.05, "the witness is off every corner: {w:?}, {off}");
    }
}

// ------------------------------------------ the cavity gate's three bodies

/// **The corpus pot** (`editor-core`'s `corpus/vessel.rs`, station for
/// station): a base disc, a cylinder foot of radius `4/64` up to
/// `y = 1/64`, a spherical belly of radius `5/64` about `(0, 4/64)` up to
/// the mouth at `(3/64, 8/64)`, and the mouth disc, revolved a full turn.
fn corpus_pot<T: Scalar>() -> Body<T> {
    let p = |x: f64, y: f64| Point2::new(x, y).map(T::from_f64);
    let (foot, mouth) = (p(4.0 / 64.0, 1.0 / 64.0), p(3.0 / 64.0, 8.0 / 64.0));
    let belly = profile::bulge_from_center(foot, mouth, p(0.0, 4.0 / 64.0), profile::ArcSweep::Ccw);
    let lp = profile::test_support::bulge_loop(vec![
        (p(0.0, 0.0), T::zero()),
        (p(4.0 / 64.0, 0.0), T::zero()),
        (foot, belly),
        (mouth, T::zero()),
        (p(0.0, 8.0 / 64.0), T::zero()),
    ]);
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    revolve(&profile, axis_y(), Revolution::Full, tol())
        .unwrap()
        .body
        .into_body()
}

/// **The corpus pot holds at both scalars, reading no corner.** At
/// `Interval` the circle where the foot meets the belly has, on the
/// cylinder's chart, an axial coordinate `0 + a·cos t` with `a` an
/// enclosure of zero, the rounding of the rim's reference direction
/// against the axis; at `f64` it is `0.0`. The pcurve derivation decides
/// it zero at `geom_brep::ChartClass::CylinderAxial`, so the presentation reads
/// the line `v = 0`. Read as a curve, the
/// cylinder half refuses `Departure` at the vertex where its seam meets
/// the sphere's other half, which is how the cavity gate over-refused
/// this pot's operand (`shell-cavity-gate-over-refuses-three-valid-bodies`).
/// Red if the rim is not decided: the `Interval` twin then refuses where
/// `f64` holds.
#[test]
fn the_corpus_pot_holds_at_both_scalars() {
    let [float, interval] = holds_at_both("the corpus pot", corpus_pot(), corpus_pot());
    assert_eq!(
        (float.cornered, interval.cornered),
        (0, 0),
        "no certificate is read through a corner"
    );
}

/// The faces of `body` shelled to `t` on its cavity's shell, with the
/// shelled body: the clone the cavity gate asks.
fn cavity_of<T: Scalar + topo::CertifiedPolicy>(body: Body<T>, t: f64) -> (Body<T>, Vec<FaceKey>) {
    let hollow = topo::shell(
        &sweep::test_support::finished("the operand", body, tol()),
        T::from_f64(t),
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the operand shells")
    .body;
    let roles = topo::classify_shells(
        &sweep::test_support::finished("the hollow", hollow.clone(), tol()),
        tol(),
    )
    .expect("the hollow classifies");
    let [void] = roles
        .iter()
        .filter(|c| c.role == topo::ShellRole::Void)
        .map(|c| c.shell)
        .collect::<Vec<_>>()[..]
    else {
        panic!("one cavity")
    };
    let faces = hollow
        .faces()
        .filter(|(_, f)| f.shell == void)
        .map(|(k, _)| k)
        .collect();
    (hollow.into_body(), faces)
}

/// **The klein elbow** (`torax_interval`'s): a disc of radius `0.275`
/// revolved a quarter turn about an axis `1.2` off its centre.
fn klein_elbow<T: Scalar>() -> Body<T> {
    let r = 0.275;
    let lp = profile::test_support::bulge_loop(vec![
        (Point2::new(-r, 0.0).map(T::from_f64), T::one()),
        (Point2::new(r, 0.0).map(T::from_f64), T::one()),
    ]);
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(1.2, 0.0).map(T::from_f64),
        dir: geom_core::Vec2::new(0.0, -1.0).map(T::from_f64),
    };
    let quarter = Revolution::Partial(T::from_f64(-core::f64::consts::FRAC_PI_2));
    revolve(&profile, axis, quarter, tol())
        .unwrap()
        .body
        .into_body()
}

/// **The klein elbow's cavity holds across its spiric caps at both
/// scalars**, shelled `0.05`. The cavity's caps are the operand's moved
/// `0.05` along their normals, off the torus's axis, so each meets the
/// cavity's torus in a spiric section: no conic of the cap's plane and
/// no harmonic row of the torus's chart. The torus is presented beside
/// it by the edge's wall image, a graph over the minor angle, and the
/// cap's own plane separates; where a spiric arc meets the parallel
/// splitting the torus, each torus half is read through the corner, by
/// the arc continued past it against a cap and by the parallel against
/// the other half. Holds, every face pair sharing a vertex certified
/// across, each spiric edge's cap and torus among them, and some
/// certificates read a corner. Red if the wall presentation is
/// withdrawn (the pair refuses `Uncertified { Departure }` at the root),
/// or either torus corner reading is.
#[test]
fn the_klein_elbows_cavity_holds_across_its_spiric_caps() {
    holds_at_both("the klein elbow", klein_elbow(), klein_elbow());
    fn cavity_at<T: Scalar + topo::CertifiedPolicy>() -> BoundReport<Witness> {
        let (hollow, faces) = cavity_of(klein_elbow::<T>(), 0.05);
        let spiric: Vec<(FaceKey, FaceKey)> = spiric_pairs(&hollow)
            .into_iter()
            .filter(|(a, b)| faces.contains(a) && faces.contains(b))
            .collect();
        assert_eq!(spiric.len(), 4, "two spiric arcs on each cap");
        for &(a, b) in &spiric {
            let mut kinds = [kind(&hollow, a), kind(&hollow, b)];
            kinds.sort_unstable();
            assert_eq!(kinds, ["plane", "torus"], "a cap and a torus half");
        }
        let report = injective(&hollow, Some(faces), BUDGET);
        println!(
            "[spiric] the elbow's cavity: {:?} {:?} cornered = {} across = {:?}",
            report.verdict, report.receipt, report.cornered, report.across
        );
        assert!(
            matches!(report.verdict, BoundVerdict::Holds),
            "the elbow's cavity holds: {:?}",
            report.verdict
        );
        for p in &spiric {
            assert!(
                report.across.get(p).is_some_and(|&n| n > 0),
                "a cap and its torus half certified across their spiric arc: {p:?}"
            );
        }
        assert!(report.cornered > 0, "a corner of the torus is read through");
        report
    }
    same_class(
        "the elbow's cavity",
        &cavity_at::<f64>(),
        &cavity_at::<Interval>(),
    );
}

/// **The ring torus `(2, 0.5)` about `y`, less the half-space `x < 0.3`**:
/// a plane parallel to the axis, `0.3` off it, cuts the tube in two
/// spiric ovals, each a planar cap of the arc of torus left. The
/// profile's two vertices stand `0.3` rad round the tube from its
/// equator, so the parallels splitting the torus lie off the window's
/// bisections (`spiric-extent-overshoots-the-sheet-slack-at-interval`
/// has the body whose parallels lie on them).
fn torus_cut_off_its_axis<T: Scalar>() -> topo::AtRestBody<T> {
    use core::f64::consts::FRAC_PI_2;
    use geom_core::{Affine3, Vec3};
    let (c, s) = (0.5 * 0.3f64.cos(), 0.5 * 0.3f64.sin());
    let lp = profile::test_support::bulge_loop(vec![
        (Point2::new(2.0 + c, s).map(T::from_f64), T::one()),
        (Point2::new(2.0 - c, -s).map(T::from_f64), T::one()),
    ]);
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let ring = revolve(&profile, axis_y(), Revolution::Full, tol())
        .unwrap()
        .body;
    let ring = sweep::test_support::taken::<T>(ring, tol()).expect("the torus is a finished body");
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
    built(topo::subtract(&ring, &moved(&slab(0.3), &turn), tol()))
}

/// **A torus cut off its axis holds across its spiric caps at both
/// scalars** ([`torus_cut_off_its_axis`]): each cap meets the torus on
/// two spiric arcs, which the torus halves present by their wall images,
/// the cap's own plane separating, and read through the corners where
/// the arcs meet the parallels. Holds, every face pair sharing a vertex
/// certified across, some of them through a corner. Red if the wall
/// presentation, or either torus corner reading, is withdrawn.
#[test]
fn a_torus_cut_off_its_axis_holds_across_its_spiric_caps() {
    let cut = torus_cut_off_its_axis::<f64>();
    let spirics = cut
        .edges()
        .filter(|(_, e)| {
            cut.get_curve_geom(e.curve)
                .and_then(|c| c.certified())
                .is_some_and(|c| c.carrier().kind() == geom::CurveKind::Spiric)
        })
        .count();
    assert_eq!(spirics, 4, "two spiric arcs on each cap");
    for report in holds_at_both(
        "the torus cut off its axis",
        cut.into_body(),
        torus_cut_off_its_axis::<Interval>().into_body(),
    ) {
        assert!(report.cornered > 0, "a corner of the torus is read through");
    }
}

/// The spiric edges of `body`: each one's carrier sampled at 512
/// points of its span.
fn spiric_points(body: &Body<f64>) -> Vec<Point3<f64>> {
    body.edges()
        .filter_map(|(_, e)| body.get_curve_geom(e.curve).and_then(|c| c.certified()))
        .filter(|c| c.carrier().kind() == geom::CurveKind::Spiric)
        .flat_map(|c| {
            let (t0, t1) = c.params();
            (0..=512).map(move |k| c.carrier().eval(t0 + (t1 - t0) * f64::from(k) / 512.0))
        })
        .collect()
}

/// **A folded torus cut reads `Violated` off its spiric edges.** Two
/// [`torus_cut_off_its_axis`]es in one body, the second moved `0.2`
/// along `x` and grafted in as a solid of its own: its caps stand inside
/// the first's tube, so each cap face crosses the first's torus faces.
/// Faces of the two solids share nothing in M, so the crossing is found
/// by distance, and the witness is clear of every spiric edge. As for the
/// folded oblique cut, a fold across a shared spiric is a crossing of two
/// faces that share the edge, which no kernel operation builds; the
/// arm's own fold is `injective`'s
/// `a_torus_folded_back_across_its_caps_plane_is_not_certified`.
#[test]
fn a_folded_torus_cut_reads_violated_off_its_spiric_edges() {
    fn folded_at<T: Scalar>() -> Body<T> {
        use geom_core::{Affine3, Vec3};
        let cut = torus_cut_off_its_axis::<T>();
        let mut folded = cut.clone().into_body();
        let over = Affine3::translation(Vec3::new(0.2, 0.25, 0.0)).map(T::from_f64);
        let rigid = geom_core::test_support::rigid(&over, tol());
        let copy = topo::transform_rigid(&cut, &rigid).unwrap();
        topo::graft_disjoint(&mut folded, &copy).expect("the copy grafts");
        folded
    }
    let folded = folded_at::<f64>();
    let report = injective(&folded, None, BUDGET);
    same_class(
        "the folded torus cut",
        &report,
        &injective(&folded_at::<Interval>(), None, BUDGET),
    );
    let BoundVerdict::Violated(w) = report.verdict else {
        panic!("the two cuts cross: {:?}", report.verdict)
    };
    assert!(w.d < 1e-9, "a coincidence: {w:?}");
    let edges = spiric_points(&folded);
    assert!(!edges.is_empty(), "the spiric edges are sampled");
    for p in [w.pa, w.pb] {
        let off = edges
            .iter()
            .map(|q| (*q - p).norm())
            .fold(f64::INFINITY, f64::min);
        assert!(
            off >= 0.01,
            "the witness {p:?} is off every spiric edge: {off}"
        );
    }
}

/// **The one-face torus `(2, 0.5)` about `y`, less the half-space
/// `x < 0.3`**: the profile one circle from profile angle `0.3`, so the
/// torus closes on itself across a meridian and a parallel through that
/// point. The cut splits it into two faces across the meridian, each
/// holding one whole spiric oval, closed at a vertex on its parallel
/// seam, beside one cap.
pub(crate) fn one_face_torus_cut<T: Scalar>() -> topo::AtRestBody<T> {
    one_face_torus_side(true)
}

/// [`one_face_torus_cut`], or, not `keep`, the part of the torus the cut
/// takes off: one torus face past a half turn round the ring, a cap at
/// each end.
fn one_face_torus_side<T: Scalar>(keep: bool) -> topo::AtRestBody<T> {
    use core::f64::consts::FRAC_PI_2;
    use geom_core::{Affine3, Vec3};
    let phase = 0.3f64;
    let lp: ProfileLoop<T> = RawLoop::new([(
        Point2::new(2.0 + 0.5 * phase.cos(), 0.5 * phase.sin()).map(T::from_f64),
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(2.0, 0.0).map(T::from_f64),
            radius: T::from_f64(0.5),
            sweep: T::from_f64(TAU),
        }),
    )]);
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    let ring = revolve(&profile, axis_y(), Revolution::Full, tol())
        .unwrap()
        .body;
    let ring = sweep::test_support::taken::<T>(ring, tol())
        .expect("the one-face torus is a finished body");
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), FRAC_PI_2);
    let slab = moved(&slab(0.3), &turn);
    built(if keep {
        topo::subtract(&ring, &slab, tol())
    } else {
        topo::intersect(&ring, &slab, tol())
    })
}

/// **A one-face torus cut is embedded, both sides of the cut and at both
/// scalars** ([`one_face_torus_cut`], and what the cut takes off): each
/// face of the torus goes round the tube, bounded by a whole oval, so
/// its loop spans a turn round the tube and is bounded along the ring.
/// Each cap shares a whole oval with a torus face, with no corner on it,
/// so each of those pairs is certified across by the plain wall
/// presentation, none through a corner. Red if a face's sheet is unknown
/// for the turn its loop spans (the pair refuses across the meridian its
/// two torus faces share; it holds with the ring left free, so it does not
/// say that the loop bounds it), if an oval cap is not presented
/// at its rim's own vertex (the piece taken off, one torus face past a
/// half turn, refuses across an oval), or if the plain wall presentation
/// is withdrawn.
#[test]
fn a_one_face_torus_cut_is_embedded_on_both_sides() {
    fn at<T: Scalar>(keep: bool) -> BoundReport<Witness> {
        let body = one_face_torus_side::<T>(keep).into_body();
        let what = format!("kept {keep}");
        let report = injective(&body, None, BUDGET);
        assert!(
            matches!(report.verdict, BoundVerdict::Holds),
            "{what}: {:?}",
            report.verdict
        );
        let cut = spiric_pairs(&body);
        assert_eq!(cut.len(), 2, "{what}: two caps, each on one whole oval");
        for p in &cut {
            let alone = pair_report(&body, p.0, p.1, BUDGET);
            assert_eq!(
                alone.verdict,
                BoundVerdict::Holds,
                "{what}, {p:?} asked alone"
            );
            assert_eq!(alone.cornered, 0, "{what}, {p:?}: no corner is read");
            assert!(
                alone.across.get(p).is_some_and(|&n| n > 0),
                "{what}: a cap and its torus face certified across their oval: {p:?}"
            );
        }
        report
    }
    for keep in [true, false] {
        same_class(
            &format!("the one-face torus cut, kept {keep}"),
            &at::<f64>(keep),
            &at::<Interval>(keep),
        );
    }
}

/// The face pairs of `body` sharing a spiric edge, in key order.
fn spiric_pairs<T: Real>(body: &Body<T>) -> Vec<(FaceKey, FaceKey)> {
    body.edges()
        .filter(|(_, e)| {
            body.get_curve_geom(e.curve)
                .and_then(|c| c.certified())
                .is_some_and(|c| c.carrier().kind() == geom::CurveKind::Spiric)
        })
        .map(|(_, e)| {
            let face = |he| {
                let l = body.get_half_edge(he).unwrap().parent_loop;
                body.get_loop(l).unwrap().face
            };
            let (a, b) = (face(e.he_plus), face(e.he_minus));
            (a.min(b), a.max(b))
        })
        .collect()
}

/// **A frustum** of base radius `4/64`, top radius `r1` and height
/// `8/64`, revolved a full turn.
fn frustum<T: Scalar>(r1: f64) -> Body<T> {
    let (r0, h) = (4.0 / 64.0, 8.0 / 64.0);
    let lp = profile::test_support::bulge_loop(
        [(0.0, 0.0), (r0, 0.0), (r1, h), (0.0, h)]
            .iter()
            .map(|&(x, y)| (Point2::new(x, y).map(T::from_f64), T::zero()))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::<T>::xy(), vec![lp])
        .validate(tol())
        .unwrap();
    revolve(&profile, axis_y(), Revolution::Full, tol())
        .unwrap()
        .body
        .into_body()
}

/// **A cone frustum holds at both scalars, and so does its cavity**
/// (`sf2b_interval_probe`'s frustum, top radius `2/64`, shelled `1/128`;
/// and top radius `3/64`). A frustum's faces miss their apex, so their
/// windows end at their rims (`clearance::window_of`): the cone's two
/// halves meet in space only at the apex, which no cell then holds.
/// Each holds well inside the budget.
#[test]
fn a_cone_frustum_and_its_cavity_hold_at_both_scalars() {
    fn within(what: &str, report: &BoundReport<Witness>) {
        assert!(
            report.receipt.splits < 1024,
            "{what} holds without splitting toward the apex: {:?}",
            report.receipt
        );
    }
    for (what, r1) in [
        ("the 2/64 frustum", 2.0 / 64.0),
        ("the 3/64 frustum", 3.0 / 64.0),
    ] {
        for report in &holds_at_both(what, frustum(r1), frustum(r1)) {
            within(what, report);
        }
    }
    fn cavity_at<T: Scalar + topo::CertifiedPolicy>(what: &str) -> BoundReport<Witness> {
        let (hollow, faces) = cavity_of(frustum::<T>(2.0 / 64.0), 1.0 / 128.0);
        let report = injective(&hollow, Some(faces), BUDGET);
        println!("[selfx] {what}: {:?} {:?}", report.verdict, report.receipt);
        assert!(
            matches!(report.verdict, BoundVerdict::Holds),
            "{what} is embedded: {:?} {:?}",
            report.verdict,
            report.receipt
        );
        within(what, &report);
        report
    }
    same_class(
        "the frustum's cavity",
        &cavity_at::<f64>("the frustum's cavity"),
        &cavity_at::<Interval>("the frustum's cavity at Interval"),
    );
}

// ------------------------------------- cap corners and twisted seams

/// **Two faces of `body` asked alone**, each in its own window, at the
/// default depth and the pair budget `budget`. No candidate is
/// witnessed: the verdict is the certificates'.
fn pair_report<T: Scalar>(
    body: &Body<T>,
    a: FaceKey,
    b: FaceKey,
    budget: usize,
) -> BoundReport<()> {
    let geometric = geometric(body);
    let window =
        |f| Side::windows_of(&geometric, vec![f], Which::First).expect("every face has a window");
    let sweep = Sweep {
        bound: ClearanceBound::StrictlyPositive,
        band: band(),
        budgets: Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: budget,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    };
    sweep.run(&window(a), &window(b), true, |_| {
        Err::<(), _>("no witness asked".to_owned())
    })
}

/// Whether `f` of `body` is a plane.
fn is_plane<T: Real>(body: &Body<T>, f: FaceKey) -> bool {
    matches!(surface(body, f), Surface::Plane { .. })
}

/// The face pairs of `body` sharing a vertex, of a plane and a spline
/// (`caps`) or of two splines.
fn adjacent<T: Real>(body: &Body<T>, caps: bool) -> Vec<(FaceKey, FaceKey)> {
    touching_pairs(body)
        .into_iter()
        .filter(|&(a, b)| (is_plane(body, a) != is_plane(body, b)) == caps)
        .filter(|&(a, b)| caps || !(is_plane(body, a) || is_plane(body, b)))
        .collect()
}

/// A body with rational lens walls: two unit lens sections, two arcs on
/// one chord, stacked one apart three times (`lily_leaf_a`'s section),
/// lofted straight at `f64` and its carriers held at `T` as points
/// ([`sweep::test_support::f64_body_held_as_points_construction`]).
fn lens_walled<T: Scalar + geom_core::PlaneUnitTarget>() -> Body<T> {
    let lens = vec![profile::test_support::bulge_loop(vec![
        (Point2::new(0.5, 0.0), -0.3),
        (Point2::new(-0.5, 0.0), -0.3),
    ])];
    sweep::test_support::f64_body_held_as_points_construction::<T>(
        &[lens.clone(), lens.clone(), lens],
        &sweep::test_support::stacked_at(&[0.0, 1.0, 2.0]),
        2,
        tol(),
    )
    .expect("the lens-walled body builds")
    .body
}

/// **Rational lens walls hold against themselves, at both scalars and
/// moved off the origin** ([`lens_walled`]: at `Interval` the `f64`
/// body's carriers held as points, not the loft built there, which
/// refuses at the carrier's door until it holds an enclosure weight): each wall alone at the default
/// budget, at the origin and moved by `(10, 10, 10)`, certifying a
/// cell-pair count within 1% of its unmoved twin's. The lens arcs are
/// rational, so the monotone arm reads each wall through a rational
/// net's derivative over a cell; read in the absolute frame, the moved
/// walls' derivative carries the distance times the weight's slope.
/// The `Interval` twin of the tour's `lily_leaf_a` wall rows, which
/// build at `f64` only.
#[test]
fn lens_walls_hold_against_themselves_moved_off_the_origin_at_both_scalars() {
    fn row<T: Scalar + geom_core::PlaneUnitTarget>(what: &str) {
        let home = lens_walled::<T>();
        let by = geom_core::Vec3::new(10.0, 10.0, 10.0).map(T::from_f64);
        let motion = geom_core::RigidMotion::translation(by).expect("a translation");
        let away = topo::transform_rigid(&home, &motion).expect("the loft moves");
        let walls: Vec<FaceKey> = home
            .faces()
            .map(|(k, _)| k)
            .filter(|&f| matches!(surface(&home, f), Surface::Nurbs(_)))
            .collect();
        assert_eq!(walls.len(), 2, "{what}: two lens walls");
        for wall in walls {
            let (a, b) = (
                injective(&home, Some(vec![wall]), BUDGET),
                injective(&away, Some(vec![wall]), BUDGET),
            );
            println!(
                "[jet frame] {what}: {wall:?} {} {:?}; moved {} {:?}",
                class(&a.verdict),
                a.receipt,
                class(&b.verdict),
                b.receipt
            );
            for (at, r) in [("at the origin", &a), ("moved", &b)] {
                assert!(
                    matches!(r.verdict, BoundVerdict::Holds),
                    "{what}: {wall:?} {at} holds against itself, got {} {:?}",
                    class(&r.verdict),
                    r.receipt
                );
            }
            let (x, y) = (a.receipt.certified, b.receipt.certified);
            #[allow(clippy::cast_precision_loss)]
            let close = (x as f64 - y as f64).abs() <= 0.01 * (x.max(y) as f64);
            assert!(close, "{what}: {wall:?} certifies {y} moved against {x}");
        }
    }
    row::<f64>("the lens-walled body");
    row::<Interval>("the lens-walled body at Interval");
}

/// **A lens-walled body's caps hold against its walls at the lens tip,
/// at both scalars** ([`lens_walled`]). Two unit lens sections, two arcs on one chord, one above
/// the other: each cap is a plane bounded by two circles meeting at the
/// two tips. A cap cell holding a tip holds both arcs, and no
/// presentation reads a corner of two curved edges on a plane; the
/// wall's departure from the cap's plane certifies it, the wall's side
/// on the shared edge read off its own restricted iso net, which lies
/// in the cap's plane. This is the tour's `lily_leaf_a` cap corner
/// (`demos/tour/tests/lily.rs`), built here at both scalars.
#[test]
fn a_lens_walled_cap_holds_against_its_walls_at_its_tip_at_both_scalars() {
    fn receipts<T: Scalar>(what: &str, body: &Body<T>) -> Vec<(usize, u32)> {
        adjacent(body, true)
            .into_iter()
            .map(|(a, b)| {
                let report = pair_report(body, a, b, 8192);
                assert!(
                    matches!(report.verdict, BoundVerdict::Holds),
                    "{what}: {a:?} against {b:?} holds: {:?} {:?}",
                    report.verdict,
                    report.receipt
                );
                (report.receipt.splits, report.widths.deepest)
            })
            .collect()
    }
    let (float, interval) = (lens_walled::<f64>(), lens_walled::<Interval>());
    let pairs = adjacent(&float, true);
    assert_eq!(pairs.len(), 4, "two caps against two walls: {pairs:?}");
    assert_eq!(
        adjacent(&interval, true),
        pairs,
        "one topology at both scalars"
    );
    let pinned = [(0, 0), (0, 0), (0, 0), (0, 0)];
    assert_eq!(
        receipts("the lens-walled body", &float),
        pinned,
        "each cap-wall pair's (splits, deepest cell)"
    );
    assert_eq!(
        receipts("the lens-walled body at Interval", &interval),
        pinned,
        "each cap-wall pair's (splits, deepest cell) at Interval"
    );
}

/// **A twisted loft holds along its seams, at both scalars.** The
/// prism's sections, the top square authored from its second corner, so
/// every strut runs a quarter turn round (the tour's `twisted_loft`,
/// `demos/tour/src/skinned.rs`). Across a seam the departure arm's
/// graph separator bisects the two faces' headings about the seam; two
/// cells offset along it, at this seam's dihedral (about 51°), read
/// opposite sides of it. Every seam holds, well under the depth budget.
#[test]
fn a_twisted_loft_holds_along_its_seams_at_both_scalars() {
    fn twisted<T: Scalar>() -> Body<T> {
        use sweep::test_support::{
            PRISM_SQUARE, PRISM_TRAPEZOID, lift_places, lift_sections, stacked_at,
        };
        let mut top = PRISM_SQUARE;
        top.rotate_left(1);
        let sections = lift_sections::<T>(&[quad(PRISM_SQUARE), quad(PRISM_TRAPEZOID), quad(top)]);
        let places = lift_places::<T>(&stacked_at(&[0.0, 1.0, 2.0]), tol());
        sweep::test_support::loft_body_construction::<T>(
            &sections,
            &places,
            &sweep::LoftMatch::InOrder,
            2,
            tol(),
        )
        .expect("the twisted sections loft")
        .body
    }
    /// Each seam's receipt and depth, every one holding, nothing
    /// refused, well under the depth budget.
    fn holds<T: Scalar>(
        what: &str,
        body: &Body<T>,
        seams: &[(FaceKey, FaceKey)],
    ) -> Vec<(CellReceipt, u32)> {
        seams
            .iter()
            .map(|&(a, b)| {
                let report = pair_report(body, a, b, 8192);
                let (r, deepest) = (report.receipt, report.widths.deepest);
                println!(
                    "[heading] {what}: {a:?} against {b:?}: {:?} {r:?} deepest {deepest}",
                    report.verdict
                );
                assert!(
                    matches!(report.verdict, BoundVerdict::Holds)
                        && r.refused == 0
                        && r.certified > 0
                        && deepest < 30,
                    "{what}: {a:?} against {b:?} holds, certified, nothing refused, well \
                     under the depth budget {DEFAULT_MAX_CELL_DEPTH}: {:?} {r:?} deepest {deepest}",
                    report.verdict
                );
                (r, deepest)
            })
            .collect()
    }
    let (float, interval) = (twisted::<f64>(), twisted::<Interval>());
    let seams = adjacent(&float, false);
    assert_eq!(seams.len(), 4, "four walls meet at four seams: {seams:?}");
    assert_eq!(
        adjacent(&interval, false),
        seams,
        "one topology at both scalars"
    );
    assert_eq!(
        holds("the twisted loft at Interval", &interval, &seams),
        holds("the twisted loft", &float, &seams),
        "every seam reads one receipt at both scalars"
    );
}

/// **The half-turn helix's caps hold against its walls, at both
/// scalars.** `m8_14_long_turn_sweep`'s half-turn helix at 33 stations,
/// a 0.16 square swept along it: CARVE's measurement found two of its
/// top cap's four wall pairs refusing Departure at depth
/// (`injectivity-departure-refuses-at-depth-on-loft-cap-corners-and-twisted-seams`), on a branch from before the carried frame
/// and the clip sides' run-on past a corner. Every cap–wall pair now
/// holds, at a depth far under the budget.
#[test]
fn the_half_turn_helixs_caps_hold_against_its_walls_at_both_scalars() {
    fn helical<T: Scalar>() -> Body<T> {
        let path = helix(0.5, 0.4);
        let place = plane_at(&normal_start_place(&path));
        let profile = lifted(&quad([
            (-0.08, -0.08),
            (0.08, -0.08),
            (0.08, 0.08),
            (-0.08, 0.08),
        ]));
        sweep::test_support::sweep_body_construction::<T>(&profile, place, &path, 33, 3, tol())
            .expect("the helix sweeps")
            .body
    }
    fn holds<T: Scalar>(what: &str, body: &Body<T>) -> usize {
        let pairs = adjacent(body, true);
        for &(a, b) in &pairs {
            let report = pair_report(body, a, b, 8192);
            assert!(
                matches!(report.verdict, BoundVerdict::Holds) && report.widths.deepest < 20,
                "{what}: {a:?} against {b:?} holds well under the depth budget: {:?} {:?} \
                 deepest {}",
                report.verdict,
                report.receipt,
                report.widths.deepest
            );
        }
        pairs.len()
    }
    assert_eq!(
        holds("the half-turn helix", &helical::<f64>()),
        8,
        "two caps against four walls"
    );
    assert_eq!(
        holds("the half-turn helix at Interval", &helical::<Interval>()),
        8,
        "two caps against four walls"
    );
}

// ----------------------------------- two walls apart along a direction

/// **A thin curved slab**: the section `(-0.4, 0.4) × (-g/2, g/2)`
/// lofted at `f64` at five stations along a unit-radius arc turning
/// `curl` in the `xz` plane, the whole turned `phi` about the world `y`
/// axis, its carriers held at `T` as points
/// ([`sweep::test_support::f64_body_held_as_points_construction`]: the
/// walls' interior v knot is a chord-length parameter, which the loft
/// built at `Interval` holds as an enclosure no carrier takes yet).
/// Its two wide walls are near-parallel sheets `g` apart with a radius
/// of about 1, sharing no vertex; they are returned with the body.
fn slab_wall_pair<T: Scalar + geom_core::PlaneUnitTarget>(
    g: f64,
    curl: f64,
    phi: f64,
) -> (sweep::Lofted<T, Body<T>>, [FaceKey; 2]) {
    use geom_core::{Affine3, Mat3, Vec3};
    let section = quad([
        (-0.4, -g / 2.0),
        (0.4, -g / 2.0),
        (0.4, g / 2.0),
        (-0.4, g / 2.0),
    ]);
    let turn = Mat3::rotation_about(Vec3::new(0.0, 1.0, 0.0), phi);
    let places: Vec<SketchPlane<f64>> = (0..5)
        .map(|i| {
            let theta = curl * f64::from(i) / 4.0;
            let (s, c) = theta.sin_cos();
            let linear = Mat3::from_cols(
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(-s, 0.0, c),
                Vec3::new(c, 0.0, s),
            );
            let at = Affine3::from_parts(turn * linear, turn * Vec3::new(s, 0.0, 1.0 - c));
            crate::common::plane_of(&at)
        })
        .collect();
    let sections: Vec<_> = (0..5).map(|_| section.clone()).collect();
    let lofted = sweep::test_support::f64_body_held_as_points_construction::<T>(
        &sections,
        &places,
        3,
        tol(),
    )
    .expect("the slab builds");
    let walls = [
        lofted.side_faces[0][0][0][0].unwrap(),
        lofted.side_faces[0][2][0][0].unwrap(),
    ];
    (lofted, walls)
}

/// The bound question between `walls[0]` and `walls[1]` of `body`, at
/// the default depth and pair budget.
fn wall_against_wall<T: Scalar>(
    body: &Body<T>,
    walls: [FaceKey; 2],
    bound: ClearanceBound,
) -> BoundReport<Witness> {
    let geometric = geometric(body);
    let window =
        |f, which| Side::windows_of(&geometric, vec![f], which).expect("a wall has a window");
    let sweep = Sweep {
        bound,
        band: band(),
        budgets: Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    };
    let report = sweep.run(
        &window(walls[0], Which::First),
        &window(walls[1], Which::Second),
        true,
        verify(body, bound),
    );
    assert!(
        report.receipt.holds(),
        "the receipt adds up: {:?}",
        report.receipt
    );
    report
}

/// **Two near-parallel walls cost about the same pairs however they are
/// turned against the axes.** The slab's walls `0.005` apart, turning
/// 0.5 rad, hold under the strict question at both scalars, upright
/// (`phi = 0`, the walls facing within 0.5 rad of `x`) and turned 45°
/// about `y`. Each examines at most 512 cell pairs, and the turned pair
/// at most 1.5 times the upright one's, at each scalar. Red where the distance arm
/// separates axis-aligned boxes only: the boxes of walls tilted against
/// the axes stay apart only for cells about as small as the gap.
#[test]
fn near_parallel_walls_cost_the_same_pairs_turned_45_degrees() {
    let examined =
        |r: &BoundReport<Witness>| r.receipt.discharged + r.receipt.refused + r.receipt.violated;
    let mut counts = Vec::new();
    for phi in [0.0, core::f64::consts::FRAC_PI_4] {
        let (float, walls) = slab_wall_pair::<f64>(0.005, 0.5, phi);
        let (twin, twin_walls) = slab_wall_pair::<Interval>(0.005, 0.5, phi);
        let report = wall_against_wall(&float.body, walls, ClearanceBound::StrictlyPositive);
        let interval = wall_against_wall(&twin.body, twin_walls, ClearanceBound::StrictlyPositive);
        println!(
            "[dirsupport] slab turned {phi}: f64 {:?} deepest {} | Interval {:?} deepest {}",
            report.receipt, report.widths.deepest, interval.receipt, interval.widths.deepest
        );
        for (what, r) in [("f64", &report), ("Interval", &interval)] {
            assert!(
                matches!(r.verdict, BoundVerdict::Holds),
                "the slab's walls turned {phi} hold at {what}: {:?} {:?}",
                r.verdict,
                r.receipt
            );
        }
        for (what, r) in [("f64", &report), ("Interval", &interval)] {
            assert!(
                examined(r) <= 512,
                "the slab's walls turned {phi} examine at most 512 pairs at {what}: {:?}",
                r.receipt
            );
        }
        counts.push([examined(&report), examined(&interval)]);
    }
    let [upright, turned] = counts[..] else {
        unreachable!("two turns")
    };
    for (k, what) in ["f64", "Interval"].iter().enumerate() {
        let (upright, turned) = (upright[k], turned[k]);
        assert!(
            2 * turned <= 3 * upright,
            "the turned walls examine at most 1.5× the upright walls' pairs at {what}: {turned} \
             against {upright}"
        );
    }
}

/// **A wall pair closer than the bound is never separated.** The slab's
/// walls turned 45° are `0.05` apart: `AtLeast(0.08)` reads `Violated`
/// with a verified witness closer than `0.08`, at both scalars, and
/// `AtLeast(0.03)` holds. Red if the support gap is compared without
/// the bound.
#[test]
fn a_wall_pair_closer_than_the_bound_is_violated_not_separated() {
    let phi = core::f64::consts::FRAC_PI_4;
    let (float, walls) = slab_wall_pair::<f64>(0.05, 0.3, phi);
    let (twin, twin_walls) = slab_wall_pair::<Interval>(0.05, 0.3, phi);
    for (what, report) in [
        (
            "f64",
            wall_against_wall(&float.body, walls, ClearanceBound::at_least(0.08)),
        ),
        (
            "Interval",
            wall_against_wall(&twin.body, twin_walls, ClearanceBound::at_least(0.08)),
        ),
    ] {
        let BoundVerdict::Violated(w) = report.verdict else {
            panic!(
                "{what}: walls 0.05 apart violate AtLeast(0.08): {:?} {:?}",
                report.verdict, report.receipt
            )
        };
        assert!(
            w.d < 0.08,
            "{what}: the witness is closer than the bound: {w:?}"
        );
    }
    let report = wall_against_wall(&float.body, walls, ClearanceBound::at_least(0.03));
    assert!(
        matches!(report.verdict, BoundVerdict::Holds),
        "walls 0.05 apart hold AtLeast(0.03): {:?} {:?}",
        report.verdict,
        report.receipt
    );
}

/// The bound question between `walls[0]` and `walls[1]` of `body`, with
/// a verifier that confirms no witness: no candidate ends the walk, so
/// every pair the support does not separate is refined.
fn wall_against_wall_unwitnessed<T: Scalar>(
    body: &Body<T>,
    walls: [FaceKey; 2],
    bound: ClearanceBound,
    budget: usize,
) -> BoundReport<()> {
    let geometric = geometric(body);
    let window =
        |f, which| Side::windows_of(&geometric, vec![f], which).expect("a wall has a window");
    let sweep = Sweep {
        bound,
        band: band(),
        budgets: Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: budget,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    };
    let report = sweep.run(
        &window(walls[0], Which::First),
        &window(walls[1], Which::Second),
        true,
        |_| Err::<(), _>("no witness confirmed".to_owned()),
    );
    assert!(
        report.receipt.holds(),
        "the receipt adds up: {:?}",
        report.receipt
    );
    report
}

/// **The support at depth never separates a pair closer than the
/// bound.** The slab's walls turned 45° are `0.05` apart. With no
/// witness confirmed, the exhibit arm ends nothing, so the walk refines
/// every pair the support does not separate. `AtLeast(0.045)` holds
/// below the root, and `AtLeast(0.08)`, at a 2048-pair budget, does not
/// hold, refined below the root. Red if the support gap is compared
/// without the bound, or if it reads a pair farther apart than it is.
#[test]
fn the_support_at_depth_never_separates_a_pair_closer_than_the_bound() {
    let phi = core::f64::consts::FRAC_PI_4;
    let (float, walls) = slab_wall_pair::<f64>(0.05, 0.3, phi);
    let held =
        wall_against_wall_unwitnessed(&float.body, walls, ClearanceBound::at_least(0.045), BUDGET);
    println!(
        "[dirsupport] held at depth: {:?} {:?} deepest {}",
        held.verdict, held.receipt, held.widths.deepest
    );
    assert!(
        matches!(held.verdict, BoundVerdict::Holds) && held.receipt.splits > 0,
        "walls 0.05 apart hold AtLeast(0.045) below the root: {:?} {:?}",
        held.verdict,
        held.receipt
    );
    let broken =
        wall_against_wall_unwitnessed(&float.body, walls, ClearanceBound::at_least(0.08), 2048);
    println!(
        "[dirsupport] broken at depth: {:?} {:?} deepest {}",
        broken.verdict, broken.receipt, broken.widths.deepest
    );
    assert!(
        !matches!(broken.verdict, BoundVerdict::Holds) && broken.receipt.splits > 0,
        "walls 0.05 apart do not hold AtLeast(0.08), read at depth: {:?} {:?}",
        broken.verdict,
        broken.receipt
    );
}

/// **A gap over a metre is read in metres.** The slab's walls `1.6`
/// apart, upright and turned 45°, read `Violated` under `AtLeast(1.62)`
/// with a verified witness closer than `1.62`, at both scalars. The
/// line between two cells' centres is about `1.6` long here, so a
/// support gap read along it and not divided by its length would read
/// the walls `1.6` times as far apart as they are, and hold.
#[test]
fn a_gap_over_a_metre_is_read_in_metres() {
    for phi in [0.0, core::f64::consts::FRAC_PI_4] {
        let (float, walls) = slab_wall_pair::<f64>(1.6, 0.3, phi);
        let (twin, twin_walls) = slab_wall_pair::<Interval>(1.6, 0.3, phi);
        for (what, report) in [
            (
                "f64",
                wall_against_wall(&float.body, walls, ClearanceBound::at_least(1.62)),
            ),
            (
                "Interval",
                wall_against_wall(&twin.body, twin_walls, ClearanceBound::at_least(1.62)),
            ),
        ] {
            let BoundVerdict::Violated(w) = report.verdict else {
                panic!(
                    "{what}: walls 1.6 apart turned {phi} violate AtLeast(1.62): {:?} {:?}",
                    report.verdict, report.receipt
                )
            };
            assert!(
                w.d < 1.62,
                "{what} turned {phi}: the witness is closer than the bound: {w:?}"
            );
        }
    }
}

/// **The walk reads its charts and edges through their memos.** A
/// half-turn helical sweep's spline walls and spline edges, read into
/// windows and asked a few dozen pairs: every spline
/// chart and spline edge of the windows keeps a memo, and the walk has
/// filled the charts' and the edges'. Red if a window's chart or a
/// lifted edge is read without its memo, so that each pair restricts
/// its cells afresh.
#[test]
fn the_walk_reads_its_charts_and_edges_through_their_memos() {
    let path = helix(0.5, 0.4);
    let place = normal_start_place(&path);
    let body = sweep_body::<f64>(
        &lifted(&quad([
            (-0.08, -0.08),
            (0.08, -0.08),
            (0.08, 0.08),
            (-0.08, 0.08),
        ])),
        plane_at(&place),
        &path,
        9,
        3,
        tol(),
    )
    .expect("the half-turn helix sweeps")
    .body;
    let windows = Side::windows_of(
        &geometric(&body),
        body.faces().map(|(k, _)| k).collect(),
        Which::First,
    )
    .expect("every face has a window");
    let sweep = Sweep {
        bound: ClearanceBound::StrictlyPositive,
        band: band(),
        budgets: Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 64,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    };
    let _ = sweep.run(
        &windows,
        &windows,
        true,
        verify(&body, ClearanceBound::StrictlyPositive),
    );
    let (charts, edges) = windows.spline_memos();
    assert!(
        !charts.is_empty() && !edges.is_empty(),
        "the sweep has spline walls ({}) and spline edges ({})",
        charts.len(),
        edges.len()
    );
    assert!(
        charts.iter().chain(&edges).all(Option::is_some),
        "every spline chart and edge keeps a memo: charts {charts:?}, edges {edges:?}"
    );
    let filled = |m: &[Option<usize>]| m.iter().flatten().sum::<usize>();
    assert!(
        filled(&charts) > 0 && filled(&edges) > 0,
        "the walk read through the memos: charts {charts:?}, edges {edges:?}"
    );
}

// ------------------------------------------------ a sphere's pole

/// **Two coaxial balls' union holds, its poles read**: the snowman of
/// `snowman.rs`, radii 1 and 0.8 on centres 1.4 apart. Each ball is one
/// sphere face, its one meridian walked out from a pole and back, and
/// the union keeps one pole of each. A cell holding a pole is near the
/// meridian and the pole, and the pole is the whole latitude line
/// `v = ±π/2` of the chart, so no split moves a cell off it. Read as a
/// collapsed side, the polar cells certify against the meridian's
/// plane; read as a loose vertex, every polar strip split until the walk
/// ran out of its 65,536 pairs, at depth 32.
///
/// At a pole the face's corner is on its one meridian, and the corner is
/// zero under the plane only where the plane lists that meridian, which
/// the plane built from it does at both scalars: at `Interval` too, where
/// the small ball's centre is a bracket (its profile arc's centre
/// rounds), the union holds. Red if the corner is read as zero off the
/// list, or if either scalar refuses.
#[test]
fn a_two_ball_union_holds_with_its_poles_read() {
    fn snowman<T: Scalar>() -> Body<T> {
        let ball = |r: f64, y: f64| {
            let p = |y: f64, bulge: f64| {
                (
                    Point2::new(T::from_f64(0.0), T::from_f64(y)),
                    T::from_f64(bulge),
                )
            };
            sweep::test_support::finished(
                "the ball",
                revolved_about_y_at::<T>(
                    vec![p(y - r, 1.0), p(y + r, 0.0)],
                    Revolution::Full,
                    tol(),
                ),
                tol(),
            )
        };
        let union =
            topo::boolean::union(&ball(1.0, 0.0), &ball(0.8, 1.4), tol()).expect("the balls unite");
        Body::clone(&union.body().expect("a body").body)
    }
    let float = snowman::<f64>();
    let report = injective(&float, None, BUDGET);
    assert_holds("the snowman", &report, &float);
    assert!(
        report.receipt.discharged + report.receipt.refused < BUDGET / 16,
        "the poles cost a few hundred pairs, not the budget: {:?}",
        report.receipt
    );
    let twin = snowman::<Interval>();
    let at_interval = injective(&twin, None, BUDGET);
    assert_holds("the snowman at Interval", &at_interval, &twin);
    println!(
        "[snowman] f64 {:?} | Interval {:?}",
        report.receipt, at_interval.receipt
    );
}

// ------------------------------------- a boundary C¹ through a vertex

/// The class of the verdict door's answer over every face of `body`
/// (`topo::clearance::embedded`), at the default depth and budget:
/// `Embedded`, `Crosses`, or the refusal with the arm and the kinds of
/// the two faces it names.
fn door_class<T: Scalar + geom_core::Certifies>(body: &Body<T>) -> String {
    door_over(body, body.faces().map(|(k, _)| k).collect())
}

/// [`door_class`] over `faces` of `body` alone.
fn door_over<T: Scalar + geom_core::Certifies>(body: &Body<T>, faces: Vec<FaceKey>) -> String {
    door_on(&geometric(body), faces)
}

/// [`door_over`] on the facts `of` holds for its body.
fn door_on<T: Scalar + geom_core::Certifies>(
    of: &topo::Geometric<'_, T>,
    faces: Vec<FaceKey>,
) -> String {
    use topo::clearance::{Embedding, embedded};
    let body = of.body();
    let report = embedded(
        of,
        faces,
        band(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: BUDGET,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    );
    match report.verdict {
        Embedding::Embedded => "Embedded".into(),
        Embedding::Crosses(_) => "Crosses".into(),
        Embedding::Refused(EngineRefusal::Uncertified {
            a, b, shared, arm, ..
        }) => {
            let cell = match shared {
                SharedCell::Edge(_) => "an edge",
                SharedCell::Vertex(_) => "a vertex",
                SharedCell::Face(_) => "a face",
            };
            let mut kinds = [kind(body, a), kind(body, b)];
            kinds.sort_unstable();
            format!(
                "Uncertified {arm:?} {} x {} across {cell}",
                kinds[0], kinds[1]
            )
        }
        Embedding::Refused(other) => format!("Refused {other:?}"),
    }
}

/// A rigid turn about a generic axis through a generic point, and a
/// placement a hundred units from the origin: the two poses every body
/// of this section is also asked in.
fn poses() -> [(&'static str, geom_core::Affine3<f64>); 2] {
    use geom_core::{Affine3, Vec3};
    let axis = Vec3::new(0.3, -0.5, 0.81);
    let axis = axis * (1.0 / axis.norm());
    let turn = Affine3::rotation_about_axis(Point3::new(0.2, -0.1, 0.3), axis, 0.7);
    let far = Affine3::translation(Vec3::new(100.0, -60.0, 80.0));
    [
        ("turned about a generic axis", turn),
        ("a hundred units out", far),
    ]
}

/// `edges` of `body` filleted at `r`, at rest; `None`, said aloud with
/// the refusal, where the certified scalar's fillet refuses at the
/// tightest ε ([`crate::band_closed_mixed_chain_shapes::tightest_interval`]:
/// a mixed rim's section does not certify there, which is the band's
/// row and not this one's).
fn rounded<T: Scalar>(
    what: &str,
    body: &Body<T>,
    edges: &[topo::EdgeKey],
    r: f64,
) -> Option<topo::AtRestBody<T>> {
    use crate::band_closed_mixed_chain_shapes::tightest_interval;
    match sweep::blend::fillet_edges(
        &sweep::test_support::at_rest(body, tol()),
        edges,
        T::from_f64(r),
        tol(),
    ) {
        Ok(out) => Some(out.body),
        Err(e) if tightest_interval::<T>() => {
            println!(
                "[tangent] {what}: SKIPPED, the fillet refuses at Interval at this ε: {:?}",
                e.error
            );
            None
        }
        Err(e) => panic!("{what}: fillets, got {:?}", e.error),
    }
}

/// **`body`, built**: [`rounded`] builds no body only where the fillet
/// refuses at `Interval` at the tightest ε, the band's own row, and says
/// so; anywhere else a missing body fails the row, so no row reading one
/// goes vacuous.
fn fillet_built<T: Scalar>(
    what: &str,
    body: Option<topo::AtRestBody<T>>,
) -> Option<topo::AtRestBody<T>> {
    use crate::band_closed_mixed_chain_shapes::tightest_interval;
    assert!(
        body.is_some() || tightest_interval::<T>(),
        "{what}: no body, which only the tightest ε at Interval excuses"
    );
    body
}

/// `body` asked at the verdict door as built and in each of [`poses`]:
/// every answer is `want`.
fn door_reads<T: Scalar + geom_core::Certifies>(
    what: &str,
    body: Option<topo::AtRestBody<T>>,
    want: &str,
) {
    let Some(body) = fillet_built(what, body) else {
        return;
    };
    assert_eq!(door_class::<T>(&body), want, "{what}, as built");
    for (pose, m) in poses() {
        assert_eq!(door_class::<T>(&moved(&body, &m)), want, "{what}, {pose}");
    }
}

/// The inset corner (`band_mixed_corner::inset`), its three edges
/// filleted at `0.1`: the plate's top is bounded by the corner patch's
/// arc and, tangent to it at each end, a strip's straight foot, the face
/// outside the arc's circle.
fn inset_filleted<T: Scalar>() -> Option<topo::AtRestBody<T>> {
    let (body, edges) = crate::band_mixed_corner::inset::<T>();
    rounded("the inset corner", &body, &edges, 0.1)
}

/// A `2 × 1.2 × 0.5` plate of corner radius `0.3`, every edge filleted
/// at `0.1`: each cap is bounded by four arcs and the four lines tangent
/// to them, the face inside each arc's circle.
fn rounded_plate<T: Scalar>() -> Option<topo::AtRestBody<T>> {
    use crate::band_closed_mixed_chain_shapes::{every_edge, prism, rect};
    let body = prism::<T>(&rect(1.0, 0.6, [0.3; 4]), 0.0, 0.5);
    rounded("the rounded plate", &body, &every_edge(&body), 0.1)
}

/// [`rounded_plate`] with its outline drawn turned 30° about the
/// origin: the same body in another pose, built there and not moved.
fn rounded_plate_drawn_turned<T: Scalar>() -> Option<topo::AtRestBody<T>> {
    use crate::band_closed_mixed_chain_shapes::{every_edge, prism, rect, rotated};
    let outline = rotated(&rect(1.0, 0.6, [0.3; 4]), core::f64::consts::FRAC_PI_6);
    let body = prism::<T>(&outline, 0.0, 0.5);
    rounded("the plate drawn turned", &body, &every_edge(&body), 0.1)
}

/// **A support face whose boundary is C¹ through a vertex is embedded
/// against the band faces that meet it there**: a fillet band's corner
/// patch is a torus whose foot on the support plane is an arc, tangent
/// at each end to a strip's straight foot, and tangent to the plane
/// along it, so neither carrier parts the pair and the plane's cell at
/// the joint is read by no edge alone. The arc and the line are read as
/// one run through the vertex (`topo::injective`'s `present_corner`),
/// from either edge, under a graph separator run on along both.
///
/// Two bodies: the face outside the arc's circle (the inset corner) and
/// inside it (the rounded plate). Each as built, turned about a generic
/// axis and placed a hundred units out: a rigid move keeps the stored
/// images, so those poses vary the carriers and not how the body was
/// drawn. Red if the run is withdrawn (each then refuses `Uncertified
/// Departure plane x torus across an edge`) or is read from the arc's
/// side only (plane x cylinder).
///
/// **The plate drawn turned 30°**, built off the axes, is embedded too:
/// a strip's section arc is a rounding off a parallel there, and the
/// mint decides it a parallel (`cylinder_rim_axial`). Red if it does
/// not: the strip's corner is then read by its ruling run on past the
/// vertex, `Uncertified Departure cylinder x plane across an edge`.
///
/// **The four-arc barrel**, whose caps are bounded by arcs alone, each
/// tangent to the next: the arc and the next are read as one run through
/// the vertex (`curve_onward`). Red if a corner of two curves is read by
/// nothing (`Uncertified Departure plane x torus across an edge`).
#[test]
fn a_support_face_c1_through_a_vertex_is_embedded_at_its_tangent_joints() {
    door_reads::<f64>("the inset corner", inset_filleted(), "Embedded");
    door_reads::<f64>("the rounded plate", rounded_plate(), "Embedded");
    door_reads::<f64>(
        "the plate drawn turned",
        rounded_plate_drawn_turned(),
        "Embedded",
    );
    door_reads::<f64>("the four-arc barrel", barrel_filleted(), "Embedded");
}

/// The four-arc barrel (`band_closed_mixed_chain_shapes::barrel`) drawn
/// at `angle` in its plane, a prism of height `h` from `z0`, every edge
/// filleted at `0.05`: each cap is bounded by four arcs, each tangent to
/// the next, no line.
fn barrel_at<T: Scalar>(angle: f64, z0: f64, h: f64) -> Option<topo::AtRestBody<T>> {
    use crate::band_closed_mixed_chain_shapes::{barrel, every_edge, prism, rotated};
    let body = prism::<T>(&rotated(&barrel(), angle), z0, h);
    rounded("the four-arc barrel", &body, &every_edge(&body), 0.05)
}

/// [`barrel_at`] as the census row builds it.
fn barrel_filleted<T: Scalar>() -> Option<topo::AtRestBody<T>> {
    barrel_at(0.0, 0.0, 0.5)
}

/// **The four-arc barrel holds at both scalars in every pose**: as
/// built, turned about a generic axis, mirrored across a generic plane
/// and a hundred units off, by the finished body's own move doors; and
/// drawn off the dyadic grid, turned `0.3` in its plane, its floor at
/// `0.13`, a third taller. At `Interval` every cap asked alone against a
/// corner patch it shares an arc with is `Embedded` too. Red if a side
/// wall's window is the whole turn again: at `Interval` the body then
/// refuses on two walls across their tangent seam, one wall's cell at
/// `u = 2π` a sliver past its ruling that no heading reaches.
#[test]
fn a_four_arc_barrel_holds_at_both_scalars_in_every_pose() {
    use topo::clearance::{Embedding, embedded};
    // Every pose is asked before any is asserted, so a red run prints
    // what each reads.
    fn ask<T: Scalar + geom_core::Certifies>(
        wrong: &mut Vec<String>,
        what: &str,
        body: Option<topo::AtRestBody<T>>,
        whole: [&str; 4],
        caps_alone: bool,
    ) {
        let Some(body) = fillet_built(what, body) else {
            return;
        };
        for (pose, whole) in FOUR_POSES.into_iter().zip(whole) {
            let posed = in_named_pose(body.clone(), pose);
            let of = posed.geometric();
            let got = door_on(&of, posed.faces().map(|(k, _)| k).collect());
            println!("{what}, {pose}: {got}");
            if got != whole {
                wrong.push(format!("{what}, {pose}: {got}, not {whole}"));
            }
            if !caps_alone {
                continue;
            }
            let mut asked = 0;
            for (a, b) in touching_pairs(&posed) {
                let mut kinds = [kind(&posed, a), kind(&posed, b)];
                kinds.sort_unstable();
                if kinds != ["plane", "torus"]
                    || edges_of(&posed, a).is_disjoint(&edges_of(&posed, b))
                {
                    continue;
                }
                asked += 1;
                let budgets = Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: BUDGET,
                    max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
                };
                let verdict = embedded(&of, vec![a, b], band(), budgets).verdict;
                if !matches!(verdict, Embedding::Embedded) {
                    wrong.push(format!(
                        "{what}, {pose}: a cap against a patch across their arc: {verdict:?}"
                    ));
                }
            }
            if asked != 8 {
                wrong.push(format!(
                    "{what}, {pose}: {asked} caps against patches, not each cap's four"
                ));
            }
        }
    }
    let third = 1.0 / 3.0;
    let embedded = ["Embedded"; 4];
    let mut wrong = Vec::new();
    ask::<f64>(
        &mut wrong,
        "the barrel at f64",
        barrel_filleted(),
        embedded,
        false,
    );
    ask::<f64>(
        &mut wrong,
        "the barrel off the grid at f64",
        barrel_at(0.3, 0.13, 0.5 + third),
        embedded,
        false,
    );
    ask::<Interval>(
        &mut wrong,
        "the barrel at Interval",
        barrel_filleted(),
        embedded,
        true,
    );
    ask::<Interval>(
        &mut wrong,
        "the barrel off the grid at Interval",
        barrel_at(0.3, 0.13, 0.5 + third),
        embedded,
        true,
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The rounded octagon (`band_closed_mixed_chain_shapes::regular`, its
/// sides joined by arcs of an eighth of a turn) drawn at `angle` in its
/// plane, a prism of height `h` from `z0`, every edge filleted at `0.09`.
fn octagon_at<T: Scalar>(angle: f64, z0: f64, h: f64) -> Option<topo::AtRestBody<T>> {
    use crate::band_closed_mixed_chain_shapes::{every_edge, prism, regular, rotated};
    let body = prism::<T>(&rotated(&regular(8, 1.0, 0.2), angle), z0, h);
    rounded("the rounded octagon", &body, &every_edge(&body), 0.09)
}

/// **The rounded octagon holds at both scalars in every pose**: as
/// built, turned about a generic axis, mirrored across a generic plane
/// and a hundred units off, by the finished body's own move doors; and
/// drawn off the dyadic grid, turned `0.3` in its plane, its floor at
/// `0.13`, a third taller. Each wall cylinder's walk window is the
/// azimuth its boundary spans, so no cell runs past the ruling at the end
/// of a whole turn. Red if a wall's window is the whole turn again: at
/// `Interval` the body then refuses on a wall against its band across
/// the arc they share, the wall's cell past its ruling a sliver no
/// heading reaches.
#[test]
fn the_rounded_octagon_holds_at_both_scalars_in_every_pose() {
    fn ask<T: Scalar + geom_core::Certifies>(
        wrong: &mut Vec<String>,
        what: &str,
        body: Option<topo::AtRestBody<T>>,
    ) {
        let Some(body) = fillet_built(what, body) else {
            return;
        };
        for pose in FOUR_POSES {
            let posed = in_named_pose(body.clone(), pose);
            let got = door_on(&posed.geometric(), posed.faces().map(|(k, _)| k).collect());
            println!("{what}, {pose}: {got}");
            if got != "Embedded" {
                wrong.push(format!("{what}, {pose}: {got}"));
            }
        }
    }
    let third = 1.0 / 3.0;
    let mut wrong = Vec::new();
    ask::<f64>(&mut wrong, "the octagon at f64", octagon_at(0.0, 0.0, 0.5));
    ask::<f64>(
        &mut wrong,
        "the octagon off the grid at f64",
        octagon_at(0.3, 0.13, 0.5 + third),
    );
    ask::<Interval>(
        &mut wrong,
        "the octagon at Interval",
        octagon_at(0.0, 0.0, 0.5),
    );
    ask::<Interval>(
        &mut wrong,
        "the octagon off the grid at Interval",
        octagon_at(0.3, 0.13, 0.5 + third),
    );
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A hole a millimetre short of a fillet strip, filleted all round,
/// is embedded where it stands, on non-dyadic coordinates and turned.**
/// The plate of `band_mixed_rim_shared_supports`'s holes beside a
/// corner, its hole of radius `0.05` at `(0.849, 0.25)`: the top plane's
/// trim circle about the hole passes `1e-3` from the line the plane
/// shares with the outline's fillet cylinder, so a plane cell at that
/// line still holds the arc, while the cylinder is presented. The plane
/// is then either unpresented (`Local`) or read by the arc with the
/// shared line beside it, which names no zero and so is parted by no
/// separator. Red if the walk halves the cylinder as often as the plane
/// in either case: the plane then reaches the depth floor holding the
/// arc, and the pair refuses on the plane against the cylinder.
///
/// Held at both scalars in the four rigid poses and mirrored across a
/// generic plane, its rows completed.
#[test]
fn a_hole_a_millimetre_from_a_fillet_strip_is_embedded_in_every_pose() {
    use crate::band_closed_mixed_chain_shapes::{every_edge, holed_plate};
    use geom_core::{Affine3, Vec3};
    fn row<T: Scalar + geom_core::Certifies>(wrong: &mut Vec<String>, scalar: &str) {
        let (_, plate) = holed_plate::<T>((0.849, 0.25), 0.05);
        let what = format!("the plate holed at 0.849 at {scalar}");
        let Some(body) = rounded(&what, &plate, &every_edge(&plate), 0.05) else {
            return;
        };
        let turned = moved(&body, &generic_turn());
        let out = moved(&turned, &Affine3::translation(Vec3::new(100.0, 0.0, 0.0)));
        let off = moved(
            &body,
            &Affine3::translation(Vec3::new(0.1, 1.0 / 3.0, 1.0 / 7.0)),
        );
        for (pose, posed) in [
            ("as built", body.clone().into_body()),
            ("non-dyadic", off.into_body()),
            ("turned", turned.into_body()),
            ("turned and 100 out", out.into_body()),
            ("mirrored", mirrored_generically(&body)),
        ] {
            let report = embedding(&posed);
            println!("[split-arm] {what}, {pose}: {report:?}");
            if !matches!(report.verdict, topo::clearance::Embedding::Embedded) {
                wrong.push(format!("{what}, {pose}: {report:?}"));
            }
        }
    }
    let mut wrong = Vec::new();
    row::<f64>(&mut wrong, "f64");
    row::<Interval>(&mut wrong, "Interval");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The edges of `f`'s loops.
fn edges_of<T: Real>(body: &Body<T>, f: FaceKey) -> BTreeSet<topo::EdgeKey> {
    body.face(f)
        .unwrap()
        .loops()
        .map(|(lk, _, _)| lk)
        .flat_map(|l| match body.get_loop(l).unwrap().boundary {
            LoopBoundary::Empty { .. } => Vec::new(),
            LoopBoundary::Cycle { first } => body
                .loop_cycle(first)
                .unwrap()
                .into_iter()
                .map(|he| body.get_half_edge(he).unwrap().edge)
                .collect(),
        })
        .collect()
}

/// **The same bodies at `Interval`**, the scalar the shell gate and the
/// document door ask at, as built: every support plane asked alone
/// against a corner patch it shares an arc with is `Embedded`, the
/// inset corner's patches across their arcs and the rounded plate's,
/// tangent along theirs. Each patch's window is its own chart
/// rectangle, so no cell past the patch's end reaches the plane at the
/// tangent arc. Red if a patch's window is the whole tube again: the
/// rounded plate's pairs then refuse `Uncertified` on the departure arm
/// at the arc
/// (`work/embedsmooth/the-filleted-drum-at-interval-refuses-on-a-straddling-rate-at-its-tangent-seam.md`).
///
/// Both bodies are `Embedded` whole, their `f64` verdict. The rounded
/// plate's wall planes meet its fillet cylinders tangentially along
/// rulings at dyadic fractions of the cylinders' turn, where the cell
/// just past a ruling holds the cylinder as the ruling's enclosure
/// alone: red if that rectangle's heading is read toward its middle,
/// which lies on the ruling (the plate then runs out of pairs at a wall
/// plane against a fillet cylinder). The inset corner: since GERM U4c (the planar lane reads `cross`) its
/// fillet's six crossing vertices are built at enclosures inside the ones
/// they had (`z` at `[0.1, 0.1]` where it was
/// `[0.09999999999999976, 0.10000000000000026]`), with the same topology,
/// and the pair it refused on before (`Uncertified { Departure }`, a
/// cylinder against a plane across an edge) then departs.
#[test]
fn a_support_face_c1_through_a_vertex_at_interval() {
    use topo::clearance::{Embedding, embedded};
    for (what, body) in [
        ("the inset corner", inset_filleted::<Interval>()),
        ("the rounded plate", rounded_plate::<Interval>()),
    ] {
        let Some(body) = fillet_built(what, body) else {
            continue;
        };
        let mut asked = 0;
        for (a, b) in touching_pairs(&body) {
            let mut kinds = [kind(&body, a), kind(&body, b)];
            kinds.sort_unstable();
            if kinds != ["plane", "torus"] || edges_of(&body, a).is_disjoint(&edges_of(&body, b)) {
                continue;
            }
            asked += 1;
            let verdict = embedded(
                &geometric(&body),
                vec![a, b],
                band(),
                Budgets {
                    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                    max_cell_pairs: BUDGET,
                    max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
                },
            )
            .verdict;
            assert!(
                matches!(verdict, Embedding::Embedded),
                "{what} at Interval: a plane against a patch across their arc: {verdict:?}"
            );
        }
        assert!(
            asked > 0,
            "{what} at Interval: no plane shares an arc with a patch"
        );
        let whole = door_class::<Interval>(&body);
        println!("[tangent] {what} at Interval: {asked} pairs; whole: {whole}");
        assert_eq!(
            whole, "Embedded",
            "{what} at Interval, whole: its f64 verdict"
        );
    }
}

/// **One plate in every rigid pose.** A rounded plate of four different
/// corner radii (so its mirror image is not itself), every edge
/// filleted, at `f64`: as built, turned about a generic axis, a hundred
/// units out and 990 units out on each axis (the session box's wall is
/// at 1000; at ε = 1e-12 that move does not finish, at
/// `shared_row_touch`, and only that refusal is passed over), and
/// mirrored across `x = 0` and across a generic plane, its rows
/// completed: all `Embedded`.
///
/// The mirrors are red where a shared row's image on a wall keeps the
/// mirror's restatement of it: its azimuth negated stands the row a
/// whole period off the image the mint places, and tier 3 refuses the
/// edge at `FidelityU`.
#[test]
fn one_uneven_plate_is_embedded_in_every_rigid_pose_and_its_axis_mirror() {
    use crate::band_closed_mixed_chain_shapes::{every_edge, prism, rect};
    use geom_core::{Affine3, Vec3};
    let body = prism::<f64>(&rect(1.0, 0.6, [0.3, 0.26, 0.34, 0.28]), 0.0, 0.5);
    let body = rounded("the uneven plate", &body, &every_edge(&body), 0.1).expect("f64 fillets");
    assert_eq!(door_class::<f64>(&body), "Embedded", "as built");
    for (pose, m) in poses() {
        assert_eq!(door_class::<f64>(&moved(&body, &m)), "Embedded", "{pose}");
    }
    // 990 units out. At ε = 1e-12 the moved plate is not a finished body:
    // four edges' `shared_row_touch` reads 1.4e-12, inside the band
    // (`work/band/a-filleted-plate-moved-990-units-out-does-not-finish-at-f64-at-the-tightest-eps.md`),
    // the finish's and not this row's. Only that refusal, at that ε, is
    // said aloud and passed over: every finding an edge's certification
    // naming `shared_row_touch` and nothing else. Any other refusal, or
    // that one at another ε, fails the row.
    let wall = Affine3::translation(Vec3::new(990.0, -990.0, 990.0));
    let rigid = geom_core::test_support::rigid(&wall, tol());
    let out = topo::transform_rigid(&body, &rigid).expect("the plate moves");
    match <f64 as topo::AtRestPolicy>::finish(topo::Built::of(out), tol()) {
        Ok(out) => assert_eq!(
            door_class::<f64>(&out),
            "Embedded",
            "990 units out on each axis"
        ),
        Err(e)
            if tol().eps() == test_utils::least_eps()
                && !e.as_slice().is_empty()
                && e.as_slice().iter().all(|f| {
                    let read = format!("{f:?}");
                    let named: Vec<&str> = read
                        .split("predicate: Some(\"")
                        .skip(1)
                        .filter_map(|r| r.split('"').next())
                        .collect();
                    matches!(f, topo::ValidationError::EdgeCertification { .. })
                        && !named.is_empty()
                        && named.iter().all(|p| *p == "shared_row_touch")
                }) =>
        {
            println!(
                "[tangent] SKIPPED at ε 1e-12: the uneven plate 990 units out does not finish: {e:?}"
            );
        }
        Err(e) => panic!("the uneven plate 990 units out does not finish: {e:?}"),
    }
    for (what, point, n) in [
        (
            "x = 0",
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        (
            "a generic plane",
            Point3::new(0.2, -0.1, 0.3),
            Vec3::new(0.3, -0.5, 0.81),
        ),
    ] {
        let reflection = topo::Reflection::across(point, n, tol()).expect("a plane");
        let mirrored = topo::test_support::completed(
            topo::mirror_body(&body, &reflection, tol()).expect("mirrors"),
            tol(),
        )
        .expect("the mirror image's rows complete");
        assert_eq!(
            door_class::<f64>(&mirrored),
            "Embedded",
            "mirrored across {what}"
        );
    }
}

/// **A copy pushed through a tangent joint crosses**: the inset corner
/// filleted, and a copy of it moved `0.02` along `(1, 1, 0)`, grafted in
/// as a solid of its own. The copy's support plane is the body's own, so
/// its corner patch passes through the body's plate top beside the
/// joint. Faces of two solids share nothing in M, so the crossing is
/// decided by distance: the row pins that reading the joint as one run
/// leaves a crossing beside it to be found. A fold through the joint's
/// own cell is `injective`'s `a_fold_through_a_tangent_joint_is_not_certified`.
#[test]
fn a_copy_pushed_through_a_tangent_joint_crosses() {
    fn folded<T: Scalar>() -> Option<Body<T>> {
        use geom_core::{Affine3, Vec3};
        let body = inset_filleted::<T>()?;
        let over = Affine3::translation(Vec3::new(0.02, 0.02, 0.0));
        let copy = moved(&body, &over);
        let mut folded = body.into_body();
        topo::graft_disjoint(&mut folded, &copy).expect("the copy grafts");
        Some(folded)
    }
    assert_eq!(
        door_class::<f64>(&folded().expect("f64 fillets")),
        "Crosses",
        "the two copies cross"
    );
    if let Some(twin) = folded::<Interval>() {
        assert_eq!(door_class::<Interval>(&twin), "Crosses", "at Interval");
    }
}

/// The frames an apex row is read in: the plain one, a rigid turn about
/// a generic axis, and the plain one moved a hundred units off the
/// origin.
fn apex_frames() -> [(&'static str, SketchPlane<f64>); 3] {
    use geom_core::{Affine3, Mat3, Vec3};
    let a = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14f64.sqrt());
    let (c, s) = (0.7f64.cos(), 0.7f64.sin());
    let col = |e: Vec3<f64>| e * c + a.cross(e) * s + a * (a.dot(e) * (1.0 - c));
    let turn = Mat3::from_cols(
        col(Vec3::new(1.0, 0.0, 0.0)),
        col(Vec3::new(0.0, 1.0, 0.0)),
        col(Vec3::new(0.0, 0.0, 1.0)),
    );
    let frame = |m: Mat3<f64>, d: Vec3<f64>| {
        SketchPlane::from_frame(geom_core::test_support::rigid(
            &Affine3::from_parts(m, d),
            tol(),
        ))
    };
    [
        ("plain", SketchPlane::xy()),
        ("turned", frame(turn, Vec3::new(0.0, 0.0, 0.0))),
        (
            "moved",
            frame(Mat3::identity(), Vec3::new(64.0, -57.0, 52.0)),
        ),
    ]
}

/// Whether a revolve refused at the certification limit a wedge reaches
/// at ε = 1e-12 with coordinates of a hundred and more: the analytic
/// rung 3's kernel limit on its cone or its limb 2 undecided there (the
/// `−θ` wedge a hundred times the size, at `Interval`), the mapped source's check
/// escalating, or a pcurve's envelope escalating, in one term or, each
/// term within ε, in their sum
/// (`work/select/an-interval-revolve-of-a-cone-wedge-a-thousand-units-out-refuses-its-cones-rung-3-at-1e-12.md`).
/// Any other refusal is not.
fn at_the_build_limit(e: &sweep::RevolveError) -> bool {
    use geom_brep::{
        AnalyticRung3Refusal, CertCheck, CertifyError, PcurveCertifyError, PcurveCheck,
    };
    match e {
        sweep::RevolveError::Op {
            source: topo::EulerOpError::DescriptionUncertified { error, .. },
        } => matches!(
            error,
            CertifyError::AnalyticRung3(
                AnalyticRung3Refusal::KernelLimit { .. } | AnalyticRung3Refusal::Stalled { .. }
            ) | CertifyError::Escalated {
                check: CertCheck::MappedSource,
                ..
            }
        ),
        // The leaf's completion refuses a row whose envelope term
        // escalates, beside the verdict's findings.
        sweep::RevolveError::NotFinished { findings } => findings.as_slice().iter().any(|f| {
            matches!(
                f,
                topo::ValidationError::Pcurve {
                    finding: topo::PcurveMintError::Certify {
                        error: PcurveCertifyError::Escalated {
                            check: PcurveCheck::EnvelopeTerm(_) | PcurveCheck::Envelope,
                            ..
                        },
                        ..
                    },
                }
            )
        }),
        _ => false,
    }
}

/// **A cone wedge past a half turn is embedded at its apex**: a
/// triangle with a leg on the axis, revolved by `θ` about `y`. Each
/// wedge plane holds the axis, so its carrier holds a second ruling of
/// the cone through the apex, half a turn from the one it shares, and
/// past a half turn that ruling is on the cone face: no plane through
/// the shared ruling parts the cone's cells about it from the wedge
/// plane's at the apex. A plane through the apex does, each face read
/// against the apex alone. `Embedded` at both scalars: the unit
/// triangle in each of [`apex_frames`] and a thousand units off the
/// origin, and a triangle a hundred times the size, a needle and a flat
/// one in the plain frame; and the same poses revolved by `−θ`.
/// Red while the departure arm reads no plane but those through the
/// shared ruling. Off the plain frame the `−θ` poses are red, too, where
/// the shared ruling's image stops a rounding of its stored end short of
/// the apex and is not run on to the apex's collapsed side
/// (`ends_on_collapse`): the cone is then not presented at the apex and
/// no plane is tried. The `−5.5` wedge in the turned frame is red, out
/// of depth between its start plane and its cone, where its faces'
/// windows are read off their boundaries' world boxes.
#[test]
fn a_cone_wedge_past_a_half_turn_is_embedded_at_its_apex() {
    use geom_core::{Affine3, Mat3, Vec3};
    use topo::clearance::Embedding;
    fn wedge<T: Scalar>(
        place: &SketchPlane<f64>,
        legs: (f64, f64),
        theta: f64,
    ) -> Result<Body<T>, sweep::RevolveError> {
        let (r, h) = legs;
        let profile = Profile::new(
            plane_at::<T>(place),
            lifted(&[ProfileLoop::polygon(
                [(0.0, 0.0), (r, 0.0), (0.0, h)].map(|(x, y)| Point2::new(x, y)),
            )]),
        )
        .validate(tol())
        .unwrap();
        revolve(
            &profile,
            axis_y(),
            Revolution::Partial(T::from_f64(theta)),
            tol(),
        )
        .map(|b| b.body.into_body())
    }
    let far = SketchPlane::from_frame(geom_core::test_support::rigid(
        &Affine3::from_parts(Mat3::identity(), Vec3::new(640.0, -570.0, 520.0)),
        tol(),
    ));
    let mut poses: Vec<(&str, SketchPlane<f64>, (f64, f64))> = apex_frames()
        .into_iter()
        .map(|(name, place)| (name, place, (1.0, 1.0)))
        .collect();
    poses.extend([
        ("moved a thousand", far, (1.0, 1.0)),
        ("a hundred times", SketchPlane::xy(), (100.0, 100.0)),
        ("a needle", SketchPlane::xy(), (0.05, 1.0)),
        ("flat", SketchPlane::xy(), (1.0, 0.05)),
    ]);
    for theta in [1.5 * core::f64::consts::PI + 0.01, 5.5] {
        for turn in [theta, -theta] {
            for (name, place, legs) in &poses {
                let what = format!("the {turn} wedge, {name}");
                // At ε = 1e-12 the two poses at coordinates of a hundred and
                // more refuse their certification at the build:
                // work/select/an-interval-revolve-of-a-cone-wedge-a-thousand-units-out-refuses-its-cones-rung-3-at-1e-12.md.
                let built = |r: Result<topo::clearance::EmbeddingReport, sweep::RevolveError>,
                             scalar: &str| match r {
                    Ok(report) => Some(report),
                    Err(e)
                        if matches!(*name, "moved a thousand" | "a hundred times")
                            && tol().eps() < 1e-11
                            && at_the_build_limit(&e) =>
                    {
                        println!(
                            "SKIPPED (ε = {:e}): {what} at {scalar} does not build: {e}",
                            tol().eps()
                        );
                        None
                    }
                    Err(e) => panic!("{what} builds at {scalar}: {e}"),
                };
                let float = built(
                    wedge::<f64>(place, *legs, turn)
                        .map(|b| door(&b, DEFAULT_MAX_CELL_DEPTH, BUDGET)),
                    "f64",
                );
                let twin = built(
                    wedge::<Interval>(place, *legs, turn)
                        .map(|b| door(&b, DEFAULT_MAX_CELL_DEPTH, BUDGET)),
                    "Interval",
                );
                println!(
                    "[apex wedge] {what}: f64 {:?} | Interval {:?}",
                    float.as_ref().map(|t| (&t.verdict, t.receipt)),
                    twin.as_ref().map(|t| (&t.verdict, t.receipt))
                );
                for (scalar, report) in [("f64", float.as_ref()), ("Interval", twin.as_ref())]
                    .into_iter()
                    .filter_map(|(scalar, r)| r.map(|r| (scalar, r)))
                {
                    assert_eq!(
                        report.verdict,
                        Embedding::Embedded,
                        "{what} at {scalar} is embedded"
                    );
                }
            }
        }
    }
}

/// A whole cone of base radius `r` and height `h`, its apex up at
/// `(0, h, 0)`, cut through the apex by the plane turned `delta` past the
/// one tangent to it along the ruling at azimuth `psi`: the plane meets
/// the wall on two rulings about that one, a sliver `2·√(2δ/(sin 2α))`
/// wide in azimuth for a small `delta` (`α` the half-angle), and `above`
/// is the side holding the sliver.
fn cut_past_a_graze(r: f64, h: f64, delta: f64, psi: f64, above: bool) -> SplitCone {
    let graze = core::f64::consts::FRAC_PI_2 - (r / h).atan();
    ((r, 0.0, h), (h, graze + delta, psi), above)
}

/// Whether `refused` is the split's refusal to read the apex sector's
/// window: `SliverSector` escalated at `topo::ApexSectorRead::Window`, which every
/// cut through the apex at `Interval` meets
/// (`work/embedcone/an-interval-cut-through-a-cones-apex-refuses-its-sector-window.md`).
fn the_apex_window(refused: &SplitConeRefusal) -> bool {
    use topo::splitting::{SectorReading, SplitError, SplitReduceError};
    matches!(
        refused,
        SplitConeRefusal::Split(SplitError::Reduce(SplitReduceError::SliverSector {
            reading: SectorReading::Escalated(geom_core::Indeterminate {
                predicate: Some(read),
                ..
            }),
            ..
        })) if *read == topo::ApexSectorRead::Window.erased())
}

/// **A cone cut through its apex past a graze is embedded where its
/// plane holds both rulings**: [`cut_past_a_graze`] on the unit 45° cone
/// and on one off the dyadic grid, two thousandths past the graze (the
/// sliver about `0.18` wide in azimuth) and a twentieth (about `0.9`),
/// each side, in every [`SplitPose`]. Each side's plane face holds both
/// rulings and the apex, and the cone's cells at and short of the apex
/// are signed off it by the plane's carrier, the rate at which each
/// ruling leaves it read in its centred form (`n·Φ_v` is the small
/// difference of the ruling's axial and radial parts, which a box's
/// enclosure reads apart: `rate_on` in `topo::injective`).
///
/// Red, `Uncertified` on the departure arm, where that rate is read off
/// the box alone: the sliver two thousandths past the graze, turned and
/// mirrored.
/// At `Interval` the split refuses to read the apex sector's window
/// ([`the_apex_window`]) before any body is built, and the row holds
/// that refusal on every leg: an `Interval` twin that builds is red here
/// until it is pinned. [`a_cone_cut_a_thousandth_past_a_graze_is_embedded_in_every_pose`]
/// pins the thousandth.
#[test]
fn a_cone_cut_through_its_apex_past_a_graze_is_embedded_where_its_plane_holds_both_rulings() {
    use topo::clearance::Embedding;
    let mut failed = Vec::new();
    for ((r, h), grid) in [((1.0, 1.0), "on the grid"), ((0.7, 0.9), "off the grid")] {
        for delta in [2e-3, 0.05] {
            for above in [true, false] {
                let cut = cut_past_a_graze(r, h, delta, 0.7, above);
                for pose in SLIVER_POSES {
                    let what = format!(
                        "the cone {grid} cut {delta} past a graze, {} side, {pose:?}",
                        if above { "the sliver's" } else { "the other" }
                    );
                    let float = try_split_cone::<f64>(cut, pose)
                        .map(|b| door(&b, DEFAULT_MAX_CELL_DEPTH, BUDGET));
                    let twin = try_split_cone::<Interval>(cut, pose)
                        .map(|b| door(&b, DEFAULT_MAX_CELL_DEPTH, BUDGET));
                    println!(
                        "[apex planes] {what}: f64 {:?} | Interval {:?}",
                        float.as_ref().map(|t| (&t.verdict, t.receipt)),
                        twin.as_ref().map(|t| (&t.verdict, t.receipt))
                    );
                    if !matches!(&float, Ok(t) if t.verdict == Embedding::Embedded) {
                        failed.push(format!("{what} at f64: {:?}", float.map(|t| t.verdict)));
                    }
                    match twin {
                        Err(e) if the_apex_window(&e) => {}
                        twin => failed
                            .push(format!("{what} at Interval: {:?}", twin.map(|t| t.verdict))),
                    }
                }
            }
        }
    }
    assert!(failed.is_empty(), "every side is embedded: {failed:#?}");
}

/// **A cone cut a thousandth past a graze is embedded in every pose**:
/// [`cut_past_a_graze`]'s sliver side on the unit 45° cone and the one
/// off the grid, `δ = 10⁻³` (the sliver about `0.09` wide in azimuth), at
/// f64, `Embedded` in every [`SLIVER_POSES`] pose. Its cone face and its
/// plane face share a ruling that runs to the apex, and the cone's cells
/// beside that ruling are still about `0.05` wide across it at the
/// walk's depth. Each cell's support is read off its carrier's cover in
/// the carrier's frame (`topo::clearance`'s `Hull::Chart`), which parts
/// those cells from the plane's; red, `Uncertified` on the departure arm
/// at that edge in every pose but the mirror, where it is read off the
/// partials enclosed in the world's axes. At `Interval` the split refuses
/// ([`the_apex_window`]).
#[test]
fn a_cone_cut_a_thousandth_past_a_graze_is_embedded_in_every_pose() {
    use topo::clearance::Embedding;
    let mut failed = Vec::new();
    for ((r, h), grid) in [((1.0, 1.0), "on the grid"), ((0.7, 0.9), "off the grid")] {
        let cut = cut_past_a_graze(r, h, 1e-3, 0.7, true);
        for pose in SLIVER_POSES {
            let what = format!("the cone {grid} cut a thousandth past a graze, {pose:?}");
            let float = split_cone::<f64>(cut, pose);
            let verdict = door(&float, DEFAULT_MAX_CELL_DEPTH, BUDGET).verdict;
            println!("[apex planes] {what}: {verdict:?}");
            if verdict != Embedding::Embedded {
                failed.push(format!("{what}: {verdict:?}"));
            }
            if !try_split_cone::<Interval>(cut, pose).is_err_and(|e| the_apex_window(&e)) {
                failed.push(format!(
                    "{what}: the Interval twin is not refused at the apex window"
                ));
            }
        }
    }
    assert!(failed.is_empty(), "each pose reads as pinned: {failed:#?}");
}

/// **A cone cut a millionth past a graze, and a hundred-thousandth past
/// one, is embedded in every pose**: [`cut_past_a_graze`]'s sliver side
/// on the unit 45° cone and the one off the grid, at f64, in every
/// [`SLIVER_POSES`] pose. The sliver is about `0.003` wide in azimuth at
/// `δ = 10⁻⁶` and `0.009` at `10⁻⁵`, so the cone's cells hold both of the
/// plane's rulings as opposite sides, which no presentation reads
/// (`topo::injective`'s `zero_of`); the reading names the axis between
/// them, and the walk halves that axis (`topo::clearance`'s `split_by`).
/// The body is valid: it is a solid cone met with a half-space, two
/// convex sets, so it is convex and meets itself nowhere; at `10⁻⁶` its
/// thinnest, at the middle of the plane's chord, is `10⁻⁶` deep, a
/// hundred bands at the default ε. What certifies it is the walk's cell
/// certificate (at `10⁻⁶`, 272 to 387 splits, 70 to 120 cells certified
/// and 3 pairs by kind, by pose), once no run gates a cell's certificate;
/// where a run gated it, the pair beside the apex that no halving signs
/// spent the whole pair budget (65,530 splits) and refused
/// `Budget(Pairs)` between the cone and the plane
/// (`work/embedcone/a-pair-no-halving-can-sign-is-typed-stuck-before-the-pair-budget.md`).
/// Measured at the default ε. At `Interval` the split refuses
/// ([`the_apex_window`]). Red if an exit moves: re-pin it.
#[test]
fn a_cone_cut_a_millionth_and_a_hundred_thousandth_past_a_graze_is_embedded() {
    use topo::clearance::Embedding;
    let mut failed = Vec::new();
    for ((r, h), grid) in [((1.0, 1.0), "on the grid"), ((0.7, 0.9), "off the grid")] {
        for delta in [1e-6, 1e-5] {
            let cut = cut_past_a_graze(r, h, delta, 0.7, true);
            for pose in SLIVER_POSES {
                let what = format!("the cone {grid} cut {delta:e} past a graze, {pose:?}");
                let float = split_cone::<f64>(cut, pose);
                let report = door(&float, DEFAULT_MAX_CELL_DEPTH, BUDGET);
                println!(
                    "[apex planes] {what}: {:?} {:?}",
                    report.verdict, report.receipt
                );
                if report.verdict != Embedding::Embedded {
                    failed.push(format!("{what}: {:?} {:?}", report.verdict, report.receipt));
                }
                if !try_split_cone::<Interval>(cut, pose).is_err_and(|e| the_apex_window(&e)) {
                    failed.push(format!(
                        "{what}: the Interval twin is not refused at the apex window"
                    ));
                }
            }
        }
    }
    assert!(failed.is_empty(), "each pose reads as pinned: {failed:#?}");
}

/// The cone of half-angle `alpha` (degrees), height 1, apex at
/// `(0, 1, 0)`, and the box `bx` turned a quarter turn about the cone's
/// axis: `a_cone_apex_on_an_edge`'s fixture at the turn its census rows
/// refused at, each op of the two at `T` that does.
fn a_cone_and_a_box_across_its_apex<T: Scalar>(
    alpha: f64,
    bx: ((f64, f64), (f64, f64), (f64, f64)),
) -> Vec<(
    &'static str,
    Result<topo::AtRestBody<T>, topo::BooleanError>,
)> {
    use geom_core::{Affine3, Vec3};
    use sweep::test_support::finished;
    use topo::BooleanResult;
    let r = alpha.to_radians().tan();
    let p = |x: f64, y: f64| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero());
    let cone = finished(
        "the cone",
        revolved_about_y_at::<T>(
            vec![p(0.0, 0.0), p(r, 0.0), p(0.0, 1.0)],
            Revolution::Full,
            tol(),
        ),
        tol(),
    );
    let quarter = Affine3::rotation_about_axis(
        Point3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        core::f64::consts::FRAC_PI_2,
    );
    let brick = finished(
        "the box",
        topo::transform_rigid(
            &topo::test_support::brick::<T>(bx.0, bx.1, bx.2, tol()),
            &geom_core::test_support::rigid(&quarter.map(T::from_f64), tol()),
        )
        .expect("the box turns"),
        tol(),
    );
    [
        ("cone ∪ box", topo::union(&cone, &brick, tol())),
        ("box ∪ cone", topo::union(&brick, &cone, tol())),
        ("cone ∖ box", topo::subtract(&cone, &brick, tol())),
    ]
    .into_iter()
    .map(|(op, result)| {
        (
            op,
            result.map(|r| match r {
                BooleanResult::Body(b) => b.body,
                BooleanResult::Empty => panic!("{op} is not empty"),
            }),
        )
    })
    .collect()
}

/// **A cone's top against a box whose edge crosses its apex is embedded
/// in every pose**: [`a_cone_and_a_box_across_its_apex`] at 45° and 80°,
/// the box's top holding the apex and its side the axis, each op asked
/// as built, turned about a generic axis, a hundred units out, mirrored
/// and off the dyadic grid, at f64. The box's planes meet the cone face
/// on the rulings through the apex, and the cone's cells beside those
/// rulings are halved across them past forty halvings of the pair: the
/// walk's depth floor is each cell's own (`topo::clearance`'s
/// `at_depth_budget`). Red, `Uncertified` on the departure arm at a
/// cone–plane edge, where one forty-deep count is shared by both cells
/// of a pair. At `Interval` the op refuses to read the apex sector's
/// window (`topo::ApexSectorRead::Window`, as the slivers' split does,
/// [`the_apex_window`]); red the day it builds, until that leg is asked.
///
/// Under an ε of `1e-9` every `f64` leg refuses instead, `Uncertified`
/// on the departure arm across an edge between the cone face and a box
/// plane: the cone's cells beside the ruling reach the floor (measured
/// at `1e-12`; at `1e-6` every leg is `Embedded`). Pinned so, and red
/// where one is read otherwise.
#[test]
fn a_cone_top_against_a_box_edge_across_its_apex_is_embedded_in_every_pose() {
    use geom_core::{Affine3, Vec3};
    use topo::FinishedBody;
    use topo::clearance::Embedding;
    let boxes = [
        (45.0, ((0.0, 2.0), (0.55, 1.0), (-2.0, 2.3))),
        (80.0, ((0.0, 3.0), (0.55, 1.0), (-3.0, 3.3))),
    ];
    let mut failed = Vec::new();
    for (alpha, bx) in boxes {
        for (op, body) in a_cone_and_a_box_across_its_apex::<f64>(alpha, bx) {
            let body = body.unwrap_or_else(|e| panic!("the {alpha}° cone, {op}, builds: {e:?}"));
            let off_grid = FinishedBody::moved(
                &body,
                &geom_core::test_support::rigid(
                    &Affine3::translation(Vec3::new(1.0 / 3.0, -1.0 / 7.0, 1.0 / 11.0)),
                    tol(),
                ),
                tol(),
            )
            .expect("a move off the grid keeps it finished");
            for (pose, posed) in FOUR_POSES
                .into_iter()
                .map(|pose| (pose, in_named_pose(body.clone(), pose)))
                .chain([("off the dyadic grid", off_grid)])
            {
                let report = topo::clearance::embedded(
                    &posed.geometric(),
                    posed.faces().map(|(k, _)| k).collect(),
                    band(),
                    Budgets {
                        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                        max_cell_pairs: BUDGET,
                        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
                    },
                );
                let what = format!("the {alpha}° cone, {op}, {pose}");
                println!("{what}: {:?} {:?}", report.verdict, report.receipt);
                let read = if tol().eps() < 1e-9 {
                    matches!(
                        report.verdict,
                        Embedding::Refused(EngineRefusal::Uncertified {
                            a,
                            b,
                            shared: SharedCell::Edge(_),
                            arm: CertificateArm::Departure,
                            ..
                        }) if {
                            let kinds = [a, b].map(|f| posed.face_surface(f).unwrap().clone());
                            kinds.iter().any(|s| matches!(s, Surface::Cone { .. }))
                                && kinds.iter().any(|s| matches!(s, Surface::Plane { .. }))
                        }
                    )
                } else {
                    report.verdict == Embedding::Embedded
                };
                if !read {
                    failed.push(format!("{what}: {:?}", report.verdict));
                }
            }
        }
        for (op, twin) in a_cone_and_a_box_across_its_apex::<Interval>(alpha, bx) {
            let at_the_apex_window = matches!(
                twin.as_ref().err().and_then(topo::BooleanError::escalated),
                Some((_, diag)) if diag.predicate == Some(topo::ApexSectorRead::Window.erased())
            );
            if !at_the_apex_window {
                failed.push(format!(
                    "the {alpha}° cone, {op}, at Interval: {:?}",
                    twin.map(|_| "builds")
                ));
            }
        }
    }
    assert!(failed.is_empty(), "every op in every pose: {failed:#?}");
}

/// **Two slivers cut through a cone's apex through one another cross**:
/// the sliver of [`a_cone_cut_through_its_apex_past_a_graze_is_embedded_where_its_plane_holds_both_rulings`]
/// two thousandths past the graze, and a copy of it turned `0.3` about the
/// ruling the plane grazed, grafted in as a second shell. The copy is
/// turned about a line through the apex, so the two apexes are one
/// point: the verdict door reads that coincidence as the crossing at the
/// walk's root, before any cell is signed. The row guards that two
/// shells meeting at a cone's apex are never read embedded; it does not
/// reach the centred rate (`topo::injective::rates_on`). Neither did any
/// of twenty grafted pairs turned and shifted about the apex, whose faces
/// share no cell and are parted by distance alone. A flap hung from the
/// apex on the cut plane does reach it (10 to 91 evaluations, 5 to 114
/// splits before its witness), but is not decided by it: every wrong
/// form reads the same crossing (PR 8840's fix pass, hosted runs
/// `48488025777` and `48486800627`). `rates_on_rows` guards the form,
/// with the cells beside the apex that hold the plane's crossing. At
/// f64; at `Interval` the sliver is not cut
/// ([`the_apex_window`]). Red if it reads anything but the crossing.
#[test]
fn two_slivers_cut_through_a_cones_apex_through_one_another_cross() {
    use geom_core::{Affine3, Vec3};
    use topo::clearance::Embedding;
    let (alpha, psi) = (core::f64::consts::FRAC_PI_4, 0.7);
    let cut = cut_past_a_graze(1.0, 1.0, 2e-3, psi, true);
    assert!(
        try_split_cone::<Interval>(cut, SplitPose::AsBuilt).is_err_and(|e| the_apex_window(&e)),
        "the sliver is not cut at Interval"
    );
    let mut folded = split_cone::<f64>(cut, SplitPose::AsBuilt);
    let ruling = Vec3::new(
        alpha.sin() * psi.cos(),
        -alpha.cos(),
        alpha.sin() * psi.sin(),
    );
    let turn = Affine3::rotation_about_axis(Point3::new(0.0, 1.0, 0.0), ruling, 0.3);
    let rigid = geom_core::test_support::rigid(&turn, tol());
    let copy = topo::transform_rigid(&folded, &rigid).expect("the copy is turned");
    topo::graft_disjoint(&mut folded, &copy).expect("the copy grafts");
    let report = door(&folded, DEFAULT_MAX_CELL_DEPTH, BUDGET);
    println!("[apex planes] two slivers through one another: {report:?}");
    assert!(
        matches!(report.verdict, Embedding::Crosses(_)),
        "the two slivers cross: {report:?}"
    );
}

// ------------------------------- the ask ends at its first finding

/// **A plate whose void touches its top**: the box `(0, 3) × (0, 2) ×
/// (0, 1)` less a pyramid hanging from `(1.5, 1, 1)`, a point of the
/// top's interior. The void's apex and the top are one point of space
/// and two of the boundary, so the body is not embedded; its faces are
/// all planes.
fn void_touching_plate<T: Scalar>() -> topo::AtRestBody<T> {
    void_touching_plate_at([0.0; 3], false, 0)
}

/// [`void_touching_plate`] built `o` off the origin, mirrored in `x`
/// where `mirror` (built so, not moved), its void's base listed from
/// its vertex `from`.
///
/// `topo`'s `held::tests::wall_at` copies a wall of this void (its
/// base's last two corners and its apex); a move here is owed there.
fn void_touching_plate_at<T: Scalar>(
    o: [f64; 3],
    mirror: bool,
    from: usize,
) -> topo::AtRestBody<T> {
    use sweep::test_support::{brick, finished};
    use topo::test_support::meeting::{Pose, posed_pyramid_at};
    let plate = finished(
        "the plate",
        brick::<T>(
            (o[0], 3.0 + o[0]),
            (o[1], 2.0 + o[1]),
            (o[2], 1.0 + o[2]),
            tol(),
        ),
        tol(),
    );
    let x = |x: f64| if mirror { 3.0 - x } else { x };
    let mut base: Vec<[f64; 3]> = [[1.2, 0.8, 0.5], [1.9, 0.9, 0.5], [1.4, 1.3, 0.5]]
        .iter()
        .map(|p| [x(p[0]) + o[0], p[1] + o[1], p[2] + o[2]])
        .collect();
    if mirror {
        base.reverse();
    }
    base.rotate_left(from);
    let void = posed_pyramid_at::<T>(
        &base,
        [x(1.5) + o[0], 1.0 + o[1], 1.0 + o[2]],
        &Pose::rest(),
        tol(),
    );
    built(topo::subtract(&plate, &void, tol()))
}

/// The verdict door over every face of `body`.
fn door<T: Scalar + geom_core::Certifies>(
    body: &Body<T>,
    max_cell_depth: u32,
    max_cell_pairs: usize,
) -> topo::clearance::EmbeddingReport {
    let report = topo::clearance::embedded(
        &geometric(body),
        body.faces().map(|(k, _)| k).collect(),
        band(),
        Budgets {
            max_cell_depth,
            max_cell_pairs,
            max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
        },
    );
    assert!(
        report.receipt.holds(),
        "the receipt adds up: {:?}",
        report.receipt
    );
    report
}

/// **Whether a body passes is the shape's; which finding a body that
/// does not pass is told is the walk's.** The plate whose void touches
/// its top, placed many ways: set off the origin, mirrored, its void's
/// base listed from each vertex, its faces asked in their order and
/// reversed, and turned about four axes. No placement reads `Embedded`:
/// every one is told the crossing, at each scalar and every ε. While the
/// walk's depth floor was one count per pair some were told a refusal
/// met before it, the level a pair was refused at moving with the pose;
/// each cell's own floor (`topo::clearance`'s `at_depth_budget`) reaches the
/// crossing from every placement. Red where a placement holds or is
/// refused. That a refusal ends the ask is guarded by
/// [`a_budget_refusal_names_its_two_faces_and_ends_the_ask`] and
/// [`two_bricks_a_band_apart_refuse_by_their_bracket_and_end_the_ask`].
#[test]
fn a_body_that_does_not_pass_is_told_the_crossing_in_every_placement_and_never_that_it_holds() {
    use geom_core::{Affine3, Vec3};
    use topo::clearance::Embedding;
    fn class<T: Scalar + geom_core::Certifies>(body: &Body<T>, reversed: bool) -> &'static str {
        let mut faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        if reversed {
            faces.reverse();
        }
        let report = topo::clearance::embedded(
            &geometric(body),
            faces,
            band(),
            Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: BUDGET,
                max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            },
        );
        match report.verdict {
            Embedding::Embedded => "embedded",
            Embedding::Crosses(_) => "crosses",
            Embedding::Refused(_) => "refused",
        }
    }
    fn at<T: Scalar + geom_core::Certifies>() -> BTreeSet<&'static str> {
        let mut seen = BTreeSet::new();
        for o in [
            [0.0; 3],
            [100.0, 100.0, 100.0],
            [900.0, -900.0, 900.0],
            [0.1, 0.0, 0.0],
        ] {
            for mirror in [false, true] {
                for from in 0..3 {
                    let body = void_touching_plate_at::<T>(o, mirror, from).into_body();
                    for reversed in [false, true] {
                        let c = class(&body, reversed);
                        assert_ne!(
                            c, "embedded",
                            "off {o:?}, mirrored {mirror}, base from {from}, reversed {reversed}"
                        );
                        seen.insert(c);
                    }
                }
            }
        }
        let rest = void_touching_plate::<T>();
        // The subtraction finishes with the touch in its records. A turned
        // copy carries none, so its finish refuses it for the crossing this
        // row asks for, and each is asked unfinished.
        let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 0.7);
        let refused = topo::finish(topo::Built::of(moved_unfinished(&rest, &turn)), tol())
            .map(|_| ())
            .expect_err("a turned copy's finish refuses");
        assert!(
            refused
                .as_slice()
                .iter()
                .any(|f| matches!(f, topo::ValidationError::BoundaryMeetsItself { .. })),
            "a turned copy's finish finds the crossing: {refused:?}"
        );
        for axis in [
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.3, -0.5, 0.8),
            Vec3::new(1.0, 1.0, 1.0),
        ] {
            for k in 1..12 {
                let angle = f64::from(k) * core::f64::consts::PI / 12.0;
                let turn = Affine3::rotation_about_axis(Point3::origin(), axis.normalize(), angle);
                let c = class(&moved_unfinished(&rest, &turn), false);
                assert_ne!(c, "embedded", "turned {k}π/12 about {axis:?}");
                seen.insert(c);
            }
        }
        seen
    }
    let crosses = BTreeSet::from(["crosses"]);
    assert_eq!(at::<f64>(), crosses, "f64");
    assert_eq!(at::<Interval>(), crosses, "Interval");
}

/// **The plate built 800 off the origin is told a finding at
/// `Interval`, at every ε**: it is not embedded. Its void's walls are
/// Newell planes whose frames are enclosures wide enough there that four
/// of five stations of a wall's own chart read their residuals undecided
/// at ε = 1e-12, centred on zero (`topo`'s `held::tests::wall` measures
/// the same wall). Red, in a debug build (the region door's held check
/// runs there only), where that check asks a constructed point's
/// enclosure to read `Zero`.
#[test]
fn the_plate_built_far_off_the_origin_is_told_a_finding_at_interval() {
    use topo::clearance::Embedding;
    let body = void_touching_plate_at::<Interval>([800.0; 3], false, 0).into_body();
    let report = door(&body, DEFAULT_MAX_CELL_DEPTH, BUDGET);
    assert_ne!(
        report.verdict,
        Embedding::Embedded,
        "the plate 800 off is told a finding"
    );
}

/// **A refusal for a budget names the two faces it was made on, and
/// ends the ask**, on the plate above at three dials, each read alike
/// at both scalars:
///
/// - no depth: the first touching pair that would split refuses
///   `Uncertified` across the edge its two faces share;
/// - five cell pairs: the first level does not fit, and the refusal
///   names its first pair, the first face's, with the whole level
///   abandoned and no pair counted refused, since none was examined;
/// - two hundred cell pairs: a split is refused at admission.
///
/// The first and third refuse one cell pair and abandon the rest. Red
/// where a site keeps its refusal and reads on: the receipt then
/// refuses more, or abandons nothing.
#[test]
fn a_budget_refusal_names_its_two_faces_and_ends_the_ask() {
    use topo::clearance::{Embedding, EmbeddingReport};
    fn at<T: Scalar + geom_core::Certifies>() -> [EmbeddingReport; 3] {
        let plate = void_touching_plate::<T>().into_body();
        let first = plate.faces().next().unwrap().0;
        let by_kind = plate.faces().count();

        let no_depth = door(&plate, 0, BUDGET);
        let Embedding::Refused(EngineRefusal::Uncertified {
            a,
            b,
            shared: SharedCell::Edge(_),
            ..
        }) = no_depth.verdict
        else {
            panic!("no depth refuses a touching pair: {:?}", no_depth.verdict)
        };
        assert!(
            touching_pairs(&plate).contains(&(a.min(b), a.max(b))),
            "{a:?} and {b:?} touch"
        );

        let no_level = door(&plate, DEFAULT_MAX_CELL_DEPTH, 5);
        let Embedding::Refused(EngineRefusal::Budget {
            stop: CellBudget::Pairs { max_cell_pairs: 5 },
            a,
            b,
        }) = no_level.verdict
        else {
            panic!("the first level does not fit: {:?}", no_level.verdict)
        };
        assert!(
            a == first && a != b,
            "the first pair of the level: {a:?} {b:?}"
        );

        for (what, r, refused) in [("no depth", &no_depth, 1), ("no level", &no_level, 0)] {
            let r = r.receipt;
            assert_eq!(
                (r.discharged, r.by_kind, r.refused, r.splits),
                (by_kind, by_kind, refused, 0),
                "{what}: every face by its kind, then the refusal: {r:?}"
            );
            assert_eq!(
                r.abandoned,
                r.candidates - by_kind - refused,
                "{what}: the rest of the level abandoned: {r:?}"
            );
        }

        let admission = door(&plate, DEFAULT_MAX_CELL_DEPTH, 200);
        let Embedding::Refused(EngineRefusal::Budget {
            stop: CellBudget::Pairs {
                max_cell_pairs: 200,
            },
            a,
            b,
        }) = admission.verdict
        else {
            panic!("a split is refused at admission: {:?}", admission.verdict)
        };
        assert_ne!(a, b, "two faces");
        let r = admission.receipt;
        assert!(r.splits > 0 && r.refused == 1 && r.abandoned > 0, "{r:?}");
        [no_depth, no_level, admission]
    }
    assert_eq!(at::<Interval>(), at::<f64>(), "one report at both scalars");
}

/// **A metric bound still reads a violation past a refusal.** The
/// plate's top against the four faces of its void, asked `≥ 0.2`, beside
/// two bricks 30ε across grafted onto the plate's body 3ε nearer than
/// `0.2`, one on each side of the ask: the bricks' facing cells come to
/// lie wholly inside the band past the bound, a sliver no refinement
/// decides, on the first levels, before the pair at the void's apex is
/// confirmed closer than the bound. The verdict is the violation, and
/// the walk ends at it, which is why pairs are left abandoned. Red,
/// refused as a sliver, where the metric question ends at its first
/// refusal as the embedding question does.
///
/// Bricks exactly `0.2` apart keep the bound (DESIGN `[verdicts.bound]`),
/// so there the same walk meets no refusal and finds the same violation.
#[test]
fn a_metric_bound_reads_a_violation_past_a_refusal() {
    fn at<T: Scalar>(nearer: f64) -> String {
        use sweep::test_support::{brick, finished};
        let mut plate = void_touching_plate::<T>().into_body();
        // The box's six faces come first, its top the first of them;
        // the void's four follow.
        let faces: Vec<FaceKey> = plate.faces().map(|(k, _)| k).collect();
        let (top, void) = (faces[0], faces[6..].to_vec());
        let s = 30.0 * tol().eps();
        let mut graft = |x0: f64| -> Vec<FaceKey> {
            let before: BTreeSet<FaceKey> = plate.faces().map(|(k, _)| k).collect();
            let tiny = finished(
                "a brick 30ε across",
                brick::<T>((x0, x0 + s), (0.5, 0.5 + s), (0.5, 0.5 + s), tol()),
                tol(),
            );
            topo::instance::graft_disjoint(&mut plate, &tiny.into_body())
                .expect("the brick is off the plate");
            plate
                .faces()
                .map(|(k, _)| k)
                .filter(|k| !before.contains(k))
                .collect()
        };
        let near = graft(5.0);
        // Within the band, how near decides at which level the bricks'
        // cells first lie in it: at 2ε, 3ε and 4ε that is before the apex
        // pair is confirmed at every tolerance the suite runs, and at 5ε
        // not at 1e-12.
        let far = graft(5.0 + s + 0.2 - nearer * tol().eps());
        let window = |faces: Vec<FaceKey>, which| {
            Side {
                body: &plate,
                faces,
            }
            .windows(which)
            .expect("every face has a window")
        };
        let bound = ClearanceBound::at_least(0.2);
        let sweep = Sweep {
            bound,
            band: band(),
            budgets: Budgets {
                max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
                max_cell_pairs: BUDGET,
                max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
            },
        };
        let report = sweep.run(
            &window([vec![top], near].concat(), Which::First),
            &window([void, far].concat(), Which::Second),
            true,
            verify(&plate, bound),
        );
        assert!(report.receipt.holds(), "{:?}", report.receipt);
        assert!(
            (report.receipt.refused > 0) == (nearer > 0.0) && report.receipt.abandoned > 0,
            "bricks {nearer}ε short are refused, and the walk ends after the violation: {:?}",
            report.receipt
        );
        let BoundVerdict::Violated(w) = &report.verdict else {
            panic!("the violation outranks the refusal: {:?}", report.verdict)
        };
        assert!(w.d < 0.2, "closer than the bound: {w:?}");
        class(&report.verdict)
    }
    for nearer in [0.0, 3.0] {
        assert_eq!(at::<Interval>(nearer), at::<f64>(nearer));
    }
}

/// **Two bricks of one body a distance inside the band apart refuse by
/// the bracket of their facing faces, and the ask ends there.** Bricks
/// 30ε across, grafted 3ε apart: the facing faces share nothing, and
/// their least distance is one bracket (`topo::clearance`'s
/// `least_distance`) whose lower end reads in the band, where no
/// refinement decides it. Red where the refusal is kept and the walk
/// reads on: more is refused, or nothing abandoned.
#[test]
fn two_bricks_a_band_apart_refuse_by_their_bracket_and_end_the_ask() {
    use sweep::test_support::{brick, finished};
    use topo::clearance::Embedding;
    let e = tol().eps();
    let s = 30.0 * e;
    let tiny = |x0: f64, y0: f64| {
        finished(
            "a brick 30ε across",
            brick::<f64>((x0, x0 + s), (y0, y0 + s), (0.5, 0.5 + s), tol()),
            tol(),
        )
        .into_body()
    };
    let mut body = tiny(0.5, 0.5);
    let first: BTreeSet<FaceKey> = body.faces().map(|(k, _)| k).collect();
    topo::instance::graft_disjoint(&mut body, &tiny(0.5 + s + 3.0 * e, 0.5 + 0.3 * s))
        .expect("the bricks are disjoint");
    let report = door(&body, DEFAULT_MAX_CELL_DEPTH, BUDGET);
    let Embedding::Refused(EngineRefusal::BandGap {
        predicate,
        a,
        b,
        separation: (lo, hi),
        near: None,
    }) = report.verdict
    else {
        panic!("the gap refuses by its bracket: {:?}", report.verdict)
    };
    assert_eq!(predicate, topo::ClearanceRead::SelfGap.erased());
    let band = geom_core::Band::linear(tol()).expect("the witness band");
    assert!(
        band.zero() < lo && lo <= band.escalate(),
        "the bracket's lower end is in the band: {lo:e}"
    );
    // The bricks stand `3ε` apart, to some ulps of a coordinate about one.
    assert!(
        lo <= 3.0 * e + 1e-15 && 3.0 * e - 1e-15 <= hi,
        "the bracket holds the bricks' distance: {lo:e}..{hi:e}"
    );
    assert_ne!(
        first.contains(&a),
        first.contains(&b),
        "one face of each brick: {a:?} {b:?}"
    );
    let r = report.receipt;
    assert!(r.refused == 1 && r.abandoned > 0, "{r:?}");
}

// ------------------------------------------------- a reflex corner

/// **A rod notched across its rim**: the rod of radius `r` round the
/// `z` axis over `z ∈ [0, r]` less the brick
/// `[−0.3r, 0.3r] × [0.4r, 2r] × [0.5r, 2r]`, or its mirror image in
/// `y = 0` (built so, not moved). The rod's wall keeps two reflex corners
/// at the notch's floor, where a ruling (shared with a notch wall
/// `x = ±0.3r`) meets an arc (shared with the floor `z = 0.5r`), and the
/// wall has 270° about each.
fn notched_rod_of<T: Scalar>(r: f64, mirrored: bool) -> topo::AtRestBody<T> {
    use sweep::test_support::{brick, finished, prism_at};
    let at = T::from_f64;
    let rod = finished(
        "the rod",
        prism_at(
            vec![
                (Point2::new(at(-r), T::zero()), T::one()),
                (Point2::new(at(r), T::zero()), T::one()),
            ],
            T::zero(),
            at(r),
            tol(),
        ),
        tol(),
    );
    let y = if mirrored {
        (-2.0 * r, -0.4 * r)
    } else {
        (0.4 * r, 2.0 * r)
    };
    let notch = finished(
        "the notch",
        brick::<T>((-0.3 * r, 0.3 * r), y, (0.5 * r, 2.0 * r), tol()),
        tol(),
    );
    built(topo::subtract(&rod, &notch, tol()))
}

/// The unit notched rod.
fn notched_rod<T: Scalar>() -> topo::AtRestBody<T> {
    notched_rod_of(1.0, false)
}

/// The verdict door's answer over every face of `body`.
fn embedding_of<T: Scalar + geom_core::Certifies>(body: &Body<T>) -> topo::clearance::Embedding {
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: BUDGET,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    topo::clearance::embedded(
        &geometric(body),
        body.faces().map(|(k, _)| k).collect(),
        band(),
        budgets,
    )
    .verdict
}

/// `body` moved by each of `poses` in turn and finished, or `None` where
/// a move leaves a body the finish refuses only for its edges' and
/// pcurves' incidence at `geom_brep::ChartIncidence::Line` and
/// `geom_brep::ChartIncidence::Cylinder`, a turned body's read of a
/// thousand-metre placement at the tightest band, which it then says,
/// loudly
/// (`work/onehome/a-body-moved-by-a-boxed-turn-refuses-its-edges-and-pcurves-at-first-order-in-the-box.md`).
/// Any other refusal fails the row.
fn posed<T: Scalar>(
    mut body: topo::AtRestBody<T>,
    poses: &[geom_core::Affine3<f64>],
    what: &str,
) -> Option<topo::AtRestBody<T>> {
    for pose in poses {
        let rigid = geom_core::test_support::rigid(&pose.map(T::from_f64), tol());
        let moved = topo::transform_rigid(&body, &rigid).expect("the rod moves");
        body = match <T as topo::AtRestPolicy>::finish(topo::Built::of(moved), tol()) {
            Ok(b) => b,
            Err(e)
                if e.as_slice().iter().all(|f| {
                    let kind = matches!(
                        f,
                        topo::ValidationError::VolumeUncomputable { .. }
                            | topo::ValidationError::EdgeCertification { .. }
                            | topo::ValidationError::Pcurve { .. }
                    );
                    let read = format!("{f:?}");
                    let named: Vec<&str> = read
                        .split("predicate: Some(\"")
                        .skip(1)
                        .filter_map(|r| r.split('"').next())
                        .collect();
                    kind && !named.is_empty()
                        && named.iter().all(|p| {
                            [
                                geom_brep::ChartIncidence::Line.key(),
                                geom_brep::ChartIncidence::Cylinder.key(),
                            ]
                            .contains(p)
                        })
                }) =>
            {
                println!(
                    "SKIPPED at ε {:e}: the notched rod {what} does not finish: {e:?}",
                    tol().eps()
                );
                return None;
            }
            Err(e) => panic!("the notched rod {what} does not finish: {e:?}"),
        };
    }
    Some(body)
}

/// The full-turn collar `ρ ∈ [0.5, 1.5]`, `y ∈ [1, 2]` united with the
/// wedge `ρ ∈ [0.3, 0.9]`, `y ∈ [0.5, 1.5]` turned a quarter, every
/// length times `s`: the bore's wall, cut where the wedge enters it, ends
/// at the wedge's floor on a ruling of the wedge's side, a lone clip's
/// end beside the collar's seam.
fn wedge_through_a_collar<T: Scalar>(s: f64) -> topo::AtRestBody<T> {
    use sweep::test_support::finished;
    let rect = |r0: f64, r1: f64, y0: f64, y1: f64| -> Vec<(Point2<T>, T)> {
        [(r0, y0), (r1, y0), (r1, y1), (r0, y1)]
            .map(|(x, y)| {
                (
                    Point2::new(T::from_f64(x * s), T::from_f64(y * s)),
                    T::zero(),
                )
            })
            .to_vec()
    };
    let collar = finished(
        "the collar",
        revolved_about_y_at(rect(0.5, 1.5, 1.0, 2.0), Revolution::Full, tol()),
        tol(),
    );
    let wedge = finished(
        "the wedge",
        revolved_about_y_at(
            rect(0.3, 0.9, 0.5, 1.5),
            Revolution::Partial(T::from_f64(core::f64::consts::FRAC_PI_2)),
            tol(),
        ),
        tol(),
    );
    built(topo::union(&collar, &wedge, tol()))
}

/// **The wedge through the collar holds at other scales**, every length
/// times 1.3, 0.7 and 3, as built and turned about a generic axis, at
/// both scalars: each scale's cylinder windows overhang their rims by
/// their own rounding, which no edge covers, and the wall's sheet clips
/// the cell to its rims there. Red if the sheet on a wrapping face's
/// axis with no period is left free, or `injective::vacuous`'s rectangle is the
/// raw cell (a pose then refuses at the wall beside a cap, as every
/// length times 1.1 did). Ported from review B of PR 8424.
#[test]
fn the_wedge_through_a_collar_holds_at_other_scales() {
    use topo::clearance::Embedding;
    for s in [1.3, 0.7, 3.0] {
        for what in ["as built", "turned about a generic axis"] {
            let posed = |b: topo::AtRestBody<f64>, c: topo::AtRestBody<Interval>| match what {
                "as built" => (b, c),
                _ => (moved(&b, &generic_turn()), moved(&c, &generic_turn())),
            };
            let (float, interval) = posed(wedge_through_a_collar(s), wedge_through_a_collar(s));
            for (scalar, report) in [
                ("f64", embedding(&float.into_body())),
                ("Interval", embedding(&interval.into_body())),
            ] {
                assert_eq!(
                    report.verdict,
                    Embedding::Embedded,
                    "the wedge through the collar times {s}, {what}, at {scalar}: {report:?}"
                );
            }
        }
    }
}

/// **The bore's wall in the wedge through the collar, every length
/// times 1.1, lies within its rims on `v`**: the hull of every loop of
/// its face is `v` exactly `[0, 1.1]` at `Interval`, though its window
/// reaches a rounding below the rim and its outer loop wraps `u`. Red
/// if the hull is read past a rim (a corner's map rounding below it) or
/// short of one. Its outer loop alone spans both rims here, so this
/// does not pin that every loop is read: the drum's wall does
/// (`clearance::loop_hull_rows`).
#[test]
fn the_collars_bore_wall_lies_within_its_rims() {
    let body = wedge_through_a_collar::<Interval>(1.1).into_body();
    let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
    let windows = Side {
        body: &body,
        faces: faces.clone(),
    }
    .windows(Which::First)
    .expect("every face has a window");
    let bore: Vec<_> = windows
        .loops()
        .into_iter()
        .filter(|&(k, _)| {
            matches!(
                body.face(k).unwrap().surface().unwrap(),
                Surface::Cylinder { radius, .. } if (radius.get().lo() - 0.55).abs() < 1e-9
            )
        })
        .collect();
    assert!(!bore.is_empty(), "the bore's wall is a face");
    for (k, loops) in bore {
        let v = loops[1];
        assert_eq!(v, Some((0.0, 1.1)), "the bore's wall {k:?}");
    }
}

/// **A wedge through a full-turn collar holds where the bore's wall ends
/// beside the seam, in the program's five poses**: as built, turned
/// about a generic axis, a hundred units off, mirrored across a generic
/// plane, and every length times 1.1 (no coordinate dyadic). The wall's
/// cells past its edge's end lie on a line whose edge meets them only at
/// that end, so it bounds none of them. Red if a line is read as
/// bounding the cell past its edge (each pose at `f64` then refuses
/// `Uncertified { Departure }` at the wall's cell, `Local` at every
/// depth). Every pose holds at `f64`, and all but one at `Interval`: the
/// wall's whole-turn window starts in the widest gap between its lines,
/// so its seam at `u = 0`, where the wall's arcs end beside the end cap's
/// ruling, is a line inside the window and not its end. Every length
/// times 1.1 at `Interval`, the window's `v` (the boundary's cover along
/// the axis) reaches a rounding below the wall's rim beside the wedge's
/// hole, where no edge covers that strip: red if the wall's sheet is not
/// clipped to its rims there, or the cell is read unclipped (the pose
/// then refuses `Uncertified { Departure }` across the ruling the wall
/// shares with an end cap).
#[test]
fn a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose() {
    use topo::clearance::Embedding;
    let far = geom_core::Affine3::translation(geom_core::Vec3::new(60.0, -80.0, 0.0));
    for what in [
        "as built",
        "turned about a generic axis",
        "a hundred units off",
        "mirrored across a generic plane",
        "every length times 1.1",
    ] {
        let posed = |b: topo::AtRestBody<f64>, c: topo::AtRestBody<Interval>| match what {
            "turned about a generic axis" => {
                (moved(&b, &generic_turn()), moved(&c, &generic_turn()))
            }
            "a hundred units off" => (moved(&b, &far), moved(&c, &far)),
            "mirrored across a generic plane" => (
                mirrored_across_a_generic_plane(&b),
                mirrored_across_a_generic_plane(&c),
            ),
            _ => (b, c),
        };
        let s = if what == "every length times 1.1" {
            1.1
        } else {
            1.0
        };
        let (float, interval) = posed(wedge_through_a_collar(s), wedge_through_a_collar(s));
        let (float, interval) = (float.into_body(), interval.into_body());
        let float = embedding(&float);
        assert_eq!(
            float.verdict,
            Embedding::Embedded,
            "the wedge through the collar {what} at f64: {float:?}"
        );
        let interval = embedding(&interval);
        assert_eq!(
            interval.verdict,
            Embedding::Embedded,
            "the wedge through the collar {what} at Interval: {interval:?}"
        );
    }
}

/// **A notched rod holds across its reflex corners in every pose and
/// size**, at both scalars and through the verdict door: radius 1 as
/// built, turned about a generic axis, a hundred units up and across its
/// axis, a quarter turn about `x`, at the corner `(998, −998, 998)` of the
/// session box and turned there; its mirror image as built and turned
/// 2.3 rad about another axis; and radii 0.02 and 30. Each wall cell at a
/// corner is read by the wall's own carrier against the notch's presented
/// face, and that carrier's rate along a ruling is zero at every point:
/// red if it is read from the box's enclosure of the radial unit, whose
/// axial part grows with the cell's width over the radius and with its
/// tilt (the pair refuses `Uncertified { Departure }` at a ruling at every
/// depth), or if the radial term is not a unit (at a radius below 1 the
/// rate is then too narrow, above 1 too wide).
#[test]
fn a_notched_rod_holds_across_its_reflex_corners_in_every_pose() {
    use geom_core::{Affine3, Vec3};
    use topo::clearance::Embedding;

    let turn = || {
        Affine3::rotation_about_axis(
            Point3::new(0.3, -0.2, 0.1),
            Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
            0.7,
        )
    };
    let corner = Vec3::new(998.0, -998.0, 998.0);
    let cases: Vec<(&str, f64, bool, Vec<Affine3<f64>>)> = vec![
        ("as built", 1.0, false, vec![]),
        ("turned", 1.0, false, vec![turn()]),
        (
            "a hundred units up its axis",
            1.0,
            false,
            vec![Affine3::translation(Vec3::new(0.0, 0.0, 100.0))],
        ),
        (
            "a hundred units across its axis",
            1.0,
            false,
            vec![Affine3::translation(Vec3::new(100.0, -100.0, 0.0))],
        ),
        (
            "a quarter turn about x",
            1.0,
            false,
            vec![Affine3::rotation_about_axis(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                core::f64::consts::FRAC_PI_2,
            )],
        ),
        (
            "at the session box's corner",
            1.0,
            false,
            vec![Affine3::translation(corner)],
        ),
        (
            "turned, at the session box's corner",
            1.0,
            false,
            vec![
                turn(),
                Affine3::translation(-corner + Vec3::new(1.0, -1.0, 1.0)),
            ],
        ),
        ("mirrored", 1.0, true, vec![]),
        (
            "mirrored and turned",
            1.0,
            true,
            vec![Affine3::rotation_about_axis(
                Point3::new(-0.4, 0.7, 0.2),
                Vec3::new(6.0 / 7.0, -2.0 / 7.0, 3.0 / 7.0),
                2.3,
            )],
        ),
        ("of radius 0.02", 0.02, false, vec![]),
        ("of radius 30", 30.0, false, vec![]),
    ];
    for (what, r, mirrored, poses) in cases {
        let (Some(body), Some(twin)) = (
            posed(notched_rod_of::<f64>(r, mirrored), &poses, what),
            posed(notched_rod_of::<Interval>(r, mirrored), &poses, what),
        ) else {
            continue;
        };
        let (body, twin) = (body.into_body(), twin.into_body());
        assert_eq!(
            embedding_of(&body),
            Embedding::Embedded,
            "{what}: the verdict door"
        );
        assert_eq!(
            embedding_of(&twin),
            Embedding::Embedded,
            "{what}: the verdict door at Interval"
        );
        holds_at_both(&format!("the notched rod {what}"), body, twin);
    }
}

/// **A ball through the notched rod's wall beside a reflex corner reads
/// `Violated`**: a ball of radius 0.05 grafted into the notched rod, its
/// centre on the wall's carrier just below the corner at `x = 0.3`, so it
/// crosses the wall where the ruling's line runs on past the corner
/// through the wall's interior. The ball shares no cell with the wall, so
/// this pins the distance arm's reading of a crossing near the corner,
/// not the carrier arm's (its negative is
/// `injective::rate_rows::a_plane_cell_crossing_a_cylinders_carrier_along_a_ruling_is_not_signed`):
/// red if a crossing beside a reflex corner reads embedded.
#[test]
fn a_ball_through_the_wall_beside_a_reflex_corner_reads_violated() {
    let mut body = notched_rod::<f64>().into_body();
    let rho = 0.05;
    let p = |y: f64, bulge: f64| (Point2::new(0.0, y), bulge);
    let (x, z) = (0.3_f64, 0.45);
    let ball = topo::transform_rigid(
        &revolved_about_y_at::<f64>(vec![p(-rho, 1.0), p(rho, 0.0)], Revolution::Full, tol()),
        &geom_core::RigidMotion::translation(geom_core::Vec3::new(x, (1.0 - x * x).sqrt(), z))
            .expect("a translation"),
    )
    .expect("the ball moves");
    topo::graft_disjoint_all_keyed(&mut body, &ball).expect("the ball grafts");
    let report = injective(&body, None, BUDGET);
    assert!(
        matches!(report.verdict, BoundVerdict::Violated(_)),
        "{:?}",
        report.verdict
    );
}

/// **A unit cone whose apex is off the origin holds**: the triangle
/// `(0, 2.7) (0, 1.7) (1, 2.7)` revolved a full turn about `y`, its apex
/// at `y = 1.7`. Each half-cone's stored extent starts at `v =
/// 2.2e-16`, a rounding above the apex. A half-cone holds the apex
/// vertex, so its extent reaches `v = 0` and the shared apex cell is
/// read through the apex's collapsed side. Red, out of pairs on the two
/// half-cones, where the cell is clipped to the stored extent; the same
/// triangle at `y = 0.3` stores `0`.
#[test]
fn a_unit_cone_with_its_apex_off_the_origin_holds() {
    for report in holds_at_both(
        "the cone with its apex at y = 1.7",
        cone_tip(1.7, 1.0, 1.0, false),
        cone_tip(1.7, 1.0, 1.0, false),
    ) {
        assert_eq!(report.receipt.refused, 0, "{:?}", report.receipt);
        assert!(report.receipt.splits < 400, "{:?}", report.receipt);
    }
}

/// A cone tip revolved a full turn about `y`: the triangle with its
/// apex on the axis at `y0 + h` (`up`) or at `y0`, radius `r`.
fn cone_tip<T: Scalar>(y0: f64, r: f64, h: f64, up: bool) -> Body<T> {
    try_cone_tip(y0, r, h, up).unwrap()
}

/// [`cone_tip`], or the builder's refusal.
fn try_cone_tip<T: Scalar>(y0: f64, r: f64, h: f64, up: bool) -> Result<Body<T>, String> {
    let pts = if up {
        [(0.0, y0), (r, y0), (0.0, y0 + h)]
    } else {
        [(0.0, y0 + h), (0.0, y0), (r, y0 + h)]
    };
    let profile = validated::<T>(&[ProfileLoop::polygon(pts.map(|(x, y)| Point2::new(x, y)))]);
    revolve(&profile, axis_y(), Revolution::Full, tol())
        .map(|b| b.body.into_body())
        .map_err(|e| format!("{e:?}"))
}

/// A rigid turn about a generic axis and a translation, as a sketch
/// plane: three frames, and the plain one at `0`.
fn turned_plane(k: usize) -> SketchPlane<f64> {
    use geom_core::{Affine3, Mat3, Vec3};
    if k == 0 {
        return SketchPlane::xy();
    }
    let (ax, th, off) = [
        ((1.0, 2.0, 3.0), 0.7, (0.3, -1.1, 2.9)),
        ((-0.4, 0.1, 0.9), 2.3, (17.0, 4.2, -8.8)),
        ((0.0, 1.0, 1.0), 1.1, (0.0, 0.0, 0.0)),
    ][k - 1];
    let a = Vec3::new(ax.0, ax.1, ax.2) * (1.0 / (ax.0 * ax.0 + ax.1 * ax.1 + ax.2 * ax.2).sqrt());
    let (c, s) = (f64::cos(th), f64::sin(th));
    let col = |e: Vec3<f64>| e * c + a.cross(e) * s + a * (a.dot(e) * (1.0 - c));
    let m = Mat3::from_cols(
        col(Vec3::new(1.0, 0.0, 0.0)),
        col(Vec3::new(0.0, 1.0, 0.0)),
        col(Vec3::new(0.0, 0.0, 1.0)),
    );
    SketchPlane::from_frame(geom_core::test_support::rigid(
        &Affine3::from_parts(m, Vec3::new(off.0, off.1, off.2)),
        tol(),
    ))
}

/// A profile of straight and bulged segments on `plane`, revolved a
/// full turn about its `y`, at `f64`.
fn revolved_on(plane: SketchPlane<f64>, verts: Vec<(Point2<f64>, f64)>) -> Body<f64> {
    let profile = Profile::new(plane, vec![profile::test_support::bulge_loop(verts)])
        .validate(tol())
        .unwrap();
    revolve(&profile, axis_y(), Revolution::Full, tol())
        .unwrap()
        .body
        .into_body()
}

/// **Cones a hundred units off the origin and fifty long hold**, where
/// a meridian's image ends an ulp of its own far end off the apex:
/// - the triangle `r = 20`, `h = 50` with its apex down at `y = 101.3`,
///   at both scalars where its `Interval` twin builds (at ε = 1e-12 the
///   revolve refuses it, and the row says so). Its half-cones store `v`
///   from `7.1e-15`, an ulp of 53.85;
/// - the same shape with its apex up at `y = 50`, its axial door's
///   cavity at `t = 1` (`f64`: the door's fixture is);
/// - the triangle `r = 0.37`, `h = 2.3` with its apex up at `y = 103.6`,
///   its cavity at `t = 0.0185`, whose half-cones store `v` to
///   `-1.4e-14`.
///
/// Each stored end is at the apex by the band, so the extent reaches
/// `v = 0`, and each meridian ends at the apex's vertex, so it runs on
/// to the apex's side. Red, `Uncertified` on the departure arm, where
/// the extent is not moved to the apex, or the meridian must
/// cover its side to within the cover's own `few_ulps`.
#[test]
fn cones_far_from_the_origin_hold_across_their_apexes() {
    use crate::common::latitude_seam::door_cavity;
    let long = "the long cone with its apex at y = 101.3";
    let reports = match try_cone_tip::<Interval>(101.3, 20.0, 50.0, false) {
        Ok(twin) => holds_at_both(long, cone_tip(101.3, 20.0, 50.0, false), twin).to_vec(),
        // At ε = 1e-12, and only there, the `Interval` revolve refuses its
        // own pcurve at the envelope's `FidelityV` term
        // (`work/pcert/an-interval-revolve-of-a-long-cone-a-hundred-units-out-escalates-its-pcurve-envelope-at-1e-12.md`).
        // Any other refusal, or that one at another ε, fails the row.
        Err(refusal) => {
            assert!(
                tol().eps() < 1e-11
                    && refusal.contains("EnvelopeTerm(FidelityV)")
                    && refusal.contains(geom_brep::EnvelopeRead::Envelope.key()),
                "{long}: the Interval twin is unbuilt at ε = {:e}: {refusal}",
                tol().eps()
            );
            println!("SKIPPED: {long} is asked at f64 alone, its Interval twin unbuilt: {refusal}");
            let body = cone_tip::<f64>(101.3, 20.0, 50.0, false);
            let report = injective(&body, None, BUDGET);
            assert_holds(long, &report, &body);
            vec![report]
        }
    };
    for report in reports {
        assert_eq!(report.receipt.refused, 0, "{:?}", report.receipt);
        assert!(report.receipt.splits < 500, "{:?}", report.receipt);
    }
    for (what, y0, r, h, t, ceiling) in [
        ("the long cone's cavity", 0.0, 20.0, 50.0, 1.0, 500),
        (
            "the cone's cavity at y = 101.3",
            101.3,
            0.37,
            2.3,
            0.0185,
            700,
        ),
    ] {
        let cavity = door_cavity(&cone_tip(y0, r, h, true), t);
        let report = injective(&cavity, None, BUDGET);
        assert_holds(what, &report, &cavity);
        assert_eq!(report.receipt.refused, 0, "{what}: {:?}", report.receipt);
        assert!(
            report.receipt.splits < ceiling,
            "{what}: {:?}",
            report.receipt
        );
    }
}

/// **A ball a hundred units off the origin holds at both scalars, and
/// balls and cones in turned frames hold**: the unit ball about
/// `y = 101.3`, and the unit ball on each of the three turned sketch
/// planes, each one sphere face (a full revolve's wall is one band)
/// whose self-pair is discharged by kind, its poles its wrap edge's tips
/// ([`holds_alone`]); the
/// unit cone tip on each of three sketch planes turned about a generic
/// axis and moved ([`turned_plane`]); and the slender cone (`r = 0.37`,
/// `h = 2.3`, apex at `y = 103.6`) on all three, at `f64`. A sphere's
/// poles and a cone's apex are read off the face's own vertices wherever
/// the body is.
///
/// The unit cone holds in each frame within 400 splits, as in the plain
/// frame's 174: its cone face's window ends at the apex. Red where a
/// window reaches past the apex into the other nappe, as one read off
/// the boundary's world box does in a turned frame (thousands of splits
/// on the first plane, a `Departure` refusal on the third). A cone here
/// that refuses otherwise is
/// `work/embedcone/two-half-cones-sharing-both-rulings-refuse-departure-at-their-apex-in-a-turned-frame.md`'s
/// evidence.
#[test]
fn singular_points_hold_far_from_the_origin_and_in_turned_frames() {
    fn ball<T: Scalar>(y0: f64) -> Body<T> {
        let p = |y: f64, b: f64| (Point2::new(0.0, y).map(T::from_f64), T::from_f64(b));
        revolved_about_y_at(
            vec![p(y0 - 1.0, 1.0), p(y0 + 1.0, 0.0)],
            Revolution::Full,
            tol(),
        )
    }
    let (float, interval): (Body<f64>, Body<Interval>) = (ball(101.3), ball(101.3));
    let (report, twin) = (
        injective(&float, None, BUDGET),
        injective(&interval, None, BUDGET),
    );
    same_class("the ball about y = 101.3", &report, &twin);
    holds_alone("the ball about y = 101.3", &report, &float);
    holds_alone("the ball about y = 101.3 at Interval", &twin, &interval);
    let at = |x: f64, y: f64| Point2::new(x, y);
    for k in 1..4 {
        let (a, b, c) = (at(0.0, -1.0), at(0.0, 1.0), at(0.0, 0.0));
        let ball = revolved_on(turned_plane(k), vec![(a, bulge(a, b, c)), (b, 0.0)]);
        let report = injective(&ball, None, BUDGET);
        holds_alone(&format!("the ball in frame {k}"), &report, &ball);
    }
    let unit = || {
        vec![
            (at(0.0, 0.0), 0.0),
            (at(1.0, 0.0), 0.0),
            (at(0.0, 1.0), 0.0),
        ]
    };
    let slender = || {
        vec![
            (at(0.0, 101.3), 0.0),
            (at(0.37, 101.3), 0.0),
            (at(0.0, 103.6), 0.0),
        ]
    };
    for (what, k, verts, ceiling) in [
        ("the unit cone", 1, unit(), 400),
        ("the unit cone", 2, unit(), 400),
        ("the unit cone", 3, unit(), 400),
        ("the slender cone", 1, slender(), usize::MAX),
        ("the slender cone", 2, slender(), usize::MAX),
        ("the slender cone", 3, slender(), usize::MAX),
    ] {
        let cone = revolved_on(turned_plane(k), verts);
        let report = injective(&cone, None, BUDGET);
        assert_holds(&format!("{what} in frame {k}"), &report, &cone);
        assert_eq!(
            report.receipt.refused, 0,
            "{what} in frame {k}: {:?}",
            report.receipt
        );
        assert!(
            report.receipt.splits < ceiling,
            "{what} in frame {k} within {ceiling} splits: {:?}",
            report.receipt
        );
    }
}

/// The affine chart coordinates of `surface` at `p` that a face's window
/// bounds from its boundary: a plane's `u` and `v`, a cylinder's axial
/// `v`, a cone's slant `v`, each `None` where the coordinate is periodic
/// or the carrier another kind.
fn affine_coordinates(surface: &Surface<f64>, p: Point3<f64>) -> [Option<f64>; 2] {
    match surface {
        Surface::Plane { frame } => {
            let (o, u) = (frame.origin(), frame.u_ref());
            let w = frame.axis().cross(u);
            [
                Some((p - o).dot(u) / u.norm_squared()),
                Some((p - o).dot(w) / w.norm_squared()),
            ]
        }
        Surface::Cylinder { frame, .. } => {
            let a = frame.axis();
            [None, Some((p - frame.origin()).dot(a) / a.norm_squared())]
        }
        Surface::Cone { frame, slope, .. } => [
            None,
            Some((p - frame.origin()).dot(frame.axis()) / slope.cos()),
        ],
        _ => [None, None],
    }
}

/// The windows of every face of `body`, as `(face, u, v)`.
fn window_rects(what: &str, body: &Body<f64>) -> Vec<topo::clearance::WindowRect> {
    let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
    Side { body, faces }
        .windows(Which::First)
        .unwrap_or_else(|e| panic!("{what}: every face has a window: {e:?}"))
        .rects()
}

/// The range of each of [`affine_coordinates`] over `face`'s boundary,
/// each half-edge's certified carrier sampled at 401 parameters over its
/// span; `None` for a coordinate the face does not bound.
fn boundary_ranges(body: &Body<f64>, face: FaceKey) -> [Option<(f64, f64)>; 2] {
    let surface = body.face(face).unwrap().surface().unwrap();
    let mut range: [Option<(f64, f64)>; 2] = [None, None];
    for (lk, _, _) in body.face(face).unwrap().loops() {
        let LoopBoundary::Cycle { first } = body.get_loop(lk).unwrap().boundary else {
            continue;
        };
        for he in body.loop_cycle(first).unwrap() {
            let edge = body.get_edge(body.get_half_edge(he).unwrap().edge).unwrap();
            let curve = body.get_curve_geom(edge.curve).unwrap();
            let curve = curve.certified().expect("a certified edge");
            let (t0, t1) = curve.params();
            for i in 0..=400 {
                let t = t0 + (t1 - t0) * f64::from(i) / 400.0;
                let p = curve.carrier().eval(t);
                for (r, c) in range.iter_mut().zip(affine_coordinates(surface, p)) {
                    if let Some(c) = c {
                        *r = Some(r.map_or((c, c), |(lo, hi)| (lo.min(c), hi.max(c))));
                    }
                }
            }
        }
    }
    range
}

/// **Every face's window holds its boundary, in every frame**: for each
/// plane, cylinder and cone face, the window's range of each affine chart
/// coordinate ([`affine_coordinates`]) holds that coordinate over the
/// face's boundary, its edges sampled at 401 parameters each, to `1e-12`.
/// Bodies: the unit cone, a frustum, a ring (a cylinder pair and two
/// annuli on circle edges) and a cone ring, each revolved on the plain and
/// the three turned sketch planes ([`turned_plane`]); the oblique cut and
/// the rod less a tilted slab, turned; the torus cut off its axis, plain
/// and turned; the one-face torus cut, turned. Red where a window is
/// narrower than its boundary on any one coordinate, which leaves part
/// of a face outside the cells the walk reads.
#[test]
fn every_face_window_holds_its_boundary_in_every_frame() {
    use geom_core::{Affine3, Vec3};
    let at = |x: f64, y: f64| Point2::new(x, y);
    let mut bodies: Vec<(String, Body<f64>)> = Vec::new();
    for k in 0..4 {
        for (what, pts) in [
            ("the unit cone", &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)][..]),
            (
                "the frustum",
                &[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)][..],
            ),
            (
                "the ring",
                &[(0.5, 0.0), (1.0, 0.0), (1.0, 1.0), (0.5, 1.0)][..],
            ),
            (
                "the cone ring",
                &[(0.5, 0.0), (1.0, 0.0), (0.7, 1.0), (0.5, 1.0)][..],
            ),
        ] {
            let verts = pts.iter().map(|&(x, y)| (at(x, y), 0.0)).collect();
            bodies.push((
                format!("{what} in frame {k}"),
                revolved_on(turned_plane(k), verts),
            ));
        }
    }
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(0.48, -0.6, 0.64),
        1.0,
    );
    for (what, body) in [
        (
            "the oblique cut, turned",
            moved(&oblique_cut::<f64>(), &turn),
        ),
        (
            "the rod less a tilted slab, turned",
            moved(&rod_less_a_tilted_slab::<f64>((-3.0, 3.0)), &turn),
        ),
        (
            "the torus cut off its axis",
            torus_cut_off_its_axis::<f64>(),
        ),
        (
            "the torus cut off its axis, turned",
            moved(&torus_cut_off_its_axis::<f64>(), &turn),
        ),
        (
            "the one-face torus cut, turned",
            moved(&one_face_torus_cut::<f64>(), &turn),
        ),
    ] {
        bodies.push((what.to_owned(), body.into_body()));
    }
    let mut read = 0;
    for (what, body) in &bodies {
        for (face, u, v) in window_rects(what, body) {
            for (name, win, range) in [("u", u, 0), ("v", v, 1)]
                .map(|(name, win, i)| (name, win, boundary_ranges(body, face)[i]))
            {
                let Some((lo, hi)) = range else { continue };
                read += 1;
                assert!(
                    win.0 <= lo + 1e-12 && hi <= win.1 + 1e-12,
                    "{what}, face {face:?}, {name}: the window {win:?} holds the boundary's \
                     [{lo}, {hi}]"
                );
            }
        }
    }
    assert!(read > 100, "the coordinates read: {read}");
}

/// **A turned cone's window runs from its apex to its rim**: the unit
/// cone revolved on the plain and each turned sketch plane
/// ([`turned_plane`]), apex up and apex down. A full revolve's wall is
/// one band, one cone face whose boundary runs out to the apex along its
/// wrap edge and back, so its slant window is `(−√2, 0)` with the apex
/// up and `(0, √2)` with it down, each end to `1e-12`. Red where the window reaches past the apex into the other
/// nappe or past the rim, and where it falls short of either.
#[test]
fn a_turned_cones_window_runs_from_its_apex_to_its_rim() {
    let at = |x: f64, y: f64| Point2::new(x, y);
    let rim = core::f64::consts::SQRT_2;
    for k in 0..4 {
        for (what, verts, want) in [
            (
                "apex up",
                vec![
                    (at(0.0, 0.0), 0.0),
                    (at(1.0, 0.0), 0.0),
                    (at(0.0, 1.0), 0.0),
                ],
                (-rim, 0.0),
            ),
            (
                "apex down",
                vec![
                    (at(0.0, 2.7), 0.0),
                    (at(0.0, 1.7), 0.0),
                    (at(1.0, 2.7), 0.0),
                ],
                (0.0, rim),
            ),
        ] {
            let cone = revolved_on(turned_plane(k), verts);
            let mut walls = 0;
            for (face, _, v) in window_rects(what, &cone) {
                if !matches!(
                    cone.face(face).unwrap().surface().unwrap(),
                    Surface::Cone { .. }
                ) {
                    continue;
                }
                walls += 1;
                assert!(
                    (v.0 - want.0).abs() < 1e-12 && (v.1 - want.1).abs() < 1e-12,
                    "the cone {what} in frame {k}, face {face:?}: its slant window {v:?} is {want:?}"
                );
            }
            assert_eq!(walls, 1, "the cone {what} in frame {k} has one cone face");
        }
    }
}

/// **Review sweep (PR 7115): cone tips revolved off the origin, and their
/// door cavities**, f64. The triangle with its apex on the axis at the
/// top (`up`: `(0, y0) (r, y0) (0, y0 + h)`) or the bottom (`(0, y0 + h)
/// (0, y0) (r, y0 + h)`), revolved a full turn about `y`; each body, and
/// its `door_cavity` at `t = 0.05·min(r, h)`, asked `injective`. It prints
/// one line per body and asserts nothing.
///
/// At `1bf4de792` (PR 7115's head), 120 asked, every door took its cut.
/// Twelve refuse `Budget(Pairs)` (discharged / refused / splits); the
/// other 108 hold with `refused == 0`:
/// - `y0 = 0`, `(20, 50)`, apex up, cavity: 41,452 / 24,084 / 65,530
/// - `y0 = 0`, `(0.013, 0.9)`, apex down, body: 42,167 / 23,369 / 65,530
/// - `y0 = 0.3`, `(0.013, 0.9)`, apex down, body: 42,167 / 23,369 / 65,530
/// - `y0 = 1.7`, `(1, 1)`, apex down, body: 41,321 / 24,215 / 65,530
/// - `y0 = 1.7`, `(0.37, 2.3)`, apex down, cavity: 41,472 / 24,064 / 65,530
/// - `y0 = 1.7`, `(0.013, 0.9)`, apex down, body: 42,167 / 23,369 / 65,530
/// - `y0 = -2.9`, `(1, 1)`, apex down, cavity: 41,436 / 24,100 / 65,530
/// - `y0 = -2.9`, `(0.013, 0.9)`, apex down, body: 42,167 / 23,369 / 65,530
/// - `y0 = 13.1`, `(0.013, 0.9)`, apex down, body: 42,167 / 23,369 / 65,530
/// - `y0 = 101.3`, `(0.37, 2.3)`, apex up, cavity: 41,623 / 23,913 / 65,530
/// - `y0 = 101.3`, `(20, 50)`, apex down, body: 41,612 / 23,924 / 65,530
/// - `y0 = 101.3`, `(0.013, 0.9)`, apex down, body: 42,033 / 23,503 / 65,530
///
/// On PR 7115's final head all 120 hold at `refused == 0`: the apex is
/// read in `face_extent` by the band, and a meridian that ends at the
/// apex's vertex runs on to the apex's side. Three of the twelve are
/// pinned by `cones_far_from_the_origin_hold_across_their_apexes`.
///
/// Run with `--run-ignored only --no-capture`, about 3 min at the dev
/// profile.
#[test]
#[ignore = "review sweep: prints, asserts nothing"]
fn review_sweep_cone_tips_off_the_origin() {
    use crate::common::latitude_seam::door_cavity;
    let mut n = 0;
    for &y0 in &[0.0, 0.3, 1.7, -2.9, 13.1, 101.3] {
        for &(r, h) in &[
            (1.0, 1.0),
            (0.37, 2.3),
            (3.1, 0.21),
            (20.0, 50.0),
            (0.013, 0.9),
        ] {
            for up in [true, false] {
                let pts = if up {
                    [(0.0, y0), (r, y0), (0.0, y0 + h)]
                } else {
                    [(0.0, y0 + h), (0.0, y0), (r, y0 + h)]
                };
                let profile =
                    validated::<f64>(&[ProfileLoop::polygon(pts.map(|(x, y)| Point2::new(x, y)))]);
                let Ok(built) = revolve(&profile, axis_y(), Revolution::Full, tol()) else {
                    println!("SWEEP y0={y0} r={r} h={h} up={up}: revolve refused");
                    continue;
                };
                let body = built.body.into_body();
                let rep = injective(&body, None, BUDGET);
                println!(
                    "SWEEP y0={y0} r={r} h={h} up={up} body: {:?} {:?}",
                    rep.verdict, rep.receipt
                );
                n += 1;
                let t = 0.05 * r.min(h);
                match std::panic::catch_unwind(|| door_cavity(&body, t)) {
                    Ok(cavity) => {
                        let rep = injective(&cavity, None, BUDGET);
                        println!(
                            "SWEEP y0={y0} r={r} h={h} up={up} cavity: {:?} {:?}",
                            rep.verdict, rep.receipt
                        );
                        n += 1;
                    }
                    Err(_) => println!("SWEEP y0={y0} r={r} h={h} up={up} cavity: door panicked"),
                }
            }
        }
    }
    println!("SWEEP asked {n}");
}

/// **Review sweep, delta of PR 7115**: shapes the first sweep did not
/// vary. It prints one line per case and asserts nothing. Of the cases
/// that build, 46 hold and 22 refuse on the PR's final head: six
/// turned-frame cone cases, on
/// `work/embedcone/two-half-cones-sharing-both-rulings-refuse-departure-at-their-apex-in-a-turned-frame.md`,
/// which gives each main's set, as it has moved with main; and the
/// sixteen turned ice-cream cones, on their sphere caps, since main's
/// carrier frames
/// (`work/embed/a-balls-seam-meridians-in-one-bracket-are-not-one-plane-so-its-pole-refuses-at-interval.md`).
#[test]
#[ignore = "review sweep: prints, asserts nothing"]
fn review_sweep_delta_shapes() {
    use crate::common::latitude_seam::door_cavity;
    let ask = |what: &str, body: Body<f64>, t: f64| {
        let rep = injective(&body, None, BUDGET);
        println!("DELTA {what} body: {:?} {:?}", rep.verdict, rep.receipt);
        match std::panic::catch_unwind(|| door_cavity(&body, t)) {
            Ok(c) => {
                let rep = injective(&c, None, BUDGET);
                println!("DELTA {what} cavity: {:?} {:?}", rep.verdict, rep.receipt);
            }
            Err(_) => println!("DELTA {what} cavity: door panicked"),
        }
    };
    let build = |plane: SketchPlane<f64>, verts: Vec<(Point2<f64>, f64)>| {
        let lp = profile::test_support::bulge_loop(verts);
        let profile = Profile::new(plane, vec![lp])
            .validate(tol())
            .map_err(|e| format!("{e:?}"))?;
        revolve(&profile, axis_y(), Revolution::Full, tol())
            .map(|b| b.body.into_body())
            .map_err(|e| format!("{e:?}"))
    };
    let poly = |pts: &[(f64, f64)]| {
        pts.iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect::<Vec<_>>()
    };
    let turned = turned_plane;
    for k in 0..4 {
        for &(y0, r, h, up) in &[
            (0.0, 1.0, 1.0, true),
            (1.7, 1.0, 1.0, false),
            (0.3, 0.013, 0.9, false),
            (0.0, 20.0, 50.0, true),
            (101.3, 0.37, 2.3, true),
        ] {
            let pts = if up {
                vec![(0.0, y0), (r, y0), (0.0, y0 + h)]
            } else {
                vec![(0.0, y0 + h), (0.0, y0), (r, y0 + h)]
            };
            match build(turned(k), poly(&pts)) {
                Ok(b) => ask(
                    &format!("turned{k} cone y0={y0} r={r} h={h} up={up}"),
                    b,
                    0.05 * r.min(h),
                ),
                Err(e) => {
                    println!("DELTA turned{k} cone y0={y0} r={r} h={h} up={up}: build refused {e}")
                }
            }
        }
    }
    // Truncated tips: the small end `d` off the axis.
    for &y0 in &[0.0, 1.7] {
        for &d in &[1e-3, 1e-6, 1e-8, 1e-9, 3e-10, 1e-10, 1e-11] {
            let pts = [(0.0, y0), (1.0, y0), (d, y0 + 1.0 - d), (0.0, y0 + 1.0 - d)];
            match build(SketchPlane::xy(), poly(&pts)) {
                Ok(b) => ask(&format!("frustum y0={y0} d={d:e}"), b, 0.05),
                Err(e) => println!(
                    "DELTA frustum y0={y0} d={d:e}: build refused {}",
                    &e[..e.len().min(160)]
                ),
            }
        }
    }
    // A double cone, both nappes through one apex.
    match build(
        SketchPlane::xy(),
        poly(&[(0.0, -1.0), (1.0, -1.0), (0.0, 0.0), (1.0, 1.0), (0.0, 1.0)]),
    ) {
        Ok(b) => ask("double cone", b, 0.05),
        Err(e) => println!(
            "DELTA double cone: build refused {}",
            &e[..e.len().min(160)]
        ),
    }
    // An ice-cream cone: apex at the bottom, a quarter circle cap whose
    // pole is a vertex, in plain and turned frames, at off-origin heights.
    for k in 0..3 {
        for &(y0, r, h) in &[
            (0.0, 1.0, 1.0),
            (1.7, 1.0, 1.0),
            (-2.9, 0.37, 2.3),
            (13.1, 3.1, 0.21),
        ] {
            let (a, b, c) = (
                Point2::new(r, y0 + h),
                Point2::new(0.0, y0 + h + r),
                Point2::new(0.0, y0 + h),
            );
            let verts = vec![(Point2::new(0.0, y0), 0.0), (a, bulge(a, b, c)), (b, 0.0)];
            match build(turned(k), verts) {
                Ok(body) => ask(
                    &format!("icecream turned{k} y0={y0} r={r} h={h}"),
                    body,
                    0.05 * r.min(h),
                ),
                Err(e) => println!(
                    "DELTA icecream turned{k} y0={y0}: build refused {}",
                    &e[..e.len().min(160)]
                ),
            }
        }
    }
    // A hemisphere whose arc ends `d` off the axis, closed by a tiny cap.
    for &d in &[1e-6, 1e-8, 1e-9, 5e-10, 1e-10, 1e-11, 1e-12] {
        let top = (1.0f64 - d * d).sqrt();
        let (a, b, c) = (
            Point2::new(1.0, 0.0),
            Point2::new(d, top),
            Point2::new(0.0, 0.0),
        );
        let verts = vec![
            (Point2::new(0.0, 0.0), 0.0),
            (a, bulge(a, b, c)),
            (b, 0.0),
            (Point2::new(0.0, top), 0.0),
        ];
        match build(SketchPlane::xy(), verts) {
            Ok(body) => ask(&format!("near-pole dome d={d:e}"), body, 0.05),
            Err(e) => println!(
                "DELTA near-pole dome d={d:e}: build refused {}",
                &e[..e.len().min(200)]
            ),
        }
    }
}

/// Review probe: the refusers of the delta sweeps, one line each.
#[test]
#[ignore = "review probe"]
fn review_probe_delta_refusers() {
    use crate::common::latitude_seam::door_cavity;
    let turned = turned_plane;
    for &(k, y0, r, h, up, cav) in &[
        (0, 0.0, 20.0, 50.0, true, true),
        (0, 101.3, 0.37, 2.3, true, true),
        (0, 101.3, 20.0, 50.0, false, false),
        (1, 0.3, 0.013, 0.9, false, true),
        (1, 0.0, 20.0, 50.0, true, false),
        (2, 0.3, 0.013, 0.9, false, true),
        (2, 101.3, 0.37, 2.3, true, false),
        (2, 101.3, 0.37, 2.3, true, true),
        (3, 0.0, 20.0, 50.0, true, true),
    ] {
        if std::env::var("ONLY").is_ok_and(|o| o != format!("{k}/{y0}/{r}/{cav}")) {
            continue;
        }
        let pts = if up {
            [(0.0, y0), (r, y0), (0.0, y0 + h)]
        } else {
            [(0.0, y0 + h), (0.0, y0), (r, y0 + h)]
        };
        let lp = ProfileLoop::polygon(pts.map(|(x, y)| Point2::new(x, y)));
        let profile = Profile::new(turned(k), vec![lp]).validate(tol()).unwrap();
        let mut body = revolve(&profile, axis_y(), Revolution::Full, tol())
            .unwrap()
            .body
            .into_body();
        if cav {
            body = door_cavity(&body, 0.05 * r.min(h));
        }
        let rep = injective(&body, None, BUDGET);
        let rc = rep.receipt;
        println!(
            "REF k={k} y0={y0} r={r} h={h} up={up} cav={cav}: {:?} {}/{}/{}",
            rep.verdict, rc.discharged, rc.refused, rc.splits
        );
    }
}

/// Review probe (second delta of PR 7115): cone tips far from the
/// origin, along the axis, across it and in a turned frame moved far,
/// each as a body and as its axial-door cavity. Prints one line per
/// case and asserts nothing; run at each ε through `CAD_TOLERANCE_EPS`.
#[test]
#[ignore = "review probe: prints, asserts nothing"]
fn review_probe_far_witnesses() {
    use crate::common::latitude_seam::door_cavity;
    use geom_core::{Affine3, Mat3, Vec2, Vec3};
    let far_turned = |off: (f64, f64, f64)| -> SketchPlane<f64> {
        let a = Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
        let (c, s) = (0.7_f64.cos(), 0.7_f64.sin());
        let col = |e: Vec3<f64>| e * c + a.cross(e) * s + a * (a.dot(e) * (1.0 - c));
        let m = Mat3::from_cols(
            col(Vec3::new(1.0, 0.0, 0.0)),
            col(Vec3::new(0.0, 1.0, 0.0)),
            col(Vec3::new(0.0, 0.0, 1.0)),
        );
        SketchPlane::from_frame(geom_core::test_support::rigid(
            &Affine3::from_parts(m, Vec3::new(off.0, off.1, off.2)),
            tol(),
        ))
    };
    let shapes = [
        (1.0, 1.0, true),
        (1.0, 1.0, false),
        (20.0, 50.0, true),
        (0.37, 2.3, true),
    ];
    for far in [100.0, 1e4] {
        for (place, plane, x0, y0) in [
            ("along", SketchPlane::xy(), 0.0, far),
            ("across", SketchPlane::xy(), far, 0.0),
            ("turned", far_turned((far, -0.7 * far, 0.3 * far)), 0.0, 0.0),
        ] {
            for &(r, h, up) in &shapes {
                let pts = if up {
                    [(x0, y0), (x0 + r, y0), (x0, y0 + h)]
                } else {
                    [(x0, y0 + h), (x0, y0), (x0 + r, y0 + h)]
                };
                let what = format!("{place} {far:e} r={r} h={h} up={up}");
                let profile = Profile::new(
                    plane,
                    vec![ProfileLoop::polygon(pts.map(|(x, y)| Point2::new(x, y)))],
                )
                .validate(tol());
                let Ok(profile) = profile else {
                    println!("FAR {what}: profile refused");
                    continue;
                };
                let axis = RevolveAxis {
                    origin: Point2::new(x0, 0.0),
                    dir: Vec2::new(0.0, 1.0),
                };
                let body = match revolve(&profile, axis, Revolution::Full, tol()) {
                    Ok(b) => b.body.into_body(),
                    Err(e) => {
                        println!("FAR {what}: revolve refused {e:?}");
                        continue;
                    }
                };
                let rep = injective(&body, None, BUDGET);
                let rc = rep.receipt;
                println!(
                    "FAR {what} body: {:?} {}/{}/{}",
                    rep.verdict, rc.discharged, rc.refused, rc.splits
                );
                match std::panic::catch_unwind(|| door_cavity(&body, 0.05 * r.min(h))) {
                    Ok(c) => {
                        let rep = injective(&c, None, BUDGET);
                        let rc = rep.receipt;
                        println!(
                            "FAR {what} cavity: {:?} {}/{}/{}",
                            rep.verdict, rc.discharged, rc.refused, rc.splits
                        );
                    }
                    Err(_) => println!("FAR {what} cavity: door panicked"),
                }
            }
        }
    }
}

/// Review probe: one ice-cream cone (a cone under a sphere cap with its
/// pole a vertex) on the first two turned planes, and a plain ball on
/// them, one line each.
#[test]
#[ignore = "review probe"]
fn review_probe_turned_icecream() {
    for k in 1..3 {
        let (a, b, c) = (
            Point2::new(1.0, 1.0),
            Point2::new(0.0, 2.0),
            Point2::new(0.0, 1.0),
        );
        let cone = revolved_on(
            turned_plane(k),
            vec![(Point2::new(0.0, 0.0), 0.0), (a, bulge(a, b, c)), (b, 0.0)],
        );
        let rep = injective(&cone, None, BUDGET);
        let rc = rep.receipt;
        println!(
            "ICE k={k}: {:?} {}/{}/{}",
            rep.verdict, rc.discharged, rc.refused, rc.splits
        );
        let (a, b, c) = (
            Point2::new(0.0, -1.0),
            Point2::new(0.0, 1.0),
            Point2::new(0.0, 0.0),
        );
        let ball = revolved_on(turned_plane(k), vec![(a, bulge(a, b, c)), (b, 0.0)]);
        let rep = injective(&ball, None, BUDGET);
        let rc = rep.receipt;
        println!(
            "BALL k={k}: {:?} {}/{}/{}",
            rep.verdict, rc.discharged, rc.refused, rc.splits
        );
    }
}

// ------------------------------------------ two wedges at a vertex alone

/// **A triangular prism standing on its corner**: its cap the triangle
/// the origin and the edges `e1`, `e2` span, extruded `1` along
/// `e1 × e2`, at `T`.
fn corner_prism<T: Scalar>(e1: [f64; 3], e2: [f64; 3]) -> topo::AtRestBody<T> {
    use geom_core::{RigidMotion, Vec3};
    let (a, b) = (
        Vec3::new(e1[0], e1[1], e1[2]),
        Vec3::new(e2[0], e2[1], e2[2]),
    );
    let n = a.cross(b);
    let n = n * (1.0 / n.dot(n).sqrt());
    let u = a * (1.0 / a.dot(a).sqrt());
    let v = n.cross(u);
    let plane = SketchPlane::from_frame(RigidMotion::squared(Point3::origin(), n, u));
    let at = |x: f64, y: f64| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero());
    sweep::test_support::finished(
        "the corner prism",
        sweep::test_support::prism_on(
            plane_at::<T>(&plane),
            vec![at(0.0, 0.0), at(a.dot(u), 0.0), at(b.dot(u), b.dot(v))],
            T::one(),
            tol(),
        ),
        tol(),
    )
}

/// The block `(0, 4)² × (−1, 0)`, its top face's corner at the origin.
fn floor_block<T: Scalar>() -> topo::AtRestBody<T> {
    use sweep::test_support::{brick, finished};
    finished(
        "the block",
        brick::<T>((0.0, 4.0), (0.0, 4.0), (-1.0, 0.0), tol()),
        tol(),
    )
}

/// **The deep keel** (`a_keel_tree_in_the_plane.rs`'s): the block
/// `0..4 × 0..4 × 0..2` less a V-groove of half-width `0.3` from outside
/// the face `x = 0` to `x = 2`, then a wider one, `0.5`, on to `x = 3`,
/// both their floors on the line `y = 1`, `z = 1`; then moved by `m`.
/// Where the floors meet at `(2, 1, 1)` each narrow flank shares that
/// vertex alone with each wide one, every face there a convex quadrant.
fn deep_keel<T: Scalar>(m: &geom_core::Affine3<f64>) -> Body<T> {
    use crate::common::keel_tree::{deep, grooved};
    let keel = sweep::test_support::finished("the keel", grooved(deep::<T>(tol()), tol()), tol());
    moved(&keel, m).into_body()
}

/// **Two plane faces at a vertex they share alone hold where a plane
/// parts their wedges** ([`deep_keel`]): at the keel's joint each narrow
/// flank and each wide one are convex quadrants there, and the plane
/// across the presentations' middles leaves them split to the depth
/// floor, `Departure` at the vertex; the plane leaning furthest from
/// all four edges parts them. Embedded at `f64` and at `Interval`, at
/// the origin, turned `0.7` about `(1, 2, 3)` through `(0.3, −0.2, 0.1)`,
/// and moved `(100, −100, 100)`. Red where the vertex-alone separator is
/// taken from the rectangles' middles alone.
#[test]
fn a_deep_keels_joint_is_embedded_in_every_pose() {
    use geom_core::{Affine3, Vec3};
    let poses = [
        ("at the origin", Affine3::identity()),
        (
            "turned",
            Affine3::rotation_about_axis(
                Point3::new(0.3, -0.2, 0.1),
                Vec3::new(1.0, 2.0, 3.0),
                0.7,
            ),
        ),
        (
            "a hundred out",
            Affine3::translation(Vec3::new(100.0, -100.0, 100.0)),
        ),
    ];
    for (what, m) in poses {
        for (scalar, verdict) in [
            (
                "f64",
                door(&deep_keel::<f64>(&m), DEFAULT_MAX_CELL_DEPTH, BUDGET).verdict,
            ),
            (
                "Interval",
                door(&deep_keel::<Interval>(&m), DEFAULT_MAX_CELL_DEPTH, BUDGET).verdict,
            ),
        ] {
            assert!(
                matches!(verdict, topo::clearance::Embedding::Embedded),
                "the deep keel, {what}, at {scalar}: {verdict:?}"
            );
        }
    }
}

/// **A roof folded down across the block's corner crosses it**: the
/// [`corner_prism`] on `(1, 1, 1)` and `(1, 1, −1)`, whose cap holds the
/// ray `(1, 1, 0)` of the block's top face, grafted beside
/// [`floor_block`] as a solid of its own, so the cap runs through the
/// top face along the diagonal from the corner. `Crosses` at `f64` and
/// at `Interval`, never `Embedded`. The two solids share nothing in M,
/// so the pair is decided by distance and the vertex-alone plane is not
/// asked: the kernel builds no body whose faces cross while sharing a
/// vertex, and that reading's crossing wedges are `injective`'s
/// `two_plane_wedges_at_a_vertex_alone_certify_only_where_a_plane_parts_them`.
/// So no change to the vertex-alone separator can redden this row: it
/// goes red if two coincident vertices of two solids were read as one
/// shared cell, or the crossing were certified apart by distance.
#[test]
fn a_roof_folded_across_a_blocks_corner_crosses_it() {
    fn folded<T: Scalar>() -> Body<T> {
        let mut body = floor_block::<T>().into_body();
        let roof = corner_prism::<T>([1.0, 1.0, 1.0], [1.0, 1.0, -1.0]);
        topo::graft_disjoint(&mut body, &roof).expect("the roof grafts");
        body
    }
    for (scalar, verdict) in [
        (
            "f64",
            door(&folded::<f64>(), DEFAULT_MAX_CELL_DEPTH, BUDGET).verdict,
        ),
        (
            "Interval",
            door(&folded::<Interval>(), DEFAULT_MAX_CELL_DEPTH, BUDGET).verdict,
        ),
    ] {
        assert!(
            matches!(verdict, topo::clearance::Embedding::Crosses(_)),
            "the folded roof at {scalar}: {verdict:?}"
        );
    }
}

// ------------------------------------------------------ thin plane faces

/// `topo::clearance::embedded`'s verdict on `body`, every face, at the
/// default depth and budget.
fn embedded_verdict<T: Scalar + geom_core::Certifies>(
    body: &Body<T>,
) -> topo::clearance::Embedding {
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: BUDGET,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    topo::clearance::embedded(
        &geometric(body),
        body.faces().map(|(k, _)| k).collect(),
        band(),
        budgets,
    )
    .verdict
}

/// An embedding verdict's class: `Embedded`, `Crosses`, or the
/// refusal's arm and the kind of cell it shares, or its kind.
fn embedding_class(verdict: &topo::clearance::Embedding) -> String {
    use topo::clearance::Embedding;
    match verdict {
        Embedding::Embedded => "Embedded".to_owned(),
        Embedding::Crosses(_) => "Crosses".to_owned(),
        Embedding::Refused(refusal) => class::<()>(&BoundVerdict::Refused(refusal.clone())),
    }
}

/// A pose of a body row: the plain sketch plane, a rigid turn about a
/// generic axis, and another turn a hundred units from the origin.
fn thin_pose(k: usize) -> SketchPlane<f64> {
    use geom_core::{Affine3, Mat3, Vec3};
    let Some((ax, th, off)) = [
        None,
        Some(((1.0, 2.0, 3.0), 0.7, (0.0, 0.0, 0.0))),
        Some(((-0.4, 0.1, 0.9), 2.3, (100.0, 0.0, 0.0))),
    ][k] else {
        return SketchPlane::xy();
    };
    let a = Vec3::new(ax.0, ax.1, ax.2) * (1.0 / (ax.0 * ax.0 + ax.1 * ax.1 + ax.2 * ax.2).sqrt());
    let (c, s) = (f64::cos(th), f64::sin(th));
    let col = |e: Vec3<f64>| e * c + a.cross(e) * s + a * (a.dot(e) * (1.0 - c));
    let m = Mat3::from_cols(
        col(Vec3::new(1.0, 0.0, 0.0)),
        col(Vec3::new(0.0, 1.0, 0.0)),
        col(Vec3::new(0.0, 0.0, 1.0)),
    );
    SketchPlane::from_frame(geom_core::test_support::rigid(
        &Affine3::from_parts(m, Vec3::new(off.0, off.1, off.2)),
        tol(),
    ))
}

/// The prism over the polygon `pts` on `place`, extruded `d` along its
/// normal.
fn prism<T: Scalar>(place: &SketchPlane<f64>, pts: &[(f64, f64)], d: f64) -> Body<T> {
    let profile = Profile::new(
        plane_at::<T>(place),
        lifted(&[ProfileLoop::polygon(
            pts.iter().map(|&(x, y)| Point2::new(x, y)),
        )]),
    )
    .validate(tol())
    .expect("the polygon validates");
    Body::clone(
        &extrude(&profile, to_offset(d), tol())
            .expect("the prism extrudes")
            .body,
    )
}

/// The box `[0, w] × [0, h]` on `place`, extruded `d` along its normal.
fn block<T: Scalar>(place: &SketchPlane<f64>, (w, h, d): (f64, f64, f64)) -> Body<T> {
    prism(place, &rectangle(w, h), d)
}

/// The rectangle `w × h` from the origin.
fn rectangle(w: f64, h: f64) -> Vec<(f64, f64)> {
    vec![(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]
}

/// The poses of a thin body row: plain; turned about a generic axis;
/// turned a hundred units out; extruded the other way; mirrored in its
/// sketch's `x`; turned by 0.3 and by 0.785 in its sketch plane, so its
/// thin faces' sides lie off their charts' axes; and at half the session
/// box's extent and two units inside its wall. A face turned in its own
/// chart is pinned by `injective`'s
/// `a_strip_end_turned_in_its_chart_presents_its_short_side`; the turns
/// here read it through whole bodies.
const POSES: [&str; 9] = [
    "plain",
    "turned",
    "a hundred units out",
    "extruded the other way",
    "mirrored",
    "turned 0.3 in its plane",
    "turned 0.785 in its plane",
    "at half the session box",
    "at the session box's wall",
];

/// The profile `pts` extruded `d` in pose `k` of [`POSES`]: its sketch
/// plane, its points and its depth.
fn thin_posed(k: usize, pts: &[(f64, f64)], d: f64) -> (SketchPlane<f64>, Vec<(f64, f64)>, f64) {
    use geom_core::{Affine3, Vec3};
    let turn = |th: f64| {
        let (c, s) = (th.cos(), th.sin());
        pts.iter()
            .map(|&(x, y)| (c * x - s * y, s * x + c * y))
            .collect()
    };
    let at = |off: f64| {
        SketchPlane::from_frame(geom_core::test_support::rigid(
            &Affine3::translation(Vec3::new(off, off, off)),
            tol(),
        ))
    };
    let extent = geom_core::tolerance::SESSION_BOX_EXTENT;
    match k {
        0..=2 => (thin_pose(k), pts.to_vec(), d),
        3 => (SketchPlane::xy(), pts.to_vec(), -d),
        4 => (
            SketchPlane::xy(),
            pts.iter().rev().map(|&(x, y)| (-x, y)).collect(),
            d,
        ),
        5 => (SketchPlane::xy(), turn(0.3), d),
        6 => (SketchPlane::xy(), turn(0.785), d),
        7 => (at(0.5 * extent), pts.to_vec(), d),
        _ => (at(extent - 2.0), pts.to_vec(), d),
    }
}

/// Each prism `(what, profile)`, extruded a unit, reads `Embedded` at
/// `f64` and at `Interval` in every pose of [`POSES`].
fn thin_prisms_embedded(prisms: &[(&str, Vec<(f64, f64)>)]) {
    for (what, pts) in prisms {
        for (k, pose) in POSES.iter().enumerate() {
            let (place, pts, d) = thin_posed(k, pts, 1.0);
            let float = embedded_verdict(&prism::<f64>(&place, &pts, d));
            let interval = embedded_verdict(&prism::<Interval>(&place, &pts, d));
            println!(
                "[thin] {what}, {pose}: f64 {float:?} | Interval {}",
                embedding_class(&interval)
            );
            assert_eq!(
                embedding_class(&float),
                "Embedded",
                "{what}, {pose}: embedded at f64: {float:?}"
            );
            assert_eq!(
                embedding_class(&interval),
                "Embedded",
                "{what}, {pose}: embedded at Interval: {interval:?}"
            );
        }
    }
}

/// The plain sketch plane moved by `(x, y, 0)`.
fn shifted(x: f64, y: f64) -> SketchPlane<f64> {
    use geom_core::{Affine3, Vec3};
    SketchPlane::from_frame(geom_core::test_support::rigid(
        &Affine3::translation(Vec3::new(x, y, 0.0)),
        tol(),
    ))
}

/// **A thin slab is embedded**, a unit square `t` thick at `2Kε` and at
/// `20Kε`: its four thin faces meet in pairs at edges `t` long, where
/// the metric split cuts a cell's length a few dozen times before its
/// width, and each pair is read at the thin faces' ends. In every pose of
/// [`POSES`]. Red on a planar arm that reads a cell holding a thin face's
/// whole end as `Local`: the slab refuses `Departure` at an edge there.
#[test]
fn a_thin_slab_is_embedded_across_its_ends_in_every_pose() {
    let k_eps = band().escalate();
    thin_prisms_embedded(&[
        ("a slab 2Kε thick", rectangle(1.0, 2.0 * k_eps)),
        ("a slab 20Kε thick", rectangle(1.0, 20.0 * k_eps)),
    ]);
}

/// **A needle is embedded**, a unit length `t` square at `20Kε` and at
/// `1000Kε`. Its long faces are thin rectangles, and the first split of
/// each leaves two halves that each hold an end, so every cell the
/// certificate asks is read at a thin face's end: a slab's reading. In
/// every pose of [`POSES`]. Red on a planar arm that reads a cell
/// holding an end as `Local`: the needle then spends the pair budget.
#[test]
fn a_needle_is_embedded_along_its_sides_in_every_pose() {
    let k_eps = band().escalate();
    thin_prisms_embedded(&[
        (
            "a needle 20Kε square",
            rectangle(20.0 * k_eps, 20.0 * k_eps),
        ),
        (
            "a needle 1000Kε square",
            rectangle(1e3 * k_eps, 1e3 * k_eps),
        ),
    ]);
}

/// **Two thin slabs through each other cross**: a slab `20Kε` thick
/// along `y` and one along `x`, grafted as two solids, pass through each
/// other in a column `20Kε` square, at both scalars. Their faces share
/// nothing, so the crossing is found by distance and no presentation is
/// on its path: the row pins that thin faces' cells reach the distance
/// test, not any reading of a strip.
#[test]
fn two_thin_slabs_through_each_other_cross() {
    fn crossed<T: Scalar>(t: f64) -> Body<T> {
        let mut along = block::<T>(&SketchPlane::xy(), (1.0, t, 1.0));
        let across = block::<T>(&shifted(0.5 - 0.5 * t, -0.5), (t, 1.0, 1.0));
        topo::graft_disjoint(&mut along, &across).expect("the slab grafts");
        along
    }
    let t = 20.0 * band().escalate();
    let float = embedded_verdict(&crossed::<f64>(t));
    let interval = embedded_verdict(&crossed::<Interval>(t));
    println!("[thin] crossed slabs: f64 {float:?} | Interval {interval:?}");
    for (scalar, verdict) in [("f64", &float), ("Interval", &interval)] {
        assert_eq!(
            embedding_class(verdict),
            "Crosses",
            "{scalar}: the slabs cross: {verdict:?}"
        );
    }
}

// ------------------------------- a cone's section arcs, as its split states them

/// A frustum's base radius, top radius and height, and a cut plane
/// through `(0, q, 0)` whose normal is `y` tilted by `phi` toward the
/// horizontal direction at azimuth `psi`, as `(q, phi, psi)`; the side
/// the normal points to where the flag is set. A top radius of zero is
/// a whole cone, its apex up.
type SplitCone = ((f64, f64, f64), (f64, f64, f64), bool);

/// Cut through the wall alone, on dyadic sizes: the section's two arcs
/// meet on the rulings at `±x`.
const WALL_CUT: SplitCone = ((1.0, 0.5, 1.0), (0.5, 0.25, 0.0), true);
/// The same on sizes that are no dyadic numbers, the tilt off the
/// rulings.
const WALL_CUT_OFF_GRID: SplitCone = ((0.7, 0.31, 0.9), (0.43, 0.3, 0.7), true);
/// Cut out through the top cap, the side below: the two arcs each end
/// on the top rim and meet at one vertex on a ruling.
const CAP_CUT: SplitCone = ((0.7, 0.31, 0.9), (0.86, 0.3, 0.7), false);
/// [`CAP_CUT`] tilted toward a ruling, the revolve's wrap edge: its two
/// arcs meet at the vertex where that edge ends, its own case of the
/// wall's two-arc run.
const CAP_CUT_TOWARD_A_RULING: SplitCone = ((0.7, 0.31, 0.9), (0.86, 0.3, 0.0), false);

/// How a split cone is placed before it is asked.
#[derive(Clone, Copy, Debug)]
enum SplitPose {
    AsBuilt,
    /// Turned 0.7 about a generic axis off the origin.
    Turned,
    /// Moved a hundred units from the origin.
    Out,
    /// Mirrored across a generic plane: its rows are minted again.
    Mirrored,
    /// Moved off the dyadic grid, by `(1/3, −1/7, 1/11)`.
    OffGrid,
    /// Turned `1/3` about a generic axis through a point off the dyadic
    /// grid, then moved off it as [`SplitPose::OffGrid`] is: no angle,
    /// sine, axis or shift on the grid.
    NonDyadic,
}

const SPLIT_POSES: [SplitPose; 4] = [
    SplitPose::AsBuilt,
    SplitPose::Turned,
    SplitPose::Out,
    SplitPose::Mirrored,
];

/// [`SPLIT_POSES`] and [`SplitPose::NonDyadic`]: the program's poses.
const SLIVER_POSES: [SplitPose; 5] = [
    SplitPose::AsBuilt,
    SplitPose::Turned,
    SplitPose::Out,
    SplitPose::Mirrored,
    SplitPose::NonDyadic,
];

/// **A frustum split by a tilted plane, one side of it, placed**: the
/// frustum revolved a full turn about `y` (its wall two half-cones
/// meeting along the rulings at `±x`) and split.
fn split_cone<T: Scalar>(cut: SplitCone, pose: SplitPose) -> Body<T> {
    match try_split_cone(cut, pose) {
        Ok(body) => body,
        Err(SplitConeRefusal::Map(e)) => {
            panic!("the split cone is placed: the mirror refused {e:?}")
        }
        Err(SplitConeRefusal::Rows(e)) => {
            panic!("the split cone is placed: its mirror image's rows refused {e:?}")
        }
        Err(SplitConeRefusal::Split(e)) => panic!("the frustum splits: {e:?}"),
        Err(SplitConeRefusal::Moved(e)) => {
            panic!("the split cone is placed: moved, it is not a finished body: {e:?}")
        }
    }
}

/// Why a split cone was not placed: the mirror's data map refused, or
/// the mirror image's rows did not complete.
#[derive(Debug)]
enum SplitConeRefusal {
    Map(topo::TransformError),
    Rows(Vec<topo::ValidationError>),
    /// The split itself refused.
    Split(topo::splitting::SplitError),
    /// The side, moved rigidly, did not finish.
    Moved(topo::NotFinished),
}

/// [`split_cone`], with the mirror door's refusal, or its image's
/// completion refusal, handed back for a row that reads a build limit.
fn try_split_cone<T: Scalar>(
    ((r0, r1, h), (q, phi, psi), above): SplitCone,
    pose: SplitPose,
) -> Result<Body<T>, SplitConeRefusal> {
    use geom_core::{Affine3, Vec3};
    use sweep::test_support::finished;
    use topo::splitting::{SplitPart, SplitPlane, split};
    let p = |x: f64, y: f64| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero());
    let frustum = finished(
        "the frustum",
        revolved_about_y_at::<T>(
            if r1 == 0.0 {
                vec![p(0.0, 0.0), p(r0, 0.0), p(0.0, h)]
            } else {
                vec![p(0.0, 0.0), p(r0, 0.0), p(r1, h), p(0.0, h)]
            },
            Revolution::Full,
            tol(),
        ),
        tol(),
    );
    let normal = Vec3::new(phi.sin() * psi.cos(), phi.cos(), phi.sin() * psi.sin());
    let plane = SplitPlane {
        origin: Point3::new(0.0, q, 0.0).map(T::from_f64),
        normal: geom_core::UnitVec3::new(
            normal.map(T::from_f64),
            topo::PoseQueryRead::UnitNorm,
            band(),
        )
        .expect("a cut normal has a length"),
    };
    let result = split(&frustum, &plane, tol()).map_err(SplitConeRefusal::Split)?;
    let body = match if above { result.above } else { result.below } {
        SplitPart::Body(b) => b,
        SplitPart::Empty => panic!("the side carries material"),
    };
    // `moved`, with the finish's refusal handed back.
    let try_moved = |m: &Affine3<f64>| -> Result<Body<T>, SplitConeRefusal> {
        let rigid = geom_core::test_support::rigid(m, tol()).fixture_at(T::from_f64);
        let image = topo::transform_rigid(&body, &rigid).map_err(SplitConeRefusal::Map)?;
        T::finish(topo::Built::of(image), tol())
            .map(topo::AtRestBody::into_body)
            .map_err(SplitConeRefusal::Moved)
    };
    Ok(match pose {
        SplitPose::AsBuilt => body.into_body(),
        SplitPose::Turned => try_moved(&Affine3::rotation_about_axis(
            Point3::new(0.3, -0.2, 0.1),
            Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
            0.7,
        ))?,
        SplitPose::Out => try_moved(&Affine3::translation(Vec3::new(60.0, -70.0, 40.0)))?,
        SplitPose::OffGrid => try_moved(&Affine3::translation(Vec3::new(
            1.0 / 3.0,
            -1.0 / 7.0,
            1.0 / 11.0,
        )))?,
        SplitPose::NonDyadic => try_moved(
            &(Affine3::translation(Vec3::new(1.0 / 3.0, -1.0 / 7.0, 1.0 / 11.0))
                * Affine3::rotation_about_axis(
                    Point3::new(1.0 / 3.0, 2.0 / 9.0, -1.0 / 5.0),
                    Vec3::new(1.0 / 3.0, 2.0 / 3.0, 2.0 / 3.0),
                    1.0 / 3.0,
                )),
        )?,
        SplitPose::Mirrored => {
            let across = topo::Reflection::across(
                Point3::new(0.2, 0.1, -0.3).map(T::from_f64),
                Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0).map(T::from_f64),
                tol(),
            )
            .expect("a mirror plane");
            // The mirror image's rows completed, as its finish completes
            // them: a row the image cannot certify refuses here.
            let image = topo::mirror_body(&body, &across, tol()).map_err(SplitConeRefusal::Map)?;
            topo::test_support::completed(image, tol()).map_err(SplitConeRefusal::Rows)?
        }
    })
}

/// The stored ellipses of `body`'s edges.
fn section_arcs(body: &Body<f64>) -> Vec<geom::Ellipse<f64>> {
    body.edges()
        .filter_map(
            |(_, e)| match body.get_curve_geom(e.curve).unwrap().certified()?.carrier() {
                geom::Curve3::Ellipse(e) => Some(*e),
                _ => None,
            },
        )
        .collect()
}

/// **A cone's split states its section as one ellipse through its wall,
/// and as two arcs of one statement through its cap.** A full revolve's
/// wall is one band, so a cut through the wall alone leaves its section
/// one closed ellipse, one edge. The cap cut here leaves the wall's arc
/// cut by the wall's wrap edge into two, whose middles lie in adjacent
/// quadrants; each is seamed on the one axis the section decides
/// ([`geom::Ellipse::seamed_across`]), so the two are one statement or a
/// half turn apart (which end each takes is the seam's choice, not
/// pinned), never a quarter turn, as are [`CAP_CUT_TOWARD_A_RULING`]'s. Counted over 1,152 splits
/// (`a_splits_section_is_one_ellipse_through_the_wall_and_one_or_two_arcs_through_a_cap`).
/// The row reads the statements through the same restatements the
/// certificate reads (`injective`'s `one_stated_conic`), so it goes red
/// when the split's statements move and not when that reading does.
/// Asked of the `f64` body alone: a body held as enclosures stores no
/// statement.
#[test]
fn a_cones_split_states_one_ellipse_through_its_wall_and_two_arcs_of_one_statement_through_its_cap()
{
    let restated = |a: &geom::Ellipse<f64>, b: &geom::Ellipse<f64>| {
        a.restatements()
            .map(|r| geom::Curve3::Ellipse(r).same_content(&geom::Curve3::Ellipse(*b)))
    };
    for pose in SPLIT_POSES {
        for (what, cut) in [
            ("on the grid", WALL_CUT),
            ("off the grid", WALL_CUT_OFF_GRID),
        ] {
            let arcs = section_arcs(&split_cone::<f64>(cut, pose));
            assert_eq!(
                arcs.len(),
                1,
                "{what} {pose:?}: one section ellipse: {arcs:?}"
            );
        }
        let arcs = section_arcs(&split_cone::<f64>(CAP_CUT, pose));
        let [a, b] = arcs.as_slice() else {
            panic!("the cap cut {pose:?}: two section arcs: {arcs:?}")
        };
        assert!(
            restated(a, b)[..2].contains(&true),
            "the cap cut {pose:?}: one statement or a half turn: {a:?} {b:?}"
        );
        let arcs = section_arcs(&split_cone::<f64>(CAP_CUT_TOWARD_A_RULING, pose));
        let [a, b] = arcs.as_slice() else {
            panic!("the cap cut toward a ruling {pose:?}: two section arcs: {arcs:?}")
        };
        assert!(
            restated(a, b)[..2].contains(&true),
            "the cap cut toward a ruling {pose:?}: one statement or a half turn: {a:?} {b:?}"
        );
    }
}

/// **A split cone holds through its wall and out through its cap, at
/// both scalars, in every placement.** A full revolve's wall is one band,
/// so a cut through the wall alone leaves one cone face whose section is
/// one closed ellipse, and both wall cuts read `Embedded`. A cut out
/// through the top cap leaves the wall's arc cut in two by its wrap edge,
/// so the wall and the cut cap share both arcs and the vertex `V` between
/// them, where the wrap edge ends: [`CAP_CUT`]'s two are one statement
/// (`a_cones_split_states_one_ellipse_through_its_wall_and_two_arcs_of_one_statement_through_its_cap`). The wall reads its two focal
/// arcs as one run through `V` across its seam (`injective`'s
/// `shared_run`), which no one-conic reading enters, so both cap cuts read
/// `Embedded` at `f64` and at `Interval`, as built, turned, a hundred
/// units out, off the dyadic grid and mirrored, at every `ε` row (all
/// forty measured `Embedded` at 1e-12 too). Every verdict is gathered
/// before any is asserted, so a red names every leg that moved, and
/// every leg is built: a build that refuses fails the row.
#[test]
fn a_split_cone_holds_through_its_wall_and_out_through_its_cap() {
    use topo::clearance::Embedding;
    fn verdict<T: Scalar + geom_core::Certifies>(what: String, body: &Body<T>) -> (String, String) {
        let report = door(body, DEFAULT_MAX_CELL_DEPTH, BUDGET);
        println!(
            "[split cone] {what}: {:?} {:?}",
            report.verdict, report.receipt
        );
        let got = match report.verdict {
            Embedding::Embedded => "Embedded".to_owned(),
            other => format!("{other:?}"),
        };
        (what, got)
    }
    let mut read = Vec::new();
    for pose in SPLIT_POSES.into_iter().chain([SplitPose::OffGrid]) {
        for (what, cut) in [
            ("the wall cut on the grid", WALL_CUT),
            ("the wall cut off the grid", WALL_CUT_OFF_GRID),
            ("the cap cut", CAP_CUT),
            ("the cap cut toward a ruling", CAP_CUT_TOWARD_A_RULING),
        ] {
            read.push(verdict(
                format!("{what} {pose:?} at f64"),
                &split_cone::<f64>(cut, pose),
            ));
            read.push(verdict(
                format!("{what} {pose:?} at Interval"),
                &split_cone::<Interval>(cut, pose),
            ));
        }
    }
    let refused: Vec<String> = read
        .iter()
        .filter(|(_, got)| got != "Embedded")
        .map(|(what, got)| format!("{what}: {got}"))
        .collect();
    assert!(refused.is_empty(), "every leg embedded: {refused:#?}");
}

/// **A flap through a cap cut cone's wall at its two-arc vertex never
/// holds**, at either scalar. Below [`CAP_CUT`] the wall's two shared
/// section arcs meet at the vertex `V` where its wrap edge ends, the
/// corner the wall reads as one run through it
/// ([`a_split_cone_holds_through_its_wall_and_out_through_its_cap`]).
/// From `V`, in the cut cap, hangs a triangle on two struts: one into the
/// body, `0.2` in from the wall and `0.3` down, the other out through the
/// wall, `0.2` out, `0.3` down and `0.1` along it, so the flap crosses the
/// wall along a segment from `V`. The pair is found crossing (`Crossed`,
/// the certificate showing the flap changing sides of the wall beside the
/// vertex they share alone, or `Violated` by distance), not refused
/// before the crossing is reached, at both scalars, and the whole
/// body does not hold. The flap shares `V` alone with the wall, so the
/// wall's corner against it is read at a vertex the pair shares alone,
/// not as the two shared arcs' run: two faces that meet transversally
/// along both arcs cannot cross there, so the negative at the run itself
/// is the unit partner row (`injective`'s
/// `a_partner_on_a_cones_two_shared_arcs_is_parted_only_from_the_other_side`).
/// Red if a wall is certified at its two-arc vertex against a face that
/// leaves it through the wall, or if the pair is refused short of the
/// crossing.
#[test]
fn a_flap_through_a_cap_cut_cones_wall_at_its_two_arc_vertex_never_holds() {
    fn flapped<T: Scalar>() -> (Body<T>, FaceKey, FaceKey) {
        use geom_brep::EdgeCurveSpec;
        use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
        use topo::test_support::plane;

        let mut body = split_cone::<T>(CAP_CUT, SplitPose::AsBuilt);
        let face_of = |body: &Body<T>, he| {
            body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
                .unwrap()
                .face
        };
        let wall = body
            .faces()
            .map(|(k, _)| k)
            .find(|&f| matches!(surface(&body, f), Surface::Cone { .. }))
            .unwrap();
        // The wall's wrap edge: its one edge both of whose uses are the
        // wall's, its upper end the vertex the two section arcs meet at.
        let seam = body
            .edges()
            .find(|(_, e)| face_of(&body, e.he_plus) == wall && face_of(&body, e.he_minus) == wall)
            .unwrap()
            .0;
        let (a, b) = body.edge_vertices(seam).unwrap();
        let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let y = |v| mid(point(v).y);
        let v = if y(a) > y(b) { a } else { b };
        let cap = |body: &Body<T>, f: FaceKey| matches!(surface(body, f), Surface::Plane { .. });
        let h = body
            .edges()
            .flat_map(|(_, e)| [e.he_plus, e.he_minus])
            .find(|&he| {
                body.get_half_edge(he).unwrap().start == v && cap(&body, face_of(&body, he))
            })
            .unwrap();
        let p = point(v);
        let (px, py, pz) = (mid(p.x), mid(p.y), mid(p.z));
        let r = (px * px + pz * pz).sqrt();
        let (out, along) = ((px / r, pz / r), (-pz / r, px / r));
        let at = |o: f64, d: f64, a: f64| {
            Point3::new(
                T::from_f64(px + o * out.0 + a * along.0),
                T::from_f64(py - d),
                T::from_f64(pz + o * out.1 + a * along.1),
            )
        };
        let (a0, a1) = (at(-0.2, 0.3, 0.0), at(0.2, 0.3, 0.1));
        let fan = MevSite::Fan { he1: h, he2: h };
        let strut0 = body.mev_line(fan, a0, tol()).unwrap();
        let strut1 = body.mev_line(fan, a1, tol()).unwrap();
        let flap = body
            .mef(
                MefSite::Chords {
                    he1: strut0.he_minus,
                    he2: strut1.he_minus,
                },
                EdgeCurveSpec::line_between(a0, a1),
                FaceSurface::New {
                    surface: plane(&[a0, p, a1], tol()),
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol(),
            )
            .unwrap()
            .face;
        (body, wall, flap)
    }
    let (body, wall, flap) = flapped::<f64>();
    let (twin, tw, tf) = flapped::<Interval>();
    let (of, twin_of) = (
        sheet(&body, "ScaffoldAtRest"),
        sheet(&twin, "ScaffoldAtRest"),
    );
    for (scalar, pair, whole) in [
        (
            "f64",
            injective_on(&of, Some(vec![wall, flap]), BUDGET),
            injective_on(&of, None, BUDGET),
        ),
        (
            "Interval",
            injective_on(&twin_of, Some(vec![tw, tf]), BUDGET),
            injective_on(&twin_of, None, BUDGET),
        ),
    ] {
        println!(
            "[cone flap] {scalar}: pair {} {:?} | whole {} {:?}",
            class(&pair.verdict),
            pair.verdict,
            class(&whole.verdict),
            whole.verdict
        );
        assert!(
            matches!(
                pair.verdict,
                BoundVerdict::Violated(_) | BoundVerdict::Crossed(_)
            ),
            "{scalar}: the pair is found crossing, not refused before it: {:?} {:?}",
            pair.verdict,
            pair.receipt
        );
        assert!(
            !matches!(whole.verdict, BoundVerdict::Holds),
            "{scalar}: the whole body does not hold: {:?} {:?}",
            whole.verdict,
            whole.receipt
        );
    }
}

/// Cut out through the base, the side above: the section's arc ends on
/// the base rim at two vertices, and the wall is cut by its wrap edge.
const THROUGH_BASE: SplitCone = ((0.7, 0.31, 0.9), (0.1, 0.6, 0.7), true);
/// The same on dyadic sizes.
const THROUGH_BASE_ON_GRID: SplitCone = ((1.0, 0.5, 1.0), (0.1, 0.6, 0.7), true);

/// **A cone cut out through its base holds, at both scalars, in every
/// placement.** Where the section meets the base rim the wall's corner
/// of two curves has no reading, so the wall is stuck at each of those
/// two vertices; the base piece and the cut cap are each stuck at a
/// vertex of their own, where their boundary holds more than a cell
/// about it reads. No two of them are stuck at one vertex. A cell pair
/// holding the wall's vertex is certified by the wall's carrier over the
/// plane face presented at its corner there, its zero the shared arc,
/// and a pair holding the plane's vertex by the plane's carrier over the
/// wall presented along the shared edges.
///
/// Red if a pair of parts stuck at different vertices is refused
/// without a split: the wall against the base piece is then refused
/// `Departure` where it is first asked, each stuck in a cell that holds
/// the other's vertex too.
///
/// **Each placed side's census settles** ([`census_settles`]), in every
/// leg: the section's ellipse arc against the two base-rim arcs it
/// shares its ends with meets them there alone. The arc is held at an
/// anchor where its height over the base plane crests, so the slope its
/// roots are posed on straddles zero at `Interval` (ledger row F49). Red
/// where the roots are read through both sides of that slope's sign at
/// once: the census then escalates on `geom_brep::EdgePairPose::RootGap`, a gap
/// enclosure of `[0, 2.97]` far from the band. The cap cut's census is
/// [`a_cone_cut_out_through_its_cap_settles_its_census_in_every_placement`].
///
/// Every leg is placed and holds at every `ε` row, 1e-12 included:
/// there the `Interval` legs that refused `Departure` at the walk's depth
/// floor before PR 8806 (the wall stuck along its shared section edge
/// with the cut cap, which no presentation read at `Interval`) are
/// presented by the arc's focal row, and the mirror's rows are completed
/// on the grid.
#[test]
fn a_cone_cut_out_through_its_base_holds_in_every_placement() {
    use topo::clearance::Embedding;
    fn cone_faces<T: Scalar>(body: &Body<T>) -> usize {
        body.faces()
            .filter(|&(f, _)| matches!(surface(body, f), Surface::Cone { .. }))
            .count()
    }
    fn holds<T: Scalar + geom_core::Certifies>(what: &str, body: &Body<T>) {
        assert!(cone_faces(body) >= 1, "{what}: the cut leaves a cone face");
        let report = door(body, DEFAULT_MAX_CELL_DEPTH, BUDGET);
        assert!(
            matches!(report.verdict, Embedding::Embedded),
            "{what}: embedded: {:?} {:?}",
            report.verdict,
            report.receipt
        );
    }
    for pose in SPLIT_POSES {
        for (grid, cut) in [(false, THROUGH_BASE), (true, THROUGH_BASE_ON_GRID)] {
            let what = format!(
                "the base cut {} the grid {pose:?}",
                if grid { "on" } else { "off" }
            );
            let side = split_cone::<f64>(cut, pose);
            census_settles(&format!("{what} at f64"), &side);
            holds(&format!("{what} at f64"), &side);
            let twin = split_cone::<Interval>(cut, pose);
            census_settles(&format!("{what} at Interval"), &twin);
            holds(&format!("{what} at Interval"), &twin);
        }
    }
}

/// **The census settles a split cone's side**: every curved edge pair's
/// meetings are read ([`topo::validate_pseudomanifold`]).
fn census_settles<T: Scalar>(what: &str, body: &Body<T>) {
    let found =
        topo::validate_pseudomanifold(body, &topo::boolean::ContactRecords::default(), tol());
    assert!(
        found.is_ok(),
        "{what}: the census settles the side: {found:?}"
    );
}

/// **A cone cut out through its cap settles its census, at both
/// scalars, in every placement.** Its section's two arcs end on the top
/// rim and on the chord the cut leaves across the cap, in the arcs' own
/// plane, and the census reads each arc against that chord at their
/// shared ends alone. Each arc is held at an anchor where its distance
/// from the chord crests, so the slope its roots are posed on straddles
/// zero at `Interval` (ledger row F49). Red where the roots are read
/// through both sides of that slope's sign at once: the census then
/// refuses on `geom_brep::EdgePairPose::LevelArc`. Its own row beside
/// [`a_cone_cut_out_through_its_base_holds_in_every_placement`], which
/// pins the base cuts' census, so that each cut reds on its own.
#[test]
fn a_cone_cut_out_through_its_cap_settles_its_census_in_every_placement() {
    for pose in SPLIT_POSES {
        let what = format!("the cap cut {pose:?}");
        census_settles(&format!("{what} at f64"), &split_cone::<f64>(CAP_CUT, pose));
        match try_split_cone::<Interval>(CAP_CUT, pose) {
            Ok(twin) => census_settles(&format!("{what} at Interval"), &twin),
            Err(refusal) => panic!("{what} at Interval is placed: {refusal:?}"),
        }
    }
}

/// `body` with the plane of `face` turned by `angle` about its line edge
/// `hinge`, its boundary and every row left as they were
/// ([`Body::with_surface_moved_for_tests`]): the face's region turns with
/// its chart, so it stays on the hinge and leaves every other edge it is
/// bounded by. A stored body one face of which has been moved off its
/// edges, which tier 3 refuses and the certificate is asked of on
/// fixture facts ([`sheet`]).
fn tipped_about<T: Scalar>(
    body: &Body<T>,
    face: FaceKey,
    hinge: topo::EdgeKey,
    angle: f64,
) -> Body<T> {
    let at = |he| {
        let v = body.get_half_edge(he).unwrap().start;
        let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [mid(p.x), mid(p.y), mid(p.z)]
    };
    let e = body.edges().find(|&(k, _)| k == hinge).unwrap().1;
    let (p, q) = (at(e.he_plus), at(e.he_minus));
    let Surface::Plane { frame } = surface(body, face) else {
        panic!("the tipped face is a plane")
    };
    let d = {
        let w = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
        let n = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
        [w[0] / n, w[1] / n, w[2] / n]
    };
    // Rodrigues' rotation about the hinge's direction.
    let turned = |v: [f64; 3]| {
        let (c, s) = (angle.cos(), angle.sin());
        let along = d[0] * v[0] + d[1] * v[1] + d[2] * v[2];
        let across = [
            d[1] * v[2] - d[2] * v[1],
            d[2] * v[0] - d[0] * v[2],
            d[0] * v[1] - d[1] * v[0],
        ];
        [0, 1, 2].map(|i| v[i] * c + across[i] * s + d[i] * along * (1.0 - c))
    };
    let mids = |v: geom_core::Vec3<T>| [mid(v.x), mid(v.y), mid(v.z)];
    let o = frame.origin();
    let o = turned([mid(o.x) - p[0], mid(o.y) - p[1], mid(o.z) - p[2]]);
    let (n, u) = (turned(mids(frame.axis())), turned(mids(frame.u_ref())));
    let tipped = Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(o[0] + p[0], o[1] + p[1], o[2] + p[2]).map(T::from_f64),
            geom_core::Vec3::new(n[0], n[1], n[2]).map(T::from_f64),
            geom_core::Vec3::new(u[0], u[1], u[2]).map(T::from_f64),
        ),
    };
    let key = body.faces().find(|&(k, _)| k == face).unwrap().1.surface;
    body.with_surface_moved_for_tests(key, tipped)
        .expect("the face's surface")
}

/// **A base tipped up through a cut cone's wall is never read embedded,
/// and is told it crosses the wall.** [`THROUGH_BASE`]'s base piece turned
/// about the chord it shares with the cut cap, its rim side lifted: the
/// lifted base stands outside the wall, which narrows upward, so the
/// two faces cross beside the rim they share. That is a crossing INSIDE
/// a touching pair whose two parts are stuck at different vertices (the
/// wall at the two rim vertices, the base at one of its own), the pair
/// [`a_cone_cut_out_through_its_base_holds_in_every_placement`] is no
/// longer refused on at once. Going on with it splits it. The base and
/// the wall share the rim, so their cells are read by distance only to
/// clear them; the crossing is neither cleared nor certified, and a pair
/// of their cells is shown to cross by a change of side: the lifted base
/// is told `Crossed` on the base and the wall, with the side change, at both
/// scalars. It is asked as built and turned ([`SplitPose::Turned`]'s
/// motion after the tip), where neither face's frame lies along the
/// world's axes, so a rate read off the base's plane over a wall cell
/// keeps no cancellation the axes give it as built.
/// No reading convicts
/// it yet (`work/embed/` "a real crossing between faces that meet is
/// refused without a witness"). Tipped the other way the base leaves
/// the wall below its rim and crosses nothing, and is not told a
/// crossing; what it reads besides (it holds at both scalars once the
/// wall's corner at the rim is read) is not pinned here.
///
/// Red if a pair of parts stuck at different vertices is certified
/// where it is to be split, or if the carrier arm certifies a presented
/// partner without signing it: either way the lifted base reads `Holds`;
/// or if the base tipped down is told a crossing, in either pose.
///
/// No second such body is built on the lune's hollow: its pair stuck at
/// different vertices is first asked at depth 5, in cells about one
/// pole, and a cap tipped about any of its plane-to-plane edges crosses
/// its sphere half away from that pole, where the crossing is read
/// whether or not that pair is certified (sixteen tips tried, the same
/// class each with and without the defect).
#[test]
fn a_base_tipped_through_a_cut_cones_wall_never_reads_embedded() {
    // The tipped body and its base piece.
    fn tipped<T: Scalar>(angle: f64, turned: bool) -> (Body<T>, FaceKey) {
        let body = split_cone::<T>(THROUGH_BASE, SplitPose::AsBuilt);
        let plane = |f| match surface(&body, f) {
            Surface::Plane { frame } => Some(mid(frame.axis().y).abs() > 0.99),
            _ => None,
        };
        let on_the_floor = |he| {
            let v = body.get_half_edge(he).unwrap().start;
            let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            mid(p.y).abs() < 1e-9
        };
        // The chord: the one edge between two plane faces with both its
        // ends on the base's plane; the base is the level one of the two.
        let (base, chord) = body
            .edges()
            .find_map(|(ek, e)| {
                let [f, g] = topo::edge_faces(&body, ek);
                let (level_f, level_g) = (plane(f)?, plane(g)?);
                (on_the_floor(e.he_plus) && on_the_floor(e.he_minus) && (level_f != level_g))
                    .then_some((if level_f { f } else { g }, ek))
            })
            .expect("the chord between the base and the cut cap");
        let tipped = tipped_about(&body, base, chord, angle);
        if !turned {
            return (tipped, base);
        }
        // `SplitPose::Turned`'s motion, after the tip: the base's plane
        // then lies along no world axis, nor does the wall's.
        let rigid = geom_core::scalar_map::MapScalar::walked(
            &geom_core::test_support::rigid(
                &geom_core::Affine3::rotation_about_axis(
                    Point3::new(0.3, -0.2, 0.1),
                    geom_core::Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
                    0.7,
                ),
                tol(),
            ),
            &geom_core::lift::Stated(T::from_f64),
        );
        (
            topo::transform_rigid(&tipped, &rigid).expect("the tipped body turns"),
            base,
        )
    }
    fn asked<T: Scalar>(scalar: &str, angle: f64, turned: bool) -> bool {
        let (body, base) = tipped::<T>(angle, turned);
        let wall = |f| matches!(surface(&body, f), Surface::Cone { .. });
        // A cell the base and the wall share: their rim, or one of its ends.
        let report = injective_on(&sheet(&body, "Certification"), None, BUDGET);
        println!(
            "[tipped] {scalar} by {angle}, turned {turned}: {:?} {:?}",
            report.verdict, report.receipt
        );
        assert!(
            angle > 0.0 || !matches!(report.verdict, BoundVerdict::Holds),
            "{scalar}: the base lifted by {angle} never holds: {:?}",
            report.receipt
        );
        match report.verdict {
            BoundVerdict::Violated(w) => panic!(
                "{scalar}: by {angle}: told a crossing between {:?} and {:?} (the base is {base:?}); \
                 the tipped base crosses only the wall, which shares the rim with it and is never \
                 told a crossing: {w:?}",
                w.a, w.b
            ),
            BoundVerdict::Crossed(side_change) => {
                let (a, b) = side_change.faces;
                (a == base && wall(b)) || (b == base && wall(a))
            }
            _ => false,
        }
    }
    for turned in [false, true] {
        for angle in [-0.05, -0.01, 0.01, 0.05] {
            let told = [
                asked::<f64>("f64", angle, turned),
                asked::<Interval>("Interval", angle, turned),
            ];
            if angle < 0.0 && tol().eps() >= 1e-10 {
                assert_eq!(
                    told, [true; 2],
                    "lifted by {angle}, turned {turned}: told the base and the wall cross, at \
                     both scalars"
                );
            }
        }
    }
}

/// **A ball at the base cut's rim corner is never read embedded.** A
/// ball of radius 0.02 or 0.005 centred where [`THROUGH_BASE`]'s section
/// meets the base rim, the vertex the wall is stuck at, grafted in as a
/// solid of its own: it passes through the wall, the base and the cut
/// cap there. Measured at the default ε: 10 of the 16 placements read
/// `Crosses` and 6 run out of depth on the wall against the ball.
///
/// The ball shares nothing with the cone, so its crossings are decided
/// by distance and never reach the departure's stuck parts: this row
/// does not pin what a pair stuck at different vertices comes to
/// ([`a_base_tipped_through_a_cut_cones_wall_never_reads_embedded`]
/// does). What it pins is that the walk reaches the ball at all: while
/// the wall against the base was refused where it was first asked, the
/// body was refused before the ball was read. Red if a placement reads
/// `Embedded`, or none is told the crossing.
#[test]
fn a_ball_at_the_base_cuts_rim_corner_is_never_read_embedded() {
    use topo::clearance::Embedding;
    fn with_ball<T: Scalar>(cut: SplitCone, sign: f64, rho: f64) -> Body<T> {
        let mut body = split_cone::<T>(cut, SplitPose::AsBuilt);
        let ((r, _, _), (q, phi, psi), _) = cut;
        // The azimuth where the cut plane meets the base rim.
        let theta = psi + sign * (q * phi.cos() / (r * phi.sin())).acos();
        let at = geom_core::Vec3::new(r * theta.cos(), 0.0, r * theta.sin());
        let p = |y: f64, bulge: f64| (Point2::new(T::zero(), T::from_f64(y)), T::from_f64(bulge));
        let ball = topo::transform_rigid(
            &revolved_about_y_at::<T>(vec![p(-rho, 1.0), p(rho, 0.0)], Revolution::Full, tol()),
            &geom_core::RigidMotion::translation(at.map(T::from_f64)).expect("a translation"),
        )
        .expect("the ball moves");
        topo::graft_disjoint_all_keyed(&mut body, &ball).expect("the ball grafts");
        body
    }
    let mut told = 0;
    for cut in [THROUGH_BASE, THROUGH_BASE_ON_GRID] {
        for sign in [1.0, -1.0] {
            for rho in [0.02, 0.005] {
                for (scalar, verdict) in [
                    (
                        "f64",
                        door(
                            &with_ball::<f64>(cut, sign, rho),
                            DEFAULT_MAX_CELL_DEPTH,
                            BUDGET,
                        )
                        .verdict,
                    ),
                    (
                        "Interval",
                        door(
                            &with_ball::<Interval>(cut, sign, rho),
                            DEFAULT_MAX_CELL_DEPTH,
                            BUDGET,
                        )
                        .verdict,
                    ),
                ] {
                    assert!(
                        !matches!(verdict, Embedding::Embedded),
                        "{cut:?} {sign} {rho} at {scalar}: never embedded: {verdict:?}"
                    );
                    told += usize::from(matches!(verdict, Embedding::Crosses(_)));
                }
            }
        }
    }
    assert!(told > 0, "some placement is told the crossing");
}

/// **A ball through a split cylinder's wall and cut cap, at its section
/// on a ruling, crosses, at both scalars.** A rod of radius 0.7 split by
/// a tilted plane states its section as one ellipse (asserted): a full
/// revolve's wall is one band, so no ruling parts the
/// section into two arcs and no corner of two arcs is there. A ball of
/// radius 0.02 centred on the section's point on the ruling at `+x`
/// passes through the wall and the cut cap there. It reads `Crosses` at
/// the default ε; at another the walk may run out of its budget on the
/// crossing pair first, and then refuses on it, never embedded. What it
/// pins is that a crossing there is found, a grafted ball sharing no
/// cell with the rod. It does NOT pin `one_stated_conic`'s reading of two
/// arcs: the section here is one ellipse, and the row is green whatever
/// that reading answers. The body rows that go red when it admits too
/// much are [`a_nodes_corners_hold`] and
/// [`a_nodes_lens_is_parted_by_its_pencil`]; no cut cone's verdict
/// rests on it, since a cap cut's two shared arcs are read as one run
/// whether or not they are one conic.
#[test]
fn a_ball_through_a_split_cylinders_wall_and_cut_cap_at_its_section_crosses() {
    use topo::clearance::Embedding;
    const ROD: SplitCone = ((0.7, 0.7, 1.9), (0.93, 0.3, 0.7), true);
    fn with_ball<T: Scalar>() -> Body<T> {
        let mut body = split_cone::<T>(ROD, SplitPose::AsBuilt);
        // The section's point on the ruling at `+x`.
        let ((r, _, _), (q, phi, psi), _) = ROD;
        let at = geom_core::Vec3::new(r, q - phi.tan() * psi.cos() * r, 0.0);
        let rho = 0.02;
        let p = |y: f64, bulge: f64| (Point2::new(T::zero(), T::from_f64(y)), T::from_f64(bulge));
        let ball = topo::transform_rigid(
            &revolved_about_y_at::<T>(vec![p(-rho, 1.0), p(rho, 0.0)], Revolution::Full, tol()),
            &geom_core::RigidMotion::translation(at.map(T::from_f64)).expect("a translation"),
        )
        .expect("the ball moves");
        topo::graft_disjoint_all_keyed(&mut body, &ball).expect("the ball grafts");
        body
    }
    let arcs = section_arcs(&split_cone::<f64>(ROD, SplitPose::AsBuilt));
    assert_eq!(arcs.len(), 1, "one section ellipse: {arcs:?}");
    for (scalar, verdict) in [
        (
            "f64",
            door(&with_ball::<f64>(), DEFAULT_MAX_CELL_DEPTH, BUDGET).verdict,
        ),
        (
            "Interval",
            door(&with_ball::<Interval>(), DEFAULT_MAX_CELL_DEPTH, BUDGET).verdict,
        ),
    ] {
        assert!(
            matches!(
                verdict,
                Embedding::Crosses(_) | Embedding::Refused(EngineRefusal::Budget { .. })
            ),
            "the ball at the corner at {scalar}: {verdict:?}"
        );
        if tol().eps() == geom_core::tolerance::DEFAULT_EPS {
            assert!(
                matches!(verdict, Embedding::Crosses(_)),
                "the ball at the corner at {scalar}: {verdict:?}"
            );
        }
    }
}

/// **A split states its section as one ellipse through the wall, and
/// through a cap as one or two arcs of one conic, counted over 1,152
/// splits.** A frustum and a rod, each a full revolve whose wall is one
/// band, cut at six heights, three tilts and sixteen azimuths, either
/// side kept. Every cut through the wall alone states one closed
/// ellipse. A cut out through a cap states one arc, or two where the
/// wall's wrap edge cuts it. A section held on its arc is not re-seamed
/// ([`geom::Ellipse::seamed_across`]), and the split reads a wall's
/// section once, before it divides the wall, so the two arcs of each of
/// the 111 are one statement. Red where a chord reads the section again
/// over the wall as an earlier chord left it: some pairs are then two
/// statements of one locus, each held at its own anchor.
/// No split refuses. The counts are pinned as measured, so the row goes
/// red when the split's statements move, whichever way.
#[test]
fn a_splits_section_is_one_ellipse_through_the_wall_and_one_or_two_arcs_through_a_cap() {
    let (mut one, mut wall, mut cap, mut rest) = ([0usize; 2], 0usize, [0usize; 4], 0usize);
    for shape in [(0.7, 0.31, 0.9), (0.7, 0.7, 1.9)] {
        for qi in 0..6 {
            let q = 0.2 + 0.13 * f64::from(qi);
            for phi in [0.12f64, 0.3, 0.55] {
                for k in 0..16 {
                    let psi = 0.05 + TAU * f64::from(k) / 16.0;
                    for above in [true, false] {
                        let cut: SplitCone = (shape, (q, phi, psi), above);
                        // A split that refuses, or one that states another
                        // count of section arcs (a side with none, a cut
                        // through both caps), is the rest.
                        let arcs = std::panic::catch_unwind(|| {
                            section_arcs(&split_cone::<f64>(cut, SplitPose::AsBuilt))
                        });
                        let (r0, r1, h) = shape;
                        let n = (phi.sin() * psi.cos(), phi.cos(), phi.sin() * psi.sin());
                        // The plane meets the wall alone where the section's
                        // height on the wall lies inside the wall's at every
                        // azimuth.
                        let wall_alone = (0..720).all(|i| {
                            let th = TAU * f64::from(i) / 720.0;
                            let (c, slope) = (n.0 * th.cos() + n.2 * th.sin(), (r1 - r0) / h);
                            let y = (n.1 * q - c * r0) / (n.1 + c * slope);
                            y > 0.0 && y < h
                        });
                        let (a, b) = match arcs.as_deref() {
                            Ok([_]) => {
                                one[usize::from(!wall_alone)] += 1;
                                continue;
                            }
                            Ok([a, b]) => (a, b),
                            _ => {
                                rest += 1;
                                continue;
                            }
                        };
                        let restated = a.restatements().map(|r| {
                            geom::Curve3::Ellipse(r).same_content(&geom::Curve3::Ellipse(*b))
                        });
                        let exchanged = a.semi_axes() == (b.semi_v(), b.semi_u());
                        let kind = match restated {
                            [true, false, false, false] => 0,
                            [false, true, false, false] => 1,
                            [false, false, false, false] if exchanged => 2,
                            _ => 3,
                        };
                        if kind == 3 {
                            // One locus: each point of `a` on `b`'s.
                            let kb = geom::Curve3::Ellipse(*b);
                            let kb = kb.conic().unwrap();
                            for i in 0..16 {
                                let t = TAU * f64::from(i) / 16.0;
                                let p = geom::Conic::point_at(a, t);
                                let (level, _) = kb.level_at(p);
                                let height = kb.height_of(p);
                                assert!(
                                    level.abs() <= 1e-13 && height.abs() <= 1e-13,
                                    "two arcs' statements of one locus: level {level:e}, \
                                     height {height:e}"
                                );
                            }
                        }
                        if wall_alone {
                            wall += 1;
                        } else {
                            cap[kind] += 1;
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        (one, wall, cap, rest),
        ([864, 177], 0, [111, 0, 0, 0], 0),
        "one ellipse [through the wall alone, through a cap]; two arcs through the wall alone; \
         two arcs through a cap [one seam, a half turn, a quarter turn, other]; the rest"
    );
}

/// **A section's seam is chosen, never decided: a cut whose arc's
/// middle lies on a seam rule's tie still splits at `Interval`.** Either
/// end of a section's seam axis states the one ellipse, so the end is
/// picked on its sign alone and a straddle keeps the stored seam
/// ([`geom::Ellipse::seamed_across`]); a straddle hulled into the two
/// seams' union refuses the minted edge's parameter span. Each cut here
/// refused so under a rule that took the seam through `select_le_zero`
/// with its tie an eighth turn off a vertex: the rod cut toward the
/// azimuth π/8 and the pencil cut toward −π/4, whose arcs' middles lie
/// on that tie line (the per-arc rule split the pencil cut), and a
/// near-circular rod section (a tilt of 3e-8), whose seam axis was taken
/// through the semi-axes' straddling difference. Both sides of each
/// split at both scalars; every leg is asked before any is asserted.
#[test]
fn a_section_seam_is_chosen_without_refusing_at_interval() {
    // Pinned red at the least ε since PR 9580 moved it from 1e-12 to
    // 1.37e-12: the pencil's cut toward −π/4 at `Interval` leaves its loop's
    // self-meeting undecided there, as the pencil's cut does; at 1e-12 it
    // holds (`work/embedchart/a-pencils-cut-moved-leaves-its-loop-self-meeting-undecided-at-the-least-eps.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a section seam is chosen without refusing at interval",
        &[
            "LoopSelfMeetingUndecided { face: FaceKey(8v3), loop: LoopKey(8v3)",
            "parts: [Edge(EdgeKey(10v5)), Edge(EdgeKey(14v1))]",
        ],
        a_section_seam_is_chosen_without_refusing_at_interval_row,
    );
}

/// The row [`a_section_seam_is_chosen_without_refusing_at_interval`] runs, under its pin.
fn a_section_seam_is_chosen_without_refusing_at_interval_row() {
    let rod = |cut: (f64, f64, f64), above: bool| -> SplitCone { ((0.7, 0.7, 1.9), cut, above) };
    let mut refused = Vec::new();
    let mut ask = |what: String, built: Result<(), String>| {
        if let Err(e) = built {
            refused.push(format!("{what}: {e}"));
        }
    };
    for above in [true, false] {
        for (what, cut) in [
            (
                "the rod cut toward π/8",
                rod((0.9, 0.3, core::f64::consts::FRAC_PI_8), above),
            ),
            ("the near-circular rod cut", rod((0.9, 3e-8, 0.7), above)),
        ] {
            ask(
                format!("{what}, above {above}, at f64"),
                try_split_cone::<f64>(cut, SplitPose::AsBuilt)
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}")),
            );
            ask(
                format!("{what}, above {above}, at Interval"),
                try_split_cone::<Interval>(cut, SplitPose::AsBuilt)
                    .map(|_| ())
                    .map_err(|e| format!("{e:?}")),
            );
        }
        let cut = (1.0, 0.4, -core::f64::consts::FRAC_PI_4);
        ask(
            format!("the pencil cut toward −π/4, above {above}, at f64"),
            pencil_cut::<f64>(cut, above)
                .map(|_| ())
                .map_err(|e| format!("{e:?}")),
        );
        ask(
            format!("the pencil cut toward −π/4, above {above}, at Interval"),
            pencil_cut::<Interval>(cut, above)
                .map(|_| ())
                .map_err(|e| format!("{e:?}")),
        );
    }
    assert!(refused.is_empty(), "every leg splits: {refused:#?}");
}

// --------------------- a cone's line corner: its section arc at a rim

/// A near-flat frustum cut out through its base, on dyadic sizes, the
/// tilt toward `+x`: the side above is the wall, the top cap, the cut
/// cap and a piece of the base, and the section's arc ends on the base
/// rim at two vertices.
const BASE_CUT_NEAR_FLAT: SplitCone = ((2.0, 0.5, 0.1), (0.05, 0.03, 0.0), true);
/// The same on sizes that are no dyadic numbers.
const BASE_CUT_NEAR_FLAT_OFF_GRID: SplitCone = ((1.9, 0.47, 0.11), (0.052, 0.031, 0.0), true);
/// The upright cone of
/// `reach_cone_split::an_upright_cone_splits_at_every_pose_through_its_apex_faces`
/// under that row's cut through `y = 0.15` at tilt 0.5, azimuth 0: the
/// side above holds the apex and is the wall, the cut cap and a piece of
/// the base.
const BASE_CUT_UPRIGHT: SplitCone = ((1.0, 0.0, 1.0), (0.15, 0.5, 0.0), true);
/// An upright cone on sizes that are no dyadic numbers, the tilt at a
/// generic azimuth.
const BASE_CUT_UPRIGHT_OFF_GRID: SplitCone = ((0.93, 0.0, 1.07), (0.17, 0.47, 0.53), true);

/// The off-grid near-flat cut tilted toward azimuth 1.0, where the
/// wall's wrap edge crosses the section and not the kept rim.
const BASE_CUT_WRAPPED: SplitCone = ((1.9, 0.47, 0.11), (0.052, 0.031, 1.0), true);
/// The same tilted toward azimuth 0.4, where the wrap edge ends on the
/// kept rim 0.09 of a radian from one of the section's rim vertices.
const BASE_CUT_BESIDE_THE_WRAP: SplitCone = ((1.9, 0.47, 0.11), (0.052, 0.031, 0.4), true);

/// The two points where a cut out through the base meets the base rim,
/// in the frame the cone is built in.
fn rim_corners(((r0, _, _), (q, phi, psi), _): SplitCone) -> [geom_core::Vec3<f64>; 2] {
    // The plane meets `y = 0` in a line at `d` from the axis.
    let d = q / phi.tan();
    let w = (r0 * r0 - d * d).sqrt();
    let (c, s) = (psi.cos(), psi.sin());
    [
        geom_core::Vec3::new(d * c - w * s, 0.0, d * s + w * c),
        geom_core::Vec3::new(d * c + w * s, 0.0, d * s - w * c),
    ]
}

/// What a split cone's `Interval` twin reads at `ε` finer than `1e-11`,
/// pinned leg by leg as measured at `1e-12`
/// (`work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md`).
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fine {
    /// The twin is not built: the split, the move's finish or the mirror
    /// image's rows refuse.
    Unbuilt,
    Embedded,
    /// Refused `Uncertified { Departure }`.
    Departure,
}

/// A split cone's `Interval` twin. At `ε` of `1e-11` and coarser it is
/// built, and the row fails here otherwise. Finer, a leg pinned
/// [`Fine::Unbuilt`] that does not build is SKIPPED, printed with what
/// stopped it, and answers `None`: the row asserts nothing of it. A leg
/// pinned unbuilt that builds, and one pinned built that does not, fail.
fn twin(cut: SplitCone, pose: SplitPose, fine: Fine) -> Option<Body<Interval>> {
    if tol().eps() >= 1e-11 {
        return Some(split_cone::<Interval>(cut, pose));
    }
    match (try_split_cone::<Interval>(cut, pose), fine) {
        (Err(stopped), Fine::Unbuilt) => {
            let stopped = format!("{stopped:?}");
            println!(
                "[SKIPPED] {cut:?}, {pose:?} at Interval, ε = {:e}: not built \
                 (work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md): {}",
                tol().eps(),
                stopped.chars().take(240).collect::<String>()
            );
            None
        }
        (Err(stopped), _) => {
            panic!("{cut:?}, {pose:?} at Interval is pinned built ({fine:?}): {stopped:?}")
        }
        (Ok(_), Fine::Unbuilt) => {
            panic!("{cut:?}, {pose:?} at Interval is pinned unbuilt and builds: pin what it reads")
        }
        (Ok(body), _) => Some(body),
    }
}

impl Fine {
    /// What a leg pinned `self` must read at the running `ε`: `Embedded`
    /// at `1e-11` and coarser, where every twin is built; finer, the pin.
    fn now(self) -> Self {
        if tol().eps() >= 1e-11 {
            Self::Embedded
        } else {
            self
        }
    }

    /// Whether `read` ([`interval_read`]) is what `self` pins.
    fn holds(self, read: &str) -> bool {
        match self {
            Self::Unbuilt => read == "Unbuilt",
            Self::Embedded => read == "Embedded",
            Self::Departure => read.starts_with("Uncertified Departure"),
        }
    }
}

/// What a split cone's `Interval` twin reads: its [`door_class`], or
/// `Unbuilt` where it is not built
/// (`work/pcert/an-interval-base-cut-of-a-cone-does-not-build-at-1e-12.md`).
fn interval_read(cut: SplitCone, pose: SplitPose) -> String {
    match try_split_cone::<Interval>(cut, pose) {
        Ok(twin) => door_class(&twin),
        Err(stopped) => {
            let stopped = format!("{stopped:?}");
            println!(
                "[unbuilt] {cut:?}, {pose:?} at Interval, ε = {:e}: {}",
                tol().eps(),
                stopped.chars().take(240).collect::<String>()
            );
            "Unbuilt".to_owned()
        }
    }
}

/// Every leg of `legs` whose `Interval` twin does not read its pin
/// ([`Fine::now`]), named with what it reads: gathered whole, so a red
/// names every leg that moved.
fn moved_legs(legs: &[(String, SplitCone, SplitPose, Fine)]) -> Vec<String> {
    legs.iter()
        .filter_map(|&(ref what, cut, pose, fine)| {
            let read = interval_read(cut, pose);
            (!fine.now().holds(&read)).then(|| {
                format!(
                    "{what} at Interval, ε = {:e}: pinned {:?}, reads {read}",
                    tol().eps(),
                    fine.now()
                )
            })
        })
        .collect()
}

/// **A cone cut out through its base is embedded, and its corner at
/// the rim has a reading.** Five cuts ([`BASE_CUT_NEAR_FLAT`],
/// [`BASE_CUT_UPRIGHT`] and each on sizes off the dyadic grid, and
/// [`BASE_CUT_BESIDE_THE_WRAP`]), each as built, turned, a hundred units
/// out and mirrored, at `f64` and at `Interval`: forty bodies, every one
/// `Embedded`. At each rim
/// vertex the wall is beside the base across the rim, and the wall's
/// corner there, the rim's arc and the section arc, is read by the rim's
/// line with the arc's focal image leaving it.
///
/// **What rests on the reading, traced.** With no reading at that
/// corner the wall is `Structural` in its whole-face cell, the base is
/// too, and the pair is refused there before any split: all forty
/// refuse `Departure`. What follows is the first four cuts' route; the
/// fifth's is below. With the reading the wall answers `Local` in
/// that cell and the walk splits. In the cell at a rim vertex the
/// base's carrier is then signed over the wall's line-corner rectangle,
/// which is what fires first; the wall's carrier over the base's own
/// corner would certify one split later. So at `f64` the verdicts rest
/// on the corner HAVING a reading, and on its rectangle only where the
/// second route does not certify: the eight `Interval` legs turned and
/// mirrored, the only ones that move when the rectangle is put on the
/// rim's other side (and the arc's leaving, [`leaves_line`]'s, is what
/// refuses that rectangle everywhere else).
///
/// The `f64` legs are held at every `ε`. The `Interval` legs are held
/// `Embedded` at `1e-11` and coarser; finer, each is held to what it
/// reads at `1e-12` ([`Fine`]), unbuilt included, every leg gathered
/// before any is asserted so a red names each that moved. There the
/// upright cones' legs are all `Embedded`; the near-flat cones' unbuilt
/// legs are not built (their rows' envelopes escalate); beside the wrap,
/// as built and far out, and wrapped, as built, refuse `Departure`
/// across an edge of the other face and a plane.
///
/// **Where the wall's wrap edge ends on the kept rim**, tilted toward
/// azimuth 0.4 ([`BASE_CUT_BESIDE_THE_WRAP`]), the section is one arc
/// and the rim is two arcs, the wall and the base piece sharing both
/// and the wrap edge's vertex between them. Every pose is `Embedded` at
/// both scalars too at `1e-11` and coarser, by either of two readings. The base reads that
/// corner as the rim's circle on through the vertex, and the wall's
/// carrier signs it. Or the wall's cell at that vertex is clear of the
/// section arc, which leaves the vertex beside it the long way round:
/// read piece by piece (`containment::arc_distance_floor`),
/// not by the cover of its sector, which holds that cell. The wall is
/// then presented by its chart's lines, and `departure`'s carrier arm
/// signs it by the base's carrier, zero on the rim alone.
///
/// **Where the wrap edge crosses the section**, tilted toward azimuth
/// 1.0 ([`BASE_CUT_WRAPPED`]), the section is two arcs, the wall and the
/// cut cap sharing both and the vertex between them. The wall reads its
/// two focal arcs as one run through that vertex across its seam
/// (`injective`'s `shared_run`), and every pose is `Embedded` at both
/// scalars at `1e-11` and coarser.
#[test]
fn a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim() {
    use Fine::{Departure, Embedded, Unbuilt};
    let (mut moved, mut legs) = (Vec::new(), Vec::new());
    // Each cut's `Interval` legs finer than `1e-11`, in `SPLIT_POSES`'
    // order.
    for (cut, faces, fine) in [
        (BASE_CUT_NEAR_FLAT, 4, [Unbuilt; 4]),
        (
            BASE_CUT_NEAR_FLAT_OFF_GRID,
            4,
            [Embedded, Unbuilt, Embedded, Unbuilt],
        ),
        (BASE_CUT_UPRIGHT, 3, [Embedded; 4]),
        (BASE_CUT_UPRIGHT_OFF_GRID, 3, [Embedded; 4]),
        (
            BASE_CUT_BESIDE_THE_WRAP,
            4,
            [Departure, Unbuilt, Departure, Unbuilt],
        ),
        (BASE_CUT_WRAPPED, 4, [Departure, Unbuilt, Unbuilt, Unbuilt]),
    ] {
        let arcs = if cut == BASE_CUT_WRAPPED { 2 } else { 1 };
        for (pose, fine) in SPLIT_POSES.into_iter().zip(fine) {
            let what = format!("{cut:?}, {pose:?}");
            let body = split_cone::<f64>(cut, pose);
            assert_eq!(body.faces().count(), faces, "{what}");
            assert_eq!(section_arcs(&body).len(), arcs, "{what}: its section arcs");
            if door_class(&body) != "Embedded" {
                moved.push(format!("{what} at f64: {}", door_class(&body)));
            }
            legs.push((what, cut, pose, fine));
        }
    }
    moved.extend(moved_legs(&legs));
    assert!(moved.is_empty(), "every leg reads its pin: {moved:#?}");
}

/// The upright cone of [`BASE_CUT_UPRIGHT`] under that census row's cut
/// through `y = 0.75` at tilt 0.7 and azimuth `8 × 0.53`, the side
/// BELOW: the wall, the cut cap and the base, the section one arc.
const STEEP_CUT_BELOW: SplitCone = ((1.0, 0.0, 1.0), (0.75, 0.7, 8.0 * 0.53), false);

/// **The side of a cone below a steep cut is embedded by its line
/// corner, whatever the walk does with a pair of two stuck parts.**
/// [`STEEP_CUT_BELOW`] as built, turned, a hundred units out and
/// mirrored, at `f64` and at `Interval`: eight bodies `Embedded`.
///
/// **This is the unit's one body pin that does not depend on the
/// both-stuck return**
/// (`work/embed/an-unread-corner-is-typed-structural-in-a-cell-that-a-split-would-decide.md`).
/// The base cuts of
/// [`a_cone_cut_out_through_its_base_is_embedded_by_its_line_corner_at_the_rim`]
/// hold without the cone's line corner once that return splits, by the
/// wall's carrier over the base's own corner; the day it is fixed they
/// hold without the unit. Four of these eight do not, the legs as built
/// and a hundred units out at either scalar: with no line corner each
/// runs out of depth, the return in or switched to a split, and so it
/// does with the corner's rectangle put on the rim's other side, which
/// no leg of the base cuts at `f64` notices. The legs turned and
/// mirrored are `Embedded` without the unit. Measured; the body as built
/// is the census solid of
/// `reach_cone_split::an_upright_cone_splits_at_every_pose_through_its_apex_faces`
/// that, of 1,243, needs the corner so (it is counted there twice). Red
/// with no line arm on a cone, and with the rectangle's side exchanged.
///
/// Finer than `1e-11` the `Interval` legs are held to what they read at
/// `1e-12` ([`Fine`]): as built and turned `Embedded`, far out refused
/// `Departure` across an edge of the other face and a plane, mirrored
/// not built (its rows' envelope escalates), each asserted.
#[test]
fn a_cone_below_a_steep_cut_is_embedded_by_its_line_corner_alone() {
    use Fine::{Departure, Embedded, Unbuilt};
    let fine = [Embedded, Embedded, Departure, Unbuilt];
    let mut legs = Vec::new();
    for (pose, fine) in SPLIT_POSES.into_iter().zip(fine) {
        let what = format!("{STEEP_CUT_BELOW:?}, {pose:?}");
        let body = split_cone::<f64>(STEEP_CUT_BELOW, pose);
        assert_eq!(body.faces().count(), 3, "{what}");
        assert_eq!(section_arcs(&body).len(), 1, "{what}: one section arc");
        assert_eq!(door_class(&body), "Embedded", "{what} at f64");
        legs.push((what, STEEP_CUT_BELOW, pose, fine));
    }
    let moved = moved_legs(&legs);
    assert!(moved.is_empty(), "every leg reads its pin: {moved:#?}");
}

/// `body` with a ball of radius `rho` about `at` grafted in as a second
/// solid.
fn with_ball_at<T: Scalar>(mut body: Body<T>, at: geom_core::Vec3<f64>, rho: f64) -> Body<T> {
    let p = |y: f64, bulge: f64| (Point2::new(T::zero(), T::from_f64(y)), T::from_f64(bulge));
    let ball = topo::transform_rigid(
        &revolved_about_y_at::<T>(vec![p(-rho, 1.0), p(rho, 0.0)], Revolution::Full, tol()),
        &geom_core::RigidMotion::translation(at.map(T::from_f64)).expect("a translation"),
    )
    .expect("the ball moves");
    topo::graft_disjoint_all_keyed(&mut body, &ball).expect("the ball grafts");
    body
}

/// **A ball through a cut cone's wall at a rim vertex is found, or
/// refused, and never embedded.** The ball is centred on the vertex
/// where the section arc ends on the base rim, so it passes through the
/// wall, the base and the cut cap beside the corner the wall's line
/// reading reads. Every placement reaches the crossing and reads
/// `Crosses` at both scalars and every ε: the near-flat cone's first rim
/// vertex under a ball of radius 0.005, the off-grid upright cone's
/// first under 0.02 and second under 0.005, and the dyadic upright
/// cone's first under 0.02. The dyadic one ran out of depth before the
/// crossing while the walk's depth floor was one count per pair; each
/// cell's own floor reaches it (`topo::clearance`'s `at_depth_budget`).
///
/// **This is no negative of the line corner's reading.** The ball is a
/// second solid: its pairs with the wall share no cell and are found by
/// distance, no line-corner presentation is read for them, and the row
/// is green with that presentation's side exchanged. What it pins is
/// that a crossing beside the corner is found on a body the unit makes
/// `Embedded` without the ball, so the unit does not hide it. The
/// reading's own negative is the unit fixture
/// `injective::focal_rows::a_fold_through_a_cones_reflex_corner_at_a_rim_is_not_certified`:
/// no kernel door builds a crossing through a shared corner.
///
/// Finer than `1e-11` the near-flat cone's `Interval` twin is not built
/// and its leg is skipped, printed ([`twin`]).
#[test]
fn a_ball_through_a_cut_cones_wall_at_its_rim_corner_never_reads_embedded() {
    use topo::clearance::Embedding;
    for (cut, corner, rho, fine) in [
        (BASE_CUT_NEAR_FLAT, 0, 0.005, Fine::Unbuilt),
        (BASE_CUT_UPRIGHT_OFF_GRID, 0, 0.02, Fine::Departure),
        (BASE_CUT_UPRIGHT_OFF_GRID, 1, 0.005, Fine::Departure),
        (BASE_CUT_UPRIGHT, 0, 0.02, Fine::Embedded),
    ] {
        let at = rim_corners(cut)[corner];
        let read = [
            Some((
                "f64",
                door(
                    &with_ball_at(split_cone::<f64>(cut, SplitPose::AsBuilt), at, rho),
                    DEFAULT_MAX_CELL_DEPTH,
                    BUDGET,
                )
                .verdict,
            )),
            twin(cut, SplitPose::AsBuilt, fine).map(|cone| {
                (
                    "Interval",
                    door(&with_ball_at(cone, at, rho), DEFAULT_MAX_CELL_DEPTH, BUDGET).verdict,
                )
            }),
        ];
        for (scalar, verdict) in read.into_iter().flatten() {
            let what = format!("{cut:?}, a ball of {rho} at rim vertex {corner}, at {scalar}");
            assert!(
                matches!(verdict, Embedding::Crosses(_)),
                "{what}: {verdict:?}"
            );
        }
    }
}

/// **A pencil, cut**: a cylinder of radius 0.5 and height 1 with a
/// coaxial frustum to radius 0.2 over 0.6 on its top, one revolved
/// profile, split by the plane through `(0, q, 0)` tilted as a
/// [`SplitCone`]'s, one side of it. A plane that crosses the seam circle
/// between the two walls cuts the cylinder in an arc of one ellipse and
/// the cone in an arc of another, and its cap is bounded by both,
/// meeting at two vertices on the seam circle.
fn pencil_cut<T: Scalar>(
    (q, phi, psi): (f64, f64, f64),
    above: bool,
) -> Result<topo::AtRestBody<T>, topo::splitting::SplitError> {
    use sweep::test_support::finished;
    use topo::splitting::{SplitPart, SplitPlane, split};
    let p = |x: f64, y: f64| (Point2::new(T::from_f64(x), T::from_f64(y)), T::zero());
    let pencil = finished(
        "the pencil",
        revolved_about_y_at::<T>(
            vec![
                p(0.0, 0.0),
                p(0.5, 0.0),
                p(0.5, 1.0),
                p(0.2, 1.6),
                p(0.0, 1.6),
            ],
            Revolution::Full,
            tol(),
        ),
        tol(),
    );
    let normal = geom_core::Vec3::new(phi.sin() * psi.cos(), phi.cos(), phi.sin() * psi.sin());
    let plane = SplitPlane {
        origin: Point3::new(0.0, q, 0.0).map(T::from_f64),
        normal: geom_core::UnitVec3::new(
            normal.map(T::from_f64),
            topo::PoseQueryRead::UnitNorm,
            band(),
        )
        .expect("a cut normal has a length"),
    };
    let result = split(&pencil, &plane, tol())?;
    match if above { result.above } else { result.below } {
        SplitPart::Body(b) => Ok(b),
        SplitPart::Empty => panic!("the side carries material"),
    }
}

/// **A pencil's cut holds on both sides of its wall's seam, in every
/// pose.** The pencil cut across its seam circle, under four tilts, both
/// sides: the cut cap's boundary runs from the cylinder's section ellipse
/// onto the cone's at a vertex on the seam circle, the two stated as two
/// ellipses of different semi-axes (asserted). Below each cut the
/// cylinder's section ellipse is cut by the wall's own seam into two
/// arcs, both shared with the cap, meeting at a straight angle that
/// `one_conic` does not confirm: the cap reads its corner there as one
/// run of the two, and the wall, on its periodic chart, reads it as one
/// run too, the second arc lifted by the turn that puts it on the seam
/// vertex ([`topo`]'s `shared_run`). Every body is `Embedded`, at `f64`
/// and at `Interval`, as built, turned about a generic axis, a hundred
/// units off, moved off the dyadic grid and mirrored across a generic
/// plane: red if a cylinder's corner of two shared arcs is read by no
/// run, as each body below the cut then refuses `Departure` at once on
/// the wall and the cap.
#[test]
fn a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose() {
    // Pinned red at the least ε since PR 9580 moved it from 1e-12 to
    // 1.37e-12: there a moved pose's loop meets itself undecided, its
    // margin about ±2e-12 against a zero of 1.37e-12; at 1e-12 it holds
    // (`work/embedchart/a-pencils-cut-moved-leaves-its-loop-self-meeting-undecided-at-the-least-eps.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a pencils cut holds on both sides of its walls seam in every pose",
        &[
            "moved is not a finished body: NotFinished { findings: [LoopSelfMeetingUndecided { face: FaceKey(8v3)",
            "parts: [Edge(EdgeKey(10v5)), Edge(EdgeKey(14v1))]",
        ],
        a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose_row,
    );
}

/// The row [`a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose`] runs, under its pin.
fn a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose_row() {
    use geom_core::{Affine3, Vec3};
    use topo::clearance::Embedding;
    /// The five poses of `b`: as built, turned, far, off the grid,
    /// mirrored.
    fn poses<T: Scalar>(b: &topo::AtRestBody<T>) -> Vec<(&'static str, Body<T>)> {
        let mut poses: Vec<(&'static str, Body<T>)> = turned_and_far()
            .into_iter()
            .chain([(
                "moved off the dyadic grid",
                Some(Affine3::translation(Vec3::new(
                    1.0 / 3.0,
                    -1.0 / 7.0,
                    1.0 / 11.0,
                ))),
            )])
            .map(|(pose, m)| (pose, in_pose(b.clone(), m.as_ref())))
            .collect();
        poses.push((
            "mirrored across a generic plane",
            mirrored_generically(&b.clone().into_body()),
        ));
        poses
    }
    fn holds<T: Scalar + geom_core::Certifies>(what: &str, b: &topo::AtRestBody<T>) {
        for (pose, body) in poses(b) {
            let report = door(&body, DEFAULT_MAX_CELL_DEPTH, BUDGET);
            assert!(
                matches!(report.verdict, Embedding::Embedded),
                "{what}, {pose}: embedded: {:?} {:?}",
                report.verdict,
                report.receipt
            );
        }
    }
    for cut in [
        (1.0, 0.4, 0.0),
        (1.0, 0.4, 0.7),
        (1.02, 0.5, 0.7),
        (0.97, 0.3, 1.3),
    ] {
        for above in [true, false] {
            let what = format!("the pencil cut {cut:?}, above {above}");
            let body = pencil_cut::<f64>(cut, above).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            let semis: BTreeSet<(u64, u64)> = section_arcs(&body.clone().into_body())
                .iter()
                .map(|e| {
                    let (a, b) = (e.semi_u(), e.semi_v());
                    (a.max(b).to_bits(), a.min(b).to_bits())
                })
                .collect();
            assert!(
                semis.len() >= 2,
                "{what}: its section arcs are of two ellipses: {semis:?}"
            );
            holds(&what, &body);
            let what = format!("{what} at Interval");
            let twin =
                pencil_cut::<Interval>(cut, above).unwrap_or_else(|e| panic!("{what}: {e:?}"));
            holds(&what, &twin);
        }
    }
}

/// **A flap through a pencil cut's wall at its seam vertex never
/// holds**, at either scalar. Below the cut `(1, 0.4, 0.7)` of
/// [`a_pencils_cut_holds_on_both_sides_of_its_walls_seam_in_every_pose`],
/// the wall's two shared section arcs meet at the seam vertex `V`, the
/// corner the wall reads as one run through it. From `V`, in the cut
/// cap, hangs a triangle on two struts: one into the body, `0.3` in from
/// the wall and `0.3` down, the other out through the wall, `0.2` out,
/// `0.3` down and `0.1` along it, so the flap crosses the wall along a
/// segment from `V`. The flap shares `V` alone with the wall, so the
/// wall's corner there is read at a vertex the pair shares alone
/// (`alone_run`), not as the two shared arcs' run: this row pins that
/// path at a seam vertex, beside that row's holds. Red if a wall is
/// certified at its seam vertex against a face that leaves it through the
/// wall.
#[test]
fn a_flap_through_a_pencil_cuts_wall_at_its_seam_vertex_never_holds() {
    // Pinned red at the least ε since PR 9580 moved it from 1e-12 to
    // 1.37e-12: the cut leaves its loop's self-meeting undecided there, as
    // the pencil's cut does; at 1e-12 it holds (`work/embedchart/a-pencils-cut-moved-leaves-its-loop-self-meeting-undecided-at-the-least-eps.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &[test_utils::least_eps()],
        "a flap through a pencil cuts wall at its seam vertex never holds",
        &[
            "the cut splits: Finish(ResultNotAtRest",
            "LoopSelfMeetingUndecided { face: FaceKey(8v3), loop: LoopKey(8v3)",
            "parts: [Edge(EdgeKey(10v5)), Edge(EdgeKey(14v1))]",
        ],
        a_flap_through_a_pencil_cuts_wall_at_its_seam_vertex_never_holds_row,
    );
}

/// The row [`a_flap_through_a_pencil_cuts_wall_at_its_seam_vertex_never_holds`] runs, under its pin.
fn a_flap_through_a_pencil_cuts_wall_at_its_seam_vertex_never_holds_row() {
    fn flapped<T: Scalar>() -> (Body<T>, FaceKey, FaceKey) {
        use geom_brep::EdgeCurveSpec;
        use topo::construction::{Construct, FaceSurface, MefSite, MevSite};
        use topo::test_support::plane;

        let mut body = pencil_cut::<T>((1.0, 0.4, 0.7), false)
            .expect("the cut splits")
            .into_body();
        let face_of = |body: &Body<T>, he| {
            body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
                .unwrap()
                .face
        };
        let wall = body
            .faces()
            .map(|(k, _)| k)
            .find(|&f| matches!(surface(&body, f), Surface::Cylinder { .. }))
            .unwrap();
        // The wall's seam: its one edge both of whose uses are the wall's,
        // its end on the cut the vertex the two section arcs meet at.
        let seam = body
            .edges()
            .find(|(_, e)| face_of(&body, e.he_plus) == wall && face_of(&body, e.he_minus) == wall)
            .unwrap()
            .0;
        let (a, b) = body.edge_vertices(seam).unwrap();
        let ends = [a, b];
        let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let y = |v| mid(point(v).y);
        let v = if y(ends[0]) > y(ends[1]) {
            ends[0]
        } else {
            ends[1]
        };
        let cap = |body: &Body<T>, f: FaceKey| matches!(surface(body, f), Surface::Plane { .. });
        let h = body
            .edges()
            .flat_map(|(_, e)| [e.he_plus, e.he_minus])
            .find(|&he| {
                body.get_half_edge(he).unwrap().start == v && cap(&body, face_of(&body, he))
            })
            .unwrap();
        let p = point(v);
        let (px, py, pz) = (mid(p.x), mid(p.y), mid(p.z));
        let r = (px * px + pz * pz).sqrt();
        let (out, along) = ((px / r, pz / r), (-pz / r, px / r));
        let at = |o: f64, d: f64, a: f64| {
            Point3::new(
                T::from_f64(px + o * out.0 + a * along.0),
                T::from_f64(py - d),
                T::from_f64(pz + o * out.1 + a * along.1),
            )
        };
        let (a0, a1) = (at(-0.3, 0.3, 0.0), at(0.2, 0.3, 0.1));
        let fan = MevSite::Fan { he1: h, he2: h };
        let strut0 = body.mev_line(fan, a0, tol()).unwrap();
        let strut1 = body.mev_line(fan, a1, tol()).unwrap();
        let flap = body
            .mef(
                MefSite::Chords {
                    he1: strut0.he_minus,
                    he2: strut1.he_minus,
                },
                EdgeCurveSpec::line_between(a0, a1),
                FaceSurface::New {
                    surface: plane(&[a0, p, a1], tol()),
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol(),
            )
            .unwrap()
            .face;
        (body, wall, flap)
    }
    let (body, wall, flap) = flapped::<f64>();
    let (twin, tw, tf) = flapped::<Interval>();
    let (of, twin_of) = (
        sheet(&body, "ScaffoldAtRest"),
        sheet(&twin, "ScaffoldAtRest"),
    );
    for (scalar, pair, whole) in [
        (
            "f64",
            injective_on(&of, Some(vec![wall, flap]), BUDGET),
            injective_on(&of, None, BUDGET),
        ),
        (
            "Interval",
            injective_on(&twin_of, Some(vec![tw, tf]), BUDGET),
            injective_on(&twin_of, None, BUDGET),
        ),
    ] {
        println!(
            "[pencil flap] {scalar}: pair {} | whole {}",
            class(&pair.verdict),
            class(&whole.verdict)
        );
        for (what, report) in [("the pair", &pair), ("the whole body", &whole)] {
            assert!(
                !matches!(report.verdict, BoundVerdict::Holds),
                "{scalar}, {what}: the flap passes through the wall: {:?} {:?}",
                report.verdict,
                report.receipt
            );
        }
    }
}

/// The circular vase of `encl_curved_loft_shell` (three circle sections of
/// radius 1, 1.3 and 1 at heights 0, 1 and 2, lofted at degree 2: two
/// spline walls whose seams leave each cap at a slant), its radii and
/// heights scaled by `k` and its heights raised by `raise`, its bottom
/// cap moved alone 0.05 into it, onto an interior row of each wall, the
/// rows the door drops completed as the finish completes them.
fn moved_vase(k: f64, raise: f64) -> Body<f64> {
    let circle = |r: f64| {
        vec![profile::test_support::bulge_loop(vec![
            (Point2::new(k * r, 0.0), 1.0),
            (Point2::new(-k * r, 0.0), 1.0),
        ])]
    };
    let places = [0.0, 1.0, 2.0]
        .iter()
        .map(|z| SketchPlane::xy_at(Point3::new(0.0, 0.0, k * z + raise)))
        .collect::<Vec<_>>();
    let mut body = sweep::loft_body::<f64>(
        &[circle(1.0), circle(1.3), circle(1.0)],
        &places,
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the vase lofts")
    .body
    .into_body();
    let (cap, d) = body
        .faces()
        .find_map(|(f, _)| match body.face_surface(f) {
            Ok(Surface::Plane { frame, .. }) if frame.origin().z < k + raise => {
                Some((f, 0.05 * frame.axis().z.signum()))
            }
            _ => None,
        })
        .expect("the vase has a bottom cap");
    topo::replace_face_offset(&mut body, cap, d, tol(), geom_core::WorkAllowance::ONE)
        .expect("the vase's cap moves alone");
    topo::test_support::completed(body, tol()).expect("the moved vase's rows complete")
}

/// **The vase with its cap moved onto a wall row is embedded in every
/// pose.** The moved cap trims both spline walls at an interior row, so
/// each wall's rectangle is clipped below at the row its rim's image holds,
/// a rounding (2.5e-14 dyadic, 1.2e-14 off the grid) under the seam's
/// joint, where the door's root put the seam's end. The seam side's chart
/// end there is its joint's one enclosure, which holds the meet of the
/// seam's column and the rim's row, so the side reaches the clip's line
/// and is on its edges at the corner cell
/// (`work/embedsmooth/a-trimmed-spline-walls-seam-side-misses-its-edge-by-the-rim-rows-rounding-at-their-corner.md`).
/// Red if a use's ends are read off its image at the span's ends: the
/// walls then split their corner cell to the depth floor. On the dyadic
/// grid and off it, as built, turned about a generic
/// axis, turned and a hundred units out, and mirrored with its rows
/// completed. At `f64` alone: at `Interval` the vase's semicircle
/// sections refuse their weight at the carrier's door
/// (`work/inlane/an-enclosure-carrier-holds-point-weights-and-knots.md`).
#[test]
fn the_vase_with_its_cap_moved_onto_a_wall_row_is_embedded_in_every_pose() {
    use geom_core::{Affine3, Vec3};
    let turn = Affine3::rotation_about_axis(
        Point3::new(0.3, -0.2, 0.1),
        Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0),
        0.7,
    );
    let out = Affine3::translation(Vec3::new(100.0, -100.0, 100.0));
    let moved = |b: &Body<f64>, m: Affine3<f64>| {
        topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol())).expect("it moves")
    };
    for (grid, k, raise) in [("dyadic", 1.0, 0.0), ("non-dyadic", 1.1, 0.1)] {
        let body = moved_vase(k, raise);
        let poses = [
            ("as built", body.clone()),
            ("turned", moved(&body, turn)),
            ("turned, then 100 out", moved(&moved(&body, turn), out)),
            (
                "mirrored",
                mirrored_across(&body, [0.1, -0.2, 0.4], [1.0, 2.0, 3.0]),
            ),
        ];
        for (pose, posed) in poses {
            let report = embedding(&posed);
            println!(
                "[selfx] moved vase {grid}, {pose}: {:?} {:?}",
                report.verdict, report.receipt
            );
            assert!(
                matches!(report.verdict, topo::clearance::Embedding::Embedded),
                "the moved vase {grid}, {pose}: {:?}",
                report.verdict
            );
        }
    }
}

// ------------------------------------- a short ruling between two corners

/// `winding_rows`' band: the radius-½ rod about `z` over `z ∈ [−1, 1]`,
/// cut by the plane through the origin whose normal leans ½ rad off `z`
/// toward `x`, and the half above cut again `w` along that normal; the
/// slice between. Each cut meets the rod's two wall faces at a short
/// ruling of their shared seam, an ellipse at each end.
fn tilted_band<T: Scalar + geom_core::Certifies>(w: f64) -> topo::AtRestBody<T> {
    use sweep::ExtrudeSide;
    use sweep::test_support::finished;
    let at = T::from_f64;
    let disc = profile::circle(Point2::new(T::zero(), T::zero()), at(0.5), tol()).unwrap();
    let place = SketchPlane::xy_at(Point3::new(T::zero(), T::zero(), at(-1.0)));
    let disc = Profile::new(place, vec![disc.into()])
        .validate(tol())
        .unwrap();
    let side = ExtrudeSide::Along;
    let rod = extrude(&disc, Extrusion::straight(at(2.0), side), tol())
        .unwrap()
        .body
        .into_body();
    let rod = finished("the rod", rod, tol());
    let (nx, nz) = (0.5_f64.sin(), 0.5_f64.cos());
    let cut = |d: f64| {
        topo::test_support::split_plane(
            Point3::new(at(nx * d), T::zero(), at(nz * d)),
            geom_core::Vec3::new(at(nx), T::zero(), at(nz)),
            tol(),
        )
    };
    let above = topo::splitting::split(&rod, &cut(0.0), tol()).expect("the rod splits");
    let above = finished(
        "the half above",
        above.above.body().expect("a body").clone().into_body(),
        tol(),
    );
    let band = topo::splitting::split(&above, &cut(w), tol()).expect("the half splits");
    finished(
        "the band",
        band.below.body().expect("a body").clone().into_body(),
        tol(),
    )
}

/// **A band cut across a rod's seam is embedded in every pose**, at both
/// scalars and both widths. Each wall face meets each cut at a ruling of
/// the seam a rounding long, between two corners: the corner readings
/// read it from both ends, each ellipse leaving its end into the face
/// (`injective.rs`'s `far_corner`). Red if they do not: the pair of wall
/// faces across the seam refuses at the depth budget. Off the grid too:
/// the band moved by a non-dyadic offset.
#[test]
fn a_band_across_a_rods_seam_is_embedded_in_every_pose() {
    fn row<T: Scalar + geom_core::Certifies>(scalar: &str, wrong: &mut Vec<String>) {
        for w in [0.002, 0.0005] {
            let band = tilted_band::<T>(w);
            let off = moved(
                &band,
                &geom_core::Affine3::translation(geom_core::Vec3::new(0.1, 1.0 / 3.0, 1.0 / 7.0)),
            );
            let posed = FOUR_POSES
                .iter()
                .map(|&pose| (pose, in_named_pose(band.clone(), pose)))
                .chain([("non-dyadic", off)]);
            for (pose, body) in posed {
                let report = embedding_of_finished(&body);
                println!(
                    "[short-shared-edge] the band of width {w}, {pose}, at {scalar}: {report:?}"
                );
                if !matches!(report.verdict, topo::clearance::Embedding::Embedded) {
                    wrong.push(format!(
                        "width {w}, {pose}, at {scalar}: {:?}",
                        report.verdict
                    ));
                }
            }
        }
    }
    let mut wrong = Vec::new();
    row::<f64>("f64", &mut wrong);
    row::<Interval>("Interval", &mut wrong);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

// ------------------- a short ruling leaving a shared parallel, beside a curve

/// `reach_split_gate_window`'s rounded cylinder: the profile `(0, 0)`,
/// `(1, 0)`, `(1, 1)`, the quarter arc about `(¾, 1)` to `(¾, 1¼)`,
/// `(0, 1¼)`, revolved 2 rad about `y`, and cut by the plane `n·p = d`,
/// `n` that test's first direction and `d` its cut at the default ε,
/// `10⁻⁴ + 2·10⁻⁸` below the torus face's least support along it, a
/// fixture held at every ε; the half above, which holds the torus face
/// whole. The cut meets the cylinder wall along an ellipse, a
/// ruling's length short of the parallel the wall shares with the torus.
fn cut_rounded_cylinder<T: Scalar + geom_core::Certifies>() -> topo::AtRestBody<T> {
    use profile::{ArcSweep, bulge_from_center};
    use sweep::test_support::finished;
    let at = T::from_f64;
    let p = |x: f64, y: f64| Point2::new(x, y);
    let quarter = bulge_from_center(p(1.0, 1.0), p(0.75, 1.25), p(0.75, 1.0), ArcSweep::Ccw);
    let lp = profile::test_support::bulge_loop(vec![
        (p(0.0, 0.0), 0.0),
        (p(1.0, 0.0), 0.0),
        (p(1.0, 1.0), quarter),
        (p(0.75, 1.25), 0.0),
        (p(0.0, 1.25), 0.0),
    ]);
    let body = revolve(
        &validated::<T>(&[lp]),
        axis_y(),
        Revolution::Partial(at(2.0)),
        tol(),
    )
    .expect("the rounded cylinder revolves")
    .body
    .into_body();
    let body = finished("the rounded cylinder", body, tol());
    let z = 1.0 - 1.0 / 13.0;
    let r = (1.0 - z * z).sqrt();
    let n = geom_core::Vec3::new(r * 0.3_f64.cos(), z, r * 0.3_f64.sin());
    let d = 0.666_716_894_892_375_5;
    let cut = topo::test_support::split_plane(
        Point3::new(at(n.x * d), at(n.y * d), at(n.z * d)),
        geom_core::Vec3::new(at(n.x), at(n.y), at(n.z)),
        tol(),
    );
    let halves = topo::splitting::split(&body, &cut, tol()).expect("the body splits");
    let above = finished(
        "the half above",
        halves.above.body().expect("a body").clone().into_body(),
        tol(),
    );
    assert!(
        above
            .faces()
            .any(|(fk, _)| matches!(above.face_surface(fk), Ok(Surface::Torus { .. }))),
        "the half above holds the torus face"
    );
    above
}

/// **A rounded cylinder cut just clear of its torus face is embedded in
/// every pose**, at both scalars.
/// Where the wall shares its parallel with the torus face, a short
/// ruling leaves the parallel's end and the cut's ellipse leaves the
/// ruling's far end: the wall's cell there is a corner of two
/// coordinate lines beside a curve, read by the shared parallel
/// (`injective.rs`'s `reading_in`, `present_line_corner`). Red if it is
/// not: the torus face against the wall refuses at the depth budget.
/// Off the grid too: moved by a non-dyadic offset.
///
/// Red too, turned and a hundred units off at `Interval`, if the wall's
/// extent reaches past the ruling at its chart's seam by its rows' looser
/// end enclosures (`clearance::extent_of`): the wall's cell there, holding
/// the ruling and the parallel and no curve, keeps a sliver of it.
///
/// Every leg is `Embedded` at ε `1e-6` too, and at `1e-12` (measured).
/// At `1e-6` it refused `Uncertified`, the torus face against the wall
/// across an edge, while the walk's depth floor was one count per pair
/// and `leaves_line` read the ruling's rise against the band in each
/// piece. It reads the rate of that rise by its sign alone now, and each
/// cell has its own floor (`topo::clearance`'s `at_depth_budget`). Coarser than
/// `1e-6` is not measured.
#[test]
fn a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose() {
    fn row<T: Scalar + geom_core::Certifies>(scalar: &str, wrong: &mut Vec<String>) {
        use topo::clearance::Embedding;
        let body = cut_rounded_cylinder::<T>();
        let off = moved(
            &body,
            &geom_core::Affine3::translation(geom_core::Vec3::new(0.1, 1.0 / 3.0, 1.0 / 7.0)),
        );
        let posed = FOUR_POSES
            .iter()
            .map(|&pose| (pose, in_named_pose(body.clone(), pose)))
            .chain([("non-dyadic", off)]);
        for (pose, body) in posed {
            let report = embedding_of_finished(&body);
            println!("[coordinate-line-corner] the cut, {pose}, at {scalar}: {report:?}");
            if report.verdict != Embedding::Embedded {
                wrong.push(format!("{pose}, at {scalar}: {:?}", report.verdict));
            }
        }
    }
    let mut wrong = Vec::new();
    row::<f64>("f64", &mut wrong);
    row::<Interval>("Interval", &mut wrong);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The tube door's full torus about `y`, `R = 2`, tube radius `minor`:
/// two half-tube faces sharing both latitude seams, the inner and the
/// outer equator.
fn tube_torus(minor: f64) -> Body<f64> {
    sweep::tube_along_arc::<f64>(
        sweep::test_support::tube_frame(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::Vec3::new(0.0, 1.0, 0.0),
            geom_core::Vec3::new(1.0, 0.0, 0.0),
            tol(),
        ),
        2.0,
        sweep::TubeWindow::Full,
        minor,
        tol(),
    )
    .expect("the torus builds")
    .body
    .into_body()
}

/// A rod of radius `r` and length 1 along `z`: two half-cylinder faces
/// sharing both seam lines, and two caps.
fn thin_rod(r: f64) -> Body<f64> {
    let lp = profile::circle(Point2::new(0.0, 0.0), r, tol()).unwrap();
    let profile = Profile::new(SketchPlane::xy(), vec![lp.into()])
        .validate(tol())
        .unwrap();
    let depth = Extrusion::straight(1.0, sweep::ExtrudeSide::Along);
    extrude(&profile, depth, tol()).unwrap().body.into_body()
}

/// **A tube thin against its length is embedded**, its two half-tube
/// faces read across both seams they share: a torus thin against its
/// major circle (the shelled torus's cavity at a wall a micrometre short
/// of its tube), and a rod thin against its length, each with its seams
/// a half turn apart and in its stored pose. The thin ones are a
/// thousand ε round: a micrometre at the default ε, and as thin against
/// the band at every ε the nightly runs, where a radius of ε itself does
/// not build. A cell of a half tube holds both seams as opposite sides
/// until it is cut between them, and no presentation reads such a cell;
/// cut across, a long cell near both seams certifies under the plane
/// through them, the torus's equator plane or the plane through the rod's
/// two seam lines. Red where a touching pair is halved by metres alone:
/// the length is the longer axis until a cell is about as long as the
/// tube is round, and the walk cuts slices of the tube until the pair
/// budget runs out (the torus at `1e-6`: 65,533 splits, none certified);
/// and red for the rod where two parallel shared lines have no plane
/// through them (65,527 splits at `1e-6`).
#[test]
fn a_thin_tube_whose_halves_share_both_seams_is_embedded() {
    let thin = 1e3 * tol().eps();
    let tori = [1e-2, thin].map(|r| (format!("the torus of tube radius {r:e}"), tube_torus(r), 2));
    let rods = [thin].map(|r| (format!("the rod of radius {r:e}"), thin_rod(r), 4));
    for (what, body, faces) in tori.into_iter().chain(rods) {
        assert_eq!(
            body.faces().count(),
            faces,
            "{what}: two half tubes, and a rod's caps"
        );
        let report = embedding(&body);
        println!(
            "[thintube] {what}: {:?} {:?}",
            report.verdict, report.receipt
        );
        assert!(
            matches!(report.verdict, topo::clearance::Embedding::Embedded),
            "{what} is embedded: {:?} {:?}",
            report.verdict,
            report.receipt
        );
    }
}

/// A rod of radius `r` and length 1 along `z` whose circle is two arcs
/// meeting at azimuths `phi` and `phi + theta`: a `theta` sector and its
/// complement, two cylinder faces sharing both seam lines.
fn sector_rod<T: Scalar>(r: f64, theta: f64, phi: f64) -> topo::AtRestBody<T> {
    use sweep::test_support::{finished, prism_at};
    let at = T::from_f64;
    let on = |a: f64| Point2::new(at(r * a.cos()), at(r * a.sin()));
    let rod = prism_at(
        vec![
            (on(phi), at((theta / 4.0).tan())),
            (on(phi + theta), at(((TAU - theta) / 4.0).tan())),
        ],
        T::zero(),
        T::one(),
        tol(),
    );
    finished("the sector rod", rod, tol())
}

/// **A narrow sector of a thin rod holds in a few splits in its stored
/// chart's poses, and holds turned and mirrored**, at both scalars:
/// [`sector_rod`]'s 20° sector at radii `1e-3` and `1e-4`, its 100° sector
/// at `1e-6` and its 170° sector at `1e-3`, as built, a hundred units out
/// and off the grid (radius times 1.3, its seams at azimuth 0.3) each
/// `Embedded` in under 100 splits. A cell of the sector face holds both
/// seams as opposite sides, which no presentation reads
/// (`topo::injective`'s `zero_of`); the reading names the axis between
/// them, and the walk halves it there (`topo::clearance`'s `split_by`).
/// The turn floor cuts the 20° sector nowhere between its seams and the
/// 100° sector once, which leaves both seams in each half, so red where
/// the named axis is not honoured: halved along its length by metres, the
/// 20° rod costs 14,249 splits at `1e-3`, and it at `1e-4` and the 100°
/// rod at `1e-6` run out of pairs.
///
/// Turned about a generic axis and mirrored across a generic plane (its
/// rows completed) it is `Embedded`: its two seam lines, which turned
/// lift to directions a rounding wide, get a plane through them
/// (`topo::injective`'s `stated_parallel`, and `Banded` at `Interval`).
/// Red where they get none: at `1e-4` the walls then spend the pair
/// budget. Below ε `1e-9`, at `Interval`, the turned and mirrored rods
/// of radius `1e-4` and under still refuse `Budget(Pairs)` between their
/// two walls
/// (`work/embedwalk/a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9.md`),
/// pinned here so a move is seen. The 100° rod of radius `1e-6` a
/// hundred units out is `Embedded` at both scalars, and it is valid: it is
/// the as-built sector moved by a translation, which keeps every
/// distance, and the as-built sector is `Embedded` in 7 splits; its least
/// feature, the arc's chord `2r·sin 50° ≈ 1.5e-6`, is some 150 bands at
/// the default ε. What certifies it is the walk's cell certificate (9
/// candidate pairs, 7 splits, 6 cells certified and 4 pairs by kind, the
/// same receipt at both scalars, measured at the default ε), once no run gates a cell's certificate
/// and the asks beside what each pair shares clear; where a run gated it,
/// the cap against a wall spent the pair budget, and earlier refused on
/// `Departure`, as the whole rod of that radius there did
/// (`work/embedwalk/a-thin-rod-a-hundred-units-out-refuses-a-cap-against-its-wall-on-departure.md`).
#[test]
fn a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned() {
    use topo::clearance::Embedding;
    fn row<T: Scalar + geom_core::Certifies>(scalar: &str, wrong: &mut Vec<String>) {
        for (degrees, r) in [(20f64, 1e-3), (20.0, 1e-4), (100.0, 1e-6), (170.0, 1e-3)] {
            let theta = degrees.to_radians();
            let poses: [(&str, topo::AtRestBody<T>); 5] = [
                ("as built", sector_rod(r, theta, 0.0)),
                ("turned", moved(&sector_rod(r, theta, 0.0), &generic_turn())),
                (
                    "a hundred units out",
                    moved(
                        &sector_rod(r, theta, 0.0),
                        &geom_core::Affine3::translation(geom_core::Vec3::new(100.3, -99.7, 100.1)),
                    ),
                ),
                ("off the grid", sector_rod(1.3 * r, theta, 0.3)),
                ("mirrored", sector_rod(r, theta, 0.0)),
            ];
            for (pose, body) in poses {
                let posed = matches!(pose, "turned" | "mirrored");
                let body = if pose == "mirrored" {
                    mirrored_across(&body.into_body(), [0.1, -0.2, 0.4], [1.0, 2.0, 3.0])
                } else {
                    body.into_body()
                };
                let report = embedding(&body);
                println!(
                    "[sector rod] {degrees}° r {r:e}, {pose}, {scalar}: {:?} {:?}",
                    report.verdict, report.receipt
                );
                let refuses = posed && r <= 1e-4 && scalar == "Interval" && tol().eps() < 1e-9;
                let read = match report.verdict {
                    Embedding::Embedded => !refuses,
                    Embedding::Refused(EngineRefusal::Budget {
                        stop: CellBudget::Pairs { .. },
                        a,
                        b,
                    }) => {
                        let kinds = [a, b].map(|f| surface(&body, f));
                        refuses && kinds.iter().all(|s| matches!(s, Surface::Cylinder { .. }))
                    }
                    _ => false,
                };
                if !read || (!posed && report.receipt.splits >= 100) {
                    wrong.push(format!(
                        "{degrees}° r {r:e}, {pose}, {scalar}: {:?} {:?}",
                        report.verdict, report.receipt
                    ));
                }
            }
        }
    }
    let mut wrong = Vec::new();
    row::<f64>("f64", &mut wrong);
    row::<Interval>("Interval", &mut wrong);
    assert!(wrong.is_empty(), "each pose reads as pinned: {wrong:#?}");
}

/// [`tube_torus`] at `T`, at rest.
fn tube_torus_at<T: Scalar>(minor: f64) -> topo::AtRestBody<T> {
    use sweep::test_support::finished;
    let at = T::from_f64;
    let torus = sweep::tube_along_arc::<T>(
        sweep::test_support::tube_frame(
            Point3::new(T::zero(), T::zero(), T::zero()),
            geom_core::Vec3::new(T::zero(), T::one(), T::zero()),
            geom_core::Vec3::new(T::one(), T::zero(), T::zero()),
            tol(),
        ),
        at(2.0),
        sweep::TubeWindow::Full,
        at(minor),
        tol(),
    )
    .expect("the torus builds")
    .body
    .into_body();
    finished("the torus", torus, tol())
}

/// [`thin_rod`] at `T`, at rest.
fn thin_rod_at<T: Scalar>(r: f64) -> topo::AtRestBody<T> {
    use sweep::test_support::finished;
    let disc = profile::circle(Point2::new(T::zero(), T::zero()), T::from_f64(r), tol()).unwrap();
    let profile = Profile::new(SketchPlane::xy(), vec![disc.into()])
        .validate(tol())
        .unwrap();
    let depth = Extrusion::straight(T::one(), sweep::ExtrudeSide::Along);
    let rod = extrude(&profile, depth, tol()).unwrap().body.into_body();
    finished("the rod", rod, tol())
}

/// **A thin tube turned off its stored pose is embedded**, at both
/// scalars: the torus and the rod of
/// [`a_thin_tube_whose_halves_share_both_seams_is_embedded`], a thousand
/// ε round, turned about `(1, 2, 3)` by `0.7`. Turned, the rod's two seam
/// lines lift to directions a rounding wide that are not one value. At
/// `f64` the body states them parallel (`injective`'s `stated_parallel`),
/// and at `Interval` the plane through one holds the other to the band
/// (`injective`'s `Banded`), read by its value. Red for the rod where two
/// shared lines get a plane through them only as one value (65,527
/// splits at the default ε, a micrometre round). Red for the torus where
/// two cells, one on
/// each half, are parted only along the torus's axis and only by their
/// profile: their boxes, read in the world's axes, mix the run round the
/// major circle into every component; the walk slices the tube along its
/// length (65,533 splits). Each cell's cover read along its carrier's
/// axis (`clearance`'s `support_separation`) parts them at the first
/// halvings. Below ε `1e-9` a tube a thousand ε round, turned, need not
/// finish: at `1e-12` the torus's volume does not decide its
/// orientation, and that alone is stood down by name. There the
/// turned rod refuses, pinned so a move is seen: at `f64` on a departure
/// between a cap and its wall, at `Interval` on the pair budget between
/// its walls
/// (`work/embedwalk/a-turned-narrow-sector-of-a-thin-rod-spends-the-pair-budget-at-interval-below-1e-9.md`).
#[test]
fn a_thin_tube_turned_off_its_stored_pose_is_embedded() {
    fn row<T: Scalar + geom_core::Certifies>(scalar: &str, wrong: &mut Vec<String>) {
        let thin = 1e3 * tol().eps();
        let axis = geom_core::Vec3::new(1.0, 2.0, 3.0) * (1.0 / 14.0_f64.sqrt());
        let turn = geom_core::Affine3::rotation_about_axis(Point3::origin(), axis, 0.7);
        let bodies = [
            ("the torus", tube_torus_at::<T>(thin)),
            ("the rod", thin_rod_at::<T>(thin)),
        ];
        let rigid = geom_core::test_support::rigid(&turn, tol()).fixture_at(T::from_f64);
        for (what, body) in bodies {
            let turned = topo::transform_rigid(&body, &rigid).expect("the turn moves the body");
            let turned = match topo::finish(topo::Built::of(turned), tol()) {
                Ok(turned) => turned.into_body(),
                Err(e)
                    if what == "the torus"
                        && tol().eps() < 1e-9
                        && e.as_slice().iter().all(|f| {
                            matches!(f, topo::ValidationError::OrientationUndecided { .. })
                        }) =>
                {
                    test_utils::vacuity::stood_down(
                        &format!("{what} at {scalar}, ε {:e}", tol().eps()),
                        &format!("the turned tube does not finish: {e:?}"),
                    );
                    continue;
                }
                Err(e) => panic!("{what} at {scalar}: the turned tube does not finish: {e:?}"),
            };
            let report = embedding(&turned);
            println!(
                "[thintube-turned] {what} of radius {thin:e}, turned, at {scalar}: {:?} {:?}",
                report.verdict, report.receipt
            );
            let refuses = what == "the rod" && tol().eps() < 1e-9;
            let read = match report.verdict {
                topo::clearance::Embedding::Embedded => !refuses,
                topo::clearance::Embedding::Refused(EngineRefusal::Uncertified {
                    arm: topo::clearance::CertificateArm::Departure,
                    ..
                }) => refuses && scalar == "f64",
                topo::clearance::Embedding::Refused(EngineRefusal::Budget {
                    stop: CellBudget::Pairs { .. },
                    ..
                }) => refuses && scalar == "Interval",
                _ => false,
            };
            if !read {
                wrong.push(format!(
                    "{what} at {scalar}: {:?} {:?}",
                    report.verdict, report.receipt
                ));
            }
        }
    }
    let mut wrong = Vec::new();
    row::<f64>("f64", &mut wrong);
    row::<Interval>("Interval", &mut wrong);
    assert!(wrong.is_empty(), "each tube reads as pinned: {wrong:#?}");
}

// ------------------------------------------- a loft cut across its seams

/// The loft of the straight-sided `sections`, one per height, at
/// `v_degree`, and a brick wider than it under the plane through
/// `(0, 0, at)` leaning `lean` off level toward `x`.
fn loft_and_brick(
    sections: &[Vec<ProfileLoop<f64>>],
    heights: &[f64],
    v_degree: usize,
    (at, lean): (f64, f64),
) -> [topo::AtRestBody<f64>; 2] {
    let places: Vec<_> = heights
        .iter()
        .map(|&h| SketchPlane::xy_at(Point3::new(0.0, 0.0, h)))
        .collect();
    let loft = sweep::loft_body::<f64>(
        sections,
        &places,
        &sweep::LoftMatch::InOrder,
        v_degree,
        tol(),
    )
    .expect("the sections loft")
    .body;
    let r = 8.0 * heights.iter().copied().fold(0.0, f64::max);
    let under = sweep::test_support::brick::<f64>((-r, r), (-r, r), (-r, 0.0), tol());
    let place = geom_core::Affine3::translation(geom_core::Vec3::new(0.0, 0.0, at))
        * geom_core::Affine3::rotation_about_axis(
            Point3::origin(),
            geom_core::Vec3::new(0.0, 1.0, 0.0),
            lean,
        );
    let under = topo::transform_rigid(&under, &geom_core::test_support::rigid(&place, tol()))
        .expect("the brick moves");
    [
        loft,
        sweep::test_support::finished("the brick", under, tol()),
    ]
}

/// The loft of [`loft_and_brick`] cut by its brick's plane: the half below and
/// the half above.
fn cut_loft(
    sections: &[Vec<ProfileLoop<f64>>],
    heights: &[f64],
    v_degree: usize,
    cut: (f64, f64),
) -> [(&'static str, topo::AtRestBody<f64>); 2] {
    let [loft, under] = loft_and_brick(sections, heights, v_degree, cut);
    [
        ("below", built(topo::intersect(&loft, &under, tol()))),
        ("above", built(topo::subtract(&loft, &under, tol()))),
    ]
}

/// The four-cornered loop through `r` at the angles `turn + π/4 + kπ/2`,
/// its sides straight, or arcs of the circle of radius `r`.
fn four_corners(r: f64, turn: f64, round: bool) -> ProfileLoop<f64> {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4};
    let bulge = if round { (FRAC_PI_4 / 2.0).tan() } else { 0.0 };
    profile::test_support::bulge_loop(
        (0..4)
            .map(|k| {
                let a = turn + FRAC_PI_4 + f64::from(k) * FRAC_PI_2;
                (Point2::new(r * a.cos(), r * a.sin()), bulge)
            })
            .collect(),
    )
}

/// **A wedge-0 kiss between two spline walls holds at a corner the cut
/// makes**: the loft of
/// [`a_lofted_wedge_0_kiss_holds_by_the_quadric_between_its_walls`], its
/// [`lune`]'s sections equal, cut across the kiss level and leaning. The
/// quadric between the two walls reads each in its chart's own coordinates,
/// and beside the kiss's new end each wall is read at a corner. Every pair of
/// spline walls that meet is asked alone, in the part of each cut whose cells
/// first hold that end at a corner, and one whole body is.
///
/// Red if a wall is presented there as the wedge alone (`injective.rs`'s
/// `Presented::on_its_edge`), which is no rectangle of the chart: the two
/// walls refuse `SecondOrder` across the kiss. Red with no wedge too: two
/// walls refuse `Departure` across each other seam.
#[test]
fn a_lofted_kiss_cut_across_holds_by_the_quadric_at_its_end() {
    let sections = [vec![lune()], vec![lune()]];
    let mut wrong = Vec::new();
    for (at, lean, part, whole) in [
        (0.4, 0.0, "above", true),
        (0.3, 0.1, "above", false),
        (0.6, 0.0, "below", false),
        (0.7, 0.2, "below", false),
    ] {
        let what = format!("cut at {at} leaning {lean}, {part}");
        let (_, body) = cut_loft(&sections, &[0.0, 1.0], 1, (at, lean))
            .into_iter()
            .find(|(name, _)| *name == part)
            .expect("the part is built");
        let pairs = adjacent(&body, false);
        assert_eq!(pairs.len(), 5, "{what}: the walls' seams");
        for (a, b) in pairs {
            let report = pair_report(&body, a, b, BUDGET);
            println!("[kiss] {what}: {:?} {:?}", report.verdict, report.receipt);
            if !matches!(report.verdict, BoundVerdict::Holds) {
                wrong.push(format!("{what}, {a:?} {b:?}: {:?}", report.verdict));
            }
        }
        if whole {
            let report = embedding(&body);
            println!("[kiss] {what}: {:?} {:?}", report.verdict, report.receipt);
            if !matches!(report.verdict, topo::clearance::Embedding::Embedded) {
                wrong.push(format!("{what}: {:?}", report.verdict));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **Two lofted walls that meet at a vertex alone are parted there where a
/// leaning cut makes the vertex**: the loft of three equal [`lune`]s, cut by a
/// plane through the middle one's three corners. Above the cut, each lower wall
/// is left with a sliver under the middle section, whose corner at the vertex is
/// a coordinate line of its chart and the cut's row. Every pair of walls that
/// shares a vertex and no edge is asked alone, as built and turned. (The loft is
/// its own mirror image in its middle section, so the part below a cut that
/// leans the other way is this body again.)
///
/// All hold, one sliver against another wall at each of the three corners among
/// them, but the two slivers at the corner where the lune's arcs leave along one
/// ray. Those are tangent there over the whole sector between the section
/// and the cut, on one side of it. Nothing reads how such sheets part
/// (`work/embedcorner/two-faces-at-a-vertex-tangent-along-a-sector-are-read-by-no-tier-3-fact.md`),
/// so the pair refuses at the vertex by the second order, with nothing spent.
///
/// Red if a spline chart has no quadrant (`injective.rs`,
/// `line_quadrant_chart`): five pairs refuse `Departure`. Red if a quadrant's
/// side along the section is not read off the section's own net (`chart_side`):
/// the two that meet along the arcs' ray split to the depth. Red if the
/// tangent slivers are not told (`tangent_sheets`): they spend the pairs.
#[test]
fn a_leaning_cut_through_a_lofts_section_parts_the_walls_at_its_corners() {
    // Pinned red at ε 1e-6: a sliver against the wall on the section's other
    // side spends the pair budget when turned
    // (`work/embedsmooth/a-spline-quadrants-rate-off-the-ties-plane-is-read-so-wide-that-a-tied-pair-spends-the-pairs-at-1e-6.md`).
    // The one line between the brackets: every other pair is as asserted.
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "the walls at a leaning cut's corners at ε 1e-6",
        &[
            "[\n    \"turned, FaceKey(11v1) FaceKey(15v1): Refused(Budget { stop: Pairs { max_cell_pairs: 65536 }, a: FaceKey(11v1), b: FaceKey(15v1) })\",\n]",
        ],
        a_leaning_cut_through_a_lofts_section_parts_the_walls_as_written,
    );
}

fn a_leaning_cut_through_a_lofts_section_parts_the_walls_as_written() {
    let sections = [vec![lune()], vec![lune()], vec![lune()]];
    let [loft, under] = loft_and_brick(&sections, &[0.0, 0.5, 1.0], 1, (0.5, 0.2));
    let body = built(topo::subtract(&loft, &under, tol()));
    // Every key below is the as-built body's, which the turned one keeps.
    let place = |v: &VertexKey| *body.get_point(body.get_vertex(*v).unwrap().point).unwrap();
    let sliver = |f: FaceKey| {
        vertices_of(&body, f)
            .iter()
            .all(|v| place(v).z < 0.5 + 1e-6)
    };
    // The shared corner's `y`, and how many of the two are slivers.
    let asked: Vec<_> = adjacent(&body, false)
        .into_iter()
        .filter(|&(a, b)| edges_of(&body, a).is_disjoint(&edges_of(&body, b)))
        .map(|(a, b)| {
            let shared = &vertices_of(&body, a) & &vertices_of(&body, b);
            let y = place(shared.first().expect("a shared vertex")).y;
            (a, b, y, usize::from(sliver(a)) + usize::from(sliver(b)))
        })
        .collect();
    for corner in [0.0, 2.0, 4.0] {
        assert!(
            asked
                .iter()
                .any(|&(.., y, slivers)| (y - corner).abs() < 1e-6 && slivers == 1),
            "a sliver against another wall at y = {corner}: {asked:?}"
        );
    }
    let turn = geom_core::test_support::rigid(
        &geom_core::Affine3::rotation_about_axis(
            Point3::origin(),
            geom_core::Vec3::new(1.0, 2.0, 3.0),
            0.7,
        ),
        tol(),
    );
    let turned = topo::transform_rigid(&body, &turn).expect("it turns");
    let mut wrong = Vec::new();
    for (pose, posed) in [("as built", &*body), ("turned", &turned)] {
        for &(a, b, _, slivers) in &asked {
            let report = pair_report(posed, a, b, BUDGET);
            println!(
                "[section cut] {pose}: {a:?} {b:?} {:?} {:?}",
                report.verdict, report.receipt
            );
            let right = match &report.verdict {
                BoundVerdict::Holds => slivers < 2,
                BoundVerdict::Refused(EngineRefusal::Uncertified {
                    shared: SharedCell::Vertex(_),
                    arm: CertificateArm::SecondOrder,
                    spent: None,
                    ..
                }) => slivers == 2,
                _ => false,
            };
            if !right {
                wrong.push(format!("{pose}, {a:?} {b:?}: {:?}", report.verdict));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// Each of `bodies` is embedded, as built and moved half a metre.
fn cut_lofts_are_embedded(bodies: impl IntoIterator<Item = (String, topo::AtRestBody<f64>)>) {
    let half_metre = geom_core::test_support::rigid(
        &geom_core::Affine3::translation(geom_core::Vec3::new(0.5, 0.0, 0.0)),
        tol(),
    );
    let mut wrong = Vec::new();
    for (what, body) in bodies {
        let moved = topo::transform_rigid(&body, &half_metre).expect("it moves");
        for (pose, posed) in [("as built", &*body), ("half a metre out", &moved)] {
            let report = embedding(posed);
            println!(
                "[cut loft] {what}, {pose}: {:?} {:?}",
                report.verdict, report.receipt
            );
            if !matches!(report.verdict, topo::clearance::Embedding::Embedded) {
                wrong.push(format!("{what}, {pose}: {:?}", report.verdict));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// **A loft cut across its seams is embedded**, 20 mm high: a square to a
/// circle at degree 1, cut level and by a plane leaning 0.3 rad. Two spline
/// walls meet at each seam, a straight edge that the cut ends, and a wall
/// has no carrier and a straight edge gives no plane, so the seam's graph is
/// the one separator the two have. In a cell that holds the seam's end each
/// wall is read by the seam's side stopped there (`injective.rs`'s
/// `wedge_on_edge`). Red if that side runs on past the end, where the graph
/// is not read: the two walls refuse `Departure` across the seam.
#[test]
fn a_ruled_loft_cut_across_its_seams_is_embedded() {
    let z = 0.02;
    let sections = [
        vec![four_corners(z / core::f64::consts::SQRT_2, 0.0, false)],
        vec![four_corners(0.4 * z, 0.0, true)],
    ];
    cut_lofts_are_embedded(
        [("level", 0.6 * z, 0.0), ("leaning", 0.5 * z, 0.3)]
            .into_iter()
            .flat_map(|(what, at, lean)| {
                cut_loft(&sections, &[0.0, z], 1, (at, lean))
                    .map(|(part, body)| (format!("{what}, {part}"), body))
            }),
    );
}

/// **The same of a loft of degree 2 with straight sides**, a square flared
/// and drawn in again, cut level. It is turned half a radian about its axis:
/// in line with the cut's chart its cap's corners are read by no run
/// (`work/embedcorner/a-corner-of-two-spline-edges-square-to-the-chart-is-read-by-no-run.md`).
#[test]
fn a_flared_loft_cut_across_its_seams_is_embedded() {
    let z = 0.02;
    let square = |r: f64| vec![four_corners(r * z * core::f64::consts::SQRT_2, 0.5, false)];
    cut_lofts_are_embedded(
        cut_loft(
            &[square(0.5), square(0.6875), square(0.5)],
            &[0.0, 0.5 * z, z],
            2,
            (0.6 * z, 0.0),
        )
        .map(|(part, body)| (part.to_owned(), body)),
    );
}
