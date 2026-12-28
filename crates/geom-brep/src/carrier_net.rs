//! **A closed-form carrier as an enclosing net** — a line, circle,
//! ellipse or spiric written as a piecewise Bernstein curve whose
//! interval coefficients enclose the carrier over every span, so the
//! tensor composite (`geom_core::spline::compose::tensor`) can bound
//! `S(P(t)) − C(t)` for it exactly as it does for a spline carrier.
//!
//! A line is its own degree-1 net: the controls enclose the carrier at
//! the breaks, and linear interpolation of them is the line.
//!
//! The curved kinds are `C(t) = P₀ + U·α(t) + V·β(t)`. A circle or an
//! ellipse is read about each span's node `m`, from the polynomial along
//! it ([`geom::Position::height`]): `P₀ = C(m)`, `U = C′(m)`,
//! `V = C″(m)`, `α = sin(t − m)`, `β = 1 − cos(t − m)`, each coordinate
//! read about the point the conic stores, never its centre. A spiric is
//! `α = √((R + r·cos t)² − d²)`, `β = sin`, about its centre. On a span
//! `[a, b]` with node `m` each coordinate is its
//! Taylor polynomial of degree [`ORDER`] at `m` plus the Lagrange
//! remainder, which lies in `c_{n+1}([a, b])·(t − m)^{n+1}` where
//! `c_{n+1}([a, b])` is the `(n+1)`-th Taylor coefficient computed with
//! the span itself as the expansion point: every recurrence below is
//! inclusion-isotone, so that coefficient encloses `C^{(n+1)}(ξ)/(n+1)!`
//! for every `ξ` in the span. The polynomial is re-expressed in the
//! span's Bernstein basis (`t = a + (b − a)·s`) and the remainder added
//! to every coefficient, which a partition of unity carries through.
//! Adjacent spans share their joint control as the hull of the two
//! ends, each of which encloses `C` at the break. Everything is
//! interval arithmetic (C9); a coefficient that does not certify (a
//! spiric whose square root's argument reaches zero over a span)
//! refuses the net, naming the kind and the span
//! ([`CarrierEnclosureRefusal`]).
//!
//! [`carrier_net`] is the door every limb-2 composite reads a carrier
//! through: a spline as its own net, any other kind as its net here.
//! [`framed_carrier_net`] is the same net written in a [`Frame`] (an
//! analytic operand's chart frame) in certification arithmetic, the
//! frame applied to the carrier's own data before anything is expanded:
//! a conic's coordinates read in the frame, a spiric's centre and axes,
//! a spline's controls. A closed form's
//! and a spline's controls then round at their distance from the frame's
//! origin, never at their distance from the world origin. A line is the
//! exception: its points at the breaks are evaluated in world
//! coordinates and then framed (it has no expansion to spare, and its
//! point's channels stay together), so each of its controls carries the
//! rounding of its world point as well as the frame's.
//!
//! [`framed_span_net`] is one span of a curved closed form's net, at a
//! degree its caller names: a single Bézier segment expanded over the
//! span alone, so it encloses the carrier there whatever its
//! neighbours are (limb 2's first reading, `pcurve_cache::limb2_quick`,
//! reads one per dyadic span). It takes the **factored path**: rather
//! than converting each coordinate's Taylor polynomial to Bernstein form
//! ([`span_bernstein`]), it converts `α` and `β` once
//! ([`factored_basis_of`], through the one conversion both paths share,
//! [`taylor_to_bernstein`]) and forms each coordinate as `p₀ + u·Aᵢ +
//! v·Bᵢ` plus `u·Rα + v·Rβ`, which encloses the same reals at a few
//! operations per coefficient and rounds on its own path. The span
//! bases both paths read are memoised on `α`'s data, the span and the
//! degree ([`crate::memo`]). [`has_span_nets`] names the kinds that have
//! span nets: the curved closed forms.

use geom::{Curve3, NurbsCurve2};
use geom_core::interval::Interval;
use geom_core::scalar_map::Included;
use geom_core::spline::{KnotVector, SpanLocate};
use geom_core::{Bounds, CertifiedBounds, Ends, Point2, Point3, Real, Vec3};

/// The Taylor degree of each span's polynomial in the net limb 2's
/// rounds read; the remainder is the next coefficient.
// work-bound: unspendable — no loop: a degree
pub(crate) const ORDER: usize = 6;

/// A truncated Taylor series in interval arithmetic: a degree-`n`
/// expansion carries `0..=n + 1`.
type Series = Vec<Interval>;

/// The carrier enclosed: a clamped knot vector over `breaks` and three
/// coordinate channels of interval controls on it.
struct EnclosingNet {
    knots: KnotVector,
    coords: Vec<Vec<Interval>>,
}

/// The carrier `C(t) = P₀ + U·α(t) + V·β(t)` in the scalar's
/// certified enclosures, over one span ([`Harmonic::over`]).
#[derive(Clone, Copy)]
struct Placed {
    p0: Vec3<Interval>,
    u: Vec3<Interval>,
    v: Vec3<Interval>,
    alpha: Alpha,
}

/// **A curved closed form as the net expands it.** A conic is read about
/// each span's node `m`: its coordinates in the frame (the world's where
/// none is given) are each a polynomial of degree one along it
/// ([`geom::Position::height`] along the frame's axis from its origin,
/// about the point the conic stores), whose jet at `m` gives `C(m)`,
/// `C′(m)` and `C″(m)`, and `C(m + s) = C(m) + C′(m)·sin s +
/// C″(m)·(1 − cos s)` exactly ([`Alpha::Node`]). A spiric is one
/// placement for every span.
enum Harmonic {
    Conic(Box<[geom::ConicPoly<Interval>; 3]>),
    Spiric(Box<Placed>),
}

impl Harmonic {
    /// The carrier over the span `[a, b]`.
    fn over(&self, a: f64, b: f64) -> Placed {
        match self {
            Self::Spiric(placed) => **placed,
            Self::Conic(coords) => {
                // from_f64: concrete — the span's node, f64 data the expansion is taken about, held exactly
                let m = Interval::from_f64(geom::mid_param(a, b));
                // At `Interval` each value encloses the jet of the curve
                // the frame means, the polar factor of its stored axes
                // (its inclusion, `geom_core::scalar_map::Included`); the first-order `error` beside it
                // carries the stored axes' skew from it, which a frame
                // does not mean, so it is read nowhere here.
                let jets = coords.map(|c| c.jet_at(m));
                let at = |k: usize| Vec3::new(jets[0][k].value, jets[1][k].value, jets[2][k].value);
                Placed {
                    p0: at(0),
                    u: at(1),
                    v: at(2),
                    alpha: Alpha::Node,
                }
            }
        }
    }
}

/// Which function `α` is.
#[derive(Clone, Copy)]
enum Alpha {
    /// `α = sin s`, `β = 1 − cos s` in `s = t − m`, `m` the span's node.
    Node,
    /// `√((major + minor·cos t)² − offset²)`.
    Spiric {
        major: Interval,
        minor: Interval,
        offset: Interval,
    },
}

fn lift_v<T: CertifiedBounds>(v: Vec3<T>) -> Vec3<Interval> {
    Vec3::new(
        Interval::from_certified(v.x),
        Interval::from_certified(v.y),
        Interval::from_certified(v.z),
    )
}

fn lift_p<T: CertifiedBounds>(p: Point3<T>) -> Vec3<Interval> {
    lift_v(p - Point3::origin())
}

/// `None` for a line or a spline carrier, neither of which is a
/// harmonic. Written in `frame` where one is given: a conic's coordinates
/// are read in it ([`Harmonic`]), each the stored point's offset from the
/// frame's origin plus the placement's, so no sum rounds at the world
/// origin's scale; a spiric's centre and its offset along `u_ref` are
/// framed separately, and its axes formed and then framed.
fn harmonic<T: CertifiedBounds>(carrier: &Curve3<T>, frame: Option<&Frame>) -> Option<Harmonic> {
    let i = Interval::from_certified;
    let pt = |p: Point3<T>| frame.map_or(lift_p(p), |f| f.point(lift_p(p)));
    let vc = |v: Vec3<Interval>| frame.map_or(v, |f| f.vector(v));
    match carrier {
        Curve3::Circle(_) | Curve3::Ellipse(_) => {
            let lifted = geom_core::scalar_map::Reads::read_brackets(carrier);
            let position = lifted.conic()?.position();
            let (origin, axes) = frame.map_or_else(
                || {
                    (
                        Vec3::new(Interval::zero(), Interval::zero(), Interval::zero()),
                        [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()],
                    )
                },
                |f| (f.origin, f.axes),
            );
            let origin = Point3::origin() + origin;
            Some(Harmonic::Conic(Box::new(
                axes.map(|axis| position.height(origin, axis)),
            )))
        }
        Curve3::Spiric {
            frame,
            ring,
            offset,
        } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            // The axes at the enclosure scalar as the frame's lift there
            // gives them (`Frame`'s walk): the rotation the stated
            // frame names, enclosed, as the conic arm reads its axes.
            let center = frame.origin();
            let lifted = geom_core::scalar_map::Reads::read_brackets(frame);
            let (axis, u_ref) = (lifted.axis(), lifted.u_ref());
            let (minor, offset) = (i(minor_radius), i(*offset));
            Some(Harmonic::Spiric(Box::new(Placed {
                p0: pt(center) + vc(u_ref * offset),
                u: vc(axis.cross(u_ref)),
                v: vc(axis * minor),
                alpha: Alpha::Spiric {
                    major: i(major_radius),
                    minor,
                    offset,
                },
            })))
        }
        Curve3::Line(_) | Curve3::Nurbs(_) | Curve3::Periodic(_) => None,
    }
}

