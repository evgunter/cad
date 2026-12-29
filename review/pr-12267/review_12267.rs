//! Reviewer probe (PR 12267): round ends that face, strips in a crook, sides left out.
#![allow(clippy::all, clippy::pedantic, dead_code, unused_imports, unused_variables)]

use geom_core::{Point3, Vec3};
use std::collections::BTreeMap;
use sweep::blend::{BlendError, RV_OFF, UnbuiltEnd};
use sweep::test_support::{at_rest, sketch_from_axes};
use topo::{AtRestBody, ContactRecords, EdgeKey, validate_geometric, validate_pseudomanifold};

use super::band_feet_and_mouths::{block, moves_round};
use super::band_round_turn::{Outline, VERBS, Verb, arc, prism, tol, volume};

type P = (f64, f64);
struct Rng(u64);
impl Rng {
    fn f(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 12) as f64 / (1u64 << 52) as f64
    }
    fn n(&mut self, m: usize) -> usize {
        (self.f() * m as f64) as usize % m
    }
    fn r(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.f()
    }
}

/// Points of side `i` with the direction out of the outline at each.
fn side(o: &Outline, i: usize, n: usize) -> Vec<(P, P)> {
    let (x0, y0, b) = o[i];
    let (x1, y1, _) = o[(i + 1) % o.len()];
    let (dx, dy) = (x1 - x0, y1 - y0);
    let l = dx.hypot(dy);
    if b == 0.0 {
        return (0..=n)
            .map(|k| {
                let t = k as f64 / n as f64;
                ((x0 + t * dx, y0 + t * dy), (dy / l, -dx / l))
            })
            .collect();
    }
    // The bulge: tan of a quarter of the turn, positive counterclockwise.
    let turn = 4.0 * b.atan();
    let r = l / (2.0 * (turn / 2.0).sin()).abs();
    let h = r * (turn / 2.0).cos() * b.signum();
    let (cx, cy) = ((x0 + x1) / 2.0 - dy / l * h, (y0 + y1) / 2.0 + dx / l * h);
    let a0 = (y0 - cy).atan2(x0 - cx);
    (0..=n)
        .map(|k| {
            let a = a0 + turn * k as f64 / n as f64;
            let (s, c) = a.sin_cos();
            ((cx + r * c, cy + r * s), (c * b.signum(), s * b.signum()))
        })
        .collect()
}
fn dist(p: P, q: P) -> f64 {
    (p.0 - q.0).hypot(p.1 - q.1)
}

#[derive(Clone, Debug)]
struct Scene {
    what: String,
    feats: Vec<(Outline, bool)>,
    // feature, side
    ask: Vec<(usize, usize)>,
    turned: bool,
}
const N: usize = 400;

/// How far the size goes before a strip meets another strip or a thing left out.
fn room(sc: &Scene) -> f64 {
    let ask: Vec<Vec<(P, P)>> = sc.ask.iter().map(|&(f, i)| side(&sc.feats[f].0, i, N)).collect();
    let mut least: f64 = 9.0;
    // A polygon that points out at every corner, all of it asked for: its strips
    // are mitred, so what is left out is read against the lines of its sides.
    let o = &sc.feats[0].0;
    if o.iter().all(|v| v.2 == 0.0) && sc.ask.len() == o.len() && sc.what.starts_with("crook") {
        let sides: Vec<(P, P)> = (0..o.len()).map(|i| side(o, i, 1)[0]).collect();
        for (o, _) in &sc.feats[1..] {
            for (q, _) in (0..o.len()).flat_map(|j| side(o, j, 4000)) {
                let far = sides.iter().map(|&(p, n)| (q.0 - p.0) * n.0 + (q.1 - p.1) * n.1).fold(-9.0, f64::max);
                least = least.min(far);
            }
        }
        return least;
    }
    // Another strip: the size at which `p + s·n` is as near the other side as its own.
    for (a, &(fa, ia)) in ask.iter().zip(&sc.ask) {
        let m = sc.feats[fa].0.len();
        for (b, &(fb, ib)) in ask.iter().zip(&sc.ask) {
            if fa == fb && (ib == ia || ib == (ia + 1) % m || ia == (ib + 1) % m) {
                continue;
            }
            for &(p, n) in a {
                for &(q, k) in b {
                    // The ball that touches at p and passes q.
                    let d = (q.0 - p.0, q.1 - p.1);
                    let along = d.0 * n.0 + d.1 * n.1;
                    if along > 1e-9 && k.0 * -d.0 + k.1 * -d.1 > 0.0 {
                        least = least.min((d.0 * d.0 + d.1 * d.1) / (2.0 * along));
                    }
                }
            }
        }
        // Things left out: no nearer the side than the size.
        for (g, (o, _)) in sc.feats.iter().enumerate() {
            for j in 0..o.len() {
                if g == fa || sc.ask.contains(&(g, j)) {
                    continue;
                }
                for (q, _) in side(o, j, N) {
                    let k = a.iter().enumerate().min_by(|x, y| dist(x.1.0, q).total_cmp(&dist(y.1.0, q))).unwrap();
                    let (p, n) = *k.1;
                    let d = (q.0 - p.0, q.1 - p.1);
                    if d.0 * n.0 + d.1 * n.1 > 0.0 {
                        least = least.min(dist(p, q));
                    }
                }
            }
        }
    }
    least
}

