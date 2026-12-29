//! **A carrier read along a spline wall's own image of an edge**: the zero
//! the carrier arm ([`super::first_order`]) needs where a wall is trimmed by
//! a chart curve with no closed form ([`super::Form::Row`]).
//!
//! **What is bounded.** The wall's part of a cell is on one side of its
//! chart curve `c`, so it ends on `S∘c`, the wall's image of the edge, and
//! not on the edge's stored curve `C`. Two distances are read over the
//! curve's parameters, and **their sum is held within ε**:
//! - `|ψ(S(c(t)))|`, how far the carrier stands off the wall's image;
//! - `|S(c(t)) − C(t)|`, the image's own error against the edge the two
//!   faces share.
//!
//! So a common point conceded here is conceded one ε in all, and a carrier
//! that holds the stored curve and not the image is not read as holding
//! either.
//!
//! **How.** Both are functions of the one parameter `t`. Over a piece of
//! it, with `m` its middle, the mean value theorem puts each within its
//! value at `m` and its derivative over the piece times half its length:
//!
//! `(S∘c)(t) ∈ (S∘c)(m) + (S_u·c_u′ + S_v·c_v′)·(t − m)`,
//!
//! each derivative enclosed over the piece, and `ψ` along it by its rate
//! ([`Psi::rate`]) over the wall's box there. A reading at points alone would
//! pass a carrier that the edge touches there and leaves between them. Where
//! the box reaches a point at which `ψ` has no rate (a sphere's centre, an
//! axis, a torus's spine), the rate is unbounded and nothing is read, nor past a
//! cone's apex, where `ψ` is less than the distance ([`reads_distance`]).
//!
//! **The bound closes with the cell.** The wall leaves the carrier, and `S∘c`
//! leaves `C`, by nothing along the edge, so each derivative encloses zero to
//! within its own change over the piece. Where the wall and both curves are
//! smooth there that change is the piece's length times a bend, the carrier's
//! own among them, and the bound closes with the square of the length. At a kink it is the kink's, and the
//! bound closes with the length alone.
//!
//! **A closed edge is read on one lap.** Its stored curve's two ends lie
//! within the vertex's tolerance of each other and need not be one point
//! ([`super::CarrierLaps`]), so over its join the curve may step, and the mean
//! value theorem steps over nothing. A cell whose part runs over the join is
//! not read; one beside it is.
//!
//! **What it gives the arm.** `ψ` is within ε of zero on the wall's side of
//! the cell, and its rate across that side, read over the whole rectangle
//! as for any curve ([`super::leaves_by`]), is one sign: so the wall stands
//! on that side but for the strip that ε leaves beside the edge.

use geom_core::{Band, Bounds as _, Interval, Point3, Real as _, Sign};

use super::{
    Axis, Boundary, CarrierLaps, ChartCurve, Departs, EdgeKey, Form, Implicit, InjectiveRead, Map,
    Presented, Psi, Rim, STRIPS, Side, Surface, VertexKey, Zero, at, certified_lo, cuts_of,
    enclosure_sign_as, is_zero, iv, leaves_by,
};

/// **A spline wall's side along an edge, as this reads it**: what
/// [`departs`] bounds and what [`may_read`] exempts.
struct WallRow<'p> {
    net: &'p geom::NurbsSurface<Interval>,
    side: Side,
    chart: &'p ChartCurve,
    t: (f64, f64),
    edge: EdgeKey,
}

impl<'p> WallRow<'p> {
    /// `p`'s side, where `ψ` is a carrier with a closed form, as every one but
    /// the shared edge's graph is, `p` a spline wall in its own chart, and
    /// its zero a chart curve read by its enclosures alone, along one edge: the
    /// curve alone, as past a vertex, or on along the next edge, the side is
    /// another edge's. No reading is made here.
    fn of(psi: &Psi, p: &'p Presented<'_>) -> Option<Self> {
        if matches!(psi, Psi::Graph { .. }) {
            return None;
        }
        let (Map::Chart, Surface::Nurbs(net)) = (&p.map, p.surface) else {
            return None;
        };
        let Zero::Curve(side, c) = &p.zero else {
            return None;
        };
        let Form::Row(chart) = &c.form else {
            return None;
        };
        let ([edge], None, None, None) = (c.along.edges.as_slice(), c.along.vertex, c.past, c.run)
        else {
            return None;
        };
        Some(Self {
            net,
            side: *side,
            chart,
            t: c.t,
            edge: *edge,
        })
    }

    /// The wall's chart over the parameters `t` of its curve, as a rectangle.
    fn window(&self, t: Interval) -> Option<geom_brep::SplineRect> {
        let [u, v] = self.chart.at(t).map(|x| x.ends().map(|e| (e.lo(), e.hi())));
        Some((u?, v?))
    }
}

