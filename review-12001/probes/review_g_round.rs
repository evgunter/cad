//! Reviewer probe: round rods, the whole Debug of what each operation returns, to compare two trees bit for bit.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::disallowed_methods,
    missing_docs,
    dead_code
)]
#[path = "review_g_bodies.rs"]
mod g;
use g::*;
use geom_core::{Point3, Tol, Vec3};
use std::f64::consts::{PI, TAU};
use std::io::Write;
fn hash(s: &str) -> u64 {
    s.bytes().fold(0xcbf29ce484222325, |h, b| {
        (h ^ b as u64).wrapping_mul(0x100000001b3)
    })
}
#[test]
fn round_dump() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let dir: String = env("RR_DIR", "/tmp/none".into());
    std::fs::create_dir_all(&dir).unwrap();
    let mut idx = std::fs::File::create(format!("{dir}/index")).unwrap();
    for i in 0..env("RR_N", 120usize) {
        let mut g = Rng(env("RR_SEED", 5u64) * 1_000_003 + i as u64 * 7919);
        let nice = g.next() < 0.3;
        let a1 = if nice { Vec3::unit_z() } else { g.unit() };
        let n = if nice {
            Vec3::unit_x()
        } else {
            a1.cross(g.unit()).normalize()
        };
        let ang = g.pick(&[0.1, 0.4, 0.9, PI / 2.0, 2.4]);
        let a2 = (a1 * ang.cos() + n.cross(a1) * ang.sin()).normalize();
        let c = Point3::origin()
            + if nice {
                Vec3::zero()
            } else {
                g.unit() * g.pick(&[0.0, 1.0, 20.0])
            };
        let off = g.pick(&[0.0, 0.0, 0.0, 0.5, 5.0, 30.0]) * eps;
        let miss = g.pick(&[0.0, 0.0, 0.0, 0.5, 5.0, 30.0]) * eps;
        let mut rod = |g: &mut Rng, ax: Vec3<f64>, r: f64, c: Point3<f64>| {
            let (x, y) = span(g, ax);
            let reach = 1.0 + 1.0 / ang.sin().abs().max(0.3);
            let (lo, hi) = (reach * g.r(0.6, 1.8), reach * g.r(0.6, 1.8));
            Rod {
                o: c - ax * lo,
                x,
                y,
                v: ax * (lo + hi),
                r,
                two: g.next() < 0.5,
                sq: false,
            }
        };
        let mut a = rod(&mut g, a1, 1.0, c);
        let mut b = rod(&mut g, a2, 1.0 + off, c + n * miss);
        let seams = (g.next() * 4.0) as u32;
        let (ta, tb) = (g.r(0.0, TAU), g.r(0.0, TAU));
        seam_at(
            &mut a,
            n,
            if seams == 1 || seams >= 3 {
                if g.next() < 0.5 { 0.0 } else { PI }
            } else {
                ta
            },
        );
        seam_at(
            &mut b,
            n,
            if seams >= 2 {
                if g.next() < 0.5 { 0.0 } else { PI }
            } else {
                tb
            },
        );
        let (ba, bb) = (a.body(tol), b.body(tol));
        for op in ["meet", "union", "cut", "rcut"] {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match op {
                "meet" => topo::intersect(&ba, &bb, tol),
                "union" => topo::union(&ba, &bb, tol),
                "cut" => topo::subtract(&ba, &bb, tol),
                _ => topo::subtract(&bb, &ba, tol),
            }));
            let s = match &r {
                Err(_) => "PANIC".to_string(),
                Ok(Err(e)) => format!("ERR {e:#?}\n{e}"),
                Ok(Ok(r)) => format!("{r:#?}"),
            };
            std::fs::write(format!("{dir}/{i}_{op}"), &s).unwrap();
            let k = match &r {
                Err(_) => "panic".to_string(),
                Ok(Err(e)) => say(e, 60),
                Ok(Ok(_)) => "built".into(),
            };
            writeln!(
                idx,
                "{i} {op} {:016x} {} seams {seams} off {:.1} miss {:.1} ang {ang} {k}",
                hash(&s),
                s.len(),
                off / eps,
                miss / eps
            )
            .unwrap();
        }
    }
}
