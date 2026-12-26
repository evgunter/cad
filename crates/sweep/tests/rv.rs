//! A review's battery: pieces that meet a block's rim by corners and arcs, volume and
//! surface area against a plane oracle apart from the kernel.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, sketch_at};
use topo::{
    Assembled, AtRestBody, Body, BooleanError, BooleanOp, BooleanResult, Built, SweepStrategy,
};

struct R(u64);
impl R {
    fn f(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let x = (self.0 ^ (self.0 >> 31)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
    fn n(&mut self, n: usize) -> usize {
        ((self.f() * n as f64) as usize).min(n - 1)
    }
    fn of<T: Copy>(&mut self, v: &[T]) -> T {
        v[self.n(v.len())]
    }
}
type P = (f64, f64);
type Outline = Vec<(f64, f64, f64)>;
#[derive(Clone, Debug)]
struct Piece {
    name: &'static str,
    plan: Outline,
    z: P,
    less: Vec<Outline>,
}

/// A side of an outline: from, to, bulge.
#[derive(Clone, Copy)]
struct Side {
    a: P,
    b: P,
    bulge: f64,
}
impl Side {
    fn circle(&self) -> Option<(P, f64, f64, f64)> {
        if self.bulge == 0.0 {
            return None;
        }
        let (dx, dy) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
        let turn = 4.0 * self.bulge.atan();
        let k = (1.0 - self.bulge * self.bulge) / (4.0 * self.bulge);
        let c = (
            0.5 * (self.a.0 + self.b.0) - k * dy,
            0.5 * (self.a.1 + self.b.1) + k * dx,
        );
        let r = (self.a.0 - c.0).hypot(self.a.1 - c.1);
        Some((c, r, (self.a.1 - c.1).atan2(self.a.0 - c.0), turn))
    }
    fn at(&self, t: f64) -> P {
        match self.circle() {
            None => (
                self.a.0 + t * (self.b.0 - self.a.0),
                self.a.1 + t * (self.b.1 - self.a.1),
            ),
            Some((c, r, from, turn)) => {
                let g = from + t * turn;
                (c.0 + r * g.cos(), c.1 + r * g.sin())
            }
        }
    }
    /// Unit normal to the left.
    fn left(&self, t: f64) -> P {
        match self.circle() {
            None => {
                let (x, y) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
                let l = x.hypot(y);
                (-y / l, x / l)
            }
            Some((_, _, from, turn)) => {
                let g = from + t * turn;
                let s = -turn.signum();
                (s * g.cos(), s * g.sin())
            }
        }
    }
    fn near(&self, p: P) -> f64 {
        match self.circle() {
            None => {
                let (x, y) = (self.b.0 - self.a.0, self.b.1 - self.a.1);
                let t = (((p.0 - self.a.0) * x + (p.1 - self.a.1) * y) / (x * x + y * y))
                    .clamp(0.0, 1.0);
                (p.0 - self.a.0 - t * x).hypot(p.1 - self.a.1 - t * y)
            }
            Some((c, r, from, turn)) => {
                let g = (p.1 - c.1).atan2(p.0 - c.0);
                let t = if turn > 0.0 {
                    (g - from).rem_euclid(core::f64::consts::TAU) / turn
                } else {
                    (from - g).rem_euclid(core::f64::consts::TAU) / -turn
                };
                if t <= 1.0 {
                    ((p.0 - c.0).hypot(p.1 - c.1) - r).abs()
                } else {
                    (p.0 - self.a.0)
                        .hypot(p.1 - self.a.1)
                        .min((p.0 - self.b.0).hypot(p.1 - self.b.1))
                }
            }
        }
    }
}
fn sides(o: &Outline) -> Vec<Side> {
    (0..o.len())
        .map(|i| {
            let (a, b) = (o[i], o[(i + 1) % o.len()]);
            Side {
                a: (a.0, a.1),
                b: (b.0, b.1),
                bulge: a.2,
            }
        })
        .collect()
}
/// Even-odd, by a ray to the right: chords, and each arc's segment switched.
fn holds(s: &[Side], p: P) -> bool {
    let mut on = false;
    for e in s {
        if (e.a.1 > p.1) != (e.b.1 > p.1)
            && p.0 < e.a.0 + (p.1 - e.a.1) * (e.b.0 - e.a.0) / (e.b.1 - e.a.1)
        {
            on = !on;
        }
        if let Some((c, r, _, turn)) = e.circle() {
            let left = (e.b.0 - e.a.0) * (p.1 - e.a.1) - (e.b.1 - e.a.1) * (p.0 - e.a.0) > 0.0;
            if (p.0 - c.0).hypot(p.1 - c.1) < r && left == (turn < 0.0) {
                on = !on;
            }
        }
    }
    on
}
static FINE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(200);
struct Region {
    on: Vec<Side>,
    less: Vec<Vec<Side>>,
}
fn has(of: &[&Region], p: P) -> bool {
    of.iter()
        .any(|g| holds(&g.on, p) && !g.less.iter().any(|l| holds(l, p)))
}
/// The area and the length of boundary of the union of `of`.
fn measure(of: &[&Region]) -> P {
    let all: Vec<Side> = of
        .iter()
        .flat_map(|g| g.on.iter().chain(g.less.iter().flatten()))
        .copied()
        .collect();
    let d = 1e-11;
    let (mut area, mut length) = (0.0, 0.0);
    for (i, e) in all.iter().enumerate() {
        let state = |t: f64| -> i32 {
            let (p, n) = (e.at(t), e.left(t));
            if all[..i].iter().any(|o| o.near(p) < 1e-13) {
                return 0;
            }
            let (l, r) = (
                has(of, (p.0 + d * n.0, p.1 + d * n.1)),
                has(of, (p.0 - d * n.0, p.1 - d * n.1)),
            );
            i32::from(l) - i32::from(r)
        };
        let whole = e
            .circle()
            .map_or((e.b.0 - e.a.0).hypot(e.b.1 - e.a.1), |c| c.1 * c.3.abs());
        let mut add = |t0: f64, t1: f64, s: i32| {
            if s == 0 || t1 <= t0 {
                return;
            }
            length += whole * (t1 - t0);
            let (p, q) = (e.at(t0), e.at(t1));
            let mut a = 0.5 * (p.0 * q.1 - p.1 * q.0);
            if let Some((_, r, _, turn)) = e.circle() {
                let g = turn * (t1 - t0);
                a += 0.5 * r * r * (g - g.sin());
            }
            area += f64::from(s) * a;
        };
        // Close to each end too, where a shallow corner hides a short run.
        let m = FINE.load(std::sync::atomic::Ordering::Relaxed);
        let n = m + 48;
        let at = |k: usize| {
            let near = |j: usize| 0.6_f64.powi(j as i32) / m as f64 * 0.5;
            if k < 24 {
                near(24 - k)
            } else if k >= n - 24 {
                1.0 - near(k + 25 - n)
            } else {
                ((k - 24) as f64 + 0.5) / m as f64
            }
        };
        let (mut from, mut was) = (0.0, state(at(0)));
        for k in 1..n {
            let now = state(at(k));
            if now != was {
                let (mut lo, mut hi) = (at(k - 1), at(k));
                for _ in 0..45 {
                    let m = 0.5 * (lo + hi);
                    if state(m) == was {
                        lo = m;
                    } else {
                        hi = m;
                    }
                }
                add(from, lo, was);
                from = lo;
                was = now;
            }
        }
        add(from, 1.0, was);
    }
    (area, length)
}
fn owed(of: &[Piece]) -> P {
    let region = |p: &Piece| Region {
        on: sides(&p.plan),
        less: p.less.iter().map(sides).collect(),
    };
    let regions: Vec<_> = of.iter().map(region).collect();
    let mut zs: Vec<f64> = of.iter().flat_map(|p| [p.z.0, p.z.1]).collect();
    zs.sort_by(f64::total_cmp);
    zs.dedup();
    let at = |z: f64| -> Vec<usize> {
        (0..of.len())
            .filter(|&i| of[i].z.0 < z && z < of[i].z.1)
            .collect()
    };
    let pick = |v: &[usize]| v.iter().map(|&i| &regions[i]).collect::<Vec<_>>();
    let (mut volume, mut surface) = (0.0, 0.0);
    let mut below: Vec<usize> = Vec::new();
    for k in 0..zs.len() {
        let here = if k + 1 < zs.len() {
            at(0.5 * (zs[k] + zs[k + 1]))
        } else {
            Vec::new()
        };
        let m = measure(&pick(&here));
        if k + 1 < zs.len() {
            let h = zs[k + 1] - zs[k];
            volume += m.0 * h;
            surface += m.1 * h;
        }
        let mut both = below.clone();
        both.extend(here.iter().filter(|i| !below.contains(i)));
        surface += 2.0 * measure(&pick(&both)).0 - measure(&pick(&below)).0 - m.0;
        below = here;
    }
    (volume, surface)
}
fn tol() -> Tol {
    Tol::witness()
}
fn prism(o: &Outline, z: P) -> Body<f64> {
    let corners = o.iter().map(|&(x, y, b)| (Point2::new(x, y), b)).collect();
    extruded(sketch_at(z.0), vec![bulge_loop(corners)], z.1 - z.0, tol())
}
fn finished(b: Body<f64>) -> Result<AtRestBody<f64>, String> {
    topo::finish(Built::of(b), tol()).map_err(|e| format!("fixture {e:?}"))
}
fn op(op: BooleanOp, a: &AtRestBody<f64>, b: &AtRestBody<f64>) -> Result<AtRestBody<f64>, String> {
    match topo::boolean_op_with(op, a, b, SweepStrategy::Realized, tol()) {
        Ok(BooleanResult::Body(out)) => Ok(out.body),
        Ok(BooleanResult::Empty) => Err("empty".into()),
        Err(BooleanError::TouchesItself { record, .. }) => {
            Err(format!("TouchesItself record {}", record.is_some()))
        }
        Err(e) => Err(format!("{e:?}").chars().take(100).collect()),
    }
}
fn member(p: &Piece) -> Result<AtRestBody<f64>, String> {
    let mut at = finished(prism(&p.plan, p.z))?;
    for l in &p.less {
        at = op(
            BooleanOp::Subtract,
            &at,
            &finished(prism(l, (p.z.0 - 0.3, p.z.1 + 0.3)))?,
        )
        .map_err(|e| format!("fixture cut {e}"))?;
    }
    Ok(at)
}
fn read(b: &AtRestBody<f64>) -> Result<P, String> {
    let m = topo::mass_properties(b, tol(), topo::test_support::pinned_resolution(tol()))
        .map_err(|e| format!("mass {e:?}"))?
        .enclosure;
    Ok((m.volume, m.surface_area))
}

fn polar(deg: f64, r: f64) -> P {
    let (s, c) = deg.to_radians().sin_cos();
    (r * c, r * s)
}
/// A wedge with its tip at the origin from `lo` to `hi` degrees, its two sides bent.
fn wedge(r: &mut R, lo: f64, hi: f64, far: f64, round: bool) -> Outline {
    let (a, b) = (polar(lo, far), polar(hi, far));
    let bend = |r: &mut R| {
        if round {
            r.of(&[0.0, 0.0, 0.15, -0.15, 0.3, -0.3])
        } else {
            0.0
        }
    };
    vec![
        (0.0, 0.0, bend(r)),
        (a.0, a.1, if round { r.of(&[0.0, 0.2]) } else { 0.0 }),
        (b.0, b.1, bend(r)),
    ]
}
fn turned(o: &Outline, deg: f64, to: P) -> Outline {
    let (s, c) = deg.to_radians().sin_cos();
    o.iter()
        .map(|&(x, y, b)| (c * x - s * y + to.0, s * x + c * y + to.1, b))
        .collect()
}

/// block (with cuts), posts, slab, hangers, bar.
fn scene(r: &mut R, round: bool) -> Vec<Piece> {
    let mut block = Piece {
        name: "block",
        plan: vec![
            (-1.6, -2.0, 0.0),
            (1.4, -2.0, 0.0),
            (1.4, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (-1.6, 0.0, 0.0),
        ],
        z: (0.0, 1.0),
        less: vec![],
    };
    if r.n(2) == 0 {
        block.plan.remove(3);
    }
    // Some of the time the rim bends in or out at the origin, or round.
    if round && r.n(3) == 0 && block.plan.len() == 5 {
        block.plan[2].2 = r.of(&[0.2, -0.2]);
        if r.n(2) == 0 {
            block.plan[3].2 = r.of(&[0.2, -0.2]);
        }
    }
    let mut out = Vec::new();
    let mut lo = 185.0 + 40.0 * r.f();
    let mut posts = 0;
    while lo < 330.0 && posts < 3 {
        let hi = (lo + 15.0 + 60.0 * r.f()).min(355.0);
        let far = 0.3 + 0.3 * r.f();
        let plan = wedge(r, lo, hi, far, round);
        if r.n(6) == 0 && block.less.is_empty() {
            block.less.push(plan);
        } else {
            out.push(Piece {
                name: "post",
                plan,
                z: (1.0, 1.4),
                less: vec![],
            });
        }
        posts += 1;
        if r.n(3) == 0 {
            break;
        }
        lo = hi + 10.0 + 50.0 * r.f();
    }
    let slab = match r.n(8) {
        0 => vec![
            (-1.2, 0.0, 0.0),
            (0.0, 0.0, 0.0),
            (0.0, 0.8, 0.0),
            (-1.2, 0.8, 0.0),
        ],
        1 => vec![
            (-1.2, 0.0, 0.0),
            (0.7, 0.0, 0.0),
            (0.7, 0.8, 0.0),
            (-1.2, 0.8, 0.0),
        ],
        2 => vec![
            (-1.2, -0.5, 0.0),
            (-0.7, -0.5, 0.0),
            (-0.7, 0.0, 0.0),
            (0.7, 0.0, 0.0),
            (0.7, 0.8, 0.0),
            (-1.2, 0.8, 0.0),
        ],
        3 if round => {
            let d = r.of(&[0.4, 0.7]);
            vec![(0.0, 0.0, 1.0), (0.0, 2.0 * d, 1.0)]
        }
        4 if round => {
            let d = r.of(&[0.4, 0.7]);
            let g = r.of(&[180.0, 270.0, 200.0]);
            turned(&vec![(0.0, 0.0, 1.0), (0.0, 2.0 * d, 1.0)], g, (0.0, 0.0))
        }
        5 => {
            let lo = 180.0 * r.f();
            let hi = (lo + 20.0 + 130.0 * r.f()).min(200.0);
            wedge(r, lo, hi, 0.9, round)
        }
        6 => {
            let lo = r.of(&[0.0, 90.0, 180.0]);
            let w = r.of(&[30.0, 60.0, 90.0]);
            wedge(r, lo, lo + w, 0.9, round)
        }
        _ => {
            let lo = 360.0 * r.f();
            let w = 10.0 + 140.0 * r.f();
            wedge(r, lo, lo + w, 0.9, round)
        }
    };
    let heart = {
        let (mut x, mut y) = (0.0, 0.0);
        for s in &slab {
            x += s.0;
            y += s.1;
        }
        (x / slab.len() as f64, y / slab.len() as f64)
    };
    out.push(Piece {
        name: "slab",
        plan: slab,
        z: (1.0, 1.2),
        less: vec![],
    });
    if r.n(4) == 0 {
        let lo = 5.0 + 80.0 * r.f();
        let hi = lo + 15.0 + 60.0 * r.f();
        out.push(Piece {
            name: "hanger",
            plan: wedge(r, lo, hi, 0.3, round),
            z: (0.7, 1.0),
            less: vec![],
        });
    }
    // A bar from the block's middle through the slab's.
    let from = (r.of(&[-1.31, 0.93]), -1.23);
    let (dx, dy) = (heart.0 - from.0, heart.1 - from.1);
    let l = dx.hypot(dy);
    let (ux, uy) = (dx / l, dy / l);
    let w = 0.083;
    let to = (heart.0 + 0.071 * ux, heart.1 + 0.071 * uy);
    let bar = vec![
        (from.0 + w * uy, from.1 - w * ux, 0.0),
        (to.0 + w * uy, to.1 - w * ux, 0.0),
        (to.0 - w * uy, to.1 + w * ux, 0.0),
        (from.0 - w * uy, from.1 + w * ux, 0.0),
    ];
    out.push(Piece {
        name: "bar",
        plan: bar,
        z: (0.47, 1.63),
        less: vec![],
    });
    out.insert(0, block);
    out
}
fn shuffle(r: &mut R, n: usize) -> Vec<usize> {
    let mut v: Vec<_> = (0..n).collect();
    for i in (1..n).rev() {
        v.swap(i, r.n(i + 1));
    }
    v
}
/// The area two pieces share in plan.
fn seat(a: &Piece, b: &Piece) -> f64 {
    let g = |p: &Piece| Region {
        on: sides(&p.plan),
        less: p.less.iter().map(sides).collect(),
    };
    let (x, y) = (g(a), g(b));
    measure(&[&x]).0 + measure(&[&y]).0 - measure(&[&x, &y]).0
}

#[test]
fn rv_pinches() {
    let env = |k: &str, d: usize| std::env::var(k).map_or(d, |s| s.parse().unwrap());
    let (seed, n, orders, round) = (
        env("RV_SEED", 1),
        env("RV_N", 20),
        env("RV_ORDERS", 4),
        env("RV_ROUND", 0) == 1,
    );
    let only = std::env::var("RV_ONLY")
        .ok()
        .map(|s| s.parse::<usize>().unwrap());
    let mut r = R(seed as u64 * 7907 + 13);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let begun = std::time::Instant::now();
    for k in 0..n {
        let of = scene(&mut r, round);
        let runs: Vec<Vec<usize>> = (0..orders).map(|_| shuffle(&mut r, of.len())).collect();
        if only.is_some_and(|o| o != k) {
            continue;
        }
        if begun.elapsed().as_secs() > env("RV_SECS", 100_000) as u64 {
            println!("STOPPED at {k}");
            break;
        }
        let mut what = owed(&of);
        let mut fine = false;
        let names: Vec<_> = of.iter().map(|p| p.name).collect();
        let slab = names.iter().position(|&n| n == "slab").unwrap();
        let rest = of
            .iter()
            .enumerate()
            .filter(|&(i, p)| i != slab && p.name == "block")
            .map(|(_, p)| seat(p, &of[slab]))
            .sum::<f64>();
        let hit = of
            .iter()
            .filter(|p| p.name == "post")
            .map(|p| seat(p, &of[slab]))
            .sum::<f64>();
        let mut say = |mode: &str, order: &Vec<usize>, got: Result<AtRestBody<f64>, String>| {
            let got = got.and_then(|b| read(&b));
            if !fine
                && got
                    .as_ref()
                    .is_ok_and(|m| (m.0 - what.0).abs() > 2e-5 || (m.1 - what.1).abs() > 1e-4)
            {
                FINE.store(20_000, std::sync::atomic::Ordering::Relaxed);
                what = owed(&of);
                FINE.store(200, std::sync::atomic::Ordering::Relaxed);
                fine = true;
            }
            let word = match got {
                Ok(m) if (m.0 - what.0).abs() > 2e-5 => format!("VOLUME {} of {}", m.0, what.0),
                Ok(m) if (m.1 - what.1).abs() > 1e-4 => {
                    format!("CRACK area {} of {} (seat {rest:.4})", m.1, what.1)
                }
                Ok(_) => "right".into(),
                Err(e) => format!("refused {e}"),
            };
            let kind = word.split(['{', '(']).next().unwrap().trim().to_owned();
            let kind = if kind.starts_with("VOLUME") {
                "VOLUME".into()
            } else if kind.starts_with("CRACK") {
                "CRACK".into()
            } else {
                kind
            };
            *tally
                .entry(format!(
                    "{mode} {} {kind}",
                    if rest > 1e-6 { "seat" } else { "bare" }
                ))
                .or_default() += 1;
            if word != "right" {
                println!("BAT {seed}/{k} {mode} {names:?} {order:?} seat {rest:.5}: {word}");
            }
            if kind == "VOLUME" || kind == "CRACK" {
                println!("SCENE {seed}/{k} {of:?}");
            }
        };
        let members: Vec<Result<AtRestBody<f64>, String>> = of
            .iter()
            .map(|p| std::panic::catch_unwind(|| member(p)).unwrap_or(Err("no outline".into())))
            .collect();
        if let Some(bad) = members.iter().find_map(|m| m.as_ref().err()) {
            println!("SKIP {k} {bad}");
            *tally.entry("skip".into()).or_default() += 1;
            continue;
        }
        let members: Vec<_> = members.into_iter().map(Result::unwrap).collect();
        for order in &runs {
            let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                order[1..]
                    .iter()
                    .try_fold(members[order[0]].clone(), |at, &i| {
                        op(BooleanOp::Union, &at, &members[i])
                    })
            }))
            .unwrap_or(Err("PANIC".into()));
            say("union", order, got);
        }
        // The slab set beside the block and its posts, whatever the census says, then joined.
        if hit < 1e-6 && names.last() == Some(&"bar") {
            let got =
                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| -> Result<_, String> {
                    let mut base = members[0].clone();
                    for i in 1..of.len() {
                        if names[i] == "post" {
                            base = op(BooleanOp::Union, &base, &members[i])
                                .map_err(|e| format!("base {e}"))?;
                        }
                    }
                    let mut up = members[slab].clone();
                    for i in 1..of.len() {
                        if names[i] == "hanger" {
                            up = op(BooleanOp::Union, &up, &members[i])
                                .map_err(|e| format!("up {e}"))?;
                        }
                    }
                    let mut two = base.into_body();
                    topo::graft_disjoint_all_keyed(&mut two, &up.into_body())
                        .map_err(|e| format!("graft {e:?}"))?;
                    let two = topo::finish_assembled(Assembled::of_solids(two), tol())
                        .map_err(|e| {
                            format!(
                                "assemble {}",
                                format!("{e:?}").chars().take(60).collect::<String>()
                            )
                        })?
                        .body;
                    op(BooleanOp::Union, &two, members.last().unwrap())
                }))
                .unwrap_or(Err("PANIC".into()));
            say("assembled", &vec![], got);
        }
    }
    println!(
        "TALLY {seed} round {round}: {tally:#?} in {:?}",
        begun.elapsed()
    );
}

