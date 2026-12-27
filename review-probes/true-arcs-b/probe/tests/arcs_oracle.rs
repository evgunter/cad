//! Claim 1: what `Pinches::read_point` reads, dumped by a scratch line in the
//! reader (`PINCH_DUMP`), held to an oracle that uses neither `arcs` nor
//! `first_back`: points of a small circle about the point, each asked whether
//! it lies in the face by the face's loops in the operand as it was handed in.
#![allow(clippy::all)]

mod common;
use common::*;
use std::collections::BTreeMap;
use topo::AtRestBody;

fn floats(s: &str) -> Vec<f64> {
    // "Vec3 { x: 0.0, y: -1.0, z: 0.0 }" or "Point3 { .. }"
    s.split(|c| c == ',' || c == '}')
        .filter_map(|part| part.rsplit(':').next()?.trim().parse::<f64>().ok())
        .collect()
}

fn v3(s: &str) -> [f64; 3] {
    let f = floats(s);
    assert_eq!(f.len(), 3, "{s}");
    [f[0], f[1], f[2]]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let n = dot(a, a).sqrt();
    [a[0] / n, a[1] / n, a[2] / n]
}

#[derive(Default)]
struct Tally {
    by_arcs: usize,
    by_corners: usize,
    unread: BTreeMap<String, usize>,
    widths: BTreeMap<i64, usize>,
    between: usize,
    passes: BTreeMap<usize, usize>,
    wrong: Vec<String>,
}

/// Holds one dumped line to the face's loops in `body`.
fn check(line: &str, body: &AtRestBody<f64>, what: &str, t: &mut Tally) {
    let f: Vec<&str> = line.split('|').collect();
    let (face, p, n, passes, status, arcs) = (f[2], v3(f[3]), unit(v3(f[4])), f[5], f[6], f[7]);
    if let Some(why) = status.strip_prefix("unread:") {
        *t.unread.entry(why.split(|c| c == '(' || c == ' ').next().unwrap().to_string()).or_default() += 1;
        return;
    }
    *t.passes.entry(passes.parse().unwrap()).or_default() += 1;
    let seed = if n[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
    let e0 = unit(cross(n, seed));
    let e = [e0, cross(n, e0)];
    let pts: BTreeMap<String, [f64; 3]> = body
        .vertex_points()
        .map(|(v, q)| (format!("{v:?}"), [q.x, q.y, q.z]))
        .collect();
    let mut edges: Vec<[(f64, f64); 2]> = Vec::new();
    for (key, l) in body.loops() {
        if format!("{:?}", l.face) != face {
            continue;
        }
        let vs = body.loop_vertices(key).unwrap();
        let at: Vec<(f64, f64)> = vs
            .iter()
            .map(|v| {
                let q = pts[&format!("{v:?}")];
                let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
                (dot(d, e[0]), dot(d, e[1]))
            })
            .collect();
        for i in 0..at.len() {
            edges.push([at[i], at[(i + 1) % at.len()]]);
        }
    }
    assert!(!edges.is_empty(), "{what}: face {face} has no loop in the operand");
    let holds = |th: f64| {
        let (x, y) = (1e-4 * th.cos(), 1e-4 * th.sin());
        edges
            .iter()
            .filter(|[a, b]| (a.1 > y) != (b.1 > y) && x < a.0 + (b.0 - a.0) * (y - a.1) / (b.1 - a.1))
            .count()
            % 2
            == 1
    };
    let tau = std::f64::consts::TAU;
    let angle = |d: [f64; 3]| dot(d, e[1]).atan2(dot(d, e[0])).rem_euclid(tau);
    let mut spans = Vec::new();
    for arc in arcs.split('#').filter(|a| !a.is_empty()) {
        let a: Vec<&str> = arc.split(';').collect();
        let (out, back) = (angle(v3(a[0])), angle(v3(a[1])));
        let width = match a[2] {
            "Some(FullTurn)" => tau,
            "Some(AtStart)" => 0.0,
            _ => {
                let w = (back - out).rem_euclid(tau);
                if status == "corners" && w < 1e-12 { tau } else { w }
            }
        };
        if status == "ok" {
            *t.widths.entry(width.to_degrees().round() as i64).or_default() += 1;
            t.between += usize::from(a[3] == "true");
        }
        spans.push((out, width));
    }
    if status == "ok" {
        t.by_arcs += 1;
    } else {
        t.by_corners += 1;
    }
    for i in 0..720 {
        let th = (f64::from(i) + 0.37) * 0.5_f64.to_radians();
        let read = spans.iter().any(|&(out, w)| (th - out).rem_euclid(tau) < w);
        if read != holds(th) {
            t.wrong.push(format!(
                "{what}: {face} ({passes} passes, {status}) at {:.1} deg: read {read}, holds {} spans {:?}",
                th.to_degrees(),
                holds(th),
                spans.iter().map(|s| (s.0.to_degrees().round(), s.1.to_degrees().round())).collect::<Vec<_>>()
            ));
            break;
        }
    }
}

#[test]
fn the_arcs_are_what_the_face_holds() {
    std::panic::set_hook(Box::new(|_| {}));
    let path = std::env::temp_dir().join(format!("pinch-dump-{}", std::process::id()));
    // SAFETY: one test in this binary, one thread.
    unsafe { std::env::set_var("PINCH_DUMP", &path) };
    let n: usize = std::env::var("HUNT_N").ok().and_then(|s| s.parse().ok()).unwrap_or(150);
    let late = vec![
        px(&rect((4.0, 6.0), (3.0, 4.0)), (4.0, 5.0)),
        px(&[(3.0, 2.0), (5.0, 2.0), (5.0, 3.0)], (4.0, 5.0)),
        px(&[(5.0, 3.0), (5.5, 2.0), (6.0, 2.5)], (4.0, 5.0)),
        px(&[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], (3.0, 4.0)),
    ];
    let block = |y: (f64, f64), z: (f64, f64)| px(&rect(y, z), (3.0, 4.0));
    let kinds: Vec<(&str, Vec<Prism<f64>>, [f64; 3])> = vec![
        ("least", touching(0, (0.0, 0.0), 4.0, 6.0, 3.0), [4.0, 5.0, 3.0]),
        ("tall", touching(0, (0.0, 0.0), 4.0, 7.0, 2.0), [4.0, 5.0, 3.0]),
        ("three-late", late, [4.0, 5.0, 3.0]),
        (
            "wide-arc",
            vec![
                block((1.0, 7.0), (0.0, 6.0)),
                px(&[(4.0, 3.0), (6.0, 4.0), (5.0, 5.0)], (4.0, 5.0)),
                px(&[(4.0, 3.0), (3.0, 5.0), (2.0, 4.0)], (4.0, 5.0)),
            ],
            [4.0, 4.0, 3.0],
        ),
        (
            "half-turn",
            vec![
                block((1.0, 7.0), (0.0, 6.0)),
                px(&[(4.0, 3.0), (6.0, 3.0), (6.0, 4.0)], (4.0, 5.0)),
                px(&[(4.0, 3.0), (2.0, 4.0), (2.0, 3.0)], (4.0, 5.0)),
            ],
            [4.0, 4.0, 3.0],
        ),
        (
            "hole-on-outer",
            vec![block((1.0, 7.0), (0.0, 5.0)), px(&[(3.0, 3.0), (5.0, 3.0), (4.0, 5.0)], (4.0, 5.0))],
            [4.0, 4.0, 5.0],
        ),
    ];
    let mut t = Tally::default();
    let mut ops = 0;
    for (name, a, at) in &kinds {
        let Some(sa) = solid::<f64>(a) else {
            println!("{name}: does not build");
            continue;
        };
        let mut draw = Draw(17);
        let mut bs: Vec<Vec<Prism<f64>>> = Vec::new();
        for _ in 0..n {
            // hunt.rs's generator, restated
            bs.push(hunt_b(&mut draw, *at));
        }
        if *at == [4.0, 5.0, 3.0] {
            bs.push(touching(0, (0.0, 0.0), 4.0, 7.0, 2.0));
            bs.push(touching(0, (0.0, 0.0), 4.0, 6.0, 3.0));
            bs.push(vec![
                px(&rect((4.0, 7.0), (3.0, 4.0)), (3.0, 4.0)),
                px(&[(2.0, 2.0), (5.0, 2.0), (5.0, 3.0)], (3.0, 4.0)),
                px(&[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], (4.0, 5.0)),
            ]);
        }
        let before = (t.by_arcs, t.wrong.len());
        for (i, b) in bs.iter().enumerate() {
            let Some(sb) = solid::<f64>(b) else { continue };
            for k in [0usize, 1, 2, 5] {
                let _ = std::fs::remove_file(&path);
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| operate(k, &sa, &sb).is_ok()));
                ops += 1;
                let Ok(dump) = std::fs::read_to_string(&path) else { continue };
                for line in dump.lines() {
                    // The Boolean's operand A is the first that it was handed.
                    let first = line.split('|').nth(1) == Some("A");
                    let body = if first != OPS[k].1 { &sa } else { &sb };
                    check(line, body, &format!("{name} #{i} {}", OPS[k].0), &mut t);
                }
            }
        }
        println!("{name}: {} faces by arcs, {} wrong", t.by_arcs - before.0, t.wrong.len() - before.1);
    }
    println!(
        "operations {ops}; faces read by arcs {}, by corners {}, unread {:?}; arcs between two vertices {}; passes {:?}",
        t.by_arcs, t.by_corners, t.unread, t.between, t.passes
    );
    println!("arc widths (degrees: count) {:?}", t.widths);
    println!("wrong: {}", t.wrong.len());
    for w in t.wrong.iter().take(25) {
        println!("  {w}");
    }
}

