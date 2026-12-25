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
        Ok(Err(e)) => format!("ERR {}", said(e)),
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
            let vol = topo::mass_properties_structural(&bb.body, tol()).map_or(f64::NAN, |m| m.volume);
            format!("BODY {:08x}/{:08x} n{} f{} r{} V{vol:.6} U{}S{}D{}", hash(cells) >> 32, hash(counts) >> 32, bb.body.faces().map(|f| f.1.surface).collect::<std::collections::BTreeSet<_>>().len(), bb.body.faces().count(), bb.body.faces().map(|f| f.1.rings.len()).sum::<usize>(), bb.naming.uncut.len(), bb.naming.substituted.len(), bb.naming.discards.len())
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
        // Prints on, in and flush with a plate, stacked and turned as one.
        "plate" | "round" => {
            let round = fam == "round";
            let c = 0.25;
            let th = r.of(&[0.0, 0.0, 0.3, 0.7853981633974483, 1.234]);
            let (s, k) = f64::sin_cos(th);
            let (s, k) = if th == 0.0 { (0.0, 1.0) } else { (s, k) };
            let at = move |p: (f64, f64)| (p.0 * k - p.1 * s, p.0 * s + p.1 * k);
            let lo = r.of(&[0.5, 1.0, 1.0]);
            let hi = lo + r.of(&[0.5, 1.0]);
            let up = r.k(3) == 0; // a second level inside the lump
            let piece = |r: &mut R, o: (f64, f64)| -> Option<B> {
                let (x, y) = (o.0 + c * r.k(9) as f64, o.1 + c * r.k(9) as f64);
                let (w, h) = (c * (1 + r.k(4)) as f64, c * (1 + r.k(4)) as f64);
                let z = if up && r.k(2) == 0 { (lo - 0.25, lo) } else { (lo, hi) };
                if round && r.k(2) == 0 {
                    let n = 2 + r.k(3);
                    let d = fin(st::cylinder_of_arcs_at(n, r.of(&[0.25, 0.5, 0.75]), Point2::new(0.0, 0.0), z.0, z.1 - z.0, tol()))?;
                    let (cx, cy) = at((x, y));
                    return turned(&d, Vec3::new(0.0, 0.0, 1.0), th + r.of(&[0.0, 0.7853981633974483, 0.5]), Vec3::new(cx, cy, 0.0));
                }
                let mut p = match r.k(5) {
                    0 => vec![(x, y), (x + w, y), (x + w, y + h), (x, y + h)],
                    1 => vec![(x, y), (x + w, y), (x, y + h)],
                    2 => vec![(x + w, y), (x + w, y + h), (x, y + h)],
                    3 => vec![(x, y - h), (x + w, y), (x, y + h), (x - w, y)],
                    _ => vec![(x, y), (x + w, y - h), (x + w, y + h)],
                };
                let l = p.len();
                p.rotate_left(r.k(l));
                poly(&p.into_iter().map(at).collect::<Vec<_>>(), z)
            };
            let n = 3 + r.k(5);
            let ps: Vec<B> = (0..n).filter_map(|_| piece(r, (0.0, 0.0))).collect();
            let sz = r.of(&[(-1.0, 3.5), (0.0, 2.0), (0.5, 1.75), (0.25, 3.0)]);
            let plate = {
                let q = [(sz.0, sz.0), (sz.1, sz.0), (sz.1, sz.1), (sz.0, sz.1)];
                poly(&q.map(at), (r.of(&[-1.0, 0.0]), r.of(&[1.0, 1.0, lo])))
            };
            let Some(mut plate) = plate else { return out };
            if r.k(2) == 0 {
                for i in 0..1 + r.k(2) {
                    let (x, y) = (c * r.k(8) as f64, c * r.k(8) as f64);
                    let (w, h) = (c * (1 + r.k(4)) as f64, c * (1 + r.k(4)) as f64);
                    let q = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
                    let Some(q) = poly(&q.map(at), (-2.0, 3.0)) else { continue };
                    if let Some(p) = go(BooleanOp::Subtract, &plate, &q, &format!("hole{i}"), &mut out) { plate = p; }
                }
            }
            for rev in [false, true] {
                let mut a: Option<B> = None;
                let mut idx: Vec<usize> = (0..ps.len()).collect();
                if rev { idx.reverse(); }
                for i in idx {
                    a = match a {
                        None => Some(ps[i].clone()),
                        Some(a) => Some(go(BooleanOp::Union, &a, &ps[i], &format!("r{rev}u{i}"), &mut out).unwrap_or(a)),
                    };
                }
                let Some(a) = a else { return out };
                for o in OPS {
                    let x = go(o, &a, &plate, &format!("r{rev}ap"), &mut out);
                    go(o, &plate, &a, &format!("r{rev}pa"), &mut out);
                    // The result met again by the lump and a turned plate.
                    if let Some(x) = x {
                        go(BooleanOp::Subtract, &plate, &x, &format!("r{rev}{o:?}p-x"), &mut out);
                        go(BooleanOp::Union, &x, &ps[0], &format!("r{rev}{o:?}x+0"), &mut out);
                    }
                }
            }
        }
        // Frames, each with its corners inside the sides of the hole round
        // it, on a plate: a ring whose every vertex is on the division.
        "inset" => {
            let th = r.of(&[0.0, 0.0, 0.3, 1.1]);
            let sides = r.of(&[3usize, 4, 4, 5]);
            let depth = 2 + r.k(2);
            let (lo, hi) = (1.0, r.of(&[1.5, 2.0]));
            let vs = |p: &Vec<(f64, f64)>, f: &dyn Fn(usize) -> f64| -> Vec<(f64, f64)> {
                (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); let t = f(i); (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1)) }).collect()
            };
            let ngon = |h: f64| -> Vec<(f64, f64)> { (0..sides).map(|j| { let t = th + core::f64::consts::TAU * j as f64 / sides as f64; (h * t.cos(), h * t.sin()) }).collect() };
            let mut hole = ngon(1.5);
            let outer = ngon(2.0);
            let mut parts: Vec<B> = Vec::new();
            let notch = r.k(3) == 0;
            let mut o = outer;
            for d in 0..=depth {
                let mut a = o.clone();
                a.rotate_left(r.k(sides));
                let Some(mut f) = poly(&a, (lo, hi)) else { return out };
                if d < depth {
                    let mut q = hole.clone();
                    q.rotate_left(r.k(sides));
                    let Some(h) = poly(&q, (0.0, 3.0)) else { return out };
                    let Some(x) = go(BooleanOp::Subtract, &f, &h, &format!("frame{d}"), &mut out) else { return out };
                    f = x;
                    if notch && d == 0 {
                        // Open the frame on one side, to a notch.
                        let Some(c) = boxed((-3.0, -0.4), (-3.0, 3.0), (0.0, 3.0)) else { return out };
                        let Some(x) = go(BooleanOp::Subtract, &f, &c, "open", &mut out) else { return out };
                        f = x;
                    }
                }
                if d == 0 || r.k(5) != 0 { parts.push(f); }
                // The next frame's corners inside this hole's sides, and its
                // hole a shrunken copy.
                let ts: Vec<f64> = (0..sides).map(|_| r.of(&[0.5, 0.5, 0.3, 0.62])).collect();
                o = vs(&hole, &|i| ts[i]);
                if let Ok(j) = std::env::var("REVIEW_JIT") {
                    let j: f64 = j.parse().unwrap();
                    for p in &mut o { p.0 += r.u(-j, j); p.1 += r.u(-j, j); }
                }
                let (cx, cy) = o.iter().fold((0.0, 0.0), |c, p| (c.0 + p.0 / sides as f64, c.1 + p.1 / sides as f64));
                let k = r.of(&[0.6, 0.75]);
                hole = o.iter().map(|p| (cx + k * (p.0 - cx), cy + k * (p.1 - cy))).collect();
                if d + 1 == depth && r.k(3) == 0 {
                    // Last, a disc whose three or four arcs meet on the sides.
                    if sides == 4 && ts.iter().all(|&t| t == 0.5) {
                        let rad = (o[0].0 - cx).hypot(o[0].1 - cy);
                        if let Some(c) = fin(st::cylinder_of_arcs_at(4, rad * 1.0, Point2::new(0.0, 0.0), lo, hi - lo, tol()))
                            && let Some(c) = turned(&c, Vec3::new(0.0, 0.0, 1.0), (o[0].1 - cy).atan2(o[0].0 - cx), Vec3::new(cx, cy, 0.0)) { parts.push(c); break; }
                    }
                }
            }
            let zt = r.of(&[1.0, 1.0, hi]);
            let w = r.of(&[3.0, 1.2]);
            let Some(plate) = boxed((-w, 3.0), (-3.0, w), (r.of(&[0.0, 0.5]), zt)) else { return out };
            let swap = |b: bool, r: &mut R, n: usize| -> Vec<usize> { let mut p: Vec<usize> = (0..n).collect(); if b { for i in (1..n).rev() { p.swap(i, r.k(i + 1)); } } p };
            for (k, name) in ["rfalse", "rtrue"].iter().enumerate() {
                let mut a: Option<B> = None;
                for i in swap(k == 1, r, parts.len()) {
                    a = match a {
                        None => Some(parts[i].clone()),
                        Some(a) => Some(match go(BooleanOp::Union, &a, &parts[i], &format!("{name}u{i}"), &mut out) { Some(x) => x, None => return out }),
                    };
                }
                let Some(a) = a else { return out };
                for o in OPS {
                    go(o, &a, &plate, &format!("{name}ap"), &mut out);
                    go(o, &plate, &a, &format!("{name}pa"), &mut out);
                }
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
        // One wedge document (`REVIEW_DOC` its seed), united in drawn orders
        // from drawn corners.
        "perm" => {
            let of: u64 = std::env::var("REVIEW_DOC").unwrap().parse().unwrap();
            let mut g = R(of.wrapping_mul(0x1234_5678_9abc_def1) ^ hash("wedge"));
            let n = 3 + g.k(3);
            let mut ws = Vec::new();
            for _ in 0..n {
                let a = 45.0 * g.k(8) as f64;
                let b = a + g.of(&[45.0, 45.0, 90.0]);
                let (q1, q2) = (g.u(0.2, 0.9), g.u(0.2, 0.9));
                let x0 = g.k(12) as f64 / 4.0;
                ws.push((a, b, q1, q2, (x0, x0 + 0.25 * (1 + g.k(4)) as f64)));
            }
            let mut p: Vec<usize> = (0..n).collect();
            for i in (1..n).rev() {
                p.swap(i, r.k(i + 1));
            }
            let rots: Vec<usize> = (0..8).map(|_| r.k(3)).collect();
            wedges(&ws, &rots, &p, &t(&format!("{of}{p:?}{rots:?}").replace(char::is_whitespace, "")), &mut out, orders, &mut R(seed));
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
