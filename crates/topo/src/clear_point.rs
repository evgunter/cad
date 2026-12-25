//! **A point that a loop winds round and that stands clear of its edges,
//! searched for** (`docs/DESIGN.md` `[topology.operators]`, "Which way a
//! loop turns"), over nothing but how far the nearest edge is
//! ([`Field`]), so that any surface a loop lies on can be searched by it.
//!
//! **No answer rests on it.** Everything here is an `f64` scratch reading.
//! What it hands back are places to look at, and its caller certifies one
//! or none ([`crate::spline_trim::side`]).
//!
//! # How a point is found
//!
//! Discs that touch an edge at one place, from one side, are nested: the
//! smaller lies in the larger. So of the discs whose centre the loops
//! wind round, "nothing is nearer to the centre than the place it
//! touches" holds up to one radius and fails past it, and a bisection
//! finds that radius ([`widest`]). The centre of the widest disc inside a
//! loop is the centre of such a disc at each place that it touches.
//!
//! 1. **Beside the edges** ([`beside`]): at an edge's middle, on both
//!    sides, half way to the rest of the loops, and at more places of a
//!    loop of few edges. Most faces are read here. A caller that asks what
//!    the loops wind round at each of these points sees a loop that crosses
//!    itself where one of them lies in each of two lobes, and no other.
//! 2. **The widest discs** ([`widest`]) at places spread over the edges,
//!    finer at each level, and in a fan at each corner, since a disc may
//!    touch a corner that points inwards and no edge's inside. An edge of
//!    several smooth pieces is looked from as one edge, and its pieces as
//!    edges of their own, each kind with its own number of looks: neither
//!    crowds the other out.
//! 3. **From the best of those on an edge**, along it, to where the disc is
//!    widest ([`refined`]).
//!
//! # What it costs
//!
//! Each look measures every edge. The numbers of places, levels and moves
//! below **are the search**: they say where it looks, so another number is
//! another search, and what it misses moves with it. None is a cap on work,
//! and to reach one is no event that a caller is told of. They are fixed, so
//! loops that nothing reads cost a fixed number of looks times their edges,
//! and not their square.
//!
//! *Not yet*: a search that misses none. A wide spot whose touching places
//! all fall between the ones looked from is missed
//! (`work/scalar/the-search-for-a-spline-faces-point-is-not-proved-to-find-one.md`).

use core::ops::Range;

/// From how many places on the edges a disc is grown at one level, and from
/// how many corners between them, from as many on their pieces, and beside
/// how many edges a point is looked at.
// work-bound: unsettled — as `LEVELS`: loops of more edges are looked at from this many places (work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin)
const LOOKED: usize = 256;

/// Beside how many places of a loop a point is looked at, at the least,
/// where the loops are no more than [`LOOKED`] over this: a loop of one
/// edge has lobes that its middle alone does not tell apart.
// work-bound: unspendable — no loop: how many places a loop of few edges is looked beside
const LOOKED_BESIDE: usize = 4;

/// The levels: the first grows discs at the edges' middles, and each
/// after it half way between the places before, and at the corners that
/// those before it passed over.
// work-bound: unsettled — no point is found, the side is left unread, and check 6 passes the face without a word (work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin)
const LEVELS: u32 = 4;

/// How often a disc's radius is bisected at most, and the factor between
/// the two radii at which it stops: a disc that much short of the widest
/// is as good.
// work-bound: unspendable — the two radii are within `NEAR_ENOUGH` of each other first
const BISECTED: usize = 32;
/// See [`BISECTED`].
const NEAR_ENOUGH: f64 = 1.02;

/// How much nearer than the place it touches another edge may stand from
/// a disc's centre, in shares of the radius: a sheet's step is not quite
/// straight, nor is an edge.
const SLACK: f64 = 0.98;

/// The ways out of a corner that a disc is grown along, in shares of the
/// way from the one edge's left to the other's.
const FAN: [f64; 3] = [0.5, 0.2, 0.8];

/// From how many of the best places the widest disc is moved along its
/// edge, and how often the step is halved.
// work-bound: unsettled — as `LEVELS`: the places past it are not moved from (work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin)
const MOVED: usize = 4;
/// See [`MOVED`].
// work-bound: unspendable — every step is taken, and how wide the disc comes turns on how many
const STEPS: usize = 16;

