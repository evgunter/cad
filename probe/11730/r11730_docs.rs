//! Review probes of PR 11730 over documents (never merged). `--nocapture`.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout, missing_docs, unreachable_pub)]
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::test_support::{evaluate, len, scl};
use editor_core::*;
use geom_core::Tol;
use profile::ArcSweep;

fn toward(x: f64, y: f64) -> ProgramStep<Formula> { ProgramStep::Toward { dx: scl(x), dy: scl(y) } }
fn at(x: f64, y: f64) -> [Formula; 2] { [len(x), len(y)] }
fn to(x: f64, y: f64) -> ProgramTarget<Formula> { ProgramTarget::Point(at(x, y)) }

/// `kind`, its variable `s` worth `v` with a uniform `± h`.
fn doc(kind: &str, v: f64, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let mut doc = ProfileDoc::empty_derived("r11730", Tol::witness());
    let mut push = |edit: DocEdit<ProfileProgram>| -> Option<RecipeNodeId> {
        let done = apply(&doc, &edit, Tol::witness()).expect("applies");
        doc = done.doc;
        done.record.minted
    };
    let name = VarName::from_static("s");
    let scalar = kind == "bulge";
    let dim = if scalar { Dimension::Scalar } else { Dimension::Length };
    push(DocEdit::DeclareVar { name: name.clone(), def: VarDecl::Free(FreeVar::Continuous {
        dim, value: v, display_unit: UnitSym::canonical_for(dim),
        distribution: Some(Distribution::Uniform { lo: -h, hi: h }) }) });
    let s = || Formula::named(name.clone(), dim);
    let r = |x: f64| Formula::add(len(x), s()).unwrap();
    let start = || ProgramStep::Start(at(0.0, 0.0));
    let (steps, height) = match kind {
        // the body's table
        "corner45" => (vec![start(), toward(1.0, 0.0), ProgramStep::Fillet(r(0.5)), toward(-3.0, 3.0), ProgramStep::FarEndTo(at(1.0, 3.0)), ProgramStep::LineTo(ProgramTarget::Start)], 1.0),
        "corner135" => (vec![start(), toward(1.0, 0.0), ProgramStep::Fillet(r(0.5)), toward(1.0, 1.0), ProgramStep::FarEndTo(at(5.0, 2.0)), ProgramStep::LineTo(to(0.0, 2.0)), ProgramStep::LineTo(ProgramTarget::Start)], 1.0),
        "square_turned" => {
            let (c, k) = (0.3f64.cos(), 0.3f64.sin());
            let p = |x: f64, y: f64| (c * x - k * y, k * x + c * y);
            let (a, b, d) = (p(1.0, 0.0), p(0.0, 1.0), p(3.0, 3.0));
            let e = p(0.0, 3.0);
            (vec![start(), toward(a.0, a.1), ProgramStep::Fillet(r(1.0)), toward(b.0, b.1), ProgramStep::FarEndTo(at(d.0, d.1)), ProgramStep::LineTo(to(e.0, e.1)), ProgramStep::LineTo(ProgramTarget::Start)], 1.0)
        }
        // not in it: a plane and a cylinder's wall
        "plane_cylinder" => (vec![start(), toward(1.0, 0.0),
            ProgramStep::FilletArc { radius: r(0.3), spec: ProgramArcData::Center { c: at(0.0, 0.0), winding: ArcSweep::Ccw, target: to(0.0, 2.0) } },
            ProgramStep::LineTo(ProgramTarget::Start)], 1.0),
        "bulge" => (vec![start(), ProgramStep::LineTo(to(2.0, 0.0)),
            ProgramStep::ArcTo(ProgramArcData::Bulge { target: to(3.0, 1.0), b: Formula::add(scl((std::f64::consts::FRAC_PI_8).tan()), s()).unwrap() }),
            ProgramStep::LineTo(to(0.0, 1.0)), ProgramStep::LineTo(ProgramTarget::Start)], 1.0),
        // the closed row's own document: a 3 m square, one corner a tangent arc of 1 m
        "tangent_arc" => {
            let to_go = || Formula::sub(len(2.0), s()).unwrap();
            (vec![start(), ProgramStep::LineTo(to(3.0, 0.0)), ProgramStep::LineTo(ProgramTarget::Point([len(3.0), to_go()])), ProgramStep::Tangent,
                ProgramStep::ArcTo(ProgramArcData::End { target: ProgramTarget::Point([to_go(), len(3.0)]) }),
                ProgramStep::Tangent, ProgramStep::Line(to_go()), ProgramStep::LineTo(ProgramTarget::Start)], 1.0)
        }
        // the walls' points reach `k` radii from the seam's middle
        near => {
            let k: f64 = near.strip_prefix("near").unwrap().parse().unwrap();
            let (rad, high) = (0.5, 0.2);
            let side = ((k * rad).powi(2) - (high / 2.0f64).powi(2)).sqrt();
            let l = side + rad * (std::f64::consts::FRAC_PI_8).tan();
            let (x, y) = (l + 1.2, 1.2);
            (vec![start(), toward(1.0, 0.0), ProgramStep::Fillet(r(rad)), toward(1.0, 1.0), ProgramStep::FarEndTo(at(x, y)), ProgramStep::LineTo(to(0.0, y)), ProgramStep::LineTo(ProgramTarget::Start)], high)
        }
    };
    let profile = push(DocEdit::InsertNode { node: Box::new(Node::Profile(ProfileProgram { loops: vec![LoopProgram::Chain(steps).into()], ids: Vec::new(), on: None })), fresh: Vec::new() }).unwrap();
    let body = push(DocEdit::InsertNode { node: Box::new(Node::Extrude { profile: profile.into(), distance: len(height), slide: straight() }), fresh: Vec::new() }).unwrap();
    (doc, body)
}

