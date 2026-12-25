//! **An edge's carrier: one statement of a curve, and how it is read**
//! ([`StatedCurve`]).
//!
//! Two edges that are pieces of one curve are so by how they were made:
//! an edge split in two, two chords of one section. That is known where
//! they are made, at every scalar alike, and comparing the numbers
//! afterwards finds it again only at a scalar whose equal numbers are
//! equal values: over a box, two equal enclosures say nothing. So the
//! fact is stored. The curve is stated once, behind one [`Arc`], and
//! every carrier made from it holds that statement.
//!
//! **A carrier is a statement and a reading of it**: the curve along or
//! back, and an ellipse from either end of its seam's axis. The curve a
//! reader sees is derived from the two in one place ([`StatedCurve::read`]),
//! so a carrier whose curve disagrees with its statement cannot be
//! written. Sharing is by construction alone: [`StatedCurve::new`] states a
//! curve of its own, and [`Clone`], [`StatedCurve::reversed`] and
//! [`StatedCurve::half_turned`] are the ways to a second carrier of one
//! statement. Two carriers of equal numbers that were stated apart are
//! two statements ([`StatedCurve::param_of`] answers `None`).
//!
//! **Where the fact ends, it ends at every scalar.** Whether two carriers
//! hold one statement is asked of the statement's address, so no value
//! enters it, and each door that makes a carrier from a carrier either
//! keeps the statement or states a new curve by its code, whatever the
//! scalar:
//!
//! - a copy, a restatement, a split, a change of surface keys, a graft and
//!   a chart's mirror clone the carrier: kept;
//! - a map of a whole body (an isometry, a copy-out at the base scalar)
//!   states a new curve, one for each statement of its source
//!   ([`Restated`]): two pieces of one curve map to two pieces of its
//!   image;
//! - a map of one edge apart from its body (its spec at another scalar)
//!   states a curve of its own: lost;
//! - anything that builds a [`Curve3`] and hands it over (a construction, a
//!   file's reader) states it: lost, or never had.
//!
//! A body over a box is made by the constructions that made its witness,
//! and is lifted from no other body, so the two pass the same doors.

use std::sync::Arc;

use geom::Curve3;
use geom_core::Real;

/// An edge's carrier ([module docs](self)): read as the [`Curve3`] it is.
#[derive(Clone)]
pub struct StatedCurve<T: Real> {
    /// The one statement every carrier made from this one shares.
    statement: Arc<Curve3<T>>,
    /// How this carrier reads it.
    reading: Reading,
    /// The curve so read, derived from the two above; `None` where that is
    /// the statement itself.
    derived: Option<Arc<Curve3<T>>>,
}

/// How a carrier reads its statement: the ellipse half turned first, then
/// the curve run back.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Reading {
    /// An ellipse seamed at the far end of its seam's axis
    /// ([`Curve3::half_turned`]): the point at `t` is the statement's at
    /// `t + π`.
    half: bool,
    /// The curve run back ([`Curve3::reversed`]): the point at `t` is the
    /// forward reading's at `−t`.
    back: bool,
}

impl<T: Real> StatedCurve<T> {
    /// A carrier that states `curve` itself: one statement with no carrier
    /// but this one and those made from it.
    #[must_use]
    pub fn new(curve: Curve3<T>) -> Self {
        Self::read(Arc::new(curve), Reading::default())
    }

    /// `statement` read as `reading` says: the one derivation of a
    /// carrier's curve.
    fn read(statement: Arc<Curve3<T>>, reading: Reading) -> Self {
        let turned = reading.half.then(|| {
            statement.half_turned().unwrap_or_else(|| {
                unreachable!("only an ellipse is read half turned (`StatedCurve::half_turned`)")
            })
        });
        let derived = if reading.back {
            Some(turned.as_ref().unwrap_or(&*statement).reversed())
        } else {
            turned
        };
        Self {
            statement,
            reading,
            derived: derived.map(Arc::new),
        }
    }

    /// The curve.
    #[must_use]
    pub fn curve(&self) -> &Curve3<T> {
        self.derived.as_ref().unwrap_or(&self.statement)
    }

