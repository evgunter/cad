//! **A boundary row over a weight of its own is certified, and what it is
//! off by is paid** ([`super::weighted_row`]). The wall is linear in `v`,
//! its rows a circle's arc, or a line, written over a weight that the
//! curve's own form does not have, as a loft writes a section beside
//! sections of other angles. The miss is read off the geometry,
//! `|S(P(t)) − C(t)|` sampled densely, and never off the bound's formula.
//! Every row holds at `f64` and at `Interval`, at every ε of the run.
//!
//! Built with `PCERT_RADIAL_PAIR_MUTANT` naming `arc-row-knots-unpaid` (a
//! knot off its joint left unpaid), the knot row goes red.

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::spline::{KnotVector, Knots, SpanLocate};
use geom_core::{Interval, Point3, Real, Vec3};

use super::harmonic_sup_rows::{band, zero};
use super::iso_arc_weight_rows::Scalar;
use super::weighted_row::{Form, RowSpans};
use super::{Pcurve, PcurveCache};
use crate::pick_arc_rim;

const HEIGHT: f64 = 0.01;
const R: f64 = 0.005;

/// An arc about `z` from angle 0, written over another weight.
#[derive(Clone, Debug)]
struct Wide {
    sweep: f64,
    /// The row's breakpoints, as fractions of the arc's own parameter.
    places: Vec<f64>,
    /// The same breakpoints as the row's knots hold them.
    held: Vec<f64>,
    /// The positive linear factor of the weight, at each breakpoint.
    factor: Vec<f64>,
    /// Control point `i` moved outward by a distance.
    moved: Option<(usize, f64)>,
}

impl Wide {
    fn new(sweep: f64, places: &[f64], factor: &[f64]) -> Self {
        Self {
            sweep,
            places: places.to_vec(),
            held: places.to_vec(),
            factor: factor.to_vec(),
            moved: None,
        }
    }

    fn wall<T: SpanLocate>(&self) -> Surface<T> {
        let m = crate::sub_arc_count(self.sweep);
        #[allow(clippy::cast_precision_loss)]
        let steps = m as f64;
        let h = self.sweep / steps;
        let c = (h / 2.0).cos();
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for (i, w) in self.places.windows(2).enumerate() {
            #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
            let k = (f64::midpoint(w[0], w[1]) * steps).floor();
            let (s0, s1) = (w[0] * steps - k, w[1] * steps - k);
            let on = |a: f64, w: f64, r: f64| [r * a.cos() * w, r * a.sin() * w, w];
            let own = [
                on(k * h, 1.0, R),
                on((k + 0.5) * h, c, R / c),
                on((k + 1.0) * h, 1.0, R),
            ];
            let polar = |p: f64, q: f64| -> [f64; 3] {
                core::array::from_fn(|a| {
                    own[0][a] * (1.0 - p) * (1.0 - q)
                        + own[1][a] * (p * (1.0 - q) + q * (1.0 - p))
                        + own[2][a] * p * q
                })
            };
            let quad = [polar(s0, s0), polar(s0, s1), polar(s1, s1)];
            let e = [self.factor[i], self.factor[i + 1]];
            // Times the linear factor: a rational cubic.
            for j in usize::from(i > 0)..=3 {
                let row: [f64; 3] = core::array::from_fn(|a| {
                    let q = |n: usize| quad.get(n).map_or(0.0, |r| r[a]);
                    let before = if j > 0 { q(j - 1) } else { 0.0 };
                    #[allow(clippy::cast_precision_loss)]
                    let j = j as f64;
                    let binomial = |n: usize| [1.0, 2.0, 1.0].get(n).copied().unwrap_or(0.0);
                    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
                    let n = j as usize;
                    (binomial(n) * q(n) * e[0]
                        + n.checked_sub(1).map_or(0.0, binomial) * before * e[1])
                        / [1.0, 3.0, 3.0, 1.0][n]
                });
                control.push([row[0] / row[2], row[1] / row[2]]);
                weights.push(row[2]);
            }
        }
        if let Some((i, by)) = self.moved {
            let p = control[i];
            let r = p[0].hypot(p[1]);
            control[i] = [p[0] * (1.0 + by / r), p[1] * (1.0 + by / r)];
        }
        let last = self.held.len() - 1;
        let knots = self
            .held
            .iter()
            .enumerate()
            .flat_map(|(i, &u)| vec![u; if i == 0 || i == last { 4 } else { 3 }])
            .collect();
        ruled(&control, &weights, KnotVector::clamped(knots, 3).unwrap())
    }

