//! Probes: an op over an operand of two pieces that rest on each other
//! with no record. Prints one line per case; run on two trees and diffed.
#![allow(dead_code, unreachable_pub)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod common {
    pub mod arc_seats;
}
use common::arc_seats;
mod fuzz;
mod hand;
mod pr_rows;
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, sketch_at};
use topo::*;

pub fn tol() -> Tol {
    Tol::witness()
}
pub type Loop = Vec<(f64, f64, f64)>;

pub fn prism(loops: &[Loop], z0: f64, h: f64) -> Body<f64> {
    let l = loops
        .iter()
        .map(|c| bulge_loop(c.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect()))
        .collect();
    extruded(sketch_at(z0), l, h, tol())
}
pub fn fin(b: Body<f64>) -> AtRestBody<f64> {
    finish(Built::of(b), tol()).unwrap()
}
pub fn many(solids: Vec<Body<f64>>) -> Result<AtRestBody<f64>, String> {
    let mut it = solids.into_iter();
    let mut all = it.next().unwrap();
    for s in it {
        graft_disjoint_all_keyed(&mut all, &s).unwrap();
    }
    finish_assembled(Assembled::of_solids(all), tol())
        .map(|c| c.body)
        .map_err(|e| format!("operand: {} findings", e.as_slice().len()))
}
pub fn vol(b: &AtRestBody<f64>) -> f64 {
    props::mass_properties_structural(b, tol()).map_or(f64::NAN, |m| m.volume)
}
/// One line: what came back, judged by the pseudomanifold validator.
pub fn say(r: &Result<BooleanResult<f64>, BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Empty) => "EMPTY".into(),
        Ok(BooleanResult::Body(b)) => judge(&b.body),
        Err(e) => {
            let s = format!("{e}");
            format!("ERR {:?} | {}", e.kind(), &s[..s.len().min(260)])
        }
    }
}
pub fn judge(b: &AtRestBody<f64>) -> String {
    let v = validate_pseudomanifold(b, b.records(), tol());
    match v {
        Ok(_) => format!("OK solids={} vol={:.6}", b.solids().count(), vol(b)),
        Err(e) => format!(
            "BAD({}) solids={} vol={:.6}",
            e.len(),
            b.solids().count(),
            vol(b)
        ),
    }
}
