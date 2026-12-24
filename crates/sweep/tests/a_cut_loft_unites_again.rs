//! probe
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{brick, finished, stacked_at};
use topo::{AtRestBody, BooleanResult};

fn loft(ws: &[f64], turn: f64, bulge: f64, tol: Tol) -> AtRestBody<f64> {
    let sections: Vec<_> = ws
        .iter()
        .enumerate()
        .map(|(i, w)| {
            let a = turn * i as f64;
            let r = |x: f64, y: f64| {
                (
                    Point2::new(
                        w * (x * a.cos() - y * a.sin()),
                        w * (x * a.sin() + y * a.cos()),
                    ),
                    bulge,
                )
            };
            vec![bulge_loop(vec![
                r(-1., -1.),
                r(1., -1.),
                r(1., 1.),
                r(-1., 1.),
            ])]
        })
        .collect();
    let zs: Vec<f64> = (0..ws.len()).map(|i| i as f64).collect();
    let l = sweep::loft_body::<f64>(&sections, &stacked_at(&zs), 2, tol).unwrap();
    finished("loft", l.body.into_body(), tol)
}
fn get(r: Result<BooleanResult<f64>, topo::BooleanError>, w: &str) -> Option<AtRestBody<f64>> {
    match r {
        Ok(BooleanResult::Body(b)) => {
            for k in &b.naming.merge_skipped {
                println!("SKIP {w}: {} faces, {:?}", k.faces.len(), k.reason);
            }
            println!(
                "{w}: ok faces {} edges {}",
                b.body.faces().count(),
                b.body.edges().count()
            );
            Some(b.body)
        }
        Ok(_) => {
            println!("{w}: not a body");
            None
        }
        Err(e) => {
            println!(
                "{w}: ERR {}",
                format!("{e:?}").chars().take(700).collect::<String>()
            );
            None
        }
    }
}
const LOFTS: [(&str, [f64; 3], f64, f64); 4] = [
    ("rod", [1.0, 1.0, 1.0], 0.0, 0.414_213_562_373_095_1),
    ("barrel", [1.0, 1.2, 1.0], 0.0, 0.0),
    ("round", [1.0, 1.2, 1.0], 0.0, 0.198_912_367_379_658),
    ("twist", [1.0, 1.0, 1.0], 0.2, 0.0),
];
fn pose(l: usize, cut: usize, flip: bool) {
    let t = Tol::witness();
    let (n, ws, turn, bulge) = LOFTS[l];
    let a = if n == "rod" {
        let c = |x: f64, y: f64| (Point2::new(x, y), bulge);
        finished("rod", sweep::test_support::prism::<f64>(vec![c(-1., -1.), c(1., -1.), c(1., 1.), c(-1., 1.)], 2.0, t), t)
    } else {
        loft(&ws, turn, bulge, t)
    };
    let big = 5.0;
    let h = finished(
        "h",
        match cut {
            0 => brick::<f64>((-big, big), (-big, big), (0.6, big), t),
            1 => brick::<f64>((-big, big), (0.13, big), (-big, big), t),
            _ => brick::<f64>((0.5, big), (-0.2, 0.3), (0.6, big), t),
        },
        t,
    );
    let x = get(topo::subtract(&a, &h, t), &format!("{n} {cut} A-H")).unwrap();
    let y = get(topo::intersect(&a, &h, t), &format!("{n} {cut} A^H")).unwrap();
    for (w, b) in [("X", &x), ("Y", &y)] {
        for (k, _) in b.edges() {
            let c = b.edge(k).unwrap().certified().unwrap();
            let (p, q) = c.params();
            if let geom::Curve3::Nurbs(net) = c.carrier() {
                println!(
                    "  {w} {k:?} {:?} -> {:?} NURBS deg {} n {} params {p:?} {q:?}",
                    c.carrier().eval(p),
                    c.carrier().eval(q),
                    net.knot_values().degree(),
                    net.control().len()
                );
            } else {
                println!(
                    "  {w} {k:?} {:?} {:?} -> {:?}",
                    c.carrier().kind(),
                    c.carrier().eval(p),
                    c.carrier().eval(q)
                );
            }
        }
    }
    let (p, q) = if flip { (&y, &x) } else { (&x, &y) };
    let v = |b: &AtRestBody<f64>| {
        topo::mass_properties(b, t, topo::test_support::pinned_resolution(t))
            .map(|m| (m.enclosure.volume, m.enclosure.surface_area))
    };
    if let Some(u) = get(topo::union(p, q, t), &format!("{n} {cut} union")) {
        println!("V,A {:?} of {:?}; faces {} of {}, edges {} of {}, vertices {} of {}", v(&u), v(&a), u.faces().count(), a.faces().count(), u.edges().count(), a.edges().count(), u.vertices().count(), a.vertices().count());
    }
}
macro_rules! poses { ($($n:ident $l:literal $c:literal $f:literal;)*) => { $(#[test] fn $n() { pose($l, $c, $f); })* } }
poses! { barrel_z 1 0 false; barrel_z_f 1 0 true; barrel_y 1 1 false; barrel_n 1 2 false; round_z 2 0 false; round_y 2 1 false; round_n 2 2 false; twist_z 3 0 false; twist_y 3 1 false; twist_n 3 2 false; rod_z 0 0 false; rod_y 0 1 false; }
