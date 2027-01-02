//! **The conic rows' exact oracle**: a conic carrier's true crossings with
//! a sphere, a cylinder wall, a cone or a torus, and how deep its shallowest
//! extreme sits, in double-double arithmetic on the carrier and surface
//! each read on its stored frame's POLAR FACTOR, the one carrier decision
//! 1 of PR 7131 names and every certified read takes ([`polar`]): the
//! conic's `û`, `v̂` and the surface's axis are the polar factor's
//! columns, its `O(G²)` remainder about `u²` (some `1e-32`). A crossing
//! whose `f64` residual cannot place it is placed here to about `1e-30`
//! of the carrier's scale.
//!
//! Along `C(θ) = C₀ + A cos θ + B sin θ` (`A = a·û`, `B = b·v̂`), with
//! `θ = φ₀ + 2·atan t`, the offset from the surface's anchor is
//! `q̃(t)/(1 + t²)` with `q̃` quadratic in `t`, so the surface's implicit
//! `F` times `(1 + t²)ᵏ` is a polynomial `G(t)` of degree `2k` (`k = 2`
//! on a quadric, `4` on a torus) that shares `F`'s sign. Its real roots
//! with a sign change are isolated between consecutive roots of its
//! derivative, recursively, and bisected; the residual's extremes in `θ`
//! are found the same way, as `F`'s (the roots of `G′(1 + t²) − 2k·t·G`)
//! on a quadric and from the residual's own slope on a torus. The anchor
//! `φ₀` is the quarter turn whose opposite point is farthest from the
//! surface, so no crossing sits near the substitution's pole.

use core::f64::consts::{FRAC_PI_2, TAU};

use geom_core::exact::Dd;
use geom_core::{Point3, Vec3};

/// `√x`, zero where `x` is not positive: a radicand that rounds a hair
/// below zero is a point on the axis it measures from. The conic oracles'
/// one clamped root ([`super::cone_cut`]'s too); [`Dd::sqrt`] itself
/// answers NaN below zero, as `f64::sqrt` does.
pub fn root(x: Dd) -> Dd {
    if x.hi() > 0.0 { x.sqrt() } else { Dd::ZERO }
}

/// The sign of `x`, zero at zero.
pub fn sign(x: Dd) -> i8 {
    match x.hi().partial_cmp(&0.0) {
        Some(core::cmp::Ordering::Greater) => 1,
        Some(core::cmp::Ordering::Less) => -1,
        _ => 0,
    }
}

type V3 = [Dd; 3];

fn dd3(v: Vec3<f64>) -> V3 {
    [Dd::of(v.x), Dd::of(v.y), Dd::of(v.z)]
}

/// `p − o` exactly, each component as a double-double.
fn offset(p: Point3<f64>, o: Point3<f64>) -> V3 {
    [
        Dd::difference(p.x, o.x),
        Dd::difference(p.y, o.y),
        Dd::difference(p.z, o.z),
    ]
}

fn dot(a: V3, b: V3) -> Dd {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn scaled(v: V3, k: Dd) -> V3 {
    [v[0] * k, v[1] * k, v[2] * k]
}

/// **A stored frame's polar factor, in double-double**: its columns `û`,
/// `v̂`, `n̂` as `R = M(I − ½G)`, `G = MᵀM − I` over the stored motion's
/// columns, so the oracle reads the rotation the `Interval` lift encloses
/// (decision 1, PR 7131), not the stored entries as reals. The dropped
/// `⅜MG²` is about `u²` of a frame a rounding off rigid.
fn polar(frame: &geom::Frame<f64>) -> [V3; 3] {
    let m = frame.motion();
    let c = [dd3(m.linear().c0), dd3(m.linear().c1), dd3(m.linear().c2)];
    let g = |a: usize, b: usize| {
        let d = dot(c[a], c[b]);
        if a == b { d - Dd::of(1.0) } else { d }
    };
    core::array::from_fn(|j| {
        core::array::from_fn(|k| {
            (0..3).fold(c[j][k], |acc, i| acc - c[i][k] * g(i, j) * Dd::of(0.5))
        })
    })
}

/// The middle of a bracket `(a, b)`, `½(a + b)`: `mid_param`'s form,
/// which takes a `Real`, and `Dd` is not one.
fn mid(a: Dd, b: Dd) -> Dd {
    (a + b) * Dd::of(0.5)
}

/// A polynomial in `t`, lowest coefficient first.
type Poly = Vec<Dd>;

fn p_add(a: &[Dd], b: &[Dd]) -> Poly {
    (0..a.len().max(b.len()))
        .map(|i| {
            let x = a.get(i).copied().unwrap_or(Dd::ZERO);
            x + b.get(i).copied().unwrap_or(Dd::ZERO)
        })
        .collect()
}

fn p_scale(a: &[Dd], k: Dd) -> Poly {
    a.iter().map(|&x| x * k).collect()
}

fn p_mul(a: &[Dd], b: &[Dd]) -> Poly {
    let mut out = vec![Dd::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            out[i + j] = out[i + j] + *x * y;
        }
    }
    out
}