/// **Where a disc touches the loops**, and which way its centre lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Touch {
    /// On edge `.0`, this share along it, to its left (`1.0`) or right
    /// (`-1.0`) as the loop runs it.
    Edge(usize, f64, f64),
    /// At the corner that piece `.1` of edge `.0` starts from, this share of
    /// the way from the left of the piece before to its own left (or right).
    Corner(usize, usize, f64, f64),
}

/// **Loops on a surface, as the search reads them.**
pub(crate) trait Field {
    /// A place on the surface.
    type Place: Copy;
    /// A touch made ready to grow a disc from.
    type Grown;

    /// Each loop's edges.
    fn loops(&self) -> &[Range<usize>];
    /// How many smooth pieces edge `i` is made of, one at the least, each an
    /// equal share of it. Where two meet, the edge may turn a corner.
    fn pieces(&self, i: usize) -> usize;
    /// The touch made ready; `None` where the surface has no frame there,
    /// or the corner is none.
    fn grown(&self, touch: Touch) -> Option<Self::Grown>;
    /// The centre of the disc of radius `r` that touches there, on the
    /// other side for a radius under zero; `None` off the surface.
    fn centre(&self, at: &Self::Grown, r: f64) -> Option<Self::Place>;
    /// How far that centre stands from the place it touches.
    fn off_touch(&self, at: &Self::Grown, q: &Self::Place) -> f64;
    /// How far the touch stands from what is not beside it on its edge.
    fn room(&self, at: &Self::Grown) -> f64;
    /// How far `q` stands from the nearest edge.
    fn clear(&self, q: &Self::Place) -> f64;
    /// How often the loops wind round `q`; `None` where it is not read.
    fn winds(&self, q: &Self::Place) -> Option<i64>;
    /// No disc is wider than this.
    fn widest(&self) -> f64;
}

/// A place found: how far every edge stands from it, and how often the
/// loops wind round it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Found<P> {
    pub(crate) clear: f64,
    pub(crate) winds: i64,
    pub(crate) at: P,
}

/// `most` of the numbers under `of`, or as many as there are, once the
/// first `passed` are left out: all of them in one order, evenly spread
/// however far it is followed.
///
/// The step from one to the next is the golden share of `of`, moved to the
/// nearest that visits every number. It keeps time with nothing that
/// repeats along a loop: an even step of two over a gear would look from
/// its valleys alone.
fn spread(of: usize, passed: usize, most: usize) -> impl Iterator<Item = usize> {
    fn divisor(a: usize, b: usize) -> usize {
        if b == 0 { a } else { divisor(b, a % b) }
    }
    let golden = of - of * 382 / 1000;
    let step = (golden..).find(|&s| divisor(s, of) <= 1).unwrap_or(1);
    (passed..of.min(passed + most)).map(move |k| k * step % of)
}

/// The middle of part `k` of `of` equal ones.
#[allow(clippy::cast_precision_loss)] // an edge's pieces
fn middle_of(k: usize, of: usize) -> f64 {
    (2 * k + 1) as f64 / (2 * of) as f64
}

/// **The points beside the edges**, one on either side of a place, half way
/// to the rest of the loops: those farther than `least` from every edge.
/// The places are the edges' middles, and as many more of a loop of few
/// edges as make [`LOOKED_BESIDE`].
pub(crate) fn beside<F: Field>(field: &F, least: f64) -> Vec<Found<F::Place>> {
    let mut found = Vec::new();
    let loops = field.loops();
    let each = (LOOKED / loops.len().max(1)).max(1);
    let places = loops.iter().flat_map(|edges| {
        let n = LOOKED_BESIDE.div_ceil(edges.len().max(1));
        spread(edges.len() * n, 0, each).map(move |k| (edges.start + k / n, middle_of(k % n, n)))
    });
    for (i, share) in places {
        let Some(at) = field.grown(Touch::Edge(i, share, 1.0)) else {
            continue;
        };
        let half = 0.5 * field.room(&at);
        for r in [half, -half] {
            let Some(q) = field.centre(&at, r) else {
                continue;
            };
            let clear = field.clear(&q);
            if clear > least
                && let Some(winds) = field.winds(&q)
            {
                found.push(Found {
                    clear,
                    winds,
                    at: q,
                });
            }
        }
    }
    found
}

