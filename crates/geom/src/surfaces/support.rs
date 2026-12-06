//! **A carrier's support along a direction**: an enclosure of
//! `⟨S(u, v), n⟩` over a parameter rectangle, read in the carrier's own
//! frame ([`Surface::support_along`]).

use geom_core::spline::SpanLocate as _;
use geom_core::{Bounds as _, Interval, Point3, Real as _, Vec3};

use super::Surface;

impl Surface<Interval> {
    /// **An enclosure of `⟨S(u, v), n⟩` over every `(u, v)` of the
    /// rectangle `u × v` and every `n` of the box `n`**, or `None` on a
    /// spline chart, whose reading is its restricted net.
    ///
    /// Each frame leg is dotted with `n` before any function of the
    /// parameters multiplies it, so the enclosure is read off four
    /// scalars a rigid motion of the carrier and `n` together leaves
    /// alone (`A = ⟨origin, n⟩`, moved by the motion's translation
    /// only, and `a`, `b`, `c` along the axis, `u_ref` and `v_ref`),
    /// and a mirror reverses one parameter, which the rectangle's
    /// image reverses with it. On every analytic carrier the scalar is
    /// `A + b·u + c·v` (the plane) or
    /// `A + a·h(v) + ρ(v)·g(u)` with `g(u) = b·cos u + c·sin u` (the
    /// revolved kinds, `h`, `ρ` the meridian's height and radius), and
    /// its range is enclosed directly rather than through a form about
    /// a centre:
    ///
    /// - `g` over `u` is [`sinusoid`]'s, which holds its range to
    ///   rounding at every width.
    /// - The plane, the cylinder (`A + a·v + r·g`) and the cone
    ///   (`A + v·(a·cos α + g·sin α)`) name each parameter once, so
    ///   their interval forms enclose exactly the range over the box
    ///   `u × v × g(u)` (inclusion isotonicity), which holds every
    ///   point of the cell; the apex (`v = 0` inside `v`) is an
    ///   ordinary product.
    /// - The sphere, `A + r·(g·cos v + a·sin v)`, and the torus and
    ///   spindle sheet, `A + R·g + r·(g·cos v + a·sin v)`, name `v`
    ///   twice. At each `v` the scalar is affine in `g`, so for `g(u)`
    ///   in `[g₀, g₁]` it lies between its values at `g₀` and `g₁`,
    ///   whatever the sign of `g`'s coefficient (`r·cos v`, or
    ///   `R + r·cos v`) at that `v`: a coefficient that changes sign
    ///   across the cell, as at a sphere's pole or across a spindle
    ///   sheet's apex, or vanishes there, only swaps which end is the
    ///   larger. Its range over the cell is held by the hull of the two
    ///   ranges over `v` with `g` fixed at an end, each again a
    ///   [`sinusoid`].
    ///
    /// `n` an interval box rather than a point costs nothing in the
    /// argument: every step is an interval operation, isotone in its
    /// operands, so the enclosure holds `⟨S(u, v), n⟩` for every `n` of
    /// the box. It widens by about `|S|·w(n)`.
    pub fn support_along(&self, u: Interval, v: Interval, n: Vec3<Interval>) -> Option<Interval> {
        let dot = |w: Vec3<Interval>| w.x * n.x + w.y * n.y + w.z * n.z;
        let at = |p: Point3<Interval>| p.x * n.x + p.y * n.y + p.z * n.z;
        let frame = match self {
            Surface::Plane { frame } => {
                return Some(at(frame.origin()) + u * dot(frame.u_ref()) + v * dot(frame.v_ref()));
            }
            Surface::Cylinder { frame, .. }
            | Surface::Cone { frame, .. }
            | Surface::Sphere { frame, .. }
            | Surface::Torus { frame, .. }
            | Surface::Spindle { frame, .. } => frame,
            Surface::Nurbs(_) | Surface::Approx(_) => return None,
        };
        let (origin, a) = (at(frame.origin()), dot(frame.axis()));
        let g = sinusoid(dot(frame.u_ref()), dot(frame.v_ref()), u);
        // The meridian over `v` with `g` fixed at each end of its range,
        // hulled: `R·g + r·(g·cos v + a·sin v)`.
        let tube = |major: Interval, minor: Interval| {
            let end = |g: f64| {
                let g = Interval::from_f64(g);
                major * g + minor * sinusoid(g, a, v)
            };
            end(g.lo()).enclosure_hull(end(g.hi()))
        };
        Some(
            origin
                + match *self {
                    Surface::Cylinder { radius, .. } => a * v + g * radius.get(),
                    Surface::Cone { half_angle, .. } => {
                        let (sin, cos) = half_angle.sin_cos();
                        v * (a * cos + g * sin)
                    }
                    Surface::Sphere { radius, .. } => tube(Interval::zero(), radius.get()),
                    Surface::Torus { ring, .. } => tube(ring.major_radius(), ring.minor_radius()),
                    Surface::Spindle { sheet, .. } => {
                        tube(sheet.major_radius(), sheet.minor_radius())
                    }
                    Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_) => {
                        unreachable!("answered above")
                    }
                },
        )
    }
}

