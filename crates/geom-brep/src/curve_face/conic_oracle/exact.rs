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

use geom_core::{Point3, Vec3};

/// A double-double: the unevaluated sum `hi + lo`, `|lo| ≤ ulp(hi)/2`.
/// Also the spiric box rows' exact reference (`boxes`'
/// `spiric_f_reference`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dd {
    hi: f64,
    lo: f64,
}

fn two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    let v = s - a;
    Dd {
        hi: s,
        lo: (a - (s - v)) + (b - v),
    }
}

fn quick_two_sum(a: f64, b: f64) -> Dd {
    let s = a + b;
    Dd {
        hi: s,
        lo: b - (s - a),
    }
}

// The oracle spells its double-double steps as calls, so a row reads
// each rounding it takes in order.
#[allow(clippy::should_implement_trait)]
impl Dd {
    const ZERO: Self = Self { hi: 0.0, lo: 0.0 };

    pub fn of(x: f64) -> Self {
        Self { hi: x, lo: 0.0 }
    }

    pub fn add(self, o: Self) -> Self {
        let s = two_sum(self.hi, o.hi);
        let t = two_sum(self.lo, o.lo);
        let s = quick_two_sum(s.hi, s.lo + t.hi);
        quick_two_sum(s.hi, s.lo + t.lo)
    }

    fn neg(self) -> Self {
        Self {
            hi: -self.hi,
            lo: -self.lo,
        }
    }

    pub fn sub(self, o: Self) -> Self {
        self.add(o.neg())
    }

    pub fn mul(self, o: Self) -> Self {
        let p = self.hi * o.hi;
        let e = self.hi.mul_add(o.hi, -p);
        quick_two_sum(p, e + (self.hi * o.lo + self.lo * o.hi))
    }

    fn scale(self, k: f64) -> Self {
        self.mul(Self::of(k))
    }

    pub fn div(self, o: Self) -> Self {
        let q1 = self.hi / o.hi;
        let r = self.sub(o.scale(q1));
        let q2 = r.hi / o.hi;
        let r = r.sub(o.scale(q2));
        let q3 = r.hi / o.hi;
        quick_two_sum(q1, q2).add(Self::of(q3))
    }

    pub fn sqrt(self) -> Self {
        if self.hi <= 0.0 {
            return Self::ZERO;
        }
        let s = self.hi.sqrt();
        let r = self.sub(Self::of(s).mul(Self::of(s)));
        Self::of(s).add(Self::of(r.hi / (2.0 * s)))
    }

    fn signum(self) -> i8 {
        if self.hi > 0.0 {
            1
        } else if self.hi < 0.0 {
            -1
        } else {
            0
        }
    }

    pub fn to_f64(self) -> f64 {
        self.hi + self.lo
    }
}

type V3 = [Dd; 3];

fn dd3(v: Vec3<f64>) -> V3 {
    [Dd::of(v.x), Dd::of(v.y), Dd::of(v.z)]
}

/// `p − o` exactly, each component as a double-double.
fn offset(p: Point3<f64>, o: Point3<f64>) -> V3 {
    [two_sum(p.x, -o.x), two_sum(p.y, -o.y), two_sum(p.z, -o.z)]
}

fn dot(a: V3, b: V3) -> Dd {
    a[0].mul(b[0]).add(a[1].mul(b[1])).add(a[2].mul(b[2]))
}

fn scaled(v: V3, k: Dd) -> V3 {
    [v[0].mul(k), v[1].mul(k), v[2].mul(k)]
}

