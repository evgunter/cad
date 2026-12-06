//! An ellipse arc's near reading from a point against the distance, and
//! the least semi-axis of two vectors against a decimal-exact value.
//!
//! The distance oracle is written here and shares nothing with the cover
//! but the ellipse's data: the curve `c + A·cos t + B·sin t` sampled
//! densely and each sampled local least refined by golden section, so it
//! reads the distance from above by a few ulps of its coordinates.

use core::f64::consts::TAU;

use geom_core::spline::SpanLocate;
use geom_core::{Bounds, Interval, Point3, Real, Size, Vec3};
use test_utils::fuzz;

use super::super::{Cover, EllipseGauge, ParamWindow, Site, semi_axes};
use crate::{Curve3, Ellipse, Frame};

fn iv(x: f64) -> Interval {
    Interval::from_f64(x)
}
fn ipt(p: Point3<f64>) -> Point3<Interval> {
    p.map(iv)
}
fn ivec(v: Vec3<f64>) -> Vec3<Interval> {
    v.map(iv)
}

/// The least of `f` over `[lo, hi]`: `n` samples, each sampled local
/// least (an end among them) refined by golden section within its
/// neighbours.
fn least_of(f: impl Fn(f64) -> f64, (lo, hi): (f64, f64), n: usize) -> f64 {
    let t = |k: usize| lo + (hi - lo) * (k as f64) / (n as f64);
    let at: Vec<f64> = (0..=n).map(|k| f(t(k))).collect();
    let mut least = at.iter().copied().fold(f64::INFINITY, f64::min);
    for k in 0..=n {
        let (before, after) = (k.saturating_sub(1), (k + 1).min(n));
        if at[k] <= at[before] && at[k] <= at[after] {
            let (mut a, mut b) = (t(before), t(after));
            let g = 0.5 * (5f64.sqrt() - 1.0);
            for _ in 0..120 {
                let (x0, x1) = (b - g * (b - a), a + g * (b - a));
                if f(x0) <= f(x1) {
                    b = x1;
                } else {
                    a = x0;
                }
            }
            least = least.min(f(0.5 * (a + b)));
        }
    }
    least
}

/// `c + A·cos t + B·sin t`.
#[derive(Clone, Copy, Debug)]
struct Oval {
    c: Point3<f64>,
    a: Vec3<f64>,
    b: Vec3<f64>,
}

impl Oval {
    fn at(&self, t: f64) -> Point3<f64> {
        self.c + self.a * t.cos() + self.b * t.sin()
    }
    /// The distance from `p` to the arc over `window`, from above by a
    /// few ulps.
    fn distance(&self, p: Point3<f64>, window: (f64, f64)) -> f64 {
        least_of(|t| (p - self.at(t)).norm(), window, 4096)
    }
}

/// The two semi-axes of `A`, `B`, from Lagrange's determinant and the
/// Gram trace in exact integers: each coordinate is `m·2^e` exactly, read
/// at the least `e`, and the roots are taken 120 bits below it.
fn semi_axes_exact(a: Vec3<f64>, b: Vec3<f64>) -> (f64, f64) {
    use num_bigint::BigInt;
    use num_traits::ToPrimitive;
    let xs = [a.x, a.y, a.z, b.x, b.y, b.z];
    // `x = m·2^e`, `m` an integer of at most 53 bits.
    let decode = |x: f64| -> (i64, i32) {
        if x == 0.0 {
            return (0, i32::MAX);
        }
        let bits = x.abs().to_bits();
        let exp = ((bits >> 52) & 0x7ff) as i32;
        let frac = (bits & ((1u64 << 52) - 1)) as i64;
        let (m, e) = if exp == 0 {
            (frac, -1074)
        } else {
            (frac | (1 << 52), exp - 1075)
        };
        (if x < 0.0 { -m } else { m }, e)
    };
    let least = xs.iter().map(|&x| decode(x).1).min().expect("six");
    let big: Vec<BigInt> = xs
        .iter()
        .map(|&x| {
            let (m, e) = decode(x);
            if m == 0 {
                BigInt::from(0)
            } else {
                BigInt::from(m) << ((e - least) as usize)
            }
        })
        .collect();
    let (ax, ay, az, bx, by, bz) = (&big[0], &big[1], &big[2], &big[3], &big[4], &big[5]);
    let (cx, cy, cz) = (ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx);
    let det = &cx * &cx + &cy * &cy + &cz * &cz;
    let trace = ax * ax + ay * ay + az * az + bx * bx + by * by + bz * bz;
    // `λ± = (trace ± √(trace² − 4·det))/2`, at `2^(2·least)`, and
    // `σ² = det/λ+`; both shifted 240 bits before their roots.
    let disc: BigInt = (&trace * &trace - BigInt::from(4) * &det) << 480;
    let root = disc.sqrt() >> 240;
    let top_sq = (&trace + &root) / 2;
    let low_sq = (&det << 240) / &top_sq;
    let read = |x: BigInt| x.sqrt().to_f64().expect("finite") * 2f64.powi(least - 120);
    (read(top_sq << 240), read(low_sq))
}