/// **The range of `p·cos x + q·sin x` over `x`**, to rounding at every
/// width of `x`, for every `p`, `q` of their enclosures.
///
/// With `φ` any real, `x = φ + t` gives the identity
/// `p·cos x + q·sin x = (p·cos φ + q·sin φ)·cos t + (q·cos φ − p·sin φ)·sin t`.
/// `φ` only chooses: the identity is exact at every `φ`, so it is not
/// certified, and it is held as one point, whose `cos` and `sin` are
/// each an enclosure of that one point's. Taken at the phase of
/// `(p, q)`'s midpoints, the second coefficient is rounding, so `t`
/// named twice costs only that. `cos` and `sin` of the interval
/// `x − φ` are the backend's enclosures of each function's RANGE over
/// it, interior extrema included: at a width past a quarter turn either
/// may hold an extremum strictly inside, past a half turn one of them
/// does, and past a full turn both are `[−1, 1]`. Every other step is
/// an interval operation, isotone in its operands.
fn sinusoid(p: Interval, q: Interval, x: Interval) -> Interval {
    let mid = |i: Interval| f64::midpoint(i.lo(), i.hi());
    let phase = Interval::from_f64(geom_core::Real::atan2(mid(q), mid(p)));
    let (sin, cos) = phase.sin_cos();
    let (st, ct) = (x - phase).sin_cos();
    (p * cos + q * sin) * ct + (q * cos - p * sin) * st
}

