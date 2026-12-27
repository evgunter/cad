//! Claims 3 and 7: drawn documents about a point where a face touches itself,
//! all six operations, each built volume held to an oracle that uses nothing
//! of the kernel. `HUNT_OUT` names a file that every document's line goes to,
//! for main against head.
#![allow(clippy::all)]

mod common;
use common::*;
use std::collections::BTreeMap;
use std::io::Write;

/// The documents of `a`: their prisms and the point (x, y, z) where a face
/// touches itself.
fn a_kinds() -> Vec<(&'static str, Vec<Prism<f64>>, [f64; 3])> {
    let block = |y: (f64, f64), z: (f64, f64)| px(&rect(y, z), (3.0, 4.0));
    let mut three = touching(0, (0.0, 0.0), 4.0, 6.0, 3.0);
    three.push(px(&[(5.0, 3.0), (6.0, 1.0), (7.0, 2.0)], (4.0, 5.0)));
    let late = |tips: &[[(f64, f64); 3]]| {
        let mut v = vec![px(&rect((4.0, 6.0), (3.0, 4.0)), (4.0, 5.0))];
        v.extend(tips.iter().map(|t| px(t, (4.0, 5.0))));
        v.push(px(&[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], (3.0, 4.0)));
        v
    };
    let only = std::env::var("HUNT_ONLY").ok();
    let all = vec![
        (
            "three-late",
            late(&[[(3.0, 2.0), (5.0, 2.0), (5.0, 3.0)], [(5.0, 3.0), (5.5, 2.0), (6.0, 2.5)]]),
            [4.0, 5.0, 3.0],
        ),
        (
            "three-late-b",
            late(&[[(4.0, 2.0), (4.5, 2.0), (5.0, 3.0)], [(5.0, 3.0), (5.0, 2.0), (5.5, 2.0)]]),
            [4.0, 5.0, 3.0],
        ),
        ("least", touching(0, (0.0, 0.0), 4.0, 6.0, 3.0), [4.0, 5.0, 3.0]),
        ("tall", touching(0, (0.0, 0.0), 4.0, 7.0, 2.0), [4.0, 5.0, 3.0]),
        ("three", three, [4.0, 5.0, 3.0]),
        (
            "hole-on-outer",
            vec![
                block((1.0, 7.0), (0.0, 5.0)),
                px(&[(3.0, 3.0), (5.0, 3.0), (4.0, 5.0)], (4.0, 5.0)),
            ],
            [4.0, 4.0, 5.0],
        ),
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
            "opposite",
            vec![
                block((1.0, 7.0), (0.0, 6.0)),
                px(&[(4.0, 3.0), (5.0, 5.0), (3.0, 5.0)], (4.0, 5.0)),
                px(&[(4.0, 3.0), (3.0, 1.0), (5.0, 1.0)], (4.0, 5.0)),
            ],
            [4.0, 4.0, 3.0],
        ),
    ];
    all.into_iter()
        .filter(|k| only.as_ref().is_none_or(|o| o.split(',').any(|n| n == k.0)))
        .collect()
}

/// The point's profile coordinates and height about `axis`.
fn about(axis: usize, p: [f64; 3]) -> ((f64, f64), f64) {
    match axis {
        0 => ((p[1], p[2]), p[0]),
        1 => ((p[2], p[0]), p[1]),
        _ => ((p[0], p[1]), p[2]),
    }
}