    /// The certificate's envelope for an edge over `[from, to]` of the arc,
    /// its image the one the mint picks, and a dense sample of its miss.
    fn certify<T: Scalar>(&self, (from, to): (f64, f64)) -> Result<(f64, f64), String> {
        let f = T::from_f64;
        let (carrier, wall) = (circle::<T>(), self.wall::<T>());
        let image = pick_arc_rim(&carrier, (f(from), f(to - from)), &wall, band())
            .map_err(|e| format!("{e:?}"))?
            .ok_or("no image")?;
        let row = PcurveCache::certify(image, f(from), f(to), &carrier, &wall, band())
            .map_err(|e| format!("{e:?}"))?;
        let (carrier, wall) = (circle::<f64>(), self.wall::<f64>());
        let image = pick_arc_rim(&carrier, (from, to - from), &wall, band())
            .map_err(|e| format!("{e:?}"))?
            .ok_or("no image")?;
        Ok((
            T::envelope(&row),
            missed(&image, &carrier, &wall, (from, to)),
        ))
    }

    fn whole<T: Scalar>(&self) -> Result<(f64, f64), String> {
        self.certify::<T>((0.0, self.sweep))
    }
}

fn circle<T: Real>() -> Curve3<T> {
    let f = T::from_f64;
    Curve3::circle(
        Point3::new(f(0.0), f(0.0), f(0.0)),
        Vec3::new(f(0.0), f(0.0), f(1.0)),
        geom_core::Size::fixture(f(R)),
        Vec3::new(f(1.0), f(0.0), f(0.0)),
    )
}

fn ruled<T: SpanLocate>(control: &[[f64; 2]], weights: &[f64], ku: KnotVector) -> Surface<T> {
    let f = T::from_f64;
    let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let net = control
        .iter()
        .flat_map(|p| [0.0, HEIGHT].map(|z| Point3::new(f(p[0]), f(p[1]), f(z))))
        .collect();
    let weights = weights.iter().flat_map(|&w| [f(w), f(w)]).collect();
    let (ku, kv) = (Knots::from(ku).fixture_at(f), Knots::from(kv).fixture_at(f));
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, net, weights).unwrap(),
    ))
}

fn missed(
    image: &Pcurve<f64>,
    carrier: &Curve3<f64>,
    wall: &Surface<f64>,
    (from, to): (f64, f64),
) -> f64 {
    (0..=4000)
        .map(|i| from + (to - from) * f64::from(i) / 4000.0)
        .map(|t| {
            let p = image.eval(t);
            (wall.eval(p.x, p.y) - carrier.eval(t)).norm()
        })
        .fold(0.0, f64::max)
}

/// The poses: one piece and several, each with a breakpoint that is no
/// joint of the arc, and a full turn.
fn poses() -> Vec<(&'static str, Wide)> {
    let third = 1.0 / 3.0;
    vec![
        (
            "one piece",
            Wide::new(1.0, &[0.0, 0.5, 1.0], &[1.0, 0.7, 1.0]),
        ),
        (
            "two pieces cut at thirds",
            Wide::new(
                170f64.to_radians(),
                &[0.0, third, 0.5, 2.0 * third, 1.0],
                &[1.0, 0.8, 0.6, 0.9, 1.0],
            ),
        ),
        (
            "a full turn",
            Wide::new(
                core::f64::consts::TAU,
                &[0.0, 0.25, 0.5, 0.75, 1.0],
                &[1.0, 0.5, 0.4, 0.5, 1.0],
            ),
        ),
    ]
}

