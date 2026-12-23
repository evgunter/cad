//! Review rows of PR 9982, NEVER MERGED as they stand: a whole conic's
//! readings against the turn's window at any seam, and against points.
//! `a_whole_conics_support_over_a_box_by_where_it_is_held` and
//! `a_whole_conic_against_its_turn_at_another_seam` print the two findings;
//! `a_windows_crest_selection_is_the_old_ones_bit_for_bit`,
//! `a_whole_conics_readings_hold_its_points` and
//! `a_whole_patch_holds_its_points` are the claims that held.
#![allow(clippy::unwrap_used, clippy::print_stdout, clippy::float_cmp)]

use core::f64::consts::{PI, TAU};

use geom_core::{Bounds, Interval, Point3, Real, Size, Vec3};
use test_utils::fuzz::{self, Rng};

use super::super::{Cover, CoverSpan, ParamWindow, Site};
use super::{iv, ivec, unit};
use crate::curves::boxes::ArcWindow;
use crate::{Conic, Curve3, Ellipse, Frame};

/// The crest selection as it was written before `ArcWindow::at_crest`.
fn was<T: Real>((t0, t1): (T, T), p: T, q: T, held: T, beside: T) -> T {
    let half = T::from_f64(0.5);
    let (sin_m, cos_m) = ((t0 + t1) * half).sin_cos();
    let h = ((t1 - t0) * half).abs();
    let (cos_h, left) = (h.min(T::pi()).cos(), T::pi() - h);
    let tilt = (p.powi(2) + q.powi(2)).sqrt() * cos_h - (p * cos_m + q * sin_m);
    left.min(tilt).select_le_zero(held, beside)
}

#[test]
fn a_windows_crest_selection_is_the_old_ones_bit_for_bit() {
    let mut rng = fuzz::start("review::at_crest");
    let odd = [f64::NAN, f64::INFINITY, 0.0, -0.0, 1e-310, 1e200, TAU, PI];
    for case in 0..200_000 {
        let mut pick = |x: f64| {
            if rng.below(12) == 0 {
                odd[rng.below(8)]
            } else {
                x * (rng.unit() * 2.0 - 1.0)
            }
        };
        let t0 = pick(7.0);
        let t1 = if case % 3 == 0 { t0 + TAU } else { pick(7.0) };
        let (p, q, a, b) = (pick(3.0), pick(3.0), pick(1.0), pick(1.0));
        let new = ArcWindow::new(t0, t1).at_crest(p, q, a, b);
        assert_eq!(
            new.to_bits(),
            was((t0, t1), p, q, a, b).to_bits(),
            "{t0} {t1} {p} {q} {a} {b}"
        );
        if [t0, t1, p, q, a, b].iter().all(|x| x.is_finite()) {
            let w = 1e-7;
            let b_ = |x: f64| Interval::from_bounds(x - w, x + w);
            let i = ArcWindow::new(b_(t0), b_(t1)).at_crest(b_(p), b_(q), b_(a), b_(b));
            let o = was((b_(t0), b_(t1)), b_(p), b_(q), b_(a), b_(b));
            assert_eq!(
                (i.lo().to_bits(), i.hi().to_bits()),
                (o.lo().to_bits(), o.hi().to_bits())
            );
        }
    }
}

#[test]
fn a_whole_turns_poison_is_not_dropped() {
    for (p, q) in [(f64::NAN, 1.0), (1.0, f64::NAN)] {
        let (lo, hi) = ArcWindow::whole().extent(0.0, p, q);
        assert!(lo.is_nan() && hi.is_nan());
    }
    let frame = Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let c = Cover::arc(&frame, (1.0, 1.0), CoverSpan::Whole).unwrap();
    for bad in [
        Point3::new(f64::NAN, 1.0, 0.0),
        Point3::new(0.0, 1.0, f64::NAN),
    ] {
        let (n, f) = c.distance_range(&Site::Point(bad));
        println!("poison site {bad:?}: near {n} far {f}");
        assert!(n.is_nan() && f.is_nan());
    }
}