fn drawn_b(draw: &mut Draw, at: [f64; 3]) -> Vec<Prism<f64>> {
    let axis = draw.of(&[0, 0, 0, 1, 2]);
    let ((pu, pv), pw) = about(axis, at);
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

/// Second solids that touch themselves at the least document's point too.
fn touching_bs() -> Vec<(&'static str, Vec<Prism<f64>>)> {
    let mirrored = |top: f64, foot: f64| {
        vec![
            px(&rect((4.0, top), (3.0, 4.0)), (3.0, 4.0)),
            px(&[(foot, 2.0), (5.0, 2.0), (5.0, 3.0)], (3.0, 4.0)),
            px(&[(1.0, 0.0), (6.0, 0.0), (6.0, 4.0)], (4.0, 5.0)),
        ]
    };
    vec![
        ("same", touching(0, (0.0, 0.0), 4.0, 6.0, 3.0)),
        ("same-tall", touching(0, (0.0, 0.0), 4.0, 7.0, 2.0)),
        ("mirrored", mirrored(6.0, 3.0)),
        ("mirrored-tall", mirrored(7.0, 2.0)),
        ("along-z", touching(2, (-1.0, 2.0), 3.0, 6.0, 3.0)),
        ("along-z-tall", touching(2, (-1.0, 2.0), 3.0, 7.0, 2.0)),
        ("along-y", touching(1, (-2.0, 1.0), 5.0, 6.0, 3.0)),
        ("along-y-tall", touching(1, (-2.0, 1.0), 5.0, 7.0, 2.0)),
    ]
}

struct Tally {
    by: BTreeMap<(String, usize, String), usize>,
    wrong: Vec<String>,
    out: Option<std::fs::File>,
}

fn run_doc(t: &mut Tally, name: &str, tag: &str, a: &[Prism<f64>], b: &[Prism<f64>]) {
    let (Some(sa), Some(sb)) = (solid::<f64>(a), solid::<f64>(b)) else {
        *t.by.entry((name.into(), 9, "operand-refuses".into())).or_default() += 1;
        return;
    };
    let exact = exact(a, b);
    let sampled = exact.is_none().then(|| sampled(a, b, 400_000));
    let mut line = format!("{name} {tag}");
    for k in 0..6 {
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| said(operate(k, &sa, &sb))))
            .unwrap_or(Said::Panics);
        let (v, named) = match got {
            Said::Builds(v) => (Some(v), true),
            Said::Unnamed(v) => (Some(v), false),
            _ => (None, true),
        };
        let mut what = match got {
            Said::Builds(_) => "builds".to_string(),
            Said::Unnamed(_) => "builds-unnamed".to_string(),
            Said::Refuses(kind) => format!("{kind:?}"),
            Said::Panics => "PANIC".to_string(),
        };
        if let Some(v) = v {
            let bad = match (&exact, &sampled) {
                (Some(e), _) => (v - e[k]).abs() > 1e-9,
                (_, Some(s)) => (v - s[k].0).abs() > 5.0 * s[k].1 + 1e-4,
                _ => unreachable!(),
            };
            if bad {
                let want = exact.map_or_else(|| sampled.unwrap()[k].0, |e| e[k]);
                what = "WRONG".into();
                t.wrong.push(format!("{name} {tag} {}: {v} want {want} b={b:?}", OPS[k].0));
            }
            let _ = named;
        }
        if what == "PANIC" || what == "ClassificationInvariant" || what == "builds-unnamed" {
            t.wrong.push(format!("{name} {tag} {}: {what} b={b:?}", OPS[k].0));
        }
        line.push_str(&format!(" {}={}", OPS[k].0, match got {
            Said::Builds(v) | Said::Unnamed(v) => format!("{what}:{v:.12}"),
            _ => what.clone(),
        }));
        *t.by.entry((name.into(), k, what)).or_default() += 1;
    }
    if let Some(f) = &mut t.out {
        writeln!(f, "{line}").unwrap();
    }
}

#[test]
fn drawn_documents() {
    std::panic::set_hook(Box::new(|_| {}));
    let n: usize = std::env::var("HUNT_N").ok().and_then(|s| s.parse().ok()).unwrap_or(150);
    let mut t = Tally {
        by: BTreeMap::new(),
        wrong: Vec::new(),
        out: std::env::var("HUNT_OUT").ok().map(|p| std::fs::File::create(p).unwrap()),
    };
    let kinds = a_kinds();
    for (name, a, at) in &kinds {
        let mut draw = Draw(17);
        for i in 0..n {
            let b = drawn_b(&mut draw, *at);
            run_doc(&mut t, name, &format!("#{i}"), a, &b);
        }
    }
    for (name, a, _) in kinds.iter().filter(|k| k.2 == [4.0, 5.0, 3.0]) {
        for (tag, b) in touching_bs() {
            run_doc(&mut t, name, tag, a, &b);
        }
    }
    let mut last = String::new();
    for ((name, k, what), n) in &t.by {
        if *name != last {
            println!("== {name}");
            last = name.clone();
        }
        println!("   {:>4} {:<28} {n}", OPS.get(*k).map_or("-", |o| o.0), what);
    }
    println!("flagged: {}", t.wrong.len());
    for w in &t.wrong {
        println!("  {w}");
    }
}
