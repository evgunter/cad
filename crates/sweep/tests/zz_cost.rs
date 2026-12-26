#![allow(warnings, clippy::all)]
use geom_core::{Affine3, Point2, Tol, Vec3};
use profile::ProfileLoop;
use profile::test_support::bulge_loop;
use std::time::Instant;

fn ring(n: usize, r: f64, turn: f64, bulge: f64) -> Vec<ProfileLoop<f64>> {
    let at = |k: usize| std::f64::consts::TAU * (k as f64) / (n as f64) + turn;
    vec![bulge_loop(
        (0..n)
            .map(|k| {
                let rr = if k % 2 == 0 { r } else { 0.9 * r };
                (Point2::new(rr * at(k).cos(), rr * at(k).sin()), bulge)
            })
            .collect(),
    )]
}

type Case = (
    &'static str,
    Vec<Vec<ProfileLoop<f64>>>,
    Vec<Affine3<f64>>,
    sweep::LoftMatch<f64>,
    usize,
);

fn cases() -> Vec<Case> {
    let up = |zs: &[f64]| {
        zs.iter()
            .map(|&z| Affine3::translation(Vec3::new(0.0, 0.0, z)))
            .collect::<Vec<_>>()
    };
    let tau = std::f64::consts::TAU;
    vec![
        (
            "48 corners, 6 sections, cubic, turning",
            (0..6)
                .map(|k| ring(48, 2.0 + 0.1 * k as f64, 0.03 * k as f64, 0.0))
                .collect(),
            up(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0]),
            sweep::LoftMatch::InOrder,
            3,
        ),
        (
            "20 corners to 28, wrapped",
            vec![ring(20, 2.0, 0.0, 0.0), ring(28, 1.6, 0.0, 0.0)],
            up(&[0.0, 1.0]),
            sweep::LoftMatch::Wrap,
            1,
        ),
        (
            "24 arcs, 3 sections, quadratic",
            (0..3)
                .map(|k| ring(24, 2.0 + 0.1 * k as f64, 0.03 * k as f64, 0.05))
                .collect(),
            up(&[0.0, 1.0, 2.0]),
            sweep::LoftMatch::InOrder,
            2,
        ),
        (
            "a corner of 24 pinned through 4, cubic",
            vec![ring(24, 2.0, 0.0, 0.0); 4],
            (0..4)
                .map(|k| {
                    sweep::test_support::turn_about(
                        [2.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0],
                        -0.1 * k as f64,
                    )
                })
                .collect(),
            sweep::LoftMatch::InOrder,
            3,
        ),
        (
            "8 corners turned hard, quadratic",
            (0..3).map(|k| ring(8, 2.0, 0.35 * k as f64, 0.0)).collect(),
            up(&[0.0, 1.0, 2.0]),
            sweep::LoftMatch::InOrder,
            2,
        ),
    ]
}

#[test]
fn zz_cost() {
    let tol = Tol::witness();
    let mut said = String::new();
    for i in 0..cases().len() {
        let runs: Vec<String> = (0..3).map(|_| std::thread::Builder::new().stack_size(64 << 20).spawn(move || {
            let (_, sections, ms, how, degree) = cases().swap_remove(i);
            let places = sweep::test_support::rigid_places(&ms, tol);
            let t = Instant::now();
            let built = sweep::loft_body::<f64>(&sections, &places, &how, degree, tol);
            let loft = t.elapsed().as_secs_f64();
            match built {
                Err(e) => format!("loft {loft:.3} s refuses {:.300}", e.to_string()),
                Ok(l) => std::thread::spawn(move || {
                    let t = Instant::now();
                    let marks = topo::contact_marks(&l.body, tol).unwrap();
                    let marked = t.elapsed().as_secs_f64();
                    let un = marks.iter().filter(|(_, m)| **m == topo::ContactMark::Unmarked).count();
                    format!("loft {loft:.3} s, marks {marked:.3} s, {} edges, {un} unmarked", marks.iter().count())
                }).join().unwrap(),
            }
        }).unwrap().join().unwrap()).collect();
        said += &format!("\n{}: {}", cases()[i].0, runs.join(" | "));
    }
    panic!("COST{said}");
}
