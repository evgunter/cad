//! **Where a point lies against a spline face**: the NURBS and
//! approximating-surface arm of [`crate::contain::curved_face_placement`],
//! reached once the boundary walk has placed the point off every edge.
//!
//! # The carrier: a foot, or a lower bound past the band
//!
//! A spline face has no implicit form and is given no signed residual
//! (C5, the curve × face clause). The point is decided ON the carrier by
//! a foot, a point of the chart decided within the band of it, and OFF
//! the carrier by a lower bound on its distance past the band. Both come
//! from one walk over the chart's Bézier cells, subdivided: a cell whose
//! control hull lies definitely past the band of the point holds no point
//! of the carrier near it and is dropped, and the centre of a cell that
//! is kept is its foot candidate. Nothing reads a derivative of the chart
//! at a point, so a crease (a C⁰ knot run) is a cell boundary like any
//! other, and a fold or a stationary point of the chart is no foot unless
//! its distance decides.
//!
//! # The foot's sheet
//!
//! A carrier can pass within the band of the point on a sheet the face
//! does not use (one folded back over the face, or a span that comes
//! round), so no one foot is the face's. Every kept cell is placed in the
//! face's trim, and the reading is:
//!
//! - **In** where some foot decided within the band lies in the trim: the
//!   point is within the band of a point of the face, and the foot's
//!   margin is the decision that put it there;
//! - **Out** where some foot decided within the band exists and every
//!   kept cell lies wholly outside the trim: no point of the face is
//!   within the band, and the point is on the carrier;
//! - **off the carrier** where no cell is kept;
//! - otherwise unsettled. An in-band reading escalates and never prunes.
//!
//! # The trim
//!
//! The face's trim in its chart, the query's placement in it and the
//! chart's Bézier cells that meter both are the crate root's
//! ([`crate::spline_trim`], whose docs say how a query is read and why
//! its cut is well conditioned); this arm walks the cells and places each
//! kept cell and foot through it.

use std::collections::VecDeque;

use geom::NurbsSurface;
use geom_core::{Band, Decide, Indeterminate, Margin, MarginDiag, Point3, Real, Sign};

use crate::Escalation;
use crate::body::Body;
use crate::chain_parity::{ChainSideUnread, Side};
use crate::contain::{ContainDecision, ContainError, CurvedPlacement, FaceContainment};
use crate::entity::FaceKey;
use crate::pcurves::PIECE_VISITS;
use crate::spline_trim::{Patch, Rect, Trim, bezier_cells};
use crate::validate::{decide, decide_reported};
// What this arm's rows read of the trim beside what the arm itself does.
#[cfg(test)]
use crate::spline_trim::{Piece, SPLINE_TRIM_SIDE, bezier_pieces};

/// A cell's control hull, or a foot candidate, against the point: how
/// far the point lies off the spline face's carrier.
pub(crate) const SPLINE_REGION_CARRIER: &str = "bool_spline_region_carrier";

/// How many times a kept cell is quartered at most, a backstop behind
/// the band's own floor ([`Patch::extent`]).
const CELL_DEPTH: usize = 48;

/// The kept cells one reading may visit ([`Caps`]).
const CELL_VISITS: usize = 1 << 13;

/// The work one reading may do before it stands unsettled: bounds on
/// the work, not on the geometry.
#[derive(Clone, Copy, Debug)]
struct Caps {
    /// The kept cells the carrier walk may visit.
    cells: usize,
    /// The pieces one query's trim reading may visit.
    pieces: usize,
}

impl Caps {
    /// The caps every caller reads at.
    const READ: Self = Self {
        cells: CELL_VISITS,
        pieces: PIECE_VISITS,
    };
}

/// **The spline arm of [`crate::contain::curved_face_placement`]** (module
/// docs): the point `q`, already off every boundary edge, against `face`,
/// a face whose carrier is a spline chart.
///
/// # Errors
///
/// [`ContainError::Escalated`] where the reading stopped on an in-band
/// decision; an unsettled reading with no such decision is
/// `Trim(None)`, the curved door's remainder.
///
/// An `In` placement comes with the in-trim foot it was decided at.
pub(super) fn spline_face_placement<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    q: Point3<T>,
    band: Band,
) -> Result<(CurvedPlacement, Option<Foot>), ContainError> {
    // Reached on a face the caller read as a spline chart (the curved
    // door) or a finished body's (the boolean's slit).
    let linked = body.proven_face(face).expect_described();
    let Some(chart) = linked.spline_chart() else {
        unreachable!("the spline arm is reached on a spline chart")
    };
    Ok(match read(body, face, chart, q, band) {
        Reading::OffCarrier => (CurvedPlacement::OffCarrier, None),
        Reading::In(foot) => (CurvedPlacement::Trim(Some(FaceContainment::In)), Some(foot)),
        Reading::Out => (CurvedPlacement::Trim(Some(FaceContainment::Out)), None),
        Reading::Unsettled(None) => (CurvedPlacement::Trim(None), None),
        Reading::Unsettled(Some(diag)) => {
            // The carrier rows are the carrier decision's; the trim's and
            // the arm's have no decision of the door's to name.
            let decision =
                (diag.predicate == Some(SPLINE_REGION_CARRIER)).then_some(ContainDecision::Carrier);
            return Err(ContainError::Escalated {
                decision,
                escalation: Escalation::Margin,
                diag,
            });
        }
    })
}

