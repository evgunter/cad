//! **What a region is read by, on a loft's wall, an offset wall and a
//! screw's**: a region shown one-to-one meets no line of its direction
//! twice, one that folds is shown so by neither test, and a region is told
//! clear of a line by its own planes at the band's edge and not inside it.

use super::*;
use geom::surfaces::screw_fit::{fit_section, turn_spans, wall};
use geom::{Curve3, Frame as Axes, Screw, SweptByScrew};
use geom_core::spline::Knots;
use geom_core::{Tol, UnitVec3, WorkAllowance};
use test_utils::fuzz::{self, Rng};

test_utils::gated_to![
    "crates/geom-brep/src/curve_face/line_patch.rs",
    "crates/geom-brep/src/pcurve_cache/spline_incidence.rs",
    "crates/geom-brep/src/offset_fit.rs",
    "crates/geom/src/surfaces/screw_fit.rs",
];

fn one_span(degree: usize) -> Knots<f64> {
    let m = core::num::NonZeroUsize::new(degree + 1).unwrap();
    Knots::new(vec![(0.0, m), (1.0, m)], degree).unwrap()
}

/// The loft prism's twisted wall: flared along one side, straight along the
/// other.
fn loft() -> NurbsSurface<f64> {
    let control = [
        [1.0, -1.0, 0.0],
        [1.75, -1.0, 1.0],
        [1.0, -1.0, 2.0],
        [1.0, 1.0, 0.0],
        [1.0, 1.0, 1.0],
        [1.0, 1.0, 2.0],
    ]
    .map(|[x, y, z]| Point3::new(x, y, z));
    NurbsSurface::new(one_span(1), one_span(2), control.to_vec(), vec![1.0; 6]).unwrap()
}

/// The fit of a twisted dome moved off along its normals.
fn offset() -> NurbsSurface<f64> {
    let mut control = Vec::new();
    for i in 0..3 {
        for j in 0..3 {
            let (x, y) = (0.5 * f64::from(i), 0.5 * f64::from(j));
            let up = if i == 1 && j == 1 { 0.9 } else { 0.0 };
            control.push(Point3::new(x, y, up + 0.4 * x * y));
        }
    }
    let base = NurbsSurface::new(one_span(2), one_span(2), control, vec![1.0; 9]).unwrap();
    let band = Band::linear(Tol::witness()).unwrap();
    crate::offset_fit::fit_offset_at(&base, 0.05, 1.0e-6, band, WorkAllowance::ONE)
        .expect("the offset fits")
        .0
}

/// Three turns of an M6 thread's flank.
fn screw() -> NurbsSurface<f64> {
    flank().fit().clone()
}

fn flank() -> geom::ApproxSurface<f64> {
    let frame = Axes::new(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    );
    let (a, b) = (
        Point3::new(3.0e-3, 0.0, 1.25e-4),
        Point3::new(2.458_734_123e-3, 0.0, 4.375e-4),
    );
    let s = SweptByScrew {
        screw: Screw {
            frame,
            climb: 1.0e-3,
        },
        curve: Curve3::line(a, UnitVec3::squared(b - a)),
        span: (0.0, (b - a).norm()),
        rise: 3.0e-3,
    };
    let tol = Tol::witness();
    let section = fit_section(&s, tol).unwrap();
    let spans = turn_spans(&s.screw, s.rise, section.reach(), tol).unwrap();
    let spec = wall(&s, &section, spans).unwrap();
    geom::ApproxSurface::new(spec)
}

