//! **A spline chart read in its cover.** A chart coordinate is a
//! coordinate in the chart's cover and never wraps (C4). This module says
//! what the cover of a spline net is and which copy of an image a row
//! stores (C4 keeps one stored copy, and leaves which to its reader):
//!
//! - **The period.** A net closed in a channel
//!   ([`crate::spline_net_closes`]) has that channel's knot domain's
//!   length as its period there. Past a seam the chart is the net a whole
//!   number of domain lengths back, never the boundary cell's polynomial
//!   extension, which is what [`Surface::eval`] answers past a domain.
//! - **The principal window** of a net's channel is its knot domain, both
//!   ends in it.
//! - **The placed copy** of an image is the one whose span's midpoint lies
//!   in the principal window, read as an angle's is
//!   ([`crate::pcurve_cache`]'s placement); on a seam both copies are.
//!
//! The readers:
//!
//! - [`eval_in_cover`]: the chart's point at a coordinate in the cover, and
//!   [`eval_at_in_cover`] at a place.
//! - [`named_in_domain`]: a coordinate by its copy in the knot domain, for
//!   a reader of the chart's partials or lines there.
//! - [`windows_in_domain`]: a window in the cover as windows of the
//!   domain, and the normal's turn across the seams between them.
//! - [`window_in_domain`]: one window of an image so, for a reader of the
//!   chart's partials over it, which never answers a window of the net's
//!   extension.
//! - [`laps`]: a closed channel's laps numbered, for a reader that follows
//!   an image across its seams or cuts it there.
//! - [`by_lap`]: the points of a path grouped by the lap each lies on, for
//!   a reader that measures between them. [`laps`] numbers a coordinate at
//!   its middle, and [`eval_in_cover`] answers one copy of it or both
//!   hulled; a distance is the path's own only between two points that every
//!   member has on one lap.
//! - [`repeated`]: the net repeated over the laps a face touches, for a
//!   reader of one net over one domain.
//! - [`placed_on_net`] and [`off_placement`]: the placed copy of an image,
//!   and how far a stored one is from it, which refuses a lifted copy as a
//!   row.
//!
//! A reader of one coordinate asks whether a channel closes only where the
//! coordinate is not in its domain. A certificate of an image asks it of both
//! channels, wherever the image lies ([`laps::NetClosure`]).
//!
//! **Three more places take a coordinate back a whole number of lengths.**
//! The spline arm's walk reads a box of the state across a seam by its own
//! cover (`curve_face::spline_face`), which is to be this one
//! (`work/sectarms/the-spline-arms-cover-is-a-second-chart-cover.md`). The
//! other two are not this reading. The composite
//! (`geom_core::spline::compose::tensor`) counts the copies a span may
//! meet so as to miss none, and moves the net's cells, not the coordinate.
//! [`search_start`] is a number to start a search from, which decides
//! nothing.

pub(crate) mod laps;
pub(crate) mod repeated;

use geom::{NurbsCurve2, NurbsSurface, Surface};
use geom_core::period::{BranchMiss, Period, WalkStop};
use geom_core::{
    Band, Bounds, Decide, InfSpeed, Margin, Point2, Point3, SupSpeed, is_exact_zero,
    structure_ascends,
};

use crate::pcurve_cache::{
    ChartWindow, Pcurve, PcurveCertifyError, PcurveCheck, spline_net_closes,
};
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
pub(crate) fn inside<T: Decide>(x: T, (lo, hi): (T, T)) -> bool {
    is_exact_zero((x - hi).max(T::zero())) && is_exact_zero((lo - x).max(T::zero()))
}

/// The channel `axis` of `chart` at `at`, where it is past the domain of a
/// channel the net closes in.
fn past<T: Decide>(chart: &NurbsSurface<T>, axis: ChartAxis, at: T, band: Band) -> Option<Past<T>> {
    past_where(chart, axis, at, || spline_net_closes(chart, axis, band))
}