fn p_derivative(a: &[Dd]) -> Poly {
    a.iter()
        .enumerate()
        .skip(1)
        .map(|(i, &x)| x * Dd::of(i as f64))
        .collect()
}

fn p_eval(a: &[Dd], t: Dd) -> Dd {
    a.iter().rev().fold(Dd::ZERO, |acc, x| acc * t + *x)
}

fn trimmed(mut a: Poly) -> Poly {
    while a.last().is_some_and(|x| x.hi() == 0.0) {
        a.pop();
    }
    a
}

/// The real roots of `p` at which it changes sign, ascending: isolated
/// between consecutive such roots of `p′` (between which `p` is
/// monotone) and the Cauchy bound, then bisected to the double-double's
/// resolution.
fn sign_change_roots(p: &[Dd]) -> Vec<Dd> {
    roots_and_turns(p).0
}

/// [`sign_change_roots`] of `p`, and those of `p′` it was isolated by.
fn roots_and_turns(p: &[Dd]) -> (Vec<Dd>, Vec<Dd>) {
    let p = trimmed(p.to_vec());
    match p.len() {
        0 | 1 => return (Vec::new(), Vec::new()),
        2 => return (vec![-p[0] / p[1]], Vec::new()),
        _ => {}
    }
    let lead = p[p.len() - 1].hi().abs();
    let bound = 1.0
        + p[..p.len() - 1]
            .iter()
            .map(|x| x.hi().abs() / lead)
            .fold(0.0, f64::max);
    let turns = sign_change_roots(&p_derivative(&p));
    let mut ends = vec![Dd::of(-bound)];
    ends.extend(turns.iter().copied());
    ends.push(Dd::of(bound));
    let mut out = Vec::new();
    for w in ends.windows(2) {
        let (mut a, mut b) = (w[0], w[1]);
        let (sa, sb) = (sign(p_eval(&p, a)), sign(p_eval(&p, b)));
        if sa * sb >= 0 {
            continue;
        }
        // work-bound: construction — the middle reached is the root: adjacent values come first, save about a root at zero
        const HALVINGS: u32 = 400;
        for _ in 0..HALVINGS {
            let m = mid(a, b);
            if m == a || m == b {
                break;
            }
            if sign(p_eval(&p, m)) == sa {
                a = m;
            } else {
                b = m;
            }
        }
        out.push(mid(a, b));
    }
    (out, turns)
}

/// The surfaces the oracle reads, each from its stored anchor.
#[derive(Clone, Copy, Debug)]
enum Form {
    Sphere {
        r: Dd,
    },
    Wall {
        axis: V3,
        r: Dd,
    },
    Torus {
        axis: V3,
        big: Dd,
        small: Dd,
    },
    /// The double cone about its apex, `cos²α`, `sin²α` and their
    /// `cos α`, `sin α`.
    Cone {
        axis: V3,
        cos: Dd,
        sin: Dd,
    },
}

/// A conic's true crossings with a surface ([`truth`]).
#[derive(Debug)]
pub struct Truth {
    /// Each crossing's parameter, in `[0, 2π)`, ascending.
    pub roots: Vec<f64>,
    /// The least `|d|` of the true signed distance over the residual's
    /// extremes along the carrier (`∞` with none).
    pub depth: f64,
    /// The least `|d + d²/2r|` over the same extremes, `r` the radius
    /// the surface's linearized residual divides by (a sphere's or a
    /// wall's, a torus's tube): the least value at an extreme of the
    /// residual `crate::implicit_residual` classifies against the
    /// band, which agrees with `d` only to first order. A pose is outside
    /// a band `K·ε` deep when this is at least `K·ε`.
    pub residual_depth: f64,
    /// The carrier as the oracle reads it, `w + A·cos θ + B·sin θ` from
    /// the surface's anchor, and the surface ([`Truth::distance_at`]).
    along: (V3, V3, V3),
    form: Form,
}

