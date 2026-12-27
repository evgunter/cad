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
//!
//! The answers are [`ScrewStand`]'s. A pair that crosses any other way, or
//! that the section's certified distances do not tell apart, is not one that
//! this reading serves: the Boolean refuses it before it reads an edge
//! (`topo`'s operand gate).

use geom::surfaces::screw::SweptByScrew;
use geom::surfaces::screw_fit::ScrewNet;
use geom::{Curve3, NurbsSurface, Surface};
use geom_core::interval::{certified_hi, certified_lo, max_bound, min_bound};
use geom_core::k_stats::{Magnitude, decide, decide_magnitude};
use geom_core::lift::InclusionTarget;
use geom_core::{
    Band, Decide, Indeterminate, Interval, Margin, Point3, Real, Sign, SpanLocate as _,
};

use crate::curve_pair::Span;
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
        /// How far a point of the wall stands off the surface, on one side.
        Side,
    }
}

/// How a screw's wall stands to a surface (module docs).
#[derive(Clone, Copy, Debug)]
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
    /// They cross, and not in a row: a point of the wall is shown on each
    /// side.
    Crosses,
    /// None of these is shown.
    Untold,
}

/// **How the whole of `wall`, a screw's, stands to the whole of `other`**
/// (module docs). `None` where `wall` is no screw's wall, and
/// [`ScrewStand::Untold`] for a surface that is neither a plane nor a
/// round cylinder. Each reader of a pair asks this anew: the operands' surfaces
/// are the same ones at every stage, the reading costs a few numbers, and an
/// answer carried from the gate would have to follow faces that a cut
/// divides.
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
    let Some((net, radii)) = approx.screw_net().and_then(|n| {
        let radii = n.radii()?;
        Some((n, radii))
    }) else {
        return Some(Ok(ScrewStand::Untold));
    };
    let stand = Standing {
        stated,
        wall: wall.spline_chart()?,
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
        | Surface::Spheroid { .. }
        | Surface::Torus { .. }
        | Surface::Spindle { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => Ok(ScrewStand::Untold),
    })
}

/// **The rows of a screw's wall that may hold a point within `r` of `q`, or
/// within the band past that**, as a run of the chart's `v`, which may run
/// past its ends: the rows at `q`'s height, within `r`, twice the band's
/// escalation and what the wall's points are off their rows' heights. Every
/// point of the wall on another row is farther off. `None` where `wall` is no
/// screw's wall that reads as one, or a number of it, of `q` or of `r` is not
/// a point.
#[must_use]
pub fn screw_rows_near<T: Decide>(
    wall: &Surface<T>,
    (q, r): (Point3<T::Value>, T::Value),
    band: Band,
) -> Option<(f64, f64)> {
    let approx = wall.approx()?;
    let stated = approx.screw()?;
    let net = approx.screw_net()?;
    let read = |x: T| Some(Interval::point(x.point_value()?));
    let frame = &stated.screw.frame;
    let (from, axis) = (frame.origin(), frame.axis());
    let along =
        |q: T::Value, o: T, n: T| Some((Interval::point(q.point_value()?) - read(o)?) * read(n)?);
    let height =
        along(q.x, from.x, axis.x)? + along(q.y, from.y, axis.y)? + along(q.z, from.z, axis.z)?;
    let room = Interval::point(r.point_value()?)
        + Interval::point(band.escalate()) * Interval::integer(2)
        + Interval::point(net.height_slack());
    let rows = |h: Interval| Some(h / read(stated.rise)? * Interval::point(net.chart_end()));
    let ends = |h: Interval| Some((certified_lo(rows(h)?), certified_hi(rows(h)?)));
    let (a, b) = (ends(height - room)?, ends(height + room)?);
    let (lo, hi) = (min_bound(a.0, b.0), max_bound(a.1, b.1));
    (lo.is_finite() && hi.is_finite()).then_some((lo, hi))
}

