//! Where the recipe graph's boxes and arrows go: a layered layout of a
//! DAG, as plain values (`crates/viewer/GUI-DESIGN.md` G6).
//!
//! [`layout`] takes box sizes in evaluation order and the arrows
//! between them, each [`Weight`]ed solid or reference, and answers a
//! [`Layout`]: one rectangle per box and one routed polyline per arrow,
//! in integer layout units. It reads nothing else, so the layout is a
//! function of the structure and the sizes; whether a box's size may
//! depend on a value of the document is the caller's decision, and a
//! layout invariant under values needs sizes that are.
//!
//! # What it guarantees
//!
//! - **Every arrow points down.** A box's layer is the longest path to
//!   it from a source, so an arrow's reader sits at least one layer
//!   below what it reads, and an arrow that spans several layers is
//!   routed through each layer between, in a lane of its own.
//! - **No two boxes overlap**, and no arrow crosses a box it does not
//!   end at: within a layer, boxes and the lanes of passing arrows are
//!   held apart by [`Spacing`], and layers are disjoint bands.
//! - **The same input gives the same layout**, bit for bit, on every
//!   platform: the arithmetic is integer, every ordering decision is a
//!   total order over integers, and the arrows are taken in a canonical
//!   order. Permuting the arrows permutes the paths with them and moves
//!   no box; the one exception is arrows equal in every field, `key`
//!   included, which are interchangeable and may exchange paths.
//! - **A solid read is straightened before a reference one, across a
//!   whole layer.** Each placement pass places a layer in two stages.
//!   First the SOLID nodes — boxes with a solid read on the side the pass
//!   reads, and lanes of solid arrows — are placed among themselves,
//!   with room left between them for everything the order puts there.
//!   Then every other node is fitted into the room left, never moving a
//!   solid one. So no reference read, reference lane or free box can pull
//!   a solid node off its spot, and a chain of solid reads (a fillet of a
//!   fillet) draws as one vertical line however many references it, or
//!   anything beside it, also reads, unless another solid node wants the
//!   same spot. Solid against solid is not decided lexicographically: two
//!   solid nodes in one layer that want the same spot compromise by hold
//!   weight. So two boxes that each read one box solidly and nothing else
//!   straddle it rather than one of them standing under it, and a long
//!   solid arrow from a chain's base to a node below it (a boolean reading
//!   the base and the chain's last link) pulls the chain's links aside by
//!   the lane's heavier hold.
//!
//! # How
//!
//! Layering by longest path; a lane node in every layer a long arrow
//! passes; an in-layer order seeded from evaluation order and improved
//! by a FIXED number of weighted-barycentre sweeps, keeping the order
//! with the fewest crossings; then a fixed number of coordinate sweeps,
//! each of which places one layer at a time by weighted least squares
//! against the layer it reads from, subject to the spacing — solved
//! exactly by pooling adjacent violators, solid nodes first.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

/// How heavily an arrow pulls the boxes it joins into line.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Weight {
    /// A read of material or shape: the box is built FROM this.
    Solid,
    /// A read of a reference or an observed value: the box looks AT it.
    Reference,
}

/// One arrow: `reader` reads `read`. Both are indices into the box
/// sizes handed to [`layout`]; the arrow is drawn from `read` down to
/// `reader`. Two arrows may join the same pair of boxes; `key` tells
/// them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Arrow {
    /// The box read, drawn above.
    pub read: usize,
    /// The box reading it, drawn below.
    pub reader: usize,
    /// How the reader reads it.
    pub weight: Weight,
    /// The caller's tiebreak between arrows that agree on the fields
    /// above (two seats of one reader reading one box): the last key of
    /// the canonical order, so a distinct `key` keeps each such arrow's
    /// path its own whatever order the arrows are listed in.
    pub key: u32,
}

/// A box's size in layout units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Size {
    /// Width.
    pub w: u32,
    /// Height.
    pub h: u32,
}

/// A point in layout units; `y` grows downward.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Point {
    /// Rightward.
    pub x: i64,
    /// Downward.
    pub y: i64,
}

/// An axis-aligned rectangle.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rect {
    /// The top-left corner.
    pub min: Point,
    /// The bottom-right corner.
    pub max: Point,
}

impl Rect {
    /// Whether the two share any interior point (touching edges do not).
    pub fn overlaps(&self, other: &Rect) -> bool {
        self.min.x < other.max.x
            && other.min.x < self.max.x
            && self.min.y < other.max.y
            && other.min.y < self.max.y
    }
}

/// The gaps the layout keeps, in layout units.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Spacing {
    /// Between two boxes in one layer.
    pub box_gap: u32,
    /// Between a lane and anything beside it in one layer.
    pub lane_gap: u32,
    /// Between one layer's band and the next.
    pub layer_gap: u32,
}

impl Default for Spacing {
    fn default() -> Self {
        Spacing {
            box_gap: 24,
            lane_gap: 12,
            layer_gap: 48,
        }
    }
}

