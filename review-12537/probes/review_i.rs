//! Reviewer probe I.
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
use std::collections::BTreeMap;
use std::f64::consts::{PI, TAU};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering::Relaxed;
use topo::test_support::resolution;
use topo::{AtRestBody, BooleanResult};
#[test]
fn charge() {
    topo::review_i_charge(
        env("RB_SEED", 1u64) + 1000 * env("RB_PART", 0u64),
        env("RB_N", 1_000_000),
    );
}
#[test]
fn boxes() {
    topo::review_i_interval(
        env("RB_SEED", 1u64) + 1000 * env("RB_PART", 0u64),
        env("RB_N", 400_000),
    );
}
fn vol(b: &AtRestBody<f64>, tol: Tol) -> Option<(f64, f64)> {
    [1e-7, 1e-6, 1e-4]
        .into_iter()
        .find_map(|q| {
            topo::mass_properties(b, tol, resolution(q))
                .ok()
                .and_then(|x| x.met().ok())
        })
        .map(|m| (m.volume, m.volume_pad))
}
type Made = Result<Option<AtRestBody<f64>>, String>;
fn run(op: &str, a: &AtRestBody<f64>, b: &AtRestBody<f64>, tol: Tol, old: bool) -> (Made, String) {
    geom_brep::review_i::OLD.store(if old { 7 } else { 0 }, Relaxed);
    topo::review_i::CMP.store(!old, Relaxed);
    let r = catch_unwind(AssertUnwindSafe(|| match op {
        "meet" => topo::intersect(a, b, tol),
        "union" => topo::union(a, b, tol),
        "cut" => topo::subtract(a, b, tol),
        _ => topo::subtract(b, a, tol),
    }));
    topo::review_i::CMP.store(false, Relaxed);
    geom_brep::review_i::OLD.store(0, Relaxed);
    let dump = match &r {
        Err(_) => "PANIC".into(),
        Ok(Err(e)) => format!("{e:?}"),
        Ok(Ok(r)) => format!("{r:?}"),
    };
    (
        match r {
            Err(_) => Err("PANIC".into()),
            Ok(Err(e)) => Err(e.to_string().chars().take(110).collect()),
            Ok(Ok(BooleanResult::Body(q))) => {
                let bad = topo::validate_pseudomanifold(&q.body, &q.contacts(), tol).err();
                if let Some(e) = bad {
                    println!(
                        "INVALID {} {op} {}",
                        if old { "old" } else { "new" },
                        say(&e, 300)
                    )
                }
                Ok(Some(q.body.clone()))
            }
            Ok(Ok(_)) => Ok(None),
        },
        dump,
    )
}
#[test]
fn walls() {
    let tol = Tol::witness();
    let eps = tol.eps();
    let (n, seed, quad, only): (usize, u64, usize, i64) = (
        env("RB_N", 40),
        env("RB_SEED", 1),
        env("RB_QUAD", 900),
        env("RB_ONLY", -1),
    );
    let mut t: BTreeMap<String, usize> = BTreeMap::new();
    let mut worst = 0.0f64;
    let t0 = std::time::Instant::now();
    for i in 0..n {
        if only >= 0 && only != i as i64 || i % env("RB_OF", 1usize) != env("RB_PART", 0usize) {
            continue;
        }
        let mut g = Rng(seed * 1_000_003 + i as u64 * 7919);
        let ax = if g.next() < 0.3 {
            Vec3::unit_z()
        } else {
            g.unit()
        };
        let squash = g.pick(&[1.0, 1.0, 1.05, 1.5, 4.0, 20.0]); // the wall's section, long to short
        let (s0, _) = span(&mut g, ax);
        let z = ax / squash + s0 * (1.0f64 - 1.0 / (squash * squash)).max(0.0).sqrt();
        let z = z.normalize();
        let (x, y) = span(&mut g, z);
        let len = g.pick(&[1.0, 3.0]);
        let c = Point3::origin() + g.unit() * g.pick(&[0.0, 1.0]);
        let a = Rod {
            o: c - ax * (0.5 * len),
            x,
            y,
            v: ax * len,
            r: 1.0,
            two: g.next() < 0.5,
            sq: false,
        };
        // a generator: the disc's point at a turn, near the sharp end of the section at times
        let turn = if g.next() < 0.4 && squash > 1.01 {
            let sh = (s0 - ax * 0.0).normalize();
            let v = sh.cross(ax);
            let w = if g.next() < 0.5 { sh } else { v };
            w.dot(y).atan2(w.dot(x)) + g.r(-0.05, 0.05)
        } else {
            g.r(0.0, TAU)
        };
        let rim = a.x * turn.cos() + a.y * turn.sin();
        let tan_disc = a.y * turn.cos() - a.x * turn.sin();
        let wn = tan_disc.cross(ax).normalize();
        let wn = if wn.dot(rim) > 0.0 { wn } else { -wn };
        let wt = ax.cross(wn);
        let delta =
            g.pick(&[0.0, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.05, 0.2, 0.5]) * g.r(0.5, 1.5);
        let lie =
            g.pick(&[0.0, 0.01, 0.1, 1.0, PI / 2.0]) * if g.next() < 0.5 { 1.0 } else { -1.0 }; // the tilt: out of the tangent plane by this
        let dir = (ax + (wt * lie.cos() + wn * lie.sin()) * delta).normalize();
        let at = c
            + rim
            + ax * (len * g.r(-0.45, 0.45))
            + wn * (g.pick(&[0.0, 0.0, 0.5, 30.0, 1e6]) * eps);
        let kind = ["rod", "edge", "flush", "end", "rim"][(g.next() * 5.0) as usize];
        let kind = env("RB_KIND", String::from(kind));
        let kind = kind.as_str();
        let at = if kind == "rim" {
            c + rim + ax * (len * if g.next() < 0.5 { 0.5 } else { -0.5 })
        } else {
            at
        };
        let r = g.pick(&[0.1, 0.3, 0.7]);
        let (l0, l1) = (
            if g.next() < 0.3 {
                g.r(0.1, 0.4) * len
            } else {
                len * 2.0
            },
            if g.next() < 0.3 {
                g.r(0.1, 0.4) * len
            } else {
                len * 2.0
            },
        );
        let b = match kind {
            // a rod whose own wall or axis runs through the point, nearly along the rulings
            "rod" => {
                let (bx, by) = span(&mut g, dir);
                Rod {
                    o: at - dir * l0 - bx * (r * g.pick(&[0.0, 0.5, 0.9])),
                    x: bx,
                    y: by,
                    v: dir * (l0 + l1),
                    r,
                    two: g.next() < 0.5,
                    sq: false,
                }
            }
            // a block with an edge through the point
            "edge" => {
                let (bx, by) = span(&mut g, dir);
                Rod {
                    o: at - dir * l0 + (bx + by) * r,
                    x: bx,
                    y: by,
                    v: dir * (l0 + l1),
                    r,
                    two: false,
                    sq: true,
                }
            }
            // a block with a side through the point, its foot on the wall's own end plane
            "flush" => {
                let side = (wn - dir * wn.dot(dir)).normalize();
                let rot = g.pick(&[0.0, 0.2, 1.0]);
                let s2 = dir.cross(side);
                let bx = side * rot.cos() + s2 * rot.sin();
                let by = dir.cross(bx);
                let bx = if g.next() < 0.5 { bx } else { -bx };
                let by = dir.cross(bx);
                let _ = by;
                Rod {
                    o: at - dir * l0 - bx * r,
                    x: bx,
                    y: dir.cross(bx),
                    v: dir * (l0 + l1),
                    r,
                    two: false,
                    sq: true,
                }
            }
            // a block that ends just there, a corner on the wall
            _ => {
                let (bx, by) = span(&mut g, dir);
                Rod {
                    o: at + (bx + by) * r,
                    x: bx,
                    y: by,
                    v: dir * (if g.next() < 0.5 { l1 } else { -l1 }),
                    r,
                    two: false,
                    sq: true,
                }
            }
        };
        let b = if b.v.dot(b.x.cross(b.y)) < 0.0 {
            Rod {
                o: b.o + b.v,
                v: -b.v,
                ..b
            }
        } else {
            b
        };
        let what = format!(
            "{i} {kind} squash {squash} delta {delta:.1e} lie {lie:.2} r {r} l {l0:.2} {l1:.2}"
        );
        if only >= 0 {
            println!("{what}\n {a:?}\n {b:?}");
        }
        let Ok((ba, bb)) = catch_unwind(AssertUnwindSafe(|| (a.body(tol), b.body(tol)))) else {
            println!("BUILD PANIC {what}");
            continue;
        };
        let (m, m2) = (a.meet(&[&b], quad), a.meet(&[&b], quad * 2 / 3));
        let own = (m - m2).abs() * 12.0 + 1e-5 * m;
        let va = a.vol_();
        let vb = b.vol_();
        let mut got = BTreeMap::new();
        for (op, want) in [
            ("meet", m),
            ("union", va + vb - m),
            ("cut", va - m),
            ("rcut", vb - m),
        ] {
            let tt = std::time::Instant::now();
            let ((o, od), (w, wd)) = (run(op, &ba, &bb, tol, true), run(op, &ba, &bb, tol, false));
            if tt.elapsed().as_secs() > 8 {
                println!("SLOW {op} {what} {:?}", tt.elapsed());
            }
            let same = od == wd;
            let k = match (&o, &w) {
                (Ok(_), Ok(_)) => {
                    if same {
                        "both build, one dump"
                    } else {
                        "both build, DUMPS DIFFER"
                    }
                }
                (Err(_), Ok(_)) => "only new builds",
                (Ok(_), Err(_)) => "ONLY OLD BUILDS",
                _ => {
                    if same {
                        "both refuse alike"
                    } else {
                        "both refuse, words differ"
                    }
                }
            };
            *t.entry(format!("{kind} {k}")).or_default() += 1;
            if k != "both build, one dump" && k != "both refuse alike" {
                println!(
                    "{k}: {op} {what}: {:?} => {:?}",
                    o.as_ref().err(),
                    w.as_ref().err()
                );
            }
            if let Err(e) = &w {
                *t.entry(format!("  why {}", e.chars().take(80).collect::<String>()))
                    .or_default() += 1;
                if e == "PANIC" {
                    println!("PANIC {op} {what}")
                }
            }
            if let Ok(body) = &w {
                let v = body.as_ref().map_or(Some((0.0, 0.0)), |b| vol(b, tol));
                match v {
                    None => {
                        println!("UNMEASURED {op} {what}");
                    }
                    Some((v, pad)) => {
                        got.insert(op, (v, pad));
                        worst = worst.max((v - want).abs() - pad);
                        if (v - want).abs() > pad + own + 1e-5 * r * r + 40.0 * eps {
                            println!("WRONG {op} {what}: {v} want {want} own {own:e} pad {pad:e}");
                            *t.entry("WRONG".into()).or_default() += 1;
                        }
                    }
                }
            }
        }
        // the operations against each other, free of the quadrature
        let sum = |ks: &[(&str, f64)], want: f64| {
            let mut s = -want;
            let mut p = 0.0;
            for (k, c) in ks {
                let Some(&(v, q)) = got.get(k) else {
                    return None;
                };
                s += c * v;
                p += q;
            }
            Some((s, p))
        };
        for (nm, ks, want) in [
            ("meet+cut", vec![("meet", 1.0), ("cut", 1.0)], va),
            ("meet+rcut", vec![("meet", 1.0), ("rcut", 1.0)], vb),
            ("meet+union", vec![("meet", 1.0), ("union", 1.0)], va + vb),
        ] {
            if let Some((s, p)) = sum(&ks, want) {
                let ok = s.abs() <= p + 40.0 * (va + 1.0) * eps + 1e-11;
                *t.entry(format!("sums {}", if ok { "ok" } else { "OFF" }))
                    .or_default() += 1;
                if !ok {
                    println!("SUM {nm} {what}: {s:e} pad {p:e}");
                }
            }
        }
    }
    println!("TIME {:.0}s worst {worst:e}", t0.elapsed().as_secs_f64());
    for (k, v) in &t {
        println!("  {v:5} {k}");
    }
    for (k, v) in topo::review_i::SEEN.lock().unwrap().iter() {
        println!("  {v:5} side {k}");
    }
}
mod a_ball_and_a_ring_cross_a_leaned_post;
mod a_box_and_a_leaned_wall_combine_as_their_twins;
mod a_plane_splits_a_leaned_wall;
mod a_round_wall_clear_of_a_leaned_one_combines;
mod an_arc_extrudes_along_any_lean;
mod common;