impl Truth {
    /// The true signed distance from the surface of the carrier's point
    /// at the parameter `theta` (the cone's residual
    /// `ρ cos α − |h| sin α`), read in double-double from `theta` as
    /// stored: `cos θ` and `sin θ` by [`sin_cos`].
    pub fn distance_at(&self, theta: f64) -> f64 {
        let (w, big_a, big_b) = self.along;
        let (sin, cos) = sin_cos(theta);
        let p: V3 = core::array::from_fn(|i| w[i] + big_a[i] * cos + big_b[i] * sin);
        signed(self.form, p).0.hi()
    }

    /// **The torus's quartic's true `Σ k⁴·|Aₖ|`** over its harmonics up
    /// to `degree` along the carrier, `F = (|p|² + R² − r²)² −
    /// 4R²(|p|² − h²)`: each amplitude interpolated from `F` at the
    /// sixteen angles `j·π/8`, every value and sum in double-double and
    /// each angle's sine and cosine exact ([`sixteenth`]), so it is the
    /// true function's to about `1e-30` relative (the walk's own reading
    /// is `crate::conic_distance`'s `step_fourth`, at `f64`).
    ///
    /// # Panics
    ///
    /// Off a torus.
    #[allow(clippy::panic)]
    pub fn step_fourth(&self, degree: u8) -> f64 {
        let Form::Torus { axis, big, small } = self.form else {
            panic!("the quartic is a torus's")
        };
        let (w, big_a, big_b) = self.along;
        let lift = big * big - small * small;
        let values: Vec<Dd> = (0..16)
            .map(|j| {
                let (sin, cos) = sixteenth(j);
                let p: V3 = core::array::from_fn(|i| w[i] + big_a[i] * cos + big_b[i] * sin);
                let s = dot(p, p);
                let h = dot(p, axis);
                let first = s + lift;
                first * first - big * big * Dd::of(4.0) * (s - h * h)
            })
            .collect();
        (1..=usize::from(degree))
            .map(|k| {
                let (c, s) =
                    values
                        .iter()
                        .enumerate()
                        .fold((Dd::ZERO, Dd::ZERO), |(c, s), (j, &f)| {
                            let (sin, cos) = sixteenth(k * j);
                            (c + f * cos, s + f * sin)
                        });
                let amplitude = root(c * c + s * s) * Dd::of(2.0 / 16.0);
                amplitude * Dd::of(k.pow(4) as f64)
            })
            .fold(Dd::ZERO, |acc, x| acc + x)
            .hi()
    }
}

/// `(sin, cos)` of `j·π/8`, in double-double from the half-angle values
/// of the sixteenth turn.
fn sixteenth(j: usize) -> (Dd, Dd) {
    let half = Dd::of(0.5);
    let r2 = root(Dd::of(2.0));
    let c1 = root(Dd::of(2.0) + r2) * half;
    let s1 = root(Dd::of(2.0) - r2) * half;
    let c2 = r2 * half;
    let j = j % 16;
    let (c, s) = match j % 4 {
        0 => (Dd::of(1.0), Dd::ZERO),
        1 => (c1, s1),
        2 => (c2, c2),
        _ => (s1, c1),
    };
    match j / 4 {
        0 => (s, c),
        1 => (c, -s),
        2 => (-s, -c),
        _ => (-c, s),
    }
}

/// `(sin α, cos α)` of a cone at its stored slope `k = tan α`, the
/// oracle's own arithmetic. It does not call `geom_core`'s
/// (`exact::slope_sin_cos`): the readers under test read their pair
/// there, and an oracle that shared it would share its faults.
pub(super) fn slope_sin_cos(slope: f64) -> (Dd, Dd) {
    let k = Dd::of(slope);
    let cos = Dd::of(1.0) / root(Dd::of(1.0) + k * k);
    (k * cos, cos)
}