/// **A stored frame's polar factor, in double-double**: its columns `û`,
/// `v̂`, `n̂` as `R = M(I − ½G)`, `G = MᵀM − I` over the stored motion's
/// columns, so the oracle reads the rotation the `Interval` lift encloses
/// (decision 1, PR 7131), not the stored entries as reals. The dropped
/// `⅜MG²` is about `u²` of a frame a rounding off rigid.
fn polar(frame: &geom::Frame<f64>) -> [V3; 3] {
    let m = frame.motion();
    let c = [dd3(m.u().get()), dd3(m.v().get()), dd3(m.w().get())];
    let g = |a: usize, b: usize| {
        let d = dot(c[a], c[b]);
        if a == b { d.sub(Dd::of(1.0)) } else { d }
    };
    core::array::from_fn(|j| {
        core::array::from_fn(|k| {
            (0..3).fold(c[j][k], |acc, i| acc.sub(c[i][k].mul(g(i, j)).scale(0.5)))
        })
    })
}

/// A polynomial in `t`, lowest coefficient first.
type Poly = Vec<Dd>;

fn p_add(a: &[Dd], b: &[Dd]) -> Poly {
    (0..a.len().max(b.len()))
        .map(|i| {
            let x = a.get(i).copied().unwrap_or(Dd::ZERO);
            x.add(b.get(i).copied().unwrap_or(Dd::ZERO))
        })
        .collect()
}

fn p_scale(a: &[Dd], k: Dd) -> Poly {
    a.iter().map(|x| x.mul(k)).collect()
}

fn p_mul(a: &[Dd], b: &[Dd]) -> Poly {
    let mut out = vec![Dd::ZERO; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            out[i + j] = out[i + j].add(x.mul(*y));
        }
    }
    out
}

fn p_derivative(a: &[Dd]) -> Poly {
    a.iter()
        .enumerate()
        .skip(1)
        .map(|(i, x)| x.scale(i as f64))
        .collect()
}

fn p_eval(a: &[Dd], t: Dd) -> Dd {
    a.iter().rev().fold(Dd::ZERO, |acc, x| acc.mul(t).add(*x))
}

fn trimmed(mut a: Poly) -> Poly {
    while a.last().is_some_and(|x| x.hi == 0.0) {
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
        2 => return (vec![p[0].neg().div(p[1])], Vec::new()),
        _ => {}
    }
    let lead = p[p.len() - 1].to_f64().abs();
    let bound = 1.0
        + p[..p.len() - 1]
            .iter()
            .map(|x| x.to_f64().abs() / lead)
            .fold(0.0, f64::max);
    let turns = sign_change_roots(&p_derivative(&p));
    let mut ends = vec![Dd::of(-bound)];
    ends.extend(turns.iter().copied());
    ends.push(Dd::of(bound));
    let mut out = Vec::new();
    for w in ends.windows(2) {
        let (mut a, mut b) = (w[0], w[1]);
        let (sa, sb) = (p_eval(&p, a).signum(), p_eval(&p, b).signum());
        if sa * sb >= 0 {
            continue;
        }
        for _ in 0..400 {
            let m = a.add(b).scale(0.5);
            if m == a || m == b {
                break;
            }
            if p_eval(&p, m).signum() == sa {
                a = m;
            } else {
                b = m;
            }
        }
        out.push(a.add(b).scale(0.5));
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
        let p: V3 = core::array::from_fn(|i| w[i].add(big_a[i].mul(cos)).add(big_b[i].mul(sin)));
        signed(self.form, p).0.to_f64()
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
        let lift = big.mul(big).sub(small.mul(small));
        let values: Vec<Dd> = (0..16)
            .map(|j| {
                let (sin, cos) = sixteenth(j);
                let p: V3 =
                    core::array::from_fn(|i| w[i].add(big_a[i].mul(cos)).add(big_b[i].mul(sin)));
                let s = dot(p, p);
                let h = dot(p, axis);
                let first = s.add(lift);
                first
                    .mul(first)
                    .sub(big.mul(big).scale(4.0).mul(s.sub(h.mul(h))))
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
                            (c.add(f.mul(cos)), s.add(f.mul(sin)))
                        });
                let amplitude = c.mul(c).add(s.mul(s)).sqrt().scale(2.0 / 16.0);
                amplitude.scale((k * k * k * k) as f64)
            })
            .fold(Dd::ZERO, Dd::add)
            .to_f64()
    }
}

