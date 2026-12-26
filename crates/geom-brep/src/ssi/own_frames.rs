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
//! chart near the window that is read ([`NurbsBoxes::own_seat`]). The
//! world's axes are not read. Neither is any direction that both walls
//! make together, such as the line that their two normals share, which
//! vanishes where the walls are nearly parallel.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use geom_core::{Bounds as _, CertifiedBounds, Interval};

use super::enclose::{Box3, NurbsBoxes, UvWindow};

/// The two walls written in one frame.
type Framed<'a, T> = Rc<[NurbsBoxes<'a, T>; 2]>;

/// The walls in the frames of one of them, by its station.
type ByStation<'a, T> = RefCell<BTreeMap<(u32, u32), Framed<'a, T>>>;

/// **Two walls, with the frames each has been read in so far** (module
/// docs), kept for as long as the pair is.
pub(crate) struct OwnFrames<'a, T: CertifiedBounds> {
    /// The walls in the world's frame.
    walls: [NurbsBoxes<'a, T>; 2],
    /// Both walls in the frames of each, by its station.
    held: [ByStation<'a, T>; 2],
}

impl<'a, T: CertifiedBounds> OwnFrames<'a, T> {
    /// The two walls, nothing read yet.
    pub(crate) fn of(walls: [NurbsBoxes<'a, T>; 2]) -> Self {
        Self {
            walls,
            held: Default::default(),
        }
    }

    /// Wall `i` in the world's frame.
    pub(crate) fn world(&self, i: usize) -> &NurbsBoxes<'a, T> {
        &self.walls[i]
    }

    /// Both walls in wall `i`'s own frame about its window `w`.
    fn about(&self, i: usize, w: UvWindow) -> Framed<'a, T> {
        let station = self.walls[i].own_station(w);
        let mut held = self.held[i].borrow_mut();
        let framed = held.entry(station).or_insert_with(|| {
            let seat = self.walls[i].own_seat(station);
            Rc::new(self.walls.each_ref().map(|wall| wall.in_seat(seat)))
        });
        Rc::clone(framed)
    }

    /// **Whether the walls stand more than `past` apart over their windows
    /// `w`**, along an axis of one's own frame. `None` where that is not
    /// shown and a box was refused, so that nothing is known.
    pub(crate) fn apart(&self, w: [UvWindow; 2], past: f64) -> Option<bool> {
        let clear = |[a, b]: [Box3; 2]| {
            let gap = [a.x - b.x, a.y - b.y, a.z - b.z];
            let off = |g: &Interval| g.ends().is_some_and(|g| g.lo() > past || g.hi() < -past);
            gap.iter().any(off)
        };
        let mut read = true;
        for i in 0..2 {
            let framed = self.about(i, w[i]);
            let reads = [0, 1].map(|k| framed[k].rect_read(w[k]));
            if clear(reads.each_ref().map(|r| r.first())) {
                return Some(true);
            }
            let met = reads.each_ref().map(|r| r.met());
            if clear(met) {
                return Some(true);
            }
            read &= met.iter().all(|b| b.is_certified());
        }
        read.then_some(false)
    }
}
