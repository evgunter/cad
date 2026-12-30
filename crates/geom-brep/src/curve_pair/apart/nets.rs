//! **Two chains of Bézier pieces, shown clear of each other by their
//! control nets**: the one search under every such proof, in a chart
//! (`N = 2`) or in space (`N = 3`).
//!
//! A piece lies in the hull of its nodes out of homogeneous form, every
//! weight positive. So a lower bound on the way between two hulls is one
//! on the way between the pieces, and two chains are clear where every
//! pair of their pieces, halved as often as it takes, has one
//! ([`search`]). What the way is measured in is the caller's.
//!
//! - **Boxes** part the runs of pieces ([`between`]).
//! - **A strip** parts two pieces ([`strip`]): the hulls' reach along one
//!   unit direction. Two pieces that run side by side are parted across
//!   themselves once they are flat to within their gap, so two such chains
//!   take as many pieces as the gap's square root asks, and not as many as
//!   the gap.
//!
//! Every bound is formed in [`Interval`]; the `f64` arithmetic here only
//! picks which direction is asked, and which run is halved.

use std::rc::Rc;

use geom_core::interval::{Interval, certified_hi, certified_lo};
use geom_core::{Real, SpanLocate};

/// How many pairs of pieces, or of runs of them, [`search`] may read of two
/// chains, in a chart or in space.
// work-bound: cap — the two are not shown clear: of two spans the reader who asked says undecided (`NotApart::NotShown`), and of two trim loops tier 3 refuses as `ValidationError::LoopsNotShownApart` and the volume refuses
pub const PAIR_VISITS: usize = 1 << 14;

/// A box: each coordinate's ends.
pub type Extents<const N: usize> = [(f64, f64); N];

/// A piece's control point in homogeneous form, `(w·x, w)`.
#[derive(Clone, Copy, Debug)]
pub struct Node<const N: usize> {
    /// The point, weighted.
    pub at: [Interval; N],
    /// The weight.
    pub weight: Interval,
}

impl<const N: usize> Node<N> {
    /// The node out of homogeneous form.
    #[must_use]
    pub fn point(&self) -> [Interval; N] {
        self.at.map(|x| x / self.weight)
    }
}

/// **A Bézier piece's control net**, degree plus one nodes.
#[derive(Clone, Debug)]
pub struct Net<const N: usize>(Vec<Node<N>>);

impl<const N: usize> Net<N> {
    /// The piece of `nodes`; `None` for none, or a weight not shown
    /// positive.
    #[must_use]
    pub fn new(nodes: Vec<Node<N>>) -> Option<Self> {
        let weighted = nodes.iter().all(|n| certified_lo(n.weight) > 0.0);
        (weighted && !nodes.is_empty()).then_some(Self(nodes))
    }

    /// The nodes.
    #[must_use]
    pub fn nodes(&self) -> &[Node<N>] {
        &self.0
    }

    /// The box of the nodes' points; `None` where one has no value.
    fn bounds(&self) -> Option<Extents<N>> {
        Self::holding(&self.0)
    }

    /// The box of the point the piece starts at; `None` where it has no
    /// value.
    #[must_use]
    pub fn start(&self) -> Option<Extents<N>> {
        Self::holding(self.0.get(..1)?)
    }

    fn holding(nodes: &[Node<N>]) -> Option<Extents<N>> {
        let mut held = [(f64::INFINITY, f64::NEG_INFINITY); N];
        for node in nodes {
            for (side, x) in held.iter_mut().zip(node.point()) {
                let (lo, hi) = (certified_lo(x), certified_hi(x));
                if !(lo.is_finite() && hi.is_finite()) {
                    return None;
                }
                *side = (side.0.min(lo), side.1.max(hi));
            }
        }
        Some(held)
    }

    /// The two halves of the piece's parameter, by de Casteljau.
    pub fn halves(&self) -> Option<(Self, Self)> {
        let half = point(0.5);
        let step = |x, y| Interval::homogeneous_step(x, y, half);
        let mut row = self.0.clone();
        let (mut lo, mut hi) = (Vec::new(), Vec::new());
        while let (Some(&first), Some(&last)) = (row.first(), row.last()) {
            lo.push(first);
            hi.push(last);
            row = row
                .windows(2)
                .map(|pair| Node {
                    at: core::array::from_fn(|c| step(pair[0].at[c], pair[1].at[c])),
                    weight: step(pair[0].weight, pair[1].weight),
                })
                .collect();
        }
        hi.reverse();
        Some((Self::new(lo)?, Self::new(hi)?))
    }
}

