//! Review probe of PR 10873: prisms in contact, dumped to compare two builds.
#![allow(clippy::all, clippy::pedantic, clippy::disallowed_methods)]
use editor_core::analysis::{BoxAxis, ParamBox};
use editor_core::drive::SymbolicDials;
use editor_core::test_support::{against, evaluate, len};
use editor_core::*;
use geom_core::{Decide, Interval, Sym, Tol};
use std::collections::BTreeMap;
use std::io::Write as _;
use std::sync::Arc;
use test_utils::fuzz::Rng;

type P2 = (f64, f64);
type Doc = ProfileDoc;

fn insert(doc: Doc, node: AuthoredNode) -> (Doc, RecipeNodeId) {
    let a = doc.apply(&DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, Tol::witness()).unwrap();
    (a.doc, a.record.minted.unwrap())
}

/// One loop, corner `moved.0` (a mask) sliding `x·moved.1` along the edge direction.
struct Prism { pts: Vec<P2>, moved: Vec<(usize, P2)>, z: f64, h: f64 }

fn moving(by: f64, at: f64) -> Formula {
    let v = Formula::named(VarName::from_static("corner"), Dimension::Length);
    if by == 0.0 { return len(at); }
    Formula::add(Formula::mul(Formula::scalar(by).unwrap(), v).unwrap(), len(at)).unwrap()
}

fn prism(doc: Doc, on: Option<RecipeNodeId>, p: &Prism) -> (Doc, RecipeNodeId) {
    let pts: Vec<[Formula; 2]> = p.pts.iter().enumerate().map(|(i, &(x, y))| {
        let d = p.moved.iter().find(|m| m.0 == i).map_or((0., 0.), |m| m.1);
        [moving(d.0, x), moving(d.1, y)]
    }).collect();
    let prof = ProfileProgram { loops: vec![LoopProgram::polygon_expr(pts)], ids: Vec::new(), on: None };
    let (doc, pr) = insert(doc, Node::Profile(prof));
    let (doc, e) = insert(doc, Node::Extrude { profile: pr.into(), distance: len(p.h) });
    match on {
        None => (doc, e),
        Some(t) => against(doc, t, e, &Frame::translation([0., 0., p.z]), Tol::witness()),
    }
}

fn sub(a: P2, b: P2) -> P2 { (a.0 - b.0, a.1 - b.1) }
fn along(a: P2, d: P2, t: f64) -> P2 { (a.0 + d.0 * t, a.1 + d.1 * t) }
fn area(p: &[P2]) -> f64 { (0..p.len()).map(|i| { let (a, b) = (p[i], p[(i + 1) % p.len()]); a.0 * b.1 - a.1 * b.0 }).sum::<f64>() * 0.5 }

/// A triangle or quad on the edge `a b` of a CCW polygon, on its outside
/// (`side` −1) or its inside, over a stretch of the edge.
fn beside(rng: &mut Rng, a: P2, b: P2, side: f64) -> Vec<P2> {
    let d = sub(b, a);
    let l = d.0.hypot(d.1);
    let u = (d.0 / l, d.1 / l);
    let n = (-u.1 * side, u.0 * side);
    let mut t = |k: usize| match k { 0 => 0.0, 1 => 0.25, 2 => rng.range(-0.3, 0.45), _ => rng.range(0.1, 0.4) };
    let (t0, t1) = { let i = 0; let _ = i; (t(0), t(1)) };
    let _ = (t0, t1);
    let pick = |rng: &mut Rng, lo: bool| { let v = match rng.below(4) { 0 => 0.0, 1 => 0.25, 2 => rng.range(-0.3, 0.45), _ => rng.range(0.1, 0.4) }; if lo { v } else { 1.0 - v } };
    let (t0, t1) = (pick(rng, true), pick(rng, false));
    let off = |rng: &mut Rng| match if axis() { 7 } else { rng.below(8) } { 0 => rng.range(-9e-10, 9e-10), 1 => rng.range(-3e-8, 3e-8), _ => 0.0 };
    let o = off(rng);
    let o1 = if rng.below(6) == 0 { off(rng) } else { o };
    let p = along(along(a, d, t0), n, o);
    let q = along(along(a, d, t1), n, o1);
    let deep = rng.range(0.2, 0.9) * l;
    // Leans: square, acute and obtuse.
    let lean = |rng: &mut Rng| match if axis() && rng.below(4) != 0 { 0 } else { rng.below(4) } { 0 | 1 => 0.0, 2 => rng.range(-0.8, 0.8), _ => rng.range(0.8, 3.0) } * deep;
    let mut out = if rng.below(if axis() { 8 } else { 3 }) == 0 {
        vec![p, q, along(along(p, u, rng.range(-0.5, 1.2) * l), n, deep)]
    } else {
        let (l0, l1) = (lean(rng), lean(rng));
        let mut r = along(along(q, u, l1), n, deep);
        let mut s = along(along(p, u, l0), n, deep);
        if (r.0 - s.0) * u.0 + (r.1 - s.1) * u.1 < 0.05 { std::mem::swap(&mut r, &mut s); }
        vec![p, q, r, s]
    };
    if area(&out) < 0.0 { out.reverse(); }
    out
}

