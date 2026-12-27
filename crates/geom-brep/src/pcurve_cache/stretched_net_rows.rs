//! **A spline on an elliptic cylinder**: its image, read on the round wall
//! that the section stretches to ([`projected::form_frame`]), and what the
//! certificate reads of it back on the wall.
//!
//! The oracle is the wall itself: the image evaluated on its chart against
//! the curve, and a point's distance by the nearest point's own equation.

use core::f64::consts::TAU;
use std::sync::Arc;

use geom::{Frame, SectionAxes, Surface};
use geom_core::spline::KnotVector;
use geom_core::{Bounds as _, Interval, Point3, Tol, Vec3};
use test_utils::fuzz;

use super::projected::{self, Meters, Offset, distance_floor, project, projected_envelope};
use super::speed_rows::conic_arc;
use super::*;

/// A wall anywhere, its semi-axes `ratio` apart with either the longer.
fn wall(g: &mut fuzz::Rng, size: f64, ratio: f64) -> Surface<f64> {
    let unit = |g: &mut fuzz::Rng| loop {
        let v = Vec3::new(g.range(-1.0, 1.0), g.range(-1.0, 1.0), g.range(-1.0, 1.0));
        if (0.1..1.0).contains(&v.norm()) {
            return v.normalize();
        }
    };
    let axis = unit(g);
    let across = axis.cross(unit(g)).normalize();
    let (a, b) = if g.below(2) == 0 {
        (size * ratio, size)
    } else {
        (size, size * ratio)
    };
    let origin = Point3::origin() + unit(g) * (size * g.range(0.0, 5.0));
    Surface::EllipticCylinder {
        frame: Frame::new(origin, axis, across),
        section: SectionAxes::fixture(a, b, Tol::witness()),
    }
}

fn parts(wall: &Surface<f64>) -> (Frame<f64>, SectionAxes<f64>) {
    let Surface::EllipticCylinder { frame, section } = *wall else {
        unreachable!()
    };
    (frame, section)
}

/// A cubic of two spans whose controls stand within `off` of the wall, over
/// `turn` of the anomaly from `from`.
fn along(g: &mut fuzz::Rng, on: &Surface<f64>, (from, turn): (f64, f64), off: f64) -> Curve3<f64> {
    let (_, section) = parts(on);
    let rise = section.least() * g.range(-2.0, 2.0);
    let controls = (0..5)
        .map(|i| {
            let s = f64::from(i) / 4.0;
            let (u, v) = (from + turn * s, rise * s);
            on.eval(u, v) + on.normal(u, v) * g.range(-off, off)
        })
        .collect();
    let weights = (0..5).map(|_| g.range(0.8, 1.25)).collect();
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let knots = KnotVector::clamped(knots, 3).unwrap();
    Curve3::Nurbs(Arc::new(
        geom::NurbsCurve3::new(knots, controls, weights).unwrap(),
    ))
}

/// The incidence that the certificate reads of `curve`, its nominal
/// envelope's own term.
fn incidence(curve: &Curve3<f64>, on: &Surface<f64>, cuts: usize) -> (Pcurve<f64>, f64, f64) {
    let band = Band::linear(Tol::witness()).unwrap();
    let image = project(curve, None, on, band).unwrap();
    let pcurve = Pcurve::Projected(Box::new(image.clone()));
    let boxed = pcurve.chart_box(0.0, 1.0);
    let lane = Some(crate::FittedLane::<f64>::certified());
    let (terms, _) = projected_envelope(
        &image,
        0.0,
        1.0,
        &boxed,
        curve,
        on,
        band,
        lane,
        Parts::Each(cuts),
    )
    .unwrap();
    let incidence = terms.0[EnvelopeTerm::Incidence.slot()].hi();
    (pcurve, incidence, terms.total().hi())
}

