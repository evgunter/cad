//! **A row that keeps its readings over one span's pieces**
//! ([`HeldRow`]).

use std::sync::OnceLock;

use geom_core::Interval;

use super::{ChartWindow, Pcurve};

/// **Piece `i` of the span `(t0, t1)` cut into `n`**: its two ends, the
/// span's own at either end. The one spelling of the cut, so a reader's
/// piece and [`HeldRow`]'s are one pair of bounds.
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

/// **A row, holding what it reads over the pieces of one span**: each
/// piece's box, its middle point's and its rate's, each taken when first
/// asked and kept for as long as this value lives. A reader of many cells
/// against one edge asks the same pieces for every cell, and a net's box
/// restricts the net each time.
///
/// Any other range is read afresh, so what is held is bounded: three
/// readings a piece. A held reading is found by its range's exact bits,
/// and a reading is a function of the row and those bits, so it is the
/// one a fresh reading gives. The row does not change once built: nothing
/// held can go stale.
///
/// The cells are locks and not filled at construction, because most of a
/// body's edges are near no cell that asks, and filling costs a net's
/// restriction three times a piece.
pub struct HeldRow {
    row: Pcurve<Interval>,
    span: (f64, f64),
    pieces: usize,
    held: OnceLock<Box<[Piece]>>,
}

/// The row and its cut, without what is held: which pieces have been read
/// yet is not part of what the row is.
impl core::fmt::Debug for HeldRow {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            row,
            span,
            pieces,
            held: _,
        } = self;
        f.debug_struct("HeldRow")
            .field("row", row)
            .field("span", span)
            .field("pieces", pieces)
            .finish()
    }
}

#[derive(Default)]
struct Piece {
    whole: OnceLock<ChartWindow<Interval>>,
    middle: OnceLock<ChartWindow<Interval>>,
    rate: OnceLock<Option<ChartWindow<Interval>>>,
}

impl HeldRow {
    /// `row`, holding its readings over `span` cut into `pieces`.
    #[must_use]
    pub fn new(row: Pcurve<Interval>, span: (f64, f64), pieces: usize) -> Self {
        Self {
            row,
            span,
            pieces,
            held: OnceLock::new(),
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

    /// The piece whose bounds are `t`'s bits, or, `middle`, whose middle
    /// is the point `t`.
    fn piece(&self, t: (f64, f64), middle: bool) -> Option<&Piece> {
        static OFF: OnceLock<bool> = OnceLock::new();
        if *OFF
            .get_or_init(|| std::env::var_os("RW_FRESH").is_some_and(|v| v == "1" || v == "rows"))
        {
            return None;
        }
        let (t0, t1) = self.span;
        #[allow(clippy::cast_precision_loss)]
        let place = (t.0 - t0) / (t1 - t0) * self.pieces as f64;
        // NaN and a place before the span read no piece.
        if !(place >= -1.0 && place <= self.pieces as f64) {
            return None;
        }
        // The place rounds, so its neighbours are asked too.
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let near = place.max(0.0) as usize;
        let same = |i: usize| {
            let (a, b) = span_piece(self.span, self.pieces, i);
            let (a, b) = if middle {
                let m = geom::mid_param(a, b);
                (m, m)
            } else {
                (a, b)
            };
            a.to_bits() == t.0.to_bits() && b.to_bits() == t.1.to_bits()
        };
        let i = (near.saturating_sub(1)..=near + 1).find(|&i| i < self.pieces && same(i))?;
        self.held
            .get_or_init(|| (0..self.pieces).map(|_| Piece::default()).collect())
            .get(i)
    }

    /// [`Pcurve::chart_box`] over `[t.0, t.1]`.
    #[must_use]
    pub fn box_over(&self, t: (f64, f64)) -> ChartWindow<Interval> {
        let read = || {
            self.row.chart_box(
                Interval::from_bounds(t.0, t.0),
                Interval::from_bounds(t.1, t.1),
            )
        };
        if let Some(piece) = self.piece(t, false) {
            return *piece.whole.get_or_init(read);
        }
        match self.piece(t, true) {
            Some(piece) => *piece.middle.get_or_init(read),
            None => read(),
        }
    }

    /// [`Pcurve::rate_box`] over `[t.0, t.1]`, `None` where it refuses.
    #[must_use]
    pub fn rate_over(&self, t: (f64, f64)) -> Option<ChartWindow<Interval>> {
        let read = || {
            self.row
                .rate_box(
                    Interval::from_bounds(t.0, t.0),
                    Interval::from_bounds(t.1, t.1),
                )
                .ok()
        };
        match self.piece(t, false) {
            Some(piece) => *piece.rate.get_or_init(read),
            None => read(),
        }
    }
}
