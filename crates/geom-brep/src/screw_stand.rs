//! **How a screw's wall stands to a surface that it may meet**, decided
//! once, off its flat section and never along its turns.
//!
//! Every row of a screw's wall is one section turned and lifted
//! ([`geom::surfaces::screw`]), so what the wall does against a surface
//! that the turn leaves alone is known before anything is searched:
//!
//! - **A plane square to the axis** meets it in one row of its chart, the
//!   one at the plane's height, or passes above or below it.
//! - **A cylinder along the axis** meets it nowhere where it keeps outside
//!   the farthest that the section reaches, or inside the nearest.
//! - **A cylinder about the axis** meets it in whole columns of its chart,
//!   one wherever the section's distance from the axis passes the radius. A
//!   section that stays at the radius for a part runs along the cylinder.
//!
//! Two bounded parts of the pair are read by their heights along the axis
//! alone ([`screw_parts`]): a part past an end of the wall's meets it
//! nowhere but in that end's plane, whatever its surface.
//!
//! The answers are [`ScrewStand`]'s. A pair that crosses any other
//! way is not one that this reading serves: the Boolean refuses it before
//! it reads an edge (`topo`'s operand gate).

use geom::Surface;
use geom::surfaces::screw::SweptByScrew;
use geom::surfaces::screw_fit::ScrewNet;
use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::k_stats::{Magnitude, decide, decide_magnitude};
use geom_core::lift::InclusionTarget;
use geom_core::period::Period;
use geom_core::{Band, Decide, Indeterminate, Interval, Margin, Point3, Real, Sign};

use crate::ssi::ChartEnd;

geom_core::decisions! {
    /// How a screw's wall stands to another surface.
    pub enum ScrewStandRead {
        /// The wall keeps off the surface: the least room between them.
        Room,
        /// A plane is square to the axis: how far it leans over the
        /// wall's reach.
        Square,
        /// A square plane's height above an end of the wall.
        Height,
        /// A cylinder is about the screw's axis: how far apart the two axes
        /// stand over the wall's heights.
        About,
        /// How far the wall runs past a cylinder's radius at an end of its
        /// section.
        Side,
        /// How far past an end of the wall's heights another run of
        /// heights along the axis starts.
        Past,
        /// The most that a column of the wall is off a cylinder about the
        /// axis.
        OnRadius,
        /// The least that a column of the wall is off a cylinder about the
        /// axis.
        OffRadius,
    }
}

/// How a screw's wall stands to a surface (module docs).
#[derive(Clone, Debug)]
pub enum ScrewStand<T> {
    /// They meet nowhere.
    Clear,
    /// They meet in one whole row of the wall's chart.
    Row {
        /// The row, in the chart.
        v: T,
        /// The end of the chart that it is, where it is one.
        end: Option<ChartEnd>,
    },
    /// They meet in whole columns of the wall's chart, one or more, in
    /// order along the section.
    Columns(Vec<ScrewColumn<T>>),
    /// The surface is a cylinder about the axis, and the wall runs along it or
    /// touches it: its section stays at the radius for a part, or comes to it
    /// and turns back.
    Along,
    /// None is decided: they may cross in any other way.
    Crosses,
}

/// A column of a screw's wall that a cylinder about its axis meets it in.
#[derive(Clone, Copy, Debug)]
pub struct ScrewColumn<T> {
    /// The column, in the chart.
    pub u: T,
    /// The end of the chart that it is, where it is one.
    pub end: Option<ChartEnd>,
    /// Below the sine that the wall crosses the cylinder at, over the part
    /// of the wall that meets it about this column.
    pub across: f64,
}

