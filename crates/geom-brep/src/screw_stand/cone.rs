//! **How a screw's wall stands to a cone about its axis.**
//!
//! A cone about the axis has one radius at each height, which grows evenly, and
//! a point of the wall keeps its distance from the axis at every height. So
//! each point of the section is carried onto the cone at one height, and the
//! part of the section that gets there between the wall's two ends is the part
//! whose distance from the axis is between the cone's two radii there. Its
//! bounds are columns of the wall, found as a cylinder's are
//! ([`ScrewNet::columns_at`]). Over each such run the two meet in one curve, a
//! graph over the section ([`geom::surfaces::screw_fit::fit_spiral`]), and
//! nowhere else.
//!
//! Both nappes are read, each for itself: the surface has both, and which one a
//! face is on is the face's to say.
//!
//! **How far round the axis the curve goes is what limits it.** The steeper the
//! cone, the higher the curve climbs over a section, and the more of a turn it
//! makes. Its image on the cone is read within one turn
//! (`crate::pcurve_cache::projected`), so a curve that goes round by more is
//! refused here, where the angle that would do can be said.

use core::fmt;

use geom::surfaces::screw_fit::{
    CoaxialCone, ScrewNet, Spiral, SpiralCertificate, SpiralUnfit, fit_spiral,
};
use geom::{Cone, Surface};
use geom_core::k_stats::{Magnitude, Pick, decide, decide_magnitude, steer_at};
use geom_core::period::Period;
use geom_core::{
    Band, CertifiedBounds, Decide, Indeterminate, Margin, NOT_YET_ENDING, Real, Sign, Tol,
};

use super::{ScrewStand, ScrewStandRead, Standing, axes_apart};
use crate::ssi::ChartEnd;

/// How a screw's wall stands to a cone (module docs).
#[derive(Clone, Debug)]
pub enum ConeStand<T> {
    /// They meet nowhere.
    Clear,
    /// They meet in these curves and nowhere else, each on one nappe, in order
    /// along the section for each.
    Spirals(Vec<ScrewSpiral<T>>),
    /// They may meet in a way that is not served.
    Unserved(ConeUnserved),
}

/// A curve that a screw's wall meets a cone about its axis in.
#[derive(Clone, Copy, Debug)]
pub struct ScrewSpiral<T> {
    /// The nappe that it is on.
    pub cone: CoaxialCone<T>,
    /// The run of the section that it is over, in the wall's chart.
    pub run: (f64, f64),
    /// What it leaves the wall by at each end of the run.
    pub ends: [SpiralEnd; 2],
    /// Below the sine that the wall crosses the cone at, all along it.
    pub across: f64,
    /// Above how many turns it makes about the axis.
    pub turns: f64,
}

/// What a spiral leaves its wall by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpiralEnd {
    /// A column that is an end of the chart: the edge that the wall shares with
    /// the next.
    Column(ChartEnd),
    /// A row that is one: the wall's end along the screw.
    Row(ChartEnd),
}

/// Why a screw's wall and a cone are not served ([`ConeStand::Unserved`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConeUnserved {
    /// The cone's axis is not the screw's, and the two are not shown to keep
    /// apart.
    Beside,
    /// At an end of the wall the cone passes a corner of the section.
    Corner,
    /// At an end of the wall the section runs along the cone's circle there, or
    /// touches it and turns back.
    Along,
    /// The cone is a cylinder to within the tolerance, over the wall's heights.
    NoTaper,
    /// The wall comes to the axis, where the cone may have its apex.
    AtTheAxis,
    /// The curve that they meet in goes round the axis by more than a turn.
    Winds {
        /// Above how many turns it makes.
        turns: f64,
        /// A half-angle, in whole degrees from the axis, from which on any cone
        /// about the axis meets this wall, and the one that mirrors it, in less
        /// than a turn. `None` where no cone does.
        open_to: Option<u32>,
    },
    /// They are not shown to cross at an angle all along the curve.
    Grazes,
    /// The reading ended before it told.
    Unread,
}

impl fmt::Display for ConeUnserved {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Beside => {
                f.write_str("a screw's wall may meet a cone that is not about the screw's axis")
            }
            Self::Corner => f.write_str(
                "a cone passes through a corner of a thread's section, in the plane that the \
                 thread ends in",
            ),
            Self::Along => f.write_str(
                "a cone is as wide as a side of a thread's section that runs round the axis, in \
                 the plane that the thread ends in",
            ),
            Self::NoTaper => f.write_str(
                "a cone that a thread's wall may meet is a cylinder to within the tolerance, over \
                 the thread's length",
            ),
            Self::AtTheAxis => f.write_str("a screw's wall that a cone may meet comes to the axis"),
            Self::Winds { turns, .. } => write!(
                f,
                "a thread's wall meets a cone in a curve that goes round the axis by {turns:.2} \
                 turns, and one that goes round by more than one is not cut yet"
            ),
            Self::Grazes => f.write_str(
                "a screw's wall is not shown to cross a cone at an angle where the two meet",
            ),
            Self::Unread => {
                f.write_str("where a screw's wall stands to a cone about its axis is not read")
            }
        }
    }
}

