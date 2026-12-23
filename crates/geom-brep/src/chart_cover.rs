//! **A spline chart read in its cover** (C4): a chart coordinate is a
//! coordinate in the chart's cover and never wraps, and a net closed in a
//! channel ([`crate::spline_net_closes`]) has that channel's knot domain's
//! length as its period there. So past a seam the chart is the net a whole
//! number of domain lengths back, never the boundary cell's polynomial
//! extension, which is what [`Surface::eval`] answers past a domain.
//!
//! - [`eval_in_cover`]: the chart's point at a coordinate in the cover.
//! - [`placed_on_net`]: the copy of an image its edge's span places. The
//!   principal window of a net's channel is its knot domain, both ends
//!   in it, and an image's window is read at its span's midpoint, as an
//!   angle's is ([`crate::pcurve_cache`]'s placement).
//! - [`off_placement`]: how far a stored image is from its placed copy,
//!   which refuses a lifted copy as a row.
//!
//! Whether a channel closes is asked only of a coordinate that is not in
//! its domain.

use geom::{NurbsSurface, Surface};
use geom_core::period::{BranchMiss, Period, WalkStop};
use geom_core::{Band, Decide, InfSpeed, Margin, Point2, Point3, SupSpeed, is_exact_zero};

use crate::pcurve_cache::{Pcurve, PcurveCertifyError, PcurveCheck, spline_net_closes};
use crate::ssi::ChartAxis;

/// One channel of a net the coordinate `at` leaves the domain of, and
/// closes in.
struct Past<T> {
    at: T,
    domain: (T, T),
    arm: SupSpeed<T>,
}

/// Whether every value of `x` lies in `[lo, hi]`, read as structure: an
/// enclosure that reaches past an end is not in it.
fn inside<T: Decide>(x: T, (lo, hi): (T, T)) -> bool {
    is_exact_zero((x - hi).max(T::zero())) && is_exact_zero((lo - x).max(T::zero()))
}

/// The channel `axis` of `chart` at `at`, where it is past the domain of a
/// channel the net closes in.
fn past<T: Decide>(chart: &NurbsSurface<T>, axis: ChartAxis, at: T, band: Band) -> Option<Past<T>> {
    let domain = match axis {
        ChartAxis::U => chart.knot_values_u().domain(),
        ChartAxis::V => chart.knot_values_v().domain(),
    };
    if inside(at, domain) || !spline_net_closes(chart, axis, band) {
        return None;
    }
    let (arm_u, arm_v) = chart.stretch_sup();
    Some(Past {
        at,
        domain,
        arm: match axis {
            ChartAxis::U => arm_u,
            ChartAxis::V => arm_v,
        },
    })
}

impl<T: Decide> Past<T> {
    fn period(&self) -> Period<T> {
        Period::of_domain(self.domain.0, self.domain.1)
    }

    fn centre(&self) -> T {
        geom::mid_param(self.domain.0, self.domain.1)
    }

    /// The whole periods to take off the coordinate to name it in the
    /// domain, decided through the marks about its centre, and both copies
    /// where it is on or in the band of a seam.
    fn turns(&self, band: Band) -> Result<[i32; 2], WalkStop> {
        match self.period().decide(
            "pcurve_chart_placement",
            self.at - self.centre(),
            |g| Margin::metered(g, InfSpeed::new(self.arm.get())),
            band,
        ) {
            Ok(k) => Ok([k, k]),
            Err(WalkStop {
                astride: Some(astride),
                ..
            }) => Ok(astride),
            Err(stop) => Err(stop),
        }
    }

    /// The coordinates in the domain whose points are the coordinate's:
    /// one, or, where its enclosure lies across a seam, the part on each
    /// side. The coordinate itself where its turns are undecided, which is
    /// a coordinate that is no number.
    fn wrapped(&self, band: Band) -> [T; 2] {
        let Ok(turns) = self.turns(band) else {
            return [self.at; 2];
        };
        let copies = turns.map(|k| self.period().moved(self.at, -k));
        match copies.map(|x| inside(x, self.domain)) {
            [true, _] => [copies[0]; 2],
            [_, true] => [copies[1]; 2],
            [false, false] => copies.map(|x| x.max(self.domain.0).min(self.domain.1)),
        }
    }
}

