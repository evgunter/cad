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

    /// Does its material hold two walls everywhere: does the hollow, grown
    /// back by `t`, cover it? Where a wall is thinner than `2t` no cube fits
    /// and nothing grows back.
    #[must_use]
    pub fn has_room(&self, t: f64) -> bool {
        let back: Vec<Ranges> = self
            .hollow(t)
            .filled()
            .into_iter()
            .map(|c| grown(c, t))
            .collect();
        let near = |c: &Ranges, b: &Ranges| c.iter().zip(b).all(|(c, b)| b.0 < c.1 && c.0 < b.1);
        self.filled().iter().all(|cell| {
            let over: Vec<Ranges> = back.iter().copied().filter(|b| near(cell, b)).collect();
            // What of the cell no grown one covers, cut by one after another.
            let mut left = vec![*cell];
            for b in over {
                left = left
                    .into_iter()
                    .flat_map(|piece| outside(piece, &b))
                    .collect();
            }
            // The planes are met to rounding.
            left.iter()
                .all(|p| p.iter().any(|(lo, hi)| hi - lo < 1e-12))
        })
    }
}

/// What of `piece` is outside `b`, in up to six boxes.
fn outside(piece: Ranges, b: &Ranges) -> Vec<Ranges> {
    let mut out = Vec::new();
    let mut rest = piece;
    for axis in 0..3 {
        let (lo, hi) = rest[axis];
        let (from, to) = (b[axis].0.clamp(lo, hi), b[axis].1.clamp(lo, hi));
        for side in [(lo, from), (to, hi)] {
            if side.0 < side.1 {
                let mut part = rest;
                part[axis] = side;
                out.push(part);
            }
        }
        rest[axis] = (from, to);
        if from >= to {
            break;
        }
    }
    out
}