/// **A frame in certification arithmetic**: an origin and three axes,
/// each a certified enclosure. A point is written in it as
/// `((p − o)·e₀, (p − o)·e₁, (p − o)·e₂)` and a vector as `(v·eᵢ)`, in
/// outward-rounded interval arithmetic, so the written net encloses the
/// carrier's image under the frame's exact map.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Frame {
    origin: Vec3<Interval>,
    axes: [Vec3<Interval>; 3],
}

impl Frame {
    /// The frame of `origin` and `axes`, each lifted to its certified
    /// enclosure.
    pub(crate) fn of<T: CertifiedBounds>(origin: Point3<T>, axes: [Vec3<T>; 3]) -> Self {
        Self {
            origin: lift_p(origin),
            axes: axes.map(lift_v),
        }
    }

    /// Its enclosures, the origin's then each axis's: all of the frame a
    /// net written in it reads, for a memo's key.
    pub(crate) fn numbers(&self) -> [Interval; 12] {
        let [a, b, c] = self.axes;
        let [o, a, b, c] = [self.origin, a, b, c].map(Vec3::to_array);
        [
            o[0], o[1], o[2], a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2],
        ]
    }

    fn vector(&self, v: Vec3<Interval>) -> Vec3<Interval> {
        Vec3::new(
            v.dot(self.axes[0]),
            v.dot(self.axes[1]),
            v.dot(self.axes[2]),
        )
    }

    fn point(&self, p: Vec3<Interval>) -> Vec3<Interval> {
        self.vector(p - self.origin)
    }
}

fn zero_series(terms: usize) -> Series {
    vec![Interval::zero(); terms]
}

fn factorial(k: usize) -> Interval {
    (1..=k).fold(Interval::one(), |f, j| f * Interval::integer(j))
}

/// `(sin, cos)` expanded at `x`: `f⁽ᵏ⁾(x)/k!`, `terms` coefficients.
fn sin_cos_series(x: Interval, terms: usize) -> (Series, Series) {
    let (s, c) = x.sin_cos();
    let (mut sin, mut cos) = (zero_series(terms), zero_series(terms));
    for k in 0..terms {
        let f = factorial(k);
        let (sk, ck) = match k % 4 {
            0 => (s, c),
            1 => (c, -s),
            2 => (-s, -c),
            _ => (-c, s),
        };
        sin[k] = sk / f;
        cos[k] = ck / f;
    }
    (sin, cos)
}

fn mul(a: &Series, b: &Series) -> Series {
    let mut out = zero_series(a.len());
    for (k, o) in out.iter_mut().enumerate() {
        *o = (0..=k).fold(Interval::zero(), |acc, j| acc + a[j] * b[k - j]);
    }
    out
}

/// `√a`: `y₀ = √a₀`, `yₖ = (aₖ − Σ_{j=1}^{k−1} yⱼ·y_{k−j}) / 2y₀`.
fn sqrt(a: &Series) -> Series {
    let mut y = zero_series(a.len());
    y[0] = a[0].sqrt();
    let two_y0 = y[0] + y[0];
    for k in 1..a.len() {
        let cross = (1..k).fold(Interval::zero(), |acc, j| acc + y[j] * y[k - j]);
        y[k] = (a[k] - cross) / two_y0;
    }
    y
}

/// `(α, β)` expanded at `x`, `terms` coefficients.
fn alpha_beta(alpha: &Alpha, x: Interval, terms: usize) -> (Series, Series) {
    let (sin, cos) = sin_cos_series(x, terms);
    match alpha {
        Alpha::Node => {
            let mut versine: Series = cos.iter().map(|c| -*c).collect();
            versine[0] = versine[0] + Interval::one();
            (sin, versine)
        }
        Alpha::Spiric {
            major,
            minor,
            offset,
        } => {
            let mut rho: Series = cos.iter().map(|c| *minor * *c).collect();
            rho[0] = rho[0] + *major;
            let mut g = mul(&rho, &rho);
            g[0] = g[0] - *offset * *offset;
            (sqrt(&g), sin)
        }
    }
}

/// One coordinate's Taylor coefficients: `p₀ + u·α + v·β`.
fn channel(p0: Interval, u: Interval, v: Interval, a: &Series, b: &Series) -> Series {
    let mut out = zero_series(a.len());
    for k in 0..a.len() {
        out[k] = u * a[k] + v * b[k];
    }
    out[0] = out[0] + p0;
    out
}

/// **A spiric's Taylor coefficient over a window**: an enclosure of
/// `C⁽ᵏ⁾(v)/k!` for every `v` in `window`, uncertified where the window
/// leaves the regime. The bound on an interpolant's distance reads it
/// (STEP export's certificate). `None` for a carrier of another kind.
pub fn spiric_taylor_over<T: CertifiedBounds>(
    carrier: &Curve3<T>,
    window: Interval,
    k: usize,
) -> Option<Vec3<Interval>> {
    let Some(Harmonic::Spiric(placed)) = harmonic(carrier, None) else {
        return None;
    };
    let Placed { p0, u, v, alpha } = *placed;
    let (a, b) = alpha_beta(&alpha, window, k + 1);
    let at = |p0, u, v| channel(p0, u, v, &a, &b)[k];
    Some(Vec3::new(
        at(p0.x, u.x, v.x),
        at(p0.y, u.y, v.y),
        at(p0.z, u.z, v.z),
    ))
}

/// **The frame-free half of a span's expansion**: `α` and `β`'s Taylor
/// series at the node and over the span, the remainder's reach
/// `(t − m)^{n+1}` over the span, the binomial expansion's terms
/// `C(j,k)·(a − m)^{j−k}·(b − a)^k` and the monomial-to-Bernstein
/// factors `C(i,k)`. None reads the frame or the carrier's placement,
/// so they are formed once per span and shared by the three
/// coordinates, by each frame the carrier is written in (each
/// operand's) and by every call that cuts the same span
/// ([`span_basis`]'s memo); each coordinate then forms its own
/// coefficients from them in exactly the operations, and the order,
/// it always has, so the net's bits are unchanged.
#[derive(Clone)]
struct SpanBasis {
    at_node: (Series, Series),
    over_span: (Series, Series),
    reach: Interval,
    terms: Vec<Vec<Interval>>,
    choose: Vec<Vec<Interval>>,
}

/// [`SpanBasis`] over `[a, b]` at degree `n`.
fn span_basis_of(alpha: &Alpha, a: f64, b: f64, n: usize) -> SpanBasis {
    let m = geom::mid_param(a, b);
    // from_f64: concrete — the span's ends and midpoint, f64 data the expansion is taken about,
    //   each held exactly
    let (ia, ib, im) = (
        Interval::from_f64(a),
        Interval::from_f64(b),
        Interval::from_f64(m),
    );
    let (am, bm) = (ia - im, ib - im);
    // A node's `α` and `β` are read in `s = t − m`.
    let shift = match alpha {
        Alpha::Node => im,
        Alpha::Spiric { .. } => Interval::zero(),
    };
    // `(t − m)^{n+1}` over the span.
    let reach = am
        .enclosure_hull(bm)
        .powi(i32::try_from(n + 1).unwrap_or(i32::MAX));
    // `t − m = (a − m) + (b − a)·s`, so `(t − m)^j`'s coefficients in
    // `s` are the binomial expansion.
    let w = ib - ia;
    let choose: Vec<Vec<Interval>> = (0..=n)
        .map(|i| {
            (0..=i)
                .map(|k| geom_core::spline::pieces::binomial_at(i, k))
                .collect()
        })
        .collect();
    let terms = (0..=n)
        .map(|j| {
            (0..=j)
                .map(|k| {
                    choose[j][k]
                        * am.powi(i32::try_from(j - k).unwrap_or(i32::MAX))
                        * w.powi(i32::try_from(k).unwrap_or(i32::MAX))
                })
                .collect()
        })
        .collect();
    SpanBasis {
        at_node: alpha_beta(alpha, im - shift, n + 2),
        over_span: alpha_beta(alpha, ia.enclosure_hull(ib) - shift, n + 2),
        reach,
        terms,
        choose,
    }
}

/// [`span_basis_of`] through a bounded thread-local memo keyed by `α`'s
/// data, the degree and the span's ends, bit for bit — each datum as its certified
/// bracket's two ends, or as uncertified, so a datum that does not
/// certify never shares a certified twin's key (the decoration is part
/// of what the basis reads: an uncertified datum makes an uncertified
/// basis, which the net refuses). A pure function of the key, so a hit
/// is the bits a miss computes, and an entry left from another carrier
/// with the same `α` and span is that key's basis ([`crate::memo`]).
fn span_basis(alpha: &Alpha, a: f64, b: f64, n: usize) -> SpanBasis {
    std::thread_local! {
        static MEMO: core::cell::RefCell<crate::memo::Memo<[u64; 10], SpanBasis>> =
            core::cell::RefCell::new(crate::memo::Memo::new("span_basis"));
    }
    crate::memo::read(&MEMO, basis_key(alpha, a, b, n), || {
        span_basis_of(alpha, a, b, n)
    })
}

