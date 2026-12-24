//! Joining order: the lexicographic null-edge sort (ch. 14 §14.7.1)
//! with a **TOTAL comparator** — the ε-banded `comp` sort of the book
//! (a non-transitive comparator used as a sort key, the notes' flagged
//! robustness landmine) is engineered out per the M3 plan/synthesis.
//!
//! # In-plane keys (the ch. 14 note's own refinement)
//!
//! Every null edge lies ON the split plane, so the plane-normal
//! coordinate carries no ordering information — at `f64` it is a
//! constant, and on the interval lane two independently-computed
//! crossings enclose the same constant in *different* enclosures whose
//! difference straddles zero: sorting on raw (x, y, z) would escalate
//! spuriously. The sort key is therefore the pair of **in-plane
//! coordinates** `(w·u, w·v)`, `w = p − origin`, against a
//! deterministic in-plane frame built from the plane alone: a member
//! of the fixed [`containment schedule`](crate::containment) whose
//! projection into the plane has a definitely-positive length
//! (**`SplitOrderRead::FrameArm`**) gives `u`; `v = n × u`. Which members
//! are eligible depends on the plane:
//!
//! - **An axis plane** — two of the normal's components exactly zero
//!   (**`SplitOrderRead::FrameAxis`**) — takes the first of the schedule's
//!   three axes that lies in it, so the frame is an exact coordinate
//!   pair and the keys are coordinates.
//! - **Any other plane** takes the first of the schedule's oblique
//!   members that projects definitely, `r` (for most normals
//!   `(0.5, 0.25, 1)`). Its frame is inexact whatever member it starts
//!   from.
//!
//! Two crossings on one planar face of normal `m` lie on the face's
//! section line, along `n × m`, and `v = n × u` with `u` in the span of
//! `n` and `r`; so they share `u` in truth exactly where
//! `det(n, m, r) = 0`. That is one great circle of normals per face
//! direction, and on it the interval lane cannot certify the tie. A
//! frame built from the x axis puts the circles at `n_y = 0` for faces
//! of normal z (the pencil of normals in the xz plane, which ties a
//! cylinder cap's chord), `n_z = 0` for y, and every normal for x. The
//! oblique `r` puts them at `n_x = 2n_y` for faces of normal z,
//! `n_z = 2n_x` for y and `n_z = 4n_y` for x: the class is narrowed, not
//! removed, and normals on those circles that the x-axis frame ordered
//! now tie.
//!
//! # The exact-order band
//!
//! Coordinate differences classify against profile's canonical-form
//! band — `Band::least()`, `(f64::from_bits(1), f64::from_bits(2))`: the open
//! interior (min-subnormal, 2·min-subnormal) contains no representable
//! `f64`, so at `f64` the comparison (**`SplitOrderRead::OrderU`** /
//! **`_v`**) is exact and total; a Zero means bit-level coincidence
//! (the coincident null-edge copies land here by construction). At the
//! interval scalar an enclosure straddling the hairline escalates
//! honestly — the replay contract: both lanes sort identically or the
//! interval lane refuses typed.
//!
//! Interval-lane coverage, honestly: any split whose crossings share
//! an in-plane u-coordinate arrived at through INEXACT arithmetic
//! refuses typed (the **`SplitOrderRead::OrderU`** hairline straddles).
//! On an axis plane that is any two computed crossings sharing a
//! coordinate — the two rims of a cylinder cut along its axis; on any
//! other plane, the crossings of a face on its `det(n, m, r) = 0`
//! circle (above), and any others whose separation happens to lie
//! along `v`.
//! Several null edges at one point tie in both keys, which the interval
//! lane certifies only where the keys are exact: on an axis plane, over
//! points whose offsets from the plane's origin are exact.
//!
//! # One planar face's crossings, along the face's own line
//!
//! The sweep visits null edges in this order, and the book pairs a
//! face's crossings on the strength of it: a lexicographic order is
//! monotone along every line, so each face's crossings arrive in line
//! order. That holds for exact points. Crossings are COMPUTED, and on a
//! line parallel to `v` their `u` keys, equal in exact arithmetic,
//! differ in the last bits — the exact `u` comparison then orders them
//! by rounding, and a ringed cap is chorded across its hole. So the
//! join does not take a planar face's pairing from this order: it
//! pairs that face's crossings along the face's own section line
//! ([`sort_along_line`]), where crossings are separated by their real
//! distance and only a gap the band cannot decide — between two
//! crossings of ONE face, whose pairing it settles — refuses. A curved
//! face's crossings lie on a conic, which no lexicographic order
//! follows, so the join pairs them along it (`super::join`). This
//! global order still drives the sweep.
//!
//! Ties (both coordinates Zero — distinct null edges at one point,
//! e.g. the two tip-vertex runs of the Fig. 14.2 notch) keep
//! **insertion order** (the reduction's deterministic discovery
//! order): the sort is stable, and the topological neighbor criterion
//! disambiguates join partners at coincident positions.