    /// The same statement run back ([`Curve3::reversed`]).
    #[must_use]
    pub fn reversed(&self) -> Self {
        let Reading { half, back } = self.reading;
        Self::read(self.statement.clone(), Reading { half, back: !back })
    }

    /// The same statement with its seam at the other end of its axis
    /// ([`Curve3::half_turned`]); `None` for every kind but an ellipse.
    #[must_use]
    pub fn half_turned(&self) -> Option<Self> {
        self.statement.as_ellipse()?;
        // Taken before the run back or after it, a half turn lands a whole
        // turn apart: one point.
        let Reading { half, back } = self.reading;
        Some(Self::read(
            self.statement.clone(),
            Reading { half: !half, back },
        ))
    }

    /// Whether the two carriers read one statement.
    #[must_use]
    pub fn states_as(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.statement, &other.statement)
    }

    /// **`other`'s parameter `t` as this carrier names the point**, where
    /// the two read one statement, and `None` where they do not, whatever
    /// their numbers. On an ellipse the two read from opposite ends of its
    /// axis the answer is one of the point's parameters, whole turns apart;
    /// on every other pair it is `t` or `−t`, exactly.
    #[must_use]
    pub fn param_of(&self, other: &Self, t: T) -> Option<T> {
        if !self.states_as(other) {
            return None;
        }
        let run = |back: bool, t: T| if back { -t } else { t };
        let forward = run(other.reading.back, t);
        let named = if self.reading.half == other.reading.half {
            forward
        } else {
            forward + T::pi()
        };
        Some(run(self.reading.back, named))
    }
}

impl<T: Real> From<Curve3<T>> for StatedCurve<T> {
    fn from(curve: Curve3<T>) -> Self {
        Self::new(curve)
    }
}

impl<T: Real> core::ops::Deref for StatedCurve<T> {
    type Target = Curve3<T>;
    fn deref(&self) -> &Curve3<T> {
        self.curve()
    }
}

/// The curve alone: which carriers share it is no part of what one is.
impl<T: Real> core::fmt::Debug for StatedCurve<T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.curve().fmt(f)
    }
}

/// One carrier at another scalar, on a statement of its own ([module
/// docs](self)); a map of a whole body keeps the sharing by [`Restated`].
impl<T: Real> geom_core::scalar_map::MapScalar<T> for StatedCurve<T> {
    type At<U: Real> = StatedCurve<U>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, walk: &W) -> StatedCurve<W::To> {
        StatedCurve::new(self.curve().walked(walk))
    }
}

/// **The images of a body's carriers under one map**, one for each
/// statement, so that two pieces of one curve map to two pieces of its
/// image. `X` is what the map answers beside the curve.
pub struct Restated<T: Real, U: Real, X = ()> {
    /// Each source statement and its image. The source is held, so its
    /// address names it for as long as the map runs.
    images: std::collections::HashMap<usize, (Arc<Curve3<T>>, Arc<Curve3<U>>, X)>,
}

impl<T: Real, U: Real, X> Default for Restated<T, U, X> {
    fn default() -> Self {
        Self {
            images: std::collections::HashMap::new(),
        }
    }
}

impl<T: Real, U: Real, X: Copy> Restated<T, U, X> {
    /// `carrier`'s image: its statement's, mapped by `map` the first time it
    /// is met, read as `carrier` reads it.
    ///
    /// # Errors
    ///
    /// `map`'s.
    pub fn image<E>(
        &mut self,
        carrier: &StatedCurve<T>,
        map: impl FnOnce(&Curve3<T>) -> Result<(Curve3<U>, X), E>,
    ) -> Result<(StatedCurve<U>, X), E> {
        use std::collections::hash_map::Entry;
        let statement = &carrier.statement;
        let (_, image, beside) = match self.images.entry(Arc::as_ptr(statement) as usize) {
            Entry::Occupied(held) => held.into_mut(),
            Entry::Vacant(free) => {
                let (image, beside) = map(statement)?;
                free.insert((statement.clone(), Arc::new(image), beside))
            }
        };
        Ok((StatedCurve::read(image.clone(), carrier.reading), *beside))
    }
}