/// A face with two arcs that touch each other inside both, by the ops alone, and a
/// foot with a corner at that point: what the census says, turned to either side.
#[test]
fn rv_two_edges_of_one_face_that_kiss() {
    let u = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| op(BooleanOp::Union, a, b);
    let disc = |x: f64, z: P| finished(prism(&vec![(x, -0.5, 1.0), (x, 0.5, 1.0)], z)).unwrap();
    let plate = |x0: f64, y0: f64, x1: f64, y1: f64, z: P| {
        finished(prism(
            &vec![(x0, y0, 0.0), (x1, y0, 0.0), (x1, y1, 0.0), (x0, y1, 0.0)],
            z,
        ))
        .unwrap()
    };
    let z = (0.0, 1.0);
    let discs = || {
        u(
            &u(&disc(-0.5, z), &plate(-0.62, -0.47, 0.62, -0.31, z))?,
            &disc(0.5, z),
        )
    };
    let discs2 = || {
        u(
            &u(&disc(-0.5, z), &disc(0.5, z))?,
            &plate(-0.62, -0.47, 0.62, -0.31, z),
        )
    };
    let holes = || {
        let b = plate(-2.0, -1.5, 2.0, 1.5, z);
        let b = op(BooleanOp::Subtract, &b, &disc(-0.5, (-0.5, 1.5)))?;
        op(BooleanOp::Subtract, &b, &disc(0.5, (-0.5, 1.5)))
    };
    for (what, base) in [
        ("discs", discs()),
        ("discs, bar last", discs2()),
        ("holes", holes()),
    ] {
        let base = match base {
            Ok(b) => b,
            Err(e) => {
                println!("KISS {what}: not built: {e}");
                continue;
            }
        };
        let at_p = base
            .vertex_points()
            .filter(|(_, p)| p.x.hypot(p.y) < 1e-6)
            .count();
        println!(
            "KISS {what}: built, {} faces, {} solids, {at_p} vertices at the point, records {:?}",
            base.faces().count(),
            base.solids().count(),
            base.records().rows().len()
        );
        let said = topo::validate_pseudomanifold(&base, base.records(), tol());
        println!(
            "KISS {what}: at rest: {}",
            format!("{said:?}").chars().take(400).collect::<String>()
        );
        for (toward, tilt) in [("left", 180.0), ("right", 0.0), ("up", 90.0)] {
            let foot = vec![
                (0.0, 0.0, 0.0),
                {
                    let p = polar(tilt - 20.0, 0.4);
                    (p.0, p.1, 0.0)
                },
                {
                    let p = polar(tilt + 20.0, 0.4);
                    (p.0, p.1, 0.0)
                },
            ];
            let foot = prism(&foot, (1.0, 1.4));
            let mut two = base.clone().into_body();
            topo::graft_disjoint_all_keyed(&mut two, &foot).unwrap();
            match topo::finish_assembled(Assembled::of_solids(two), tol()) {
                Ok(c) => {
                    let b = c.body;
                    let mut kinds = std::collections::BTreeMap::<String, usize>::new();
                    for f in topo::validate_pseudomanifold(&b, b.records(), tol())
                        .err()
                        .unwrap_or_default()
                    {
                        *kinds
                            .entry(format!("{f:?}").chars().take(75).collect())
                            .or_default() += 1;
                    }
                    println!(
                        "KISS {what} foot {toward}: records {} findings {kinds:#?}",
                        b.records().rows().len()
                    );
                }
                Err(e) => println!(
                    "KISS {what} foot {toward}: refused {}",
                    format!("{e:?}").chars().take(200).collect::<String>()
                ),
            }
            println!(
                "KISS {what} foot {toward} union: {:?}",
                u(&base, &finished(foot).unwrap()).and_then(|b| read(&b))
            );
        }
    }
}