/// `(sin θ, cos θ)` in double-double: `θ` reduced by the nearest
/// multiple of `π/8`, the remainder's Taylor series, and the reduction
/// undone by the sixteenth turn's exact half-angle values.
fn sin_cos(theta: f64) -> (Dd, Dd) {
    const PI8: (f64, f64) = (core::f64::consts::FRAC_PI_8, 1.530_808_498_934_191_5e-17);
    let k = (theta / PI8.0).round();
    let t = Dd::of(theta) - Dd::of(k) * (Dd::of(PI8.0) + Dd::of(PI8.1));
    let t2 = t * t;
    let (mut sn, mut cs) = (t, Dd::of(1.0));
    let (mut term_s, mut term_c) = (t, Dd::of(1.0));
    for n in 1..12 {
        let n = f64::from(n);
        term_s = -(term_s * t2 / Dd::of((2.0 * n) * (2.0 * n + 1.0)));
        term_c = -(term_c * t2 / Dd::of((2.0 * n - 1.0) * (2.0 * n)));
        sn = sn + term_s;
        cs = cs + term_c;
    }
    let (sk, ck) = sixteenth((k as i64).rem_euclid(16) as usize);
    (sk * cs + ck * sn, ck * cs - sk * sn)
}

/// The signed distance of the offset `p` from the surface's anchor, and
/// the radius its linearized residual divides by.
fn signed(form: Form, p: V3) -> (Dd, Dd) {
    let s = dot(p, p);
    match form {
        Form::Sphere { r } => (root(s) - r, r),
        Form::Wall { axis, r } => {
            let h = dot(p, axis);
            (root(s - h * h) - r, r)
        }
        Form::Torus { axis, big, small } => {
            let h = dot(p, axis);
            let rho = root(s - h * h) - big;
            (root(rho * rho + h * h) - small, small)
        }
        Form::Cone { axis, cos, sin } => {
            let h = dot(p, axis);
            let rho = root(s - h * h);
            let up = if h.hi() < 0.0 { -h } else { h };
            // The residual `ρ cos α − |h| sin α` is the distance off
            // the apex's neighbourhood, and the band reads it as is.
            (rho * cos - up * sin, Dd::of(1e300))
        }
    }
}