use crate::splitting::join::SplitJoinRead;
use geom_core::decision::Escalation;
use geom_core::k_stats::{Magnitude, gate_rejection};
use geom_core::{
    Band, BandError, Decide, Decided, Indeterminate, Lever, Margin, MarginDiag, Point3, Sign,
    SizedPass, Vec3,
};

use super::SplitPlane;
use crate::chord_join::OrderDecision;
use crate::validate::decide;
use geom_brep::ExtentBall;
use geom_brep::order::insertion_sort_by;
use geom_core::ladder::{Answering, Climb, Rung, climb};

geom_core::decisions! {
    /// How a split orders the crossings along its section.
    pub enum SplitOrderRead {
        /// A direction in the plane has a length.
        FrameArm,
        /// The plane is square to an axis.
        FrameAxis,
        /// Which of two points comes first across.
        OrderU,
        /// Which of two points comes first along.
        OrderV,
        /// Which of two points comes first along a line.
        LineOrder,
    }
}

/// The exact-order band (module docs; identical to profile's).
///
/// # Errors
///
/// [`BandError`] is structurally impossible for these constants; typed
/// through all the same (no panic paths in operator code).
pub(crate) fn exact_band() -> Result<Band, BandError> {
    Ok(Band::least())
}

/// The deterministic in-plane frame `(u, v)` (module docs): on an axis
/// plane the first schedule axis that projects definitely into it, on
/// any other the first oblique member that does. `arm` is
/// the caller's lever arm in meters (the spread of the points to be
/// ordered, a magnitude): the SCHEDULE triples are bare numbers, so the projected
/// norm alone would be a dimensionless comparand against the length band
/// (rim-dimensional audit, class (c)); the honest margin is
/// `sin(member, plane NORMAL) × arm` (the member's in-plane fraction
/// `|d|/|r|`) — the in-plane displacement the frame direction commands
/// at the data's own scale.
///
/// A frame search, not a ray walk: no member is cast from a point, so
/// nothing grazes and nothing is crossed, and it is not
/// [`crate::ray_walk::walk`]'s to drive. It is a ladder
/// ([`geom_core::ladder::climb`]) whose answer is the first member that
/// projects ([`Answering::First`]): a member within the band of the
/// normal is passed over; one in band of it is kept as the refusal
/// should no member project definitely, and stays live where a later
/// one does, since it may truly project and be the frame.
///
/// # Errors
///
/// [`axis_plane`]'s. When no eligible member projects definitely, the
/// ladder's undecided arm; else, every member's arm decided Zero, the gate's
/// one rejection of the member nearest to passing. Two axes lie in an
/// axis plane, and no two oblique members lie near one line, so a
/// normal is near at most one: every arm reads Zero only where `arm`
/// itself does, the points all within the zero band of the plane's
/// origin.
pub(super) fn in_plane_frame<T: Decide>(
    plane: &SplitPlane<T>,
    arm: Lever<T>,
    band: Band,
    exact: Band,
) -> Result<(Vec3<T>, Vec3<T>), Indeterminate> {
    let n = plane.normal.get();
    let (axes, oblique) = crate::containment::SCHEDULE.split_at(3);
    let members = if axis_plane(n, arm, exact)? {
        axes
    } else {
        oblique
    };
    let mut nearest: Option<MarginDiag> = None;
    match climb(Answering::First, members, |r| {
        // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a constant (a table held
        //   as f64): a fixed ray direction of the schedule
        let r = r.map(T::from_f64);
        let d = r - n * n.dot(r);
        let fraction = Margin::levered(d.norm() / r.norm(), arm);
        Rung::decide_magnitude(SplitOrderRead::FrameArm, fraction, band, |magnitude, at| {
            match magnitude {
                Magnitude::Positive => {
                    let u = d.normalize();
                    Some((u, n.cross(u)))
                }
                Magnitude::Zero => {
                    if nearest.is_none_or(|m| m.binds_before(at)) {
                        nearest = Some(at);
                    }
                    None
                }
            }
        })
    }) {
        Climb::Answered { answer, .. } => return Ok(answer),
        Climb::Undecided(diag) => return Err(diag),
        Climb::Passed => {}
    }
    let Some(margin) = nearest else {
        unreachable!("the schedule's axis and oblique members are fixed and none is empty")
    };
    Err(gate_rejection(
        SplitOrderRead::FrameArm,
        Decided {
            sign: Sign::Zero,
            margin,
        },
        band,
        SizedPass::Positive,
    )
    .erased())
}

