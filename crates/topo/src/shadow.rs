//! **How far one outline comes into another**, in the plane: what
//! [`mod@crate::release`] reads where a shadow is not convex ("By its
//! sides").
//!
//! An outline is read as [`Side`]s, straight or an arc of a quarter turn at
//! most, loop after loop, each loop with the inside on its left. [`covered`]
//! bounds how much of a disc two outlines have in common.
//!
//! Nothing here asks whether two sides touch or cross. A stretch of one is
//! clear of the other, or it is in a box about one of its sides whose depth
//! is what was read, and where it is neither it is halved.

use geom_brep::ScalarLanes;
use geom_core::{Point2, Real, Vec2, is_finite_length, mid_param};

// work-bound: floor — a stretch of `2^-HALVINGS` of its side is less than its
// coordinates can tell apart, so halving it again shows nothing more
const HALVINGS: u32 = 56;

// work-bound: cap — two outlines that take more pieces for each of their
// sides are not read, and where nothing else parts them the release is
// `NotDecided`; those of the rows that are read take 140 at most
const READ: usize = 500;

/// **One side of an outline**, or a stretch of one.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Side<T: Real> {
    /// From one point to the other.
    Straight([Point2<T>; 2]),
    /// About `centre` from the one unit way out to the other, against the
    /// clock and by a quarter turn at most, somewhere in the ring between
    /// the two radii.
    Round {
        centre: Point2<T>,
        radii: (T, T),
        out: [Vec2<T>; 2],
        /// Of an arc that this is a stretch of, the two ways out, and how far
        /// along the line from the one to the other each of `out` is. Read
        /// from its own halves' ends an enclosure would grow at every halving.
        of: ([Vec2<T>; 2], [T; 2]),
    },
}

/// Review: which mutant is on.
fn mutant(k: u32) -> bool {
    crate::review_mutant() == k
}

/// `v` turned a quarter turn against the clock.
fn left<T: Real>(v: Vec2<T>) -> Vec2<T> {
    Vec2::new(-v.y, v.x)
}

fn unit<T: ScalarLanes>(v: Vec2<T>) -> Option<Vec2<T>> {
    let (way, long) = v.direction_and_length();
    long.structure_positive()
        .then_some(way)
        .filter(|v| is_finite_length(v.x) && is_finite_length(v.y))
}

fn sum<T: Real>(a: (T, T), by: T) -> (T, T) {
    (a.0 + by, a.1 + by)
}

impl<T: ScalarLanes> Side<T> {
    /// An arc ([`Side::Round`]).
    pub(crate) fn round(centre: Point2<T>, radii: (T, T), out: [Vec2<T>; 2]) -> Self {
        let of = (out, [T::zero(), T::one()]);
        Self::Round {
            centre,
            radii,
            out,
            of,
        }
    }

    /// Its two ends, those of an arc on its middle radius.
    fn ends(&self) -> [Point2<T>; 2] {
        match self {
            Self::Straight(ends) => *ends,
            Self::Round {
                centre, radii, out, ..
            } => {
                let radius = mid_param(radii.0, radii.1);
                out.map(|way| *centre + way * radius)
            }
        }
    }

    /// The way out between the two of an arc, and how far along it is
    /// ([`Self::Round`]).
    fn between((ways, [from, to]): &([Vec2<T>; 2], [T; 2])) -> Option<(Vec2<T>, T)> {
        let share = mid_param(*from, *to);
        let way = unit(ways[0] * (T::one() - share) + ways[1] * share)?;
        Some((way, share))
    }

    /// A point in the middle of it.
    fn middle(&self) -> Option<Point2<T>> {
        match self {
            // Each end once, or an enclosure would grow at every halving.
            Self::Straight([a, b]) => Some(Point2::new(mid_param(a.x, b.x), mid_param(a.y, b.y))),
            Self::Round {
                centre, radii, of, ..
            } => {
                let (way, _) = Self::between(of)?;
                Some(*centre + way * mid_param(radii.0, radii.1))
            }
        }
    }

    fn halves(&self) -> Option<[Self; 2]> {
        Some(match self {
            Self::Straight([a, b]) => {
                let middle = self.middle()?;
                [[*a, middle], [middle, *b]].map(Self::Straight)
            }
            Self::Round {
                centre,
                radii,
                out,
                of,
            } => {
                let ((way, share), (ways, [from, to])) = (Self::between(of)?, *of);
                [([out[0], way], [from, share]), ([way, out[1]], [share, to])].map(
                    |(out, shares)| Self::Round {
                        centre: *centre,
                        radii: *radii,
                        out,
                        of: (ways, shares),
                    },
                )
            }
        })
    }

    /// The middle of a ball that holds it, and the ball's radius.
    fn ball(&self) -> Option<(Point2<T>, T)> {
        let middle = self.middle()?;
        let half = match self {
            Self::Straight([a, b]) => (*a - middle).norm().max((*b - middle).norm()),
            // The end of an arc is as far from its middle as any point is.
            Self::Round {
                centre, radii, out, ..
            } => out
                .map(|way| (*centre + way * radii.1 - middle).norm())
                .into_iter()
                .fold(radii.1 - radii.0, T::max),
        };
        Some((middle, half))
    }