fn first(rng: &mut Rng) -> Vec<P2> {
    if axis() && rng.below(4) != 0 { return vec![(0., 0.), (2., 0.), (2., 1.), (0., 1.)]; }
    match rng.below(3) {
        0 => vec![(0., 0.), (2., 0.), (2., 1.), (0., 1.)],
        1 => vec![(0., 0.), (2., 0.), (rng.range(-0.5, 2.5), 1.)],
        _ => vec![(0., 0.), (2., 0.), (rng.range(1.2, 3.0), 1.), (rng.range(-1.0, 0.8), 1.)],
    }
}

fn axis() -> bool { std::env::var_os("AXIS").is_some() }

fn hash(h: &mut u64, x: u64) { *h = (*h ^ x).wrapping_mul(0x100000001b3).rotate_left(17); }

/// The outcome's word, and a digest of the body: points and counts.
fn said<T: Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, id: RecipeNodeId, bits: impl Fn(T) -> u64) -> (String, String) {
    match ev.usable(id) {
        Err(_) => (format!("REFUSED {}", ev.node_error(id).map_or(String::new(), |e| format!("{:?}", e.kind).chars().take(90).collect::<String>().replace(['\n', '\t'], " "))), String::new()),
        Ok(v) => {
            let mut h = 0u64; let mut k = 0;
            let w = match &v.payload {
                ValuePayload::Boolean(BooleanValue::Body { body, .. }) => {
                    let b = body.body();
                    for (_, p) in b.vertex_points() { k += 1; for c in [p.x, p.y, p.z] { hash(&mut h, bits(c)); } }
                    format!("body v{k} e{} f{} {h:x}", b.edges().count(), b.faces().count())
                }
                _ => "empty".into(),
            };
            let mut r = 0u64;
            for d in v.verdicts.iter() { for c in format!("{:?}{:?}{:?}", d.predicate, d.sign, d.role).bytes() { hash(&mut r, c.into()); } }
            (w, format!("rec {} {r:x} open {}", v.verdicts.len(), v.escalations.len()))
        }
    }
}

fn rec<T: Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, id: RecipeNodeId) -> Option<(Vec<String>, usize)> {
    ev.usable(id).ok().map(|v| (v.verdicts.iter().map(|d| format!("{:?}{:?}{:?}", d.predicate, d.sign, d.role)).collect(), v.escalations.len()))
}