/// [`span_basis`]'s key: `α`'s data, the span's ends and the degree.
fn basis_key(alpha: &Alpha, a: f64, b: f64, n: usize) -> [u64; 10] {
    // The certified bracket's ends, or a word no bracket end takes
    // (a NaN's bits, never a bracket end) where the datum does not
    // certify.
    let ends = |x: Interval| {
        let (lo, hi) = crate::certify::certified_ends(x);
        [lo.to_bits(), hi.to_bits()]
    };
    match alpha {
        Alpha::Node => [2, 0, 0, 0, 0, 0, 0, a.to_bits(), b.to_bits(), n as u64],
        Alpha::Spiric {
            major,
            minor,
            offset,
        } => {
            let ([m0, m1], [n0, n1], [o0, o1]) = (ends(*major), ends(*minor), ends(*offset));
            // The tag keeps a spiric's key off every circle's; each
            // datum enters as its enclosure's two ends.
            [
                1,
                m0,
                m1,
                n0,
                n1,
                o0,
                o1,
                a.to_bits(),
                b.to_bits(),
                n as u64,
            ]
        }
    }
}

/// The span `[a, b]`'s Bernstein coefficients, degree `n`, per
/// coordinate, enclosing the carrier over the span.
fn span_bernstein(h: &Harmonic, a: f64, b: f64, n: usize) -> [Vec<Interval>; 3] {
    let h = h.over(a, b);
    let basis = span_basis(&h.alpha, a, b, n);
    let SpanBasis {
        at_node,
        over_span,
        reach,
        terms,
        choose,
    } = &basis;
    let coords = |p0: Interval, u: Interval, v: Interval| -> Vec<Interval> {
        let node = channel(p0, u, v, &at_node.0, &at_node.1);
        let span = channel(p0, u, v, &over_span.0, &over_span.1);
        let rest = span[n + 1] * *reach;
        taylor_to_bernstein(&node, terms, choose, n)
            .into_iter()
            .map(|poly| poly + rest)
            .collect()
    };
    [
        coords(h.p0.x, h.u.x, h.v.x),
        coords(h.p0.y, h.u.y, h.v.y),
        coords(h.p0.z, h.u.z, h.v.z),
    ]
}

/// The diagonal of a box given as each channel's `(least, greatest)`:
/// [`CarrierNet::extent`] of a net whose [`CarrierNet::control_box`] it
/// is, and of a union of such boxes.
pub(crate) fn diagonal(b: &[(f64, f64); 3]) -> f64 {
    b.iter()
        .map(|(lo, hi)| (hi - lo).powi(2))
        .sum::<f64>()
        .sqrt()
}

/// A span's Taylor coefficients at its node (`node[..=n]`) as its
/// degree-`n` Bernstein coefficients in `s`: first the polynomial's
/// coefficients in `s` through the span's power rows (`terms`), then
/// `bᵢ = Σ_{k≤i} C(i,k)/C(n,k)·aₖ` (`choose` holding the binomials).
/// The one conversion both [`span_bernstein`] (per coordinate) and
/// [`factored_basis_of`] (per harmonic, `α` and `β` alone) read.
fn taylor_to_bernstein(
    node: &[Interval],
    terms: &[Vec<Interval>],
    choose: &[Vec<Interval>],
    n: usize,
) -> Vec<Interval> {
    let mut mono = vec![Interval::zero(); n + 1];
    for (j, cj) in node.iter().take(n + 1).enumerate() {
        for (k, mk) in mono.iter_mut().enumerate().take(j + 1) {
            *mk = *mk + *cj * terms[j][k];
        }
    }
    (0..=n)
        .map(|i| {
            (0..=i).fold(Interval::zero(), |acc, k| {
                acc + mono[k] * choose[i][k] / choose[n][k]
            })
        })
        .collect()
}

/// The greater of two non-negative magnitudes (widths, bounds), NaN
/// where either is: a control that does not certify has no width to
/// read, and a refused part refuses the bound (`f64::max` would pass
/// over its NaN). The one such fold limb 2 reads.
pub(crate) fn widest(m: f64, w: f64) -> f64 {
    if m.is_nan() || w.is_nan() {
        f64::NAN
    } else {
        m.max(w)
    }
}

/// The widest of `coords`' enclosures over every channel, NaN where a
/// control does not certify.
fn widest_control(coords: &[Vec<Interval>]) -> f64 {
    coords
        .iter()
        .flatten()
        .map(|c| c.ends().map_or(f64::NAN, Ends::width))
        .fold(0.0, widest)
}

/// Why [`carrier_net`] has no certified net for a carrier: a span of
/// the break list over which the carrier's coefficients do not certify
/// (a spiric whose square root's argument reaches zero there, or a
/// carrier whose data are not finite), named by the carrier's kind and
/// the span. A break list with fewer than two points names the points
/// it has.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarrierEnclosureRefusal {
    /// The carrier's kind.
    pub kind: geom::CurveKind,
    /// The span, `(start, end)` in the carrier's parameter.
    pub span: (f64, f64),
}

impl core::fmt::Display for CarrierEnclosureRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "the {} carrier has no certified enclosure over [{}, {}]",
            self.kind.name(),
            self.span.0,
            self.span.1
        )
    }
}

/// A carrier as limb 2's composite reads it: knots, weights and
/// certified controls, with the breaks the composite still inserts.
pub(crate) struct CarrierNet {
    knots: KnotVector,
    weights: Vec<Interval>,
    coords: Vec<Vec<Interval>>,
    cuts: Vec<f64>,
}

impl CarrierNet {
    /// The net as the composite's curve operand.
    pub(crate) fn operand(&self) -> (&KnotVector, &[Interval], &[Vec<Interval>]) {
        (&self.knots, &self.weights, &self.coords)
    }

    /// The breaks the composite inserts into the net by exact knot
    /// insertion: a spline's round breaks; none for a closed form,
    /// whose knots are its breaks already.
    pub(crate) fn cuts(&self) -> &[f64] {
        &self.cuts
    }

    /// **The net's own enclosure width**, in metres: the widest of its
    /// controls' enclosures over every channel, a closed form's Taylor
    /// remainder included. What the composite read of the carrier cannot
    /// be sharper than, whatever it is composed with. NaN where a control
    /// does not certify.
    pub(crate) fn width(&self) -> f64 {
        widest_control(&self.coords)
    }

    /// **The net's extent**, in metres: the diagonal of its controls'
    /// box, which holds the carrier over the net's domain (the convex
    /// hull of a net with positive weights). NaN where a control does
    /// not certify.
    pub(crate) fn extent(&self) -> f64 {
        self.control_box().map_or(f64::NAN, |b| diagonal(&b))
    }

    /// Each channel's `(least, greatest)` over the net's controls, the
    /// box whose diagonal is [`Self::extent`]; `None` where a control
    /// does not certify.
    pub(crate) fn control_box(&self) -> Option<[(f64, f64); 3]> {
        let reach = |row: &Vec<Interval>| {
            row.iter()
                .try_fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), c| {
                    let c = c.ends()?;
                    Some((lo.min(c.lo()), hi.max(c.hi())))
                })
        };
        Some([
            reach(&self.coords[0])?,
            reach(&self.coords[1])?,
            reach(&self.coords[2])?,
        ])
    }

    /// The net as a curve over certification enclosures: its knots and
    /// weights and controls as held.
    ///
    /// # Errors
    ///
    /// `None` where the data form no curve.
    pub(crate) fn curve(&self) -> Option<geom::NurbsCurve3<Interval>> {
        let control = (0..self.coords[0].len())
            .map(|i| Point3::new(self.coords[0][i], self.coords[1][i], self.coords[2][i]))
            .collect();
        geom::NurbsCurve3::new(
            geom_core::spline::Knots::from(self.knots.clone()).included::<Interval>(),
            control,
            self.weights.clone(),
        )
        .ok()
    }
}

/// A spline as its own net: its knots and weights, `coords` for its
/// controls (as held, or written in a frame), `breaks` as the cuts the
/// composite inserts.
fn spline_net<T: CertifiedBounds>(
    net: &geom::NurbsCurve3<T>,
    coords: Vec<Vec<Interval>>,
    breaks: &[f64],
) -> CarrierNet {
    CarrierNet {
        knots: net.knots_f64_interim().clone(),
        weights: net.certified_weights(),
        coords,
        cuts: breaks.to_vec(),
    }
}

/// **The carrier's certified net over `domain`, cut at `breaks`** —
/// the one place a carrier's enclosure for limb 2 is produced, for the
/// fitted row and for the edge certificate alike.
///
/// - A spline is its own net, `domain` unread; `breaks` ride along as
///   [`CarrierNet::cuts`], which the composite inserts exactly, so the
///   net it reads is the spline refined at them.
/// - A line is its exact degree-1 net, and a circle, ellipse or spiric
///   its Taylor-enclosing net (module docs), both over the breaks
///   inside `domain` with `domain`'s ends added.
///
/// # Errors
///
/// [`CarrierEnclosureRefusal`] naming the first span over which a
/// coefficient does not certify.
pub(crate) fn carrier_net<T: CertifiedBounds>(
    carrier: &Curve3<T>,
    (lo, hi): (f64, f64),
    breaks: &[f64],
) -> Result<CarrierNet, CarrierEnclosureRefusal> {
    if let Curve3::Nurbs(net) = carrier {
        return Ok(spline_net(net, net.certified_coords(), breaks));
    }
    let mut all: Vec<f64> = breaks
        .iter()
        .copied()
        .filter(|&t| lo < t && t < hi)
        .collect();
    all.extend([lo, hi]);
    all.sort_by(f64::total_cmp);
    all.dedup();
    let net = enclosing_net(carrier, &all, None, ORDER)?;
    Ok(CarrierNet {
        weights: vec![Interval::from_bounds(1.0, 1.0); net.knots.control_count()],
        knots: net.knots,
        coords: net.coords,
        cuts: Vec::new(),
    })
}