/// `(sin, cos)` of `j·π/8`, in double-double from the half-angle values
/// of the sixteenth turn.
fn sixteenth(j: usize) -> (Dd, Dd) {
    let half = Dd::of(0.5);
    let r2 = Dd::of(2.0).sqrt();
    let c1 = Dd::of(2.0).add(r2).sqrt().mul(half);
    let s1 = Dd::of(2.0).sub(r2).sqrt().mul(half);
    let c2 = r2.mul(half);
    let j = j % 16;
    let (c, s) = match j % 4 {
        0 => (Dd::of(1.0), Dd::ZERO),
        1 => (c1, s1),
        2 => (c2, c2),
        _ => (s1, c1),
    };
    match j / 4 {
        0 => (s, c),
        1 => (c, s.neg()),
        2 => (s.neg(), c.neg()),
        _ => (c.neg(), s),
    }
}

/// `(sin θ, cos θ)` in double-double: `θ` reduced by the nearest
/// multiple of `π/8`, the remainder's Taylor series, and the reduction
/// undone by the sixteenth turn's exact half-angle values.
fn sin_cos(theta: f64) -> (Dd, Dd) {
    const PI8: (f64, f64) = (core::f64::consts::FRAC_PI_8, 1.530_808_498_934_191_5e-17);
    let k = (theta / PI8.0).round();
    let t = Dd::of(theta).sub(Dd::of(k).mul(Dd::of(PI8.0).add(Dd::of(PI8.1))));
    let t2 = t.mul(t);
    let (mut sn, mut cs) = (t, Dd::of(1.0));
    let (mut term_s, mut term_c) = (t, Dd::of(1.0));
    for n in 1..12 {
        let n = f64::from(n);
        term_s = term_s
            .mul(t2)
            .div(Dd::of((2.0 * n) * (2.0 * n + 1.0)))
            .neg();
        term_c = term_c
            .mul(t2)
            .div(Dd::of((2.0 * n - 1.0) * (2.0 * n)))
            .neg();
        sn = sn.add(term_s);
        cs = cs.add(term_c);
    }
    let (sk, ck) = sixteenth((k as i64).rem_euclid(16) as usize);
    (sk.mul(cs).add(ck.mul(sn)), ck.mul(cs).sub(sk.mul(sn)))
}