/// The wall's nearest distance to `p`, by a scan of the section and
/// bisections of the nearest point's equation about its best place.
fn nearest(on: &Surface<f64>, p: Point3<f64>) -> f64 {
    let (frame, section) = parts(on);
    let w = p - frame.origin();
    let (x, y) = (w.dot(frame.u_ref()), w.dot(frame.v_ref()));
    let (a, b) = (section.semi_u(), section.semi_v());
    let far = |u: f64| (x - a * u.cos()).hypot(y - b * u.sin());
    let n = 720;
    let step = TAU / f64::from(n);
    let best = (0..n)
        .map(|i| f64::from(i) * step)
        .min_by(|&s, &t| far(s).total_cmp(&far(t)))
        .unwrap();
    let slope = |u: f64| (x - a * u.cos()) * a * u.sin() - (y - b * u.sin()) * b * u.cos();
    let (mut lo, mut hi) = (best - step, best + step);
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if slope(mid) < 0.0 { lo = mid } else { hi = mid }
    }
    far(0.5 * (lo + hi))
}

const RATIOS: [f64; 5] = [1.0, 1.3, 3.0, 10.0, 40.0];

/// **The certificate's bound holds of the wall, and is tight on it**: over
/// walls of any size and pose and curves that stray by up to the section's
/// sharpest bend, the image's point on the wall is never farther from the curve
/// than the incidence read, and the reading is no more than a quarter over the
/// farthest, at 256 parts to a span: across a part the most that a miss
/// comes back as is read off the part's hull, so what the reading is over by
/// falls with a part's length.
///
/// Mutants: the parts' miss kept at the round image's fails the second half,
/// ten times over at 10 to 1; every part's share read as the ratio of the
/// semi-axes fails the first; the section's two stretches exchanged puts the
/// image off the curve.
#[test]
fn the_incidence_read_bounds_the_wall_and_is_tight() {
    let mut g = fuzz::start("pcurve_cache::stretched_net::incidence");
    for case in 0..fuzz::scaled(60) {
        let ratio = RATIOS[g.below(5)];
        let size = 10_f64.powf(g.range(-2.0, 2.0));
        let on = wall(&mut g, size, ratio);
        let turn = g.range(0.05, 0.5) * if g.below(2) == 0 { 1.0 } else { -1.0 };
        let from = g.range(-TAU, TAU);
        let off = parts(&on).1.sharpest() * 10_f64.powf(g.range(-6.0, 0.0));
        let curve = along(&mut g, &on, (from, turn), off);
        let (image, read, whole) = incidence(&curve, &on, 256);
        let far = (0..=2048)
            .map(|i| {
                let t = f64::from(i) / 2048.0;
                let at = image.eval(t);
                on.eval(at.x, at.y).distance(curve.eval(t))
            })
            .fold(0.0, f64::max);
        let what =
            format!("case {case}: {ratio} to 1 at {size:e}, off {off:e}: {read:e} for {far:e}");
        let rounding = 1e-13 * size * ratio;
        assert!(read + rounding >= far, "unsound: {what}");
        assert!(whole >= read, "{what}");
        assert!(read <= 1.25 * far + rounding, "loose: {what}");
    }
}

/// **A curve on the wall may stand nearer the image's axis than its miss**:
/// off the flat side by `w` it is `w` times the stretch off the image. At
/// points strayed inward by `w` all round a section, none has its image nearer
/// the axis than [`projected::least_radial`] says, and the one off the end of
/// the shorter axis has it just there.
///
/// Mutant: the miss taken for the image's own.
#[test]
fn the_least_radial_holds_a_miss_across_the_flat_side() {
    let mut g = fuzz::start("pcurve_cache::stretched_net::radial");
    for case in 0..fuzz::scaled(60) {
        let ratio = RATIOS[g.below(5)];
        let on = wall(&mut g, 1.0, ratio);
        let (_, section) = parts(&on);
        let round = crate::RoundWall::of(&on).unwrap();
        let radius = section.greatest();
        let held = geom_core::Held::read;
        let w = section.least() * g.range(0.01, 0.9);
        let floor = projected::least_radial(
            (held(radius), Some(held(radius / section.least()))),
            held(w),
            held(0.0),
        );
        let floor = floor.ends().unwrap().lo();
        let least = (0..64)
            .map(|k| {
                let u = TAU * f64::from(k) / 64.0;
                let p = round.point(on.eval(u, 0.2) - on.normal(u, 0.2) * w);
                p.x.hypot(p.y)
            })
            .fold(f64::INFINITY, f64::min);
        let what = format!("case {case}: {ratio} to 1, {w} in: {least} against {floor}");
        assert!(floor <= least + 1e-12 * radius, "{what}");
        assert!(least - floor < 1e-9 * radius, "nowhere near: {what}");
    }
}

