//! Review census (not for merge): outcomes of one-carrier bodies, printed
//! for a base-against-head diff.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom_core::{Point3, Tol};
use topo::test_support::{brick, finished, mapped_cube};
use topo::{AtRestBody, BooleanResult};

fn tol() -> Tol {
    Tol::witness()
}

fn slab(x0: f64, x1: f64, slope: f64) -> AtRestBody<f64> {
    finished(
        "slab",
        mapped_cube::<f64>(
            move |x, y, z| {
                let gx = x0 + x * (x1 - x0);
                Point3::new(gx, y, -1.0 + z * (slope * gx + 1.0))
            },
            tol(),
        ),
        tol(),
    )
}

/// A block whose top is `z = top + slope * (x - x0)` and bottom `z = bot`.
fn tilted_top(x: (f64, f64), y: (f64, f64), bot: f64, top: f64, slope: f64) -> AtRestBody<f64> {
    finished(
        "tilted",
        mapped_cube::<f64>(
            move |u, v, w| {
                let gx = x.0 + u * (x.1 - x.0);
                let gy = y.0 + v * (y.1 - y.0);
                let t = top + slope * (gx - x.0);
                Point3::new(gx, gy, bot + w * (t - bot))
            },
            tol(),
        ),
        tol(),
    )
}

fn block(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> AtRestBody<f64> {
    finished("block", brick::<f64>(x, y, z, tol()), tol())
}

fn name(e: &impl std::fmt::Debug) -> String {
    let s = format!("{e:?}");
    let cut = s.find(|c: char| c == ' ' || c == '{' || c == '(').unwrap_or(s.len());
    let head = &s[..cut];
    // one level deeper for wrapped errors
    if let Some(i) = s.find("source: ") {
        let rest = &s[i + 8..];
        let c2 = rest.find(|c: char| c == ' ' || c == '{' || c == '(').unwrap_or(rest.len());
        return format!("{head}/{}", &rest[..c2]);
    }
    if let Some(i) = s.find("kind: ") {
        let rest = &s[i + 6..];
        let c2 = rest.find(|c: char| c == ' ' || c == '{' || c == '(' || c == ',').unwrap_or(rest.len());
        return format!("{head}/{}", &rest[..c2]);
    }
    head.to_string()
}

fn outcome(r: Result<BooleanResult<f64>, topo::BooleanError>) -> String {
    match r {
        Ok(BooleanResult::Body(bb)) => {
            let tier3 = match topo::validate_geometric(&bb.body, tol()) {
                Ok(_) => "t3ok".to_string(),
                Err(e) => format!("T3FAIL:{}", name(&e)),
            };
            let faces = bb.body.faces().count();
            let mut recs: Vec<topo::SurfaceKey> = bb.body.faces().map(|(_, f)| f.surface).collect();
            recs.sort();
            recs.dedup();
            let vol = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                topo::test_support::volume_at("v", &bb.body, tol(), 1e-4).volume
            }))
            .map_or("vol?".to_string(), |v| format!("{v:.6}"));
            format!("BODY f={faces} r={} v={vol} {tier3}", recs.len())
        }
        Ok(_) => "EMPTY".into(),
        Err(e) => format!("ERR {}", name(&e)),
    }
}

fn ops(tag: &str, x: &AtRestBody<f64>, y: &AtRestBody<f64>) {
    let t = tol();
    let rows = [
        ("x∪y", topo::union(x, y, t)),
        ("y∪x", topo::union(y, x, t)),
        ("x∖y", topo::subtract(x, y, t)),
        ("y∖x", topo::subtract(y, x, t)),
        ("x∩y", topo::intersect(x, y, t)),
        ("y∩x", topo::intersect(y, x, t)),
    ];
    for (op, r) in rows {
        let o = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| outcome(r)))
            .unwrap_or_else(|_| "PANIC".into());
        println!("CENSUS {tag} {op} => {o}");
    }
}

