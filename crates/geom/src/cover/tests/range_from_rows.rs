//! A cover's range along a direction from a point ([`Cover::range_along`]),
//! for every kind of cover, at the world's origin and far out.

use core::f64::consts::TAU;

use geom_core::spline::SpanLocate;
use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, KnotVector, Point3, Real as _, Size, Vec3};
use test_utils::fuzz::{self, Rng};

use super::super::{Cover, CoverSpan, ParamWindow};
use super::{across, ball, band, dense, ipt, iv, ivec, point, unit, unit_at};
use crate::curves::NurbsCurve3;
use crate::{Curve3, Frame};

/// The data every kind is built from, at any scalar: a frame, sizes, a
/// window of each angle, one of heights, and points, all about `c`.
#[derive(Clone)]
pub(super) struct Datum {
    pub(super) c: Point3<f64>,
    pub(super) axis: Vec3<f64>,
    pub(super) u: Vec3<f64>,
    major: f64,
    minor: f64,
    pub(super) half_angle: f64,
    turn: (f64, f64),
    tilt: (f64, f64),
    heights: (f64, f64),
    points: Vec<Point3<f64>>,
}

impl Datum {
    pub(super) fn drawn(rng: &mut Rng) -> Self {
        let axis = unit(rng);
        let window = |rng: &mut Rng| {
            let lo = rng.range(0.0, TAU);
            (lo, lo + rng.range(0.1, 5.0))
        };
        let low = rng.range(-1.0, 1.0);
        Self {
            c: point(rng, 1.0),
            axis,
            u: across(axis, rng),
            major: rng.range(1.0, 2.0),
            minor: rng.range(0.1, 0.9),
            half_angle: rng.range(0.1, 1.2),
            turn: window(rng),
            tilt: window(rng),
            heights: (low, low + rng.range(0.1, 2.0)),
            points: (0..6).map(|_| point(rng, 1.0)).collect(),
        }
    }

    /// The same datum `by` away.
    pub(super) fn moved(&self, by: Vec3<f64>) -> Self {
        Self {
            c: self.c + by,
            points: self.points.iter().map(|&p| p + by).collect(),
            ..self.clone()
        }
    }