/// **The least semi-axis is |A × B| over the greatest, which cancels on
/// neither a sheared nor a thin pair.** At `b/a` 1e-8 and 1e-9 with `B`
/// sheared by `3·A`, the mean less the discriminant's root reads the
/// least semi-axis 8.4× and 93× past the true one, and the Gram
/// determinant `xx·yy − xy²` over the greatest 5× and 59×; this reading
/// is within 1e-6 of it. Red if either cancelling form returns.
#[test]
fn the_least_semi_axis_holds_on_a_sheared_thin_pair() {
    let gram_low = |xx: f64, yy: f64, xy: f64| {
        let m = 0.5 * (xx + yy);
        (m - ((0.5 * (xx - yy)).powi(2) + xy * xy).sqrt())
            .max(0.0)
            .sqrt()
    };
    for (th, ph) in [(0.3, 0.2), (1.1, -0.7), (2.5, 0.9)] {
        for ratio in [1e-8, 1e-9] {
            let a = Vec3::new(
                f64::cos(th) * f64::cos(ph),
                f64::sin(th) * f64::cos(ph),
                f64::sin(ph),
            );
            let along = Vec3::new(-f64::sin(th), f64::cos(th), 0.0);
            let b = along * ratio + a * 3.0;
            let (top, low) = semi_axes(a, b);
            let (top_x, low_x) = semi_axes_exact(a, b);
            let (xx, yy, xy) = (a.norm_squared(), b.norm_squared(), a.dot(b));
            let old = gram_low(xx, yy, xy);
            let gram_det = ((xx * yy - xy * xy).max(0.0) / (top * top)).sqrt();
            assert!(
                (top - top_x).abs() <= 1e-15 * top_x && (low - low_x).abs() <= 1e-6 * low_x,
                "({th}, {ph}), b/a {ratio}: semi_axes reads ({top:e}, {low:e}) against ({top_x:e}, {low_x:e})"
            );
            // Witnesses that the row can see the defect it guards: both
            // other forms are past the truth here.
            assert!(
                (old - low_x).abs() > 0.1 * low_x && (gram_det - low_x).abs() > 0.1 * low_x,
                "({th}, {ph}), b/a {ratio}: the cancelling forms read {old:e} and {gram_det:e} against {low_x:e}"
            );
            let ilow = semi_axes(ivec(a), ivec(b)).1;
            assert!(
                ilow.lo() <= low_x && low_x <= ilow.hi(),
                "({th}, {ph}), b/a {ratio}: the enclosure {ilow:?} misses {low_x:e}"
            );
        }
    }
}