/// **How the whole of `wall`, a screw's, stands to the whole of `other`**
/// (module docs). `None` where `wall` is no screw's wall, and
/// [`ScrewStand::Crosses`] for a surface that is neither a plane nor a
/// cylinder.
///
/// # Errors
///
/// The reading in band: a plane near an end of the wall, or leaning by
/// about the tolerance, or a surface about the tolerance from the wall.
pub fn screw_stand<T: Decide>(
    wall: &Surface<T>,
    other: &Surface<T>,
    band: Band,
) -> Option<Result<ScrewStand<T>, Indeterminate>> {
    let approx = wall.approx()?;
    let stated = approx.screw()?;
    // A net that does not read as its screw's is served by nothing here.
    let Some((net, radii)) = approx
        .screw_net()
        .and_then(|n| Some((n.clone(), n.radii()?)))
    else {
        return Some(Ok(ScrewStand::Crosses));
    };
    let stand = Standing {
        stated,
        net: &net,
        near: radii.near,
        far: radii.far,
        band,
    };
    Some(match other {
        Surface::Plane { frame } => stand.plane(frame),
        Surface::Cylinder { frame, radius } => stand.cylinder(frame, radius.get()),
        Surface::Cone { .. }
        | Surface::Sphere { .. }
        | Surface::Torus { .. }
        | Surface::Spindle { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => Ok(ScrewStand::Crosses),
    })
}

/// **The farthest that a screw's wall reaches from its axis**, in metres, as
/// its net holds it. `None` where `wall` is no screw's wall that reads as one.
#[must_use]
pub fn screw_reach<T: Decide>(wall: &Surface<T>) -> Option<T> {
    let approx = wall.approx()?;
    approx.screw()?;
    // from_f64: owed(bounds-re-enter-t-through-from-computed-with-no-row) — a certified
    // bound on the whole wall, a length
    Some(T::from_f64(approx.screw_net()?.radii()?.far))
}

/// **The rows of a screw's wall that a point may stand within the band
/// of**, as a run of the chart's `v`, which may run past its ends: the rows
/// at the point's height, within twice the band's escalation and what the
/// wall's points are off their rows' heights. Past them every point of the
/// wall is farther from it than the band. `None` where `wall` is no screw's
/// wall that reads as one, or a number of it or of `q` is not a point.
#[must_use]
pub fn screw_rows_near<T: Decide>(
    wall: &Surface<T>,
    q: Point3<T>,
    band: Band,
) -> Option<(f64, f64)> {
    let approx = wall.approx()?;
    let stated = approx.screw()?;
    let net = approx.screw_net()?;
    let read = |x: T| Some(Interval::point(x.point_value()?));
    let frame = &stated.screw.frame;
    let (from, axis) = (q - frame.origin(), frame.axis());
    let height = read(from.x)? * read(axis.x)?
        + read(from.y)? * read(axis.y)?
        + read(from.z)? * read(axis.z)?;
    let room = Interval::point(band.escalate()) * Interval::integer(2)
        + Interval::point(net.height_slack());
    let rows = |h: Interval| Some(h / read(stated.rise)? * Interval::point(net.chart_end()));
    let ends = |h: Interval| Some((certified_lo(rows(h)?), certified_hi(rows(h)?)));
    let (a, b) = (ends(height - room)?, ends(height + room)?);
    let (lo, hi) = (min_bound(a.0, b.0), max_bound(a.1, b.1));
    (lo.is_finite() && hi.is_finite()).then_some((lo, hi))
}

/// How two bounded parts stand to each other along a screw's axis
/// ([`screw_parts`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heights {
    /// A gap parts them.
    Apart,
    /// They share the height of one plane alone, to within the band.
    Touch,
    /// They share more, or none of that is decided.
    Shared,
}

/// **Whether a bounded part of a screw's wall and a bounded part of
/// anything else share no height along the axis but that of the plane
/// between them**: `wall` and `other` are the least and the greatest height
/// of each, along [`geom::Frame::axis`] of the screw's frame from any one
/// point, the wall's read off its boundary.
///
/// A row of the wall is a section at one height, so the wall's part is
/// highest and lowest on its boundary, to within what the net is off its
/// rows' heights. Where they do, the two meet on the boundary of
/// each, if at all, and never inside the wall.
///
/// # Errors
///
/// The gap between the two in band.
pub fn screw_parts<T: Decide>(
    surface: &Surface<T>,
    wall: (T, T),
    other: (T, T),
    band: Band,
) -> Option<Result<Heights, Indeterminate>> {
    let net = surface
        .approx()
        .filter(|a| a.screw().is_some())?
        .screw_net()?;
    let slack = Standing::bound(net.height_slack());
    let gap = (other.0 - wall.1).max(wall.0 - other.1) - slack;
    Some(
        decide(ScrewStandRead::Past, Margin::of(gap), band)
            .map(|s| match s {
                Sign::Positive => Heights::Apart,
                Sign::Zero => Heights::Touch,
                Sign::Negative => Heights::Shared,
            })
            .map_err(|e| e.erased()),
    )
}

