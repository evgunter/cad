//! **Two tall blocks side by side whose touching sides lean within ε build as
//! flush ones do**, assembled and then split across: the solids overlap by no
//! more than that anywhere, which is a tie, however tall the blocks are.
#![allow(clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use profile::{ProfileLoop, RawLoop as _, SketchPlane};
use sweep::test_support::{extruded, finished};
use topo::splitting::split;
use topo::{AtRestBody, SplitPart};

fn block(corners: &[(f64, f64)], height: f64) -> AtRestBody<f64> {
    let corners = corners.iter().map(|&(x, y)| Point2::new(x, y));
    let (plane, tol) = (SketchPlane::xy(), Tol::witness());
    let body = extruded(plane, vec![ProfileLoop::polygon(corners)], height, tol);
    finished("a block", body, tol)
}

/// The two blocks `height` tall in one body, their sides 0.5 wide on `x = 0`,
/// the second's leaning `lean` into the first at its far end, and the first's
/// side starting `before` ahead of the second's.
fn side_by_side(height: f64, before: f64, lean: f64, swapped: bool) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let first = [(-0.5, -before), (0.0, -before), (0.0, 0.5), (-0.5, 0.5)];
    let second = [(0.0, 0.0), (0.5, 0.0), (0.5, 0.5), (-lean, 0.5)];
    let mut blocks = [first, second];
    if swapped {
        blocks.reverse();
    }
    let mut both = topo::Assembled::<f64>::new();
    for corners in &blocks {
        both.graft_finished(&block(corners, height), None, tol)
            .expect("a solid");
    }
    topo::finish_assembled(both, tol).expect("two solids").body
}

#[test]
fn two_leaning_blocks_are_split_as_flush_ones() {
    let tol = Tol::witness();
    let across = Point3::new(0.0, 0.4, 0.0);
    let plane = topo::test_support::split_plane(across, Vec3::new(0.0, 1.0, 0.0), tol);
    for height in [0.5, 20.0] {
        for before in [0.0, 1.0] {
            for lean in [
                0.0, 0.9, 0.5, -0.3, -0.9, -3.0, -6.0, -9.0, -12.0, -20.0, -40.0, -200.0,
            ] {
                let said = std::panic::catch_unwind(|| {
                    let both = side_by_side(height, before, lean * tol.eps(), false);
                    let own = if both.records().rows().is_empty() {
                        "no rows".to_owned()
                    } else {
                        let c = both.validate_pseudomanifold(both.records(), tol);
                        if c.is_ok() {
                            "ok".to_owned()
                        } else {
                            format!("{c:?}").chars().take(330).collect::<String>()
                        }
                    };
                    let cut = match split(&both, &plane, tol) {
                        Err(e) => format!("{e:?}").chars().take(330).collect::<String>(),
                        Ok(h) => format!(
                            "{:?}",
                            [h.above, h.below].map(|h| match h {
                                SplitPart::Body(h) => h.solids().count(),
                                _ => 0,
                            })
                        ),
                    };
                    format!("built; own census {own}; split {cut}")
                });
                let said = said.unwrap_or_else(|e| {
                    let s = e.downcast_ref::<String>().cloned().unwrap_or_default();
                    format!("PANIC {}", s.chars().take(400).collect::<String>())
                });
                println!("POSE h={height} before={before} lean={lean} | {said}");
            }
        }
    }
    panic!("shown");
}
