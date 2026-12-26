//! Review probes of PR 11327: scenes read from a file, each blended whole and
//! piece by piece, `fillet(p ⊔ q)` beside `fillet(p) ⊔ q`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]
mod blocks;
mod corpus;
mod fixture;

use crate::fixture::{insert, len};
use editor_core::{
    Bodies, BodyRead, Evaluation, LoopProgram, Node, Operand, ProfileDoc, RecipeNodeId,
    StableName, names::EntityKey, names::Entry,
};
use geom_core::{Interval, Tol};
use topo::Cell;

type P2 = (f64, f64);
#[derive(Clone, Debug)]
enum Shape {
    Ring(Vec<P2>),
    Disc(f64, f64, f64),
}
#[derive(Clone, Debug)]
struct Prism {
    shape: Shape,
    z: P2,
}
/// Edges to blend: a segment by its ends, or a rim by z and radius about z.
#[derive(Clone, Debug)]
enum Pick {
    Seg([f64; 3], [f64; 3]),
    Rim(f64, f64),
}
/// `p` is a union of prisms; each of `q` a prism; `more` picks on `q[i]`.
#[derive(Clone, Debug)]
struct Scene {
    name: String,
    p: Vec<Prism>,
    q: Vec<Prism>,
    picks: Vec<Pick>,
    r: f64,
}

fn nums(s: &str) -> Vec<f64> {
    s.split_whitespace().map(|t| t.parse().unwrap_or_else(|_| panic!("num {t}"))).collect()
}
/// `R x y x y ..; z0 z1`, `B x0 x1 y0 y1; z0 z1`, `D cx cy r; z0 z1`.
fn prism(s: &str) -> Prism {
    let s = s.trim();
    let (a, z) = s[1..].split_once(';').expect("a z span");
    let (a, z) = (nums(a), nums(z));
    let shape = match &s[..1] {
        "R" => Shape::Ring(a.chunks(2).map(|c| (c[0], c[1])).collect()),
        "B" => Shape::Ring(vec![(a[0], a[2]), (a[1], a[2]), (a[1], a[3]), (a[0], a[3])]),
        "D" => Shape::Disc(a[0], a[1], a[2]),
        o => panic!("shape {o}"),
    };
    Prism { shape, z: (z[0], z[1]) }
}
/// `name | p & p | q & q | S x y z x y z & C z r | r`
fn scene(line: &str) -> Scene {
    let f: Vec<&str> = line.split('|').collect();
    let list = |s: &str| s.split('&').filter(|t| !t.trim().is_empty()).map(prism).collect();
    let picks = f[3].split('&').map(|t| {
        let n = nums(&t.trim()[1..]);
        match &t.trim()[..1] {
            "S" => Pick::Seg([n[0], n[1], n[2]], [n[3], n[4], n[5]]),
            _ => Pick::Rim(n[0], n[1]),
        }
    });
    Scene { name: f[0].trim().into(), p: list(f[1]), q: list(f[2]), picks: picks.collect(), r: nums(f[4])[0] }
}

fn extruded(doc: ProfileDoc, p: &Prism) -> (ProfileDoc, RecipeNodeId) {
    let profile = match &p.shape {
        Shape::Ring(r) => fixture::desc(vec![r.clone()]),
        Shape::Disc(x, y, r) => editor_core::ProfileProgram {
            loops: vec![LoopProgram::circle_split(*x, *y, *r, 2, 0.0).unwrap()],
            ids: Vec::new(),
            on: None,
        },
    };
    let (doc, profile) = insert(doc, Node::Profile(profile));
    insert(doc, Node::Extrude { profile: profile.into(), distance: len(p.z.1 - p.z.0), slide: editor_core::straight() })
}

