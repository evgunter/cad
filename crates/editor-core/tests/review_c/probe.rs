//! Scenes from the file `SCENES`, one a line:
//! `name | verbs | piece ; piece | size pick , pick // size pick`
//! where `verbs` holds `c`, `r`, `i` (Interval too), `b` (the blend alone).
use super::*;

fn piece(t: &mut std::str::SplitWhitespace<'_>) -> Piece {
    let word = t.next().unwrap();
    let n = |t: &mut std::str::SplitWhitespace<'_>| t.next().unwrap().parse::<f64>().unwrap();
    match word {
        "slab" => {
            let v: Vec<f64> = (0..6).map(|_| n(t)).collect();
            slab((v[0], v[1]), (v[2], v[3]), (v[4], v[5]))
        }
        "ell" => ell(),
        "prism" => {
            let k = n(t) as usize;
            let ring = (0..k).map(|_| (n(t), n(t))).collect();
            Piece::Prism(ring, (n(t), n(t)))
        }
        "rod" => Piece::Rod((n(t), n(t)), n(t), (n(t), n(t))),
        "both" => Piece::Both(Box::new(piece(t)), Box::new(piece(t))),
        "less" => Piece::Less(Box::new(piece(t)), Box::new(piece(t))),
        w => panic!("no piece {w}"),
    }
}

fn picks(s: &str) -> Vec<(f64, Vec<Pick>)> {
    s.split("//")
        .map(|group| {
            let mut t = group.split_whitespace();
            let size = t.next().unwrap().parse().unwrap();
            let rest: Vec<&str> = t.collect();
            let of = rest.join(" ");
            let one = |p: &str| {
                let mut t = p.split_whitespace();
                let kind = t.next().unwrap();
                let v: Vec<f64> = t.map(|x| x.parse().unwrap()).collect();
                match kind {
                    "edge" => Pick::Edge([v[0], v[1], v[2]], [v[3], v[4], v[5]]),
                    "rim" => Pick::Rim((v[0], v[1]), v[2], v[3]),
                    k => panic!("no pick {k}"),
                }
            };
            (size, of.split(',').map(one).collect())
        })
        .collect()
}

type R = Result<Said, String>;

fn verdict(got: &R, want: &R) -> &'static str {
    match (got, want) {
        (Err(_), Err(_)) => "BOTH-REFUSE",
        (Err(_), Ok(_)) => "REFUSES",
        (Ok(_), Err(_)) => "ORACLE-REFUSES",
        (Ok(g), Ok(w)) if g == w => "SAME",
        (Ok(g), Ok(w)) => {
            let plain = |s: &Said| Said {
                added: 0,
                unread: 0,
                ..s.clone()
            };
            if (&g.solids, &g.volume) != (&w.solids, &w.volume) {
                "DIFF-BODY"
            } else if g.overlaps > w.overlaps {
                "FALSE-OVERLAP"
            } else if g.overlaps < w.overlaps {
                "MISSED-OVERLAP"
            } else if plain(g) != plain(w) {
                "DIFF-RECORDS"
            } else if g.added != w.added {
                "added"
            } else {
                "unread"
            }
        }
    }
}

