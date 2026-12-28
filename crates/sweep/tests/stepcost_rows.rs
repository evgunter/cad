//! **Scratch, never merged**: the twisted loft's shell, by its environment
//! (`STEP_THETA`, `STEP_D`, `STEP_FACTOR`; ε is the run's).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use crate::common::approx::{band, nurbs_walls, twisted_lofted};
use geom_core::{Tol, steplog};

fn var(name: &str, or: f64) -> f64 {
    std::env::var(name).map_or(or, |s| s.parse().unwrap())
}

#[test]
fn a_twisted_loft_is_shelled() {
    let (theta, d, factor) = (
        var("STEP_THETA", 0.3),
        var("STEP_D", 0.05),
        var("STEP_FACTOR", 1.0) as u32,
    );
    let allowance = geom_core::test_support::work_factor(factor);
    let lofted = twisted_lofted(theta);
    let at = std::time::Instant::now();
    let _q = steplog::scene("shell");
    let shelled = topo::shell(&lofted.body, d, Tol::witness(), allowance);
    println!(
        "STEP theta {theta} d {d} factor {factor} eps {:e}: {} in {:?}",
        Tol::witness().eps(),
        match &shelled {
            Ok(_) => "built".to_owned(),
            Err(e) => format!("{e:?}").chars().take(300).collect(),
        },
        at.elapsed()
    );
}

/// The wall's fit alone, over what is asked of it: the angles and the
/// distances of the environment's lists, else all.
#[test]
fn a_twisted_wall_is_fitted() {
    let list = |name: &str, or: &[f64]| {
        std::env::var(name).map_or(or.to_vec(), |s| {
            s.split(',').map(|x| x.parse().unwrap()).collect()
        })
    };
    for theta in list("STEP_THETAS", &[0.05, 0.3, 0.6, 1.2]) {
        let walls = nurbs_walls(&twisted_lofted(theta).body.into_body());
        for d in list("STEP_DS", &[0.01, 0.05, 0.2]) {
            for tolerance in list("STEP_EPS", &[1e-6, 1e-8, 1e-9, 1e-10]) {
                let _ = geom_brep::offset_fit::fit_offset_at(
                    &walls[0].1,
                    d,
                    tolerance,
                    band(),
                    geom_core::test_support::work_factor(2),
                );
            }
        }
    }
}

/// **One body, its walls whole and cut**: the volume asked at the suites'
/// resolution and at a thousandth of it, over a cylinder, a torus, a
/// cylinder of spline walls and a drum of them that bulges, each cut in
/// 2, 4, 8 and 16.
#[test]
fn one_body_cut_into_faces_several_ways() {
    use geom_core::Point2;
    use profile::test_support::bulge_loop;
    use sweep::{Revolution, test_support as ts};
    let tol = Tol::witness();
    let at = |heights: &[(f64, f64)], n: usize| {
        let sections: Vec<_> = heights
            .iter()
            .map(|&(_, r)| vec![bulge_loop(ts::arc_polygon(n, r, Point2::new(0.0, 0.0)))])
            .collect();
        let places: Vec<_> = heights
            .iter()
            .map(|&(z, _)| profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, z)))
            .collect();
        let degree = if heights.len() > 2 { 2 } else { 1 };
        sweep::loft_body::<f64>(&sections, &places, &sweep::LoftMatch::InOrder, degree, tol)
            .map(|l| l.body.into_body())
            .map_err(|e| format!("{e:?}").chars().take(200).collect::<String>())
    };
    let square = |r: f64| {
        [(0.0, 0.0), (r, 0.0), (r, 1.0), (0.0, 1.0)].map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec()
    };
    let mut bodies = vec![("cylinder".to_owned(), 1, Ok(ts::revolved_about_y(square(1.0), Revolution::Full, tol)))];
    for n in [2, 4, 8, 16] {
        bodies.push(("cylinder".to_owned(), n, Ok(ts::disc_of_arcs(n, 1.0, 1.0, tol))));
        let ring = ts::arc_polygon(n, 0.4, Point2::new(1.0, 0.0));
        bodies.push(("torus".to_owned(), n, Ok(ts::revolved_about_y(ring, Revolution::Full, tol))));
        bodies.push(("splinecylinder".to_owned(), n, at(&[(0.0, 1.0), (1.0, 1.0)], n)));
        bodies.push(("splinedrum".to_owned(), n, at(&[(0.0, 1.0), (0.5, 1.3), (1.0, 1.0)], n)));
    }
    for (name, n, body) in bodies {
        let body = match body {
            Ok(b) => b,
            Err(e) => {
                println!("CUT {name} {n} not built: {e}");
                continue;
            }
        };
        let faces = body.faces().count();
        let body = {
            let _q = steplog::scene(&format!("cut:{name}:{n}:finish"));
            sweep::test_support::finished("a cut body", body, tol)
        };
        for (what, part) in [("pinned", 1.0), ("fine", 1e-3)] {
            let _q = steplog::scene(&format!("cut:{name}:{n}:{what}"));
            let m = topo::mass_properties(&body, tol, topo::test_support::resolution(topo::test_support::pinned_len(tol) * part));
            match m {
                Ok(m) => println!("CUT {name} {n} {what} faces {faces} volume {:?} stop {:?}", m.enclosure.volume_bracket(), m.stop),
                Err(e) => println!("CUT {name} {n} {what} faces {faces} refused {e:?}"),
            }
        }
    }
}