impl ConeUnserved {
    /// The way through.
    #[must_use]
    pub fn recourse(&self) -> String {
        let fixed = match self {
            Self::Beside => "Recourse: put the cone on the thread's axis, or clear of the thread",
            Self::Corner | Self::Along => {
                "Recourse: move the cone, or the thread's end, along the axis by more than some \
                 ten tolerances"
            }
            Self::NoTaper => "Recourse: give a cylinder instead, or a cone that tapers more",
            Self::AtTheAxis => "Recourse: keep the thread's section clear of its axis",
            Self::Winds {
                open_to: Some(degrees),
                ..
            } => {
                return format!(
                    "Recourse: open the cone to {degrees} degrees or more from its axis, which is \
                     {} across it",
                    2 * degrees
                );
            }
            Self::Winds { open_to: None, .. } => {
                "Recourse: a section that is shorter along the axis against its climb, or end the \
                 thread clear of the cone"
            }
            Self::Grazes => "Recourse: change the cone's angle by a degree",
            Self::Unread => NOT_YET_ENDING,
        };
        fixed.into()
    }
}

/// How much of a turn a cone that [`ConeUnserved::Winds`] proposes keeps to, so
/// that what the reading of it is over by does not refuse it in turn: that is a
/// few thousandths at most.
const A_TURN_KEPT: f64 = 0.99;

/// **How the whole of `wall`, a screw's, stands to the whole of `cone`**
/// (module docs). `None` where `wall` is no screw's wall.
///
/// # Errors
///
/// The reading in band: a cone whose axis stands off the screw's by about the
/// tolerance, one that comes about so near the wall or a corner of it, one that
/// tapers by about so much, or a curve that goes round the axis by about a
/// turn.
pub fn cone_stand<T: Decide>(
    wall: &Surface<T>,
    cone: &Cone<T>,
    band: Band,
) -> Option<Result<ConeStand<T>, Indeterminate>> {
    Some(match Standing::of(wall, band)? {
        Some(stand) => stand.cone(cone),
        None => Ok(ConeStand::Unserved(ConeUnserved::Unread)),
    })
}

/// **The curve of `spiral` on `wall`, fitted and proved**
/// ([`fit_spiral`], [`ScrewNet::certify_spiral`]). `None` where `wall` is no
/// screw's wall that reads as one.
///
/// # Errors
///
/// [`SpiralUnfit`].
#[allow(clippy::type_complexity)]
pub fn fitted_spiral<T: CertifiedBounds>(
    wall: &Surface<T>,
    spiral: &ScrewSpiral<T>,
    tol: Tol,
) -> Option<Result<(Spiral<T>, SpiralCertificate), SpiralUnfit>> {
    let approx = wall.approx()?;
    let (stated, net) = (approx.screw()?, approx.screw_net()?);
    let rows = spiral.ends.map(|end| match end {
        SpiralEnd::Row(end) => Some(end == ChartEnd::High),
        SpiralEnd::Column(_) => None,
    });
    let fitted = fit_spiral((stated, &net), &spiral.cone, (spiral.run, rows), tol);
    Some(fitted.and_then(|fit| {
        let certificate = net.certify_spiral(&spiral.cone, &fit, tol)?;
        Ok((fit, certificate))
    }))
}

/// Above which half-angle, in whole degrees, a cone about the axis of the wall
/// that `net` reads meets it within [`A_TURN_KEPT`] of a turn, wherever along
/// the axis it stands.
///
/// The curve goes round by the section's own turn and by the screw's over the
/// height that it gains, `Δρ/k`. The two are added for a wall that falls
/// against the cone and taken from each other for its mirror image, so their
/// sum is enough for both.
fn open_enough(net: &ScrewNet, rate: f64) -> Option<u32> {
    let travel = net.section_travel()?;
    let left = Period::<f64>::angle().length() * A_TURN_KEPT - travel.round;
    if left.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
        return None;
    }
    let slope = rate.abs() * travel.out / left;
    let degrees = (Real::atan(slope) / Period::<f64>::angle().length() * 360.0).ceil();
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    // of an angle in `[0, 90]` degrees
    (degrees < 90.0).then_some(degrees as u32)
}

