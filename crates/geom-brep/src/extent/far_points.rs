//! **The farthest of many points, without reading each** ([`FarPoints`]):
//! a face's stations, read from each of its edges in turn.
//!
//! A distance from a fixed locus changes by no more than a point moves. So
//! a block of points held in a ball stands no farther from the locus than
//! the ball's centre does and the ball's radius more, and a block whose
//! bound is short of a point already read cannot hold the farthest.
//! Only such blocks are passed over.
//!
//! **What the answer is.** It is always the reading of one of the points,
//! and no point stands farther, up to the rounding that a point scalar's
//! own readings carry. At a scalar whose values are enclosures the bound's
//! high end is no less than any distance in the ball, and it is held
//! against the low end of what was read, so for every member of the
//! enclosures the greatest is among the points read: the answer encloses
//! it. It can do so more tightly than a read of every point, since a
//! reading's high end may lie past the point's own distance.
//!
//! This is neither [`super::near_run`]'s search nor a `bvh` query: those
//! find the nearest, by box or by cut, and this wants one farthest point
//! of a set that is asked again for every edge.

use super::near_run::{key_hi, key_lo};
use super::*;

/// The points a block holds.
// work-bound: unspendable — no loop: the points that a block holds
const BLOCK: usize = 8;

/// The most points read whole, in no blocks: a brick's side has twenty
/// stations.
// work-bound: unspendable — no loop: past it the same points are read in blocks, and the farthest is the same
const WHOLE: usize = 32;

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
    #[cfg(any(test, feature = "test-support"))]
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
        let bound = |ball: &ExtentBall<T>| bound(ball).map_or(f64::INFINITY, key_hi);
        let Some(top) = self.levels.len().checked_sub(1) else {
            return over(T::zero(), &self.points);
        };
        // One block first, reached from the top by the child of the greater
        // bound: its farthest passes over most of the others.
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
        let mut far = over(T::zero(), self.block(at));
        let mut open = vec![(top, 0)];
        while let Some((level, at)) = open.pop() {
            if bound(&self.levels[level][at]) < key_lo(far) {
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
/// symbolic scalar its place in the expression, and at an interval a high
/// end that a reading of a wide box can put past every distance the box
/// holds. A dual's points are read as their values' are (DL5.3): a point
/// passed over is short of the greatest, whose tangent alone the greatest
/// has, and of points that tie it has the tangent of one read.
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
    use geom_core::{Dual64, Interval, Sym};
    use test_utils::fuzz;

    /// Whether `run` is a reading of one of `stations`, and none stands
    /// farther past the rounding of the readings: some roundoffs of the
    /// greatest number they are worked out from.
    fn assert_a_farthest_reading(
        run: f64,
        stations: &[Point3<f64>],
        locus: &Locus<f64>,
        what: &str,
    ) {
        let readings: Vec<f64> = stations.iter().map(|&p| locus.distance_below(p)).collect();
        assert!(
            readings.iter().any(|r| r.to_bits() == run.to_bits()),
            "{what}: {run} is no station's reading"
        );
        let coordinates = stations.iter().flat_map(|p| [p.x, p.y, p.z]);
        let size = coordinates.fold(1.0_f64, |m, x| m.max(x.abs()));
        let farthest = readings.iter().copied().fold(0.0, f64::max);
        let slack = 64.0 * f64::EPSILON * (size + farthest);
        assert!(
            farthest <= run + slack,
            "{what}: read {run}, and a station reads {farthest}"
        );
    }

    /// **The run read through the blocks is a station's own reading, and
    /// no station stands farther**, over random carriers of each kind and
    /// clusters of stations about them, as a face's edges lie. At
    /// `Interval`, where the stations are points and the carrier may be a
    /// box, the run's low end is the full read's bit for bit, and its high
    /// end no greater and no less than the greatest low end.
    #[test]
    fn the_run_through_the_blocks_is_the_farthest_stations_own() {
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
            let pieced = (2..=4).contains(&(trial % 7));
            let clusters = 7 + r.below(if pieced { 6 } else { 60 });
            let stations: Vec<Point3<f64>> = (0..clusters)
                .flat_map(|_| {
                    let at = c.eval(1.0) + v(&mut r, spread);
                    [(); 5].map(|()| at + v(&mut r, 0.5))
                })
                .collect();
            let what = format!("trial {trial}, {c:?}; {}", fuzz::replay());
            let locus = Locus::of(&c);
            let run = BoundaryStations(FarPoints::of(stations.clone()))
                .run_from(&EdgeLocus(locus.clone()))
                .length();
            assert_a_farthest_reading(run, &stations, &locus, &what);

            let pad = [0.0, 1e-9, 0.01][r.below(3)];
            let boxed = |x: f64| Interval::from_bounds(x - pad, x + pad);
            let locus = Locus::of(&c.fixture_at(geom_core::lift::Stated(boxed)));
            let points: Vec<_> = stations.iter().map(|p| p.map(Interval::from_f64)).collect();
            let blocks = FarPoints::of(points.clone());
            assert!(!blocks.levels.is_empty(), "{what}: points make blocks");
            let run = BoundaryStations(blocks)
                .run_from(&EdgeLocus(locus.clone()))
                .length();
            let below = points.iter().map(|&p| locus.distance_below(p));
            let whole = below.fold(Interval::zero(), Interval::max);
            assert_eq!(run.is_certified(), whole.is_certified(), "{what}");
            if whole.is_certified() {
                assert_eq!(run.lo().to_bits(), whole.lo().to_bits(), "{what}, by {pad}");
                assert!(
                    run.lo() <= run.hi() && run.hi() <= whole.hi(),
                    "{what}, by {pad}: {run:?} against {whole:?}"
                );
            }
        }
    }

    /// **A run is some station's own distance**, however far out the
    /// stations stand beside how far they stand off: forty stations up to
    /// 50 µm off a line at x = 999 m, whose balls' bounds round short of
    /// them. *Breaks if* the block reached first is not what the run
    /// starts from.
    #[test]
    fn a_run_is_some_stations_own_distance() {
        let line = Curve3::Line(Line {
            origin: Point3::new(999.0, 0.0, 0.0),
            dir: UnitVec3::squared(Vec3::new(0.0, 0.0, 1.0)),
        });
        let locus = Locus::of(&line);
        for i in 1..=500 {
            let d = f64::from(i) * 1e-7;
            let at = |s: f64| Point3::new(999.0 + d * s, 0.0, 0.0);
            let stations: Vec<_> = (0..20).flat_map(|_| [at(1.0 / 3.0), at(1.0)]).collect();
            let run = BoundaryStations(FarPoints::of(stations.clone()))
                .run_from(&EdgeLocus(locus.clone()))
                .length();
            assert!(run > 0.0, "{d} m out reads {run}");
            assert_a_farthest_reading(run, &stations, &locus, &format!("{d} m out"));
        }
    }

    /// **A bound is held against the low end of what was read**: at
    /// `Interval`, off a line held as a box 2 wide, the first block read
    /// reaches from 9 to 11 and another holds a station at 10.5, whose low
    /// end, 9.5, is the run's. *Breaks if* the high end passes a block over.
    #[test]
    fn a_wide_reading_passes_over_by_its_low_end() {
        let wide = |x: f64| Interval::from_bounds(x - 1.0, x + 1.0);
        let reading = |p: Point3<Interval>| p.x + wide(0.0);
        // The block of the greater bound reads less: its bound is loose.
        let bound = |ball: &ExtentBall<Interval>| {
            let near = ball.center().x.lo() < 10.2;
            Some(Interval::from_f64(if near { 20.0 } else { 11.5 - 0.6 }))
        };
        let at = |x: f64| Point3::new(Interval::from_f64(x), Interval::zero(), Interval::zero());
        let points = (0..64).map(|i| at(if i < 32 { 10.0 } else { 10.5 }));
        let run = FarPoints::of(points.collect()).farthest(reading, bound);
        assert_eq!((run.lo(), run.hi()), (9.5, 11.5), "{run:?}");
    }

    /// **Points that carry more than their numbers are read whole**: at the
    /// symbolic scalar and over a box the greatest is every point's, so no
    /// block is held. A dual with a tangent is held as its value is, and the
    /// greatest moves as its own point does. *Breaks if* a block is made of
    /// the first two, or a dual's blocks part from its values'.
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
        let moving = |x: f64| Dual64::new(x, 0.5 * x);
        assert!(blocked(moving), "a dual with a tangent");
        let points =
            (0..100).map(|i| Point3::new(moving(f64::from(i)), Real::zero(), Real::zero()));
        let bound = |ball: &ExtentBall<Dual64>| Some(ball.center().x + ball.radius());
        let far = FarPoints::of(points.collect()).farthest(|p| p.x, bound);
        assert_eq!((far.value, far.deriv), (99.0, 49.5));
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
            let far = FarPoints::of(stations).farthest(
                |p| {
                    read.set(read.get() + 1);
                    (p - middle).norm()
                },
                |ball| Some(ball.reach_from(middle)),
            );
            // The corner at the origin is the farthest of an even grid.
            assert_eq!(far, (middle - Point3::origin()).norm(), "{n} by {n}");
            read.get()
        };
        let (few, many) = (reads(16), reads(32));
        assert!(few * 4 <= 16 * 16 * 5, "{few} of {} read", 16 * 16 * 5);
        assert!(many < 2 * few, "{few} read at 256 rims, {many} at 1024");
    }
}
