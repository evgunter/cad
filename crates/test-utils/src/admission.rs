//! **The admission floor's family harness**: the draws, the measure and
//! the budget every family row of the floor reads its site's own formula
//! by (the geom-core README, "Float rounding"). A family row lives beside
//! its site, calls the site's generic formula at `f64` and at `Interval`
//! on each draw, and hands this harness the value and its enclosure's two
//! ends; the harness holds the value within the floor of both ends.
//!
//! The harness is plain `f64`: the box, the unit roundoff and the floor
//! are handed in ([`Floor`]), so this crate needs no kernel crate.
//!
//! Two draws:
//!
//! - [`at_corners`]: the two points at opposite corners of the session
//!   box, each inset by no more than its geometry needs, so every
//!   reading carries the diagonal as its longest length. The rows hold
//!   these to the budget.
//! - [`within_the_reach`]: two stored points inside a rounding reach, on
//!   opposite sides of the box's centre: carriers the reach door admits.
//!   The rows print these, beside the budget, not held to it.
//! - [`in_the_box`]: two stored points anywhere in the box shrunk by the
//!   draw's lengths, half of them pushed to its faces and corners, the
//!   lengths five times the held rows' (radii up to a kilometre,
//!   [`up_to_the_box`]): every stored extent inside the box. The rows
//!   print these, beside the budget, not held to it.

use crate::fuzz::{self, Rng};

/// A point or a direction.
pub type V = [f64; 3];

/// **The box and the floor a family is read against**: the session
/// box's half-extent and diagonal, the unit roundoff and the admission
/// floor, as the kernel states them.
#[derive(Clone, Copy, Debug)]
pub struct Floor {
    /// The session box's half-extent, m.
    pub extent: f64,
    /// The session box's diagonal, m.
    pub diagonal: f64,
    /// The unit roundoff `u`.
    pub roundoff: f64,
    /// The admission floor, m.
    pub floor: f64,
}

impl Floor {
    /// The unit a spread is read in, `u·D`.
    #[must_use]
    pub fn unit(&self) -> f64 {
        self.roundoff * self.diagonal
    }

    /// The budget in `u·D`: the admission floor.
    #[must_use]
    pub fn budget(&self) -> f64 {
        self.floor / self.unit()
    }

    /// **How far a reading's `f64` value stands from the farther end of
    /// its enclosure `[lo, hi]`**, in `u·D`: the figure the floor holds
    /// to its budget.
    #[must_use]
    pub fn spread(&self, value: f64, lo: f64, hi: f64) -> f64 {
        (value - lo).abs().max((value - hi).abs()) / self.unit()
    }
}

/// One draw: two points, two stored unit directions, three stored
/// lengths and a stored angle's cosine and sine.
#[derive(Clone, Copy, Debug)]
pub struct Draw {
    /// The first point.
    pub p: V,
    /// The second point.
    pub q: V,
    /// The first stored unit direction.
    pub a: V,
    /// The second stored unit direction.
    pub b: V,
    /// Three stored lengths.
    pub lengths: [f64; 3],
    /// A stored angle's cosine and sine.
    pub cs: (f64, f64),
}

/// One reading of a draw: its `f64` value and its enclosure's ends.
#[derive(Clone, Copy, Debug)]
pub struct Reading {
    /// The `f64` reading.
    pub value: f64,
    /// The enclosure's low end.
    pub lo: f64,
    /// The enclosure's high end.
    pub hi: f64,
}

