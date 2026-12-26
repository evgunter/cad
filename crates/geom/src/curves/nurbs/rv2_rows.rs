//! Second review: `SpeedsBySpan::over` over a box against its members.

use super::NurbsCurve3;
use geom_core::spline::KnotVector;
use geom_core::test_support::RawEnds as _;
use geom_core::test_support::members::Draw;
use geom_core::{Interval, Point3, Real as _};

fn unit(d: &mut Draw) -> f64 {
    f64::from(u32::try_from(d.word() % 100_000).unwrap()) / 100_000.0
}

/// A net of degree 1 to 3, knots as near as 1e-9 and of any multiplicity,
/// speeds uneven, rational or not.
fn net(d: &mut Draw) -> NurbsCurve3<f64> {
    let p = d.pick(&[1usize, 2, 3]);
    let mut knots = vec![0.0; p + 1];
    let mut at = 0.0;
    for _ in 0..d.pick(&[1, 2, 4]) {
        at += d.pick(&[1e-9, 3e-9, 1e-8, 0.3, 1.0]);
        for _ in 0..d.pick(&[1, 1, p]) {
            knots.push(at);
        }
    }
    at += d.pick(&[1e-9, 0.5, 1.0]);
    knots.extend(vec![at; p + 1]);
    let n = knots.len() - p - 1;
    let mut x = 0.0;
    let pts = (0..n)
        .map(|_| {
            x += d.pick(&[1e-8, 0.1, 1.0, 5.0, -0.5]);
            Point3::new(x, unit(d), unit(d) * 0.2)
        })
        .collect();
    let rational = d.pick(&[true, false]);
    let w = (0..n)
        .map(|_| {
            if rational {
                d.pick(&[1.0, 2.5, 0.4])
            } else {
                1.0
            }
        })
        .collect();
    NurbsCurve3::new(KnotVector::clamped(knots, p).unwrap(), pts, w).unwrap()
}

/// The speed over a boxed run holds the speed over every member's run; at
/// `f64` it is the greatest over the spans met, to the bit.
#[test]
fn a_boxed_runs_speed_holds_every_members() {
    let mut d = Draw(0x5eed);
    let (mut boxes, mut hulled, mut bad, mut none, mut outside) = (0, 0, vec![], vec![], 0);
    for _ in 0..3000 {
        let c = net(&mut d);
        let boxed: NurbsCurve3<Interval> = c.fixture_at(Interval::from_f64);
        let (mine, theirs) = (boxed.speeds_by_span(), c.speeds_by_span());
        let spans = c.span_speed_upper_bounds().unwrap_or_default();
        let mut breaks: Vec<f64> = c.knot_values().breakpoints().collect();
        breaks.dedup();
        let end = *breaks.last().unwrap();
        for _ in 0..12 {
            let place = |d: &mut Draw| {
                let k = breaks[usize::try_from(d.word()).unwrap() % breaks.len()];
                if d.pick(&[true, true, false]) {
                    k + d.pick(&[0.0, 0.3, -0.3, 1.0, -1.0, 2.0]) * d.pick(&[1e-10, 1e-9, 1e-8])
                } else {
                    unit(d) * end
                }
            };
            let (a, b) = (place(&mut d), place(&mut d));
            let half = d.pick(&[0.0, 1e-11, 1e-10, 1e-9, 5e-9, 1e-3, 0.4]);
            let (ka, kb) = (d.pick(&[0.0, 1.0, -1.0]), d.pick(&[1.0, -1.0, 0.0]));
            let p = Interval::from_bounds(-half, half);
            let at = |x: f64, k: f64| Interval::from_f64(x) + Interval::from_f64(k) * p;
            let over = mine.over((at(a, ka), at(b, kb)));
            boxes += 1;
            let mut members: Vec<f64> = (-20..=20).map(|i| half * f64::from(i) / 20.0).collect();
            // About each turn at a knot.
            for k in &breaks {
                for (x, s) in [(a, ka), (b, kb)] {
                    if s != 0.0 {
                        let t = (k - x) / s;
                        members.extend([t, t.next_up(), t.next_down(), t + 1e-15, t - 1e-15]);
                    }
                }
            }
            for m in members.into_iter().filter(|m| m.abs() <= half) {
                let run = (a + ka * m, b + kb * m);
                let own = theirs.over(run);
                // The old answer at `f64`.
                let (lo, hi) = (run.0.min(run.1), run.0.max(run.1));
                let old = spans
                    .iter()
                    .filter(|(e, _)| e.1 > lo && e.0 < hi)
                    .map(|x| x.1)
                    .reduce(f64::max);
                assert_eq!(
                    own.map(f64::to_bits),
                    old.map(f64::to_bits),
                    "f64 moved at {run:?}"
                );
                let out = lo < 0.0 || hi > end;
                outside += usize::from(out);
                match (over, own) {
                    (Some(o), Some(m)) => {
                        // The f64 bound rounds; an ulp or two of slack.
                        let slack = 1e-12 * m;
                        if m > o.hi() + slack || m < o.lo() - slack {
                            bad.push(format!(
                                "{run:?} of {breaks:?} ±{half:e}: {m} not in [{}, {}]",
                                o.lo(),
                                o.hi()
                            ));
                        }
                    }
                    (Some(o), None) => {
                        // A member that meets none reads the whole curve's bound.
                        let whole = c.speed_upper_bound().get();
                        if whole > o.hi() * (1.0 + 1e-12) && lo < hi {
                            none.push(format!(
                                "{run:?} of 0..{end} ±{half:e}: whole {whole} over {}",
                                o.hi()
                            ));
                        }
                    }
                    (None, Some(_)) => bad.push(format!("box none, member some {run:?}")),
                    (None, None) => {}
                }
            }
            hulled += usize::from(over.is_some_and(|o| o.hi() > o.lo() * 1.001));
        }
    }
    println!(
        "boxes {boxes} hulled {hulled} outside {outside} bad {} none {}",
        bad.len(),
        none.len()
    );
    println!(
        "{:#?}\n{:#?}",
        &bad[..bad.len().min(5)],
        &none[..none.len().min(5)]
    );
    assert!(bad.is_empty());
}