struct Made {
    body: AtRestBody<f64>,
    edges: Vec<EdgeKey>,
}
fn make(sc: &Scene) -> Option<Made> {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let (foot, u, v) = if sc.turned {
            let n = Vec3::new(0.3, -0.5, 0.8).normalize();
            let u = n.cross(Vec3::new(0.2, 1.0, 0.1)).normalize();
            (Point3::new(0.3, -0.2, 0.7), u, n.cross(u))
        } else {
            (Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0))
        };
        let n = u.cross(v);
        let slab = |o: &Outline, from: f64, to: f64| {
            at_rest(&prism::<f64>(o, sketch_from_axes(foot + n * from, u, v, tol()), to - from), tol())
        };
        let mut body = slab(&block(0.3), -2.0, 1.0);
        for (o, boss) in &sc.feats {
            let made = if *boss {
                topo::boolean::union(&body, &slab(o, 0.0, 4.0), tol())
            } else {
                topo::boolean::subtract(&body, &slab(o, -3.0, 2.0), tol())
            };
            body = at_rest(&made.ok()?.body()?.body, tol());
        }
        let mut edges = Vec::new();
        for &(f, i) in &sc.ask {
            let m = side(&sc.feats[f].0, i, 2)[1].0;
            let want = foot + u * m.0 + v * m.1 + n;
            let hit: Vec<EdgeKey> = topo::query::all_edges(&*body)
                .into_iter()
                .filter(|&e| {
                    let c = body.stored_curve(e).unwrap();
                    let (a, b) = c.params();
                    (c.carrier().eval(0.5 * (a + b)) - want).norm() < 1e-7
                })
                .collect();
            if hit.len() != 1 {
                return None;
            }
            edges.push(hit[0]);
        }
        Some(Made { body, edges })
    }));
    r.ok().flatten()
}

static MESH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// What is wrong with the mesh: a hole, or a volume off by a thousandth.
fn meshed(body: &AtRestBody<f64>, want: f64) -> String {
    let mesh = match mesh::tessellate(body, 1.0e-3, tol()) {
        Ok(m) => m,
        Err(e) => return format!("MESH {e}"),
    };
    let mut open: std::collections::HashMap<(u32, u32), i64> = Default::default();
    let mut v = 0.0;
    for t in mesh.patches.iter().flat_map(|p| &p.triangles) {
        let [a, b, c] = t.map(|i| mesh.positions[i as usize] - Point3::origin());
        v += a.dot(b.cross(c)) / 6.0;
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            *open.entry((t[i], t[j])).or_default() += 1;
            *open.entry((t[j], t[i])).or_default() -= 1;
        }
    }
    let mut bad = String::new();
    if open.is_empty() || open.values().any(|n| *n != 0) {
        bad += "MESH open ";
    }
    if (v - want).abs() > 1e-3 * want {
        bad += &format!("MESH volume {v} of {want} ");
    }
    bad
}