/// `x`, exact.
pub fn point(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

/// **A run of a chain's pieces under one box**, halved down to the pieces.
#[derive(Clone, Debug)]
pub struct Run<const N: usize> {
    bounds: Extents<N>,
    under: Under<N>,
}

#[derive(Clone, Debug)]
enum Under<const N: usize> {
    Piece(Rc<Net<N>>),
    Halves(Rc<[Run<N>; 2]>),
}

impl<const N: usize> Run<N> {
    /// The run of `pieces`; `None` for none of them, or a piece with no
    /// box.
    #[must_use]
    pub fn over(pieces: &[Net<N>]) -> Option<Self> {
        if let [piece] = pieces {
            return Self::leaf(piece.clone());
        }
        let (a, b) = pieces.split_at_checked(pieces.len() / 2)?;
        if a.is_empty() {
            return None;
        }
        let halves = [Self::over(a)?, Self::over(b)?];
        Some(Self {
            bounds: core::array::from_fn(|c| {
                let [a, b] = [halves[0].bounds[c], halves[1].bounds[c]];
                (a.0.min(b.0), a.1.max(b.1))
            }),
            under: Under::Halves(Rc::new(halves)),
        })
    }

    /// The box that holds the run.
    #[must_use]
    pub fn bounds(&self) -> &Extents<N> {
        &self.bounds
    }

    /// The run's one piece, or `None` where it holds more.
    #[must_use]
    pub fn piece(&self) -> Option<&Net<N>> {
        match &self.under {
            Under::Piece(piece) => Some(piece),
            Under::Halves(_) => None,
        }
    }

    /// The two halves; `None` for a piece at the resolution of its
    /// coordinates, a half of which is as large as the whole.
    #[must_use]
    pub fn halves(&self) -> Option<[Self; 2]> {
        match &self.under {
            Under::Halves(halves) => Some((**halves).clone()),
            Under::Piece(piece) => {
                let (a, b) = piece.halves()?;
                let halves = [Self::leaf(a)?, Self::leaf(b)?];
                halves
                    .iter()
                    .all(|half| half.bounds != self.bounds)
                    .then_some(halves)
            }
        }
    }

    fn leaf(piece: Net<N>) -> Option<Self> {
        Some(Self {
            bounds: piece.bounds()?,
            under: Under::Piece(Rc::new(piece)),
        })
    }
}

/// **A lower bound on the way between two boxes**, each coordinate
/// stretched by its `arms`.
#[must_use]
pub fn between<const N: usize>(a: &Extents<N>, b: &Extents<N>, arms: [f64; N]) -> f64 {
    let sum = (0..N).fold(Interval::zero(), |sum, c| {
        let (a, b) = (a[c], b[c]);
        let (from, to) = if b.0 > a.1 { (a.1, b.0) } else { (b.1, a.0) };
        if to <= from {
            return sum;
        }
        sum + ((point(to) - point(from)) * point(arms[c])).powi(2)
    });
    certified_lo(sum.sqrt())
}

/// **An upper bound on the way from any point of one box to any of the
/// other.**
#[must_use]
pub fn across<const N: usize>(a: &Extents<N>, b: &Extents<N>) -> f64 {
    let sum = (0..N).fold(Interval::zero(), |sum, c| {
        let far = |hi: f64, lo: f64| certified_hi(point(hi) - point(lo));
        let most = far(a[c].1, b[c].0).max(far(b[c].1, a[c].0));
        sum + point(most).powi(2)
    });
    certified_hi(sum.sqrt())
}

/// **A lower bound on the way between the hulls of `a` and `b`**: the
/// room between them along one direction, of `turned` (the direction
/// across a leg, where the caller knows one) of every leg between two
/// points of either, the axes, the way between the hulls' middles, and that
/// way less its part along either hull's chord, which is the direction
/// across two that run side by side whatever they lie on. The one with the
/// most room at the points' middles is read. Zero where none parts them.
#[must_use]
pub fn strip<const N: usize>(
    a: &[[Interval; N]],
    b: &[[Interval; N]],
    turned: impl Fn([f64; N]) -> Option<[f64; N]>,
) -> f64 {
    let middles = |net: &[[Interval; N]]| -> Vec<[f64; N]> {
        let middle = |x: Interval| 0.5 * certified_lo(x) + 0.5 * certified_hi(x);
        net.iter().map(|p| p.map(middle)).collect()
    };
    let (am, bm) = (middles(a), middles(b));
    let less = |p: [f64; N], q: [f64; N]| -> [f64; N] { core::array::from_fn(|c| p[c] - q[c]) };
    #[allow(clippy::cast_precision_loss)] // a piece's nodes, its degree plus one
    let centre = |net: &[[f64; N]]| -> [f64; N] {
        core::array::from_fn(|c| net.iter().map(|p| p[c]).sum::<f64>() / net.len() as f64)
    };
    let mut asked: Vec<[f64; N]> = (0..N)
        .map(|c| core::array::from_fn(|d| if c == d { 1.0 } else { 0.0 }))
        .collect();
    for net in [&am, &bm] {
        for (i, &p) in net.iter().enumerate() {
            asked.extend(net[..i].iter().filter_map(|&q| turned(less(p, q))));
        }
    }
    let way = less(centre(&bm), centre(&am));
    asked.push(way);
    for net in [&am, &bm] {
        let (Some(&first), Some(&last)) = (net.first(), net.last()) else {
            continue;
        };
        let chord = less(last, first);
        let dot = |x: [f64; N], y: [f64; N]| (0..N).map(|c| x[c] * y[c]).sum::<f64>();
        let along = dot(way, chord) / dot(chord, chord);
        asked.push(core::array::from_fn(|c| way[c] - along * chord[c]));
    }

    // Which direction, by its room at the middles.
    let mut best: Option<(f64, [f64; N])> = None;
    for d in asked {
        let len = d.iter().map(|x| x.powi(2)).sum::<f64>().sqrt();
        if !(len > 0.0 && len.is_finite()) {
            continue;
        }
        let n = d.map(|x| x / len);
        let reach = |net: &[[f64; N]]| {
            net.iter()
                .map(|p| (0..N).map(|c| p[c] * n[c]).sum::<f64>())
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                    (lo.min(x), hi.max(x))
                })
        };
        let ((alo, ahi), (blo, bhi)) = (reach(&am), reach(&bm));
        let room = (blo - ahi).max(alo - bhi);
        if best.is_none_or(|(most, _)| room > most) {
            best = Some((room, n));
        }
    }
    let Some((_, n)) = best.filter(|&(room, _)| room > 0.0) else {
        return 0.0;
    };

    // Its room, certified.
    let along =
        |p: &[Interval; N]| (0..N).fold(Interval::zero(), |sum, c| sum + p[c] * point(n[c]));
    let reach = |net: &[[Interval; N]]| {
        net.iter()
            .map(along)
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                (lo.min(certified_lo(x)), hi.max(certified_hi(x)))
            })
    };
    let (ra, rb) = (reach(a), reach(b));
    let room = certified_lo(point(rb.0) - point(ra.1)).max(certified_lo(point(ra.0) - point(rb.1)));
    // `n` is a unit vector only to rounding.
    let unit = n
        .iter()
        .fold(Interval::zero(), |sum, &x| sum + point(x).powi(2));
    certified_lo(point(room.max(0.0)) / unit.sqrt()).max(0.0)
}

