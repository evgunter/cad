//! **How far one outline comes into another**, in the plane: what
//! [`mod@crate::release`] reads where a shadow is not convex ("By its
//! sides").
//!
//! A [`Region`] is read as the [`Side`]s of its edge, straight or an arc of less
//! than half a turn, loop after loop, each loop with the inside on its
//! left. [`Pair::reach`] bounds the widest disc that two regions have in
//! common.
//!
//! Nothing here asks whether two sides touch or cross. A stretch of one edge
//! is clear of the other region, or it is in a box about one of its sides
//! whose depth is what was read, and where it is neither it is halved.
//!
//! **A stretch is asked only about what is near it.** The sides of a region
//! are the leaves of a tree of extents, and a half of a stretch is asked about
//! no more than the whole was. Whether a point is inside is read down the same
//! tree. So an edge of `n` sides costs about `n·log n`.

use core::cell::Cell;

fn mu(k: u32) -> bool {
    crate::review_mutant() == k
}

use geom_brep::ScalarLanes;
use geom_core::{Point2, Real, Vec2, is_finite_length, mid_param};

// work-bound: floor — how often an arc is halved to tell its two sides apart
// from a place as far from its centre as it is: a half is clear of that place
const CHORDS: u32 = 56;

// work-bound: cap — the looks that two regions are given for each side of the
// one that is near the other, over every width and both ways round. Where
// they are spent and nothing else parts the two the release is `NotDecided`
const LOOKS: usize = 8_000;

/// **One side of a region's edge**, or a stretch of one.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Side<T: Real> {
    /// From one point to the other.
    Straight([Point2<T>; 2]),
    /// About `centre` from the one unit way out to the other, against the
    /// clock and by less than half a turn, somewhere in the ring between the
    /// two radii.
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

/// The angle from `a` to `b`, the short way round.
fn angle<T: ScalarLanes>(a: Vec2<T>, b: Vec2<T>) -> T {
    // atan2: turn — the angle between two directions, atan2(cross, dot)
    left(a).dot(b).atan2(a.dot(b))
}

/// The least and the greatest of `way·u` over the unit ways `u` from the one
/// `out` to the other, or wider.
fn spread<T: ScalarLanes>(out: &[Vec2<T>; 2], way: Vec2<T>) -> (T, T) {
    let most = |way: Vec2<T>| {
        // Past an end the way is not between the two.
        let past = [-left(out[0]).dot(way), left(out[1]).dot(way)];
        if past.into_iter().any(|x| x.structure_positive()) {
            out[0].dot(way).max(out[1].dot(way))
        } else {
            way.norm()
        }
    };
    (-most(-way), most(way))
}

/// The least and the greatest of each coordinate.
type Extent<T> = [(T, T); 2];

/// Whether two extents are more than `by` apart.
fn clear_of<T: ScalarLanes>(a: &Extent<T>, b: &Extent<T>, by: T) -> bool {
    a.iter().zip(b).any(|(a, b)| {
        (a.0 - b.1 - by).structure_positive() || (b.0 - a.1 - by).structure_positive()
    })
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

    /// How often it is halved before it is shorter than an eighth of `clear`.
    /// What is asked of a stretch is told apart by `clear`, and changes along
    /// it by no more than it is long. So one as short as that is as its halves
    /// are, and a stretch that is not shown by then will not be.
    fn halvings(&self, clear: T) -> Option<u32> {
        let (_, half) = self.ball()?;
        let two = T::from_f64(2.0);
        let (mut long, mut many) = (clear / T::from_f64(8.0), 0);
        while (half * two - long).structure_positive() {
            (long, many) = (long * two, many + 1);
        }
        Some(many)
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
                let (least, most) = spread(out, way);
                let on = (
                    (least * radii.0).min(least * radii.1),
                    (most * radii.0).max(most * radii.1),
                );
                sum(on, (*centre - from).dot(way))
            }
        }
    }

    fn extent(&self) -> Extent<T> {
        let (one, none) = (T::one(), T::zero());
        [Vec2::new(one, none), Vec2::new(none, one)].map(|way| self.along(Point2::origin(), way))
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
            // A point `r` out along `u` is `√(r² + d² + 2r·u·(c − x))` from a
            // place `d` from the centre `c`, which goes up and down with the
            // last term alone. So between two centres that are next to one
            // another it is known to `d` times what `u` changes by.
            Self::Round {
                centre, radii, out, ..
            } => {
                let to = *centre - x;
                let (lo, hi) = spread(out, to);
                let at = |along: T| {
                    let twice = radii.0 * along + radii.0 * along;
                    (radii.0 * radii.0 + to.dot(to) + twice)
                        .max(T::zero())
                        .sqrt()
                };
                let ring = radii.1 - radii.0;
                least = least.max(at(lo) - ring);
                most = most.min(at(hi) + ring);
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
        let [a, b] = self.ends().map(|end| end - x);
        let Self::Round { centre, radii, .. } = self else {
            return Some(angle(a, b));
        };
        // It takes up what its chord does, but from between the two. From
        // out of its ball or its circle that is less than half a turn either
        // way.
        let (middle, half) = self.ball()?;
        let off = (x - *centre).norm();
        let beyond = [(x - middle).norm() - half, off - radii.1];
        if beyond.into_iter().any(|x| x.structure_positive()) {
            return Some(angle(a, b));
        }
        if mu(55) {
            // Review: as it was at d57144bc5c4.
            let [p, q] = self.ends();
            let within = left(q - p).dot(x - p);
            if within.structure_positive() {
                return Some(angle(a, b));
            }
            if (radii.0 - off).structure_positive() && (-within).structure_positive() {
                return Some(angle(a, b) + T::pi() + T::pi());
            }
        }
        // From in its circle it is between nothing and a whole turn, and half
        // of one on the chord, where the short way round jumps from the one
        // half to the other. So it is read from the way that is opposite to
        // `a`, and nothing asks which side of the chord `x` is on. That jumps
        // only on the chord's line past its ends, out of the circle.
        if (radii.0 - off).structure_positive() {
            if mu(51) {
                let chord = angle(a, b);
                return Some(if chord.structure_positive() { chord } else { chord + T::pi() + T::pi() });
            }
            return Some(T::pi() + angle(-a, b));
        }
        let halvings = halvings.checked_sub(1)?;
        let [a, b] = self.halves()?;
        Some(a.turn(x, halvings)? + b.turn(x, halvings)?)
    }
}

/// A side as a region's edge goes along it: a straight one, or an arc in
/// pieces, in order.
#[derive(Clone, Debug)]
pub(crate) struct Drawn<T: Real> {
    pub(crate) pieces: Vec<Side<T>>,
    /// Whether the inside of the region is outside the arc's circle.
    pub(crate) hollow: bool,
}