/// **[`carrier_net`] written in `frame`**, the frame applied to the
/// carrier's own data first (module docs): a spline's controls, a
/// line's points at the breaks, a closed form's centre and axes, then
/// the closed form expanded span by span as [`carrier_net`] expands it.
/// The one place limb 2's reader frames a carrier at an operand.
///
/// # Errors
///
/// As [`carrier_net`].
pub(crate) fn framed_carrier_net<T: CertifiedBounds>(
    carrier: &Curve3<T>,
    (lo, hi): (f64, f64),
    breaks: &[f64],
    frame: &Frame,
) -> Result<CarrierNet, CarrierEnclosureRefusal> {
    if let Curve3::Nurbs(net) = carrier {
        let coords = net.certified_coords();
        let framed: Vec<Vec3<Interval>> = (0..coords[0].len())
            .map(|i| frame.point(Vec3::new(coords[0][i], coords[1][i], coords[2][i])))
            .collect();
        let coords = vec![
            framed.iter().map(|p| p.x).collect(),
            framed.iter().map(|p| p.y).collect(),
            framed.iter().map(|p| p.z).collect(),
        ];
        return Ok(spline_net(net, coords, breaks));
    }
    let mut all: Vec<f64> = breaks
        .iter()
        .copied()
        .filter(|&t| lo < t && t < hi)
        .collect();
    all.extend([lo, hi]);
    all.sort_by(f64::total_cmp);
    all.dedup();
    let net = enclosing_net(carrier, &all, Some(frame), ORDER)?;
    Ok(CarrierNet {
        weights: vec![Interval::from_bounds(1.0, 1.0); net.knots.control_count()],
        knots: net.knots,
        coords: net.coords,
        cuts: Vec::new(),
    })
}

/// **One span `[a, b]` of a curved closed form's net at Taylor degree
/// `order`, written in `frame`** — a single Bézier segment, expanded
/// over the span alone as [`framed_carrier_net`] expands each of its
/// spans, so it encloses the carrier over `[a, b]` whatever its
/// neighbours are. A carrier [`has_span_nets`] refuses is no Taylor net
/// and refuses.
///
/// # Errors
///
/// As [`framed_carrier_net`]; the whole span for a line or a spline.
pub(crate) fn framed_span_net<T: CertifiedBounds>(
    carrier: &Curve3<T>,
    (a, b): (f64, f64),
    frame: &Frame,
    order: usize,
) -> Result<CarrierNet, CarrierEnclosureRefusal> {
    let refuse = || CarrierEnclosureRefusal {
        kind: carrier.kind(),
        span: (a, b),
    };
    if !has_span_nets(carrier) {
        return Err(refuse());
    }
    let h = harmonic(carrier, Some(frame)).ok_or_else(refuse)?;
    let coords = factored_bernstein(&h, a, b, order);
    if !coords.iter().all(|row| span_certifies(row)) {
        return Err(refuse());
    }
    let mut knots = vec![a; order + 1];
    knots.extend(core::iter::repeat_n(b, order + 1));
    let knots = KnotVector::clamped(knots, order).map_err(|_| refuse())?;
    Ok(CarrierNet {
        weights: vec![Interval::from_bounds(1.0, 1.0); knots.control_count()],
        knots,
        coords: coords.into(),
        cuts: Vec::new(),
    })
}

/// **Whether a carrier has span nets** ([`framed_span_net`]): a curved
/// closed form (circle, ellipse, spiric), which is a Taylor expansion
/// in its angle. A line is its own degree-1 net and a spline its own
/// net, so neither has one. The one place the kinds are told apart for
/// limb 2's first reading.
pub(crate) fn has_span_nets<T: Real>(carrier: &Curve3<T>) -> bool {
    !matches!(carrier, Curve3::Nurbs(_) | Curve3::Line(_))
}

/// **`α` and `β` alone over a span, in Bernstein form**: each one's
/// Taylor polynomial at the node as degree-`n` Bernstein coefficients
/// over `[a, b]`, and its remainder `c_{n+1}([a, b])·(t − m)^{n+1}`
/// over the span, from [`span_basis`] in the operations
/// [`span_bernstein`] applies to a coordinate. A coordinate
/// `p₀ + u·α + v·β` is then `p₀ + u·Aᵢ + v·Bᵢ` plus `u·Rα + v·Rβ` at
/// every coefficient (a partition of unity carries the polynomial's
/// coefficients and the remainders through), which encloses the same
/// reals as [`span_bernstein`]'s per-coordinate expansion at a few
/// operations per coefficient instead of a conversion per coordinate,
/// rounding on its own path.
#[derive(Clone)]
struct FactoredBasis {
    alpha: Vec<Interval>,
    beta: Vec<Interval>,
    rest: (Interval, Interval),
}

/// [`FactoredBasis`] over `[a, b]` at degree `n`.
fn factored_basis_of(alpha: &Alpha, a: f64, b: f64, n: usize) -> FactoredBasis {
    let SpanBasis {
        at_node,
        over_span,
        reach,
        terms,
        choose,
    } = span_basis(alpha, a, b, n);
    let bernstein = |node: &Series| taylor_to_bernstein(node, &terms, &choose, n);
    FactoredBasis {
        alpha: bernstein(&at_node.0),
        beta: bernstein(&at_node.1),
        rest: (over_span.0[n + 1] * reach, over_span.1[n + 1] * reach),
    }
}

/// [`factored_basis_of`] through a bounded thread-local memo keyed as
/// [`span_basis`]'s is (a pure function of the key, so a hit is the
/// bits a miss computes; [`crate::memo`]).
fn factored_basis(alpha: &Alpha, a: f64, b: f64, n: usize) -> FactoredBasis {
    std::thread_local! {
        static MEMO: core::cell::RefCell<crate::memo::Memo<[u64; 10], FactoredBasis>> =
            core::cell::RefCell::new(crate::memo::Memo::new("factored_basis"));
    }
    crate::memo::read(&MEMO, basis_key(alpha, a, b, n), || {
        factored_basis_of(alpha, a, b, n)
    })
}

/// The span `[a, b]`'s degree-`n` Bernstein coefficients per coordinate
/// through [`FactoredBasis`], enclosing the carrier over the span.
fn factored_bernstein(h: &Harmonic, a: f64, b: f64, n: usize) -> [Vec<Interval>; 3] {
    let h = h.over(a, b);
    let FactoredBasis { alpha, beta, rest } = factored_basis(&h.alpha, a, b, n);
    let coords = |p0: Interval, u: Interval, v: Interval| -> Vec<Interval> {
        let tail = u * rest.0 + v * rest.1;
        alpha
            .iter()
            .zip(&beta)
            .map(|(&ai, &bi)| p0 + u * ai + v * bi + tail)
            .collect()
    };
    [
        coords(h.p0.x, h.u.x, h.v.x),
        coords(h.p0.y, h.u.y, h.v.y),
        coords(h.p0.z, h.u.z, h.v.z),
    ]
}

/// **The interval a carrier's certificate spans**: the `f64` domain
/// the schedules and the composite cut, and where its two ends are read.
/// A spline spans its own knot domain, which its pcurves are fitted on,
/// and holds its ends; any other carrier spans the outer ends of `params`
/// (its bracket's, so the span covers the edge's interval at every
/// scalar), and those are places. The edge certificate and the mint's
/// image read this one rule, so the image one certifies is the image the
/// other stores. Both certify, and the bound says so: the span is no
/// reading a dual build takes.
pub(crate) fn carrier_span<T: CertifiedBounds>(
    carrier: &Curve3<T>,
    params: (T, T),
) -> CarrierSpan<T> {
    if let Curve3::Nurbs(net) = carrier {
        let (t0, t1) = net.knot_values().domain();
        return CarrierSpan {
            domain: net.domain(),
            ends: [SpanParam::InT(t0), SpanParam::InT(t1)],
        };
    }
    let (lo, hi) = outer_ends(params);
    CarrierSpan {
        domain: (lo, hi),
        ends: [SpanParam::Place(lo), SpanParam::Place(hi)],
    }
}

/// [`carrier_span`]'s answer.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CarrierSpan<T> {
    /// The span, on the value channel.
    pub(crate) domain: (f64, f64),
    /// Where its start and its end are read.
    pub(crate) ends: [SpanParam<T>; 2],
}

impl<T: Real> CarrierSpan<T> {
    /// Station `i` of a uniform `samples`-point schedule over the span
    /// ([`crate::certify::station_between`]).
    pub(crate) fn station(&self, i: u32, samples: u32) -> SpanParam<T> {
        crate::certify::station_between(self.ends, i, samples, || {
            SpanParam::InT(crate::certify::chosen_station(self.domain, i, samples))
        })
    }
}

/// **A parameter a certificate evaluates at**, by how it is held: as a
/// value of `T`, or as the `f64` place it is (`geom-core` README, DL5.2).
/// A place never leaves as a `T`: what is evaluated there does, at a
/// scalar that carries no tangent.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SpanParam<T> {
    /// Held in `T`: the carrier's own end, or a point a schedule chose
    /// that still enters `T` as a constant
    /// ([`crate::certify::chosen_station`]'s owed marker).
    InT(T),
    /// A place.
    Place(f64),
}