/// The oracle against the kernel on one piece and on two pieces at a time.
#[test]
fn rv_oracle_alone() {
    let piece = |plan: Outline, z| Piece {
        name: "one",
        plan,
        z,
        less: vec![],
    };
    let block = |b: f64| {
        piece(
            vec![
                (-1.6, -2.0, 0.0),
                (1.4, -2.0, 0.0),
                (1.4, 0.0, b),
                (0.0, 0.0, 0.0),
                (-1.6, 0.0, 0.0),
            ],
            (0.0, 1.0),
        )
    };
    let disc = piece(vec![(0.0, 0.0, 1.0), (1.4, 0.0, 1.0)], (1.0, 1.2));
    let far = piece(vec![(0.0, 0.0, 1.0), (1.4, 0.0, 1.0)], (3.0, 3.2));
    for (what, of) in [
        ("block -0.2", vec![block(-0.2)]),
        ("block 0.2", vec![block(0.2)]),
        ("disc", vec![disc.clone()]),
        ("far disc", vec![far]),
        ("both", vec![block(-0.2), disc.clone()]),
        ("straight and disc", vec![block(0.0), disc]),
    ] {
        let got = of[1..].iter().try_fold(member(&of[0]).unwrap(), |at, p| {
            op(BooleanOp::Union, &at, &member(p).unwrap())
        });
        let got = got.and_then(|b| {
            println!(
                "  met {:?}",
                topo::mass_properties(&b, tol(), topo::test_support::pinned_resolution(tol()))
                    .unwrap()
                    .enclosure
            );
            read(&b)
        });
        println!("ALONE {what}: {got:?} of {:?}", owed(&of));
    }
}
