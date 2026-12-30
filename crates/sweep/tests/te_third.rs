//! Review probe, third round: arcs beside planes, second splits, unions of a union, turned and far bodies.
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
use super::te_missing::{cells, n, say, width};
use super::te_review_probe::{B, Rng, body, bx, cyl, p, prism, rev, rot, seed, shift, tol};
use core::f64::consts::PI;
use geom_core::{Point3, Vec3};
use sweep::Revolution;
use topo::te_probe as te;
use topo::{Built, Cell, Contact, ContactKind, ContactRecords};

#[derive(Default, Debug)]
struct T {
    ops: usize,
    ok_off: usize,
    asked: usize,
    ends: usize,
    unread: usize,
    newly: usize,
    mutants: [usize; 5],
    unheld: usize,
    swap: usize,
    swallowed: usize,
    swallowed_off: usize,
}

/// Off, on, and each mutant where the check asked anything.
fn ask<R>(t: &mut T, what: &str, f: impl Fn() -> Result<R, String>) -> Option<R> {
    let go = |m| {
        te::set(m);
        te::take();
        let g = std::panic::catch_unwind(std::panic::AssertUnwindSafe(&f))
            .unwrap_or_else(|_| Err("PANIC".into()));
        te::set(0);
        (g, te::take())
    };
    t.ops += 1;
    let (off, l) = go(te::OFF);
    if std::env::var("TE_VERBOSE").is_ok() {
        println!(
            "OFF {} asked {} ends {} {what}: {:.260}",
            off.is_ok(),
            l.asked,
            l.ends,
            format!("{:?}", off.as_ref().err())
        );
    }
    if off.is_err() {
        return None;
    }
    t.ok_off += 1;
    if l.asked == 0 {
        return off.ok();
    }
    t.asked += 1;
    t.ends += l.ends;
    t.unread += l.unread;
    let (on, l0) = go(0);
    if l0.unheld > 0 {
        t.unheld += 1;
        println!("UNHELD {} {what}", on.is_ok());
    }
    if let Err(e) = &on {
        t.newly += 1;
        println!("NEWLY {what}: {e:.500}");
    }
    if std::env::var("TE_MUT").is_ok() {
        for m in 1..=5u32 {
            let (g, _) = go(256 << m);
            if g.is_ok() != on.is_ok() {
                t.mutants[m as usize - 1] += 1;
                println!(
                    "MUTANT{m} on {} now {} {what}: {:.300}",
                    on.is_ok(),
                    g.is_ok(),
                    format!("{:?}", g.err())
                );
            }
        }
    }
    off.ok()
}
fn halves(t: &mut T, what: &str, b: &B, o: Point3<f64>, nn: Vec3<f64>) -> Vec<B> {
    let plane = topo::test_support::split_plane(o, nn, tol());
    ask(t, what, || {
        let s = topo::split(b, &plane, tol()).map_err(|e| format!("{e:?}"))?;
        Ok([s.above.body().cloned(), s.below.body().cloned()]
            .into_iter()
            .flatten()
            .map(|b| b.clone())
            .collect::<Vec<B>>())
    })
    .unwrap_or_default()
}
/// Each record but the faces' own dropped, or put as a coarser pair: what still finishes.
fn swaps(t: &mut T, what: &str, b: &B) {
    let rows = b.records().rows();
    if !rows
        .iter()
        .any(|r| matches!(r.kind(), ContactKind::FaceFace(..)))
    {
        return;
    }
    let up = |c: Cell| -> Vec<Cell> {
        let mut out = vec![c];
        if let Cell::Vertex(v) = c {
            for (e, _) in b.edges() {
                if let Some((x, y)) = b.edge_vertices(e) {
                    if x == v || y == v {
                        out.push(Cell::Edge(e));
                    }
                }
            }
        }
        let es: Vec<_> = out
            .iter()
            .filter_map(|c| match c {
                Cell::Edge(e) => Some(*e),
                _ => None,
            })
            .collect();
        for (f, _) in b.faces() {
            if crate::common::cap_rims::face_edges(b, f)
                .iter()
                .any(|e| es.contains(e))
            {
                out.push(Cell::Face(f));
            }
        }
        out
    };
    for (i, r) in rows.iter().enumerate() {
        if matches!(r.kind(), ContactKind::FaceFace(..)) {
            continue;
        }
        let [x, y] = cells(r.kind());
        for x2 in up(x) {
            for y2 in up(y) {
                if (x2 == x && y2 == y)
                    || (matches!(x2, Cell::Face(_)) && matches!(y2, Cell::Face(_)))
                {
                    continue;
                }
                let Ok(c) = Contact::new(b, x2, y2) else {
                    continue;
                };
                if rows.iter().any(|r| r.kind() == c.kind()) {
                    continue;
                }
                let kept: ContactRecords = rows
                    .iter()
                    .enumerate()
                    .filter(|&(j, _)| j != i)
                    .map(|(_, r)| r.clone())
                    .chain([topo::Cited::new(c, r.cites.clone())])
                    .collect();
                t.swap += 1;
                let go = |m| {
                    te::set(m);
                    let g = topo::finish(
                        Built::of(b.clone().into_body()).recording(kept.clone()),
                        tol(),
                    )
                    .is_ok();
                    te::set(0);
                    g
                };
                if go(te::OFF) {
                    t.swallowed_off += 1;
                }
                if go(0) {
                    t.swallowed += 1;
                    if std::env::var("TE_VERBOSE").is_ok() {
                        println!(
                            "SWAP {what}: {} x {} for {} x {}",
                            say(b, x2),
                            say(b, y2),
                            say(b, x),
                            say(b, y)
                        );
                    }
                }
            }
        }
    }
}
fn turned(r: &mut Rng, a: &[B]) -> (String, Vec<B>) {
    let ax = Vec3::new(1.0, 2.0, -0.7);
    let (k, far) = (r.n() % 4, r.of(&[30.0, 100.0]));
    let ang = r.of(&[0.83, PI / 2.0, 2.4]);
    let mv = |b: &B| match k {
        0 => b.clone(),
        1 => rot(b, ax, ang),
        2 => shift(b, Vec3::new(far, -far * 0.7, far * 0.3)),
        _ => shift(&rot(b, ax, ang), Vec3::new(far, -far * 0.7, far * 0.3)),
    };
    (
        format!("pose{k} ang{ang} far{far}"),
        a.iter().map(mv).collect(),
    )
}
/// A plate with arcs in its boundary near the line, rods on it, a rod on the rods.
#[test]
#[ignore]
fn te_wild() {
    std::panic::set_hook(Box::new(|_| {}));
    let (eps, w) = (tol().eps(), width());
    let mut r = Rng(seed());
    let mut t = T::default();
    for i in 0..n(200) {
        let near = |r: &mut Rng| {
            let s = r.of(&[1.0, -1.0, 0.0]);
            match r.n() % 3 {
                0 => s * eps * r.of(&[0.4, 3.0, 9.0, 14.0, 30.0, 100.0]),
                1 => s * w * 10f64.powf((r.n() % 1000) as f64 / 250.0 - 3.0),
                _ => s * r.of(&[0.1, 0.04]),
            }
        };
        let (a, b) = (near(&mut r), near(&mut r));
        let bg = r.of(&[0.0, 0.3, -0.3, 0.8, -0.8, 1.0]);
        let x = -0.3 + 0.01 * (r.n() % 40) as f64;
        let g = r.of(&[0.05, 0.12, 0.3]);
        let sq = |v: &[(f64, f64)]| v.iter().map(|&(x, y)| (p(x, y), 0.0)).collect::<Vec<_>>();
        let rim = sq(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)]);
        let form = r.n() % 6;
        let (loops, flush) = match form {
            // Round hole beside or across the line, the low of its arc a hair off.
            0 => {
                let c = (x, g + a);
                (
                    vec![rim, vec![(p(c.0 + g, c.1), 1.0), (p(c.0 - g, c.1), 1.0)]],
                    x,
                )
            }
            1 => {
                let c = (x, a);
                (
                    vec![rim, vec![(p(c.0, c.1 + g), 1.0), (p(c.0, c.1 - g), 1.0)]],
                    x + g,
                )
            }
            // One bulged side near the line.
            2 => (
                vec![
                    rim,
                    vec![
                        (p(x, a), bg * 0.3),
                        (p(x + g, b), 0.0),
                        (p(x + g, 0.3), 0.0),
                        (p(x, 0.3), 0.0),
                    ],
                ],
                x + g,
            ),
            // Bulged tip of the plate.
            3 => (
                vec![vec![
                    (p(-1.0, -0.5), 0.0),
                    (p(x, -0.5), bg),
                    (p(x + 0.1, a), bg * 0.5),
                    (p(x, 0.5), 0.0),
                    (p(-1.0, 0.5), 0.0),
                ]],
                x + 0.1,
            ),
            // A lens on the line.
            4 => (vec![rim, vec![(p(x, a), 0.2), (p(x + g, b), 0.2)]], x),
            // A disc.
            _ => (vec![vec![(p(-0.1, a), 1.0), (p(0.9, a), 1.0)]], 0.9),
        };
        let what0 = format!("#{i} form{form} a{a:e} b{b:e} bg{bg} x{x} g{g}");
        let Some(pl) = prism(loops) else { continue };
        let flush = flush + if r.n() % 3 == 0 { near(&mut r) } else { 0.0 };
        let (lo, hi) = r.of(&[(-0.6, 0.6), (-1.2, flush), (flush, 1.2), (-1.2, 1.2)]);
        let sm = r.of(&[0.7, 2.1, -PI / 2.0]);
        let mut parts = vec![pl, cyl(0, (0.0, 0.25), 0.25, (lo, hi), sm)];
        // A second rod touching the first and the plate, and a lid on both, or a ring round the rod.
        let extra = r.n() % 4;
        match extra {
            0 => parts.push(cyl(0, (0.5, 0.25), 0.25, (x - 0.2, r.of(&[hi, 0.9])), 0.7)),
            1 => parts.push(bx(
                (x - 0.25, r.of(&[hi, flush, 0.8]).max(x)),
                (-0.3, 0.3),
                (0.5, 0.8),
            )),
            2 => {
                parts.push(cyl(0, (0.5, 0.25), 0.25, (lo, hi), 2.1));
                parts.push(bx((x - 0.25, 0.8), (-0.3, 0.8), (0.5, 0.8)))
            }
            _ => {}
        }
        let (pose, parts) = turned(&mut r, &parts);
        // The pose's plane-carrying map, by moving two points the same way: split a body in place, then pose.
        let what = format!("{what0} rod({lo},{hi}) seam{sm} extra{extra} {pose}");
        let mut u = parts[0].clone();
        let mut ok = true;
        for (j, q) in parts[1..].iter().enumerate() {
            let sw = r.n() % 2 == 0;
            match ask(&mut t, &format!("{what} union{j} sw{sw}"), || {
                body(if sw {
                    topo::union(q, &u, tol())
                } else {
                    topo::union(&u, q, tol())
                })
            }) {
                Some(v) => u = v,
                None => {
                    ok = false;
                    break;
                }
            }
        }
        if !ok {
            continue;
        }
        if std::env::var("TE_SWAP").is_ok() {
            swaps(&mut t, &what, &u);
        }
        // Two splits, the second on each half. Taken near the end points in the pose's own frame.
        let v: Vec<_> = u.vertex_points().map(|(_, q)| q).collect();
        let mut hs = vec![u.clone()];
        for s in 0..2 {
            let q = v[(r.n() % v.len() as u64) as usize];
            let q2 = v[(r.n() % v.len() as u64) as usize];
            let mid = q + (q2 - q) * r.of(&[0.0, 0.5, 0.3, 1e-9 + 2.0 * eps]);
            let nn = match r.n() % 4 {
                0 => (q2 - q),
                1 => Vec3::new(1.0, 0.1, 0.0),
                2 => Vec3::new(1.0, 2.0, -0.7),
                _ => Vec3::new(0.3, 1.0, 0.2),
            };
            if nn.norm() < 1e-3 {
                continue;
            }
            let mut next = vec![];
            for (k, h) in hs.iter().enumerate() {
                let got = halves(
                    &mut t,
                    &format!("{what} split{s}.{k} at {mid:?} n {nn:?}"),
                    h,
                    mid,
                    nn,
                );
                if got.is_empty() {
                    next.push(h.clone())
                } else {
                    next.extend(got)
                }
            }
            hs = next;
        }
        // Halves put back together, and a drill through the touch.
        if hs.len() >= 2 {
            ask(&mut t, &format!("{what} rejoin"), || {
                body(topo::union(&hs[0], &hs[1], tol()))
            });
        }
        if pose.starts_with("pose0") {
            let d = cyl(2, (x + g, a), r.of(&[0.05, 0.1]), (-0.5, 0.9), 0.7);
            if let Some(h) = ask(&mut t, &format!("{what} drill"), || {
                body(topo::subtract(&u, &d, tol()))
            }) {
                if std::env::var("TE_SWAP").is_ok() {
                    swaps(&mut t, &what, &h);
                }
                halves(
                    &mut t,
                    &format!("{what} drill split"),
                    &h,
                    Point3::new(x + g, 0.0, 0.0),
                    Vec3::new(1.0, r.of(&[0.0, 0.2, 1.0]), 0.0),
                );
            }
        }
    }
    println!("eps {eps:e} seed {} {t:?}", seed());
}
/// Rings on plates: circles beside arcs and corners, split, split again, joined.
#[test]
#[ignore]
fn te_rings() {
    std::panic::set_hook(Box::new(|_| {}));
    let eps = tol().eps();
    let w = (0.2 * eps).sqrt() * 3.0;
    let mut r = Rng(seed());
    let mut t = T::default();
    for i in 0..n(100) {
        let near = |r: &mut Rng| {
            let s = r.of(&[1.0, -1.0, 0.0]);
            match r.n() % 3 {
                0 => s * eps * r.of(&[0.4, 3.0, 14.0, 100.0]),
                1 => s * w * 10f64.powf((r.n() % 1000) as f64 / 250.0 - 3.0),
                _ => s * r.of(&[0.05, 0.1]),
            }
        };
        let (a, b) = (near(&mut r), near(&mut r));
        let deg = r.of(&[0.0f64, 90.0, 180.0, 37.0, 211.0]).to_radians();
        let at = |q: f64, d: f64| p(q * (deg + d).cos(), q * (deg + d).sin());
        let sq = |s: f64| {
            vec![
                (p(-s, -s), 0.0),
                (p(s, -s), 0.0),
                (p(s, s), 0.0),
                (p(-s, s), 0.0),
            ]
        };
        let form = r.n() % 5;
        let loops = match form {
            0 => vec![
                sq(1.0),
                vec![
                    (at(0.6 + a, 0.0), 0.0),
                    (at(0.8, 0.2), 0.0),
                    (at(0.9, 0.0), 0.0),
                    (at(0.8, -0.2), 0.0),
                ]
                .into_iter()
                .rev()
                .collect(),
            ],
            1 => vec![sq(1.0), vec![(at(0.6 + a, 0.0), 1.0), (at(0.75, 0.0), 1.0)]],
            // Plate whose own rim is a square cutting the circle, or tangent to it.
            2 => vec![sq(0.6 + a)],
            3 => vec![vec![
                (p(-1.0, -1.0), 0.0),
                (p(1.0, -1.0), 0.0),
                (at(0.6 + a, 0.1), 0.0),
                (at(0.6 + b, 0.9), 0.0),
                (p(-1.0, 1.0), 0.0),
            ]],
            _ => vec![vec![(p(0.4 + 0.5, b), 1.0), (p(0.4 - 0.5, b), 1.0)]],
        };
        let Some(pl) = prism(loops) else { continue };
        let s = r.of(&[0.7f64, 0.0, -PI / 2.0]);
        let (sn, c) = s.sin_cos();
        let ring = rev(
            vec![
                (p(0.6 + 0.1 * c, 0.1 + 0.1 * sn), 1.0),
                (p(0.6 - 0.1 * c, 0.1 - 0.1 * sn), 1.0),
            ],
            Revolution::Full,
        );
        let ring = rot(&ring, Vec3::unit_x(), PI / 2.0);
        let lid = bx((r.of(&[-0.9, 0.0, a, 0.6]), 0.9), (-0.9, 0.9), (0.2, 0.4));
        let (pose, parts) = turned(&mut r, &[pl, ring, lid]);
        let what = format!(
            "ring #{i} form{form} a{a:e} b{b:e} deg{} s{s} {pose}",
            deg.to_degrees()
        );
        let Some(u) = ask(&mut t, &format!("{what} union"), || {
            body(topo::union(&parts[0], &parts[1], tol()))
        }) else {
            continue;
        };
        let u = ask(&mut t, &format!("{what} lid"), || {
            body(topo::union(&u, &parts[2], tol()))
        })
        .unwrap_or(u);
        if std::env::var("TE_SWAP").is_ok() {
            swaps(&mut t, &what, &u);
        }
        let v: Vec<_> = u.vertex_points().map(|(_, q)| q).collect();
        let mut hs = vec![u];
        for s in 0..2 {
            let q = v[(r.n() % v.len() as u64) as usize];
            let nn = r.of(&[
                (1.0, 0.0, 0.0),
                (0.0, 1.0, 0.0),
                (1.0, 1.0, 0.0),
                (1.0, 2.0, -0.7),
                (0.2, 0.1, 1.0),
            ]);
            let mut next = vec![];
            for (k, h) in hs.iter().enumerate() {
                let got = halves(
                    &mut t,
                    &format!("{what} split{s}.{k} at {q:?} n {nn:?}"),
                    h,
                    q,
                    Vec3::new(nn.0, nn.1, nn.2),
                );
                if got.is_empty() {
                    next.push(h.clone())
                } else {
                    next.extend(got)
                }
            }
            hs = next;
        }
        if hs.len() >= 2 {
            ask(&mut t, &format!("{what} rejoin"), || {
                body(topo::union(&hs[0], &hs[1], tol()))
            });
        }
    }
    println!("eps {eps:e} seed {} {t:?}", seed());
}
/// A ring laid on a plate by its record, then split, and split again: arcs of the circle.
#[test]
#[ignore]
fn te_ring_split() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut r = Rng(seed());
    let mut t = T::default();
    let mut laid = [0usize; 2];
    for i in 0..n(40) {
        let s = r.of(&[0.7f64, 0.0, 2.0]);
        let (sn, c) = s.sin_cos();
        let ring = rev(
            vec![
                (p(0.6 + 0.1 * c, 0.1 + 0.1 * sn), 1.0),
                (p(0.6 - 0.1 * c, 0.1 - 0.1 * sn), 1.0),
            ],
            Revolution::Full,
        );
        let mut ring = rot(&ring, Vec3::unit_x(), PI / 2.0);
        let half = r.n() % 3;
        if half > 0 {
            // Cut the ring first, so that its own caps end the arc.
            let a: f64 = r.of(&[0.0, 0.4, 1.3]);
            let pl = topo::test_support::split_plane(
                Point3::new(0.1, 0.0, 0.0),
                Vec3::new(a.cos(), a.sin(), 0.0),
                tol(),
            );
            if let Ok(s) = topo::split(&ring, &pl, tol()) {
                if let Some(b) = s.above.body() {
                    ring = b.clone();
                }
            }
        }
        let plate = bx((-1.0, 1.0), (-1.0, 1.0), (-0.3, 0.0));
        let (pose, parts) = turned(&mut r, &[plate, ring]);
        let mut g: topo::Body<f64> = parts[0].clone().into_body();
        topo::graft_disjoint(&mut g, &parts[1]).unwrap();
        let of = |f: &dyn Fn(&geom::Surface<f64>) -> bool| {
            g.faces()
                .map(|(k, _)| k)
                .filter(|&k| f(g.face_surface(k).unwrap()))
                .collect::<Vec<_>>()
        };
        let (tori, planes) = (
            of(&|s| matches!(s, geom::Surface::Torus { .. })),
            of(&|s| matches!(s, geom::Surface::Plane { .. })),
        );
        laid[0] += 1;
        let mut got = None;
        'f: for &a in &tori {
            for &b in &planes {
                // The ends stated by the ring's cap arcs, where cut.
                let arcs: Vec<_> = crate::common::cap_rims::face_edges(&g, a)
                    .into_iter()
                    .filter(|&e| {
                        let v = g.edge_vertices(e);
                        let _ = v;
                        true
                    })
                    .collect();
                for with in 0..(1u32 << arcs.len().min(6)) {
                    let mut l = vec![(Cell::Face(a), Cell::Face(b))];
                    l.extend(
                        arcs.iter()
                            .enumerate()
                            .filter(|(k, _)| with & (1 << k) != 0)
                            .map(|(_, &e)| (Cell::Edge(e), Cell::Face(b))),
                    );
                    let l: Vec<_> = l
                        .into_iter()
                        .filter(|&(x, y)| Contact::new(&g, x, y).is_ok())
                        .collect();
                    let rec = topo::test_support::records(&g, l);
                    if let Ok(b) = topo::finish(Built::of(g.clone()).recording(rec), tol()) {
                        got = Some((with.count_ones(), b));
                        break 'f;
                    }
                }
            }
        }
        let Some((k, u)) = got else {
            println!("#{i} half{half} {pose}: not laid");
            continue;
        };
        laid[1] += 1;
        te::take();
        let _ = topo::finish(
            Built::of(u.clone().into_body()).recording(u.records().clone()),
            tol(),
        );
        let l = te::take();
        println!(
            "#{i} half{half} ends stated {k}; asked {} ends {} rows {:?}",
            l.asked,
            l.ends,
            u.records()
                .rows()
                .iter()
                .map(|r| r.kind())
                .collect::<Vec<_>>()
        );
        let what = format!("laid #{i} half{half} s{s} ends{k} {pose}");
        let v: Vec<_> = parts[1]
            .vertex_points()
            .map(|(_, q)| q)
            .chain([Point3::new(0.05, 0.0, 0.0)])
            .collect();
        let mut hs = vec![u];
        for s in 0..2 {
            let q = v[(r.n() % v.len() as u64) as usize];
            let nn = r.of(&[
                (1.0, 0.0, 0.0),
                (0.0, 1.0, 0.0),
                (1.0, 1.0, 0.0),
                (1.0, 2.0, -0.7),
                (0.3, 1.0, 0.2),
            ]);
            let mut next = vec![];
            for (k, h) in hs.iter().enumerate() {
                let got = halves(
                    &mut t,
                    &format!("{what} split{s}.{k} at {q:?} n {nn:?}"),
                    h,
                    q,
                    Vec3::new(nn.0, nn.1, nn.2),
                );
                if got.is_empty() {
                    next.push(h.clone())
                } else {
                    next.extend(got)
                }
            }
            hs = next;
        }
    }
    println!("eps {:e} seed {} laid {laid:?} {t:?}", tol().eps(), seed());
}
/// What a user reads where one record of an end is gone, by the finish and by the union that is handed it.
#[test]
#[ignore]
fn te_findings() {
    let pl = |x1: f64| bx((-1.0, x1), (-0.5, 0.5), (-0.3, 0.0));
    for (nm, a, b) in [
        (
            "inside",
            pl(1.0),
            cyl(0, (0.0, 0.25), 0.25, (-0.6, 0.6), 0.7),
        ),
        (
            "vertex inside",
            pl(1.0),
            cyl(0, (0.0, 0.25), 0.25, (-0.6, 0.6), -PI / 2.0),
        ),
        ("over", pl(0.3), cyl(0, (0.0, 0.25), 0.25, (-0.6, 0.6), 0.7)),
        (
            "flush",
            pl(0.6),
            cyl(0, (0.0, 0.25), 0.25, (-0.6, 0.6), 0.7),
        ),
        (
            "flush vertex",
            pl(0.6),
            cyl(0, (0.0, 0.25), 0.25, (-0.6, 0.6), -PI / 2.0),
        ),
        (
            "rods",
            cyl(0, (0.0, 0.25), 0.25, (-1.0, 0.6), 0.7),
            cyl(0, (0.5, 0.25), 0.25, (-0.6, 0.6), 0.7),
        ),
    ] {
        let u = match body(topo::union(&a, &b, tol())) {
            Ok(u) => u,
            Err(e) => {
                println!("{nm}: {e:.200}");
                continue;
            }
        };
        let rows = u.records().rows();
        println!(
            "== {nm}: {:?}",
            rows.iter().map(|r| r.kind()).collect::<Vec<_>>()
        );
        for i in 0..rows.len() {
            if matches!(rows[i].kind(), ContactKind::FaceFace(..)) {
                continue;
            }
            let kept: ContactRecords = rows
                .iter()
                .enumerate()
                .filter(|&(j, _)| j != i)
                .map(|(_, r)| r.clone())
                .collect();
            for m in [0, te::OFF] {
                te::set(m);
                if m == 0 {
                    match u.validate_pseudomanifold(&kept, tol()) {
                        Ok(_) => println!("   validate ok"),
                        Err(v) => {
                            for e in v.iter() {
                                println!("   validate: {e}  {e:?}")
                            }
                        }
                    }
                    let split = topo::test_support::split_plane(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::new(1.0, 0.0, 0.0),
                        tol(),
                    );
                    let _ = split;
                }
                match topo::finish(
                    Built::of(u.clone().into_body()).recording(kept.clone()),
                    tol(),
                ) {
                    Ok(_) => println!(" -{:?} mode{m}: finishes", rows[i].kind()),
                    Err(e) => {
                        println!(" -{:?} mode{m}: {e}", rows[i].kind());
                        if m == 0 {
                            println!("     {e:?}")
                        }
                    }
                }
            }
            te::set(0);
        }
    }
}
/// The gate over `u` with its records, and with each one, and each two, left out: on against every mutant.
fn guards(t: &mut T, what: &str, u: &B) {
    let rows = u.records().rows();
    if !rows
        .iter()
        .any(|r| matches!(r.kind(), ContactKind::FaceFace(..)))
    {
        return;
    }
    let k: Vec<usize> = (0..rows.len())
        .filter(|&i| !matches!(rows[i].kind(), ContactKind::FaceFace(..)))
        .collect();
    let mut outs: Vec<Vec<usize>> = vec![vec![]];
    outs.extend(k.iter().map(|&i| vec![i]));
    for (a, &i) in k.iter().enumerate() {
        for &j in &k[a + 1..] {
            outs.push(vec![i, j]);
        }
    }
    for out in outs.into_iter().take(24) {
        let kept: ContactRecords = rows
            .iter()
            .enumerate()
            .filter(|(j, _)| !out.contains(j))
            .map(|(_, r)| r.clone())
            .collect();
        let go = |m| {
            te::set(m);
            let g = topo::finish(
                Built::of(u.clone().into_body()).recording(kept.clone()),
                tol(),
            );
            te::set(0);
            g.map(|_| ()).map_err(|e| format!("{e:?}"))
        };
        if go(te::OFF).is_err() {
            continue;
        }
        t.swap += 1;
        let on = go(0);
        if out.is_empty() && on.is_err() {
            t.newly += 1;
            println!("NEWLY gate {what}: {on:.400?}");
        }
        for m in 1..=4u32 {
            let g = go(256 << m);
            if g != on {
                let flips = g.is_ok() != on.is_ok();
                t.mutants[m as usize - 1] += usize::from(flips);
                println!(
                    "{} {m} without {:?}: on {} mutant {} {what}: {:.300}",
                    if flips { "GUARD" } else { "WORDS" },
                    out.iter().map(|&i| rows[i].kind()).collect::<Vec<_>>(),
                    on.is_ok(),
                    g.is_ok(),
                    format!("{:?}", g.as_ref().err().or(on.as_ref().err()))
                );
            }
        }
    }
}
/// A rod whose rims are one closed edge each, its seam a hair from the line; the plate's tip a hair from where the rim stands.
#[test]
#[ignore]
fn te_closed() {
    std::panic::set_hook(Box::new(|_| {}));
    let (eps, w) = (tol().eps(), width());
    let mut r = Rng(seed());
    let mut t = T::default();
    for i in 0..n(100) {
        let k = |r: &mut Rng| r.of(&[1.0, -1.0]) * w * r.of(&[0.05, 0.1, 0.2, 0.3, 0.45, 0.6, 0.9]);
        let (h, phi) = (k(&mut r), k(&mut r) / 0.25);
        // About y, from 0 to .6, then laid along x with its seam at the bottom, off by phi.
        let rod = rev(
            vec![
                (p(0.0, 0.0), 0.0),
                (p(0.25, 0.0), 0.0),
                (p(0.25, 0.6), 0.0),
                (p(0.0, 0.6), 0.0),
            ],
            Revolution::Full,
        );
        let rod = rot(&rod, Vec3::unit_z(), PI / 2.0); // y to -x
        let at = r.of(&[0.0, PI / 2.0, PI, -PI / 2.0]);
        let rod = rot(&rod, Vec3::unit_x(), at + phi);
        let rod = shift(&rod, Vec3::new(0.0, 0.0, 0.25));
        let form = r.n() % 4;
        let l = r.of(&[0.05, 0.2]);
        let c = |v: &[(f64, f64)]| v.iter().map(|&(x, y)| (p(x, y), 0.0)).collect::<Vec<_>>();
        let rim = c(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)]);
        let s = h.signum();
        let hole = |v: &[(f64, f64)]| {
            let mut v = c(v);
            if s > 0.0 {
                v.reverse();
            }
            v
        };
        let loops = match form {
            0 => vec![rim, hole(&[(0.0, h), (-l, h + s * 0.2), (l, h + s * 0.2)])],
            1 => vec![rim, hole(&[(0.0, h), (0.0, h + s * 0.2), (l, h + s * 0.2)])],
            2 => vec![c(&[
                (-1.0, -0.5),
                (0.0, -0.5),
                (0.0, h),
                (l, 0.5),
                (-1.0, 0.5),
            ])],
            _ => vec![
                rim,
                hole(&[(0.0, h), (0.0, h + s * 0.2), (l, h + s * 0.2), (l, h)]),
            ],
        };
        let Some(pl) = prism(loops) else { continue };
        let what = format!("closed #{i} form{form} h{h:e} phi{phi:e} at{at} l{l}");
        let Some(u) = ask(&mut t, &what, || body(topo::union(&pl, &rod, tol()))) else {
            continue;
        };
        guards(&mut t, &what, &u);
        for x in [-0.3, 5.0 * eps, -20.0 * eps] {
            for hh in halves(
                &mut t,
                &format!("{what} split {x}"),
                &u,
                Point3::new(x, 0.0, 0.0),
                Vec3::new(r.of(&[0.1, 1.0]), 1.0, 0.0),
            ) {
                guards(&mut t, &format!("{what} half {x}"), &hh);
            }
        }
    }
    println!("eps {eps:e} seed {} {t:?}", seed());
}
/// Webs, slots and sides in band of the line, in both faces.
#[test]
#[ignore]
fn te_tight() {
    std::panic::set_hook(Box::new(|_| {}));
    let eps = tol().eps();
    let mut r = Rng(seed());
    let mut t = T::default();
    for i in 0..n(100) {
        let e = |r: &mut Rng| {
            r.of(&[1.0, -1.0])
                * eps
                * r.of(&[0.0, 0.5, 1.5, 3.0, 6.0, 9.0, 12.0, 20.0, 35.0, 60.0, 200.0])
        };
        let g = |r: &mut Rng| eps * r.of(&[12.0, 15.0, 19.0, 22.0, 30.0, 50.0]);
        let (a, b, x, web, l) = (
            e(&mut r),
            e(&mut r),
            r.of(&[-0.3, 0.0]),
            g(&mut r),
            r.of(&[0.01, 0.2]),
        );
        let c = |v: &[(f64, f64)]| v.iter().map(|&(x, y)| (p(x, y), 0.0)).collect::<Vec<_>>();
        let form = r.n() % 5;
        let rim = c(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)]);
        let sl = r.of(&[0.0, 0.05, -0.05, 0.3]);
        let slot = |x0: f64, x1: f64, y0: f64, y1: f64, s: f64| {
            c(&[(x0, y0), (x1, y0), (x1 + s, y1), (x0 + s, y1)])
        };
        let loops = match form {
            0 => vec![
                rim,
                slot(x - 0.1, x, -0.1, 0.1, sl),
                slot(x + web, x + web + 0.1, -0.1, 0.1, sl),
            ],
            1 => vec![rim, slot(x, x + web, -0.1, 0.1, sl)],
            2 => vec![rim, c(&[(x, a), (x + l, b), (x + l, 0.2), (x, 0.2)])],
            3 => vec![
                rim,
                slot(x - 0.1, x, -0.1, 0.1, sl),
                c(&[
                    (x + web, a),
                    (x + web + l, b),
                    (x + web + l, 0.2),
                    (x + web, 0.2),
                ]),
            ],
            _ => vec![c(&[
                (-1.0, -0.5),
                (x, -0.5),
                (x + sl, a),
                (x + sl + l, b),
                (x + l, 0.5),
                (-1.0, 0.5),
            ])],
        };
        let Some(pl) = prism(loops) else { continue };
        let stop = x + e(&mut r);
        let mut rod = cyl(0, (0.0, 0.25), 0.25, (-0.6, r.of(&[0.6, stop])), 0.7);
        let cut = r.n() % 4;
        let x2 = x + e(&mut r);
        let tool = match cut {
            0 => Some(bx((x2, x2 + 0.1), (-0.2, 0.2), (-1.0, 0.02))),
            1 => Some(bx(
                (x2, x2 + 0.1),
                (r.of(&[1.0, -1.0]) * 6.0 * eps, 0.2),
                (-1.0, 0.02),
            )),
            2 => Some(bx((x2 - 0.05, x2 + 0.1), (e(&mut r), 0.2), (-1.0, 0.02))),
            _ => None,
        };
        if let Some(q) = tool {
            let Ok(v) = body(topo::subtract(&rod, &q, tol())) else {
                continue;
            };
            rod = v;
        }
        let what = format!(
            "tight #{i} form{form} a{a:e} b{b:e} x{x} web{web:e} l{l} sl{sl} cut{cut} x2-x{:e}",
            x2 - x
        );
        let Some(u) = ask(&mut t, &what, || body(topo::union(&pl, &rod, tol()))) else {
            continue;
        };
        guards(&mut t, &what, &u);
        for _ in 0..2 {
            let q = x + e(&mut r);
            let k = r.of(&[0.05, 0.3, 1.0, -0.2]);
            for hh in halves(
                &mut t,
                &format!("{what} split {q} k{k}"),
                &u,
                Point3::new(q, 0.0, 0.0),
                Vec3::new(k, 1.0, 0.0),
            ) {
                guards(&mut t, &format!("{what} half {q} k{k}"), &hh);
            }
        }
    }
    println!("eps {eps:e} seed {} {t:?}", seed());
}
/// The same laid by hand: the plate's tip recorded on the closed rim, and the rim not recorded on the plate.
#[test]
#[ignore]
fn te_closed_laid() {
    let w = width();
    for at in [0.0, PI / 2.0, PI, -PI / 2.0] {
        for h in [0.1, 0.3, -0.1, -0.3] {
            for ph in [0.5, -0.5, 1.5, 0.0] {
                let rod = rev(
                    vec![
                        (p(0.0, 0.0), 0.0),
                        (p(0.25, 0.0), 0.0),
                        (p(0.25, 0.6), 0.0),
                        (p(0.0, 0.6), 0.0),
                    ],
                    Revolution::Full,
                );
                let rod = rot(
                    &rot(&rod, Vec3::unit_z(), PI / 2.0),
                    Vec3::unit_x(),
                    at + ph * h * w / 0.25,
                );
                let rod = shift(&rod, Vec3::new(0.0, 0.0, 0.25));
                let s = h.signum();
                let mut hole = vec![
                    (p(0.0, h * w), 0.0),
                    (p(0.1, h * w + s * 0.2), 0.0),
                    (p(-0.1, h * w + s * 0.2), 0.0),
                ];
                if s < 0.0 {
                    hole.reverse();
                }
                let rim = vec![
                    (p(-1.0, -0.5), 0.0),
                    (p(1.0, -0.5), 0.0),
                    (p(1.0, 0.5), 0.0),
                    (p(-1.0, 0.5), 0.0),
                ];
                let Some(pl) = prism(vec![rim, hole]) else {
                    println!("no plate");
                    continue;
                };
                let mut g: topo::Body<f64> = pl.clone().into_body();
                topo::graft_disjoint(&mut g, &rod).unwrap();
                let tip = g
                    .vertex_points()
                    .find(|(_, q)| q.x == 0.0 && q.y == h * w && q.z.abs() < 1e-9)
                    .unwrap()
                    .0;
                let top = g
                    .faces()
                    .map(|(f, _)| f)
                    .find(|&f| {
                        let e = crate::common::cap_rims::face_edges(&g, f);
                        e.len() == 7
                            && e.iter().all(|&e| {
                                let (a, b) = g.edge_vertices(e).unwrap();
                                g.vertex_points()
                                    .filter(|x| x.0 == a || x.0 == b)
                                    .all(|x| x.1.z.abs() < 1e-9)
                            })
                    })
                    .unwrap();
                let rims: Vec<_> = g
                    .edges()
                    .map(|(e, _)| e)
                    .filter(|&e| {
                        g.stored_curve(e)
                            .is_ok_and(|c| matches!(c.carrier(), geom::Curve3::Circle(_)))
                    })
                    .collect();
                let near0 = |e| {
                    let c = g.stored_curve(e).unwrap();
                    let (a, _) = c.params();
                    c.carrier().eval(a).x.abs() < 1e-3
                };
                let walls: Vec<_> = g
                    .faces()
                    .map(|(f, _)| f)
                    .filter(|&f| matches!(g.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
                    .collect();
                let (r0, r1): (Vec<_>, Vec<_>) = rims.iter().copied().partition(|&e| near0(e));
                for &wall in &walls {
                    let base = vec![
                        (Cell::Face(top), Cell::Face(wall)),
                        (Cell::Edge(r1[0]), Cell::Face(top)),
                    ];
                    for (nm, more) in [
                        ("none", vec![]),
                        ("tip on rim", vec![(Cell::Vertex(tip), Cell::Edge(r0[0]))]),
                        ("rim on top", vec![(Cell::Edge(r0[0]), Cell::Face(top))]),
                        (
                            "both",
                            vec![
                                (Cell::Vertex(tip), Cell::Edge(r0[0])),
                                (Cell::Edge(r0[0]), Cell::Face(top)),
                            ],
                        ),
                    ] {
                        let rec = topo::test_support::records(
                            &g,
                            base.iter().cloned().chain(more).collect::<Vec<_>>(),
                        );
                        let go = |m| {
                            te::set(m);
                            let q =
                                topo::finish(Built::of(g.clone()).recording(rec.clone()), tol());
                            te::set(0);
                            q.map(|_| "ok").map_err(|e| format!("{e:?}"))
                        };
                        println!(
                            "at{at:.2} h{h} ph{ph} rims {} {} {nm}: off {:?} on {:.150} mutant1 {:?}",
                            r0.len(),
                            r1.len(),
                            go(te::OFF).is_ok(),
                            format!("{:?}", go(0)),
                            go(512).is_ok()
                        );
                    }
                }
            }
        }
    }
}

/// `g` with the records its own census asks for, the check off: `None` where it settles on none.
fn completed(g: &topo::Body<f64>, mut l: Vec<(Cell, Cell)>) -> Option<B> {
    use topo::ValidationError as V;
    te::set(te::OFF);
    let mut got = None;
    for _ in 0..8 {
        let rec = topo::test_support::records(g, l.clone());
        if let Ok(b) = topo::finish(Built::of(g.clone()).recording(rec.clone()), tol()) {
            got = Some(b);
            break;
        }
        let Err(f) = topo::validate_pseudomanifold(g, &rec, tol()) else {
            break;
        };
        let was = l.len();
        for e in f.iter() {
            if let V::UnrecordedContact { .. } = e {
                let Some(row) = topo::census_contact_row(e) else {
                    continue;
                };
                let [a, b] = row.cells;
                if !l.contains(&(a, b)) && Contact::new(g, a, b).is_ok() {
                    l.push((a, b));
                }
            }
        }
        if l.len() == was {
            break;
        }
    }
    te::set(0);
    got
}
/// Plate and rod laid by hand, in-band sides of either, each record its census asks for.
#[test]
#[ignore]
fn te_laid_tight() {
    std::panic::set_hook(Box::new(|_| {}));
    let eps = tol().eps();
    let mut r = Rng(seed());
    let mut t = T::default();
    let mut laid = [0usize; 2];
    for i in 0..n(300) {
        let e = |r: &mut Rng| {
            eps * r.of(&[
                0.0, 0.9, -0.9, 2.0, -2.0, 5.0, -5.0, 9.5, -9.5, -9.9, 10.5, -10.1, -10.5, 11.0,
                -11.0, 13.0, -13.0, 20.0, -20.0, 40.0, -40.0, 200.0, -200.0, 1e4, -1e4,
            ])
        };
        let c = |v: &[(f64, f64)]| v.iter().map(|&(x, y)| (p(x, y), 0.0)).collect::<Vec<_>>();
        let (a, b, d) = (e(&mut r), e(&mut r), e(&mut r));
        let form = r.n() % 5;
        let web = eps * r.of(&[12.0, 15.0, 19.0, 22.0, 30.0]);
        let rim = c(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)]);
        let loops = match form {
            // The plate above a side in band of the line.
            0 => vec![c(&[
                (-1.0, -0.5),
                (0.0, -0.5),
                (0.0, a),
                (0.5, b),
                (0.5, 0.5),
                (-1.0, 0.5),
            ])],
            1 => vec![c(&[
                (-1.0, -0.5),
                (0.0, -0.5),
                (0.0, a),
                (0.25, d),
                (0.5, b),
                (0.5, 0.5),
                (-1.0, 0.5),
            ])],
            2 => vec![rim, c(&[(0.0, a), (0.5, b), (0.5, 0.3), (0.0, 0.3)])],
            3 => vec![
                rim,
                c(&[(0.0, -0.1), (0.1, -0.1), (0.1, 0.1), (0.0, 0.1)]),
                c(&[(0.1 + web, a), (0.5, b), (0.5, 0.3), (0.1 + web, 0.3)]),
            ],
            _ => vec![rim, c(&[(0.0, -0.1), (web, -0.1), (web, 0.1), (0.0, 0.1)])],
        };
        let Some(pl) = prism(loops) else { continue };
        let mut rod = cyl(
            0,
            (0.0, 0.25),
            0.25,
            (-0.6, r.of(&[0.7, 0.3])),
            r.of(&[0.7, 2.1]),
        );
        let cut = r.n() % 4;
        let (q, f, x) = (e(&mut r), e(&mut r), r.of(&[0.05, 0.25, 0.4]));
        let wd = r.of(&[0.1, 0.01, 1e3 * eps, 30.0 * eps]);
        // A notch in the rod from the side, its tip or its end at y = q.
        let tool = match cut {
            0 => Some(vec![
                (p(x - wd, -0.3), 0.0),
                (p(x + wd, -0.3), 0.0),
                (p(x, q), 0.0),
            ]),
            1 => Some(vec![
                (p(x - wd, -0.3), 0.0),
                (p(x + wd, -0.3), 0.0),
                (p(x + wd, q), 0.0),
                (p(x - wd, f), 0.0),
            ]),
            2 => Some(vec![
                (p(x - wd, -0.3), 0.0),
                (p(x + wd, -0.3), 0.0),
                (p(x + wd, 0.3), 0.0),
                (p(x - wd, 0.3), 0.0),
            ]),
            _ => None,
        };
        if let Some(v) = tool {
            let Some(q) = prism(vec![v]) else { continue };
            let q = shift(&q, Vec3::new(0.0, 0.0, 0.1));
            let Ok(v) = body(topo::subtract(&rod, &q, tol())) else {
                continue;
            };
            rod = v;
        }
        let what = format!(
            "laid tight #{i} form{form} a{a:e} b{b:e} d{d:e} web{web:e} cut{cut} q{q:e} f{f:e} x{x} wd{wd}"
        );
        laid[0] += 1;
        let mut g: topo::Body<f64> = pl.clone().into_body();
        if topo::graft_disjoint(&mut g, &rod).is_err() {
            continue;
        }
        let flat: Vec<_> = g
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| {
                let e = crate::common::cap_rims::face_edges(&g, f);
                !e.is_empty()
                    && e.iter().all(|&e| {
                        let (a, b) = g.edge_vertices(e).unwrap();
                        g.vertex_points()
                            .filter(|x| x.0 == a || x.0 == b)
                            .all(|x| x.1.z.abs() < 1e-9)
                    })
            })
            .collect();
        let walls: Vec<_> = g
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| matches!(g.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
            .collect();
        let Some(u) = flat
            .iter()
            .flat_map(|&a| walls.iter().map(move |&b| (Cell::Face(a), Cell::Face(b))))
            .find_map(|q| completed(&g, vec![q]))
        else {
            continue;
        };
        let ff = u.records().rows().iter().find_map(|r| match r.kind() {
            ContactKind::FaceFace(a, b) => Some((a, b)),
            _ => None,
        });
        let Some((fa, fb)) = ff else { continue };
        laid[1] += 1;
        let base: Vec<_> = u
            .records()
            .rows()
            .iter()
            .map(|r| {
                let [x, y] = cells(r.kind());
                (x, y)
            })
            .collect();
        let near = |f| -> Vec<Cell> {
            let es = crate::common::cap_rims::face_edges(&g, f);
            let mut out: Vec<Cell> = es.iter().map(|&e| Cell::Edge(e)).collect();
            for &e in &es {
                let (a, b) = g.edge_vertices(e).unwrap();
                for v in [a, b] {
                    let q = g.vertex_points().find(|x| x.0 == v).unwrap().1;
                    if q.z.abs() < 20.0 * eps && !out.contains(&Cell::Vertex(v)) {
                        out.push(Cell::Vertex(v));
                    }
                }
            }
            out
        };
        let (ca, cb) = (near(fa), near(fb));
        let ok = |l: &Vec<(Cell, Cell)>, m: u32| {
            te::set(m);
            let q = topo::finish(
                Built::of(g.clone()).recording(topo::test_support::records(&g, l.clone())),
                tol(),
            );
            te::set(0);
            q.map(|_| ()).map_err(|e| format!("{e:?}"))
        };
        let mut cand: Vec<(Cell, Cell)> = ca
            .iter()
            .map(|&c| (c, Cell::Face(fb)))
            .chain(cb.iter().map(|&c| (c, Cell::Face(fa))))
            .collect();
        for &x in &ca {
            for &y in &cb {
                cand.push((x, y));
            }
        }
        let mut good = vec![];
        for c in cand {
            if Contact::new(&g, c.0, c.1).is_err() || base.contains(&c) {
                continue;
            }
            let mut l = base.clone();
            l.push(c);
            if ok(&l, te::OFF).is_ok() {
                good.push(c);
            }
        }
        te::take();
        let _ = ok(&base, te::OFF);
        let l = te::take();
        t.ends += l.ends;
        t.unread += l.unread;
        let mut seen = [0usize; 2];
        for k in 0..24 {
            let l: Vec<_> = base
                .iter()
                .copied()
                .chain(good.iter().copied().filter(|_| k == 0 || r.n() % 3 > 0))
                .collect();
            if ok(&l, te::OFF).is_err() {
                continue;
            }
            let on = ok(&l, 0);
            t.swap += 1;
            seen[usize::from(on.is_ok())] += 1;
            for m in 1..=4u32 {
                let q = ok(&l, 256 << m);
                if q != on {
                    let flips = q.is_ok() != on.is_ok();
                    t.mutants[m as usize - 1] += usize::from(flips);
                    println!(
                        "{} {m} on {} mutant {} {what}: {:.500}",
                        if flips { "GUARD" } else { "WORDS" },
                        on.is_ok(),
                        q.is_ok(),
                        format!("{:?}", q.as_ref().err().or(on.as_ref().err()))
                    );
                    if flips {
                        println!(
                            "   records {:?}",
                            l.iter()
                                .map(|&(x, y)| format!("{} x {}", say(&g, x), say(&g, y)))
                                .collect::<Vec<_>>()
                        );
                    }
                }
            }
        }
        println!(
            "LAID ends {} unread {} good {} refused/ok {seen:?} {what}",
            t.ends,
            t.unread,
            good.len()
        );
    }
    println!("eps {eps:e} seed {} laid {laid:?} {t:?}", seed());
}
/// Plate and rod laid by hand, in-band sides of either, each record its census asks for.
#[test]
#[ignore]
fn te_read_tight() {
    std::panic::set_hook(Box::new(|_| {}));
    let eps = tol().eps();
    let mut r = Rng(seed());
    let mut t = T::default();
    let mut laid = [0usize; 2];
    for i in 0..n(300) {
        let e = |r: &mut Rng| {
            eps * r.of(&[
                0.0, 0.9, -0.9, 2.0, -2.0, 5.0, -5.0, 9.5, -9.5, -9.9, 10.5, -10.1, -10.5, 11.0,
                -11.0, 13.0, -13.0, 20.0, -20.0, 40.0, -40.0, 200.0, -200.0, 1e4, -1e4,
            ])
        };
        let c = |v: &[(f64, f64)]| v.iter().map(|&(x, y)| (p(x, y), 0.0)).collect::<Vec<_>>();
        let (a, b, d) = (e(&mut r), e(&mut r), e(&mut r));
        let form = r.n() % 5;
        let web = eps * r.of(&[12.0, 15.0, 19.0, 22.0, 30.0]);
        let rim = c(&[(-1.0, -0.5), (1.0, -0.5), (1.0, 0.5), (-1.0, 0.5)]);
        let loops = match form {
            // The plate above a side in band of the line.
            0 => vec![c(&[
                (-1.0, -0.5),
                (0.0, -0.5),
                (0.0, a),
                (0.5, b),
                (0.5, 0.5),
                (-1.0, 0.5),
            ])],
            1 => vec![c(&[
                (-1.0, -0.5),
                (0.0, -0.5),
                (0.0, a),
                (0.25, d),
                (0.5, b),
                (0.5, 0.5),
                (-1.0, 0.5),
            ])],
            2 => vec![rim, c(&[(0.0, a), (0.5, b), (0.5, 0.3), (0.0, 0.3)])],
            3 => vec![
                rim,
                c(&[(0.0, -0.1), (0.1, -0.1), (0.1, 0.1), (0.0, 0.1)]),
                c(&[(0.1 + web, a), (0.5, b), (0.5, 0.3), (0.1 + web, 0.3)]),
            ],
            _ => vec![rim, c(&[(0.0, -0.1), (web, -0.1), (web, 0.1), (0.0, 0.1)])],
        };
        let Some(pl) = prism(loops) else { continue };
        let mut rod = cyl(
            0,
            (0.0, 0.25),
            0.25,
            (-0.6, r.of(&[0.7, 0.3])),
            r.of(&[0.7, 2.1]),
        );
        let cut = r.n() % 4;
        let (q, f, x) = (e(&mut r), e(&mut r), r.of(&[0.05, 0.25, 0.4]));
        let wd = r.of(&[0.1, 0.01, 1e3 * eps, 30.0 * eps]);
        // A notch in the rod from the side, its tip or its end at y = q.
        let tool = match cut {
            0 => Some(vec![
                (p(x - wd, -0.3), 0.0),
                (p(x + wd, -0.3), 0.0),
                (p(x, q), 0.0),
            ]),
            1 => Some(vec![
                (p(x - wd, -0.3), 0.0),
                (p(x + wd, -0.3), 0.0),
                (p(x + wd, q), 0.0),
                (p(x - wd, f), 0.0),
            ]),
            2 => Some(vec![
                (p(x - wd, -0.3), 0.0),
                (p(x + wd, -0.3), 0.0),
                (p(x + wd, 0.3), 0.0),
                (p(x - wd, 0.3), 0.0),
            ]),
            _ => None,
        };
        if let Some(v) = tool {
            let Some(q) = prism(vec![v]) else { continue };
            let q = shift(&q, Vec3::new(0.0, 0.0, 0.1));
            let Ok(v) = body(topo::subtract(&rod, &q, tol())) else {
                continue;
            };
            rod = v;
        }
        let what = format!(
            "laid tight #{i} form{form} a{a:e} b{b:e} d{d:e} web{web:e} cut{cut} q{q:e} f{f:e} x{x} wd{wd}"
        );
        laid[0] += 1;
        let mut g: topo::Body<f64> = pl.clone().into_body();
        if topo::graft_disjoint(&mut g, &rod).is_err() {
            continue;
        }
        let flat: Vec<_> = g
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| {
                let e = crate::common::cap_rims::face_edges(&g, f);
                !e.is_empty()
                    && e.iter().all(|&e| {
                        let (a, b) = g.edge_vertices(e).unwrap();
                        g.vertex_points()
                            .filter(|x| x.0 == a || x.0 == b)
                            .all(|x| x.1.z.abs() < 1e-9)
                    })
            })
            .collect();
        let walls: Vec<_> = g
            .faces()
            .map(|(f, _)| f)
            .filter(|&f| matches!(g.face_surface(f), Ok(geom::Surface::Cylinder { .. })))
            .collect();
        for &fa in &flat {
            for &fb in &walls {
                let base = vec![(Cell::Face(fa), Cell::Face(fb))];
                let read = |l: &Vec<(Cell, Cell)>, m: u32| {
                    te::set(m | te::OFF);
                    te::take();
                    let q = topo::finish(
                        Built::of(g.clone()).recording(topo::test_support::records(&g, l.clone())),
                        tol(),
                    )
                    .is_ok();
                    te::set(0);
                    (q, te::take())
                };
                let (_, l0) = read(&base, 0);
                if l0.asked == 0 || l0.unread == 0 && r.n() % 4 > 0 {
                    continue;
                }
                laid[1] += 1;
                t.ends += l0.ends;
                t.unread += l0.unread;
                let near = |f| -> Vec<Cell> {
                    let es = crate::common::cap_rims::face_edges(&g, f);
                    let mut out: Vec<Cell> = es.iter().map(|&e| Cell::Edge(e)).collect();
                    for &e in &es {
                        let (a, b) = g.edge_vertices(e).unwrap();
                        for v in [a, b] {
                            let q = g.vertex_points().find(|x| x.0 == v).unwrap().1;
                            if q.z.abs() < 20.0 * eps && !out.contains(&Cell::Vertex(v)) {
                                out.push(Cell::Vertex(v));
                            }
                        }
                    }
                    out
                };
                let (ca, cb) = (near(fa), near(fb));
                let mut cand: Vec<(Cell, Cell)> = ca
                    .iter()
                    .map(|&c| (c, Cell::Face(fb)))
                    .chain(cb.iter().map(|&c| (c, Cell::Face(fa))))
                    .collect();
                for &x in &ca {
                    for &y in &cb {
                        cand.push((x, y));
                    }
                }
                cand.retain(|c| Contact::new(&g, c.0, c.1).is_ok());
                for k in 0..8 {
                    let l: Vec<_> = base
                        .iter()
                        .copied()
                        .chain(cand.iter().copied().filter(|c| {
                            if k % 2 == 0 {
                                r.n() % 3 > 0
                            } else {
                                matches!(c.0, Cell::Vertex(_)) && r.n() % 4 > 0
                            }
                        }))
                        .collect();
                    let (off, l0) = read(&l, 0);
                    t.swap += 1;
                    for m in 1..=4u32 {
                        let (_, l1) = read(&l, 256 << m);
                        if l1.found.is_empty() != l0.found.is_empty() {
                            t.mutants[m as usize - 1] += 1;
                            println!(
                                "READ {m} off {off} clean {} mutant clean {} {what}",
                                l0.found.is_empty(),
                                l1.found.is_empty()
                            );
                        }
                    }
                }
            }
        }
    }
    println!("eps {eps:e} seed {} laid {laid:?} {t:?}", seed());
}
fn dump_small(u: &B) {
    println!(
        "   records {:?}",
        u.records()
            .rows()
            .iter()
            .map(|r| {
                let [x, y] = cells(r.kind());
                format!("{} x {}", say(u, x), say(u, y))
            })
            .collect::<Vec<_>>()
    );
}
