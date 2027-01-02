//! **Whether a face's loops close on a periodic chart, and wind it as a
//! face's boundary does**: one decision for every lane that reads a face
//! on a cylinder, a torus or a cone chart — the cylinder quadrature
//! ([`super::quad`]), the cylinder, torus and cone closed forms
//! ([`super::curved`]) and the spiric wall ([`super::spiric`]). The
//! cone keeps what is its own: a loop through the apex, where its
//! azimuth is undefined, and the apex as the chart's puncture, which a
//! face that holds it winds about.
//!
//! At each junction the edge before ends where the edge after starts:
//! their chart points differ by a whole number of periods in each
//! periodic coordinate and by nothing else. The gap left once those
//! periods are taken off, metered in metres, is decided against the
//! junction's stated slack ([`require_junction_closed`]). With every
//! junction closed, a loop's turns about each periodic direction are
//! whole numbers, read two ways by what the lane holds:
//!
//! - an interval lane holds each junction's chart ends, and its turns are
//!   the sum of the whole periods each junction's gap is nearest
//!   ([`interval_loop_turns`]);
//! - a closed form holds its carriers, and reads a loop's total angle —
//!   its edges' end-to-end turns and its junctions' short turns — at
//!   half-turn thresholds, then decides it a whole number of turns
//!   within its stated slack ([`closed_form_windings`]).
//!
//! A face's boundary is simple closed curves that bound one connected
//! region, so each loop turns at most once about each direction, the
//! face's loops turn zero times together, and at most two of them turn
//! at all ([`require_boundary_windings`]): integer facts that decide
//! nothing in the band.
//!
//! A lane whose closed form cannot fold a legal winding configuration —
//! the torus's, for a seamless band — refuses it as its own inventory
//! after this decision has passed it.

use geom_core::interval::{Interval, certified_hi};
use geom_core::{Band, Decide, InfSpeed, Margin, Point3, Real, Sign, Vec3};

use super::bracket::{AbsEnclosure, lo_or_refuse, mid, pt};
use super::thin::Thin;
use super::{LoopEdge, PropsCheck, PropsError};
use crate::dihedral::decide;

geom_core::decisions! {
    /// Whether a face's loops close on its chart and turn about it as a
    /// boundary does.
    pub enum ChartLoopRead {
        /// A junction's gap is zero.
        JunctionClosed,
        /// A circle stands clear of the axis it is carried to.
        AxisInside,
        /// A loop is a whole number of turns.
        LoopWhole,
        /// How many turns a loop makes, by the half-turn marks.
        LoopTurns,
        /// Which way a loop turns.
        LoopSense,
    }
}

/// Each carrier's end lies within the run's ε of the vertex it ends
/// at, so two meet there within `2ε`: in the chart metric, `3ε`. The
/// corpus needs it: on the geom-brep, topo and sweep suites at
/// ε = 1e-12, 3428 junctions of real faces read up to `1.99ε` beyond
/// their end slack alone.
pub(super) const VERTEX_SLACK: f64 = 3.0;

/// A closed form's junction and loop slack, [`VERTEX_SLACK`]`·ε` (m).
fn vertex_slack<T: Decide>(band: Band) -> T {
    band.zero_width()
        .times(geom_core::lit!(VERTEX_SLACK))
        .at::<T>()
}

/// How far `gap` exceeds what `slack` allows: `0` within it, so a
/// closed junction reads zero rather than a negative margin the band
/// would hold as near. `NaN` stays `NaN` ([`geom_core::Real::max`]).
pub(super) fn excess<T: Decide>(gap: T, slack: T) -> T {
    (gap - slack).max(T::zero())
}

fn escalated(cause: geom_core::Indeterminate) -> PropsError {
    PropsError::Escalated {
        cause,
        check: PropsCheck::Inventory,
    }
}

/// **One junction closes** (`ChartLoopRead::JunctionClosed`): `gap` is
/// the junction's chart gap, less whole periods, in excess of its stated
/// slack (metres; `0` within it), read with the band `(ε, Kε)`:
///
/// - **closed** when it is zero: every gap the reading admits is within
///   the slack and `ε`;
/// - **open** ([`PropsError::ChartLoopOpen`]) when it is positive: no gap
///   the reading admits is within the slack and `Kε`;
/// - **escalated** otherwise. A junction the reading cannot decide is
///   never measured.
pub(super) fn require_junction_closed<T: Decide, A: geom_core::MarginTerms>(
    gap: Margin<T, A>,
    band: Band,
) -> Result<(), PropsError> {
    match decide(ChartLoopRead::JunctionClosed, gap, band).map_err(|e| escalated(e.erased()))? {
        Sign::Zero => Ok(()),
        Sign::Positive => Err(PropsError::ChartLoopOpen),
        Sign::Negative => unreachable!("an excess is never negative ([`excess`])"),
    }
}