fn refusal<T: geom_core::Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, id: RecipeNodeId) -> Option<String> {
    fixture::own_failure(ev, id).map(|e| format!("{:?}", e.kind))
}
fn framed<T: geom_core::Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, id: RecipeNodeId) -> &editor_core::Framed<T> {
    ev.value(id).and_then(|v| v.payload.output_body(0).ok()).unwrap_or_else(|| panic!("no body: {:?}", refusal(ev, id)))
}
fn picked(doc: &ProfileDoc, node: RecipeNodeId, picks: &[Pick]) -> Vec<StableName> {
    let ev = blocks::run(doc);
    let body = fixture::in_space(framed(&ev, node));
    let point = |v| { let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap(); [p.x, p.y, p.z] };
    let near = |a: [f64; 3], b: [f64; 3]| (0..3).all(|i| (a[i] - b[i]).abs() < 1e-9);
    let mut out = Vec::new();
    for pick in picks {
        let mut hits: Vec<(usize, StableName)> = Vec::new();
        let solids: Vec<_> = body.solids().map(|(s, _)| s).collect();
        for (name, entry) in fixture::table(&ev, node).iter() {
            let Entry::Unique(r) = entry else { continue };
            let EntityKey::Edge(e) = r.key else { continue };
            let (u, w) = body.edge_vertices(e).unwrap();
            let (s, t) = (point(u), point(w));
            let hit = match *pick {
                Pick::Seg(a, b) => (near(s, a) && near(t, b)) || (near(s, b) && near(t, a)),
                Pick::Rim(z, r) => [s, t].iter().all(|p| (p[2] - z).abs() < 1e-9 && (p[0].hypot(p[1]) - r).abs() < 1e-9),
            };
            let of = topo::census_cell_solid(&body, Cell::Edge(e));
            if hit { hits.push((solids.iter().position(|s| Some(*s) == of).unwrap(), name.clone())); }
        }
        let least = hits.iter().map(|(s, _)| *s).min().unwrap_or_else(|| panic!("no edge for {pick:?}"));
        out.extend(hits.into_iter().filter(|(s, _)| *s == least).map(|(_, n)| n));
    }
    out.sort();
    out.dedup();
    out
}
fn blended(doc: ProfileDoc, of: RecipeNodeId, edges: Vec<StableName>, r: f64, round: bool) -> (ProfileDoc, RecipeNodeId) {
    let selection = Operand::select(of, edges);
    let node = if round { Node::Fillet { radius: len(r), selection } } else { Node::Chamfer { distance: len(r), selection } };
    insert(doc, node)
}