/// Where everything goes. `boxes` and `layers` are indexed as the
/// sizes handed to [`layout`] are; `paths` as its arrows are.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Layout {
    /// Each box's rectangle.
    pub boxes: Vec<Rect>,
    /// Each box's layer, 0 at the top.
    pub layers: Vec<usize>,
    /// Each arrow's route, from the middle of the read box's bottom edge
    /// to the middle of the reader's top edge, its `y` never decreasing.
    /// It crosses no box but the two it joins.
    pub paths: Vec<Vec<Point>>,
}

/// Barycentre sweeps of the in-layer order, alternating down and up.
/// The count is fixed so that neither the cost nor the output hangs on a
/// convergence test. It is a budget, not a proof of convergence: the
/// order with the fewest crossings seen is kept, so a sweep past the
/// point where the order settles costs one sort per layer and changes
/// nothing.
const ORDER_SWEEPS: usize = 12;
/// Coordinate sweeps, alternating down and up. Fixed for the same
/// reason. A solid chain is straightened by one downward sweep, since
/// each link is placed at what it reads before anything else in its
/// layer; the rest is the reference fit settling. The count is odd so
/// the last sweep runs downward, and the last word on where a box sits
/// is what it reads.
const PLACE_SWEEPS: usize = 9;

/// How heavily one arrow of each weight counts in a barycentre. The
/// order decides only left from right. Straightness is the placement's
/// stages' business, so a ratio is enough here, and this one lets a
/// box's solid reads outvote up to three references on which side it
/// goes.
fn order_weight(w: Weight) -> i64 {
    match w {
        Weight::Solid => 4,
        Weight::Reference => 1,
    }
}

/// How firmly a node holds the spot its reads ask for when the spacing
/// makes neighbours of ONE class compete. Solid nodes are placed before
/// the rest and are never moved by them, so these weights never trade
/// solid against reference. A box holds per read, so a box placed by two
/// reads stands firmer than one placed by one.
const HOLD_READ: i64 = 4;
/// A lane holds as a box with two reads would: a long arrow's bend shows
/// in every layer it crosses, a box's offset only once.
const HOLD_LANE: i64 = 2 * HOLD_READ;
/// A node with no read on the side being placed still prefers where it
/// is, but at a quarter of one read it yields to anything that reads.
const HOLD_FREE: i64 = 1;

/// A node of the layered graph: a box, or one layer of a long arrow's
/// lane.
#[derive(Clone, Copy)]
enum Node {
    Box(usize),
    Lane,
}

/// The layered graph: every edge spans exactly one layer.
struct Layered {
    nodes: Vec<Node>,
    layer: Vec<usize>,
    /// Half-width, rounded up, of each node.
    half: Vec<i64>,
    /// Each node's edges to the layer above and to the layer below.
    above: Vec<Vec<(usize, Weight)>>,
    below: Vec<Vec<(usize, Weight)>>,
    /// Each arrow's chain of nodes, `read` first and `reader` last.
    chains: Vec<Vec<usize>>,
    /// The initial in-layer order: by this key, ascending.
    seed: Vec<(usize, usize)>,
}

/// Lay out a DAG of boxes.
///
/// `sizes` lists the boxes in evaluation order, which seeds each
/// layer's order; `arrows` index into it.
///
/// **The arrows must form a DAG.** That is the recipe's guarantee — the
/// document's doors refuse an edit that would close a cycle — and it is
/// not checked here; an arrow whose `read` is its `reader` is a cycle.
/// An index outside `sizes` is a caller bug and panics.
pub fn layout(sizes: &[Size], arrows: &[Arrow], spacing: Spacing) -> Layout {
    for a in arrows {
        assert!(
            a.read < sizes.len() && a.reader < sizes.len(),
            "graph_layout: arrow {a:?} indexes outside {} boxes",
            sizes.len()
        );
    }
    let layers = longest_path_layers(sizes.len(), arrows);
    let g = layered(sizes, arrows, &layers);
    let order = order_layers(&g);
    let x = place(&g, &order, spacing);
    geometry(sizes, &g, &order, &x, layers, spacing)
}

/// Each box's layer: 0 for a source, else one below the lowest box it
/// reads. Kahn's walk takes ready boxes lowest index first.
fn longest_path_layers(n: usize, arrows: &[Arrow]) -> Vec<usize> {
    let mut readers: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut pending = vec![0usize; n];
    for a in arrows {
        readers[a.read].push(a.reader);
        pending[a.reader] += 1;
    }
    let mut layer = vec![0usize; n];
    let mut ready: std::collections::BTreeSet<usize> =
        (0..n).filter(|&v| pending[v] == 0).collect();
    let mut placed = 0usize;
    while let Some(v) = ready.pop_first() {
        placed += 1;
        for &r in &readers[v] {
            layer[r] = layer[r].max(layer[v] + 1);
            pending[r] -= 1;
            if pending[r] == 0 {
                ready.insert(r);
            }
        }
    }
    debug_assert_eq!(placed, n, "graph_layout: the arrows are not a DAG");
    layer
}

