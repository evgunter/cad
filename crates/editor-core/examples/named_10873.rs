//! Review probe of PR 10873: named pairs of blocks, their leaf and their drive.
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


/// `moved` corners of block `k` slide by `x` along `way`.
type Case = (&'static str, u32, [P2; 4], f64, usize, &'static [usize], P2);

fn main() {
    let tol = Tol::witness();
    let still = vec![(0., 0.), (2., 0.), (2., 1.), (0., 1.)];
    let cases: &[Case] = &[
        ("union, flush, half height, far side slides", 0, [(0., 0.), (1.5, 0.), (1.5, 1.), (0., 1.)], 0.5, 1, &[1, 2], (-1., 0.)),
        ("union, flush, full height, far side slides", 0, [(0., 0.), (1.5, 0.), (1.5, 1.), (0., 1.)], 1.0, 1, &[1, 2], (-1., 0.)),
        ("union, inside a corner, one side slides", 0, [(1.625, 0.25), (2.0, 0.25), (2.0, 1.0), (1.625, 1.0)], 1.0, 1, &[0, 1], (0., 1.)),
        ("union, in the corner, side slides", 0, [(2.0, 1.0), (0.5, 1.0), (0.5, 0.5), (2.0, 0.5)], 1.0, 1, &[1, 2], (1., 0.)),
        ("common, flush floor, top side slides", 1, [(0., 0.), (2., 0.), (2., 0.375), (0., 0.375)], 0.5, 1, &[2, 3], (0., -1.)),
        ("common, straddling, one side slides", 1, [(0.5, 1.0), (0.5, 0.0), (2.5, 0.0), (2.5, 1.0)], 0.5, 1, &[2, 3], (-1., 0.)),
    ];
    for &(what, op, q, h, k, moved, way) in cases {
        for half in [1e-3, 1e-4, 1e-5, 1e-6] {
            let mut ps = [Prism { pts: still.clone(), moved: vec![], z: 0.0, h: 1.0 }, Prism { pts: q.to_vec(), moved: vec![], z: 0.0, h }];
            ps[k].moved = moved.iter().map(|&i| (i, way)).collect();
            let doc = Doc::empty_derived("review-10873", tol);
            let doc = doc.apply(&DocEdit::DeclareVar { name: VarName::from_static("corner"), def: VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: 0.0, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: Some(editor_core::Distribution::Uniform { lo: -half, hi: half }) }) }, tol).unwrap().doc;
            let (doc, a) = prism(doc, None, &ps[0]);
            let (doc, b) = prism(doc, Some(a), &ps[1]);
            let members = Bodies::spelled(vec![a.into(), b.into()]);
            let (doc, id) = insert(doc, if op == 0 { Node::Union { members } } else { Node::Intersect { members } });
            let cancel = CancelToken::new();
            let plain: Evaluation<f64> = evaluate(&doc, None, &cancel, &EvalOptions::default(), tol);
            let var = doc.var_named("corner").unwrap();
            let axes = ParamBox::from_axes(BTreeMap::from([(var, BoxAxis::Varying { lo: -half, hi: half })]));
            let opts = EvalOptions { param_box: Some(Arc::new(axes)), ..EvalOptions::default() };
            let dials = SymbolicDials::default();
            let (over, _) = geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || evaluate::<Sym<Interval>>(&doc, None, &cancel, &opts, tol));
            let leaf = match (rec(&plain, id), over.usable(id).ok()) {
                (Some((r, _)), Some(v)) => {
                    let mut open = BTreeMap::new();
                    for e in v.escalations.iter() { *open.entry(format!("{:?}", e.source.predicate)).or_insert(0) += 1; }
                    let same = r == rec(&over, id).unwrap().0;
                    if open.is_empty() && same { "CERTIFIES".to_string() } else { format!("record same {same}, open {open:?}") }
                }
                (p, o) => format!("builds: f64 {}, box {}", p.is_some(), o.is_some()),
            };
            let analyzed = editor_core::analysis::analyzed_box(&doc, &editor_core::analysis::AnalysisPolicy::default());
            let config = editor_core::drive::DriveConfig { max_leaves: 16, ..Default::default() };
            let drive = match editor_core::drive::drive(&doc, &analyzed, &config, &editor_core::Stop::default(), tol) {
                Ok(v) => format!("drive of 16: {} certified, {} refused", v.certified().len(), v.refused().len()),
                Err(e) => format!("drive refused {}", format!("{e:?}").chars().take(120).collect::<String>()),
            };
            println!("{what:44} {half:e}: {leaf} | {drive}");
        }
    }
}