/// **A face's loops wind its chart as a boundary does**
/// ([`PropsError::LoopsWindChart`]). `windings[i][c]` is loop `i`'s
/// whole turns about direction `c`:
///
/// - each loop turns at most once about each direction;
/// - the face's loops turn zero times together about each;
/// - at most two loops turn at all. A face is one connected region, and
///   disjoint loops that wind a cylinder or a torus are parallel: the
///   region between two consecutive ones is an annulus, so a connected
///   region has at most two of them on its boundary. Four rims of one
///   cylinder, wound `+ + − −` or `+ − − +` up the axis, pass the first
///   two checks and bound no single face.
pub(super) fn require_boundary_windings<const N: usize>(
    windings: &[[i64; N]],
) -> Result<(), PropsError> {
    for c in 0..N {
        let mut total = 0i64;
        for k in windings {
            if k[c].abs() > 1 {
                return Err(PropsError::LoopsWindChart);
            }
            total = total.saturating_add(k[c]);
        }
        if total != 0 {
            return Err(PropsError::LoopsWindChart);
        }
    }
    if windings
        .iter()
        .filter(|k| k.iter().any(|&kc| kc != 0))
        .count()
        > 2
    {
        return Err(PropsError::LoopsWindChart);
    }
    Ok(())
}

/// One junction of an interval lane's loop, read off its chart images,
/// per coordinate `c`: `delta[c]`, the edge before's end less the edge
/// after's start, formed before it is widened; `lever[c]`, an enclosure of the metres one unit of
/// that coordinate moves a point at the junction; `turns[c]`, the whole
/// periods the caller reads off a periodic coordinate's gap
/// ([`nearest_turns`]), `0` on one that is not; and `slack`, the two
/// ends' own certified slack (metres).
pub(super) struct IntervalJunction<const N: usize> {
    pub(super) delta: [Thin; N],
    pub(super) lever: [Interval; N],
    pub(super) turns: [f64; N],
    pub(super) slack: f64,
}

/// **An interval lane's loop closes**, returning its whole turns about
/// each coordinate.
///
/// At each junction each coordinate's gap is taken less the whole number
/// `m` of periods the caller read off it, and the junction's gap is
/// `G = Σ lever·|Δ − m·τ|` over the coordinates, an enclosure. `Δ` and
/// `m·τ` are read thin ([`Thin`]), so what is charged as a gap is the two
/// ends' gap and a width in proportion to it, not to the size of the
/// terms an end is summed from. Its two bounds' excesses over the slack `S` (the ends' own and
/// [`VERTEX_SLACK`]`·ε`) are the two ends of the one decision
/// ([`require_junction_closed`]). A loop's chart images are
/// continuous along each edge, so once every junction is closed its
/// turns are the sum of its junctions' `m`.
pub(super) fn interval_loop_turns<T: Decide, const N: usize>(
    junctions: impl IntoIterator<Item = IntervalJunction<N>>,
    band: Band,
) -> Result<[i64; N], PropsError> {
    let mut turns = [0i64; N];
    for j in junctions {
        let mut gap = pt(0.0);
        let m = j.turns;
        for (c, &mc) in m.iter().enumerate() {
            gap = gap + j.lever[c] * (j.delta[c] - Thin::turns(mc)).enclosed().abs_enclosure();
        }
        let slack = j.slack + VERTEX_SLACK * band.zero();
        require_junction_closed(
            Margin::<T>::between(
                excess(lo_or_refuse(gap), slack),
                excess(certified_hi(gap), slack),
            ),
            band,
        )?;
        // `m` is finite here: a refused enclosure reads `NaN` in the gap
        // and escalates above. The cast saturates.
        #[allow(clippy::cast_possible_truncation)]
        for c in 0..N {
            turns[c] = turns[c].saturating_add(m[c] as i64);
        }
    }
    Ok(turns)
}

/// The whole number of periods `m` nearest a junction's gap `delta`'s
/// midpoint: what the rotational lane reads once per junction
/// (`quad::rotational`'s `Junction::turns`) and hands to
/// [`interval_loop_turns`], its connectors and its lift alike.
pub(super) fn nearest_turns(delta: Interval) -> f64 {
    // period: owed — should read its carrier's or chart's period; filed in
    // work/onecopy/a-turn-read-off-a-value-or-a-literal-remains-at-f64.md
    (mid(delta) / core::f64::consts::TAU).round()
}