/// A side of a region's edge, or a piece of an arc of it.
#[derive(Clone, Copy, Debug)]
struct Edge<T: Real> {
    side: Side<T>,
    /// Whether the inside of the region is outside the arc's circle.
    hollow: bool,
    /// The first piece of the arc that it is a piece of, or itself.
    whole: usize,
}

impl<T: ScalarLanes> Edge<T> {
    /// Where the region's edge comes to it and where it leaves it: an arc is
    /// kept against the clock, and a hollow one is gone along with it.
    fn ends(&self) -> [Point2<T>; 2] {
        let [a, b] = self.side.ends();
        if self.hollow { [b, a] } else { [a, b] }
    }

    /// What a box about it, no deeper than `cap`, adds to the bound for each
    /// metre that it is wide: over `πρ` the longest that a line, or an arc
    /// about its centre, can be in a disc of radius `ρ ≤ cap`. That is `2ρ`
    /// of a line, and `2r·asin(ρ/r)` of an arc of a radius `r ≥ ρ`. With
    /// `x = ρ/r`, `asin x / x` is a series in `x²` with no term below zero,
    /// and `π/2` at `x = 1`, so it is no more than `1 + (π/2 − 1)·x²`.
    fn weight(&self, cap: T) -> T {
        let two = T::from_f64(2.0);
        let straight = two / T::pi();
        match self.side {
            Side::Straight(_) => straight,
            Side::Round { radii, .. } => {
                let least = radii.0 - cap;
                if mu(22) {
                    return straight;
                }
                if !(least - cap).structure_positive() {
                    return if mu(23) { T::one() } else { two };
                }
                let x = cap / least;
                straight + (T::one() - straight) * x.powi(2)
            }
        }
    }
}

/// Some sides that follow one another, or some whole loops.
#[derive(Clone, Debug)]
struct Node<T: Real> {
    extent: Extent<T>,
    /// Where the first starts and the last ends; `None` of whole loops.
    ends: Option<[Point2<T>; 2]>,
    /// The two halves, or the one side.
    of: Result<[usize; 2], usize>,
}

/// How much two regions may still be looked at.
struct Work(Cell<usize>);

impl Work {
    fn spend(&self, looks: usize) -> Option<()> {
        self.0.set(self.0.get().checked_sub(looks)?);
        Some(())
    }
}

/// **A region of the plane**, by every side of its edge.
#[derive(Clone, Debug)]
pub(crate) struct Region<T: Real> {
    edges: Vec<Edge<T>>,
    /// Each node after those that it is made of, the last of them all of it.
    nodes: Vec<Node<T>>,
    /// The most that a side ends from where the next one starts.
    gap: T,
}

impl<T: ScalarLanes> Region<T> {
    /// The loops, each with its sides in order and the inside on the left.
    pub(crate) fn new(loops: Vec<Vec<Drawn<T>>>) -> Self {
        let mut all = Self {
            edges: Vec::new(),
            nodes: Vec::new(),
            gap: T::zero(),
        };
        let mut roots = Vec::new();
        for sides in loops {
            let first = all.edges.len();
            for Drawn { pieces, hollow } in sides {
                let whole = all.edges.len();
                all.edges.extend(pieces.into_iter().map(|side| Edge {
                    side,
                    hollow,
                    whole,
                }));
            }
            let many = all.edges.len() - first;
            let mut row = Vec::with_capacity(many);
            for k in first..first + many {
                let next = &all.edges[first + (k + 1 - first) % many];
                let ends = all.edges[k].ends();
                all.gap = (all.gap).max((next.ends()[0] - ends[1]).norm());
                // The ends are put in as they are read, and not as an arc's
                // extent has them: the line between them is never seen from
                // on it by what is out of the extent ([`Self::holds`]).
                let mut extent = all.edges[k].side.extent();
                for end in ends {
                    for (on, x) in extent.iter_mut().zip([end.x, end.y]) {
                        *on = (on.0.min(x), on.1.max(x));
                    }
                }
                all.nodes.push(Node {
                    extent,
                    ends: Some(ends),
                    of: Err(k),
                });
                row.push(all.nodes.len() - 1);
            }
            if let Some(root) = all.joined(row) {
                all.nodes[root].ends = None;
                roots.push(root);
            }
        }
        all.joined(roots);
        all
    }

    /// Joins the nodes of `row`, each next to the one that follows it.
    fn joined(&mut self, mut row: Vec<usize>) -> Option<usize> {
        while row.len() > 1 {
            row = (row.chunks(2))
                .map(|pair| {
                    let &[a, b] = pair else {
                        return pair[0];
                    };
                    let (one, two) = (&self.nodes[a], &self.nodes[b]);
                    let wide = |k: usize| {
                        let (m, n) = (one.extent[k], two.extent[k]);
                        (m.0.min(n.0), m.1.max(n.1))
                    };
                    let node = Node {
                        extent: [wide(0), wide(1)],
                        ends: one.ends.zip(two.ends).map(|(a, b)| [a[0], b[1]]),
                        of: Ok([a, b]),
                    };
                    self.nodes.push(node);
                    self.nodes.len() - 1
                })
                .collect();
        }
        row.pop()
    }

    /// The sides whose extents are no more than `by` from this one.
    fn reached(&self, extent: &Extent<T>, by: T, work: &Work) -> Option<Vec<usize>> {
        let mut found = Vec::new();
        let mut open: Vec<usize> = self.nodes.len().checked_sub(1).into_iter().collect();
        while let Some(k) = open.pop() {
            work.spend(1)?;
            let node = &self.nodes[k];
            if clear_of(&node.extent, extent, by) {
                continue;
            }
            match node.of {
                Ok(halves) => open.extend(halves),
                Err(side) => found.push(side),
            }
        }
        Some(found)
    }

    /// For each of `near`, in order, those of them whose boxes one disc of a
    /// radius of `cap` can meet with its own box, itself too and one piece of
    /// each arc: places in `near`.
    fn met_together(&self, near: &[usize], cap: T, work: &Work) -> Option<Vec<Vec<usize>>> {
        // The disc is two of `cap` across. A box is no deeper than 1.5 where
        // `out` is no more than half of it, and runs on as far, so no place in
        // it is as much as 3 from the side ([`Pair::covered`]).
        let by = cap * T::from_f64(if mu(20) { 4.0 } else if mu(21) { 2.0 } else { 8.0 });
        let mut all = Vec::with_capacity(near.len());
        for &k in near {
            let side = &self.edges[k].side;
            let about = self.reached(&side.extent(), by, work)?;
            let [about, _] = self.sift(&about, side, [by; 2], work)?;
            let mut about: Vec<usize> = (about.into_iter())
                .filter_map(|k| near.binary_search(&k).ok())
                .collect();
            about.sort_unstable();
            about.dedup_by_key(|at| self.edges[near[*at]].whole);
            if mu(27) {
                about.retain(|&at| self.edges[near[at]].whole == self.edges[k].whole);
            }
            all.push(about);
        }
        Some(all)
    }

