//! **A pieced locus reads each station as its pieces' covers do**:
//! over random carriers (ellipses held at their centre and on their arc,
//! spiric ovals near and at the tube's self-touch, rational splines,
//! periodic loops as built and run back), each read whole whatever the
//! edge's span, so a span drawn on it (a whole turn, past it, across
//! zero, a point, reversed) only places two of the stations, the run
//! [`BoundaryStations::run_from_edge`] reads from one station is
//! the one [`BoundaryStations::run_from_edge_by_covers`] reads against
//! each piece's whole cover, bit for bit at `f64` and end for end, with
//! the certification flag, at `Interval` from a point and from a box.
//!
//! Both read an ellipse's gauge inside its pieces' covers
//! (`geom::cover::EllipseGauge`), so this compares the pieces against
//! the covers and not the gauge: the rows that read the gauge are
//! `geom::cover`'s `gauge_rows` and
//! `extent::tests::the_gauge_reads_its_closed_form`,
//! `the_gauge_stays_under_the_distance_from_an_ellipse`,
//! `the_gauges_sigma_is_the_least_semi_axis_on_a_near_circle_and_a_thin_ellipse`,
//! `a_box_about_the_ellipses_centre_reads_a_certified_enclosure` and
//! `the_joined_reading_keeps_the_pieces_where_they_read_more`.

test_utils::gated_to![
    "crates/geom/src/cover.rs",
    "crates/geom/src/cover/",
    "crates/geom/src/curves.rs",
    "crates/geom/src/curves/",
    "crates/geom/src/net.rs",
    "crates/geom-core/src/spline/",
    "crates/geom-core/src/interval.rs",
    "crates/geom-core/src/real.rs",
];

use super::*;
use geom_core::{Bounds, Interval, Size};
use test_utils::fuzz::{self, Rng};

fn band() -> geom_core::Band {
    geom_core::Band::linear(geom_core::Tol::witness())
        .unwrap_or_else(|e| panic!("the witness band: {e:?}"))
}

/// A carrier of `kind` (an ellipse held at its centre, one held on its
/// arc, a spiric oval, a rational spline, a periodic loop) and a span
/// on it, or `None` where the draw builds no carrier.
fn carrier(r: &mut Rng, kind: usize) -> Option<(Curve3<f64>, (f64, f64))> {
    let p = |r: &mut Rng, s: f64| Point3::new(r.range(-s, s), r.range(-s, s), r.range(-s, s));
    let v = |r: &mut Rng| Vec3::new(r.range(-1.0, 1.0), r.range(-1.0, 1.0), r.range(-1.0, 1.0));
    let scale = [1e-3, 1.0, 50.0][r.below(3)];
    let span = match r.below(6) {
        0 => (0.0, core::f64::consts::TAU),
        1 => (r.range(4.0, 6.0), r.range(6.5, 9.0)),
        2 => (r.range(-2.0, -0.1), r.range(0.1, 2.0)),
        3 => {
            let t = r.range(0.0, 6.0);
            (t, t)
        }
        4 => (r.range(1.0, 3.0), r.range(0.0, 1.0)),
        _ => (r.range(0.0, 3.0), r.range(3.0, 6.0)),
    };
    match kind {
        0 => {
            let (a, b) = (scale * r.range(0.2, 3.0), scale * r.range(0.2, 3.0));
            let b = if r.unit() < 0.25 { a } else { b };
            let axis = v(r);
            let u = axis.cross(v(r));
            Curve3::ellipse(p(r, scale), axis, Size::new(a).ok()?, Size::new(b).ok()?, u)
                .ok()
                .map(|c| (c, span))
        }
        1 => {
            let (a, b) = (scale * r.range(0.5, 3.0), scale * r.range(0.2, 0.5));
            Curve3::ellipse_anchored(
                p(r, 3.0 * scale),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                (Size::new(a).ok()?, Size::new(b).ok()?),
            )
            .ok()
            .map(|c| (c, span))
        }
        2 => {
            let major = r.range(1.0, 3.0);
            let minor = r.range(0.1, 0.9);
            let offset = if r.unit() < 0.3 {
                major - minor
            } else {
                r.range(0.05, 0.8) * minor
            };
            Curve3::spiric(
                p(r, 1.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                geom::RingTorus::new(major, minor, band()).ok()?,
                offset,
                band(),
            )
            .ok()
            .map(|c| (c, span))
        }
        3 => {
            let knots = geom_core::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.6, 1.0, 1.0, 1.0, 1.0],
                3,
            )
            .ok()?;
            let control: Vec<_> = (0..6).map(|_| p(r, scale)).collect();
            let weights: Vec<f64> = (0..6)
                .map(|_| {
                    if r.unit() < 0.5 {
                        1.0
                    } else {
                        r.range(0.05, 20.0)
                    }
                })
                .collect();
            let (a, b) = (r.range(0.0, 0.5), r.range(0.5, 1.0));
            let span = if r.unit() < 0.2 { (a, a) } else { (a, b) };
            geom::NurbsCurve3::new(knots, control, weights)
                .ok()
                .map(|s| (Curve3::Nurbs(std::sync::Arc::new(s)), span))
        }
        _ => {
            // A star-shaped loop about the origin, its radius and height
            // wandering, as built or run back.
            let n = 6 + r.below(15);
            let points: Vec<_> = (0..n)
                .map(|i| {
                    let a = core::f64::consts::TAU * (i as f64) / (n as f64);
                    let radius = scale * r.range(0.5, 2.0);
                    Point3::new(
                        radius * a.cos(),
                        radius * a.sin(),
                        scale * r.range(-0.5, 0.5),
                    )
                })
                .collect();
            let built = geom::PeriodicNurbs3::interpolate(&points).ok()?;
            let turns = built.period();
            let spline = if r.unit() < 0.5 {
                built.reversed()
            } else {
                built
            };
            let t = turns * r.range(-3.0, 3.0);
            Some((
                Curve3::Periodic(std::sync::Arc::new(spline)),
                (t, t + turns * r.range(0.0, 1.0)),
            ))
        }
    }
}