#[test]
fn review_census_planar() {
    let eps = tol().eps();
    // 1. Slabs side by side, tops meeting at x = 0.
    for s in [-1.0, -0.5, 0.3, 0.5, 0.9, 1.0, 1.1, 2.0] {
        for len in [1.0, 5.0, 15.0, 100.0] {
            let x = slab(-1.0, 0.0, s * eps);
            let y = slab(0.0, len, 0.0);
            ops(&format!("side s={s} L={len}"), &x, &y);
        }
    }
    // 2. Overlapping slabs, tops one set over x in [0, 0.5].
    for s in [-1.0, -0.5, 0.3, 0.5, 0.9, 1.0, 1.1, 2.0] {
        for len in [1.0, 5.0, 15.0, 100.0] {
            let x = slab(-1.0, 0.5, s * eps);
            let y = slab(0.0, len, 0.0);
            ops(&format!("over s={s} L={len}"), &x, &y);
        }
    }
    // 3. A block resting on a tilted top (pieces of both operands in one set).
    for s in [-1.0, -0.5, 0.3, 0.5, 0.9, 1.0, 1.1, 2.0] {
        for len in [2.0, 10.0, 50.0] {
            let base = tilted_top((0.0, len), (0.0, 1.0), -1.0, 0.0, s * eps);
            let on = block((0.5, 1.5), (0.2, 0.8), (0.0, 1.0));
            ops(&format!("rest s={s} L={len}"), &base, &on);
            // a block sunk across the top, both ends past it
            let across = block((-0.5, 1.0), (0.2, 0.8), (-0.5, 0.0));
            ops(&format!("flushbottom s={s} L={len}"), &base, &across);
        }
    }
    // 4. A member with two adjacent faces of its own on two records in one set.
    for a in [0.0, 0.3, 0.6, 0.9] {
        let y2 = a * eps;
        let profile = [(0.0, -1.0), (2.0, -1.0), (2.0, y2), (1.0, 0.0), (0.0, 0.0)];
        let Ok(pr) = std::panic::catch_unwind(|| topo::test_support::prism::<f64>(&profile, 1.0, tol())) else {
            println!("CENSUS twowalls a={a} FIXTURE-PANIC");
            continue;
        };
        let Ok(two) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| finished("two walls", pr.body, tol()))) else {
            println!("CENSUS twowalls a={a} FINISH-REFUSED");
            continue;
        };
        let walls = two
            .faces()
            .filter(|&(f, _)| matches!(two.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if frame.axis().y.abs() > 0.5 && frame.origin().y > -0.5))
            .count();
        println!("CENSUS twowalls a={a} walls-before={walls}");
        for (tag, b) in [
            ("full", block((0.5, 1.5), (0.0, 1.0), (0.0, 1.0))),
            ("part", block((0.5, 1.5), (0.0, 1.0), (0.2, 0.8))),
            ("wide", block((-0.5, 2.5), (0.0, 1.0), (0.0, 1.0))),
        ] {
            ops(&format!("twowalls a={a} {tag}"), &two, &b);
        }
    }
}

#[test]
fn review_census_merge() {
    let eps = tol().eps();
    for n in 3..=6usize {
        for a in [0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.8, 1.0] {
            let s = a * eps;
            let mut profile = vec![(0.0, -1.0), (n as f64, -1.0)];
            // heights: wall k (from x=k to k+1) slope k*s
            let mut ys = vec![0.0f64; n + 1];
            for k in 1..=n {
                ys[k] = ys[k - 1] + (k as f64 - 1.0) * s;
            }
            for k in (0..=n).rev() {
                profile.push((k as f64, ys[k]));
            }
            let Ok(mut pr) = std::panic::catch_unwind(|| topo::test_support::prism::<f64>(&profile, 1.0, tol())) else {
                println!("CENSUS merge n={n} a={a} => FIXTURE-PANIC");
                continue;
            };
            let r = pr.body.merge_coplanar_faces(tol());
            let o = match r {
                Ok(o) => {
                    let walls = pr
                        .body
                        .faces()
                        .filter(|&(f, _)| matches!(pr.body.face_surface(f), Ok(geom::Surface::Plane { frame, .. }) if frame.axis().y.abs() > 0.5 && frame.origin().y > -0.5))
                        .count();
                    format!("OK groups={} walls={walls}", o.groups.len())
                }
                Err(e) => format!("ERR {}", name(&e)),
            };
            println!("CENSUS merge n={n} a={a} => {o}");
        }
    }
}