/// **A point of a spline face's chart, against the face's trim**: the
/// chart point `(u, v)` a meeting was found at, placed by the trim alone
/// ([`Trim::place`]), so it is read on the sheet it lies on. A point
/// read in space, as [`spline_face_placement`] reads one, is in where any
/// sheet within the band of it is, and a meeting's own sheet may be
/// outside the trim where another passing within the band is inside it.
///
/// `None` where the trim is not read, or the point lies within the band
/// of it along the chart with no decision to name.
///
/// # Errors
///
/// [`ContainError::Escalated`] where the trim's reading stopped on an
/// in-band decision.
pub(super) fn spline_chart_placement<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    (u, v): (f64, f64),
    band: Band,
) -> Result<Option<FaceContainment>, ContainError> {
    // Reached on a finished body's spline face: a boolean operand's, or one
    // the clearance engine reads a path of (`cell_region::path_on_face`).
    let linked = body.proven_face(face).expect_described();
    let Some(chart) = linked.spline_chart() else {
        unreachable!("the spline arm is reached on a spline chart")
    };
    let Some(cells) = bezier_cells(&chart.value_view()) else {
        return Ok(None);
    };
    let Some(trim) = Trim::of(body, face, chart, &cells, PIECE_VISITS, band) else {
        return Ok(None);
    };
    match trim.place(&cells, Rect::point(u, v), band) {
        Side::In => Ok(Some(FaceContainment::In)),
        Side::Out => Ok(Some(FaceContainment::Out)),
        Side::Near(ChainSideUnread::Stopped(_)) => Ok(None),
        Side::Near(ChainSideUnread::InBand(diag)) => Err(ContainError::Escalated {
            decision: None,
            escalation: Escalation::Margin,
            diag,
        }),
    }
}

/// **A foot in a spline face's trim**: its chart point, and the margin
/// its distance from the query was decided within the band at, the
/// decision that puts the query on the face.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Foot {
    /// The foot's chart point.
    pub(crate) uv: (f64, f64),
    /// The query's distance from the foot, decided Zero.
    pub(crate) margin: MarginDiag,
}

/// What [`read`] found (module docs).
#[derive(Clone, Debug)]
pub(crate) enum Reading {
    /// No point of the carrier is within the band of the point.
    OffCarrier,
    /// A foot within the band lies in the trim.
    In(Foot),
    /// A foot lies within the band, and every point of the carrier near
    /// the point lies outside the trim.
    Out,
    /// Neither, with the in-band decision the walk stopped on, if any.
    Unsettled(Option<Indeterminate>),
}

/// **The reading of `q` against `face` on its spline `chart`** (module
/// docs).
pub(crate) fn read<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    chart: &NurbsSurface<T>,
    q: Point3<T>,
    band: Band,
) -> Reading {
    read_capped(body, face, chart, q, band, Caps::READ)
}

/// The first in-band decision a walk stops on is the one it reports.
fn keep(pending: &mut Option<Indeterminate>, diag: Option<Indeterminate>) {
    if pending.is_none() {
        *pending = diag;
    }
}