/// What a caller reads of two runs.
#[derive(Clone, Copy, Debug)]
pub enum Way {
    /// A lower bound on the way between them.
    AtLeast(f64),
    /// No point of one is past what is asked from any point of the other.
    Within,
}

/// Why two chains were not shown clear of each other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unclear {
    /// Two pieces lie wholly within what is asked of each other.
    Within,
    /// The readings ran out.
    Spent,
    /// Two pieces with no way shown between them are at the resolution of
    /// their coordinates.
    Resolved,
}

/// **The least way read between `a` and `b`**, where every pair of their
/// pieces has one past `need` within `visits` readings of `way`; the
/// larger of a pair by `size` is halved, a run before a piece. `way` may
/// take more off the readings. The pairs wait on a list of their own, since
/// chains that touch halve as deep as their coordinates resolve, and of two
/// halves the nearer is read on first: two chains that are not clear are
/// found so where they are nearest, and not at the edge of being clear.
///
/// # Errors
///
/// [`Unclear`], of the first pair that shows it.
pub fn search<const N: usize>(
    (a, b): (&Run<N>, &Run<N>),
    need: f64,
    mut visits: usize,
    size: impl Fn(&Extents<N>) -> f64,
    mut way: impl FnMut(&Run<N>, &Run<N>, &mut usize) -> Way,
) -> Result<f64, Unclear> {
    let mut least = f64::MAX;
    // The way read between a pair, or `None` where it is past `need`.
    let mut read = |a: &Run<N>, b: &Run<N>| {
        visits = visits.checked_sub(1).ok_or(Unclear::Spent)?;
        match way(a, b, &mut visits) {
            Way::Within => Err(Unclear::Within),
            Way::AtLeast(way) if way > need => {
                least = least.min(way);
                Ok(None)
            }
            Way::AtLeast(way) => Ok(Some(way)),
        }
    };
    let mut pairs = Vec::new();
    if read(a, b)?.is_some() {
        pairs.push((a.clone(), b.clone()));
    }
    while let Some((a, b)) = pairs.pop() {
        let split_a = match (a.piece().is_none(), b.piece().is_none()) {
            (true, false) => true,
            (false, true) => false,
            _ => size(&a.bounds) >= size(&b.bounds),
        };
        let halved = if split_a { a.halves() } else { b.halves() };
        let mut near = Vec::with_capacity(2);
        for half in halved.ok_or(Unclear::Resolved)? {
            let pair = if split_a {
                (half, b.clone())
            } else {
                (a.clone(), half)
            };
            if let Some(way) = read(&pair.0, &pair.1)? {
                near.push((way, pair));
            }
        }
        near.sort_by(|x, y| y.0.total_cmp(&x.0));
        pairs.extend(near.into_iter().map(|(_, pair)| pair));
    }
    Ok(least)
}