/// **A plate drilled**: `n` holes, round or square, as one n-ary operation
/// and, round, one operation a hole.
#[test]
fn a_plate_is_drilled() {
    use geom_core::Point2;
    use sweep::test_support as ts;
    let tol = Tol::witness();
    for (kind, chain) in [("square", false), ("round", false), ("round", true)] {
        for (cols, rows) in [(5, 5), (10, 10), (20, 20), (30, 20)] {
            let n = cols * rows;
            let how = if chain { "chain" } else { "one" };
            // `STEP_PLATE=round:one:25` is that plate alone.
            if std::env::var("STEP_PLATE").is_ok_and(|p| p != format!("{kind}:{how}:{n}")) {
                continue;
            }
            let plate = ts::finished("the plate", ts::block::<f64>(cols as f64, rows as f64, 0.5, tol), tol);
            let tools: Vec<_> = (0..n)
                .map(|k| {
                    let at = Point2::new((k % cols) as f64 + 0.5, (k / cols) as f64 + 0.5);
                    let tool = if kind == "round" {
                        ts::cylinder_of_arcs_at(2, 0.25, at, -0.25, 1.0, tol)
                    } else {
                        ts::brick::<f64>((at.x - 0.25, at.x + 0.25), (at.y - 0.25, at.y + 0.25), (-0.25, 0.75), tol)
                    };
                    ts::finished("a tool", tool, tol)
                })
                .collect();
            let started = std::time::Instant::now();
            let how = if chain { "chain" } else { "one" };
            let q = steplog::scene(&format!("plate:{kind}:{how}:{n}"));
            let built = if chain {
                let mut held = plate;
                let mut ok = true;
                for tool in &tools {
                    match topo::subtract(&held, tool, tol) {
                        Ok(topo::BooleanResult::Body(b)) => held = b.body,
                        _ => ok = false,
                    }
                }
                ok
            } else {
                let members: Vec<_> = std::iter::once(&plate)
                    .chain(&tools)
                    .enumerate()
                    .map(|(rank, body)| topo::NaryMember::<f64> { body, rank: rank as _ })
                    .collect();
                let run = topo::nary_boolean(topo::NaryOp::Subtract, &members, topo::SweepStrategy::Realized, tol);
                matches!(run.end, topo::NaryEnd::Built)
            };
            drop(q);
            println!("PLATE {kind} {how} {n} built {built} {:?}", started.elapsed());
            if started.elapsed().as_secs() > 240 {
                break;
            }
        }
    }
}

/// **Two bodies of equal bits**, checked in one operation: one object twice,
/// and two built apart.
#[test]
fn two_equal_bodies_are_checked() {
    use geom_core::Point2;
    use profile::test_support::bulge_loop;
    use sweep::test_support as ts;
    let tol = Tol::witness();
    let build = || {
        let ring = |r: f64| vec![bulge_loop(ts::arc_polygon(4, r, Point2::new(0.0, 0.0)))];
        let at = |z: f64| profile::SketchPlane::xy_at(geom_core::Point3::new(0.0, 0.0, z));
        let drum = sweep::loft_body::<f64>(
            &[ring(1.0), ring(1.3), ring(1.0)],
            &[at(0.0), at(0.5), at(1.0)],
            &sweep::LoftMatch::InOrder,
            2,
            tol,
        )
        .unwrap()
        .body
        .into_body();
        let ball = ts::revolved_about_y(
            vec![(Point2::new(0.0, -1.0), 1.0), (Point2::new(0.0, 1.0), 0.0)],
            sweep::Revolution::Full,
            tol,
        );
        [("drum", drum), ("twisted", twisted_lofted(0.3).body.into_body()), ("ball", ball)]
    };
    let (a, b) = (build(), build());
    for ((name, x), (_, y)) in a.iter().zip(&b) {
        for (how, pair) in [("alone", vec![x]), ("same", vec![x, x]), ("apart", vec![x, y])] {
            let ok = steplog::within('O', Box::leak(format!("equal:{name}:{how}").into_boxed_str()), "", || {
                pair.iter().all(|b| topo::validate_geometric(b, tol).is_ok())
            }, |_| None);
            println!("EQUAL {name} {how} {ok}");
        }
    }
    // Doors that read what a curve or a surface holds: a cut, a split's
    // plane being a brick's wall, and a wall moved.
    for (at, name) in [(0, "drum"), (1, "twisted")] {
        for what in ["cut", "shell"] {
            for how in ["alone", "same", "apart"] {
                // Fresh bodies each time, so that nothing is held at the start.
                let mut pair = vec![ts::finished("a body", build().into_iter().nth(at).unwrap().1, tol)];
                if how == "apart" {
                    pair.push(ts::finished("a body", build().into_iter().nth(at).unwrap().1, tol));
                }
                let brick = ts::finished("a brick", ts::brick::<f64>((0.31, 5.0), (-5.0, 5.0), (-1.0, 2.0), tol), tol);
                let asked = if how == "alone" { vec![0] } else { vec![0, pair.len() - 1] };
                let ok: Vec<String> = steplog::within('O', Box::leak(format!("equal:{name}:{what}:{how}").into_boxed_str()), "", || {
                    asked.iter().map(|&k| if what == "cut" {
                        topo::subtract(&pair[k], &brick, tol).map_or_else(|e| steplog::head(&e), |_| "built".to_owned())
                    } else {
                        topo::shell(&pair[k], 0.05, tol, geom_core::test_support::work_factor(1)).map_or_else(|e| steplog::head(&e), |_| "built".to_owned())
                    }).collect()
                }, |_| None);
                println!("EQUAL {name} {what} {how} {ok:?}");
            }
        }
    }
}