/// **The widest disc that touches at `touch`** and whose centre the loops
/// wind round, no narrower than a quarter of `least`; `None` where they
/// wind round none.
fn widest<F: Field>(field: &F, touch: Touch, least: f64) -> Option<Found<F::Place>> {
    let at = field.grown(touch)?;
    let inside = |r: f64| {
        let q = field.centre(&at, r)?;
        let winds = field.winds(&q).filter(|&w| w != 0)?;
        let clear = field.clear(&q);
        (clear >= SLACK * field.off_touch(&at, &q)).then_some(Found {
            clear,
            winds,
            at: q,
        })
    };
    let (mut narrow, mut wide) = (0.25 * least, field.widest());
    let mut best = inside(narrow)?;
    for _ in 0..BISECTED {
        if wide.is_nan() || wide <= narrow * NEAR_ENOUGH {
            break;
        }
        let r = (narrow * wide).sqrt();
        match inside(r) {
            Some(found) => {
                narrow = r;
                if found.clear > best.clear {
                    best = found;
                }
            }
            None => wide = r,
        }
    }
    Some(best)
}

/// **The levels of the search**, coarse to fine and the last from the best
/// so far: each a list of the widest discs found. A caller stops at the
/// first level that holds one it certifies.
pub(crate) fn levels<F: Field>(
    field: &F,
    least: f64,
) -> impl Iterator<Item = Vec<Found<F::Place>>> {
    // The best places on an edge, and how far apart the level's stand there.
    let mut best: Vec<(f64, Touch, f64)> = Vec::new();
    // Every edge as one piece, and each piece of an edge of several: the
    // edge, which of its pieces, and of how many.
    let edges = 0..field.loops().last().map_or(0, |l| l.end);
    let whole: Vec<_> = edges.clone().map(|i| (i, 0, 1)).collect();
    let pieces: Vec<_> = edges
        .map(|i| (i, field.pieces(i)))
        .filter(|&(_, n)| n > 1)
        .flat_map(|(i, n)| (0..n).map(move |k| (i, k, n)))
        .collect();
    let joints: Vec<_> = pieces.iter().copied().filter(|&(_, k, _)| k > 0).collect();
    (0..=LEVELS).map(move |level| {
        if level == LEVELS {
            return best
                .iter()
                .filter_map(|&(_, touch, apart)| refined(field, touch, apart / 4.0, least))
                .collect();
        }
        let sides = [1.0, -1.0];
        let across = 1usize << level;
        let on_edges = [&whole, &pieces].into_iter().flat_map(|from| {
            spread(from.len() * across, 0, LOOKED).flat_map(move |k| {
                let (i, piece, n) = from[k / across];
                let share = middle_of(piece * across + k % across, n * across);
                let apart = 2.0 * middle_of(0, n * across);
                sides.map(|side| (Touch::Edge(i, share, side), apart))
            })
        });
        let corners = [&whole, &joints].into_iter().flat_map(|from| {
            spread(from.len(), level as usize * LOOKED, LOOKED).flat_map(move |k| {
                let (i, piece, _) = from[k];
                sides.into_iter().flat_map(move |side| {
                    FAN.map(|share| (Touch::Corner(i, piece, share, side), 0.0))
                })
            })
        });
        let mut found = Vec::new();
        for (touch, apart) in on_edges.chain(corners) {
            if let Some(disc) = widest(field, touch, least) {
                // A corner is one place, and has nowhere to be moved to.
                if matches!(touch, Touch::Edge(..)) {
                    best.push((disc.clear, touch, apart));
                }
                found.push(disc);
            }
        }
        best.sort_by(|a, b| b.0.total_cmp(&a.0));
        best.truncate(MOVED);
        found
    })
}

/// The widest disc near `touch`, moved along its edge by `step`, by half of
/// it, and so on, wherever that finds a wider one.
fn refined<F: Field>(
    field: &F,
    touch: Touch,
    mut step: f64,
    least: f64,
) -> Option<Found<F::Place>> {
    let Touch::Edge(i, mut share, side) = touch else {
        return None;
    };
    let mut best = widest(field, touch, least)?;
    for _ in 0..STEPS {
        for next in [share - step, share + step] {
            if next > 0.0
                && next < 1.0
                && let Some(disc) = widest(field, Touch::Edge(i, next, side), least)
                && disc.clear > best.clear
            {
                (best, share) = (disc, next);
            }
        }
        step *= 0.5;
    }
    Some(best)
}