/// One conic: its carrier at both scalars, and its scale.
fn conic(rng: &mut Rng, kind: usize) -> (Curve3<f64>, Curve3<Interval>, f64, Point3<f64>) {
    let s = rng.log_uniform(1e-6, 1e3);
    let (a, b) = match kind {
        0 => (s, s),
        _ => (s, s * [0.05, 0.3, 0.7, 1.0, 1.4, 5.0][rng.below(6)]),
    };
    let (axis, toward) = (unit(rng), unit(rng));
    let at = Point3::origin() + unit(rng) * (s * rng.range(0.0, 3.0));
    let size = Size::fixture;
    let k = match kind {
        2 => Curve3::Ellipse(Ellipse::anchored(at, axis, toward, size(a), size(b))),
        0 => Curve3::Circle(crate::Circle::new(
            Frame::new(at, axis, axis.cross(toward).normalize()),
            size(a),
        )),
        _ => Curve3::Ellipse(Ellipse::new(
            Frame::new(at, axis, axis.cross(toward).normalize()),
            size(a),
            size(b),
        )),
    };
    let ik = k.fixture_at(geom_core::lift::Stated(iv));
    (k, ik, a.max(b), at)
}

/// Every point of the conic lies in its whole cover's support and
/// distances, at `f64` to rounding and over a box at `Interval`.
#[test]
fn a_whole_conics_readings_hold_its_points() {
    let mut rng = fuzz::start("review::holds");
    let mut worst = [0.0f64; 3];
    for case in 0..6000 {
        let (k, ik, s, at) = conic(&mut rng, case % 3);
        let (c, ic) = (
            k.cover_over(CoverSpan::Whole).unwrap(),
            ik.cover_over(CoverSpan::Whole).unwrap(),
        );
        let q = at + unit(&mut rng) * (s * rng.range(0.0, 4.0));
        let w = s * [0.0, 1e-9, 1e-4][rng.below(3)];
        let boxed = |x: f64| Interval::from_bounds(x - w, x + w);
        let iq = Point3::new(boxed(q.x), boxed(q.y), boxed(q.z));
        let e = unit(&mut rng);
        let line = crate::Line {
            origin: q,
            dir: geom_core::UnitVec3::squared(e),
        };
        let (n, f) = c.distance_range(&Site::Point(q));
        let (ln, lf) = c.distance_range(&Site::Line(line));
        let (inn, iff) = ic.distance_range(&Site::Point(iq));
        let (h, ih) = (c.support(e), ic.support(ivec(e)));
        let (bc, br) = c.ball();
        for j in 0..64 {
            let p = k.eval(TAU * f64::from(j) / 64.0 + 0.013);
            let d = p.distance(q);
            let along = (p - q).dot(e);
            let dl = ((p - q) - e * along).norm();
            let slack = 64.0 * f64::EPSILON * (s + at.distance(Point3::origin()) + d);
            for (i, miss) in [n - d, d - f, (p - Point3::origin()).dot(e) - h]
                .into_iter()
                .enumerate()
            {
                worst[i] = worst[i].max(miss / slack);
            }
            assert!(
                n <= d + slack && d <= f + slack,
                "#{case} point: {n} {d} {f} slack {slack:e}"
            );
            assert!(
                ln <= dl + slack && dl <= lf + slack,
                "#{case} line: {ln} {dl} {lf}"
            );
            assert!(
                (p - Point3::origin()).dot(e) <= h + slack,
                "#{case} support"
            );
            assert!(
                (p - Point3::origin()).dot(e) <= ih.hi() + slack,
                "#{case} isupport"
            );
            assert!(p.distance(bc) <= br + slack, "#{case} ball");
            assert!(
                inn.lo() <= d + slack && d <= iff.hi() + slack,
                "#{case} box"
            );
        }
    }
    println!("worst miss over slack: {worst:?}");
}

