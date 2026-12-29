//! Review 12141, claim 3, from the public door: a boolean at `Interval`, as a
//! leaf of the driver runs it, and the first thing it leaves on the record.
use geom_core::{Interval, Point2, Real, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{arc_polygon, brick, revolved_about_y_at};
use topo::BooleanResult;
use topo::test_support::finished;

fn main() {
    let only = std::env::args().nth(1);
    let tol = Tol::witness();
    let f = Interval::from_f64;
    let eps = tol.eps();
    type I = Interval;
    let turn = |axis: [f64; 3], by: f64| {
        geom_core::test_support::rigid(&geom_core::Affine3::rotation_about_axis(
            geom_core::Point3::new(f(0.0), f(0.0), f(0.0)),
            Vec3::new(f(axis[0]), f(axis[1]), f(axis[2])),
            f(by),
        ), tol)
    };
    let shift = |by: [f64; 3]| geom_core::RigidMotion::translation(Vec3::new(f(by[0]), f(by[1]), f(by[2]))).unwrap();
    // `ivl wide`: a torus whose tube is a box, cut through its hole, and the cut.
    if only.as_deref() == Some("wide") {
        use geom_core::Bounds;
        for w in [0.0, 1e-11, 1e-10, 1e-9, 1e-8, 1e-7, 1e-6, 1e-4] {
            let r = Interval::from_bounds(1.0 - w, 1.0 + w);
            for (what, d) in [("x.5", 0.5), ("x-.3", -0.3)] {
                let poly = arc_polygon(2, 1.0, Point2::new(2.0, 0.0)).into_iter().map(|(p, b)| (Point2::new(f(2.0) + f((p.x - 2.0).round()) * r, f(0.0)), f(b))).collect();
                let whole = finished("whole", revolved_about_y_at::<I>(poly, Revolution::Full, tol), tol);
                let tool = finished("tool", brick::<I>((d, 9.0), (-9.1, 9.3), (-9.2, 9.4), tol), tol);
                for (op, f) in [("less", 0), ("in", 1), ("less, and less again", 2)] {
                    let log = geom_core::k_stats::Bracket::open();
                    let got = match f {
                        0 => topo::subtract(&whole, &tool, tol),
                        1 => topo::intersect(&whole, &tool, tol),
                        _ => match topo::subtract(&whole, &tool, tol) {
                            Ok(BooleanResult::Body(b)) => topo::subtract(&b.body, &tool, tol),
                            other => other,
                        },
                    };
                    let left = log.finish().escalations;
                    let said: String = match &got {
                        Ok(BooleanResult::Empty) => "EMPTY".into(),
                        Ok(BooleanResult::Body(b)) => format!("OK {} {} {}", b.body.vertices().count(), b.body.edges().count(), b.body.faces().count()),
                        Err(e) => format!("REFUSED {e:?}").chars().take(100).collect(),
                    };
                    let first: Vec<String> = left.iter().take(2).map(|e| format!("{:?} terminal={}", e.predicate(), e.source.terminal_sliver)).collect();
                    println!("tube 1 +- {w:e} {what} {op}|{said}|{} left {first:?}", left.len());
                }
            }
        }
        return;
    }
    for (name, poly, d, tilt) in [
        ("torus x.5", arc_polygon(2, 1.0, Point2::new(2.0, 0.0)), 0.5, 0.0),
        ("cylinder tilted", vec![(Point2::new(0.0, -2.0), 0.0), (Point2::new(1.0, -2.0), 0.0), (Point2::new(1.0, 2.0), 0.0), (Point2::new(0.0, 2.0), 0.0)], 0.2, 1.1),
        ("ball", vec![(Point2::new(0.0, -1.0), 1.0f64), (Point2::new(0.0, 1.0), 0.0)], 0.2, 0.3),
        ("torus x1.5", arc_polygon(2, 1.0, Point2::new(2.0, 0.0)), 1.5, 0.0),
    ] {
        if only.as_ref().is_some_and(|o| !name.contains(o.as_str())) {
            continue;
        }
        let poly = poly.into_iter().map(|(p, b)| (Point2::new(f(p.x), f(p.y)), f(b))).collect();
        let whole = finished("whole", revolved_about_y_at::<I>(poly, Revolution::Full, tol), tol);
        let tool = finished("tool", brick::<I>((d, 9.0), (-9.1, 9.3), (-9.2, 9.4), tol), tol);
        let tool = if tilt == 0.0 { tool } else { tool.moved_by(&topo::Isometry::Proper(turn([0.0, 0.0, 1.0], tilt)), tol).unwrap() };
        let run = |what: String, got: &dyn Fn() -> Result<BooleanResult<I>, topo::BooleanError>| {
            let log = geom_core::k_stats::Bracket::open();
            let t = std::time::Instant::now();
            let got = got();
            let left = log.finish().escalations;
            let first = left.first().map(|e| format!("{:?} terminal={}", e.predicate(), e.source.terminal_sliver));
            let said: String = match &got {
                Ok(BooleanResult::Empty) => "EMPTY".into(),
                Ok(BooleanResult::Body(b)) => format!("OK {} {} {}", b.body.vertices().count(), b.body.edges().count(), b.body.faces().count()),
                Err(e) => format!("REFUSED {e:?}").chars().take(140).collect(),
            };
            println!("{what}|{said}|first {first:?} of {}|{:.1}", left.len(), t.elapsed().as_secs_f64());
            match got {
                Ok(BooleanResult::Body(b)) => Some(b.body),
                _ => None,
            }
        };
        let (Some(lo), Some(hi)) = (
            run(format!("{name} lo"), &|| topo::subtract(&whole, &tool, tol)),
            run(format!("{name} hi"), &|| topo::intersect(&whole, &tool, tol)),
        ) else {
            continue;
        };
        for (k, dir) in [(0.0, [1.0, 0.0, 0.0]), (0.5, [1.0, 0.0, 0.0]), (0.5, [0.0, 1.0, 0.0]), (0.99, [0.0, 0.0, 1.0]), (3.0, [1.0, 0.0, 0.0]), (3.0, [0.0, 1.0, 0.0]), (3.0, [0.0, 0.0, 1.0]), (20.0, [0.0, 1.0, 0.0])] {
            let m = hi.moved_by(&topo::Isometry::Proper(shift(dir.map(|c| c * k * eps))), tol).unwrap();
            let w = format!("{name} {k}eps{dir:?}");
            run(format!("{w} lo+hi"), &|| topo::union(&lo, &m, tol));
            run(format!("{w} hi-lo"), &|| topo::subtract(&m, &lo, tol));
            run(format!("{w} hi+hi"), &|| topo::union(&hi, &m, tol));
            run(format!("{w} hi*hi"), &|| topo::intersect(&hi, &m, tol));
        }
    }
}
