//! **The farthest of many points, without reading each** ([`FarPoints`]):
//! a face's stations, read from each of its edges in turn.
//!
//! A distance from a fixed locus changes by no more than a point moves. So
//! a block of points held in a ball stands no farther from the locus than
//! the ball's centre does and the ball's radius more, and a block whose
//! bound is short of a point already read cannot hold the farthest.
//! Only such blocks are passed over, so the answer is the one a read of
//! every point gives.

use super::near_run::{key_hi, key_lo};
use super::*;

/// The points a block holds.
const BLOCK: usize = 8;

/// The most points read whole, in no blocks: a brick's side has twenty
/// stations.
const WHOLE: usize = 32;

/// **Room for a point scalar's rounding**, which a bound carries and its
/// reading does not say: a block is passed over only where its bound is
/// short of the point reached by more than this share. Rounding past it
/// (a locus whose stored origin is a million times farther off than the
/// points) could pass over a block farther by those last bits alone, and
/// the answer would still be a point's own distance, so a bound from below.
const ROOM: f64 = 1.0 + 1e-9;

/// **Points in blocks**, in the order they were placed.
#[derive(Clone, Debug)]
pub(super) struct FarPoints<T: Real> {
    points: Vec<Point3<T>>,
    /// The balls over the blocks: the first level's each hold [`BLOCK`]
    /// points, and a ball of each level after holds two of the level
    /// before, up to one ball. Empty for points read whole: few, or any
    /// of them more than its number ([`plain`]).
    levels: Vec<Vec<ExtentBall<T>>>,
}

impl<T: SpanLocate> FarPoints<T> {
    /// `points`, their blocks' balls read.
    pub(super) fn of(points: Vec<Point3<T>>) -> Self {
        let mut levels = Vec::new();
        if points.len() > WHOLE && points.iter().all(plain) {
            let mut boxes: Vec<_> = points
                .chunks(BLOCK)
                .map(|block| hull(block.iter().map(|&p| (p, p))))
                .collect();
            levels.push(balls(&boxes));
            while boxes.len() > 1 {
                boxes = boxes
                    .chunks(2)
                    .map(|pair| hull(pair.iter().copied()))
                    .collect();
                levels.push(balls(&boxes));
            }
        }
        Self { points, levels }
    }

    /// The points, in the order they were placed.
    pub(super) fn points(&self) -> &[Point3<T>] {
        &self.points
    }

    /// **The greatest `reading` of the points**, a distance from below of
    /// one locus, zero for no point. `bound` is no less than
    /// the reading of any point in a ball, `None` where there is no bound
    /// to read, and every point is then read.
    pub(super) fn farthest(
        &self,
        reading: impl Fn(Point3<T>) -> T,
        bound: impl Fn(&ExtentBall<T>) -> Option<T>,
    ) -> T {
        let over =
            |far: T, points: &[Point3<T>]| points.iter().fold(far, |far, &p| far.max(reading(p)));
        let bound = |ball: &ExtentBall<T>| bound(ball).map_or(f64::INFINITY, |b| key_hi(b) * ROOM);
        let Some(top) = self.levels.len().checked_sub(1) else {
            return over(T::zero(), &self.points);
        };
        // A reading to pass blocks over by: the farthest point of one
        // block, reached from the top by the child of the greater bound.
        let mut at = 0;
        for level in self.levels[..top].iter().rev() {
            at *= 2;
            if level
                .get(at + 1)
                .is_some_and(|b| bound(b) > bound(&level[at]))
            {
                at += 1;
            }
        }
        let reached = key_lo(over(T::zero(), self.block(at)));
        // Every block in order that may hold one as far, so that equal
        // points are met in the order a read of all meets them.
        let mut far = T::zero();
        let mut open = vec![(top, 0)];
        while let Some((level, at)) = open.pop() {
            if bound(&self.levels[level][at]) < reached {
                continue;
            }
            match level.checked_sub(1) {
                None => far = over(far, self.block(at)),
                Some(under) => {
                    let held = |k: &usize| *k < self.levels[under].len();
                    let children = [2 * at + 1, 2 * at].into_iter().filter(held);
                    open.extend(children.map(|k| (under, k)));
                }
            }
        }
        far
    }

