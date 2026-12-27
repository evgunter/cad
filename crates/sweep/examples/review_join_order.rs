//! REVIEW probe (PR 11156, never merged): random and exhaustive documents, one
//! line each, so that two trees' answers can be compared by `diff`.
//! `review_join_order <family> <from> <to> [orders]`
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use sweep::test_support as st;
use topo::construction::Construct as _;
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
fn arm(o: Option<Vec<usize>>) { topo::join_segments_in_order(o); }
/*ARM*/
fn op(o: BooleanOp, a: &B, b: &B, tag: &str, out: &mut String, orders: usize, r: &mut R) -> Option<B> {
    let run = || {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| match o {
            BooleanOp::Union => topo::union(a, b, tol()),
            BooleanOp::Intersect => topo::intersect(a, b, tol()),
            BooleanOp::Subtract => topo::subtract(a, b, tol()),
        }))
    };
    let show = |x: &std::thread::Result<Result<BooleanResult<f64>, topo::BooleanError>>| match x {
        Err(_) => "PANIC".to_owned(),
        Ok(Err(e)) => { if std::env::var_os("RAW").is_some() { eprintln!("RAW {tag} {o:?} {e:?}\nSAYS {e}"); } format!("ERR {}", said(e)) }
        Ok(Ok(BooleanResult::Empty)) => "EMPTY".to_owned(),
        Ok(Ok(BooleanResult::Body(bb))) => {
            let s = shape(bb, [a, b]);
            if std::env::var("REVIEW_FULL").is_ok_and(|t| tag.ends_with(&t)) {
                eprintln!("FULL {tag} {o:?} kind {:?}\n{}", bb.kind, s.replace(';', "\n"));
                let mut on: BTreeMap<_, Vec<String>> = BTreeMap::new();
                for (k, f) in bb.body.faces() {
                    on.entry(f.surface).or_default().push(faced(&bb.body, k));
                }
                let mut on: Vec<_> = on.into_values().map(|mut v| { v.sort(); v }).filter(|v| v.len() > 1).collect();
                on.sort();
                eprintln!("RECORDS {on:#?}");
            }
            let (cells, counts) = s.rsplit_once(" [").unwrap();
            if tag.ends_with("ls") || tag.ends_with("sl") {
                let v = topo::mass_properties(&bb.body, tol(), fx::pinned_resolution(tol())).map(|m| m.enclosure.volume);
                return format!("BODY {:08x} vol {v:?}", hash(&s) >> 32);
            }
            if std::env::var("REVIEW_VOL").is_ok_and(|t| t.split(',').any(|t| tag == t)) {
                let v = topo::mass_properties(&bb.body, tol(), fx::pinned_resolution(tol())).map(|m| m.enclosure.volume);
                eprintln!("VOL {tag} {o:?} {v:?} edges {} vertices {} solids {} rings {}", bb.body.edges().count(), bb.body.vertices().count(), bb.body.solids().count(), bb.body.faces().map(|f| f.1.rings.len()).sum::<usize>());
            }
            format!("BODY {:08x}/{:08x} n{} f{} r{}", hash(cells) >> 32, hash(counts) >> 32, bb.body.faces().map(|f| f.1.surface).collect::<std::collections::BTreeSet<_>>().len(), bb.body.faces().count(), bb.body.faces().map(|f| f.1.rings.len()).sum::<usize>())
        }
    };
    let got = run();
    let base = show(&got);
    writeln!(out, "{tag} {o:?} {base}").unwrap();
    if orders > 0
        && let Ok(Ok(Some(sites))) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            fx::boolean_segment_sites(o, a, b, tol()).map(|s| s.map(|(_, s)| s.len()))
        }))
        && {
            if std::env::var_os("REVIEW_SHOW").is_some() {
                eprintln!("SITES {tag} {o:?} {sites}");
            }
            sites > 1
        }
    {
        for _ in 0..orders {
            let mut p: Vec<usize> = (0..sites).collect();
            for i in (1..sites).rev() {
                p.swap(i, r.k(i + 1));
            }
            arm(Some(p.clone()));
            let x = run();
            arm(None);
            let s = show(&x);
            if s != base {
                writeln!(out, "ORDER {tag} {o:?} {p:?} of {base} gives {s}").unwrap();
            }
        }
    }
    match got {
        Ok(Ok(BooleanResult::Body(bb))) => Some(bb.body),
        _ => None,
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
/// `b` with every straight edge parted at each end of another that lies along
/// it over some length, and how many splits that took.
fn parted(b: &B) -> (Option<B>, usize) {
    let mut body = b.clone().into_body();
    let mut n = 0;
    loop {
        let mut all = Vec::new();
        for (k, _) in body.edges() {
            let (u, v) = body.edge_vertices(k).unwrap();
            let at = |w| topo::readback::vertex_point(&body, w).unwrap();
            let curve = body.get_curve_geom(body.get_edge(k).unwrap().curve).unwrap();
            let Some(c) = curve.certified() else { continue };
            if c.carrier().as_line().is_some() { all.push((k, at(u), at(v), c.params())); }
        }
        let mut cut = None;
        'find: for &(e, p, q, (t0, t1)) in &all {
            let d = q - p;
            let l = d.norm();
            for &(f, a, c, _) in &all {
                if e == f { continue; }
                let along = |x: Point3<f64>| ((x - p).dot(d) / (l * l), (x - p).cross(d).norm() / l);
                let ((sa, oa), (sc, oc)) = (along(a), along(c));
                let (lo, hi) = (sa.min(sc).max(0.0), sa.max(sc).min(1.0));
                if oa > 1e-10 || oc > 1e-10 || (hi - lo) * l < 1e-7 { continue; }
                for s in [sa, sc] {
                    if s * l > 1e-7 && (1.0 - s) * l > 1e-7 { cut = Some((e, t0 + (t1 - t0) * s)); break 'find; }
                }
            }
        }
        let Some((e, t)) = cut else { break };
        if let Err(e) = body.split_edge(e, t, tol()) { eprintln!("SPLIT {e:?}"); return (None, n); }
        n += 1;
    }
    use topo::{Cell, CensusContact as C};
    let mut pairs: Vec<(Cell, Cell)> = Vec::new();
    topo::PROBE_JOINABLE.store(true, std::sync::atomic::Ordering::Relaxed);
    let mut done = Err("no round".to_owned());
    for _ in 0..12 {
        let built = topo::Built::of(body.clone()).recording(fx::records(&body, pairs.iter().copied()));
        match topo::finish(built, tol()) {
            Ok(b) => { done = Ok(b); break; }
            Err(e) => {
                done = Err(format!("{e:?}"));
                let mut more = false;
                for f in e.into_findings() {
                    let topo::ValidationError::UnrecordedContact { contact, .. } = f else { continue };
                    let pair = match contact {
                        C::VertexVertex { a, b } => (Cell::Vertex(a), Cell::Vertex(b)),
                        C::VertexOnEdge { vertex, edge } => (Cell::Vertex(vertex), Cell::Edge(edge)),
                        C::EdgeEdgeOverlap { a, b } | C::EdgeEdgeCross { a, b, .. } => (Cell::Edge(a), Cell::Edge(b)),
                        C::VertexOnFace { vertex, face } => (Cell::Vertex(vertex), Cell::Face(face)),
                        C::EdgeFaceOverlap { edge, face } => (Cell::Edge(edge), Cell::Face(face)),
                        _ => continue,
                    };
                    if !pairs.contains(&pair) { pairs.push(pair); more = true; }
                }
                if !more { break; }
            }
        }
    }
    topo::PROBE_JOINABLE.store(false, std::sync::atomic::Ordering::Relaxed);
    match done { Ok(b) => (Some(b), n), Err(e) => { eprintln!("FINISH {:.900}", e); (None, n) } }
}
type Wd = (f64, f64, f64, f64, (f64, f64));
fn wedges(ws: &[Wd], rots: &[usize], p: &[usize], tag: &str, out: &mut String, orders: usize, r: &mut R) {
    writeln!(out, "WS {tag} {p:?} {ws:?}").unwrap();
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
    let mut lumps = acc.unwrap();
    let (cut, n) = parted(&lumps);
    writeln!(out, "PARTS {tag} {n} {}", if cut.is_some() { "ok" } else { "REFUSED" }).unwrap();
    if std::env::var_os("PART").is_some() { let Some(cut) = cut else { return }; lumps = cut; }
    let mut slab = vec![(-1.0, -0.5), (5.0, -0.5), (5.0, 1.0), (-1.0, 1.0)];
    slab.rotate_left(rots[0] % 4);
    let Some(slab) = along_x(&slab, (-1.0, 5.0)) else { return };
    for o in OPS {
        op(o, &lumps, &slab, &format!("{tag}ls"), out, orders, r);
        op(o, &slab, &lumps, &format!("{tag}sl"), out, orders, r);
    }
}
fn rows(orders: usize) -> String {
    let mut out = String::new();
    let c1609 = [(180.0, 225.0, 0.6086, 0.6581, (0.875, 2.125)), (225.0, 270.0, 0.8429, 0.5039, (1.875, 2.0)), (0.0, 90.0, 0.6957, 0.6667, (0.875, 2.125)), (90.0, 135.0, 0.3205, 0.3174, (1.25, 2.375)), (90.0, 180.0, 0.2636, 0.2801, (1.875, 2.25))];
    let c623 = [(90.0, 180.0, 0.6928, 0.6954, (1.0, 2.25)), (270.0, 360.0, 0.3244, 0.6109, (0.75, 1.125)), (0.0, 90.0, 0.7801, 0.5404, (1.25, 1.75)), (135.0, 225.0, 0.2893, 0.6999, (2.0, 2.875)), (315.0, 360.0, 0.3596, 0.5627, (1.625, 2.25))];
    for (tag, ws, rots) in [("c1609/", c1609, [2, 2, 0, 1, 2]), ("c623/", c623, [1, 1, 1, 1, 2])] {
        for turn in 0..4 { let mut r = rots.to_vec(); r[0] += 0; let _ = turn; if turn == 0 { wedges(&ws, &r, &[0, 1, 2, 3, 4], tag, &mut out, orders, &mut R(7)); } }
    }
    let diamond = |h: f64| poly(&[(h, 0.0), (0.0, h), (-h, 0.0), (0.0, -h)], (1.0, 2.0)).unwrap();
    let mut r = R(11);
    let frame = op(BooleanOp::Subtract, &diamond(2.0), &poly(&[(1.5, 0.0), (0.0, 1.5), (-1.5, 0.0), (0.0, -1.5)], (0.5, 2.5)).unwrap(), "frame", &mut out, 0, &mut r).unwrap();
    let plug = boxed((-0.75, 0.75), (-0.75, 0.75), (1.0, 2.0)).unwrap();
    for (w, a, b) in [("fp", &frame, &plug), ("pf", &plug, &frame)] {
        let Some(lump) = op(BooleanOp::Union, a, b, &format!("{w} lump"), &mut out, 0, &mut r) else { continue };
        for (z, name) in [((0.0, 1.0), "stands"), ((0.5, 2.0), "flush")] {
            let plate = boxed((-3.0, 3.0), (-3.0, 3.0), z).unwrap();
            for o in OPS {
                op(o, &lump, &plate, &format!("{w} {name} lump-plate"), &mut out, orders, &mut r);
                op(o, &plate, &lump, &format!("{w} {name} plate-lump"), &mut out, orders, &mut r);
            }
        }
    }
    out
}
/// A square hole of half side 1.5 in a frame, and a plug in it with `n` corners on the hole's sides.
fn touches() -> String {
    let mut out = String::new();
    let mut r = R(3);
    let sq = |h: f64| poly(&[(h, 0.0), (0.0, h), (-h, 0.0), (0.0, -h)], (1.0, 2.0)).unwrap();
    let frame = op(BooleanOp::Subtract, &sq(2.0), &poly(&[(1.5, 0.0), (0.0, 1.5), (-1.5, 0.0), (0.0, -1.5)], (0.5, 2.5)).unwrap(), "frame", &mut out, 0, &mut r).unwrap();
    let c = [(0.75, 0.75), (-0.75, 0.75), (-0.75, -0.75), (0.75, -0.75)];
    for n in 0..=4 {
        let p: Vec<_> = c.iter().enumerate().map(|(i, &(x, y))| if i < n { (x, y) } else { (0.5 * x, 0.5 * y) }).collect();
        let plug = poly(&p, (1.0, 2.0)).unwrap();
        let Some(lump) = op(BooleanOp::Union, &frame, &plug, &format!("touch{n} lump"), &mut out, 0, &mut r) else { continue };
        for (z, name) in [((0.0, 1.0), "stands"), ((0.5, 2.0), "flush")] {
            let plate = boxed((-3.0, 3.0), (-3.0, 3.0), z).unwrap();
            for o in OPS {
                op(o, &lump, &plate, &format!("touch{n} {name} ls"), &mut out, 0, &mut r);
                op(o, &plate, &lump, &format!("touch{n} {name} sl"), &mut out, 0, &mut r);
            }
        }
    }
    out
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let (fam, from, to) = (a[1].clone(), a[2].parse::<u64>().unwrap(), a[3].parse::<u64>().unwrap());
    let orders: usize = a.get(4).map_or(0, |s| s.parse().unwrap());
    if fam == "touches" { std::panic::set_hook(Box::new(|_| {})); print!("{}", touches()); return; }
    if fam == "rows" { std::panic::set_hook(Box::new(|_| {})); let n = orders; let t = std::thread::Builder::new().stack_size(256 << 20).spawn(move || rows(n)).unwrap(); print!("{}", t.join().unwrap()); return; }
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