fn hunt_b(draw: &mut Draw, at: [f64; 3]) -> Vec<Prism<f64>> {
    let about = |axis: usize| match axis {
        0 => ((at[1], at[2]), at[0]),
        1 => ((at[2], at[0]), at[1]),
        _ => ((at[0], at[1]), at[2]),
    };
    let axis = draw.of(&[0, 0, 0, 1, 2]);
    let ((pu, pv), pw) = about(axis);
    let lo = [-2.0, -1.0, 0.0];
    let hi = [0.0, 1.0, 2.0];
    let w = loop {
        let w = (pw + draw.of(&lo), pw + draw.of(&hi));
        if w.0 < w.1 {
            break w;
        }
    };
    let off = [-2.0, -1.0, 0.0, 1.0, 2.0];
    match draw.next() % 3 {
        0 => loop {
            let u = (pu + draw.of(&lo), pu + draw.of(&hi));
            let v = (pv + draw.of(&lo), pv + draw.of(&hi));
            if u.0 < u.1 && v.0 < v.1 {
                break vec![pax(axis, &rect(u, v), w)];
            }
        },
        kind => loop {
            let mut pt = |d: &mut Draw| (pu + d.of(&off), pv + d.of(&off));
            let p0 = if kind == 1 { (pu, pv) } else { pt(draw) };
            let (p1, p2) = (pt(draw), pt(draw));
            let cross = (p1.0 - p0.0) * (p2.1 - p0.1) - (p1.1 - p0.1) * (p2.0 - p0.0);
            if cross > 0.0 {
                break vec![pax(axis, &[p0, p1, p2], w)];
            }
            if cross < 0.0 {
                break vec![pax(axis, &[p0, p2, p1], w)];
            }
        },
    }
}