/// One junction of a closed-form loop: per periodic coordinate, the
/// signed angle from the edge before's end to the edge after's start,
/// the short way round (rad), and the radius that meters it (m); and
/// the gap in the chart's other coordinate, if it is not periodic (m).
pub(super) struct Joint<T, const N: usize> {
    pub(super) turn: [(T, T); N],
    pub(super) flat: T,
}

/// One edge of a closed-form loop, per periodic coordinate: its signed
/// turn between its own two ends (rad), the angle by which that turn
/// misses carrying its start's direction onto its end's (rad), and the
/// least radius the edge is read at (m).
#[derive(Clone, Copy)]
pub(super) struct EdgeTurn<T> {
    pub(super) sweep: T,
    pub(super) miss: T,
    pub(super) lever: T,
}

impl<T: Real> EdgeTurn<T> {
    /// An edge that turns `sweep` from a start direction to an end
    /// direction whose dot and cross products about the turn's axis are
    /// `arms`: its miss is the principal angle from the start turned by
    /// `sweep` to the end, near zero for a sweep that agrees with its
    /// ends, so it is read clear of the branch cut whatever the sweep.
    pub(super) fn new(sweep: T, (dot, cross): (T, T), lever: T) -> Self {
        let (s, c) = sweep.sin_cos();
        Self {
            // atan2: turn — the angle between two directions, atan2(cross, dot)
            sweep,
            miss: (cross * c - dot * s).atan2(dot * c + cross * s),
            lever,
        }
    }

    /// An edge whose sweep agrees with its own ends by construction —
    /// the short turn between them, or a sum of principal angles between
    /// its evaluated points with each branch decided — so it misses them
    /// by nothing, exactly: its miss is zero, rather than that sweep read
    /// back against the ends it was read off, which at the interval
    /// scalar charges the points' own width as a disagreement.
    pub(super) fn exact(sweep: T, lever: T) -> Self {
        Self {
            sweep,
            miss: T::zero(),
            lever,
        }
    }

    /// The short turn about the unit `axis` from the offset `a` to the
    /// offset `b` ([`turn_about`]): read off their very arms, it misses
    /// them by nothing ([`EdgeTurn::exact`]).
    pub(super) fn short(axis: Vec3<T>, a: Vec3<T>, b: Vec3<T>, lever: T) -> Self {
        Self::exact(turn_about(axis, a, b), lever)
    }

    /// A circle's turn about the unit `axis` (through `origin`) between
    /// its traversal ends `(a, b)`: `own`, its stored turn about its own
    /// `centre` in the traversal's sense, carried to the axis at each
    /// end by the turn from the end's offset from the centre to its
    /// offset from the axis. That turn is read clear of the branch cut
    /// while the axis passes inside the circle, less than a quarter turn
    /// from any point of it: decided for the face by
    /// [`require_axis_inside`]. Its miss is `own`'s against the turn its
    /// edge's `span` makes ([`span_turn`]), since the carry adds to the
    /// sweep exactly what it adds to the ends' turn and cancels.
    pub(super) fn carried(
        axis: Vec3<T>,
        origin: Point3<T>,
        centre: Point3<T>,
        (own, span): (T, T),
        (a, b): (Point3<T>, Point3<T>),
        lever: T,
    ) -> Self {
        let carry = |p: Point3<T>| turn_about(axis, p - centre, p - origin);
        Self {
            sweep: own + carry(b) - carry(a),
            miss: span - own,
            lever,
        }
    }

    /// [`Self::carried`] of a circle whose centre stands `off` the axis,
    /// `from` its ends' offsets from the centre: each end is carried over
    /// that one step ([`turn_over`]), so the axis is read at the centre
    /// alone.
    pub(super) fn carried_over(
        axis: Vec3<T>,
        (own, span): (T, T),
        from: (Vec3<T>, Vec3<T>),
        off: Vec3<T>,
        lever: T,
    ) -> Self {
        Self {
            sweep: own + turn_over(axis, from.1, off) - turn_over(axis, from.0, off),
            miss: span - own,
            lever,
        }
    }
}

