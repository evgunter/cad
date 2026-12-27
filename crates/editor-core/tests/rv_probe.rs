//! Review probes of the ring attempt over documents with round parts (never
//! merged). `RV_KIND`, `RV_SEED`, `RV_N`, `RV_HALF`.
#![allow(clippy::all, clippy::pedantic, dead_code, unused, missing_docs)]
mod blocks;
mod corpus;
mod fixture;
use std::time::Instant;

use corpus::{PlacePart, placed_in, revolved};
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DEFAULT_SYM_RETRY, DriveConfig, SymbolicDials, drive};
use editor_core::{
    Bodies, BodyRead, Coord, Dimension, Distribution, DocEdit, Formula, FreeVar, LoopEntry,
    LoopProgram, Node, Operand, Placed, ProfileDoc, ProfileProgram, ProgramArcData, ProgramStep,
    ProgramTarget, Stop, TargetAxis, UnitSym, VarDecl, VarName,
};
use fixture::{Recorder, ang, len, len2, prism_edges, scl};
use geom_core::{SymRetry, Tol};

struct R(u64);
impl R {
    fn u(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    fn n(&mut self, k: usize) -> usize {
        ((self.u() * k as f64) as usize).min(k - 1)
    }
    fn c(&mut self, lo: f64, hi: f64) -> f64 {
        lo + self.u() * (hi - lo)
    }
}
fn declare(r: &mut Recorder, name: &'static str, value: f64, half: f64) -> Formula {
    let name = VarName::from_static(name);
    r.push(DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -half, hi: half }),
        }),
    });
    Formula::named(name, Dimension::Length)
}
fn extrude(r: &mut Recorder, l: LoopProgram<Formula>, h: Formula) -> Operand {
    let profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![LoopEntry::Drawn(l)],
        ids: Vec::new(),
        on: None,
    }));
    r.insert(Node::Extrude {
        profile: profile.into(),
        distance: h,
        slide: editor_core::straight(),
    })
    .into()
}
fn rect(x: [Formula; 2], y: [f64; 2]) -> LoopProgram<Formula> {
    let p = |i: usize, j: usize| [x[i].clone(), len(y[j])];
    LoopProgram::polygon_expr(vec![p(0, 0), p(1, 0), p(1, 1), p(0, 1)])
}
fn at(slide: [Formula; 3], spin: [Formula; 3]) -> Placed {
    let axes = [TargetAxis::X, TargetAxis::Y, TargetAxis::Z];
    Placed {
        mates: Vec::new(),
        values: axes
            .into_iter()
            .zip(slide)
            .map(|(a, v)| (Coord::slide(a), v))
            .chain(axes.into_iter().zip(spin).map(|(a, v)| (Coord::Spin(Some(a)), v)))
            .collect(),
    }
}
fn none() -> Formula {
    Formula::zero(Dimension::Angle)
}
fn quarter() -> Formula {
    Formula::turn_over(4).unwrap()
}
fn op(r: &mut Recorder, which: usize, a: &Operand, b: Operand) -> editor_core::RecipeNodeId {
    let both = || Bodies::spelled(vec![BodyRead::plain(a.clone()), b.clone().into()]);
    match which {
        0 => r.insert(Node::Subtract { from: BodyRead::plain(a.clone()), tool: b.clone().into() }),
        1 => r.insert(Node::Intersect { members: both() }),
        _ => r.insert(Node::Union { members: both() }),
    }
}
/// The ball of the sine-and-cosine lane, sunk in the block's top.
fn sunk(which: usize, half: f64, typed: bool) -> ProfileDoc {
    let mut r = Recorder::new();
    let (h, rad, y) = if typed { (1.2134567891234, 0.4987654321, 0.9123456789) } else { (1.2, 0.5, 0.9) };
    let p = declare(&mut r, "p", h, half);
    let block = extrude(&mut r, rect([len(0.0), len(2.0)], [0.0, 2.0]), len(1.0));
    let ball = revolved(&mut r, vec![
        ProgramStep::Start(len2([0.0, -rad])),
        ProgramStep::ArcTo(ProgramArcData::Bulge { target: ProgramTarget::Point(len2([0.0, rad])), b: scl(1.0) }),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]).body();
    let ball = placed_in(&mut r, &block, ball, at([len(1.0), len(y), p], [quarter(), none(), none()]));
    let n = op(&mut r, which, &block, ball.into());
    r.place_part(n);
    r.doc
}
fn draw(kind: usize, g: &mut R, half: f64) -> (String, ProfileDoc) {
    let mut r = Recorder::new();
    let which = g.n(3);
    let block_h = g.c(0.8, 1.3);
    match kind {
        // A cylinder, a frustum or a cone, stood up in a block, its height,
        // place or the block's far side moving.
        1 => {
            let moves = g.n(3);
            let (w, cx, cy, z) = (g.c(1.8, 2.4), g.c(0.8, 1.1), g.c(0.8, 1.1), g.c(0.4, 0.9));
            let s = declare(&mut r, "s", 0.0, half);
            let plus = |k: usize, x: f64| if moves == k { Formula::add(len(x), s.clone()).unwrap() } else { len(x) };
            let block = extrude(&mut r, rect([len(0.0), plus(0, w)], [0.0, 2.0]), len(block_h));
            let (r0, r1, h) = (g.c(0.3, 0.6), [0.0, 1.0, 2.0][g.n(3)], g.c(0.7, 1.2));
            let top = if r1 == 0.0 { r0 } else if r1 == 1.0 { r0 * g.c(0.4, 0.8) } else { 0.0 };
            let mut steps = vec![
                ProgramStep::Start(len2([0.0, 0.0])),
                ProgramStep::LineTo(ProgramTarget::Point(len2([r0, 0.0]))),
            ];
            steps.push(ProgramStep::LineTo(ProgramTarget::Point(len2([top, h]))));
            if top > 0.0 {
                steps.push(ProgramStep::LineTo(ProgramTarget::Point(len2([0.0, h]))));
            }
            steps.push(ProgramStep::LineTo(ProgramTarget::Start));
            let tool = revolved(&mut r, steps).body();
            let spin = if g.n(2) == 0 { none() } else { ang(g.c(-0.6, 0.6)) };
            let tilt = if g.n(3) == 0 { ang(g.c(-0.3, 0.3)) } else { none() };
            let tool = placed_in(&mut r, &block, tool, at([plus(1, cx), len(cy), plus(2, z)], [quarter(), tilt, spin]));
            let n = op(&mut r, which, &block, tool.into());
            r.place_part(n);
            (format!("revolved op{which} moves{moves} top {top:.2}"), r.doc)
        }
        // A sketch with an arc by its bulge, extruded, with a block cut or
        // joined over it, both turned by a typed sine and cosine.
        2 => {
            let t = g.c(-0.6, 0.6);
            let turned = g.n(2) == 0;
            let (sin, cos) = (scl(t.sin()), scl(t.cos()));
            let place = |x: Formula, y: Formula| -> [Formula; 2] {
                if !turned { return [x, y]; }
                let m = |k: &Formula, f: &Formula| Formula::mul(k.clone(), f.clone()).unwrap();
                [Formula::sub(m(&cos, &x), m(&sin, &y)).unwrap(), Formula::add(m(&sin, &x), m(&cos, &y)).unwrap()]
            };
            let s = declare(&mut r, "s", 0.0, half);
            let moves = g.n(2);
            let plus = |k: usize, x: f64| if moves == k { Formula::add(len(x), s.clone()).unwrap() } else { len(x) };
            let (w, e, b) = (g.c(2.5, 3.5), g.c(1.6, 2.2), g.c(0.2, 0.9) * if g.n(2) == 0 { 1.0 } else { -0.4 });
            let line = |x, y| ProgramStep::LineTo(ProgramTarget::Point(place(x, y)));
            let l = LoopProgram::Chain(vec![
                ProgramStep::Start(place(plus(0, 0.0), len(0.0))),
                line(plus(0, w), len(0.0)),
                line(plus(0, w), len(e)),
                ProgramStep::ArcTo(ProgramArcData::Bulge { target: ProgramTarget::Point(place(plus(0, e), len(w))), b: scl(b) }),
                line(plus(0, 0.0), len(w)),
                ProgramStep::LineTo(ProgramTarget::Start),
            ]);
            let a = extrude(&mut r, l, len(block_h));
            let (x0, x1, y0, y1) = (g.c(0.4, 1.0), g.c(2.0, 2.4), g.c(0.4, 1.0), g.c(2.6, 4.0));
            let q = LoopProgram::polygon_expr(vec![
                place(plus(1, x0), len(y0)), place(plus(1, x1), len(y0)), place(plus(1, x1), len(y1)), place(plus(1, x0), len(y1)),
            ]);
            let h2 = if g.n(2) == 0 { block_h } else { g.c(0.3, 1.6) };
            let b = extrude(&mut r, q, len(h2));
            let b = placed_in(&mut r, &a, b, at([len(0.0), len(0.0), len(0.0)], [none(), none(), none()]));
            let n = op(&mut r, which, &a, b.into());
            r.place_part(n);
            (format!("arc op{which} moves{moves} turned{turned}"), r.doc)
        }
        // A block with every edge, or one, rounded; its far side or its
        // height moves.
        _ => {
            let s = declare(&mut r, "s", 0.0, half);
            let moves = g.n(2);
            let plus = |k: usize, x: f64| if moves == k { Formula::add(len(x), s.clone()).unwrap() } else { len(x) };
            let t = g.c(-0.6, 0.6);
            let (sin, cos) = (scl(t.sin()), scl(t.cos()));
            let place = |x: Formula, y: Formula| -> [Formula; 2] {
                let m = |k: &Formula, f: &Formula| Formula::mul(k.clone(), f.clone()).unwrap();
                [Formula::sub(m(&cos, &x), m(&sin, &y)).unwrap(), Formula::add(m(&sin, &x), m(&cos, &y)).unwrap()]
            };
            let (w, d) = (g.c(1.0, 2.0), g.c(1.0, 2.0));
            let q = LoopProgram::polygon_expr(vec![place(len(0.0), len(0.0)), place(plus(0, w), len(0.0)), place(plus(0, w), len(d)), place(len(0.0), len(d))]);
            let profile = r.insert(Node::Profile(ProfileProgram { loops: vec![LoopEntry::Drawn(q)], ids: Vec::new(), on: None }));
            let block = r.insert(Node::Extrude { profile: profile.into(), distance: plus(1, block_h), slide: editor_core::straight() });
            let mut edges: Vec<_> = prism_edges(&r.doc, block, 4).into_iter().collect();
            if g.n(3) != 0 { edges.truncate(1 + g.n(3)); }
            let many = edges.len();
            let n = r.insert(Node::fillet(block, len(g.c(0.08, 0.2)), edges));
            r.place_part(n);
            (format!("fillet moves{moves} edges {many}"), r.doc)
        }
    }
}
fn told(doc: &ProfileDoc, retry: SymRetry) -> (String, f64) {
    let config = DriveConfig {
        max_leaves: 1,
        max_depth: 0,
        symbolic: SymbolicDials { retry, ..SymbolicDials::default() },
        ..DriveConfig::default()
    };
    let t = Instant::now();
    let out = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let v = drive(doc, &analyzed_box(doc, &AnalysisPolicy::default()), &config, &Stop::default(), Tol::witness());
        match v {
            Err(e) => format!("NODRIVE {e:?}").chars().take(110).collect::<String>(),
            Ok(v) => {
                let d = v.decisions();
                let why = v.refused().first().map(|l| format!("{:?}", l.reason).chars().take(900).collect::<String>()).unwrap_or_default();
                format!("certified {} symbolic {} numeric {} retried {} {why}", v.receipt().certified, d.symbolic, d.numeric, d.retried)
            }
        }
    }))
    .unwrap_or_else(|_| "PANIC".into());
    (out.replace('\n', " "), t.elapsed().as_secs_f64())
}
fn env(k: &str, d: f64) -> f64 {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}
#[test]
fn rv_sunk() {
    std::panic::set_hook(Box::new(|_| {}));
    for typed in [false, true] {
        for which in 0..3 {
            let doc = sunk(which, env("RV_HALF", 1e-6), typed);
            for (name, retry) in [("kept atoms", SymRetry::kept_atom()), ("the drive's", DEFAULT_SYM_RETRY)] {
                let (said, secs) = told(&doc, retry);
                println!("SUNK typed {typed} op{which} {name}: {secs:.2} s | {said}");
            }
        }
    }
}
#[test]
fn rv_draws() {
    std::panic::set_hook(Box::new(|_| {}));
    let kind = env("RV_KIND", 1.0) as usize;
    let seed = env("RV_SEED", 1.0) as u64;
    let mut g = R(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..20 { g.u(); }
    let mut sums = [0.0; 2];
    let mut certs = [0; 2];
    for i in 0..env("RV_N", 10.0) as usize {
        let half = if std::env::var_os("RV_HALF").is_some() { env("RV_HALF", 0.0) } else { 10f64.powf(g.c(-6.0, -3.0)) };
        let mut h = R(g.0 ^ 0xABCDEF);
        g.u();
        let drawn = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| draw(kind, &mut h, half)));
        let Ok((what, doc)) = drawn else { println!("DRAW {kind} {i} not a document"); continue };
        if std::env::var_os("RV_ONLY").is_some() && env("RV_ONLY", 0.0) as usize != i { continue; }
        if std::env::var("RV_SKIP").is_ok_and(|w| w.split('|').any(|w| what.contains(w))) { continue; }
        let arm = env("RV_ARM", 2.0) as usize;
        println!("DRAW {kind} {i} {what} half {half:.1e} begins");
        let mut k = 0;
        let out = [SymRetry::kept_atom(), DEFAULT_SYM_RETRY].map(|r| {
            k += 1;
            if arm != 2 && arm + 1 != k { return ("not run".to_owned(), 0.0); }
            let out = told(&doc, r);
            println!("  arm {}: {:.2} s", k - 1, out.1);
            out
        });
        for k in 0..2 {
            sums[k] += out[k].1;
            certs[k] += usize::from(out[k].0.starts_with("certified 1"));
        }
        let tag = if out[0].0 == out[1].0 { "same" } else { "MOVED" };
        println!("DRAW {kind} {i} {what} half {half:.1e} {tag} {:.2} -> {:.2} s | {} || {}", out[0].1, out[1].1, out[0].0, if tag == "same" { "" } else { &out[1].0 });
    }
    println!("KIND {kind} SEED {seed}: certified {certs:?}, seconds {sums:.1?}");
}