#[test]
fn a_pieced_locus_reads_random_stations_as_its_covers_do() {
    let mut r = fuzz::start("extent_pieced_locus");
    let trials = fuzz::scaled(15);
    // An enclosure's two ends, each `f64`'s bits, and whether it
    // certifies.
    let ends = |x: Interval| (x.lo().to_bits(), x.hi().to_bits(), x.is_certified());
    let (mut built, mut compared, mut boxed) = ([0usize; 5], 0usize, 0usize);
    for trial in 0..trials {
        let kind = trial % 5;
        let Some((c, span)) = carrier(&mut r, kind) else {
            continue;
        };
        built[kind] += 1;
        let far = [1e-6, 1.0, 100.0][trial / 5 % 3];
        let stations: Vec<Point3<f64>> = (0..6)
            .map(|_| Point3::new(r.range(-far, far), r.range(-far, far), r.range(-far, far)))
            .chain([c.eval(span.0), c.mid_point(span.0, span.1)])
            .collect();
        for at in &stations {
            let one = BoundaryStations(vec![*at]);
            let (run, reference) = (
                one.run_from_edge(&c, span).length(),
                one.run_from_edge_by_covers(&c, span).length(),
            );
            assert_eq!(
                run.to_bits(),
                reference.to_bits(),
                "f64 trial {trial}, {c:?} over {span:?} from {at:?}: {run} against the covers' \
                 {reference}; {}",
                fuzz::replay()
            );
            compared += 1;
        }
        // At `Interval`, one station as a point and as two boxes, on a
        // third of the trials.
        if trial % 3 == 0 {
            let lifted = c.map_scalar(geom_core::lift::Stated(Interval::from_f64));
            let ispan = (Interval::from_f64(span.0), Interval::from_f64(span.1));
            let at = stations[trial % stations.len()];
            for pad in [0.0, 1e-9, 0.3 * far] {
                let b = |x: f64| Interval::from_bounds(x - pad, x + pad);
                let one = BoundaryStations(vec![Point3::new(b(at.x), b(at.y), b(at.z))]);
                let (run, reference) = (
                    one.run_from_edge(&lifted, ispan).length(),
                    one.run_from_edge_by_covers(&lifted, ispan).length(),
                );
                assert_eq!(
                    ends(run),
                    ends(reference),
                    "Interval trial {trial}, {c:?} over {span:?} from {at:?} padded {pad}: \
                     {run:?} against the covers' {reference:?}; {}",
                    fuzz::replay()
                );
                boxed += 1;
            }
        }
    }
    println!(
        "[fuzz] carriers built per kind {built:?}; f64 runs {compared}; Interval runs {boxed}"
    );
}
