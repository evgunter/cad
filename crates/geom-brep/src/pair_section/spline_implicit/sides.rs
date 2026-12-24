//! **A wall's sides read against the band**, where a section would be the
//! certified empty (C5: anything in band escalates).
//!
//! The boundary pass reads a side for its roots, so a side that comes
//! within the band of the partner without meeting it leaves no root, and
//! a corner or side the pass reads clear within the band leaves nothing.
//! The regularity sweep answers for the rectangle's interior: where the
//! wall's nearest approach is on a side, `φ`'s slope across the side is
//! off zero, no critical point lies near it, and every cell reads regular
//! or excluded. So a section with no component asks the sides themselves
//! before it says the surfaces are apart ([`past_the_band`]), and a section
//! that has one asks the sides the pass found in the band along their whole
//! length ([`none_undecided`]). Where all four are, the wall may lie in the
//! band everywhere though its net does not, and it is asked for a point
//! past it.

use geom_core::bisect::{
    Budget, Exhausted, PIECE_BUDGET, Step, bisect_breadth_within, bisect_within,
};
use geom_core::k_stats::check_unlogged;
use geom_core::{Band, Bounds, Interval, Real, Sign};

use super::sweep::{CellRead, certified_metres, in_band};
use crate::intersect::SectionError;
use crate::ssi::boundary::{BoundaryPass, ChartEnd, ChartSide, SIDES};
use crate::ssi::enclose::{ChartPhi, NurbsBoxes, UvWindow};
use crate::ssi::exhaust::{SIDE_ENCLOSURE_REFUSED, SSI_MAX_CELLS};
use crate::ssi::one_arc::side_readers;
use crate::ssi::residual::ImplicitForm;
use crate::ssi::{ChartAxis, SsiError};

/// **The wall's four sides are past the band of the partner's `form`**,
/// or the section is no certified empty. A side is cut into stretches
/// ([`stretches`]) and each is decided on the log as the sweep decides a
/// cell ([`in_band`]), so the empty rests on logged decisions alone.
///
/// # Errors
///
/// [`SectionError::Escalated`] at a point of a side within the band,
/// decided Zero or in band; and [`stretches`]'s, mapped
/// ([`super::super::whole_reading_refused`]).
pub(super) fn past_the_band(
    boxes: &NurbsBoxes<'_, f64>,
    form: &ImplicitForm,
    band: Band,
) -> Result<(), SectionError> {
    these_past_the_band(&SIDES, boxes, form, band)
}

/// **The boundary `pass` leaves nothing in the band unsaid**, whatever
/// else the section holds. No side it left undecided
/// ([`BoundaryPass::undecided`]) lies in the band: such a side's whole
/// length does, so an answer that listed the section's other components and
/// said nothing of it would decide what the band does not. And a wall whose
/// four sides all do leaves the band somewhere ([`leaves_the_band`]).
///
/// # Errors
///
/// [`past_the_band`]'s, on those sides alone, and [`leaves_the_band`]'s.
pub(super) fn none_undecided<S>(
    pass: &BoundaryPass<S>,
    boxes: &NurbsBoxes<'_, f64>,
    form: &ImplicitForm,
    band: Band,
) -> Result<(), SectionError> {
    these_past_the_band(&pass.undecided, boxes, form, band)?;
    if pass.banded {
        leaves_the_band(boxes, form, band)?;
    }
    Ok(())
}

/// **A point of the wall is past the band of the partner's `form`.** A wall
/// in the band everywhere is one coincidence with the partner, and any arc
/// listed on it is the band's to refuse. The hull says so where the net lies
/// in the band; a light control point can stand past it over a wall that
/// does not. Cells are halved breadth first until the middle of one reads
/// past the band, or every one reads in it.
///
/// # Errors
///
/// [`SectionError::Escalated`] where every cell reads in the band; and, mapped
/// ([`super::super::whole_reading_refused`]),
/// [`SsiError::UnsupportedCertificate`] where a reading does not certify and
/// [`SsiError::CellBudget`] past [`PIECE_BUDGET`] cells.
fn leaves_the_band(
    boxes: &NurbsBoxes<'_, f64>,
    form: &ImplicitForm,
    band: Band,
) -> Result<(), SectionError> {
    let refused = super::super::whole_reading_refused;
    let wall = boxes.surface();
    let whole = (wall.knot_values_u().domain(), wall.knot_values_v().domain());
    let metres = |((a, b), (c, d)): ((f64, f64), (f64, f64))| {
        certified_metres(ChartPhi(form).metres(boxes, UvWindow::new(a, b, c, d)))
    };
    let mut near: Option<Interval> = None;
    let mut budget = Budget::new(PIECE_BUDGET);
    let walked = bisect_breadth_within([(whole, true)], &mut budget, |((u, v), along_u)| {
        let (mu, mv) = (geom::mid_param(u.0, u.1), geom::mid_param(v.0, v.1));
        match metres(((mu, mu), (mv, mv))) {
            Ok(middle) if steers_past(middle, band) => return Step::Stop(Ok(())),
            Ok(_) => {}
            Err(why) => return Step::Stop(Err(why)),
        }
        match metres((u, v)) {
            Ok(cell) if cell.abs().ends().is_some_and(|c| c.hi() < band.escalate()) => {
                near.get_or_insert(cell);
                Step::Settled
            }
            Ok(_) if along_u => Step::Halve([(((u.0, mu), v), false), (((mu, u.1), v), false)]),
            Ok(_) => Step::Halve([((u, (v.0, mv)), true), ((u, (mv, v.1)), true)]),
            Err(why) => Step::Stop(Err(why)),
        }
    });
    match walked {
        Ok(Some(answer)) => answer.map_err(refused),
        Ok(None) => near
            .and_then(|cell| in_band(cell, band))
            .map_or(Ok(()), |why| Err(SectionError::Escalated(why))),
        Err(Exhausted) => Err(refused(SsiError::CellBudget {
            budget: PIECE_BUDGET,
        })),
    }
}