/// [`past`], whether the channel closes told by `closes` where the
/// coordinate leaves the domain.
fn past_where<T: Decide>(
    chart: &NurbsSurface<T>,
    axis: ChartAxis,
    at: T,
    closes: impl FnOnce() -> bool,
) -> Option<Past<T>> {
    let domain = match axis {
        ChartAxis::U => chart.knot_values_u().domain(),
        ChartAxis::V => chart.knot_values_v().domain(),
    };
    if inside(at, domain) || !closes() {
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
    /// The coordinate's distance past the domain, in metres: a scalar for
    /// the band to decide, where `ssi::certify`'s `escape_meter` is a bound
    /// rounded up.
    fn over(&self) -> T {
        let (lo, hi) = self.domain;
        self.arm
            .to_meters((self.at - hi).max(lo - self.at).max(T::zero()))
    }

    fn period(&self) -> Period<T> {
        Period::of_domain(self.domain.0, self.domain.1)
    }

    fn centre(&self) -> T {
        geom::mid_param(self.domain.0, self.domain.1)
    }

    /// The whole periods from `from` to `x`, to the nearest.
    fn turns_from(&self, x: T, from: T, band: Band) -> Result<i32, WalkStop> {
        self.period().decide(
            crate::PlacementRead::ChartPlacement,
            x - from,
            |g| Margin::metered(g, InfSpeed::new(self.arm.get())),
            band,
        )
    }

    /// The whole periods to take off the coordinate to name it in the
    /// domain, decided through the marks about its centre, and both copies
    /// where it is on or in the band of a seam.
    fn turns(&self, band: Band) -> Result<[i32; 2], WalkStop> {
        match self.turns_from(self.at, self.centre(), band) {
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
    /// side. The coordinate itself where no count of turns is read, which
    /// is a coordinate that is no number or lies past every count.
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

    /// The turns that name the coordinate by one copy: none where it is on
    /// or in the band of the domain's own end, and on another seam those of
    /// the copy at the domain's high end.
    fn copy(&self, band: Band) -> Result<i32, WalkStop> {
        let turns = self.turns(band)?;
        Ok(if turns.contains(&0) { 0 } else { turns[0] })
    }
}

/// `x` taken back into `[lo, hi]` by whole lengths of it: where a search
/// starts, at `f64`, which decides nothing. [`Past::wrapped`] decides the
/// copy.
pub(crate) fn search_start(x: f64, (lo, hi): (f64, f64)) -> f64 {
    if (lo..=hi).contains(&x) {
        x
    } else {
        lo + (x - lo).rem_euclid(hi - lo)
    }
}

/// **The point `(u, v)` of `chart`'s cover, by its copy in the knot
/// domain**: moved whole periods in a closed channel it lies past, so a
/// reader of the chart's partials reads the net there and not its
/// extension. A coordinate on or in the band of the domain's own end is
/// left as it is: it is on that end's line, and which side of the seam is
/// read there is its reader's question. One with no count of turns is left
/// too, and reads as the poison it is.
pub fn named_in_domain<T: Decide>(chart: &NurbsSurface<T>, (u, v): (T, T), band: Band) -> (T, T) {
    let named = |axis, x: T| {
        past(chart, axis, x, band).map_or(x, |p| match p.copy(band) {
            Ok(k) if k != 0 => p.period().moved(x, -k),
            _ => x,
        })
    };
    (named(ChartAxis::U, u), named(ChartAxis::V, v))
}

/// **The copy of `window` beside the point `(u, v)`** of the knot domain:
/// where a side of the window leaves the domain in a closed channel, moved
/// the whole periods that bring its middle nearest the point. The box of an
/// edge's half at a corner is read beside the corner's own copy so.
pub(crate) fn window_beside<T: Decide>(
    chart: &NurbsSurface<T>,
    window: &ChartWindow<T>,
    (u, v): (T, T),
    band: Band,
) -> ChartWindow<T> {
    let beside = |axis, (lo, hi): (T, T), at: T| {
        let Some(past) = past(chart, axis, lo, band).or_else(|| past(chart, axis, hi, band)) else {
            return (lo, hi);
        };
        let turns = past.turns_from(geom::mid_param(lo, hi), at, band);
        turns.map_or((lo, hi), |k| {
            (past.period().moved(lo, -k), past.period().moved(hi, -k))
        })
    };
    let (u_min, u_max) = beside(ChartAxis::U, (window.u_min, window.u_max), u);
    let (v_min, v_max) = beside(ChartAxis::V, (window.v_min, window.v_max), v);
    ChartWindow {
        u_min,
        u_max,
        v_min,
        v_max,
    }
}

/// The copies of a closed channel a window over them may meet, more than
/// which is no window an edge's span has.
// work-bound: unsettled — the wall's turn is not bounded, and a body at rest stands on the edge left unread (work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on)
const WINDOW_COPIES: i32 = 4;

/// The first and the last copy of the domain of `chart`'s channel `axis`
/// that `[lo, hi]` meets, an end on or in the band of a seam read as
/// `outer` says: in the copy beyond the seam, or in the one the rest of
/// the interval is in. `None` where an end names no copy.
fn copies<T: Decide>(
    chart: &NurbsSurface<T>,
    axis: ChartAxis,
    (lo, hi): (T, T),
    outer: bool,
    band: Band,
) -> Option<(i32, i32)> {
    let at = |x| past(chart, axis, x, band).map_or(Some([0, 0]), |p| p.turns(band).ok());
    let ([lo_below, lo_above], [hi_below, hi_above]) = (at(lo)?, at(hi)?);
    if outer {
        return Some((lo_below, hi_above));
    }
    Some(if lo_above <= hi_below {
        (lo_above, hi_below)
    } else {
        // The whole interval is on one seam: one copy, as `Past::copy`'s.
        let one = if hi_above == 0 { 0 } else { hi_below };
        (one, one)
    })
}

/// The part of `[lo, hi]` in each copy of the domain of `chart`'s channel
/// `axis` it meets, named in the domain, in order; itself where it lies in
/// the domain or the channel does not close.
///
/// **An end on or in the band of a seam** is read in the copy beyond it
/// too, so the seam is between two of the parts, one of them no wider than
/// the band. Where `chain` is given, the interval the whole chain of
/// windows covers, only the copies the chain meets are read, and the
/// chain's own ends are not read beyond a seam they are on: the chain does
/// not cross it.
///
/// `None` where an end names no copy, or the copies are more than
/// [`WINDOW_COPIES`].
fn split<T: Decide>(
    chart: &NurbsSurface<T>,
    axis: ChartAxis,
    (lo, hi): (T, T),
    chain: Option<(T, T)>,
    band: Band,
) -> Option<Vec<(T, T)>> {
    let Some(either) = past(chart, axis, lo, band).or_else(|| past(chart, axis, hi, band)) else {
        return Some(vec![(lo, hi)]);
    };
    let (period, (d0, d1)) = (either.period(), either.domain);
    let (mut first, mut last) = copies(chart, axis, (lo, hi), true, band)?;
    if let Some(chain) = chain {
        let (from, to) = copies(chart, axis, chain, false, band)?;
        (first, last) = (first.clamp(from, to), last.clamp(from, to));
    }
    (last - first < WINDOW_COPIES).then(|| {
        (first..=last)
            .map(|k| {
                let named = |x: T| period.moved(x, -k).max(d0).min(d1);
                (named(lo), named(hi))
            })
            .collect()
    })
}

/// How far `chart`'s unit normal turns across the seam of its closed
/// channel `axis` at `beside` of the other, in radians: an angle `θ` whose
/// unit normals' chord is `2 sin(θ/2)` is at most a right angle times it.
///
/// `dihedral_side`'s `one_normal` reads the same chord at one point and
/// decides whether the seam is smooth there. This is a length to add to other
/// turns, so it is an angle and not decided, and a side with no normal is
/// poison in the sum, where `one_normal` refuses it by name. Along a whole
/// edge on the seam it is `one_plane_across_seam` there that decides.
fn turn_across<T: Decide>(chart: &NurbsSurface<T>, axis: ChartAxis, beside: T) -> T {
    use geom::RunSide;
    let knots = match axis {
        ChartAxis::U => chart.knot_values_u(),
        ChartAxis::V => chart.knot_values_v(),
    };
    let ((d0, d1), last) = (knots.domain(), knots.breakpoints().count() - 1);
    let normal = |at: T, run: usize, side: RunSide| {
        let jet = match axis {
            ChartAxis::U => chart.ders_beside(at, beside, (Some((run, side)), None)),
            ChartAxis::V => chart.ders_beside(beside, at, (None, Some((run, side)))),
        };
        jet.du.cross(jet.dv).normalize()
    };
    let chord = (normal(d1, last, RunSide::Below) - normal(d0, 0, RunSide::Above)).norm();
    chord * T::pi() / T::from_f64(2.0)
}

/// **`windows` of `chart`'s cover as windows of its knot domain**, and how
/// far the chart's normal turns across the seams between them, in radians.
/// The turn of the normal over `windows` is at most that over the windows
/// answered, summed, and the turn across the seams: two points of a window
/// on both sides of a seam are joined by a path in its parts that crosses
/// the seam once, where the turn is read.
///
/// **A window that ends on a seam, or in its band, is charged the seam's
/// turn**, since the next window may start there and neither reach past
/// the band. `chain` is the box of the whole chain the windows are part
/// of, where the chain has two ends: a seam the chain itself passes by no
/// more than the band is not crossed by it, and is not charged. `None` for
/// a chain that closes on itself, which has no end to leave out.
///
/// `None` is answered where a window's copies are not read ([`split`]).
pub(crate) fn windows_in_domain<T: Decide>(
    chart: &NurbsSurface<T>,
    windows: &[ChartWindow<T>],
    chain: Option<&ChartWindow<T>>,
    band: Band,
) -> Option<(Vec<ChartWindow<T>>, T)> {
    let (mut parts, mut turn) = (Vec::with_capacity(windows.len()), T::zero());
    for w in windows {
        let us = split(
            chart,
            ChartAxis::U,
            (w.u_min, w.u_max),
            chain.map(|c| (c.u_min, c.u_max)),
            band,
        )?;
        let vs = split(
            chart,
            ChartAxis::V,
            (w.v_min, w.v_max),
            chain.map(|c| (c.v_min, c.v_max)),
            band,
        )?;
        let middle = |(lo, hi): (T, T)| geom::mid_param(lo, hi);
        for _ in 1..us.len() {
            turn = turn + turn_across(chart, ChartAxis::U, middle(vs[0]));
        }
        for &u in &us {
            for _ in 1..vs.len() {
                turn = turn + turn_across(chart, ChartAxis::V, middle(u));
            }
            parts.extend(vs.iter().map(|v| ChartWindow {
                u_min: u.0,
                u_max: u.1,
                v_min: v.0,
                v_max: v.1,
            }));
        }
    }
    Some((parts, turn))
}

/// **A `window` of an image on `chart` as windows of its knot domain**, for a
/// reader of the chart's partials over each.
///
/// In a channel that closes, the window's part in each copy of the domain that
/// it meets ([`split`]). Where it crosses a seam, or an end of it is on or in
/// the band of one from either side, it is read on both sides: which side the
/// face lies on, and where the next window starts, is not said by the window.
///
/// In an open channel there is nothing past the domain but the net's
/// extension, which is no part of the face. A window that leaves the domain by
/// no more than the band's zero is cut to it, and so is read that near to the
/// image at most. `None` for one that leaves it by more, or is no number, and
/// where a window's copies are not read.
pub fn window_in_domain<T: Decide>(
    chart: &NurbsSurface<T>,
    window: &ChartWindow<T>,
    band: Band,
) -> Option<Vec<ChartWindow<T>>> {
    let (arm_u, arm_v) = chart.stretch_sup();
    let along = |axis, (lo, hi): (T, T)| {
        let (domain, arm) = match axis {
            ChartAxis::U => (chart.knot_values_u().domain(), arm_u),
            ChartAxis::V => (chart.knot_values_v().domain(), arm_v),
        };
        let clear = |x: T| structure_ascends(band.zero_width().at::<T>(), arm.to_meters(x));
        if inside(lo, domain) && inside(hi, domain) && clear(lo - domain.0) && clear(domain.1 - hi)
        {
            return Some(vec![(lo, hi)]);
        }
        if !spline_net_closes(chart, axis, band) {
            let cut =
                |x: T| (!strays((x, x), domain, arm, band)).then(|| x.max(domain.0).min(domain.1));
            return Some(vec![(cut(lo)?, cut(hi)?)]);
        }
        let mut parts = split(chart, axis, (lo, hi), None, band)?;
        if let [(lo, hi)] = parts[..] {
            // Two parts are one on each side of the seam already.
            if !clear(domain.1 - hi) {
                parts.push((domain.0, domain.0));
            }
            if !clear(lo - domain.0) {
                parts.push((domain.1, domain.1));
            }
        }
        Some(parts)
    };
    let us = along(ChartAxis::U, (window.u_min, window.u_max))?;
    let vs = along(ChartAxis::V, (window.v_min, window.v_max))?;
    let of = |&(u_min, u_max): &(T, T)| {
        vs.iter().map(move |&(v_min, v_max)| ChartWindow {
            u_min,
            u_max,
            v_min,
            v_max,
        })
    };
    Some(us.iter().flat_map(of).collect())
}

/// Whether `[lo, hi]` is not shown to stay within the band's zero of the
/// `domain` of a channel of stretch `arm`.
fn strays<T: Decide>((lo, hi): (T, T), domain: (T, T), arm: SupSpeed<T>, band: Band) -> bool {
    let past = (hi - domain.1).max(domain.0 - lo).max(T::zero());
    !structure_ascends(arm.to_meters(past), band.zero_width().at::<T>())
}

/// **Whether the point `(u, v)` is off `chart`**: past an end of a channel that
/// does not close by more than the band's zero, or not shown not to be. There
/// the net has only its extension, which is no part of the face.
pub fn off_an_open_end<T: Decide>(chart: &NurbsSurface<T>, (u, v): (T, T), band: Band) -> bool {
    let (arm_u, arm_v) = chart.stretch_sup();
    [
        (ChartAxis::U, u, chart.knot_values_u().domain(), arm_u),
        (ChartAxis::V, v, chart.knot_values_v().domain(), arm_v),
    ]
    .into_iter()
    .any(|(axis, x, domain, arm)| {
        !inside(x, domain)
            && strays((x, x), domain, arm, band)
            && !spline_net_closes(chart, axis, band)
    })
}

/// **`surface`'s point at `at`, a coordinate in its chart's cover**
/// (module docs): on a spline chart closed in a channel, a coordinate past
/// the domain there is read a whole number of domain lengths back, and an
/// enclosure across a seam on both sides of it, hulled. Every other chart,
/// and a channel the net does not close in, is [`Surface::eval`]'s.
pub fn eval_in_cover<T: Decide>(surface: &Surface<T>, at: Point2<T>, band: Band) -> Point3<T> {
    let closes = |chart: &_, axis| spline_net_closes(chart, axis, band);
    eval_where(surface, at, band, closes)
}

/// [`eval_in_cover`] by a reader that has asked which channels close.
pub(crate) fn eval_closed<T: Decide>(
    surface: &Surface<T>,
    at: Point2<T>,
    closure: laps::NetClosure,
    band: Band,
) -> Point3<T> {
    eval_where(surface, at, band, |_, axis| closure.along(axis))
}

fn eval_where<T: Decide>(
    surface: &Surface<T>,
    at: Point2<T>,
    band: Band,
    closes: impl Fn(&NurbsSurface<T>, ChartAxis) -> bool,
) -> Point3<T> {
    let Some(chart) = surface.spline_chart() else {
        return surface.eval(at.x, at.y);
    };
    let read =
        |axis, x: T| past_where(chart, axis, x, || closes(chart, axis)).map(|p| p.wrapped(band));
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

/// **[`eval_in_cover`] at a place**, a number chosen to be read at: a
/// station past the domain of a closed channel is moved back whole laps as
/// the number it is, and the chart is read at the place it comes to. One on a
/// seam is read on the side of the lap above it.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's stations
// past a closed chart's seam, named in its domain as structure; the closure is the one rule's
pub fn eval_at_in_cover<T: Decide<Value = T> + Bounds>(
    surface: &Surface<T>,
    (u, v): (f64, f64),
    band: Band,
) -> Point3<T> {
    let named = surface
        .spline_chart()
        .and_then(|chart| laps::named(chart, vec![Point2::new(u, v)], band).pop());
    named.map_or_else(|| surface.eval_at(u, v), |p| surface.eval_at(p.x, p.y))
}

/// **How long a lap of `chart`'s channel `axis` is**, `None` where it does not
/// close at `band`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the embedding question's
// windows, which name a place by its lap as structure; the closure is the one rule's
pub fn lap_of<T: Decide + Bounds>(
    chart: &NurbsSurface<T>,
    axis: crate::ChartAxis,
    band: Band,
) -> Option<f64> {
    laps::laps(chart, axis, band).map(|laps| laps.line(1) - laps.line(0))
}

/// **The copy of the place `(u, v)` of `chart`'s cover that stands nearest
/// `by`**, a whole number of laps on in each channel that closes at `band`.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: a station past a closed chart's
// seam beside its foot in the domain, named as structure; the closure is the one rule's
pub fn copy_beside<T: Decide + Bounds>(
    chart: &NurbsSurface<T>,
    (u, v): (f64, f64),
    by: (f64, f64),
    band: Band,
) -> (f64, f64) {
    let beside = |axis, x: f64, by: f64| match laps::laps(chart, axis, band) {
        None => x,
        Some(laps) => {
            let on = laps.lap(by) - laps.lap(x);
            let copies = [on - 1, on, on + 1].map(|n| laps.moved(x, n));
            let nearer = |a: &f64, b: &f64| (a - by).abs().total_cmp(&(b - by).abs());
            copies.into_iter().min_by(nearer).unwrap_or(x)
        }
    };
    (
        beside(crate::ChartAxis::U, u, by.0),
        beside(crate::ChartAxis::V, v, by.1),
    )
}

/// How many parts a path along a chart is measured in, at even parameters,
/// by a reader that asks whether two places of the chart are shown apart.
///
/// **Five, so that a step shorter than a lap in each channel always leaves
/// [`by_lap`] two points on one lap.** Over a box a point on a seam line is
/// on no lap. Such a step crosses at most one line of each channel, so of its
/// six points at most two are lost, and the four left stand on at most three
/// laps. A step that ends on lines crosses fewer: with both ends on one
/// channel's and a crossing of the other's, three points are left on two
/// laps. Of five points, three could stand on three.
// work-bound: unspendable — every part is measured, and which places are shown apart turns on how many
pub const MEASURED_PARTS: u32 = 5;

/// **`path`, points of one straight segment of `chart`'s cover, evaluated
/// and grouped by lap**: each group the points that lie on one lap, in the
/// path's order. `closed` says which channels (`[u, v]`) the reader has
/// decided closed.
///
/// **Between two points of one group the segment stays on their lap**, which
/// is a rectangle, so their distance is no longer than the segment is in the
/// model. Of a path that is not straight that would not hold.
///
/// Of two groups nothing is said. The two sides of a seam are one curve within
/// the band ([`crate::spline_net_closes`]) and not to the bit, so the same
/// point of two sides can stand apart by a jump that is no part of the path.
///
/// A coordinate on a seam is on the laps both sides of it, on each as that
/// lap's own end. A point that some member has past a seam and another short
/// of it is in no group, and so is one that is no number.
///
/// In a channel that is open the chart ends at its domain, and a coordinate
/// past it is held to the end. That brings no two points of the path farther
/// apart in the channel.
pub fn by_lap<T: Decide>(
    chart: &NurbsSurface<T>,
    closed: [bool; 2],
    path: &[Point2<T>],
) -> Vec<Vec<Point3<T>>> {
    let domains = [
        chart.knot_values_u().domain(),
        chart.knot_values_v().domain(),
    ];
    let along = |p: Point2<T>, axis: usize| [p.x, p.y][axis];
    // The laps a point of the path can be on: a schedule, read off the ends
    // of its coordinate. A seam line is numbered in the lap above it and is
    // on the one below as well. [`inside`] decides which it is on.
    let laps = |axis: usize| -> std::collections::BTreeSet<i32> {
        let ends = |x: T| x.structure_ends().map(geom_core::Ends::pair);
        let (lo, hi) = domains[axis];
        let (true, Some((lo, _)), Some((_, hi))) = (closed[axis], ends(lo), ends(hi)) else {
            return [0].into();
        };
        path.iter()
            .filter_map(|&p| ends(along(p, axis)))
            .flat_map(|(a, b)| [a, b])
            .map(|x| laps::lap((lo, hi), x))
            .flat_map(|lap| [lap.saturating_sub(1), lap])
            .collect()
    };
    let on_lap = |axis: usize, x: T, lap: i32| {
        let (lo, hi) = domains[axis];
        if !closed[axis] {
            return Some(x.max(lo).min(hi));
        }
        let x = if lap == 0 {
            x
        } else {
            Period::of_domain(lo, hi).moved(x, lap.saturating_neg())
        };
        inside(x, (lo, hi)).then_some(x)
    };
    let (us, vs) = (laps(0), laps(1));
    us.iter()
        .flat_map(|&u| vs.iter().map(move |&v| [u, v]))
        .map(|[lap_u, lap_v]| {
            path.iter()
                .filter_map(|&p| Some(chart.eval(on_lap(0, p.x, lap_u)?, on_lap(1, p.y, lap_v)?)))
                .collect::<Vec<_>>()
        })
        .filter(|group| !group.is_empty())
        .collect()
}

/// The channel of a net `image` over `span` whose midpoint is past the
/// domain of a closed channel. `None` on a chart that is no spline's.
fn midpoint_past<T: Decide>(
    image: &NurbsCurve2<T>,
    (t0, t1): (T, T),
    surface: &Surface<T>,
    axis: ChartAxis,
    closes: impl Fn(ChartAxis) -> bool,
) -> Option<Past<T>> {
    let mid = image.eval(geom::mid_param(t0, t1));
    let at = match axis {
        ChartAxis::U => mid.x,
        ChartAxis::V => mid.y,
    };
    past_where(surface.spline_chart()?, axis, at, || closes(axis))
}

/// **How far a net's image is from its placed copy**, `[u, v]` in metres:
/// in a closed channel, its midpoint's distance past the knot domain
/// crossed at the net's sup stretch; zero on the placed copy, and on both
/// copies of a midpoint on a seam. A continuous function of the image, so
/// no whole-period integer is read.
pub(crate) fn off_placement<T: Decide>(
    image: &NurbsCurve2<T>,
    span: (T, T),
    surface: &Surface<T>,
    closure: laps::NetClosure,
) -> [T; 2] {
    [ChartAxis::U, ChartAxis::V].map(|axis| {
        midpoint_past(image, span, surface, axis, |axis| closure.along(axis))
            .map_or_else(T::zero, |p| p.over())
    })
}

/// **The copy of `pcurve` its edge's `span` places on `surface`**
/// (module docs): a net's image in a spline chart moved whole periods until
/// its midpoint lies in the knot domain of each closed channel. `None`
/// for an image that is that copy already: one whose midpoint does or is
/// astride a seam, both copies of which are placed, and every image that is
/// no curve in a spline chart. `None` too for a fit ([`Pcurve::Fitted`]),
/// which nothing maps (`geom-core` README, DL5.3): one that is not the
/// placed copy is refused as a row ([`off_placement`]).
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
        let Some(past) = pcurve.net().and_then(|image| {
            midpoint_past(image, span, surface, axis, |axis| {
                surface
                    .spline_chart()
                    .is_some_and(|net| spline_net_closes(net, axis, band))
            })
        }) else {
            continue;
        };
        // On or in the band of the domain's own end the image is placed,
        // and how far past its midpoint lies is its row's to decide.
        let k = past.copy(band).map_err(|stop| match stop.miss {
            BranchMiss::Undecided(cause) => PcurveCertifyError::Escalated {
                check: PcurveCheck::ChartWinding,
                sample: 0,
                cause,
            },
            BranchMiss::OnMark(_) => PcurveCertifyError::PlacementTurnsExceeded,
        })?;
        if k == 0 {
            continue;
        }
        let from = placed.as_ref().unwrap_or(pcurve);
        placed = match axis {
            // chart-branch: mover — the placement of a stated image, before any joint reads it
            ChartAxis::U => from.shift_branch(-k, past.period()),
            ChartAxis::V => from.shift_branch_v(-k, past.period()),
        };
    }
    Ok(placed)
}
