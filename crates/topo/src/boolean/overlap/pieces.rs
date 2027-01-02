//! **The pieces of a held part** ([`HeldPart`]): which loops of its outline
//! bound one of them.
//!
//! The stretches of an outline that touch make up a loop. Two loops that stand
//! apart can bound one piece, as its rim and a hole's do, or two, and the
//! outline alone does not say which. A straight way from one to the other does:
//!
//! - **What it finds joined is one piece.** Between two places where it meets
//!   the outline it crosses none of it, so it lies in the part all along there
//!   or nowhere, and where it lies in the part it joins the two loops.
//! - **What it does not find joined is not.** Each region that a piece leaves
//!   out is bounded by one loop, so a way that goes out of the piece through a
//!   loop comes back to it, if it does, through the same one. The loops of one
//!   piece that a way meets are then all joined along it, the two at its ends
//!   included.
//!
//! So a way answers for every two loops that it meets, and not for its ends
//! alone, and few are read.
//!
//! No way is better than another: each that is read gives the one answer, so
//! none depends on the order in which a part was read. A way that runs along a
//! stretch, or has a reading in band, is not read, and one between two other
//! stretches of the two loops is taken. Two loops with no way read between them,
//! and of which none read between two others tells, are taken for one piece.
//!
//! A way lies in the part's carrier where that is a plane, and a part on any
//! other is left whole. A line has no inside, and its loops are its pieces.

use std::collections::BTreeSet;

use geom_brep::curve_pair::{Hit, SpanEnd};
use geom_core::{Band, Point3, Real, Sign, UnitVec3};

use super::{
    FaceContainment, HeldPart, HeldStretch, OverlapRead, RegionCell, Span, cut_order, place,
};
use crate::union_find::Roots;

/// A straight way, and the places where it meets an outline, in order: how far
/// along it each is, and the loop that it meets there.
struct Way<T: Real> {
    line: geom::Curve3<T>,
    met: Vec<(T, usize)>,
}

impl<T: geom_brep::ScalarLanes> Way<T> {
    /// The way from `p` to `q` across `outline`, each stretch with its loop.
    /// `None` where it is not read: it runs along a stretch, two loops meet it
    /// at one place, or a reading of it is in band.
    fn between<'s>(
        [p, q]: [Point3<T>; 2],
        outline: impl IntoIterator<Item = (&'s HeldStretch<T>, usize)>,
        band: Band,
    ) -> Option<Self>
    where
        T: 's,
    {
        let along = UnitVec3::new(q - p, OverlapRead::WayBetween, band).ok()?;
        let line = geom::Curve3::line(p, along);
        let ends = (T::zero(), (q - p).norm());
        let way = Span::new(&line, ends);
        let mut met: Vec<(T, usize)> = Vec::new();
        for (stretch, of) in outline {
            // question-mark: not-a-search — a way is read by all of its meetings.
            let found = stretch.meets(&way, band).ok()?;
            if found.shares_a_run() || found.undecided.is_some() {
                return None;
            }
            'next: for meeting in found.points {
                let t = match meeting.on_a {
                    Hit::On { t, .. } => t,
                    Hit::End(SpanEnd::Start) => ends.0,
                    Hit::End(SpanEnd::Stop) => ends.1,
                };
                let mut at = met.len();
                for (i, &(there, other)) in met.iter().enumerate() {
                    // question-mark: not-a-search — a way's meetings are needed in order.
                    match cut_order((t, there), &way, band).ok()? {
                        Sign::Negative => {
                            at = i;
                            break;
                        }
                        Sign::Zero if other == of => continue 'next,
                        Sign::Zero => return None,
                        Sign::Positive => {}
                    }
                }
                met.insert(at, (t, of));
            }
        }
        Some(Self { line, met })
    }
}

/// What a way says of the loops of an outline: those that it meets are of one
/// piece where the pairs that it joins make them so, and of two elsewhere.
struct Answer {
    met: Vec<usize>,
    joined: Vec<[usize; 2]>,
}

/// What the ways read so far say of the loops of an outline.
struct Pieces {
    /// The loops that are of one piece.
    joined: Roots<usize>,
    /// The pairs of pieces that are not one, each piece named by its root.
    apart: BTreeSet<[usize; 2]>,
}

impl Pieces {
    fn new() -> Self {
        Self {
            joined: Roots::new(),
            apart: BTreeSet::new(),
        }
    }

    /// The pieces that two loops are of, in ascending order.
    fn of(&self, loops: [usize; 2]) -> [usize; 2] {
        let mut of = loops.map(|l| self.joined.find(l));
        of.sort_unstable();
        of
    }