/// Split every arrow spanning more than one layer into a chain through
/// one lane node per layer between.
fn layered(sizes: &[Size], arrows: &[Arrow], layers: &[usize]) -> Layered {
    let n = sizes.len();
    let mut g = Layered {
        nodes: (0..n).map(Node::Box).collect(),
        layer: layers.to_vec(),
        half: sizes.iter().map(|s| i64::from(s.w.div_ceil(2))).collect(),
        above: vec![Vec::new(); n],
        below: vec![Vec::new(); n],
        chains: vec![Vec::new(); arrows.len()],
        seed: (0..n).map(|v| (v, 0)).collect(),
    };
    // Canonical order: only arrows equal in every field, `key` included,
    // tie, and those are interchangeable.
    let mut canonical: Vec<usize> = (0..arrows.len()).collect();
    canonical.sort_by_key(|&i| (arrows[i], i));
    for (rank, &i) in canonical.iter().enumerate() {
        let a = arrows[i];
        let mut chain = vec![a.read];
        for l in layers[a.read] + 1..layers[a.reader] {
            let v = g.nodes.len();
            g.nodes.push(Node::Lane);
            g.layer.push(l);
            g.half.push(0);
            g.above.push(Vec::new());
            g.below.push(Vec::new());
            g.seed.push((a.read, rank + 1));
            chain.push(v);
        }
        chain.push(a.reader);
        for pair in chain.windows(2) {
            g.below[pair[0]].push((pair[1], a.weight));
            g.above[pair[1]].push((pair[0], a.weight));
        }
        g.chains[i] = chain;
    }
    g
}

/// A rational `num / den`, `den > 0`, compared exactly.
#[derive(Clone, Copy)]
struct Ratio {
    num: i64,
    den: i64,
}

impl Ratio {
    fn cmp(self, other: Ratio) -> std::cmp::Ordering {
        (i128::from(self.num) * i128::from(other.den))
            .cmp(&(i128::from(other.num) * i128::from(self.den)))
    }
}

/// The in-layer order: seeded by evaluation order, then `ORDER_SWEEPS`
/// barycentre sweeps, keeping the order with the fewest crossings (the
/// earliest on a tie).
fn order_layers(g: &Layered) -> Vec<Vec<usize>> {
    let depth = g.layer.iter().max().map_or(0, |&l| l + 1);
    let mut order: Vec<Vec<usize>> = vec![Vec::new(); depth];
    for v in 0..g.nodes.len() {
        order[g.layer[v]].push(v);
    }
    for row in &mut order {
        row.sort_by_key(|&v| g.seed[v]);
    }
    let mut pos = vec![0usize; g.nodes.len()];
    let index = |order: &[Vec<usize>], pos: &mut [usize]| {
        for row in order {
            for (i, &v) in row.iter().enumerate() {
                pos[v] = i;
            }
        }
    };
    index(&order, &mut pos);
    let mut best = order.clone();
    let mut fewest = crossings(g, &order, &pos);
    for sweep in 0..ORDER_SWEEPS {
        let down = sweep % 2 == 0;
        let rows: Vec<usize> = if down {
            (1..depth).collect()
        } else {
            (0..depth.saturating_sub(1)).rev().collect()
        };
        for l in rows {
            let mut keyed: Vec<(Ratio, usize, usize)> = order[l]
                .iter()
                .map(|&v| {
                    let nbrs = if down { &g.above[v] } else { &g.below[v] };
                    let (num, den) = nbrs.iter().fold((0i64, 0i64), |(n, d), &(u, w)| {
                        (n + order_weight(w) * pos[u] as i64, d + order_weight(w))
                    });
                    let at = if den == 0 {
                        Ratio {
                            num: pos[v] as i64,
                            den: 1,
                        }
                    } else {
                        Ratio { num, den }
                    };
                    (at, pos[v], v)
                })
                .collect();
            keyed.sort_by(|a, b| a.0.cmp(b.0).then(a.1.cmp(&b.1)));
            order[l] = keyed.into_iter().map(|(_, _, v)| v).collect();
            for (i, &v) in order[l].iter().enumerate() {
                pos[v] = i;
            }
        }
        let now = crossings(g, &order, &pos);
        if now < fewest {
            fewest = now;
            best = order.clone();
        }
    }
    best
}

/// How many pairs of edges cross between adjacent layers.
fn crossings(g: &Layered, order: &[Vec<usize>], pos: &[usize]) -> usize {
    let mut total = 0;
    for row in order {
        let mut edges: Vec<(usize, usize)> = row
            .iter()
            .flat_map(|&v| g.below[v].iter().map(move |&(u, _)| (pos[v], pos[u])))
            .collect();
        edges.sort_unstable();
        for (i, &(_, lo)) in edges.iter().enumerate() {
            total += edges[i + 1..]
                .iter()
                .filter(|&&(_, other)| other < lo)
                .count();
        }
    }
    total
}