/// [`past_the_band`] on `sides`.
fn these_past_the_band(
    sides: &[ChartSide],
    boxes: &NurbsBoxes<'_, f64>,
    form: &ImplicitForm,
    band: Band,
) -> Result<(), SectionError> {
    let read = stretches(sides, boxes, form, band).map_err(super::super::whole_reading_refused)?;
    read.into_iter()
        .find_map(|metres| in_band(metres, band))
        .map_or(Ok(()), |why| Err(SectionError::Escalated(why)))
}

/// **What decides the sides**, each a floor in metres on the distance
/// ([`ChartPhi::metres_of`]): the stretches that cover all four, each reading
/// past the band; or, where one comes within the band, the reading at a
/// point of it alone.
///
/// `φ` over a stretch is read on the side's composite with the form
/// (`ssi::section::SectionReader`, the boundary pass's arithmetic). A
/// stretch that reads past the band is kept; one that does not is read at
/// its middle point, which is the answer where it too is not past, and
/// halved otherwise. So a side is within the band on a point of the wall,
/// never on a wide stretch's hull.
///
/// # Errors
///
/// [`SsiError::UnsupportedCertificate`] where a side's composite or a
/// reading of it does not certify, and [`SsiError::CellBudget`] past
/// [`SSI_MAX_CELLS`] stretches.
fn stretches(
    sides: &[ChartSide],
    boxes: &NurbsBoxes<'_, f64>,
    form: &ImplicitForm,
    band: Band,
) -> Result<Vec<Interval>, SsiError> {
    let wall = boxes.surface();
    let (ud, vd) = (wall.knot_values_u().domain(), wall.knot_values_v().domain());
    let mut budget = Budget::new(SSI_MAX_CELLS);
    let mut kept = Vec::new();
    if sides.is_empty() {
        return Ok(kept);
    }
    for (side, reader) in SIDES.into_iter().zip(side_readers(boxes, form)) {
        if !sides.contains(&side) {
            continue;
        }
        let reader = reader.ok_or(SsiError::UnsupportedCertificate {
            what: SIDE_ENCLOSURE_REFUSED,
        })?;
        let (fixed, along) = match side.fixed {
            ChartAxis::U => (ud, vd),
            ChartAxis::V => (vd, ud),
        };
        let at = match side.end {
            ChartEnd::Low => fixed.0,
            ChartEnd::High => fixed.1,
        };
        let metres = |(a, b): (f64, f64)| {
            let window = match side.fixed {
                ChartAxis::U => UvWindow::new(at, at, a, b),
                ChartAxis::V => UvWindow::new(a, b, at, at),
            };
            certified_metres(ChartPhi(form).metres_of(boxes, window, reader.over((a, b))))
        };
        let walked = bisect_within([along], &mut budget, |(a, b)| {
            let whole = match metres((a, b)) {
                Ok(whole) => whole,
                Err(refused) => return Step::Stop(Err(refused)),
            };
            if steers_past(whole, band) {
                kept.push(whole);
                return Step::Settled;
            }
            let m = geom::mid_param(a, b);
            if m <= a || m >= b {
                return Step::Stop(Ok(whole));
            }
            match metres((m, m)) {
                Ok(middle) if steers_past(middle, band) => Step::Halve([(a, m), (m, b)]),
                middle => Step::Stop(middle),
            }
        });
        match walked {
            Ok(None) => {}
            Ok(Some(near)) => return near.map(|near| vec![near]),
            Err(Exhausted) => {
                return Err(SsiError::CellBudget {
                    budget: SSI_MAX_CELLS,
                });
            }
        }
    }
    Ok(kept)
}

/// Whether a reading is past the band, as the cut of a side asks it
/// ([`stretches`]), off the log (ledger row F58,
/// `docs/predicate-dimension-audit.md`): it only chooses where a side is
/// cut. Every reading the cut ends on is decided again on the log
/// ([`past_the_band`]).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F58): it chooses where a side is cut, and every reading the cut ends on is decided on the log"
)]
fn steers_past(metres: Interval, band: Band) -> bool {
    matches!(
        check_unlogged(CellRead::Excluded, metres, band, "F58"),
        Ok(Sign::Positive | Sign::Negative)
    )
}