/// What a node's body holds: solids, shells, each record's cells by where
/// they are, and what its own door told: overlaps and undecided pairs.
#[derive(Clone, Debug, PartialEq)]
struct Seen {
    solids: usize,
    shells: usize,
    records: Vec<String>,
    overlaps: usize,
    undecided: usize,
    other: Vec<String>,
}
/// Cells spelled by their vertices, rounded.
fn seen<T>(doc: &ProfileDoc, ev: &Evaluation<T>, id: RecipeNodeId, mid: impl Fn(&T) -> f64) -> Result<Seen, String>
where
    T: topo::CertifiedPolicy + editor_core::checks::at_rest::LocalizeLane + geom_core::CertifiedBounds,
{
    if let Some(why) = refusal(ev, id) {
        return Err(why.chars().take(230).collect());
    }
    if ev.value(id).is_none() { return Err("UPSTREAM".into()); }
    let held = framed(ev, id).holding();
    let taken = held.finished(Tol::witness()).map_err(|e| format!("UNFINISHED {e:?}").chars().take(230).collect::<String>())?;
    let body = framed(ev, id).body();
    let at = |v| {
        let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let q = |x: f64| { let x = (x * 1e5).round() / 1e5; if x == 0.0 { 0.0 } else { x } };
        format!("{},{},{}", q(mid(&p.x)), q(mid(&p.y)), q(mid(&p.z)))
    };
    let spell = |c: Cell| match c {
        Cell::Vertex(v) => format!("V[{}]", at(v)),
        Cell::Edge(e) => { let (a, b) = body.edge_vertices(e).unwrap(); let mut s = [at(a), at(b)]; s.sort(); format!("E[{}]", s.join(" ")) }
        Cell::Face(f) => {
            let mut s: Vec<String> = Vec::new();
            for (_, l, _) in body.face(f).unwrap().loops() {
                if let topo::LoopBoundary::Cycle { first } = l.boundary {
                    s.extend(body.loop_cycle(first).unwrap().into_iter().map(|h| at(body.get_half_edge(h).unwrap().start)));
                }
            }
            s.sort(); s.dedup();
            format!("F[{}]", s.join(" "))
        }
    };
    let mut records: Vec<String> = topo::FinishedBody::records(&*taken).rows().iter()
        .map(|r| { let mut s = r.record.cells().map(spell); s.sort(); s.join(" ~ ") }).collect();
    records.sort();
    let own = editor_core::FindingSubject::Census { read: doc.output(id, 0).unwrap() };
    let checks = fixture::at_rest(doc, ev).map_err(|e| format!("CHECKS {e}"))?;
    let (mut overlaps, mut undecided, mut other) = (0, 0, Vec::new());
    for c in checks.iter().filter(|c| c.subject == own) {
        match &c.evidence {
            editor_core::CheckEvidence::Interference { .. } => overlaps += 1,
            editor_core::CheckEvidence::AtRest { evidence: editor_core::AtRestEvidence::AddedUndecided { .. } } => undecided += 1,
            editor_core::CheckEvidence::AtRest { evidence } => other.push(format!("{evidence:?}").chars().take(200).collect()),
            _ => {}
        }
    }
    Ok(Seen { solids: body.solids().count(), shells: body.solids().map(|(_, s)| s.shells.len()).sum(), records, overlaps, undecided, other })
}
fn volume(ev: &Evaluation<f64>, id: RecipeNodeId) -> Option<f64> {
    if refusal(ev, id).is_some() || ev.value(id).is_none() { return None; }
    let f = framed(ev, id).holding().finished(Tol::witness()).ok()?;
    Some(topo::test_support::pinned_volume("v", &f, Tol::witness()).volume)
}

struct Verdict { whole: [Result<Seen, String>; 2], apart: [Result<Seen, String>; 2], before: usize, asm: Result<Seen, String>, vols: [Option<f64>; 2] }

fn judge(s: &Scene, round: bool) -> Verdict {
    let doc = ProfileDoc::empty_derived("review", Tol::witness());
    let (mut doc, mut members, mut first) = (doc, Vec::new(), None);
    for p in &s.p {
        let (d, b) = extruded(doc, p);
        let (d, b) = match first {
            None => { assert_eq!(p.z.0, 0.0); let read = fixture::body_read(&d, b.into()); insert(d, fixture::stood(BodyRead::plain(read))) }
            Some(on) => fixture::slid(d, on, b, [0.0, 0.0, p.z.0]),
        };
        first.get_or_insert(b);
        members.push(b);
        doc = d;
    }
    let first = first.unwrap();
    let p = if members.len() == 1 { first } else {
        let list = members.iter().map(|m| (*m).into()).collect();
        let (d, u) = insert(doc, Node::Union { members: Bodies::spelled(list) });
        doc = d; u
    };
    let ev = blocks::run(&doc);
    for m in members.iter().chain([&p]) {
        assert!(ev.value(*m).is_some(), "{m:?} of p: {:?} / {:?}", refusal(&ev, *m), ev.usable(*m).map(|_| ()).map_err(|r| format!("{r:?}").chars().take(300).collect::<String>()));
    }
    let mut qs = Vec::new();
    for q in &s.q {
        let (d, b) = extruded(doc, q);
        let (d, b) = fixture::slid(d, first, b, [0.0, 0.0, q.z.0]);
        qs.push(b);
        doc = d;
    }
    let all = |p: RecipeNodeId| { let mut m = vec![p.into()]; m.extend(qs.iter().map(|q| (*q).into())); Node::Assemble { members: Bodies::spelled(m) } };
    let (doc, asm) = insert(doc, all(p));
    let (doc, whole) = { let e = picked(&doc, asm, &s.picks); blended(doc, asm, e, s.r, round) };
    let (doc, own) = { let e = picked(&doc, p, &s.picks); blended(doc, p, e, s.r, round) };
    let (doc, apart) = insert(doc, all(own));
    let ev = blocks::run(&doc);
    let ivl = std::env::var("REVIEW_F64").is_err();
    let iv = if ivl { corpus::eval::<Interval>(&doc) } else { corpus::eval::<Interval>(&ProfileDoc::empty_derived("none", Tol::witness())) };
    let (f, g) = (|x: &f64| *x, |x: &Interval| { use geom_core::test_support::RawEnds as _; f64::midpoint(x.lo(), x.hi()) });
    Verdict {
        whole: [seen(&doc, &ev, whole, f), if ivl { seen(&doc, &iv, whole, g) } else { Err("off".into()) }],
        apart: [seen(&doc, &ev, apart, f), if ivl { seen(&doc, &iv, apart, g) } else { Err("off".into()) }],
        before: seen(&doc, &ev, asm, f).map_or(99, |s| s.overlaps),
        asm: seen(&doc, &ev, asm, f),
        vols: [volume(&ev, whole), volume(&ev, apart)],
    }
}