    /// Whether `x` is inside, by how often the edge goes round it; `None`
    /// where it is too near to tell.
    ///
    /// A side is let be for what this says of its middle, so no reading here
    /// is near a jump from one answer to another but where `x` is on the edge.
    fn holds(&self, x: Point2<T>, work: &Work) -> Option<bool> {
        let place = [(x.x, x.x), (x.y, x.y)];
        let mut turned = T::zero();
        let mut open: Vec<usize> = self.nodes.len().checked_sub(1).into_iter().collect();
        while let Some(k) = open.pop() {
            work.spend(1)?;
            let node = &self.nodes[k];
            // From out of its extent some of the edge takes up what the line
            // between its two ends does, and a loop nothing.
            if clear_of(&node.extent, &place, T::zero()) {
                if let Some([a, b]) = node.ends.filter(|_| !mu(29)) {
                    turned = turned + angle(a - x, b - x);
                }
                continue;
            }
            match node.of {
                Ok(halves) => open.extend(halves),
                Err(k) => {
                    let edge = &self.edges[k];
                    let turn = edge.side.turn(x, CHORDS)?;
                    turned = if edge.hollow {
                        turned - turn
                    } else {
                        turned + turn
                    };
                }
            }
        }
        // Nothing, or a whole turn against the clock: the inside is on the
        // left. Anything else was read wrongly.
        let is = |turns: T| (T::from_f64(3.0) - (turned - turns).abs()).structure_positive();
        if is(T::zero()) {
            Some(false)
        } else {
            (is(T::pi() + T::pi()) || mu(54)).then_some(true)
        }
    }

    /// Those of `near` that `x` is not `by` clear of, and those of them that
    /// it is not `clear` of.
    fn sift(
        &self,
        near: &[usize],
        x: &Side<T>,
        [by, clear]: [T; 2],
        work: &Work,
    ) -> Option<[Vec<usize>; 2]> {
        work.spend(near.len())?;
        let (mut far, mut close) = (Vec::new(), Vec::new());
        for &k in near {
            let apart = self.edges[k].side.apart(x);
            let past = |by: T| apart.is_some_and(|apart| (apart - by).structure_positive());
            if !past(by) {
                far.push(k);
                if !past(clear) {
                    close.push(k);
                }
            }
        }
        Some([far, close])
    }
}

impl Region<f64> {
    /// Review: the ends and the middle of each piece.
    #[allow(dead_code, clippy::unwrap_used)]
    pub(crate) fn review_edges(&self) -> Vec<([[f64; 2]; 2], [f64; 2])> {
        let of = |x: Point2<f64>| [x.x, x.y];
        let one = |e: &Edge<f64>| (e.side.ends().map(of), of(e.side.middle().unwrap()));
        self.edges.iter().map(one).collect()
    }

    /// Review: [`Self::holds`].
    #[allow(dead_code)]
    pub(crate) fn review_holds(&self, x: [f64; 2]) -> Option<bool> {
        self.holds(Point2::new(x[0], x[1]), &Work(Cell::new(usize::MAX)))
    }
}

/// The box about a side.
#[derive(Clone, Copy, Debug)]
struct Boxed<T: Real> {
    /// Which side.
    at: usize,
    edge: Edge<T>,
    /// How deep it is, inward.
    deep: T,
    /// How far it runs on past each end.
    past: [T; 2],
}

impl<T: ScalarLanes> Boxed<T> {
    /// The least one: as deep as it reaches out, and as far on past both
    /// ends, so that the side is inside it.
    fn least(region: &Region<T>, at: usize, out: T) -> Self {
        Self {
            at,
            edge: region.edges[at],
            deep: out,
            past: [out; 2],
        }
    }

    /// How far inward `x` is from the side's line or circle, from least to
    /// greatest, and how far past each of its ends. `None` of what may be on
    /// the far side of an arc's centre: some of that is past neither end by
    /// more than the box of a short arc runs on.
    fn place(&self, x: &Side<T>) -> Option<((T, T), [T; 2])> {
        Some(match &self.edge.side {
            Side::Straight([a, b]) => {
                let way = unit(*b - *a)?;
                let (from, to) = x.along(*a, way);
                (x.along(*a, left(way)), [-from, to - (*b - *a).norm()])
            }
            Side::Round {
                centre, radii, out, ..
            } => {
                let ahead = x.along(*centre, unit(out[0] + out[1])?).0;
                (mu(52) || ahead.structure_positive()).then_some(())?;
                let (near, far) = x.away(*centre)?;
                let inward = if self.edge.hollow {
                    (near - radii.1, far - radii.0)
                } else {
                    (radii.0 - far, radii.1 - near)
                };
                let past = [left(out[0]), -left(out[1])].map(|way| -x.along(*centre, way).0);
                (inward, past)
            }
        })
    }

    /// How deep it can be made, short of the arc's own centre.
    fn room(&self, cap: T) -> T {
        match self.edge.side {
            Side::Round { radii, .. } if !self.edge.hollow => cap.min(radii.0 * T::from_f64(0.75)),
            _ => cap,
        }
    }

    /// What it adds to the bound. An arc's pieces are as deep as one another,
    /// and in one ring, so any one of them adds what all do.
    fn takes(&self, out: T, cap: T) -> T {
        let slack = match self.edge.side {
            Side::Straight(_) => T::zero(),
            Side::Round { .. } if mu(33) => T::zero(),
            Side::Round { radii, .. } => radii.1 - radii.0,
        };
        (self.deep + if mu(40) { T::zero() } else { out } + slack) * self.edge.weight(cap)
    }

    /// Whether `x` is inside it, by `clear` on every side.
    fn holds(&self, x: &Side<T>, (out, clear): (T, T)) -> bool {
        self.place(x).is_some_and(|((lo, hi), past)| {
            let room = [
                lo + out,
                self.deep - hi,
                self.past[0] - past[0],
                self.past[1] - past[1],
            ];
            room.into_iter()
                .all(|room| (room - clear).structure_positive())
        })
    }