    /// The least and the greatest of `(x − from)·way` over it, for a unit
    /// `way`, or wider.
    fn along(&self, from: Point2<T>, way: Vec2<T>) -> (T, T) {
        match self {
            Self::Straight(ends) => {
                let [a, b] = ends.map(|x| (x - from).dot(way));
                (a.min(b), a.max(b))
            }
            Self::Round {
                centre, radii, out, ..
            } => {
                let most = |way: Vec2<T>| {
                    let ends = out[0].dot(way).max(out[1].dot(way));
                    // Past an end the way is not between the two.
                    let past = [-left(out[0]).dot(way), left(out[1]).dot(way)];
                    let beside = past.into_iter().any(|x| x.structure_positive());
                    let most = if beside { ends } else { T::one() };
                    (most * radii.0).max(most * radii.1)
                };
                sum((-most(-way), most(way)), (*centre - from).dot(way))
            }
        }
    }

    /// The least and the greatest distance from `x`, or wider.
    fn away(&self, x: Point2<T>) -> Option<(T, T)> {
        let (middle, half) = self.ball()?;
        let far = (x - middle).norm();
        let (mut least, mut most) = ((far - half).max(T::zero()), far + half);
        match self {
            Self::Straight([a, b]) => {
                let long = *b - *a;
                if let Some(way) = unit(long) {
                    let (lo, hi) = self.along(x, way);
                    let past = lo.max(-hi).max(T::zero());
                    least = least.max(Vec2::new(left(way).dot(*a - x), past).norm());
                }
                most = most.min((*a - x).norm().max((*b - x).norm()));
            }
            Self::Round { centre, radii, .. } => {
                let off = (x - *centre).norm();
                least = least.max((radii.0 - off).max(off - radii.1));
                most = most.min(radii.1 + off);
            }
        }
        Some((least, most))
    }

    /// How far beside this side's own line or circle, and past its ends,
    /// `other` is, from below.
    fn beside(&self, other: &Self) -> Option<T> {
        Some(match self {
            Self::Straight([a, b]) => {
                let way = unit(*b - *a)?;
                let (lo, hi) = other.along(*a, left(way));
                let (from, to) = other.along(*a, way);
                lo.max(-hi).max(from - (*b - *a).norm()).max(-to)
            }
            Self::Round {
                centre, radii, out, ..
            } => {
                let (near, far) = other.away(*centre)?;
                let past = [left(out[0]), -left(out[1])].map(|way| -other.along(*centre, way).1);
                let ring = (near - radii.1).max(radii.0 - far);
                ring.max(past[0]).max(past[1])
            }
        })
    }

    /// How far apart the two are, from below; below zero where nothing
    /// shows them apart.
    fn apart(&self, other: &Self) -> Option<T> {
        let ((a, m), (b, n)) = (self.ball()?, other.ball()?);
        let balls = (a - b).norm() - m - n;
        Some(balls.max(self.beside(other)?).max(other.beside(self)?))
    }

    /// The angle that it takes up seen from `x`, against the clock; `None`
    /// where it is too near to tell.
    fn turn(&self, x: Point2<T>, halvings: u32) -> Option<T> {
        if matches!(self, Self::Round { .. }) {
            let (middle, half) = self.ball()?;
            // From outside a ball that holds it, it takes up what its ends do.
            if !((x - middle).norm() - half).structure_positive() {
                let halvings = halvings.checked_sub(1)?;
                let [a, b] = self.halves()?;
                return Some(a.turn(x, halvings)? + b.turn(x, halvings)?);
            }
        }
        let [a, b] = self.ends().map(|end| end - x);
        // atan2: turn — the angle between two directions, atan2(cross, dot)
        Some(left(a).dot(b).atan2(a.dot(b)))
    }
}

/// A side of an outline, and what is read of the box about it.
#[derive(Clone, Copy, Debug)]
struct Boxed<T: Real> {
    side: Side<T>,
    /// Whether the inside of the outline is outside the arc's circle.
    hollow: bool,
    /// The sides that it meets at its two ends.
    next_to: [usize; 2],
    /// The first side of the arc that it is a piece of.
    whole: usize,
    /// How deep the box is, inward.
    deep: T,
    /// How far it runs on past each end.
    past: [T; 2],
}

impl<T: ScalarLanes> Boxed<T> {
    /// What a box adds to the bound for each metre that it is wide: `2ρ` of a
    /// disc of radius `ρ` where it is straight, and `2πρ` where it is round,
    /// over `πρ`.
    fn weight(&self) -> T {
        let two = T::from_f64(2.0);
        match self.side {
            Side::Straight(_) => two / T::pi(),
            Side::Round { .. } => if mutant(6) { two / T::pi() } else { two },
        }
    }

    /// How far inward `x` is from the side's line or circle, from least to
    /// greatest, and how far past each of its ends.
    fn place(&self, x: &Side<T>) -> Option<((T, T), [T; 2])> {
        Some(match &self.side {
            Side::Straight([a, b]) => {
                let way = unit(*b - *a)?;
                let (from, to) = x.along(*a, way);
                (if mutant(1) { x.along(*a, -left(way)) } else { x.along(*a, left(way)) }, [-from, to - (*b - *a).norm()])
            }
            Side::Round {
                centre, radii, out, ..
            } => {
                let (near, far) = x.away(*centre)?;
                let inward = if self.hollow {
                    (near - radii.1, far - radii.0)
                } else {
                    (radii.0 - far, radii.1 - near)
                };
                let past = [left(out[0]), -left(out[1])].map(|way| -x.along(*centre, way).0);
                (inward, past)
            }
        })
    }