fn show(kind: &str, h: f64, leaves: usize) { show_at(kind, 0.0, h, leaves) }
fn show_at(kind: &str, v: f64, h: f64, leaves: usize) {
    let (d, node) = doc(kind, v, h);
    let ev = evaluate::<f64>(&d, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
    let steps = match ev.stand(node) {
        Ok(s) => { let v = s.verdicts(); let n = |k: &str| v.iter().filter(|v| v.predicate.name().contains(k)).count();
            let folds: Vec<_> = v.iter().filter(|v| v.predicate.name().contains("FoldBinds")).map(|v| format!("{:?}", v.sign)).collect();
            format!("{} steps, Touch {}, HoldsPoint {}, FoldBinds {folds:?}", v.len(), n("ContactRead::Touch"), n("HoldsPoint")) }
        Err(e) => format!("FAILED {e:?}: {:?}", ev.node_error(node).map(|e| format!("{:?}", e.kind).chars().take(300).collect::<String>())),
    };
    let t = std::time::Instant::now();
    let got = drive(&d, &analyzed_box(&d, &AnalysisPolicy::default()), &DriveConfig { max_leaves: leaves, ..DriveConfig::default() }, &Stop::default(), Tol::witness());
    let ms = t.elapsed().as_millis();
    match got {
        Ok(v) => {
            let mut why: std::collections::BTreeMap<String, usize> = Default::default();
            for l in v.refused() { *why.entry(format!("{:?}", l.reason).chars().take(230).collect()).or_default() += 1; }
            println!("DRIVE {kind} ±{h:e} leaves {leaves}: certified {} refused {} [witness {steps}] ({ms} ms)", v.certified().len(), v.refused().len());
            for (w, n) in why.iter().take(4) { println!("      {n} × {w}"); }
        }
        Err(e) => println!("DRIVE {kind} ±{h:e}: ERR {e:?} [witness {steps}]"),
    }
}

#[test] fn d1_table() { for (k, h) in [("corner45", 2e-5), ("corner45", 1e-3), ("corner135", 1e-4), ("corner135", 1e-2), ("square_turned", 1e-5), ("square_turned", 1e-3)] { show(k, h, 64); } }
#[test] fn d2_plane_and_cylinder() { for h in [1e-6, 1e-5, 1e-4, 1e-3] { show("plane_cylinder", h, 64); } }
#[test] fn d3_radius_near_the_reach() { for k in ["near0.9", "near1.0", "near1.1", "near2.0"] { for h in [1e-6, 1e-3] { show(k, h, 32); } } }
// The witness crosses; the box holds the tangent member (s = 0) where h passes v.
#[test] fn d4_tangent_at_one_member_only() { for (v, h) in [(1e-3, 5e-4), (1e-3, 2e-3), (1e-5, 5e-6), (1e-5, 2e-5)] { println!("at s = {v:e}"); show_at("bulge", v, h, 32); } }
#[test] fn d6_the_closed_rows_document() { for h in [5e-6, 1e-5, 1e-3] { show("tangent_arc", h, 64); } }
#[test] fn d5_rounds_at_f64() {
    let mut state = 0x1173_0117_3011_7301u64;
    let mut next = || { state ^= state << 13; state ^= state >> 7; state ^= state << 17; (state >> 11) as f64 / (1u64 << 53) as f64 };
    for kind in ["corner45", "corner135", "square_turned", "plane_cylinder", "near1.0", "near2.0"] {
        for _ in 0..5 {
            let v = (next() - 0.5) * 0.4;
            let (d, node) = doc(kind, v, 1e-6);
            let ev = evaluate::<f64>(&d, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness());
            let said = match ev.value(node).map(|n| &n.payload) {
                Some(ValuePayload::Body(b)) => {
                    let b = b.body();
                    let ok = topo::validate_geometric(b, Tol::witness());
                    let t: Vec<u64> = b.vertex_points().flat_map(|(_, p)| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]).collect();
                    let digest = t.iter().fold(0xcbf2_9ce4_8422_2325u64, |h, x| (h ^ x).wrapping_mul(0x0100_0000_01b3));
                    format!("valid {:?} faces {} edges {} digest {digest:016x}", ok.is_ok(), b.faces().count(), b.edges().count())
                }
                _ => format!("no body {:?}", ev.node_error(node).map(|e| format!("{:?}", e.kind).chars().take(160).collect::<String>())),
            };
            println!("F64 {kind} {v:+.6}: {said}");
        }
    }
}
/// `R_CASES="kind:h[:leaves] …"`: one drive each, for parts run beside each other.
#[test] fn cases() {
    for case in std::env::var("R_CASES").unwrap_or_default().split_whitespace() {
        let f: Vec<&str> = case.split(':').collect();
        show(f[0], f[1].parse().unwrap(), f.get(2).map_or(1, |n| n.parse().unwrap()));
    }
}
/// `R_CASES="kind:h …"`: where the box's record leaves its nominal's.
#[test] fn parts() {
    for case in std::env::var("R_CASES").unwrap_or_default().split_whitespace() {
        let (kind, h) = case.split_once(':').unwrap();
        let (d, node) = doc(kind, 0.0, h.parse().unwrap());
        let whole = analysis::ParamBox::of(&analyzed_box(&d, &AnalysisPolicy::default()));
        let opts = |b| EvalOptions { param_box: Some(std::sync::Arc::new(b)), ..EvalOptions::default() };
        let near = evaluate::<f64>(&d, None, &CancelToken::new(), &opts(whole.at_nominal()), Tol::witness());
        let dials = editor_core::drive::SymbolicDials::default();
        geom_core::sym::with_session_retry(dials.budget(), dials.rules, dials.retry, || {
            let wide = evaluate::<geom_core::Sym<geom_core::Interval>>(&d, None, &CancelToken::new(), &opts(whole.clone()), Tol::witness());
            let (Ok(a), Ok(b)) = (near.stand(node), wide.stand(node)) else { println!("PARTS {case}: a run refused: {:?}", wide.node_error(node).map(|e| format!("{:?}", e.kind).chars().take(300).collect::<String>())); return };
            let say = |v: &geom_core::k_stats::Verdict| format!("{} {:?} {:?}", v.predicate.name(), v.sign, v.role);
            let (a, w): (Vec<_>, Vec<_>) = (a.verdicts().iter().map(say).collect(), b.verdicts().iter().map(say).collect());
            let k = a.iter().zip(&w).position(|(x, y)| x != y).unwrap_or(a.len().min(w.len()));
            println!("PARTS {case}: nominal {} steps, box {}, box escalations {}, first difference at {k}", a.len(), w.len(), b.escalations().len());
            for e in b.escalations().iter().take(3) { println!("   open > {} {:?}", e.predicate().name(), e.source.margin); }
            for (who, log) in [("nominal", &a), ("box", &w)] { for (i, s) in log.iter().enumerate().skip(k.saturating_sub(4)).take(16) { println!("   {who} {i}{} {s}", if i == k { " >" } else { "" }); } }
        });
    }
}
