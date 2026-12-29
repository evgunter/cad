//! Probe: which lofts certify over a box. `loft-drives <case> <half>`; no case lists them.
#![allow(warnings, clippy::all)]
#[path = "../../../crates/editor-core/tests/fixture/mod.rs"]
mod fixture;
mod corpus {
    use editor_core::{BooleanValue, Evaluation, RecipeNodeId, ValuePayload};
    use topo::Body;
    pub fn body_of<T: geom_core::Decide + topo::AtRestPolicy>(ev: &Evaluation<T>, id: RecipeNodeId) -> Body<T> {
        match &ev.value(id).unwrap().payload {
            ValuePayload::Body(b) => crate::fixture::in_space(b),
            ValuePayload::Boolean(BooleanValue::Body { body, .. }) => crate::fixture::in_space(body),
            _ => panic!(),
        }
    }
}
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::*;
use editor_core::{ProgramStep as P, ProgramTarget as G};
use fixture::{Recorder, len};
use geom_core::Tol;

/// A coordinate: a base and how many times the variable is added (-1, 0, 1).
type C = (f64, i8);
/// A vertex, and the bulge of the edge that arrives at it.
type V = (C, C, f64);
const fn p(x: f64, y: f64) -> V { ((x, 0), (y, 0), 0.0) }

fn var(dim: Dimension) -> Formula { Formula::named(VarName::from_static("s"), dim) }
fn at((b, k): C) -> Formula {
    let s = var(Dimension::Length);
    match k {
        0 => len(b),
        1 => if b == 0.0 { s } else { Formula::add(len(b), s).unwrap() },
        _ => Formula::sub(len(b), s).unwrap(),
    }
}
fn chain(vs: &[V]) -> LoopProgram<Formula> {
    let mut out = vec![P::Start([at(vs[0].0), at(vs[0].1)])];
    let step = |to: G<Formula>, b: f64| if b == 0.0 { P::LineTo(to) } else {
        P::ArcTo(ProgramArcData::Bulge { target: to, b: fixture::scl(b) })
    };
    for v in &vs[1..] { out.push(step(G::Point([at(v.0), at(v.1)]), v.2)); }
    out.push(step(G::Start, vs[0].2));
    LoopProgram::Chain(out)
}
#[derive(Clone)]
enum Sec { Poly(Vec<Vec<V>>), Circle(C), Split(C, u32), PolyHole(Vec<V>, C) }
impl Sec {
    fn loops(&self) -> Vec<LoopProgram<Formula>> {
        match self {
            Sec::Poly(ls) => ls.iter().map(|l| chain(l)).collect(),
            Sec::Circle(r) => vec![LoopProgram::Circle { centre: [len(0.0), len(0.0)], radius: at(*r) }],
            Sec::Split(r, n) => vec![LoopProgram::CircleSplit { centre: [len(0.0), len(0.0)], radius: at(*r), n: *n, phase: fixture::ang(0.0) }],
            Sec::PolyHole(l, r) => vec![chain(l), LoopProgram::Circle { centre: [len(0.5), len(0.5)], radius: at(*r) }],
        }
    }
}
fn quad(w: C) -> Sec { Sec::Poly(vec![vec![p(0., 0.), (w, (0., 0), 0.), (w, (1., 0), 0.), p(0., 1.)]]) }
/// The unit square with its far corner at `(c, c)`.
fn out(c: C) -> Sec { Sec::Poly(vec![vec![p(0., 0.), p(1., 0.), (c, c, 0.), p(0., 1.)]]) }
fn cen(h: C) -> Sec { let n = (-h.0, -h.1); Sec::Poly(vec![vec![(n, n, 0.), (h, n, 0.), (h, h, 0.), (n, h, 0.)]]) }