    /// Its own four sides, a round one run on past the corners. `None` where
    /// it runs on by much of an arc's least radius, or its round ones by as
    /// much as half a turn.
    fn sides(&self, out: T) -> Option<[Side<T>; 4]> {
        Some(match &self.edge.side {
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
                let (low, high) = if self.edge.hollow {
                    (radii.0 - out, radii.1 + self.deep)
                } else {
                    (radii.0 - self.deep, radii.1 + out)
                };
                let two = T::from_f64(2.0);
                // `atan 2x` is more than `asin x` up to `x = √¾`.
                let most = low * T::from_f64(0.75);
                let short = |past: &T| (most - *past).structure_positive();
                if !(low.structure_positive() && self.past.iter().all(short)) {
                    return None;
                }
                let on = [-left(ways[0]), left(ways[1])];
                // By more than the box runs on at its least radius.
                let run = |k: usize| unit(ways[k] + on[k] * (two * self.past[k] / low));
                let ends = [run(0)?, run(1)?];
                // Each is less than a quarter turn past a side of less than
                // half a turn, so all of it is less than a whole one.
                if !mu(53) && !left(ends[0]).dot(ends[1]).structure_positive() {
                    return None;
                }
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

/// **Two regions, and the sides of each that are near the other**: every
/// other side is out of the other region and well clear of its edge.
pub(crate) struct Pair<'a, T: Real> {
    of: [&'a Region<T>; 2],
    near: [Vec<usize>; 2],
    /// For each of `near` the sides, itself too and one piece of each arc,
    /// whose boxes a disc that meets its box can meet: places in `near`.
    about: [Vec<Vec<usize>>; 2],
    cap: T,
    work: Work,
}

impl<'a, T: ScalarLanes> Pair<'a, T> {
    /// No box is to be deeper than `cap`. `None` where a side of the one is
    /// inside the other, and deeper than any box.
    pub(crate) fn new(a: &'a Region<T>, b: &'a Region<T>, cap: T) -> Option<Self> {
        let of = [a, b];
        let all = LOOKS * (a.edges.len() + b.edges.len());
        let work = Work(Cell::new(all));
        let near = |one: &Region<T>, other: &Region<T>| {
            let far = Self::far(cap);
            let mut near = Vec::new();
            for k in one.reached(&other.nodes.last()?.extent, far, &work)? {
                let side = &one.edges[k].side;
                let by = other.reached(&side.extent(), far, &work)?;
                let [by, _] = other.sift(&by, side, [far; 2], &work)?;
                match by.is_empty().then(|| other.holds(side.middle()?, &work)) {
                    Some(Some(true)) if !mu(25) => return None,
                    Some(Some(true)) => {}
                    Some(Some(false)) => {}
                    _ => near.push(k),
                }
            }
            near.sort_unstable();
            Some(near)
        };
        let near = [near(a, b)?, near(b, a)?];
        let about = [
            a.met_together(&near[0], cap, &work)?,
            b.met_together(&near[1], cap, &work)?,
        ];
        let many = near[0].len() + near[1].len();
        let looked = all - work.0.get();
        work.0.set((LOOKS * many.max(1)).saturating_sub(looked));
        Some(Self {
            of,
            near,
            about,
            cap,
            work,
        })
    }

    /// How far a side that gets no box is from the other region: past where
    /// any box of a side next to it comes.
    fn far(cap: T) -> T {
        cap * T::from_f64(if mu(24) { 0.3 } else { 3.0 })
    }

    /// The most that the boxes which one disc meets add up to, where each of
    /// `near` adds `each`.
    fn most(&self, which: usize, each: impl Fn(usize) -> T) -> T {
        let sum = |about: &Vec<usize>| about.iter().fold(T::zero(), |all, &at| all + each(at));
        (self.about[which].iter().map(sum)).fold(T::zero(), T::max)
    }

    /// What boxes about the sides of this one add to the bound for each metre
    /// that all are wide.
    fn weight(&self, which: usize) -> T {
        let edge = |at: usize| &self.of[which].edges[self.near[which][at]];
        self.most(which, |at| edge(at).weight(self.cap))
    }

    /// The best bound ([`Self::covered`]) that the sides of either give, by
    /// boxes of a few widths. None better than `enough` is sought.
    pub(crate) fn reach(&self, enough: T) -> Option<T> {
        let mut best = None::<T>;
        for which in [1, 0] {
            let weight = self.weight(which).max(T::one());
            // Of `enough` the boxes of two outlines along one line take half,
            // and at the widest 3/8 of the cap, so that two such pairs are
            // within it.
            let least = enough / (weight * T::from_f64(4.0));
            let most = self.cap * T::from_f64(3.0 / 16.0) / weight;
            let wider = [1, 16, 256].map(|more| least * T::integer(more));
            let wider = (wider.into_iter())
                .filter(|&out| (most - out).structure_positive())
                .chain([most]);
            let read = |out| self.covered(which, out);
            if let Some(reach) = wider.into_iter().find_map(read) {
                best = Some(best.map_or(reach, |best| best.min(reach)));
            }
            if best.is_some_and(|best| (enough - best).structure_positive()) {
                break;
            }
        }
        best
    }

    /// **How far from a point that is not in both a point in both can be**,
    /// from above, for a disc no wider than `cap`: the sides of `which` are
    /// boxed, and every point in both is in a box. `None` where that is not
    /// shown, or a disc can meet boxes that add up to more than `cap`. `out` is
    /// how far they reach out, and by which a depth is rounded up.
    ///
    /// The argument is in [`mod@crate::release`]'s docs ("By its sides").
    fn covered(&self, which: usize, out: T) -> Option<T> {
        let (a, b) = (self.of[1 - which], self.of[which]);
        let clear = out * T::from_f64(0.125);
        if !(self.cap * T::from_f64(0.5) - out).structure_positive() {
            return None;
        }
        // No place that is clear of two sides is between them.
        if [a, b]
            .into_iter()
            .any(|all| !(clear - all.gap).structure_positive())
        {
            return None;
        }
        let mut slots = vec![None; b.edges.len()];
        let boxes: Vec<_> = (self.near[which].iter())
            .map(|&k| Boxed::least(b, k, out))
            .collect();
        for (slot, at) in boxes.iter().enumerate() {
            slots[at.at] = Some(slot);
        }
        let mut read = Reading {
            a,
            b,
            boxes,
            slots,
            cap: self.cap,
            out,
            clear,
            work: &self.work,
        };
        for &k in &self.near[1 - which] {
            let side = &a.edges[k].side;
            let near = b.reached(&side.extent(), self.cap, &self.work)?;
            read.box_in(side, &near, side.halvings(clear)?)?;
        }
        let reach = self.most(which, |at| read.boxes[at].takes(out, self.cap));
        // Boxes that take more than all may are of no use.
        if (reach - self.cap).structure_positive() {
            return None;
        }
        for slot in 0..read.boxes.len() {
            for (nth, side) in read.boxes[slot].sides(out)?.into_iter().enumerate() {
                if mu(38) && nth > 1 || mu(39) && nth == 1 {
                    continue;
                }
                let extent = side.extent();
                let near = [
                    a.reached(&extent, clear, &self.work)?,
                    b.reached(&extent, Self::far(self.cap), &self.work)?,
                ];
                let near = [&near[0][..], &near[1]];
                read.keep_out((slot, &side), near, side.halvings(clear)?)?;
            }
        }
        Some(reach)
    }
}

/// One reading of `a` against the boxes about the sides of `b`.
struct Reading<'a, T: Real> {
    a: &'a Region<T>,
    b: &'a Region<T>,
    /// In the order of the sides.
    boxes: Vec<Boxed<T>>,
    /// Which box is about each side of `b`.
    slots: Vec<Option<usize>>,
    cap: T,
    out: T,
    /// How far apart two things are where they are read as apart.
    clear: T,
    work: &'a Work,
}

impl<T: ScalarLanes> Reading<'_, T> {
    /// Shows every point of `x`, a stretch of `a`'s edge, to be out of `b` or
    /// in a box, and makes that box as deep as it takes. `near` are the sides
    /// whose boxes could hold some of it.
    fn box_in(&mut self, x: &Side<T>, near: &[usize], halvings: u32) -> Option<()> {
        self.work.spend(1)?;
        let [near, close] = self.b.sift(near, x, [self.cap, self.clear], self.work)?;
        if close.is_empty() {
            match self.b.holds(x.middle()?, self.work) {
                Some(false) => return Some(()),
                // In `b`, and deeper than any box.
                Some(true) if near.is_empty() => return mu(36).then_some(()),
                _ => {}
            }
        }
        let half = self.out * T::from_f64(0.5);
        // The box that grows least by it.
        let mut best = None::<(usize, T, [T; 2], T)>;
        for slot in near.iter().filter_map(|&k| self.slots[k]) {
            let at = &self.boxes[slot];
            let Some(((lo, hi), past)) = at.place(x) else {
                continue;
            };
            let room = [
                lo + half,
                at.room(self.cap) - hi,
                self.cap - past[0],
                self.cap - past[1],
            ];
            if !room.into_iter().all(|room| room.structure_positive()) {
                continue;
            }
            let deep = hi.max(T::zero()) + self.out;
            let more = (deep - at.deep).max(T::zero()) * at.edge.weight(self.cap);
            let less = best.is_none_or(|(.., least)| (least - more).structure_positive());
            if less {
                best = Some((slot, deep, past, more));
            }
        }
        if let Some((slot, deep, past, _)) = best {
            let whole = self.boxes[slot].edge.whole;
            let of_it = |at: &&mut Boxed<T>| at.edge.whole == whole;
            let (before, after) = self.boxes.split_at_mut(slot);
            for at in (before.iter_mut().rev().take_while(of_it))
                .chain(after.iter_mut().take_while(of_it))
            {
                at.deep = at.deep.max(deep);
                if mu(30) {
                    break;
                }
            }
            let runs = &mut self.boxes[slot].past;
            for (run, past) in runs.iter_mut().zip(past) {
                *run = run.max(past + self.out);
            }
            return Some(());
        }
        if mu(37) && halvings == 0 {
            return Some(());
        }
        let halvings = halvings.checked_sub(1)?;
        for half in x.halves()? {
            self.box_in(&half, &near, halvings)?;
        }
        Some(())
    }

    /// Shows every point of `x`, a stretch of a side of the box `slot`, to be
    /// out of `b`, in the inside of another box, or out of `a`.
    fn keep_out(
        &self,
        (slot, x): (usize, &Side<T>),
        [by_a, by_b]: [&[usize]; 2],
        halvings: u32,
    ) -> Option<()> {
        if mu(26) && self.work.0.get() < 2_000 {
            return Some(());
        }
        self.work.spend(1)?;
        let far = Pair::far(self.cap);
        let [by_b, close] = self.b.sift(by_b, x, [far, self.clear], self.work)?;
        let mut boxes = by_b.iter().filter_map(|&k| self.slots[k]);
        let clear = (self.out, self.clear);
        if boxes.any(|other| other != slot && self.boxes[other].holds(x, clear)) {
            return Some(());
        }
        let middle = x.middle()?;
        let out_of = |all: &Region<T>, close: &[usize]| {
            close.is_empty() && all.holds(middle, self.work) == Some(false)
        };
        if out_of(self.b, &close) {
            return Some(());
        }
        let [by_a, close] = self.a.sift(by_a, x, [self.clear; 2], self.work)?;
        if out_of(self.a, &close) {
            return Some(());
        }
        if mu(28) && halvings == 0 {
            return Some(());
        }
        let halvings = halvings.checked_sub(1)?;
        for half in x.halves()? {
            self.keep_out((slot, &half), [&by_a, &by_b], halvings)?;
        }
        Some(())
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

    fn drawn<T: ScalarLanes>(loops: &[Loop]) -> Vec<Vec<Drawn<T>>> {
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
        loops.iter().map(read).collect()
    }

    fn region<T: ScalarLanes>(loops: &[Loop]) -> Region<T> {
        Region::new(drawn(loops))
    }

    /// What boxes about the second one's sides say.
    fn covered<T: ScalarLanes>(a: &Region<T>, b: &Region<T>, (cap, out): (T, T)) -> Option<T> {
        Pair::new(a, b, cap)?.covered(1, out)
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

    /// What is said of the two on `f64`, where it is on intervals too, each
    /// held to the widest disc in both. Of a stretch that is just as deep as a
    /// box may be, one lane can take the whole and the other its halves.
    #[track_caller]
    fn asked(name: &str, a: &[Loop], b: &[Loop], rng: &mut Rng) -> Option<f64> {
        let truly = widest(a, b, rng, test_utils::fuzz::scaled(40));
        let said = covered(&region::<f64>(a), &region(b), (CAP, OUT));
        let wide = [CAP, OUT].map(Interval::from_f64);
        let wide = covered(&region::<Interval>(a), &region(b), (wide[0], wide[1]));
        for said in said.into_iter().chain(wide.map(|wide| wide.lo())) {
            assert!(
                said >= truly,
                "{name}: {said}, and a disc of {truly} in both"
            );
        }
        said.filter(|_| wide.is_some())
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
            let mut all = drawn::<Interval>(loops);
            for side in all.iter_mut().flatten().flat_map(|at| &mut at.pieces) {
                let read: Vec<&mut Interval> = match side {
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
                if let Side::Round { out, of, .. } = side {
                    *out = of.0;
                }
            }
            Region::new(all)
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
            assert_eq!(covered(&region::<f64>(&a), &region(&b), (CAP, OUT)), None);
        }
        // A convex one, all of whose boxes' sides start out of it.
        let square = rect([-1.0, 1.0], [-1.0, 1.0]);
        assert_eq!(
            covered(&region::<f64>(&over), &region(&[square]), (CAP, OUT)),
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
        // Whichever side comes first.
        for start in 0..rooms.len() {
            let mut rooms = rooms.clone();
            rooms.rotate_left(start);
            for (a, b) in [([one.clone()], [rooms.clone()]), ([rooms], [one.clone()])] {
                assert_eq!(covered(&region::<f64>(&a), &region(&b), (CAP, OUT)), None);
            }
        }
        // Two squares, the one a little within a square and the other within a
        // hole: every side of both is near, and one of the two is covered.
        let square = |x: f64, h: f64| rect([x - h, x + h], [-h, h]);
        let a = [
            square(0.0, 1.01),
            square(5.0, 2.0),
            hole(&square(5.0, 1.01)),
        ];
        let mut b = [square(0.0, 1.0), square(5.0, 1.0)];
        for _ in 0..2 {
            assert_eq!(covered(&region::<f64>(&a), &region(&b), (CAP, OUT)), None);
            b.reverse();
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
            covered(&region::<f64>(&over), &region(&[cut]), (CAP, OUT)),
            None
        );
        // One clear of the other costs what the boxes are.
        let far = vec![moved(&l, [3.0, 0.0])];
        assert!(covered(&region::<f64>(&far), &region(&[l]), (CAP, OUT)).unwrap() < 0.01);
    }

    /// Every side is in the inside of its own box, its ends too, so that what
    /// the boxes leave of an outline has none of its sides on its edge.
    #[test]
    fn a_side_is_inside_its_box() {
        for (name, shape) in shapes() {
            let all = region::<f64>(&[shape]);
            for k in 0..all.edges.len() {
                let at = Boxed::least(&all, k, OUT);
                assert!(at.holds(&at.edge.side, (OUT, OUT / 8.0)), "{name}: {at:?}");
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

    /// Half a disc off its hole goes into the round side by as much, wherever
    /// along it, and into the flat one by nothing, and of a whole one's two
    /// halves into one: what is said is what the two boxes are charged, and
    /// more where one takes a bit of what the other could, beside a corner.
    #[test]
    fn an_arc_is_charged_for_the_deepest_of_it() {
        let turn = core::f64::consts::PI;
        let two = 2.0 / turn;
        for (cap, radius, other) in [
            (CAP, 1.0, 0.0),
            (CAP, 1.0, turn),
            (CAP, 0.15, turn),
            (1e-6, 1.0, 0.0),
            (1e-9, 1.0, 0.0),
        ] {
            let out = cap / 1e3;
            // At least the longest arc in a disc of the cap.
            let round = if radius > 3.0 * cap {
                two + (1.0 - two) * (cap / (radius - cap)).powi(2)
            } else {
                2.0
            };
            let next = if other == 0.0 { two } else { round };
            let shape = vec![([0.0, -radius], turn), ([0.0, radius], other)];
            for way in [-1.3_f64, -0.6, 0.1, 0.6, 1.3] {
                for off in [0.0, 0.05, if radius > 3.0 * cap { 0.3 } else { 0.1 }] {
                    let far = off * cap;
                    let boss = vec![moved(&shape, [far * way.cos(), far * way.sin()])];
                    let around = plate(&shape);
                    let want = round * (far + 2.0 * out) + next * 2.0 * out;
                    for (a, b) in [(&boss, &around), (&around, &boss)] {
                        let said = covered(&region::<f64>(a), &region(b), (cap, out));
                        assert!(
                            said.is_some_and(|said| said > want - 0.1 * out && said < 2.0 * want),
                            "{radius} at {cap}, off by {off} at {way}: {said:?}, not {want}"
                        );
                    }
                }
            }
        }
    }

    /// What is off its hole by a part of a tolerance is read at a tolerance a
    /// body has, by arcs as by lines, on either lane.
    #[test]
    fn a_boss_off_its_hole_is_read_at_a_real_tolerance() {
        fn reach<T: ScalarLanes>(a: &[Loop], b: &[Loop], cap: f64) -> Option<T> {
            let cap = T::from_f64(cap);
            Pair::new(&region::<T>(a), &region(b), cap)?.reach(cap * T::from_f64(0.5))
        }
        for (name, shape) in shapes() {
            for cap in [1e-6, 1e-9] {
                for off in [0.0, 0.01, 0.3] {
                    let boss = vec![moved(&shape, [0.8 * off * cap, 0.6 * off * cap])];
                    let around = plate(&shape);
                    let said = [
                        reach::<f64>(&boss, &around, cap),
                        reach::<Interval>(&boss, &around, cap).map(|said| said.hi()),
                    ];
                    assert!(
                        said.into_iter().all(|said| said.is_some_and(|x| x < cap)),
                        "{name} off by {off} of {cap}: {said:?}"
                    );
                }
            }
        }
    }

    /// How often two are looked at for each side near the other.
    fn looks(a: &Region<f64>, b: &Region<f64>, [cap, enough]: [f64; 2]) -> (Option<f64>, usize) {
        let pair = Pair::new(a, b, cap).unwrap();
        let said = pair.reach(enough);
        let near = pair.near[0].len() + pair.near[1].len();
        (said, LOOKS - pair.work.0.get() / near)
    }

    /// The work for a side does not grow with how many there are: each of
    /// many Ls through one plate, and a comb of more and more teeth.
    #[test]
    fn a_side_is_asked_about_what_is_near_it() {
        let cap = 1e-9;
        let l = shapes().remove(0).1;
        for many in [2, 8, 12] {
            let at = |k: i32| moved(&l, [f64::from(3 * (k % many)), f64::from(3 * (k / many))]);
            let ls: Vec<Loop> = (0..many * many).map(at).collect();
            let wide = f64::from(3 * many);
            let mut plate = vec![rect([-1.0, wide], [-1.0, wide])];
            plate.extend(ls.iter().map(hole));
            let plate = region(&plate);
            let share = cap / f64::from(16 * many * many);
            for l in ls {
                let (said, looked) = looks(&region(&[l]), &plate, [cap, share]);
                assert!(said.is_some_and(|said| said < share), "{many}: {said:?}");
                assert!(looked < 4_000, "{many}: {looked} looks a side");
            }
        }
        for teeth in [12, 50, 200] {
            let mut comb = vec![[1.0, -0.6], [1.0, 0.0]];
            let pitch = 2.0 / f64::from(teeth);
            for k in (0..teeth).rev() {
                let [from, to] = [0.3, 0.7].map(|x| (f64::from(k) + x) * pitch - 1.0);
                comb.extend([[to, 0.0], [to, 0.6], [from, 0.6], [from, 0.0]]);
            }
            comb.extend([[-1.0, 0.0], [-1.0, -0.6]]);
            let comb = straight(&comb);
            let around = region(&plate(&comb));
            // On its hole, off it by what is within the cap and by what is not.
            for (off, most) in [(0.0, 3_000), (0.3, 5_000), (3.0, 1_000)] {
                let boss = region(&[moved(&comb, [0.8 * off * cap, 0.6 * off * cap])]);
                if off < 1.0 {
                    let (said, looked) = looks(&boss, &around, [cap, cap / 2.0]);
                    assert!(said.is_some_and(|said| said < cap), "{teeth}: {said:?}");
                    assert!(looked < most, "{teeth} off by {off}: {looked} looks a side");
                } else if let Some(pair) = Pair::new(&boss, &around, cap) {
                    let all = pair.work.0.get();
                    assert_eq!(pair.reach(cap / 2.0), None);
                    let looked = (all - pair.work.0.get()) / comb.len();
                    assert!(looked < most, "{teeth} off by {off}: {looked} looks a side");
                }
            }
        }
    }

    /// A disc that only just reaches two boxes, each at a corner or in the
    /// middle of a side of it and from either side of the disc, is charged for
    /// both. The boxes are as deep and run on as far as any does.
    #[test]
    fn a_disc_is_charged_for_every_box_that_it_reaches() {
        let c = CAP;
        let most = 1.5 * c;
        let tip = straight(&[[0.0, 0.0], [4.0 * c, 0.0], [2.0 * c, 9.0 * c]]);
        // An arc and its chord, boxed about the first piece of the arc.
        let (radius, turn) = (6.0 * c, 1.5);
        let on = |r: f64, t: f64| [r * t.cos(), r * t.sin()];
        let bow = vec![(on(radius, 0.0), turn), (on(radius, turn), 0.0)];
        let low = radius - most;
        let foot = (low * low - most * most).sqrt();
        // The outline, the piece, a place on the edge of its box, and the way
        // out of the box from there.
        let reached = [
            (&tip, 0, [2.0 * c, most], [0.0, 1.0]),
            (&tip, 0, [4.0 * c + most, c], [1.0, 0.0]),
            (&tip, 0, [4.0 * c + most, most], [1.0, 1.0]),
            (&tip, 0, [-most, most], [-1.0, 1.0]),
            (&bow, 0, on(low, 0.1), [-1.0, -0.1]),
            (&bow, 0, [foot, -most], [-1.0, -1.0]),
        ];
        // Moved so that the place is on the disc about the origin, at `t`.
        let put = |(shape, piece, at, out): (&Loop, usize, [f64; 2], [f64; 2]), t: f64| {
            let by = t + core::f64::consts::PI - out[1].atan2(out[0]);
            let ([sin, cos], [x, y]) = ([by.sin(), by.cos()], at);
            let at = [x * cos - y * sin, x * sin + y * cos];
            let to = [c * t.cos() - at[0], c * t.sin() - at[1]];
            (moved(&turned(shape, by), to), piece)
        };
        for one in reached {
            for other in reached {
                for t in [0.0, 0.7, 2.0] {
                    let (a, k) = put(one, t);
                    let (b, m) = put(other, t + core::f64::consts::PI);
                    let pieces = region::<f64>(std::slice::from_ref(&a)).edges.len();
                    let both = region::<f64>(&[a, b]);
                    let ends = [(k, t), (pieces + m, t + core::f64::consts::PI)];
                    for (k, t) in ends {
                        let at = Boxed {
                            at: k,
                            edge: both.edges[k],
                            deep: most,
                            past: [most; 2],
                        };
                        // The disc does reach it, and no more than that.
                        let reaches = |r: f64| {
                            let x = Point2::new(r * t.cos(), r * t.sin());
                            at.holds(&Side::Straight([x, x]), (OUT, 0.0))
                        };
                        assert!(reaches(1.001 * c) && !reaches(0.999 * c), "{at:?}");
                    }
                    let near: Vec<usize> = (0..both.edges.len()).collect();
                    let work = Work(Cell::new(LOOKS));
                    let about = both.met_together(&near, c, &work).unwrap();
                    let [k, m] = ends.map(|(k, _)| k);
                    for (one, other) in [(k, m), (m, k)] {
                        let whole = both.edges[other].whole;
                        let charged = about[one].iter().any(|&at| both.edges[at].whole == whole);
                        assert!(charged, "{one} and {other} of {:?}", both.edges);
                    }
                }
            }
        }
    }

    /// A whole disc in this many pieces.
    fn disc([x, y]: [f64; 2], radius: f64, many: u32) -> Vec<Vec<Drawn<f64>>> {
        let way = |k: u32| {
            let t = core::f64::consts::TAU * f64::from(k) / f64::from(many);
            Vec2::new(t.cos(), t.sin())
        };
        let piece = |k| Side::round(Point2::new(x, y), (radius, radius), [way(k), way(k + 1)]);
        let pieces = (0..many).map(piece).collect();
        let hollow = false;
        vec![vec![Drawn { pieces, hollow }]]
    }

    /// Whether a place is inside does not turn on which side of a chord it is
    /// read to be on: of the places with two decimals on the chords of a disc,
    /// and of those on the line between the two ends of any stretch of an
    /// outline that is asked about as one.
    #[test]
    fn a_place_on_a_chord_is_read_as_any_other() {
        let mut rng = test_utils::fuzz::start("shadow_on_a_chord");
        let work = Work(Cell::new(usize::MAX));
        let c = |k: i32| f64::from(k) / 100.0;
        for _ in 0..test_utils::fuzz::scaled(60) {
            let mut draw = |from: i32, many: usize| from + rng.below(many) as i32;
            let (x, y, r) = (draw(-200, 400), draw(-200, 400), draw(10, 190));
            let all = Region::new(disc([c(x), c(y)], c(r), 4));
            for u in (1 - r)..r {
                for v in [r - u.abs(), u.abs() - r] {
                    // Its corners are on the circle.
                    if u != 0 {
                        let at = Point2::new(c(x + u), c(y + v));
                        let said = all.holds(at, &work);
                        assert_eq!(said, Some(true), "{at:?} in {r} about {x}, {y}");
                    }
                }
            }
        }
        for (name, shape) in shapes() {
            let by = [0, 1].map(|_| c(rng.below(400) as i32 - 200));
            let shape = moved(&shape, by);
            for loops in [
                vec![shape.clone()],
                vec![moved(&plate(&shape)[0], by), hole(&shape)],
            ] {
                let all = region::<f64>(&loops);
                for [a, b] in all.nodes.iter().filter_map(|node| node.ends) {
                    for k in 1..8 {
                        let at = a + (b - a) * (f64::from(k) / 8.0);
                        let (inside, near) = stands(&loops, [at.x, at.y]);
                        if near > 2e-3 {
                            let said = all.holds(at, &work);
                            assert_eq!(said, Some(inside), "{at:?} in {name}, {near} from it");
                        }
                    }
                }
            }
        }
    }

    /// A post that is wholly under a round one is not parted from it, though
    /// the middle of every side is on a chord of the round one's edge.
    #[test]
    fn a_triangle_with_its_middles_on_chords_is_covered() {
        for (triangle, centre, radius) in [
            (
                [
                    [-0.203_187_598_283_214_3, -0.690_664_639_543_336_5],
                    [0.007_352_671_317_910_772, -0.501_936_889_026_343_1],
                    [-0.033_096_252_020_430_164, -0.518_691_381_656_473_5],
                ],
                [-0.490_983_262_900_134_5, -0.118_854_647_971_454_95],
                0.640_259_301_337_128_7,
            ),
            (
                [
                    [-0.260_941_222_927_951_63, 0.435_821_391_050_808_86],
                    [-0.592_008_849_605_751_7, 0.166_913_301_327_674],
                    [-0.514_858_191_264_778_4, 0.198_870_150_358_518_07],
                ],
                [0.088_549_204_909_939, -0.346_613_669_688_570_44],
                0.861_311_041_524_150_3,
            ),
        ] {
            let under = region(&[straight(&triangle)]);
            let over = Region::new(disc(centre, radius, 4));
            for (a, b) in [(&under, &over), (&over, &under)] {
                assert!(Pair::new(a, b, 1e-9).is_none(), "{triangle:?}");
            }
        }
    }

    /// The boxes of a hub's arms run past its corners, each one's into the
    /// next one's, so that the hub is shut in by the ends of boxes alone. It
    /// is in both, and in no box.
    #[test]
    fn a_hub_between_the_ends_of_boxes_is_seen() {
        let r = 0.05 * CAP;
        let third = core::f64::consts::TAU / 3.0;
        let (near, far) = (-(3.0_f64.sqrt() + 0.5) * r, (3.0_f64.sqrt() + 0.5) * r);
        let slit = 10.0 * OUT;
        // This far out along an arm and to the left of it.
        let at = |k: i32, out: f64, aside: f64| {
            let (sin, cos) = (third * f64::from(k)).sin_cos();
            [out * cos - aside * sin, out * sin + aside * cos]
        };
        // `b` has a slit along one side of each arm, from where the hub ends.
        let mut b = vec![rect([-4.0, 4.0], [-4.0, 4.0])];
        // `a` is the arms and the hub, its other side of each arm not in it.
        let mut a = Vec::new();
        let low = near - slit / 2.0;
        // Where the far side of an arm comes to the low side of the next.
        let turn = [third.cos(), third.sin()];
        let inner = (turn[0] * far - low) / turn[1];
        for k in 0..3 {
            let slot = [
                [r, near - slit],
                [2.0 * CAP, near - slit],
                [2.0 * CAP, near],
                [r, near],
            ];
            b.push(hole(&straight(&slot.map(|[out, aside]| at(k, out, aside)))));
            a.extend([
                at(k, 1.5 * CAP, low),
                at(k, 1.5 * CAP, far),
                at(k, inner, far),
            ]);
        }
        let a = [straight(&a)];
        let (inside, hub) = stands(&a, [0.0; 2]);
        assert!(inside && hub > r && stands(&b, [0.0; 2]).1 > r);
        assert_eq!(covered(&region::<f64>(&a), &region(&b), (CAP, OUT)), None);
    }

    /// What is about the middle of a small disc is near its edge, and too deep
    /// for a box, which does not come to the centre of its arc.
    #[test]
    fn what_no_box_can_be_as_deep_as_is_seen() {
        let (r, out) = (0.5 * CAP, 0.1 * CAP);
        let over = Region::new(disc([0.0; 2], r, 4));
        let h = 0.04 * CAP;
        let within = region(&[rect([-h, h], [-h, h])]);
        assert_eq!(covered(&within, &over, (CAP, out)), None);
        // One at the edge is read.
        let beside = region(&[rect([r - h, r + h], [-h, h])]);
        assert!(covered(&beside, &over, (CAP, out)).is_some());
    }

    /// What a box says that it holds is on its own side of its arc's centre,
    /// and is what its own sides go round, however short the arc is and
    /// however far it is run on. It is charged for all that is between its two
    /// round sides, the ring that the arc is somewhere in too.
    #[test]
    fn a_box_about_an_arc_holds_what_its_sides_go_round() {
        let way = |t: f64| Vec2::new(t.cos(), t.sin());
        let o = Point2::origin();
        let mut held = 0;
        for turn in [0.05, 0.4, 1.0, 1.6, 2.5] {
            for past in [0.02, 0.1, 0.2, 0.4, 0.6] {
                for (hollow, most) in [(false, 1.0), (true, 1.0), (false, 1.05), (true, 1.05)] {
                    let side = Side::round(o, (1.0, most), [way(-turn / 2.0), way(turn / 2.0)]);
                    let edge = Edge {
                        side,
                        hollow,
                        whole: 0,
                    };
                    let at = Boxed {
                        at: 0,
                        edge,
                        deep: 0.2,
                        past: [past; 2],
                    };
                    let Some([low, high, ..]) = at.sides(0.1) else {
                        continue;
                    };
                    // Each goes the way the arc goes.
                    for round in [low, high] {
                        assert!(round.middle().unwrap().x > 0.0, "{at:?}");
                    }
                    let [low, high] = [low, high].map(|side| (side.ends()[0] - o).norm());
                    let charged = at.takes(0.1, CAP) / edge.weight(CAP);
                    assert!(charged > high - low - 1e-12, "{charged} for {at:?}");
                    for k in 0..100 {
                        let x = o + way(core::f64::consts::TAU * f64::from(k) / 100.0);
                        if at.holds(&Side::Straight([x, x]), (0.1, 0.01)) {
                            assert!(x.x > 0.0, "{x:?} in {at:?}");
                            held += 1;
                        }
                    }
                }
            }
        }
        assert!(held > 100, "{held}");
    }
}