/// **How a spline wall leaves the carrier `ψ` across an edge it meets along a
/// chart curve with no closed form** (the module docs), `b` the wall's
/// boundary. `None` where the wall's image of the edge is not held on the
/// carrier within ε, where its rate across has no one sign, and for any other
/// separator or presentation ([`WallRow::of`]).
pub(super) fn departs(psi: &Psi, p: &Presented<'_>, b: &Boundary, band: Band) -> Option<Departs> {
    let row = WallRow::of(psi, p)?;
    let rim = b.edges.iter().find(|r| r.key == row.edge)?;
    // The rate first: it costs one reading, and the distance many.
    let read = leaves_by(psi, p, row.side)?;
    held(psi, &row, rim, band)?.then_some(read)
}

/// **Whether `ψ` may be read along `p`'s zero by [`departs`]** in some cell that
/// holds the edge's vertex `v`: `p` is of the kind read, and the two distances
/// are not certified past ε, summed, at the edge's end there. Every smaller cell
/// about `v` holds that point, so where they are, none is read.
pub(super) fn may_read(
    psi: &Psi,
    p: &Presented<'_>,
    b: &Boundary,
    v: VertexKey,
    band: Band,
) -> bool {
    WallRow::of(psi, p).is_some_and(|row| !off_at(psi, &row, b, v, band).unwrap_or(false))
}

/// Whether the least the carrier stands off the wall's image, and the least the
/// image stands off the stored curve, are not within ε summed, at the end of `row`'s
/// edge at `v`; at both ends of an edge closed there. `None` where a reading
/// does not certify, or `v` is no end of the edge.
fn off_at(psi: &Psi, row: &WallRow<'_>, b: &Boundary, v: VertexKey, band: Band) -> Option<bool> {
    let rim = b.edges.iter().find(|r| r.key == row.edge)?;
    let laps = CarrierLaps::of_rim(rim)?;
    let ends = [(rim.ends[0], laps.span.0), (rim.ends[1], laps.span.1)];
    let mut at_v = ends.iter().filter(|(w, _)| *w == v).peekable();
    at_v.peek()?;
    for &(_, t) in at_v {
        let here = row.window(at(t))?;
        let point = geom_brep::spline_jet(row.net, &super::quadric::world(), here, here)?.point;
        let carrier = psi.value(point)?.abs() / psi.gradient_norm();
        let image = (point - laps.enclosure((t, t))?).norm();
        let least = at(certified_lo(carrier).max(0.0)) + at(certified_lo(image).max(0.0));
        if is_zero(least, band) {
            return Some(false);
        }
    }
    Some(true)
}

/// **Whether `|ψ| / |∇ψ|` is no less than the distance to the carrier over the
/// box `p`.** A plane's, a sphere's, a cylinder's and a torus's `ψ` is that
/// distance. A cone's is the distance to its ruling's whole line, which past the
/// apex reads low: a point there may stand on that line and far from the nappe.
/// So the box has to lie on the nappe's side of the apex.
fn reads_distance(psi: &Psi, p: Point3<Interval>) -> bool {
    let Psi::Carrier(Implicit::Cone {
        apex, axis, nappe, ..
    }) = *psi
    else {
        return true;
    };
    let line = geom::Line {
        origin: apex,
        dir: axis,
    };
    let height = line.height_and_distance(p).0 * nappe;
    enclosure_sign_as(height, InjectiveRead::OnShared) == Some(Sign::Positive)
}

/// **Whether the most the carrier stands off the wall's image of `rim`, and
/// the most the image stands off the stored curve, are within ε summed**,
/// over the parameters of `row`'s curve. Read a stretch at a time, and no
/// further than the first that takes the sum past ε. `None` over a closed
/// edge's join (the module docs).
fn held(psi: &Psi, row: &WallRow<'_>, rim: &Rim, band: Band) -> Option<bool> {
    let laps = CarrierLaps::of_rim(rim)?;
    if laps.lapped() && !(laps.span.0 <= row.t.0 && row.t.1 <= laps.span.1) {
        return None;
    }
    // The jet's components are the world's.
    let world = super::quadric::world();
    let (mut carrier, mut image) = (0.0_f64, 0.0_f64);
    for piece in cuts_of(row.t, STRIPS) {
        let m = geom::mid_param(piece.0, piece.1);
        let step = iv(piece) - at(m);
        let (here, over) = (row.window(at(m))?, row.window(iv(piece))?);
        let mid = geom_brep::spline_jet(row.net, &world, here, here)?;
        let all = geom_brep::spline_jet(row.net, &world, over, over)?;
        let [cu, cv] = [Axis::U, Axis::V].map(|axis| row.chart.rate(axis, iv(piece)));
        if !reads_distance(psi, all.point) {
            return Some(false);
        }
        let along = all.du * cu + all.dv * cv;
        let off = (psi.value(mid.point)? + psi.rate(all.point, along) * step) / psi.gradient_norm();
        let gap = (mid.point - laps.enclosure((m, m))?) + (along - laps.deriv(piece)?) * step;
        carrier = carrier.max(off.ends()?.mag());
        image = image.max(gap.norm().ends()?.mag());
        if !is_zero(at(carrier) + at(image), band) {
            return Some(false);
        }
    }
    Some(true)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod ball_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows;
