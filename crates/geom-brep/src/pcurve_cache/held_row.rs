//! **A row that keeps what it reads**
//! ([`HeldRow`]).

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use geom_core::Interval;

use super::{ChartWindow, Pcurve};

/// **Piece `i` of the span `(t0, t1)` cut into `n`**: its two ends, the
/// span's own at either end. The one spelling of the cut, so two readers'
/// pieces are one pair of bounds, and one reading of a [`HeldRow`].
#[must_use]
#[allow(clippy::cast_precision_loss)] // a cut's count, far below 2^53
pub fn span_piece((t0, t1): (f64, f64), n: usize, i: usize) -> (f64, f64) {
    let width = t1 - t0;
    let bound = |i: usize| {
        if i == n {
            t1
        } else {
            t0 + width * (i as f64) / (n as f64)
        }
    };
    (bound(i), bound(i + 1))
}

/// **A row, holding what it reads**: each range's box and its rate's, taken
/// when first asked and kept for as long as this value lives. A net's box
/// restricts the net to the range, and one question asks the same ranges again
/// and again: every cell near an edge asks the pieces of its span, cells side
/// by side halve those at the same places, and one cell is read against many
/// partners.
///
/// A held reading is found by its range's exact bits, and a reading is a
/// function of the row and those bits, so it is the one a fresh reading gives.
/// The row does not change once built: nothing held can go stale.
///
/// What is held is bounded ([`ROOM`]).
pub struct HeldRow {
    row: Pcurve<Interval>,
    span: (f64, f64),
    boxes: Readings<ChartWindow<Interval>>,
    rates: Readings<Option<ChartWindow<Interval>>>,
}

/// **How many readings of a kind one row holds**: a table that has no room is
/// cleared and filled again, so the readings near the cells asked now are the
/// ones held. A full table takes about 4 MB.
///
/// It bounds one row, and a question holds a row for each face an edge is on,
/// so it is no bound on the question: a hundred edges' tables, all full, are
/// 1.5 GB. Bodies hold far less. A ball less ten thin rods, forty fitted
/// edges, held 110,939 readings at once at the most, 26 MB of the process.
// work-bound: cap — a reading not held is taken again, to the same bits
pub(super) const ROOM: usize = 1 << 14;

/// Readings of one kind, by their range's exact bits.
struct Readings<V>(Mutex<HashMap<[u64; 2], V>>);

impl<V: Copy> Readings<V> {
    fn new() -> Self {
        Self(Mutex::new(HashMap::new()))
    }

    /// The reading over `t`, `read` where none is held. The lock is not held
    /// while `read` runs: two threads that ask at once take it twice, to the
    /// same bits.
    fn over(&self, t: (f64, f64), read: impl FnOnce() -> V) -> V {
        let table = || self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let key = [t.0.to_bits(), t.1.to_bits()];
        let held = table().get(&key).copied();
        held.unwrap_or_else(|| {
            let value = read();
            let mut table = table();
            if table.len() >= ROOM {
                table.clear();
            }
            table.insert(key, value);
            value
        })
    }
}

/// The row and its span, without what is held: what has been read yet is not
/// part of what the row is.
impl core::fmt::Debug for HeldRow {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            row,
            span,
            boxes: _,
            rates: _,
        } = self;
        f.debug_struct("HeldRow")
            .field("row", row)
            .field("span", span)
            .finish()
    }
}

impl HeldRow {
    /// `row` over `span`, holding nothing yet.
    #[must_use]
    pub fn new(row: Pcurve<Interval>, span: (f64, f64)) -> Self {
        Self {
            row,
            span,
            boxes: Readings::new(),
            rates: Readings::new(),
        }
    }

    /// The row, whose own readings ([`Pcurve::chart_box`],
    /// [`Pcurve::rate_box`]) are taken afresh each time.
    #[must_use]
    pub fn row(&self) -> &Pcurve<Interval> {
        &self.row
    }

    /// The span it was given.
    #[must_use]
    pub fn span(&self) -> (f64, f64) {
        self.span
    }

    /// [`Pcurve::chart_box`] over `[t.0, t.1]`.
    #[must_use]
    pub fn box_over(&self, t: (f64, f64)) -> ChartWindow<Interval> {
        self.boxes.over(t, || {
            self.row.chart_box(
                Interval::from_bounds(t.0, t.0),
                Interval::from_bounds(t.1, t.1),
            )
        })
    }

    /// [`Pcurve::rate_box`] over `[t.0, t.1]`, `None` where it refuses.
    #[must_use]
    pub fn rate_over(&self, t: (f64, f64)) -> Option<ChartWindow<Interval>> {
        self.rates.over(t, || {
            self.row
                .rate_box(
                    Interval::from_bounds(t.0, t.0),
                    Interval::from_bounds(t.1, t.1),
                )
                .ok()
        })
    }
}
