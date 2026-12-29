//! **Two spline walls held apart in their own frames.**
//!
//! Walls that stand apart along any one direction are apart, so the frame
//! that they are read in can make a search slower and never wrong. A box
//! on the world's axes is as thick as the wall under it is wide once the
//! wall is turned off them, and two walls that are clear of one another by
//! a little are then told apart only where both are cut to that size: what
//! a search finds in its budget would turn on how the pair is placed.
//! `[tolerance.residuals]` asks that a rigid motion moves an answer by
//! rounding alone.
//!
//! So the two walls are read along the first wall's own normal and
//! tangent, and then along the second's, each taken at a station of its
//! chart near the window that is read ([`NurbsBoxes::own_seat`]). A
//! wall that bends stands clear along its partner's normal where its own
//! shows nothing, so each wall's frame is asked. The world's axes are read
//! for a wall that is a line's width alone, which has no normal, and where
//! a search would else refuse, on a piece it cuts no further
//! ([`OwnFrames::apart_in_the_world`]). No
//! direction is read that both walls make together, such as the line that
//! their two normals share, which vanishes where the walls are nearly
//! parallel.

use std::cell::RefCell;
use std::rc::Rc;

use geom_core::{Bounds as _, CertifiedBounds, Interval};

use super::enclose::{Box3, NurbsBoxes, UvWindow};

/// The two walls written in one frame.
type Framed<'a, T> = [NurbsBoxes<'a, T>; 2];

/// Whose own frame it is, of the two walls, and at which of its stations.
type FrameOf = (usize, (u32, u32));

/// What the frames kept for a pair may hold, in span cells of the walls
/// written in them ([`Kept`]): a cell holds up to some twenty kilobytes once
/// it has been read, so this is some eighty megabytes. Walls of a few spans
/// keep every frame they are read in. A pair of finer ones finds a frame
/// again that it let go, which costs time alone.
// work-bound: unspendable — no loop: what is kept, and only the time to find it again turns on it
const KEPT_CELLS: usize = 4096;

/// **What was last read, by a key**, the last first, and no more of it than
/// is asked for.
pub(crate) struct Kept<K, X>(RefCell<Vec<(K, Rc<X>)>>);

impl<K, X> Default for Kept<K, X> {
    fn default() -> Self {
        Self(RefCell::default())
    }
}

impl<K: PartialEq, X> Kept<K, X> {
    /// What `key` names, made by `make` where it is not kept, with at most
    /// `most` kept, and always this one.
    pub(crate) fn get(&self, key: K, most: usize, make: impl FnOnce() -> X) -> Rc<X> {
        let mut kept = self.0.borrow_mut();
        let found = match kept.iter().position(|(k, _)| *k == key) {
            Some(at) => kept.remove(at).1,
            None => {
                kept.truncate(most.saturating_sub(1));
                Rc::new(make())
            }
        };
        kept.insert(0, (key, Rc::clone(&found)));
        found
    }
}

/// **Two walls, with the frames they were last read in** (module docs).
pub(crate) struct OwnFrames<'a, T: CertifiedBounds> {
    /// The walls in the world's frame.
    walls: [NurbsBoxes<'a, T>; 2],
    /// Both walls in the frames of each.
    framed: Kept<FrameOf, Framed<'a, T>>,
    /// How many frames are kept: what [`KEPT_CELLS`] holds, and one of each
    /// wall whatever their size.
    most: usize,
}

impl<'a, T: CertifiedBounds> OwnFrames<'a, T> {
    /// The two walls, nothing read yet.
    pub(crate) fn of(walls: [NurbsBoxes<'a, T>; 2]) -> Self {
        let cells: usize = walls.iter().map(NurbsBoxes::span_cells).sum();
        Self {
            most: (KEPT_CELLS / cells.max(1)).max(2),
            walls,
            framed: Kept::default(),
        }
    }

    /// Wall `i` in the world's frame.
    pub(crate) fn world(&self, i: usize) -> &NurbsBoxes<'a, T> {
        &self.walls[i]
    }

    /// Both walls in wall `i`'s own frame about its window `w`.
    fn about(&self, i: usize, w: UvWindow) -> Rc<Framed<'a, T>> {
        let station = self.walls[i].own_station(w);
        self.framed.get((i, station), self.most, || {
            let seat = self.walls[i].own_seat(station);
            self.walls.each_ref().map(|wall| wall.in_seat(seat))
        })
    }

    /// **Whether the walls stand more than `past` apart over their windows
    /// `w`**, along an axis of one's own frame. `None` where that is not
    /// shown and a box was refused, so that nothing is known.
    pub(crate) fn apart(&self, w: [UvWindow; 2], past: f64) -> Option<bool> {
        let mut read = true;
        for i in 0..2 {
            let framed = self.about(i, w[i]);
            let reads = [0, 1].map(|k| framed[k].framed_read(w[k]));
            if clear(reads.each_ref().map(|r| r.first()), past) {
                return Some(true);
            }
            let met = reads.each_ref().map(|r| r.met());
            if clear(met, past) {
                return Some(true);
            }
            read &= met.iter().all(|b| b.is_certified());
        }
        read.then_some(false)
    }

    /// **Whether the walls stand more than `past` apart over `w` along the
    /// world's axes**: asked of a piece that [`Self::apart`] does not clear
    /// and that a search cuts no further. So no frame and no choice of a box
    /// in one refuses a piece that the walls' own boxes clear.
    pub(crate) fn apart_in_the_world(&self, w: [UvWindow; 2], past: f64) -> bool {
        clear([0, 1].map(|k| self.walls[k].rect_box(w[k])), past)
    }
}

/// Whether the boxes stand more than `past` apart along an axis.
fn clear([a, b]: [Box3; 2], past: f64) -> bool {
    let gap = [a.x - b.x, a.y - b.y, a.z - b.z];
    let off = |g: &Interval| g.ends().is_some_and(|g| g.lo() > past || g.hi() < -past);
    gap.iter().any(off)
}

#[cfg(test)]
mod tests {
    use super::Kept;

    /// **No more is kept than was asked for**, the last read first, so a
    /// pair of finely spanned walls holds no frame for every station.
    ///
    /// Red against: nothing let go, and the first let go in place of the
    /// longest unread.
    #[test]
    fn what_was_read_last_is_kept_and_no_more_than_asked() {
        let kept: Kept<u32, u32> = Kept::default();
        let made = std::cell::Cell::new(0);
        let read = |k: u32| {
            let make = || {
                made.set(made.get() + 1);
                10 * k
            };
            assert_eq!(*kept.get(k, 3, make), 10 * k);
            assert!(kept.0.borrow().len() <= 3);
        };
        for k in [1, 2, 3, 1, 4, 1, 3, 4] {
            read(k);
        }
        assert_eq!(made.get(), 4, "2 went for 4, and nothing else was let go");
        read(2);
        assert_eq!(made.get(), 5);
    }
}
