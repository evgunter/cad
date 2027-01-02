//! **A row that keeps what it reads**
//! ([`HeldRow`]).

use std::collections::HashMap;
use std::hash::{Hash as _, Hasher as _};
use std::sync::{Mutex, PoisonError};

use geom_core::Interval;
use geom_core::work::{Content, Held, fresh_id};

use super::{ChartWindow, Pcurve};

/// **A row, holding what it reads**: each range's box and its rate's, taken
/// when first asked and kept for as long as this value lives. A net's box
/// restricts the net to the range, and one question asks the same ranges again
/// and again: every cell near an edge asks the pieces of its span, cells side
/// by side halve those at the same places, and one cell is read against many
/// partners.
///
/// **A held reading is the fresh one**: it is found by its range's exact bits,
/// and is a function of those and of the row, which does not change once built.
/// So a reading that there was no room for ([`ROOM`]) is taken again to the
/// same bits.
pub struct HeldRow {
    row: Pcurve<Interval>,
    span: (f64, f64),
    boxes: Readings<ChartWindow<Interval>>,
    rates: Readings<Option<ChartWindow<Interval>>>,
}

/// **How many readings of a kind one row holds**: a table that has no room is
/// cleared and filled again, so the readings near the cells asked now are the
/// ones held. It is what a map of 2^14 slots holds before it doubles, about
/// 2 MB.
///
/// It bounds one row, and a question holds a row for each face an edge is on,
/// so it is no bound on the question
/// (`work/embedwalk/what-a-question-holds-of-its-splines-has-no-bound-of-its-own.md`).
/// A ball less four thin rods and one less ten, sixteen and forty fitted
/// edges, hold some 2,800 readings an edge at once at the most.
// work-bound: unspendable — no loop: the size of a memo, past which a reading is taken again
pub(super) const ROOM: usize = 7 << 11;

/// Readings of one kind, by their range's exact bits. `geom`'s
/// `memo::Table` is the same with no room, and [`crate::memo::Memo`] with a
/// room and for one thread.
///
/// A question is charged once for a range however often there was no room for
/// it: a reading is known by the row that holds it, its kind and its range.
struct Readings<V> {
    /// This table's own identity.
    of: u128,
    held: Mutex<HashMap<[u64; 2], Held<V>>>,
}

impl<V: Copy> Readings<V> {
    fn new() -> Self {
        Self {
            of: fresh_id(),
            held: Mutex::default(),
        }
    }

    /// The reading over `t`, `read` where none is held. The lock is not held
    /// while `read` runs, so two threads that ask at once may each take it.
    fn over(&self, t: (f64, f64), read: impl FnOnce() -> V) -> V {
        let table = || self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let key = [t.0.to_bits(), t.1.to_bits()];
        let held = table().get(&key).map(|held| *held.read());
        held.unwrap_or_else(|| {
            let content = |to: &mut Content| {
                to.write_u128(self.of);
                key.hash(to);
            };
            let held = Held::of("a row's reading", content, read);
            let value = *held.read();
            let mut table = table();
            if table.len() >= ROOM {
                table.clear();
            }
            table.insert(key, held);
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
