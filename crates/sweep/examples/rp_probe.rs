//! temporary
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]
use geom_core::{Point2, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{ball_poled, finished, revolved_about_y};
use topo::test_support::meeting::{Pose, poses};
use topo::{AtRestBody, Body, BooleanResult};

type S = AtRestBody<f64>;
struct Rng(u64);
impl Rng {
    fn n(&mut self, k: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        ((self.0 >> 11) % k as u64) as usize
    }
}
#[derive(Clone, Debug)]
enum Prim {
    Prism {
        poly: Vec<(f64, f64)>,
        z: (f64, f64),
        axis: usize,
    },
    Turned(Vec<(f64, f64)>),
    Ball {
        c: f64,
        r2: f64,
        pole: usize,
    },
}
#[derive(Clone, Debug)]
struct Csg(Vec<(bool, Prim)>); // (add?, prim)

fn poly(rng: &mut Rng, lo: i32, hi: i32, onaxis: bool) -> Vec<(f64, f64)> {
    let span = (hi - lo) as usize;
    let a = rng.n(span) as i32 + lo;
    let b = rng.n(span) as i32 + lo;
    let w = rng.n((hi - a) as usize) as i32 + 1;
    let h = rng.n((hi - b) as usize) as i32 + 1;
    let k = w.min(h);
    let r = |v: Vec<(i32, i32)>| {
        v.into_iter()
            .map(|(x, y)| (f64::from(x), f64::from(y)))
            .collect::<Vec<_>>()
    };
    let _ = onaxis;
    match rng.n(8) {
        0 => r(vec![(a, b), (a + k, b), (a, b + k)]),
        1 => r(vec![(a, b), (a + k, b), (a + k, b + k)]),
        2 => r(vec![(a + k, b), (a + k, b + k), (a, b + k)]),
        3 => r(vec![(a, b), (a + k, b + k), (a, b + k)]),
        4 if w > h => r(vec![(a, b), (a + w, b), (a + w - h, b + h), (a, b + h)]),
        _ => r(vec![(a, b), (a + w, b), (a + w, b + h), (a, b + h)]),
    }
}
fn prism(poly: &[(f64, f64)], z: (f64, f64), axis: usize, pose: &Pose) -> S {
    use topo::test_support::{FaceGeometry, describe_as_intersections, finished, prism_ops};
    let mut b = Body::<f64>::new();
    let m = |x: f64, y: f64, z: f64| match axis {
        0 => [x, y, z],
        1 => [z, x, y],
        _ => [y, z, x],
    };
    prism_ops(
        &mut b,
        poly,
        z,
        |x, y, z| pose.at(m(x, y, z)),
        FaceGeometry::Certified,
        Tol::witness(),
    );
    describe_as_intersections(&mut b, Tol::witness());
    finished("prism", b, Tol::witness())
}
fn body(p: &Prim, pose: &Pose) -> S {
    let t = Tol::witness();
    match p {
        Prim::Prism { poly, z, axis } => prism(poly, *z, *axis, pose),
        Prim::Turned(v) => finished(
            "turned",
            revolved_about_y(
                v.iter().map(|&(r, y)| (Point2::new(r, y), 0.0)).collect(),
                Revolution::Full,
                t,
            ),
            t,
        ),
        Prim::Ball { c, r2, pole } => {
            let d = [
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.48, 0.6, 0.64),
            ][*pole];
            finished(
                "ball",
                ball_poled(r2.sqrt(), Vec3::new(0.0, *c, 0.0), d, t),
                t,
            )
        }
    }
}
fn in_poly(v: &[(f64, f64)], x: f64, y: f64) -> bool {
    (0..v.len()).all(|i| {
        let (p, q) = (v[i], v[(i + 1) % v.len()]);
        (q.0 - p.0) * (y - p.1) - (q.1 - p.1) * (x - p.0) > 0.0
    })
}
fn has(c: &Csg, q: [f64; 3]) -> bool {
    let mut on = false;
    for (add, p) in &c.0 {
        let i = match p {
            Prim::Prism { poly, z, axis } => {
                let [x, y, h] = match axis {
                    0 => q,
                    1 => [q[1], q[2], q[0]],
                    _ => [q[2], q[0], q[1]],
                };
                in_poly(poly, x, y) && z.0 < h && h < z.1
            }
            Prim::Turned(v) => in_poly(v, q[0], q[1]),
            Prim::Ball { c, r2, .. } => q[0] * q[0] + (q[1] - c).powi(2) < *r2,
        };
        on = if *add { on || i } else { on && !i };
    }
    on
}
/// r^2 breakpoints at height y
fn cuts(c: &Csg, y: f64, out: &mut Vec<f64>) {
    for (_, p) in &c.0 {
        match p {
            Prim::Turned(v) => {
                for i in 0..v.len() {
                    let (p, q) = (v[i], v[(i + 1) % v.len()]);
                    if (p.1 - y) * (q.1 - y) < 0.0 {
                        let r = p.0 + (q.0 - p.0) * (y - p.1) / (q.1 - p.1);
                        out.push(r * r);
                    }
                }
            }
            Prim::Ball { c, r2, .. } => {
                let s = r2 - (y - c).powi(2);
                if s > 0.0 {
                    out.push(s)
                }
            }
            _ => {}
        }
    }
}
fn want(a: &Csg, b: &Csg, keep: fn(bool, bool) -> bool) -> f64 {
    if matches!(a.0[0].1, Prim::Prism { .. }) {
        let mut n = 0u64;
        let perm = [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ];
        for i in 0..64 {
            let c = [i % 4, i / 4 % 4, i / 16].map(|v| f64::from(v) + 0.5);
            for p in perm {
                for s in 0..8u32 {
                    let o = [0.05, 0.2, 0.4];
                    let q = [0, 1, 2]
                        .map(|k| c[k] + o[p[k]] * if s >> k & 1 == 1 { -1.0 } else { 1.0 });
                    n += u64::from(keep(has(a, q), has(b, q)));
                }
            }
        }
        return n as f64 / 48.0;
    }
    let (lo, hi, n) = (-4.0, 8.0, 48000);
    let h = (hi - lo) / f64::from(n);
    let mut v = 0.0;
    for i in 0..n {
        let y = lo + (f64::from(i) + 0.5) * h;
        let mut c = vec![0.0];
        cuts(a, y, &mut c);
        cuts(b, y, &mut c);
        c.sort_by(f64::total_cmp);
        for w in c.windows(2) {
            if w[1] - w[0] > 1e-12 {
                let r = ((w[0] + w[1]) / 2.0).sqrt();
                if keep(has(a, [r, y, 0.0]), has(b, [r, y, 0.0])) {
                    v += (w[1] - w[0]) * h;
                }
            }
        }
    }
    v * core::f64::consts::PI
}
fn prim(rng: &mut Rng, fam: usize) -> Prim {
    match fam {
        0 => {
            let z = rng.n(3);
            let e = z + 1 + rng.n(3 - z);
            Prim::Prism {
                poly: poly(rng, 0, 3, false),
                z: (z as f64, e as f64),
                axis: 0,
            }
        }
        1 => {
            let z = rng.n(3);
            let e = z + 1 + rng.n(3 - z);
            let axis = rng.n(3);
            Prim::Prism {
                poly: poly(rng, 0, 3, false),
                z: (z as f64, e as f64),
                axis,
            }
        }
        2 => Prim::Turned(poly(rng, 0, 3, true)),
        _ => {
            if rng.n(2) == 0 {
                Prim::Turned(poly(rng, 0, 3, true))
            } else {
                let (r, y) = (1 + rng.n(2), rng.n(4));
                let c = rng.n(4) as f64;
                Prim::Ball {
                    c,
                    r2: (r * r) as f64 + (y as f64 - c).powi(2),
                    pole: rng.n(4),
                }
            }
        }
    }
}
fn build(c: &Csg, pose: &Pose) -> Result<S, String> {
    let t = Tol::witness();
    let mut acc = body(&c.0[0].1, pose);
    for (add, p) in &c.0[1..] {
        let o = body(p, pose);
        let r = if *add {
            topo::union(&acc, &o, t)
        } else {
            topo::subtract(&acc, &o, t)
        };
        acc = match r {
            Ok(BooleanResult::Body(b)) => b.body,
            Ok(_) => return Err("empty".into()),
            Err(e) => return Err(format!("{:?}", e.kind())),
        };
    }
    Ok(acc)
}
fn one(fam: usize, seed: u64) -> Vec<String> {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (fam as u64 + 1) << 40 | 1);
    for _ in 0..8 {
        rng.n(2);
    }
    let csg = |rng: &mut Rng| {
        let k = 1 + rng.n(3);
        Csg((0..k)
            .map(|i| (i == 0 || rng.n(5) < 3, prim(rng, fam)))
            .collect())
    };
    let (a, b) = (csg(&mut rng), csg(&mut rng));
    let ps = poses();
    let pose = &ps[[0, 2, 4][rng.n(3)]];
    let tag = format!("{fam} {seed}");
    let guard = |f: &mut dyn FnMut() -> String| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f())).unwrap_or_else(|e| {
            format!(
                "PANIC {}",
                e.downcast_ref::<String>()
                    .cloned()
                    .or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_string()))
                    .unwrap_or_default()
                    .replace('\n', " ")
                    .chars()
                    .take(160)
                    .collect::<String>()
            )
        })
    };
    if std::env::var_os("RP_SHOW").is_some() {
        eprintln!("{tag} a={a:?}\n b={b:?} {}", pose.label);
    }
    let mut xy = None;
    let pre = guard(&mut || match (build(&a, pose), build(&b, pose)) {
        (Ok(x), Ok(y)) => {
            xy = Some((x, y));
            String::new()
        }
        (x, y) => format!("operand {:?} {:?}", x.err(), y.err()),
    });
    let Some((x, y)) = xy else {
        return vec![format!("{tag} operands | {pre}")];
    };
    let t = Tol::witness();
    let ops: [(&str, bool, fn(bool, bool) -> bool, topo::BooleanOp); 6] = [
        ("a-b", false, |a, b| a && !b, topo::BooleanOp::Subtract),
        ("b-a", true, |a, b| b && !a, topo::BooleanOp::Subtract),
        ("a&b", false, |a, b| a && b, topo::BooleanOp::Intersect),
        ("b&a", true, |a, b| a && b, topo::BooleanOp::Intersect),
        ("a|b", false, |a, b| a || b, topo::BooleanOp::Union),
        ("b|a", true, |a, b| a || b, topo::BooleanOp::Union),
    ];
    let only = std::env::var("RP_OP").ok();
    ops.iter()
        .filter(|o| only.as_deref().is_none_or(|n| n == o.0))
        .map(|(name, swap, keep, op)| {
            let out = guard(&mut || {
                let (p, q) = if *swap { (&y, &x) } else { (&x, &y) };
                let want = want(&a, &b, *keep);
                match topo::boolean_op_with(*op, p, q, topo::SweepStrategy::Realized, t) {
                    Ok(BooleanResult::Body(r)) => {
                        let m = topo::test_support::pinned_volume("v", &r.body, t);
                        let bad = if (m.volume - want).abs()
                            > m.volume_pad + if fam < 2 { 1e-9 } else { 2e-6 * (1.0 + want) }
                        {
                            "BADVOL"
                        } else {
                            "ok"
                        };
                        let p3 = topo::validate_pseudomanifold(&r.body, r.contacts(), t)
                            .err()
                            .map(|e| {
                                let mut k: Vec<String> = e
                                    .iter()
                                    .map(|e| {
                                        format!("{e:?}")
                                            .chars()
                                            .take_while(|c| c.is_alphanumeric())
                                            .collect()
                                    })
                                    .collect();
                                k.sort();
                                k.dedup();
                                k.join(",")
                            })
                            .unwrap_or_else(|| "3'".into());
                        format!(
                            "B {bad} v{:.5} w{want:.5} s{} {}/{}/{} {p3}",
                            m.volume,
                            r.body.solids().count(),
                            r.body.vertices().count(),
                            r.body.edges().count(),
                            r.body.faces().count()
                        )
                    }
                    Ok(_) => format!("empty {}", if want.abs() < 1e-9 { "ok" } else { "BADVOL" }),
                    Err(e) => {
                        let d = format!("{e:?}");
                        format!(
                            "E {:?} {}",
                            e.kind(),
                            if d.contains("Overlap") {
                                d.chars()
                                    .filter(|c| !c.is_ascii_digit())
                                    .take(200)
                                    .collect::<String>()
                            } else {
                                String::new()
                            }
                        )
                    }
                }
            });
            format!("{tag} {name} {} | {out}", pose.label)
        })
        .collect()
}

fn main() {
    let g = |k: &str, d: u64| {
        std::env::var(k)
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(d)
    };
    let (fam, from, to) = (g("RP_FAM", 0) as usize, g("RP_FROM", 1), g("RP_TO", 50));
    let next = std::sync::atomic::AtomicU64::new(from);
    let out = std::sync::Mutex::new(Vec::new());
    if std::env::var_os("RP_SHOW").is_none() {
        std::panic::set_hook(Box::new(|_| {}));
    }
    std::thread::scope(|s| {
        for _ in 0..g("RP_THREADS", 4) {
            s.spawn(|| {
                loop {
                    let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if k >= to {
                        break;
                    }
                    let r = one(fam, k);
                    out.lock().unwrap().push((k, r));
                }
            });
        }
    });
    let mut all = out.into_inner().unwrap();
    all.sort();
    let text: String = all
        .into_iter()
        .flat_map(|(_, r)| r)
        .map(|l| l + "\n")
        .collect();
    std::fs::write(
        std::env::var("RP_OUT").unwrap_or_else(|_| "/dev/stderr".into()),
        text,
    )
    .unwrap();
}