fn report(s: &Scene, round: bool, loud: bool) -> bool {
    let v = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| judge(s, round))) {
        Ok(v) => v,
        Err(e) => {
            let why = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).to_string())).unwrap_or_default();
            println!("PANIC {} round={round}: {}", s.name, why.chars().take(300).collect::<String>());
            return false;
        }
    };
    let mut bad = Vec::new();
    for (i, at) in ["f64", "Ivl"].iter().enumerate() {
        match (&v.whole[i], &v.apart[i]) {
            (Ok(w), Ok(a)) => {
                if w.records != a.records { bad.push(format!("{at} RECORDS\n      whole {:#?}\n      apart {:#?}", w.records, a.records)); }
                if (w.solids, w.shells) != (a.solids, a.shells) { bad.push(format!("{at} SOLIDS {w:?} {a:?}")); }
                // apart's findings hold the operand's own overlaps too.
                if w.overlaps + v.before != a.overlaps || w.undecided != a.undecided {
                    bad.push(format!("{at} TOLD whole {}/{} apart {}/{} (⊔ before {})", w.overlaps, w.undecided, a.overlaps, a.undecided, v.before));
                }
                if w.other.len() != a.other.len() { bad.push(format!("{at} unread pairs: whole {} apart {}", w.other.len(), a.other.len())); }
            }
            (Err(w), Ok(_)) => bad.push(format!("{at} REFUSED {w}")),
            (_, Err(a)) if a == "off" => {}
            (w, Err(a)) => bad.push(format!("{at} ORACLE REFUSED {a}; whole ok={}", w.is_ok())),
        }
    }
    if let [Some(a), Some(b)] = v.vols { if (a - b).abs() > 1e-6 { bad.push(format!("VOLUME {a} {b}")); } }
    let ok = bad.is_empty();
    println!("{} {} round={round}", if ok { "same" } else { "DIFF" }, s.name);
    if loud { println!("   asm {:#?}\n   whole {:#?}\n   apart {:#?}", v.asm, v.whole[0], v.apart[0]); }
    for b in &bad { println!("   {b}"); }
    ok
}

/// Every scene of the file `REVIEW_SCENES`, or the pinned ones.
#[test]
fn scenes() {
    std::panic::set_hook(Box::new(|_| {}));
    let text = std::env::var("REVIEW_SCENES").ok().map(|p| std::fs::read_to_string(p).unwrap()).unwrap_or_default();
    let part: (usize, usize) = std::env::var("REVIEW_PART").ok().map(|s| { let (a, b) = s.split_once('/').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }).unwrap_or((0, 1));
    let loud = std::env::var("REVIEW_LOUD").is_ok();
    let chamfer = std::env::var("REVIEW_CHAMFER").is_ok();
    let lines = text.lines().filter(|l| !l.trim().is_empty() && !l.starts_with('#'));
    for line in lines.enumerate().filter(|(i, _)| i % part.1 == part.0).map(|(_, l)| l) {
        let s = scene(line);
        for round in [true, false] { if !round || !chamfer { report(&s, round, loud); } }
    }
}