/// [`read`] under `caps`.
fn read_capped<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    chart: &NurbsSurface<T>,
    q: Point3<T>,
    band: Band,
    caps: Caps,
) -> Reading {
    let on_chart = chart.value_view();
    // PROTOTYPE: a point clear of the flat section, once unscrewed, is
    // clear of the wall.
    if screw_floor(&on_chart, q.map(Real::without_tangent)).is_some_and(|d| d > band.escalate()) {
        return Reading::OffCarrier;
    }
    // A screw's point stands beside the rows at its own height alone, so
    // only the spans about it are cut, and a trim's ring, which would ask
    // for the rest, is none of a screw wall's here.
    let one_loop = body.proven_face(face).loops().count() == 1;
    let near = on_chart
        .screw()
        .filter(|_| one_loop)
        .zip(q.z.point_value())
        .and_then(|(k, z)| {
            let (d0, d1) = on_chart.knots_v_f64_interim().domain();
            let v = k.param((d0, d1), z);
            let pad = 1e-6 * (d1 - d0);
            let (a, b) = ((v - pad).clamp(d0, d1), (v + pad).clamp(d0, d1));
            let first = on_chart.screw_span_at(a)?;
            let mut cells = bezier_cells(&first)?;
            if b > first.knots_v_f64_interim().domain().1 {
                cells.extend(bezier_cells(&on_chart.screw_span_at(b)?)?);
            }
            Some(cells)
        });
    let Some(near) = near.or_else(|| bezier_cells(&on_chart)) else {
        return Reading::Unsettled(None);
    };
    let Some(trim) = Trim::of(body, face, chart, &near, caps.pieces, band) else {
        return Reading::Unsettled(None);
    };
    // PROTOTYPE: a screw's foot is known, not walked to: its row is the
    // point's height, its column the flat section's nearest. One foot
    // alone, for a section that does not meet itself.
    if let Some((u, v)) = on_chart.screw().filter(|_| one_loop).and_then(|_| screw_foot(&on_chart, q.map(Real::without_tangent))) {
        let at = on_chart.eval_at(u, v);
        if let Ok(geom_core::Decided { sign: Sign::Zero, margin }) = decide_reported(
            SPLINE_REGION_CARRIER,
            Margin::of((at - q.map(Real::without_tangent)).norm()),
            band,
        ) {
            match trim.place(&near, Rect::point(u, v), band) {
                Side::In => return Reading::In(Foot { uv: (u, v), margin }),
                Side::Out => return Reading::Out,
                Side::Near(why) => return Reading::Unsettled(why.in_band()),
            }
        }
    }
    carrier_walk(
        &on_chart,
        &near,
        q.map(Real::without_tangent),
        band,
        caps,
        |rect| trim.place(&near, rect, band),
    )
}

/// PROTOTYPE. **A lower bound on `q`'s distance from a screw's wall**, or
/// `None` off a screw: the height it stands past the wall's ends, or its
/// distance in the plane from the flat section once turned back by its
/// own height, over the most a metre of space moves that image
/// (`sqrt(1 + (w r)^2)`). The section is read as a chain of chords, less
/// their sagitta's bound.
fn screw_floor<T: Decide<Value = T>>(chart: &NurbsSurface<T>, q: Point3<T>) -> Option<f64> {
    const CHORDS: u32 = 8;
    let k = chart.screw()?;
    let (x, y, z) = (q.x.point_value()?, q.y.point_value()?, q.z.point_value()?);
    let past = (k.z.0 - z).max(z - k.z.1).max(0.0);
    let (x, y) = (x - k.axis.0, y - k.axis.1);
    let r = x.hypot(y);
    let (s, c) = (k.rate * (z - k.z.0)).sin_cos();
    let at = (c * x + s * y, c * y - s * x);
    let (d0, _) = chart.knots_v_f64_interim().domain();
    let ku = chart.knots_u_f64_interim();
    let mut best = f64::INFINITY;
    let mut from: Option<(f64, f64)> = None;
    let (mut turn, mut last) = (0.0_f64, None::<(f64, f64)>);
    for w in ku.knots().windows(2).filter(|w| w[0] < w[1]) {
        for i in 0..=CHORDS {
            let u = w[0] + (w[1] - w[0]) * f64::from(i) / f64::from(CHORDS);
            let p = chart.eval_at(u, d0);
            let p = (p.x.point_value()? - k.axis.0, p.y.point_value()? - k.axis.1);
            if let Some(a) = from {
                let e = (p.0 - a.0, p.1 - a.1);
                let l2 = e.0 * e.0 + e.1 * e.1;
                if l2 > 0.0 {
                    let t = (((at.0 - a.0) * e.0 + (at.1 - a.1) * e.1) / l2).clamp(0.0, 1.0);
                    best = best.min((at.0 - a.0 - t * e.0).hypot(at.1 - a.1 - t * e.1));
                    // Twice the turn between chords bounds the sagitta.
                    if let Some(b) = last {
                        turn = turn.max(((b.0 * e.1 - b.1 * e.0) / l2.sqrt()).abs());
                    }
                    last = Some(e);
                }
            }
            from = Some(p);
        }
    }
    Some(past.max((best - turn - k.err).max(0.0) / (1.0 + (k.rate * r).powi(2)).sqrt()))
}