/// Which of the order's decisions `diag` escalated, by the predicate
/// this module decided it under.
pub(super) fn decision_of(diag: &Indeterminate) -> OrderDecision {
    match diag.decided::<SplitOrderRead>() {
        Some(SplitOrderRead::FrameAxis) => OrderDecision::FrameAxis,
        Some(SplitOrderRead::FrameArm) => OrderDecision::FrameArm,
        _ => OrderDecision::Points,
    }
}

/// Whether the unit normal `n` is a coordinate axis: two of its
/// components exactly zero (**`SplitOrderRead::FrameAxis`**, at the exact
/// band). Each component is the cosine between `n` and an axis, levered
/// by `arm` (the points' spread): the displacement along that axis the
/// plane's tilt commands across the data. Components are decided in
/// turn and only until the verdict is settled — two nonzero make the
/// plane oblique, two zero make it an axis plane — so an undecided one
/// refuses only where the verdict turns on it.
///
/// # Errors
///
/// The first undecided component, where the decided ones leave the
/// verdict open (interval lane only: an enclosure straddling zero).
fn axis_plane<T: Decide>(n: Vec3<T>, arm: Lever<T>, exact: Band) -> Result<bool, Indeterminate> {
    let (mut zero, mut nonzero) = (0, 0);
    let mut undecided = None;
    for c in [n.x, n.y, n.z] {
        match decide(SplitOrderRead::FrameAxis, Margin::levered(c, arm), exact) {
            Ok(Sign::Zero) => zero += 1,
            Ok(_) => nonzero += 1,
            Err(diag) => {
                undecided.get_or_insert(diag);
            }
        }
        if nonzero == 2 {
            return Ok(false);
        }
        if zero == 2 {
            return Ok(true);
        }
    }
    let Some(diag) = undecided else {
        unreachable!(
            "three decided components settle whether the plane is an axis plane: two of them \
             share a verdict, and the loop returns on the second"
        )
    };
    Err(diag.erased())
}

/// Total lexicographic comparison of two on-plane points by their
/// in-plane coordinates through the exact-order band — the
/// **`SplitOrderRead::OrderU`**/**`_v`** predicates.
///
/// # Errors
///
/// [`Indeterminate`] only on the interval lane (an enclosure pair
/// whose difference straddles the hairline without being an exact
/// tie).
pub(super) fn lex_cmp_as<T: Decide>(
    p: &Point3<T>,
    q: &Point3<T>,
    origin: &Point3<T>,
    frame: (Vec3<T>, Vec3<T>),
    exact: Band,
) -> Result<core::cmp::Ordering, Indeterminate> {
    use core::cmp::Ordering;
    let (wp, wq) = (*p - *origin, *q - *origin);
    for (name, a, b) in [
        (
            SplitOrderRead::OrderU.erased(),
            wp.dot(frame.0),
            wq.dot(frame.0),
        ),
        (
            SplitOrderRead::OrderV.erased(),
            wp.dot(frame.1),
            wq.dot(frame.1),
        ),
    ] {
        match decide(name, Margin::of(a - b), exact)? {
            Sign::Negative => return Ok(Ordering::Less),
            Sign::Positive => return Ok(Ordering::Greater),
            Sign::Zero => {}
        }
    }
    Ok(core::cmp::Ordering::Equal)
}

