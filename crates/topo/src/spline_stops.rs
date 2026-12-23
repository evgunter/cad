//! **How far a spline face's trim, as its point door reads it, may lie
//! from the face's edges and vertices**: the certified errors of a spline
//! face's stops ([`crate::cell_region::StopError`]).
//!
//! The door reads the side of a point off the loops' chains in the chart
//! ([`crate::spline_trim`]), whatever the edges' kinds. (Its pass over the
//! carriers in space, a line's as its chord, can only answer that a point
//! is on the trim, which names no side.) A chain is each edge's image over
//! its span, and at each joint what closes one image onto the next: a
//! segment, or the meet a held row and a held column are read at in place
//! of either image's own end ([`Lift::joint_point`]). So the errors are of
//! those two, and not of the edge's distance from the carrier, which says
//! nothing of an image that runs beside its edge on it:
//! - **an edge's** ([`edge_error`]) bounds `sup |S(P(t)) − C(t)|`, by the
//!   face's own row of it ([`geom_brep::PcurveCache::trim_error`]);
//! - **a vertex's** ([`vertex_errors`]) is the farthest any point of the
//!   chart over the joint's box lies from it, the box the hull of the meet
//!   and the two images' own ends ([`Lift::joint_reading`]).
//!
//! So every point of a chain that is a point of the carrier lies within
//! some stop's error of that stop, which is what a cell clear of the stops
//! needs to meet no chain. (An edge's bound is between the points at one
//! parameter, so it holds the other way as well.)
//!
//! The errors are of the very curves the door cuts and reads: each row's
//! stored image over its span, and the joints the loop's lift gives it.
//! What is left between the two is the door's rounding of them, which the
//! band it is placed at covers (`cell_region::placement_band`).
//!
//! **An edge the face uses twice**, a seam or a strut, is no stop, since
//! the face lies on both sides of it: a cell across it is a cell of the
//! face. But the door reads the edge in its two rows, a seam's a period
//! apart, and each is certified for itself, so the two images can part and
//! the parity between them reads as if the face were not there. So each
//! use's error is carried ([`crate::cell_region::BoundaryStop::Twice`]) for
//! the band the door is placed at to cover that gap
//! (`cell_region::placement_band` says why the worse of the two is enough). A vertex's error is the worst of every joint there, of
//! either use.

use std::collections::BTreeMap;

use geom::Surface;
use geom_core::interval::{Interval, certified_hi};
use geom_core::scalar_map::Reads;
use geom_core::{Band, CertifiedBounds, CertifiedEnclosure, Decide, Point3};

use crate::Body;
use crate::cell_region::StopError;
use crate::entity::{EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::live::proven;
use crate::pcurves::{ChartPeriods, Lift};
use crate::spline_trim::periods_onto;

/// **An edge's error on the spline face its half `he` bounds**: the bound
/// its row certifies on the distance between the image and the edge
/// (module docs). The band where the face stores no row of it, where the
/// row's span is not the edge's, bracket for bracket, or where the row's
/// class gives no bound.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the bound only picks the margin a stop is decided at, and a \
              row that gives none leaves it the band, so no answer rests on a reading in band"
)]
pub(crate) fn edge_error<T: CertifiedBounds>(
    body: &Body<T>,
    he: HalfEdgeKey,
    curve: &geom_brep::EdgeCurve<T>,
    surface: &Surface<T>,
    band: Band,
) -> StopError {
    let mate = {
        let e = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let e = proven(&body.edges, e, EntityId::Edge);
        if e.he_plus == he { e.he_minus } else { e.he_plus }
    };
    let twice = body.face_of_linked(he) == body.face_of_linked(mate);
    let he = if mutant("mate") || (twice && mutant("twice-other")) { mate } else { he };
    let Some(row) = body.pcurve(he) else {
        return StopError::Band;
    };
    let ends = |(a, b): (T, T)| Some([a.certified_bracket()?, b.certified_bracket()?]);
    let spans = (ends(row.params()), ends(curve.params()));
    if (spans.0.is_none() || spans.0 != spans.1) && !mutant("span-drop") {
        return StopError::Band;
    }
    let (error, _) =
        geom_core::k_stats::detached(|| row.trim_error(curve.stored_carrier(), surface, band));
    if mutant("off-carrier") {
        return StopError::Certified(off_carrier(row, curve, surface));
    }
    error.map_or(StopError::Band, StopError::Certified)
}