/// An ellipse of semi-axes `(a, b)` on the frame at `o` with normal `n`
/// and `u_ref` toward `u`: held at its centre, or on its arc at
/// `o + u·a` (so centred at `o` either way), at `f64` and at `Interval`,
/// with its oracle on the `f64` data.
fn ellipse(
    o: Point3<f64>,
    n: Vec3<f64>,
    u: Vec3<f64>,
    (a, b): (f64, f64),
    on_arc: bool,
) -> (Curve3<f64>, Curve3<Interval>, Oval) {
    let frame = Frame::new(o, n, u);
    let (uu, vv) = (frame.u_ref(), frame.v_ref());
    let size = |x: f64| Size::fixture(x);
    let isize = |x: f64| Size::fixture(iv(x));
    if on_arc {
        let anchor = o + uu * a;
        let e = Ellipse::anchored(anchor, n, u, size(a), size(b));
        let ie = Ellipse::anchored(ipt(anchor), ivec(n), ivec(u), isize(a), isize(b));
        let oval = Oval {
            c: anchor - e.u_ref() * a,
            a: e.u_ref() * a,
            b: e.axis().normalize().cross(e.u_ref()) * b,
        };
        (Curve3::Ellipse(e), Curve3::Ellipse(ie), oval)
    } else {
        let iframe = Frame::new(ipt(o), ivec(n), ivec(u));
        let e = Ellipse::new(frame, size(a), size(b));
        let ie = Ellipse::new(iframe, isize(a), isize(b));
        let oval = Oval {
            c: o,
            a: uu * a,
            b: vv * b,
        };
        (Curve3::Ellipse(e), Curve3::Ellipse(ie), oval)
    }
}

/// The near reading of `curve` over `window` from `p`: its cover's, and
/// the least of its pieces' over the window cut in eight.
fn nears<T: SpanLocate>(curve: &Curve3<T>, (lo, hi): (T, T), p: Point3<T>) -> (T, T) {
    let cover = curve.cover_over(ParamWindow::new(lo, hi)).expect("a cover");
    let cuts: Vec<ParamWindow<T>> = (0..8)
        .map(|k| {
            let at = |j: usize| lo + (hi - lo) * T::from_f64(j as f64 / 8.0);
            ParamWindow::new(at(k), at(k + 1))
        })
        .collect();
    let pieces = curve
        .pieces_over(&cuts)
        .nearest_from(&Site::Point(p))
        .into_iter()
        .map(|n| n.expect("a piece's cover"))
        .reduce(|x, y| x.min(y))
        .expect("eight pieces");
    (cover.distance_range(&Site::Point(p)).0, pieces)
}

/// **The row's point: between the semi-axes, 0.836 off the ellipse.**
/// The ellipse of semi-axes 5.88 and 1 read from `(0, 1.836)`, 0.836
/// above its minor vertex, read zero through its annulus; its gauge reads
/// the distance exactly there (`σ = 1`, `g = 1.836`). Held at its centre
/// and on its arc, through the cover and its pieces, at `f64` and at
/// `Interval`'s low end: above zero, at most the distance and at least
/// `0.836·(1 − 10⁻¹²)`. Red if the gauge leaves either cover.
#[test]
fn a_point_between_the_semi_axes_reads_its_distance() {
    let o = Point3::new(0.0, 0.0, 0.0);
    let (n, u) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    let p = Point3::new(0.0, 1.836, 0.0);
    for on_arc in [false, true] {
        let (e, ie, oval) = ellipse(o, n, u, (5.88, 1.0), on_arc);
        let truth = oval.distance(p, (0.0, TAU));
        assert!((truth - 0.836).abs() < 1e-12, "the oracle reads {truth}");
        let (cover, pieces) = nears(&e, (0.0, TAU), p);
        let (icover, ipieces) = nears(&ie, (iv(0.0), iv(TAU)), ipt(p));
        for (what, read) in [
            ("f64 cover", cover),
            ("f64 pieces", pieces),
            ("Interval cover", icover.lo()),
            ("Interval pieces", ipieces.lo()),
        ] {
            assert!(
                read >= 0.836 * (1.0 - 1e-12) && read <= truth + 1e-12,
                "held on its arc: {on_arc}, the {what} reads {read} against {truth}"
            );
        }
    }
}