fn main() {
    let arg: Vec<String> = std::env::args().collect();
    let (boxed, seed, n) = (arg[1] == "box", arg[2].parse::<u64>().unwrap(), arg[3].parse::<usize>().unwrap());
    let mut out = std::io::BufWriter::new(std::fs::File::create(&arg[4]).unwrap());
    std::panic::set_hook(Box::new(|i| if std::env::var_os("WHERE").is_some() { eprintln!("{:?}", i.location()) }));
    let tol = Tol::witness();
    let mut seeds = Rng::from_seed(seed);
    let start = std::time::Instant::now();
    let secs: f64 = arg[5].parse().unwrap();
    for i in 0..n {
        if start.elapsed().as_secs_f64() > secs { break; }
        let s = seeds.next_u64();
        let line = std::panic::catch_unwind(|| {
            let rng = &mut Rng::from_seed(s);
            let mut base = first(rng);
            if area(&base) < 0.0 { base.reverse(); }
            let m = base.len();
            let e = rng.below(m);
            let kind = rng.below(3); // 0 outside, 1 inside, 2 T of three
            let side = if kind == 1 { 1.0 } else { -1.0 };
            let q = beside(rng, base[e], base[(e + 1) % m], side);
            let (z, h) = match rng.below(4) { 0 | 1 => (0.0, 1.0), 2 => (0.0, 0.5), _ => (0.25, rng.range(0.3, 1.0)) };
            let mut ps = vec![Prism { pts: base.clone(), moved: vec![], z: 0.0, h: 1.0 }, Prism { pts: q.clone(), moved: vec![], z, h }];
            if kind == 2 {
                // On an edge of the second, or beside it on the same edge.
                let on = if rng.below(2) == 0 { let k = rng.below(q.len()); (q[k], q[(k + 1) % q.len()]) } else { (base[e], base[(e + 1) % m]) };
                ps.push(Prism { pts: beside(rng, on.0, on.1, -1.0), moved: vec![], z: 0.0, h: 1.0 });
            }
            let mut half = 0.0;
            if boxed {
                // A corner of one of the blocks slides along one of its own edges.
                let k = rng.below(2);
                let pts = &ps[k].pts;
                let c = rng.below(pts.len());
                let o = if rng.below(2) == 0 { (c + 1) % pts.len() } else { (c + pts.len() - 1) % pts.len() };
                let d = sub(pts[o], pts[c]);
                let l = d.0.hypot(d.1);
                ps[k].moved = vec![(c, (d.0 / l, d.1 / l))];
                half = [1e-3, 1e-4, 1e-5, 1e-6][rng.below(4)];
            } else {
                let turn = if rng.below(2) == 0 { 0.0 } else { rng.range(-3.0, 3.0) };
                let far = if rng.below(3) == 0 { rng.range(-500.0, 500.0) } else { 0.0 };
                let (sn, cs) = f64::sin_cos(turn);
                for p in &mut ps { for q in &mut p.pts { *q = (q.0 * cs - q.1 * sn + far, q.0 * sn + q.1 * cs - far * 0.6); } }
            }
            if std::env::var_os("GRID").is_some() {
                // Two rectangles sharing a stretch of a side, ends lined up or not.
                let sq = [(0., 0.), (2., 0.), (2., 1.), (0., 1.)];
                let e = rng.below(4);
                let (p, q) = (sq[e], sq[(e + 1) % 4]);
                let d = sub(q, p);
                let l = d.0.hypot(d.1);
                let u = (d.0 / l, d.1 / l);
                let side = if rng.below(3) == 0 { 1.0 } else { -1.0 };
                let n = (-u.1 * side, u.0 * side);
                let t0 = [0.0, 0.0, 0.25, -0.25][rng.below(4)] * l;
                let t1 = [1.0, 1.0, 0.75, 1.25][rng.below(4)] * l;
                let deep = [0.5, 1.0, 0.375][rng.below(3)];
                let (r0, r1) = (along(p, u, t0), along(p, u, t1));
                let mut b = vec![r0, r1, along(r1, n, deep), along(r0, n, deep)];
                let near = std::env::var_os("NEAR").is_some();
                let mut lift = 0.0;
                if near {
                    // Off by a part of the zero, or leaning sides from the shared ends, or both.
                    let kind = rng.below(4);
                    let d = [3e-10, -3e-10, 7e-10, -7e-10][rng.below(4)];
                    match kind {
                        0 => for q in &mut b { *q = along(*q, n, d); },
                        1 => for q in &mut b { *q = along(*q, u, d); },
                        2 => lift = d.abs(),
                        _ => {}
                    }
                    if kind == 3 || rng.below(3) == 0 {
                        b[2] = along(b[2], u, [0.3, -0.3, 0.75][rng.below(3)] * deep);
                        b[3] = along(b[3], u, [0.3, -0.3, -0.75][rng.below(3)] * deep);
                    }
                }
                if area(&b) < 0.0 { b.reverse(); }
                let k = rng.below(4);
                b.rotate_left(k);
                let h = [1.0, 1.0, 0.5][rng.below(3)];
                ps = vec![Prism { pts: sq.to_vec(), moved: vec![], z: 0.0, h: 1.0 }, Prism { pts: b, moved: vec![], z: lift, h }];
                let k = rng.below(2);
                let c = rng.below(4);
                let o = if rng.below(2) == 0 { (c + 1) % 4 } else { (c + 3) % 4 };
                let d = sub(ps[k].pts[o], ps[k].pts[c]);
                let l = d.0.hypot(d.1);
                let way = (d.0 / l, d.1 / l);
                ps[k].moved = vec![(c, way)];
                // Or the whole side, both its corners the same way.
                if rng.below(3) == 0 { ps[k].moved.push((if o == (c + 1) % 4 { (c + 3) % 4 } else { (c + 1) % 4 }, way)); }
                half = [1e-3, 1e-4, 1e-5][rng.below(3)];
            }
            let doc = Doc::empty_derived("review-10873", tol);
            let doc = doc.apply(&DocEdit::DeclareVar { name: VarName::from_static("corner"), def: VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: 0.0, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: None }) }, tol).unwrap().doc;
            let (mut doc, a) = prism(doc, None, &ps[0]);
            let mut ids = vec![a];
            for p in &ps[1..] { let (d, b) = prism(doc, Some(a), p); doc = d; ids.push(b); }
            let op = rng.below(4);
            let (doc, id) = match op {
                0 => { let (f, t) = (ids[0], ids[1..].iter().map(|&i| i.into()).collect::<Vec<_>>()); insert(doc, Node::Subtract { from: f.into(), tool: Bodies::spelled(t) }) }
                1 if ids.len() == 2 => insert(doc, Node::Intersect { members: Bodies::spelled(ids.iter().map(|&i| i.into()).collect()) }),
                _ => insert(doc, Node::Union { members: Bodies::spelled(ids.iter().map(|&i| i.into()).collect()) }),
            };
            let cancel = CancelToken::new();
            let plain: Evaluation<f64> = evaluate(&doc, None, &cancel, &EvalOptions::default(), tol);
            let (w, r) = said(&plain, id, |x| x.to_bits());
            let mut line = format!("{i} k{kind} op{op}\t{w}\t{r}");
            if boxed {
                let var = doc.var_named("corner").unwrap();
                let opts = EvalOptions { param_box: Some(Arc::new(ParamBox::from_axes(BTreeMap::from([(var, BoxAxis::Varying { lo: -half, hi: half })])))), ..EvalOptions::default() };
                let dials = SymbolicDials::default();
                let (over, _) = geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || evaluate::<Sym<Interval>>(&doc, None, &cancel, &opts, tol));
                let v = match (rec(&plain, id), rec(&over, id)) {
                    (None, None) => "both refused".to_string(),
                    (None, Some(_)) => "f64 refused, box builds".into(),
                    (Some(_), None) => "box refused".into(),
                    (Some((a, _)), Some((b, open))) => if open > 0 { "undecided".into() } else if a == b { "CERTIFIES".into() } else {
                        // Parted with nothing open, by the nominal.
                        let at = a.iter().zip(&b).position(|(x, y)| x != y);
                        format!("PARTS {:?}", at.map(|k| (&a[k], &b[k])))
                    },
                };
                line += &format!("\t{half:e} {v}");
            } else { line += "\t-"; }
            let shape: Vec<_> = ps.iter().map(|p| (&p.pts, &p.moved, p.z, p.h)).collect();
            format!("{line}\t{shape:?}")
        }).unwrap_or_else(|e| format!("{i} -\tPANIC {}\t\t-\t", e.downcast_ref::<String>().cloned().unwrap_or_default().chars().take(200).collect::<String>().replace(['\n', '\t'], " ")));
        writeln!(out, "{line}").unwrap();
    }
}