/// PROBE: the reviewer's mutants, by name in the environment.
pub(crate) fn mutant(m: &str) -> bool {
    std::env::var("STOPS_MUTANT").is_ok_and(|v| v == m)
}

/// PROBE: the edge's distance from the carrier, by feet from its image.
fn off_carrier<T: CertifiedBounds>(
    row: &geom_brep::PcurveCache<T>,
    curve: &geom_brep::EdgeCurve<T>,
    surface: &Surface<T>,
) -> f64 {
    let mid = |x: Interval| 0.5 * (geom_core::Bounds::lo(x) + geom_core::Bounds::hi(x));
    let (t0, t1) = row.params();
    let s = surface.read_brackets();
    let mut worst = 0.0_f64;
    for k in 0..=8 {
        let t = t0 + (t1 - t0) * T::from_f64(f64::from(k) / 8.0);
        let c = curve.stored_carrier().eval(t).map(Interval::from_certified).map(mid);
        let p = row.pcurve().eval(t).map(Interval::from_certified);
        let (mut u, mut v) = (mid(p.x), mid(p.y));
        let mut d = f64::NAN;
        for _ in 0..6 {
            let j = s.jet(Interval::from_bounds(u, u), Interval::from_bounds(v, v));
            let (q, a, b) = (j.point.map(mid), j.du.map(mid), j.dv.map(mid));
            let r = c - q;
            d = r.norm();
            let (aa, ab, bb) = (a.dot(a), a.dot(b), b.dot(b));
            let (ra, rb) = (r.dot(a), r.dot(b));
            let det = aa * bb - ab * ab;
            u += (ra * bb - rb * ab) / det;
            v += (rb * aa - ra * ab) / det;
        }
        worst = worst.max(d);
    }
    worst
}

/// **The error of each vertex on a loop of the spline face `face`**: the
/// worst of its joints' (module docs). A vertex is absent where no joint
/// was read at it: a lone ring's, a placeholder's far end, and every
/// vertex of a loop with no lift, whose trim the door does not read
/// either.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: the clearance engine's door
// (its own ledger paragraph in real.rs), lifting the joints' chart points, the vertices and the
// chart through Interval::from_certified for cell_region's stops
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the chart's closures only pick the copies a joint is read at, \
              and one read closed that the trim reads open only raises an error"
)]
pub(crate) fn vertex_errors<T: Decide + CertifiedBounds>(
    body: &Body<T>,
    face: FaceKey,
    surface: &Surface<T>,
    band: Band,
) -> BTreeMap<VertexKey, StopError> {
    let mut errors = BTreeMap::new();
    // The trim takes a query's copies along each channel it decides closed
    // at the band the door is placed at, `(m, 2m)` with `2m` under `band`'s
    // top, or `band`. A channel closed within either's zero is closed
    // within half that top, so every copy it can read is read here. It can
    // part from this one way: a channel open there and closed here, whose
    // one copy more can only raise an error.
    let Ok(widest) = Band::new(0.5 * band.escalate(), band.escalate()) else {
        return errors;
    };
    let (periods, _) = geom_core::k_stats::detached(|| ChartPeriods::of(surface, if mutant("closure-zero") { band } else { widest }));
    let lifted = surface.read_brackets();
    let Some(chart) = lifted.spline_chart() else {
        return errors;
    };
    // The chart along one channel: its knot domain, and its period where
    // it is decided closed.
    let axis = |domain: (Interval, Interval), period: Option<geom_brep::Period<T>>| {
        let (a, b) = (domain.0.certified_bracket()?, domain.1.certified_bracket()?);
        Some(Axis {
            domain: (a.1, b.0),
            period: period.map(|p| Interval::from_certified(p.length())),
        })
    };
    let (Some(u), Some(v)) = (
        axis(chart.knot_values_u().domain(), periods.u()),
        axis(chart.knot_values_v().domain(), periods.v()),
    ) else {
        return errors;
    };
    for (key, _, _) in body.proven_face(face).loops() {
        let Ok(lift) = Lift::read_past_placeholders(body, key) else {
            continue;
        };
        for (i, row) in lift.iter().enumerate() {
            let vertex = proven(&body.half_edges, row.half_edge, EntityId::HalfEdge).start;
            let Ok(at) = crate::readback::vertex_point(body, vertex) else {
                continue;
            };
            let at = at.map(Interval::from_certified);
            let joint = lift.joint_reading(i, false);
            let joint = if mutant("joint-own") {
                [joint[2]; 3]
            } else if mutant("joint-meet") {
                [joint[0]; 3]
            } else if mutant("joint-arriving") {
                [joint[1]; 3]
            } else {
                joint
            };
            let error = hull(joint.map(|p| p.x))
                .zip(hull(joint.map(|p| p.y)))
                .and_then(|(bu, bv)| farthest(&lifted, (u.within(bu)?, v.within(bv)?), at))
                .map_or(StopError::Band, StopError::Certified);
            let held = errors.entry(vertex).or_insert(error);
            *held = held.worst(error);
        }
    }
    errors
}