fn norm(v: V) -> f64 {
    (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()
}

/// A unit direction as a site stores it: normalized at `f64`, its bits
/// then read as exact.
pub fn unit(rng: &mut Rng) -> V {
    loop {
        let v = [
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        ];
        let n = norm(v);
        if n > 0.1 {
            return v.map(|x| x / n);
        }
    }
}

/// The rest of a draw about its two points.
fn about(rng: &mut Rng, (p, q): (V, V), lengths: [f64; 3]) -> Draw {
    // A stored angle's cosine and sine: a point uniform in the unit disc,
    // away from its centre, normalized at `f64` as a site stores it.
    let cs = loop {
        let (c, s) = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
        let n = norm([c, s, 0.0]);
        if n > 0.1 && n <= 1.0 {
            break (c / n, s / n);
        }
    };
    Draw {
        p,
        q,
        a: unit(rng),
        b: unit(rng),
        lengths,
        cs,
    }
}

/// **Two points a diagonal apart**: a corner of the box and the corner
/// opposite, each pulled in along every axis by the draw's lengths and a
/// metre.
pub fn at_corners(floor: &Floor, rng: &mut Rng, lengths: [f64; 3]) -> Draw {
    let e = floor.extent - (lengths.iter().sum::<f64>() + 1.0);
    let mut sign = || if rng.below(2) == 0 { -1.0 } else { 1.0 };
    let s = [sign(), sign(), sign()];
    let mut jitter = || rng.range(0.0, 1.0);
    let p = [
        s[0] * (e - jitter()),
        s[1] * (e - jitter()),
        s[2] * (e - jitter()),
    ];
    let q = [
        -s[0] * (e - jitter()),
        -s[1] * (e - jitter()),
        -s[2] * (e - jitter()),
    ];
    about(rng, (p, q), lengths)
}

/// **Two stored points inside the rounding reach `reach`**, on opposite
/// sides of the box's centre, each 0.9 to 1.0 of 0.99 reach out: carriers
/// the reach door admits, whatever the box.
pub fn within_the_reach(reach: f64, rng: &mut Rng, lengths: [f64; 3]) -> Draw {
    let d = unit(rng);
    let (cp, cq) = (
        0.99 * reach * rng.range(0.9, 1.0),
        0.99 * reach * rng.range(0.9, 1.0),
    );
    about(rng, (d.map(|x| x * cp), d.map(|x| -x * cq)), lengths)
}

/// **Two stored points anywhere in the box**, each uniform in the box
/// shrunk along every axis by the sum of the draw's lengths (a torus's
/// `R + r` and more), so every stored extent lies inside the box; on
/// half the draws each coordinate is pushed, with even odds, to the
/// shrunk box's face, so its faces, edges and corners are read.
pub fn in_the_box(floor: &Floor, rng: &mut Rng, lengths: [f64; 3]) -> Draw {
    let e = (floor.extent - lengths.iter().sum::<f64>()).max(0.0);
    let pushed = rng.below(2) == 0;
    let mut coordinate = || {
        if pushed && rng.below(2) == 0 {
            if rng.below(2) == 0 { -e } else { e }
        } else {
            rng.range(-e, e)
        }
    };
    let p = [coordinate(), coordinate(), coordinate()];
    let q = [coordinate(), coordinate(), coordinate()];
    about(rng, (p, q), lengths)
}

/// **A family's lengths five times over**, redrawn until their sum is a
/// metre inside the box's half-extent: the held rows' radii up to 200 m
/// become radii up to a kilometre, for [`in_the_box`].
pub fn up_to_the_box(
    floor: &Floor,
    lengths: impl Fn(&mut Rng) -> [f64; 3],
) -> impl Fn(&mut Rng) -> [f64; 3] {
    let extent = floor.extent;
    move |rng: &mut Rng| loop {
        let l = lengths(rng).map(|x| 5.0 * x);
        if l.iter().sum::<f64>() < extent - 1.0 {
            return l;
        }
    }
}

/// A torus's two radii and a sphere's, up to 200 m.
pub fn ring(rng: &mut Rng) -> [f64; 3] {
    let big = rng.log_uniform(1e-2, 2e2);
    let small = big * rng.range(0.05, 0.95);
    [big, small, rng.log_uniform(1e-3, 2e2)]
}

/// One length, log-uniform on `[lo, hi]`.
pub fn one(lo: f64, hi: f64) -> impl Fn(&mut Rng) -> f64 {
    move |rng: &mut Rng| rng.log_uniform(lo, hi)
}

/// Whether a family's sweep holds its readings to the budget or prints
/// them beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Held {
    /// Each reading within the floor of both ends of its enclosure.
    ToTheBudget,
    /// Printed beside the budget, never asserted.
    Printed,
}

/// **A family's sweep**: `reads` on each draw, every value finite and,
/// where `held` says, within the floor of both ends of its enclosure.
/// Returns the worst spread read, in `u·D`, and prints it.
///
/// # Panics
///
/// Where a reading is not finite, or, held to the budget, stands past
/// the floor.
pub fn family(
    floor: &Floor,
    label: &str,
    held: Held,
    lengths: impl Fn(&mut Rng) -> [f64; 3],
    draw: impl Fn(&mut Rng, [f64; 3]) -> Draw,
    reads: impl Fn(&Draw) -> Vec<Reading>,
) -> f64 {
    let mut rng = fuzz::start(label);
    let mut worst = 0.0_f64;
    let mut worst_at = None;
    for i in 0..fuzz::scaled(4_000) {
        let l = lengths(&mut rng);
        let d = draw(&mut rng, l);
        for (k, r) in reads(&d).into_iter().enumerate() {
            assert!(
                r.value.is_finite() && r.lo.is_finite() && r.hi.is_finite(),
                "{label} draw {i} reading {k}: not finite ({r:?}) on {d:?}; {}",
                fuzz::replay()
            );
            let s = floor.spread(r.value, r.lo, r.hi);
            if held == Held::ToTheBudget {
                assert!(
                    s <= floor.budget(),
                    "{label} draw {i} reading {k}: the f64 value {:e} stands {s:.2} u·D from its \
                     enclosure [{:e}, {:e}], past the floor's {:.0} u·D, on {d:?}; {}",
                    r.value,
                    r.lo,
                    r.hi,
                    floor.budget(),
                    fuzz::replay()
                );
            }
            if s > worst || worst_at.is_none() {
                worst = s;
                worst_at = Some((k, r, d));
            }
        }
    }
    let how = match held {
        Held::ToTheBudget => "held",
        Held::Printed => "printed, not held",
    };
    println!(
        "[family] {label}: worst {worst:.2} u·D of {:.0} ({how})",
        floor.budget()
    );
    if let Some((k, r, d)) = worst_at {
        println!("[family] {label}: worst at reading {k} {r:?} on {d:?}");
    }
    worst
}