struct Case { name: &'static str, secs: Vec<(Sec, C)>, spin: Option<(f64, bool)>, deg: usize, then: Then }
#[derive(Clone, Copy, PartialEq)]
enum Then { No, Turned, SpunBy, SlidBy, CutZ, CutX, CutSlant, Union, Subtract, Flush, Copies, Shell }

fn cases() -> Vec<Case> {
    let mut v = Vec::new();
    let mut c = |name, secs: Vec<(Sec, C)>, spin, deg, then| v.push(Case { name, secs, spin, deg, then });
    let z = |k: f64| (k, 0i8);
    // Two sections, straight across.
    c("prism, width moves", vec![(quad((2., 1)), z(0.)), (quad((2., 1)), z(1.))], None, 1, Then::No);
    c("top width moves", vec![(quad((2., 0)), z(0.)), (quad((2., 1)), z(1.))], None, 1, Then::No);
    c("top width moves off a taper", vec![(quad((2., 0)), z(0.)), (quad((1.6, 1)), z(1.))], None, 1, Then::No);
    c("top corner moves, square at the nominal", vec![(out((1., 0)), z(0.)), (out((1., 1)), z(1.))], None, 1, Then::No);
    c("top corner moves, drawn out", vec![(out((1., 0)), z(0.)), (out((1.3, 1)), z(1.))], None, 1, Then::No);
    c("frustum, top size moves", vec![(cen((1., 0)), z(0.)), (cen((0.6, 1)), z(1.))], None, 1, Then::No);
    c("height moves, prism", vec![(cen((1., 0)), z(0.)), (cen((1., 0)), (1., 1))], None, 1, Then::No);
    c("height moves, frustum", vec![(cen((1., 0)), z(0.)), (cen((0.6, 0)), (1., 1))], None, 1, Then::No);
    c("spun 20 degrees, size moves", vec![(cen((1., 1)), z(0.)), (cen((1., 1)), z(1.))], Some((0.35, false)), 1, Then::No);
    c("spin moves about 20 degrees", vec![(cen((1., 0)), z(0.)), (cen((1., 0)), z(1.))], Some((0.35, true)), 1, Then::No);
    c("spin moves about none", vec![(cen((1., 0)), z(0.)), (cen((1., 0)), z(1.))], Some((0., true)), 1, Then::No);
    // Three and more.
    c("three, smooth, last corner drawn out", vec![(out((1., 0)), z(0.)), (out((1., 0)), z(1.)), (out((1.3, 1)), z(2.))], None, 2, Then::No);
    c("three, smooth, middle corner moves, square", vec![(out((1., 0)), z(0.)), (out((1., 1)), z(1.)), (out((1., 0)), z(2.))], None, 2, Then::No);
    c("three, smooth, middle corner drawn out", vec![(out((1., 0)), z(0.)), (out((1.3, 1)), z(1.)), (out((1., 0)), z(2.))], None, 2, Then::No);
    c("three, smooth, middle width moves", vec![(cen((1., 0)), z(0.)), (cen((1.3, 1)), z(1.)), (cen((1., 0)), z(2.))], None, 2, Then::No);
    c("three, slabs, middle width moves", vec![(cen((1., 0)), z(0.)), (cen((1.3, 1)), z(1.)), (cen((1., 0)), z(2.))], None, 1, Then::No);
    c("three, slabs, middle corner drawn out", vec![(out((1., 0)), z(0.)), (out((1.3, 1)), z(1.)), (out((1., 0)), z(2.))], None, 1, Then::No);
    c("three, smooth, middle height moves", vec![(cen((1., 0)), z(0.)), (cen((1.3, 0)), (1., 1)), (cen((1., 0)), z(2.))], None, 2, Then::No);
    c("four, cubic, one corner drawn out", vec![(out((1., 0)), z(0.)), (out((1.2, 1)), z(1.)), (out((1.1, 0)), z(2.)), (out((1., 0)), z(3.))], None, 3, Then::No);
    c("five, cubic, one width moves", vec![(cen((1., 0)), z(0.)), (cen((1.2, 1)), z(1.)), (cen((1.1, 0)), z(2.)), (cen((1.3, 0)), z(3.)), (cen((1., 0)), z(4.))], None, 3, Then::No);
    // Outlines.
    let tri = |x: C| Sec::Poly(vec![vec![p(0., 0.), p(1., 0.), (x, (1., 0), 0.)]]);
    c("triangle, top apex moves", vec![(tri((0.3, 0)), z(0.)), (tri((0.5, 1)), z(1.))], None, 1, Then::No);
    let ell = |x: C| Sec::Poly(vec![vec![p(0., 0.), p(2., 0.), p(2., 1.), (x, (1., 0), 0.), (x, (2., 0), 0.), p(0., 2.)]]);
    c("L, inner wall moves in both", vec![(ell((1., 1)), z(0.)), (ell((1., 1)), z(1.))], None, 1, Then::No);
    c("L, inner wall moves at the top", vec![(ell((1., 0)), z(0.)), (ell((1.2, 1)), z(1.))], None, 1, Then::No);
    let holed = |h: C| Sec::Poly(vec![vec![p(0., 0.), p(3., 0.), p(3., 3.), p(0., 3.)], vec![p(1., 1.), (h, (1., 0), 0.), (h, (2., 0), 0.), p(1., 2.)]]);
    c("square hole, moves in both", vec![(holed((2., 1)), z(0.)), (holed((2., 1)), z(1.))], None, 1, Then::No);
    c("square hole, moves at the top", vec![(holed((2., 0)), z(0.)), (holed((1.8, 1)), z(1.))], None, 1, Then::No);
    c("circle, radius moves in both", vec![(Sec::Circle((1., 1)), z(0.)), (Sec::Circle((1., 1)), z(1.))], None, 1, Then::No);
    c("circle, top radius moves", vec![(Sec::Circle((1., 0)), z(0.)), (Sec::Circle((0.7, 1)), z(1.))], None, 1, Then::No);
    c("circle in four, radius moves in both", vec![(Sec::Split((1., 1), 4), z(0.)), (Sec::Split((1., 1), 4), z(1.))], None, 1, Then::No);
    c("circle, only the height moves", vec![(Sec::Circle((1., 0)), z(0.)), (Sec::Circle((0.7, 0)), (1., 1))], None, 1, Then::No);
    c("round hole, radius moves", vec![(Sec::PolyHole(vec![p(0., 0.), p(1., 0.), p(1., 1.), p(0., 1.)], (0.2, 1)), z(0.)), (Sec::PolyHole(vec![p(0., 0.), p(1., 0.), p(1., 1.), p(0., 1.)], (0.2, 1)), z(1.))], None, 1, Then::No);
    let dee = |w: C| Sec::Poly(vec![vec![p(0., 0.), (w, (0., 0), 0.), (w, (1., 0), 0.4), p(0., 1.)]]);
    c("one arc side, width moves", vec![(dee((1., 1)), z(0.)), (dee((1., 1)), z(1.))], None, 1, Then::No);
    c("one arc side, only the height moves", vec![(dee((1., 0)), z(0.)), (dee((1., 0)), (1., 1))], None, 1, Then::No);
    // What is done with one: the frustum (flat walls) and the drawn-out corner (curved).
    let fr = || vec![(cen((1., 0)), z(0.)), (cen((0.6, 1)), z(1.))];
    let co = || vec![(out((1., 0)), z(0.)), (out((1.3, 1)), z(1.))];
    let still = || vec![(out((1., 0)), z(0.)), (out((1.3, 0)), z(1.))];
    for (t, a, b) in [
        (Then::Turned, "frustum, placed on a turned frame", "curved, placed on a turned frame"),
        (Then::CutZ, "frustum, cut level", "curved, cut level"),
        (Then::CutX, "frustum, cut upright", "curved, cut upright"),
        (Then::CutSlant, "frustum, cut on a slant", "curved, cut on a slant"),
        (Then::Union, "frustum, united with a block through its side", "curved, united with a block through its side"),
        (Then::Subtract, "frustum, a block cut out of its side", "curved, a block cut out of its side"),
        (Then::Flush, "frustum, united with a block under it", "curved, united with a block under it"),
        (Then::Copies, "frustum, two copies apart", "curved, two copies apart"),
        (Then::Shell, "frustum, shelled", "curved, shelled"),
    ] {
        c(a, fr(), None, 1, t);
        c(b, co(), None, 1, t);
    }
    c("still curved loft, its turn moves", still(), None, 1, Then::SpunBy);
    c("still curved loft, its place moves", still(), None, 1, Then::SlidBy);
    v
}

fn build(c: &Case, half: f64) -> (ProfileDoc, RecipeNodeId) {
    let mut r = Recorder::new();
    let angle = c.spin.is_some_and(|s| s.1) || c.then == Then::SpunBy;
    let dim = if angle { Dimension::Angle } else { Dimension::Length };
    r.push(DocEdit::DeclareVar {
        name: VarName::from_static("s"),
        def: VarDecl::Free(FreeVar::Continuous {
            dim, value: 0.0, display_unit: UnitSym::canonical_for(dim),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    });
    let ids: Vec<_> = c.secs.iter().map(|(s, _)| r.insert(Node::Profile(ProfileProgram { loops: s.loops().into_iter().map(Into::into).collect(), ids: Vec::new(), on: None }))).collect();
    let last = c.secs.len() - 1;
    let then = (1..c.secs.len()).map(|k| {
        let mut station = vec![StationMove::Slide { along: Axis3::Z, by: at(c.secs[k].1) }];
        if let (Some((a, moves)), true) = (c.spin, k == last) {
            let by = if !moves { fixture::ang(a) } else if a == 0.0 { var(Dimension::Angle) } else { Formula::add(fixture::ang(a), var(Dimension::Angle)).unwrap() };
            station.push(StationMove::Spin { about: Axis3::Z, by });
        }
        LoftSection { id: None, profile: ids[k].into(), station }
    }).collect();
    let loft = r.insert(Node::Loft { first: ids[0].into(), then, matching: editor_core::LoftMatch::InOrder, v_degree: Formula::count(c.deg.try_into().unwrap()), first_id: None });
    let block = |r: &mut Recorder, lo: [f64; 3], size: [f64; 3]| {
        let q = r.insert(Node::Profile(ProfileProgram { loops: vec![LoopProgram::polygon([(0., 0.), (size[0], 0.), (size[0], size[1]), (0., size[1])]).unwrap().into()], ids: Vec::new(), on: None }));
        let b = r.insert(Node::Extrude { profile: q.into(), distance: len(size[2]), slide: editor_core::straight() });
        r.against(loft, b, &fixture::axes_at(lo, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]))
    };
    let split = |r: &mut Recorder, o: [f64; 3], n: [f64; 3]| {
        let tool = fixture::plane_on_frame(&r.doc, loft, o, n);
        r.insert(Node::Split { target: loft.into(), tool })
    };
    let id = match c.then {
        Then::No => loft,
        Then::Turned => r.in_world(loft, &fixture::axes_at([0.1, 0.2, 0.3], [0.6, 0.8, 0.0], [-0.8, 0.6, 0.0])),
        Then::SpunBy => r.in_world_by(loft, fixture::turned_to([0.1, 0.2, 0.3], &[(TargetAxis::Z, var(Dimension::Angle))])),
        Then::SlidBy => r.in_world_by(loft, { let mut v = fixture::turned_to([0.; 3], &[]); for (k, by) in &mut v { if *k == Coord::slide(TargetAxis::X) { *by = var(Dimension::Length); } } v }),
        Then::CutZ => split(&mut r, [0., 0., 0.4], [0., 0., 1.]),
        Then::CutX => split(&mut r, [0.3, 0., 0.], [1., 0., 0.]),
        Then::CutSlant => split(&mut r, [0.3, 0.2, 0.4], [0.48, 0.6, 0.64]),
        Then::Union => { let b = block(&mut r, [0.3, 0.2, 0.2], [2., 0.3, 0.4]); r.insert(Node::Union { members: Bodies::spelled(vec![loft.into(), b.into()]) }) }
        Then::Subtract => { let b = block(&mut r, [0.3, 0.2, 0.2], [2., 0.3, 0.4]); r.insert(Node::Subtract { from: loft.into(), tool: Bodies::spelled(vec![b.into()]) }) }
        Then::Flush => { let b = block(&mut r, [-2., -2., -1.], [5., 5., 1.]); r.insert(Node::Union { members: Bodies::spelled(vec![loft.into(), b.into()]) }) }
        Then::Copies => { r.in_world_by(loft, fixture::turned_to([0.; 3], &[])); r.in_world_by(loft, fixture::turned_to([5., 0., 0.], &[])) }
        Then::Shell => r.insert(Node::Shell { thickness: len(0.05), open: Operand::select(loft, vec![]) }),
    };
    (r.doc, id)
}

fn kind(doc: &ProfileDoc, id: RecipeNodeId) -> String {
    format!("{:?}", doc.node(id)).trim_start_matches("Some(").chars().take_while(|c| c.is_alphanumeric()).collect()
}
fn tell<T: geom_core::Decide + topo::AtRestPolicy + std::fmt::Debug>(tag: &str, doc: &ProfileDoc, ev: &Evaluation<T>) {
    for (id, stand) in ev.stands() {
        if let Some(e) = ev.node_error(id) {
            println!("  {tag} {} FAILS {}", kind(doc, id), cut(format!("{} | {:?}", e.kind, e.kind), 900));
            continue;
        }
        let Ok(stand) = stand else { continue };
        let log = stand.escalations();
        let mut by: Vec<(String, usize)> = Vec::new();
        let mut first = String::new();
        for x in log.iter() {
            let s = format!("{x:?}");
            let q = s.split("predicate: \"").nth(1).map_or(s.clone(), |r| r.split('"').next().unwrap().to_string());
            if first.is_empty() { first = cut(s, 420); }
            match by.iter_mut().find(|b| b.0 == q) { Some(b) => b.1 += 1, None => by.push((q, 1)) }
        }
        if std::env::var_os("ZBT").is_some() {
            let sites = geom_core::k_stats::ZSITES.lock().unwrap();
            let mut at: std::collections::BTreeMap<(String, String), (usize, usize, f64, f64)> = Default::default();
            for x in log.iter() {
                let q = format!("{:?}", x.source).split("predicate: \"").nth(1).map_or(String::new(), |r| r.split('"').next().unwrap().to_string());
                let bt = sites.get(&format!("{:?}", x.source)).cloned().unwrap_or_else(|| "UNSEEN".into());
                let mut path: Vec<String> = Vec::new();
                let lines: Vec<&str> = bt.lines().map(str::trim).collect();
                for (li, l) in lines.iter().enumerate() {
                    let Some((_, name)) = l.split_once(": ") else { continue };
                    let bare = name.trim_start_matches(['<', '&']);
                    if !["topo::", "geom_brep::", "sweep::", "editor_core::", "geom::"].iter().any(|k| bare.starts_with(k)) { continue; }
                    let (mut depth, mut out) = (0, String::new());
                    for c in name.chars() { match c { '<' => depth += 1, '>' => depth -= 1, _ if depth == 0 => out.push(c), _ => {} } }
                    let out = if out.is_empty() { bare.to_string() } else { out };
                    let parts: Vec<&str> = out.split("::").filter(|p| !p.is_empty() && !p.starts_with('{')).collect();
                    let line = lines.get(li + 1).filter(|n| n.starts_with("at ")).map_or(String::new(), |n| format!(":{}", n.split(':').nth(1).unwrap_or("")));
                    let short = format!("{}{line}", parts[parts.len().saturating_sub(2)..].join("::"));
                    if path.last() != Some(&short) { path.push(short); }
                    if path.len() >= std::env::var("ZDEEP").map_or(9, |d| d.parse().unwrap()) { break; }
                }
                let m = x.source.margin.bounds().map_or(f64::NAN, |b| b.0).abs();
                let e = at.entry((q, path.join(" < "))).or_insert((0, 0, f64::INFINITY, 0.0));
                e.0 += 1; if x.source.terminal_sliver { e.1 += 1; } e.2 = e.2.min(m); e.3 = e.3.max(m);
            }
            let mut rows: Vec<_> = at.into_iter().collect(); rows.sort_by_key(|r| std::cmp::Reverse(r.1.0));
            for ((q, path), (n, t, lo, hi)) in rows { println!("ZAT {} | {} | {q} | {n} ({t} terminal) | {lo:.3e}..{hi:.3e} | {path}", c_name(), kind(doc, id)); }
        }
        if !by.is_empty() { println!("  {tag} {} OPEN {by:?}\n      first {first}", kind(doc, id)); }
    }
}
fn cut(s: String, n: usize) -> String { s.chars().take(n).collect::<String>().replace('\n', " ") }

fn c_name() -> String { let a: Vec<String> = std::env::args().collect(); cases()[a[1].parse::<usize>().unwrap()].name.to_string() }
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let cs = cases();
    if a.len() < 3 { for (i, c) in cs.iter().enumerate() { println!("{i}\t{}", c.name); } return; }
    let c = &cs[a[1].parse::<usize>().unwrap()];
    let half: f64 = a[2].parse().unwrap();
    let (doc, id) = build(c, half);
    let ev = editor_core::test_support::evaluate::<f64>(&doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
    if a.len() > 3 {
        println!("== {} {half:e}", c.name);
        tell("f64", &doc, &ev);
        if std::env::var_os("ZF64").is_some() { println!("F64DONE {}", ev.node_error(id).map_or("ok".into(), |e| cut(format!("REFUSES {}", e.kind), 300))); return; }
        let v = doc.resolve_var(&VarName::from_static("s").into()).unwrap();
        for (tag, lo, hi) in [("at the nominal", -half / 16.0, half / 16.0), ("off it", half * 0.9, half)] {
            let axes = std::collections::BTreeMap::from([(v, editor_core::analysis::BoxAxis::Varying { lo, hi })]);
            let opts = EvalOptions { param_box: Some(std::sync::Arc::new(editor_core::analysis::ParamBox::from_axes(axes))), ..EvalOptions::default() };
            fixture::in_session(|| {
                let b: Evaluation<geom_core::Sym<geom_core::Interval>> = editor_core::test_support::evaluate(&doc, None, &CancelToken::new(), &opts, Tol::witness());
                tell(tag, &doc, &b);
            });
        }
        return;
    }
    if let Some(e) = ev.node_error(id) { println!("{}\t{half:e}\tF64-REFUSES\t{}", c.name, cut(format!("{} | {:?}", e.kind, e.kind), 700)); return; }
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let t = std::time::Instant::now();
    match drive(&doc, &analyzed, &DriveConfig { max_leaves: 16, ..DriveConfig::default() }, &editor_core::Stop::default(), Tol::witness()) {
        Ok(v) => {
            let mut why: Vec<String> = v.refused().iter().map(|l| cut(format!("{:?}", l.reason), 900)).collect();
            let n = why.len(); why.sort(); why.dedup();
            println!("{}\t{half:e}\t{:?} {:.1?}\t{n}: {}", c.name, v.receipt(), t.elapsed(), why.join(" ## "));
        }
        Err(e) => println!("{}\t{half:e}\tNO-DRIVE\t{}", c.name, cut(format!("{e:?}"), 600)),
    }
}