fn scene(line: &str) -> String {
    use std::fmt::Write as _;
    let f: Vec<&str> = line.split('|').map(str::trim).collect();
    if f.len() == 3 {
        // `name | op tool | pieces`: a Boolean of the assembly, said alone.
        let doc = ProfileDoc::empty_derived("each-pieces-blend", Tol::witness());
        let (doc, datum) = block(doc, (-90.0, -89.0), (-90.0, -89.0), 1.0);
        let (mut doc, datum) = stand(doc, datum);
        let mut pieces = Vec::new();
        for p in f[2].split(';') {
            let (more, node) = made(doc, datum, &piece(&mut p.split_whitespace()));
            doc = more;
            pieces.push(node);
        }
        let mut t = f[1].split_whitespace();
        let op = t.next().unwrap().chars().next().unwrap();
        let (doc, tool) = made(doc, datum, &piece(&mut t));
        let (doc, asm) = Scene::assembled(doc, &pieces);
        let (doc, out) = boolean(doc, op, asm.into(), tool);
        return format!("{}: {:?}\n", f[0], at_f64(&doc, out));
    }
    let of: Vec<Piece> = f[2]
        .split(';')
        .map(|p| piece(&mut p.split_whitespace()))
        .collect();
    let groups = picks(f[3]);
    let mut out = String::new();
    for round in [false, true] {
        if !f[1].contains(if round { 'r' } else { 'c' }) {
            continue;
        }
        let doc = ProfileDoc::empty_derived("each-pieces-blend", Tol::witness());
        let (doc, datum) = block(doc, (-90.0, -89.0), (-90.0, -89.0), 1.0);
        let (mut doc, datum) = stand(doc, datum);
        let mut pieces = Vec::new();
        for p in &of {
            let (more, node) = made(doc, datum, p);
            doc = more;
            pieces.push(node);
        }
        let (mut whole, mut node) = Scene::assembled(doc.clone(), &pieces);
        if f[1].contains('a') {
            writeln!(out, "    as they stand {:?}", at_f64(&whole, node)).unwrap();
            let ev = crate::blocks::run(&whole);
            for check in fixture::at_rest(&whole, &ev).unwrap() {
                writeln!(out, "      {:?}", check.evidence).unwrap();
            }
        }
        for (size, edges) in &groups {
            let names = picked(&whole, node, edges);
            assert!(names.len() >= edges.len(), "{}: each pick names", f[0]);
            (whole, node) = blended(whole, node, names, *size, round);
        }
        for p in &mut pieces {
            for (size, edges) in &groups {
                let names = picked(&doc, *p, edges);
                if !names.is_empty() {
                    (doc, *p) = blended(doc, *p, names, *size, round);
                }
            }
        }
        if f[1].contains('x') {
            // What two of the pieces share, as a Boolean of the two reads it.
            for i in 0..pieces.len() {
                for j in 0..i {
                    let (both, meet) = boolean(doc.clone(), '∩', pieces[i].into(), pieces[j]);
                    let shared = at_f64(&both, meet).map(|s| (s.solids, s.volume));
                    writeln!(out, "    shared {i} {j}: {shared:?}").unwrap();
                }
            }
            let ev = crate::blocks::run(&doc);
            for &p in &pieces {
                let body = fixture::in_space(framed(&ev, p, 0));
                let at = body
                    .points()
                    .map(|(_, p)| format!("({:.4},{:.4},{:.4})", p.x, p.y, p.z));
                writeln!(out, "    corners {}", at.collect::<Vec<_>>().join(" ")).unwrap();
            }
        }
        let (apart, direct) = Scene::assembled(doc, &pieces);
        let t = std::time::Instant::now();
        if f[1].contains('e') {
            let ev = crate::blocks::run(&whole);
            for check in fixture::at_rest(&whole, &ev).unwrap() {
                writeln!(out, "      {:.260}", format!("{:?}", check.evidence)).unwrap();
            }
        }
        let got = at_f64(&whole, node);
        let took = t.elapsed().as_secs_f64();
        let want = if f[1].contains('b') {
            got.clone()
        } else {
            at_f64(&apart, direct)
        };
        let v = verdict(&got, &want);
        let verb = if round { "r" } else { "c" };
        writeln!(out, "{v} {} [{verb}] {took:.1}s", f[0]).unwrap();
        if v != "SAME" || f[1].contains('v') {
            writeln!(out, "    got  {got:?}\n    want {want:?}").unwrap();
        }
        if f[1].contains('i') {
            let boxed = at_interval(&whole, node);
            let same = got.map(|g| Said {
                volume: String::new(),
                ..g
            });
            let v = match (&boxed, &same) {
                (Err(_), Err(_)) => "I-both-refuse",
                (a, b) if a == b => "I-SAME",
                _ => "I-DIFF",
            };
            writeln!(out, "{v} {} [{verb}]", f[0]).unwrap();
            if v == "I-DIFF" {
                writeln!(out, "    box  {boxed:?}").unwrap();
            }
        }
    }
    out
}

#[test]
#[ignore = "a probe that reads SCENES"]
fn scenes() {
    let text = std::fs::read_to_string(std::env::var("SCENES").unwrap()).unwrap();
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .collect();
    let next = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..std::env::var("JOBS").map_or(3, |j| j.parse().unwrap()) {
            let work = || loop {
                let k = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(line) = lines.get(k) else { break };
                let said = std::panic::catch_unwind(|| scene(line));
                match said {
                    Ok(said) => print!("{said}"),
                    Err(e) => {
                        let why = e.downcast_ref::<String>().cloned().unwrap_or_default();
                        println!("PANIC {} {why}", line.split('|').next().unwrap());
                    }
                }
            };
            std::thread::Builder::new()
                .stack_size(64 << 20)
                .spawn_scoped(s, work)
                .unwrap();
        }
    });
}