    /// Whether it is told that the two loops are of one piece or of two.
    fn told(&self, loops: [usize; 2]) -> bool {
        let of = self.of(loops);
        of[0] == of[1] || self.apart.contains(&of)
    }

    /// Takes two loops for one piece. What is apart from either is named by the
    /// piece that they make.
    fn join(&mut self, [a, b]: [usize; 2]) {
        if self.joined.join(a, b) {
            self.apart = self.apart.iter().map(|&of| self.of(of)).collect();
        }
    }

    /// Takes for one piece the two loops of each of `open`, the pairs with no way
    /// of their own, that nothing tells of now that every way is read: one between
    /// two others can have. All are asked before any is joined, so their order
    /// does not show.
    fn close(&mut self, mut open: Vec<[usize; 2]>) {
        open.retain(|&of| !self.told(of));
        for of in open {
            self.join(of);
        }
    }

    /// Takes what a way says.
    fn take(&mut self, said: Answer) {
        for joined in said.joined {
            self.join(joined);
        }
        let met: BTreeSet<usize> = (said.met.into_iter())
            .map(|l| self.joined.find(l))
            .collect();
        for &one in &met {
            self.apart
                .extend(met.range(..one).map(|&other| [other, one]));
        }
    }
}

impl<T: geom_brep::ScalarLanes> HeldPart<T> {
    /// This part, whole as yet, as its pieces.
    pub(super) fn in_pieces(self, band: Band) -> Vec<Self> {
        let loops = self.loops(band);
        let mut pieces = Pieces::new();
        // The two farthest apart in the outline first: such a way tends to
        // cross what lies between, and it answers for every loop that it meets.
        let pairs = (0..loops.len()).flat_map(|a| (a + 1..loops.len()).rev().map(move |b| [a, b]));
        let mut open = Vec::new();
        for of @ [a, b] in pairs {
            if pieces.told(of) {
                continue;
            }
            let mut ways = (loops[a].iter()).flat_map(|&s| loops[b].iter().map(move |&t| (s, t)));
            match ways.find_map(|ends| self.joined_along(ends, &loops, band)) {
                Some(said) => pieces.take(said),
                None => open.push(of),
            }
        }
        pieces.close(open);
        let pieces = pieces.joined;
        let roots = (0..loops.len()).filter(|&l| pieces.find(l) == l);
        let piece = |root| {
            let mut own = vec![false; self.stretches.len()];
            for (l, stretches) in loops.iter().enumerate() {
                for &s in stretches {
                    own[s] = pieces.find(l) == root;
                }
            }
            let of = |mine: bool| {
                let zipped = self.stretches.iter().zip(&own);
                let kept = zipped.filter(move |&(_, &is_own)| is_own == mine);
                kept.map(|(s, _)| s.clone()).collect()
            };
            Self {
                stretches: of(true),
                within: self.within.clone(),
                others: of(false),
            }
        };
        roots.map(piece).collect()
    }

    /// The loops of its outline, each as the places of its stretches. Two
    /// stretches whose meeting is not read are taken to touch.
    fn loops(&self, band: Band) -> Vec<Vec<usize>> {
        let mut touching = Roots::new();
        for (b, second) in self.stretches.iter().enumerate() {
            let second = second.span();
            for (a, first) in self.stretches[..b].iter().enumerate() {
                if touching.find(a) != touching.find(b)
                    && !matches!(first.touches(&second, band), Ok(false))
                {
                    touching.join(a, b);
                }
            }
        }
        let mut loops: Vec<Vec<usize>> = vec![Vec::new(); self.stretches.len()];
        for s in 0..self.stretches.len() {
            loops[touching.find(s)].push(s);
        }
        loops.retain(|l| !l.is_empty());
        loops
    }

    /// The loops that the way from the middle of stretch `from` to that of `to`
    /// meets, and the pairs of them that it finds joined, or `None` where it is
    /// not read. A part of a line joins none.
    fn joined_along(
        &self,
        (from, to): (usize, usize),
        loops: &[Vec<usize>],
        band: Band,
    ) -> Option<Answer> {
        for region in &self.within {
            match region.region().cell {
                RegionCell::Line(_) => {
                    return Some(Answer {
                        met: (0..loops.len()).collect(),
                        joined: Vec::new(),
                    });
                }
                RegionCell::Face(face) => match region.body().face(face).map(|f| f.surface()) {
                    Some(Ok(geom::Surface::Plane { .. })) => {}
                    _ => return None,
                },
            }
        }
        let ends = [from, to].map(|s| self.stretches[s].points()[1]);
        let outline = loops.iter().enumerate();
        let outline = outline.flat_map(|(l, of)| of.iter().map(move |&s| (s, l)));
        let outline = outline.map(|(s, l)| (&self.stretches[s], l));
        let way = Way::between(ends, outline, band)?;
        let mut joined = Vec::new();
        for gap in way.met.windows(2) {
            let ((t0, a), (t1, b)) = (gap[0], gap[1]);
            let middle = way.line.eval(geom::mid_param(t0, t1));
            if a != b && self.has_inside(middle, band)? {
                joined.push([a, b]);
            }
        }
        let met = way.met.iter().map(|&(_, l)| l).collect();
        Some(Answer { met, joined })
    }