impl<T: Decide> Standing<'_, T> {
    /// Against a cone.
    fn cone(&self, cone: &Cone<T>) -> Result<ConeStand<T>, Indeterminate> {
        let (frame, rise) = (&self.stated.screw.frame, self.stated.rise);
        let unserved = |why| Ok(ConeStand::Unserved(why));
        let axis = cone.axis();
        // The cone's radius at a height of the screw, where its axis is the
        // screw's. Where it stands beside it or leans, a point of the wall is
        // off the cone by no more than that besides: the far end of the two
        // axes, and what a lean lifts a point of the wall's reach by.
        let slope = cone.slope().get() * frame.axis().dot(axis);
        let base = cone.radius_at((frame.origin() - cone.held_point()).dot(axis));
        let lean = frame.axis().cross(axis).norm();
        let (near, far) = (Self::bound(self.near), Self::bound(self.far));
        let aside = axes_apart(self.stated, &cone.held_frame()) + lean * far;
        let (sine, cosine) = cone.slope().sin_cos();
        let radii = [base, base + slope * rise];
        let slack = Self::bound(self.net.height_slack());
        // The wall is within a rectangle of distances and heights, and a nappe
        // and its mirror are two lines across it: by how much they miss it.
        let room = [T::one(), -T::one()]
            .map(|nappe| {
                let off = radii.map(|r| [near - r * nappe, far - r * nappe]);
                let least = |sign: T| {
                    let [[a, b], [c, d]] = off.map(|row| row.map(|x| x * sign));
                    a.min(b).min(c).min(d)
                };
                least(T::one()).max(least(-T::one())) * cosine
            })
            .into_iter()
            .reduce(T::min)
            .unwrap_or_else(T::zero);
        // The rectangle is wider than the wall, so where it is not past the
        // band the columns are read instead, and it decides nothing. Of a cone
        // beside the axis it is the only reading.
        let room = room - aside - slack;
        let first = steer_at(
            ScrewStandRead::Rectangle,
            Margin::of(room),
            "F109",
            self.band,
        );
        if first == Pick::Positive && self.keeps_off(room)? {
            return Ok(ConeStand::Clear);
        }
        let size = |what: ScrewStandRead, x: T| {
            decide_magnitude(what, Margin::of(x), self.band).map_err(|e| e.erased())
        };
        if size(ScrewStandRead::About, aside)? == Magnitude::Positive {
            return if self.keeps_off(room)? {
                Ok(ConeStand::Clear)
            } else {
                unserved(ConeUnserved::Beside)
            };
        }
        if size(ScrewStandRead::Taper, (rise * sine).abs())? == Magnitude::Zero {
            return unserved(ConeUnserved::NoTaper);
        }
        if size(ScrewStandRead::OffAxis, near)? == Magnitude::Zero {
            return unserved(ConeUnserved::AtTheAxis);
        }
        let Some(lean) = lean.point_value() else {
            return unserved(ConeUnserved::Unread);
        };
        let mut out = Vec::new();
        for nappe in [T::one(), -T::one()] {
            let cone = CoaxialCone {
                radius: base * nappe,
                slope: slope * nappe,
            };
            let ends = radii.map(|r| r * nappe);
            for (run, ends) in match self.runs(ends, cosine)? {
                Ok(runs) => runs,
                Err(why) => return unserved(why),
            } {
                match self.spiral(cone, (run, ends), lean)? {
                    Ok(spiral) => out.push(spiral),
                    Err(why) => return unserved(why),
                }
            }
        }
        Ok(if out.is_empty() {
            ConeStand::Clear
        } else {
            ConeStand::Spirals(out)
        })
    }

    /// **The runs of the section whose distance from the axis is between
    /// `radii`**, a nappe's signed radii at the wall's low end and its high one,
    /// and what each run ends at. `cosine` is the cone's.
    #[allow(clippy::type_complexity)]
    fn runs(
        &self,
        radii: [T; 2],
        cosine: T,
    ) -> Result<Result<Vec<((f64, f64), [SpiralEnd; 2])>, ConeUnserved>, Indeterminate> {
        let mut breaks = Vec::new();
        let mut at = [0.0; 2];
        for ((radius, end), at) in (radii.into_iter())
            .zip([ChartEnd::Low, ChartEnd::High])
            .zip(&mut at)
        {
            let Some(read) = radius.point_value() else {
                return Ok(Err(ConeUnserved::Unread));
            };
            *at = read;
            // The wall keeps off the axis, and so off a nappe that has come to
            // its apex before the wall's end.
            if read <= 0.0 {
                continue;
            }
            let columns = match self.columns(radius, cosine)? {
                stand if stand.at_a_corner() => return Ok(Err(ConeUnserved::Corner)),
                ScrewStand::Columns(columns) => columns,
                ScrewStand::Clear => continue,
                ScrewStand::Along => return Ok(Err(ConeUnserved::Along)),
                ScrewStand::Row { .. } | ScrewStand::Crosses | ScrewStand::Untold => {
                    return Ok(Err(ConeUnserved::Unread));
                }
            };
            for column in columns {
                let Some(u) = column.u.point_value() else {
                    return Ok(Err(ConeUnserved::Unread));
                };
                breaks.push((u, SpiralEnd::Row(end)));
            }
        }
        breaks.sort_by(|a, b| a.0.total_cmp(&b.0));
        breaks.insert(0, (0.0, SpiralEnd::Column(ChartEnd::Low)));
        breaks.push((1.0, SpiralEnd::Column(ChartEnd::High)));
        let (low, high) = (at[0].min(at[1]), at[0].max(at[1]));
        let mut out = Vec::new();
        let mut before = None;
        for pair in breaks.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let middle = geom_core::bracket_mid((from.0, to.0));
            let Some((x, y)) = self.net.section_point(middle).filter(|_| from.0 < to.0) else {
                return Ok(Err(ConeUnserved::Unread));
            };
            let r = (x.powi(2) + y.powi(2)).sqrt();
            // The distance passes one of the two radii at each break and none
            // between, so the runs inside and outside take turns.
            let inside = low < r && r < high;
            if before == Some(inside) {
                return Ok(Err(ConeUnserved::Unread));
            }
            before = Some(inside);
            if inside {
                out.push(((from.0, to.0), [from.1, to.1]));
            }
        }
        Ok(Ok(out))
    }

    /// The curve over one run, where it is served.
    fn spiral(
        &self,
        cone: CoaxialCone<T>,
        (run, ends): ((f64, f64), [SpiralEnd; 2]),
        lean: f64,
    ) -> Result<Result<ScrewSpiral<T>, ConeUnserved>, Indeterminate> {
        let read = (cone.radius.point_value())
            .zip(cone.slope.point_value())
            .and_then(|(radius, slope)| {
                self.net.on_cone(&CoaxialCone { radius, slope }, run, lean)
            });
        let Some(read) = read else {
            return Ok(Err(ConeUnserved::Unread));
        };
        let turn = Period::<f64>::angle().length();
        let turns = read.round / turn;
        let left = Margin::of(Self::bound((turn - read.round) * self.near));
        match decide(ScrewStandRead::Turn, left, self.band).map_err(|e| e.erased())? {
            Sign::Positive => {}
            Sign::Zero | Sign::Negative => {
                let rate = self.stated.screw.rate().point_value();
                let open_to = rate.and_then(|rate| open_enough(&self.net, rate));
                return Ok(Err(ConeUnserved::Winds { turns, open_to }));
            }
        }
        if read.across.partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater) {
            return Ok(Err(ConeUnserved::Grazes));
        }
        Ok(Ok(ScrewSpiral {
            cone,
            run,
            ends,
            across: read.across,
            turns,
        }))
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::screw_stand::screw_stand;
    use geom::surfaces::screw_fit;
    use geom::{ApproxSurface, ConeSlope, Curve3, Frame, Radius, Screw, SweptByScrew};
    use geom_core::{Point3, UnitVec3, Vec3};
    use std::sync::Arc;
    use test_utils::fuzz;

    fn tol() -> Tol {
        Tol::witness()
    }

    fn band() -> Band {
        let eps = tol().eps();
        Band::new(eps, 10.0 * eps).unwrap()
    }

    fn frame() -> Frame<f64> {
        let axis = Vec3::new(1.0, 2.0, 2.0) / 3.0;
        let out = Vec3::new(2.0, 1.0, -2.0) / 3.0;
        Frame::new(Point3::new(0.03, -0.02, 0.01), axis, out)
    }

    /// A wall, and the distance from the axis and the height of its section's
    /// two corners.
    struct Side {
        surface: Surface<f64>,
        corners: [(f64, f64); 2],
    }

    /// The wall that `climb` sweeps through `rise` from a curve of `frame`.
    fn wall(curve: (Curve3<f64>, (f64, f64)), climb: f64, rise: f64) -> Side {
        let frame = frame();
        let s = SweptByScrew {
            screw: Screw { frame, climb },
            curve: curve.0,
            span: curve.1,
            rise,
        };
        let corners = [s.span.0, s.span.1].map(|t| {
            let (x, y, z) = frame.local(s.curve.eval(t));
            (x.hypot(y), z)
        });
        let section = screw_fit::fit_section(&s, tol()).unwrap();
        let spans = screw_fit::turn_spans(&s.screw, rise, section.reach(), tol()).unwrap();
        let spec = screw_fit::wall(&s, &section, spans).unwrap();
        Side {
            surface: Surface::Approx(Arc::new(ApproxSurface::new(spec))),
            corners,
        }
    }

    /// The segment between two points by their distance from the axis and their
    /// height.
    fn segment(a: (f64, f64), b: (f64, f64)) -> (Curve3<f64>, (f64, f64)) {
        let [a, b] = [a, b].map(|(r, z)| frame().at_local((r, 0.0, z)));
        let d = b - a;
        (Curve3::line(a, UnitVec3::along(d)), (0.0, d.norm()))
    }

    const ISO: (f64, f64) = (0.541_265_877, 0.3125);

    /// A thread of a major radius, a pitch, and its flanks' depth and height in
    /// pitches.
    #[derive(Clone, Copy, Debug)]
    struct Thread {
        r: f64,
        pitch: f64,
        flank: (f64, f64),
    }

    const M6: Thread = Thread {
        r: 3.0e-3,
        pitch: 1.0e-3,
        flank: ISO,
    };
    const M60: Thread = Thread {
        r: 30.0e-3,
        pitch: 2.0e-3,
        flank: ISO,
    };
    const SQUARE: Thread = Thread {
        r: 10.0e-3,
        pitch: 4.0e-3,
        flank: (0.5, 0.0),
    };

    impl Thread {
        fn rise(self) -> f64 {
            4.0 * self.pitch
        }

        /// Its two flanks, the one that comes in as it climbs first.
        fn flanks(self, hand: f64) -> [Side; 2] {
            let Self { r, pitch, flank } = self;
            [1.0, -1.0].map(|up| {
                let (deep, tall) = (flank.0 * pitch, flank.1 * pitch);
                let section = segment((r, pitch), (r - deep, pitch + up * tall));
                wall(section, hand * pitch, self.rise())
            })
        }
    }

    /// The cone of a half-angle in degrees about the screw's axis, held where
    /// its radius is `radius`, at the height `at`. It widens up the axis for
    /// `up`.
    fn cone(degrees: f64, (radius, at): (f64, f64), up: bool) -> Cone<f64> {
        let (frame, sign) = (frame(), if up { 1.0 } else { -1.0 });
        Cone::at_circle(
            Frame::new(
                frame.at_local((0.0, 0.0, at)),
                frame.axis() * sign,
                frame.u_ref(),
            ),
            Radius::fixture(radius, tol()),
            ConeSlope::fixture_half_angle(degrees.to_radians()),
        )
    }

    fn stand(side: &Side, cone: &Cone<f64>) -> Result<ConeStand<f64>, Indeterminate> {
        cone_stand(&side.surface, cone, band()).expect("a screw's wall")
    }

    fn spirals(side: &Side, cone: &Cone<f64>) -> Vec<ScrewSpiral<f64>> {
        match stand(side, cone) {
            Ok(ConeStand::Spirals(spirals)) => spirals,
            other => panic!("{cone:?}: {other:?}"),
        }
    }

    /// **What a cone is said to meet a wall in is where the wall's own points
    /// pass it**: of random cones about the axis, at every place of the section
    /// and on both nappes, the height that the cone is as wide as the section at
    /// is on the wall where a run holds the place, and off it where none does.
    /// Each curve is fitted and proved, lies on both surfaces within what it
    /// says and ends on the rows that it says; and one that is refused goes
    /// round by more than a turn. A reading in the band is one of a cone that
    /// is that near to a corner, or to a turn.
    #[test]
    fn a_cone_meets_a_wall_where_its_points_pass_it() {
        let eps = tol().eps();
        let mut rng = fuzz::start("screw_stand::cone");
        let arc = {
            let middle = frame().at_local((3.4e-3, 0.0, 1.0e-3));
            let circle = Curve3::circle(
                middle,
                frame().v_ref(),
                geom_core::Size::fixture(0.9e-3),
                frame().u_ref(),
            );
            wall((circle, (2.0, 4.0)), 5.0e-3, 9.0e-3)
        };
        let mut sides = vec![(arc, 9.0e-3)];
        for thread in [M6, M60, SQUARE] {
            for hand in [1.0, -1.0] {
                sides.extend(thread.flanks(hand).map(|side| (side, thread.rise())));
            }
        }
        for (side, rise) in &sides {
            let fit = side.surface.spline_chart().unwrap();
            let net = side.surface.approx().unwrap().screw_net().unwrap();
            let radii = net.radii().unwrap();
            for _ in 0..fuzz::scaled(24) {
                let degrees = rng.range(10.0, 85.0);
                let radius = rng.range(0.8 * radii.near, 1.2 * radii.far);
                let cone = cone(
                    degrees,
                    (radius, rng.range(-0.2, 1.2) * rise),
                    rng.below(2) == 0,
                );
                let replay = || format!("{cone:?}, {}", fuzz::replay());
                let signed = |p: Point3<f64>| {
                    let h = (p - cone.held_point()).dot(cone.axis());
                    let r = (p - cone.held_point()).cross(cone.axis()).norm();
                    (r.abs() - cone.radius_at(h).abs()) * cone.slope().cos()
                };
                // The heights of the wall that a place of the section is on the
                // cone at, one for each nappe.
                let heights = |u: f64| {
                    let (x, y) = net.section_point(u).unwrap();
                    let (_, _, held) = frame().local(cone.held_point());
                    let up = cone.axis().dot(frame().axis());
                    [1.0, -1.0].map(|nappe| {
                        held + up * (nappe * x.hypot(y) - cone.radius()) / cone.slope().get()
                    })
                };
                // How near a height is to an end of the wall, off the cone.
                let nearest_end = |h: f64| h.abs().min((h - rise).abs()) * cone.slope().sin();
                let on = match stand(side, &cone) {
                    Ok(ConeStand::Clear) => Vec::new(),
                    Ok(ConeStand::Spirals(on)) => on,
                    Ok(ConeStand::Unserved(ConeUnserved::Winds { turns, .. })) => {
                        assert!(turns >= 1.0, "{turns}, {}", replay());
                        continue;
                    }
                    Ok(ConeStand::Unserved(ConeUnserved::Corner | ConeUnserved::Along))
                    | Err(_) => {
                        let near = (0..=400)
                            .flat_map(|k| heights(f64::from(k) / 400.0))
                            .map(nearest_end)
                            .fold(f64::INFINITY, f64::min);
                        assert!(near <= 1.0e-5, "{near:e}, {}", replay());
                        continue;
                    }
                    Ok(other) => panic!("{other:?}, {}", replay()),
                };
                for k in 0..=400 {
                    let u = f64::from(k) / 400.0;
                    for (h, nappe) in heights(u).into_iter().zip([true, false]) {
                        if nearest_end(h) < 30.0 * eps {
                            continue;
                        }
                        let holds = on.iter().any(|s| {
                            // The nappe that the surface's own radius is
                            // positive on.
                            let at = s.cone.radius + s.cone.slope * h;
                            let same = (cone.radius_at(
                                (frame().at_local((0.0, 0.0, h)) - cone.held_point())
                                    .dot(cone.axis()),
                            ) > 0.0)
                                == nappe;
                            at > 0.0 && same && s.run.0 <= u && u <= s.run.1
                        });
                        let wanted = 0.0 < h && h < *rise;
                        assert_eq!(holds, wanted, "{u}, {h:e}: {on:?}, {}", replay());
                    }
                }
                for spiral in on {
                    let (curve, said) = fitted_spiral(&side.surface, &spiral, tol())
                        .unwrap()
                        .unwrap_or_else(|e| panic!("{e}, {}", replay()));
                    for k in 0..=50 {
                        let t = f64::from(k) / 50.0;
                        let (p, at) = (curve.curve.eval(t), curve.image.eval(t));
                        let (off, aside) = (signed(p).abs(), (p - fit.eval(at.x, at.y)).norm());
                        assert!(
                            off <= said.curve_sup + 1e-16 && aside <= said.wall_sup + 1e-16,
                            "{off:e}, {aside:e}: {said:?}, {}",
                            replay()
                        );
                    }
                    for (end, t) in spiral.ends.into_iter().zip([0.0, 1.0]) {
                        let at = curve.image.eval(t);
                        let want = match end {
                            SpiralEnd::Column(ChartEnd::Low) => (0.0, at.y),
                            SpiralEnd::Column(ChartEnd::High) => (1.0, at.y),
                            SpiralEnd::Row(ChartEnd::Low) => (at.x, 0.0),
                            SpiralEnd::Row(ChartEnd::High) => (at.x, net.chart_end()),
                        };
                        assert_eq!((at.x, at.y), want, "{}", replay());
                    }
                }
            }
        }
    }

    /// **A chamfer's and a countersink's cone meet each flank of an ISO thread
    /// once, and go round it by what the thread's form says**: `0.541/k ± 0.3125`
    /// turns of a flank 0.3125 pitches high. At the flank's own angle one of
    /// them is a straight ruling, which goes round by nothing and crosses at the
    /// lead's small angle: that is served.
    #[test]
    fn a_chamfer_meets_each_flank_once() {
        for (thread, least) in [(M6, 0.045), (M60, 0.009)] {
            for hand in [1.0, -1.0] {
                let [falls, climbs] = thread.flanks(hand);
                for degrees in [41.0_f64, 45.0, 60.0, 75.0] {
                    let high = ISO.0 / degrees.to_radians().tan();
                    for up in [false, true] {
                        let middle = (thread.r - 0.5 * ISO.0 * thread.pitch, 2.0 * thread.pitch);
                        let cone = cone(degrees, middle, up);
                        for (side, sign) in [(&falls, 1.0), (&climbs, -1.0)] {
                            // A flat cone's other nappe may reach the wall too.
                            let mut found = spirals(side, &cone);
                            found.retain(|s| s.cone.radius + s.cone.slope * middle.1 > 0.0);
                            let [one] = found[..] else {
                                panic!("{found:?}")
                            };
                            let ends = [ChartEnd::Low, ChartEnd::High].map(SpiralEnd::Column);
                            assert_eq!((one.run, one.ends), ((0.0, 1.0), ends));
                            // A cone that narrows upward climbs with the flank
                            // that comes in as it climbs.
                            let along = if up { -sign } else { sign };
                            let turns = (high - along * ISO.1).abs();
                            assert!(
                                one.turns >= turns && one.turns <= turns + 2e-3,
                                "{degrees}, {up}: {} for {turns}",
                                one.turns
                            );
                            let parallel = degrees == 60.0 && along > 0.0;
                            assert!(one.across >= least, "{degrees}: {}", one.across);
                            assert_eq!(one.across <= 1.1 * least, parallel, "{}", one.across);
                            let (_, said) =
                                fitted_spiral(&side.surface, &one, tol()).unwrap().unwrap();
                            assert!(said.wall_sup <= 0.5 * tol().eps(), "{said:?}");
                        }
                    }
                }
            }
        }
    }

    /// **A cone too steep for its thread is refused with an angle that does**:
    /// at the one that it names every flank of the thread is served, whichever
    /// way the cone opens and wherever it stands, and at two degrees less some
    /// flank is not. A section that itself goes round by a turn has none.
    #[test]
    fn a_cone_that_winds_past_a_turn_is_told_how_far_to_open() {
        for (thread, want) in [(M6, 39), (M60, 39), (SQUARE, 27)] {
            let flanks = thread.flanks(1.0);
            let middle = |up| {
                let r = thread.r - 0.5 * thread.flank.0 * thread.pitch;
                move |degrees| cone(degrees, (r, 2.0 * thread.pitch), up)
            };
            let mut told = 0;
            for degrees in (10..40).map(f64::from) {
                for up in [true, false] {
                    for side in &flanks {
                        let Ok(ConeStand::Unserved(why)) = stand(side, &middle(up)(degrees)) else {
                            continue;
                        };
                        let ConeUnserved::Winds { turns, open_to } = why else {
                            panic!("{degrees}: {why:?}")
                        };
                        assert!(turns > 1.0);
                        assert_eq!(open_to, Some(want), "{thread:?} at {degrees}");
                        assert!(degrees < f64::from(want));
                        told += 1;
                        assert!(why.recourse().contains(&format!("{want} degrees")));
                        assert!(why.to_string().contains(&format!("{turns:.2} turns")));
                    }
                }
            }
            assert!(told > 10, "{told}");
            let served = |degrees: u32| {
                [true, false].into_iter().all(|up| {
                    (flanks.iter()).all(|side| {
                        let cone = middle(up)(f64::from(degrees));
                        matches!(stand(side, &cone), Ok(ConeStand::Spirals(_)))
                    })
                })
            };
            assert!(served(want) && !served(want - 2), "{thread:?}");
        }
        let tall = wall(segment((3.0e-3, 1.0e-3), (2.5e-3, 2.2e-3)), 1.0e-3, 9.0e-3);
        let asked = stand(&tall, &cone(30.0, (2.75e-3, 4.0e-3), true)).unwrap();
        let ConeStand::Unserved(why @ ConeUnserved::Winds { open_to: None, .. }) = asked else {
            panic!("{asked:?}")
        };
        assert!(!why.recourse().contains("degrees"));
    }

    /// **Each way that a cone is not served is told by its own name**, and the
    /// cone that its way through names is: one beside the axis or leaning, one
    /// whose circle at the wall's end is a corner's or a side's that runs round
    /// the axis, one that is a cylinder, and one against a wall that comes to
    /// the axis.
    #[test]
    fn a_cone_that_is_not_served_says_why() {
        let eps = tol().eps();
        let [side, _] = M6.flanks(1.0);
        let why = |side: &Side, cone: &Cone<f64>| match stand(side, cone) {
            Ok(ConeStand::Unserved(why)) => why,
            other => panic!("{cone:?}: {other:?}"),
        };
        let middle = (2.7e-3, 2.0e-3);
        let about = cone(45.0, middle, true);
        assert_eq!(spirals(&side, &about).len(), 1);
        let (f, base) = (frame(), about.held_frame());
        let moved = |by: f64| about.placed(base.with_origin(base.origin() + f.u_ref() * by));
        let leaning = |by: f64| {
            let axis = (f.axis() + f.v_ref() * by).normalize();
            about.placed(Frame::new(base.origin(), axis, f.u_ref()))
        };
        for cone in [moved(1e-4), leaning(0.1)] {
            assert_eq!(why(&side, &cone), ConeUnserved::Beside);
        }
        // Farther off, no nappe comes near the wall.
        let past = Cone::at_circle(
            base.with_origin(base.origin() + f.axis() * 0.1 + f.u_ref() * 1e-3),
            Radius::fixture(1e-3, tol()),
            ConeSlope::fixture_half_angle(0.2_f64),
        );
        assert!(matches!(stand(&side, &past), Ok(ConeStand::Clear)));
        for cone in [moved(3.0 * eps), leaning(3.0 * eps / 4.0e-3)] {
            assert!(stand(&side, &cone).is_err(), "{cone:?}");
        }

        // The cone's circle in the plane of each end of the wall, by a corner.
        for (r, _) in side.corners {
            for (at, up) in [(0.0, true), (M6.rise(), false)] {
                // Past the corner by what the distance off the cone is that.
                let by = |off: f64| cone(45.0, (r + off * eps * 2.0_f64.sqrt(), at), up);
                for off in [0.0, 0.3, -0.3] {
                    assert_eq!(why(&side, &by(off)), ConeUnserved::Corner, "{r}, {off}");
                }
                for off in [4.0, -4.0] {
                    assert!(stand(&side, &by(off)).is_err(), "{r}, {off}");
                }
                for off in [30.0, -30.0] {
                    assert!(
                        matches!(
                            stand(&side, &by(off)),
                            Ok(ConeStand::Spirals(_) | ConeStand::Clear)
                        ),
                        "{r}, {off}"
                    );
                }
            }
        }

        // A side that runs along the axis, whose rows run round it.
        let crest = wall(segment((3.0e-3, 1.0e-3), (3.0e-3, 1.2e-3)), 1.0e-3, 4.0e-3);
        let along = cone(45.0, (3.0e-3, 0.0), true);
        assert_eq!(why(&crest, &along), ConeUnserved::Along);
        assert_eq!(
            spirals(&crest, &cone(45.0, (3.0e-3, 1.0e-3), true)).len(),
            1
        );

        let round = Cone::at_circle(
            base,
            Radius::fixture(2.7e-3, tol()),
            ConeSlope::fixture(1.0e-2 * eps / M6.rise()),
        );
        assert_eq!(why(&side, &round), ConeUnserved::NoTaper);

        let through = wall(segment((-1.0e-3, 1.0e-3), (1.0e-3, 1.0e-3)), 1.0e-3, 4.0e-3);
        let apex = cone(45.0, (0.5e-3, 1.0e-3), true);
        assert_eq!(why(&through, &apex), ConeUnserved::AtTheAxis);

        // None is told as another, and no other surface's reader takes a cone.
        let all = [
            ConeUnserved::Beside,
            ConeUnserved::Corner,
            ConeUnserved::Along,
            ConeUnserved::NoTaper,
            ConeUnserved::AtTheAxis,
            ConeUnserved::Grazes,
            ConeUnserved::Unread,
        ];
        let mut words: Vec<String> = all.iter().map(ToString::to_string).collect();
        words.sort();
        words.dedup();
        assert_eq!(words.len(), all.len());
        let asked = screw_stand(&side.surface, &Surface::Cone(about), band()).unwrap();
        assert!(matches!(asked, Ok(ScrewStand::Untold)), "{asked:?}");
    }

    /// **A cone whose apex stands among the wall's turns meets it on both
    /// nappes**, one curve each, as a deep hole's countersink does.
    #[test]
    fn a_cone_with_its_apex_in_the_thread_is_read_on_both_nappes() {
        let Thread { r, pitch, flank } = M6;
        let section = segment((r, pitch), (r - flank.0 * pitch, 1.3125e-3));
        let side = wall(section, pitch, 9.0e-3);
        let sink = Cone::at_apex(
            Frame::new(
                frame().at_local((0.0, 0.0, 4.5e-3)),
                frame().axis(),
                frame().u_ref(),
            ),
            ConeSlope::fixture_half_angle(45.0_f64.to_radians()),
        );
        let found = spirals(&side, &sink);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].cone.slope > 0.0 && found[1].cone.slope < 0.0);
        for spiral in &found {
            let (curve, _) = fitted_spiral(&side.surface, spiral, tol())
                .unwrap()
                .unwrap();
            let (_, _, h) = frame().local(curve.curve.eval(0.5));
            let from_apex = (h - 4.5e-3) * spiral.cone.slope.signum();
            assert!(from_apex > 2.4e-3 && from_apex < 3.0e-3, "{from_apex:e}");
        }
    }
}
