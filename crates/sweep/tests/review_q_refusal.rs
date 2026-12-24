//! Review probe: what a person reads when a loop's turn is refused, from
//! a profile to a Boolean.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
use sweep::test_support::finished;
use sweep::{ExtrudeSide, Extrusion, extrude};

fn polygon(at: &[(f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(at.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect())
}

/// `n` corridors `w` wide and `len` long meeting in one pocket.
fn sun(n: usize, w: f64, len: f64) -> Vec<(f64, f64)> {
    let step = core::f64::consts::TAU / n as f64;
    let radius = w / (2.0 * (step * 0.5).sin());
    let mut out = Vec::new();
    for k in 0..n {
        let mid = step * k as f64 + 0.3;
        let (lo, hi) = (mid - step * 0.5, mid + step * 0.5);
        let a = (radius * lo.cos(), radius * lo.sin());
        let b = (radius * hi.cos(), radius * hi.sin());
        let far = (len * mid.cos(), len * mid.sin());
        out.extend([a, (a.0 + far.0, a.1 + far.1), (b.0 + far.0, b.1 + far.1)]);
    }
    out
}

#[test]
fn review_q_what_a_refused_turn_says() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let bar = finished(
        "the bar",
        sweep::test_support::brick::<f64>((-1.0, 2.0), (-1.0, 1.0), (0.4, 0.6), tol),
        tol,
    );
    let star: Vec<(f64, f64)> = (0..10)
        .map(|k| {
            let r = if k % 2 == 0 { 0.5 } else { 5.0 * eps };
            let a = core::f64::consts::PI * k as f64 / 5.0 + 0.3;
            (r * a.cos(), r * a.sin())
        })
        .collect();
    let shapes: Vec<(&str, Vec<(f64, f64)>)> = vec![
        (
            "a strip 1.5ε",
            vec![(0.0, 0.0), (0.5, 0.0), (0.5, 1.5 * eps), (0.0, 1.5 * eps)],
        ),
        (
            "a strip 12ε",
            vec![(0.0, 0.0), (0.5, 0.0), (0.5, 12.0 * eps), (0.0, 12.0 * eps)],
        ),
        ("four corridors 1.9ε, pocket 1.34ε", sun(4, 1.9 * eps, 0.5)),
        (
            "forty corridors 12ε wide, pocket 76ε",
            sun(40, 12.0 * eps, 0.5),
        ),
        ("forty corridors 1.9ε, pocket 12ε", sun(40, 1.9 * eps, 0.5)),
        ("a star, its centre 5ε off", star),
    ];
    for (what, at) in shapes {
        let depth = Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        };
        let valid = match Profile::new(SketchPlane::xy(), vec![polygon(&at)]).validate(tol) {
            Ok(valid) => valid,
            Err(e) => {
                eprintln!("REVIEW-Q {what}: no profile: {e}");
                continue;
            }
        };
        let built = match extrude(&valid, depth, tol) {
            Ok(built) => built,
            Err(e) => {
                eprintln!("REVIEW-Q {what}: no extrude: {e}");
                continue;
            }
        };
        let thin = match std::panic::catch_unwind(|| finished(what, built.body.into_body(), tol)) {
            Ok(thin) => thin,
            Err(_) => {
                eprintln!("REVIEW-Q {what}: the prism does not finish");
                continue;
            }
        };
        for (op, out) in [
            ("less the bar", topo::subtract(&thin, &bar, tol)),
            ("within the bar", topo::intersect(&thin, &bar, tol)),
            ("with the bar", topo::union(&thin, &bar, tol)),
            ("out of the bar", topo::subtract(&bar, &thin, tol)),
        ] {
            match out {
                Ok(_) => eprintln!("REVIEW-Q {what} {op}: built"),
                Err(e) => eprintln!("REVIEW-Q {what} {op}: REFUSED: {e}"),
            }
        }
    }
}
