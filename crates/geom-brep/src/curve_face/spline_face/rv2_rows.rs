//! Second review: a span beside a spline patch over a box of its ends
//! against its members, whose walks are cut elsewhere.

use super::{SpanCarrier, isolate, settle};
use geom::{Curve3, NurbsSurface};
use geom_core::spline::KnotVector;
use geom_core::test_support::members::{Draw, Tally, trial};
use geom_core::{Band, Interval, Point3, Real as _, Tol, Vec3};

fn unit(d: &mut Draw) -> f64 {
    f64::from(u32::try_from(d.word() % 100_000).unwrap()) / 100_000.0
}

/// `z = (x - 1/2)^2 + (y - 1/2)^2`.
fn dome() -> NurbsSurface<f64> {
    let a = [0.25, -0.25, 0.25];
    let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let mut control = vec![];
    for i in 0..3u8 {
        for j in 0..3u8 {
            control.push(Point3::new(
                f64::from(i) / 2.0,
                f64::from(j) / 2.0,
                a[usize::from(i)] + a[usize::from(j)],
            ));
        }
    }
    NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap()
}

fn read<T: geom_core::CertifiedBounds + geom_core::Certifies>(
    chart: &NurbsSurface<T>,
    (gap, turn): (f64, f64),
    (t0, t1): (T, T),
) -> Option<usize> {
    let f = T::from_f64;
    let line = Curve3::Line(geom::Line {
        origin: Point3::new(f(0.5), f(0.5), f(-gap)),
        dir: geom_core::UnitVec3::squared(Vec3::new(f(turn.cos()), f(turn.sin()), T::zero())),
    });
    let b = Band::linear(Tol::witness()).unwrap();
    let found = isolate(&SpanCarrier::of(&line), (t0, t1), chart, b).ok()?;
    Some(settle(&line, chart, &found, b).ok()?.len())
}

#[test]
fn a_span_past_a_dome_by_the_band_over_a_box_of_its_ends() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let chart = dome();
    let boxed: NurbsSurface<Interval> = chart.fixture_at(Interval::from_f64);
    let mut d = Draw(0x57_11);
    let from = std::time::Instant::now();
    for gap in [
        10.0001, 10.01, 10.05, 10.1, 10.2, 10.4, 10.7, 11.0, 12.0, 14.0,
    ] {
        let mut tally = Tally::default();
        for _ in 0..40 {
            if from.elapsed().as_secs() > 400 {
                break;
            }
            let turn = d.pick(&[0.0, 0.3, 0.785, 1.1]);
            let (t0, t1) = (-0.1 - 0.35 * unit(&mut d), 0.1 + 0.35 * unit(&mut d));
            let half = d.pick(&[1e-7, 1e-6, 1e-5, 1e-4, 1e-3]);
            let (k0, k1) = d.pick(&[(1.0, 0.0), (0.0, 1.0), (1.0, -1.0), (1.0, 1.0)]);
            trial(
                &mut tally,
                (half, tol),
                |p| {
                    let f = Interval::from_f64;
                    read(
                        &boxed,
                        (gap * eps, turn),
                        (f(t0) + f(k0) * p, f(t1) + f(k1) * p),
                    )
                },
                |p| read(&chart, (gap * eps, turn), (t0 + k0 * p, t1 + k1 * p)),
                || format!("gap {gap} turn {turn} span ({t0},{t1}) ({k0},{k1}) ±{half:e}"),
            );
        }
        println!("gap {gap}: {tally:#?} after {:?}", from.elapsed());
    }
}
