//! **How far a torus pair stands from tangency, to double-double**: every
//! critical value of the distance between a torus's core circle and its
//! partner's spine (a cylinder's axis, a torus's core, a cone), against the
//! two levels a tangency sits at, worked on the numbers the pose stores in
//! [`Dd`], some 32 digits.
//!
//! The angle of a critical value is found in `f64` alone. The value moves
//! with the square of the angle's error, so it is known far past `f64`.
//!
//! It searches the slope's own turns first, so it does not miss a maximum
//! between two minima a few `1e-4` of a radian apart, which is what two
//! cores crossing almost along one tangent leave.

use core::f64::consts::TAU;
use geom::Surface;
use geom_core::Vec3;
use geom_core::exact::Dd;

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

    /// Where `f` changes sign between neighbouring `nodes`.
    fn changes(nodes: &[f64], f: impl Fn(f64) -> f64) -> Vec<f64> {
        let mut found = Vec::new();
        let mut last = (nodes[0], f(nodes[0]));
        for &x in &nodes[1..] {
            let here = (x, f(x));
            if (last.1 < 0.0) != (here.1 < 0.0) {
                let (mut lo, mut hi) = (last.0, here.0);
                loop {
                    let mid = 0.5 * (lo + hi);
                    if mid <= lo || mid >= hi {
                        break;
                    }
                    if (f(mid) < 0.0) == (last.1 < 0.0) {
                        lo = mid;
                    } else {
                        hi = mid;
                    }
                }
                found.push(lo);
            }
            last = here;
        }
        found
    }

    /// Where `f` dips through zero and back between neighbours of a node:
    /// a point past zero in each bracket `f` comes nearest zero in without
    /// changing sign on the nodes, by golden section on it.
    fn dips(nodes: &[f64], f: impl Fn(f64) -> f64) -> Vec<f64> {
        let golden = 0.5 * (5f64.sqrt() - 1.0);
        let at: Vec<f64> = nodes.iter().map(|&x| f(x)).collect();
        let mut found = Vec::new();
        for (x, y) in nodes.windows(3).zip(at.windows(3)) {
            let side = y[1].signum();
            let near = |k: usize| side * y[k];
            if near(0) < near(1) || near(2) < near(1) {
                continue;
            }
            let (mut lo, mut hi) = (x[0], x[2]);
            for _ in 0..64 {
                let step = golden * (hi - lo);
                let (a, b) = (hi - step, lo + step);
                let (fa, fb) = (side * f(a), side * f(b));
                if fa.min(fb) < 0.0 {
                    found.push(if fa < fb { a } else { b });
                    break;
                }
                if fa < fb {
                    hi = b;
                } else {
                    lo = a;
                }
            }
        }
        found
    }

    /// How far the nearest critical value stands from the nearer level.
    /// Between consecutive turns of its slope `D²` is monotone in slope, so
    /// it has at most one critical point there. The turns are searched on
    /// an even grid, on points closing geometrically on `near`, the angle the
    /// pose was laid about, and where the slope's own slope dips through
    /// zero between neighbours of those: two turns inside one cell, as where
    /// two cores nearly follow each other. **What it can miss** is a third
    /// and a fourth turn inside one cell; the gap it gives is then too large.
    pub(crate) fn gap(&self, near: f64) -> f64 {
        // From opposite `near`, round the turn and one step more: a critical
        // point on the first node is inside the last step.
        let from = near - 0.5 * TAU;
        let mut nodes: Vec<f64> = (0..=513)
            .map(|k| from + TAU * f64::from(k) / 512.0)
            .collect();
        for k in 6..48 {
            let step = 2f64.powi(-k) * TAU;
            nodes.extend([near - step, near + step]);
        }
        nodes.sort_by(f64::total_cmp);
        let branches: &[bool] = match self.partner {
            Partner::Line => &[false],
            _ => &[false, true],
        };
        let mut least = f64::INFINITY;
        for &far in branches {
            let bend = |x: f64| self.read(far, x).2;
            let mut cuts = nodes.clone();
            cuts.extend(Self::dips(&nodes, bend));
            cuts.sort_by(f64::total_cmp);
            cuts.extend(Self::changes(&cuts, bend));
            cuts.sort_by(f64::total_cmp);
            for x in Self::changes(&cuts, |x| self.read(far, x).1) {
                let d = self.read(far, x).0;
                for level in self.levels {
                    least = least.min((d - level).abs().hi());
                }
            }
        }
        least
    }
}
