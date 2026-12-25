//! Review probe b: a loft's corner that its own solid touches.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Point2, Tol};
use profile::RawLoop;
use sweep::Section;
use sweep::test_support::{brick, finished, stacked_at};
use topo::{AtRestBody, BooleanResult, validate_pseudomanifold};

fn loft(radii: [f64; 3], turn: f64, degree: usize, tol: Tol) -> AtRestBody<f64> {
    let sections: Vec<Section> = radii
        .iter()
        .enumerate()
        .map(|(i, &r)| {
            // the last station square to the axes
            let (s, c) = (turn * (i as f64 - 2.0)).sin_cos();
            let sq = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                .map(|(x, y): (f64, f64)| Point2::new(r * (c * x - s * y), r * (s * x + c * y)));
            vec![RawLoop::polygon(sq)]
        })
        .collect();
    let body = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        degree,
        tol,
    )
    .expect("loft")
    .body
    .into_body();
    finished("loft", body, tol)
}

#[test]
fn probe_loft_corner_touched_by_its_own_solid() {
    let tol = Tol::witness();
    for (radii, turn, degree) in [
        ([1.0, 1.4, 1.0], 0.0, 2),
        ([1.4, 1.0, 1.0], 0.0, 2),
        ([1.0, 1.2, 1.0], 0.2, 2),
        ([1.0, 1.2, 1.0], 0.0, 1),
    ] {
        let l = loft(radii, turn, degree, tol);
        let b = |x, y, z, w| finished(w, brick::<f64>(x, y, z, tol), tol);
        let far = b((1.0, 2.0), (1.0, 2.0), (2.0, 3.0), "far");
        let post = b((-0.4, 0.4), (-0.4, 0.4), (1.5, 3.2), "post");
        let arm = b((-0.6, 1.7), (-0.6, 1.7), (2.7, 3.4), "arm");
        let join = |x: &AtRestBody<f64>, y: &AtRestBody<f64>, w: &str| match topo::union(x, y, tol)
        {
            Ok(BooleanResult::Body(p)) => Some(p),
            Ok(BooleanResult::Empty) => None,
            Err(e) => {
                println!(
                    "{radii:?} {turn} {degree}: {w} refused: {}",
                    format!("{e:?}").chars().take(400).collect::<String>()
                );
                None
            }
        };
        let Some(lp) = join(&l, &post, "loft+post") else {
            continue;
        };
        let Some(fa) = join(&far, &arm, "far+arm") else {
            continue;
        };
        let Some(all) = join(&lp.body, &fa.body, "all") else {
            continue;
        };
        let r = validate_pseudomanifold(&all.body, all.contacts(), tol);
        println!(
            "{radii:?} {turn} {degree}: solids {} contacts empty {} tier 3′ {r:?}",
            all.body.solids().count(),
            all.contacts().is_empty()
        );
    }
    panic!("report");
}