/// **An ellipse arc's near reading from a point is under the distance and
/// within `σ/σ_max` of it.** Random ellipses (near circles, `a/b − 1`
/// down to `10⁻¹²`; thin ones, `b/a` down to `10⁻⁹`; ordinary) in random
/// frames, held at their centres or on their arcs, over random windows,
/// and points inside, between the semi-axes, outside, beside the curve
/// and off the plane. Each reading (the cover's and the least of eight
/// pieces', at `f64` and at `Interval`'s low end) is at most the distance
/// to the arc, plus `10⁻¹²·(a + |p − c| + |c|)` of rounding (the
/// coordinates' own scale), and at least
/// `(b/a)·(1 − 10⁻⁹)` of the distance to the whole ellipse less that
/// rounding. Red if a reading passes the distance, or falls below the
/// factor (the gauge dropped, read on the greater semi-axis, or `|1 − g|`
/// clamped on one side). Shape 1, on `CAD_FUZZ_SEED`.
#[test]
fn an_arcs_near_reading_is_under_the_distance_and_within_its_factor() {
    let mut rng = fuzz::start("cover::arc_near_reading_against_the_distance");
    let unit = |rng: &mut fuzz::Rng| loop {
        let w = Vec3::new(
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
            rng.range(-1.0, 1.0),
        );
        if w.norm() > 0.2 && w.norm() < 1.0 {
            return w.normalize();
        }
    };
    for case in 0..fuzz::scaled(24) {
        let a = rng.log_uniform(0.05, 20.0);
        let b = match case % 3 {
            0 => a / (1.0 + rng.log_uniform(1e-12, 1e-3)),
            1 => a * rng.log_uniform(1e-9, 1e-2),
            _ => a * rng.range(0.2, 1.0),
        };
        let o = Point3::new(
            rng.range(-50.0, 50.0),
            rng.range(-50.0, 50.0),
            rng.range(-50.0, 50.0),
        );
        let (n, u) = (unit(&mut rng), unit(&mut rng));
        let on_arc = rng.below(2) == 0;
        let (e, ie, oval) = ellipse(o, n, u, (a, b), on_arc);
        let window = if rng.below(3) == 0 {
            (0.0, TAU)
        } else {
            let lo = rng.range(-TAU, TAU);
            (lo, lo + rng.range(0.1, TAU))
        };
        let (dir_u, dir_v) = (oval.a / a, oval.b / b);
        let normal = dir_u.cross(dir_v);
        let point = |s: f64, t: f64, h: f64| oval.c + oval.a * s + oval.b * t + normal * h;
        let lean = rng.range(0.0, TAU);
        let (cos, sin) = (lean.cos(), lean.sin());
        let sites = [
            (
                "inside",
                point(rng.range(0.0, 0.95) * cos, rng.range(0.0, 0.95) * sin, 0.0),
            ),
            ("between the semi-axes", {
                let rho = rng.range(b, a);
                oval.c + (dir_u * cos + dir_v * sin) * rho
            }),
            ("outside", {
                let r = rng.range(1.05, 3.0);
                point(r * cos, r * sin, 0.0)
            }),
            ("beside the curve", {
                let r = 1.0 + rng.range(-1.0, 1.0) * rng.log_uniform(1e-9, 1e-4);
                point(r * cos, r * sin, 0.0)
            }),
            ("off the plane", {
                let r = rng.range(0.0, 2.0);
                point(r * cos, r * sin, a * rng.range(-1.0, 1.0))
            }),
        ];
        for (what, p) in sites {
            let to_arc = oval.distance(p, window);
            let to_whole = oval.distance(p, (0.0, TAU));
            let slack = 1e-12 * (a + (p - oval.c).norm() + (oval.c - Point3::origin()).norm());
            let floor = (b / a) * (1.0 - 1e-9) * to_whole - slack;
            let (cover, pieces) = nears(&e, window, p);
            let (icover, ipieces) = nears(&ie, (iv(window.0), iv(window.1)), ipt(p));
            for (reading, read) in [
                ("f64 cover", cover),
                ("f64 pieces", pieces),
                ("Interval cover", icover.lo()),
                ("Interval pieces", ipieces.lo()),
            ] {
                assert!(
                    read <= to_arc + slack && read >= floor,
                    "case {case}, a {a:e}, b {b:e}, held on its arc: {on_arc}, window {window:?}, \
                     {what}: the {reading} reads {read:e}, the distance {to_arc:e} (to the whole \
                     ellipse {to_whole:e}, floor {floor:e}); {}",
                    fuzz::replay()
                );
            }
        }
    }
}