#[cfg(test)]
mod rows {
    #![allow(
        clippy::panic,
        clippy::expect_used,
        reason = "test rows fail by panicking"
    )]

    use core::f64::consts::{FRAC_PI_2, PI, TAU};

    use geom_core::lift::Embed;
    use geom_core::{Bounds as _, Interval, Point3, Real as _, Tol, Vec3};

    use crate::{Frame, HalfAngle, Radius, RingTorus, SpindleSheet, Surface};

    type P = [f64; 3];

    fn dot(a: P, b: P) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    /// **A carrier of each analytic kind on one frame**, by name.
    fn carriers(origin: P, axis: P, u_ref: P) -> Vec<(&'static str, Surface<f64>)> {
        let v = |p: P| Vec3::new(p[0], p[1], p[2]);
        let frame = Frame::new(
            Point3::new(origin[0], origin[1], origin[2]),
            v(axis),
            v(u_ref),
        );
        let tol = Tol::witness();
        vec![
            ("plane", Surface::Plane { frame }),
            (
                "cylinder",
                Surface::Cylinder {
                    frame,
                    radius: Radius::fixture(0.7, tol),
                },
            ),
            (
                "cone",
                Surface::Cone {
                    frame,
                    half_angle: HalfAngle::fixture(0.5),
                },
            ),
            (
                "sphere",
                Surface::Sphere {
                    frame,
                    radius: Radius::fixture(0.9, tol),
                },
            ),
            (
                "torus",
                Surface::Torus {
                    frame,
                    ring: RingTorus::fixture(1.6, 0.8, tol),
                },
            ),
            (
                "spindle",
                Surface::Spindle {
                    frame,
                    sheet: SpindleSheet::fixture(0.5, 0.8, tol),
                },
            ),
        ]
    }

    fn span((lo, hi): (f64, f64)) -> Interval {
        Interval::from_bounds(lo, hi)
    }

    fn point(n: P) -> Vec3<Interval> {
        Vec3::new(n[0], n[1], n[2]).map(Interval::from_f64)
    }

    /// `⟨S(u, v), n⟩` at a point, enclosed.
    fn at(s: &Surface<Interval>, u: f64, v: f64, n: Vec3<Interval>) -> Interval {
        let p = s.point_eval(u, v);
        p.x * n.x + p.y * n.y + p.z * n.z
    }

    /// The unit normal at a cell's centre, as a point direction; `None`
    /// at a chart's singular point.
    fn centre_normal(s: &Surface<Interval>, (u, v): ((f64, f64), (f64, f64))) -> Option<P> {
        let n = s.point_normal(f64::midpoint(u.0, u.1), f64::midpoint(v.0, v.1));
        let mid = |i: Interval| f64::midpoint(i.lo(), i.hi());
        let n = [mid(n.x), mid(n.y), mid(n.z)];
        n.iter().all(|x| x.is_finite()).then_some(n)
    }

    /// 0.7 rad about `(1, 2, 3)`.
    fn turn(w: P) -> P {
        let k = {
            let l = 14f64.sqrt();
            [1.0 / l, 2.0 / l, 3.0 / l]
        };
        let (sin, cos) = 0.7f64.sin_cos();
        let d = dot(k, w);
        let cross = [
            k[1] * w[2] - k[2] * w[1],
            k[2] * w[0] - k[0] * w[2],
            k[0] * w[1] - k[1] * w[0],
        ];
        core::array::from_fn(|i| w[i] * cos + cross[i] * sin + k[i] * d * (1.0 - cos))
    }

    /// The reflection across the plane through the origin with normal
    /// `(2, −1, 0.5)`.
    fn mirror(w: P) -> P {
        let k = {
            let l = 5.25f64.sqrt();
            [2.0 / l, -1.0 / l, 0.5 / l]
        };
        let d = 2.0 * dot(k, w);
        core::array::from_fn(|i| w[i] - d * k[i])
    }

    /// **A cell's support along a direction is the same enclosure, to
    /// rounding, in every rigid pose.** Each analytic carrier on the
    /// world's axes, a cell of it and three directions (its centre
    /// normal and two others), against the same carrier and directions
    /// turned 0.7 rad about `(1, 2, 3)` and moved by `t`, and mirrored
    /// across a generic plane and moved by `t` (its image chart reverses
    /// `u` on a revolved kind and `v` on a plane, so the image cell is
    /// reversed with it): each posed support less `⟨t, n'⟩` agrees with
    /// the one as built at both ends within `1e-13`. Red if a partial is
    /// enclosed in world coordinates before it meets the direction: the
    /// posed cell's terms no longer cancel, and the support widens by
    /// about `r·Δu²`.
    #[test]
    fn a_cells_support_along_a_direction_is_the_same_in_every_pose() {
        const ROUNDING: f64 = 1e-13;
        let o: P = [0.3, -0.2, 0.1];
        let t: P = [0.4, 0.25, -0.6];
        let cell = |what: &str| match what {
            "plane" => ((0.2, 0.5), (-0.3, 0.1)),
            "cylinder" | "cone" => ((0.3, 0.45), (0.8, 1.1)),
            _ => ((0.3, 0.45), (0.2, 0.35)),
        };
        type Map = fn(P) -> P;
        let poses: [(&str, Map, bool); 2] = [("turned", turn, false), ("mirrored", mirror, true)];
        let as_built = carriers(o, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        for (pose, linear, reflects) in poses {
            let moved = |p: P| -> P { core::array::from_fn(|i| linear(p)[i] + t[i]) };
            let posed = carriers(moved(o), linear([0.0, 0.0, 1.0]), linear([1.0, 0.0, 0.0]));
            for ((what, s), (_, s_posed)) in as_built.iter().zip(&posed) {
                let (s, s_posed) = (s.map_scalar(Embed), s_posed.map_scalar(Embed));
                let (u, v) = cell(what);
                let image = match (reflects, *what) {
                    (false, _) => (u, v),
                    (true, "plane") => (u, (-v.1, -v.0)),
                    (true, _) => ((-u.1, -u.0), v),
                };
                let normal = centre_normal(&s, (u, v)).expect("a regular cell");
                for n in [normal, [1.0, 0.3, -0.2], [-0.4, 1.0, 0.7]] {
                    let n_posed = linear(n);
                    let built = s
                        .support_along(span(u), span(v), point(n))
                        .expect("analytic");
                    let moved = s_posed
                        .support_along(span(image.0), span(image.1), point(n_posed))
                        .expect("analytic");
                    let shift = dot(t, n_posed);
                    let (lo, hi) = (moved.lo() - shift, moved.hi() - shift);
                    assert!(
                        (lo - built.lo()).abs() <= ROUNDING && (hi - built.hi()).abs() <= ROUNDING,
                        "{what} {pose} along {n:?}: as built {built:?}, posed less ⟨t, n'⟩ \
                         [{lo:e}, {hi:e}], apart by {:e} and {:e}",
                        lo - built.lo(),
                        hi - built.hi()
                    );
                }
            }
        }
    }

    /// **A cell's support holds the cell's points and is within a few
    /// per cent of their true range, at every width.** Each analytic
    /// carrier, posed generically, over cells from a full turn down to
    /// `1e-6` wide, the sphere's cells at and across its pole, the
    /// cone's at and across its apex and the spindle sheet's across its
    /// apex (where the coefficient of `g` changes sign), along the cell's centre normal (where there
    /// is one) and two other directions: every point of a 17 × 17 grid
    /// of the cell meets the support, and the support is no wider than
    /// `1.05` times the grid's range plus `1e-13` (the grid's range is
    /// at most the true range, so this bounds the support against the
    /// true one). Along a direction box `1e-3` wide about a third
    /// direction, every other grid point at each of the box's corners meets
    /// it. Red if the support is wrong (a frame leg's sign, the origin's
    /// term, the box collapsed to its midpoint) and red if it DEGRADES:
    /// a form about the cell's centre reads a full turn's cell many
    /// times its range, and a world-coordinate one a small posed cell's.
    #[test]
    fn a_cells_support_holds_its_points_within_a_few_per_cent_of_their_range() {
        const SLACK: f64 = 1.05;
        const ROUNDING: f64 = 1e-13;
        const GRID: u32 = 16;
        let axis = turn([0.0, 0.0, 1.0]);
        let u_ref = turn([1.0, 0.0, 0.0]);
        let widths = [TAU, FRAC_PI_2, 0.1, 1e-3, 1e-6];
        for (what, s) in carriers([0.3, -0.2, 0.1], axis, u_ref) {
            let s = s.map_scalar(Embed);
            let v_mid = match what {
                "plane" => 0.4,
                "cylinder" | "cone" => 1.0,
                _ => 0.3,
            };
            let mut cells: Vec<((f64, f64), (f64, f64))> = widths
                .iter()
                .map(|&w| {
                    let v_w = if what == "plane" { w } else { w.min(0.5) };
                    ((0.4, 0.4 + w), (v_mid - v_w / 2.0, v_mid + v_w / 2.0))
                })
                .collect();
            match what {
                "sphere" => {
                    for w in [0.1, 1e-6] {
                        cells.push(((0.4, 0.4 + w), (FRAC_PI_2 - w, FRAC_PI_2)));
                    }
                    cells.push(((0.0, TAU), (FRAC_PI_2 - 0.2, FRAC_PI_2)));
                    cells.push(((0.4, 0.5), (FRAC_PI_2 - 0.1, FRAC_PI_2 + 0.1)));
                }
                "spindle" => {
                    // `R + r·cos v` changes sign at the sheet's apex.
                    let apex = (-0.5f64 / 0.8).acos();
                    for w in [0.3, 1e-6] {
                        cells.push(((0.4, 0.5), (apex - w, apex + w)));
                    }
                }
                "cone" => {
                    for w in [0.1, 1e-6] {
                        cells.push(((0.4, 0.4 + w), (0.0, w)));
                        cells.push(((0.4, 0.4 + w), (-w, w)));
                    }
                    cells.push(((-PI, PI), (-0.1, 0.1)));
                }
                _ => {}
            }
            for (u, v) in cells {
                let grid =
                    |k: u32, (lo, hi): (f64, f64)| lo + (hi - lo) * f64::from(k) / f64::from(GRID);
                let directions = centre_normal(&s, (u, v))
                    .into_iter()
                    .chain([[1.0, 0.3, -0.2], [-0.4, 1.0, 0.7]]);
                for n in directions {
                    let support = s
                        .support_along(span(u), span(v), point(n))
                        .expect("analytic");
                    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
                    for i in 0..=GRID {
                        for j in 0..=GRID {
                            let (pu, pv) = (grid(i, u), grid(j, v));
                            let p = at(&s, pu, pv, point(n));
                            assert!(
                                support.lo() <= p.hi() && p.lo() <= support.hi(),
                                "{what} {u:?} × {v:?} along {n:?}: the support {support:?} \
                                 meets ({pu}, {pv})'s {p:?}"
                            );
                            let mid = f64::midpoint(p.lo(), p.hi());
                            (low, high) = (low.min(mid), high.max(mid));
                        }
                    }
                    let (width, range) = (support.hi() - support.lo(), high - low);
                    assert!(
                        width <= SLACK * range + ROUNDING,
                        "{what} {u:?} × {v:?} along {n:?}: the support {support:?} is {width:e} \
                         wide against a range of at least {range:e}"
                    );
                }
                let n = [0.6, -0.5, 0.9];
                let boxed =
                    Vec3::new(n[0], n[1], n[2]).map(|x| Interval::from_bounds(x - 5e-4, x + 5e-4));
                let support = s.support_along(span(u), span(v), boxed).expect("analytic");
                for corner in 0..8u8 {
                    let c: P = core::array::from_fn(|k| {
                        n[k] + if corner >> k & 1 == 1 { 5e-4 } else { -5e-4 }
                    });
                    for i in (0..=GRID).step_by(2) {
                        for j in (0..=GRID).step_by(2) {
                            let (pu, pv) = (grid(i, u), grid(j, v));
                            let p = at(&s, pu, pv, point(c));
                            assert!(
                                support.lo() <= p.hi() && p.lo() <= support.hi(),
                                "{what} {u:?} × {v:?} along the box about {n:?}: the support \
                                 {support:?} meets ({pu}, {pv})'s {p:?} along the corner {c:?}"
                            );
                        }
                    }
                }
            }
        }
    }

    /// **`sinusoid` holds the range of `p·cos x + q·sin x` over `x` at
    /// every width and phase.** `x` a point, a sliver, a quarter, a half,
    /// just under and just over a full turn, each about `0.3` and about
    /// `40π + 0.3`; `(p, q)` points, boxes straddling zero, and zero.
    /// Every grid point of `x` at every corner of `(p, q)` meets the
    /// enclosure; at a point `(p, q)` it is no wider than `1.01` times
    /// the grid's range plus `1e-13`. Red if `cos` and `sin` of `x − φ`
    /// are read at its ends only (an interior extremum is missed), or if
    /// `cos φ` and `sin φ` are of two different phases.
    #[test]
    fn a_sinusoids_range_is_held_at_every_width_and_phase() {
        const GRID: u32 = 400;
        let widths = [0.0, 1e-6, FRAC_PI_2, PI, TAU - 1e-3, TAU + 1e-3];
        let coefficients: [((f64, f64), (f64, f64)); 5] = [
            ((0.8, 0.8), (-0.6, -0.6)),
            ((-1.3, -1.3), (0.2, 0.2)),
            ((-1e-3, 2e-3), (0.5, 0.5)),
            ((-0.1, 0.2), (-0.3, 0.1)),
            ((0.0, 0.0), (0.0, 0.0)),
        ];
        for centre in [0.3, 40.0 * PI + 0.3] {
            for w in widths {
                let x = (centre - w / 2.0, centre + w / 2.0);
                for (p, q) in coefficients {
                    let range = super::sinusoid(span(p), span(q), span(x));
                    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
                    for (pc, qc) in [(p.0, q.0), (p.0, q.1), (p.1, q.0), (p.1, q.1)] {
                        for k in 0..=GRID {
                            let xk = x.0 + (x.1 - x.0) * f64::from(k) / f64::from(GRID);
                            let (sin, cos) = Interval::from_f64(xk).sin_cos();
                            let at = Interval::from_f64(pc) * cos + Interval::from_f64(qc) * sin;
                            assert!(
                                range.lo() <= at.hi() && at.lo() <= range.hi(),
                                "p {p:?}, q {q:?} over {x:?}: {range:?} meets {at:?} at \
                                 ({pc}, {qc}, {xk})"
                            );
                            let mid = f64::midpoint(at.lo(), at.hi());
                            (low, high) = (low.min(mid), high.max(mid));
                        }
                    }
                    if p.0 == p.1 && q.0 == q.1 {
                        let width = range.hi() - range.lo();
                        assert!(
                            width <= 1.01 * (high - low) + 1e-13,
                            "p {p:?}, q {q:?} over {x:?}: {range:?} is {width:e} wide against \
                             a range of at least {:e}",
                            high - low
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod review_probe {
    #![allow(clippy::all, clippy::pedantic, clippy::restriction, unused)]
    use core::f64::consts::{FRAC_PI_2, PI, TAU};

    use geom_core::lift::Embed;
    use geom_core::{Bounds as _, Interval, Point3, Real as _, Tol, Vec3};

    use crate::{Frame, HalfAngle, Radius, RingTorus, SpindleSheet, Surface};

    type P = [f64; 3];
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
            z ^ (z >> 31)
        }
        fn unit(&mut self) -> f64 {
            (self.next() >> 11) as f64 / (1u64 << 53) as f64
        }
        fn range(&mut self, lo: f64, hi: f64) -> f64 {
            lo + (hi - lo) * self.unit()
        }
        fn pick<T: Copy>(&mut self, xs: &[T]) -> T {
            xs[(self.next() % xs.len() as u64) as usize]
        }
    }
    fn dot(a: P, b: P) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }
    fn cross(a: P, b: P) -> P {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }
    fn unitv(a: P) -> P {
        let l = dot(a, a).sqrt();
        [a[0] / l, a[1] / l, a[2] / l]
    }
    fn rand_frame(r: &mut Rng, aligned: bool) -> (P, P, P) {
        if aligned {
            return ([0.3, -0.2, 0.1], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        }
        let axis = unitv([r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)]);
        let t = [r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)];
        let u_ref = unitv(cross(axis, t));
        let scale = r.pick(&[1.0, 1.0, 100.0]);
        ([r.range(-1.0, 1.0) * scale, r.range(-1.0, 1.0) * scale, r.range(-1.0, 1.0) * scale], axis, u_ref)
    }
    const KINDS: [&str; 7] = ["plane", "cylinder", "cone", "sphere", "torus", "apple", "lemon"];
    fn carrier(what: &str, (o, axis, u_ref): (P, P, P), r: &mut Rng) -> Surface<Interval> {
        let v = |p: P| Vec3::new(p[0], p[1], p[2]);
        let frame = Frame::new(Point3::new(o[0], o[1], o[2]), v(axis), v(u_ref));
        let tol = Tol::witness();
        let s: Surface<f64> = match what {
            "plane" => Surface::Plane { frame },
            "cylinder" => Surface::Cylinder { frame, radius: Radius::fixture(r.range(0.01, 3.0), tol) },
            "cone" => Surface::Cone { frame, half_angle: HalfAngle::fixture(r.range(0.05, 1.5)) },
            "sphere" => Surface::Sphere { frame, radius: Radius::fixture(r.range(0.01, 3.0), tol) },
            "torus" => {
                let minor = r.range(0.01, 1.0);
                Surface::Torus { frame, ring: RingTorus::fixture(minor * r.range(1.05, 5.0), minor, tol) }
            }
            "apple" => {
                let minor = r.range(0.1, 1.0);
                Surface::Spindle { frame, sheet: SpindleSheet::fixture(minor * r.range(0.05, 0.95), minor, tol) }
            }
            _ => {
                let minor = r.range(0.1, 1.0);
                Surface::Spindle { frame, sheet: SpindleSheet::fixture(-minor * r.range(0.05, 0.95), minor, tol) }
            }
        };
        s.map_scalar(Embed)
    }
    fn window(r: &mut Rng, angular: bool) -> (f64, f64) {
        let w = r.pick(&[0.0, 1e-9, 1e-6, 1e-3, 0.1, 0.7, FRAC_PI_2, 2.0, PI, 4.0, TAU - 1e-3, TAU, TAU + 0.5, 20.0]);
        let w = if angular { w } else { w.min(4.0) };
        let lo = r.pick(&[-TAU, -PI, -FRAC_PI_2, -1.0, -1e-7, 0.0, 0.3, FRAC_PI_2, PI, 5.0, TAU, 40.0 * PI])
            + r.pick(&[0.0, 0.0, 1.0]) * r.range(-0.5, 0.5)
            - r.pick(&[0.0, 0.5, 1.0]) * w;
        (lo, lo + w)
    }
    fn nbox(r: &mut Rng) -> [(f64, f64); 3] {
        let w = r.pick(&[0.0, 0.0, 1e-9, 1e-3, 0.3, 2.0]);
        let scale = r.pick(&[1.0, 1.0, 1e-3, 50.0]);
        core::array::from_fn(|_| {
            let f = r.unit();
            let c = r.pick(&[0.0, 1.0, -1.0, 0.37]) * r.pick(&[1.0, f]) * scale;
            let f = r.unit();
            let wk = w * scale * r.pick(&[0.0, 1.0, f]);
            (c - wk / 2.0, c + wk / 2.0)
        })
    }
    fn iv((lo, hi): (f64, f64)) -> Interval {
        Interval::from_bounds(lo, hi)
    }
    fn at(s: &Surface<Interval>, u: f64, v: f64, n: P) -> Interval {
        let p = s.point_eval(u, v);
        let n = n.map(Interval::from_f64);
        p.x * n[0] + p.y * n[1] + p.z * n[2]
    }

    /// Probe A: containment of sampled points, every kind, random frames,
    /// windows and direction boxes; reports the worst width ratio at
    /// point directions.
    #[test]
    fn probe_a_containment_fuzz() {
        let mut r = Rng(0x5eed_f00d);
        let mut worst: std::collections::BTreeMap<&str, (f64, String)> = Default::default();
        let mut escapes = 0u32;
        let mut cases = 0u32;
        for round in 0..6000 {
            let what = KINDS[round % KINDS.len()];
            let fr = rand_frame(&mut r, round % 11 == 0);
            let s = carrier(what, fr, &mut r);
            let u = window(&mut r, what != "plane");
            let v = match what {
                "plane" | "cylinder" | "cone" => {
                    let w = r.pick(&[0.0, 1e-6, 1e-3, 0.1, 1.0, 4.0]);
                    let lo = r.pick(&[-2.0, -1e-6, 0.0, 0.5]) - r.pick(&[0.0, 0.5]) * w;
                    (lo, lo + w)
                }
                _ => window(&mut r, true),
            };
            let nb = nbox(&mut r);
            let n = Vec3::new(iv(nb[0]), iv(nb[1]), iv(nb[2]));
            let Some(support) = s.support_along(iv(u), iv(v), n) else { panic!("analytic") };
            if !(support.lo().is_finite() && support.hi().is_finite()) {
                panic!("{what} {u:?} {v:?} {nb:?}: non-finite {support:?}");
            }
            cases += 1;
            let point_n = nb.iter().all(|b| b.0 == b.1);
            let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
            // direction samples: corners and random interior
            let mut dirs: Vec<P> = (0..8u8)
                .map(|c| core::array::from_fn(|k| if c >> k & 1 == 1 { nb[k].1 } else { nb[k].0 }))
                .collect();
            if point_n { dirs.truncate(1); } else {
                for _ in 0..4 { dirs.push(core::array::from_fn(|k| r.range(nb[k].0, nb[k].1).clamp(nb[k].0, nb[k].1))); }
            }
            for nd in &dirs {
                // parameter samples: grid, ends, the phase points, random
                let b = dot([fr.2[0], fr.2[1], fr.2[2]], *nd);
                let c = dot(cross(fr.1, fr.2), *nd);
                let phi = c.atan2(b);
                let mut us: Vec<f64> = (0..=12).map(|k| u.0 + (u.1 - u.0) * k as f64 / 12.0).collect();
                for base in [phi, phi + PI] {
                    for k in -30..=30 {
                        let x = base + k as f64 * TAU;
                        if x >= u.0 && x <= u.1 { us.push(x); }
                    }
                }
                let mut vs: Vec<f64> = (0..=12).map(|k| v.0 + (v.1 - v.0) * k as f64 / 12.0).collect();
                for base in [0.0, FRAC_PI_2, PI, -FRAC_PI_2] {
                    for k in -30..=30 {
                        let x = base + k as f64 * TAU;
                        if x >= v.0 && x <= v.1 { vs.push(x); }
                    }
                }
                for _ in 0..6 { us.push(r.range(u.0, u.1)); vs.push(r.range(v.0, v.1)); }
                for &pu in &us {
                    for &pv in &vs {
                        let (pu, pv) = (pu.clamp(u.0, u.1), pv.clamp(v.0, v.1));
                        let p = at(&s, pu, pv, *nd);
                        if !(support.lo() <= p.hi() && p.lo() <= support.hi()) {
                            escapes += 1;
                            if escapes < 20 {
                                println!("ESCAPE {what} frame {fr:?} u {u:?} v {v:?} n {nb:?} at ({pu},{pv}) dir {nd:?}: {p:?} outside {support:?}");
                            }
                        }
                        let m = f64::midpoint(p.lo(), p.hi());
                        (low, high) = (low.min(m), high.max(m));
                    }
                }
            }
            if point_n {
                let (width, range) = (support.hi() - support.lo(), high - low);
                let scale = support.lo().abs().max(support.hi().abs()).max(1.0);
                let ratio = (width - 1e-12 * scale) / range.max(1e-300);
                let e = worst.entry(what).or_insert((0.0, String::new()));
                if ratio > e.0 && width > 1e-12 * scale {
                    *e = (ratio, format!("u {u:?} v {v:?} n {nb:?}: width {width:e} range {range:e}"));
                }
            }
        }
        println!("cases {cases}, escapes {escapes}");
        for (k, (ratio, w)) in &worst { println!("WORST {k}: {ratio:.4} at {w}"); }
        assert_eq!(escapes, 0);
    }

    /// Probe B: `sinusoid` with interval `p`, `q`: containment at interior
    /// coefficients and at the true extremum of each sampled `(p, q)`,
    /// and the overestimate where both straddle zero.
    #[test]
    fn probe_b_sinusoid_interval_coefficients() {
        let mut r = Rng(0xabcdef);
        let mut escapes = 0;
        let mut worst = (0.0f64, String::new());
        for _ in 0..20000 {
            let x = window(&mut r, true);
            let wp = r.pick(&[0.0, 1e-9, 1e-3, 0.5, 3.0]);
            let wq = r.pick(&[0.0, 1e-9, 1e-3, 0.5, 3.0]);
            let pc = r.pick(&[0.0, 1.0, -1.0, 1e-8]) * r.range(0.0, 2.0);
            let qc = r.pick(&[0.0, 1.0, -1.0, 1e-8]) * r.range(0.0, 2.0);
            let (p, q) = ((pc - wp / 2.0, pc + wp / 2.0), (qc - wq / 2.0, qc + wq / 2.0));
            let range = super::sinusoid(iv(p), iv(q), iv(x));
            let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
            for i in 0..=6 {
                for j in 0..=6 {
                    let (p0, q0) = (p.0 + (p.1 - p.0) * i as f64 / 6.0, q.0 + (q.1 - q.0) * j as f64 / 6.0);
                    let (p0, q0) = (p0.clamp(p.0, p.1), q0.clamp(q.0, q.1));
                    let phi = q0.atan2(p0);
                    let mut xs: Vec<f64> = (0..=16).map(|k| x.0 + (x.1 - x.0) * k as f64 / 16.0).collect();
                    for base in [phi, phi + PI] {
                        for k in -30..=30 {
                            let xx = base + k as f64 * TAU;
                            if xx >= x.0 && xx <= x.1 { xs.push(xx); }
                        }
                    }
                    for xk in xs {
                        let xk = xk.clamp(x.0, x.1);
                        let (sin, cos) = Interval::from_f64(xk).sin_cos();
                        let a = Interval::from_f64(p0) * cos + Interval::from_f64(q0) * sin;
                        if !(range.lo() <= a.hi() && a.lo() <= range.hi()) {
                            escapes += 1;
                            if escapes < 10 { println!("ESCAPE p {p:?} q {q:?} x {x:?} at ({p0},{q0},{xk}): {a:?} outside {range:?}"); }
                        }
                        let m = f64::midpoint(a.lo(), a.hi());
                        (low, high) = (low.min(m), high.max(m));
                    }
                }
            }
            let (width, tr) = (range.hi() - range.lo(), high - low);
            if tr > 1e-6 && width / tr > worst.0 {
                worst = (width / tr, format!("p {p:?} q {q:?} x {x:?}: {width:e} vs {tr:e}"));
            }
        }
        println!("sinusoid escapes {escapes}; worst width ratio (interval p,q included) {:.3} at {}", worst.0, worst.1);
        assert_eq!(escapes, 0);
    }

    /// Probe C: pose invariance under a random rotation, optional mirror
    /// and translation, each analytic kind, random cells and point
    /// directions; the worst disagreement relative to scale.
    #[test]
    fn probe_c_pose_invariance_fuzz() {
        let mut r = Rng(0x77);
        let mut worst = (0.0f64, String::new());
        for round in 0..3000 {
            let what = KINDS[round % KINDS.len()];
            let base = ([0.3, -0.2, 0.1], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
            let seed = r.next();
            let s = carrier(what, base, &mut Rng(seed));
            // random orthogonal map: columns e0,e1,e2, mirrored or not
            let e2 = unitv([r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)]);
            let e0 = unitv(cross(e2, [r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)]));
            let reflects = round % 2 == 1;
            let e1 = { let c = cross(e2, e0); if reflects { [-c[0], -c[1], -c[2]] } else { c } };
            let lin = |w: P| -> P { core::array::from_fn(|i| e0[i] * w[0] + e1[i] * w[1] + e2[i] * w[2]) };
            let t = [r.range(-3.0, 3.0), r.range(-3.0, 3.0), r.range(-3.0, 3.0)];
            let o2: P = core::array::from_fn(|i| lin(base.0)[i] + t[i]);
            let s2 = carrier(what, (o2, lin(base.1), lin(base.2)), &mut Rng(seed));
            let u = (r.range(-3.0, 3.0), 0.0);
            let u = (u.0, u.0 + r.pick(&[1e-6, 1e-3, 0.15, 1.0, 3.0]));
            let v = (r.range(-1.0, 1.0), 0.0);
            let v = (v.0, v.0 + r.pick(&[1e-6, 1e-3, 0.15, 1.0]));
            let image = match (reflects, what) {
                (false, _) => (u, v),
                (true, "plane") => (u, (-v.1, -v.0)),
                (true, _) => ((-u.1, -u.0), v),
            };
            let n = [r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)];
            let n2 = lin(n);
            let pt = |n: P| Vec3::new(n[0], n[1], n[2]).map(Interval::from_f64);
            let a = s.support_along(iv(u), iv(v), pt(n)).unwrap();
            let b = s2.support_along(iv(image.0), iv(image.1), pt(n2)).unwrap();
            let shift = dot(t, n2);
            let d = (b.lo() - shift - a.lo()).abs().max((b.hi() - shift - a.hi()).abs());
            if d > worst.0 { worst = (d, format!("{what} reflects {reflects} u {u:?} v {v:?} n {n:?}: {a:?} vs {b:?} - {shift}")); }
        }
        println!("pose worst disagreement {:e} at {}", worst.0, worst.1);
        assert!(worst.0 < 1e-11, "{worst:?}");
    }

    /// Probe D: the support gap between two cells never exceeds a sampled
    /// upper bound of their true distance: random curved carriers in
    /// generic poses, near-touching families (a carrier against its own
    /// offset by a fraction of 1e-8, and against itself), three
    /// directions as the walk picks them.
    #[test]
    fn probe_d_the_support_gap_is_below_the_sampled_distance() {
        let mut r = Rng(0xd15);
        let (mut worst, mut cleared_touching, mut cases) = (f64::NEG_INFINITY, 0u32, 0u32);
        let curved = ["cylinder", "cone", "sphere", "torus", "apple", "lemon"];
        for round in 0..4000 {
            let fr = rand_frame(&mut r, false);
            let seed = r.next();
            let wa = curved[round % curved.len()];
            let a = carrier(wa, fr, &mut Rng(seed));
            let family = round % 4;
            // 0: the same carrier (overlapping or abutting cells); 1: the
            // same kind and datums, origin moved 3e-10..3e-8 along a random
            // direction; 2, 3: an unrelated carrier.
            let (wb, b) = match family {
                0 => (wa, carrier(wa, fr, &mut Rng(seed))),
                1 => {
                    let d = unitv([r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0)]);
                    let m = r.pick(&[3e-10, 3e-9, 3e-8]);
                    let o = [fr.0[0] + m * d[0], fr.0[1] + m * d[1], fr.0[2] + m * d[2]];
                    (wa, carrier(wa, (o, fr.1, fr.2), &mut Rng(seed)))
                }
                _ => {
                    let w = curved[(r.next() % 6) as usize];
                    let mut f2 = rand_frame(&mut r, false);
                    f2.0 = [fr.0[0] + r.range(-1.0, 1.0), fr.0[1] + r.range(-1.0, 1.0), fr.0[2] + r.range(-1.0, 1.0)];
                    (w, carrier(w, f2, &mut r))
                }
            };
            let cell = |r: &mut Rng| {
                let wu = r.pick(&[1e-6, 1e-3, 0.05, 0.4, 1.5]);
                let wv = r.pick(&[1e-6, 1e-3, 0.05, 0.4]);
                let (u0, v0) = (r.range(-3.0, 3.0), r.range(0.1, 1.2));
                ((u0, u0 + wu), (v0, v0 + wv))
            };
            let ca = cell(&mut r);
            let cb = if family < 2 && round % 3 != 0 {
                // a neighbour or an overlapping cell of the same window
                let du = r.pick(&[0.0, 0.5, 1.0, 1.0 + 1e-9]) * (ca.0 .1 - ca.0 .0);
                ((ca.0 .0 + du, ca.0 .1 + du), ca.1)
            } else {
                cell(&mut r)
            };
            const G: usize = 12;
            let pts = |s: &Surface<Interval>, c: ((f64, f64), (f64, f64))| -> Vec<P> {
                let mut v = Vec::new();
                for i in 0..=G {
                    for j in 0..=G {
                        let p = s.point_eval(
                            (c.0 .0 + (c.0 .1 - c.0 .0) * i as f64 / G as f64).clamp(c.0 .0, c.0 .1),
                            (c.1 .0 + (c.1 .1 - c.1 .0) * j as f64 / G as f64).clamp(c.1 .0, c.1 .1),
                        );
                        let m = |i: Interval| f64::midpoint(i.lo(), i.hi());
                        v.push([m(p.x), m(p.y), m(p.z)]);
                    }
                }
                v
            };
            let (pa, pb) = (pts(&a, ca), pts(&b, cb));
            let mut dist = f64::INFINITY;
            for x in &pa {
                for y in &pb {
                    let d = [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
                    dist = dist.min(dot(d, d).sqrt());
                }
            }
            let normal = |s: &Surface<Interval>, c: ((f64, f64), (f64, f64))| {
                let n = s.point_normal(f64::midpoint(c.0 .0, c.0 .1), f64::midpoint(c.1 .0, c.1 .1));
                let m = |i: Interval| f64::midpoint(i.lo(), i.hi());
                [m(n.x), m(n.y), m(n.z)]
            };
            let (ma, mb) = (pa[pa.len() / 2], pb[pb.len() / 2]);
            let dirs = [normal(&a, ca), normal(&b, cb), [mb[0] - ma[0], mb[1] - ma[1], mb[2] - ma[2]]];
            let mut best = f64::NEG_INFINITY;
            for n in dirs {
                let len = dot(n, n).sqrt();
                if !(len.is_finite() && len > 0.0) { continue; }
                let nv = Vec3::new(n[0], n[1], n[2]).map(Interval::from_f64);
                let sa = a.support_along(iv(ca.0), iv(ca.1), nv).unwrap();
                let sb = b.support_along(iv(cb.0), iv(cb.1), nv).unwrap();
                best = best.max((sb.lo() - sa.hi()) / len).max((sa.lo() - sb.hi()) / len);
            }
            cases += 1;
            let excess = best - dist;
            if excess > worst { worst = excess; }
            if excess > 1e-12 {
                println!("EXCEEDS {wa} vs {wb} family {family} cells {ca:?} {cb:?}: gap {best:e} over sampled distance {dist:e}");
            }
            if dist < 1e-9 && best > 1e-9 { cleared_touching += 1; }
        }
        println!("probe D: cases {cases}, worst (gap - sampled distance) {worst:e}, touching pairs given a gap over 1e-9: {cleared_touching}");
        assert!(worst <= 1e-12 && cleared_touching == 0);
    }
}
