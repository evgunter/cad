//! **A block with boxes cut from it**, all square to the axes, and the
//! volume of the hollow its walls leave, counted on a grid.
//!
//! The hollow of a wall `t` thick is where a cube of half-side `t` fits:
//! inside the block drawn in by `t`, and outside every cut grown by `t`.
//! Each region is a union of the cells between the boxes' own planes, so
//! its volume is a sum over cells and nothing of the kernel's is in it.
//!
//! It is for faces that stand level with each other, and for volumes. Parts
//! that lean or are opened are drawn and judged in `sweep`'s
//! `tests/flat_parts`, which reads polygons in place of cells.

use geom_core::Tol;
use topo::AtRestBody;

/// A box by its range along each axis, in metres.
pub type Ranges = [(f64, f64); 3];

/// **The block `block` less every box of `cuts`.** A cut may run out of the
/// block, and may run into another.
#[derive(Clone, Debug)]
pub struct CutBlock {
    pub block: Ranges,
    pub cuts: Vec<Ranges>,
}

fn grown(of: Ranges, by: f64) -> Ranges {
    of.map(|(lo, hi)| (lo - by, hi + by))
}

fn holds(of: &Ranges, p: [f64; 3]) -> bool {
    of.iter().zip(p).all(|(&(lo, hi), x)| lo < x && x < hi)
}

/// The boxes' planes along `axis`, and midway between each two.
fn cells(of: &[Ranges], axis: usize) -> Vec<(f64, f64)> {
    let mut at: Vec<f64> = of.iter().flat_map(|b| [b[axis].0, b[axis].1]).collect();
    at.sort_by(f64::total_cmp);
    at.windows(2).map(|w| (w[0], w[1])).collect()
}

impl CutBlock {
    /// The block less each cut in turn, finished.
    ///
    /// # Panics
    /// Where a cut does not build.
    #[must_use]
    pub fn body(&self, tol: Tol) -> AtRestBody<f64> {
        let finished =
            |[x, y, z]: Ranges| super::finished("a box", super::brick::<f64>(x, y, z, tol), tol);
        self.cuts.iter().fold(finished(self.block), |body, &cut| {
            let out = topo::subtract(&body, &finished(cut), tol)
                .unwrap_or_else(|e| panic!("{self:?}: the cut {cut:?}: {e}"));
            let left = out
                .body()
                .unwrap_or_else(|| panic!("{self:?}: nothing left"));
            super::finished("the cut block", topo::Body::clone(&left.body), tol)
        })
    }

    /// The part drawn in by `t`: what is left for a hollow.
    #[must_use]
    pub fn hollow(&self, t: f64) -> Self {
        Self {
            block: grown(self.block, -t),
            cuts: self.cuts.iter().map(|&c| grown(c, t)).collect(),
        }
    }

    /// The cells of the grid of all its planes that are in it.
    fn filled(&self) -> Vec<Ranges> {
        let planes: Vec<Ranges> = self.cuts.iter().copied().chain([self.block]).collect();
        let [xs, ys, zs] = [0, 1, 2].map(|axis| cells(&planes, axis));
        let mut out = Vec::new();
        for &x in &xs {
            for &y in &ys {
                for &z in &zs {
                    let cell = [x, y, z];
                    let mid = cell.map(|(lo, hi)| geom_core::mid_param(lo, hi));
                    if holds(&self.block, mid) && !self.cuts.iter().any(|c| holds(c, mid)) {
                        out.push(cell);
                    }
                }
            }
        }
        out
    }

    #[must_use]
    pub fn volume(&self) -> f64 {
        let filled = self.filled();
        filled
            .iter()
            .map(|c| c.iter().map(|(lo, hi)| hi - lo).product::<f64>())
            .sum()
    }

    /// The volume of its sealed shell.
    #[must_use]
    pub fn walls(&self, t: f64) -> f64 {
        self.volume() - self.hollow(t).volume()
    }

    /// **Does it have room for a wall `t` thick**: does no wall run into
    /// another as each goes in by up to `t`?
    ///
    /// While none does, the hollow keeps its faces, edges and corners, and its
    /// volume is one cubic of the wall. That cubic is found on walls too thin
    /// for any two planes to have passed each other, and asked for at `t`. Two
    /// walls that have met leave the hollow with another volume: a neck closed,
    /// or two slots corner to corner whose walls overlap. Lengths are whole
    /// nanometres, so nothing is rounded.
    ///
    /// # Panics
    /// Where two of its planes stand nearer than 7 nm.
    #[must_use]
    pub fn has_room(&self, t: f64) -> bool {
        let whole = |x: f64| (x * 1e9).round() as i128;
        let boxes = |of: &[Ranges]| -> Vec<[(i128, i128); 3]> {
            of.iter()
                .map(|b| b.map(|(lo, hi)| (whole(lo), whole(hi))))
                .collect()
        };
        let (block, cuts) = (boxes(&[self.block])[0], boxes(&self.cuts));
        let planes = |axis: usize, t: i128| -> Vec<i128> {
            let grown = cuts.iter().map(|c| (c[axis].0 - t, c[axis].1 + t));
            let mut at: Vec<i128> = grown
                .chain([(block[axis].0 + t, block[axis].1 - t)])
                .flat_map(|(lo, hi)| [lo, hi])
                .collect();
            at.sort_unstable();
            at.dedup();
            at
        };
        let hollow = |t: i128| -> i128 {
            let [xs, ys, zs] = [0, 1, 2].map(|axis| planes(axis, t));
            let mut volume = 0;
            for x in xs.windows(2) {
                for y in ys.windows(2) {
                    for z in zs.windows(2) {
                        let cell = [x, y, z];
                        let within = |b: &[(i128, i128); 3], t: i128| {
                            (b.iter().zip(cell))
                                .all(|(&(lo, hi), c)| lo - t <= c[0] && c[1] <= hi + t)
                        };
                        if within(&block, -t) && !cuts.iter().any(|c| within(c, t)) {
                            volume += cell.iter().map(|c| c[1] - c[0]).product::<i128>();
                        }
                    }
                }
            }
            volume
        };
        let least = (0..3)
            .flat_map(|axis| {
                planes(axis, 0)
                    .windows(2)
                    .map(|w| w[1] - w[0])
                    .collect::<Vec<_>>()
            })
            .min()
            .expect("a block has planes");
        let h = least / 7;
        assert!(h > 0, "two planes {least} nm apart");
        let [v0, v1, v2, v3] = [0, 1, 2, 3].map(|k| hollow(k * h));
        // What the volume goes by for each corner, each length of edge and
        // each area: its differences, over the powers of `h`.
        let corners = (v3 - 3 * v2 + 3 * v1 - v0) / (6 * h.pow(3));
        let edges = (v2 - 2 * v1 + v0 - 6 * corners * h.pow(3)) / (2 * h.pow(2));
        let areas = (v1 - v0) / h - edges * h - corners * h.pow(2);
        let t = whole(t);
        hollow(t) == v0 + t * (areas + t * (edges + t * corners))
    }
}
