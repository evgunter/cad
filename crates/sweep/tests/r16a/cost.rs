//! Review probe: what the reading costs, on faces of many edges.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Band, Point2, Tol, WorkAllowance};
use sweep::test_support::{extruded, sketch_at};
use topo::Body;

fn tol() -> Tol {
    Tol::witness()
}
fn ring(v: Vec<(Point2<f64>, f64)>) -> profile::ProfileLoop<f64> {
    profile::test_support::bulge_loop(v)
}
/// A gear of `n` teeth, its tips and roots straight or arcs.
fn gear(n: usize, bend: f64) -> Body<f64> {
    let r = n as f64 / 6.0;
    let mut v = vec![];
    for i in 0..n {
        for (k, (rad, b)) in [(r, bend), (r, 0.0), (r + 0.6, bend), (r + 0.6, 0.0)].into_iter().enumerate() {
            let a = (i as f64 + k as f64 / 4.0) / n as f64 * core::f64::consts::TAU;
            v.push((Point2::new(rad * a.cos(), rad * a.sin()), b));
        }
    }
    extruded(sketch_at(0.0), vec![ring(v)], 1.0, tol())
}
fn plate(n: usize, round: bool) -> Body<f64> {
    let m = n as f64;
    let p = |x: f64, y: f64| Point2::new(x, y);
    let mut loops = vec![ring(vec![(p(0.0, 0.0), 0.0), (p(m, 0.0), 0.0), (p(m, m), 0.0), (p(0.0, m), 0.0)])];
    for i in 0..n {
        for j in 0..n {
            let (x, y) = (i as f64 + 0.3, j as f64 + 0.3);
            loops.push(ring(if round {
                vec![(p(x + 0.4, y + 0.2), 1.0), (p(x, y + 0.2), 1.0)]
            } else {
                vec![(p(x, y), 0.0), (p(x + 0.4, y), 0.0), (p(x + 0.4, y + 0.4), 0.0), (p(x, y + 0.4), 0.0)]
            }));
        }
    }
    extruded(sketch_at(0.0), loops, 0.5, tol())
}
#[test]
fn r16a_cost() {
    let cases: Vec<(String, Body<f64>)> = [6, 12, 24, 48]
        .iter()
        .flat_map(|&n| [(format!("straight gear {n}"), gear(n, 0.0)), (format!("arc gear {n}"), gear(n, 0.05))])
        .chain([3, 5, 8].iter().flat_map(|&n| {
            [(format!("plate {n}x{n} square"), plate(n, false)), (format!("plate {n}x{n} round"), plate(n, true))]
        }))
        .collect();
    let only = std::env::var("R16_ONLY").unwrap_or_default();
    for (name, body) in cases {
        if !name.contains(&only) {
            continue;
        }
        let body = topo::finish(topo::Built::of(body), tol()).unwrap();
        let moves: Vec<topo::ChartMove<f64>> = {
            let mut groups = std::collections::BTreeMap::<_, Vec<topo::FaceKey>>::new();
            for (f, d) in body.faces() {
                groups.entry(d.surface).or_default().push(f);
            }
            groups.into_values()
        }
            .map(|faces| topo::ChartMove {
                distance: body.get_face(faces[0]).unwrap().sense.signed(-0.02),
                faces,
            })
            .collect();
        let mut best = f64::MAX;
        let mut how = String::new();
        for _ in 0..3 {
            let mut b: Body<f64> = (*body).clone();
            let at = std::time::Instant::now();
            let band = Band::linear(tol()).unwrap();
            let r = if name.contains("straight") || name.contains("square") {
                topo::offset_planes_together(&mut b, &moves, band, tol())
            } else {
                topo::offset_surfaces_together(&mut b, &moves, band, tol(), WorkAllowance::ONE)
            };
            best = best.min(at.elapsed().as_secs_f64());
            how = format!("{:.90}", format!("{:?}", r.map(|_| "ok")));
        }
        let at = std::time::Instant::now();
        let s = topo::shell(&body, 0.02, tol(), WorkAllowance::ONE).map(|_| "ok");
        println!("C {name}: door {:.0} ms ({how}); shell {:.0} ms ({:.120})", best * 1e3, at.elapsed().as_secs_f64() * 1e3, format!("{s:?}"));
    }
}
