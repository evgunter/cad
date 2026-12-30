//! Review probe: a touch with an end that no record states must be refused.
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout,
    missing_docs,
    dead_code
)]
use super::te_review_probe::{B, Rng, body, bx, cyl, prism, seed, tol};
use core::f64::consts::PI;
use geom_core::{Point3, Vec3};
use sweep::test_support::corners;
use topo::te_probe as te;
use topo::{Body, Built, Cell, ContactKind, ContactRecords, EdgeKey};

type Poly = Vec<(f64, f64)>;
pub fn n(d: usize) -> usize {
    std::env::var("TE_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(d)
}
pub fn width() -> f64 {
    // y^2/2R = 4 eps, R = 1/4
    (2.0 * tol().eps()).sqrt()
}
/// Where y = 0 lies strictly inside the polygons (even-odd).
pub fn inside(loops: &[Poly]) -> Vec<(f64, f64)> {
    let mut at = vec![];
    for l in loops {
        for i in 0..l.len() {
            let (a, b) = (l[i], l[(i + 1) % l.len()]);
            if (a.1 > 0.0) != (b.1 > 0.0) {
                at.push(a.0 + (b.0 - a.0) * (a.1 / (a.1 - b.1)));
            }
        }
    }
    at.sort_by(f64::total_cmp);
    at.chunks(2)
        .filter(|c| c.len() == 2)
        .map(|c| (c[0], c[1]))
        .collect()
}
/// The x an edge is at while within `w` of the line y = 0 = z.
fn reach(b: &Body<f64>, e: EdgeKey) -> Option<(f64, f64)> {
    let w = width();
    let (u, v) = b.edge_vertices(e)?;
    let at = |k| b.vertex_points().find(|&(w, _)| w == k).unwrap().1;
    let (p, q) = (at(u), at(v));
    let c = b.stored_curve(e).ok()?;
    if matches!(c.carrier(), geom::Curve3::Line(_)) {
        if p.z.abs() > 1e-6 || q.z.abs() > 1e-6 {
            // Through the line's level at one point.
            let z = (p.z, q.z);
            if z.0.min(z.1) > w || z.0.max(z.1) < -w {
                return None;
            }
            return (p.y.abs().min(q.y.abs()) < w).then_some((p.x.min(q.x), p.x.max(q.x)));
        }
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        let d = q.y - p.y;
        if d == 0.0 {
            if p.y.abs() > w {
                return None;
            }
        } else {
            let (a, b) = ((-w - p.y) / d, (w - p.y) / d);
            t0 = t0.max(a.min(b));
            t1 = t1.min(a.max(b));
            if t0 > t1 {
                return None;
            }
        }
        let x = |t: f64| p.x + t * (q.x - p.x);
        return Some((x(t0).min(x(t1)), x(t0).max(x(t1))));
    }
    // A rim: sample.
    let (t0, t1) = c.params();
    let mut out: Option<(f64, f64)> = None;
    let near = |t: f64| {
        let p = c.carrier().eval(t);
        (p.y.hypot(p.z), p.x)
    };
    let m = 400;
    let mut best = (f64::MAX, 0.0, t0);
    for i in 0..=m {
        let t = t0 + (t1 - t0) * i as f64 / m as f64;
        let (d, x) = near(t);
        if d < best.0 {
            best = (d, x, t);
        }
    }
    let h = (t1 - t0) / m as f64;
    let (mut lo, mut hi) = ((best.2 - h).max(t0.min(t1)), (best.2 + h).min(t1.max(t0)));
    for _ in 0..200 {
        let (a, b) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
        if near(a).0 < near(b).0 {
            hi = b
        } else {
            lo = a
        }
    }
    let (d, x) = near(0.5 * (lo + hi));
    if d < 2.0 * w {
        out = Some((x - w, x + w));
    }
    out
}
fn cell(b: &Body<f64>, c: Cell) -> Option<(f64, f64)> {
    match c {
        Cell::Face(_) => Some((-1e9, 1e9)),
        Cell::Edge(e) => reach(b, e),
        Cell::Vertex(v) => {
            let p = b.vertex_points().find(|&(w, _)| w == v).unwrap().1;
            (p.y.hypot(p.z) < 2.0 * width()).then_some((p.x, p.x))
        }
    }
}
pub fn cells(k: ContactKind) -> [Cell; 2] {
    match k {
        ContactKind::VertexVertex(a, b) => [Cell::Vertex(a), Cell::Vertex(b)],
        ContactKind::VertexEdge(a, b) => [Cell::Vertex(a), Cell::Edge(b)],
        ContactKind::VertexFace(a, b) => [Cell::Vertex(a), Cell::Face(b)],
        ContactKind::EdgeEdge(a, b) => [Cell::Edge(a), Cell::Edge(b)],
        ContactKind::EdgeFace(a, b) => [Cell::Edge(a), Cell::Face(b)],
        ContactKind::FaceFace(a, b) => [Cell::Face(a), Cell::Face(b)],
    }
}
#[derive(Default, Debug)]
pub struct Count {
    bodies: usize,
    ends: usize,
    refused_end: usize,
    refused_other: usize,
    wide: usize,
    alone: usize,
    missed: usize,
    single: usize,
    single_ok: usize,
}
/// Each true end in turn, every record that could state it dropped.
fn drop_ends(c: &mut Count, what: &str, b: &B, pieces: &[(f64, f64)]) {
    let eps = tol().eps();
    let slack = 60.0 * eps + 1e-12;
    // Slots thinner than what reads are no ends.
    let mut merged: Vec<(f64, f64)> = vec![];
    for &(a, b) in pieces {
        if b - a < 30.0 * eps {
            continue;
        }
        match merged.last_mut() {
            Some(l) if a - l.1 < 30.0 * eps => l.1 = b,
            _ => merged.push((a, b)),
        }
    }
    let rows = b.records().rows();
    if !rows
        .iter()
        .any(|r| matches!(r.kind(), ContactKind::FaceFace(..)))
    {
        return;
    }
    c.bodies += 1;
    let edges: Vec<_> = b
        .edges()
        .map(|(e, _)| e)
        .filter_map(|e| reach(b, e))
        .collect();
    let meet = |r: &topo::Cited<topo::Contact>| {
        let [x, y] = cells(r.kind()).map(|x| cell(b, x));
        let (x, y) = x.zip(y)?;
        let (lo, hi) = (x.0.max(y.0), x.1.min(y.1));
        (lo <= hi + slack).then_some((lo, hi))
    };
    for r in rows {
        if meet(r).is_none() {
            println!("RECORD-AWAY {what}: {:?}", r.kind());
        }
    }
    for t in merged.iter().flat_map(|&(a, b)| [a, b]) {
        c.ends += 1;
        let (mut lo, mut hi) = (t - slack, t + slack);
        for &(a, b) in &edges {
            if a - slack <= t && t <= b + slack {
                lo = lo.min(a - slack);
                hi = hi.max(b + slack);
            }
        }
        let away = |r: &&topo::Cited<topo::Contact>| {
            matches!(r.kind(), ContactKind::FaceFace(..))
                || meet(r).is_none_or(|(a, b)| b < lo || a > hi)
        };
        let kept: ContactRecords = rows.iter().filter(away).cloned().collect();
        te::take();
        let got = topo::finish(Built::of(b.clone().into_body()).recording(kept), tol());
        let l = te::take();
        c.wide += l.wide;
        c.alone += l.alone;
        match got {
            Ok(_) => {
                c.missed += 1;
                println!(
                    "MISSED {what} end {t}: kept {:?} of {:?}; wide {} alone {} ranout {}",
                    rows.iter()
                        .filter(away)
                        .map(|r| r.kind())
                        .collect::<Vec<_>>(),
                    rows.iter().map(|r| r.kind()).collect::<Vec<_>>(),
                    l.wide,
                    l.alone,
                    l.ran_out
                );
            }
            Err(e) => {
                let e = format!("{e:?}");
                if e.contains("FaceFaceTangentEnd") {
                    c.refused_end += 1;
                } else {
                    c.refused_other += 1;
                    if std::env::var("TE_VERBOSE").is_ok() {
                        println!("other {what} end {t}: {e:.300}");
                    }
                }
            }
        }
    }
    // One record at a time.
    for (i, r) in rows.iter().enumerate() {
        if matches!(r.kind(), ContactKind::FaceFace(..)) {
            continue;
        }
        c.single += 1;
        let kept: ContactRecords = rows
            .iter()
            .enumerate()
            .filter(|&(j, _)| j != i)
            .map(|(_, r)| r.clone())
            .collect();
        if topo::finish(Built::of(b.clone().into_body()).recording(kept), tol()).is_ok() {
            c.single_ok += 1;
        }
    }
}
pub fn cut(p: &[(f64, f64)], (lo, hi): (f64, f64)) -> Vec<(f64, f64)> {
    p.iter()
        .map(|&(a, b)| (a.max(lo), b.min(hi)))
        .filter(|(a, b)| a < b)
        .collect()
}

#[test]
#[ignore]
fn te_drop() {
    std::panic::set_hook(Box::new(|_| {}));
    let (eps, w) = (tol().eps(), width());
    let mut r = Rng(seed());
    let mut c = Count::default();
    let mut held = (0usize, 0usize, 0usize, 0usize);
    let mut split_diff = [0usize; 3];
    let rim: Poly = vec![(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)];
    for i in 0..n(300) {
        let few = |r: &mut Rng| {
            eps * r.of(&[1.0, -1.0])
                * r.of(&[
                    0.0, 0.4, 3.0, 8.0, 12.0, 15.0, 20.0, 35.0, 50.0, 90.0, 300.0, 2e3,
                ])
        };
        let near = |r: &mut Rng| {
            r.of(&[1.0, -1.0]) * w * 10f64.powf((r.n() % 1000) as f64 / 1000.0 * 4.0 - 3.0)
        };
        let any = |r: &mut Rng| if r.n() % 2 == 0 { few(r) } else { near(r) };
        let far = |r: &mut Rng| r.of(&[0.05, 0.1, 0.2, 0.3]);
        let u = |r: &mut Rng, a: f64, b: f64| a + (b - a) * (r.n() % 10000) as f64 / 1e4;
        let form = r.n() % 7;
        let (loops, flush): (Vec<Poly>, Vec<f64>) = match form {
            0 => {
                let (a, b, h) = (any(&mut r), any(&mut r), far(&mut r));
                let (xa, xb) = (u(&mut r, -0.4, -0.05), u(&mut r, 0.0, 0.4));
                (
                    vec![rim.clone(), vec![(xa, a), (xb, b), (xb, h), (xa, h)]],
                    vec![xa, xb],
                )
            }
            // The plate's tip, sides leaning either way.
            1 | 2 => {
                let (a, l, m) = (
                    any(&mut r),
                    r.of(&[-0.3, -0.1, -0.01, 0.0, 0.01, 0.2]),
                    r.of(&[-0.3, -0.1, -0.01, 0.0, 0.01, 0.2]),
                );
                (
                    vec![vec![
                        (-1.0, -0.5),
                        (0.2 + l, -0.5),
                        (0.2, a),
                        (0.2 + m, 0.5),
                        (-1.0, 0.5),
                    ]],
                    vec![0.2],
                )
            }
            // A notch from above whose floor is far under or a hair under.
            3 => {
                let (d, g) = (r.of(&[-0.1, 0.0]) + any(&mut r), far(&mut r));
                let (s, x) = (r.of(&[0.0, 0.1, -0.05]), u(&mut r, -0.3, 0.2));
                let g = if r.n() % 3 == 0 {
                    few(&mut r).abs() + 12.0 * eps
                } else {
                    g
                };
                (
                    vec![vec![
                        (-1.0, -0.5),
                        (1.0, -0.5),
                        (1.0, 0.5),
                        (x + g + s, 0.5),
                        (x + g, d),
                        (x, d),
                        (x - s, 0.5),
                        (-1.0, 0.5),
                    ]],
                    vec![x, x + g],
                )
            }
            // Two tips.
            4 => {
                let (a, b) = (any(&mut r), any(&mut r));
                (
                    vec![vec![
                        (-1.0, -0.5),
                        (0.2, -0.5),
                        (0.1, a),
                        (0.2, 0.1),
                        (0.3, 0.1),
                        (0.4, b),
                        (0.3, -0.5),
                        (0.9, -0.5),
                        (0.9, 0.5),
                        (-1.0, 0.5),
                    ]],
                    vec![0.1, 0.4],
                )
            }
            5 => {
                let (a, b) = (any(&mut r), any(&mut r));
                let v = u(&mut r, 0.02, 0.5);
                (
                    vec![vec![
                        (-1.0, -0.5),
                        (0.2, -0.5),
                        (0.2, a),
                        (0.2 + v, b),
                        (0.8, 0.5),
                        (-1.0, 0.5),
                    ]],
                    vec![0.2, 0.2 + v],
                )
            }
            _ => {
                let (a, h) = (any(&mut r), far(&mut r));
                (
                    vec![rim.clone(), vec![(0.0, a), (h, h), (0.0, h + 0.1), (-h, h)]],
                    vec![0.0],
                )
            }
        };
        let Some(pl) = prism(loops.iter().map(|l| corners(l)).collect()) else {
            continue;
        };
        let (mut lo, mut hi) = (r.of(&[-0.6, -1.2]), r.of(&[0.6, 1.2]));
        if r.n() % 2 == 0 {
            let at = r.of(&flush) + if r.n() % 2 == 0 { 0.0 } else { any(&mut r) };
            if r.n() % 2 == 0 {
                hi = at;
                lo = -1.2;
            } else {
                lo = at;
                hi = 1.2;
            }
        }
        let rod = cyl(0, (0.0, 0.25), 0.25, (lo, hi), r.of(&[0.7, 2.1]));
        let what = format!("#{i} {loops:?} rod({lo},{hi})");
        let at = cut(&inside(&loops), (lo, hi));
        let got = if r.n() % 2 == 0 {
            topo::union(&pl, &rod, tol())
        } else {
            topo::union(&rod, &pl, tol())
        };
        let Ok(b) = body(got) else { continue };
        drop_ends(&mut c, &what, &b, &at);
        // Splits: near an end, or anywhere, square or slanted.
        for _ in 0..2 {
            let mut near_x: Vec<f64> = at.iter().flat_map(|&(a, b)| [a, b]).collect();
            near_x.extend(&flush);
            near_x.push(0.013);
            let x = r.of(&near_x) + if r.n() % 3 == 0 { 0.03 } else { any(&mut r) };
            let k = r.of(&[0.0, 0.0, 0.2, -0.7]);
            let plane = topo::test_support::split_plane(
                Point3::new(x, 0.0, 0.0),
                Vec3::new(1.0, k, 0.0),
                tol(),
            );
            let what = format!("{what} split {x} {k}");
            let ask = |mode| {
                te::set(mode);
                te::take();
                let got = topo::split(&b, &plane, tol());
                te::set(0);
                (got, te::take())
            };
            let (on, l) = ask(0);
            held.0 += l.held.len();
            held.1 += l.unheld;
            held.2 += l.unread;
            let mut d = l.held.clone();
            d.sort();
            d.dedup();
            if d.len() != l.held.len() {
                held.3 += 1;
                println!("HELD-TWICE {what}: {:?}", l.held);
            }
            let (off, m) = ask(te::OFF);
            let (norec, _) = ask(te::OFF | te::NOREC);
            split_diff[0] += usize::from(on.is_ok());
            if off.is_ok() != on.is_ok() {
                split_diff[1] += 1;
                println!(
                    "SPLIT-CHECK {what}: on {} off {} found {:.500}",
                    on.is_ok(),
                    off.is_ok(),
                    format!("{:?}", m.found)
                );
            }
            if norec.is_ok() != off.is_ok() {
                split_diff[2] += 1;
                println!(
                    "SPLIT-REC {what}: with {} without {} {:.400}",
                    off.is_ok(),
                    norec.is_ok(),
                    format!("{:?}", off.as_ref().err())
                );
            }
            let Ok(s) = on else { continue };
            for (side, within) in [(s.above.body(), (x, 9.0)), (s.below.body(), (-9.0, x))] {
                if let Some(h) = side {
                    let mut kinds: Vec<_> = h
                        .records()
                        .rows()
                        .iter()
                        .map(|r| format!("{:?}", r.kind()))
                        .collect();
                    let k = kinds.len();
                    kinds.sort();
                    kinds.dedup();
                    if kinds.len() != k {
                        println!("ROW-TWICE {what}");
                    }
                    drop_ends(
                        &mut c,
                        &format!("{what} side {within:?}"),
                        h,
                        &cut(&at, within),
                    );
                }
            }
        }
    }
    println!("eps {eps:e} {c:?}");
    println!(
        "landings by the end rule: held {} unheld {} unread {} twice {}; splits ok {} check differs {} record differs {}",
        held.0, held.1, held.2, held.3, split_diff[0], split_diff[1], split_diff[2]
    );
}

/// An end that an edge joins, through the wall's band, to a record across a notch in the wall.
#[test]
#[ignore]
fn te_across_a_notch() {
    let w = (0.5 * tol().eps()).sqrt();
    let rod = cyl(0, (0.0, 0.25), 0.25, (-0.6, 1.0), 0.7);
    for (nm, tool) in [
        ("whole", None),
        (
            "notched .3-.5",
            Some(bx((0.3, 0.5), (-0.2, 0.2), (-1.0, 0.02))),
        ),
    ] {
        let rod = match &tool {
            None => rod.clone(),
            Some(t) => body(topo::subtract(&rod, t, tol())).unwrap(),
        };
        for k in [0.05, 0.2, 0.5] {
            let h = k * w;
            let pl = prism(vec![corners(&[
                (-1.0, -0.5),
                (0.8, -0.5),
                (0.8, -0.8 * h),
                (-0.1, 0.1 * h),
                (-0.1, 0.5),
                (-1.0, 0.5),
            ])])
            .unwrap();
            let mut g: Body<f64> = pl.clone().into_body();
            topo::graft_disjoint(&mut g, &rod).unwrap();
            let pt = |v| g.vertex_points().find(|&(x, _)| x == v).unwrap().1;
            let tip = g
                .vertex_points()
                .find(|(_, p)| p.x == 0.8 && p.y == -0.8 * h && p.z.abs() < 1e-9)
                .unwrap()
                .0;
            let corner = g
                .vertex_points()
                .find(|(_, p)| p.x == -0.1 && p.y == 0.1 * h && p.z.abs() < 1e-9)
                .unwrap()
                .0;
            let top = g
                .faces()
                .map(|(f, _)| f)
                .find(|&f| {
                    let e = crate::common::cap_rims::face_edges(&g, f);
                    !e.is_empty()
                        && e.iter().all(|&e| {
                            let (a, b) = g.edge_vertices(e).unwrap();
                            pt(a).z.abs() < 1e-9 && pt(b).z.abs() < 1e-9
                        })
                })
                .unwrap();
            let start = g
                .edges()
                .map(|(e, _)| e)
                .find(|&e| reach(&g, e).is_some_and(|(a, b)| a < -0.6 && b > -0.6 && b < -0.5))
                .unwrap();
            let side = g
                .edges()
                .map(|(e, _)| e)
                .find(|&e| {
                    g.edge_vertices(e)
                        .is_some_and(|(a, b)| [a, b] == [tip, corner] || [b, a] == [tip, corner])
                })
                .unwrap();
            for wall in g
                .faces()
                .map(|(f, _)| f)
                .filter(|&f| matches!(g.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
            {
                let f = |x| (x, Cell::Face(wall));
                let base = vec![f(Cell::Face(top)), (Cell::Edge(start), Cell::Face(top))];
                for (what, more) in [
                    ("no record of the end", vec![]),
                    ("the far tip's alone", vec![f(Cell::Vertex(tip))]),
                    ("the near corner's", vec![f(Cell::Vertex(corner))]),
                    ("the side's own", vec![f(Cell::Edge(side))]),
                ] {
                    let rec = topo::test_support::records(
                        &g,
                        base.iter().cloned().chain(more).collect::<Vec<_>>(),
                    );
                    te::take();
                    let got = topo::finish(Built::of(g.clone()).recording(rec), tol());
                    let l = te::take();
                    println!(
                        "eps {:e} {nm} h {h:e} {what}: {:.330} | ranout {} wide {} alone {}",
                        tol().eps(),
                        format!("{:?}", got.map(|b| b.bar())),
                        l.ran_out,
                        l.wide,
                        l.alone
                    );
                }
            }
        }
    }
}

/// Cost: a comb of `k` rods across a plate with `m` slots, finished again.
#[test]
#[ignore]
fn te_cost() {
    for (k, m) in [
        (1usize, 0usize),
        (4, 0),
        (16, 0),
        (32, 0),
        (4, 16),
        (16, 16),
        (1, 64),
    ] {
        let (kf, mf) = (k as f64, m as f64);
        let mut loops = vec![corners::<f64>(&[
            (-1.0, -0.5),
            (mf + 1.0, -0.5),
            (mf + 1.0, kf),
            (-1.0, kf),
        ])];
        for j in 0..m {
            let x = j as f64 + 0.3;
            loops.push(corners(&[
                (x, -0.4),
                (x + 0.4, -0.4),
                (x + 0.4, kf - 0.1),
                (x, kf - 0.1),
            ]));
        }
        let mut u = prism(loops).unwrap();
        let t = std::time::Instant::now();
        for i in 0..k {
            let rod = cyl(0, (i as f64, 0.25), 0.25, (-0.5, mf + 0.5), 0.7);
            u = match body(topo::union(&u, &rod, tol())) {
                Ok(u) => u,
                Err(e) => {
                    println!("{k} {m}: {e:.200}");
                    return;
                }
            };
        }
        let built = t.elapsed();
        let mut times = [f64::MAX; 2];
        for _ in 0..5 {
            for (j, mode) in [0, te::SKIP].into_iter().enumerate() {
                te::set(mode);
                let b = Built::of(u.clone().into_body()).recording(u.records().clone());
                let t = std::time::Instant::now();
                topo::finish(b, tol()).unwrap();
                times[j] = times[j].min(t.elapsed().as_secs_f64());
                te::set(0);
            }
        }
        println!(
            "rods {k} slots {m}: records {}, built {built:?}, finish with {:.4}s without {:.4}s",
            u.records().rows().len(),
            times[0],
            times[1]
        );
    }
}

pub fn say(b: &Body<f64>, c: Cell) -> String {
    let pt = |v| {
        let p = b.vertex_points().find(|&(x, _)| x == v).unwrap().1;
        format!("({:e},{:e},{:e})", p.x, p.y, p.z)
    };
    match c {
        Cell::Face(f) => format!("{f:?}"),
        Cell::Vertex(v) => format!("{v:?}{}", pt(v)),
        Cell::Edge(e) => {
            let (u, v) = b.edge_vertices(e).unwrap();
            format!("{e:?}[{} {}] reach {:?}", pt(u), pt(v), reach(b, e))
        }
    }
}
pub fn dump(b: &B) {
    for r in b.records().rows() {
        println!(
            "      {}",
            cells(r.kind()).map(|c| say(b, c)).join("  --  ")
        );
    }
}

/// The record placed away in `te_drop` 148/153.
#[test]
#[ignore]
fn te_away() {
    let loops: Vec<Poly> = vec![
        vec![(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)],
        vec![
            (0.0, 0.4 * tol().eps()),
            (0.1, 0.1),
            (0.0, 0.2),
            (-0.1, 0.1),
        ],
    ];
    let pl = prism(loops.iter().map(|l| corners(l)).collect()).unwrap();
    for seam in [0.7, 2.1] {
        let rod = cyl(0, (0.0, 0.25), 0.25, (-1.2, 0.0), seam);
        for (nm, u) in [
            ("plate+rod", topo::union(&pl, &rod, tol())),
            ("rod+plate", topo::union(&rod, &pl, tol())),
        ] {
            let Ok(u) = body(u) else { continue };
            println!("{nm} seam {seam} union:");
            dump(&u);
            let plane = topo::test_support::split_plane(
                Point3::new(0.03, 0.0, 0.0),
                Vec3::new(1.0, -0.7, 0.0),
                tol(),
            );
            te::take();
            let s = topo::split(&u, &plane, tol());
            println!("   held {:?}", te::take().held);
            match s {
                Err(e) => println!("   split {e:?}"),
                Ok(s) => {
                    for h in [s.above.body(), s.below.body()].into_iter().flatten() {
                        println!("   side:");
                        dump(h);
                    }
                }
            }
        }
    }
}

/// A plane between the rod's line and a plate's corner that the rod's end is flush with.
#[test]
#[ignore]
fn te_split_between() {
    std::panic::set_hook(Box::new(|_| {}));
    let w = (0.5 * tol().eps()).sqrt();
    let mut n = [0usize; 4];
    for k in [0.01, 0.1, 0.3, 0.9] {
        for sg in [1.0, -1.0] {
            let d = sg * k * w;
            for (nm, c, (lo, hi)) in [
                (
                    "tip",
                    vec![(-1.0, -0.5), (0.0, -0.5), (0.2, d), (0.0, 0.5), (-1.0, 0.5)],
                    (-0.6, 0.2),
                ),
                (
                    "notch",
                    vec![(-1.0, -0.5), (0.4, -0.5), (0.2, d), (0.4, 0.5), (-1.0, 0.5)],
                    (0.2, 1.2),
                ),
                (
                    "notch over",
                    vec![(-1.0, -0.5), (0.4, -0.5), (0.2, d), (0.4, 0.5), (-1.0, 0.5)],
                    (-0.6, 0.2),
                ),
                (
                    "step",
                    vec![
                        (-1.0, -0.5),
                        (0.2, -0.5),
                        (0.2, d),
                        (0.5, 0.1),
                        (0.6, 0.5),
                        (-1.0, 0.5),
                    ],
                    (-0.6, 0.2),
                ),
                (
                    "step from",
                    vec![
                        (-1.0, -0.5),
                        (0.2, -0.5),
                        (0.2, d),
                        (0.5, 0.1),
                        (0.6, 0.5),
                        (-1.0, 0.5),
                    ],
                    (0.2, 1.2),
                ),
            ] {
                let pl = prism(vec![corners(&c)]).unwrap();
                let rod = cyl(0, (0.0, 0.25), 0.25, (lo, hi), 0.7);
                let Ok(u) = body(topo::union(&pl, &rod, tol())) else {
                    continue;
                };
                for at in [0.5, 0.2, 0.8, 1.5, -0.5] {
                    for m in [
                        (0.0, 1.0),
                        (0.2, 1.0),
                        (1.0, 1.0),
                        (1.0, 0.2),
                        (-1.0, 1.0),
                        (-1.0, 0.2),
                    ] {
                        let plane = topo::test_support::split_plane(
                            Point3::new(0.2, at * d, 0.0),
                            Vec3::new(m.0, m.1, 0.0),
                            tol(),
                        );
                        n[0] += 1;
                        let ask = |mode| {
                            te::set(mode);
                            te::take();
                            let r = topo::split(&u, &plane, tol());
                            te::set(0);
                            (r, te::take())
                        };
                        let (on, _) = ask(0);
                        let (off, l) = ask(te::OFF);
                        n[1] += usize::from(on.is_ok());
                        n[2] += usize::from(off.is_ok());
                        if on.is_ok() != off.is_ok() {
                            n[3] += 1;
                            if n[3] <= 60 {
                                println!(
                                    "eps {:e} {nm} d {d:e} rod({lo},{hi}) plane through (.2,{at}d) normal {m:?}: off Ok, on refused: {:.260}",
                                    tol().eps(),
                                    format!("{:?}", l.found)
                                );
                            }
                            if n[3] == 1 {
                                println!("    union:");
                                dump(&u);
                                for h in off
                                    .as_ref()
                                    .ok()
                                    .iter()
                                    .flat_map(|s| [s.above.body(), s.below.body()])
                                    .flatten()
                                {
                                    println!("    side:");
                                    dump(h);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    println!(
        "eps {:e}: splits {} ok on {} ok off {} NEWLY REFUSED {}",
        tol().eps(),
        n[0],
        n[1],
        n[2],
        n[3]
    );
}

/// Splits a few eps from a rod's end: a run read alone, and each end's records dropped.
#[test]
#[ignore]
fn te_alone() {
    std::panic::set_hook(Box::new(|_| {}));
    let eps = tol().eps();
    let mut r = Rng(seed());
    let mut c = Count::default();
    let mut n = [0usize; 4];
    let rim: Poly = vec![(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)];
    for i in 0..self::n(300) {
        let l = r.of(&[0.05, 0.0, -0.05]);
        let m = r.of(&[0.05, 0.0, -0.1]);
        let far = r.of(&[0.3, 0.05, 1e-3, 1e-5]);
        let hole: Poly = vec![(-0.3, -0.1), (far, -0.1), (far + l, 0.1), (-0.3 + m, 0.1)];
        let loops = match r.n() % 4 {
            0 => vec![rim.clone()],
            1 => vec![
                rim.clone(),
                vec![(-0.5, -0.1), (-0.4, -0.1), (-0.4, 0.1), (-0.5, 0.1)],
            ],
            _ => vec![rim.clone(), hole],
        };
        let Some(pl) = prism(loops.iter().map(|l| corners(l)).collect()) else {
            continue;
        };
        let end = if r.n() % 3 == 0 { far } else { 0.0 };
        let (lo, hi) = r.of(&[(-0.6, end), (end, 0.7)]);
        let rod = cyl(0, (0.0, 0.25), 0.25, (lo, hi), r.of(&[0.7, 2.1]));
        let Ok(u) = body(topo::union(&pl, &rod, tol())) else {
            continue;
        };
        let at = cut(&inside(&loops), (lo, hi));
        for _ in 0..4 {
            let x = end + r.of(&[1.0, -1.0]) * eps * (r.n() % 400) as f64 / 10.0;
            let k = r.of(&[0.2, 0.05, 1.0, 0.0, -0.2]);
            let plane = topo::test_support::split_plane(
                Point3::new(x, 0.0, 0.0),
                Vec3::new(k, 1.0, 0.0),
                tol(),
            );
            let what = format!("#{i} {loops:?} rod({lo},{hi}) split ({x},0) normal ({k},1)");
            let ask = |mode| {
                te::set(mode);
                te::take();
                let g = topo::split(&u, &plane, tol());
                te::set(0);
                (g, te::take())
            };
            let (on, l) = ask(0);
            let (off, m) = ask(te::OFF);
            n[0] += 1;
            n[1] += usize::from(on.is_ok());
            n[2] += usize::from(off.is_ok());
            if on.is_ok() != off.is_ok() {
                n[3] += 1;
                println!("ALONE-CHECK {what}: {:.300}", format!("{:?}", m.found));
            }
            let _ = l;
            let Ok(s) = on else { continue };
            if k == 0.0 {
                continue;
            }
            let (above, below) = if k > 0.0 {
                ((x, 9.0), (-9.0, x))
            } else {
                ((-9.0, x), (x, 9.0))
            };
            for (h, w) in [(s.above.body(), above), (s.below.body(), below)] {
                if let Some(h) = h {
                    drop_ends(&mut c, &format!("{what} side {w:?}"), h, &cut(&at, w));
                }
            }
        }
    }
    println!(
        "eps {eps:e} splits {} ok on {} ok off {} differ {}; {c:?}",
        n[0], n[1], n[2], n[3]
    );
}

/// Two splits that the check alone refuses at eps 1e-6.
#[test]
#[ignore]
fn te_two_splits() {
    let e = tol().eps();
    let rim: Poly = vec![(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)];
    let hole: Poly = vec![
        (-0.3, -0.1),
        (10.0 * e, -0.1),
        (0.05 + 10.0 * e, 0.1),
        (-0.4, 0.1),
    ];
    for (loops, (lo, hi), x, m) in [
        (vec![rim.clone(), hole], (0.0, 0.7), -1.7 * e, (1.0, 1.0)),
        (vec![rim.clone()], (0.0, 0.7), 19.2 * e, (0.05, 1.0)),
        (vec![rim.clone()], (-0.6, 0.0), -14.6 * e, (0.05, 1.0)),
        (vec![rim.clone()], (-0.6, 0.0), -14.6 * e, (0.2, 1.0)),
        (vec![rim.clone()], (-0.6, 0.0), -14.6 * e, (0.02, 1.0)),
    ] {
        let pl = prism(loops.iter().map(|l| corners(l)).collect()).unwrap();
        let u = body(topo::union(
            &pl,
            &cyl(0, (0.0, 0.25), 0.25, (lo, hi), 0.7),
            tol(),
        ))
        .unwrap();
        println!(
            "eps {e:e} {} loops rod({lo},{hi}) plane at ({x:e},0) normal {m:?}; union:",
            loops.len()
        );
        dump(&u);
        let plane = topo::test_support::split_plane(
            Point3::new(x, 0.0, 0.0),
            Vec3::new(m.0, m.1, 0.0),
            tol(),
        );
        for mode in [0, te::OFF] {
            te::set(mode);
            te::take();
            let got = topo::split(&u, &plane, tol());
            te::set(0);
            println!(
                "   mode {mode}: {} found {:?} held {:?}",
                got.is_ok(),
                te::take().found,
                ()
            );
            if let Ok(s) = got {
                for h in [s.above.body(), s.below.body()].into_iter().flatten() {
                    println!("    side:");
                    dump(h);
                }
            }
        }
    }
}

/// `te_alone` seed 505 #16: an end found far from the touch's own.
#[test]
#[ignore]
fn te_far_end() {
    let e = tol().eps();
    let rim: Poly = vec![(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)];
    let hole: Poly = vec![
        (-0.3, -0.1),
        (1e-5, -0.1),
        (0.050010000000000006, 0.1),
        (-0.25, 0.1),
    ];
    for (nm, loops) in [("holed", vec![rim.clone(), hole]), ("whole", vec![rim])] {
        for seam in [0.7, 2.1] {
            for x in [-1.2 * e, 0.0, 0.9 * e, 3.0 * e, -40.0 * e] {
                for m in [(1.0, 1.0), (1.0, -1.0), (0.2, 1.0)] {
                    let pl = prism(loops.iter().map(|l| corners(l)).collect()).unwrap();
                    let u = body(topo::union(
                        &pl,
                        &cyl(0, (0.0, 0.25), 0.25, (0.0, 0.7), seam),
                        tol(),
                    ))
                    .unwrap();
                    let plane = topo::test_support::split_plane(
                        Point3::new(x, 0.0, 0.0),
                        Vec3::new(m.0, m.1, 0.0),
                        tol(),
                    );
                    te::set(te::OFF);
                    te::take();
                    let got = topo::split(&u, &plane, tol());
                    te::set(0);
                    let l = te::take();
                    println!(
                        "FAR eps {e:e} {nm} seam {seam} plane ({x:e},0) {m:?}: off {} found {:.260}",
                        got.is_ok(),
                        format!("{:?}", l.found)
                    );
                    if l.found.is_empty() {
                        continue;
                    }
                    let Ok(s) = got else { continue };
                    for h in [s.above.body(), s.below.body()].into_iter().flatten() {
                        println!("    side:");
                        dump(h);
                        for r in h.records().rows() {
                            if let ContactKind::FaceFace(a, b) = r.kind() {
                                for f in [a, b] {
                                    println!("       face {f:?}:");
                                    for e in crate::common::cap_rims::face_edges(h, f) {
                                        println!("          {}", say(h, Cell::Edge(e)));
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
