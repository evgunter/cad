//! **The admission floor's family harness**: the draws, the measure and
//! the budget every family row of the floor reads its site's own formula
//! by (the geom-core README, "Float rounding"). A family row lives beside
//! its site, calls the site's generic formula at `f64` and at `Interval`
//! on each draw, and hands this harness the value and its enclosure's two
//! ends; the harness holds the value within the floor of both ends.
//!
//! The harness is plain `f64`: the box, the unit roundoff and the floor
//! are handed in ([`Floor`]), and so is the door that admits a stored
//! point with its radii ([`Admits`]), so this crate needs no kernel
//! crate. A row hands in the session-box door's own predicate and the
//! box it reads at the run's tolerance, so widening the door widens the
//! draw.
//!
//! Two draws. Each stored point is one the door admits with the radii
//! its own carrier keeps about it, which the family states
//! (`radii`: a torus's `R + r`, a sphere's radius, none for a cone's
//! apex or a segment's end), and with no other length of the draw:
//!
//! - [`at_corners`]: the two points at opposite corners of the box the
//!   door admits, each as far out along its corner as the door admits it,
//!   so every reading carries the diagonal as its longest length.
//! - [`in_the_box`]: two stored points anywhere the door admits them,
//!   half of them pushed out to its faces, edges and corners, the
//!   lengths five times the corner rows' ([`up_to_the_box`]).
//!
//! A family states its lengths for a box of a kilometre, and [`family`]
//! scales them to the box the door reads at the run's tolerance
//! ([`Floor::scale`]): at the default ε the box is 731 km, and the radii
//! reach as far into it as they do into the session box at the least ε.
//!
//! The rows hold both to the budget.

use crate::fuzz::{self, Rng};

/// A point or a direction.
pub type V = [f64; 3];

/// **The door a draw's stored points pass**: whether it admits a stored
/// point with the radii it keeps about it. A row hands in the session-box
/// door's own predicate at the run's tolerance.
pub type Admits<'a> = &'a dyn Fn(V, f64) -> bool;

/// **The farthest the door admits a stored point along `dir`, with
/// `radii`**: the largest multiple `t ≤ 1` of `dir` the door admits, read
/// by bisection to a part in a million of `dir`; `None` where the door
/// refuses the box's centre with these radii. The door's
/// region is star-shaped about the box's centre (a box scaled about it),
/// so the admitted multiples are an interval from zero.
fn farthest(admits: Admits<'_>, dir: V, radii: f64) -> Option<f64> {
    let at = |t: f64| dir.map(|x| t * x);
    if !admits([0.0; 3], radii) {
        return None;
    }
    if admits(dir, radii) {
        return Some(1.0);
    }
    let (mut t, mut step) = (0.0_f64, 0.5_f64);
    while step > 5e-7 {
        if admits(at(t + step), radii) {
            t += step;
        }
        step *= 0.5;
    }
    Some(t)
}

/// **The box and the floor a family is read against**: the half-extent
/// and diagonal of the box the session-box door reads at the run's
/// tolerance (the session box scaled by the rounding reach over its
/// diagonal, so its diagonal is the reach), the unit roundoff, and the
/// admission floor read at that box (the run's headroom `(K − 1)·ε`), as
/// the kernel states them. At the least admitted ε the box is the session
/// box and the floor the admission floor.
#[derive(Clone, Copy, Debug)]
pub struct Floor {
    /// The box's half-extent, m.
    pub extent: f64,
    /// The box's diagonal `D`, m: the run's rounding reach.
    pub diagonal: f64,
    /// The unit roundoff `u`.
    pub roundoff: f64,
    /// The floor at the box, m: `32·u·D`.
    pub floor: f64,
}