/// **The gauge is under the distance on sheared conjugate diameters, and
/// within `σ/σ_max` of it.** `A` and `B` any two independent vectors (no
/// carrier hands the cover a sheared pair; [`EllipseGauge::new`] takes
/// one), `B` sheared along `A` by up to 3 and `|B⊥|/|A|` down to `10⁻⁹`,
/// the semi-axes decimal-exact: at `Interval`'s low end the reading is at
/// most the distance plus `10⁻¹²·(|A| + |B| + |p − c|)`, and at `f64` plus
/// that scaled by the pair's condition `|A|·|B|/|A × B|`, which tilts the
/// computed plane by that many ulps (up to `10⁸` here; `1` for the
/// orthogonal pair every carrier hands over); each at least
/// `(σ/σ_max)·(1 − 10⁻⁷)` of it less its slack. Shape 1.
#[test]
fn the_gauge_holds_on_sheared_conjugate_diameters() {
    let mut rng = fuzz::start("cover::gauge_on_sheared_diameters");
    for case in 0..fuzz::scaled(40) {
        let th = rng.range(0.0, TAU);
        let ph = rng.range(-1.5, 1.5);
        let a = Vec3::new(th.cos() * ph.cos(), th.sin() * ph.cos(), ph.sin())
            * rng.log_uniform(0.1, 10.0);
        let across = Vec3::new(-th.sin(), th.cos(), 0.0) * a.norm();
        let b = across * rng.log_uniform(1e-9, 1.0) + a * rng.range(-3.0, 3.0);
        let c = Point3::new(
            rng.range(-5.0, 5.0),
            rng.range(-5.0, 5.0),
            rng.range(-5.0, 5.0),
        );
        let oval = Oval { c, a, b };
        let (top, low) = semi_axes_exact(a, b);
        let gauge = EllipseGauge::new(c, a, b);
        let igauge = EllipseGauge::new(ipt(c), ivec(a), ivec(b));
        let normal = a.cross(b).normalize();
        let (s, t) = (rng.range(-2.5, 2.5), rng.range(-2.5, 2.5));
        let h = if rng.below(2) == 0 {
            0.0
        } else {
            top * rng.range(-1.0, 1.0)
        };
        let p = c + a * s + b * t + normal * h;
        let truth = oval.distance(p, (0.0, TAU));
        let slack = 1e-12 * (a.norm() + b.norm() + (p - c).norm());
        let condition = a.norm() * b.norm() / a.cross(b).norm();
        for (what, read, slack) in [
            ("f64", gauge.distance_below(p), slack * condition),
            ("Interval", igauge.distance_below(ipt(p)).lo(), slack),
        ] {
            assert!(
                read <= truth + slack && read >= (low / top) * (1.0 - 1e-7) * truth - slack,
                "case {case}, σ {low:e}, σ_max {top:e}, at ({s}, {t}): the {what} gauge reads \
                 {read:e} against {truth:e}; {}",
                fuzz::replay()
            );
        }
    }
}

/// **The anchored cover's near reading is the greater of two live
/// bounds.** The whole-turn ellipse of semi-axes 5.88 and 1 held on its
/// arc reads its centre 1 from it, the minor semi-axis, where its chords
/// less their bulges read zero. And off a short window's end, beside the
/// ellipse but past the arc, the chords read the distance to the arc's
/// end while the gauge reads about the distance to the ellipse, a
/// hundredth of it: the cover reads the chords'. Red if the gauge
/// replaces the chords' reading, or is not joined to it.
#[test]
fn an_anchored_covers_near_reading_is_the_greater_of_its_chords_and_its_gauge() {
    let o = Point3::new(0.0, 0.0, 0.0);
    let (n, u) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    let (e, ie, oval) = ellipse(o, n, u, (5.88, 1.0), true);
    let (centre, _) = nears(&e, (0.0, TAU), o);
    let (icentre, _) = nears(&ie, (iv(0.0), iv(TAU)), ipt(o));
    assert!(
        (centre - 1.0).abs() < 1e-12 && icentre.lo() <= 1.0 && icentre.lo() > 1.0 - 1e-9,
        "the centre of the anchored ellipse reads {centre} ({icentre:?}) against 1"
    );
    // The window `[0, 0.2]`; the site 0.01 outside the ellipse at `t = 1.5`.
    let window = (0.0, 0.2);
    let beside = oval.at(1.5) + (oval.at(1.5) - o).normalize() * 0.01;
    let cover = e
        .cover_over(ParamWindow::new(window.0, window.1))
        .expect("a cover");
    let read = cover.distance_range(&Site::Point(beside)).0;
    let gauge = match &e {
        Curve3::Ellipse(el) => el.gauge().distance_below(beside),
        _ => unreachable!("an ellipse"),
    };
    let to_arc = oval.distance(beside, window);
    assert!(
        gauge < 0.011 && read > 10.0 * gauge && read <= to_arc + 1e-12 && read > 0.5 * to_arc,
        "beside the ellipse past the arc: the cover reads {read}, its gauge {gauge}, the arc \
         stands {to_arc}"
    );
}