/// Stable insertion sort of point indices by the in-plane comparator
/// (null-edge counts are small; the quadratic sweep is the documented
/// posture, like mesh's CDT note). Returns the sorted permutation.
///
/// # Errors
///
/// The first comparator escalation, verbatim.
pub(super) fn sort_indices_by_point<T: Decide>(
    points: &[Point3<T>],
    plane: &SplitPlane<T>,
    band: Band,
    exact: Band,
) -> Result<Vec<usize>, Indeterminate> {
    // Fewer than two points sort trivially — no frame (and no arm)
    // is needed.
    if points.len() < 2 {
        return Ok((0..points.len()).collect());
    }
    // The lever arm for the frame gate: the points' own spread from
    // the plane origin (evaluation-lane fold, meters).
    let arm = points
        .iter()
        .fold(ExtentBall::point(plane.origin).lever(), |arm, &p| {
            arm.max(ExtentBall::point(p).lever_from(plane.origin))
        });
    let frame = in_plane_frame(plane, arm, band, exact)?;
    let mut order: Vec<usize> = (0..points.len()).collect();
    insertion_sort_by(&mut order, |&a, &b| {
        Ok(
            lex_cmp_as(&points[b], &points[a], &plane.origin, frame, exact)?
                == core::cmp::Ordering::Less,
        )
    })?;
    Ok(order)
}

/// One planar face's crossings ordered along its section line, from
/// their along-line coordinates `keys` (metres, in the face's
/// insertion order): [`sort_along`] with the gap `keys[a] − keys[b]`.
///
/// # Errors
///
/// [`sort_along`]'s.
pub(super) fn sort_along_line<T: Decide>(
    keys: &[T],
    band: Band,
) -> Result<Vec<usize>, Indeterminate> {
    sort_along(keys.len(), |a, b| keys[a] - keys[b], band)
}

/// One face's `n` crossings ordered along its section, from `gap(a, b)`:
/// how far crossing `a` lies past crossing `b` along the section, in
/// metres (insertion order is index order). Returns the permutation.
///
/// Every comparison is against the run's band (**`SplitOrderRead::LineOrder`**),
/// not the exact one: two crossings of one face are either a real
/// distance apart along its section or one point computed twice
/// (several null edges at one point — the Fig. 14.2 notch's tip — or a
/// crossing and its interval twin), and the exact band would order the
/// second kind by rounding or, on the interval lane, escalate on it. An
/// insertion sort that stops at the first predecessor not definitely
/// after leaves coincident crossings in insertion order; then
/// [`coincident_runs`] puts every run of Zero gaps back in insertion
/// order, so the result is a function of the verdicts.
///
/// **Residual: a chain of sub-ε gaps.** The comparator is banded, so
/// it is not transitive: three crossings of one face whose successive
/// gaps are each Zero (≤ ε) while their span lands in the window
/// `(ε, K·ε)` — all three within about `1.2·ε` of each other, a
/// cluster the reduction's own sliver gates normally refuse first —
/// sort in an order that can depend on their insertion order. The
/// result is still a function of the verdicts (the run is put back in
/// insertion order), but not of the positions alone.
///
/// # Errors
///
/// A comparison in the band's ambiguity window — two crossings of one
/// face neither certainly apart nor certainly at one point, whose
/// pairing the order decides.
pub(super) fn sort_along<T: Decide>(
    n: usize,
    gap: impl Fn(usize, usize) -> T,
    band: Band,
) -> Result<Vec<usize>, Indeterminate> {
    sort_along_runs(n, gap, band).map(|runs| runs.concat())
}

/// [`sort_along`], its crossings left in their runs at one point.
///
/// # Errors
///
/// [`sort_along`]'s.
pub(super) fn sort_along_runs<T: Decide>(
    n: usize,
    gap: impl Fn(usize, usize) -> T,
    band: Band,
) -> Result<Vec<Vec<usize>>, Indeterminate> {
    let mut sorted: Vec<usize> = (0..n).collect();
    insertion_sort_by(&mut sorted, |&before, &at| {
        Ok(
            decide(SplitOrderRead::LineOrder, Margin::of(gap(at, before)), band)
                .map_err(Escalation::erased)?
                == Sign::Negative,
        )
    })?;
    coincident_runs(sorted, gap, band)
}