/// Each node's centre `x`: packed, then `PLACE_SWEEPS` sweeps placing
/// each layer against the one it reads from (down) or is read by (up).
fn place(g: &Layered, order: &[Vec<usize>], spacing: Spacing) -> Vec<i64> {
    let mut x = vec![0i64; g.nodes.len()];
    let offsets: Vec<Vec<i64>> = order.iter().map(|row| offsets(g, row, spacing)).collect();
    for (row, offs) in order.iter().zip(&offsets) {
        let mid = offs.last().copied().unwrap_or(0) / 2;
        for (&v, &o) in row.iter().zip(offs) {
            x[v] = o - mid;
        }
    }
    let depth = order.len();
    for sweep in 0..PLACE_SWEEPS {
        let down = sweep % 2 == 0;
        let rows: Vec<usize> = if down {
            (1..depth).collect()
        } else {
            (0..depth.saturating_sub(1)).rev().collect()
        };
        for l in rows {
            let wants: Vec<Want> = order[l]
                .iter()
                .map(|&v| want(g, v, if down { &g.above[v] } else { &g.below[v] }, &x))
                .collect();
            for ((&v, &o), y) in order[l]
                .iter()
                .zip(&offsets[l])
                .zip(fit_layer(&wants, &offsets[l]))
            {
                x[v] = y + o;
            }
        }
    }
    x
}

/// The least centre-to-centre distance from each node of `row` to the
/// first, cumulatively.
fn offsets(g: &Layered, row: &[usize], spacing: Spacing) -> Vec<i64> {
    let gap = |a: usize, b: usize| match (g.nodes[a], g.nodes[b]) {
        (Node::Box(_), Node::Box(_)) => i64::from(spacing.box_gap),
        _ => i64::from(spacing.lane_gap),
    };
    let mut out = Vec::with_capacity(row.len());
    let mut at = 0i64;
    for (i, &v) in row.iter().enumerate() {
        if i > 0 {
            let u = row[i - 1];
            at += g.half[u] + g.half[v] + gap(u, v);
        }
        out.push(at);
    }
    out
}

/// Where one node wants its centre, how firmly, and in which class it
/// is placed.
#[derive(Clone, Copy)]
struct Want {
    at: i64,
    hold: i64,
    solid: bool,
}

/// Where node `v` wants its centre: at the mean of its solid reads on
/// this side if it has any, and it is then placed with the solid class;
/// else at the mean of its reference reads; else where it is. A lane's
/// one read on each side has its arrow's weight.
fn want(g: &Layered, v: usize, nbrs: &[(usize, Weight)], x: &[i64]) -> Want {
    let solid = nbrs.iter().any(|&(_, w)| w == Weight::Solid);
    let xs: Vec<i64> = nbrs
        .iter()
        .filter(|&&(_, w)| (w == Weight::Solid) == solid)
        .map(|&(u, _)| x[u])
        .collect();
    if xs.is_empty() {
        return Want {
            at: x[v],
            hold: HOLD_FREE,
            solid: false,
        };
    }
    let count = xs.len() as i64;
    let hold = match g.nodes[v] {
        Node::Lane => HOLD_LANE,
        Node::Box(_) => HOLD_READ * count,
    };
    Want {
        at: round_div(i128::from(xs.iter().sum::<i64>()), i128::from(count)),
        hold,
        solid,
    }
}

/// Each node's `y = x − offset` for one layer, `y` non-decreasing along
/// the row so the spacing holds, placed lexicographically by class:
/// first the solid nodes alone, by [`pool_adjacent_violators`] over
/// their own targets (the offsets already leave room for every node
/// between them), then each run of other nodes between two solid ones
/// by the same fit, clamped between those two `y`s. The clamp is the
/// exact least-squares fit under the bound, because a bound shared by a
/// whole run commutes with isotonic regression, and it never moves a
/// solid node.
fn fit_layer(wants: &[Want], offsets: &[i64]) -> Vec<i64> {
    let target = |i: usize| (wants[i].at - offsets[i], wants[i].hold);
    let mut y = vec![0i64; wants.len()];
    let solid: Vec<usize> = (0..wants.len()).filter(|&i| wants[i].solid).collect();
    let fitted = pool_adjacent_violators(&solid.iter().map(|&i| target(i)).collect::<Vec<_>>());
    for (&i, yi) in solid.iter().zip(fitted) {
        y[i] = yi;
    }
    let mut i = 0;
    while i < wants.len() {
        if wants[i].solid {
            i += 1;
            continue;
        }
        let start = i;
        while i < wants.len() && !wants[i].solid {
            i += 1;
        }
        let lo = start.checked_sub(1).map_or(i64::MIN, |p| y[p]);
        let hi = if i < wants.len() { y[i] } else { i64::MAX };
        let run: Vec<(i64, i64)> = (start..i).map(target).collect();
        for (k, yk) in pool_adjacent_violators(&run).into_iter().enumerate() {
            y[start + k] = yk.clamp(lo, hi);
        }
    }
    y
}