/// The cover a whole turn from `t0` had before `CoverSpan`: a conic held
/// at its centre was its window's arc met with `[0, τ]`'s, one held on its
/// arc its window's alone.
fn before(k: &Curve3<f64>, t0: f64) -> Cover<f64> {
    use super::super::{Arc, Piece};
    let of = |frame: Frame<f64>, (semi_u, semi_v): (f64, f64)| {
        let piece = |lo: f64| {
            let span = ParamWindow::new(lo, lo + TAU).into();
            Cover::piece(Piece::Arc(Arc {
                frame,
                semi_u,
                semi_v,
                span,
            }))
        };
        piece(t0).meet(piece(0.0))
    };
    match k {
        Curve3::Circle(c) => of(c.frame(), c.semi_axes()),
        Curve3::Ellipse(e) => {
            let new = k.cover_over(ParamWindow::new(t0, t0 + TAU)).unwrap();
            if matches!(new.0, super::super::Node::Piece(Piece::HeldArc(_))) {
                new
            } else {
                of(e.frame(), e.semi_axes())
            }
        }
        _ => unreachable!(),
    }
}

/// How far the whole conic's readings stand from the turn's window's at
/// a seam elsewhere, which an edge read before.
#[test]
fn a_whole_conic_against_its_turn_at_another_seam() {
    let mut rng = fuzz::start("review::seam");
    for kind in 0..3 {
        // support, near, far (ratio), ball centre over the size
        let mut most = [0.0f64; 4];
        let mut at_vertex = 0.0f64;
        let mut by_line = [0.0f64; 2];
        let mut worst = String::new();
        for _ in 0..20_000 {
            let (k, _, s, at) = conic(&mut rng, kind);
            let t0 = rng.range(0.0, TAU);
            let whole = k.cover_over(CoverSpan::Whole).unwrap();
            let turn = before(&k, t0);
            let e = unit(&mut rng);
            let q = at + unit(&mut rng) * (s * rng.range(0.0, 4.0));
            let site = Site::Point(q);
            let ((n, f), (n0, f0)) = (whole.distance_range(&site), turn.distance_range(&site));
            let diffs = [
                (whole.support(e) - turn.support(e)).abs() / s,
                (n - n0).abs() / s,
                (f / f0 - 1.0).abs(),
                whole.ball().0.distance(turn.ball().0) / s,
            ];
            for (m, d) in most.iter_mut().zip(diffs) {
                *m = m.max(d);
            }
            let line = Site::Line(crate::Line {
                origin: q,
                dir: geom_core::UnitVec3::squared(unit(&mut rng)),
            });
            let ((ln, lf), (ln0, lf0)) = (whole.distance_range(&line), turn.distance_range(&line));
            by_line = [
                by_line[0].max((ln - ln0).abs() / s),
                by_line[1].max(lf / lf0 - 1.0),
            ];
            // From the edge's own vertex: what a corner's reach reads.
            let v = k.eval(t0);
            let (a, b) = (
                whole.distance_range(&Site::Point(v)).1,
                turn.distance_range(&Site::Point(v)).1,
            );
            if a / b - 1.0 > at_vertex {
                at_vertex = a / b - 1.0;
                let below = (0..9)
                    .map(|i| k.eval(t0 + TAU * f64::from(i) / 8.0).distance(v))
                    .fold(0.0, f64::max);
                worst = format!(
                    "t0 {t0:.3}, semi {:?}: whole {a:.4e}, window {b:.4e}, samples {below:.4e}",
                    match &k {
                        Curve3::Ellipse(x) => x.semi_axes(),
                        Curve3::Circle(x) => x.semi_axes(),
                        _ => unreachable!(),
                    }
                );
            }
        }
        println!(
            "kind {kind}: from a line, near {:e} far +{:e}",
            by_line[0], by_line[1]
        );
        println!(
            "kind {kind}: support {:e} near {:e} far-ratio {:e} ball-centre {:e}; far from the vertex +{at_vertex:e}: {worst}",
            most[0], most[1], most[2], most[3]
        );
    }
}

