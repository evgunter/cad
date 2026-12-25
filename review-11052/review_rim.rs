//! Reviewer's harness: `id p nk knots.. (x y z w).. t0 t1`, hex floats, to the
//! rational rim's vector area at 1, 4 and 32 pieces a span.
#![allow(clippy::unwrap_used, clippy::print_stdout)]
use geom::NurbsCurve3;
use geom_brep::props::rational_rim::{rational_edge_q, rational_vector_area_split};
use geom_core::{Point3, interval::Interval, spline::KnotVector, test_support::RawEnds as _};
use std::io::BufRead as _;
fn main() {
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let mut it = line.split_whitespace();
        let id = it.next().unwrap().to_owned();
        let p: usize = it.next().unwrap().parse().unwrap();
        let nk: usize = it.next().unwrap().parse().unwrap();
        let v: Vec<f64> = it.map(|s| f64::from_bits(u64::from_str_radix(s, 16).unwrap())).collect();
        let iv = |x: f64| Interval::from_bounds(x, x);
        let kv = KnotVector::clamped(v[..nk].to_vec(), p).unwrap();
        let n = kv.control_count();
        let c = &v[nk..nk + 4 * n];
        let control = c.chunks(4).map(|c| Point3::new(iv(c[0]), iv(c[1]), iv(c[2]))).collect();
        let weights = c.chunks(4).map(|c| iv(c[3])).collect();
        let curve = NurbsCurve3::new(geom_core::spline::Knots::from(kv).fixture_at(geom_core::Real::from_f64), control, weights).unwrap();
        let (t0, t1) = (v[nk + 4 * n], v[nk + 4 * n + 1]);
        let r = Point3::new(iv(0.25), iv(-0.5), iv(0.125));
        match rational_edge_q(&curve, iv(t0), iv(t1), true, r) {
            Ok(e) => {
                print!("{id}");
                for pieces in [1, 4, 32] {
                    for x in rational_vector_area_split(&e, pieces).0 {
                        print!(" {:016x}:{:016x}", x.lo().to_bits(), x.hi().to_bits());
                    }
                }
                println!();
            }
            Err(e) => println!("{id} err {:.80}", format!("{e:?}")),
        }
    }
}
