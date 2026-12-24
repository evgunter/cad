//! **A loft's match and the struts it gives** (`crates/sweep/README.md`,
//! "A loft's correspondence is written on the loft").
//!
//! A [`LoftMatch`] is what the author states. [`Struts`] is what the skin
//! reads: where every strut passes through every section, each section's
//! points in the order its loop is walked. One wall runs between two
//! consecutive struts, and [`Round::rim`] is what that wall has on one
//! section.

use geom_core::Real;

/// **Where a strut meets one section**, on the loop it is of, in the
/// loop's canonical numbering ([`profile::ValidatedLoop::vertices`] and
/// [`profile::ValidatedLoop::segments`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StrutEnd<T: Real> {
    /// At vertex `0`, the start of side `0`, and so on.
    Vertex(usize),
    /// Inside a side.
    Within {
        /// The side.
        side: usize,
        /// How far along it, by arc length from its start, as a part of
        /// its whole length: between 0 and 1, and at neither, where the
        /// point is a vertex.
        fraction: T,
    },
}

impl<T: Real> StrutEnd<T> {
    /// The side whose stretch leaves this point, walking the loop on.
    #[must_use]
    pub const fn leaves(&self) -> usize {
        match *self {
            Self::Vertex(v) => v,
            Self::Within { side, .. } => side,
        }
    }
}

/// **What a wall has on one section**: the stretch of the section between
/// the wall's two struts.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rim<T: Real> {
    /// Nothing but a point: both struts pass through it.
    Point(StrutEnd<T>),
    /// Part of one side, or all of it. No rim turns a corner, since every
    /// vertex lies on a strut.
    Side {
        /// The side.
        side: usize,
        /// Where the wall's first strut meets it: the vertex it starts
        /// at, or a point within it.
        from: StrutEnd<T>,
        /// Where the wall's second strut meets it: a point within it, or
        /// the vertex it ends at.
        to: StrutEnd<T>,
    },
}

/// **One section's loop, walked once round, as the struts cut it.**
///
/// Two struts through one point of the section hold one entry of
/// `points`, so that they share it is this value's to say, and no reader
/// compares two ends to find out.
#[derive(Clone, Debug, PartialEq)]
pub struct Round<T: Real> {
    /// The distinct points the struts pass through, in the order the loop
    /// is walked. Every vertex of the loop is one of them.
    points: Vec<StrutEnd<T>>,
    /// Strut `k`'s place in `points`, counted on past the loop's end and
    /// never falling, so that the last strut's place is at most one whole
    /// round past the first's. Two struts at one place share its point,
    /// and two a whole round apart have the loop between them.
    at: Vec<usize>,
}

impl<T: Real> Round<T> {
    /// The walk over `points` with strut `k` at place `at[k]`.
    ///
    /// # Panics
    ///
    /// On a kernel bug: places that fall, that run more than once round,
    /// that step over a point, or that do not start in the first round.
    pub(crate) fn new(points: Vec<StrutEnd<T>>, at: Vec<usize>) -> Self {
        let n = points.len();
        let round = |k: usize| at.get(k).copied().unwrap_or(at[0] + n);
        assert!(
            n > 0
                && !at.is_empty()
                && at[0] < n
                && (0..at.len()).all(|k| round(k) <= round(k + 1) && round(k + 1) - round(k) <= 1),
            "struts at places {at:?} do not walk {n} points once round"
        );
        Self { points, at }
    }

    /// How many struts there are, and so how many walls.
    #[must_use]
    pub fn struts(&self) -> usize {
        self.at.len()
    }

    /// The distinct points the struts pass through, in the order the loop
    /// is walked.
    #[must_use]
    pub fn points(&self) -> &[StrutEnd<T>] {
        &self.points
    }

    /// Where strut `k` meets the section.
    #[must_use]
    pub fn end(&self, k: usize) -> StrutEnd<T> {
        self.points[self.at[k] % self.points.len()]
    }

    /// What the wall from strut `k` to the next has on the section.
    #[must_use]
    pub fn rim(&self, k: usize) -> Rim<T> {
        let n = self.points.len();
        let from = self.at[k];
        let to = self.at.get(k + 1).copied().unwrap_or(self.at[0] + n);
        if from == to {
            return Rim::Point(self.points[from % n]);
        }
        Rim::Side {
            side: self.points[from % n].leaves(),
            from: self.points[from % n],
            to: self.points[to % n],
        }
    }
}

/// **A loft's struts, as its skin reads them**: for each loop, one
/// [`Round`] per section, strut `k` of every round being one strut.
/// Loops are in canonical order, the outer first.
#[derive(Clone, Debug, PartialEq)]
pub struct Struts<T: Real> {
    loops: Vec<Vec<Round<T>>>,
}

impl<T: Real> Struts<T> {
    /// The rounds `[loop][section]`.
    ///
    /// # Panics
    ///
    /// On a kernel bug: sections of one loop with different numbers of
    /// struts.
    pub(crate) fn new(loops: Vec<Vec<Round<T>>>) -> Self {
        assert!(
            loops
                .iter()
                .all(|lp| lp.iter().all(|r| r.struts() == lp[0].struts())),
            "a strut passes through every section"
        );
        Self { loops }
    }

    /// How many loops there are.
    #[must_use]
    pub fn loops(&self) -> usize {
        self.loops.len()
    }

    /// How many walls loop `l` has around it, one from each strut to the
    /// next.
    #[must_use]
    pub fn walls(&self, l: usize) -> usize {
        self.loops[l].first().map_or(0, Round::struts)
    }

    /// Loop `l` of section `section`, walked once round.
    #[must_use]
    pub fn round(&self, l: usize, section: usize) -> &Round<T> {
        &self.loops[l][section]
    }
}

#[cfg(test)]
mod tests {
    use super::{Rim, Round, StrutEnd};

    /// **A section's walk says which walls have a point for a rim there**,
    /// a loop of one point included, where one of its struts' walls has
    /// the whole loop and the others none of it.
    #[test]
    fn a_walk_tells_a_shared_point_from_a_whole_loop() {
        let v = StrutEnd::<f64>::Vertex;
        let mid = StrutEnd::Within {
            side: 1,
            fraction: 0.25,
        };
        let round = Round::new(vec![v(0), v(1), mid, v(2)], vec![0, 1, 1, 2, 3]);
        let side = |side, from, to| Rim::Side { side, from, to };
        assert_eq!(
            (0..5).map(|k| round.rim(k)).collect::<Vec<_>>(),
            [
                side(0, v(0), v(1)),
                Rim::Point(v(1)),
                side(1, v(1), mid),
                side(1, mid, v(2)),
                side(2, v(2), v(0)),
            ]
        );
        let whole = Round::new(vec![v(0)], vec![0, 0, 1]);
        assert_eq!(
            (0..3).map(|k| whole.rim(k)).collect::<Vec<_>>(),
            [Rim::Point(v(0)), side(0, v(0), v(0)), Rim::Point(v(0))]
        );
    }
}