fn charts() -> [(&'static str, NurbsSurface<f64>); 3] {
    [("loft", loft()), ("offset", offset()), ("screw", screw())]
}

/// A walk of the whole chart about the line through `origin` along `dir`.
fn about_line(
    chart: &NurbsSurface<f64>,
    origin: Point3<f64>,
    dir: Vec3<f64>,
    band: Band,
) -> Walk<f64> {
    let line = geom::Line {
        origin,
        dir: UnitVec3::squared(dir),
    };
    let Cut { cells, pu, pv } = Cut::<f64>::of(chart, about(&line)).unwrap();
    let ((u0, u1), (v0, v1)) = domain(chart);
    Walk {
        frame: Frame::of(&line),
        span: (-10.0, 10.0),
        pu,
        pv,
        band,
        cut: cells,
        domain: [u0, u1, v0, v1],
    }
}

fn domain(chart: &NurbsSurface<f64>) -> ((f64, f64), (f64, f64)) {
    (
        chart.knot_values_u().domain(),
        chart.knot_values_v().domain(),
    )
}

/// A rectangle of the chart, across its knot lines or not: up to a whole
/// loft's or offset's wall, and up to a turn's worth of a screw's.
fn any_rect(rng: &mut Rng, chart: &NurbsSurface<f64>, most: f64) -> [f64; 4] {
    let (u, v) = domain(chart);
    let widest = most * (u.1 - u.0).max(v.1 - v.0);
    let mut run = |(lo, hi): (f64, f64)| {
        let long = rng.log_uniform(0.02 * widest, widest).min(hi - lo);
        let from = rng.range(lo, hi - long);
        (from, (from + long).min(hi))
    };
    let ((u0, u1), (v0, v1)) = (run(u), run(v));
    [u0, u1, v0, v1]
}

/// A direction leaning on the chart's tangent plane at `(u, v)` by up to a
/// right angle.
fn any_dir(rng: &mut Rng, chart: &NurbsSurface<f64>, (u, v): (f64, f64)) -> Vec3<f64> {
    let jet = chart.ders(u, v);
    let turn = rng.range(0.0, core::f64::consts::TAU);
    let n = jet.du.cross(jet.dv).normalize();
    let along = jet.du.normalize();
    let flat = along * turn.cos() + n.cross(along) * turn.sin();
    let lean = rng.log_uniform(1.0e-3, 1.5);
    flat * lean.cos() + n * lean.sin()
}

fn within(rng: &mut Rng, [u0, u1, v0, v1]: [f64; 4]) -> (f64, f64) {
    (rng.range(u0, u1), rng.range(v0, v1))
}

/// Where in `rect` the line through `S(at)` along `d` meets the chart, by
/// Newton's method from a grid: `at`, and any other.
fn meetings(
    chart: &NurbsSurface<f64>,
    rect: [f64; 4],
    at: (f64, f64),
    d: Vec3<f64>,
) -> Vec<(f64, f64)> {
    let [u0, u1, v0, v1] = rect;
    let ((a0, a1), (b0, b1)) = domain(chart);
    let o = chart.eval(at.0, at.1);
    let size = (chart.eval(u1, v1) - chart.eval(u0, v0)).norm();
    let mut met = vec![at];
    for k in 0..49_u32 {
        let on = |k: u32| (f64::from(k) + 0.5) / 7.0;
        let (mut u, mut v) = (u0 + (u1 - u0) * on(k / 7), v0 + (v1 - v0) * on(k % 7));
        for _ in 0..20 {
            let jet = chart.ders(u, v);
            let det = d.dot(jet.du.cross(jet.dv));
            let off = o - jet.point;
            u = (u + d.dot(off.cross(jet.dv)) / det).clamp(a0, a1);
            v = (v + d.dot(jet.du.cross(off)) / det).clamp(b0, b1);
        }
        let off = o - chart.eval(u, v);
        let there = (off - d * off.dot(d)).norm() <= 1.0e-12 * size;
        let inside = u0 <= u && u <= u1 && v0 <= v && v <= v1;
        let new = met
            .iter()
            .all(|m| (m.0 - u).abs() > 1.0e-5 * (u1 - u0) || (m.1 - v).abs() > 1.0e-5 * (v1 - v0));
        if there && inside && new {
            met.push((u, v));
        }
    }
    met
}

/// *Red where* either test takes a region that folds under the line's
/// direction for one-to-one, or says the wrong side; and where the turning
/// test answers for no region that the cones leave open.
#[test]
fn a_region_shown_one_to_one_meets_no_line_twice() {
    let mut rng = fuzz::start("regions shown one-to-one");
    let replay = fuzz::replay();
    let band = Band::new(1.0e-9, 1.0e-8).unwrap();
    for (what, chart) in charts() {
        let (mut turned, mut folded) = (0, 0);
        for _ in 0..fuzz::scaled(400) {
            let rect = any_rect(&mut rng, &chart, if what == "screw" { 0.3 } else { 1.0 });
            let mid = within(&mut rng, rect);
            let d = any_dir(&mut rng, &chart, mid);
            let walk = about_line(&chart, chart.eval(mid.0, mid.1), d, band);
            let region = walk.region(rect);
            let Frame { d, n1, n2 } = walk.frame;
            let parts: Vec<_> = region
                .parts
                .iter()
                .map(|p| walk.gradients(p, [n1, n2]))
                .collect();
            let cones = Walk::cones_apart(&parts, &mut Wanting::default());
            let turning = Walk::turn_together(&parts, &mut Wanting::default());
            turned += usize::from(cones.is_none() && turning.is_some());
            let mut twice = false;
            for k in 0..3 {
                let at = if k == 0 { mid } else { within(&mut rng, rect) };
                let met = meetings(&chart, rect, at, d);
                twice |= met.len() > 1;
                let jet = chart.ders(at.0, at.1);
                let side = d.dot(jet.du.cross(jet.dv)) > 0.0;
                for (test, says) in [("cones", cones), ("turning", turning)] {
                    let Some(says) = says else { continue };
                    assert!(
                        met.len() == 1 && side == (says == Sign::Positive),
                        "{what}, {test} say {says:?} of {rect:?} along {d:?}, met at {met:?}; {replay}"
                    );
                }
            }
            folded += usize::from(twice);
        }
        eprintln!("{what}: {turned} by turning alone, {folded} folded");
        assert!(turned > 0, "{what}: the cones answered for every region");
        assert!(folded > 0, "{what}: no region folded");
    }
}

/// A line that passes a region's nearest corner a hair outside the band is
/// read clear of it, whatever way the region lies, and one that passes it a
/// hair inside is not. *Red where* the region's own planes are not through
/// the line, not unit, or not the way that it is thin.
#[test]
fn a_region_is_clear_of_a_line_from_the_bands_edge() {
    let mut rng = fuzz::start("regions at the band's edge");
    let replay = fuzz::replay();
    let band = Band::new(1.0e-7, 1.0e-6).unwrap();
    for (what, chart) in charts() {
        let (mut read, mut alone) = (0, 0);
        for _ in 0..fuzz::scaled(300) {
            let rect = any_rect(&mut rng, &chart, if what == "screw" { 0.02 } else { 0.3 });
            let mid = within(&mut rng, rect);
            let d = any_dir(&mut rng, &chart, mid);
            let walk = about_line(&chart, chart.eval(mid.0, mid.1), d, band);
            let region = walk.region(rect);
            let Some(thin) = walk.own_across(&region).next() else {
                continue;
            };
            let Frame { n1, n2, .. } = walk.frame;
            let spread = |n: Vec3<f64>| {
                let along: Vec<f64> = walk.points(&region).map(|x| x.dot(n)).collect();
                let count = f64::from(u32::try_from(along.len()).unwrap());
                let mean = along.iter().sum::<f64>() / count;
                along.iter().map(|x| (x - mean).powi(2)).sum::<f64>()
            };
            for k in 0..8 {
                let turn = 0.4 * f64::from(k);
                let other = spread(n1 * turn.cos() + n2 * turn.sin());
                assert!(
                    spread(thin) <= other * (1.0 + 1.0e-9) + 1.0e-24,
                    "{what}: {rect:?} along {d:?} is thinner at {turn}; {replay}"
                );
            }
            let [u0, u1, v0, v1] = rect;
            for n in [thin, -thin] {
                // The corner that the region has least of along `n`, where
                // no control point is less.
                let least = walk
                    .points(&region)
                    .map(|x| x.dot(n))
                    .fold(f64::INFINITY, f64::min);
                let base = chart.eval(mid.0, mid.1);
                let corner = [(u0, v0), (u0, v1), (u1, v0), (u1, v1)]
                    .map(|(u, v)| chart.eval(u, v))
                    .into_iter()
                    .find(|p| (*p - base).dot(n) <= least + 1.0e-13);
                let Some(corner) = corner else { continue };
                read += 1;
                for (hair, clear) in [(1.0e-6, true), (-1.0e-6, false)] {
                    let origin = corner - n * (band.escalate() * (1.0 + hair));
                    let walk = about_line(&chart, origin, d, band);
                    let region = walk.region(rect);
                    let says = walk.verdict(&region, false, None, &mut Pending::default());
                    assert!(
                        matches!(says, Verdict::Clear) == clear,
                        "{what}: {rect:?} along {d:?}, {hair:e} past the band's edge; {replay}"
                    );
                    let Frame { n1, n2, .. } = walk.frame;
                    let fixed = [n1, n2].into_iter().any(|n| {
                        let read = |x: Vec3<f64>| {
                            decide(SplineFaceRead::PastTheBand, Margin::of(x.dot(n)), band).ok()
                        };
                        let mut sides = walk.points(&region).map(read);
                        let first = sides.next().flatten();
                        matches!(first, Some(Sign::Positive | Sign::Negative))
                            && sides.all(|s| s == first)
                    });
                    alone += usize::from(clear && !fixed);
                }
            }
        }
        eprintln!("{what}: {read} read, {alone} clear by their own planes alone");
        assert!(alone > 0, "{what}: the fixed planes read every region");
    }
}

/// **The partials of a region are shown to turn together just as far as
/// they do.** The middle of its gradients is the identity, and at one of
/// its coefficients the two gradients lean toward each other by `lean`: the
/// matrix there is definite below one and folds past it. A lean of either
/// way is one end of the last entry's hull. *Red where* the room for that
/// entry is not four times the product of the other two, or either end of
/// its hull is not asked.
#[test]
fn a_region_is_shown_to_turn_together_up_to_the_lean_that_folds_it() {
    for way in [1.0, -1.0] {
        for (lean, holds) in [
            (0.5, true),
            (1.0 - 1.0e-9, true),
            (1.0 + 1.0e-9, false),
            (1.5, false),
        ] {
            // `∂rᵢ/∂u` is of degree one less along `u`, and `∂rᵢ/∂v` along `v`.
            let along_u = |c: [f64; 2]| Form {
                du: 0,
                dv: 1,
                c: c.to_vec(),
            };
            let along_v = |c: [f64; 2]| Form {
                du: 1,
                dv: 0,
                c: c.to_vec(),
            };
            let part = |l: f64| -> Gradients<f64> {
                [
                    along_u([1.0; 2]),
                    along_v([l; 2]),
                    along_u([l; 2]),
                    along_v([1.0; 2]),
                ]
            };
            let l = way * lean;
            // The middle leans no way.
            let parts = [part(l), part(-l / 3.0), part(-l / 3.0), part(-l / 3.0)];
            let says = Walk::turn_together(&parts, &mut Wanting::default());
            assert_eq!(says, holds.then_some(Sign::Positive), "a lean of {l}");
        }
    }
}

/// *Red where* the parts that a line is read in leave one out without a
/// word, or where a wall read whole for want of one does not say so.
#[test]
fn a_part_that_the_wall_does_not_have_has_it_read_whole() {
    let surface = geom::Surface::Approx(std::sync::Arc::new(flank()));
    let chart = surface.spline_chart().unwrap();
    let ends = chart.knot_values_v().runs().count() - 1;
    let line = geom::Line {
        origin: Point3::new(0.0, 0.0, 1.3e-3),
        dir: UnitVec3::squared(Vec3::new(1.0, 0.2, 0.0)),
    };
    let band = Band::linear_at(Tol::witness(), 1.0e-9).unwrap();
    let span = (0.0, 1.0e-2);
    let every = read_measured(&line, span, chart, band, &mut Measure::default()).unwrap();
    assert!(!every.is_empty(), "the line crosses the wall");
    for part in [ends, ends + 7] {
        let near = [(0, 0), (0, part)];
        assert!(Cells::about_parts(chart, about(&line), &near).is_none());
        let (read, general) = geom::surfaces::screw::general_routes_of(|| {
            read_about(
                &line,
                span,
                (&surface, chart),
                Some(&near),
                band,
                &mut Measure::default(),
            )
        });
        assert_eq!(general, ["a line across a face"]);
        assert_eq!(format!("{:?}", read.unwrap()), format!("{every:?}"));
    }
}