    /// The curves the arc kinds are read off: an ellipse held at its
    /// centre, one held on its arc, and a spline.
    pub(super) fn curves(&self) -> [Curve3<f64>; 3] {
        let size = |x: f64| Size::new(x).unwrap();
        let semi = (size(self.major), size(self.minor));
        let knots =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 2.0, 3.0, 3.0, 3.0, 3.0], 3).unwrap();
        let net = NurbsCurve3::new(knots, self.points.clone(), vec![1.0; 6]).unwrap();
        [
            Curve3::ellipse(self.c, self.axis, semi.0, semi.1, self.u).unwrap(),
            Curve3::ellipse_anchored(self.c, self.axis, self.u, semi).unwrap(),
            Curve3::Nurbs(std::sync::Arc::new(net)),
        ]
    }

    /// A spiric oval about `c`.
    fn oval(&self) -> Curve3<f64> {
        let ring = crate::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness());
        Curve3::spiric(self.c, self.axis, self.u, ring, 0.3, band()).unwrap()
    }

    /// Every kind of cover, by name, in one order at any scalar.
    pub(super) fn covers<T: SpanLocate + geom_core::Decide>(
        &self,
        at: fn(f64) -> T,
        curves: &[Curve3<T>; 3],
    ) -> Vec<(&'static str, Cover<T>)> {
        let vec = |v: Vec3<f64>| v.map(at);
        let window = |(lo, hi): (f64, f64)| ParamWindow::new(at(lo), at(hi));
        let points: Vec<Point3<T>> = self.points.iter().map(|&p| p.map(at)).collect();
        let segment = |k: usize| Cover::segment(points[k], points[k + 1]).unwrap();
        let frame = Frame::new(self.c.map(at), vec(self.axis), vec(self.u));
        let (major, minor) = (at(self.major), at(self.minor));
        let axis = unit_at(vec(self.axis));
        let (turn, tilt) = (window(self.turn), window(self.tilt));
        let heights = window(self.heights);
        let [centred, held, spline] = curves;
        let over = |curve: &Curve3<T>, w| curve.cover_over(w).unwrap();
        // The heights a wall is cut to, as a region: the
        // stretch of the axis between them.
        let along = Cover::segment(
            frame.origin() + axis.get() * heights.lo,
            frame.origin() + axis.get() * heights.hi,
        )
        .unwrap();
        let patch = Cover::patch(&frame, (major, minor), turn, tilt).unwrap();
        let torus = Cover::torus(&frame, major, minor).unwrap();
        vec![
            ("points", Cover::points(points.clone()).unwrap()),
            ("a segment", segment(0)),
            ("an arc", over(centred, turn)),
            (
                "a whole ellipse",
                Cover::arc(&frame, (major, minor), CoverSpan::Whole).unwrap(),
            ),
            ("an arc held on itself", over(held, turn)),
            (
                "a slab",
                Cover::slab(frame.origin(), axis, minor, heights).unwrap(),
            ),
            ("a wall", Cover::wall(&frame, minor, &along).unwrap()),
            (
                "a cone",
                Cover::cone_between(
                    &frame,
                    at(self.half_angle),
                    ParamWindow::new(
                        heights.lo / at(self.half_angle).cos(),
                        heights.hi / at(self.half_angle).cos(),
                    ),
                )
                .unwrap(),
            ),
            (
                "a frustum",
                Cover::frustum(frame.origin(), axis, at(self.half_angle.tan()), heights).unwrap(),
            ),
            ("a patch", patch.clone()),
            ("a tube", Cover::tube(&frame, major, minor).unwrap()),
            ("a ball", ball(frame.origin(), minor)),
            ("a net", Cover::net(points.clone()).unwrap()),
            ("a spline's arc", over(spline, window((0.4, 2.3)))),
            ("a meet", torus.meet(patch)),
            ("a hull", segment(0).hull(over(centred, turn))),
            ("a convex hull", segment(0).hull(segment(3)).convex()),
        ]
    }

    /// Points of each kind's region in [`Self::covers`]' order, each an
    /// enclosure of the exact point of the data.
    pub(super) fn samples(&self, curves: &[Curve3<Interval>; 3]) -> Vec<Vec<Point3<Interval>>> {
        const N: usize = 10;
        let c = ipt(self.c);
        let (a, u) = (ivec(self.axis), ivec(self.u));
        let v = a.cross(u);
        let axis = unit_at(a).get();
        let rho = |t: f64| {
            let (s, c) = iv(t).sin_cos();
            u * c + v * s
        };
        let points: Vec<_> = self.points.iter().map(|&p| ipt(p)).collect();
        let on = |p: Point3<Interval>, q: Point3<Interval>, s: f64| p + (q - p) * iv(s);
        let unit_steps = || dense(0.0, 1.0, N);
        let segment = |k: usize| -> Vec<_> {
            unit_steps()
                .map(|s| on(points[k], points[k + 1], s))
                .collect()
        };
        let arc = |k: usize, (lo, hi): (f64, f64)| -> Vec<_> {
            dense(lo, hi, 4 * N)
                .map(|t| curves[k].eval(iv(t)))
                .collect()
        };
        let whole: Vec<_> = dense(0.0, TAU, 4 * N)
            .map(|t| {
                let (s, k) = iv(t).sin_cos();
                c + u * (iv(self.major) * k) + v * (iv(self.minor) * s)
            })
            .collect();
        // A solid or a wall of revolution of radius `radius(h)` at the
        // height `h`, a part in 1e12 inside it: the frame's directions are
        // unit to rounding, and the solids' radii are read as if exactly.
        let turned = |radius: &dyn Fn(Interval) -> Interval| -> Vec<_> {
            let (lo, hi) = self.heights;
            [lo, 0.5 * (lo + hi), hi]
                .into_iter()
                .flat_map(|h| dense(0.0, TAU, N).map(move |t| (h, t)))
                .map(|(h, t)| c + axis * iv(h) + rho(t) * radius(iv(h)) * iv(1.0 - 1e-12))
                .collect()
        };
        let cylinder = turned(&|_| iv(self.minor));
        let cone = turned(&|h| h * iv(self.half_angle).tan());
        let ring = |major: f64, (u0, u1): (f64, f64), (v0, v1): (f64, f64)| -> Vec<_> {
            dense(u0, u1, N)
                .flat_map(|s| dense(v0, v1, N).map(move |t| (s, t)))
                .map(|(s, t)| {
                    let (sin, cos) = iv(t).sin_cos();
                    let out = rho(s) * cos + a * sin;
                    c + rho(s) * iv(major) + out * iv(self.minor)
                })
                .collect()
        };
        let patch = ring(self.major, self.turn, self.tilt);
        let globe = ring(0.0, (0.0, TAU), (0.0, TAU));
        let blends: Vec<_> = unit_steps()
            .flat_map(|s| {
                points
                    .windows(3)
                    .map(move |w| on(on(w[0], w[1], s), w[2], 0.3))
            })
            .chain(points.iter().copied())
            .collect();
        let mut hull = segment(0);
        hull.extend(arc(0, self.turn));
        let convex: Vec<_> = unit_steps()
            .flat_map(|s| segment(0).into_iter().map(move |p| (p, s)))
            .map(|(p, s)| on(p, on(points[3], points[4], s), s))
            .collect();
        vec![
            points.clone(),
            segment(0),
            arc(0, self.turn),
            whole,
            arc(1, self.turn),
            cylinder.clone(),
            cylinder,
            cone.clone(),
            cone,
            patch.clone(),
            ring(self.major, (0.0, TAU), (0.0, TAU)),
            globe,
            blends,
            arc(2, (0.4, 2.3)),
            patch,
            hull,
            convex,
        ]
    }
}

