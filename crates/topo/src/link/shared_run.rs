//! **How far two sheets of a gathered cone run together**, and a parity
//! arc's end read there ([`ArcEnd`]).

use super::{Cone, Dir, Sector};
use geom_brep::{LeverBounds, Spread};
use geom_core::{Decide, structure_ascends, structure_nonzero};

/// **A parity arc's far end, and the point on its ray where its side of the
/// sheet the arc may cross is read** ([`Cone::crossing`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct ArcEnd<R> {
    /// Where the arc is drawn to.
    pub(super) drawn_to: R,
    /// Where its side is read: no farther out than `drawn_to`.
    pub(super) read_at: R,
    /// Whether the sheets are known to run as far as `read_at`: a side read
    /// where they are not known to is theirs only where it reads zero, which it
    /// then does at every lesser length too.
    pub(super) runs: bool,
}

impl<R: Copy> ArcEnd<R> {
    /// An end read where the arc is drawn to.
    pub(super) fn at(w: R) -> Self {
        Self {
            drawn_to: w,
            read_at: w,
            runs: true,
        }
    }
}

impl<T: Decide> Cone<T, Dir<T>> {
    /// **A reference `w` on sheet `on` as the end of an arc that may cross
    /// sheet `s`**, its side of `s` read as far out as both sheets run along
    /// `w` ([`Sector::runs_along`]). Two sheets a corner ties lie within the
    /// band of each other as far as both run. Farther out, where neither is,
    /// their planes part past it, and the side there would tell of a wedge of
    /// material, or of a gap, that no solid holds.
    ///
    /// **The side is decided at both bounds of that length, and so at every
    /// length between.** The sheet is read as its plane at the point, a curved
    /// face's tangent plane, and a direction's distance off a plane is linear
    /// in how far out it is read.
    ///
    /// Where neither sheet is known to run any length along `w`, the side is read
    /// at the arc's own end, and the end says so ([`ArcEnd::runs`]): a side other
    /// than zero there could be a tie's, told as a wedge. `w` is drawn on `on`, so
    /// where all of that sheet's runs are known every value's is, wherever a box
    /// spreads `w` to.
    pub(super) fn end_on_sheets(
        w: Dir<T>,
        on: &Sector<T, Dir<T>>,
        s: &Sector<T, Dir<T>>,
    ) -> ArcEnd<Dir<T>> {
        ArcEnd {
            drawn_to: w,
            read_at: w.at_extent(s.runs_along(w, on.runs_along(w, w.arm()))),
            runs: on.runs_all_known(w) || on.runs_throughout(w) || s.runs_throughout(w),
        }
    }
}

impl<T: Decide> Sector<T, Dir<T>> {
    /// **`length`, or how far this sheet runs along `w` where that is
    /// less**: the far side, along `w`, of the wedge that holds `w` seen
    /// square to the sheet, the chord between its two rays' far points. If
    /// both of those lie within the band of another plane, so does the whole
    /// chord. Each ray's run is its face's ([`Dir::run_at`]); a wedge with
    /// one that is not known bounds nothing, nor does a sheet that does not
    /// hold `w`.
    ///
    /// Over a box this is an enclosure, by value and not decided: a wedge
    /// that holds `w` for some values alone bounds the length from below and
    /// not from above, so each value's own length lies between the two.
    pub(super) fn runs_along(&self, w: Dir<T>, length: LeverBounds<T>) -> LeverBounds<T> {
        self.known_runs(w)
            .fold(length, |held, (spread, holds)| spread.within(held, holds))
    }

    /// Whether how far the sheet runs along each of its rays is known, and so along
    /// a reference drawn on it, at every value: **by argument, and not checked**. A
    /// reference is a weighted sum of a wedge's two rays, or the ray that cuts the
    /// sheet, and lies on the sheet at each member of a box, though over the box its
    /// place in the wedge spreads past the wedge's rays. The sheet must be the one
    /// that `w` is drawn on.
    fn runs_all_known(&self, w: Dir<T>) -> bool {
        let known = |r: Dir<T>| r.run_at(w).is_some();
        !self.wedges.is_empty() && self.wedges.iter().all(|&(a, b)| known(a) && known(b))
    }

    /// **Whether every value's `w` lies in a wedge of this sheet whose rays' runs
    /// are known**: strictly inside one, or about the ray that two of them share,
    /// left of the first's other ray and right of the second's. Consecutive wedges
    /// share a ray by the sector's record ([`Sector::wedges`]), and both have to
    /// turn one way round it, so that no value falls between them; two rays that are
    /// merely near are not one. A wedge that holds `w` for some values alone says
    /// nothing for the rest, whose run may not be known at all.
    pub(super) fn runs_throughout(&self, w: Dir<T>) -> bool {
        if self.known_runs(w).any(|(_, holds)| holds) {
            return true;
        }
        let (zero, m) = (T::zero(), self.outward);
        let known = |r: Dir<T>| r.run_at(w).is_some();
        let turns = |a: Dir<T>, b: Dir<T>| {
            structure_ascends(zero, a.unit().get().cross(b.unit().get()).dot(m))
        };
        self.wedges
            .iter()
            .zip(self.wedges.iter().skip(1))
            .any(|(first, second)| {
                let rays = [first.0, first.1, second.1];
                let gap = first.1.unit().get() - second.0.unit().get();
                rays.into_iter().all(known)
                    && !structure_nonzero(gap.norm_squared())
                    && turns(first.0, first.1)
                    && turns(second.0, second.1)
                    && turns(first.0, w)
                    && turns(w, second.1)
            })
    }

    /// The far side along `w` of each wedge that may hold it, where both its rays'
    /// runs are known, and whether it holds `w` for every value.
    fn known_runs(&self, w: Dir<T>) -> impl Iterator<Item = (Spread<T>, bool)> + '_ {
        let (zero, m) = (T::zero(), self.outward);
        self.wedges.iter().filter_map(move |&(a, b)| {
            let (run_a, run_b) = (a.run_at(w)?, b.run_at(w)?);
            let (a, b, w) = (a.unit().get(), b.unit().get(), w.unit().get());
            let turn = a.cross(b).dot(m);
            let (on_a, on_b) = (w.cross(b).dot(m) / turn, a.cross(w).dot(m) / turn);
            if structure_ascends(on_a, zero) || structure_ascends(on_b, zero) {
                return None;
            }
            let spread = Spread::of_reach(run_a)
                .weighted(on_a)
                .plus(Spread::of_reach(run_b).weighted(on_b));
            let holds = structure_ascends(zero, on_a) && structure_ascends(zero, on_b);
            Some((spread, holds))
        })
    }
}