/// `name | p | q | op`, `op` a tool prism to cut by (`X..`), to unite (`U..`)
/// or meet with (`I..`), a plane to split by (`P ox oy oz nx ny nz`) or a
/// shell's thickness (`H t`): what the op makes of `p ⊔ q`, printed whole, for
/// two checkouts' outputs to be compared.
#[test]
fn ops() {
    std::panic::set_hook(Box::new(|_| {}));
    let text = std::env::var("REVIEW_SCENES").ok().map(|p| std::fs::read_to_string(p).unwrap()).unwrap_or_default();
    let part: (usize, usize) = std::env::var("REVIEW_PART").ok().map(|s| { let (a, b) = s.split_once('/').unwrap(); (a.parse().unwrap(), b.parse().unwrap()) }).unwrap_or((0, 1));
    for line in text.lines().enumerate().filter(|(i, _)| i % part.1 == part.0).map(|(_, l)| l) {
        let out = std::panic::catch_unwind(|| one_op(line));
        match out {
            Ok(v) => println!("OP {line}\n{v}"),
            Err(e) => println!("OP {line}\nPANIC {}", e.downcast_ref::<String>().cloned().unwrap_or_default().chars().take(200).collect::<String>()),
        }
    }
}
fn one_op(line: &str) -> String {
    let f: Vec<&str> = line.split('|').collect();
    let doc = ProfileDoc::empty_derived("review-ops", Tol::witness());
    let p = prism(f[1]);
    let (doc, b) = extruded(doc, &p);
    let read = fixture::body_read(&doc, b.into());
    let (mut doc, p) = insert(doc, fixture::stood(BodyRead::plain(read)));
    let mut members = vec![p.into()];
    for q in f[2].split('&').map(prism) {
        let (d, b) = extruded(doc, &q);
        let (d, b) = fixture::slid(d, p, b, [0.0, 0.0, q.z.0]);
        members.push(b.into());
        doc = d;
    }
    let (doc, asm) = insert(doc, Node::Assemble { members: Bodies::spelled(members) });
    let op = f[3].trim();
    let (doc, id, ports) = match &op[..1] {
        "X" | "U" | "I" => {
            let t = prism(&op[1..]);
            let (d, b) = extruded(doc, &t);
            let (d, b) = fixture::slid(d, p, b, [0.0, 0.0, t.z.0]);
            let both = || Bodies::spelled(vec![BodyRead::plain(asm), b.into()]);
            let node = match &op[..1] {
                "X" => Node::Subtract { from: BodyRead::plain(asm), tool: Bodies::spelled(vec![b.into()]) },
                "U" => Node::Union { members: both() },
                _ => Node::Intersect { members: both() },
            };
            let (d, id) = insert(d, node);
            (d, id, 1)
        }
        "P" => {
            let n = nums(&op[1..]);
            let tool = fixture::plane_on(&doc, asm, [n[0], n[1], n[2]], [n[3], n[4], n[5]]);
            let (d, id) = insert(doc, Node::Split { target: asm.into(), tool });
            (d, id, 2)
        }
        _ => {
            let (d, id) = insert(doc, Node::Shell { thickness: len(nums(&op[1..])[0]), open: Operand::select(asm, Vec::new()) });
            (d, id, 1)
        }
    };
    let ev = blocks::run(&doc);
    if let Some(why) = refusal(&ev, id) { return format!("REFUSED {}", why.chars().take(400).collect::<String>()); }
    let mut out = String::new();
    for port in 0..ports {
        let Some(b) = ev.value(id).and_then(|v| v.payload.output_body(port).ok()) else { out += "none\n"; continue };
        let taken = b.holding().finished(Tol::witness());
        let rows = taken.as_ref().map(|t| topo::FinishedBody::records(&**t).rows().iter().map(|r| format!("{:?}", r)).collect::<Vec<_>>());
        out += &format!("solids {} faces {} records {:#?}\n", b.body().solids().count(), b.body().faces().count(), rows.map_err(|e| format!("{e:?}")));
    }
    out
}
