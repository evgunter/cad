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
//! length ([`none_undecided`]).

use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::k_stats::check_unlogged;
use geom_core::{Band, Interval, Sign};

use super::sweep::{EXCLUDED, certified_metres, in_band};
use crate::intersect::SectionError;
use crate::ssi::boundary::{ChartEnd, ChartSide, SIDES};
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

/// **No side the boundary pass left `undecided` lies in the band**
/// ([`crate::ssi::boundary::BoundaryPass::undecided`]), whatever else the
/// section holds: such a side's whole length is in the band, so an answer
/// that listed the section's other components and said nothing of it would
/// decide what the band does not.
///
/// # Errors
///
/// [`past_the_band`]'s, on those sides alone.
pub(super) fn none_undecided(
    undecided: &[ChartSide],
    boxes: &NurbsBoxes<'_, f64>,
    form: &ImplicitForm,
    band: Band,
) -> Result<(), SectionError> {
    these_past_the_band(undecided, boxes, form, band)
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
        check_unlogged(EXCLUDED, metres, band, "F58"),
        Ok(Sign::Positive | Sign::Negative)
    )
}