/// A torus patch, each angle whole or a window, holds its points.
#[test]
fn a_whole_patch_holds_its_points() {
    let mut rng = fuzz::start("review::patch");
    for case in 0..3000 {
        let s = rng.log_uniform(1e-6, 1e3);
        let (big, r) = (s * [0.0, 0.4, 1.0, 3.0][case % 4], s);
        let (axis, toward) = (unit(&mut rng), unit(&mut rng));
        let frame = Frame::new(
            Point3::origin() + unit(&mut rng) * s,
            axis,
            axis.cross(toward).normalize(),
        );
        let (u0, v0) = (rng.range(-7.0, 7.0), rng.range(-7.0, 7.0));
        let (du, dv) = (rng.range(0.0, TAU), rng.range(0.0, TAU));
        let which = rng.below(4);
        let u: CoverSpan<f64> = if which & 1 == 0 {
            CoverSpan::Whole
        } else {
            (u0, u0 + du).into()
        };
        let v: CoverSpan<f64> = if which & 2 == 0 {
            CoverSpan::Whole
        } else {
            (v0, v0 + dv).into()
        };
        let sign = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let c = Cover::patch(&frame, (big, sign * r), u, v).unwrap();
        let e = unit(&mut rng);
        let (h, q) = (c.support(e), frame.origin() + unit(&mut rng) * (3.0 * s));
        let (n, f) = c.distance_range(&Site::Point(q));
        for _ in 0..64 {
            let (a, b) = (
                if which & 1 == 0 {
                    rng.range(0.0, TAU)
                } else {
                    u0 + du * rng.unit()
                },
                if which & 2 == 0 {
                    rng.range(0.0, TAU)
                } else {
                    v0 + dv * rng.unit()
                },
            );
            let rho = frame.u_ref() * a.cos() + frame.v_ref() * a.sin();
            let p = frame.origin() + rho * (big + sign * r * b.cos()) + axis * (sign * r * b.sin());
            let slack = 1e-14 * (big + s);
            assert!(
                (p - Point3::origin()).dot(e) <= h + slack,
                "#{case} {which} support"
            );
            let d = p.distance(q);
            assert!(
                n <= d + slack && d <= f + slack,
                "#{case} {which}: {n} {d} {f}"
            );
        }
    }
}

/// Closed rims against planes, cylinders and each other: does any gap
/// classify differently by the window and by the whole circle?
#[test]
fn no_rims_gap_classifies_apart_from_its_windows() {
    let mut rng = fuzz::start("review::verdicts");
    let (mut flips, mut most) = (0, 0.0f64);
    let n = 400_000;
    for case in 0..n {
        let r = rng.log_uniform(1e-6, 1e3);
        let axis = unit(&mut rng);
        let u = axis.orthonormal_basis().0;
        let t = if case % 4 == 0 {
            0.0
        } else {
            10f64.powf(rng.range(-16.0, -3.0))
        };
        let to = if case % 2 == 0 { u } else { unit(&mut rng) };
        let d = (axis * t.cos() + (to - axis * to.dot(axis)) * t.sin()).normalize();
        let eps = [1e-12, 1e-9, 1e-6][case % 3];
        // The other body starts `gap` past the rim along `d`: on the
        // band's edges and beside them, and at random.
        let gap = eps * [0.0, 1.0, 10.0, rng.range(-12.0, 12.0)][rng.below(4)];
        let frame = Frame::new(Point3::origin(), axis, u);
        let rim = |span: CoverSpan<f64>, at: Point3<f64>, r: f64| {
            let k = Curve3::Circle(crate::Circle::new(
                Frame::new(at, frame.axis(), frame.u_ref()),
                Size::fixture(r),
            ));
            match span {
                CoverSpan::Whole => k.cover_over(span).unwrap(),
                CoverSpan::Window(w) => before(&k, w.lo),
            }
        };
        let seam = [0.0, rng.range(-7.0, 7.0)][case % 2];
        let window: CoverSpan<f64> = (seam, seam + TAU).into();
        let r2 = r * rng.range(0.2, 3.0);
        let at2 = frame.origin() + d * (gap + (r + r2) * axis.cross(d).norm());
        let level = r * axis.cross(d).norm() + gap;
        let read = |s: CoverSpan<f64>| {
            let a = rim(s, frame.origin(), r).range_along(d);
            let b = rim(s, at2, r2).range_along(d);
            [level - a.1, b.0 - a.1]
        };
        let sign = |g: f64| {
            if g.abs() <= eps {
                0
            } else if g > 10.0 * eps {
                1
            } else if g < -10.0 * eps {
                -1
            } else {
                2
            }
        };
        for (w, o) in read(CoverSpan::Whole).into_iter().zip(read(window)) {
            most = most.max((w - o).abs() / (r + r2));
            if sign(w) != sign(o) {
                flips += 1;
                if flips < 6 {
                    println!("flip: gap {gap:e} r {r:e} t {t:e} eps {eps:e}: {w:e} / {o:e}");
                }
            }
        }
    }
    println!(
        "{flips} of {} classify apart; most moved {most:e} of the size",
        2 * n
    );
}