/// **An exact row is certified to rounding**, whole and over part of the
/// arc, and its image counts the arc's own sub-arcs and states no end
/// weights.
#[test]
fn an_arc_over_another_weight_is_certified_whole_and_in_part() {
    for (what, pose) in poses() {
        let image = pick_arc_rim(&circle::<f64>(), (0.0, pose.sweep), &pose.wall(), band())
            .unwrap()
            .unwrap();
        let Pcurve::IsoArc { breaks, ends, .. } = &image else {
            panic!("{what}: an arc rim's image, not {image:?}");
        };
        assert_eq!(
            (super::iso_arc_spans(breaks), ends.len()),
            (crate::sub_arc_count(pose.sweep), 0),
            "{what}"
        );
        for span in [(0.0, 1.0), (0.0, 0.4), (0.3, 0.8), (0.45, 1.0)] {
            let over = (span.0 * pose.sweep, span.1 * pose.sweep);
            for (scalar, got) in [
                ("f64", pose.certify::<f64>(over)),
                ("interval", pose.certify::<Interval>(over)),
            ] {
                let (envelope, _) =
                    got.unwrap_or_else(|e| panic!("{what} over {span:?} at {scalar}: {e}"));
                assert!(
                    envelope <= 1e-12 * R,
                    "{what} over {span:?} at {scalar}: envelope {envelope:e}"
                );
            }
        }
    }
}

/// **A rim against the chart's `u`** takes the reversed row, whole and in
/// part, as an imported one does.
#[test]
fn a_rim_against_the_charts_u_is_certified() {
    for (what, pose) in poses() {
        let Surface::Nurbs(wall) = pose.wall::<f64>() else {
            unreachable!("the wall is a spline")
        };
        let wall = Surface::Nurbs(std::sync::Arc::new(wall.reversed_u()));
        let carrier = circle::<f64>();
        for span in [(0.0, 1.0), (0.3, 0.8)] {
            let (t0, t1) = (span.0 * pose.sweep, span.1 * pose.sweep);
            let image = pick_arc_rim(&carrier, (t0, t1 - t0), &wall, band())
                .unwrap()
                .unwrap_or_else(|| panic!("{what} over {span:?}: no image"));
            let row = PcurveCache::certify(image, t0, t1, &carrier, &wall, band())
                .unwrap_or_else(|e| panic!("{what} over {span:?}: {e:?}"));
            let envelope = row.certificate().envelope;
            assert!(envelope <= 1e-12 * R, "{what} over {span:?}: {envelope:e}");
        }
    }
}

/// **A row off its arc pays what it is off by**: each control point in turn
/// moved out by half the band, and refused where it is moved a thousand.
#[test]
fn a_row_off_its_arc_pays_its_miss() {
    for (what, pose) in poses() {
        let points = 3 * (pose.places.len() - 1) + 1;
        for i in 0..points {
            let mut off = pose.clone();
            off.moved = Some((i, 0.5 * zero()));
            for (scalar, got) in [
                ("f64", off.whole::<f64>()),
                ("interval", off.whole::<Interval>()),
            ] {
                let (envelope, miss) =
                    got.unwrap_or_else(|e| panic!("{what}, point {i} at {scalar}: {e}"));
                assert!(
                    miss > 0.05 * zero() && envelope >= miss - 1e-15 * R,
                    "{what}, point {i} at {scalar}: envelope {envelope:e}, missed by {miss:e}"
                );
            }
            off.moved = Some((i, 1e3 * zero()));
            assert!(off.whole::<f64>().is_err(), "{what}, point {i}: far off");
        }
    }
}