/// **The turn a circle's edge makes by its own span**, in its traversal:
/// its parameter's advance `t1 − t0`, taken back where the edge is walked
/// reversed, and turned over where the circle's parameter runs against
/// the sense it is read in, `along ≤ 0` (`along` the circle's axis
/// against the axis turned about, off zero by the parse).
///
/// An edge's ends are its carrier at `t0` and `t1`, and a circle's
/// parameter is its angle, so this is the angle between its ends about
/// its own centre, whole turns included. It is a difference of two
/// stored numbers: a turn read off the same span differs from it by
/// nothing at `f64`, and by that span's own width at an enclosure.
/// Measured off the two points instead, the angle would round by the
/// points' place over the radius, and a loop of many arcs would sum that.
pub(super) fn span_turn<T: Real>(edge: &LoopEdge<T>, along: T) -> T {
    let run = if edge.forward {
        edge.t1 - edge.t0
    } else {
        edge.t0 - edge.t1
    };
    along.select_le_zero(-run, run)
}

/// The signed angle about the unit `axis` from the offset `a` to the
/// offset `b`, both from a point of the axis, the short way round.
pub(super) fn turn_about<T: Real>(axis: Vec3<T>, a: Vec3<T>, b: Vec3<T>) -> T {
    let (dot, cross) = turn_arms(axis, a, b);
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    cross.atan2(dot)
}

/// The signed angle about the unit `axis` from the offset `a` to
/// `a + step`: [`turn_about`] of the two, with its sine arm read as
/// `(axis × a)·step`. So a short step's turn is as wide as the step, and
/// neither end's own reading against the axis enters it.
pub(super) fn turn_over<T: Real>(axis: Vec3<T>, a: Vec3<T>, step: Vec3<T>) -> T {
    let across = a - axis * a.dot(axis);
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    axis.cross(across)
        .dot(step)
        .atan2(across.norm_squared() + across.dot(step))
}

/// [`turn_about`]'s cosine and sine arms: the dot and cross products about
/// the unit `axis` of the offsets `a` and `b` less their parts along it,
/// `a_p·b_p` and `(a_p × b_p)·axis`.
///
/// The cosine arm has two spellings of one real, each widening in its own
/// regime at an enclosure, so an enclosure scalar meets them
/// ([`Real::meet_readings`]) and a point scalar reads the first alone:
///
/// - **Projected**: the parts along the axis formed and subtracted, then
///   the product. Subtracting them widens every component by the arm's
///   length times the axis's width, which the product at the arm's length
///   reads again: wide on arms far from the axis (a 990 m wall of 400
///   arcs, `far_walls_of_many_arcs`).
/// - **Product identity**: `a_p·b_p = a·b − (a·axis)(b·axis)` where
///   `|axis| = 1`, which holds of the true axis an enclosure of a unit
///   axis contains, so the enclosure evaluation encloses it. The axis's
///   width enters only through the product of the two parts along it,
///   but `a·b` and that product cancel: wide on arms whose parts along
///   the axis dwarf their parts about it (a rim at height 1 about a
///   cylinder narrower than `Kε`, `periodic_chart_closure`).
///
/// The sine arm is met the same way, its second spelling
/// `(a_p × b_p)·axis = (a × b)·axis`, true for any axis since every cross
/// term the parts along it add is square to it, so it reads no part.
///
/// A point scalar reads the projected spellings alone. The meet is kept
/// for a far wall at a fine band, at the values
/// [`Real::meet_readings`] names.
pub(super) fn turn_arms<T: Real>(axis: Vec3<T>, a: Vec3<T>, b: Vec3<T>) -> (T, T) {
    let (a_p, b_p) = (a - axis * a.dot(axis), b - axis * b.dot(axis));
    let dot = T::meet_readings(a_p.dot(b_p), || a.dot(b) - a.dot(axis) * b.dot(axis));
    let cross = T::meet_readings(a_p.cross(b_p).dot(axis), || a.cross(b).dot(axis));
    (dot, cross)
}

/// A two-way choice of a vector by a value's sign
/// ([`Real::select_le_zero`]).
pub(super) fn pick<T: Real>(by: T, le: Vec3<T>, gt: Vec3<T>) -> Vec3<T> {
    Vec3::new(
        by.select_le_zero(le.x, gt.x),
        by.select_le_zero(le.y, gt.y),
        by.select_le_zero(le.z, gt.z),
    )
}

/// **`Δu − Δsin u` of an edge**, `u` its azimuth about the unit `k` from
/// the direction `e` (any length), off its traversal ends' offsets `from`
/// and `to` from a point of the axis and its turn `du`: `g(u₁) − g(u₀)`, `g(t) = t − sin t`
/// ([`Real::less_sin`]), where both ends stand on `e`'s side of the axis
/// and it turns under a half, so that a thin face's cube of the turn is
/// no cancellation; elsewhere as written, `sin u` read off the ends'
/// arms, where nothing cancels. Read the other way, its exact negative.
pub(super) fn turn_less_sine<T: Decide>(
    k: Vec3<T>,
    e: Vec3<T>,
    (from, to): (Vec3<T>, Vec3<T>),
    du: T,
) -> T {
    let (c0, s0) = turn_arms(k, e, from);
    let (c1, s1) = turn_arms(k, e, to);
    let sin = |c: T, s: T| s / (c.powi(2) + s.powi(2)).sqrt();
    let front = c0.min(c1).min(T::pi() - du.abs());
    // atan2: turn — each end arm's angle from `e`, atan2(cross, dot)
    let ahead = s1.atan2(c1).less_sin() - s0.atan2(c0).less_sin();
    let past = du - (sin(c1, s1) - sin(c0, s0));
    front.select_le_zero(past, ahead)
}

