//! REVIEW PROBE (widths-as-signs): the fillet model's box corner, the
//! door asked of the whole body and of the pair `2v1` x `9v1`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]

use sweep::blend::build::fillet_edges;
use sweep::test_support::at_rest;
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};

use crate::band_planar_cut_off::{D, tol};
use crate::band_turn_overrun_chamfer::{ends, point_at};
use crate::common::operands::leaning_turn;

#[test]
fn review_was_fillet_probe() {
    let lean: f64 = std::env::var("WAS_LEAN").ok().and_then(|s| s.parse().ok()).unwrap_or(0.0);
    for order in [false, true] {
        let (body, mut edges) = leaning_turn(lean);
        if order {
            edges.reverse();
        }
        let out = fillet_edges(&at_rest(&body, tol()), &edges, D, tol()).map_err(|e| e.error).expect("builds");
        let b = &out.body;
        let band = geom_core::Band::linear(tol()).expect("band");
        let budgets = Budgets { max_cell_depth: DEFAULT_MAX_CELL_DEPTH, max_cell_pairs: 65_536 };
        let of = topo::geometric(b, tol()).expect("tier 3");
        let all: Vec<_> = b.faces().map(|(k, _)| k).collect();
        let whole = embedded(&of, all.clone(), band, budgets);
        println!("FILLET order={order} lean={lean} whole: {:?}", whole);
        let named = |s: &str| all.iter().copied().find(|k| format!("{k:?}").contains(&format!("({s})")));
        for k in &all {
            println!("FILLET face {k:?}");
        }
        for (x, y) in [("2v1", "9v1"), ("2v1", "12v1")] {
            let (Some(fx), Some(fy)) = (named(x), named(y)) else {
                println!("FILLET no faces {x} {y}");
                continue;
            };
            let pair = embedded(&of, vec![fx, fy], band, budgets);
            println!("FILLET order={order} pair {x}x{y}: {:?}", pair);
            for (e, _) in b.edges() {
                let fs = topo::edge_faces(b, e);
                if (fs[0] == fx && fs[1] == fy) || (fs[0] == fy && fs[1] == fx) {
                    let [v0, v1] = ends(b, e);
                    let edge = b.get_edge(e).expect("edge");
                    println!(
                        "FILLET shared edge {e:?} of {x}x{y}: {:?} -> {:?}; curve {:?}",
                        point_at(b, v0),
                        point_at(b, v1),
                        b.get_curve_geom(edge.curve)
                    );
                }
            }
            for f in [fx, fy] {
                println!("FILLET face {f:?}: surface {:?}", b.face_surface(f).ok());
            }
        }
    }
}
