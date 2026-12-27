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
    // `REVIEW_ARM=<tag end>:<turn>`: that one step joins its segments from another start.
    let turn = std::env::var("REVIEW_ARM").ok().and_then(|v| {
        let (t, n) = v.split_once(':')?;
        tag.ends_with(t).then(|| n.parse::<usize>().unwrap())
    });
    if let Some(turn) = turn
        && let Ok(Some((_, sites))) = fx::boolean_segment_sites(o, a, b, tol())
    {
        let n = sites.len();
        arm(Some((0..n).map(|i| (i + turn) % n).collect()));
    }
    // `REVIEW_ORDER=<tag end> <op>:<i,j,...>`: that one operation in this order.
    if let Ok(v) = std::env::var("REVIEW_ORDER")
        && let Some((t, p)) = v.split_once(':')
        && format!("{tag} {o:?}").ends_with(t)
    {
        arm(Some(p.split(',').map(|i| i.trim().parse().unwrap()).collect()));
        eprintln!("ARMED {tag} {o:?}");
    }
    let got = run();
    arm(None);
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
    if std::env::var("REVIEW_VOL").is_ok_and(|t| tag.ends_with(&t))
        && let Ok(Ok(BooleanResult::Body(bb))) = &got
    {
        eprintln!("VOL {tag} {o:?} {:?} structural {:?}", topo::mass_properties(&bb.body, tol(), fx::pinned_resolution(tol())).map(|m| m.enclosure.volume), topo::mass_properties_structural(&bb.body, tol()).map(|m| m.volume));
    }
    match got {
        Ok(Ok(BooleanResult::Body(bb))) => Some(bb.body),
        _ => None,
    }
}
fn boxed(x: (f64, f64), y: (f64, f64), z: (f64, f64)) -> Option<B> {
    fin(fx::brick::<f64>(x, y, z, tol()))
}
#[allow(dead_code)]
fn poly(p: &[(f64, f64)], z: (f64, f64)) -> Option<B> {
    if std::env::var_os("REVIEW_SHOW").is_some() { eprintln!("PRISM {p:?} z {z:?}"); }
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
type P2 = (f64, f64);
/// A prism over a profile of (corner, bulge of the leg that leaves it).
fn arcs(p: &[(P2, f64)], z: P2) -> Option<B> {
    if std::env::var_os("REVIEW_SHOW").is_some() { eprintln!("PRISM {p:?} z {z:?}"); }
    let v = p.iter().map(|&((x, y), b)| (Point2::new(x, y), b)).collect();
    std::panic::catch_unwind(|| fin(st::prism_at(v, z.0, z.1 - z.0, tol()))).ok().flatten()
}
fn vol(b: &B) -> f64 {
    topo::mass_properties_structural(b, tol()).map(|m| m.volume).unwrap_or_else(|_| {
        topo::mass_properties(b, tol(), fx::pinned_resolution(tol())).map_or(f64::NAN, |m| m.enclosure.volume)
    })
}
struct Go<'a> {
    t: String,
    out: &'a mut String,
    orders: usize,
    r: R,
}
impl Go<'_> {
    fn one(&mut self, o: BooleanOp, a: &B, b: &B, s: &str) -> Option<B> {
        op(o, a, b, &format!("{}/{s}", self.t), self.out, self.orders, &mut self.r)
    }
    /// The six operations of a pair, their volumes held to each other.
    fn six(&mut self, a: &B, b: &B, s: &str) -> [Option<B>; 3] {
        let [ab, ba] = [(a, b, "ab"), (b, a, "ba")].map(|(x, y, w)| {
            OPS.map(|o| {
                let got = self.one(o, x, y, &format!("{s}{w}"));
                let line = self.out.lines().rev().find(|l| !l.starts_with("ORDER")).unwrap_or("").to_owned();
                let v = got.as_ref().map(vol).or(line.ends_with("EMPTY").then_some(0.0));
                (got, v)
            })
        });
        let (va, vb) = (vol(a), vol(b));
        let mut bad = |what: &str, l: f64, r: f64| {
            if (l - r).abs() > 2e-5 {
                writeln!(self.out, "VOLBAD {}/{s} {what} {l} {r}", self.t).unwrap();
            }
        };
        for (k, (x, y)) in [(&ab, (va, vb)), (&ba, (vb, va))].into_iter().enumerate() {
            let [u, i, d] = [x[0].1, x[1].1, x[2].1];
            if let (Some(u), Some(i)) = (u, i) { bad(&format!("U+I{k}"), u + i, y.0 + y.1); }
            if let (Some(d), Some(i)) = (d, i) { bad(&format!("D+I{k}"), d + i, y.0); }
            if let (Some(d), Some(u)) = (d, u) { bad(&format!("U-D{k}"), u - d, y.1); }
        }
        for k in 0..2 {
            if let (Some(x), Some(y)) = (ab[k].1, ba[k].1) { bad("swap", x, y); }
        }
        ab.map(|x| x.0)
    }
}
fn lerp(a: P2, b: P2, t: f64) -> P2 {
    (a.0 + t * (b.0 - a.0), a.1 + t * (b.1 - a.1))
}
fn doc(fam: &str, seed: u64, orders: usize) -> String {
    let mut out = String::new();
    body(fam, seed, orders, &mut out);
    out
}
fn body(fam: &str, seed: u64, orders: usize, out: &mut String) -> Option<()> {
    let mut rr = R(seed.wrapping_mul(0x9234_5678_9abc_def1) ^ hash(fam) ^ 5);
    let r = &mut rr;
    let mut go = Go { t: format!("{fam}/{seed}"), out, orders, r: R(seed ^ 991) };
    let th = r.of(&[0.0, 0.0, 0.3, 1.1]);
    let (s, c) = f64::sin_cos(th);
    let at = move |p: P2| if th == 0.0 { p } else { (p.0 * c - p.1 * s, p.0 * s + p.1 * c) };
    match fam {
        // Frames and plugs whose sides are arcs and lines, flush with, standing
        // on or crossing a plate.
        "arcplug" => {
            let n = 3 + r.k(3);
            let gon = |h: f64, a: f64| -> Vec<P2> { (0..n).map(|j| { let t = a + core::f64::consts::TAU * j as f64 / n as f64; at((h * t.cos(), h * t.sin())) }).collect() };
            let hole = gon(1.5, 0.0);
            let hb: Vec<f64> = (0..n).map(|_| r.of(&[0.0, 0.0, 0.0, 0.08, -0.06])).collect();
            let (lo, hi) = (1.0, r.of(&[1.5, 2.0]));
            let outer: Vec<_> = gon(2.4, 0.1).into_iter().map(|p| (p, r.of(&[0.0, 0.0, 0.1]))).collect();
            let f = arcs(&outer, (lo, hi))?;
            let h = arcs(&hole.iter().copied().zip(hb.iter().copied()).collect::<Vec<_>>(), (0.0, 3.0))?;
            let frame = go.one(BooleanOp::Subtract, &f, &h, "frame")?;
            // The plug's corners on the hole's sides: on a chord, or on its arc
            // at the middle.
            let on = |i: usize, t: f64| { let (a, b) = (hole[i], hole[(i + 1) % n]); let m = lerp(a, b, if hb[i] == 0.0 { t } else { 0.5 }); (m.0 + hb[i] * (b.1 - a.1) / 2.0, m.1 - hb[i] * (b.0 - a.0) / 2.0) };
            let mut plug: Vec<(P2, f64)> = (0..n).map(|i| (on(i, r.of(&[0.5, 0.5, 0.3, 0.62])), r.of(&[0.0, 0.0, 0.1, -0.1, 0.15]))).collect();
            let k = r.k(n);
            plug.rotate_left(k);
            if std::env::var_os("REVIEW_SHOW").is_some() { eprintln!("hole {hole:?} bulges {hb:?} plug {plug:?} z {lo} {hi} outer {outer:?}"); }
            let mut parts = vec![frame, arcs(&plug, (lo, hi))?];
            if r.k(3) == 0 {
                // A hole in the plug, its corners on the plug's straight sides or off.
                let q: Vec<_> = (0..n).map(|i| (lerp((0.0, 0.0), plug[i].0, r.of(&[0.5, 0.6])), 0.0)).collect();
                let q = arcs(&q, (0.0, 3.0))?;
                parts[1] = go.one(BooleanOp::Subtract, &parts[1].clone(), &q, "bore")?;
            }
            if r.k(2) == 0 { parts.swap(0, 1); }
            let lump = go.one(BooleanOp::Union, &parts[0], &parts[1], "u")?;
            let w = r.of(&[3.0, 3.0, 1.2, 0.0]);
            let z = r.of(&[(0.5, hi), (0.5, hi), (0.0, 1.0), (0.5, 1.25)]);
            let plate = poly(&[(-3.0, -3.0), (w, -3.0), (w, 3.0), (-3.0, 3.0)].map(|p| if r.0 % 2 == 0 { at(p) } else { p }), z)?;
            let x = go.six(&lump, &plate, "p");
            // The result met by a second plate that cuts the plug.
            if let Some(x) = &x[0] {
                let cut = poly(&[at((-0.4, -4.0)), at((4.0, -4.0)), at((4.0, 0.1)), at((-0.4, 0.1))], (r.of(&[1.0, 1.2]), 3.0))?;
                go.six(x, &cut, "c");
            }
        }
        // Three or more pieces of a grid of cells and half cells that touch at
        // corners and along lines, some with an arc for a side, on, in or flush
        // with a plate with holes on the same grid.
        "corners" => {
            let g = r.of(&[1.0, 0.5]);
            let round = r.k(2) == 0;
            let cell = |r: &mut R, z: P2| -> Option<B> {
                let (x, y) = (r.k(4) as f64, r.k(4) as f64);
                let hw = r.of(&[1.0, 1.0, 0.5]);
                let p: Vec<P2> = match r.k(6) {
                    0 => vec![(x, y), (x + hw, y), (x + hw, y + 1.0), (x, y + 1.0)],
                    1 => vec![(x, y), (x + 1.0, y), (x, y + hw)],
                    2 => vec![(x + 1.0, y), (x + 1.0, y + 1.0), (x, y + 1.0)],
                    3 => vec![(x + 0.5, y), (x + 1.0, y + 0.5), (x + 0.5, y + 1.0), (x, y + 0.5)],
                    4 => vec![(x, y), (x + 1.0, y + 0.5), (x, y + 1.0)],
                    _ => vec![(x, y), (x + 1.0, y), (x + 0.5, y + 1.0)],
                };
                let l = p.len();
                let mut p: Vec<_> = p.into_iter().map(|p| (at((g * p.0, g * p.1)), if round && r.k(4) == 0 { r.of(&[0.1, -0.1]) } else { 0.0 })).collect();
                p.rotate_left(r.k(l));
                arcs(&p, z)
            };
            let hi = r.of(&[1.5, 2.0]);
            let mut lump: Option<B> = None;
            for i in 0..4 + r.k(4) {
                let Some(c) = cell(r, (1.0, hi)) else { continue };
                lump = Some(match lump { None => c, Some(l) => go.one(BooleanOp::Union, &l, &c, &format!("u{i}")).unwrap_or(l) });
            }
            let (l, h) = r.of(&[(-1.0, 5.0), (0.0, 4.0), (0.5, 3.5), (-1.0, 2.0)]);
            let zp = r.of(&[(0.5, hi), (0.5, hi), (0.0, 1.0), (0.5, 1.25)]);
            let mut plate = poly(&[(l, l), (h, l), (h, h), (l, h)].map(|p| at((g * p.0, g * p.1))), zp)?;
            for i in 0..r.k(3) {
                let Some(c) = cell(r, (-1.0, 4.0)) else { continue };
                plate = go.one(BooleanOp::Subtract, &plate, &c, &format!("h{i}")).unwrap_or(plate);
            }
            let lump = lump?;
            let x = go.six(&lump, &plate, "p");
            if let Some(x) = &x[r.k(3)] { go.six(x, &lump, "again"); }
        }
        // Lumps cut by a tilted slab whose face goes through corners of theirs.
        "tilt" => {
            let mut lump: Option<B> = None;
            let mut pts: Vec<(P2, f64)> = Vec::new();
            for i in 0..2 + r.k(3) {
                let (x, y) = (0.5 * r.k(5) as f64, 0.5 * r.k(5) as f64);
                let (w, d, z) = (0.5 * (1 + r.k(2)) as f64, 0.5 * (1 + r.k(2)) as f64, r.of(&[1.0, 1.5]));
                let mut p = match r.k(3) { 0 => vec![(x, y), (x + w, y), (x + w, y + d), (x, y + d)], 1 => vec![(x, y), (x + w, y), (x, y + d)], _ => vec![(x + w, y), (x + w, y + d), (x, y + d)] };
                p.rotate_left(r.k(3));
                pts.extend(p.iter().flat_map(|&q| [(q, 0.0), (q, z)]));
                let b = poly(&p, (0.0, z))?;
                lump = Some(match lump { None => b, Some(l) => go.one(BooleanOp::Union, &l, &b, &format!("u{i}")).unwrap_or(l) });
            }
            let mut lump = lump?;
            for i in 0..2 {
                let ang = r.of(&[0.25, 0.4636476090008061, 0.7853981633974483, 1.0]);
                let (q, z) = pts[r.k(pts.len())];
                let ax = r.of(&[Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), Vec3::new(1.0, 1.0, 0.0), Vec3::new(1.0, -1.0, 0.3)]);
                let slab = boxed((-4.0, 4.0), (-4.0, 4.0), (0.0, r.of(&[4.0, 0.3])))?;
                let slab = turned(&slab, ax, ang, Vec3::new(q.0, q.1, z))?;
                let x = go.six(&lump, &slab, &format!("s{i}"));
                lump = x[r.of(&[0, 2, 2, 1])].clone()?;
            }
        }
        // Two plates with holes on one grid, whose holes' corners stand on each
        // other's sides, at one height or crossing.
        "holes" => {
            let plate = |r: &mut R, go: &mut Go<'_>, w: &str, z: P2| -> Option<B> {
                let o = (0.5 * r.k(3) as f64, 0.5 * r.k(3) as f64);
                let e = 3.0 + r.k(2) as f64;
                let mut p = poly(&[o, (o.0 + e, o.1), (o.0 + e, o.1 + e), (o.0, o.1 + e)].map(at), z)?;
                for i in 0..1 + r.k(3) {
                    let (x, y) = (o.0 + 0.5 * (1 + r.k(5)) as f64, o.1 + 0.5 * (1 + r.k(5)) as f64);
                    let l = r.of(&[0.5, 1.0]);
                    let q = match r.k(4) {
                        0 => vec![(x, y), (x + l, y), (x + l, y + l), (x, y + l)],
                        1 => vec![(x, y - l / 2.0), (x + l / 2.0, y), (x, y + l / 2.0), (x - l / 2.0, y)],
                        2 => vec![(x, y), (x + l, y), (x, y + l)],
                        _ => vec![(x, y), (x + l, y + l / 2.0), (x + l / 2.0, y + l)],
                    };
                    let b = r.of(&[0.0, 0.0, 0.0, 0.12, -0.1]);
                    let mut q: Vec<_> = q.into_iter().map(|p| (at(p), 0.0)).collect();
                    q[0].1 = b;
                    let q = arcs(&q, (-2.0, 5.0))?;
                    p = go.one(BooleanOp::Subtract, &p, &q, &format!("{w}{i}")).unwrap_or(p);
                    // The hole filled again by a plug on its sides' middles.
                    if r.k(3) == 0 && b == 0.0 {
                        let d: Vec<_> = [(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)].map(|q| at((x + l * q.0, y + l * q.1))).to_vec();
                        if let Some(d) = poly(&d, z) { p = go.one(BooleanOp::Union, &p, &d, &format!("{w}{i}f")).unwrap_or(p); }
                    }
                }
                Some(p)
            };
            let a = plate(r, &mut go, "a", (0.0, 1.0))?;
            let zb = r.of(&[(0.0, 1.0), (0.5, 1.0), (1.0, 2.0), (0.5, 1.5), (0.0, 2.0)]);
            let b = plate(r, &mut go, "b", zb)?;
            let x = go.six(&a, &b, "ab");
            if let Some(x) = &x[r.k(3)] { let y = if r.k(2) == 0 { &a } else { &b }; go.six(x, y, "ab2"); }
        }
        // Tubes, bars side by side and forks through each round wall, about its
        // pole, its seam and off both.
        "tubes" => {
            let kind = seed % 5;
            let v = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
            let full = sweep::Revolution::Full;
            let body = fin(match kind {
                0 => st::disc_of_arcs(2 + r.k(2), 1.0, 2.0, tol()),
                1 => st::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 1.0), tol()),
                2 => st::revolved_about_y(vec![v(0.0, 0.0, 0.0), v(1.4, 0.0, 0.0), v(0.4, 2.0, 0.0), v(0.0, 2.0, 0.0)], full, tol()),
                3 => st::revolved_about_y(vec![v(1.0, 1.0, 1.0), v(1.8, 1.0, 1.0)], full, tol()),
                _ => st::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()),
            })?;
            let body = if kind == 2 || kind == 3 { turned(&body, Vec3::new(1.0, 0.0, 0.0), core::f64::consts::FRAC_PI_2, Vec3::new(0.0, 0.0, 0.0))? } else { body };
            let up = r.k(2) == 0;
            let n = 3 + r.k(4);
            let a0 = r.of(&[0.0, 0.3, 0.77]);
            let q = r.k(n);
            let ring = |h: f64, c: P2, m: usize| -> Vec<P2> { let mut p: Vec<_> = (0..m).map(|j| { let t = a0 + core::f64::consts::TAU * j as f64 / m as f64; (c.0 + h * t.cos(), c.1 + h * t.sin()) }).collect(); p.rotate_left(q % m); p };
            let zc = if kind == 4 { 0.0 } else { 1.0 };
            let ctr = if up { (r.of(&[0.0, 0.1, 0.3, if kind == 3 { 1.4 } else { 0.0 }]), r.of(&[0.0, 0.05])) } else { (r.of(&[0.0, 0.0, 0.1, -0.2]), zc + r.of(&[0.0, 0.0, 0.2, -0.3])) };
            let bar = |p: &[P2], e: P2| if up { poly(p, (e.0 + zc, e.1 + zc)) } else { along_x(p, e) };
            let far = (r.of(&[0.0, -3.0, -3.0, 0.4]), 3.0);
            let h = r.of(&[0.2, 0.35, 0.6]);
            let mut tool = bar(&ring(h, ctr, n), far)?;
            let style = r.k(4);
            if style != 0 {
                let core = bar(&ring(h * r.of(&[0.5, 0.8]), ctr, n), (-4.0, 4.0))?;
                tool = go.one(BooleanOp::Subtract, &tool, &core, "tube")?;
                if style == 2 {
                    let pin = bar(&ring(h * 0.3, ctr, 3), far)?;
                    tool = go.one(BooleanOp::Union, &tool, &pin, "pin")?;
                }
                if style == 3 {
                    let side = bar(&ring(h * 0.4, (ctr.0 + 1.7 * h, ctr.1), 4), far)?;
                    tool = go.one(BooleanOp::Union, &tool, &side, "side")?;
                }
            }
            let x = go.six(&body, &tool, "t");
            if let Some(x) = &x[r.of(&[0, 2])] {
                let c2 = if up { (ctr.0, ctr.1) } else { (ctr.0, ctr.1 + 0.05) };
                let t2 = bar(&ring(h * 0.9, c2, 4), (-3.0, 3.0))?;
                go.six(x, &t2, "t2");
            }
        }
        _ => panic!("no family {fam}"),
    }
    Some(())
}
/// The documents of the tracker row, and the first hundred: throwaway.
#[test]
fn arcplug_probe() {
    let run = |s: u64, orders: usize| {
        std::thread::Builder::new()
            .stack_size(256 << 20)
            .spawn(move || {
                std::panic::catch_unwind(|| doc("arcplug", s, orders))
                    .unwrap_or_else(|_| format!("arcplug/{s} DOCPANIC\n"))
            })
            .unwrap()
            .join()
            .unwrap()
    };
    let mut all = String::new();
    for (s, orders) in [(48, 6), (6014, 24), (6019, 24)] {
        let d = run(s, orders);
        writeln!(all, "DOC {s}: {} operations", d.lines().filter(|l| !l.starts_with("ORDER")).count()).unwrap();
        for l in d.lines().filter(|l| l.contains("ERR") || l.contains("PANIC") || l.contains("VOLBAD")) {
            writeln!(all, "L {l}").unwrap();
        }
    }
    let mut kinds: BTreeMap<String, Vec<u64>> = BTreeMap::new();
    for s in 0..300 {
        for l in run(s, 0).lines().filter(|l| l.contains("ERR") || l.contains("PANIC") || l.contains("VOLBAD")) {
            let k = l.split_once("ERR ").map_or(l, |x| x.1);
            kinds.entry(k.chars().take(90).collect()).or_default().push(s);
        }
    }
    for (k, v) in kinds {
        writeln!(all, "KIND {} {k} {v:?}", v.len()).unwrap();
    }
    panic!("{all}");
}