/// **A line beside a ruling is held by its image**, as a spline is: a line
/// that leans off a ruling and strays from it, by up to a hundredth of the
/// section's sharpest bend. Its image lies on the wall no farther from it than
/// the certificate's envelope says.
///
/// Mutant: a line given no lane on an elliptic wall ([`projected::has_lane`]).
#[test]
fn a_line_beside_a_ruling_is_held_by_its_image() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut g = fuzz::start("pcurve_cache::stretched_net::line");
    for case in 0..fuzz::scaled(60) {
        let ratio = RATIOS[g.below(5)];
        let on = wall(&mut g, 1.0, ratio);
        let u = g.range(-TAU, TAU);
        let off = parts(&on).1.sharpest() * 10_f64.powf(g.range(-6.0, -2.0));
        let (from, to) = (on.eval(u, 0.0), on.eval(u, 1.5));
        let (n, along) = (on.normal(u, 0.0), on.deriv_u(u, 0.0).normalize());
        let stray = |g: &mut fuzz::Rng| n * g.range(-off, off) + along * g.range(-off, off);
        let (from, to) = (from + stray(&mut g), to + stray(&mut g));
        let line = Curve3::line(from, geom_core::UnitVec3::squared(to - from));
        let span = (0.0, (to - from).norm());
        let image = project(&line, Some(span), &on, band).unwrap();
        let pcurve = Pcurve::Projected(Box::new(image.clone()));
        let (terms, _) = projected_envelope(
            &image,
            span.0,
            span.1,
            &pcurve.chart_box(span.0, span.1),
            &line,
            &on,
            band,
            Some(crate::FittedLane::<f64>::certified()),
            Parts::Each(1),
        )
        .unwrap();
        let far = (0..=64)
            .map(|i| {
                let t = span.1 * f64::from(i) / 64.0;
                let at = pcurve.eval(t);
                on.eval(at.x, at.y).distance(line.eval(t))
            })
            .fold(0.0, f64::max);
        let read = terms.total().hi();
        let what = format!("case {case}: {ratio} to 1, off {off:e}: {read:e} for {far:e}");
        assert!(read + 1e-13 * ratio >= far, "unsound: {what}");
        assert!(read <= 4.0 * ratio * off, "loose: {what}");
    }
}

/// **Two walls whose round images are one hold their own incidences**: one
/// image curve taken back to a wall of 8 to 1 and to one of 2 to 1 of the same
/// longer axis, powers of two, so that the image is the same to the last bit.
/// The second is read after the first, on the thread that keeps the first's
/// parts, and as it is read on a thread that keeps none.
///
/// Mutant: the parts' memo keyed without the second semi-axis
/// (`span_memo::key`), which hands the second wall the first's.
#[test]
fn walls_of_one_image_do_not_share_their_parts() {
    fn read(least: f64) -> f64 {
        let radius = |r| geom::Radius::fixture(r, Tol::witness());
        let on = Surface::EllipticCylinder {
            frame: Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            section: SectionAxes::new(radius(1.0), radius(least)),
        };
        // Off the wall on the image, across the flat side.
        let controls = (0..4)
            .map(|i| {
                let u = 1.2 + 0.2 * f64::from(i);
                let r = 1.0 + 0.01 * f64::from(i % 2);
                Point3::new(r * u.cos(), r * u.sin() * least, 0.1 * f64::from(i))
            })
            .collect();
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let curve = Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(knots, controls, vec![1.0; 4]).unwrap(),
        ));
        incidence(&curve, &on, 16).1
    }
    let alone = std::thread::spawn(|| read(0.5)).join().unwrap();
    let slender = read(0.125);
    let after = read(0.5);
    assert!(slender < 0.8 * alone, "{slender} and {alone}: one share");
    assert_eq!(after.to_bits(), alone.to_bits(), "{after} for {alone}");
}