/// **A degenerate ellipse's gauge reads zero, never a NaN.** Semi-axes 2
/// and 0 (a segment) and 0 and 0 (a point): the gauge's determinant is
/// zero, and it reads 0, a bound from below; the cover reads its annulus
/// as before, a number at most the distance (the segment stands 5 off,
/// its annulus reads `√17 ≈ 4.12`, the point's exactly), at `f64` and at
/// `Interval`. Red if the guard goes: the foot's coordinates divide by
/// zero and the near reading is NaN, which a reader would refuse on or
/// clear past.
#[test]
fn a_degenerate_ellipse_reads_its_own_distance_and_no_nan() {
    let o = Point3::new(1.0, -2.0, 0.5);
    let frame = Frame::new(o, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    let iframe = Frame::new(
        ipt(o),
        ivec(Vec3::new(0.0, 0.0, 1.0)),
        ivec(Vec3::new(1.0, 0.0, 0.0)),
    );
    let p = o + Vec3::new(0.5, 3.0, 4.0);
    let annulus = (16.0f64 + ((0.25f64 + 9.0).sqrt() - 2.0).powi(2)).sqrt();
    for (semi, want) in [
        ((2.0, 0.0), annulus),
        ((0.0, 0.0), (0.25f64 + 9.0 + 16.0).sqrt()),
    ] {
        let gauge = EllipseGauge::new(o, frame.u_ref() * semi.0, frame.v_ref() * semi.1);
        assert_eq!(gauge.distance_below(p), 0.0, "{semi:?}: the gauge");
        let cover = Cover::arc(&frame, semi, ParamWindow::new(0.0, TAU)).expect("a cover");
        let near = cover.distance_range(&Site::Point(p)).0;
        let icover = Cover::arc(
            &iframe,
            (iv(semi.0), iv(semi.1)),
            ParamWindow::new(iv(0.0), iv(TAU)),
        )
        .expect("a cover");
        let inear = icover.distance_range(&Site::Point(ipt(p))).0;
        assert!(
            (near - want).abs() < 1e-12 && inear.lo() <= want && inear.lo() > want - 1e-9,
            "{semi:?}: the cover reads {near} ({inear:?}) against {want}"
        );
    }
}

/// **A circle's and a line site's readings are the closed forms**: the
/// circle of radius 2 read from a point off its plane, and the ellipse of
/// semi-axes 3 and 1 read from the line through its centre along its
/// normal, which stands 1 from it. The gauge adds nothing to either.
#[test]
fn a_circle_and_a_line_site_read_their_closed_forms() {
    let o = Point3::new(0.0, 0.0, 0.0);
    let frame = Frame::new(o, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    let circle = Cover::arc(&frame, (2.0, 2.0), ParamWindow::new(0.0, TAU)).expect("a cover");
    let p = Point3::new(0.5, 0.0, 1.0);
    let near = circle.distance_range(&Site::Point(p)).0;
    let want = (1.5f64 * 1.5 + 1.0).sqrt();
    assert!(
        (near - want).abs() < 1e-15,
        "the circle reads {near} against {want}"
    );
    let oval = Cover::arc(&frame, (3.0, 1.0), ParamWindow::new(0.0, TAU)).expect("a cover");
    let axis = crate::Line {
        origin: o,
        dir: geom_core::UnitVec3::squared(Vec3::new(0.0, 0.0, 1.0)),
    };
    let (line_near, _) = oval.distance_range(&Site::Line(axis));
    assert!(
        (line_near - 1.0).abs() < 1e-15,
        "the line site reads {line_near} against 1"
    );
}

/// REVIEW PROBE B: a circle so small its Gram determinant is subnormal.
#[test]
fn review_probe_b_subnormal_determinant() {
    let o = Point3::new(0.0, 0.0, 0.0);
    let frame = Frame::new(o, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
    for r in [1e-70, 1e-76, 1e-78, 1e-80, 3e-81, 1e-81] {
        for p in [Point3::new(0.6, 0.8, 0.0), Point3::new(0.3, -0.4, 1.2)] {
            let truth = (p - o).norm();
            let g = EllipseGauge::new(o, frame.u_ref() * r, frame.v_ref() * r).distance_below(p);
            let cover = Cover::arc(&frame, (r, r), ParamWindow::new(0.0, TAU)).expect("a cover");
            let near = cover.distance_range(&Site::Point(p)).0;
            let tube = Cover::torus(&frame, r, 0.25).expect("a torus");
            let tnear = tube.distance_range(&Site::Point(p)).0;
            println!(
                "PROBE-B r={r:e} p={p:?}: gauge {g:.17e}, cover near {near:.17e}, truth {truth:.17e}, over-read {:+.3e}; torus(minor .25) near {tnear:.17e} vs {:.17e}: {:+.3e}",
                near - truth, truth - 0.25, tnear - (truth - 0.25)
            );
        }
    }
}

/// REVIEW PROBE C: the worst f64 over-read of the gauge on sheared pairs,
/// against the unscaled slack and the condition.
#[test]
fn review_probe_c_sheared_over_read() {
    let mut rng = fuzz::start("review::sheared");
    let mut worst = (0.0f64, 0.0, 0.0, 0.0);
    for _ in 0..4000 {
        let th = rng.range(0.0, TAU);
        let ph = rng.range(-1.5, 1.5);
        let a = Vec3::new(th.cos() * ph.cos(), th.sin() * ph.cos(), ph.sin()) * rng.log_uniform(0.1, 10.0);
        let across = Vec3::new(-th.sin(), th.cos(), 0.0) * a.norm();
        let b = across * rng.log_uniform(1e-9, 1.0) + a * rng.range(-3.0, 3.0);
        let c = Point3::new(rng.range(-5.0, 5.0), rng.range(-5.0, 5.0), rng.range(-5.0, 5.0));
        let oval = Oval { c, a, b };
        let gauge = EllipseGauge::new(c, a, b);
        let normal = a.cross(b).normalize();
        let (s, t) = (rng.range(-2.5, 2.5), rng.range(-2.5, 2.5));
        let h = if rng.below(2) == 0 { 0.0 } else { a.norm() * rng.range(-1.0, 1.0) };
        let p = c + a * s + b * t + normal * h;
        let truth = least_of(|t| (p - oval.at(t)).norm(), (0.0, TAU), 512);
        let over = gauge.distance_below(p) - truth;
        let scale = a.norm() + b.norm() + (p - c).norm();
        let condition = a.norm() * b.norm() / a.cross(b).norm();
        if over / scale > worst.0 { worst = (over / scale, condition, over, truth); }
    }
    println!("PROBE-C worst f64 over-read/scale {:.3e} at condition {:.3e} (over-read {:.3e} m on a distance {:.3e})", worst.0, worst.1, worst.2, worst.3);
}

/// REVIEW PROBE E: one site read through different windows of one
/// arc-held ellipse (each gauge read from its own window's middle).
#[test]
fn review_probe_e_window_dependence() {
    let o = Point3::new(30.0, -20.0, 10.0);
    let (n, u) = (Vec3::new(1.0, 2.0, 2.0) / 3.0, Vec3::new(2.0, 1.0, -2.0) / 3.0);
    for (a, b) in [(5.88, 1.0), (2000.0, 1500.0), (2.0e5, 1.0e5)] {
        let (e, _, oval) = ellipse(o, n, u, (a, b), true);
        let el = match &e { Curve3::Ellipse(el) => *el, _ => unreachable!() };
        let mut spread = 0.0f64;
        let mut at = 0.0;
        for k in 0..200 {
            let t = 0.031 * f64::from(k);
            let p = oval.at(t) + (oval.at(t) - oval.c) * 0.37e-3 + oval.a.cross(oval.b).normalize() * 1e-4;
            let reads: Vec<f64> = [0.0, 0.5, 1.0, 2.0, 3.0, 4.5, 6.0].iter().map(|m| el.gauge_at(*m).distance_below(p)).collect();
            let (lo, hi) = reads.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), r| (l.min(*r), h.max(*r)));
            if hi - lo > spread { spread = hi - lo; at = lo; }
        }
        println!("PROBE-E a={a:e} b={b:e}: gauge_at base-point spread {spread:.3e} on a reading {at:.3e} = {:.1} ulps of a", spread / (f64::EPSILON * 0.5 * a));
    }
}

/// REVIEW PROBE F: a thin arc-held ellipse, whose gauge reads its
/// semi-axis vectors as differences of its points: sigma against b, and
/// the reading of a site half the minor semi-axis inside its minor vertex.
#[test]
fn review_probe_f_thin_arc_held_sigma() {
    for o in [Point3::new(0.0, 0.0, 0.0), Point3::new(30.0, -20.0, 10.0), Point3::new(3.0e4, -2.0e4, 1.0e4)] {
        let (n, u) = (Vec3::new(1.0, 2.0, 2.0) / 3.0, Vec3::new(2.0, 1.0, -2.0) / 3.0);
        for (a, b) in [(20.0, 2e-8), (20.0, 2e-5), (1.0, 0.5)] {
            let (e, ie, oval) = ellipse(o, n, u, (a, b), true);
            let (el, iel) = match (&e, &ie) { (Curve3::Ellipse(x), Curve3::Ellipse(y)) => (*x, *y), _ => unreachable!() };
            let sigma = el.gauge_at(1.0).sigma();
            let isigma = iel.gauge_at(iv(1.0)).sigma();
            let p = oval.c + oval.b * 0.5;
            let truth = 0.5 * b;
            let read = el.gauge_at(1.0).distance_below(p);
            let iread = iel.gauge_at(iv(1.0)).distance_below(ipt(p));
            println!("PROBE-F |o|={:.1e} a={a:e} b={b:e}: sigma/b - 1 = {:+.3e} (Interval [{:+.3e}, {:+.3e}]); reading/truth - 1 = {:+.3e} (abs {:+.3e}); Interval lo/truth - 1 = {:+.3e}",
                (o - Point3::origin()).norm(), sigma / b - 1.0, isigma.lo() / b - 1.0, isigma.hi() / b - 1.0, read / truth - 1.0, read - truth, iread.lo() / truth - 1.0);
        }
    }
}

/// REVIEW PROBE G: an Interval gauge whose determinant is not decided
/// (a minor semi-axis vector enclosed by a box reaching zero).
#[test]
fn review_probe_g_undecided_determinant() {
    let c = ipt(Point3::new(0.0, 0.0, 0.0));
    let a = ivec(Vec3::new(2.0, 0.0, 0.0));
    for hi in [1e-10, 1e-3] {
        let b = Vec3::new(iv(0.0), Interval::from_bounds(0.0, hi), iv(0.0));
        let g = EllipseGauge::new(c, a, b);
        let read = g.distance_below(ipt(Point3::new(0.5, 3.0, 4.0)));
        println!("PROBE-G b.y in [0, {hi:e}]: reading lo {:e} hi {:e} (debug {read:?})", read.lo(), read.hi());
        let frame = Frame::new(c, ivec(Vec3::new(0.0, 0.0, 1.0)), ivec(Vec3::new(1.0, 0.0, 0.0)));
        let cover = Cover::arc(&frame, (iv(2.0), Interval::from_bounds(0.0, hi)), ParamWindow::new(iv(0.0), iv(TAU))).expect("a cover");
        let near = cover.distance_range(&Site::Point(ipt(Point3::new(0.5, 3.0, 4.0)))).0;
        println!("PROBE-G   the cover's near: lo {:e} hi {:e} (debug {near:?})", near.lo(), near.hi());
    }
}