/// A torus face's whole-turn channel as `topo` states it
/// (`PeriodicChartWindow::finish`: a constant window one turn and an ulp
/// wide): does the reader know it for a whole turn at `Interval`?
#[test]
fn a_chart_window_an_ulp_over_a_turn_reads_as_the_whole() {
    let mut rng = fuzz::start("review::turn_window");
    let turn = TAU.next_up();
    let (mut lost, n) = (0, 20_000);
    let mut widest = 0.0f64;
    for _ in 0..n {
        let from = rng.range(0.0, TAU);
        let to = (from + turn).next_up();
        let a = 1e-6;
        // The harmonic of a tilt toward the window's seam.
        let p = Interval::from_bounds(-a, a) * iv(from.cos());
        let q = Interval::from_bounds(-a, a) * iv(from.sin());
        let read = ArcWindow::new(iv(from), iv(to)).extent(iv(0.0), p, q).1;
        let whole = ArcWindow::whole().extent(iv(0.0), p, q).1;
        if read.lo() < whole.lo() - 1e-3 * a {
            lost += 1;
            widest = widest.max(whole.lo() - read.lo());
        }
    }
    println!("{lost} of {n} windows a turn and an ulp wide lose the bound, by up to {widest:e}");
}

/// Over a box of tilts toward the seam, how far a whole conic's support
/// falls under its centre's: held at its centre, and held on its arc.
#[test]
fn a_whole_conics_support_over_a_box_by_where_it_is_held() {
    let (z, x, o) = (Vec3::unit_z(), Vec3::unit_x(), Point3::origin());
    let size = Size::fixture;
    for (what, k) in [
        (
            "centre",
            Ellipse::new(Frame::new(o, z, x), size(2.0), size(1.0)),
        ),
        (
            "arc",
            Ellipse::anchored(o + x * 2.0, z, x, size(2.0), size(1.0)),
        ),
    ] {
        let ik = Curve3::Ellipse(k).fixture_at(geom_core::lift::Stated(iv));
        for a in [1e-6, 1e-3] {
            let d = Vec3::new(Interval::from_bounds(-a, a), iv(0.0), iv(-1.0));
            let s = ik.cover_over(CoverSpan::Whole).unwrap().support(d);
            let w = ik
                .cover_over(ParamWindow::new(iv(0.0), Interval::tau()))
                .unwrap()
                .support(d);
            println!(
                "held at its {what}, a {a:e}: whole [{:e}, {:e}] window [{:e}, {:e}]",
                s.lo(),
                s.hi(),
                w.lo(),
                w.hi()
            );
        }
    }
}

/// An arc `gap` of length short of its turn, covered whole: how much
/// nearer a site beside the gap reads, and how much farther the support.
#[test]
fn a_turn_short_by_the_band_moves_no_reading_past_half_of_it() {
    let mut rng = fuzz::start("review::almost");
    let mut most = [0.0f64; 2];
    for _ in 0..100_000 {
        let band = 1e-9;
        let r = band * rng.log_uniform(1.0, 1e6);
        let gap = band * rng.unit();
        let half = 0.5 * gap / r;
        let k = Curve3::Circle(crate::Circle::new(
            Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            Size::fixture(r),
        ));
        let whole = k.cover_over(CoverSpan::Whole).unwrap();
        let short = k.cover_over(ParamWindow::new(half, TAU - half)).unwrap();
        let t = rng.range(-2.0, 2.0) * half;
        let d = Vec3::new(t.cos(), t.sin(), 0.0);
        let q = Point3::origin() + d * (r + band * rng.range(-0.5, 12.0));
        let near = |c: &Cover<f64>| c.distance_range(&Site::Point(q)).0;
        most[0] = most[0].max((near(&short) - near(&whole)) / band);
        most[1] = most[1].max((whole.support(d) - short.support(d)) / band);
    }
    println!(
        "in bands: nearer by {:.3}, farther along by {:.3}",
        most[0], most[1]
    );
    assert!(most[0] < 0.51 && most[1] < 0.51);
}