/// `num / den` rounded to the nearest integer, halves up; `den > 0`.
fn round_div(num: i128, den: i128) -> i64 {
    (2 * num + den).div_euclid(2 * den) as i64
}

/// The `y`s minimising `Σ hold·(y − target)²` subject to `y`
/// non-decreasing (isotonic regression), each from a `(target, hold)`,
/// solved exactly by pooling adjacent blocks whose means are out of
/// order. With `y = x − offset`, "non-decreasing" is "each node at least
/// its offset's distance right of the one before".
fn pool_adjacent_violators(items: &[(i64, i64)]) -> Vec<i64> {
    // A block: Σ hold·target, Σ hold, and how many nodes it pools.
    let mut blocks: Vec<(i128, i128, usize)> = Vec::with_capacity(items.len());
    for &(target, hold) in items {
        let mut cur = (
            i128::from(hold) * i128::from(target),
            i128::from(hold),
            1usize,
        );
        while let Some(&prev) = blocks.last() {
            if prev.0 * cur.1 > cur.0 * prev.1 {
                blocks.pop();
                cur = (prev.0 + cur.0, prev.1 + cur.1, prev.2 + cur.2);
            } else {
                break;
            }
        }
        blocks.push(cur);
    }
    blocks
        .iter()
        .flat_map(|&(sum, hold, count)| std::iter::repeat_n(round_div(sum, hold), count))
        .collect()
}