/// The hull of three values' certified brackets.
fn hull<T: CertifiedEnclosure>(xs: [T; 3]) -> Option<(f64, f64)> {
    xs.into_iter()
        .map(CertifiedEnclosure::certified_bracket)
        .reduce(|a, b| {
            let ((a0, a1), (b0, b1)) = (a?, b?);
            Some((a0.min(b0), a1.max(b1)))
        })?
}

/// Ranges of one channel of a spline chart, inside its knot domain.
type Parts = Vec<(f64, f64)>;

/// One channel of a spline chart: its knot domain, and its period where
/// the chart is closed along it.
struct Axis {
    domain: (f64, f64),
    period: Option<Interval>,
}

impl Axis {
    /// **The parts of the domain a range of the chart's cover stands
    /// for**: its overlap with the domain, on a closed channel moved by
    /// each whole number of periods that gives one. `None` where there is
    /// none, or where the range is a period long.
    fn within(&self, (lo, hi): (f64, f64)) -> Option<Parts> {
        let (d0, d1) = self.domain;
        let clip = |(lo, hi): (f64, f64)| {
            let part = (lo.max(d0), hi.min(d1));
            (part.0 <= part.1).then_some(part)
        };
        let parts: Parts = match self.period {
            None => clip((lo, hi)).into_iter().collect(),
            Some(period) => {
                let p = period.certified_bracket()?.0;
                if !(p > 0.0 && hi - lo < p) {
                    return None;
                }
                periods_onto((lo, hi), self.domain, p)
                    .filter_map(|n| {
                        let by = period * Interval::from_bounds(n, n);
                        let moved = Interval::from_bounds(lo, hi) + by;
                        clip(moved.certified_bracket()?)
                    })
                    .collect()
            }
        };
        (!parts.is_empty()).then_some(parts)
    }
}

/// The farthest any point of the chart over the rectangles `u × v` lies
/// from `at`, in metres and from above.
fn farthest(
    surface: &Surface<Interval>,
    (u, v): (Parts, Parts),
    at: Point3<Interval>,
) -> Option<f64> {
    u.iter()
        .flat_map(|&u| v.iter().map(move |&v| (u, v)))
        .map(|(u, v)| {
            let off = (surface.rect_enclosure(u, v) - at).norm();
            Some(certified_hi(off)).filter(|hi| hi.is_finite())
        })
        .try_fold(0.0_f64, |worst, off| off.map(|off| worst.max(off)))
}

#[cfg(test)]
#[path = "spline_stops_second_probe.rs"]
#[allow(clippy::all, clippy::unwrap_used, clippy::panic)]
mod second_probe;

#[cfg(test)]
#[path = "spline_stops_rows.rs"]
#[allow(clippy::unwrap_used, clippy::panic)]
pub(crate) mod rows;
