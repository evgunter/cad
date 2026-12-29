//! Reviewer's dump: what the pair and the n-ary Boolean say, to be compared
//! between two trees.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use std::hash::{Hash, Hasher};

use super::a_boolean_of_overlapping_solids::{Brick, assembled, bricks, op};
use test_utils::fuzz::{self, Rng};
use topo::{AtRestBody, BooleanOp, BooleanResult};

#[test]
fn review_dump() {
    let n: usize = std::env::var("DUMP").map_or(1, |x| x.parse().unwrap());
    let mut rng = Rng::from_seed(77);
    std::panic::set_hook(Box::new(|_| {}));
    for k in 0..n {
        let lattice = k % 3 != 0;
        let draw = |rng: &mut Rng| -> Brick {
            [(); 3].map(|()| {
                if lattice {
                    let a = rng.below(4);
                    (a as f64, (a + 1 + rng.below(4 - a)) as f64)
                } else {
                    let (a, b) = (rng.range(0.0, 4.0), rng.range(0.0, 4.0));
                    (a.min(b), a.max(b).max(a.min(b) + 0.3))
                }
            })
        };
        let (m, t) = (1 + rng.below(2), 1 + rng.below(4));
        let a: Vec<Brick> = (0..m).map(|_| draw(&mut rng)).collect();
        let b: Vec<Brick> = (0..t).map(|_| draw(&mut rng)).collect();
        for verb in [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union] {
            let said = std::panic::catch_unwind(|| match op(verb, &bricks(&a), &bricks(&b)) {
                Ok(BooleanResult::Empty) => "empty".to_string(),
                Ok(BooleanResult::Body(out)) => {
                    let text = format!(
                        "{:?} {:?} {:?} {:?} {:?} {:?} {:?}",
                        out.naming,
                        out.coincidences,
                        out.holdings,
                        out.lost,
                        out.dissolved,
                        out.joined,
                        topo::FinishedBody::records(&out.body)
                    );
                    let mut h = std::hash::DefaultHasher::new();
                    text.hash(&mut h);
                    format!("built {:x} {}", h.finish(), text.len())
                }
                Err(e) => format!("{e:?}"),
            });
            println!("DUMP {k} {verb:?} {}", said.unwrap_or("panic".into()));
        }
    }
}

/// Right prisms over triangles and boxes at whole numbers, along each axis.
fn shape(rng: &mut fuzz::Rng) -> AtRestBody<f64> {
    use geom_core::{Mat3, Tol, Vec3};
    let tol = Tol::witness();
    let n = |rng: &mut fuzz::Rng| rng.below(4) as f64;
    let body = loop {
        let mut p: Vec<(f64, f64)> = (0..3).map(|_| (n(rng), n(rng))).collect();
        let turn = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
        if turn == 0.0 {
            continue;
        }
        if turn < 0.0 {
            p.swap(1, 2);
        }
        let z = n(rng);
        break super::a_boolean_of_overlapping_solids::prism_over(
            &p,
            (z, z + 1.0 + rng.below(2) as f64),
        );
    };
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let mut turn = geom_core::Affine3::identity();
    turn.linear = match rng.below(3) {
        0 => Mat3::from_cols(x, y, z),
        1 => Mat3::from_cols(y, z, x),
        _ => Mat3::from_cols(z, x, y),
    };
    let map = geom_core::test_support::rigid(&turn, tol);
    topo::finish(
        topo::Built::of(topo::transform_rigid(&body, &map).unwrap()),
        tol,
    )
    .unwrap()
}

#[test]
fn review_dump_prisms() {
    let n: usize = std::env::var("DUMP").map_or(1, |x| x.parse().unwrap());
    let mut rng = Rng::from_seed(78);
    std::panic::set_hook(Box::new(|_| {}));
    for k in 0..n {
        let m = 1 + rng.below(4);
        let a: Vec<_> = (0..m).map(|_| shape(&mut rng)).collect();
        let b: Vec<_> = (0..1 + rng.below(3)).map(|_| shape(&mut rng)).collect();
        for verb in [BooleanOp::Subtract, BooleanOp::Intersect, BooleanOp::Union] {
            let said =
                std::panic::catch_unwind(|| match op(verb, &assembled(&a), &assembled(&b)) {
                    Ok(BooleanResult::Empty) => "empty".to_string(),
                    Ok(BooleanResult::Body(out)) => {
                        let text = format!(
                            "{:?} {:?} {:?} {:?} {:?} {:?} {:?}",
                            out.naming,
                            out.coincidences,
                            out.holdings,
                            out.lost,
                            out.dissolved,
                            out.joined,
                            topo::FinishedBody::records(&out.body)
                        );
                        let mut h = std::hash::DefaultHasher::new();
                        text.hash(&mut h);
                        format!("built {:x} {}", h.finish(), text.len())
                    }
                    Err(e) => format!("{e:?}"),
                });
            println!("DUMP {k} {verb:?} {}", said.unwrap_or("panic".into()));
        }
    }
}