    /// How deep a box can be made, short of the arc's own centre.
    fn room(&self, cap: T) -> T {
        match self.side {
            Side::Round { radii, .. } if !self.hollow && !mutant(16) => cap.min(radii.0 * T::from_f64(0.75)),
            _ => cap,
        }
    }

    /// Whether `x` is inside the box, by `clear` on every side.
    fn holds(&self, x: &Side<T>, (out, clear): (T, T)) -> bool {
        self.place(x).is_some_and(|((lo, hi), past)| {
            let room = [
                lo + out,
                if mutant(2) { self.deep.max(T::one()) } else { self.deep - hi },
                self.past[0] - past[0],
                self.past[1] - past[1],
            ];
            room.into_iter()
                .all(|room| (room - if mutant(4) { T::zero() } else if mutant(5) { -clear } else { clear }).structure_positive())
        })
    }

    /// The box's own four sides, a round one run on past the corners.
    fn sides(&self, out: T) -> Option<[Side<T>; 4]> {
        Some(match &self.side {
            Side::Straight([a, b]) => {
                let way = unit(*b - *a)?;
                let ends = [*a - way * self.past[0], *b + way * self.past[1]];
                let [low, high] = [-out, self.deep].map(|by| ends.map(|x| x + left(way) * by));
                [
                    [low[0], low[1]],
                    [high[0], high[1]],
                    [low[0], high[0]],
                    [low[1], high[1]],
                ]
                .map(Side::Straight)
            }
            Side::Round {
                centre,
                radii,
                out: ways,
                ..
            } => {
                let (low, high) = if self.hollow {
                    (radii.0 - out, radii.1 + self.deep)
                } else {
                    (radii.0 - self.deep, radii.1 + out)
                };
                if !low.structure_positive() {
                    return None;
                }
                let two = T::from_f64(2.0);
                let on = [-left(ways[0]), left(ways[1])];
                // By more than the box runs on at its least radius.
                let run = |k: usize| unit(ways[k] + on[k] * (two * self.past[k] / low));
                let ends = [run(0)?, run(1)?];
                let round = |radius| Side::round(*centre, (radius, radius), ends);
                // The end is square to `on`, `past` from the way out.
                // It starts where it leaves the least radius.
                let end = |k: usize| {
                    let past = self.past[k];
                    let start = (low - past) * (low + past);
                    let start = start.structure_positive().then(|| start.sqrt())?;
                    let foot = *centre + on[k] * past;
                    Some(Side::Straight([start, high].map(|r| foot + ways[k] * r)))
                };
                [round(low), round(high), end(0)?, end(1)?]
            }
        })
    }
}

/// A side as an outline goes along it: a straight one, or an arc in pieces,
/// in order.
#[derive(Clone, Debug)]
pub(crate) struct Drawn<T: Real> {
    pub(crate) pieces: Vec<Side<T>>,
    /// Whether the inside of the outline is outside the arc's circle.
    pub(crate) hollow: bool,
}

/// **An outline**: every side of the edge of a region.
#[derive(Clone, Debug)]
pub(crate) struct Outline<T: Real> {
    sides: Vec<Boxed<T>>,
}

impl<T: ScalarLanes> Outline<T> {
    /// The loops, each with its sides in order and the inside on the left.
    pub(crate) fn new(loops: Vec<Vec<Drawn<T>>>) -> Self {
        let mut sides = Vec::new();
        for all in loops {
            let first = sides.len();
            for Drawn { pieces, hollow } in all {
                let whole = sides.len();
                sides.extend(pieces.into_iter().map(|side| Boxed {
                    side,
                    hollow,
                    next_to: [0; 2],
                    whole,
                    deep: T::zero(),
                    past: [T::zero(); 2],
                }));
            }
            let many = sides.len() - first;
            for k in 0..many {
                let at = |k: usize| first + k % many;
                let mut next_to = [at(k + many - 1), at(k + 1)];
                // An arc that the outline goes along with the clock starts
                // where the outline leaves it.
                if sides[first + k].hollow {
                    next_to.reverse();
                }
                sides[first + k].next_to = next_to;
            }
        }
        Self { sides }
    }

    /// Every side with the least box: as deep as it reaches out, and as far
    /// on past both ends, so that the side is inside it.
    fn boxed(&self, out: T) -> Self {
        let mut all = self.clone();
        for at in &mut all.sides {
            (at.deep, at.past) = (out, [out; 2]);
        }
        all
    }

    /// Whether `x` is inside, by how often the outline goes round it;
    /// `None` where it is too near to tell.
    fn holds(&self, x: Point2<T>) -> Option<bool> {
        let mut turned = T::zero();
        for at in &self.sides {
            // An arc is kept against the clock, and a hollow one is gone along
            // with it.
            let turn = at.side.turn(x, HALVINGS)?;
            turned = if at.hollow && !mutant(13) {
                turned - turn
            } else {
                turned + turn
            };
        }
        let half = T::from_f64(3.0);
        let round = turned.abs();
        if (half - round).structure_positive() {
            Some(false)
        } else {
            (round - half).structure_positive().then_some(true)
        }
    }

    /// Whether every side ends where the next one starts, to `clear`. What
    /// is between the two is then as near to them as nothing is that is read
    /// as clear of both.
    fn closes(&self, clear: T) -> bool {
        self.sides.iter().all(|at| {
            at.side
                .ends()
                .into_iter()
                .zip(at.next_to)
                .all(|(end, next)| {
                    let [a, b] = self.sides[next]
                        .side
                        .ends()
                        .map(|other| (other - end).norm());
                    (clear - a.min(b)).structure_positive()
                })
        })
    }

