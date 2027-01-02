//! How far the rows a chart window reads may sit off their carriers:
//! the one number the window's fold is handed, and the doors it is made
//! by. A module of its own so that the cover's code has those doors and
//! no other way to make one.

use geom_core::{BandWidth, Certifies, Real};

/// **How far the rows a window reads may sit off their carriers**, in
/// metres: the allowance the periodic chart window's fold widens by
/// (`cover::PeriodicChartWindow`, "the slack").
///
/// What a row's certificate measured is read only by code that
/// certifies, so the number has two doors and the scalar's bound says
/// which a caller can reach: at every scalar, the width the rows' check
/// decided their envelopes within; at a scalar that certifies, an
/// envelope the caller read off the rows.
///
/// Not `geom_core::predicate::Allowance`, the `f64` term of a margin
/// built from a bound, which a decision reads. This one is a distance a
/// construction widens a region by, and nothing is decided against it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RowAllowance<T>(T);

impl<T: Real> RowAllowance<T> {
    /// The width the rows' check 4 decided each envelope within: the
    /// zero width of the band they were certified on. That `width` is
    /// that band's is the caller's to hold
    /// (`work/scalar/the-band-a-face-cover-is-handed-is-the-rows-band-by-convention-only.md`).
    pub(crate) fn decided_within(width: BandWidth) -> Self {
        Self(width.at())
    }

    /// None: the face where its stored rows put it, and no strip beside
    /// it. Only the cover's own code can ask for a window so narrow, since
    /// one holds no point of the face that a row sits off its carrier by.
    pub(super) fn as_stored() -> Self {
        Self(T::zero())
    }

    /// The allowance, in metres.
    pub(super) fn metres(self) -> T {
        self.0
    }

    /// No allowance: the rows' hull as it stands, where the edges' images
    /// are and no superset of the face. A reader takes the widened window
    /// beside it for that.
    pub(crate) fn none() -> Self {
        Self(T::zero())
    }
}

impl<T: Certifies> RowAllowance<T> {
    /// An envelope read off the rows by the caller: at least the
    /// largest the window's rows hold. It bounds how far a row sits off
    /// its carrier outright at `Interval`, and to rounding at `f64`,
    /// where a window widened by it holds its face to the rounding of
    /// its parameters, as the admission floor allows for. It is a
    /// bound, an `f64`, and enters `T` here because the window is
    /// widened at `T`; it is reached only where the scalar certifies,
    /// so by type no dual holds one.
    pub(crate) fn measured(envelope: f64) -> Self {
        // from_computed: owed(a-measured-chart-window-is-widened-at-t-by-an-f64-bound) — measured: a
        //   bound that widens a window's ends, which are held at T
        Self(T::from_computed(envelope))
    }
}