/// One closed-form loop: its edges' turns and its joints, in loop order.
pub(super) struct ChartLoop<T, const N: usize> {
    pub(super) edges: Vec<[EdgeTurn<T>; N]>,
    pub(super) joints: Vec<Joint<T, N>>,
}

/// **A closed form's circle sits clear of the axis it is carried to**
/// (`ChartLoopRead::AxisInside`): `radius`, the circle's radius about the
/// axis (the core circle), is definitely positive, at least `Kε`. The
/// parse holds the circle's centre within `ε` of the axis (the core
/// circle), so the axis then passes inside the circle: seen from any
/// point of it, the circle's centre and the axis are less than a quarter
/// turn apart, and the turn carrying the circle's stored turn to the
/// axis ([`EdgeTurn::carried`] and the tube's analogue) is read clear of
/// its branch cut. `Kε` is also the least radius the parse's axis class
/// admits a rim at (`FaceRead::CircleAxisClass`, `r_c·|n_c·â|` definite),
/// so a call at a circle's own radius refuses nothing the parse admits:
/// the torus decides it at each parallel's own, and at its minor radius
/// for its meridians; the cylinder once, at its least rim's radius (not
/// the surface's, which a rim's may exceed by up to `ε`: a cylinder
/// narrower than `Kε` may carry rims the axis class admits). A circle
/// narrower than `Kε` is within its own band, and this closed form has
/// no reading of it ([`PropsError::NotIsoRectangle`]).
pub(super) fn require_axis_inside<T: Decide>(radius: T, band: Band) -> Result<(), PropsError> {
    if decide(ChartLoopRead::AxisInside, Margin::of(radius), band)
        .map_err(|e| escalated(e.erased()))?
        == Sign::Positive
    {
        Ok(())
    } else {
        Err(PropsError::NotIsoRectangle {
            what: ChartLoopRead::AxisInside.key(),
        })
    }
}

/// **A closed form's loops close and wind as a face's boundary does**,
/// returning each loop's whole turns per periodic coordinate: each
/// loop's junctions closed ([`require_joints_closed`]: a closed form's
/// carriers end exactly where they are evaluated, so a junction's slack
/// is [`VERTEX_SLACK`]`·ε` and its gap is one value), its whole turns
/// ([`closed_loop_turns`]), then [`require_boundary_windings`].
pub(super) fn closed_form_windings<T: Decide, const N: usize>(
    loops: &[ChartLoop<T, N>],
    band: Band,
) -> Result<Vec<[i64; N]>, PropsError> {
    let mut windings = Vec::with_capacity(loops.len());
    for l in loops {
        require_joints_closed(&l.joints, band)?;
        windings.extend(closed_loop_turns([l], band)?);
    }
    require_boundary_windings(&windings)?;
    Ok(windings)
}