    /// Those of `near` that `x` is not `clear` of.
    fn near(&self, near: &[usize], x: &Side<T>, clear: T) -> Vec<usize> {
        let close = |k: &usize| {
            let apart = self.sides[*k].side.apart(x);
            !apart.is_some_and(|apart| (apart - clear).structure_positive())
        };
        near.iter().copied().filter(close).collect()
    }

    fn all(&self) -> Vec<usize> {
        (0..self.sides.len()).collect()
    }

    /// What the boxes add to the bound for each metre that all are wide.
    pub(crate) fn weight(&self) -> T {
        let each = self.sides.iter().enumerate();
        // The pieces of one arc are in one ring.
        each.filter(|(k, at)| at.whole == *k)
            .fold(T::zero(), |all, (_, at)| all + at.weight())
    }
}

/// **How far from a point that is not in both a point in both can be**, from
/// above: `b`'s sides are boxed, no deeper than `cap`, and every point in
/// both is in a box. `None` where that is not shown. `out` is how far the
/// boxes reach out of `b`, and by which a depth is rounded up.
///
/// The argument is in [`mod@crate::release`]'s docs ("By its sides").
pub(crate) fn covered<T: ScalarLanes>(
    a: &Outline<T>,
    b: &Outline<T>,
    (cap, out): (T, T),
) -> Option<T> {
    let mut read = Reading {
        a,
        b: b.boxed(out),
        cap,
        out,
        clear: out * T::from_f64(0.125),
        left: READ * (a.sides.len() + b.sides.len()),
    };
    if !mutant(11) && !(a.closes(read.clear) && b.closes(read.clear)) {
        return None;
    }
    for at in a.sides.iter().take(if mutant(10) { a.sides.len() - 1 } else { usize::MAX }) {
        read.box_in(&at.side, &b.all(), HALVINGS)?;
    }
    for k in b.all() {
        if mutant(3) && k >= b.sides.len() / 2 {
            continue;
        }
        for side in read.b.sides[k].sides(out)? {
            read.keep_out((k, &side), (&a.all(), &b.all()), HALVINGS)?;
        }
    }
    Some(read.reach())
}

/// One reading of `a` against the boxes about the sides of `b`.
struct Reading<'a, T: Real> {
    a: &'a Outline<T>,
    b: Outline<T>,
    cap: T,
    out: T,
    /// How far apart two things are where they are read as apart.
    clear: T,
    /// The pieces that may still be read.
    left: usize,
}