/// **A plane section written as a spline images as the closed form does**:
/// the rational arcs of an oblique section, whose image runs the wall's
/// chart to the arc's own point within rounding, and whose certificate says
/// so.
#[test]
fn a_section_written_as_a_spline_is_its_closed_form() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut g = fuzz::start("pcurve_cache::stretched_net::section");
    for case in 0..fuzz::scaled(40) {
        let ratio = RATIOS[g.below(5)];
        let on = wall(&mut g, longer(case) / ratio, ratio);
        let (frame, section) = parts(&on);
        let (a, b) = (section.semi_u(), section.semi_v());
        let (rise, lean) = (g.range(-1.0, 1.0) * a, g.range(-1.0, 1.0) * b);
        let centre = frame.origin() + frame.axis() * g.range(-3.0, 3.0) - Point3::origin();
        let semi = (
            frame.u_ref() * a + frame.axis() * rise,
            frame.v_ref() * b + frame.axis() * lean,
        );
        let arc = conic_arc((centre, semi.0, semi.1), g.range(-TAU, TAU), 0.7, 3);
        let curve = Curve3::Nurbs(Arc::new(arc));
        let image = project(&curve, None, &on, band).unwrap();
        let lane = Some(crate::FittedLane::<f64>::certified());
        let row = PcurveCache::certify_projected(image, 0.0, 3.0, &curve, &on, band, lane).unwrap();
        let whole = 1e-13 * (section.greatest() + rise.abs() + lean.abs() + 10.0);
        assert!(row.certificate().envelope < whole, "case {case}: {row:?}");
        for i in 0..=30 {
            let t = f64::from(i) / 10.0;
            let (p, at) = (curve.eval(t), row.pcurve().eval(t));
            assert!(
                on.eval(at.x, at.y).distance(p) < whole,
                "case {case} at {t}"
            );
            // The anomaly is the section's own parameter.
            let (c, s) = section.unit_of(&frame, p - frame.origin());
            let turned = (at.x - s.atan2(c)) / TAU;
            assert!((turned - turned.round()).abs() < 1e-9, "case {case} at {t}");
        }
    }
}

/// The longer semi-axes of [`a_section_written_as_a_spline_is_its_closed_form`]'s
/// walls: at the least tolerance a longer one rounds past the band.
fn longer(case: usize) -> f64 {
    [0.03, 1.0, 20.0][case % 3]
}

/// **An elliptic wall of equal semi-axes is the round one's lane**: one
/// image and one incidence, to rounding.
#[test]
fn equal_semi_axes_read_as_the_round_wall() {
    let mut g = fuzz::start("pcurve_cache::stretched_net::round");
    for case in 0..fuzz::scaled(20) {
        let on = wall(&mut g, 1.5, 1.0);
        let (frame, section) = parts(&on);
        let round = Surface::Cylinder {
            frame,
            radius: section.radii().0,
        };
        let span = (g.range(-3.0, 3.0), g.range(0.1, 0.8));
        let curve = along(&mut g, &on, span, 1e-3);
        let (image, read, _) = incidence(&curve, &on, 16);
        let (own, want, _) = incidence(&curve, &round, 16);
        assert!(
            (read - want).abs() < 1e-14,
            "case {case}: {read:e} {want:e}"
        );
        for i in 0..=16 {
            let t = f64::from(i) / 16.0;
            assert!(image.eval(t).distance(own.eval(t)) < 1e-13, "case {case}");
        }
    }
}

/// **A point's floor is under its distance, and is the distance to first
/// order** wherever round the section it stands: over the flat side, where a
/// miss on the round image is the ratio of the semi-axes longer, and at the
/// sharp end, where it is the same. The range of its signed distance holds
/// it, on its own side.
///
/// Mutant: the floor taken by the image's divisor alone, at the most the
/// section stretches, is a tenth of the distance at the sharp end at 10 to 1.
#[test]
fn a_points_floor_is_under_its_distance_and_near_it() {
    let mut g = fuzz::start("pcurve_cache::stretched_net::floor");
    for case in 0..fuzz::scaled(400) {
        let ratio = RATIOS[g.below(5)];
        let size = 10_f64.powf(g.range(-2.0, 2.0));
        let on = wall(&mut g, size, ratio);
        let (_, section) = parts(&on);
        let u = match g.below(3) {
            0 => g.range(-TAU, TAU),
            1 => 0.0,
            _ => 0.25 * TAU,
        };
        let off = section.sharpest()
            * 10_f64.powf(g.range(-4.0, 0.5))
            * if g.below(2) == 0 { 1.0 } else { -0.1 };
        let p = on.eval(u, 0.3) + on.normal(u, 0.3) * off;
        let far = nearest(&on, p);
        let (origin, axes) = projected::form_frame(&on).unwrap();
        let at = axes.map(|e| Interval::from_f64((p - origin).dot(e)));
        let meters = Meters::of(&on, projected::Locus::Carrier, Interval::from_f64).unwrap();
        let Meters::Elliptic { round, .. } = meters else {
            panic!("{meters:?}")
        };
        let value = at[0].powi(2) + at[1].powi(2) - round.powi(2);
        let floor = distance_floor(meters, value, Vec3::new(at[0], at[1], at[2]));
        let what = format!(
            "case {case}: {ratio} to 1 at {size:e}, {off:e} off at {u}: {floor:e} for {far:e}"
        );
        let slack = 1e-12 * size * ratio;
        assert!(floor <= far + slack, "over: {what}");
        if off.abs() < 1e-2 * section.sharpest() {
            assert!(floor >= 0.95 * far - slack, "far under: {what}");
        }
        let rho = (at[0].powi(2) + at[1].powi(2)).sqrt();
        let signed = value / meters.signed_divisor(rho, at[2]).unwrap();
        let ends = signed.ends().unwrap();
        let own = far.copysign(off);
        assert!(
            ends.lo() <= own + slack && own - slack <= ends.hi(),
            "signed: {what}: {ends:?}"
        );
    }
}

