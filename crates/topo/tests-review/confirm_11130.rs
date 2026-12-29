//! Probes of the confirming read of PR 11130 at b30079bd33.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]
#[path = "review_11130.rs"]
mod r;
use r::{Brick, assembled, brick, by_solid};
use topo::{AtRestBody, BooleanOp, SolidKey};

fn cube(lo: f64, hi: f64) -> Brick { [(lo, hi); 3] }

fn tell(what: &str, op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<String, String> {
    let names = [a, b].map(|x| x.solids().map(|(k, _)| k).collect::<Vec<SolidKey>>());
    let said = match by_solid(op, a, b) {
        Err(e) => { let s = format!("{e:?}"); Err(s[..s.len().min(220)].to_string()) }
        Ok(r) => {
            let from: Vec<_> = r.assembled.iter().flat_map(|x| x.solids()).map(|(k, _)| {
                [0, 1].map(|s| {
                    let at = |set: &std::collections::BTreeSet<SolidKey>| set.iter().map(|x| names[s].iter().position(|y| y == x).unwrap()).collect::<Vec<_>>();
                    let f = &r.from[s][&k];
                    (at(&f.solids), at(&f.undecided))
                })
            }).collect();
            let read: Vec<_> = r.runs.iter().map(|x| [0, 1].map(|s| x.solids[s].iter().map(|k| names[s].iter().position(|y| y == k).unwrap()).collect::<Vec<_>>())).collect();
            Ok(format!("{} solids, runs read {read:?}, (from, undecided) of A and B by solid {from:?}, rows {}, unread {}",
                r.assembled.as_ref().map_or(0, |x| x.solids().count()), r.rows.len(), r.unread.len()))
        }
    };
    println!("{what}: {said:?}");
    said
}

/// k in x and y, and x and y in z and w: does each solid that went in come out
/// of something, and does the order of the operands matter?
#[test]
fn a_nest_of_solids_inside_several() {
    let (z, w) = (cube(0.0, 10.0), cube(0.5, 10.5));
    let (x, y) = (cube(2.0, 8.0), cube(2.5, 8.5));
    let k = cube(4.0, 5.0);
    let mut out = Vec::new();
    for (what, a, b) in [
        ("k z w | x y", vec![k, z, w], vec![x, y]),
        ("z w k | x y", vec![z, w, k], vec![x, y]),
        ("x y | k z w", vec![x, y], vec![k, z, w]),
        ("x y | z w k", vec![x, y], vec![z, w, k]),
        ("z w | x y", vec![z, w], vec![x, y]),
        ("x y | z w", vec![x, y], vec![z, w]),
        ("k z w | x", vec![k, z, w], vec![x]),
        ("x | k z w", vec![x], vec![k, z, w]),
        ("k z | x", vec![k, z], vec![x]),
        ("equal: z z | z z", vec![z, z], vec![z, z]),
        ("equal: z z | z", vec![z, z], vec![z]),
        ("equal: z | z z", vec![z], vec![z, z]),
    ] {
        out.push((what, tell(what, BooleanOp::Union, &assembled(&a).unwrap(), &assembled(&b).unwrap())));
    }
}

/// A square prism turned by 45 degrees, its upright edges on a box's walls.
#[test]
fn a_solid_whose_corners_all_lie_on_the_walls() {
    let tol = geom_core::Tol::witness();
    let diamond = |z: (f64, f64)| {
        let body = topo::test_support::prism_z::<f64>(&[(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)], z.0, z.1, tol).body;
        topo::finish(topo::Built::of(body), tol).unwrap()
    };
    let d = diamond((0.5, 1.5));
    let far: Brick = [(100.0, 101.0), (0.0, 1.0), (0.0, 1.0)];
    let (one, two) = (brick(&cube(0.0, 2.0)), assembled(&[cube(0.0, 2.0), far]).unwrap());
    for (n, a) in [("one", &one), ("with one 100 off", &two)] {
        for op in [BooleanOp::Intersect, BooleanOp::Union] {
            let _ = tell(&format!("diamond in a box, {n}, {op:?}"), op, a, &d);
            let _ = tell(&format!("flipped, {n}, {op:?}"), op, &d, a);
        }
    }
}

/// The body's cost table.
#[test]
fn the_cost_table() {
    use std::time::Instant;
    for n in [4_usize, 8, 16, 32] {
        let of: Vec<Brick> = (0..n).map(|k| { let k = k as f64; [(0.02 * k, 1.0 + 0.02 * k), (0.0, 1.0 + 0.01 * k), (0.0, 1.0 + 0.013 * k)] }).collect();
        let bar = brick(&[(-1.0, 200.0), (0.3, 0.6), (0.31, 0.62)]);
        let parts: Vec<_> = of.iter().map(brick).collect();
        let t = Instant::now();
        let mut all = topo::Assembled::<f64>::new();
        for p in &parts { all.graft_finished(p, None, geom_core::Tol::witness()).unwrap(); }
        let a = topo::finish_assembled(all, geom_core::Tol::witness()).unwrap().body;
        let whole = t.elapsed();
        let t = Instant::now();
        let r = by_solid(BooleanOp::Subtract, &a, &bar).unwrap();
        println!("COST {n}: the assembly {whole:.2?}, the cut {:.2?}, {} runs", t.elapsed(), r.runs.len());
    }
}

/// What is said unread of flat bricks, scene 44 of `drawn_11130`.
#[test]
fn what_flat_bricks_leave_unread() {
    let scene = std::env::var("SCENE").unwrap();
    let side = |s: &str| -> Vec<Brick> {
        s.split(',').map(|b| { let d: Vec<f64> = b.bytes().map(|c| f64::from(c - b'0')).collect(); [(d[0], d[1]), (d[2], d[3]), (d[4], d[5])] }).collect()
    };
    let (a, b) = scene.split_once(';').unwrap();
    for (what, a, b) in [("a|b", a, b), ("b|a", b, a)] {
        let r = by_solid(BooleanOp::Union, &assembled(&side(a)).unwrap(), &assembled(&side(b)).unwrap()).unwrap();
        println!("{what}: {} runs, rows {}", r.runs.len(), r.rows.len());
        for u in &r.unread { println!("  unread {u:?}\n   {u}"); }
        let solids: Vec<_> = r.assembled.as_ref().unwrap().solids().map(|(k, _)| k).collect();
        println!("  solids {solids:?}");
        r::dump_records("  record", r.assembled.as_ref().unwrap());
    }
}