/// Rectangles from the centres and the layer bands, and each arrow's
/// route down through its lane.
fn geometry(
    sizes: &[Size],
    g: &Layered,
    order: &[Vec<usize>],
    x: &[i64],
    layers: Vec<usize>,
    spacing: Spacing,
) -> Layout {
    let left = (0..sizes.len())
        .map(|v| x[v] - g.half[v])
        .chain(order.iter().flatten().map(|&v| x[v]))
        .min()
        .unwrap_or(0);
    let mut band_top = Vec::with_capacity(order.len());
    let mut band_h = Vec::with_capacity(order.len());
    let mut top = 0i64;
    for row in order {
        let h = row
            .iter()
            .filter_map(|&v| match g.nodes[v] {
                Node::Box(b) => Some(i64::from(sizes[b].h)),
                Node::Lane => None,
            })
            .max()
            .unwrap_or(0);
        band_top.push(top);
        band_h.push(h);
        top += h + i64::from(spacing.layer_gap);
    }
    let boxes: Vec<Rect> = sizes
        .iter()
        .enumerate()
        .map(|(v, s)| {
            let l = g.layer[v];
            let y = band_top[l] + (band_h[l] - i64::from(s.h)) / 2;
            let x0 = x[v] - g.half[v] - left;
            Rect {
                min: Point { x: x0, y },
                max: Point {
                    x: x0 + i64::from(s.w),
                    y: y + i64::from(s.h),
                },
            }
        })
        .collect();
    let paths = g
        .chains
        .iter()
        .map(|chain| {
            // Every node is crossed vertically at its own `x` for the
            // whole height of its band, so the only slanted segments lie
            // in the gaps between bands, where there are no boxes.
            let mut path: Vec<Point> = Vec::with_capacity(2 * chain.len());
            let last = chain.len() - 1;
            for (i, &v) in chain.iter().enumerate() {
                let cx = x[v] - left;
                let l = g.layer[v];
                let (from, to) = match g.nodes[v] {
                    Node::Box(b) if i == 0 => (boxes[b].max.y, band_top[l] + band_h[l]),
                    Node::Box(b) if i == last => (band_top[l], boxes[b].min.y),
                    _ => (band_top[l], band_top[l] + band_h[l]),
                };
                for y in [from, to] {
                    let p = Point { x: cx, y };
                    if path.last() != Some(&p) {
                        path.push(p);
                    }
                }
            }
            path
        })
        .collect();
    Layout {
        boxes,
        layers,
        paths,
    }
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]
    #![allow(clippy::panic)]

    use super::*;

    const BOX: Size = Size { w: 120, h: 40 };

    fn solid(read: usize, reader: usize) -> Arrow {
        Arrow {
            read,
            reader,
            weight: Weight::Solid,
            key: 0,
        }
    }

    fn reference(read: usize, reader: usize) -> Arrow {
        Arrow {
            read,
            reader,
            weight: Weight::Reference,
            key: 0,
        }
    }

    /// A document shaped like the 165-body corpus assembly, built by
    /// arithmetic rather than drawn at random: per body a sketch, an
    /// extrude of it, a fillet reading the extrude solidly and its edges
    /// by reference, and a placement; mates observing two placements;
    /// one assembly reading every fillet and placement. Datums are read
    /// by reference across the document. `bodies` scales it.
    fn assembly(bodies: usize) -> (Vec<Size>, Vec<Arrow>) {
        let datums = 3;
        let mut sizes = vec![Size { w: 80, h: 30 }; datums];
        let mut arrows = Vec::new();
        let mut fillets = Vec::new();
        let mut placements = Vec::new();
        for b in 0..bodies {
            let sketch = sizes.len();
            let extrude = sketch + 1;
            let fillet = sketch + 2;
            let placement = sketch + 3;
            // Widths and heights vary, so the bands and gaps are not uniform.
            sizes.push(Size {
                w: 90 + (b % 4) as u32 * 20,
                h: 50,
            });
            sizes.push(BOX);
            sizes.push(Size {
                w: 100,
                h: 30 + (b % 3) as u32 * 10,
            });
            sizes.push(Size { w: 70, h: 30 });
            arrows.push(reference(b % datums, sketch));
            arrows.push(solid(sketch, extrude));
            arrows.push(solid(extrude, fillet));
            arrows.push(reference(extrude, fillet));
            if b % 5 == 0 && b > 0 {
                // A cut tool from an earlier body: a solid read across.
                arrows.push(solid(fillets[(b * 7) % b], fillet));
            }
            arrows.push(reference((b + 1) % datums, placement));
            fillets.push(fillet);
            placements.push(placement);
        }
        for b in 0..bodies / 2 {
            let mate = sizes.len();
            sizes.push(Size { w: 60, h: 24 });
            arrows.push(reference(placements[b], mate));
            arrows.push(reference(placements[(b * 37 + 11) % bodies], mate));
        }
        let top = sizes.len();
        sizes.push(Size { w: 200, h: 60 });
        for &f in &fillets {
            arrows.push(solid(f, top));
        }
        for &p in &placements {
            arrows.push(reference(p, top));
        }
        (sizes, arrows)
    }

    /// Whether the segment `a`–`b` meets the open interior of `r`: the
    /// separating-axis test, exact over integers.
    fn segment_enters(a: Point, b: Point, r: &Rect) -> bool {
        if a.x.max(b.x) <= r.min.x
            || a.x.min(b.x) >= r.max.x
            || a.y.max(b.y) <= r.min.y
            || a.y.min(b.y) >= r.max.y
        {
            return false;
        }
        let side = |p: Point| {
            let c = i128::from(b.x - a.x) * i128::from(p.y - a.y)
                - i128::from(b.y - a.y) * i128::from(p.x - a.x);
            c.signum()
        };
        let corners = [
            r.min,
            r.max,
            Point {
                x: r.min.x,
                y: r.max.y,
            },
            Point {
                x: r.max.x,
                y: r.min.y,
            },
        ];
        corners.iter().any(|&p| side(p) > 0) && corners.iter().any(|&p| side(p) < 0)
    }

    /// Every arrow points down, starts at its read box and ends at its
    /// reader, and crosses no other box; no two boxes overlap.
    fn check_invariants(sizes: &[Size], arrows: &[Arrow], out: &Layout) {
        assert_eq!(out.boxes.len(), sizes.len(), "one rectangle per box");
        assert_eq!(out.paths.len(), arrows.len(), "one path per arrow");
        for (v, (r, s)) in out.boxes.iter().zip(sizes).enumerate() {
            assert_eq!(
                (r.max.x - r.min.x, r.max.y - r.min.y),
                (i64::from(s.w), i64::from(s.h)),
                "box {v} keeps its size"
            );
        }
        for (i, (a, path)) in arrows.iter().zip(&out.paths).enumerate() {
            let (from, to) = (out.boxes[a.read], out.boxes[a.reader]);
            assert!(
                out.layers[a.reader] > out.layers[a.read],
                "arrow {i} {a:?} points down a layer"
            );
            assert!(
                from.max.y < to.min.y,
                "arrow {i} {a:?}: read box above reader"
            );
            let (first, last) = (path[0], path[path.len() - 1]);
            assert!(
                first.y == from.max.y && (from.min.x..=from.max.x).contains(&first.x),
                "arrow {i} {a:?} leaves the read box's bottom edge: {first:?} vs {from:?}"
            );
            assert!(
                last.y == to.min.y && (to.min.x..=to.max.x).contains(&last.x),
                "arrow {i} {a:?} lands on the reader's top edge: {last:?} vs {to:?}"
            );
            for (k, seg) in path.windows(2).enumerate() {
                assert!(
                    seg[0].y <= seg[1].y,
                    "arrow {i} {a:?} turns up at segment {k}"
                );
                for (v, r) in out.boxes.iter().enumerate() {
                    if v != a.read && v != a.reader {
                        assert!(
                            !segment_enters(seg[0], seg[1], r),
                            "arrow {i} {a:?} segment {k} {seg:?} crosses box {v} {r:?}"
                        );
                    }
                }
            }
        }
        for i in 0..out.boxes.len() {
            for j in i + 1..out.boxes.len() {
                assert!(
                    !out.boxes[i].overlaps(&out.boxes[j]),
                    "boxes {i} {:?} and {j} {:?} overlap",
                    out.boxes[i],
                    out.boxes[j]
                );
            }
        }
    }

    #[test]
    fn arrows_point_down_and_nothing_overlaps_at_assembly_scale() {
        let (sizes, arrows) = assembly(40);
        let out = layout(&sizes, &arrows, Spacing::default());
        check_invariants(&sizes, &arrows, &out);
        let long = arrows
            .iter()
            .zip(&out.paths)
            .filter(|(a, _)| out.layers[a.reader] > out.layers[a.read] + 1)
            .count();
        assert!(long > 0, "the fixture routes some arrow across a layer");
    }

    #[test]
    fn a_long_arrow_is_routed_through_every_layer_between() {
        // 0 → 1 → 2 → 3 solidly, and 0 → 3 by reference across two layers.
        let sizes = vec![BOX; 4];
        let arrows = vec![solid(0, 1), solid(1, 2), solid(2, 3), reference(0, 3)];
        let out = layout(&sizes, &arrows, Spacing::default());
        check_invariants(&sizes, &arrows, &out);
        assert_eq!(out.layers, vec![0, 1, 2, 3], "longest-path layers");
        let lane = &out.paths[3];
        for l in [1, 2] {
            let band = out.boxes[l];
            assert!(
                lane.iter()
                    .any(|p| p.y == band.min.y && (p.x < band.min.x || p.x > band.max.x)),
                "the long arrow passes layer {l} beside its box: {lane:?}"
            );
        }
    }

    #[test]
    fn identical_structure_gives_identical_layout_in_any_arrow_order() {
        let (sizes, arrows) = assembly(30);
        let once = layout(&sizes, &arrows, Spacing::default());
        let again = layout(&sizes, &arrows, Spacing::default());
        assert_eq!(once, again, "same input, same layout");

        // The fixture repeats no arrow, so each path has one owner.
        let mut seen = arrows.clone();
        seen.sort();
        seen.dedup();
        assert_eq!(seen.len(), arrows.len(), "the fixture repeats no arrow");
        let reversed: Vec<Arrow> = arrows.iter().rev().copied().collect();
        let flipped = layout(&sizes, &reversed, Spacing::default());
        assert_eq!(once.boxes, flipped.boxes, "boxes ignore arrow order");
        let unflipped: Vec<Vec<Point>> = flipped.paths.into_iter().rev().collect();
        assert_eq!(once.paths, unflipped, "paths ignore arrow order");
    }

    /// A fillet of a fillet: each link reads the one above solidly and
    /// also reads a reference — once from the link itself (the edges it
    /// rounds), once from a datum off to the side.
    #[test]
    fn a_chain_of_solid_reads_draws_as_one_vertical_line() {
        for side_reference in [false, true] {
            let links = 6;
            // Datums first in evaluation order, so they seed left of the
            // chain and pull on it from there.
            let datums = if side_reference { links } else { 0 };
            let mut sizes = vec![Size { w: 60, h: 30 }; datums];
            let first = sizes.len();
            sizes.extend(std::iter::repeat_n(BOX, links));
            let mut arrows = Vec::new();
            for k in 1..links {
                arrows.push(solid(first + k - 1, first + k));
                if side_reference {
                    arrows.push(reference(k, first + k));
                } else {
                    arrows.push(reference(first + k - 1, first + k));
                }
            }
            let out = layout(&sizes, &arrows, Spacing::default());
            check_invariants(&sizes, &arrows, &out);
            for (a, path) in arrows.iter().zip(&out.paths) {
                if a.weight == Weight::Solid {
                    assert!(
                        path.iter().all(|p| p.x == path[0].x),
                        "side_reference={side_reference}: link {a:?} is vertical: {path:?}"
                    );
                }
            }
            let centres: Vec<i64> = (first..first + links)
                .map(|v| out.boxes[v].min.x + out.boxes[v].max.x)
                .collect();
            assert!(
                centres.iter().all(|&c| c == centres[0]),
                "side_reference={side_reference}: the chain is one column: {centres:?}"
            );
        }
    }

    #[test]
    fn the_sweeps_undo_a_crossing_the_evaluation_order_seeds() {
        // Sources 0 and 1; evaluation order seeds 2 (reads 1) left of 3
        // (reads 0), which crosses; the sweeps must uncross it.
        let sizes = vec![BOX; 4];
        let arrows = vec![solid(1, 2), solid(0, 3)];
        let out = layout(&sizes, &arrows, Spacing::default());
        check_invariants(&sizes, &arrows, &out);
        let left_of = |a: usize, b: usize| out.boxes[a].max.x <= out.boxes[b].min.x;
        assert_eq!(
            left_of(0, 1),
            left_of(3, 2),
            "the readers sit in their reads' order: {:?}",
            out.boxes
        );
    }

    /// A reference reader beside a solid chain does not pull the chain
    /// off its column: the class rule holds across the layer, not only
    /// in each node's own target.
    #[test]
    fn a_reference_sibling_does_not_bend_a_solid_chain() {
        let sizes = vec![BOX; 4];
        let arrows = vec![solid(0, 1), solid(1, 2), reference(0, 3)];
        let out = layout(&sizes, &arrows, Spacing::default());
        check_invariants(&sizes, &arrows, &out);
        let c: Vec<i64> = (0..3)
            .map(|v| out.boxes[v].min.x + out.boxes[v].max.x)
            .collect();
        assert!(
            c.iter().all(|&x| x == c[0]),
            "chain bent by a reference sibling: {c:?}"
        );
    }

    /// Reference lanes from the chain's base pass every link; they fit
    /// around the chain rather than bending it.
    #[test]
    fn reference_lanes_from_the_base_do_not_bend_the_chain() {
        let links = 6;
        let sizes = vec![BOX; links];
        let mut arrows = Vec::new();
        for k in 1..links {
            arrows.push(solid(k - 1, k));
            if k >= 2 {
                arrows.push(reference(0, k));
            }
        }
        let out = layout(&sizes, &arrows, Spacing::default());
        check_invariants(&sizes, &arrows, &out);
        let c: Vec<i64> = (0..links)
            .map(|v| out.boxes[v].min.x + out.boxes[v].max.x)
            .collect();
        assert!(
            c.iter().all(|&x| x == c[0]),
            "chain bent by reference lanes: {c:?}"
        );
    }

    /// Counterexample search over random DAGs (shape 1): the seed only
    /// picks which DAGs are tried, and every one must hold. Each arrow
    /// carries a distinct `key`, so a shuffle must carry each path with
    /// its arrow, twin arrows included.
    #[test]
    fn random_dags_keep_the_invariants_in_any_arrow_order() {
        let mut seed = 0x2545_f491_4f6c_dd1du64;
        let mut rnd = |m: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % m
        };
        let spacings = [
            Spacing::default(),
            Spacing {
                box_gap: 0,
                lane_gap: 0,
                layer_gap: 1,
            },
            Spacing {
                box_gap: 1,
                lane_gap: 1,
                layer_gap: 1,
            },
        ];
        for case in 0..8 {
            let n = 5 + rnd(40) as usize;
            let sizes: Vec<Size> = (0..n)
                .map(|_| Size {
                    w: 1 + rnd(400) as u32,
                    h: 1 + rnd(120) as u32,
                })
                .collect();
            let mut arrows = Vec::new();
            for r in 1..n {
                for _ in 0..rnd(4) {
                    let read = rnd(r as u64) as usize;
                    let weight = if rnd(2) == 0 {
                        Weight::Solid
                    } else {
                        Weight::Reference
                    };
                    arrows.push(Arrow {
                        read,
                        reader: r,
                        weight,
                        key: arrows.len() as u32,
                    });
                }
            }
            for r in 1..n {
                if rnd(3) == 0 {
                    // A twin of an existing arrow but for its key.
                    arrows.push(Arrow {
                        key: arrows.len() as u32,
                        ..reference(0, r)
                    });
                    arrows.push(Arrow {
                        key: arrows.len() as u32,
                        ..reference(0, r)
                    });
                }
            }
            for sp in spacings {
                let out = layout(&sizes, &arrows, sp);
                check_invariants(&sizes, &arrows, &out);
                let mut perm: Vec<usize> = (0..arrows.len()).collect();
                for i in (1..perm.len()).rev() {
                    perm.swap(i, rnd(i as u64 + 1) as usize);
                }
                let shuffled: Vec<Arrow> = perm.iter().map(|&i| arrows[i]).collect();
                let again = layout(&sizes, &shuffled, sp);
                assert_eq!(
                    out.boxes, again.boxes,
                    "case {case} {sp:?}: boxes depend on arrow order"
                );
                for (j, &i) in perm.iter().enumerate() {
                    assert_eq!(
                        out.paths[i], again.paths[j],
                        "case {case} {sp:?}: the path of {:?} moved",
                        arrows[i]
                    );
                }
            }
        }
    }

    /// The layout's cost at the corpus scale. It asserts nothing, so it
    /// is not a gate; run it with
    /// `cargo nextest run -p viewer --run-ignored only layout_time --no-capture`.
    #[test]
    #[ignore = "a timing to read, not a gate"]
    fn layout_time_at_assembly_scale() {
        for bodies in [75, 165] {
            let (sizes, arrows) = assembly(bodies);
            let start = std::time::Instant::now();
            let runs = 5;
            for _ in 0..runs {
                std::hint::black_box(layout(&sizes, &arrows, Spacing::default()));
            }
            println!(
                "{bodies} bodies: {} boxes, {} arrows, {:?} per layout",
                sizes.len(),
                arrows.len(),
                start.elapsed() / runs
            );
        }
    }
}