/// **How the column `u` of `wall`, a screw's, stands to `other`**, all of
/// it: whether it lies on it to within the band's zero, a cylinder about the
/// axis whose radius the section is at there, or keeps off it, past the
/// band. `None` where neither is decided, and for any other pair.
#[must_use]
pub fn column_on<T: Decide>(
    wall: &Surface<T>,
    u: T,
    other: &Surface<T>,
    band: Band,
) -> Option<bool> {
    let Surface::Cylinder { frame, radius } = other else {
        return None;
    };
    let approx = wall.approx()?;
    let (stated, net) = (approx.screw()?, approx.screw_net()?);
    let (least, most) = net.off_radius(u.point_value()?, radius.get().point_value()?);
    let bound = Standing::<T>::bound;
    let apart = axes_apart(stated, frame);
    // Undecided is an answer here, and withholds what the caller asked for.
    let on = decide_magnitude(
        ScrewStandRead::OnRadius,
        Margin::of(bound(most) + apart),
        band,
    );
    if on.is_ok_and(|m| m == Magnitude::Zero) {
        return Some(true);
    }
    let off = decide(
        ScrewStandRead::OffRadius,
        Margin::of(bound(least) - apart),
        band,
    );
    off.is_ok_and(|s| s == Sign::Positive).then_some(false)
}

/// How much of a turn is left on each side of where a column may meet an
/// edge ([`column_stretches`]). A stretch is so well clear of the meeting
/// that neither the net nor the band has a say at its ends, and shorter than
/// the turn between two meetings.
const BESIDE: f64 = 0.3;

/// The most of a turn that an edge may go round the axis by and be read as
/// standing on one ray of it ([`column_stretches`]).
const ON_A_RAY: f64 = 0.02;

/// **The parts of the column `u` of `wall`, a screw's, that an edge may
/// meet**, as runs of the chart's `v` in order, none touching the next: the
/// edge's heights along the axis are `heights`, measured as
/// [`geom::Frame::origin`] is by its dot with it. A column passes each height
/// once and each ray from the axis once a turn, so an edge that keeps to one
/// height, or a ruling, meets a short part of it and the rest, however many
/// turns it has, is not read. `None` where a number of it is not a point, or
/// a turn is so short that the band reaches across it.
#[must_use]
pub fn column_stretches<T: Decide>(
    wall: &Surface<T>,
    u: T,
    (edge, span): (&geom::Curve3<T>, (T, T)),
    heights: (T, T),
    band: Band,
) -> Option<Vec<(T, T)>> {
    let approx = wall.approx()?;
    let (stated, net) = (approx.screw()?, approx.screw_net()?);
    let frame = &stated.screw.frame;
    let q = net.section_point(u.point_value()?)?;
    let turn = stated.screw.climb.point_value()?;
    let least = turn.abs().min((q.0 * q.0 + q.1 * q.1).sqrt()) * (BESIDE - 2.0 * ON_A_RAY) / 2.0;
    let room = 64.0 * (band.escalate() + net.height_slack());
    if least.partial_cmp(&room) != Some(core::cmp::Ordering::Greater) {
        return None;
    }
    // Turns from the chart's start, which run up it whichever the hand.
    let whole = (stated.rise.point_value()? / turn).abs();
    let from = (frame.origin() - Point3::origin()).dot(frame.axis());
    let at = |h: T| {
        Some(
            (h - from).point_value()? / turn
                * (stated.rise.point_value()?.signum() * turn.signum()),
        )
    };
    let (a, b) = (at(heights.0)?, at(heights.1)?);
    let low = (a.min(b) - BESIDE).max(0.0);
    let high = (a.max(b) + BESIDE).min(whole);
    let mut runs = Vec::new();
    match ray(frame, edge, span) {
        Some(azimuth) => {
            let hand = turn.signum() * stated.rise.point_value()?.signum();
            // atan2: turn — the angle between two directions, atan2(cross, dot)
            let ahead = (azimuth - Real::atan2(q.1, q.0)) / Period::<f64>::angle().length() * hand;
            let mut k = (low - BESIDE - ahead).ceil();
            while k + ahead <= high + BESIDE {
                runs.push((
                    (k + ahead - BESIDE).max(low),
                    (k + ahead + BESIDE).min(high),
                ));
                k += 1.0;
            }
        }
        None => runs.push((low, high)),
    }
    let chart = |t: f64| {
        // from_f64: owed(bounds-re-enter-t-through-from-computed-with-no-row) — where a part
        // of the chart that is read ends, which nothing rests on past what it keeps clear of
        T::from_f64(if t >= whole {
            net.chart_end()
        } else {
            t / whole * net.chart_end()
        })
    };
    let kept = runs.into_iter().filter(|r| r.0 < r.1);
    Some(kept.map(|r| (chart(r.0), chart(r.1))).collect())
}

