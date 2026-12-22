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
//! before it says the surfaces are apart.

use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::k_stats::{check_unlogged, decide_nonzero};
use geom_core::{Band, Interval, Margin, Sign};

use crate::intersect::SectionError;
use crate::ssi::boundary::{ChartEnd, SIDES};
use crate::ssi::enclose::{NurbsBoxes, UvWindow, refused_box};
use crate::ssi::exhaust::{SIDE_ENCLOSURE_REFUSED, SSI_MAX_CELLS};
use crate::ssi::one_arc::side_readers;
use crate::ssi::residual::ImplicitForm;
use crate::ssi::{ChartAxis, SsiError};

/// The name a side's distance from the partner is decided under.
const SIDE: &str = "spline_side_excluded";

/// **How near a wall's sides come to its partner** ([`Sides::of`]).
pub(super) enum Sides {
    /// Every side is decided past the band along its whole length.
    Clear,
    /// A point of a side is not: its distance in metres, signed.
    Near(Interval),
}

impl Sides {
    /// **The wall's four sides read against the partner's `form` at
    /// `band`.** `φ` over a stretch of a side is read on the row's
    /// composite with the form (`ssi::section::SectionReader`, the pass's
    /// arithmetic), a floor in metres on the distance over the wall's box
    /// there. A stretch decided past the band is settled; one that is not
    /// is asked at its middle point, whose reading within the band is the
    /// answer, and halved otherwise. So a side is near on a point of the
    /// wall, never on a wide stretch's hull.
    ///
    /// # Errors
    ///
    /// [`SsiError::UnsupportedCertificate`] where a side's composite does
    /// not certify, and [`SsiError::CellBudget`] past [`SSI_MAX_CELLS`]
    /// stretches.
    pub(super) fn of(
        boxes: &NurbsBoxes<'_, f64>,
        form: &ImplicitForm,
        band: Band,
    ) -> Result<Self, SsiError> {
        let wall = boxes.surface();
        let (ud, vd) = (wall.knot_values_u().domain(), wall.knot_values_v().domain());
        let mut budget = Budget::new(SSI_MAX_CELLS);
        for (side, reader) in SIDES.into_iter().zip(side_readers(boxes, form)) {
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
                let q = form.framed(window.map_or_else(refused_box, |w| boxes.rect_box(w)));
                form.floor_metres(reader.over((a, b)), q)
            };
            let walked = bisect_within([along], &mut budget, |(a, b)| {
                let whole = metres((a, b));
                if past(whole, band) {
                    return Step::Settled;
                }
                let m = geom::mid_param(a, b);
                if m <= a || m >= b {
                    return Step::Stop(whole);
                }
                let middle = metres((m, m));
                if past(middle, band) {
                    Step::Halve([(a, m), (m, b)])
                } else {
                    Step::Stop(middle)
                }
            });
            match walked {
                Ok(None) => {}
                Ok(Some(near)) => return Ok(Self::Near(near)),
                Err(Exhausted) => {
                    return Err(SsiError::CellBudget {
                        budget: SSI_MAX_CELLS,
                    });
                }
            }
        }
        Ok(Self::Clear)
    }

    /// **The sides hold the certified empty**, or the near point's
    /// decision refuses it: the one reading of the sides the log keeps.
    ///
    /// # Errors
    ///
    /// [`SectionError::Escalated`] at a point within the band, decided Zero
    /// or in band.
    pub(super) fn decide_empty(&self, band: Band) -> Result<(), SectionError> {
        match *self {
            Self::Clear => Ok(()),
            Self::Near(metres) => decide_nonzero(SIDE, Margin::of(metres), band)
                .map(|_| ())
                .map_err(SectionError::Escalated),
        }
    }
}

/// Whether a distance in metres is decided past the band. It steers the
/// walk ([`Sides::of`]) off the log (ledger row F58,
/// `docs/predicate-dimension-audit.md`): a stretch it leaves undecided is
/// halved, and the point the walk stops at is decided on the log
/// ([`Sides::decide_empty`]).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F58): a stretch left undecided is halved, and the point the walk stops at is decided on the log"
)]
fn past(metres: Interval, band: Band) -> bool {
    matches!(
        check_unlogged(SIDE, metres, band, "F58"),
        Ok(Sign::Positive | Sign::Negative)
    )
}