impl Floor {
    /// **The box's size against the kilometre a family states its lengths
    /// for**: about 1 at the least ε, 731 at the default.
    #[must_use]
    pub fn scale(&self) -> f64 {
        self.extent / 1e3
    }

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

impl Draw {
    /// **This draw with its second direction leaned off its first**, either
    /// way along it, by a sine between `least` and one, log-uniform by the
    /// stored angle.
    #[must_use]
    pub fn leaned(&self, least: f64) -> Self {
        let cross = |[a, b, c]: V, [x, y, z]: V| [b * z - c * y, c * x - a * z, a * y - b * x];
        let along = |v: V| {
            let length = v.iter().map(|x| x.powi(2)).sum::<f64>().sqrt();
            v.map(|x| x / length)
        };
        let sine = libm::pow(least, self.cs.0.abs());
        let off = along(cross(self.a, self.b));
        let b = along(core::array::from_fn(|i| {
            self.a[i] * self.cs.1.signum() + off[i] * sine
        }));
        Self { b, ..*self }
    }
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

/// **Two points a diagonal apart**: along a corner of the box and the
/// corner opposite, each as far out as the door admits it with its own
/// carrier's radii (`radii`, one sum a point), then pulled in along every axis by
/// up to a millionth of the reach. The search runs out to the reach
/// along each axis, past any box whose diagonal is the reach, so a door
/// that admits more is drawn further out. `None` where the door admits
/// no point with these radii, for [`family`] to draw other lengths.
pub fn at_corners(
    floor: &Floor,
    admits: Admits<'_>,
    rng: &mut Rng,
    lengths: [f64; 3],
    radii: [f64; 2],
) -> Option<Draw> {
    let mut sign = || if rng.below(2) == 0 { -1.0 } else { 1.0 };
    let s = [sign(), sign(), sign()];
    let mut corner = |s: V, radii: f64| {
        let dir = s.map(|x| x * floor.diagonal);
        let t = farthest(admits, dir, radii)?;
        let p = dir.map(|x| x * t - x.signum() * floor.diagonal * 1e-6 * rng.range(0.0, 1.0));
        assert!(admits(p, radii), "the door admits its own corner {p:?}");
        Some(p)
    };
    let p = corner(s, radii[0])?;
    let q = corner(s.map(|x| -x), radii[1])?;
    Some(about(rng, (p, q), lengths))
}

/// **Two stored points anywhere the door admits them**: each along a
/// direction uniform in the cube out to the reach along each axis, on
/// half the draws with each coordinate pushed, with even odds, to the
/// cube's face, so the door's faces, edges and corners are read; then as
/// far out along it as the door admits the point with its own carrier's
/// radii (`radii`, one sum a point), and on draws not pushed, a uniform
/// part of that. With each centre at least its own radii inside the box, the
/// centres' distance plus both radii never passes D (the box's diagonal,
/// [`Floor::diagonal`]), which is what lets the rows hold this draw to
/// the budget. `None` where the door admits no point with these radii,
/// for [`family`] to draw other lengths.
pub fn in_the_box(
    floor: &Floor,
    admits: Admits<'_>,
    rng: &mut Rng,
    lengths: [f64; 3],
    radii: [f64; 2],
) -> Option<Draw> {
    let pushed = rng.below(2) == 0;
    let mut point = |radii: f64| {
        let mut coordinate = || {
            if pushed && rng.below(2) == 0 {
                if rng.below(2) == 0 { -1.0 } else { 1.0 }
            } else {
                rng.range(-1.0, 1.0)
            }
        };
        let dir = [coordinate(), coordinate(), coordinate()].map(|x| x * floor.diagonal);
        let t = farthest(admits, dir, radii)?;
        let t = if pushed { t } else { t * rng.range(0.0, 1.0) };
        let p = dir.map(|x| x * t);
        assert!(admits(p, radii), "the door admits its own draw {p:?}");
        Some(p)
    };
    let p = point(radii[0])?;
    let q = point(radii[1])?;
    Some(about(rng, (p, q), lengths))
}

/// **A family's lengths five times over**, for [`in_the_box`]: radii up
/// to a fifth of the box become radii up to the whole of it, and the draw
/// drops the ones the door admits at no point.
pub fn up_to_the_box(lengths: impl Fn(&mut Rng) -> [f64; 3]) -> impl Fn(&mut Rng) -> [f64; 3] {
    move |rng: &mut Rng| lengths(rng).map(|x| 5.0 * x)
}

/// A torus's two radii and a sphere's, up to 200 m of a kilometre's box.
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
/// `lengths` are stated for a kilometre's box and scaled to the run's
/// ([`Floor::scale`]); those the draw finds no point for are drawn again. Returns the
/// worst spread read, in `u·D`, and prints it.
///
/// # Panics
///
/// Where a reading is not finite, or, held to the budget, stands past
/// the floor, or where a thousand lengths running find no point.
pub fn family(
    floor: &Floor,
    label: &str,
    held: Held,
    lengths: impl Fn(&mut Rng) -> [f64; 3],
    draw: impl Fn(&mut Rng, [f64; 3]) -> Option<Draw>,
    reads: impl Fn(&Draw) -> Vec<Reading>,
) -> f64 {
    let mut rng = fuzz::start(label);
    let mut worst = 0.0_f64;
    let mut worst_at = None;
    for i in 0..fuzz::scaled(4_000) {
        let mut tries = 0;
        let d = loop {
            let l = lengths(&mut rng).map(|x| x * floor.scale());
            if let Some(d) = draw(&mut rng, l) {
                break d;
            }
            tries += 1;
            assert!(
                tries < 1_000,
                "{label} draw {i}: a thousand lengths, none admitted; {}",
                fuzz::replay()
            );
        };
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