/// PROTOTYPE. The chart point of a screw nearest `q` at `q`'s own height.
fn screw_foot<T: Decide<Value = T>>(chart: &NurbsSurface<T>, q: Point3<T>) -> Option<(f64, f64)> {
    let k = chart.screw()?;
    let (d0, d1) = chart.knots_v_f64_interim().domain();
    let v = k.param((d0, d1), q.z.point_value()?).clamp(d0, d1);
    let far = |u: f64| (chart.eval_at(u, v) - q).norm().point_value();
    let ku = chart.knots_u_f64_interim();
    let mut best = (f64::INFINITY, 0.0, 0.0);
    for w in ku.knots().windows(2).filter(|w| w[0] < w[1]) {
        for i in 0..8 {
            let at = |i: f64| w[0] + (w[1] - w[0]) * i / 8.0;
            let d = far(at(f64::from(i) + 0.5))?;
            if d < best.0 {
                best = (d, at(f64::from(i)), at(f64::from(i) + 1.0));
            }
        }
    }
    // Gauss-Newton on the row, from the nearest piece's middle.
    let (u0, u1) = ku.domain();
    let mut u = 0.5 * (best.1 + best.2);
    let h = 1e-6 * (u1 - u0);
    for _ in 0..20 {
        let (a, b) = ((u - h).max(u0), (u + h).min(u1));
        let s = (chart.eval_at(b, v) - chart.eval_at(a, v)) / T::from_f64(b - a);
        let r = q - chart.eval_at(u, v);
        let step = s.dot(r).point_value()? / s.dot(s).point_value()?;
        let next = (u + step).clamp(u0, u1);
        if (next - u).abs() <= 1e-15 * (u1 - u0) {
            break;
        }
        u = next;
    }
    Some((u, v))
}

/// **The carrier walk of [`read_capped`]** over the chart's `cells`,
/// each kept cell and foot placed in the trim by `place`: the reading,
/// every way it ends. [`read_capped`] reads exactly this with its
/// [`Trim::place`]; a row may hand it another placement.
fn carrier_walk<T: Decide<Value = T>>(
    chart: &NurbsSurface<T>,
    cells: &[Patch<T>],
    q: Point3<T>,
    band: Band,
    caps: Caps,
    place: impl Fn(Rect) -> Side,
) -> Reading {
    // Breadth first, so the shallowest foot is found before any cell
    // beside it is walked to the floor.
    let mut queue: VecDeque<(Patch<T>, Option<bool>, usize)> =
        cells.iter().map(|c| (c.clone(), None, 0)).collect();
    let (mut leaf, mut foot, mut open) = (false, false, false);
    let mut visits = 0usize;
    let mut pending: Option<Indeterminate> = None;
    while let Some((cell, known, depth)) = queue.pop_front() {
        match decide(SPLINE_REGION_CARRIER, cell.floor(q), band) {
            Ok(Sign::Positive) => continue,
            Ok(_) => {}
            Err(diag) => keep(&mut pending, Some(diag)),
        }
        visits += 1;
        if visits > caps.cells {
            return Reading::Unsettled(pending);
        }
        let extent = cell.extent();
        // A cell no wider than the band is not placed, a bound on the
        // work: its window's way out is no longer than the cell, so its
        // placement could read nothing but near.
        let placeable = extent > band.escalate();
        let inside = known.or_else(|| {
            if !placeable {
                return None;
            }
            match place(cell.rect) {
                Side::In => Some(true),
                Side::Out => Some(false),
                Side::Near(why) => {
                    keep(&mut pending, why.in_band());
                    None
                }
            }
        });
        if inside == Some(false) && foot {
            leaf = true;
            continue;
        }
        let (cu, cv) = cell.rect.centre();
        let at = chart.eval_at(cu, cv);
        match decide_reported(SPLINE_REGION_CARRIER, Margin::of((at - q).norm()), band) {
            Ok(geom_core::Decided {
                sign: Sign::Zero,
                margin,
            }) => {
                foot = true;
                let placed = inside.or_else(|| match place(Rect::point(cu, cv)) {
                    Side::In => Some(true),
                    Side::Out => None,
                    Side::Near(why) => {
                        keep(&mut pending, why.in_band());
                        None
                    }
                });
                if placed == Some(true) {
                    return Reading::In(Foot {
                        uv: (cu, cv),
                        margin,
                    });
                }
                if inside == Some(false) {
                    leaf = true;
                    continue;
                }
            }
            Ok(_) => {}
            Err(diag) => keep(&mut pending, Some(diag)),
        }
        if depth == CELL_DEPTH || extent.is_nan() || extent <= band.zero() * 0.5 {
            leaf = true;
            open |= inside != Some(false);
            continue;
        }
        let ((a, b), (c, d)) = cell.quartered();
        queue.extend([a, b, c, d].map(|child| (child, inside, depth + 1)));
    }
    match (foot, leaf, open) {
        (false, false, _) => Reading::OffCarrier,
        (true, _, false) => Reading::Out,
        _ => Reading::Unsettled(pending),
    }
}

#[cfg(test)]
#[path = "spline_region_rows.rs"]
pub(crate) mod rows;