    /// The points of the first level's ball `at`.
    fn block(&self, at: usize) -> &[Point3<T>] {
        let from = at * BLOCK;
        &self.points[from..self.points.len().min(from + BLOCK)]
    }
}

/// Whether `p` is its three numbers and nothing beside them. Passing over
/// a point leaves out what else it would bring to the greatest: at a
/// symbolic scalar its place in the expression, at a dual its tangent
/// where two points tie, and at an interval a high end that a reading of
/// a wide box can put past every distance the box holds.
fn plain<T: SpanLocate>(p: &Point3<T>) -> bool {
    [p.x, p.y, p.z].iter().all(|c| c.plain_constant().is_some())
}

/// The box, as its low and high corners, of at least one box.
fn hull<T: Real>(boxes: impl Iterator<Item = (Point3<T>, Point3<T>)>) -> (Point3<T>, Point3<T>) {
    boxes
        .reduce(|(lo, hi), (l, h)| (lo.min(l), hi.max(h)))
        .unwrap_or_else(|| unreachable!("a chunk of a slice holds one"))
}

/// The ball over each of `boxes`.
fn balls<T: Real>(boxes: &[(Point3<T>, Point3<T>)]) -> Vec<ExtentBall<T>> {
    let ball = |&(lo, hi): &(Point3<T>, Point3<T>)| ExtentBall::of_box(lo, hi);
    boxes.iter().map(ball).collect()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use core::cell::Cell;

    use super::super::locus_fuzz::carrier;
    use super::*;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Sym};
    use test_utils::fuzz;

    fn whole<T: SpanLocate>(stations: &[Point3<T>], locus: &Locus<T>) -> T {
        let below = stations.iter().map(|&p| locus.distance_below(p));
        below.fold(T::zero(), T::max)
    }

    /// **The run read through the blocks is the run read from every
    /// station**, bit for bit, at `f64` and at `Interval` from points and
    /// from boxes: random carriers of each kind, against clusters of
    /// stations about the carrier, as a face's edges lie.
    #[test]
    fn the_farthest_through_the_blocks_is_the_farthest_of_all() {
        test_utils::gated_to![
            "crates/geom-brep/src/extent.rs",
            "crates/geom-brep/src/extent/",
            "crates/geom/src/cover.rs",
            "crates/geom/src/cover/",
        ];
        let mut r = fuzz::start("extent_far_station");
        for trial in 0..fuzz::scaled(14) {
            let v = |r: &mut fuzz::Rng, s: f64| {
                Vec3::new(r.range(-s, s), r.range(-s, s), r.range(-s, s))
            };
            let drawn = match trial % 7 {
                kind @ 0..=4 => carrier(&mut r, kind).map(|(c, _)| c),
                5 => Some(Curve3::Line(Line {
                    origin: Point3::origin() + v(&mut r, 50.0),
                    dir: UnitVec3::squared(v(&mut r, 1.0)),
                })),
                _ => {
                    let axis = v(&mut r, 1.0);
                    let side = axis.cross(v(&mut r, 1.0));
                    let radius = geom_core::Size::fixture(r.range(0.1, 5.0));
                    let centre = Point3::origin() + v(&mut r, 50.0);
                    Some(Curve3::circle(centre, axis, radius, side))
                }
            };
            let Some(c) = drawn else { continue };
            let spread = [0.0, 1.0, 100.0][r.below(3)];
            // A pieced carrier reads a station through every piece.
            let clusters = 7 + r.below(if (2..=4).contains(&(trial % 7)) {
                6
            } else {
                60
            });
            let stations: Vec<Point3<f64>> = (0..clusters)
                .flat_map(|_| {
                    let at = c.eval(1.0) + v(&mut r, spread);
                    [(); 5].map(|()| at + v(&mut r, 0.5))
                })
                .collect();
            let locus = Locus::of(&c);
            let got = BoundaryStations(FarPoints::of(stations.clone()))
                .run_from(&EdgeLocus(locus.clone()))
                .length();
            assert_eq!(
                got.to_bits(),
                whole(&stations, &locus).to_bits(),
                "f64 trial {trial}, {c:?}, {} stations; {}",
                stations.len(),
                fuzz::replay()
            );
            let lifted = c.fixture_at(geom_core::lift::Stated(Interval::from_f64));
            let locus = Locus::of(&lifted);
            let pad = [0.0, 1e-9, 0.3][r.below(3)];
            let b = |x: f64| Interval::from_bounds(x - pad, x + pad);
            let boxed: Vec<_> = stations.iter().map(|p| p.map(b)).collect();
            let got = BoundaryStations(FarPoints::of(boxed.clone()))
                .run_from(&EdgeLocus(locus.clone()))
                .length();
            let want = whole(&boxed, &locus);
            assert_eq!(
                (got.lo().to_bits(), got.hi().to_bits(), got.is_certified()),
                (
                    want.lo().to_bits(),
                    want.hi().to_bits(),
                    want.is_certified()
                ),
                "Interval trial {trial} padded {pad}, {c:?}, {} stations; {}",
                boxed.len(),
                fuzz::replay()
            );
        }
    }

    /// **Points that carry more than their numbers are read whole**: at the
    /// symbolic scalar and at a dual with a tangent the greatest is every
    /// point's, so no block is held. *Breaks if* a block is made of them.
    #[test]
    fn points_that_carry_more_than_numbers_make_no_blocks() {
        fn blocked<T: SpanLocate>(at: impl Fn(f64) -> T) -> bool {
            let point = |i: u32| Point3::new(at(f64::from(i)), T::zero(), T::zero());
            !FarPoints::of((0..100).map(point).collect())
                .levels
                .is_empty()
        }
        assert!(blocked(|x| x), "bare numbers are held in blocks");
        let sum = |x: f64| Sym::<f64>::from_f64(x) + Sym::<f64>::one();
        assert!(!blocked(sum), "a symbolic sum");
        let wide = |x: f64| Interval::from_bounds(x, x + 0.5);
        assert!(!blocked(wide), "a box");
        let moving = |x: f64| geom_core::Dual::variable(x);
        assert!(!blocked(moving), "a dual with a tangent");
    }

    /// **A run from a hole's rim reads few of a plate's stations**, and
    /// four times the holes read far fewer than four times as many: five
    /// stations on each of `n × n` rims, read from the rim at the middle.
    /// *Breaks if* no block is passed over.
    #[test]
    fn a_plates_run_reads_few_of_its_stations() {
        let reads = |n: usize| {
            let stations = (0..n * n)
                .flat_map(|i| {
                    let at = [(i % n) as f64, (i / n) as f64];
                    [0.0, 0.1, 0.2, 0.1, 0.0].map(|d| Point3::new(at[0] + d, at[1], 0.0))
                })
                .collect();
            let middle = Point3::new((n / 2) as f64, (n / 2) as f64, 0.0);
            let read = Cell::new(0_usize);
            FarPoints::of(stations).farthest(
                |p| {
                    read.set(read.get() + 1);
                    (p - middle).norm()
                },
                |ball| Some(ball.reach_from(middle)),
            );
            read.get()
        };
        let (few, many) = (reads(16), reads(32));
        assert!(few * 4 <= 16 * 16 * 5, "{few} of {} read", 16 * 16 * 5);
        assert!(many < 2 * few, "{few} read at 256 rims, {many} at 1024");
    }
}
