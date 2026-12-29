//! Review fuzz: assemblies of solids that touch themselves and each other at a point.
#![allow(warnings, clippy::all, clippy::pedantic, clippy::restriction)]
use geom_core::{Band, Point3, Tol};
use topo::test_support::{FaceGeometry, describe_as_intersections, prism_ops};
use topo::{
    Assembled, AtRestBody, Body, BooleanOp, BooleanResult, Built, SweepStrategy, ValidationError,
};

type P = [f64; 3];
type Half = (P, f64);
fn dot(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn unit(a: P) -> P {
    let l = dot(a, a).sqrt();
    a.map(|x| x / l)
}

struct Rng(u64);
impl Rng {
    fn n(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0.wrapping_mul(0x2545F4914F6CDD1D) >> 33) % n
    }
    fn pick<T: Clone>(&mut self, of: &[T]) -> T {
        of[self.n(of.len() as u64) as usize].clone()
    }
}
/// Convex prism: section in (u, v) about `at`, along w over span.
#[derive(Clone, Debug)]
struct Bar {
    sec: Vec<(f64, f64)>,
    span: (f64, f64),
    u: P,
    v: P,
    w: P,
    at: P,
}
impl Bar {
    fn new(w: P, sec: Vec<(f64, f64)>, span: (f64, f64)) -> Self {
        let w = unit(w);
        let h = if w[1].abs() > 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let u = unit(cross(h, w));
        let v = cross(w, u);
        Bar {
            sec,
            span,
            u,
            v,
            w,
            at: [0.0; 3],
        }
    }
    fn pt(&self, a: f64, b: f64, h: f64) -> P {
        [0, 1, 2].map(|i| self.at[i] + a * self.u[i] + b * self.v[i] + h * self.w[i])
    }
    fn halves(&self) -> Vec<Half> {
        let w = self.w;
        let mut o = vec![
            (w, dot(w, self.at) + self.span.1),
            (w.map(|x| -x), -dot(w, self.at) - self.span.0),
        ];
        for k in 0..self.sec.len() {
            let (a, b) = self.sec[k];
            let (c, d) = self.sec[(k + 1) % self.sec.len()];
            let l = (c - a).hypot(d - b);
            let (x, y) = ((d - b) / l, (a - c) / l);
            let n = [0, 1, 2].map(|i| x * self.u[i] + y * self.v[i]);
            o.push((n, dot(n, self.at) + x * a + y * b));
        }
        o
    }
    fn body(&self, pose: &Pose, tol: Tol) -> Option<AtRestBody<f64>> {
        let mut b = Body::<f64>::new();
        prism_ops(
            &mut b,
            &self.sec,
            self.span,
            |a, c, h| pose.at(self.pt(a, c, h)),
            FaceGeometry::Certified,
            tol,
        );
        describe_as_intersections(&mut b, tol);
        topo::finish(Built::of(b), tol).ok()
    }
}
struct Pose {
    r: [P; 3],
    t: P,
    name: &'static str,
}
impl Pose {
    fn turn(name: &'static str, ax: P, th: f64, t: P) -> Self {
        let [x, y, z] = unit(ax);
        let (s, c) = th.sin_cos();
        let d = 1.0 - c;
        Pose {
            name,
            t,
            r: [
                [c + x * x * d, x * y * d - z * s, x * z * d + y * s],
                [y * x * d + z * s, c + y * y * d, y * z * d - x * s],
                [z * x * d - y * s, z * y * d + x * s, c + z * z * d],
            ],
        }
    }
    fn at(&self, p: P) -> Point3<f64> {
        let q = [0, 1, 2].map(|i| dot(self.r[i], p) + self.t[i]);
        Point3::new(q[0], q[1], q[2])
    }
}
fn solve4(mut m: [[f64; 5]; 4]) -> Option<[f64; 4]> {
    for c in 0..4 {
        let p = (c..4)
            .max_by(|&i, &j| m[i][c].abs().partial_cmp(&m[j][c].abs()).unwrap())
            .unwrap();
        if m[p][c].abs() < 1e-11 {
            return None;
        }
        m.swap(c, p);
        for r in 0..4 {
            if r != c {
                let f = m[r][c] / m[c][c];
                for k in c..5 {
                    m[r][k] -= f * m[c][k];
                }
            }
        }
    }
    Some([0, 1, 2, 3].map(|i| m[i][4] / m[i][i]))
}
/// max r with n.x + r <= d, by the dual simplex.
fn lp(hs: &[Half]) -> (P, f64) {
    let s = 1.0 / 3f64.sqrt();
    let mut all: Vec<Half> = [[s, s, s], [s, -s, -s], [-s, s, -s], [-s, -s, s]]
        .iter()
        .map(|&n| (n, 50.0))
        .collect();
    all.extend_from_slice(hs);
    let bad = ([0.0; 3], f64::NAN);
    let mut b = [0usize, 1, 2, 3];
    for it in 0..400 {
        let Some(x) = solve4(b.map(|i| {
            let (n, d) = all[i];
            [n[0], n[1], n[2], 1.0, d]
        })) else {
            return bad;
        };
        let q = [x[0], x[1], x[2]];
        let viol = |i: usize| dot(all[i].0, q) + x[3] - all[i].1;
        let k = if it < 60 {
            (0..all.len())
                .max_by(|&i, &j| viol(i).partial_cmp(&viol(j)).unwrap())
                .unwrap()
        } else {
            (0..all.len()).find(|&i| viol(i) > 2e-14).unwrap_or(0)
        };
        if viol(k) <= 2e-14 {
            return (q, x[3]);
        }
        let tr = |t: [f64; 4]| -> Option<[f64; 4]> {
            let rows = b.map(|i| [all[i].0[0], all[i].0[1], all[i].0[2], 1.0]);
            let mut m = [[0.0; 5]; 4];
            for r in 0..4 {
                for c in 0..4 {
                    m[r][c] = rows[c][r];
                }
                m[r][4] = t[r];
            }
            solve4(m)
        };
        let (Some(l), Some(mu)) = (
            tr([0.0, 0.0, 0.0, 1.0]),
            tr([all[k].0[0], all[k].0[1], all[k].0[2], 1.0]),
        ) else {
            return bad;
        };
        let mut best = (f64::INFINITY, 9usize);
        for i in 0..4 {
            if mu[i] > 1e-10 {
                let th = l[i].max(0.0) / mu[i];
                if th < best.0 - 1e-15 || (th < best.0 + 1e-15 && best.1 < 9 && b[i] < b[best.1]) {
                    best = (th, i);
                }
            }
        }
        if best.1 == 9 {
            return bad;
        }
        b[best.1] = k;
    }
    bad
}
#[derive(Clone, Debug)]
struct Shape {
    block: Bar,
    cuts: Vec<Bar>,
}
fn go(hs: &[Half], cuts: &[Vec<Half>], best: &mut f64) {
    let (x, r) = lp(hs);
    if r.is_nan() {
        *best = f64::NAN;
        return;
    }
    if best.is_nan() || r <= *best {
        return;
    }
    let hit = cuts
        .iter()
        .find(|c| !c.iter().any(|&(n, d)| dot(n, x) - r >= d - 5e-14));
    match hit {
        None => *best = r,
        Some(c) => {
            for &(n, d) in c {
                let mut h = hs.to_vec();
                h.push((n.map(|x| -x), -d));
                go(&h, cuts, best);
            }
        }
    }
}
/// Largest ball in both, by branch and bound over the cuts' faces.
fn depth(a: &Shape, b: &Shape) -> f64 {
    let hs = [a.block.halves(), b.block.halves()].concat();
    let cuts: Vec<Vec<Half>> = a.cuts.iter().chain(&b.cuts).map(Bar::halves).collect();
    let mut best = -1.0;
    go(&hs, &cuts, &mut best);
    best
}
fn wedge(rng: &mut Rng, r: f64, thin: bool) -> Bar {
    let ways: [P; 10] = [
        [1., 0., 0.],
        [0., 0., 1.],
        [1., 0., 0.],
        [0., 0., 1.],
        [1., 0., 1.],
        [1., 0., -1.],
        [1., 1., 0.],
        [0., 1., 0.],
        [0., 1., 1.],
        [1., 0.5, 0.3],
    ];
    let w = rng.pick(&ways);
    let from = 15.0 * rng.n(24) as f64;
    let wide = if thin {
        15.0 * (1 + rng.n(4)) as f64
    } else {
        15.0 * (1 + rng.n(9)) as f64
    };
    let ray = |deg: f64| {
        let (s, c) = deg.to_radians().sin_cos();
        (r * c, r * s)
    };
    let span = rng.pick(&[
        (-6.0, 6.0),
        (-6.0, 6.0),
        (0.0, 6.0),
        (-0.9, 0.9),
        (0.0, 0.9),
        (-6.0, 0.0),
    ]);
    Bar::new(w, vec![(0.0, 0.0), ray(from), ray(from + wide)], span)
}
fn off(rng: &mut Rng, eps: f64) -> P {
    let k = rng.pick(&[0.5, 0.9, 1.1, 2.0, 5.0, 9.0, 12.0, 25.0, 100.0]) * eps;
    let d: P = rng.pick(&[
        [0., 1., 0.],
        [0., -1., 0.],
        [1., 0., 0.],
        [-1., 0., 0.],
        [0., 0., 1.],
        [0.6, 0.8, 0.],
        [0., -0.6, 0.8],
    ]);
    d.map(|x| x * k)
}
fn shape(rng: &mut Rng, s: f64, cuts: u64, eps: f64) -> Shape {
    let sec = match rng.n(4) {
        0 | 1 => vec![(-s, -s), (s, -s), (s, 0.9 * s), (-s, 0.9 * s)],
        2 => vec![(-s, -s), (s, -s), (s, 0.0), (-s, 0.0)],
        _ => vec![(-s, -s), (0.0, -s), (0.0, 0.0), (-s, 0.0)],
    };
    let block = Bar::new([0.0, 0.0, 1.0], sec, (-s, s));
    let mut out = vec![];
    for _ in 0..cuts {
        let r = rng.pick(&[0.5 * s, 8.0, 8.0]);
        let mut c = wedge(rng, r, false);
        if rng.n(6) == 0 {
            c.at = off(rng, eps);
        }
        out.push(c);
    }
    Shape { block, cuts: out }
}
fn build(s: &Shape, pose: &Pose, tol: Tol) -> Option<AtRestBody<f64>> {
    let mut b = s.block.body(pose, tol)?;
    for c in &s.cuts {
        let c = c.body(pose, tol)?;
        b = match topo::boolean_op_with(BooleanOp::Subtract, &b, &c, SweepStrategy::Realized, tol) {
            Ok(BooleanResult::Body(o)) => o.body,
            _ => return None,
        };
    }
    Some(b)
}
fn together(of: &[&AtRestBody<f64>], tol: Tol) -> Option<Vec<ValidationError>> {
    let mut both = Assembled::<f64>::new();
    for b in of {
        both.graft_finished(b, None, tol).ok()?;
    }
    Some(topo::finish_assembled(both, tol).ok()?.findings)
}
fn kinds(f: &[ValidationError]) -> String {
    let mut k: Vec<String> = f
        .iter()
        .map(|e| {
            let s = format!("{e:?}");
            let n = s.split([' ', '{', '(']).next().unwrap().to_string();
            if n == "TouchInterference" {
                format!(
                    "TI e{} v{} f{}",
                    s.matches("Edge(").count(),
                    s.matches("Vertex(").count(),
                    s.matches("Face(").count()
                )
            } else {
                n
            }
        })
        .collect();
    k.sort();
    k.dedup();
    k.join("+")
}
/// Seeds are fixed so that one run is compared with another tree's, pair by pair.
fn run(seed: u64, secs: u64) {
    let start = std::time::Instant::now();
    std::panic::set_hook(Box::new(|_| {}));
    let tol = Tol::witness();
    let eps = tol.eps();
    let zero = Band::linear(tol).unwrap().zero();
    let poses = [
        Pose::turn("rest", [0., 0., 1.], 0.0, [0.; 3]),
        Pose::turn("turned", [0.3, -0.7, 0.5], 1.1, [0.4, -0.2, 0.7]),
        Pose::turn("far", [0.9, 0.2, -0.4], 2.3, [97.0, -61.0, 43.0]),
    ];
    let mut rng = Rng(seed.wrapping_mul(0x9e3779b97f4a7c15) | 1);
    for _ in 0..8 {
        rng.n(2);
    }
    let (mut tried, mut sampled, mut nobuild, mut bad, mut nan, mut shown) = (0, 0u64, 0, 0, 0, 0);
    let mut why = std::collections::BTreeMap::<String, u32>::new();
    let mut a: Option<Shape> = None;
    while start.elapsed().as_secs() < secs && tried < 40000 {
        sampled += 1;
        // A block touching itself, kept for a run of tools, so that it is built once in ten.
        if a.is_none() || sampled % 3000 == 0 {
            let c = 2 + rng.n(2);
            a = Some(shape(&mut rng, 2.0, c, eps));
        }
        let sa = a.clone().unwrap();
        let mut sb = if rng.n(3) == 0 {
            let c = 1 + rng.n(2);
            shape(&mut rng, 1.0, c, eps)
        } else {
            let thin = rng.n(3) > 0;
            let mut w = wedge(&mut rng, 0.8, thin);
            w.span.1 = w.span.1.min(1.1);
            w.span.0 = w.span.0.max(-1.1);
            let c = if rng.n(3) == 0 { 1 } else { 0 };
            let cuts = (0..c).map(|_| wedge(&mut rng, 8.0, false)).collect();
            Shape { block: w, cuts }
        };
        let d0 = depth(&sa, &sb);
        if d0.is_nan() {
            nan += 1;
            continue;
        }
        if d0 > 30.0 * eps && rng.n(300) != 0 {
            continue;
        }
        let mut trio = vec![sa, sb];
        let mode = rng.n(4);
        if mode == 0 {
            let o = off(&mut rng, eps);
            let s = &mut trio[1];
            s.block.at = o;
            for c in &mut s.cuts {
                c.at = [0, 1, 2].map(|i| c.at[i] + o[i]);
            }
        }
        if mode == 1 && rng.n(2) == 0 {
            for _ in 0..200 {
                let mut w = wedge(&mut rng, 0.6, true);
                w.span.1 = w.span.1.min(0.7);
                w.span.0 = w.span.0.max(-0.7);
                let s = Shape {
                    block: w,
                    cuts: vec![],
                };
                if depth(&trio[0], &s) <= 1e-12 && depth(&trio[1], &s) <= 1e-12 {
                    trio.push(s);
                    break;
                }
            }
        }
        let mut deep: f64 = -1.0;
        for i in 0..trio.len() {
            for j in i + 1..trio.len() {
                let d = depth(&trio[i], &trio[j]);
                if d.is_nan() {
                    deep = d
                } else if !deep.is_nan() {
                    deep = deep.max(d);
                }
            }
        }
        if deep.is_nan() {
            nan += 1;
            continue;
        }
        let pose = &poses[rng.n(3) as usize];
        let bodies: Option<Vec<_>> = trio
            .iter()
            .map(|s| {
                std::panic::catch_unwind(|| build(s, pose, tol))
                    .ok()
                    .flatten()
            })
            .collect();
        let Some(bodies) = bodies else {
            nobuild += 1;
            if trio.len() > 0 && build(&trio[0], pose, tol).is_none() {
                a = None;
            }
            continue;
        };
        tried += 1;
        let mut refs: Vec<_> = bodies.iter().collect();
        for o in 0..2 {
            let f = std::panic::catch_unwind(|| together(&refs, tol))
                .ok()
                .flatten();
            refs.reverse();
            let tag = if deep <= 1e-13 {
                "sound"
            } else if deep <= zero {
                "band"
            } else if deep < 30.0 * eps {
                "eps"
            } else {
                "deep"
            };
            let Some(f) = f else {
                *why.entry(format!("{tag}: ERR")).or_default() += 1;
                continue;
            };
            *why.entry(format!(
                "{tag} {}: {}",
                trio.len(),
                if f.is_empty() {
                    "CLEAN".into()
                } else {
                    kinds(&f)
                }
            ))
            .or_default() += 1;
            if f.is_empty() {
                println!("CLEAN {seed} {sampled} {o} {tag} {:.3}", deep / eps);
                if deep > zero {
                    bad += 1;
                    println!(
                        "BAD seed {seed} sample {sampled} order {o} pose {} depth/eps {:.3}\n  {trio:?}",
                        pose.name,
                        deep / eps
                    );
                }
            } else if deep <= 1e-13 && shown < 6 && kinds(&f).starts_with("TI") {
                shown += 1;
                println!("SOUNDTI {seed} {sampled} {o} {}\n {trio:?}", kinds(&f));
            }
        }
    }
    println!(
        "TOTAL seed {seed} eps {eps:e} pairs {tried} of {sampled} nobuild {nobuild} nan {nan} BAD {bad}"
    );
    let mut w: Vec<_> = why.into_iter().collect();
    w.sort_by_key(|x| std::cmp::Reverse(x.1));
    for (k, c) in w.iter().take(40) {
        println!("  {c:5} {k}");
    }
    panic!("report");
}
/// The measure against depths known in closed form.
#[test]
fn review_oracle() {
    let cube = |s: f64, at: P| {
        let mut b = Bar::new(
            [0., 0., 1.],
            vec![(-s, -s), (s, -s), (s, s), (-s, s)],
            (-s, s),
        );
        b.at = at;
        Shape {
            block: b,
            cuts: vec![],
        }
    };
    assert!((depth(&cube(1.0, [0.; 3]), &cube(1.0, [1.5, 0., 0.])) - 0.25).abs() < 1e-12);
    assert!(depth(&cube(1.0, [0.; 3]), &cube(1.0, [2.0, 0., 0.])).abs() < 1e-12);
    let mut holed = cube(2.0, [0.; 3]);
    holed.cuts = vec![cube(1.0, [0.; 3]).block];
    assert!(depth(&holed, &cube(1.0, [0.; 3])).abs() < 1e-12);
    assert!((depth(&holed, &cube(1.0, [1e-9, 0., 0.])) - 0.5e-9).abs() < 1e-13);
}
#[test]
fn review_fuzz_1() {
    run(1, 900)
}
#[test]
fn review_fuzz_2() {
    run(2, 900)
}
#[test]
fn review_fuzz_3() {
    run(3, 900)
}
#[test]
fn review_fuzz_4() {
    run(4, 900)
}
