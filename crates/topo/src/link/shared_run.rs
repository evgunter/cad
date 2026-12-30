//! **How far two sheets of a gathered cone run together**, and a parity
//! arc's end read there ([`ArcEnd`]).

use super::{Cone, Dir, Sector};
use geom_brep::{LeverBounds, Spread};
use geom_core::{Decide, structure_ascends};

/// **A parity arc's far end, and the point on its ray where its side of the
/// sheet the arc may cross is read** ([`Cone::crossing`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct ArcEnd<R> {
    /// Where the arc is drawn to.
    pub(super) drawn_to: R,
    /// Where its side is read: no farther out than `drawn_to`.
    pub(super) read_at: R,
    /// Whether every member of a box has `read_at` where the box has it
    /// ([`Sector::runs_along`]).
    pub(super) for_all: bool,
}

impl<R: Copy> ArcEnd<R> {
    /// An end read where the arc is drawn to.
    pub(super) fn at(w: R) -> Self {
        Self {
            drawn_to: w,
            read_at: w,
            for_all: true,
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
    /// Where neither face's own run is known, the side is read at the arc's
    /// end, over a length the sheets may not have. *Not yet*: a tie there can
    /// still be read as a wedge
    /// (`work/attempts/a-tie-is-read-past-the-sheets-where-neither-faces-run-is-known.md`).
    pub(super) fn end_on_sheets(
        w: Dir<T>,
        on: &Sector<T, Dir<T>>,
        s: &Sector<T, Dir<T>>,
    ) -> ArcEnd<Dir<T>> {
        let (run, on_it) = on.runs_along(w, w.arm());
        let (run, on_both) = s.runs_along(w, run);
        ArcEnd {
            drawn_to: w,
            read_at: w.at_extent(run),
            for_all: geom_core::one_member::<T>() || (on_it && on_both),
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
    /// not from above, so each value's own length lies between the two. The
    /// `bool` is whether no wedge did, and each bound is an enclosure of every
    /// value's own.
    pub(super) fn runs_along(&self, w: Dir<T>, length: LeverBounds<T>) -> (LeverBounds<T>, bool) {
        let (zero, m) = (T::zero(), self.outward);
        self.wedges
            .iter()
            .fold((length, true), |(held, for_all), &(a, b)| {
                let (Some(run_a), Some(run_b)) = (a.run_at(w), b.run_at(w)) else {
                    return (held, for_all);
                };
                let (a, b, w) = (a.unit().get(), b.unit().get(), w.unit().get());
                let turn = a.cross(b).dot(m);
                let (on_a, on_b) = (w.cross(b).dot(m) / turn, a.cross(w).dot(m) / turn);
                if structure_ascends(on_a, zero) || structure_ascends(on_b, zero) {
                    return (held, for_all);
                }
                let spread = Spread::of_reach(run_a)
                    .weighted(on_a)
                    .plus(Spread::of_reach(run_b).weighted(on_b));
                let holds = structure_ascends(zero, on_a) && structure_ascends(zero, on_b);
                (spread.within(held, holds), for_all && holds)
            })
    }
}