impl<T: SpanLocate<Value = T>> SpanParam<T> {
    /// The carrier's point here.
    pub(crate) fn on(self, carrier: &Curve3<T>) -> Point3<T> {
        match self {
            Self::InT(t) => carrier.eval(t),
            Self::Place(t) => carrier.eval_at(t),
        }
    }

    /// The image's chart point here.
    pub(crate) fn on_image(self, image: &NurbsCurve2<T>) -> Point2<T> {
        match self {
            Self::InT(t) => image.eval(t),
            Self::Place(t) => image.eval_at(t),
        }
    }
}

/// **An edge interval's outer ends**: the lowest point of either end's
/// bracket and the highest, so `[lo, hi]` covers the interval at every
/// scalar, in either order of its ends. The one spelling of that rule:
/// [`carrier_span`]'s closed-form span, the fitted row's coverage gate
/// and the analytic rung-3 tube's piece all read it here. NaN ends
/// where either end does not certify: the span is then not known.
// sole-bounds: payload — an edge interval's outer bracket ends, returned as the f64 pair every span
// and coverage gate of the certificate reads; nothing branches on them here
pub(crate) fn outer_ends<T: Bounds>((t0, t1): (T, T)) -> (f64, f64) {
    t0.ends()
        .zip(t1.ends())
        .map_or((f64::NAN, f64::NAN), |(a, b)| {
            (a.lo().min(b.lo()), a.hi().max(b.hi()))
        })
}

/// Whether every control of a span is a certified finite enclosure.
fn span_certifies(row: &[Interval]) -> bool {
    row.iter()
        .all(|c| c.ends().is_some_and(|c| c.mag().is_finite()))
}

