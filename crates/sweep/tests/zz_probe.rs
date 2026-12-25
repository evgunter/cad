// Case file (ZZ_IN), one case a line, fields split by ';':
//   id ; scalar f|i ; meshdelta ; solids ; steps
// solids: `op:z0:h:loop/loop` joined by '&', op P (first) U S; loop = "x,y,q x,y,q ..."
// steps:  `verb:size:sel` joined by '&'; sel = T<z> (every edge at z) or "A" (all) or "x,y,z x,y,z/..." edges by ends
use super::band_round_turn::{Verb, tol, volume};
use geom_core::{Bounds, CertifiedBounds, Decide, Interval, Point2, Point3};
use profile::{SketchPlane, test_support::bulge_loop};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering::Relaxed;
use sweep::blend::{BlendError, UnbuiltEnd, ZZ_SKIP};
use sweep::test_support::{at_rest, extruded};
use topo::{AtRestBody, Body, EdgeKey, validate_geometric};

fn nums(s: &str) -> Vec<f64> {
    s.split(',').map(|x| x.trim().parse().unwrap()).collect()
}

fn solid<T: Decide + topo::AtRestPolicy>(s: &str) -> Body<T> {
    let f: Vec<&str> = s.split(':').collect();
    let (z, h): (f64, f64) = (f[1].parse().unwrap(), f[2].parse().unwrap());
    let loops = f[3]
        .split('/')
        .map(|l| {
            bulge_loop(
                l.split_whitespace()
                    .map(|v| {
                        let v = nums(v);
                        (Point2::new(v[0], v[1]).map(T::from_f64), T::from_f64(v[2]))
                    })
                    .collect(),
            )
        })
        .collect();
    extruded(
        SketchPlane::xy_at(Point3::new(0.0, 0.0, z).map(T::from_f64)),
        loops,
        T::from_f64(h),
        tol(),
    )
}

fn pt<T: Decide + Bounds>(b: &Body<T>, v: topo::VertexKey) -> Point3<f64> {
    b.get_point(b.get_vertex(v).unwrap().point)
        .unwrap()
        .map(|x| {
            f64::midpoint(
                geom_core::interval::certified_lo(x),
                geom_core::interval::certified_hi(x),
            )
        })
}

fn select<T: Decide + Bounds>(b: &Body<T>, sel: &str) -> Vec<EdgeKey> {
    let mut all = topo::query::all_edges(b);
    all.sort_unstable();
    let rev = sel.starts_with('R');
    let sel = sel.trim_start_matches('R');
    if let Some(z) = sel.strip_prefix('T') {
        let z: f64 = z.parse().unwrap();
        all.retain(|&e| {
            let (p, q) = b.edge_vertices(e).unwrap();
            (pt(b, p).z - z).abs() < 1e-9 && (pt(b, q).z - z).abs() < 1e-9
        });
    } else if sel != "A" {
        let near = |p: Point3<f64>, v: &[f64]| {
            (p.x - v[0]).abs() + (p.y - v[1]).abs() + (p.z - v[2]).abs() < 1e-6
        };
        let mut out = vec![];
        for e in sel.split('/') {
            let v: Vec<Vec<f64>> = e.split_whitespace().map(nums).collect();
            let hit: Vec<EdgeKey> = all
                .iter()
                .copied()
                .filter(|&k| {
                    let (p, q) = b.edge_vertices(k).unwrap();
                    let (p, q) = (pt(b, p), pt(b, q));
                    (near(p, &v[0]) && near(q, &v[1])) || (near(p, &v[1]) && near(q, &v[0]))
                })
                .collect();
            if hit.len() != 1 {
                println!("  NOTE edge {e} hits {}", hit.len());
            }
            out.extend(hit);
        }
        all = out;
    }
    if rev {
        all.reverse();
    }
    all
}