/// **Limb 2 reads a spline against the wall**: one written on it lies on it,
/// one pushed off by a tenth of the section is a measured miss, whose floor is
/// under its distance and whose bound is over it, and near the farthest that
/// the curve stands from the wall along the axis's rays. Every other curve
/// runs by the section's flat side.
///
/// Mutant: a part's miss kept at the round image's.
#[test]
fn limb_two_reads_a_spline_against_the_wall() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut g = fuzz::start("pcurve_cache::stretched_net::limb");
    for case in 0..fuzz::scaled(30) {
        let ratio = RATIOS[g.below(5)];
        let on = wall(&mut g, 1.0, ratio);
        let (frame, section) = parts(&on);
        let (a, b) = (section.semi_u(), section.semi_v());
        for push in [0.0, 0.1] {
            let centre = frame.origin() - Point3::origin();
            let out = 1.0 + push;
            let semi = (frame.u_ref() * (a * out), frame.v_ref() * (b * out));
            let from = if g.below(2) == 0 {
                g.range(-TAU, TAU)
            } else {
                (if a > b { 0.25 * TAU } else { 0.0 }) - 0.2
            };
            let arc = conic_arc((centre, semi.0, semi.1), from, 0.2, 2);
            let curve = Curve3::Nurbs(Arc::new(arc));
            // The wall's point on a point's ray is the point's own angle's.
            let along_ray = (0..=100)
                .map(|i| from + 0.4 * f64::from(i) / 100.0)
                .map(|u| push * (a * u.cos()).hypot(b * u.sin()))
                .fold(0.0, f64::max);
            let read = limb2_offset_sup(&curve, (0.0, 2.0), &on, Limb2Locus::Face, band).unwrap();
            let far: Vec<f64> = (0..=200)
                .map(|i| nearest(&on, curve.eval(f64::from(i) / 100.0)))
                .collect();
            let most = far.iter().copied().fold(0.0, f64::max);
            match read.offset {
                Offset::Bound(bound, _) => {
                    assert!(
                        push == 0.0 && bound < 1e-12 * ratio,
                        "case {case}: {bound:e}"
                    );
                }
                Offset::Miss { floor, bound } => {
                    assert!(push > 0.0, "case {case}: {floor:e}");
                    assert!(
                        floor <= most * (1.0 + 1e-9),
                        "case {case}: {floor:e} {most:e}"
                    );
                    let bound = bound.unwrap();
                    assert!(bound * (1.0 + 1e-9) >= most, "case {case}");
                    assert!(
                        bound <= 1.1 * along_ray,
                        "case {case}: {bound:e} for {along_ray:e} along the rays"
                    );
                }
            }
        }
    }
}

