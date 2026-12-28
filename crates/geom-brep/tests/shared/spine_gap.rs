//! **How far a torus pair stands from tangency, to double-double**: every
//! critical value of the distance between a torus's core circle and its
//! partner's spine (a cylinder's axis, a torus's core, a cone), against the
//! two levels a tangency sits at, worked on the numbers the pose stores in
//! [`Dd`], some 32 digits.
//!
//! The angle of a critical value is found in `f64` alone. The value moves
//! with the square of the angle's error, so it is known far past `f64`.
//!
//! The turn is halved until a bound on the third derivative of the squared
//! distance proves at most one critical point to a cell, so none is passed
//! over beside another, however close: two cores that follow each other, or
//! cross almost along one tangent, and a core by its partner's axis. The
//! sweep's bound (`Sweep::third`) is the same inequality, written here again
//! from the derivatives and not read from it.

use core::f64::consts::TAU;
use geom::Surface;
use geom_core::Vec3;
use geom_core::exact::Dd;
use std::collections::VecDeque;

type V3 = [Dd; 3];

fn dd3(v: Vec3<f64>) -> V3 {
    [v.x, v.y, v.z].map(Dd::of)
}

fn dot(a: V3, b: V3) -> Dd {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn add(a: V3, b: V3) -> V3 {
    core::array::from_fn(|k| a[k] + b[k])
}

fn scaled(a: V3, k: Dd) -> V3 {
    a.map(|x| x * k)
}

fn unit(a: V3) -> V3 {
    scaled(a, Dd::of(1.0) / dot(a, a).sqrt())
}

/// The rotation nearest a stored frame's axes `(u, v)`: one step
/// `M·(3 − MᵀM)/2`, whose error is the square of the stored axes' own.
fn rotation(frame: &geom::Frame<f64>) -> [V3; 2] {
    let m = frame.motion();
    let m = [m.u(), m.v(), m.w()].map(|c| dd3(c.get()));
    let half = Dd::of(0.5);
    let step: [V3; 3] = core::array::from_fn(|j| {
        let along = (0..3).fold([Dd::ZERO; 3], |s, k| add(s, scaled(m[k], dot(m[k], m[j]))));
        add(scaled(m[j], Dd::of(3.0) * half), scaled(along, -half))
    });
    [step[0], step[1]]
}

/// **The rounding of a pose's own size**: [`ulps`] of its two spines' radii,
/// its two offsets and how far its anchors stand apart. The sweep is plain
/// `f64`, so a gap this near an edge of the band may be read on either side
/// of that edge. It is no share of ε: at a metre it is some `10⁻¹⁵`. The
/// pose's distance from the world origin is not in it.
#[allow(clippy::unwrap_used)] // a torus and its three partners each have an axis
pub(crate) fn rounding(t: &Surface<f64>, partner: &Surface<f64>) -> f64 {
    let extent = |s: &Surface<f64>| match s {
        Surface::Torus { ring, .. } => ring.major_radius() + ring.minor_radius(),
        Surface::Cylinder { radius, .. } => radius.get(),
        _ => 0.0,
    };
    let anchor = |s: &Surface<f64>| s.axis_line().unwrap().origin;
    let apart = (anchor(t) - anchor(partner)).norm();
    ulps(partner) * f64::EPSILON * (extent(t) + extent(partner) + apart)
}

/// **The most `|D − L|` rounds by at a tangency**, in ulps of the lengths
/// it is read from, counted to first order with every rounding at its
/// worst. In half ulps `u`:
///
/// - a vector's sum or its product with a scalar rounds by 1, a dot by 3, a
///   cross by 2.31 (2 a component, by `√(4/3)`), a norm by 2.5, a sine or
///   a cosine by 2, and a stored unit axis `d` is 3.5 off unit length;
/// - the **core point** `p = c + R(u cos φ + v sin φ)`, about the anchor:
///   the swing 5.4 `R` (the pair 2, products 1.4, sum 1, scaling 1), the
///   sum with the centre 1 on `W = a + R`, `a` the anchors' distance apart;
/// - the **core frame**, against the rotation [`Truth`] takes it as: 11.3
///   `R`, since `v` is read as `axis × u`, whose length is off by the two
///   axes' own and a cross, 9.3, and each leg leans on the others by up to
///   3.5.
///
/// The partner's axis is the direction [`Truth`] takes, so its length alone
/// counts: `d × (w × d)` is `|d|²` times what it should be, 7 of it.
///
/// | | `a` | `R` | `R₂` | `r + r₂` |
/// |---|---|---|---|---|
/// | line | 6.3 | 20 | | 14.8 |
/// | circle | 5.8 | 21.5 | 11.8 | 18.3 |
/// | cone | 20.4 | 36.1 | | 3.5 |
///
/// - **Line**: `a` rounds in the difference and the slide (3 `a`); `D` is
///   flattened (2.31 `W` and 2.31 `D`, 7 `D` by the axis), its norm taken
///   (2.5), squared and rooted again (2) and set against the level (1),
///   and at a tangency `D` is at most `r + r₂`.
/// - **Circle**: the difference is 1 `a`. `ρ` rounds by 2.31 `W` + 11.8 `ρ`
///   and `h` by 3 `W` + 3.5 `h`, square to each other in `D`, and `ρ` is at
///   most `R₂ + D`.
/// - **Cone**: the same `ρ` and `h` by `cos α` and `sin α`, and 4 for the
///   stored sine and cosine and the products. Both may be as long as `W`
///   where `D` is short, so it is the widest.
///
/// The figure is the largest coefficient, rounded up. The most seen is about
/// 1, over 3,000 poses each walked an `f64` at a time to the place its own
/// verdict changes (2026-12-23).
fn ulps(partner: &Surface<f64>) -> f64 {
    match partner {
        Surface::Cylinder { .. } => 10.0,
        Surface::Torus { .. } => 11.0,
        _ => 19.0,
    }
}

#[derive(Clone, Copy)]
enum Partner {
    Line,
    Circle(Dd),
    Cone { cos: Dd, sin: Dd },
}

/// A torus's core circle about its partner's anchor.
///
/// **It holds critical values only.** Beside a fold, where two critical
/// points are about to merge or have just parted, a pose with no critical
/// value there stands a rounding from one that has it, and the sweep may
/// read the tangency that is that near. A row that lays a pose on a fold
/// takes either answer; none here does.
pub(crate) struct Truth {
    from_anchor: V3,
    u: V3,
    v: V3,
    big: Dd,
    axis: V3,
    partner: Partner,
    levels: [Dd; 2],
}

impl Truth {
    /// `t` a torus, `partner` a cylinder, a torus or a cone.
    pub(crate) fn of(t: &Surface<f64>, partner: &Surface<f64>) -> Self {
        let Surface::Torus { frame, ring } = t else {
            unreachable!()
        };
        let r = Dd::of(ring.minor_radius());
        let (at, partner, levels) = match partner {
            Surface::Cylinder { frame, radius } => {
                let rc = Dd::of(radius.get());
                (frame, Partner::Line, [r + rc, (r - rc).abs()])
            }
            Surface::Torus { frame, ring } => {
                let rc = Dd::of(ring.minor_radius());
                let big = Dd::of(ring.major_radius());
                (frame, Partner::Circle(big), [r + rc, (r - rc).abs()])
            }
            Surface::Cone { frame, half_angle } => {
                // A stored angle's sine and cosine to `f64`, made a unit
                // pair: a cone half an ulp of angle off.
                let (s, c) = half_angle.get().sin_cos();
                let (s, c) = (Dd::of(s), Dd::of(c));
                let n = (s * s + c * c).sqrt();
                (
                    frame,
                    Partner::Cone {
                        cos: c / n,
                        sin: s / n,
                    },
                    [r, r],
                )
            }
            _ => unreachable!(),
        };
        let (c, o) = (frame.origin(), at.origin());
        let [u, v] = rotation(frame);
        Self {
            from_anchor: [
                Dd::difference(c.x, o.x),
                Dd::difference(c.y, o.y),
                Dd::difference(c.z, o.z),
            ],
            u,
            v,
            big: Dd::of(ring.major_radius()),
            axis: unit(dd3(at.axis())),
            partner,
            levels,
        }
    }

    /// `D` on a branch at `φ`, and the signs of `(D²)′` and `(D²)″` by the
    /// angle.
    fn read(&self, far: bool, phi: f64) -> (Dd, f64, f64) {
        let two = Dd::of(2.0);
        let (s, c) = phi.sin_cos();
        let (s, c) = (Dd::of(s), Dd::of(c));
        let n = (s * s + c * c).sqrt();
        let (s, c) = (s / n * self.big, c / n * self.big);
        let swing = add(scaled(self.u, c), scaled(self.v, s));
        let w = add(self.from_anchor, swing);
        let dw = add(scaled(self.v, c), scaled(self.u, -s));
        let [h, h1, h2] = [
            dot(w, self.axis),
            dot(dw, self.axis),
            -dot(swing, self.axis),
        ];
        let square = add(w, scaled(self.axis, -h));
        let rho = dot(square, square).sqrt();
        let s1 = dot(square, dw);
        let r1 = s1 / rho;
        let r2 = (dot(dw, dw) - h1 * h1 - dot(square, swing) - r1 * r1) / rho;
        let sq = |x: Dd| x * x;
        let (g, g1, g2) = match self.partner {
            Partner::Line => (sq(rho), two * rho * r1, two * (r1 * r1 + rho * r2)),
            Partner::Circle(radius) => {
                let a = if far { rho + radius } else { rho - radius };
                (
                    sq(a) + sq(h),
                    two * (a * r1 + h * h1),
                    two * (r1 * r1 + a * r2 + h1 * h1 + h * h2),
                )
            }
            Partner::Cone { cos, sin } => {
                let sin = if far { -sin } else { sin };
                let g = rho * cos - h * sin;
                let (g1, g2) = (r1 * cos - h1 * sin, r2 * cos - h2 * sin);
                (sq(g), two * g * g1, two * (g1 * g1 + g * g2))
            }
        };
        (g.sqrt(), g1.hi(), g2.hi())
    }

    /// **`(D²)‴`'s bound over `reach` metres of core about `φ`**, from `ρ`
    /// and `|w|` there, `None` where that much core may cross the partner's
    /// axis. With `S = ρ²` and `|p′| = |p″| = |p‴| = R`, `|S′| ≤ 2ρR`,
    /// `|S″| ≤ 2(R² + ρR)` and `|S‴| ≤ 2R(3R + ρ)`, which bound `ρ″` and
    /// `ρ‴`; `(|w|²)‴ = 2w·p‴`. Each is widened by a millionth for its
    /// rounding.
    fn third(&self, phi: f64, reach: f64) -> Option<f64> {
        let big = self.big.hi();
        let swing = add(
            scaled(self.u, Dd::of(phi.cos()) * self.big),
            scaled(self.v, Dd::of(phi.sin()) * self.big),
        );
        let w = add(self.from_anchor, swing);
        let h = dot(w, self.axis);
        let square = add(w, scaled(self.axis, -h));
        let rho = dot(square, square).sqrt().hi();
        let far = dot(w, w).sqrt().hi() + reach;
        let lo = rho - reach;
        let sq = |x: f64| x * x;
        let rho2 = 2.0 * sq(big) / lo + big;
        let rho3 = (3.0 * sq(big) + lo * big) / lo
            + 3.0 * big * (sq(big) + lo * big) / sq(lo)
            + 3.0 * big * sq(big) / sq(lo);
        let most = match self.partner {
            Partner::Line => 2.0 * big * (3.0 * big + rho + reach),
            _ if lo <= 1e-6 * rho => return None,
            Partner::Circle(radius) => 2.0 * far * big + 2.0 * radius.hi() * rho3,
            Partner::Cone { cos, sin } => {
                let (cos, sin) = (cos.hi(), sin.hi());
                2.0 * (3.0 * big * (cos * rho2 + sin * big) + far * (cos * rho3 + sin * big))
            }
        };
        Some(most * (1.0 + 1e-6))
    }

    /// **Whether a cell holds at most one critical point**, its middle at
    /// `φ` and half as wide as `half`: `(D²)″` has one sign over it, or
    /// `(D²)′` no zero, by Taylor's theorem on [`Self::third`].
    fn parted(&self, far: bool, phi: f64, half: f64) -> bool {
        let Some(third) = self.third(phi, self.big.hi() * half * (1.0 + 1e-6)) else {
            return false;
        };
        let (_, slope, bend) = self.read(far, phi);
        let bends = third * half;
        bend.abs() > bends || slope.abs() > (bend.abs() + 0.5 * bends) * half
    }

    /// The critical points on one branch: the turn is halved into cells of
    /// at most one critical point each, and the sign of `(D²)′` at a cell's
    /// ends shows it. A kink is one, the sign jumping there.
    fn critical(&self, far: bool) -> Vec<f64> {
        // Cells start off the angles a pose is likely to be laid at, and a
        // cell more than the turn is read, so a critical point on the first
        // station is inside the last cell.
        let at = |k: u64, depth: u32| 0.1234 + TAU * (k as f64 / (1_u64 << depth) as f64);
        let slope = |x: f64| self.read(far, x).1;
        let mut due: VecDeque<(u64, u32)> = (0..=1 << FIRST).map(|k| (k, FIRST)).collect();
        let mut read = 0;
        let mut found = Vec::new();
        while let Some((k, depth)) = due.pop_front() {
            read += 1;
            let middle = at(2 * k + 1, depth + 1);
            let half = TAU / (1_u64 << (depth + 1)) as f64;
            if depth < FINEST && read < CELLS && !self.parted(far, middle, half) {
                due.extend([(2 * k, depth + 1), (2 * k + 1, depth + 1)]);
                continue;
            }
            let (mut lo, mut hi) = (at(k, depth), at(k + 1, depth));
            let side = slope(lo) < 0.0;
            if side == (slope(hi) < 0.0) {
                continue;
            }
            loop {
                let mid = 0.5 * (lo + hi);
                if mid <= lo || mid >= hi {
                    break;
                }
                if (slope(mid) < 0.0) == side {
                    lo = mid;
                } else {
                    hi = mid;
                }
            }
            found.push(lo);
        }
        found
    }

    /// How far the nearest critical value stands from the nearer level.
    ///
    /// **What it can miss**: critical points two to a cell of a cell left
    /// undivided, at [`FINEST`] or with [`CELLS`] read. The first is a fold
    /// to rounding. The second is a spine distance nearly level over a long
    /// stretch, as two nearly coaxial tori's is. The gap it gives is then too
    /// large.
    pub(crate) fn gap(&self) -> f64 {
        let branches: &[bool] = match self.partner {
            Partner::Line => &[false],
            _ => &[false, true],
        };
        let mut least = f64::INFINITY;
        for &far in branches {
            for x in self.critical(far) {
                let d = self.read(far, x).0;
                for level in self.levels {
                    least = least.min((d - level).abs().hi());
                }
            }
        }
        least
    }
}

/// The halvings of a turn [`Truth::critical`]'s cells start at and end at.
const FIRST: u32 = 5;
const FINEST: u32 = 46;
/// The most cells it reads on one branch before it halves no more.
const CELLS: usize = 1 << 15;
