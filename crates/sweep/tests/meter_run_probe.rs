//! PROBE: the poses the run's rule is weighed on, each verdict printed.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Point2, Point3, Tol};
use profile::{Profile, RawLoop as _, SketchPlane};
use sweep::{ExtrudeSide, Extrusion};
use topo::AtRestBody;

fn prism(o: &[(f64, f64)], h: f64) -> Result<AtRestBody<f64>, String> {
    let lp = profile::ProfileLoop::polygon(o.iter().map(|&(x, y)| Point2::new(x, y)));
    let v = Profile::new(SketchPlane::<f64>::xy(), vec![lp])
        .validate(Tol::witness())
        .map_err(|e| format!("profile {e:?}"))?;
    sweep::extrude(
        &v,
        Extrusion::Distance {
            depth: h,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .map(|t| t.body)
    .map_err(|e| short(format!("extrude {e:?}")))
}
fn short(s: String) -> String {
    s.chars().take(230).collect()
}
fn brick(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    let b = topo::test_support::mapped_cube::<f64>(
        move |a, b, c| {
            Point3::new(
                x.0 + (x.1 - x.0) * a,
                y.0 + (y.1 - y.0) * b,
                z.0 + (z.1 - z.0) * c,
            )
        },
        Tol::witness(),
    );
    topo::finish(topo::Built::of(b), Tol::witness()).unwrap()
}
type R = Result<AtRestBody<f64>, String>;
fn cut(a: R, x: (f64, f64), z: (f64, f64)) -> R {
    let a = a?;
    match topo::subtract(&a, &brick(x, (-1.0, 2.0), z), Tol::witness()) {
        Ok(topo::BooleanResult::Body(b)) => topo::validate_geometric(&b.body, Tol::witness())
            .map(|()| b.body)
            .map_err(|e| short(format!("tier 3 {e:?}"))),
        Ok(_) => Err("empty".into()),
        Err(e) => Err(short(format!("subtract {e:?}"))),
    }
}
fn say(name: &str, r: R) {
    println!(
        "POSE {name}: {}",
        match r {
            Ok(_) => "passes".to_owned(),
            Err(e) => e,
        }
    );
}
#[test]
fn poses() {
    let eps = Tol::witness().eps();
    let (w, s) = (100.0 * eps, 5e-5);
    let wedge = || {
        prism(
            &[(-1.0, 0.0), (0.0, 0.0), (1.0, s), (1.0, 1.0), (-1.0, 1.0)],
            1.0,
        )
    };
    say("wedge", wedge());
    say(
        "strip alone",
        prism(
            &[(-1.0, 0.0), (0.0, 0.0), (w, w * s), (w, 1.0), (-1.0, 1.0)],
            1.0,
        ),
    );
    let l = || cut(wedge(), (w, 2.0), (0.1, 2.0));
    say("l", l());
    say("l2", l().and_then(|b| cut(Ok(b), (-2.0, 0.0), (-1.0, 0.1))));
    for (a, b) in [
        (0.13, 0.24),
        (0.13, 0.14),
        (0.501, 0.62),
        (0.501, 0.502),
        (0.90, 0.99),
    ] {
        let r = cut(wedge(), (w, 2.0), (-1.0, a)).and_then(|x| cut(Ok(x), (w, 2.0), (b, 2.0)));
        say(&format!("wide only over z {a}..{b}"), r);
    }
    let z = cut(wedge(), (w, 2.0), (0.5, 2.0)).and_then(|x| cut(Ok(x), (-2.0, -w), (-1.0, 0.5)));
    say("Z: each face wide where the other is a strip", z);
    // Acute corners: a triangle face with its apex on the edge's end.
    for t in [0.1f64, 1e-2, 1e-3, 1e-4] {
        say(
            &format!("triangle of half-width {t}"),
            prism(&[(0.0, 0.0), (1.0, -t), (1.0, t)], 1.0),
        );
    }
    for y in [0.5e-8, 1.05e-8, 1.2e-8, 2e-8, 1e-7] {
        say(
            &format!("a right-angled triangle cap (1,0),(1,{y:e})"),
            prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, y)], 1.0),
        );
    }
    // The strip beside a hole: the edge's own face behind it.
    for d in [2.0 * w, 1e-3] {
        let r = prism(
            &[
                (-1.0, 0.0),
                (-d, 0.0),
                (0.0, -d * s),
                (1.0, 0.0),
                (1.0, 1.0),
                (-1.0, 1.0),
            ],
            1.0,
        );
        say(&format!("a shallow groove {d:e} wide"), r);
    }
}