/// Builds: `Ok(the volume moved, its pad, findings)`; else the refusal in short.
fn ask(m: &Made, verb: Verb, size: f64, off: u8) -> Result<(f64, f64, String), String> {
    RV_OFF.store(off, std::sync::atomic::Ordering::Relaxed);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match verb.apply::<f64>(&m.body, &m.edges, size) {
        Err(e) => Err(format!("{} | {e}", format!("{e:?}").chars().take(60).collect::<String>())),
        Ok(out) => {
            let mut bad = String::new();
            if let Err(e) = validate_geometric(&out.body, tol()) {
                bad += &format!("GEOM {e:?}").chars().take(120).collect::<String>();
            }
            if let Err(e) = validate_pseudomanifold(&out.body, &ContactRecords::default(), tol()) {
                bad += &format!("PSEUDO {e:?}").chars().take(120).collect::<String>();
            }
            if off == 0 && MESH.load(std::sync::atomic::Ordering::Relaxed) {
                bad += &meshed(&out.body, volume::<f64>(&out.body).0);
            }
            let ((v0, w0), (v1, w1)) = (volume::<f64>(&m.body), volume::<f64>(&out.body));
            Ok(((v1 - v0).abs(), w0 + w1, bad))
        }
    }));
    RV_OFF.store(0, std::sync::atomic::Ordering::Relaxed);
    r.unwrap_or_else(|e| {
        Err(format!("PANIC {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()).chars().take(160).collect())
    })
}
fn truth(sc: &Scene, verb: Verb, s: f64) -> f64 {
    let mut t: f64 = 0.0;
    // A whole round's offsets are rounds.
    let disc = |o: &Outline| o.len() == 2 && o.iter().all(|v| v.2 == 1.0);
    for (f, (o, boss)) in sc.feats.iter().enumerate() {
        // A foot adds, a mouth takes.
        let way = if *boss { 1.0 } else { -1.0 };
        let mine: Vec<usize> = sc.ask.iter().filter(|a| a.0 == f).map(|a| a.1).collect();
        if mine.is_empty() {
            continue;
        }
        if disc(o) {
            let r = dist((o[0].0, o[0].1), (o[1].0, o[1].1)) / 2.0;
            let pi = std::f64::consts::PI;
            let (once, twice) = match verb { Verb::Chamfer => (0.5, 1.0 / 3.0), Verb::Fillet => (1.0 - pi / 4.0, 5.0 / 3.0 - pi / 2.0) };
            t += way * pi * (2.0 * r * once * s * s + twice * s * s * s);
            continue;
        }
        t += way * if mine.len() == o.len() { moves_round(verb, o, s) } else { verb.moves_along(o, &|i| mine.contains(&i), s, -1.0) };
    }
    t.abs()
}

fn whole(o: &Outline, f: usize) -> Vec<(usize, usize)> {
    (0..o.len()).map(|i| (f, i)).collect()
}
fn put(o: Outline, (x, y): P, by: f64) -> Outline {
    let (s, c) = by.sin_cos();
    o.into_iter().map(|(a, b, q)| (x + a * c - b * s, y + a * s + b * c, q)).collect()
}
/// Two posts and a rib between them, whose sides bulge by `b`: down is side 2, up side 8.
fn dumbbell(a: f64, l: f64, t: f64, b: (f64, f64)) -> Outline {
    let h = l / 2.0;
    vec![
        (-h - 2.0 * a, -a, 0.0), (-h, -a, 0.0), (-h, -t, b.0), (h, -t, 0.0), (h, -a, 0.0), (h + 2.0 * a, -a, 0.0),
        (h + 2.0 * a, a, 0.0), (h, a, 0.0), (h, t, b.1), (-h, t, 0.0), (-h, a, 0.0), (-h - 2.0 * a, a, 0.0),
    ]
}
/// [`dumbbell`] whose posts' walls run along the ribs' radii where they meet, so
/// that a band along an arc can end on them.
fn radial(a: f64, l: f64, t: f64, b: f64) -> Outline {
    let h = l / 2.0;
    let turn = 4.0 * b.atan();
    let r = h / (turn / 2.0).sin();
    // The lower arc's centre stands above it.
    let c = -t + r * (turn / 2.0).cos();
    let (ux, uy) = (h / r, (t + c) / r);
    let (px, py) = (h + a * ux, t + a * uy);
    let far = px + 1.0;
    vec![
        (-far, -py, 0.0), (-px, -py, 0.0), (-h, -t, b), (h, -t, 0.0), (px, -py, 0.0), (far, -py, 0.0),
        (far, py, 0.0), (px, py, 0.0), (h, t, b), (-h, t, 0.0), (-px, py, 0.0), (-far, py, 0.0),
    ]
}
/// A slot of half width `w` that goes `deg` about the origin at `r`, its ends of the bulges `e`.
fn ring(r: f64, w: f64, deg: f64, e: P) -> Outline {
    let (s, c) = deg.to_radians().sin_cos();
    vec![(r + w, 0.0, arc(deg)), ((r + w) * c, (r + w) * s, e.0), ((r - w) * c, (r - w) * s, -arc(deg)), (r - w, 0.0, e.1)]
}
fn round(r: f64) -> Outline {
    vec![(-r, 0.0, 1.0), (r, 0.0, 1.0)]
}
/// The part that two discs share, its two tips clipped off: two arcs and two flats.
fn barrel(l: f64, t: f64, b: P) -> Outline {
    vec![(-l, -t, b.0), (l, -t, 0.0), (l, t, b.1), (-l, t, 0.0)]
}
fn some_feature(g: &mut Rng) -> Outline {
    match g.n(6) {
        0 => round(g.r(0.2, 1.0)),
        1 => ring(g.r(0.6, 1.2), g.r(0.1, 0.4), g.r(30.0, 330.0), (g.r(0.4, 1.0), 1.0)),
        2 => barrel(g.r(0.4, 1.0), g.r(0.2, 0.6), (g.r(-0.3, 0.8), g.r(-0.3, 0.8))),
        3 => vec![(-0.7, -0.4, 0.0), (0.7, -0.4, 1.0), (0.7, 0.4, 0.0), (-0.7, 0.4, 1.0)],
        4 => vec![(-0.8, -0.5, 0.0), (0.8, -0.5, 0.0), (0.8, 0.5, 0.0), (-0.8, 0.5, 0.0)],
        _ => vec![(-0.6, 0.0, 1.0), (0.6, 0.0, 0.5)],
    }
}
fn scene(kind: usize, g: &mut Rng) -> Scene {
    let turned = g.n(2) == 0;
    let boss = g.n(2) == 0;
    match kind {
        0 => {
            let (a, l, t) = (g.r(0.7, 1.2), g.r(1.0, 3.0), g.r(0.05, 0.4));
            let bs = [0.0, 0.1, 0.3, 0.6, -0.05];
            let b = (bs[g.n(5)], bs[g.n(5)]);
            let o = dumbbell(a, l, t, b);
            let ask = match g.n(3) { 0 => whole(&o, 0), _ => vec![(0, 2), (0, 8)] };
            Scene { what: format!("dumbbell a {a:.3} l {l:.3} t {t:.3} b {b:?}"), feats: vec![(o, boss)], ask, turned }
        }
        6 => {
            let (a, l, t, b) = (g.r(0.4, 1.0), g.r(1.0, 2.5), g.r(0.02, 0.5), g.r(0.02, 0.6));
            let o = radial(a, l, t, b);
            let ask = match g.n(4) { 0 => whole(&o, 0), 1 => vec![(0, 2)], _ => vec![(0, 2), (0, 8)] };
            Scene { what: format!("radial a {a:.3} l {l:.3} t {t:.3} b {b:.3}"), feats: vec![(o, boss)], ask, turned }
        }
        1 => {
            let (r, w, d) = (g.r(0.6, 2.5), g.r(0.05, 0.5), g.r(200.0, 350.0));
            let e = if g.n(2) == 0 { (1.0, 1.0) } else { (g.r(0.2, 1.3), g.r(0.2, 1.0)) };
            let o = ring(r, w.min(0.8 * r), d, e);
            Scene { what: format!("ring {r:.3} {w:.3} {d:.2} {e:?}"), ask: whole(&o, 0), feats: vec![(o, boss)], turned }
        }
        2 | 3 => {
            let (p, q) = (some_feature(g), some_feature(g));
            let (d, t) = (g.r(1.2, 3.2), g.r(0.0, 6.28));
            let p = put(p, (-d / 2.0, 0.0), g.r(0.0, 6.28));
            let q = put(q, (d / 2.0, 0.3), t);
            let mut ask = whole(&p, 0);
            if kind == 2 {
                ask.extend(whole(&q, 1));
            }
            Scene { what: format!("two, d {d:.3}"), feats: vec![(p, boss), (q, g.n(2) == 0)], ask, turned }
        }
        4 => {
            // A corner in the crook of a bent slot.
            let k = 3 + g.n(4);
            let r = g.r(0.4, 1.2);
            let o: Outline = (0..k)
                .map(|i| {
                    let (s, c) = (6.283185307179586 * (i as f64 + 0.5) / k as f64).sin_cos();
                    (r * c, r * s, 0.0)
                })
                .collect();
            let c = o[0];
            let (rr, w, d) = (g.r(0.1, 2.0), g.r(0.03, 0.3), g.r(5.0, 355.0));
            let w = w.min(0.8 * rr);
            let to = (c.1).atan2(c.0);
            let e = g.r(0.0, 0.6) * rr;
            let s = put(ring(rr, w, d, (1.0, 1.0)), (c.0 - e * to.cos(), c.1 - e * to.sin()), to - d.to_radians() / 2.0);
            Scene { what: format!("crook k {k} r {r:.3} ring {rr:.3} {w:.3} {d:.1}"), ask: whole(&o, 0), feats: vec![(o, boss), (s, g.n(2) == 0)], turned }
        }
        _ => {
            // Sides left out.
            let o = some_feature(g);
            let mut ask = whole(&o, 0);
            for _ in 0..1 + g.n(2) {
                if ask.len() > 1 {
                    let i = g.n(ask.len());
                    ask.remove(i);
                }
            }
            Scene { what: "left out".into(), feats: vec![(o, boss)], ask, turned }
        }
    }
}

#[test]
fn rw_fuzz() {
    let Ok(kinds) = std::env::var("RW") else { return };
    let get = |k: &str, d: usize| std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d);
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    for kind in kinds.split(',').map(|k| k.parse::<usize>().unwrap()) {
        for seed in (get("RW_FROM", 0)..get("RW_TO", 20)).step_by(get("RW_STEP", 1)) {
            let mut g = Rng((seed as u64 * 131 + kind as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            for _ in 0..6 {
                g.f();
            }
            let sc = scene(kind, &mut g);
            let Some(m) = make(&sc) else {
                *tally.entry(format!("{kind} no scene")).or_default() += 1;
                continue;
            };
            let room = room(&sc);
            let mut sizes = vec![0.04, g.r(0.05, 0.6)];
            if room < 1.5 {
                sizes.extend([room * 0.6, room * 0.97, room * 0.999, room * 1.001, room * 1.03]);
            }
            for s in sizes {
                for verb in VERBS {
                    let off = ask(&m, verb, s, 7);
                    MESH.store(off.is_err(), std::sync::atomic::Ordering::Relaxed);
                    let on = ask(&m, verb, s, 0);
                    let fits = s < room * 0.9995;
                    let word = |r: &Result<(f64, f64, String), String>| match r {
                        Ok(_) => "builds".to_string(),
                        Err(e) => format!("refuses {}", e.split([' ', '(', '{']).next().unwrap()),
                    };
                    let mut key = format!("{kind} {} ", if fits { "fits" } else { "meets" });
                    if on.is_ok() == off.is_ok() && word(&on) == word(&off) {
                        key += &format!("same: {}", word(&on));
                    } else {
                        key += &format!("{} -> {}", word(&off), word(&on));
                    }
                    let mut say = !key.contains("same") || (fits && on.is_err() && std::env::var_os("RW_ALL").is_some());
                    if let Ok((v, w, bad)) = &on {
                        let t = std::panic::catch_unwind(|| truth(&sc, verb, s)).unwrap_or(f64::NAN);
                        if !((v - t).abs() <= w + 1e-8) {
                            key += " VOLUME";
                            say = true;
                        }
                        if !bad.is_empty() {
                            key += " INVALID";
                            say = true;
                        }
                        if !fits {
                            say = true;
                        }
                        if say {
                            println!("  volume {v} truth {t} pad {w:.1e} {bad}");
                        }
                    }
                    if say {
                        println!("{key} # {seed} {verb:?} s {s:.6} room {room:.6} turned {} {} ask {:?}", sc.turned, sc.what, sc.ask);
                        if let Err(e) = &off { println!("     was {}", e.chars().take(420).collect::<String>()); }
                        if let Err(e) = &on { println!("     now {}", e.chars().take(420).collect::<String>()); }
                    }
                    *tally.entry(key).or_default() += 1;
                }
            }
        }
    }
    for (k, n) in tally {
        println!("TALLY\t{n}\t{k}");
    }
}

/// Straight-sided outlines with a side or two left out: where the end is what is
/// told now and was not, no smaller size may build.
#[test]
fn rw_left() {
    if std::env::var("RW_LEFT").is_err() {
        return;
    }
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let n: usize = std::env::var("RW_TO").ok().and_then(|v| v.parse().ok()).unwrap_or(40);
    for seed in 0..n {
        let mut g = Rng((seed as u64 + 991).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..6 {
            g.f();
        }
        let k = 4 + g.n(5);
        // A star-shaped outline, some of its sides arcs.
        let o: Outline = (0..k)
            .map(|i| {
                let (s, c) = (6.283185307179586 * (i as f64 + 0.6 * g.f()) / k as f64).sin_cos();
                let r = g.r(0.4, 1.3);
                (r * c, r * s, if g.n(5) == 0 { g.r(-0.2, 0.4) } else { 0.0 })
            })
            .collect();
        let mut ask_ = whole(&o, 0);
        for _ in 0..1 + g.n(2) {
            let i = g.n(ask_.len());
            ask_.remove(i);
        }
        let sc = Scene { what: "star".into(), feats: vec![(o, g.n(2) == 0)], ask: ask_, turned: g.n(2) == 0 };
        let Some(m) = make(&sc) else { continue };
        for s in [0.1, 0.3, 0.5] {
            for verb in VERBS {
                let (off, on) = (ask(&m, verb, s, 7), ask(&m, verb, s, 0));
                let end = |r: &Result<(f64, f64, String), String>| matches!(r, Err(e) if e.contains("FootInsideAFace"));
                let mut k = format!("was {} now {}", match &off { Ok(_) => "builds", e if end(e) => "end", _ => "refuses" }, match &on { Ok(_) => "builds", e if end(e) => "end", _ => "refuses" });
                if let (Err(e), false) = (&on, end(&on)) {
                    k += &format!(": {}", e.split(" | ").next().unwrap().chars().take(34).collect::<String>());
                    if e.contains("FaceClearanceUncertified") {
                        let small = ask(&m, verb, 0.01, 7);
                        k += if end(&small) { ", at 0.01 the end" } else if small.is_ok() { ", at 0.01 builds" } else { ", at 0.01 another" };
                    }
                }
                if end(&on) && !end(&off) {
                    let small = ask(&m, verb, 0.01, 7);
                    k += if end(&small) { ", at 0.01 the end too" } else if small.is_ok() { ", at 0.01 BUILDS" } else { ", at 0.01 another" };
                    if !end(&small) {
                        println!("{seed} {verb:?} {s} {sc:?} {}", small.err().unwrap_or("builds".into()));
                    }
                }
                *tally.entry(k).or_default() += 1;
            }
        }
    }
    for (k, n) in tally {
        println!("TALLY\t{n}\t{k}");
    }
}

/// Round ends a hair either side of the size at which they meet.
#[test]
fn rw_hair() {
    if std::env::var("RW_HAIR").is_err() {
        return;
    }
    std::panic::set_hook(Box::new(|_| {}));
    let mut tally: BTreeMap<String, usize> = BTreeMap::new();
    let n: usize = std::env::var("RW_TO").ok().and_then(|v| v.parse().ok()).unwrap_or(20);
    for seed in 0..n {
        let mut g = Rng((seed as u64 + 77).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
        for _ in 0..6 {
            g.f();
        }
        let turned = g.n(2) == 0;
        let (sc, room) = if seed % 2 == 0 {
            // Two rounds, each a boss or a hole.
            let (ra, rb) = (g.r(0.05, 1.0), g.r(0.05, 1.0));
            let (gap, by) = (g.r(0.02, 0.8), g.r(0.0, 6.28));
            let d = ra + rb + gap;
            let p = put(round(ra), (0.0, 0.0), g.r(0.0, 6.28));
            let q = put(round(rb), (d * by.cos(), d * by.sin()), g.r(0.0, 6.28));
            let mut ask = whole(&p, 0);
            ask.extend(whole(&q, 1));
            let feats = vec![(p, g.n(2) == 0), (q, g.n(2) == 0)];
            (Scene { what: format!("rounds {ra:.4} {rb:.4} gap {gap:.4}"), feats, ask, turned }, gap / 2.0)
        } else {
            let (r, d) = (g.r(0.8, 2.5), g.r(290.0, 350.0));
            let w = g.r(0.05, 0.6) * r * (d / 2.0).to_radians().sin();
            let o = ring(r, w, d, (1.0, 1.0));
            let sc = Scene { what: format!("ring {r:.4} {w:.4} {d:.3}"), ask: whole(&o, 0), feats: vec![(o, g.n(2) == 0)], turned };
            (sc, r * (d / 2.0).to_radians().sin() - w)
        };
        let Some(m) = make(&sc) else {
            *tally.entry("no scene".into()).or_default() += 1;
            continue;
        };
        for by in [-1e-4, -1e-6, -1e-7, -3e-8, 3e-8, 1e-7, 1e-6, 1e-4] {
            for verb in VERBS {
                let (off, on, mend) = (ask(&m, verb, room + by, 7), ask(&m, verb, room + by, 0), ask(&m, verb, room + by, 8));
                let word = |r: &Result<(f64, f64, String), String>| match r {
                    Ok((v, w, bad)) if (v - truth(&sc, verb, room + by)).abs() <= w + 1e-8 && bad.is_empty() => "builds".to_string(),
                    Ok((v, _, bad)) => format!("builds WRONG {bad}"),
                    Err(e) => format!("refuses {}", e.split([' ', '(', '{']).next().unwrap()),
                };
                let k = format!("{} {by:+e} {} -> {} mended {}", sc.what.split(' ').next().unwrap(), word(&off), word(&on), if word(&mend) == word(&on) { "alike".into() } else { word(&mend) });
                *tally.entry(k).or_default() += 1;
            }
        }
    }
    for (k, n) in tally {
        println!("TALLY\t{n}\t{k}");
    }
}

/// The rib by hand: its two bulging sides asked for, in both verbs.
#[test]
fn rw_rib() {
    if std::env::var("RW_RIB").is_err() {
        return;
    }
    for (t, b) in [(0.2, 0.1), (0.2, 0.3), (0.5, 0.2)] {
        let o = radial(0.8, 2.0, t, b);
        for boss in [true, false] {
            for turned in [false, true] {
                let sc = Scene { what: String::new(), feats: vec![(o.clone(), boss)], ask: vec![(0, 2), (0, 8)], turned };
                let Some(m) = make(&sc) else { println!("RADIAL no scene"); continue };
                for s in [0.02, 0.1, 0.2] {
                    for verb in VERBS {
                        let f = |r: Result<(f64, f64, String), String>| match r {
                            Ok((v, w, bad)) => format!("builds {v:.6} of {:.6} {bad}", truth(&sc, verb, s)),
                            Err(e) => e.chars().take(900).collect(),
                        };
                        println!("RADIAL t {t} b {b} boss {boss} turned {turned} s {s} {verb:?}\n    was {}\n    now {}", f(ask(&m, verb, s, 7)), f(ask(&m, verb, s, 0)));
                        println!("    mended {}", f(ask(&m, verb, s, 8)));
                    }
                }
            }
        }
    }
    for (b, t) in [((0.3, 0.3), 0.1), ((0.0, 0.0), 0.1), ((0.0, 0.0), 0.4), ((0.3, 0.3), 0.4), ((-0.05, -0.05), 0.4), ((0.6, 0.6), 0.3)] {
        let o = dumbbell(1.0, 2.0, t, b);
        for ask_ in [vec![(0, 2), (0, 8)], vec![(0, 2)], whole(&o, 0)] {
            let sc = Scene { what: String::new(), feats: vec![(o.clone(), true)], ask: ask_, turned: false };
            let m = make(&sc).expect("a scene");
            for s in [0.02, 0.05, 0.15, 0.3] {
                for verb in VERBS {
                    let f = |r: Result<(f64, f64, String), String>| match r {
                        Ok((v, w, bad)) => format!("builds {v:.6} of {:.6} {bad}", truth(&sc, verb, s)),
                        Err(e) => e.chars().take(200).collect(),
                    };
                    println!("RIB b {b:?} t {t} asks {} s {s} {verb:?}\n    was {}\n    now {}", sc.ask.len(), f(ask(&m, verb, s, 7)), f(ask(&m, verb, s, 0)));
                }
            }
        }
    }
}
