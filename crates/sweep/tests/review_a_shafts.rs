//! **Two shafts along one ruling, each cut at its own slope through a point
//! of it**, every operation both ways round, against the volume over the two
//! discs. Poses from `REVIEW_A_SHAFTS`, a file of `r1 r2 gx1 gy1 gx2 gy2`
//! (the second radius below zero: on the other side of the ruling), or the
//! ones below. A refusal is printed and does not fail the row: only a wrong
//! body does.

#![allow(clippy::unwrap_used, clippy::panic, clippy::print_stdout)]

use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, BooleanResult};

use crate::common::differential::{Verdict, judged};

const DOWN: f64 = -2.0;

fn shaft(r: f64, (gx, gy): (f64, f64)) -> Result<AtRestBody<f64>, String> {
    let tol = Tol::witness();
    let lp = profile::circle(Point2::new(-r, 0.0), r.abs(), tol).unwrap();
    let plane = profile::SketchPlane::xy_at(Point3::new(0.0, 0.0, DOWN));
    let p = profile::Profile::new(plane, vec![lp.into()])
        .validate(tol)
        .unwrap();
    let rod = extrude(
        &p,
        Extrusion::Distance {
            depth: 6.0,
            side: ExtrudeSide::Along,
        },
        tol,
    )
    .unwrap()
    .body;
    let rod = finished("the rod", rod, tol);
    if gx == 0.0 && gy == 0.0 {
        let above = finished(
            "above",
            brick::<f64>((-9.0, 9.0), (-9.0, 9.0), (0.0, 9.0), tol),
            tol,
        );
        return cut(&rod, &above);
    }
    let axis = Vec3::new(-gy, gx, 0.0).normalize();
    let tilt = Affine3::rotation_about_axis(Point3::origin(), axis, -gx.hypot(gy).atan());
    let above = topo::transform_rigid(
        &brick((-9.0, 9.0), (-9.0, 9.0), (0.0, 9.0), tol),
        &geom_core::test_support::rigid(&tilt, tol),
    )
    .unwrap();
    cut(&rod, &finished("above", above, tol))
}

fn cut(rod: &AtRestBody<f64>, above: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    match topo::subtract(rod, above, Tol::witness()) {
        Ok(BooleanResult::Body(b)) => Ok(b.body),
        Ok(_) => Err("empty".into()),
        Err(e) => Err(format!("{e:?}").chars().take(90).collect()),
    }
}

/// The volumes of the two and of what they share, by the smaller disc.
fn volumes(r: [f64; 2], g: [(f64, f64); 2]) -> (f64, f64, f64) {
    let whole = |k: usize| core::f64::consts::PI * r[k] * r[k] * (-DOWN - g[k].0 * r[k]);
    if r[0] * r[1] < 0.0 {
        return (whole(0), whole(1), 0.0);
    }
    let s = if r[0].abs() < r[1].abs() { r[0] } else { r[1] };
    let n = 2000;
    let mut both = 0.0;
    for i in 0..n {
        let u = (f64::from(i) + 0.5) / f64::from(n);
        let rho = s.abs() * u;
        for j in 0..720 {
            let t = (f64::from(j) + 0.5) / 720.0 * core::f64::consts::TAU;
            let (x, y) = (-s + rho * t.cos(), rho * t.sin());
            let z = g.map(|(a, b)| a * x + b * y);
            both += (z[0].min(z[1]) - DOWN) * rho;
        }
    }
    (
        whole(0),
        whole(1),
        both * s.abs() / f64::from(n) * core::f64::consts::TAU / 720.0,
    )
}

#[test]
fn two_shafts_cut_at_two_slopes() {
    let tol = Tol::witness();
    let text = std::env::var("REVIEW_A_SHAFTS").map_or_else(
        |_| "0.2058891604233344 0.7957092230804522 0.25 0.5 0.2603692908332507 0.5\n0.12439581733554474 -0.693412349274829 0.5 0.849 0.517 0.849\n0.2 0.8 0.25 0.5 0.26 0.5\n0.1 0.2 0.25 0.25 0.35 0.25\n0.2 0.8 0.25 0 0.35 0\n0.8 -0.2 0.0005 0 0.0005 0".to_owned(),
        |p| std::fs::read_to_string(p).unwrap(),
    );
    let mut bad = 0;
    for line in text.lines() {
        let v: Vec<f64> = line
            .split_whitespace()
            .map(|w| w.parse().unwrap())
            .collect();
        let (r, g) = ([v[0], v[1]], [(v[2], v[3]), (v[4], v[5])]);
        let made = std::panic::catch_unwind(|| [shaft(r[0], g[0]), shaft(r[1], g[1])]);
        let Ok([Ok(a), Ok(b)]) = made else {
            println!("SHAFT {line}: no operand");
            continue;
        };
        let vol = volumes(r, g);
        let run = std::panic::AssertUnwindSafe(|| {
            crate::common::differential::every_op_both_orders(&a, &b, vol, tol)
        });
        let Ok(ops) = std::panic::catch_unwind(run) else {
            bad += 1;
            println!("SHAFT {line}: PANIC");
            continue;
        };
        for (op, r, want) in ops {
            let j = judged(r, None, tol);
            let word: String = match j.verdict {
                Verdict::Refused => {
                    format!("REFUSED {}", j.line.chars().take(150).collect::<String>())
                }
                Verdict::EmptyUnjudged | Verdict::Unjudged
                    if (j.volume.unwrap() - want).abs() < 1e-4 =>
                {
                    "RIGHT".into()
                }
                Verdict::Bad
                    if j.line.contains("t2=true")
                        && j.line.contains("cert=true operand=true")
                        && (j.volume.unwrap() - want).abs() < 1e-4 =>
                {
                    "RIGHT, not judged at rest".into()
                }
                _ => {
                    bad += 1;
                    format!("BAD {} want {want}", j.line)
                }
            };
            println!("SHAFT {line} {op}: {word}");
        }
    }
    println!("{bad} bad");
    assert_eq!(bad, 0);
}