/// The wall whose net holds `ends`' two nets, point by point.
fn boxed(ends: [&Wide; 2]) -> Surface<Interval> {
    let [a, b] = ends.map(Wide::wall::<Interval>);
    let (Surface::Nurbs(a), Surface::Nurbs(b)) = (a, b) else {
        unreachable!("a ruled wall is a net")
    };
    let hull = |x: Interval, y: Interval| x.enclosure_hull(y);
    let net = (a.control().iter().zip(b.control()))
        .map(|(p, q)| Point3::new(hull(p.x, q.x), hull(p.y, q.y), hull(p.z, q.z)))
        .collect();
    let (ku, kv) = (a.knot_values_u().clone(), a.knot_values_v().clone());
    Surface::Nurbs(std::sync::Arc::new(
        NurbsSurface::new(ku, kv, net, a.weights().to_vec()).unwrap(),
    ))
}

/// **A row over a box is certified, and pays at least what the members at
/// its two ends miss by.** A control point's box is centred on where the exact
/// row has it.
#[test]
fn a_row_over_a_box_pays_its_members_misses() {
    for (what, pose) in poses() {
        let at = |i: usize, by: f64| {
            let mut off = pose.clone();
            off.moved = Some((i, by));
            off
        };
        // Exact at `f64`, and the image of every member.
        let (carrier, exact) = (circle::<f64>(), pose.wall::<f64>());
        let picked = pick_arc_rim(&carrier, (0.0, pose.sweep), &exact, band());
        assert!(
            matches!(picked, Ok(Some(_))),
            "{what}: the exact row's image"
        );
        let certify = |i: usize, by: f64| {
            let f = Interval::from_f64;
            let (carrier, wall) = (circle::<Interval>(), boxed([&at(i, -by), &at(i, by)]));
            let image = pick_arc_rim(
                &circle::<Interval>(),
                (f(0.0), f(pose.sweep)),
                &pose.wall::<Interval>(),
                band(),
            );
            let image = image.unwrap().expect("the exact row's image");
            PcurveCache::certify(image, f(0.0), f(pose.sweep), &carrier, &wall, band())
        };
        for i in 1..3 * (pose.places.len() - 1) {
            let by = 0.01 * zero();
            let row = certify(i, by).unwrap_or_else(|e| panic!("{what}, point {i}: {e:?}"));
            for end in [-by, by] {
                let (_, miss) = at(i, end).whole::<f64>().expect("a member is certified");
                let envelope = Interval::envelope(&row);
                assert!(
                    miss > 1e-3 * zero() && envelope >= miss - 1e-15 * R,
                    "{what}, point {i}: envelope {envelope:e}, a member misses by {miss:e}"
                );
            }
        }
    }
}

/// **The bound over a box is the greatest miss of any member, and not a value
/// inside the box.** A line's row with its far end anywhere within `off` of
/// the line: the member at the box's middle misses by nothing, and the one at
/// its end by `off`.
#[test]
fn a_bound_over_a_box_is_its_greatest() {
    let (f, off) = (Interval::from_f64, 0.25);
    let at = |x, y| Point3::new(x, y, f(0.0));
    let knots = Knots::from(KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap());
    let row = geom::NurbsCurve3::new(
        knots.fixture_at(f),
        vec![
            at(f(0.0), f(0.0)),
            at(f(1.0), Interval::from_bounds(-off, off)),
        ],
        vec![f(1.0), f(1.0)],
    );
    let row = RowSpans::of(&row.unwrap()).expect("one span");
    let line = [at(f(0.0), f(0.0)), at(f(1.0), f(0.0))].map(|p| p - row.origin);
    let bound = row.distance(|_| Form::of(&line, vec![f(1.0), f(1.0)]));
    let greatest = bound.ends().expect("a certified bound").hi();
    assert!((off..off + 1e-12).contains(&greatest), "{greatest}");
}

