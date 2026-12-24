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
//! each derivative enclosed over the piece. The wall leaves the plane, and
//! `S∘c` leaves `C`, by nothing along the edge, so each derivative encloses
//! zero to within the piece's length times the wall's bend, and the bound
//! closes with the square of that length: a smaller cell reads a smaller
//! one. A reading at points alone would pass a plane that the edge touches
//! there and leaves between them.
//!
//! **What it gives the arm.** `ψ` is within ε of zero on the wall's side of
//! the cell, and its rate across that side, read over the whole rectangle
//! as for any curve ([`super::leaves_by`]), is one sign: so the wall stands
//! on that side but for the strip that ε leaves beside the edge.

use geom_core::{Band, Bounds as _, Interval, Point3, Vec3};

use super::{
    Axis, Boundary, CarrierLaps, Departs, Form, Map, Presented, Psi, Rim, STRIPS, Surface, Zero,
    at, cuts_of, is_zero, iv, leaves_by,
};

/// **How a spline wall leaves the plane `ψ` across an edge it meets along a
/// chart curve with no closed form** (the module docs), `b` the wall's
/// boundary. `None` where the wall's image of the edge is not held on the
/// plane within ε, where its rate across has no one sign, and for any other
/// separator or presentation.
pub(super) fn departs(psi: &Psi, p: &Presented<'_>, b: &Boundary, band: Band) -> Option<Departs> {
    let Zero::Curve(side, c) = &p.zero else {
        return None;
    };
    // The curve alone: past a vertex its side is another edge's.
    if c.past.is_some() || c.run.is_some() || c.along.vertex.is_some() {
        return None;
    }
    let [edge] = c.along.edges.as_slice() else {
        return None;
    };
    let rim = b.edges.iter().find(|r| r.key == *edge)?;
    // The rate first: it costs one reading, and the distance many.
    let read = leaves_by(psi, p, *side)?;
    held(psi, p, rim, band)?.then_some(read)
}

/// **Whether `ψ` may be read along `p`'s zero by [`departs`]**, in this cell
/// or a smaller one: a plane, against a spline wall in its own chart.
pub(super) fn may_read(psi: &Psi, p: &Presented<'_>) -> bool {
    psi.linear().is_some()
        && matches!((&p.map, p.surface), (Map::Chart, Surface::Nurbs(_)))
        && p.row().is_some()
}

/// **Whether the most the plane stands off the wall's image of `rim`, and
/// the most the image stands off the stored curve, are within ε summed**,
/// over the parameters of `p`'s curve. Read a stretch at a time, and no
/// further than the first that takes the sum past ε.
fn held(psi: &Psi, p: &Presented<'_>, rim: &Rim, band: Band) -> Option<bool> {
    let n = psi.linear()?;
    let (Map::Chart, Surface::Nurbs(net), Zero::Curve(_, c)) = (&p.map, p.surface, &p.zero) else {
        return None;
    };
    let Form::Row(chart) = &c.form else {
        return None;
    };
    let laps = CarrierLaps::of_rim(rim)?;
    // The jet's components are the world's.
    let world = geom_brep::JetFrame::about(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let window = |t: Interval| -> Option<geom_brep::SplineRect> {
        let [u, v] = chart.at(t).map(|x| x.ends().map(|e| (e.lo(), e.hi())));
        Some((u?, v?))
    };
    let (mut plane, mut image) = (0.0_f64, 0.0_f64);
    for piece in cuts_of(c.t, STRIPS) {
        let m = geom::mid_param(piece.0, piece.1);
        let step = iv(piece) - at(m);
        let (here, over) = (window(at(m))?, window(iv(piece))?);
        let mid = geom_brep::spline_jet(net, &world, here, here)?;
        let all = geom_brep::spline_jet(net, &world, over, over)?;
        let along =
            all.du * chart.rate(Axis::U, iv(piece)) + all.dv * chart.rate(Axis::V, iv(piece));
        let off = (psi.value(mid.point)? + n.dot(along) * step) / psi.gradient_norm();
        let gap = (mid.point - laps.enclosure((m, m))?) + (along - laps.deriv(piece)?) * step;
        plane = plane.max(off.ends()?.mag());
        image = image.max(gap.norm().ends()?.mag());
        if !is_zero(at(plane) + at(image), band) {
            return Some(false);
        }
    }
    Some(true)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows;