/// **`surface`'s point at `at`, a coordinate in its chart's cover**
/// (module docs): on a spline chart closed in a channel, a coordinate past
/// the domain there is read a whole number of domain lengths back, and an
/// enclosure across a seam on both sides of it, hulled. Every other chart,
/// and a channel the net does not close in, is [`Surface::eval`]'s.
pub fn eval_in_cover<T: Decide>(surface: &Surface<T>, at: Point2<T>, band: Band) -> Point3<T> {
    let Some(chart) = surface.spline_chart() else {
        return surface.eval(at.x, at.y);
    };
    let read = |axis, x: T| past(chart, axis, x, band).map(|p| p.wrapped(band));
    let (us, vs) = (read(ChartAxis::U, at.x), read(ChartAxis::V, at.y));
    let (us, vs) = (us.unwrap_or([at.x; 2]), vs.unwrap_or([at.y; 2]));
    let one = |pair: &[T; 2]| is_exact_zero(pair[0] - pair[1]);
    let mut point = surface.eval(us[0], vs[0]);
    let mut across = |u: T, v: T| {
        let q = surface.eval(u, v);
        point = Point3::new(
            point.x.enclosure_hull(q.x),
            point.y.enclosure_hull(q.y),
            point.z.enclosure_hull(q.z),
        );
    };
    let (one_u, one_v) = (one(&us), one(&vs));
    if !one_u {
        across(us[1], vs[0]);
    }
    if !one_v {
        across(us[0], vs[1]);
    }
    if !one_u && !one_v {
        across(us[1], vs[1]);
    }
    point
}

/// The channel of a net's image `pcurve` over `span` whose midpoint is
/// past the domain of a closed channel. `None` for an image that is not a
/// curve in a spline chart: an iso image is held to the domain by its own
/// lane.
fn midpoint_past<T: Decide>(
    pcurve: &Pcurve<T>,
    (t0, t1): (T, T),
    surface: &Surface<T>,
    axis: ChartAxis,
    band: Band,
) -> Option<Past<T>> {
    let (Pcurve::Fitted(image) | Pcurve::General(image)) = pcurve else {
        return None;
    };
    let mid = image.eval(geom::mid_param(t0, t1));
    let at = match axis {
        ChartAxis::U => mid.x,
        ChartAxis::V => mid.y,
    };
    past(surface.spline_chart()?, axis, at, band)
}

/// **How far a net's image is from its placed copy**, `[u, v]` in metres:
/// in a closed channel, its midpoint's distance past the knot domain
/// crossed at the net's sup stretch; zero on the placed copy, and on both
/// copies of a midpoint on a seam. A continuous function of the image, so
/// no whole-period integer is read.
pub(crate) fn off_placement<T: Decide>(
    pcurve: &Pcurve<T>,
    span: (T, T),
    surface: &Surface<T>,
    band: Band,
) -> [T; 2] {
    [ChartAxis::U, ChartAxis::V].map(|axis| {
        midpoint_past(pcurve, span, surface, axis, band).map_or_else(T::zero, |p| p.over())
    })
}

impl<T: Decide> Past<T> {
    /// The coordinate's distance past the domain, in metres.
    fn over(&self) -> T {
        let (lo, hi) = self.domain;
        self.arm
            .to_meters((self.at - hi).max(lo - self.at).max(T::zero()))
    }
}

/// **The copy of `pcurve` its edge's `span` places on `surface`** (C4,
/// module docs): a net's image in a spline chart moved whole periods until
/// its midpoint lies in the knot domain of each closed channel. `None`
/// for an image that is that copy already: one whose midpoint does or is on
/// a seam to the band, both copies of which are placed, and every image that
/// is no curve in a spline chart.
///
/// # Errors
///
/// [`PcurveCertifyError::Escalated`] at
/// [`PcurveCheck::ChartWinding`] for a midpoint that names no copy (no
/// finite number), and [`PcurveCertifyError::PlacementTurnsExceeded`] for
/// one past every count of turns.
pub fn placed_on_net<T: Decide>(
    pcurve: &Pcurve<T>,
    span: (T, T),
    surface: &Surface<T>,
    band: Band,
) -> Result<Option<Pcurve<T>>, PcurveCertifyError> {
    let mut placed = None;
    for axis in [ChartAxis::U, ChartAxis::V] {
        let Some(past) = midpoint_past(pcurve, span, surface, axis, band) else {
            continue;
        };
        if on_a_seam(past.over(), band) {
            continue;
        }
        let turns = past.turns(band).map_err(|stop| match stop.miss {
            BranchMiss::Undecided(cause) => PcurveCertifyError::Escalated {
                check: PcurveCheck::ChartWinding,
                sample: 0,
                cause,
            },
            BranchMiss::OnMark(_) => PcurveCertifyError::PlacementTurnsExceeded,
        })?;
        // In the band of a seam and not on it: the copy whose midpoint
        // reads in the domain, or the lower where neither's does.
        let k = turns
            .into_iter()
            .find(|&k| inside(past.period().moved(past.at, -k), past.domain))
            .unwrap_or(turns[0]);
        let from = placed.as_ref().unwrap_or(pcurve);
        placed = Some(match axis {
            ChartAxis::U => from.shift_branch(-k, past.period()),
            ChartAxis::V => from.shift_branch_v(-k, past.period()),
        });
    }
    Ok(placed)
}

/// Whether a midpoint `over` metres past its domain is on the seam, as
/// [`off_placement`]'s reader decides it.
fn on_a_seam<T: Decide>(over: T, band: Band) -> bool {
    matches!(
        geom_core::k_stats::decide("pcurve_envelope_term", Margin::of(over), band),
        Ok(geom_core::Sign::Zero)
    )
}