/// **Whether `carrier` over `(t0, t1)`, a spline that runs flat and square to
/// the axis of `wall`'s screw, meets the wall at isolated points only.**
///
/// The wall has one row at that height ([`ScrewStand::Row`]), so this is a
/// question of two curves in one plane, and no turn of the wall is read. A
/// point within `x` of the wall is within `x` of one of its rows near that
/// height, which runs aside of the row itself by what a row runs for each unit
/// that it climbs: the two curves are read on a band that much wider, and
/// where they stand apart on it the carrier stands apart from the wall on
/// `band`.
///
/// `None` where nothing says so: another carrier or another wall, a carrier
/// that is not flat to the band, one past the wall's ends, or two curves that
/// the curve-pair reader does not find apart but at crossings.
#[must_use]
pub fn crosses_a_row<T: Decide + geom::StoresFoot>(
    wall: &Surface<T>,
    (carrier, (t0, t1)): (&Curve3<T>, (T, T)),
    band: Band,
) -> Option<()> {
    if !matches!(carrier, Curve3::Nurbs(_)) {
        return None;
    }
    let approx = wall.approx()?;
    let (stated, net) = (approx.screw()?, approx.screw_net()?);
    let axis = stated.screw.frame.axis();
    let read = |x: T| Some(Interval::point(x.point_value()?));
    // How far the carrier's span runs along the axis off one point of it.
    let on = carrier.eval(t0);
    let window = geom::cover::ParamWindow::new(t0.min(t1), t0.max(t1));
    let (low, high) = carrier.cover_over(window).ok()?.range_along(on, axis);
    let off = max_bound(certified_hi(-read(low)?), certified_hi(read(high)?));
    if off.is_nan() || off > band.zero() {
        return None;
    }
    let square = Surface::Plane {
        frame: stated.screw.frame.with_origin(on),
    };
    let Some(Ok(ScrewStand::Row { v, end })) = screw_stand(wall, &square, band) else {
        return None;
    };
    let chart = wall.spline_chart()?;
    let row = match end {
        Some(end) => crate::nurbs_iso::boundary_iso_v(chart, end == ChartEnd::High).ok()?,
        None => crate::nurbs_iso::interior_iso_u(&chart.transposed(), v).ok()?,
    };
    let row = Curve3::Nurbs(std::sync::Arc::new(row));
    // What a row runs sideways for each unit that it climbs, and how far the
    // rows stand that hold what is within the band of the carrier.
    let run = Interval::point(net.radii()?.far) * read(stated.screw.rate())?;
    let slack = Interval::point(net.height_slack()) * Interval::integer(2) + Interval::point(off);
    let escalate = Interval::point(band.escalate());
    let wide = certified_hi(escalate + run.powi(2).sqrt() * (escalate + slack) + slack);
    let wide = Band::new(band.zero() / band.escalate() * wide, wide).ok()?;
    let met = crate::curve_pair::meet(
        &Span::new(carrier, (t0.min(t1), t0.max(t1))),
        &Span::new(&row, (T::zero(), T::one())),
        wide,
    )
    .ok()?;
    met.shared.is_none().then_some(())
}

struct Standing<'a, T: Real> {
    stated: &'a SweptByScrew<T>,
    wall: &'a NurbsSurface<T>,
    net: &'a ScrewNet,
    near: f64,
    far: f64,
    band: Band,
}

impl<T: Decide> Standing<'_, T> {
    /// A bound of the net's, in metres, as the scalar holds it.
    fn bound(x: f64) -> T {
        // from_f64: owed(a-screw-walls-certified-bounds-enter-as-t) — a certified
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
            Magnitude::Positive => {
                return Ok(self.sides(|p| (p - plane.origin()).dot(n)));
            }
            Magnitude::Zero => {}
        }
        let height = -low / along;
        let above =
            |x: T| decide(ScrewStandRead::Height, Margin::of(x), self.band).map_err(|e| e.erased());
        let row = |v: T, end| Ok(ScrewStand::Row { v, end });
        let end = Self::bound(self.net.chart_end());
        match above(height)? {
            Sign::Zero => return row(T::zero(), Some(ChartEnd::Low)),
            Sign::Negative => return Ok(ScrewStand::Untold),
            Sign::Positive => {}
        }
        match above(rise - height)? {
            Sign::Zero => row(end, Some(ChartEnd::High)),
            Sign::Negative => Ok(ScrewStand::Untold),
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
        let off = |p: Point3<T>| (p - cylinder.origin()).cross(axis).norm();
        let apart = off(frame.origin()).max(off(frame.origin() + frame.axis() * rise));
        let (far, near) = (Self::bound(self.far), Self::bound(self.near));
        let slack = Self::bound(self.net.height_slack());
        let within = radius - apart - far;
        let about = near * frame.axis().dot(axis).abs() - apart - radius;
        let beside = apart - rise * frame.axis().cross(axis).norm() - far - radius;
        Ok(if self.keeps_off(within.max(about).max(beside) - slack)? {
            ScrewStand::Clear
        } else {
            self.sides(|p| off(p) - radius)
        })
    }

    /// Whether the wall is shown to cross a surface, `off` a point's signed
    /// distance from it: of a grid of the wall's points, the farthest on
    /// each side is off it. A crossing that the grid misses is
    /// [`ScrewStand::Untold`].
    fn sides(&self, off: impl Fn(Point3<T>) -> T) -> ScrewStand<T> {
        // work-bound: unspendable — every point is read, and which crossings are shown turns on how many
        const ACROSS: u32 = 16;
        // work-bound: unspendable — every point is read, and which crossings are shown turns on how many
        const ALONG: u32 = 8;
        let part = |i: u32, n: u32| T::integer(i) / T::integer(n);
        let end = Self::bound(self.net.chart_end());
        let mut most = [None::<T>; 2];
        for i in 0..=ACROSS {
            for j in 0..=ALONG {
                let x = off(self.wall.eval(part(i, ACROSS), part(j, ALONG) * end));
                for (most, x) in most.iter_mut().zip([x, -x]) {
                    *most = Some(most.map_or(x, |m| m.max(x)));
                }
            }
        }
        let shown = most.into_iter().flatten().all(|x| {
            let read = decide(ScrewStandRead::Side, Margin::of(x), self.band);
            matches!(read, Ok(Sign::Positive))
        });
        if shown {
            ScrewStand::Crosses
        } else {
            ScrewStand::Untold
        }
    }
}
