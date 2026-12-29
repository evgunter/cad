//! **A plane read along a spline wall's own image of an edge**: the zero
//! the carrier arm ([`super::first_order`]) needs where a wall is trimmed by
//! a chart curve with no closed form ([`super::Form::Row`]).
//!
//! **What is bounded.** The wall's part of a cell is on one side of its
//! chart curve `c`, so it ends on `S∘c`, the wall's image of the edge, and
//! not on the edge's stored curve `C`. Two distances are read over the
//! curve's parameters, and **their sum is held within ε**:
//! - `|ψ(S(c(t)))|`, how far the plane stands off the wall's image;
//! - `|S(c(t)) − C(t)|`, the image's own error against the edge the two
//!   faces share.
//!
//! So a common point conceded here is conceded one ε in all, and a plane
//! that holds the stored curve and not the image is not read as holding
//! either.
//!
//! **How.** Both are functions of the one parameter `t`. Over a piece of
//! it, with `m` its middle, the mean value theorem puts each within its
//! value at `m` and its derivative over the piece times half its length:
//!
//! `(S∘c)(t) ∈ (S∘c)(m) + (S_u·c_u′ + S_v·c_v′)·(t − m)`,
//!
//! each derivative enclosed over the piece. A reading at points alone would
//! pass a plane that the edge touches there and leaves between them.
//!
//! **The bound closes with the cell.** The wall leaves the plane, and `S∘c`
//! leaves `C`, by nothing along the edge, so each derivative encloses zero to
//! within its own change over the piece. Where the wall and both curves are
//! smooth there that change is the piece's length times a bend, and the bound
//! closes with the square of the length. At a kink it is the kink's, and the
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

use geom_core::{Band, Bounds as _, Interval, Vec3};

use super::{
    Axis, Boundary, CarrierLaps, ChartCurve, Departs, EdgeKey, Form, Map, Presented, Psi, Rim,
    STRIPS, Side, Surface, Zero, at, cuts_of, is_zero, iv, leaves_by,
};

/// **A spline wall's side along an edge, as this reads it**: what
/// [`departs`] bounds and what [`may_read`] exempts, so neither says more than
/// the other.
struct WallRow<'p> {
    /// The plane's gradient.
    n: Vec3<Interval>,
    net: &'p geom::NurbsSurface<Interval>,
    side: Side,
    chart: &'p ChartCurve,
    t: (f64, f64),
    edge: EdgeKey,
}

impl<'p> WallRow<'p> {
    /// `p`'s side, where `ψ` is a plane, `p` a spline wall in its own chart, and
    /// its zero a chart curve read by its enclosures alone, along one edge: the
    /// curve alone, as past a vertex, or on along the next edge, the side is
    /// another edge's. No reading is made here.
    fn of(psi: &Psi, p: &'p Presented<'_>) -> Option<Self> {
        let n = psi.linear()?;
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
            n,
            net,
            side: *side,
            chart,
            t: c.t,
            edge: *edge,
        })
    }
}

/// **How a spline wall leaves the plane `ψ` across an edge it meets along a
/// chart curve with no closed form** (the module docs), `b` the wall's
/// boundary. `None` where the wall's image of the edge is not held on the
/// plane within ε, where its rate across has no one sign, and for any other
/// separator or presentation ([`WallRow::of`]).
pub(super) fn departs(psi: &Psi, p: &Presented<'_>, b: &Boundary, band: Band) -> Option<Departs> {
    let row = WallRow::of(psi, p)?;
    let rim = b.edges.iter().find(|r| r.key == row.edge)?;
    // The rate first: it costs one reading, and the distance many.
    let read = leaves_by(psi, p, row.side)?;
    held(psi, &row, (rim, p.dip), band)?.then_some(read)
}

/// **Whether `ψ` may be read along `p`'s zero by [`departs`]**, in this cell
/// or a smaller one.
pub(super) fn may_read(psi: &Psi, p: &Presented<'_>) -> bool {
    WallRow::of(psi, p).is_some()
}

/// **Whether the most the plane stands off the wall's image of `rim`, and
/// the most the image stands off the stored curve, are within ε summed** with
/// `dip`, how far the wall runs past that side ([`Presented::dip`]),
/// over the parameters of `row`'s curve. Read a stretch at a time, and no
/// further than the first that takes the sum past ε. `None` over a closed
/// edge's join (the module docs).
fn held(psi: &Psi, row: &WallRow<'_>, (rim, dip): (&Rim, Interval), band: Band) -> Option<bool> {
    let laps = CarrierLaps::of_rim(rim)?;
    if laps.lapped() && !(laps.span.0 <= row.t.0 && row.t.1 <= laps.span.1) {
        return None;
    }
    // The jet's components are the world's.
    let world = super::quadric::world();
    let window = |t: Interval| -> Option<geom_brep::SplineRect> {
        let [u, v] = row.chart.at(t).map(|x| x.ends().map(|e| (e.lo(), e.hi())));
        Some((u?, v?))
    };
    let (mut plane, mut image) = (0.0_f64, 0.0_f64);
    for piece in cuts_of(row.t, STRIPS) {
        let m = geom::mid_param(piece.0, piece.1);
        let step = iv(piece) - at(m);
        let (here, over) = (window(at(m))?, window(iv(piece))?);
        let mid = geom_brep::spline_jet(row.net, &world, here, here)?;
        let all = geom_brep::spline_jet(row.net, &world, over, over)?;
        let [cu, cv] = [Axis::U, Axis::V].map(|axis| row.chart.rate(axis, iv(piece)));
        let along = all.du * cu + all.dv * cv;
        let off = (psi.value(mid.point)? + row.n.dot(along) * step) / psi.gradient_norm();
        let gap = (mid.point - laps.enclosure((m, m))?) + (along - laps.deriv(piece)?) * step;
        plane = plane.max(off.ends()?.mag());
        image = image.max(gap.norm().ends()?.mag());
        if !is_zero(at(plane) + at(image) + dip, band) {
            return Some(false);
        }
    }
    Some(true)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows;