/// **A closed form's loops are each a whole number of turns**, per
/// periodic coordinate, before the face's windings are asked whether
/// they bound one region; their junctions are decided closed already
/// ([`require_joints_closed`], or the caller's own reading in space).
///
/// A loop's total angle about a direction is `W = Σ sweep + Σ turn`: its
/// edges' sweeps and the short turns across its junctions. The caller's
/// sweep is each edge's turn about the surface's own axis (or core
/// circle) between that edge's own two ends, never a nominal:
///
/// - a rim's (a meridian's) stored turn is about its own centre, which
///   the parse admits up to `ε` off the axis (the core circle); its ends
///   then sit up to `≈ 2ε/R` farther or less far round the axis than
///   that turn says, arc by arc, and that does not cancel across
///   carriers. So the caller carries the stored turn to the axis at each
///   end ([`EdgeTurn::carried`], and the tube's analogue);
/// - an edge that nominally turns nothing in a coordinate (a ruling, a
///   meridian's azimuth, a parallel's tube angle) is read as the short
///   turn between its ends: a ruling certified axial may still turn by
///   `ε/R`, and a loop may hold any number of them.
///
/// [`loop_turns`] reads the whole number `k` of `W` at half-turn
/// thresholds, metered at the loop's largest junction radius; they are
/// clear by `π` times any radius.
///
/// **Whether `W` is that whole number is decided edge by edge**
/// (`ChartLoopRead::LoopWhole`). Each edge's sweep carries its start's
/// direction onto its end's up to a whole number of turns, and the angle
/// by which it misses ([`EdgeTurn`]) is metered at the least radius
/// the edge is read at: summed over the loop, against
/// [`VERTEX_SLACK`]`·ε`. What is left of `W` is
/// the short turns through the loop's vertices, a whole number of turns
/// by construction, so nothing more is decided of it. A residual past
/// the slack is a sweep that disagrees with its edge's ends
/// ([`PropsError::LoopsWindChart`]), and in the band it escalates. Each
/// edge's rounding is charged at its own radius: an azimuth read within
/// `ρ` of the axis rounds by `≈ u·|p|/ρ`, metres at `ρ` but far more at
/// a loop's largest radius.
///
/// **A miss is stated where it is exact.** An edge whose sweep agrees
/// with its own ends by construction misses them by nothing, and says
/// so ([`EdgeTurn::exact`], [`EdgeTurn::short`]); a circle's turn
/// carried to the axis misses its ends by what its own turn misses its
/// edge's span ([`EdgeTurn::carried`], [`span_turn`]), the carry
/// cancelling. What is left to miss is a turn paired with another edge's
/// span, which reaches the loop apart from its edge. Read back against
/// the ends' points, a sweep that agrees with them would be charged
/// those points' rounding, edge by edge: on a 990 m wall of 400 arcs
/// that passes the slack at `ε = 1e-12`.
///
/// The interval lanes ([`interval_loop_turns`]) read each edge's own
/// chart ends, so their turns are exact by construction and ask no such
/// question.
pub(super) fn closed_loop_turns<'a, T: Decide + 'a, const N: usize>(
    loops: impl IntoIterator<Item = &'a ChartLoop<T, N>>,
    band: Band,
) -> Result<Vec<[i64; N]>, PropsError> {
    let slack = vertex_slack(band);
    let mut windings = Vec::new();
    for l in loops {
        let mut w = [T::zero(); N];
        let mut off = [T::zero(); N];
        for e in &l.edges {
            for c in 0..N {
                w[c] = w[c] + e[c].sweep;
                off[c] = off[c] + e[c].lever * e[c].miss.abs();
            }
        }
        let mut lever = [T::zero(); N];
        for j in &l.joints {
            for c in 0..N {
                w[c] = w[c] + j.turn[c].0;
                lever[c] = lever[c].max(j.turn[c].1);
            }
        }
        let mut k = [0i64; N];
        for c in 0..N {
            k[c] = loop_turns(w[c], lever[c], band)?;
            if k[c].abs() > 1 {
                // Past one turn: refused as no boundary's.
                continue;
            }
            if decide(
                ChartLoopRead::LoopWhole,
                Margin::of(excess(off[c], slack)),
                band,
            )
            .map_err(|e| escalated(e.erased()))?
                != Sign::Zero
            {
                return Err(PropsError::LoopsWindChart);
            }
        }
        windings.push(k);
    }
    Ok(windings)
}

/// **A closed form's junctions close** ([`require_junction_closed`]):
/// each gap, `Σ lever·|turn| + |flat|`, against [`VERTEX_SLACK`]`·ε`.
pub(super) fn require_joints_closed<T: Decide, const N: usize>(
    joints: &[Joint<T, N>],
    band: Band,
) -> Result<(), PropsError> {
    for j in joints {
        let gap = j
            .turn
            .iter()
            .fold(j.flat.abs(), |g, &(turn, lever)| g + lever * turn.abs());
        require_gap_closed(gap, band)?;
    }
    Ok(())
}

/// **A closed form's junction closes**, its gap `gap` (m) one value read
/// against [`VERTEX_SLACK`]`·ε` ([`require_junction_closed`]).
pub(super) fn require_gap_closed<T: Decide>(gap: T, band: Band) -> Result<(), PropsError> {
    require_junction_closed(Margin::of(excess(gap, vertex_slack(band))), band)
}