/// The azimuth of the ray from the axis of `frame` that a straight edge
/// stands on, all along it; `None` for any other edge.
fn ray<T: Decide>(frame: &geom::Frame<T>, edge: &geom::Curve3<T>, span: (T, T)) -> Option<f64> {
    if !matches!(edge, geom::Curve3::Line(_)) {
        return None;
    }
    let round = |t: T| {
        let d = edge.eval(t) - frame.origin();
        let (x, y) = (d.dot(frame.u_ref()), d.dot(frame.v_ref()));
        // atan2: turn — the angle between two directions, atan2(cross, dot)
        Some(Real::atan2(y.point_value()?, x.point_value()?))
    };
    let (a, b) = (round(span.0)?, round(span.1)?);
    // Between two points less than half a turn apart a segment goes the
    // short way round.
    let turn = Period::<f64>::angle();
    let by = turn.near(b, a) - a;
    (by.abs() < ON_A_RAY * turn.length()).then_some(a)
}

/// The farthest that a screw's axis stands from a cylinder's, over the
/// heights of the wall that `stated` sweeps: at one of the segment's ends.
pub(crate) fn axes_apart<T: Real>(stated: &SweptByScrew<T>, cylinder: &geom::Frame<T>) -> T {
    let frame = &stated.screw.frame;
    let off = |p: Point3<T>| (p - cylinder.origin()).cross(cylinder.axis()).norm();
    off(frame.origin()).max(off(frame.origin() + frame.axis() * stated.rise))
}

struct Standing<'a, T: Real> {
    stated: &'a SweptByScrew<T>,
    net: &'a ScrewNet,
    near: f64,
    far: f64,
    band: Band,
}

