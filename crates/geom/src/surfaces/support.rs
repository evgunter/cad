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