fn err(e: &BlendError) -> String {
    let told = e.to_string().replace('\n', " ");
    let kind = format!("{e:?}");
    let kind: String = kind.chars().take(60).collect();
    let below = match e {
        BlendError::UnbuiltEnd(UnbuiltEnd::FaceCloses { below, .. }) => {
            format!("CLOSES {below:.12}")
        }
        BlendError::UnbuiltEnd(UnbuiltEnd::BandsApart { below, .. }) => {
            format!("APART {below:.12}")
        }
        BlendError::Escalated { decision, .. } => format!("ESC {decision:?}"),
        _ => format!("OTHER {kind}"),
    };
    format!("{below} | {}", told.chars().take(230).collect::<String>())
}

fn check(b: &AtRestBody<f64>, d: f64) -> String {
    let v = match validate_geometric(b, tol()) {
        Ok(_) => "ok".into(),
        Err(e) => format!("INVALID {:.80}", format!("{e:?}")),
    };
    let m = match mesh::tessellate(b, d, tol()) {
        Ok(m) => match mesh::validate::check_mesh(&m) {
            Ok(_) => "ok".into(),
            Err(e) => format!("BADMESH {:.80}", format!("{e:?}")),
        },
        Err(e) => format!("NOMESH {:.80}", format!("{e:?}")),
    };
    let (x, w) = volume::<f64>(b);
    format!("valid={v} mesh={m} vol={x:.12} pm={w:.2e}")
}

macro_rules! runner {
    ($name:ident, $t:ty, $check:expr) => {
        fn $name(id: &str, d: f64, solids: &str, steps: &str) {
            let mut parts = solids.split('&');
            let mut body = at_rest(&solid::<$t>(parts.next().unwrap()), tol());
            for p in parts {
                let tool = at_rest(&solid::<$t>(p), tol());
                let made = if p.starts_with('U') {
                    topo::boolean::union(&body, &tool, tol())
                } else {
                    topo::boolean::subtract(&body, &tool, tol())
                }
                .unwrap();
                body = at_rest(&made.body().expect("a body").body, tol());
            }
            println!("CASE {id} vol0={:.12}", volume::<$t>(&body).0);
            for (n, s) in steps.split('&').enumerate() {
                let f: Vec<&str> = s.splitn(3, ':').collect();
                let verb = if f[0] == "f" {
                    Verb::Fillet
                } else {
                    Verb::Chamfer
                };
                let size: f64 = f[1].parse().unwrap();
                let edges = select(&body, f[2]);
                ZZ_SKIP.store(false, Relaxed);
                let size = <$t as geom_core::Real>::from_f64(size);
                let got = verb.apply::<$t>(&body, &edges, size);
                match got {
                    Ok(out) => {
                        println!("  {n} n={} HEAD OK {}", edges.len(), $check(&out.body, d));
                        body = out.body;
                    }
                    Err(e) => {
                        let s = err(&e);
                        println!("  {n} n={} HEAD ERR {s}", edges.len());
                        if s.starts_with("CLOSES") || s.contains("FaceTrims") {
                            ZZ_SKIP.store(true, Relaxed);
                            let m = match verb.apply::<$t>(&body, &edges, size) {
                                Ok(out) => format!("OK {}", $check(&out.body, d)),
                                Err(e) => format!("ERR {}", err(&e)),
                            };
                            ZZ_SKIP.store(false, Relaxed);
                            println!("  {n} MAIN {m}");
                        }
                        break;
                    }
                }
            }
        }
    };
}
runner!(run_f, f64, check);
runner!(run_i, Interval, |b: &_, _d| {
    let (x, w) = volume::<Interval>(b);
    format!("vol={x:.12} pm={w:.2e}")
});

#[test]
fn drive() {
    let text = std::fs::read_to_string(std::env::var("ZZ_IN").unwrap()).unwrap();
    for line in text.lines().filter(|l| !l.is_empty()) {
        let f: Vec<&str> = line.split(';').collect();
        let d: f64 = f[2].parse().unwrap();
        let r = catch_unwind(AssertUnwindSafe(|| {
            if f[1] == "i" {
                run_i(f[0], d, f[3], f[4])
            } else {
                run_f(f[0], d, f[3], f[4])
            }
        }));
        if let Err(e) = r {
            println!(
                "  PANIC {} {:.200}",
                f[0],
                e.downcast_ref::<String>().cloned().unwrap_or_default()
            );
        }
    }
}