    /// Whether `q`, a point between two places of the outline, lies inside the
    /// part; `None` where that is not read, or `q` is on the boundary of what
    /// holds the part.
    fn has_inside(&self, q: Point3<T>, band: Band) -> Option<bool> {
        let mut inside = Some(true);
        for region in &self.within {
            let RegionCell::Face(face) = region.region().cell else {
                return Some(false);
            };
            match place((region.body(), face), q, band) {
                Ok(FaceContainment::In) => {}
                Ok(FaceContainment::Out) => return Some(false),
                Ok(FaceContainment::OnEdge(_) | FaceContainment::OnVertex(_)) | Err(_) => {
                    inside = None;
                }
            }
        }
        inside
    }

    /// Whether `q`, a point inside the part, lies in this piece of it: the first
    /// stretch on a way from it to this piece's outline is this piece's. Where
    /// no such way is read it is taken to.
    pub(super) fn has_in_piece(&self, q: Point3<T>, band: Band) -> bool {
        if self.others.is_empty() {
            return true;
        }
        let outline = || {
            let own = self.stretches.iter().map(|s| (s, 0));
            own.chain(self.others.iter().map(|s| (s, 1)))
        };
        let first = |to: &HeldStretch<T>| {
            let way = Way::between([q, to.points()[1]], outline(), band)?;
            way.met.first().map(|&(_, of)| of == 0)
        };
        self.stretches.iter().find_map(first).unwrap_or(true)
    }
}

#[cfg(test)]
mod told_rows {
    //! What is told of a pair of loops, as ways are read one after another.
    use super::{Answer, Pieces};

    fn told(said: &[(&[usize], &[[usize; 2]])]) -> Pieces {
        let mut pieces = Pieces::new();
        for &(met, joined) in said {
            let (met, joined) = (met.to_vec(), joined.to_vec());
            pieces.take(Answer { met, joined });
        }
        pieces
    }

    /// **What is apart from a loop is apart from all of its piece**, whichever of
    /// the two was read first, and whichever loop comes to name the piece.
    #[test]
    fn what_is_apart_from_a_loop_is_apart_from_its_piece() {
        let apart: (&[_], &[_]) = (&[2, 3], &[]);
        let one: (&[_], &[_]) = (&[1, 2], &[[1, 2]]);
        for said in [[apart, one], [one, apart]] {
            let pieces = told(&said);
            for of in [[1, 3], [2, 3], [3, 1]] {
                let [a, b] = pieces.of(of);
                assert!(pieces.told(of) && a != b, "{of:?} are of two pieces");
            }
            let [a, b] = pieces.of([1, 2]);
            assert_eq!(a, b, "1 and 2 are of one");
        }
    }

    /// **A pair with no way of its own waits for what the others say**, and what
    /// is left of them is joined alike in any order: 0 and 1 are told apart by a
    /// way between others, and 2 and 3 by none, nor 3 and 4, though 2 and 4 are.
    #[test]
    fn pairs_with_no_way_wait_and_are_joined_alike_in_any_order() {
        for open in [[[0, 1], [2, 3], [3, 4]], [[3, 4], [2, 3], [0, 1]]] {
            let mut pieces = told(&[(&[0, 1], &[]), (&[2, 4], &[])]);
            pieces.close(open.to_vec());
            let [a, b] = pieces.of([0, 1]);
            assert_ne!(a, b, "told apart: {open:?}");
            for of in [[2, 3], [3, 4]] {
                let [a, b] = pieces.of(of);
                assert_eq!(a, b, "{of:?} have nothing between them: {open:?}");
            }
        }
    }

    /// **A way says nothing of a loop that it does not meet.**
    #[test]
    fn a_way_says_nothing_of_a_loop_that_it_does_not_meet() {
        let pieces = told(&[(&[0, 2], &[]), (&[2, 3], &[[2, 3]])]);
        assert!(
            pieces.told([0, 3]),
            "0 is apart from 2, whose piece 3 is of"
        );
        for of in [[0, 1], [1, 2], [1, 3]] {
            assert!(!pieces.told(of), "{of:?}: no way met 1");
        }
    }
}
