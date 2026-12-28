//! REVIEW probe (PR 11156, never merged): random and exhaustive documents, one
//! line each, so that two trees' answers can be compared by `diff`.
//! `review_join_order <family> <from> <to> [orders]`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use sweep::test_support as st;
use topo::test_support as fx;
use topo::{AtRestBody, Body, BooleanOp, BooleanResult, LoopKey};

type B = AtRestBody<f64>;
fn tol() -> Tol {
    Tol::witness()
}
fn fin(b: Body<f64>) -> Option<B> {
    topo::finish(topo::Built::of(b), tol()).ok()
}
struct R(u64);
impl R {
    fn n(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn k(&mut self, n: usize) -> usize {
        (self.n() % n as u64) as usize
    }
    fn u(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * (self.n() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn of<T: Copy>(&mut self, xs: &[T]) -> T {
        xs[self.k(xs.len())]
    }
}
fn q(p: Point3<f64>) -> String {
    let r = |x: f64| (x * 1e6).round() as i64;
    format!("{},{},{}", r(p.x), r(p.y), r(p.z))
}
fn looped(b: &Body<f64>, l: LoopKey) -> String {
    let lp = b.get_loop(l).unwrap();
    let topo::LoopBoundary::Cycle { first } = lp.boundary else {
        return format!("pt{:?}", b.loop_vertices(l).map(|v| v.len()));
    };
    let mut parts = Vec::new();
    for he in b.loop_cycle(first).unwrap() {
        let h = b.get_half_edge(he).unwrap();
        let p = b.get_point(b.get_vertex(h.start).unwrap().point).unwrap();
        let e = b.edge(h.edge).unwrap();
        let m = e.certified().map_or("null".into(), |c| {
            let (a, z) = c.params();
            q(c.carrier().mid_point(a, z))
        });
        parts.push(format!("{}~{m}", q(*p)));
    }
    (0..parts.len())
        .map(|k| [&parts[k..], &parts[..k]].concat().join(" "))
        .min()
        .unwrap()
}
fn faced(b: &Body<f64>, f: topo::FaceKey) -> String {
    let d = b.get_face(f).unwrap();
    let mut rings: Vec<_> = d.rings.iter().map(|&l| looped(b, l)).collect();
    rings.sort();
    format!("[{}|{}]", looped(b, d.outer), rings.join("|"))
}
fn shape(r: &topo::BooleanBody<f64>, ops: [&B; 2]) -> String {
    let b: &Body<f64> = &r.body;
    let mut recs: BTreeMap<_, usize> = BTreeMap::new();
    let mut fs = Vec::new();
    for (k, f) in b.faces() {
        *recs.entry(f.surface).or_default() += 1;
        let held = match r.holdings.of(k).and_then(|h| h.faces()) {
            None => "?".to_owned(),
            Some(hs) => {
                let mut v: Vec<_> = hs
                    .iter()
                    .map(|m| format!("{}{}", m.0, faced(ops[m.0], m.1)))
                    .collect();
                v.sort();
                v.join("+")
            }
        };
        fs.push(format!("{}<{held}>", faced(b, k)));
    }
    fs.sort();
    let mut n: Vec<_> = recs.into_values().collect();
    n.sort_unstable();
    format!(
        "{} {n:?} e{} s{} sh{} c{}",
        fs.join(";"),
        b.edges().count(),
        b.solids().count(),
        b.shells().count(),
        r.contacts().len()
    )
}
fn hash(s: &str) -> u64 {
    s.bytes()
        .fold(0xcbf2_9ce4_8422_2325, |h, c| (h ^ u64::from(c)).wrapping_mul(0x100_0000_01b3))
}
/// A refusal with its keys and numbers taken out.
fn said(e: &topo::BooleanError) -> String {
    let d = format!("{e:?}");
    let mut out = String::new();
    let mut last = ' ';
    for c in d.chars().take(700) {
        let c = if c.is_ascii_digit() { '#' } else { c };
        if !(c == '#' && last == '#') {
            out.push(c);
        }
        last = c;
    }
    out.chars().take(260).collect()
}

/// Places where a face's straight edge passes through a corner of the same face.
fn self_touch(b: &Body<f64>) -> Vec<(topo::FaceKey, Point3<f64>)> {
    let mut out = vec![];
    for (f, d) in b.faces() {
        let mut segs = vec![]; 
        for &l in std::iter::once(&d.outer).chain(&d.rings) {
            let topo::LoopBoundary::Cycle { first } = b.get_loop(l).unwrap().boundary else { continue };
            let p: Vec<_> = b.loop_cycle(first).unwrap().into_iter().map(|he| *b.get_point(b.get_vertex(b.get_half_edge(he).unwrap().start).unwrap().point).unwrap()).collect();
            for i in 0..p.len() { segs.push((p[i], p[(i + 1) % p.len()])); }
        }
        for &(p, _) in &segs { for &(a, z) in &segs {
            let (u, w) = (z - a, p - a);
            let l = u.norm(); let t = w.dot(u) / (l * l);
            if t * l > 1e-6 && (1.0 - t) * l > 1e-6 && (w - u * t).norm() < 1e-7 { out.push((f, p)); }
        } }
    }
    out
}
fn vol(b: &B) -> f64 { topo::mass_properties_structural(b, tol()).map_or(f64::NAN, |m| m.volume) }
fn op(o: BooleanOp, a: &B, b: &B, tag: &str, out: &mut String, _orders: usize, _r: &mut R) -> Option<B> {
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match o {
        BooleanOp::Union => topo::union(a, b, tol()),
        BooleanOp::Intersect => topo::intersect(a, b, tol()),
        BooleanOp::Subtract => topo::subtract(a, b, tol()),
    }));
    let st = if self_touch(a).is_empty() && self_touch(b).is_empty() { "-" } else { "SELF" };
    let other = match &got { Ok(Ok(BooleanResult::Body(bb))) => {
        let (x, y) = (vol(a), vol(b));
        let i = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| topo::intersect(a, b, tol())));
        match i { Ok(Ok(i)) => { let i = match &i { BooleanResult::Empty => 0.0, BooleanResult::Body(i) => vol(&i.body) };
            let want = match o { BooleanOp::Union => x + y - i, BooleanOp::Subtract => x - i, _ => i };
            if (vol(&bb.body) - want).abs() > 1e-6 { "VOLBAD" } else { "volok" } } _ => "noint" } } _ => "none" };
    writeln!(out, "T {st} {other} {o:?} {}", match &got { Ok(Ok(BooleanResult::Body(bb))) => if bb.holdings.faces().all(|(_, h)| h.faces().is_some()) { "ok".into() } else { "HELD".into() }, Ok(Ok(_)) => "empty".into(), Ok(Err(e)) => format!("{e:?}").chars().take_while(|c| c.is_alphanumeric()).collect::<String>(), Err(_) => "PANIC".into() }).unwrap();
    match got {
        Ok(Ok(BooleanResult::Body(bb))) => {
            let bad: Vec<_> = bb.holdings.faces().filter(|(_, h)| h.faces().is_none()).map(|(f, h)| format!("{f:?} {} {h:?}", faced(&bb.body, f))).collect();
            let what = if bad.is_empty() { "ok" } else { "HELD" };
            writeln!(out, "{what} {tag} {o:?} rows {} {}", bb.naming.substituted.len(), bad.join(" // ")).unwrap();
            if std::env::var("H_FULL").is_ok_and(|t| tag == t) {
                eprintln!("FULL {tag} {o:?}\nA:"); for (f, _) in a.faces() { eprintln!("  {f:?} {}", faced(a, f)); }
                eprintln!("B:"); for (f, _) in b.faces() { eprintln!("  {f:?} {}", faced(b, f)); }
                eprintln!("R:"); for (f, _) in bb.body.faces() { eprintln!("  {f:?} {} held {:?}", faced(&bb.body, f), bb.holdings.of(f)); }
                let n = &bb.naming;
                eprintln!("substituted {:#?}\nfrag_a {:?}\nfrag_b {:?}\nmerged {:?}\nuncut {:?}\ndiscards {:#?}", n.substituted, n.face_fragments_a, n.face_fragments_b, n.merge_groups, n.uncut, n.discards);
            }
            Some(bb.body)
        }
        Ok(Ok(BooleanResult::Empty)) => { writeln!(out, "empty {tag}").unwrap(); None }
        Ok(Err(e)) => { writeln!(out, "err {tag} {:?}", format!("{e:?}").chars().take(60).collect::<String>()).unwrap(); None }
        Err(_) => { writeln!(out, "PANIC {tag}").unwrap(); None }
    }
}
fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Option<B> {
    fin(fx::brick::<f64>(x, y, z, tol()))
}
fn poly(p: &[(f64, f64)], z: (f64, f64)) -> Option<B> {
    fin(fx::prism_z::<f64>(p, z.0, z.1, tol()).body)
}
/// A prism over the `(y, z)` profile along `x`.
fn along_x(profile: &[(f64, f64)], x: (f64, f64)) -> Option<B> {
    let mut body = Body::<f64>::new();
    let at = |y, z, x| Point3::new(x, y, z);
    fx::prism_ops(&mut body, profile, x, at, fx::FaceGeometry::Certified, tol());
    fx::describe_as_intersections(&mut body, tol());
    fin(body)
}
fn turned(b: &B, axis: Vec3<f64>, a: f64, by: Vec3<f64>) -> Option<B> {
    let m = geom_core::test_support::rigid(
        &Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis.normalize(), a),
        tol(),
    );
    let t = topo::transform_rigid(b, &m).ok()?;
    let t = topo::transform_rigid(&t, &geom_core::RigidMotion::translation(by).ok()?).ok()?;
    fin(t)
}
/// An axis-aligned rectilinear skyline polygon over `[0, w]`: teeth of heights.
fn skyline(hs: &[f64], w: f64) -> Vec<(f64, f64)> {
    let mut p = vec![(0.0, 0.0), (w * hs.len() as f64, 0.0)];
    for (i, &h) in hs.iter().enumerate().rev() {
        let (l, r) = (w * i as f64, w * (i + 1) as f64);
        if p.last().unwrap().1 != h {
            p.push((r, h));
        }
        if i == 0 || hs[i - 1] != h {
            p.push((l, h));
        }
    }
    p.dedup();
    p
}
const OPS: [BooleanOp; 3] = [BooleanOp::Union, BooleanOp::Intersect, BooleanOp::Subtract];
fn doc(fam: &str, seed: u64, orders: usize) -> String {
    let mut r = R(seed.wrapping_mul(0x1234_5678_9abc_def1) ^ hash(fam));
    let r = &mut r;
    let mut out = String::new();
    let t = |s: &str| format!("{fam}/{seed}/{s}");
    let mut r2 = R(seed ^ 77);
    let mut go = |o, a: &B, b: &B, s: &str, out: &mut String| op(o, a, b, &t(s), out, orders, &mut r2);
    match fam {
        // Boxes on a small grid, chained: level faces, pinches, voids.
        "grid" => {
            let step = r.of(&[1.0, 0.5, 0.3]);
            let mut bx = |r: &mut R| {
                let mut iv = || {
                    let a = r.k(4);
                    let b = a + 1 + r.k(4 - a);
                    (a as f64 * step, b as f64 * step)
                };
                boxed(iv(), iv(), iv())
            };
            let Some(mut a) = bx(r) else { return out };
            for i in 0..6 {
                let Some(b) = bx(r) else { return out };
                let o = r.of(&[BooleanOp::Union, BooleanOp::Union, BooleanOp::Subtract, BooleanOp::Union, BooleanOp::Intersect]);
                go(BooleanOp::Union, &b, &a, &format!("{i}swap"), &mut out);
                let keep = a.clone();
                if std::env::var_os("REVIEW_SHOW").is_some() {
                    let bb = |b: &B| {
                        let ps: Vec<_> = b.vertices().map(|(_, v)| *b.get_point(v.point).unwrap()).collect();
                        let f = |g: fn(&Point3<f64>) -> f64| (ps.iter().map(g).fold(9.0, f64::min), ps.iter().map(g).fold(-9.0, f64::max));
                        format!("{:?} {:?} {:?}", f(|p| p.x), f(|p| p.y), f(|p| p.z))
                    };
                    eprintln!("GRID {i} {o:?} {}", bb(&b));
                }
                match go(o, &a, &b, &i.to_string(), &mut out) {
                    Some(n) => a = n,
                    None => a = keep,
                }
            }
        }
        // Combs met with combs, crosswise and turned: faces cut in many.
        "comb" => {
            let hs = |r: &mut R| -> Vec<f64> {
                (0..3 + r.k(5)).map(|_| r.of(&[0.4, 0.4, 1.0, 1.0, 1.3])).collect()
            };
            let (h1, h2) = (hs(r), hs(r));
            let Some(a) = poly(&skyline(&h1, r.of(&[0.3, 0.4])), (0.0, 2.0)) else { return out };
            let w = r.of(&[0.3, 0.4, 0.37]);
            let Some(b) = along_x(&skyline(&h2, w), (r.of(&[-0.5, 0.0, 0.25]), r.of(&[1.0, 2.0, 3.0]))) else { return out };
            let ang = r.of(&[0.0, 0.0, 0.3, 1.1]);
            let by = Vec3::new(r.of(&[0.0, 0.1]), r.of(&[-0.2, 0.0, 0.4]), r.of(&[0.0, 0.4, 0.55]));
            let ax = r.of(&[Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 0.2)]);
            let Some(b) = turned(&b, ax, ang, by) else { return out };
            for o in OPS {
                let x = go(o, &a, &b, "ab", &mut out);
                go(o, &b, &a, "ba", &mut out);
                if let Some(x) = x {
                    let Some(s) = boxed((-1.0, 4.0), (r.of(&[0.4, 0.5, 0.7]), 4.0), (-1.0, r.of(&[0.4, 1.0, 1.1]))) else { return out };
                    go(BooleanOp::Subtract, &x, &s, "ab-s", &mut out);
                    go(BooleanOp::Union, &x, &s, "ab+s", &mut out);
                }
            }
        }
        // Frames in frames sunk in or stood on a slab: islands in islands.
        "nest" => {
            let mut a: Option<B> = None;
            let n = 2 + r.k(3);
            let mut half: f64 = 2.0;
            let c = (r.u(-0.2, 0.2), r.u(-0.2, 0.2));
            for i in 0..n {
                let thick = r.of(&[0.15, 0.2, 0.25]);
                let (lo, hi) = (r.of(&[-0.5, -0.5, 0.0, 0.1]), r.of(&[0.6, 0.6, 1.0]));
                let sq = |h: f64, r: &mut R| -> Vec<(f64, f64)> {
                    let k = 4 + r.k(3);
                    let a0 = r.u(0.0, 6.0);
                    (0..k).map(|j| { let t = a0 + core::f64::consts::TAU * j as f64 / k as f64; (c.0 + h * t.cos(), c.1 + h * t.sin()) }).collect()
                };
                let inner = (half * 0.7 - thick).max(0.05) * 0.98;
                let (Some(o), Some(h)) = (poly(&sq(half, r), (lo, hi)), poly(&sq(inner, r), (-2.0, 2.0))) else { return out };
                let ring = if inner > 0.12 { go(BooleanOp::Subtract, &o, &h, &format!("ring{i}"), &mut out) } else { Some(o) };
                let Some(ring) = ring else { return out };
                a = match a {
                    None => Some(ring),
                    Some(a) => go(BooleanOp::Union, &a, &ring, &format!("put{i}"), &mut out),
                };
                if a.is_none() { return out }
                half = inner * 0.65;
                if half < 0.12 { break }
            }
            let a = a.unwrap();
            let Some(s) = boxed((-3.0, r.of(&[3.0, 0.3])), (-3.0, 3.0), (r.of(&[-1.0, 0.0]), r.of(&[0.0, 0.3, 0.6]))) else { return out };
            for o in OPS {
                go(o, &a, &s, "as", &mut out);
                go(o, &s, &a, "sa", &mut out);
            }
        }
        // Wedges about one line on a slab's top.
        "wedge" | "wedgeq" => {
            let n = 3 + r.k(3);
            let mut ws = Vec::new();
            for _ in 0..n {
                let a = 45.0 * r.k(8) as f64;
                let b = a + r.of(&[45.0, 45.0, 90.0]);
                let (q1, q2) = (r.u(0.2, 0.9), r.u(0.2, 0.9));
                let x0 = r.k(12) as f64 / 4.0;
                ws.push((a, b, q1, q2, (x0, x0 + 0.25 * (1 + r.k(4)) as f64)));
            }
            let rot = r.k(3);
            wedges(&ws, &[0; 8], &(0..n).collect::<Vec<_>>(), &t(""), &mut out, orders, &mut R(seed));
            wedges(&ws, &[rot; 8], &(0..n).rev().collect::<Vec<_>>(), &t("rev"), &mut out, orders, &mut R(seed));
        }
        // Round walls against flat and round ones.
        "curved" => {
            let solid = |r: &mut R, round: bool| -> Option<B> {
                let rad = r.of(&[0.5, 0.6, 0.8]);
                let b = match if round { r.of(&[0, 1, 2, 4, 6, 6]) } else { r.k(7) } {
                    0 | 1 => st::disc_of_arcs(2 + r.k(3), rad, r.of(&[1.0, 1.5]), tol()),
                    2 => st::ball_poled_z(rad, Vec3::new(0.0, 0.0, 0.5), tol()),
                    3 => st::spool(sweep::Revolution::Full, tol()),
                    4 => st::revolved_about_y(vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(rad, 0.0), 0.0), (Point2::new(0.3 * rad, 1.0), 0.0), (Point2::new(0.0, 1.0), 0.0)], sweep::Revolution::Full, tol()),
                    5 => st::revolved_about_y(vec![(Point2::new(1.2 - 0.3, 0.0), 1.0), (Point2::new(1.2 + 0.3, 0.0), 1.0)], sweep::Revolution::Full, tol()),
                    _ => fx::brick::<f64>((-0.5, 0.5), (-0.4, 0.4), (0.0, 1.0), tol()),
                };
                let b = fin(b)?;
                let ax = r.of(&[Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 1.0, 0.3)]);
                let ang = r.of(&[0.0, 0.7, core::f64::consts::FRAC_PI_2, 1.1]);
                turned(&b, ax, ang, Vec3::new(0.0, 0.0, 0.0))
            };
            let (Some(a), Some(b)) = (solid(r, true), if r.k(3) != 0 { solid(r, true) } else { fin(fx::holed_block::<f64>(1.0, &[0.5], tol())) }) else { return out };
            let by = if r.k(3) == 0 { Vec3::new(r.of(&[0.0, 0.5, -0.5]), r.of(&[0.0, 0.5]), r.of(&[0.0, 0.5, 1.0])) } else { Vec3::new(r.u(-0.8, 0.8), r.u(-0.8, 0.8), r.u(-0.6, 0.6)) };
            let Some(b) = turned(&b, Vec3::new(0.0, 0.0, 1.0), 0.0, by) else { return out };
            for o in OPS {
                go(o, &a, &b, "ab", &mut out);
                go(o, &b, &a, "ba", &mut out);
            }
        }
        // Slabs and combs through a plate with round holes and a tube nest.
        "bores" => {
            let Some(mut a) = boxed((-2.0, 2.0), (-1.0, 1.0), (0.0, 1.0)) else { return out };
            let mut x = -1.5;
            for i in 0..2 + r.k(3) {
                let rad = r.of(&[0.2, 0.3, 0.15]);
                let c = Vec3::new(x, r.of(&[0.0, 0.1, -0.3]), r.of(&[-0.5, 0.4]));
                x += 0.9;
                let Some(d) = fin(st::disc_of_arcs(2, rad, 2.0, tol())).and_then(|d| turned(&d, Vec3::new(0.0, 0.0, 1.0), r.of(&[0.0, 0.4]), c)) else { return out };
                let Some(n) = go(r.of(&[BooleanOp::Subtract, BooleanOp::Subtract, BooleanOp::Union]), &a, &d, &format!("d{i}"), &mut out) else { return out };
                a = n;
            }
            let hs: Vec<f64> = (0..3 + r.k(4)).map(|_| r.of(&[0.4, 1.0])).collect();
            let Some(b) = poly(&skyline(&hs, r.of(&[0.35, 0.6, 0.7])), (-1.0, 3.0)) else { return out };
            let Some(b) = turned(&b, Vec3::new(1.0, 0.0, 0.0), r.of(&[0.0, 0.0, 1.3]), Vec3::new(-1.8, r.of(&[-0.6, -0.4, 0.0]), r.of(&[-0.2, 0.3]))) else { return out };
            for o in OPS {
                go(o, &a, &b, "ab", &mut out);
                go(o, &b, &a, "ba", &mut out);
            }
        }
        // Five to seven wedges, each written from a corner of its own.
        "wlong" => {
            let n = 5 + r.k(3);
            let mut ws = Vec::new();
            for _ in 0..n {
                let a = 45.0 * r.k(8) as f64;
                let b = a + r.of(&[45.0, 45.0, 90.0]);
                let (q1, q2) = (r.u(0.25, 0.85), r.u(0.25, 0.85));
                let x0 = 0.5 + r.k(12) as f64 / 8.0;
                ws.push((a, b, q1, q2, (x0, x0 + 0.125 * (1 + r.k(11)) as f64)));
            }
            let rots: Vec<usize> = (0..n).map(|_| r.k(3)).collect();
            wedges(&ws, &rots, &(0..n).collect::<Vec<_>>(), &t(""), &mut out, orders, &mut R(seed));
        }
        // A bored prism against a ball or a cylinder, across the seam.
        "bored" => {
            let round = if seed % 3 == 0 { st::disc_of_arcs(2, 1.0, 2.0, tol()) } else { st::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 1.0), tol()) };
            let Some(round) = fin(round) else { return out };
            let (y0, z0, n, h) = (r.of(&[0.0, 0.05, -0.1, 0.0]), r.of(&[1.0, 0.7, 1.3]), 3 + r.k(4), r.of(&[0.15, 0.2, 0.3]));
            let ring = |h: f64, a: f64, turn: usize| {
                let mut p: Vec<_> = (0..n).map(|j| { let t = a + core::f64::consts::TAU * j as f64 / n as f64; (y0 + h * t.cos(), z0 + h * t.sin()) }).collect();
                p.rotate_left(turn);
                p
            };
            let a = r.u(0.0, 1.0);
            let (i, j) = (r.k(n), r.k(n));
            let far = (r.of(&[0.0, -2.0, 0.3]), 2.0);
            let (Some(o), Some(c)) = (along_x(&ring(h, a, i), far), along_x(&ring(0.5 * h, a, j), (-3.0, 3.0))) else { return out };
            let Some(tube) = go(BooleanOp::Subtract, &o, &c, "tube", &mut out) else { return out };
            for o in OPS {
                go(o, &tube, &round, "tb", &mut out);
                go(o, &round, &tube, "bt", &mut out);
            }
        }
        // Small prisms through a round wall: islands, islands in islands,
        // pinched ones.
        "pegs" => {
            let kind = seed % 5;
            let body = match kind {
                0 => st::disc_of_arcs(2 + r.k(2), 1.0, 2.0, tol()),
                1 => st::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 1.0), tol()),
                2 => st::revolved_about_y(vec![(Point2::new(0.0, 0.0), 0.0), (Point2::new(1.4, 0.0), 0.0), (Point2::new(0.4, 2.0), 0.0), (Point2::new(0.0, 2.0), 0.0)], sweep::Revolution::Full, tol()),
                3 => st::revolved_about_y(vec![(Point2::new(1.0, 1.0), 1.0), (Point2::new(1.8, 1.0), 1.0)], sweep::Revolution::Full, tol()),
                _ => st::spool(sweep::Revolution::Full, tol()),
            };
            let Some(mut a) = fin(body) else { return out };
            if kind >= 2 {
                // The revolve's axis is y: stand it on z.
                let Some(t) = turned(&a, Vec3::new(1.0, 0.0, 0.0), core::f64::consts::FRAC_PI_2, Vec3::new(0.0, 0.0, 0.0)) else { return out };
                a = t;
            }
            let small = r.of(&[0.2, 0.05, 1e-3, 1e-6, 4e-8]);
            let (y0, z0) = (r.u(-0.2, 0.2), r.u(0.6, 1.0));
            let n = 3 + r.k(3);
            let t0 = r.u(0.0, 6.0);
            let ring = |h: f64| -> Vec<(f64, f64)> {
                (0..n).map(|j| { let t = t0 + core::f64::consts::TAU * j as f64 / n as f64; (y0 + h * t.cos(), z0 + h * 0.8 * t.sin()) }).collect()
            };
            let far = (r.of(&[0.0, -3.0, 0.2]), 3.0);
            let Some(mut peg) = along_x(&ring(small), far) else { return out };
            if r.k(2) == 0 {
                let Some(core) = along_x(&ring(small * 0.5), (-4.0, 4.0)) else { return out };
                let Some(t) = go(BooleanOp::Subtract, &peg, &core, "tube", &mut out) else { return out };
                peg = t;
            }
            if std::env::var_os("REVIEW_SHOW").is_some() {
                eprintln!("PEGS kind {kind} small {small:?} y0 {y0:?} z0 {z0:?} n {n} t0 {t0:?} far {far:?}");
            }
            for o in OPS {
                let x = go(o, &a, &peg, "ap", &mut out);
                go(o, &peg, &a, "pa", &mut out);
                // A second peg that shares a corner line with the first.
                if let Some(x) = x {
                    let c = ring(small)[0];
                    let q: Vec<_> = ring(small).into_iter().map(|(y, z)| (2.0 * c.0 - y, 2.0 * c.1 - z)).collect();
                    let Some(q) = along_x(&q, far) else { return out };
                    go(o, &x, &q, "apq", &mut out);
                }
            }
        }
        // A square tube, 0.4 m wide with 0.1 m walls, out of a unit ball across
        // its seam (`y = 0`), its first corner any of four.
        "seamtube" => {
            let ball = fin(st::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol())).unwrap();
            let z0 = [0.0, 0.3, -0.3, 0.5][(seed / 16) as usize % 4];
            let sq = |h: f64, turn: usize| {
                let mut p = vec![(-h, z0 - h), (h, z0 - h), (h, z0 + h), (-h, z0 + h)];
                p.rotate_left(turn);
                p
            };
            let (i, j) = ((seed % 4) as usize, (seed / 4 % 4) as usize);
            let (outer, core) = (along_x(&sq(0.2, i), (0.0, 3.0)).unwrap(), along_x(&sq(0.1, j), (-1.0, 4.0)).unwrap());
            let tube = go(BooleanOp::Subtract, &outer, &core, "tube", &mut out).unwrap();
            for o in OPS {
                go(o, &tube, &ball, "tb", &mut out);
                go(o, &ball, &tube, "bt", &mut out);
            }
        }
        // Long chains of boxes and wedges.
        // The chain's `seed` at step `orders`, with every piece taken out and
        // every piece made a box or smaller that leaves the refusal.
        "dd" => {
            let mut r = R(seed.wrapping_mul(0x1234_5678_9abc_def1) ^ hash("chain"));
            let mut ps: Vec<Pr> = Vec::new();
            for _ in 0..=orders {
                let mut iv = || { let a = r.k(6); let b = a + 1 + r.k(6 - a); (a, b) };
                let (x, y, z) = (iv(), iv(), iv());
                let k = r.k(3);
                let o = r.of(&[BooleanOp::Union, BooleanOp::Union, BooleanOp::Union, BooleanOp::Subtract]);
                ps.push((k, x, y, z, o));
            }
            writeln!(out, "start {}", bad(&ps)).unwrap();
            loop {
                let mut better = None;
                for i in 0..ps.len() {
                    let mut q = ps.clone(); q.remove(i);
                    if bad(&q) { better = Some(q); break }
                }
                if better.is_none() {
                    'o: for i in 0..ps.len() {
                        let (k, x, y, z, o) = ps[i];
                        let mut cand = vec![];
                        if k != 2 { cand.push((2, x, y, z, o)); }
                        for d in 0..3 { for (l, h) in [(1, 0), (0, 1)] {
                            let mut p = [x, y, z]; let c = &mut p[d]; if c.1 - c.0 < 2 { continue } c.0 += l; c.1 -= h;
                            cand.push((k, p[0], p[1], p[2], o));
                        } }
                        for c in cand { let mut q = ps.clone(); q[i] = c; if bad(&q) { better = Some(q); break 'o } }
                    }
                }
                match better { Some(q) => ps = q, None => break }
            }
            writeln!(out, "least {}: {ps:?}", ps.len()).unwrap();
            let mut a: Option<B> = None;
            for (i, &p) in ps.iter().enumerate() { let b = piece(p).unwrap(); a = Some(match a { None => b, Some(a) => go(p.4, &a, &b, &i.to_string(), &mut out).unwrap() }); }
        }
        // The least document, each bound moved by a step or none.
        "kin" => {
            let base = [(2, (4, 5), (4, 6), (3, 4)), (0, (4, 5), (3, 5), (2, 3)), (0, (3, 4), (1, 6), (0, 4)), (2, (3, 4), (5, 6), (3, 4))];
            let mut a: Option<B> = None;
            let mut kept: Vec<B> = vec![];
            for (i, (k, x, y, z)) in base.into_iter().enumerate() {
                let mut j = |(l, h): (usize, usize)| { let l2 = (l + r.k(4) / 3).saturating_sub(r.k(4) / 3); let h2 = (h + r.k(4) / 3).saturating_sub(r.k(4) / 3); if h2 > l2 { (l2, h2) } else { (l, h) } };
                let (x, y, z) = (j(x), j(y), j(z));
                let k = if r.k(4) == 0 { r.k(3) } else { k };
                let Some(b) = piece((k, x, y, z, BooleanOp::Union)) else { return out };
                kept.push(b.clone());
                a = Some(match a { None => b, Some(a) => go(BooleanOp::Union, &a, &b, &i.to_string(), &mut out).unwrap_or(a) });
            }
            if orders > 0 && out.lines().any(|l| l.starts_with("HELD")) {
                let last = a.map(|a| vol(&a));
                let whole = kept[..3].iter().cloned().reduce(|a, b| topo::union(&a, &b, tol()).ok().and_then(|r| match r { BooleanResult::Body(b) => Some(b.body), _ => None }).unwrap()).unwrap();
                for (w, x, y) in [("a^b", &whole, &kept[3]), ("b^a", &kept[3], &whole)] {
                    let say = |r: Result<BooleanResult<f64>, topo::BooleanError>| match r { Ok(BooleanResult::Body(b)) => format!("ok v {:.6} held {}", vol(&b.body), b.holdings.faces().all(|(_, h)| h.faces().is_some())), Ok(_) => "empty".into(), Err(e) => format!("{e:?}").chars().take(170).collect::<String>() };
                    writeln!(out, "  {w} union {}\n  {w} inter {}\n  {w} minus {}", say(topo::union(x, y, tol())), say(topo::intersect(x, y, tol())), say(topo::subtract(x, y, tol()))).unwrap();
                }
                let mut vs = BTreeMap::new();
                for p in [[0,1,2,3],[2,3,0,1],[2,3,1,0],[0,3,1,2],[3,0,2,1],[1,2,3,0],[0,2,3,1],[3,2,0,1]] {
                    let v = p.iter().map(|&i| Some(kept[i].clone())).reduce(|a, b| topo::union(&a?, &b?, tol()).ok().and_then(|r| match r { BooleanResult::Body(b) => Some(b.body), _ => None })).unwrap().map(|b| vol(&b));
                    vs.entry(v.map_or("refused".into(), |v| format!("{v:.6}"))).or_insert_with(Vec::new).push(p);
                }
                writeln!(out, "  VOLS {last:?} {vs:?}").unwrap();
            }
        }
        // A plate less a groove whose apex is on its top, or a corner of it,
        // and a box on the top, flush with the grooved side.
        "groove" => {
            let plate = boxed((0.75, 1.0), (0.0, 2.0), (0.0, 0.75)).unwrap();
            let foot = [(0.75, 1.25), (1.0, 1.25), (0.75, 1.0), (0.5, 1.25)][(seed % 4) as usize];
            let deep = if seed / 4 % 2 == 0 { (0.5, 1.25) } else { (0.875, 1.25) };
            let Some(g) = along_x(&[(foot.0, 0.25), (foot.1, 0.25), (1.0, 0.75)], deep) else { return out };
            let Some(a) = go(BooleanOp::Subtract, &plate, &g, "a", &mut out) else { return out };
            let y = [(1.0, 1.5), (0.5, 1.0), (0.5, 1.5), (0.0, 1.0), (1.0, 2.0), (0.0, 2.0)][(seed / 8 % 6) as usize];
            let z = [(0.75, 1.0), (0.5, 1.0), (0.5, 0.75), (0.0, 0.75)][(seed / 48 % 4) as usize];
            let b = boxed(if seed / 192 % 2 == 0 { (0.75, 1.0) } else { (1.0, 1.25) }, y, z).unwrap();
            for (k, o) in OPS.into_iter().enumerate() { go(o, &a, &b, &format!("ab{k}"), &mut out); go(o, &b, &a, &format!("ba{k}"), &mut out); }
        }
        // The least document's kin through all six operations, each result
        // against the volume sampled from the pieces themselves.
        "six" => {
            let ps = kin(r);
            let Some(ks) = ps.iter().map(|&p| piece(p)).collect::<Option<Vec<B>>>() else { return out };
            let un = |a: B, b: B| match topo::union(&a, &b, tol()) { Ok(BooleanResult::Body(b)) => Some(b.body), _ => None };
            let Some(a) = un(ks[0].clone(), ks[1].clone()).and_then(|x| un(x, ks[2].clone())) else { writeln!(out, "S noa").unwrap(); return out };
            let b = &ks[3];
            if std::env::var_os("CLS").is_some() { for l in hunt::classes(&a, b) { writeln!(out, "{l} {seed}").unwrap(); } return out; }
            let st = if self_touch(&a).is_empty() { "-" } else { "SELF" };
            let (va, vb, vi) = sampled(&ps);
            if (vol(&a) - va).abs() > 5e-6 { writeln!(out, "S {st} WRONGA {seed} {} {va}", vol(&a)).unwrap(); }
            let mut row = String::new();
            for (w, o, x, y, want) in [("aUb", BooleanOp::Union, &a, b, va + vb - vi), ("bUa", BooleanOp::Union, b, &a, va + vb - vi), ("aIb", BooleanOp::Intersect, &a, b, vi), ("bIa", BooleanOp::Intersect, b, &a, vi), ("a-b", BooleanOp::Subtract, &a, b, va - vi), ("b-a", BooleanOp::Subtract, b, &a, vb - vi)] {
                let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match o { BooleanOp::Union => topo::union(x, y, tol()), BooleanOp::Intersect => topo::intersect(x, y, tol()), BooleanOp::Subtract => topo::subtract(x, y, tol()) }));
                let judge = |v: f64| if (v - want).abs() > 5e-6 { format!("WRONG({v:.5}/{want:.5})") } else { "right".to_owned() };
                let says = match got { Err(_) => "PANIC".to_owned(), Ok(Err(e)) => format!("err:{}", format!("{e:?}").chars().take(400).collect::<String>().replace(' ', "_")), Ok(Ok(BooleanResult::Empty)) => format!("empty-{}", judge(0.0)), Ok(Ok(BooleanResult::Body(r))) => format!("{}{}", judge(vol(&r.body)), if r.holdings.faces().all(|(_, h)| h.faces().is_some()) { "" } else { "-HELD" }) };
                write!(row, " {w}={says}").unwrap();
            }
            writeln!(out, "S {st} {seed}{row}").unwrap();
        }
        // One of the six on the least document (seed 0 to 5), or on six's `orders`.
        "one" => {
            let ps = if orders > 0 { let mut r = R((orders as u64).wrapping_mul(0x1234_5678_9abc_def1) ^ hash("six")); kin(&mut r) } else { [(2, (4, 5), (4, 6), (3, 4), BooleanOp::Union), (0, (4, 5), (3, 5), (2, 3), BooleanOp::Union), (0, (3, 4), (1, 6), (0, 4), BooleanOp::Union), (2, (3, 4), (5, 6), (3, 4), BooleanOp::Union)] };
            let ks: Vec<B> = ps.iter().map(|&p| piece(p).unwrap()).collect();
            let un = |a: &B, b: &B| match topo::union(a, b, tol()) { Ok(BooleanResult::Body(b)) => b.body, _ => panic!() };
            let a = un(&un(&ks[0], &ks[1]), &ks[2]);
            let b = &ks[3];
            eprintln!("PIECES {ps:?}\nA:"); for (f, _) in a.faces() { eprintln!("  {f:?} {}", faced(&a, f)); }
            eprintln!("B:"); for (f, _) in b.faces() { eprintln!("  {f:?} {}", faced(b, f)); }
            eprintln!("=====OP");
            let r = match seed { 0 => topo::union(&a, b, tol()), 1 => topo::union(b, &a, tol()), 2 => topo::intersect(&a, b, tol()), 3 => topo::intersect(b, &a, tol()), 4 => topo::subtract(&a, b, tol()), _ => topo::subtract(b, &a, tol()) };
            match r { Ok(BooleanResult::Body(r)) => writeln!(out, "one {seed} body {} faces", r.body.faces().count()).unwrap(), Ok(_) => writeln!(out, "one {seed} empty").unwrap(), Err(e) => writeln!(out, "one {seed} {e:?}").unwrap() }
        }
        // The least shape, by variants.
        "min" => {
            let low = match seed % 4 {
                0 => along_x(&[(0.0, 0.0), (1.5, 0.0), (1.5, 1.0)], (0.75, 1.0)),
                1 => boxed((0.75, 1.0), (0.0, 1.5), (0.0, 1.0)),
                2 => boxed((0.75, 1.0), (0.0, 1.5), (0.0, 0.75)),
                _ => along_x(&[(0.0, 0.0), (1.5, 0.0), (1.5, 0.75), (1.125, 0.75)], (0.75, 1.0)),
            }.unwrap();
            let high = boxed((1.0, 1.25), (0.5, 1.5), (0.75, 1.5)).unwrap();
            let Some(a) = go(BooleanOp::Union, &low, &high, "a", &mut out) else { return out };
            let y0 = [1.0, 1.125, 1.25, 0.5][(seed / 4 % 4) as usize];
            let z1 = [1.25, 1.0, 1.5, 0.875][(seed / 16 % 4) as usize];
            let b = boxed((0.75, 1.0), (y0, 1.5), (0.75, z1)).unwrap();
            go(BooleanOp::Union, &a, &b, "ab", &mut out);
            go(BooleanOp::Union, &b, &a, "ba", &mut out);
        }
        // Three pieces of the chain's grid.
        "trio" => {
            let step = 0.25;
            let mut a: Option<B> = None;
            for i in 0..3 {
                let mut iv = || { let a = r.k(4); let b = a + 1 + r.k(4 - a); (a as f64 * step, b as f64 * step) };
                let (x, y, z) = (iv(), iv(), iv());
                let b = match r.k(3) {
                    0 => along_x(&[(y.0, z.0), (y.1, z.0), (y.1, z.1)], x),
                    1 => along_x(&[(y.0, z.0), (y.1, z.0), (y.0, z.1)], x),
                    _ => boxed(x, y, z),
                };
                let Some(b) = b else { return out };
                if std::env::var_os("REVIEW_SHOW").is_some() { eprintln!("{i}: x {x:?} y {y:?} z {z:?}\n{:?}", b.faces().map(|(f, _)| faced(&b, f)).collect::<Vec<_>>()); }
                a = Some(match a { None => b, Some(a) => go(BooleanOp::Union, &a, &b, &i.to_string(), &mut out).unwrap_or(a) });
            }
        }
        "chain" => {
            let step = 0.25;
            let mut a: Option<B> = None;
            for i in 0..12 {
                let mut iv = || {
                    let a = r.k(6);
                    let b = a + 1 + r.k(6 - a);
                    (a as f64 * step, b as f64 * step)
                };
                let (x, y, z) = (iv(), iv(), iv());
                let b = match r.k(3) {
                    0 => along_x(&[(y.0, z.0), (y.1, z.0), (y.1, z.1)], x),
                    1 => along_x(&[(y.0, z.0), (y.1, z.0), (y.0, z.1)], x),
                    _ => boxed(x, y, z),
                };
                let Some(b) = b else { return out };
                let o = r.of(&[BooleanOp::Union, BooleanOp::Union, BooleanOp::Union, BooleanOp::Subtract]);
                a = Some(match a {
                    None => b,
                    Some(a) => go(o, &a, &b, &i.to_string(), &mut out).unwrap_or(a),
                });
            }
        }
        // The row's own two documents, by member order and by first vertex.
        "row" => {
            let docs: [Vec<Wd>; 2] = [
                vec![(180.0, 270.0, 0.248, 0.401, (0.5, 1.375)), (270.0, 315.0, 0.775, 0.520, (0.125, 0.375)), (315.0, 405.0, 0.883, 0.627, (0.0, 1.0)), (0.0, 90.0, 0.713, 0.252, (0.875, 1.75))],
                vec![(45.0, 135.0, 0.328, 0.316, (1.375, 1.625)), (315.0, 360.0, 0.415, 0.850, (2.0, 2.25)), (180.0, 225.0, 0.305, 0.425, (1.875, 2.5))],
            ];
            let d = &docs[(seed % 2) as usize];
            let mut p: Vec<usize> = (0..d.len()).collect();
            for i in (1..p.len()).rev() {
                p.swap(i, r.k(i + 1));
            }
            let rots: Vec<usize> = (0..8).map(|_| r.k(3)).collect();
            wedges(d, &rots, &p, &t(&format!("{p:?}{rots:?}").replace(char::is_whitespace, "")), &mut out, orders, &mut R(seed));
        }
        _ => panic!("no family {fam}"),
    }
    out
}
fn kin(r: &mut R) -> [Pr; 4] {
    let base = [(2, (4, 5), (4, 6), (3, 4)), (0, (4, 5), (3, 5), (2, 3)), (0, (3, 4), (1, 6), (0, 4)), (2, (3, 4), (5, 6), (3, 4))];
    base.map(|(k, x, y, z)| {
        let mut j = |(l, h): (usize, usize)| { let l2 = (l + r.k(4) / 3).saturating_sub(r.k(4) / 3); let h2 = (h + r.k(4) / 3).saturating_sub(r.k(4) / 3); if h2 > l2 { (l2, h2) } else { (l, h) } };
        let (x, y, z) = (j(x), j(y), j(z));
        (if r.k(4) == 0 { r.k(3) } else { k }, x, y, z, BooleanOp::Union)
    })
}
/// Volumes of the first three together, of the last, and of what they share.
fn sampled(ps: &[Pr; 4]) -> (f64, f64, f64) {
    // By lengths along z, which are exact, at the middles of narrow strips in y.
    const N: usize = 256;
    let run = |&(k, x, y, z, _): &Pr, s: usize, py: f64| -> Option<(f64, f64)> {
        let (y0, y1, z0, z1) = (y.0 as f64, y.1 as f64, z.0 as f64, z.1 as f64);
        if s < x.0 || s >= x.1 || py < y0 || py > y1 { return None }
        let t = (py - y0) / (y1 - y0);
        Some((z0, match k { 0 => z0 + t * (z1 - z0), 1 => z0 + (1.0 - t) * (z1 - z0), _ => z1 }))
    };
    let length = |mut v: Vec<(f64, f64)>| { v.sort_by(|a, b| a.partial_cmp(b).unwrap()); let (mut at, mut l) = (f64::MIN, 0.0); for (a, b) in v { let a = a.max(at); if b > a { l += b - a; at = b; } } l };
    let (mut a, mut b, mut u) = (0.0, 0.0, 0.0);
    for s in 0..8 { for m in 0..8 * N {
        let py = (m as f64 + 0.5) / N as f64;
        let of = |ps: &[Pr]| length(ps.iter().filter_map(|p| run(p, s, py)).collect());
        a += of(&ps[..3]); b += of(&ps[3..]); u += of(&ps[..]);
    } }
    let c = 0.25 * 0.25 * 0.25 / N as f64;
    (a * c, b * c, (a + b - u) * c)
}
type Pr = (usize, (usize, usize), (usize, usize), (usize, usize), BooleanOp);
fn piece((k, x, y, z, _): Pr) -> Option<B> {
    let f = |p: (usize, usize)| (p.0 as f64 * 0.25, p.1 as f64 * 0.25);
    let (x, y, z) = (f(x), f(y), f(z));
    match k {
        0 => along_x(&[(y.0, z.0), (y.1, z.0), (y.1, z.1)], x),
        1 => along_x(&[(y.0, z.0), (y.1, z.0), (y.0, z.1)], x),
        _ => boxed(x, y, z),
    }
}
/// Whether some step of `ps` leaves a holding that refuses.
fn bad(ps: &[Pr]) -> bool {
    let (mut a, mut out): (Option<B>, _) = (None, String::new());
    for &p in ps {
        let Some(b) = piece(p) else { return false };
        a = Some(match a { None => b, Some(a) => op(p.4, &a, &b, "x", &mut out, 0, &mut R(0)).unwrap_or(a) });
    }
    out.contains("HELD")
}
type Wd = (f64, f64, f64, f64, (f64, f64));
fn wedges(ws: &[Wd], rots: &[usize], p: &[usize], tag: &str, out: &mut String, orders: usize, r: &mut R) {
    if std::env::var_os("REVIEW_SHOW").is_some() {
        eprintln!("{tag} order {p:?} rots {rots:?}\n{ws:#?}");
    }
    let one = |i: usize| {
        let (a, b, q1, q2, x) = ws[i];
        let at = |d: f64, l: f64| {
            let t = d.to_radians();
            let s = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
            (2.0 + l * s(t.cos()), 1.0 + l * s(t.sin()))
        };
        let mut tri = vec![(2.0, 1.0), at(a, q1), at(b, q2)];
        tri.rotate_left(rots[i % rots.len()] % 3);
        along_x(&tri, x)
    };
    let mut acc: Option<B> = None;
    for &i in p {
        let Some(w) = one(i) else { return };
        acc = match acc {
            None => Some(w),
            Some(a) => op(BooleanOp::Union, &a, &w, &format!("{tag}+{i}"), out, orders, r),
        };
        if acc.is_none() {
            return;
        }
    }
    let lumps = acc.unwrap();
    let mut slab = vec![(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
    slab.rotate_left(rots[0] % 4);
    let Some(slab) = along_x(&slab, (-1.0, 5.0)) else { return };
    for o in OPS {
        op(o, &lumps, &slab, &format!("{tag}ls"), out, orders, r);
        op(o, &slab, &lumps, &format!("{tag}sl"), out, orders, r);
    }
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (fam, from, to) = (a[1].clone(), a[2].parse::<u64>().unwrap(), a[3].parse::<u64>().unwrap());
    let orders: usize = a.get(4).map_or(0, |s| s.parse().unwrap());
    std::panic::set_hook(Box::new(|_| {}));
    let hs: Vec<_> = (0..4)
        .map(|w| {
            let fam = fam.clone();
            std::thread::Builder::new()
                .stack_size(256 << 20)
                .spawn(move || {
                    (from..to)
                        .filter(|s| s % 4 == w)
                        .map(|s| {
                            let t = std::time::Instant::now();
                            let d = std::panic::catch_unwind(|| doc(&fam, s, orders));
                            print!("{}", d.unwrap_or_else(|_| format!("{fam}/{s} DOCPANIC\n")));
                            if t.elapsed().as_secs() > 4 {
                                eprintln!("SLOW {fam}/{s} {}s", t.elapsed().as_secs());
                            }
                        })
                        .for_each(drop)
                })
                .unwrap()
        })
        .collect();
    for h in hs {
        h.join().unwrap();
    }
}