impl<T: Decide> Standing<'_, T> {
    /// A bound of the net's, in metres, as the scalar holds it.
    fn bound(x: f64) -> T {
        // from_f64: owed(bounds-re-enter-t-through-from-computed-with-no-row) — a certified
        // bound on the whole wall, a length
        T::from_f64(x)
    }

    /// Whether the wall keeps off the surface, by the least room there is.
    fn keeps_off(&self, room: T) -> Result<bool, Indeterminate> {
        decide(ScrewStandRead::Room, Margin::of(room), self.band)
            .map(|s| s == Sign::Positive)
            .map_err(|e| e.erased())
    }

    /// Against a plane. A point of the wall at height `h` stands off the
    /// plane by the axis's own distance there, to within the wall's reach
    /// times the sine that the plane leans by.
    fn plane(&self, plane: &geom::Frame<T>) -> Result<ScrewStand<T>, Indeterminate> {
        let (frame, rise) = (&self.stated.screw.frame, self.stated.rise);
        let n = plane.axis();
        let along = frame.axis().dot(n);
        let lean = frame.axis().cross(n).norm();
        let low = (frame.origin() - plane.origin()).dot(n);
        let high = low + rise * along;
        let least = low.min(high).max((-low).min(-high));
        let slack = Self::bound(self.net.height_slack());
        if self.keeps_off(least - lean * Self::bound(self.far) - slack)? {
            return Ok(ScrewStand::Clear);
        }
        match decide_magnitude(
            ScrewStandRead::Square,
            Margin::of(lean * Self::bound(self.far)),
            self.band,
        )
        .map_err(|e| e.erased())?
        {
            Magnitude::Positive => return Ok(ScrewStand::Crosses),
            Magnitude::Zero => {}
        }
        let height = -low / along;
        let above =
            |x: T| decide(ScrewStandRead::Height, Margin::of(x), self.band).map_err(|e| e.erased());
        let row = |v: T, end| Ok(ScrewStand::Row { v, end });
        let end = Self::bound(self.net.chart_end());
        match above(height)? {
            Sign::Zero => return row(T::zero(), Some(ChartEnd::Low)),
            Sign::Negative => return Ok(ScrewStand::Crosses),
            Sign::Positive => {}
        }
        match above(rise - height)? {
            Sign::Zero => row(end, Some(ChartEnd::High)),
            Sign::Negative => Ok(ScrewStand::Crosses),
            Sign::Positive => row(height / rise * end, None),
        }
    }

    /// Against a cylinder. The screw's axis is a segment over the wall's
    /// heights, so it is farthest from the cylinder's axis at an end, and
    /// it comes nearer by no more than its length times the sine between
    /// the two. A point of the wall stands off its own axis by the
    /// section's distances, which lose no more than the cosine as the
    /// cylinder's axis sees them.
    fn cylinder(
        &self,
        cylinder: &geom::Frame<T>,
        radius: T,
    ) -> Result<ScrewStand<T>, Indeterminate> {
        let (frame, rise) = (&self.stated.screw.frame, self.stated.rise);
        let axis = cylinder.axis();
        let apart = axes_apart(self.stated, cylinder);
        let (far, near) = (Self::bound(self.far), Self::bound(self.near));
        let slack = Self::bound(self.net.height_slack());
        let within = radius - apart - far;
        let about = near * frame.axis().dot(axis).abs() - apart - radius;
        let beside = apart - rise * frame.axis().cross(axis).norm() - far - radius;
        if self.keeps_off(within.max(about).max(beside) - slack)? {
            return Ok(ScrewStand::Clear);
        }
        match decide_magnitude(ScrewStandRead::About, Margin::of(apart), self.band)
            .map_err(|e| e.erased())?
        {
            Magnitude::Positive => return Ok(ScrewStand::Crosses),
            Magnitude::Zero => {}
        }
        self.columns(radius)
    }

    /// Against a cylinder about the axis, whose radius the wall comes to.
    fn columns(&self, radius: T) -> Result<ScrewStand<T>, Indeterminate> {
        let found = (radius.point_value())
            .and_then(|radius| self.net.columns_at(radius, self.band.escalate()));
        let Some(found) = found else {
            return Ok(ScrewStand::Along);
        };
        let mut columns = Vec::with_capacity(found.len());
        for column in found {
            let (mut u, mut end) = (column.u, None);
            if let Some((high, past)) = column.end {
                let past = Margin::of(Self::bound(past));
                // question-mark: which — the side names whether the wall has this column.
                match decide(ScrewStandRead::Side, past, self.band).map_err(|e| e.erased())? {
                    // The wall stops short of the radius.
                    Sign::Negative => continue,
                    Sign::Zero if high => (u, end) = (1.0, Some(ChartEnd::High)),
                    Sign::Zero => (u, end) = (0.0, Some(ChartEnd::Low)),
                    Sign::Positive => {}
                }
            }
            let u = Self::bound(u);
            columns.push(ScrewColumn {
                u,
                end,
                across: column.across,
            });
        }
        Ok(if columns.is_empty() {
            ScrewStand::Clear
        } else {
            ScrewStand::Columns(columns)
        })
    }
}