/// `sorted` cut into its runs of successive crossings one point apart
/// (**`SplitJoinRead::LineGap`** Zero on `gap(next, previous)`), each in
/// insertion (index) order.
///
/// # Errors
///
/// A gap in the band's ambiguity window.
pub(super) fn coincident_runs<T: Decide>(
    sorted: Vec<usize>,
    gap: impl Fn(usize, usize) -> T,
    band: Band,
) -> Result<Vec<Vec<usize>>, Indeterminate> {
    let mut runs: Vec<Vec<usize>> = Vec::new();
    for i in sorted {
        match runs.last_mut() {
            Some(run)
                if decide(
                    SplitJoinRead::LineGap,
                    Margin::of(gap(i, run[run.len() - 1])),
                    band,
                )
                .map_err(Escalation::erased)?
                    == Sign::Zero =>
            {
                run.push(i);
            }
            _ => runs.push(vec![i]),
        }
    }
    for run in &mut runs {
        run.sort_unstable();
    }
    Ok(runs)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;

    use geom_core::test_support::fixture_lever;

    /// **The frame's one refusal quotes the member nearest to passing**:
    /// the largest arm of the schedule's oblique members, not the first.
    /// The plane's normal lies along the first oblique member (and tilted
    /// off it), so that member's arm is the smallest, and a refusal on it
    /// would quote a margin no tightened tolerance passes first.
    #[test]
    fn the_frame_refusal_quotes_the_member_nearest_to_passing() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let exact = exact_band().unwrap();
        let (_, oblique) = crate::containment::SCHEDULE.split_at(3);
        for tilt in [0.0, 1e-3, 3e-2] {
            let n = (oblique[0] + Vec3::new(tilt, -tilt, 0.0)).normalize();
            let plane = crate::test_support::split_plane(Point3::new(0.0, 0.0, 0.0), n, tol);
            let o = plane.origin;
            let d = n.cross(Vec3::new(1.0, 0.0, 0.0)).normalize() * (0.4 * band.zero());
            let points = [o, o + d, o - d];
            let arm = points.iter().fold(0.0f64, |m, p| m.max((*p - o).norm()));
            let n = plane.normal.get();
            let arms: Vec<f64> = oblique
                .iter()
                .map(|r| (*r - n * n.dot(*r)).norm() / r.norm() * arm)
                .collect();
            let nearest = arms.iter().copied().fold(0.0f64, f64::max);
            assert!(
                arms[0] < nearest,
                "tilt {tilt}: the first member is not the nearest"
            );
            let Err(diag) = sort_indices_by_point(&points, &plane, band, exact) else {
                panic!("tilt {tilt}: expected a refusal");
            };
            assert_eq!(
                diag.margin.diagnostic_f64_for_error_text().value(),
                Some(nearest),
                "tilt {tilt}: the arm quoted, of {arms:?}"
            );
        }
    }

    /// **Points all within the zero band of the plane's origin give the
    /// frame no direction**: every schedule member's arm decides Zero, and
    /// the frame refuses once, on the gate's rejection of the member
    /// nearest to passing — one escalation on the frame's log, carrying
    /// the decided margin, never a poisoned one. The join's sentence keeps
    /// its ending. On an axis plane and an oblique one, for coincident
    /// points and points spread within the band.
    #[test]
    fn points_at_the_origin_refuse_the_frame_once_on_a_decided_arm() {
        use geom_core::k_stats::Bracket;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let exact = exact_band().unwrap();
        let s3 = 3.0f64.sqrt().recip();
        let oblique = crate::test_support::split_plane(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(s3, s3, s3),
            tol,
        );
        let s2 = 2.0f64.sqrt().recip();
        for (label, plane, along) in [
            ("y = 1", plane_y1(), Vec3::new(1.0, 0.0, 0.0)),
            ("oblique", oblique, Vec3::new(s2, -s2, 0.0)),
        ] {
            let o = plane.origin;
            for spread in [0.0, 0.1, 0.4] {
                let d = along * (spread * band.zero());
                let bracket = Bracket::open();
                let got = sort_indices_by_point(&[o, o + d, o - d], &plane, band, exact);
                let recorded = bracket.finish();
                let Err(diag) = got else {
                    panic!("{label}, {spread}: expected a refusal, got {got:?}");
                };
                assert_eq!(
                    diag.predicate,
                    Some(SplitOrderRead::FrameArm.erased()),
                    "{label}, {spread}"
                );
                assert_eq!(
                    diag.margin.rejected_sign(),
                    Some(Sign::Zero),
                    "{label}, {spread}: the decided arm"
                );
                assert_eq!(
                    recorded
                        .escalations
                        .iter()
                        .map(|e| e.source)
                        .collect::<Vec<_>>(),
                    vec![diag],
                    "{label}, {spread}: once on the frame"
                );
                let said = crate::chord_join::JoinError::OrderEscalated {
                    decision: decision_of(&diag),
                    diag,
                }
                .render(geom_brep::recourse::Reading::Build);
                assert!(
                    said.starts_with("which direction in the section plane to order points along")
                        && said.ends_with(&format!(
                            "{}. {}",
                            diag.payload(),
                            geom_core::MOVE_RECOURSE
                        )),
                    "{label}, {spread}: {said}"
                );
            }
        }
    }

    fn plane_y1() -> SplitPlane<f64> {
        crate::test_support::split_plane(
            Point3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::Tol::witness(),
        )
    }

    /// Totality and stability on the y = 1 plane: keys are (x, z)
    /// exactly (u = e_x, v = −e_z for n = e_y); bit-identical ties
    /// keep insertion order.
    #[test]
    fn lex_sort_total_and_stable() {
        let band = Band::linear(Tol::witness()).unwrap();
        let exact = exact_band().unwrap();
        let pts = [
            Point3::new(2.0, 1.0, 0.0),
            Point3::new(1.0, 1.0, 5.0),
            Point3::new(1.0, 1.0, 5.0), // bit-identical tie with index 1
            Point3::new(1.0, 1.0, -1.0),
            Point3::new(-7.0, 1.0, 9.0),
        ];
        let order = sort_indices_by_point(&pts, &plane_y1(), band, exact).unwrap();
        // u = x ascending; v = (n × u)·w = −z, so larger z sorts first.
        assert_eq!(order, vec![4, 1, 2, 3, 0]);
    }

    /// The comparator is exact: values one ULP apart order strictly
    /// (an ε-banded comparator would call them equal — the
    /// engineered-out fragility).
    #[test]
    fn one_ulp_apart_orders_strictly() {
        let band = Band::linear(Tol::witness()).unwrap();
        let exact = exact_band().unwrap();
        let plane = plane_y1();
        let frame = in_plane_frame(&plane, fixture_lever(1.0), band, exact).unwrap();
        let a = Point3::new(1.0, 1.0, 0.0);
        let b = Point3::new(f64::from_bits(1.0f64.to_bits() + 1), 1.0, 0.0);
        let cmp = |p, q| lex_cmp_as(&p, &q, &plane.origin, frame, exact).unwrap();
        assert_eq!(cmp(a, b), core::cmp::Ordering::Less);
        assert_eq!(cmp(b, a), core::cmp::Ordering::Greater);
        assert_eq!(cmp(a, a), core::cmp::Ordering::Equal);
    }

    /// A cap chord's two crossings under a plane whose normal lies in
    /// the xz plane, at the interval scalar: computed (the chord's
    /// half-width is a square root), so each is an enclosure, and they
    /// share every coordinate but y. The oblique frame orders them by
    /// that separation; a frame built from the x axis is perpendicular
    /// to it, and a straddling `SplitOrderRead::OrderU` refused them.
    #[test]
    fn an_oblique_plane_orders_a_chord_along_an_axis_at_interval() {
        use geom_core::test_support::RawEnds as _;
        use geom_core::{Interval, Real};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let exact = exact_band().unwrap();
        let iv = Interval::from_f64;
        for t in [0.9_f64, 1.2, 1.4] {
            let plane = crate::test_support::split_plane(
                Point3::new(iv(0.0), iv(0.0), iv(0.5)),
                Vec3::new(iv(t.sin()), iv(0.0), iv(t.cos())),
                tol,
            );
            let x0 = iv(0.5) * iv(t.cos()) / iv(t.sin());
            let y0 = (iv(1.0) - x0 * x0).sqrt();
            assert!(y0.hi() > y0.lo(), "tilt {t}: the crossings are computed");
            let pts = [Point3::new(x0, y0, iv(0.0)), Point3::new(x0, -y0, iv(0.0))];
            let order = sort_indices_by_point(&pts, &plane, band, exact)
                .unwrap_or_else(|e| panic!("tilt {t}: {e:?}"));
            assert_eq!(order, vec![1, 0], "tilt {t}: −y first");
        }
    }

    /// A normal component the exact band cannot call zero or not, where
    /// the verdict turns on it (one other component zero, one nonzero),
    /// refuses naming the axis-plane test, and the join's sentence says
    /// so: the two lanes would build different frames.
    #[test]
    fn a_normal_component_straddling_zero_refuses_the_frame() {
        use geom_core::{Interval, Real};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let exact = exact_band().unwrap();
        let iv = Interval::from_f64;
        let plane = crate::test_support::split_plane(
            Point3::new(iv(0.0), iv(0.0), iv(0.0)),
            Vec3::new(iv(1.0), Interval::from_bounds(-1e-300, 1e-300), iv(0.0)),
            tol,
        );
        let err = in_plane_frame(&plane, fixture_lever(iv(1.0)), band, exact).unwrap_err();
        assert_eq!(err.predicate, Some(SplitOrderRead::FrameAxis.erased()));
        let said = crate::chord_join::JoinError::OrderEscalated {
            decision: decision_of(&err),
            diag: err,
        }
        .render(geom_brep::recourse::Reading::Build);
        assert_eq!(
            said,
            format!(
                "whether the section plane's normal lies along a coordinate axis is undecided: \
                 {}. Recourse: move the geometry",
                err.payload()
            ),
            "the frame's axis test ends in the join's lever alone"
        );
    }

    /// A normal component straddling zero does not refuse where the
    /// other two settle the verdict: two definitely nonzero components
    /// make the plane oblique whatever the third reads.
    #[test]
    fn a_straddling_component_beside_two_nonzero_ones_is_an_oblique_plane() {
        use geom_core::{Interval, Real};
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let exact = exact_band().unwrap();
        let iv = Interval::from_f64;
        let plane = crate::test_support::split_plane(
            Point3::new(iv(0.0), iv(0.0), iv(0.0)),
            Vec3::new(Interval::from_bounds(-1e-12, 1e-12), iv(0.3), iv(1.0)),
            tol,
        );
        in_plane_frame(&plane, fixture_lever(iv(1.0)), band, exact)
            .unwrap_or_else(|e| panic!("the frame refused: {e:?}"));
    }

    /// The split `in_plane_frame` reads off the schedule: the first
    /// three members are the unit axes, and no later member is an axis
    /// (each has at most one zero component).
    #[test]
    fn the_schedule_opens_with_the_three_axes_and_only_them() {
        let (axes, oblique) = crate::containment::SCHEDULE.split_at(3);
        let unit = [(1.0, 0.0, 0.0), (0.0, 1.0, 0.0), (0.0, 0.0, 1.0)];
        for (a, want) in axes.iter().zip(unit) {
            assert_eq!((a.x, a.y, a.z), want, "an axis member");
        }
        for r in oblique {
            let zeros = [r.x, r.y, r.z].iter().filter(|c| **c == 0.0).count();
            assert!(zeros <= 1, "{r:?} is an axis among the oblique members");
        }
    }

    /// No two oblique members lie near one line (|cos| < 0.99, about 8°
    /// apart), so a unit normal is within the frame gate's band of at
    /// most one of them and the oblique search always finds a member.
    #[test]
    fn no_two_oblique_schedule_members_lie_near_one_line() {
        let oblique = &crate::containment::SCHEDULE[3..];
        for (i, a) in oblique.iter().enumerate() {
            for b in &oblique[i + 1..] {
                let cos = a.dot(*b).abs() / (a.norm() * b.norm());
                assert!(cos < 0.99, "{a:?} and {b:?}: |cos| = {cos}");
            }
        }
    }

    /// Along one line: ascending keys; keys a few ULPs apart (one point,
    /// computed twice) keep insertion order; a gap in the window
    /// refuses, naming the line-gap predicate.
    #[test]
    fn along_a_line_coincident_keys_keep_insertion_order_and_a_window_gap_refuses() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let up = |x: f64| f64::from_bits(x.to_bits() + 1);
        let keys = [2.0, up(up(0.5)), -1.0, 0.5, up(0.5)];
        assert_eq!(
            sort_along_line(&keys, band).unwrap(),
            vec![2, 1, 3, 4, 0],
            "−1, then the three keys at 0.5 in insertion order, then 2"
        );
        let mid = 0.5 * (1.0 + tol.k()) * tol.eps();
        let err = sort_along_line(&[0.0, mid], band).unwrap_err();
        assert_eq!(err.predicate, Some(SplitOrderRead::LineOrder.erased()));
    }
}