/// **A joint's knot off its joint pays the chart's travel**, as a printed
/// knot is, and a row with no knot at a joint is not this arc's form.
#[test]
fn a_knot_off_its_joint_is_paid_and_a_missing_one_refused() {
    let (_, pose) = poses().swap_remove(1);
    let mut off = pose.clone();
    off.held[2] += 0.2 * zero() / (R * pose.sweep);
    for (scalar, got) in [
        ("f64", off.whole::<f64>()),
        ("interval", off.whole::<Interval>()),
    ] {
        let (envelope, miss) = got.unwrap_or_else(|e| panic!("at {scalar}: {e}"));
        assert!(
            miss > 1e-3 * zero() && envelope >= miss,
            "at {scalar}: envelope {envelope:e}, missed by {miss:e}"
        );
    }
    let mut far = pose;
    far.held[2] += 0.01;
    assert!(far.whole::<f64>().is_err());
}

/// **A straight row over another weight is certified, and pays its miss**:
/// the row of a loft's segment that is an arc in another section.
#[test]
fn a_line_over_another_weight_is_certified_and_pays_its_miss() {
    // `(a + u·(b − a))·W(u)` for `W = (1, 0.6, 1)`: a rational cubic.
    let (a, b, w) = ([0.0, 0.0], [R, 0.5 * R], [1.0, 0.6, 1.0]);
    let row = |moved: Option<(usize, f64)>| -> (Vec<[f64; 2]>, Vec<f64>) {
        let weight = [
            w[0],
            (w[0] + 2.0 * w[1]) / 3.0,
            (2.0 * w[1] + w[2]) / 3.0,
            w[2],
        ];
        let mut control: Vec<[f64; 2]> = (0..4)
            .map(|j| {
                core::array::from_fn(|c| {
                    let n = match j {
                        0 => w[0] * a[c],
                        1 => (w[0] * b[c] + 2.0 * w[1] * a[c]) / 3.0,
                        2 => (2.0 * w[1] * b[c] + w[2] * a[c]) / 3.0,
                        _ => w[2] * b[c],
                    };
                    n / weight[j]
                })
            })
            .collect();
        if let Some((i, by)) = moved {
            control[i][1] += by;
        }
        (control, weight.to_vec())
    };
    let bezier = || KnotVector::clamped([vec![0.0; 4], vec![1.0; 4]].concat(), 3).unwrap();
    fn certified<T: Scalar>(wall: &Surface<T>, a: [f64; 2], b: [f64; 2]) -> Result<f64, String> {
        let f = T::from_f64;
        let at = |p: [f64; 2]| Point3::new(f(p[0]), f(p[1]), f(0.0));
        let spec = crate::EdgeCurveSpec::line_between(at(a), at(b));
        let (carrier, span) = (spec.carrier, (spec.param_start, spec.param_end));
        let image = Pcurve::iso_row(T::zero(), (T::zero(), T::one()), span);
        PcurveCache::certify(image, span.0, span.1, &carrier, wall, band())
            .map(|c| T::envelope(&c))
            .map_err(|e| format!("{e:?}"))
    }
    let (control, weights) = row(None);
    for envelope in [
        certified::<f64>(&ruled(&control, &weights, bezier()), a, b),
        certified::<Interval>(&ruled(&control, &weights, bezier()), a, b),
    ] {
        let envelope = envelope.unwrap();
        assert!(envelope <= 1e-12 * R, "envelope {envelope:e}");
    }
    for i in 0..4 {
        let (control, weights) = row(Some((i, 0.5 * zero())));
        let wall = ruled::<f64>(&control, &weights, bezier());
        let miss = (0..=1000)
            .map(|j| f64::from(j) / 1000.0)
            .map(|u| {
                let on = Point3::new(a[0] + u * (b[0] - a[0]), a[1] + u * (b[1] - a[1]), 0.0);
                wall.eval(u, 0.0).distance(on)
            })
            .fold(0.0, f64::max);
        let envelope = certified(&wall, a, b).unwrap();
        assert!(
            miss > 0.1 * zero() && envelope >= miss - 1e-15 * R,
            "point {i}: envelope {envelope:e}, missed by {miss:e}"
        );
        let (control, weights) = row(Some((i, 1e3 * zero())));
        assert!(certified(&ruled::<f64>(&control, &weights, bezier()), a, b).is_err());
    }
}
