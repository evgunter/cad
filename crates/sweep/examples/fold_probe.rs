//! Review probe: n-ary folds against an oracle by section lengths.
#![allow(
    clippy::all,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    missing_docs
)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};
use std::f64::consts::{FRAC_PI_2, PI, TAU};
use sweep::test_support::{extruded, finished, sketch_at};
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, Body, NaryEnd, NaryMember, NaryOp, SweepStrategy};
type B = AtRestBody<f64>;
fn tol() -> Tol {
    Tol::witness()
}
struct M {
    body: B,
    inside: Box<dyn Fn(f64, f64, f64) -> bool>,
    ys: Box<dyn Fn(f64, f64) -> Vec<f64>>,
    xb: Vec<f64>,
    zb: Vec<f64>,
}
fn circ(x: f64, r: f64) -> Vec<f64> {
    if x.abs() < r {
        let h = (r * r - x * x).sqrt();
        vec![-h, h]
    } else {
        vec![]
    }
}
fn arcs(c: (f64, f64), r: f64, degs: &[f64]) -> ProfileLoop<f64> {
    let n = degs.len();
    bulge_loop(
        (0..n)
            .map(|i| {
                let a = degs[i];
                let mut b = degs[(i + 1) % n];
                if b <= a {
                    b += 360.0
                }
                let t = (a % 360.0).to_radians();
                (
                    Point2::new(c.0 + r * t.cos(), c.1 + r * t.sin()),
                    ((b - a).to_radians() / 4.0).tan(),
                )
            })
            .collect(),
    )
}
fn even(n: usize, d: f64) -> Vec<f64> {
    (0..n).map(|i| d + 360.0 * i as f64 / n as f64).collect()
}
/// Annulus/disc prism; `inner` None is a peg.
fn ring(ri: Option<(f64, &[f64])>, ro: (f64, &[f64]), z: (f64, f64)) -> M {
    let mut loops = vec![arcs((0.0, 0.0), ro.0, ro.1)];
    if let Some((r, d)) = ri {
        loops.push(arcs((0.0, 0.0), r, d))
    }
    let (i, o) = (ri.map_or(0.0, |x| x.0), ro.0);
    M {
        body: finished(
            "ring",
            extruded(sketch_at(z.0), loops, z.1 - z.0, tol()),
            tol(),
        ),
        inside: Box::new(move |x, y, zz| {
            let r = x.hypot(y);
            r > i && r < o && zz > z.0 && zz < z.1
        }),
        ys: Box::new(move |x, _| [circ(x, i), circ(x, o)].concat()),
        xb: vec![-o, -i, i, o],
        zb: vec![z.0, z.1],
    }
}
fn poly(loops: &[&[(f64, f64)]], z: (f64, f64)) -> M {
    let ls: Vec<Vec<(f64, f64)>> = loops.iter().map(|l| l.to_vec()).collect();
    let pl = ls
        .iter()
        .map(|l| ProfileLoop::polygon(l.iter().map(|&(x, y)| Point2::new(x, y))))
        .collect();
    let body = finished(
        "poly",
        extruded(sketch_at(z.0), pl, z.1 - z.0, tol()),
        tol(),
    );
    let cross = move |ls: &Vec<Vec<(f64, f64)>>, x: f64| -> Vec<f64> {
        let mut v = vec![];
        for l in ls {
            for i in 0..l.len() {
                let (p, q) = (l[i], l[(i + 1) % l.len()]);
                if (p.0 > x) != (q.0 > x) {
                    v.push(p.1 + (x - p.0) * (q.1 - p.1) / (q.0 - p.0))
                }
            }
        }
        v
    };
    let xb = ls.iter().flatten().map(|p| p.0).collect();
    let l2 = ls.clone();
    M {
        body,
        xb,
        zb: vec![z.0, z.1],
        ys: Box::new(move |x, _| cross(&ls, x)),
        inside: Box::new(move |x, y, zz| {
            zz > z.0 && zz < z.1 && cross(&l2, x).iter().filter(|&&c| c > y).count() % 2 == 1
        }),
    }
}
fn bx(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> M {
    poly(&[&[(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]], z)
}
fn spun(pts: &[(f64, f64)], from: f64, turn: Revolution<f64>) -> Body<f64> {
    let p = Profile::new(
        SketchPlane::xy(),
        vec![ProfileLoop::polygon(
            pts.iter().map(|&(x, y)| Point2::new(x, y)),
        )],
    )
    .validate(tol())
    .unwrap();
    let b = revolve(
        &p,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        turn,
        tol(),
    )
    .unwrap()
    .body
    .into_body();
    [
        (Vec3::new(1.0, 0.0, 0.0), FRAC_PI_2),
        (Vec3::new(0.0, 0.0, 1.0), from),
    ]
    .into_iter()
    .fold(b, |b, (a, t)| {
        let m = Affine3::rotation_about_axis(Point3::origin(), a, t);
        topo::transform_rigid(&b, &geom_core::test_support::rigid(&m, tol())).unwrap()
    })
}
/// A convex quad meridian (rho, z), minus sectors of `w` rad starting at `cuts` degrees.
fn cone(pts: [(f64, f64); 4], cuts: &[(f64, f64)]) -> M {
    let mut body = finished("cone", spun(&pts, 0.0, Revolution::Full), tol());
    for &(d, w) in cuts {
        let s = finished(
            "sector",
            spun(
                &[(0.05, -5.0), (5.0, -5.0), (5.0, 5.0), (0.05, 5.0)],
                d.to_radians(),
                Revolution::Partial(w),
            ),
            tol(),
        );
        body = match topo::subtract(&body, &s, tol()).expect("groove") {
            topo::BooleanResult::Body(b) => b.body,
            _ => panic!("empty"),
        };
    }
    let cuts: Vec<(f64, f64)> = cuts.to_vec();
    let rr = move |z: f64| {
        let mut v = vec![];
        for i in 0..4 {
            let (p, q) = (pts[i], pts[(i + 1) % 4]);
            if (p.1 > z) != (q.1 > z) {
                v.push(p.0 + (z - p.1) * (q.0 - p.0) / (q.1 - p.1))
            }
        }
        v.sort_by(f64::total_cmp);
        if v.len() == 2 {
            Some((v[0], v[1]))
        } else {
            None
        }
    };
    let c2 = cuts.clone();
    let mx = pts.iter().map(|p| p.0).fold(0.0, f64::max);
    M {
        body,
        xb: vec![-mx, -0.05, 0.0, 0.05, mx],
        zb: pts.iter().map(|p| p.1).collect(),
        ys: Box::new(move |x, z| {
            let mut v = circ(x, 0.05);
            if let Some((i, o)) = rr(z) {
                v.extend(circ(x, i));
                v.extend(circ(x, o));
                for &(d, w) in &cuts {
                    for a in [d.to_radians(), d.to_radians() + w] {
                        if a.cos().abs() > 1e-9 && x / a.cos() > 0.0 {
                            v.push(x * a.tan())
                        }
                    }
                }
            }
            v
        }),
        inside: Box::new(move |x, y, z| {
            let Some((i, o)) = rr(z) else { return false };
            let r = x.hypot(y);
            r > i
                && r < o
                && !c2
                    .iter()
                    .any(|&(d, w)| r > 0.05 && (y.atan2(x) - d.to_radians()).rem_euclid(TAU) < w)
        }),
    }
}
/// Solids of `parts` as one tool body.
fn group(parts: Vec<M>) -> Option<M> {
    let mut t = topo::Assembled::<f64>::new();
    for p in &parts {
        t.graft_finished(&p.body, None, tol()).ok()?;
    }
    let body = topo::finish_assembled(t, tol()).ok()?.body;
    let ps = std::rc::Rc::new(parts);
    let q = ps.clone();
    Some(M {
        body,
        xb: ps.iter().flat_map(|p| p.xb.clone()).collect(),
        zb: ps.iter().flat_map(|p| p.zb.clone()).collect(),
        ys: Box::new(move |x, z| q.iter().flat_map(|p| (p.ys)(x, z)).collect()),
        inside: Box::new(move |x, y, z| ps.iter().any(|p| (p.inside)(x, y, z))),
    })
}
fn uniq(mut v: Vec<f64>) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < 1e-5);
    v
}
fn oracle(ms: &[M], op: NaryOp) -> f64 {
    let (xs, zs) = (
        uniq(ms.iter().flat_map(|m| m.xb.clone()).collect()),
        uniq(ms.iter().flat_map(|m| m.zb.clone()).collect()),
    );
    let mut v = 0.0;
    for zw in zs.windows(2) {
        for (gz, wz) in [
            (0.112701665379258, 5.0 / 18.0),
            (0.5, 8.0 / 18.0),
            (0.887298334620742, 5.0 / 18.0),
        ] {
            let z = zw[0] + gz * (zw[1] - zw[0]);
            for w in xs.windows(2) {
                let n = 160;
                for i in 0..n {
                    let t0 = (i as f64 + 0.5) / n as f64; // x = cosine map, kills the sqrt ends
                    let x = w[0] + (w[1] - w[0]) * 0.5 * (1.0 - (PI * t0).cos());
                    let dx = (w[1] - w[0]) * 0.5 * PI * (PI * t0).sin() / n as f64;
                    let ys = {
                        let mut y: Vec<f64> = ms.iter().flat_map(|m| (m.ys)(x, z)).collect();
                        y.sort_by(f64::total_cmp);
                        y
                    };
                    for y in ys.windows(2) {
                        let m = 0.5 * (y[0] + y[1]);
                        if y[1] - y[0] < 1e-12 {
                            continue;
                        }
                        let mut it = ms.iter().map(|b| (b.inside)(x, m, z));
                        let inn = match op {
                            NaryOp::Union => it.any(|b| b),
                            NaryOp::Intersect => it.all(|b| b),
                            NaryOp::Subtract => it.next().unwrap() && !it.any(|b| b),
                        };
                        if inn {
                            v += (y[1] - y[0]) * dx * wz * (zw[1] - zw[0])
                        }
                    }
                }
            }
        }
    }
    v
}
fn perms(n: usize) -> Vec<Vec<usize>> {
    if n == 1 {
        return vec![vec![0]];
    }
    let mut out = vec![];
    for p in perms(n - 1) {
        for i in 0..n {
            let mut q = p.clone();
            q.insert(i, n - 1);
            out.push(q)
        }
    }
    out
}
fn short(s: String) -> String {
    let s = s.replace('\n', " ");
    let mut out = String::new();
    let mut d = false;
    for c in s.chars() {
        if c.is_ascii_digit() {
            if !d {
                out.push('#')
            }
            d = true
        } else {
            d = false;
            out.push(c)
        }
    }
    out.chars().take(150).collect()
}
fn go(name: &str, op: NaryOp, ms: &[M]) {
    let n = ms.len();
    let mut ps = perms(n);
    ps.sort();
    if op == NaryOp::Subtract {
        ps.retain(|p| p[0] == 0)
    }
    if ps.len() > 24 {
        let k = ps.len() / 24 + 1;
        ps = ps.into_iter().step_by(k).collect()
    }
    let want = oracle(ms, op);
    for p in ps {
        let mem: Vec<_> = p
            .iter()
            .map(|&i| NaryMember::<f64> {
                body: &ms[i].body,
                rank: 0,
            })
            .collect();
        let t = std::time::Instant::now();
        let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let run = topo::nary_boolean(op, &mem, SweepStrategy::Realized, tol());
            let un: usize = run.judgements.iter().map(|j| unmet(&j.body)).sum();
            (
                match &run.end {
                    NaryEnd::Built => {
                        let b = &run.result().unwrap().body;
                        let v = topo::test_support::pinned_volume("r", b, tol()).volume;
                        let bad = (v - want).abs() > 2e-4 * want.max(0.05);
                        format!(
                            "OK v={v:.7} s={} f={}{}",
                            b.solids().count(),
                            b.faces().count(),
                            if bad {
                                format!(" BADVOL want={want:.6}")
                            } else {
                                String::new()
                            }
                        )
                    }
                    NaryEnd::Empty => format!("EMPTY{}", if want > 1e-6 { " BADVOL" } else { "" }),
                    NaryEnd::Refused(e) => format!("ERR {}", short(format!("{e:?}"))),
                },
                un,
            )
        }));
        let (s, un) = r.unwrap_or_else(|e| {
            (
                format!(
                    "PANIC {}",
                    short(e.downcast_ref::<String>().cloned().unwrap_or_default())
                ),
                0,
            )
        });
        println!(
            "{name}|{op:?}|{p:?}|{s}|u={un}|{:.0}ms",
            t.elapsed().as_secs_f64() * 1e3
        );
    }
}
fn subs(name: &str, a: &M, tool: Option<M>) {
    let Some(tool) = tool else {
        println!("{name}|tool did not finish");
        return;
    };
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        match topo::subtract(&a.body, &tool.body, tol()) {
            Ok(topo::BooleanResult::Body(b)) => {
                dump(name, &b);
                format!(
                    "OK v={:.7}",
                    topo::test_support::pinned_volume("r", &b.body, tol()).volume
                )
            }
            Ok(_) => "EMPTY".into(),
            Err(e) => format!("ERR {}", short(format!("{e:?}"))),
        }
    }))
    .unwrap_or_else(|_| "PANIC".into());
    let want = {
        let ms = [0];
        let _ = ms;
        oracle2(a, &tool)
    };
    println!("{name}|sub|{r}|want={want:.6}");
}
fn oracle2(a: &M, t: &M) -> f64 {
    let c = |m: &M| M {
        body: m.body.clone(),
        xb: m.xb.clone(),
        zb: m.zb.clone(),
        ys: Box::new(|_, _| vec![]),
        inside: Box::new(|_, _, _| false),
    };
    // reuse `oracle` by borrowing: inline copy with two members
    let _ = c;
    let (xs, zs) = (
        uniq([a.xb.clone(), t.xb.clone()].concat()),
        uniq([a.zb.clone(), t.zb.clone()].concat()),
    );
    let mut v = 0.0;
    for zw in zs.windows(2) {
        let z = 0.5 * (zw[0] + zw[1]);
        for w in xs.windows(2) {
            for i in 0..160 {
                let t0 = (i as f64 + 0.5) / 160.0;
                let x = w[0] + (w[1] - w[0]) * 0.5 * (1.0 - (PI * t0).cos());
                let dx = (w[1] - w[0]) * 0.5 * PI * (PI * t0).sin() / 160.0;
                let mut y = [(a.ys)(x, z), (t.ys)(x, z)].concat();
                y.sort_by(f64::total_cmp);
                for q in y.windows(2) {
                    let m = 0.5 * (q[0] + q[1]);
                    if (a.inside)(x, m, z) && !(t.inside)(x, m, z) {
                        v += (q[1] - q[0]) * dx * (zw[1] - zw[0])
                    }
                }
            }
        }
    }
    v
}
fn cube() -> M {
    bx((3.0, 4.0), (-0.5, 0.5), (0.0, 1.0))
}
fn run(which: &str) {
    use NaryOp::*;
    let e = tol().eps();
    let on = |s: &str| which == "all" || which == s;
    if on("peg") {
        for (n, m) in [(3, 3), (2, 2), (4, 3), (5, 2), (3, 5)] {
            for deg in [0.0, 13.0, 20.0, 60.0, 77.0, 119.99] {
                let (c, d) = (even(n, 0.0), even(m, deg));
                go(
                    &format!("peg n{n} m{m} {deg}"),
                    Union,
                    &[
                        ring(Some((0.5, &c)), (1.5, &c), (1.0, 2.0)),
                        ring(None, (0.5, &d), (0.5, 2.5)),
                        cube(),
                    ],
                );
            }
        }
        for off in [
            -20.0, -11.0, -9.0, -5.0, -2.0, -0.5, 0.5, 2.0, 5.0, 9.0, 11.0, 20.0,
        ] {
            for deg in [20.0, 60.0] {
                let (c, d) = (even(3, 0.0), even(3, deg));
                go(
                    &format!("pegoff {off} {deg}"),
                    Union,
                    &[
                        ring(Some((0.5, &c)), (1.5, &c), (1.0, 2.0)),
                        ring(None, (0.5 + off * e, &d), (0.5, 2.5)),
                        cube(),
                    ],
                );
            }
        }
    }
    if on("many") {
        let c = even(3, 0.0);
        for deg in [20.0, 60.0] {
            let (d, f, g) = (even(3, deg), even(3, deg + 25.0), even(4, 31.0));
            let col = || ring(Some((0.5, &c)), (1.5, &c), (1.0, 2.0));
            let col2 = || ring(Some((0.5, &f)), (1.2, &g), (2.0, 3.0));
            let peg = |z| ring(None, (0.5, &d), z);
            let bar = || bx((0.3, 0.7), (-0.1, 0.1), (0.9, 2.3));
            let thru = || bx((-2.0, 2.0), (-0.2, 0.2), (1.3, 1.6));
            go(
                &format!("two collars {deg}"),
                Union,
                &[col(), col2(), peg((0.5, 3.5))],
            );
            go(
                &format!("two collars+cube {deg}"),
                Union,
                &[col(), col2(), peg((0.5, 3.5)), cube()],
            );
            go(
                &format!("two pegs {deg}"),
                Union,
                &[col(), peg((0.5, 1.5)), ring(None, (0.5, &f), (1.5, 2.5))],
            );
            go(
                &format!("two pegs+collar {deg}"),
                Union,
                &[
                    col(),
                    col2(),
                    peg((0.5, 1.5)),
                    ring(None, (0.5, &f), (1.5, 3.5)),
                ],
            );
            go(
                &format!("pegs apart in bore {deg}"),
                Union,
                &[col(), peg((0.5, 1.3)), ring(None, (0.5, &f), (1.7, 2.5))],
            );
            go(
                &format!("bar {deg}"),
                Union,
                &[col(), peg((0.5, 2.5)), bar()],
            );
            go(
                &format!("bar+cube {deg}"),
                Union,
                &[col(), peg((0.5, 2.5)), bar(), cube()],
            );
            go(
                &format!("through bar {deg}"),
                Union,
                &[col(), peg((0.5, 2.5)), thru()],
            );
            go(
                &format!("repeated {deg}"),
                Union,
                &[col(), peg((0.5, 2.5)), peg((0.5, 2.5))],
            );
            go(
                &format!("repeated turned {deg}"),
                Union,
                &[col(), peg((0.5, 2.5)), ring(None, (0.5, &g), (0.5, 2.5))],
            );
            go(
                &format!("nested pegs {deg}"),
                Union,
                &[col(), peg((0.5, 2.5)), ring(None, (0.5, &f), (0.8, 2.2))],
            );
            go(
                &format!("flush peg {deg}"),
                Union,
                &[col(), peg((1.0, 2.0)), cube()],
            );
            go(
                &format!("flush peg+slab {deg}"),
                Union,
                &[
                    col(),
                    peg((1.0, 2.0)),
                    bx((-1.0, 1.0), (-1.0, 1.0), (2.0, 2.5)),
                ],
            );
            go(
                &format!("collar turned over {deg}"),
                Union,
                &[
                    col(),
                    ring(Some((0.5, &f)), (1.5, &g), (1.4, 2.4)),
                    peg((0.5, 2.5)),
                ],
            );
            let plate = || bx((-2.0, 2.0), (-2.0, 2.0), (1.2, 1.8));
            go(
                &format!("plate-sub {deg}"),
                Subtract,
                &[plate(), col(), peg((0.5, 2.5))],
            );
            go(
                &format!("plate-sub+bar {deg}"),
                Subtract,
                &[plate(), col(), peg((0.5, 2.5)), bar()],
            );
            go(
                &format!("collar-sub {deg}"),
                Subtract,
                &[
                    col(),
                    peg((0.5, 1.5)),
                    bx((0.0, 2.0), (0.0, 2.0), (1.6, 3.0)),
                ],
            );
            go(
                &format!("peg-sub {deg}"),
                Subtract,
                &[peg((0.5, 2.5)), col(), bar()],
            );
            go(
                &format!("inter bigpeg {deg}"),
                Intersect,
                &[
                    ring(None, (0.5, &c), (0.0, 2.0)),
                    ring(None, (0.5, &d), (1.0, 3.0)),
                    bx((-1.0, 1.0), (-0.3, 0.2), (0.5, 2.5)),
                ],
            );
            go(
                &format!("inter collar {deg}"),
                Intersect,
                &[col(), ring(Some((0.5, &f)), (1.4, &g), (1.4, 2.4)), plate()],
            );
            subs(
                &format!("tool3 {deg}"),
                &plate(),
                group(vec![col(), peg((0.5, 2.5)), bar()]),
            );
            subs(
                &format!("tool2c {deg}"),
                &plate(),
                group(vec![col(), peg((0.5, 2.5)), cube()]),
            );
            if let Some(t) = group(vec![col(), peg((0.5, 2.5)), bar()]) {
                go(
                    &format!("nary tool3 {deg}"),
                    Subtract,
                    &[plate(), t, bx((-1.9, -1.0), (-1.9, 1.9), (1.0, 1.5))],
                );
            }
        }
        for k in [0.3, 0.8, 1.5, 3.0, 9.0, 11.0] {
            for (s, t) in [(1.0, -1.0), (1.0, 2.0), (-1.0, -2.0)] {
                let (d, f) = (even(3, 60.0), even(3, 90.0));
                go(
                    &format!("chain {k} {s} {t}"),
                    Union,
                    &[
                        ring(Some((0.5, &c)), (1.5, &c), (1.0, 2.0)),
                        ring(None, (0.5 + s * k * e, &d), (0.5, 1.5)),
                        ring(None, (0.5 + t * k * e, &f), (1.5, 2.5)),
                    ],
                );
            }
        }
        for k in [0.4, 0.6, 0.9] {
            let g = |i: f64, z| ring(None, (0.5 + i * k * e, &even(3, 17.0 * i + 5.0)), z);
            go(
                &format!("chain4 {k}"),
                Union,
                &[
                    ring(Some((0.5, &c)), (1.5, &c), (1.0, 4.0)),
                    g(1.0, (0.5, 1.5)),
                    g(2.0, (1.5, 2.5)),
                    g(3.0, (2.5, 4.5)),
                ],
            );
        }
    }
    if on("plane") {
        let u = |z: (f64, f64), l: f64| {
            poly(
                &[&[
                    (0.0, 0.0),
                    (3.0, 0.0),
                    (3.0, l),
                    (2.0, l),
                    (2.0, 1.0),
                    (1.0, 1.0),
                    (1.0, 3.0),
                    (0.0, 3.0),
                ]],
                z,
            )
        };
        for off in [0.0, 0.5, 2.0, 5.0, 9.0, 11.0, 20.0, -0.5, -5.0, -11.0] {
            let o = off * e;
            let post = || bx((1.25, 1.75), (1.25, 1.75), (o, 0.8));
            go(
                &format!("U post slab {off}"),
                Union,
                &[
                    u((0.0, 1.0), 3.0),
                    post(),
                    bx((-1.0, 4.0), (-1.0, 4.0), (-1.0, 0.0)),
                ],
            );
            go(
                &format!("U post bridge {off}"),
                Union,
                &[
                    u((0.0, 1.0), 3.0),
                    post(),
                    bx((0.5, 2.5), (1.4, 1.6), (0.0, 0.5)),
                ],
            );
            go(
                &format!("U post cube {off}"),
                Union,
                &[u((0.0, 1.0), 3.0), post(), cube()],
            );
            go(
                &format!("U post plate tool {off}"),
                Subtract,
                &[
                    bx((-1.0, 4.0), (-1.0, 4.0), (0.0, 0.5)),
                    u((0.0, 1.0), 3.0),
                    post(),
                ],
            );
            go(
                &format!("U post inter {off}"),
                Intersect,
                &[
                    u((0.0, 1.0), 3.0),
                    bx((-1.0, 4.0), (0.5, 1.5), (o, 0.7)),
                    bx((-1.0, 4.0), (-1.0, 4.0), (0.0, 0.5)),
                ],
            );
            go(
                &format!("U in U {off}"),
                Union,
                &[
                    u((0.0, 1.0), 3.0),
                    poly(
                        &[&[
                            (1.25, 1.2),
                            (1.75, 1.2),
                            (1.75, 3.5),
                            (4.0, 3.5),
                            (4.0, 4.0),
                            (1.25, 4.0),
                        ]],
                        (o, 1.0),
                    ),
                    bx((0.2, 0.8), (2.0, 4.5), (0.0, 1.0)),
                    bx((1.6, 2.4), (2.5, 2.8), (0.0, 1.0)),
                ],
            );
            go(
                &format!("ringblk {off}"),
                Union,
                &[
                    poly(
                        &[
                            &[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
                            &[(0.5, 0.5), (3.5, 0.5), (3.5, 3.5), (0.5, 3.5)],
                        ],
                        (0.0, 1.0),
                    ),
                    poly(
                        &[
                            &[(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)],
                            &[(1.5, 1.5), (2.5, 1.5), (2.5, 2.5), (1.5, 2.5)],
                        ],
                        (o, 1.0),
                    ),
                    bx((1.8, 2.2), (1.8, 2.2), (0.0, 1.0)),
                    bx((-1.0, 5.0), (1.9, 2.1), (0.0, 1.0)),
                ],
            );
        }
        let cut = || bx((0.0, 1.0), (0.0, 1.0), (0.0, 1.0));
        subs(
            "split tool top",
            &cut(),
            group(vec![
                bx((-0.5, 3.0), (-0.5, 3.0), (0.5, 1.0)),
                poly(
                    &[&[(-1.0, 3.4), (-1.0, 3.8), (4.0, -1.2), (4.0, -1.6)]],
                    (0.6, 1.5),
                ),
            ]),
        );
    }
    if on("cone") {
        for (a, b) in [(3.5, 45.0), (100.0, 200.0), (355.0, 58.0), (170.0, 350.0)] {
            let seat = || {
                cone(
                    [(0.875, 0.25), (2.0, 0.25), (2.0, 0.75), (0.625, 0.75)],
                    &[(350.0, 0.2), (60.0, 0.2)],
                )
            };
            let plug = || {
                cone(
                    [(0.0, 0.0), (1.0, 0.0), (0.5, 1.0), (0.0, 1.0)],
                    &[(a, 0.2), (b, 0.2)],
                )
            };
            go(&format!("cone cube {a}"), Union, &[seat(), plug(), cube()]);
            go(
                &format!("cone bar {a}"),
                Union,
                &[seat(), plug(), bx((-1.5, -0.4), (-0.1, 0.1), (0.3, 0.6))],
            );
            go(
                &format!("cone slab {a}"),
                Union,
                &[seat(), plug(), bx((-1.5, 1.5), (-1.5, 1.5), (0.75, 1.5))],
            );
            go(
                &format!("cone sub {a}"),
                Subtract,
                &[bx((-2.5, 2.5), (-2.5, 2.5), (0.3, 0.7)), seat(), plug()],
            );
        }
    }
    if on("sphere") {
        use sweep::test_support::ball_poled;
        for (i, pole) in [
            (0.0, 0.0, 1.0),
            (1.0, 0.0, 0.0),
            (0.3, 0.8, 0.5),
            (-0.6, 0.1, -0.7),
            (0.0, 1.0, 0.0),
            (0.577, 0.577, 0.577),
        ]
        .into_iter()
        .enumerate()
        {
            for (j, pocket) in [(0.0, 0.0, 1.0), (1.0, 0.0, 0.0), (0.0, 1.0, 0.0)]
                .into_iter()
                .enumerate()
            {
                let ball = |p: (f64, f64, f64)| {
                    finished(
                        "ball",
                        ball_poled(
                            1.0,
                            Vec3::new(0.0, 0.0, 0.0),
                            Vec3::new(p.0, p.1, p.2),
                            tol(),
                        ),
                        tol(),
                    )
                };
                for (nm, blocks) in [
                    ("cup", bx((-2.0, 2.0), (-2.0, 2.0), (-2.0, -0.3))),
                    (
                        "cupwall",
                        poly(
                            &[&[(-2.0, -2.0), (2.0, -2.0), (2.0, 2.0), (-2.0, 2.0)]],
                            (-2.0, 0.4),
                        ),
                    ),
                ] {
                    let Ok(topo::BooleanResult::Body(cup)) =
                        topo::subtract(&blocks.body, &ball(pocket), tol())
                    else {
                        println!("sphere {nm} {j}: cup refused");
                        continue;
                    };
                    let cup = M {
                        body: cup.body,
                        inside: Box::new(move |x, y, z| {
                            (blocks.inside)(x, y, z) && x * x + y * y + z * z > 1.0
                        }),
                        ys: Box::new(move |x, z| {
                            let mut v = (blocks.ys)(x, z);
                            v.extend(circ(x, (1.0 - z * z).max(0.0).sqrt()));
                            v
                        }),
                        xb: vec![-2.0, -1.0, 0.0, 1.0, 2.0],
                        zb: vec![-2.0, -1.0, -0.3, 0.4],
                    };
                    let b = M {
                        body: ball(pole),
                        inside: Box::new(|x, y, z| x * x + y * y + z * z < 1.0),
                        ys: Box::new(|x, z| circ(x, (1.0 - z * z).max(0.0).sqrt())),
                        xb: vec![-1.0, 0.0, 1.0],
                        zb: vec![-1.0, 0.0, 1.0],
                    };
                    go(
                        &format!("sphere {nm} pole{i} pocket{j}"),
                        Union,
                        &[cup, b, bx((-0.9, 0.9), (-0.9, 0.9), (0.8, 1.5))],
                    );
                }
            }
        }
    }
    if on("tilt") {
        for long in [3.0, 8.0, 30.0, 60.0] {
            for slope in [0.1, 0.3, 0.8] {
                let c = even(3, 0.0);
                let d = even(3, 60.0);
                let turn = |m: M| {
                    let a = Affine3::rotation_about_axis(
                        Point3::new(0.0, 0.0, 1.0),
                        Vec3::new(1.0, 0.0, 0.0),
                        slope * e,
                    );
                    let b =
                        topo::transform_rigid(&m.body, &geom_core::test_support::rigid(&a, tol()))
                            .unwrap();
                    M {
                        body: finished("tilted", b, tol()),
                        ..m
                    }
                };
                go(
                    &format!("tilt bore {long} {slope}"),
                    Union,
                    &[
                        ring(Some((0.5, &c)), (1.5, &c), (1.0, 2.0)),
                        ring(Some((0.5, &c)), (1.5, &c), (2.0, 2.0 + long)),
                        turn(ring(None, (0.5, &d), (0.5, 1.9))),
                    ],
                );
                go(
                    &format!("tilt bore apart {long} {slope}"),
                    Union,
                    &[
                        ring(Some((0.5, &c)), (1.5, &c), (1.0, 2.0)),
                        ring(Some((0.5, &c)), (1.5, &c), (2.0, 2.0 + long)),
                        turn(ring(None, (0.5, &d), (0.5, 1.9))),
                        ring(None, (0.5, &d), (long, long + 3.0)),
                    ],
                );
                go(
                    &format!("tilt sub {long} {slope}"),
                    Subtract,
                    &[
                        bx((-2.0, 2.0), (-2.0, 2.0), (0.8, 2.5)),
                        ring(Some((0.5, &c)), (1.5, &c), (1.0, 2.0)),
                        ring(Some((0.5, &c)), (1.5, &c), (2.0, 2.0 + long)),
                        turn(ring(None, (0.5, &d), (0.5, 1.9))),
                    ],
                );
            }
        }
    }
    if on("fuzz") {
        let mut s = 0x9e3779b97f4a7c15u64;
        let mut rnd = move || {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            (s >> 11) as f64 / (1u64 << 53) as f64
        };
        for k in 0..70 {
            let mut seams = || {
                let n = 2 + (rnd() * 4.0) as usize;
                let p = 360.0 * rnd();
                let mut v: Vec<f64> = (0..n)
                    .map(|i| p + 360.0 * (i as f64 + 0.35 * rnd()) / n as f64)
                    .collect();
                v.iter_mut().for_each(|a| *a = (*a * 10.0).round() / 10.0);
                v
            };
            let (a, b, c, d, o) = (seams(), seams(), seams(), seams(), seams());
            let mut r = || {
                0.5 + [0.0, 0.0, 0.3, -0.3, 0.45, -0.45, 11.0, -20.0][(rnd() * 8.0) as usize] * e
            };
            let (ra, rb, rc, rd) = (0.5, r(), r(), r());
            let h = |x: f64| (x * 8.0).round() / 8.0;
            let (z1, z2) = (h(1.2 + rnd() * 0.7), h(1.9 + rnd() * 0.9));
            let mut ms = vec![
                ring(Some((ra, &a)), (1.5, &o), (1.0, 2.0)),
                ring(None, (rb, &b), (0.5, z1)),
                ring(Some((rc, &c)), (1.25, &o), (2.0, 3.0)),
            ];
            if z2 > z1 {
                ms.push(ring(None, (rd, &d), (z2, 3.5)))
            }
            let kind = k % 4;
            if kind == 1 {
                ms.push(bx((0.2, 0.8), (-0.13, 0.17), (0.7, 2.6)))
            }
            if kind == 2 {
                ms.push(cube())
            }
            if kind == 3 {
                ms.insert(0, bx((-2.0, 2.0), (-2.0, 2.0), (1.2, 2.4)))
            }
            go(
                &format!("fuzz {k}"),
                if kind == 3 { Subtract } else { Union },
                &ms,
            );
        }
    }
    if on("cost") {
        // n plates on one plane, each a square ring round the last, k bridged.
        for n in [8usize, 16, 30] {
            let sq = |r: f64| [(-r, -r), (r, -r), (r, r), (-r, r)];
            let ms: Vec<M> = (0..n)
                .map(|i| {
                    let r = 1.0 + i as f64;
                    if i == 0 {
                        poly(&[&sq(0.7)], (0.0, 1.0))
                    } else {
                        poly(&[&sq(r), &sq(r - 0.3)], (0.0, 1.0))
                    }
                })
                .collect();
            let mem: Vec<_> = ms
                .iter()
                .map(|m| NaryMember::<f64> {
                    body: &m.body,
                    rank: 0,
                })
                .collect();
            let t = std::time::Instant::now();
            let run = topo::nary_boolean(Union, &mem, SweepStrategy::Realized, tol());
            println!(
                "cost rings {n}|{:?}|u={}|{:.2}s",
                matches!(run.end, NaryEnd::Built),
                run.judgements.iter().map(|j| unmet(&j.body)).sum::<usize>(),
                t.elapsed().as_secs_f64()
            );
            let ms: Vec<M> = (0..n)
                .map(|i| {
                    let (x, y) = ((i % 6) as f64, (i / 6) as f64);
                    bx(
                        (x * 2.0, x * 2.0 + 1.0),
                        (y * 2.0, y * 2.0 + 1.0),
                        (0.0, 1.0),
                    )
                })
                .chain([bx((-1.0, 13.0), (-1.0, 11.0), (-1.0, 0.0))])
                .collect();
            let mem: Vec<_> = ms
                .iter()
                .map(|m| NaryMember::<f64> {
                    body: &m.body,
                    rank: 0,
                })
                .collect();
            let t = std::time::Instant::now();
            let run = topo::nary_boolean(Union, &mem, SweepStrategy::Realized, tol());
            println!(
                "cost grid {n}|{:?}|u={}|{:.2}s",
                matches!(run.end, NaryEnd::Built),
                run.judgements.iter().map(|j| unmet(&j.body)).sum::<usize>(),
                t.elapsed().as_secs_f64()
            );
        }
        // two combs of k rings each on one plane, joined below, and a cube.
        for k in [3usize, 6] {
            let comb = |s: f64, base: (f64, f64)| {
                let mut b = bx(
                    (-(k as f64) - 2.0, k as f64 + 2.0),
                    (-(k as f64) - 2.0, k as f64 + 2.0),
                    base,
                )
                .body;
                for i in 0..k {
                    let r = 1.0 + i as f64 + s;
                    let sq = |r: f64| [(-r, -r), (r, -r), (r, r), (-r, r)];
                    let t = poly(&[&sq(r), &sq(r - 0.2)], (0.0, 1.0));
                    let topo::BooleanResult::Body(x) = topo::union(&b, &t.body, tol()).unwrap()
                    else {
                        panic!()
                    };
                    b = x.body
                }
                b
            };
            let (a, b) = (comb(0.0, (-1.0, 0.0)), comb(0.5, (1.0, 2.0)));
            let c = cube();
            let _ = &c;
            let far = bx((30.0, 31.0), (0.0, 1.0), (0.0, 1.0));
            let mem = [&a, &b, &far.body].map(|body| NaryMember::<f64> { body, rank: 0 });
            let t = std::time::Instant::now();
            let run = topo::nary_boolean(Union, &mem, SweepStrategy::Realized, tol());
            println!(
                "cost combs {k}|{:?}|u={}|{:.2}s",
                matches!(run.end, NaryEnd::Built),
                run.judgements.iter().map(|j| unmet(&j.body)).sum::<usize>(),
                t.elapsed().as_secs_f64()
            );
        }
    }
}
fn main() {
    std::panic::set_hook(Box::new(|i| eprintln!("panic: {i}")));
    let w = std::env::args().nth(1).unwrap_or("all".into());
    std::thread::Builder::new()
        .stack_size(1 << 29)
        .spawn(move || run(&w))
        .unwrap()
        .join()
        .unwrap();
}
fn unmet(b: &topo::BooleanBody<f64>) -> usize {
    b.unmet.len()
}
fn dump(n: &str, b: &topo::BooleanBody<f64>) {
    let r: Vec<_> = b
        .coincidences
        .iter()
        .filter_map(|c| c.face_pair())
        .collect();
    println!(
        "{n}: unmet {:?} of them with a row {:?}",
        b.unmet.len(),
        b.unmet.iter().filter(|p| r.contains(p)).count()
    );
    let mut u = b.unmet.clone();
    u.sort();
    u.dedup();
    println!("{n}: distinct {}", u.len())
}