/// The signed distance of the offset `p` from the surface's anchor, and
/// the radius its linearized residual divides by.
fn signed(form: Form, p: V3) -> (Dd, Dd) {
    let s = dot(p, p);
    match form {
        Form::Sphere { r } => (s.sqrt().sub(r), r),
        Form::Wall { axis, r } => {
            let h = dot(p, axis);
            (s.sub(h.mul(h)).sqrt().sub(r), r)
        }
        Form::Torus { axis, big, small } => {
            let h = dot(p, axis);
            let rho = s.sub(h.mul(h)).sqrt().sub(big);
            (rho.mul(rho).add(h.mul(h)).sqrt().sub(small), small)
        }
        Form::Cone { axis, cos, sin } => {
            let h = dot(p, axis);
            let rho = s.sub(h.mul(h)).sqrt();
            let up = if h.to_f64() < 0.0 { h.neg() } else { h };
            // The residual `ρ cos α − |h| sin α` is the distance off
            // the apex's neighbourhood, and the band reads it as is.
            (rho.mul(cos).sub(up.mul(sin)), Dd::of(1e300))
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
        geom::Surface::Cone {
            frame, half_angle, ..
        } => (
            frame.origin(),
            Form::Cone {
                axis: polar(&frame)[2],
                cos: Dd::of(half_angle.cos()),
                sin: Dd::of(half_angle.sin()),
            },
        ),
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
                core::array::from_fn(|i| from[i].sub(back_a[i]).sub(back_b[i])),
                core::array::from_fn(|i| back_a[i].add(back_b[i])),
                core::array::from_fn(|i| turn_b[i].sub(turn_a[i])),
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
        core::array::from_fn(|i| vec![w[i].add(fa[i]), fb[i].scale(2.0), w[i].sub(fa[i])])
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
            Form::Sphere { r } => (p_add(&s, &p_scale(&p2, r.mul(r).neg())), 2),
            Form::Wall { axis, r } => {
                let h = along(axis);
                let perp = p_add(&s, &p_scale(&p_mul(&h, &h), Dd::of(-1.0)));
                (p_add(&perp, &p_scale(&p2, r.mul(r).neg())), 2)
            }
            Form::Torus { axis, big, small } => {
                let h = along(axis);
                let k = big.mul(big).sub(small.mul(small));
                let first = p_add(&s, &p_scale(&p2, k));
                let perp = p_add(&s, &p_scale(&p_mul(&h, &h), Dd::of(-1.0)));
                let g = p_add(
                    &p_mul(&first, &first),
                    &p_scale(&p_mul(&perp, &p2), big.mul(big).scale(-4.0)),
                );
                (g, 4)
            }
            Form::Cone { axis, cos, sin } => {
                let h = along(axis);
                let hh = p_mul(&h, &h);
                let perp = p_add(&s, &p_scale(&hh, Dd::of(-1.0)));
                let c2 = cos.mul(cos);
                let s2 = sin.mul(sin);
                (p_add(&p_scale(&perp, c2), &p_scale(&hh, s2.neg())), 2)
            }
        }
    };
    // The anchor whose pole `φ₀ + π` (the leading coefficient) reads
    // farthest from zero.
    let (k, (g, _)) = (0..4)
        .map(|k| (k, g_of(&q_tilde(k))))
        .max_by(|x, y| {
            let lead = |g: &Poly| g.last().map_or(0.0, |c| c.to_f64().abs());
            lead(&x.1.0).total_cmp(&lead(&y.1.0))
        })
        .unwrap_or_else(|| unreachable!());
    let phi0 = FRAC_PI_2 * k as f64;
    // period: fixture — a test oracle or fixture compiled for test support
    let theta = |t: Dd| (phi0 + 2.0 * geom_core::Real::atan(t.to_f64())).rem_euclid(TAU);
    let mut roots: Vec<f64> = sign_change_roots(&g).into_iter().map(theta).collect();
    roots.sort_by(f64::total_cmp);
    // The signed distance and the linearized residual `d + d²/2r`.
    let distance = |q: &[Poly; 3], t: Dd| {
        let den = Dd::of(1.0).add(t.mul(t));
        let p: V3 = core::array::from_fn(|i| p_eval(&q[i], t).div(den));
        let (d, r) = signed(form, p);
        (d.to_f64(), d.add(d.mul(d).div(r.scale(2.0))).to_f64())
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
                        &p_scale(&p_mul(&p2, &p_mul(&dperp, &dperp)), big.mul(big).neg()),
                    );
                    let slope = |t: Dd| {
                        let rho_ds = p_eval(&perp, t).sqrt().mul(p_eval(&ds, t));
                        let r_dperp = big.mul(p_eval(&one_plus, t)).mul(p_eval(&dperp, t));
                        rho_ds.sub(r_dperp).signum()
                    };
                    let (mut cuts, turns) = roots_and_turns(&both);
                    cuts.extend(turns);
                    cuts.sort_by(|x, y| x.hi.total_cmp(&y.hi).then(x.lo.total_cmp(&y.lo)));
                    // `E`'s sign on each stretch between cuts, from the one
                    // before the first to the one past the last.
                    let one = Dd::of(1.0);
                    let probes = cuts.first().map(|&c| c.sub(one)).into_iter().chain(
                        cuts.windows(2)
                            .map(|w| w[0].add(w[1]).scale(0.5))
                            .chain(cuts.last().map(|&c| c.add(one))),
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
