//! A review probe: random posts of half-unit cells set on a stepped block's
//! tread, the tread with a round hole clear of them and without. The shared
//! volume is known by counting cells, so an overlap that finishes with no
//! finding shows, and so does a hole that changes the answer.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, sketch_at};
use topo::{Assembled, Body, BooleanOp, BooleanResult, Built, SweepStrategy};
fn tol() -> Tol {
    Tol::witness()
}
type L = Vec<(f64, f64, f64)>;
fn solid(l: &L, z0: f64, h: f64) -> Body<f64> {
    let l = l.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
    extruded(sketch_at(z0), vec![bulge_loop(l)], h, tol())
}
/// A sketch in (x, -z), extruded up y from `y0`.
fn upright(l: &L, y0: f64, h: f64) -> Body<f64> {
    let m = Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        -PI / 2.0,
    );
    topo::transform_rigid(&solid(l, y0, h), &geom_core::test_support::rigid(&m, tol())).unwrap()
}
struct Rng(u64);
impl Rng {
    fn upto(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 20) % n
    }
}
fn finished(step: &Body<f64>, post: &Body<f64>) -> (usize, usize, topo::Bar, String) {
    let mut b = step.clone();
    topo::graft_disjoint_all_keyed(&mut b, post).unwrap();
    let d = topo::finish_assembled(Assembled::of_solids(b), tol()).unwrap();
    let first = d
        .findings
        .first()
        .map(|e| format!("{e:?}").chars().take(110).collect())
        .unwrap_or_default();
    (
        d.findings.len(),
        d.body.records().face_face().count(),
        d.body.bar(),
        first,
    )
}
fn main() {
    let n: usize = std::env::args().nth(1).map_or(400, |a| a.parse().unwrap());
    // Solid where y < 1, or x < 1 and y < 2.
    let step = solid(
        &vec![
            (0.0, 0.0, 0.0),
            (4.0, 0.0, 0.0),
            (4.0, 1.0, 0.0),
            (1.0, 1.0, 0.0),
            (1.0, 2.0, 0.0),
            (0.0, 2.0, 0.0),
        ],
        0.0,
        4.0,
    );
    let b = (PI / 6.0).tan();
    let ring = (0..3)
        .map(|i| {
            let t = 0.3 + 2.0 * PI * f64::from(i) / 3.0;
            (3.5 + 0.2 * t.cos(), -3.5 + 0.2 * t.sin(), b)
        })
        .collect();
    let fin = |b: Body<f64>| topo::finish(Built::of(b), tol()).unwrap();
    let holed = match topo::boolean_op_with(
        BooleanOp::Subtract,
        &fin(step.clone()),
        &fin(upright(&ring, 0.5, 1.0)),
        SweepStrategy::Realized,
        tol(),
    ) {
        Ok(BooleanResult::Body(b)) => b.body.into_body(),
        _ => panic!("the hole does not cut"),
    };
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let (mut over, mut rest, mut apart, mut silent, mut differ, mut loud) = (0, 0, 0, 0, 0, 0);
    for case in 0..n {
        // An L (or a box) of half units in x and z: two boxes sharing a corner.
        let g = |r: &mut Rng, lo: i64, hi: i64| lo + r.upto((hi - lo) as u64) as i64;
        let (x0, z0) = (g(&mut rng, -1, 6), g(&mut rng, -1, 6));
        let (x1, z1) = (g(&mut rng, x0 + 1, 7), g(&mut rng, z0 + 1, 7));
        let (xm, zm) = (g(&mut rng, x0 + 1, x1 + 1), g(&mut rng, z0 + 1, z1 + 1));
        let h = 1 + rng.upto(3) as i64;
        let u = |i: i64| i as f64 * 0.5;
        let pts: Vec<(i64, i64)> = if xm == x1 || zm == z1 {
            vec![(x0, z0), (x1, z0), (x1, z1), (x0, z1)]
        } else {
            vec![(x0, z0), (x1, z0), (x1, zm), (xm, zm), (xm, z1), (x0, z1)]
        };
        let l: L = pts.iter().rev().map(|&(x, z)| (u(x), -u(z), 0.0)).collect();
        let post = upright(&l, 1.0, u(h));
        let inside = |x: i64, z: i64| {
            if xm == x1 || zm == z1 {
                true
            } else {
                x < xm || z < zm
            }
        };
        // Cells shared with the riser's block, and cells resting on the tread.
        let mut shared = 0;
        let mut seat = 0;
        for x in x0..x1 {
            for z in z0..z1 {
                if inside(x, z) && (0..8).contains(&z) {
                    if (0..2).contains(&x) {
                        shared += 1;
                    }
                    if (2..8).contains(&x) {
                        seat += 1;
                    }
                }
            }
        }
        let (plain, round) = (finished(&step, &post), finished(&holed, &post));
        if shared > 0 {
            over += 1
        } else if seat > 0 {
            rest += 1
        } else {
            apart += 1
        }
        for (what, r) in [("plain", &plain), ("holed", &round)] {
            if shared > 0 && r.0 == 0 {
                silent += 1;
                println!("SILENT OVERLAP case {case} {what} {pts:?} h {h}: {r:?}");
            }
            if shared == 0 && r.0 > 0 {
                loud += 1;
                println!("loud on a rest, case {case} {what} {pts:?} h {h}: {r:?}");
            }
        }
        if (plain.0 == 0, plain.1, plain.2) != (round.0 == 0, round.1, round.2) {
            differ += 1;
            println!("differ case {case} {pts:?} h {h}: plain {plain:?} holed {round:?}");
        }
    }
    println!(
        "overlapping {over}, resting {rest}, apart {apart}; silent overlaps {silent}, rests refused {loud}, holed differs {differ}"
    );
}
