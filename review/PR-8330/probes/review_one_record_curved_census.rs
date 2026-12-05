//! Review census (not for merge): curved one-carrier sets, base against head.
#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use geom_core::{Point2, Tol};
use sweep::test_support::{cylinder_of_arcs_at, finished};
use topo::BooleanResult;

fn tol() -> Tol {
    Tol::witness()
}

fn name(e: &impl std::fmt::Debug) -> String {
    let s = format!("{e:?}");
    let cut = s.find(|c: char| c == ' ' || c == '{' || c == '(').unwrap_or(s.len());
    let head = &s[..cut];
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
            format!("BODY f={faces} r={} {tier3}", recs.len())
        }
        Ok(_) => "EMPTY".into(),
        Err(e) => format!("ERR {}", name(&e)),
    }
}

#[test]
fn review_census_curved() {
    let t = tol();
    let eps = t.eps();
    for n in [3usize, 4] {
        for k in [0.0, 0.3, 0.9, 3.0] {
            for (tag, z0, h) in [("overlap", 1.0, 2.0), ("end", 2.0, 1.0), ("inside", 0.5, 1.0)] {
                for shift in [false, true] {
                    let (r, c) = if shift { (1.0, Point2::new(k * eps, 0.0)) } else { (1.0 + k * eps, Point2::new(0.0, 0.0)) };
                    let mk = |r: f64, c: Point2<f64>, z0: f64, h: f64| {
                        std::panic::catch_unwind(|| finished("cyl", cylinder_of_arcs_at(n, r, c, z0, h, t), t)).ok()
                    };
                    let (Some(x), Some(y)) = (mk(1.0, Point2::new(0.0, 0.0), 0.0, 2.0), mk(r, c, z0, h)) else {
                        println!("CENSUS cyl n={n} k={k} {tag} shift={shift} => FIXTURE");
                        continue;
                    };
                    let rows = [
                        ("x∪y", topo::union(&x, &y, t)),
                        ("y∪x", topo::union(&y, &x, t)),
                        ("x∖y", topo::subtract(&x, &y, t)),
                        ("y∖x", topo::subtract(&y, &x, t)),
                        ("x∩y", topo::intersect(&x, &y, t)),
                        ("y∩x", topo::intersect(&y, &x, t)),
                    ];
                    for (op, r) in rows {
                        let o = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| outcome(r)))
                            .unwrap_or_else(|_| "PANIC".into());
                        println!("CENSUS cyl n={n} k={k} {tag} shift={shift} {op} => {o}");
                    }
                }
            }
        }
    }
}