/// `c` at `Interval`, as stated.
pub(super) fn lifted(c: &Curve3<f64>) -> Curve3<Interval> {
    c.fixture_at(geom_core::lift::Stated(Interval::from_f64))
}

/// **A cover's range from a point holds its region, and is as tight far
/// out as at the world's origin**: every kind of cover, about the origin
/// and 1e3 and 1e4 out, from a point beside it, along random directions.
///
/// - **It holds the region.** At `Interval` no sample of the region stands
///   past either end, with no slack, along a direction and along every
///   sampled member of an enclosure of directions `1e-6` wide. At `f64` it
///   does to the rounding of the coordinates.
/// - **It is no looser for standing far out.** Along the wide direction
///   each end is the one at the origin's, to the rounding of the
///   coordinates: the direction's width multiplies the region's size.
///
/// Red where a kind is read from the world's origin and the point's own
/// height taken off (1e4 out, that end is `1e-2` looser), and where a kind
/// leaves the point out or reads it with the other sign.
#[test]
fn a_covers_range_from_a_point_holds_it_and_is_as_tight_far_out() {
    /// How wide an enclosed direction's components are, each way.
    const WIDE: f64 = 1e-6;
    let mut rng = fuzz::start("cover::range_from_a_point");
    for case in 0..fuzz::scaled(4) {
        let near = Datum::drawn(&mut rng);
        let beside = unit(&mut rng) * rng.range(0.0, 3.0);
        let dirs = [unit(&mut rng), unit(&mut rng)];
        let away = unit(&mut rng);
        let boxed = |e: Vec3<f64>| e.map(|x| Interval::from_bounds(x - WIDE, x + WIDE));
        let mut at_the_origin: Vec<Vec<(f64, f64)>> = Vec::new();
        for out in [0.0, 1e3, 1e4] {
            let there = near.moved(away * out);
            let p = there.c + beside;
            let curves = there.curves();
            let boxes = curves.each_ref().map(lifted);
            let tol = 256.0 * f64::EPSILON * (out + 8.0);
            let covers = there.covers(|x| x, &curves);
            let icovers = there.covers(iv, &boxes);
            let samples = there.samples(&boxes);
            assert!(covers.len() == samples.len() && icovers.len() == samples.len());
            for (k, ((what, cover), (_, icover))) in covers.iter().zip(&icovers).enumerate() {
                let says =
                    |m: String| format!("case {case}, {what} {out} out: {m}; {}", fuzz::replay());
                let offsets: Vec<_> = samples[k].iter().map(|&x| x - ipt(p)).collect();
                let mut wide = Vec::new();
                for e in dirs {
                    let (lo, hi) = cover.range_along(p, e);
                    let (ilo, ihi) = icover.range_along(ipt(p), ivec(e));
                    let (wlo, whi) = icover.range_along(ipt(p), boxed(e));
                    wide.push((wlo.lo(), whi.hi()));
                    let corner = e.map(|x| x + WIDE.copysign(x) * 0.999);
                    for &x in &offsets {
                        let s = x.dot(ivec(e));
                        assert!(
                            ilo.lo() <= s.hi() && s.lo() <= ihi.hi(),
                            "{}",
                            says(format!("{s:?} outside [{ilo:?}, {ihi:?}] along {e:?}"))
                        );
                        assert!(
                            lo - tol <= s.hi() && s.lo() <= hi + tol,
                            "{}",
                            says(format!("{s:?} outside [{lo}, {hi}] at f64 along {e:?}"))
                        );
                        for member in [s, x.dot(ivec(corner))] {
                            assert!(
                                wlo.lo() <= member.hi() && member.lo() <= whi.hi(),
                                "{}",
                                says(format!(
                                    "{member:?} outside [{wlo:?}, {whi:?}] along the \
                                     directions about {e:?}"
                                ))
                            );
                        }
                    }
                }
                if out == 0.0 {
                    at_the_origin.push(wide);
                    continue;
                }
                for ((lo, hi), (lo0, hi0)) in wide.into_iter().zip(&at_the_origin[k]) {
                    assert!(
                        (lo - lo0).abs() <= tol && (hi - hi0).abs() <= tol,
                        "{}",
                        says(format!(
                            "[{lo}, {hi}] along a direction {WIDE:e} wide, [{lo0}, {hi0}] at \
                             the origin: {:e} and {:e} apart",
                            lo - lo0,
                            hi - hi0
                        ))
                    );
                }
            }
            // A curve's pieces read together, each as its own cover does:
            // one conic's arcs, each piece's own cover, and a spline's and a
            // spiric's under a cover common to every piece.
            let e = dirs[0];
            let halves = |(lo, hi): (f64, f64)| {
                let mid = 0.5 * (lo + hi);
                [(lo, mid), (mid, hi)].map(|(a, b)| ParamWindow::new(iv(a), iv(b)))
            };
            let [centred, held, spline] = &boxes;
            for (curve, windows) in [
                (centred, halves(there.turn)),
                (held, halves(there.turn)),
                (spline, halves((0.4, 2.3))),
                (&lifted(&there.oval()), halves(there.turn)),
            ] {
                let pieces = curve.pieces_over(&windows).range_along(ipt(p), boxed(e));
                for (window, piece) in windows.iter().zip(pieces) {
                    let own = curve.cover_over(*window).unwrap();
                    let (own, piece) = (own.range_along(ipt(p), boxed(e)), piece.unwrap());
                    let ends = |(a, b): (Interval, Interval)| [a.lo(), a.hi(), b.lo(), b.hi()];
                    assert_eq!(
                        ends(own).map(f64::to_bits),
                        ends(piece).map(f64::to_bits),
                        "case {case}, {out} out: {curve:?} over {window:?}; {}",
                        fuzz::replay()
                    );
                }
            }
        }
    }
}