/// **A conic and a line whose class is not shown take the same lane**: a plane
/// section projected is its closed-form image, and one pushed off the wall, or
/// a line turned off the ruling, is read no nearer the wall than it is, and no
/// farther than the section's stretch over that.
#[test]
fn a_conic_and_a_line_are_projected_on_the_round_image() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut g = fuzz::start("pcurve_cache::stretched_net::conic");
    for case in 0..fuzz::scaled(60) {
        let ratio = RATIOS[g.below(5)];
        let on = wall(&mut g, 1.0, ratio);
        let (frame, section) = parts(&on);
        let from = g.range(-3.0, 3.0);
        let push = [0.0, 1e-4, -1e-2][g.below(3)];
        let line = g.below(2) == 0;
        let (carrier, span) = if line {
            let (p, q) = (on.eval(from, 0.0), on.eval(from, 1.0));
            let (line, length) = geom::Line::chord(p, q + on.normal(from, 0.0) * push);
            (Curve3::Line(line), (0.0, length))
        } else {
            let swell = |x: f64| x * (1.0 + push);
            let grown = SectionAxes::fixture(
                swell(section.semi_u()),
                swell(section.semi_v()),
                Tol::witness(),
            );
            (Curve3::Ellipse(grown.ellipse(&frame)), (from, from + 1.0))
        };
        let image = project(&carrier, Some(span), &on, band).unwrap();
        let pcurve = Pcurve::Projected(Box::new(image.clone()));
        let boxed = pcurve.chart_box(span.0, span.1);
        let lane = Some(crate::FittedLane::<f64>::certified());
        let (terms, _) = projected_envelope(
            &image,
            span.0,
            span.1,
            &boxed,
            &carrier,
            &on,
            band,
            lane,
            Parts::ByTurn,
        )
        .unwrap();
        let read = terms.0[EnvelopeTerm::Incidence.slot()].hi();
        let far = (0..=512)
            .map(|i| {
                let t = span.0 + (span.1 - span.0) * f64::from(i) / 512.0;
                let at = pcurve.eval(t);
                on.eval(at.x, at.y).distance(carrier.eval(t))
            })
            .fold(0.0, f64::max);
        let what =
            format!("case {case}: {ratio} to 1, line {line}, {push:e}: {read:e} for {far:e}");
        let rounding = 1e-13 * ratio;
        assert!(read + rounding >= far, "unsound: {what}");
        assert!(read <= 1.1 * ratio * far + 10.0 * rounding, "loose: {what}");
        assert_eq!(push == 0.0, read < 1e-10, "{what}");
    }
}

/// **At an enclosure the image encloses the point's, and certifies**: a
/// section written as a spline, over walls and poses.
#[test]
fn an_enclosures_image_holds_the_points() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut g = fuzz::start("pcurve_cache::stretched_net::enclosure");
    for case in 0..fuzz::scaled(12) {
        let ratio = RATIOS[g.below(4)];
        let on = wall(&mut g, 1.0, ratio);
        let (frame, section) = parts(&on);
        let centre = frame.origin() - Point3::origin();
        let semi = (
            frame.u_ref() * section.semi_u() + frame.axis() * 0.3,
            frame.v_ref() * section.semi_v(),
        );
        let arc = conic_arc((centre, semi.0, semi.1), g.range(-TAU, TAU), 0.7, 2);
        let curve = Curve3::Nurbs(Arc::new(arc));
        let own = project(&curve, None, &on, band).unwrap();
        let on: Surface<Interval> = on.fixture_at(geom_core::lift::Embed);
        let curve: Curve3<Interval> = curve.fixture_at(geom_core::lift::Embed);
        let image = project(&curve, None, &on, band).unwrap();
        let at = Interval::from_f64;
        for i in 0..=16 {
            let t = f64::from(i) / 8.0;
            let (held, p) = (image.eval(at(t)), own.eval(t));
            for (held, x) in [(held.x, p.x), (held.y, p.y)] {
                let ends = held.ends().unwrap();
                assert!(
                    ends.lo() - 1e-13 <= x && x <= ends.hi() + 1e-13,
                    "case {case} at {t}: {x} in {ends:?}"
                );
                assert!(
                    ends.hi() - ends.lo() < 1e-10 * ratio,
                    "case {case}: {ends:?}"
                );
            }
        }
        let lane = Some(crate::FittedLane::<Interval>::certified());
        let row = PcurveCache::certify_projected(image, at(0.0), at(2.0), &curve, &on, band, lane)
            .unwrap_or_else(|e| panic!("case {case}: {e:?}"));
        assert!(row.certificate().envelope < 1e-11 * ratio, "case {case}");
    }
}
