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
//! 1. **Beside each edge** ([`beside`]): at the edge's middle, on both
//!    sides, half way to the rest of the loops. Most faces are read here,
//!    and what the loops wind round on either side of every edge is what
//!    tells a loop that crosses itself.
//! 2. **The widest discs** ([`widest`]) at places spread over the edges,
//!    finer at each level, and in a fan at each corner, since a disc may
//!    touch a corner that points inwards and no edge's inside.
//! 3. **From the best of those**, along their edges, to where the disc is
//!    widest ([`refined`]).
//!
//! # What it costs
//!
//! Each look measures every edge. At most [`LOOKED`] places are looked
//! from at a level, spread evenly, and as many corners, so loops that
//! nothing reads cost a fixed number of looks times their edges, and not
//! their square.
//!
//! *Not yet*: a search that misses none. A wide spot whose touching places
//! all fall between the ones looked from is missed
//! (`work/scalar/the-search-for-a-spline-faces-point-is-not-proved-to-find-one.md`).

/// From how many places a disc is grown at one level, and beside how many
/// edges a point is looked at, spread evenly.
pub(crate) const LOOKED: usize = 256;

/// The levels: the first grows discs at the edges' middles, and each
/// after it half way between the places before.
const LEVELS: u32 = 4;

/// How often a disc's radius is bisected at most, and the factor between
/// the two radii at which it stops: a disc that much short of the widest
/// is as good.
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
const MOVED: usize = 4;
/// See [`MOVED`].
const HALVED: usize = 16;

/// **Where a disc touches the loops**, and which way its centre lies.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Touch {
    /// On edge `.0`, this share along it, to its left (`1.0`) or right
    /// (`-1.0`) as the loop runs it.
    Edge(usize, f64, f64),
    /// At the corner that edge `.0` starts from, this share of the way
    /// from the left of the edge before to its own left (or right).
    Corner(usize, f64, f64),
}

/// **Loops on a surface, as the search reads them.**
pub(crate) trait Field {
    /// A place on the surface.
    type Place: Copy;
    /// A touch made ready to grow a disc from.
    type Grown;

    /// How many edges the loops hold.
    fn edges(&self) -> usize;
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

/// The edges looked from, spread evenly over them all.
fn spread(edges: usize, most: usize) -> impl Iterator<Item = usize> {
    (0..edges).step_by(edges.div_ceil(most).max(1))
}

/// **The points beside each edge's middle**, one on either side, half way
/// to the rest of the loops: those farther than `least` from every edge.
pub(crate) fn beside<F: Field>(field: &F, least: f64) -> Vec<Found<F::Place>> {
    let mut found = Vec::new();
    for i in spread(field.edges(), LOOKED) {
        let Some(at) = field.grown(Touch::Edge(i, 0.5, 1.0)) else {
            continue;
        };
        let half = 0.5 * field.room(&at);
        for r in [half, -half].into_iter().take(if crate::spline_trim::side::qm("beside-one-side") { 1 } else { 2 }) {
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
    let mut best: Vec<(f64, Touch)> = Vec::new();
    (1..=LEVELS + 1).filter(|_| !crate::spline_trim::side::qm("beside-only")).map(move |level| {
        if level > LEVELS {
            return best
                .iter()
                .filter_map(|&(_, touch)| refined(field, touch, least))
                .collect();
        }
        let across = 1usize << level;
        let places = field.edges() * (across / 2);
        #[allow(clippy::cast_precision_loss)] // a share of sixteen at most
        let shares = |k: usize| (2 * k + 1) as f64 / across as f64;
        let mut touches: Vec<Touch> = spread(places, LOOKED)
            .map(|k| (k / (across / 2), shares(k % (across / 2))))
            .flat_map(|(i, share)| [1.0, -1.0].map(|side| Touch::Edge(i, share, side)))
            .collect();
        if level == 1 && !crate::spline_trim::side::qm("no-corner-fans") {
            touches.extend(spread(field.edges(), LOOKED).flat_map(|i| {
                [1.0, -1.0]
                    .into_iter()
                    .flat_map(move |side| FAN.map(|share| Touch::Corner(i, share, side)))
            }));
        }
        let mut found = Vec::new();
        for touch in touches {
            if let Some(disc) = widest(field, touch, least) {
                best.push((disc.clear, touch));
                found.push(disc);
            }
        }
        best.sort_by(|a, b| b.0.total_cmp(&a.0));
        best.truncate(MOVED);
        found
    })
}

/// The widest disc near `touch`, moved along its edge by steps that halve
/// while none is wider.
fn refined<F: Field>(field: &F, touch: Touch, least: f64) -> Option<Found<F::Place>> {
    let mut best = widest(field, touch, least)?;
    let Touch::Edge(i, mut share, side) = touch else {
        return Some(best);
    };
    let mut step = 1.0 / f64::from(2u32 << LEVELS);
    for _ in 0..HALVED {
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