/// The true crossings of `carrier`, a circle or an ellipse, with `surface`,
/// a sphere, a cylinder wall, a cone or a torus, over the whole turn
/// (module docs). On a cone the crossings are the double cone's, as the
/// conic × quadric door reads them, and the depths are read at the
/// extremes of its quadric form, not of the residual `ρ cos α − |h| sin α`.
///
/// # Panics
///
/// On any other carrier or surface: the oracle reads these kinds only.
#[allow(clippy::panic)]
#[expect(
    clippy::disallowed_methods,
    reason = "an oracle of the stored numbers: it reads the stored frame's rotation and, held at its centre, the stored centre (held on its arc, the anchor and phase), never the readings under test"
)]
pub fn truth(carrier: &geom::Curve3<f64>, surface: &geom::Surface<f64>) -> Truth {
    let (carrier_frame, (a, b)) = match *carrier {
        geom::Curve3::Circle(circle) => (circle.frame(), (circle.radius(), circle.radius())),
        geom::Curve3::Ellipse(ellipse) => (ellipse.frame(), (ellipse.semi_u(), ellipse.semi_v())),
        _ => panic!("the exact oracle reads circles and ellipses"),
    };
    let (anchor, form) = match *surface {
        geom::Surface::Sphere { frame, radius, .. } => {
            let center = frame.origin();
            (
                center,
                Form::Sphere {
                    r: Dd::of(radius.get()),
                },
            )
        }
        geom::Surface::Cylinder { frame, radius, .. } => (
            frame.origin(),
            Form::Wall {
                axis: polar(&frame)[2],
                r: Dd::of(radius.get()),
            },
        ),
        geom::Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            (
                frame.origin(),
                Form::Torus {
                    axis: polar(&frame)[2],
                    big: Dd::of(major_radius),
                    small: Dd::of(minor_radius),
                },
            )
        }
        geom::Surface::Cone(cone) => {
            let frame = cone.held_frame();
            let (sin, cos) = slope_sin_cos(cone.slope().get());
            (
                cone.apex(),
                Form::Cone {
                    axis: polar(&frame)[2],
                    cos,
                    sin,
                },
            )
        }
        _ => panic!("the exact oracle reads spheres, walls, cones and tori"),
    };
    let [u, v, _] = polar(&carrier_frame);
    let big_a = scaled(u, Dd::of(a));
    let big_b = scaled(v, Dd::of(b));
    // An ellipse held on its arc is its anchor less
    // `A·cos θ₀ + B·sin θ₀`, exactly: the centre its frame holds is that
    // difference rounded.
    use geom::{CurveDatum, DatumValue};
    let stored = match carrier.data().named(CurveDatum::Anchor) {
        Some(DatumValue::Point(p)) => Some(p),
        _ => None,
    };
    // Its parameter is zero at the anchor, so the semi-diameters at
    // parameter zero and a quarter turn on are `(A, B)` turned by `θ₀`,
    // and the roots below are parameters.
    let (w, big_a, big_b) = match stored {
        None => (offset(carrier_frame.origin(), anchor), big_a, big_b),
        Some(stored) => {
            let from = offset(stored, anchor);
            let (c0, s0) = match carrier.data().named(CurveDatum::Phase) {
                Some(DatumValue::Direction(d)) => (d.x, d.y),
                _ => panic!("an anchor is stored with its phase"),
            };
            let (back_a, back_b) = (scaled(big_a, Dd::of(c0)), scaled(big_b, Dd::of(s0)));
            let (turn_a, turn_b) = (scaled(big_a, Dd::of(s0)), scaled(big_b, Dd::of(c0)));
            (
                core::array::from_fn(|i| from[i] - back_a[i] - back_b[i]),
                core::array::from_fn(|i| back_a[i] + back_b[i]),
                core::array::from_fn(|i| turn_b[i] - turn_a[i]),
            )
        }
    };
    let one_plus = vec![Dd::of(1.0), Dd::ZERO, Dd::of(1.0)];
    // `q̃(t)` about the anchor `φ₀ = k·π/2`: the quarter turns carry
    // `(A, B)` to `(B, −A)`, exactly.
    let frame = |k: usize| match k {
        0 => (big_a, big_b),
        1 => (big_b, scaled(big_a, Dd::of(-1.0))),
        2 => (scaled(big_a, Dd::of(-1.0)), scaled(big_b, Dd::of(-1.0))),
        _ => (scaled(big_b, Dd::of(-1.0)), big_a),
    };
    let q_tilde = |k: usize| -> [Poly; 3] {
        let (fa, fb) = frame(k);
        core::array::from_fn(|i| vec![w[i] + fa[i], fb[i] * Dd::of(2.0), w[i] - fa[i]])
    };
    let p2 = p_mul(&one_plus, &one_plus);
    // `|q̃|²` and, along a unit `ax`, `q̃·ax`.
    let square = |q: &[Poly; 3]| {
        p_add(
            &p_add(&p_mul(&q[0], &q[0]), &p_mul(&q[1], &q[1])),
            &p_mul(&q[2], &q[2]),
        )
    };
    let along = |q: &[Poly; 3], ax: V3| {
        p_add(
            &p_add(&p_scale(&q[0], ax[0]), &p_scale(&q[1], ax[1])),
            &p_scale(&q[2], ax[2]),
        )
    };
    // `G = F·(1 + t²)ᵏ` and `k`, for the anchor's `q̃`.
    let g_of = |q: &[Poly; 3]| -> (Poly, usize) {
        let s = square(q);
        let along = |ax: V3| along(q, ax);
        match form {
            Form::Sphere { r } => (p_add(&s, &p_scale(&p2, -(r * r))), 2),
            Form::Wall { axis, r } => {
                let h = along(axis);
                let perp = p_add(&s, &p_scale(&p_mul(&h, &h), Dd::of(-1.0)));
                (p_add(&perp, &p_scale(&p2, -(r * r))), 2)
            }
            Form::Torus { axis, big, small } => {
                let h = along(axis);
                let k = big * big - small * small;
                let first = p_add(&s, &p_scale(&p2, k));
                let perp = p_add(&s, &p_scale(&p_mul(&h, &h), Dd::of(-1.0)));
                let g = p_add(
                    &p_mul(&first, &first),
                    &p_scale(&p_mul(&perp, &p2), big * big * Dd::of(-4.0)),
                );
                (g, 4)
            }
            Form::Cone { axis, cos, sin } => {
                let h = along(axis);
                let hh = p_mul(&h, &h);
                let perp = p_add(&s, &p_scale(&hh, Dd::of(-1.0)));
                let c2 = cos * cos;
                let s2 = sin * sin;
                (p_add(&p_scale(&perp, c2), &p_scale(&hh, -s2)), 2)
            }
        }
    };
    // The anchor whose pole `φ₀ + π` (the leading coefficient) reads
    // farthest from zero.
    let (k, (g, _)) = (0..4)
        .map(|k| (k, g_of(&q_tilde(k))))
        .max_by(|x, y| {
            let lead = |g: &Poly| g.last().map_or(0.0, |c| c.hi().abs());
            lead(&x.1.0).total_cmp(&lead(&y.1.0))
        })
        .unwrap_or_else(|| unreachable!());
    let phi0 = FRAC_PI_2 * k as f64;
    // period: fixture — a test oracle or fixture compiled for test support
    let theta = |t: Dd| (phi0 + 2.0 * geom_core::Real::atan(t.hi())).rem_euclid(TAU);
    let mut roots: Vec<f64> = sign_change_roots(&g).into_iter().map(theta).collect();
    roots.sort_by(f64::total_cmp);
    // The signed distance and the linearized residual `d + d²/2r`.
    let distance = |q: &[Poly; 3], t: Dd| {
        let den = Dd::of(1.0) + t * t;
        let p: V3 = core::array::from_fn(|i| p_eval(&q[i], t) / den);
        let (d, r) = signed(form, p);
        (d.hi(), (d + d * d / (r * Dd::of(2.0))).hi())
    };
    // `dX/dθ ∝ X̃′(1 + t²) − 2j·t·X̃` for `X = X̃/(1 + t²)ʲ`.
    let turn = |x: &[Dd], j: usize| {
        p_add(
            &p_mul(&p_derivative(x), &one_plus),
            &p_mul(&[Dd::ZERO, Dd::of(-2.0 * j as f64)], x),
        )
    };
    // The residual's extremes in `θ`, read about every anchor, so an
    // extreme at one anchor's pole is found at another's. On a sphere or
    // a wall the residual is `F/2r` and they are `F`'s. On a torus
    // `F = 2r·res·Q`, `Q = (ρ + R)² + h² − r²` at a distance `ρ` from the
    // axis and a height `h`, and `F`'s extremes are not the residual's:
    // the residual's slope has the sign of `E = ρ·d|p|²/dθ − R·dρ²/dθ`
    // (times positive factors), whose zeros are among the real roots of
    // `E` times its mirror `ρ·d|p|²/dθ + R·dρ²/dθ` — a polynomial, every
    // root of which is a sign change of it or of its derivative. The
    // extremes are the roots across which `E` changes sign.
    let (depth, residual_depth) = (0..4)
        .flat_map(|k| {
            let q = q_tilde(k);
            let at = match form {
                Form::Sphere { .. } | Form::Wall { .. } | Form::Cone { .. } => {
                    let (g, half) = g_of(&q);
                    sign_change_roots(&turn(&g, half))
                }
                Form::Torus { axis, big, .. } => {
                    let s = square(&q);
                    let h = along(&q, axis);
                    let perp = p_add(&s, &p_scale(&p_mul(&h, &h), Dd::of(-1.0)));
                    let (ds, dperp) = (turn(&s, 2), turn(&perp, 2));
                    let both = p_add(
                        &p_mul(&perp, &p_mul(&ds, &ds)),
                        &p_scale(&p_mul(&p2, &p_mul(&dperp, &dperp)), -(big * big)),
                    );
                    let slope = |t: Dd| {
                        let rho_ds = root(p_eval(&perp, t)) * p_eval(&ds, t);
                        let r_dperp = big * p_eval(&one_plus, t) * p_eval(&dperp, t);
                        sign(rho_ds - r_dperp)
                    };
                    let (mut cuts, turns) = roots_and_turns(&both);
                    cuts.extend(turns);
                    cuts.sort_by(|x, y| x.hi().total_cmp(&y.hi()).then(x.lo().total_cmp(&y.lo())));
                    // `E`'s sign on each stretch between cuts, from the one
                    // before the first to the one past the last.
                    let one = Dd::of(1.0);
                    let probes = cuts.first().map(|&c| c - one).into_iter().chain(
                        cuts.windows(2)
                            .map(|w| mid(w[0], w[1]))
                            .chain(cuts.last().map(|&c| c + one)),
                    );
                    let mut extremes = Vec::new();
                    let mut last = 0;
                    for (i, sign) in probes.map(slope).enumerate() {
                        if sign != 0 {
                            if last != 0 && sign != last {
                                extremes.push(cuts[i - 1]);
                            }
                            last = sign;
                        }
                    }
                    extremes
                }
            };
            at.into_iter().map(|t| distance(&q, t)).collect::<Vec<_>>()
        })
        .fold((f64::INFINITY, f64::INFINITY), |(d, f), (dt, ft)| {
            (d.min(dt.abs()), f.min(ft.abs()))
        });
    Truth {
        roots,
        depth,
        residual_depth,
        along: (w, big_a, big_b),
        form,
    }
}