/// The net of a closed-form `carrier` over `breaks` (strictly
/// increasing, both domain ends included), a curved kind's spans at
/// Taylor degree `order`.
///
/// # Errors
///
/// The first span whose controls do not certify; `breaks` itself where
/// it holds fewer than two points or forms no knot vector.
fn enclosing_net<T: CertifiedBounds>(
    carrier: &Curve3<T>,
    breaks: &[f64],
    frame: Option<&Frame>,
    order: usize,
) -> Result<EnclosingNet, CarrierEnclosureRefusal> {
    let refuse = |span| CarrierEnclosureRefusal {
        kind: carrier.kind(),
        span,
    };
    let whole = (
        breaks.first().copied().unwrap_or(f64::NAN),
        breaks.last().copied().unwrap_or(f64::NAN),
    );
    let (first, last) = whole;
    if breaks.len() < 2 {
        return Err(refuse(whole));
    }
    if let Some(geom::Line { origin, dir }) = carrier.as_line() {
        // A line's controls are its points at the breaks, evaluated in
        // place and then framed: there is no expansion for a frame to
        // spare, and an origin and direction framed apart lose what an
        // interval point's channels share (measured: a widened extrude's
        // edge bounds 1.2e-9 framed apart and under 1e-9 framed after).
        let (o, d) = (lift_p(origin), lift_v(dir.get()));
        let mut knots = vec![first];
        knots.extend_from_slice(breaks);
        knots.push(last);
        let at = |t: f64| {
            // from_f64: concrete — a place on the f64 line the net is framed along, held exactly
            let p = o + d * Interval::from_f64(t);
            frame.map_or(p, |f| f.point(p))
        };
        let points: Vec<Vec3<Interval>> = breaks.iter().map(|&t| at(t)).collect();
        for (pair, ends) in breaks.windows(2).zip(points.windows(2)) {
            if !span_certifies(&[
                ends[0].x, ends[0].y, ends[0].z, ends[1].x, ends[1].y, ends[1].z,
            ]) {
                return Err(refuse((pair[0], pair[1])));
            }
        }
        let coords = vec![
            points.iter().map(|p| p.x).collect(),
            points.iter().map(|p| p.y).collect(),
            points.iter().map(|p| p.z).collect(),
        ];
        return Ok(EnclosingNet {
            knots: KnotVector::clamped(knots, 1).map_err(|_| refuse(whole))?,
            coords,
        });
    }
    let Some(h) = harmonic(carrier, frame) else {
        return Err(refuse(whole));
    };
    let mut knots = vec![first; order + 1];
    for &k in &breaks[1..breaks.len() - 1] {
        knots.extend(core::iter::repeat_n(k, order));
    }
    knots.extend(core::iter::repeat_n(last, order + 1));
    let mut coords: Vec<Vec<Interval>> = vec![Vec::new(), Vec::new(), Vec::new()];
    for pair in breaks.windows(2) {
        let span = span_bernstein(&h, pair[0], pair[1], order);
        if !span.iter().all(|row| span_certifies(row)) {
            return Err(refuse((pair[0], pair[1])));
        }
        for (channel, mut row) in coords.iter_mut().zip(span) {
            if let Some(joint) = channel.pop() {
                row[0] = joint.enclosure_hull(row[0]);
            }
            channel.extend(row);
        }
    }
    Ok(EnclosingNet {
        knots: KnotVector::clamped(knots, order).map_err(|_| refuse(whole))?,
        coords,
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use geom_core::scalar_map::Included as _;
    use geom_core::test_support::RawEnds as _;
    /// **The basis memo keys on certification** (the dual review's
    /// MINOR on its key). A spiric whose major radius does not certify
    /// (`Trv`, a domain violation upstream) with the same bracket ends as
    /// a certified twin: read cold, its basis carries the violation;
    /// read warm, on a thread that has just read the certified twin, it
    /// must be the same bits, decoration included, and never the twin's.
    /// Red under a key over the bracket's ends alone.
    #[test]
    fn the_basis_memo_never_hands_an_uncertified_datum_a_certified_basis() {
        use super::{Alpha, span_basis, span_basis_of};
        use geom_core::spline::SpanLocate as _;
        let certified = Interval::from_bounds(1.2, 1.2);
        // `√[−1, 1.44]` is `[0, 1.2]` with the domain violation kept,
        // clamped to the twin's ends.
        let uncertified = Interval::from_bounds(-1.0, 1.44).sqrt().clip_to(1.2, 1.2);
        assert!(certified.is_certified() && !uncertified.is_certified());
        assert_eq!(
            (certified.lo(), certified.hi()),
            (uncertified.lo(), uncertified.hi())
        );
        let spiric = |major| Alpha::Spiric {
            major,
            minor: Interval::from_bounds(0.225, 0.225),
            offset: Interval::from_bounds(0.05, 0.05),
        };
        let bits = |b: &super::SpanBasis| -> Vec<(u64, u64, bool)> {
            b.at_node
                .0
                .iter()
                .chain(&b.at_node.1)
                .chain(&b.over_span.0)
                .chain(&b.over_span.1)
                .map(|c| (c.lo().to_bits(), c.hi().to_bits(), c.is_certified()))
                .collect()
        };
        let (a, b) = (0.31, 0.47);
        let cold = bits(&span_basis_of(&spiric(uncertified), a, b, super::ORDER));
        assert!(
            span_basis_of(&spiric(uncertified), a, b, super::ORDER)
                .at_node
                .0
                .iter()
                .any(|c| !c.is_certified()),
            "the uncertified datum's basis carries the violation"
        );
        let _ = span_basis(&spiric(certified), a, b, super::ORDER);
        let warm = bits(&span_basis(&spiric(uncertified), a, b, super::ORDER));
        assert_eq!(
            warm, cold,
            "a warm read is the cold read, decoration included"
        );
    }

    /// **The shared basis changes no bit of the net.** Each span's
    /// coefficients through [`super::span_basis`] (memoised, shared by
    /// the coordinates) against the expansion written out per
    /// coordinate as it was before the basis existed, for a circle, an
    /// ellipse and a spiric over several spans, twice so the second read
    /// is the memo's. Red under any regrouping of the arithmetic — a
    /// factored `p₀ + u·A + v·B` encloses the same reals and moves the
    /// bits, which moves limb 2's bounds at the tolerance's edge.
    #[test]
    fn the_shared_basis_is_the_per_coordinate_expansion_bit_for_bit() {
        use super::{ORDER, Series, alpha_beta, harmonic, span_bernstein};
        use geom_core::spline::SpanLocate as _;
        fn direct(h: &super::Harmonic, a: f64, b: f64) -> Vec<Vec<(u64, u64)>> {
            let n = ORDER;
            let m = 0.5 * (a + b);
            let (ia, ib, im) = (
                Interval::from_f64(a),
                Interval::from_f64(b),
                Interval::from_f64(m),
            );
            let (am, bm) = (ia - im, ib - im);
            let h = h.over(a, b);
            let shift = match h.alpha {
                super::Alpha::Node => im,
                super::Alpha::Spiric { .. } => Interval::zero(),
            };
            let terms = ORDER + 2;
            let at_node = alpha_beta(&h.alpha, im - shift, terms);
            let over_span = alpha_beta(&h.alpha, ia.enclosure_hull(ib) - shift, terms);
            let reach = am.enclosure_hull(bm).powi(7);
            let w = ib - ia;
            let binom = geom_core::spline::pieces::binomial_rounded;
            let chan = |p0: Interval, u: Interval, v: Interval, x: &Series, y: &Series| {
                let mut out = x.clone();
                for k in 0..out.len() {
                    out[k] = u * x[k] + v * y[k];
                }
                out[0] = out[0] + p0;
                out
            };
            [
                (h.p0.x, h.u.x, h.v.x),
                (h.p0.y, h.u.y, h.v.y),
                (h.p0.z, h.u.z, h.v.z),
            ]
            .into_iter()
            .map(|(p0, u, v)| {
                let node = chan(p0, u, v, &at_node.0, &at_node.1);
                let span = chan(p0, u, v, &over_span.0, &over_span.1);
                let rest = span[n + 1] * reach;
                let mut mono = vec![Interval::zero(); n + 1];
                for (j, cj) in node.iter().take(n + 1).enumerate() {
                    for (k, mk) in mono.iter_mut().enumerate().take(j + 1) {
                        let term = Interval::from_f64(binom(j, k))
                            * am.powi(i32::try_from(j - k).unwrap())
                            * w.powi(i32::try_from(k).unwrap());
                        *mk = *mk + *cj * term;
                    }
                }
                (0..=n)
                    .map(|i| {
                        let poly = (0..=i).fold(Interval::zero(), |acc, k| {
                            acc + mono[k] * Interval::from_f64(binom(i, k))
                                / Interval::from_f64(binom(n, k))
                        });
                        let c = poly + rest;
                        (c.lo().to_bits(), c.hi().to_bits())
                    })
                    .collect()
            })
            .collect()
        }
        let carriers = [
            Curve3::circle(
                Point3::new(0.3, -1.1, 2.7),
                Vec3::new(0.0, 0.6, 0.8),
                geom_core::Size::fixture(1.7),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(
                    Point3::new(-4.0, 0.25, 1.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(0.6, 0.8, 0.0),
                ),
                geom_core::Size::fixture(3.0),
                geom_core::Size::fixture(0.7),
            )),
            Curve3::Spiric {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                ring: geom::RingTorus::fixture(1.2, 0.225, geom_core::Tol::witness()),
                offset: 0.05,
            },
        ];
        for carrier in carriers {
            let h = harmonic(&carrier.included::<geom_core::Interval>(), None).unwrap();
            for (a, b) in [(0.0, 0.19), (0.4, 0.61), (2.9, 3.1), (0.4, 0.61)] {
                let got: Vec<Vec<(u64, u64)>> = span_bernstein(&h, a, b, ORDER)
                    .iter()
                    .map(|row| {
                        row.iter()
                            .map(|c| (c.lo().to_bits(), c.hi().to_bits()))
                            .collect()
                    })
                    .collect();
                assert_eq!(got, direct(&h, a, b), "{carrier:?} over [{a}, {b}]");
            }
        }
    }

    use super::{CarrierEnclosureRefusal, carrier_net, enclosing_net};
    use geom::Curve3;
    use geom_core::exact::Expansion;
    use geom_core::interval::Interval;
    use geom_core::{Point3, Real, Vec3};

    /// The net encloses the carrier at a dense sample of every span,
    /// for each closed-form kind: the Bernstein sum at `s` is enclosed
    /// by its interval evaluation, which must contain `C(t)` at `f64`,
    /// and no wider than `width` where one is asked.
    fn encloses(carrier: &Curve3<f64>, breaks: &[f64], width: Option<f64>) -> Result<(), String> {
        let net = enclosing_net(carrier, breaks, None, super::ORDER).map_err(|e| e.to_string())?;
        let p = net.knots.degree();
        for (k, pair) in breaks.windows(2).enumerate() {
            for j in 0..=40 {
                let s = f64::from(j) / 40.0;
                let t = pair[0] + (pair[1] - pair[0]) * s;
                let c = carrier.eval(t);
                for (d, want) in [c.x, c.y, c.z].into_iter().enumerate() {
                    let ctl = &net.coords[d][k * p..=k * p + p];
                    let si = Interval::from_f64(s);
                    let one = Interval::one();
                    let binom = |i: usize| geom_core::spline::pieces::binomial_rounded(p, i);
                    let val = ctl
                        .iter()
                        .enumerate()
                        .fold(Interval::zero(), |acc, (i, b)| {
                            acc + *b
                                * Interval::from_f64(binom(i))
                                * si.powi(i32::try_from(i).unwrap_or(0))
                                * (one - si).powi(i32::try_from(p - i).unwrap_or(0))
                        });
                    // The f64 evaluation's own rounding sits inside a
                    // few ulps of the enclosure.
                    let slack = 1e-12;
                    if !(val.lo() - slack <= want && want <= val.hi() + slack) {
                        return Err(format!(
                            "span {k} s={s} channel {d}: {want} outside [{}, {}]",
                            val.lo(),
                            val.hi()
                        ));
                    }
                    if width.is_some_and(|w| val.hi() - val.lo() > w) {
                        return Err(format!(
                            "span {k} channel {d}: width {}",
                            val.hi() - val.lo()
                        ));
                    }
                }
            }
        }
        Ok(())
    }

    fn grid(a: f64, b: f64, n: u32) -> Vec<f64> {
        (0..=n)
            .map(|i| a + (b - a) * f64::from(i) / f64::from(n))
            .collect()
    }

    #[test]
    fn every_closed_form_kind_is_enclosed_span_by_span() {
        let axis = Vec3::new(0.0, 0.0, 1.0);
        let u_ref = Vec3::new(1.0, 0.0, 0.0);
        let center = Point3::new(0.3, -0.2, 0.5);
        let kinds = [
            (
                "line",
                Curve3::line(
                    center,
                    geom_core::UnitVec3::along(Vec3::new(0.2, 0.7, -0.1)),
                ),
            ),
            (
                "circle",
                Curve3::circle(center, axis, geom_core::Size::fixture(0.8), u_ref),
            ),
            (
                "ellipse",
                Curve3::Ellipse(geom::Ellipse::new(
                    geom::Frame::new(center, axis, u_ref),
                    geom_core::Size::fixture(1.2),
                    geom_core::Size::fixture(0.4),
                )),
            ),
            (
                "spiric",
                Curve3::Spiric {
                    frame: geom::Frame::new(center, axis, u_ref),
                    ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
                    offset: 0.7,
                },
            ),
        ];
        for (name, carrier) in kinds {
            assert_eq!(
                encloses(&carrier, &grid(-0.4, 2.9, 32), Some(1e-9)),
                Ok(()),
                "the {name} carrier's net encloses it tightly on fine spans"
            );
            // Spans two radians wide, where the polynomial alone misses
            // the carrier by far more than the slack: the remainder
            // carries the enclosure.
            assert_eq!(
                encloses(&carrier, &grid(-0.4, 3.6, 2), None),
                Ok(()),
                "the {name} carrier's net encloses it on coarse spans"
            );
        }
    }

    /// **A spiric's coefficient over a window holds the derivative's at
    /// the window's points**, and at a point is that derivative: its second
    /// derivative's fourth difference, over a turn of an oval well clear of
    /// its pinch and one near it, on a frame off the axes.
    #[test]
    fn a_spirics_sixth_coefficient_is_its_seconds_fourth_difference() {
        use geom_core::Bounds as _;
        let frame = geom::Frame::new(
            Point3::new(1.0, 2.0, 3.0),
            Vec3::new(0.6, 0.0, 0.8),
            Vec3::new(0.0, 1.0, 0.0),
        );
        for offset in [0.5, -1.5] {
            let carrier = Curve3::Spiric {
                frame,
                ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
                offset,
            };
            for step in 0..24 {
                let t = f64::from(step) * core::f64::consts::TAU / 24.0;
                let h = 0.01;
                let ends = |lo: f64, hi: f64| {
                    let c = super::spiric_taylor_over(&carrier, Interval::from_bounds(lo, hi), 6)
                        .unwrap();
                    [c.x, c.y, c.z].map(|c| {
                        let c = c.ends().unwrap();
                        (c.lo() * 720.0, c.hi() * 720.0)
                    })
                };
                let at = |k: f64| carrier.deriv2(t + k * h);
                let differenced = (at(2.0) - at(1.0) * 4.0 + at(0.0) * 6.0 - at(-1.0) * 4.0
                    + at(-2.0))
                    * h.powi(-4);
                let point = ends(t, t);
                let closed = Vec3::new(point[0].0, point[1].0, point[2].0);
                let gap = (closed - differenced).norm();
                assert!(
                    gap <= 0.02 * (1.0 + closed.norm()),
                    "d = {offset}, v = {t}: {closed:?} against {differenced:?}"
                );
                for inside in [-h, 0.0, h] {
                    for (over, at) in ends(t - h, t + h)
                        .into_iter()
                        .zip(ends(t + inside, t + inside))
                    {
                        assert!(over.0 <= at.0 && at.1 <= over.1, "d = {offset}, v = {t}");
                    }
                }
            }
        }
    }

    /// **A span's net alone encloses its span**
    /// ([`super::framed_span_net`], the factored expansion): for a
    /// circle, an ellipse and a spiric, at degree 6 and 12, over a short
    /// span, a quarter turn and a half turn, written in a turned frame
    /// off the origin, the net's Bernstein sum at a dense sample of the
    /// span holds the carrier's point written in that frame. Red under a
    /// remainder left off a coordinate, or one scaled by the wrong axis.
    #[test]
    fn a_span_net_alone_encloses_its_span_at_every_degree() {
        let (axis, u_ref) = (Vec3::new(0.0, 0.6, 0.8), Vec3::new(1.0, 0.0, 0.0));
        let center = Point3::new(0.3, -0.2, 0.5);
        let kinds = [
            Curve3::circle(center, axis, geom_core::Size::fixture(0.8), u_ref),
            Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(center, axis, u_ref),
                geom_core::Size::fixture(1.2),
                geom_core::Size::fixture(0.4),
            )),
            Curve3::Spiric {
                frame: geom::Frame::new(center, axis, u_ref),
                ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
                offset: 0.7,
            },
        ];
        let (o, e) = (
            Point3::new(-1.5, 2.0, 0.25),
            [
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(0.6, 0.8, 0.0),
                Vec3::new(-0.8, 0.6, 0.0),
            ],
        );
        let frame = super::Frame::of(o, e);
        for carrier in &kinds {
            for order in [6, 12] {
                for (a, b) in [
                    (0.3, 0.35),
                    (0.0, core::f64::consts::FRAC_PI_2),
                    (-1.0, 2.14),
                ] {
                    let net = super::framed_span_net(carrier, (a, b), &frame, order).unwrap();
                    let (_, _, coords) = net.operand();
                    for j in 0..=40 {
                        let s = f64::from(j) / 40.0;
                        let p = carrier.eval(a + (b - a) * s) - o;
                        let si = Interval::from_f64(s);
                        let one = Interval::one();
                        for (d, ctl) in coords.iter().enumerate() {
                            let want = p.dot(e[d]);
                            let val =
                                ctl.iter()
                                    .enumerate()
                                    .fold(Interval::zero(), |acc, (i, c)| {
                                        acc + *c
                                            * Interval::from_f64(
                                                geom_core::spline::pieces::binomial_rounded(
                                                    order, i,
                                                ),
                                            )
                                            * si.powi(i32::try_from(i).unwrap())
                                            * (one - si).powi(i32::try_from(order - i).unwrap())
                                    });
                            // `want` is the carrier evaluated in `f64`:
                            // a few ulps of its size, far below the
                            // remainder of a degree-6 span of 0.05 (about
                            // 1e-13), which this slack leaves visible.
                            let slack = 8.0 * f64::EPSILON * (1.0 + want.abs());
                            assert!(
                                val.lo() - slack <= want && want <= val.hi() + slack,
                                "{carrier:?} degree {order} over [{a}, {b}] at s = {s}, \
                                 channel {d}: {want} outside [{}, {}]",
                                val.lo(),
                                val.hi()
                            );
                        }
                    }
                }
            }
        }
    }

    /// **A wide carrier's net holds every carrier its brackets hold**
    /// (PR 9104's review): a circle at `Interval` whose radius is a
    /// bracket 0.2 wide. Its net ([`super::carrier_net`], through the
    /// conic's bracket read) holds, inside the hull of its controls, the
    /// points of the circles at both ends of the radius. Red under a
    /// bracket read that answers each bracket's middle: the net is then
    /// the middle circle's alone, and the wider circle's points leave it.
    #[test]
    fn a_wide_carriers_net_holds_every_carrier_its_brackets_hold() {
        let stated = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(0.75),
            Vec3::new(1.0, 0.0, 0.0),
        );
        // Every number its point, the radius its bracket.
        let wide: Curve3<Interval> = stated.fixture_at(geom_core::lift::Stated(|x: f64| {
            if x == 0.75 {
                Interval::from_bounds(0.65, 0.85)
            } else {
                Interval::from_f64(x)
            }
        }));
        let net = super::carrier_net(&wide, (0.0, 1.0), &[]).unwrap();
        let (_, _, coords) = net.operand();
        let hull: Vec<(f64, f64)> = coords
            .iter()
            .map(|c| {
                c.iter()
                    .fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), x| {
                        (lo.min(x.lo()), hi.max(x.hi()))
                    })
            })
            .collect();
        for radius in [0.65, 0.85] {
            for j in 0..=20 {
                let t = f64::from(j) / 20.0;
                let p = [radius * t.cos(), radius * t.sin(), 0.0];
                for (d, (lo, hi)) in hull.iter().enumerate() {
                    let slack = 8.0 * f64::EPSILON;
                    assert!(
                        lo - slack <= p[d] && p[d] <= hi + slack,
                        "radius {radius} at t = {t}, channel {d}: {} outside [{lo}, {hi}]",
                        p[d]
                    );
                }
            }
        }
    }

    /// On uneven spans the joint control must hold both neighbours' end:
    /// a two-radian span's end control is wide by its remainder, a
    /// thousandth-wide span's start is tight, and either one alone
    /// misses the other span's carrier near the break. The hull holds
    /// both, in either order of widths: a joint that keeps only the
    /// wider span's end, or only the narrower one's, leaves a circle
    /// point outside the net.
    #[test]
    fn r2_uneven_spans_need_the_joint_hull() {
        let circle = Curve3::circle(
            Point3::new(0.3, -0.2, 0.5),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(0.8),
            Vec3::new(1.0, 0.0, 0.0),
        );
        for breaks in [
            &[-0.4, 1.6, 1.601][..],
            &[-0.4, -0.399, 1.6],
            &[-0.4, 0.0, 2.0, 2.0001, 4.0],
        ] {
            assert_eq!(
                encloses(&circle, breaks, None),
                Ok(()),
                "the circle's net encloses it across the joint of {breaks:?}"
            );
        }
    }

    /// A spiric whose square root's argument reaches zero (offset equal
    /// to the inner radius, so `(R − r)² − d² = 0` at `t = π`) has no
    /// certified net over the span that holds the zero, and the door
    /// names that span and the kind; the same carrier certifies over a
    /// domain clear of it.
    #[test]
    fn the_door_names_the_kind_and_span_it_cannot_enclose() {
        let carrier = Curve3::Spiric {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            offset: 1.5,
        };
        assert_eq!(
            carrier_net(&carrier, (2.9, 3.3), &[3.0, 3.1, 3.2]).err(),
            Some(CarrierEnclosureRefusal {
                kind: geom::CurveKind::Spiric,
                span: (3.1, 3.2),
            }),
            "the span holding t = π is named, not the domain"
        );
        assert!(
            carrier_net(&carrier, (2.0, 3.0), &[2.5]).is_ok(),
            "the spiric certifies clear of its root's zero"
        );
    }

    /// The door's per-kind nets: a spline is its own net, the breaks
    /// left for the composite to insert; a line its exact degree-1 net
    /// over the breaks inside the domain and the domain's ends; a circle
    /// its degree-`ORDER` enclosure on the same breaks.
    #[test]
    fn the_door_reads_each_kind_as_its_own_net() {
        let spline = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(0.0, 0.0, 0.0),
                Point3::new(1.0, 2.0, 0.0),
                Point3::new(3.0, 0.0, 1.0),
            ],
            vec![1.0, 0.5, 1.0],
        )
        .unwrap();
        let net = carrier_net(
            &Curve3::Nurbs(std::sync::Arc::new(spline.clone())),
            (5.0, 6.0),
            &[0.25, 0.5],
        )
        .unwrap();
        let (knots, weights, coords) = net.operand();
        assert_eq!(
            knots,
            spline.knots_f64_interim(),
            "a spline's knots are its own"
        );
        let ends =
            |w: &[Interval]| -> Vec<(f64, f64)> { w.iter().map(|i| (i.lo(), i.hi())).collect() };
        assert_eq!(
            ends(weights),
            ends(&spline.certified_weights()),
            "and its weights"
        );
        let bits = |c: &[Vec<Interval>]| -> Vec<(f64, f64)> {
            c.iter().flatten().map(|i| (i.lo(), i.hi())).collect()
        };
        assert_eq!(
            bits(coords),
            bits(&spline.certified_coords()),
            "and its controls"
        );
        assert_eq!(net.cuts(), &[0.25, 0.5], "its breaks ride as cuts");

        let line = Curve3::line(
            Point3::new(0.0, 1.0, 0.0),
            geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        );
        let net = carrier_net(&line, (0.0, 2.0), &[1.0, 3.0, 1.0]).unwrap();
        let (knots, _, coords) = net.operand();
        assert_eq!(knots.degree(), 1, "a line is degree 1");
        assert_eq!(
            knots.knots(),
            &[0.0, 0.0, 1.0, 2.0, 2.0],
            "on the breaks inside the domain and its ends, once each"
        );
        assert_eq!(
            bits(&coords[..1]),
            vec![(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)],
            "its controls are its points at the breaks"
        );
        assert!(net.cuts().is_empty(), "a closed form owes no cuts");

        let circle = Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let net = carrier_net(&circle, (0.0, 1.0), &[0.5]).unwrap();
        assert_eq!(net.operand().0.degree(), super::ORDER, "a circle at ORDER");
        assert_eq!(net.operand().0.control_count(), 2 * super::ORDER + 1);
    }

    /// The sign of an expansion's exact value: its last component's.
    fn sign(x: &Expansion) -> f64 {
        x.components().last().map_or(0.0, |c| c.signum())
    }

    /// `(p − o)·e`, exactly.
    fn exact_framed(p: Point3<f64>, o: Point3<f64>, e: Vec3<f64>) -> Expansion {
        Expansion::difference_dot([p.x, p.y, p.z], [o.x, o.y, o.z], [e.x, e.y, e.z])
    }

    /// **A spline framed at an operand is enclosed.** Its controls sit
    /// near 1 km and the frame's axis is skew, so `(p − o)·e` rounds in
    /// `f64`: a net framed at `f64` and lifted as points (what the
    /// spline path did before the one reader) misses the exact framed
    /// control, which this row first shows by computing that value
    /// exactly and finding it off the `f64` rounding. The framed net's
    /// controls enclose it on every channel.
    #[test]
    fn a_spline_framed_at_an_operand_encloses_its_exact_framed_controls() {
        let control = vec![
            Point3::new(1000.1, -999.7, 1000.3),
            Point3::new(1000.9, -999.2, 1001.7),
            Point3::new(1001.3, -998.6, 1000.9),
        ];
        let spline = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            control.clone(),
            vec![1.0, 0.5, 1.0],
        )
        .unwrap();
        let o = Point3::new(999.0, -1000.0, 999.5);
        let axes = [
            Vec3::new(1.0, 2.0, 3.0).normalize(),
            Vec3::new(-2.0, 1.0, 0.0).normalize(),
            Vec3::new(3.0, 6.0, -5.0).normalize(),
        ];
        let frame = super::Frame::of(o, axes);
        let net = super::framed_carrier_net(
            &Curve3::Nurbs(std::sync::Arc::new(spline)),
            (0.0, 1.0),
            &[],
            &frame,
        )
        .unwrap();
        let (_, _, coords) = net.operand();
        let mut rounded_off = 0;
        for (i, p) in control.iter().enumerate() {
            for (c, e) in axes.iter().enumerate() {
                let exact = exact_framed(*p, o, *e);
                let d = *p - o;
                let rounded = d.x * e.x + d.y * e.y + d.z * e.z;
                let mut off = exact.clone();
                off.add(-rounded);
                if sign(&off) != 0.0 {
                    rounded_off += 1;
                }
                let enclosure = coords[c][i];
                let (mut below, mut above) = (exact.clone(), exact.clone());
                below.add(-enclosure.lo());
                above.add(-enclosure.hi());
                assert!(
                    sign(&below) >= 0.0 && sign(&above) <= 0.0,
                    "control {i}, channel {c}: [{}, {}] misses the exact framed value",
                    enclosure.lo(),
                    enclosure.hi()
                );
            }
        }
        assert!(
            rounded_off > 0,
            "the f64 framing rounds somewhere, so a point lift misses"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod stored_curve_rows {
    //! A conic's net against the exact curve its stored numbers state,
    //! read in exact dyadics ([`crate::exact_dyadic`]).

    use crate::exact_dyadic::{Dy, of, sin_cos};
    use geom_core::exact::cross;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Point3, Real, Vec3};
    use test_utils::fuzz;

    fn d3(v: Vec3<f64>) -> [Dy; 3] {
        [of(v.x), of(v.y), of(v.z)]
    }

    fn unit(s: &mut fuzz::Rng) -> Vec3<f64> {
        loop {
            let v = Vec3::new(s.range(-1.0, 1.0), s.range(-1.0, 1.0), s.range(-1.0, 1.0));
            if (0.2..1.0).contains(&v.norm()) {
                return v.normalize();
            }
        }
    }

    /// **A conic's net encloses the curve its stored numbers state**: a
    /// circle, an ellipse held at its centre and one held on its arc at
    /// its vertex, of semi-axes `1` to `1e8` stored up to `1e3` off the
    /// origin, each over four spans of half-width `1e-6` to `1` about a
    /// parameter (the vertex, held on its arc), in the world and in a
    /// turned frame beside the arc ([`super::carrier_net`],
    /// [`super::framed_carrier_net`]). At 17 parameters a span, each
    /// coordinate's Bernstein form at the scalar's parameter encloses the
    /// exact point `S + U·κ(t) + V·σ(t)` of the stored numbers. Red where
    /// an arc-held conic's net is expanded about its derived centre, whose
    /// rounding at the semi-axes' scale its enclosure does not carry.
    #[test]
    fn a_conics_net_encloses_the_curve_its_stored_numbers_state() {
        let mut s = fuzz::start("carrier_net::stored_curve_rows::encloses");
        let fi = Interval::from_f64;
        let mut misses = Vec::new();
        for held in ["circle", "centre", "arc"] {
            for a in [1.0, 1e3, 1e6, 1e8] {
                for w in [1e-6, 1e-2, 1.0] {
                    for _ in 0..6 {
                        let far = 1e3;
                        let at =
                            Point3::new(s.range(-far, far), s.range(-far, far), s.range(-far, far));
                        let (normal, toward) = (unit(&mut s), unit(&mut s));
                        let b = if held == "circle" {
                            a
                        } else {
                            a * s.range(0.1, 1.0)
                        };
                        let size = geom_core::Size::fixture;
                        let (curve, frame) = match held {
                            "circle" => {
                                let c = geom::Circle::new(
                                    geom::Frame::new(at, normal, toward),
                                    size(a),
                                );
                                (geom::Curve3::Circle(c), c.frame())
                            }
                            "centre" => {
                                let e = geom::Ellipse::new(
                                    geom::Frame::new(at, normal, toward),
                                    size(a),
                                    size(b),
                                );
                                (geom::Curve3::Ellipse(e), e.frame())
                            }
                            _ => {
                                let e =
                                    geom::Ellipse::anchored(at, normal, toward, size(a), size(b));
                                (geom::Curve3::Ellipse(e), e.frame())
                            }
                        };
                        // The stored axes, `v_ref = axis × u_ref` formed
                        // exactly. The frame means their polar factor `R`,
                        // which stands within `(axis, seam)` of them
                        // (`polar_distance`, read exactly): the curve it means is
                        // within `a·|κ|·seam + b·|σ|·(axis + seam)` of this one.
                        // That bound is first-order; twice it
                        // holds the second-order rest and the allowance's own `f64`
                        // reading, and the row also passes at once it.
                        let u = d3(frame.u_ref());
                        let v = cross(&d3(frame.axis()), &u);
                        let (axis_off, seam_off) =
                            geom_core::test_support::polar_distance(&frame.motion());
                        let skew = |t: f64| {
                            let (sn, cs) = t.sin_cos();
                            let ph = if held == "arc" { 1.0 } else { 0.0 };
                            2.0 * (a * (cs - ph).abs() * seam_off
                                + b * sn.abs() * (axis_off + seam_off))
                        };
                        let phase = if held == "arc" { 1.0 } else { 0.0 };
                        let stored = d3(at - Point3::origin());
                        let truth = |t: f64| -> [Dy; 3] {
                            let (sn, cs) = sin_cos(t);
                            let k = cs.minus(&of(phase));
                            core::array::from_fn(|i| {
                                stored[i]
                                    .plus(&u[i].times(&of(a)).times(&k))
                                    .plus(&v[i].times(&of(b)).times(&sn))
                            })
                        };
                        let mid = if held == "arc" {
                            0.0
                        } else {
                            s.range(0.0, 5.0)
                        };
                        let breaks: Vec<f64> = (0..=4)
                            .map(|i| mid - w + 2.0 * w * f64::from(i) / 4.0)
                            .collect();
                        let o = curve.eval(mid) + unit(&mut s) * s.range(0.0, 2.0);
                        let e0 = unit(&mut s);
                        let e1 = {
                            let x = unit(&mut s);
                            (x - e0 * x.dot(e0)).normalize()
                        };
                        let axes = [e0, e1, e0.cross(e1).normalize()];
                        let framed_in = super::Frame::of(o, axes);
                        let (od, axes) = (d3(o - Point3::origin()), axes.map(d3));
                        for framed in [false, true] {
                            let domain = (breaks[0], breaks[4]);
                            let net = if framed {
                                super::framed_carrier_net(&curve, domain, &breaks, &framed_in)
                            } else {
                                super::carrier_net(&curve, domain, &breaks)
                            };
                            let Ok(net) = net else {
                                panic!("{held} a {a:e} w {w:e}: the net refused")
                            };
                            let (knots, _, coords) = net.operand();
                            let p = knots.degree();
                            for (k, pair) in breaks.windows(2).enumerate() {
                                for j in 0..=16 {
                                    let t = (pair[0] + (pair[1] - pair[0]) * f64::from(j) / 16.0)
                                        .clamp(pair[0], pair[1]);
                                    let c = truth(t);
                                    let si = (fi(t) - fi(pair[0])) / (fi(pair[1]) - fi(pair[0]));
                                    for d in 0..3 {
                                        let want = if framed {
                                            (0..3).fold(Dy::zero(), |acc, i| {
                                                acc.plus(&c[i].minus(&od[i]).times(&axes[d][i]))
                                            })
                                        } else {
                                            c[d].clone()
                                        };
                                        let control = &coords[d][k * p..=k * p + p];
                                        let value = control.iter().enumerate().fold(
                                            Interval::zero(),
                                            |acc, (i, bz)| {
                                                acc + *bz
                                                    * fi(
                                                        geom_core::spline::pieces::binomial_rounded(
                                                            p, i,
                                                        ),
                                                    )
                                                    * si.powi(i32::try_from(i).unwrap())
                                                    * (Interval::one() - si)
                                                        .powi(i32::try_from(p - i).unwrap())
                                            },
                                        );
                                        let slack = skew(t);
                                        let held_in = value.is_certified()
                                            && of(value.lo()).minus(&of(slack)).le(&want)
                                            && want.le(&of(value.hi()).plus(&of(slack)));
                                        if !held_in {
                                            misses.push(format!(
                                                "{held} a {a:e} w {w:e} framed {framed} span {k} t {t} channel {d}: [{:e}, {:e}] against {:e}",
                                                value.lo(),
                                                value.hi(),
                                                want.bounds().0
                                            ));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert!(
            misses.is_empty(),
            "{} readings miss the stored curve, first {:?}",
            misses.len(),
            misses.iter().take(6).collect::<Vec<_>>()
        );
    }
}