/// **A closed loop's whole turns** from its total angle `W` (rad),
/// metered at `lever` (`ChartLoopRead::LoopTurns`, `ChartLoopRead::LoopSense`):
/// `0` when `|W|` is short of a half turn, `±1` when it is past one and
/// short of three, `±2` for any more. A whole number of turns is clear of
/// each threshold by `π·lever`; a `W` in the band of one is no whole
/// number, so the loop does not close. Whether `W` is that whole number
/// is the caller's decision ([`closed_form_windings`]).
fn loop_turns<T: Decide>(w: T, lever: T, band: Band) -> Result<i64, PropsError> {
    let classify_as =
        |name: ChartLoopRead, margin| decide(name, margin, band).map_err(|e| escalated(e.erased()));
    let half = |halves: T| Margin::metered(T::pi() * halves - w.abs(), InfSpeed::new(lever));
    match classify_as(ChartLoopRead::LoopTurns, half(T::one()))? {
        Sign::Positive => return Ok(0),
        Sign::Zero => return Err(PropsError::ChartLoopOpen),
        Sign::Negative => {}
    }
    let k = match classify_as(ChartLoopRead::LoopTurns, half(T::from_f64(3.0)))? {
        Sign::Positive => 1,
        Sign::Negative => 2,
        Sign::Zero => return Err(PropsError::ChartLoopOpen),
    };
    match classify_as(
        ChartLoopRead::LoopSense,
        Margin::metered(w, InfSpeed::new(lever)),
    )? {
        Sign::Positive => Ok(k),
        Sign::Negative => Ok(-k),
        Sign::Zero => Err(PropsError::ChartLoopOpen),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point3, Tol, Vec3};

    /// One loop of one closed junction and one edge whose sweep is
    /// `excess` metres (at a radius of `1`) off its ends, which turn by
    /// nothing.
    fn off_a_whole_turn<T: Decide>(excess: f64, band: Band) -> Result<Vec<[i64; 1]>, PropsError> {
        let one = ChartLoop {
            edges: vec![[EdgeTurn::new(
                T::from_f64(excess),
                (T::one(), T::zero()),
                T::one(),
            )]],
            joints: vec![Joint {
                turn: [(T::zero(), T::one())],
                flat: T::zero(),
            }],
        };
        closed_form_windings(&[one], band)
    }

    /// **A loop whose total turn is off a whole number of turns refuses**
    /// (`ChartLoopRead::LoopWhole`), at `f64` and at the interval scalar:
    /// within the loop's `3ε` it reads its turns; past it by `2Kε` it is
    /// no boundary ([`PropsError::LoopsWindChart`]); past it by `2ε`, in
    /// the band, it escalates.
    #[test]
    fn a_loop_off_a_whole_turn_refuses_and_in_the_band_escalates() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (zero, k) = (band.zero(), band.k());
        let within = VERTEX_SLACK * zero - 0.5 * zero;
        let past = VERTEX_SLACK * zero + 2.0 * k * zero;
        let in_band = VERTEX_SLACK * zero + 2.0 * zero;
        for (scalar, run) in [
            ("f64", off_a_whole_turn::<f64> as fn(f64, Band) -> _),
            ("interval", off_a_whole_turn::<Interval>),
        ] {
            assert_eq!(
                run(within, band),
                Ok(vec![[0]]),
                "within the slack at {scalar}"
            );
            assert_eq!(
                run(past, band),
                Err(PropsError::LoopsWindChart),
                "past the slack at {scalar}"
            );
            assert!(
                matches!(run(in_band, band), Err(PropsError::Escalated { .. })),
                "in the band at {scalar}"
            );
        }
    }
    /// **Each edge's miss is charged at its own radius**, not at the
    /// loop's least: an edge at a radius of `1` whose sweep misses its
    /// ends by `2Kε` past the slack refuses beside an edge read a
    /// millionth as far out, at `f64` and at the interval scalar.
    #[test]
    fn an_edges_miss_is_charged_at_its_own_radius() {
        let band = Band::linear(Tol::witness()).unwrap();
        let past = VERTEX_SLACK * band.zero() + 2.0 * band.escalate();
        fn run<T: Decide>(past: f64, band: Band) -> Result<Vec<[i64; 1]>, PropsError> {
            let edges = vec![
                [EdgeTurn::new(
                    T::from_f64(past),
                    (T::one(), T::zero()),
                    T::one(),
                )],
                [EdgeTurn::new(
                    T::zero(),
                    (T::one(), T::zero()),
                    T::from_f64(1e-6),
                )],
            ];
            let joints = (0..2)
                .map(|_| Joint {
                    turn: [(T::zero(), T::one())],
                    flat: T::zero(),
                })
                .collect();
            closed_form_windings(&[ChartLoop { edges, joints }], band)
        }
        assert_eq!(
            run::<f64>(past, band),
            Err(PropsError::LoopsWindChart),
            "f64"
        );
        assert_eq!(
            run::<Interval>(past, band),
            Err(PropsError::LoopsWindChart),
            "interval"
        );
    }

    /// **A short turn misses nothing; a carried turn misses by its own
    /// turn's miss about its centre**, at `f64` and at the interval
    /// scalar, on a unit arc whose centre sits `1e-3` off an axis through
    /// `(480, −320, 1200)`. The short turn of two directions is their
    /// principal angle, its miss exactly zero. The arc's own turn of
    /// `1.2`, carried to the axis, sweeps the ends' turn about the axis
    /// and misses nothing; an own turn `1e-3` long sweeps `1e-3` past it
    /// and misses by `−1e-3`, each within the ends' own rounding
    /// (`u·|p|`, a kilometre out). Carried over the centre's one offset
    /// ([`EdgeTurn::carried_over`]) it reads the same. At the interval
    /// scalar each enclosure is under `1e-12` wide.
    #[test]
    fn a_short_turn_misses_nothing_and_a_carried_turn_misses_by_its_own() {
        fn rows<T: Decide>(read: impl Fn(T) -> (f64, f64), scalar: &str) {
            let lit = T::from_f64;
            let z = Vec3::new(T::zero(), T::zero(), T::one());
            let short = EdgeTurn::short(
                z,
                Vec3::new(T::one(), T::zero(), lit(5.0)),
                Vec3::new(lit(0.6), lit(0.8), lit(-2.0)),
                T::one(),
            );
            let (lo, hi) = read(short.miss);
            assert!(lo == 0.0 && hi == 0.0, "the short turn's miss at {scalar}");
            let (lo, hi) = read(short.sweep);
            let want = 0.8_f64.atan2(0.6);
            assert!(lo <= want && want <= hi, "the short turn at {scalar}");
            let axis = Vec3::new(T::zero(), T::zero(), T::one());
            let origin = Point3::new(lit(480.0), lit(-320.0), lit(1200.0));
            let centre = Point3::new(lit(480.001), lit(-320.0), lit(1200.0));
            let at = |t: f64| centre + Vec3::new(lit(t.cos()), lit(t.sin()), T::zero());
            let ends = (at(0.2), at(1.4));
            let about = turn_about(axis, ends.0 - origin, ends.1 - origin);
            for (off, what) in [(0.0, "its ends' turn"), (1e-3, "a turn 1e-3 long")] {
                let (own, span) = (lit(1.2 + off), lit(1.2));
                let from = (ends.0 - centre, ends.1 - centre);
                for turn in [
                    EdgeTurn::carried(axis, origin, centre, (own, span), ends, T::one()),
                    EdgeTurn::carried_over(axis, (own, span), from, centre - origin, T::one()),
                ] {
                    let (lo, hi) = read(turn.miss);
                    assert!(
                        lo <= -off + 1e-13 && -off - 1e-13 <= hi && hi - lo < 1e-12,
                        "the carried miss of {what} at {scalar}: [{lo}, {hi}]"
                    );
                    let (lo, hi) = read(turn.sweep - about);
                    assert!(
                        lo <= off + 1e-13 && off - 1e-13 <= hi && hi - lo < 1e-12,
                        "the carried sweep of {what} at {scalar}: [{lo}, {hi}]"
                    );
                }
            }
        }
        rows::<f64>(|x| (x, x), "f64");
        rows::<Interval>(|x| (x.lo(), x.hi()), "the interval scalar");
    }

    /// **A step's turn is the angle it goes round, with its sign**, for
    /// steps to either side, short and past a quarter turn, from an offset
    /// with a part along the axis, at `f64` and at the interval scalar.
    #[test]
    fn a_step_turns_by_the_angle_it_goes_round() {
        fn rows<T: Decide>(read: impl Fn(T) -> (f64, f64), scalar: &str) {
            let lit = T::from_f64;
            let z = Vec3::new(T::zero(), T::zero(), T::one());
            let at = |r: f64, u: f64, h: f64| Vec3::new(lit(r * u.cos()), lit(r * u.sin()), lit(h));
            for by in [-2.5, -0.5, -1e-6, 1e-6, 0.5, 2.5] {
                let from = at(2.0, 0.3, 5.0);
                let (lo, hi) = read(turn_over(z, from, at(0.7, 0.3 + by, -1.0) - from));
                assert!(
                    lo <= by + 2e-15 && by - 2e-15 <= hi && hi - lo < 1e-13,
                    "a step of {by} at {scalar}: [{lo}, {hi}]"
                );
            }
        }
        rows::<f64>(|x| (x, x), "f64");
        rows::<Interval>(|x| (x.lo(), x.hi()), "the interval scalar");
    }
}
