//! One body cut in two by a box and put together again: what main builds, does this build?
use super::net::uniform;
use super::ops::*;
use geom::NurbsCurve3;
use geom_core::spline::KnotVector;
use geom_core::{Point2, Point3};
use std::time::Instant;
use topo::BooleanResult;

fn walls(name: &str, b: &Solid) {
    for (f, _) in b.faces() {
        if let Ok(s) = b.face_surface(f) {
            if let Some(n) = s.spline_chart() {
                let t = Instant::now();
                let r = topo::review_one_sheet(s);
                println!("CUT {name}: a wall {:?}, degrees {:?}, shown {r} {:.2}s", n.control_counts(),
                    (n.knot_values_u().degree(), n.knot_values_v().degree()), t.elapsed().as_secs_f64());
            }
        }
    }
}
fn cut(name: &str, whole: Solid, tool: Solid) {
    walls(name, &whole);
    let whole_volume = vol(&whole);
    for (t, whole, tool) in [("", whole.clone(), tool.clone()), ("TURNED ", turn(&whole), turn(&tool))] {
        let (Some(l), Some(r)) = (
            run(&format!("{t}{name}: less"), topo::subtract, &whole, &tool),
            run(&format!("{t}{name}: common"), topo::intersect, &whole, &tool),
        ) else { continue };
        println!("CUT {t}{name}: parts {:.9} + {:.9} against {whole_volume:.9}", vol(&l), vol(&r));
        run(&format!("{t}{name}: UNION l r"), topo::union, &l, &r);
        run(&format!("{t}{name}: UNION r l"), topo::union, &r, &l);
        run(&format!("{t}{name}: common l r"), topo::intersect, &l, &r);
        run(&format!("{t}{name}: l less r"), topo::subtract, &l, &r);
    }
}
/// `prisms.py`'s whole bodies, leaning.
#[test]
fn c_lean() {
    let dir = std::env::var("PRISMS").unwrap();
    for lean in ["0.0", "2.0", "2.6", "4.0"] {
        if !lean.contains(&std::env::var("ONLY").unwrap_or_default()) { continue; }
        let text = std::fs::read_to_string(format!("{dir}/whole {lean}_a.step")).unwrap();
        let Some(b) = read(lean, &text) else { continue };
        cut(&format!("lean {lean}, through the wall"), b.clone(), boxed((-9., 9.), (-9., 0.1), (-9., 9.)));
    }
}
/// A bar of round or square section swept along a coil.
#[test]
fn c_spring() {
    let turns: f64 = std::env::var("TURNS").unwrap().parse().unwrap();
    let round = std::env::var("ROUND").is_ok();
    let per = 12.0;
    let n = (per * turns) as usize + 1;
    let pts: Vec<Point3<f64>> = (0..n).map(|i| {
        let a = std::f64::consts::TAU * i as f64 / per;
        Point3::new(a.cos(), a.sin(), 0.5 * i as f64 / per)
    }).collect();
    let path = NurbsCurve3::new(KnotVector::clamped(uniform(n, 3), 3).unwrap(), pts, vec![1.0; n]).unwrap();
    let h = 0.08;
    let bulge = if round { 0.41421356237309503 } else { 0.0 };
    let sec = [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| (Point2::new(x, y), bulge));
    let sq = vec![profile::test_support::bulge_loop(sec.to_vec())];
    let name = format!("spring {turns} {}", if round { "round" } else { "square" });
    let t = Instant::now();
    match sweep::sweep_body::<f64>(&sq, start(&path), &path, n, 3, tol()) {
        Ok(b) => {
            println!("CUT {name}: swept in {:.1}s, volume {:.9}", t.elapsed().as_secs_f64(), vol(&b.body));
            cut(&name, b.body, boxed((-9., 9.), (-9., 9.), (-9., 0.23)));
        }
        Err(e) => println!("CUT {name}: no sweep {:.300}", format!("{e:?}")),
    }
}
/// A leaning loft: square sections, each moved `lean` along x per unit of height, a little curved.
#[test]
fn c_loft_leans() {
    let lean: f64 = std::env::var("LEAN").unwrap().parse().unwrap();
    let place = |i: usize| (lean * i as f64 + 0.1 * (i * i) as f64, 0.0);
    let s: Vec<_> = (0..3).map(|i| square(1.0, 1.0, 0.0, place(i), 0.0)).collect();
    let name = format!("loft leaning {lean}");
    let Some(b) = loft(&name, s, &sweep::test_support::stacked_at(&[0.0, 1.0, 2.0]), 2) else { return };
    cut(&name, b, boxed((-99., 99.), (-9., 9.), (0.7, 9.)));
}
/// The dished end of a tank, whole and in its size.
#[test]
fn c_torus_of_a_size() {
    let k: f64 = std::env::var("SIZE").unwrap().parse().unwrap();
    // A loft of round sections, bulging as a wild ring does.
    let q = 0.41421356237309503;
    let s: Vec<_> = [1.0, 0.95, 0.5, 0.2].iter().map(|r| square(k * r, k * r, 0.0, (0., 0.), q)).collect();
    let name = format!("dish of {k} m");
    let z = [0.0, 0.3, 0.55, 0.6].map(|z| k * z);
    let Some(b) = loft(&name, s, &sweep::test_support::stacked_at(&z), 3) else { return };
    cut(&name, b, boxed((-9e2, 0.1 * k), (-9e2, 9e2), (-9e2, 9e2)));
}