impl<T: ScalarLanes> Reading<'_, T> {
    fn half(&self) -> T {
        self.out * T::from_f64(0.5)
    }

    fn count(&mut self) -> Option<()> {
        self.left = self.left.checked_sub(1)?;
        Some(())
    }

    /// Shows every point of `x`, a stretch of `a`, to be out of `b` or in a
    /// box, and makes that box as deep as it takes. `near` are the sides
    /// whose boxes could hold some of it.
    fn box_in(&mut self, x: &Side<T>, near: &[usize], halvings: u32) -> Option<()> {
        self.count()?;
        let near = self.b.near(near, x, self.cap);
        if self.b.near(&near, x, self.clear).is_empty() {
            match self.b.holds(x.middle()?) {
                Some(false) => return Some(()),
                // In `b`, and deeper than any box.
                Some(true) if near.is_empty() => return if mutant(18) { Some(()) } else { None },
                _ => {}
            }
        }
        // The box that grows least by it.
        let mut best = None::<(usize, T, [T; 2], T)>;
        for &k in &near {
            let at = &self.b.sides[k];
            let Some(((lo, hi), past)) = at.place(x) else {
                continue;
            };
            let room = [
                lo + self.half(),
                at.room(self.cap) - hi,
                self.cap - past[0],
                self.cap - past[1],
            ];
            if !room.into_iter().all(|room| room.structure_positive()) {
                continue;
            }
            let deep = hi.max(T::zero()) + self.out;
            let more = (deep - at.deep).max(T::zero()) * at.weight();
            let less = best.is_none_or(|(.., least)| (least - more).structure_positive());
            if less {
                best = Some((k, deep, past, more));
            }
        }
        if let Some((k, deep, past, _)) = best {
            let whole = self.b.sides[k].whole;
            for at in self.b.sides.iter_mut().enumerate().filter(|(j, at)| if mutant(17) { *j == k } else { at.whole == whole }).map(|(_, at)| at) {
                at.deep = at.deep.max(deep);
            }
            let runs = &mut self.b.sides[k].past;
            for (run, past) in runs.iter_mut().zip(past) {
                if !mutant(12) { *run = run.max(past + self.out); }
            }
            return Some(());
        }
        let halvings = halvings.checked_sub(1)?;
        for half in x.halves()? {
            self.box_in(&half, &near, halvings)?;
        }
        Some(())
    }

    /// Shows every point of `x`, a stretch of a side of the box `k`, to be
    /// out of `b`, in the inside of another box, or out of `a`.
    fn keep_out(
        &mut self,
        (k, x): (usize, &Side<T>),
        (by_a, by_b): (&[usize], &[usize]),
        halvings: u32,
    ) -> Option<()> {
        self.count()?;
        let clear = (self.out, self.clear);
        let boxed = |(j, at): (usize, &Boxed<T>)| j != k && at.holds(x, clear);
        if self.b.sides.iter().enumerate().any(boxed) {
            return Some(());
        }
        let near = [
            self.a.near(by_a, x, self.clear),
            self.b.near(by_b, x, self.clear),
        ];
        let middle = x.middle()?;
        let [in_a, in_b] = [(&near[0], self.a), (&near[1], &self.b)]
            .map(|(near, all)| near.is_empty().then(|| all.holds(middle)).flatten());
        if in_a == Some(false) || in_b == Some(false) || (mutant(9) && in_a.is_some()) || (mutant(20) && in_b.is_some()) {
            return Some(());
        }
        let halvings = halvings.checked_sub(1)?;
        for half in x.halves()? {
            self.keep_out((k, &half), (&near[0], &near[1]), halvings)?;
        }
        Some(())
    }

    /// What the boxes add up to.
    fn reach(&self) -> T {
        let sides = self.b.sides.iter().enumerate();
        sides
            .filter(|(k, at)| at.whole == *k)
            .fold(T::zero(), |all, (_, at)| {
                let slack = match at.side {
                    Side::Straight(_) => T::zero(),
                    Side::Round { radii, .. } => radii.1 - radii.0,
                };
                all + (if mutant(14) { at.deep } else { at.deep + self.out + slack }) * at.weight()
            })
    }
}
#[cfg(test)]
#[path = "review/shadow_review.rs"]
mod review;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use geom_core::{Interval, test_support::RawEnds as _};
    use test_utils::fuzz::Rng;

    /// Corners, each with how far the side that leaves it turns, against the
    /// clock: zero for a straight one.
    type Loop = Vec<([f64; 2], f64)>;

    const CAP: f64 = 0.1;
    const OUT: f64 = 1e-4;

    fn straight(corners: &[[f64; 2]]) -> Loop {
        corners.iter().map(|&x| (x, 0.0)).collect()
    }

    fn rect(x: [f64; 2], y: [f64; 2]) -> Loop {
        straight(&[[x[0], y[0]], [x[1], y[0]], [x[1], y[1]], [x[0], y[1]]])
    }

    /// The other way round, as the edge of a hole.
    fn hole(drawn: &Loop) -> Loop {
        let n = drawn.len();
        (0..n)
            .map(|k| (drawn[(n - k) % n].0, -drawn[n - 1 - k].1))
            .collect()
    }

    fn moved(drawn: &Loop, [x, y]: [f64; 2]) -> Loop {
        let to = |&([a, b], turn): &([f64; 2], f64)| ([a + x, b + y], turn);
        drawn.iter().map(to).collect()
    }

    fn turned(drawn: &Loop, by: f64) -> Loop {
        let (sin, cos) = by.sin_cos();
        let to = |&([a, b], turn): &([f64; 2], f64)| ([a * cos - b * sin, a * sin + b * cos], turn);
        drawn.iter().map(to).collect()
    }

    /// The centre, the radius, and the angle of the start of an arc that
    /// turns by `turn` from `a` to `b`.
    fn arc(a: [f64; 2], b: [f64; 2], turn: f64) -> ([f64; 2], f64, f64) {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let up = 0.5 / (turn / 2.0).tan();
        let centre = [(a[0] + b[0]) / 2.0 - dy * up, (a[1] + b[1]) / 2.0 + dx * up];
        let from = [a[0] - centre[0], a[1] - centre[1]];
        (centre, from[0].hypot(from[1]), from[1].atan2(from[0]))
    }

    fn outline<T: ScalarLanes>(loops: &[Loop]) -> Outline<T> {
        let c = T::from_f64;
        let read = |drawn: &Loop| {
            let n = drawn.len();
            let side = |k: usize| {
                let ((a, turn), (b, _)) = (drawn[k], drawn[(k + 1) % n]);
                if turn == 0.0 {
                    let ends = [a, b].map(|[x, y]| Point2::new(c(x), c(y)));
                    return Drawn {
                        pieces: vec![Side::Straight(ends)],
                        hollow: false,
                    };
                }
                let (centre, radius, from) = arc(a, b, turn);
                let way = |k: u32| {
                    let t = from + turn * f64::from(k) / 5.0;
                    Vec2::new(c(t).cos(), c(t).sin())
                };
                let on = Point2::new(c(centre[0]), c(centre[1]));
                let pieces = (0..5).map(|k| {
                    let out = [way(k), way(k + 1)];
                    let out = if turn > 0.0 { out } else { [out[1], out[0]] };
                    Side::round(on, (c(radius), c(radius)), out)
                });
                let pieces: Vec<_> = pieces.collect();
                Drawn {
                    pieces,
                    hollow: turn < 0.0,
                }
            };
            (0..n).map(side).collect()
        };
        Outline::new(loops.iter().map(read).collect())
    }

    /// Whether `x` is inside, and how near the outline is.
    fn stands(loops: &[Loop], x: [f64; 2]) -> (bool, f64) {
        let (mut crossed, mut near) = (false, f64::INFINITY);
        for drawn in loops {
            for (k, &(a, turn)) in drawn.iter().enumerate() {
                let b = drawn[(k + 1) % drawn.len()].0;
                let steps = if turn == 0.0 { 1 } else { 60 };
                let at = |i: u32| {
                    if i == 0 || i == steps {
                        return if i == 0 { a } else { b };
                    }
                    let (centre, radius, from) = arc(a, b, turn);
                    let t = from + turn * f64::from(i) / f64::from(steps);
                    [centre[0] + radius * t.cos(), centre[1] + radius * t.sin()]
                };
                for i in 0..steps {
                    let ([ax, ay], [bx, by]) = (at(i), at(i + 1));
                    let (dx, dy) = (bx - ax, by - ay);
                    let t = ((x[0] - ax) * dx + (x[1] - ay) * dy) / (dx * dx + dy * dy);
                    let t = t.clamp(0.0, 1.0);
                    near = near.min((ax + t * dx - x[0]).hypot(ay + t * dy - x[1]));
                    if (ay > x[1]) != (by > x[1]) && x[0] < ax + (x[1] - ay) / dy * dx {
                        crossed = !crossed;
                    }
                }
            }
        }
        (crossed, near)
    }

    /// The radius of the widest disc in both, from below: the best of many
    /// places, those near the outlines above all, each climbed from.
    fn widest(a: &[Loop], b: &[Loop], rng: &mut Rng, tries: usize) -> f64 {
        let read = |x: [f64; 2]| {
            let ((in_a, near), (in_b, close)) = (stands(a, x), stands(b, x));
            if in_a && in_b { near.min(close) } else { 0.0 }
        };
        let corners: Vec<[f64; 2]> = [a, b]
            .into_iter()
            .flatten()
            .flat_map(|drawn| {
                (0..drawn.len()).map(|k| (drawn[k].0, drawn[(k + 1) % drawn.len()].0))
            })
            .flat_map(|(a, b)| {
                (0..4).map(move |k| {
                    let t = f64::from(k) / 4.0;
                    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
                })
            })
            .collect();
        let mut best = 0.0_f64;
        for _ in 0..tries {
            let [x, y] = corners[rng.below(corners.len())];
            let wide = 3.0 * CAP;
            let mut at = [x + rng.range(-wide, wide), y + rng.range(-wide, wide)];
            let (mut here, mut step) = (read(at), CAP);
            for _ in 0..12 {
                let to = [
                    at[0] + rng.range(-step, step),
                    at[1] + rng.range(-step, step),
                ];
                let there = read(to);
                if there > here {
                    (at, here) = (to, there);
                } else {
                    step *= 0.8;
                }
            }
            best = best.max(here);
        }
        best
    }

    /// What is said of the two, held to the widest disc in both.
    #[track_caller]
    fn asked(name: &str, a: &[Loop], b: &[Loop], rng: &mut Rng) -> Option<f64> {
        let truly = widest(a, b, rng, test_utils::fuzz::scaled(40));
        let said = covered(&outline::<f64>(a), &outline(b), (CAP, OUT));
        let wide = [CAP, OUT].map(Interval::from_f64);
        let wide = covered(&outline::<Interval>(a), &outline(b), (wide[0], wide[1]));
        for said in said.into_iter().chain(wide.map(|wide| wide.lo())) {
            assert!(
                said >= truly,
                "{name}: {said}, and a disc of {truly} in both"
            );
        }
        assert_eq!(
            said.is_some(),
            wide.is_some(),
            "{name}: {said:?} and {wide:?}"
        );
        said
    }

    /// A plate with a hole in it.
    fn plate(around: &Loop) -> Vec<Loop> {
        vec![rect([-4.0, 4.0], [-4.0, 4.0]), hole(around)]
    }

    /// Corners round the origin this far from it, every side with this turn.
    fn ring(far: &[f64], turn: f64) -> Loop {
        let step = core::f64::consts::TAU / far.len() as f64;
        let at = |k: usize, r: f64| [r * (step * k as f64).cos(), r * (step * k as f64).sin()];
        let corners = far.iter().enumerate();
        corners.map(|(k, &r)| (at(k, r), turn)).collect()
    }

    fn shapes() -> Vec<(&'static str, Loop)> {
        let q = core::f64::consts::FRAC_PI_2;
        let l = straight(&[
            [0.0, 0.0],
            [2.0, 0.0],
            [2.0, 1.0],
            [1.0, 1.0],
            [1.0, 2.0],
            [0.0, 2.0],
        ]);
        let t = straight(&[
            [-1.5, 1.0],
            [-0.5, 1.0],
            [-0.5, -1.0],
            [0.5, -1.0],
            [0.5, 1.0],
            [1.5, 1.0],
            [1.5, 2.0],
            [-1.5, 2.0],
        ]);
        let u = straight(&[
            [-1.5, -1.0],
            [1.5, -1.0],
            [1.5, 1.0],
            [0.5, 1.0],
            [0.5, 0.0],
            [-0.5, 0.0],
            [-0.5, 1.0],
            [-1.5, 1.0],
        ]);
        // An L with every corner rounded.
        let r = 0.3;
        let round = vec![
            ([r, 0.0], 0.0),
            ([2.0 - r, 0.0], q),
            ([2.0, r], 0.0),
            ([2.0, 1.0 - r], q),
            ([2.0 - r, 1.0], 0.0),
            ([1.0 + r, 1.0], -q),
            ([1.0, 1.0 + r], 0.0),
            ([1.0, 2.0 - r], q),
            ([1.0 - r, 2.0], 0.0),
            ([r, 2.0], q),
            ([0.0, 2.0 - r], 0.0),
            ([0.0, r], q),
        ];
        let mut comb = vec![[3.0, -1.0], [3.0, 0.0]];
        for k in (-3..3).rev() {
            let x = f64::from(k);
            comb.extend([
                [x + 0.7, 0.0],
                [x + 0.7, 1.0],
                [x + 0.3, 1.0],
                [x + 0.3, 0.0],
            ]);
        }
        comb.extend([[-3.0, 0.0], [-3.0, -1.0]]);
        // Two full turns and more, out and back.
        let arm = |r: f64| {
            (0..=20).map(move |k| {
                let t = f64::from(k) * 0.7;
                let r = r + 0.2 * t;
                [r * t.cos(), r * t.sin()]
            })
        };
        let spiral: Vec<[f64; 2]> = arm(0.8).chain(arm(0.3).rev()).collect();
        // A side in two, by a corner that is on it.
        let cut = straight(&[
            [-1.0, -1.0],
            [0.2, -1.0],
            [1.0, -1.0],
            [1.0, 1.0],
            [-1.0, 1.0],
        ]);
        // Bays of discs about a square's corners.
        let bays = vec![
            ([-0.6, -1.0], 0.0),
            ([0.6, -1.0], -q),
            ([1.0, -0.6], 0.0),
            ([1.0, 0.6], -q),
            ([0.6, 1.0], 0.0),
            ([-0.6, 1.0], -q),
            ([-1.0, 0.6], 0.0),
            ([-1.0, -0.6], -q),
        ];
        vec![
            ("an L", l),
            ("a T", t),
            ("a U", u),
            ("a rounded L", round),
            ("a comb", straight(&comb)),
            ("a spiral", straight(&spiral)),
            ("a side in two", cut),
            ("bays", bays),
            // Arcs alone, all bulging in, and all bulging out.
            ("a star", ring(&[1.5; 4], -1.0)),
            ("a clover", ring(&[1.0; 4], 2.5)),
        ]
    }

    /// A step's two outlines run along one line, however it is turned.
    #[test]
    fn a_boss_in_its_own_hole_costs_next_to_nothing() {
        let mut rng = test_utils::fuzz::start("shadow_own_hole");
        for (name, shape) in shapes() {
            for by in [0.0, rng.range(0.0, 6.0)] {
                let shape = turned(&shape, by);
                let (boss, around) = (vec![shape.clone()], plate(&shape));
                let sides = 2.0 * (shape.len() + 4) as f64;
                for (a, b) in [(&boss, &around), (&around, &boss)] {
                    let said = asked(name, a, b, &mut rng);
                    let next_to_none = said.is_some_and(|said| said <= 2.0 * sides * OUT);
                    assert!(next_to_none, "{name} turned by {by}: {said:?}");
                }
            }
        }
    }

    /// Ends that are known to no better than a three-hundredth of what a box
    /// reaches out by, as those of a body that was built from others are.
    #[test]
    fn an_enclosure_is_no_wider_for_every_halving() {
        let mut rng = test_utils::fuzz::start("shadow_enclosed");
        let mut wide = |loops: &[Loop]| {
            let mut all = outline::<Interval>(loops);
            for at in &mut all.sides {
                let read: Vec<&mut Interval> = match &mut at.side {
                    Side::Straight(ends) => {
                        let ends = ends.iter_mut();
                        ends.flat_map(|end| [&mut end.x, &mut end.y]).collect()
                    }
                    Side::Round {
                        centre,
                        radii,
                        of: (out, _),
                        ..
                    } => {
                        let out = out.iter_mut().flat_map(|way| [&mut way.x, &mut way.y]);
                        let on = [&mut centre.x, &mut centre.y, &mut radii.0, &mut radii.1];
                        on.into_iter().chain(out).collect()
                    }
                };
                for x in read {
                    let w = rng.range(0.0, OUT / 640.0);
                    *x = Interval::from_bounds(x.lo() - w, x.hi() + w);
                }
                if let Side::Round { out, of, .. } = &mut at.side {
                    *out = of.0;
                }
            }
            all
        };
        let caps = (Interval::from_f64(CAP), Interval::from_f64(OUT));
        for (name, shape) in shapes() {
            let (boss, around) = (wide(std::slice::from_ref(&shape)), wide(&plate(&shape)));
            for (a, b) in [(&boss, &around), (&around, &boss)] {
                assert!(covered(a, b, caps).is_some(), "{name}");
            }
        }
    }

    /// A boss off its hole is charged for the sides that it goes into.
    #[test]
    fn a_boss_off_its_hole_costs_the_sides_it_goes_into() {
        let mut rng = test_utils::fuzz::start("shadow_off_its_hole");
        for (name, shape) in shapes() {
            for _ in 0..2 {
                let far = rng.range(0.01, 0.09);
                let way = rng.range(0.0, core::f64::consts::TAU);
                let boss = vec![moved(&shape, [far * way.cos(), far * way.sin()])];
                let around = plate(&shape);
                for (a, b) in [(&boss, &around), (&around, &boss)] {
                    asked(name, a, b, &mut rng);
                }
            }
        }
        // An L along one of its sides goes into two of the plate's.
        let l = shapes().remove(0).1;
        let boss = vec![moved(&l, [0.03, 0.0])];
        let said = asked("an L aside", &boss, &plate(&l), &mut rng).unwrap();
        assert!(
            (said - 0.12 / core::f64::consts::PI).abs() < 20.0 * OUT,
            "{said}"
        );
    }

    /// What is in both is never wider than is said, of drawn outlines whose
    /// corners are moved by up to the cap and past it.
    #[test]
    fn no_disc_in_both_is_wider_than_is_said() {
        let mut rng = test_utils::fuzz::start("shadow_drawn");
        let mut read = 0;
        let draws = test_utils::fuzz::scaled(60);
        for draw in 0..draws {
            let shapes = shapes();
            // Every third is drawn: corners round a middle, near and far, some
            // sides arcs either way.
            let far: Vec<f64> = (0..5 + rng.below(8)).map(|_| rng.range(0.6, 2.0)).collect();
            let mut any = ring(&far, 0.0);
            for (_, turn) in &mut any {
                *turn = [0.0, 0.0, 0.0, 0.4, -0.4][rng.below(5)];
            }
            let any = ("a drawn one", any);
            let known = &shapes[rng.below(shapes.len())];
            let (name, shape) = if draw % 3 == 0 { &any } else { known };
            let by = [0.02, 0.05, 0.15][rng.below(3)];
            let mut other = shape.clone();
            for (at, _) in &mut other {
                if rng.below(3) == 0 {
                    *at = at.map(|x| x + rng.range(-by, by));
                }
            }
            let (boss, around) = (vec![other], plate(shape));
            let (a, b) = if rng.below(2) == 0 {
                (&boss, &around)
            } else {
                (&around, &boss)
            };
            let name = format!("{name}, draw {draw}; {}", test_utils::fuzz::replay());
            read += usize::from(asked(&name, a, b, &mut rng).is_some());
        }
        assert!(3 * read > draws, "{read} of {draws} read");
    }

    /// One over the other is not read, wherever it is.
    #[test]
    fn what_is_wholly_covered_is_not_read() {
        let l = shapes().remove(0).1;
        let over = vec![rect([-3.0, 3.0], [-3.0, 3.0])];
        for (a, b) in [
            (vec![l.clone()], over.clone()),
            (over.clone(), vec![l.clone()]),
            (vec![l.clone()], vec![l.clone()]),
            (vec![turned(&l, 3.0)], plate(&l)),
            // A smaller one within the hole's plate.
            (vec![moved(&l, [1.5, 1.5])], plate(&l)),
            (plate(&l), plate(&l)),
        ] {
            assert_eq!(covered(&outline::<f64>(&a), &outline(&b), (CAP, OUT)), None);
        }
        // A convex one, all of whose boxes' sides start out of it.
        let square = rect([-1.0, 1.0], [-1.0, 1.0]);
        assert_eq!(
            covered(&outline::<f64>(&over), &outline(&[square]), (CAP, OUT)),
            None
        );
        // Two rooms with a gap between them that the boxes fill, and one of
        // them covered: a long wall is out of the cover at its one end only.
        let rooms = straight(&[
            [-2.0, 0.0],
            [2.0, 0.0],
            [2.0, 1.0],
            [0.1, 1.0],
            [0.0, 0.05],
            [-0.1, 1.0],
            [-2.0, 1.0],
        ]);
        let one = rect([0.0, 3.0], [-1.0, 2.0]);
        for (a, b) in [([one.clone()], [rooms.clone()]), ([rooms], [one])] {
            assert_eq!(covered(&outline::<f64>(&a), &outline(&b), (CAP, OUT)), None);
        }
        // Every side cut in two, by a corner on it, and so short that the two
        // boxes on it reach as far as each other where the middle begins.
        let h = 1.3 * OUT;
        let cut = straight(&[
            [-h, -h],
            [0.0, -h],
            [h, -h],
            [h, 0.0],
            [h, h],
            [0.0, h],
            [-h, h],
            [-h, 0.0],
        ]);
        assert_eq!(
            covered(&outline::<f64>(&over), &outline(&[cut]), (CAP, OUT)),
            None
        );
        // One clear of the other costs what the boxes are.
        let far = vec![moved(&l, [3.0, 0.0])];
        assert!(covered(&outline::<f64>(&far), &outline(&[l]), (CAP, OUT)).unwrap() < 0.01);
    }

    /// Every side is in the inside of its own box, its ends too, so that what
    /// the boxes leave of an outline has none of its sides on its edge.
    #[test]
    fn a_side_is_inside_its_box() {
        for (name, shape) in shapes() {
            let all = outline::<f64>(&[shape]).boxed(OUT);
            for at in &all.sides {
                assert!(at.holds(&at.side, (OUT, OUT / 8.0)), "{name}: {at:?}");
            }
        }
    }

    /// A neck of `b` that `a` covers is paid for by the boxes on it.
    #[test]
    fn a_covered_neck_is_paid_for() {
        let mut rng = test_utils::fuzz::start("shadow_neck");
        for wide in [0.01, 0.05, 0.15, 0.25] {
            // Two rooms with a neck between them, and a bar across the neck.
            let h = wide / 2.0;
            let rooms = straight(&[
                [-2.0, -1.0],
                [-1.0, -1.0],
                [-1.0, -h],
                [1.0, -h],
                [1.0, -1.0],
                [2.0, -1.0],
                [2.0, 1.0],
                [1.0, 1.0],
                [1.0, h],
                [-1.0, h],
                [-1.0, 1.0],
                [-2.0, 1.0],
            ]);
            let bar = rect([-0.5, 0.5], [-0.8, 0.8]);
            let said = asked("a neck", &[bar], &[rooms], &mut rng);
            assert_eq!(said.is_some(), wide < 2.0 * CAP);
        }
    }
}
