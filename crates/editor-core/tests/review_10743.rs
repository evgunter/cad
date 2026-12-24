//! Review probes for PR 10743: where a path sweep's far end stands.
#![allow(warnings, clippy::all, clippy::pedantic)]
mod corpus;
mod fixture;
use editor_core::*;
use fixture::{ang, insert, len, len2, scl};
use geom_core::Tol;

fn sweep_body(steps: Vec<ProgramStep<Formula>>) -> Result<topo::Body<f64>, String> {
    let doc = ProfileDoc::empty_derived("review_10743", Tol::witness());
    let (doc, profile) = insert(doc, Node::Profile(ProfileProgram {
        loops: vec![LoopProgram::polygon([(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)]).unwrap()],
        ids: Vec::new(), on: None }));
    let mut chain = vec![ProgramStep::At(len2([0.0, 0.0])), ProgramStep::Angle(ang(0.0))];
    chain.extend(steps);
    let (doc, path) = insert(doc, Node::Path(ProfileProgram { loops: vec![LoopProgram::Chain(chain)], ids: Vec::new(), on: None }));
    let (doc, sweep) = insert(doc, Node::Sweep { profile: profile.into(), path: path.into(), heading: ang(0.0) });
    let ev = corpus::eval::<f64>(&doc);
    if ev.usable(sweep).is_ok() { Ok(corpus::body_of(&ev, sweep)) } else { Err(format!("{:?}", fixture::own_failure(&ev, sweep).map(|e| format!("{:?}", e.kind).chars().take(300).collect::<String>()))) }
}

/// A line of 1, an eighth of an ellipse of size `r` a factor `1 + g eps`
/// from round, and on along its tangent by `run`: the end cap's middle
/// against the end of the path as it was drawn.
#[test]
fn probe_path_sweep_far_end() {
    let eps = Tol::witness().eps();
    for r in [1.0, 3.0] { for run in [1.0, 10.0, 100.0, 1000.0] { for g in [0.0, 0.2, 0.45, -0.45, 0.6] {
        let f = 1.0 + g * eps / r;
        let e1 = -core::f64::consts::FRAC_PI_4;
        let (s, c) = e1.sin_cos();
        let (a, b) = (r * f, r);
        let p = [1.0 + a * c, r + b * s];
        let t = [-a * s, b * c];
        let n = t[0].hypot(t[1]);
        let end = [p[0] + t[0] / n * run, p[1] + t[1] / n * run];
        let got = sweep_body(vec![
            ProgramStep::Line(len(1.0)), ProgramStep::Tangent,
            ProgramStep::EllipseTo { c: len2([1.0, r]), along: [scl(1.0), scl(0.0)], factor: scl(f), winding: profile::ArcSweep::Ccw, target: ProgramTarget::Point(len2(p)) },
            ProgramStep::Tangent, ProgramStep::Line(len(run)),
        ]);
        match got {
            Err(e) => println!("r {r} run {run} g {g}: refused {e}"),
            Ok(body) => {
                // x is the path's y, z its x
                let mut v: Vec<_> = body.vertex_points().map(|(_, q)| (q.x * t[1] / n + q.z * t[0] / n, q)).collect();
                v.sort_by(|x, y| y.0.total_cmp(&x.0));
                let m = v[..4].iter().fold([0.0; 3], |m, (_, q)| [m[0] + q.x / 4.0, m[1] + q.y / 4.0, m[2] + q.z / 4.0]);
                let off = (m[0] - end[1]).hypot(m[2] - end[0]).hypot(m[1]);
                println!("r {r} run {run} g {g}: end cap off by {:.3} eps", off / eps);
            }
        }
    }}}
}

/// Two copies of one extruded whole ellipse stacked, the upper turned by
/// `spin`: the walls run on as one cylinder only where the ellipse is
/// round. What the coincidence lint says of each row.
#[test]
fn probe_lint_on_a_turned_copy() {
    use fixture::{in_world_by, turned_to};
    let ell = |a: f64, b: f64| LoopProgram::Ellipse { centre: len2([0.0, 0.0]), along: [scl(1.0), scl(0.0)], a: len(a), b: len(b) };
    let disc = |r: f64| LoopProgram::Circle { centre: len2([0.0, 0.0]), radius: len(r) };
    for (what, lps) in [
        ("one ellipse, two sizes", vec![ell(1.0, 1.0)]),
        ("one disc", vec![disc(1.0)]),
        ("two discs typed apart", vec![disc(1.0), disc(1.0)]),
    ] {
        let mut doc = ProfileDoc::empty_derived("review_10743", Tol::witness());
        let mut bodies = Vec::new();
        let name = || VarName::from_static("h");
        let h = || Formula::named(name(), Dimension::Length);
        doc = fixture::step(doc, DocEdit::DeclareVar { name: name(), def: VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: 1.0, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: None }) }).0;
        for lp in lps {
            let (d, profile) = insert(doc, Node::Profile(ProfileProgram { loops: vec![lp], ids: Vec::new(), on: None }));
            let (d, e) = insert(d, Node::Extrude { profile: profile.into(), distance: h() });
            doc = d; bodies.push(e);
        }
        let (doc, a) = in_world_by(doc, bodies[0], turned_to([0.0, 0.0, 0.0], &[]));
        let mut at = turned_to([0.0, 0.0, 0.0], &[(TargetAxis::Z, ang(0.7))]);
        at[2] = (Coord::slide(TargetAxis::Z), h());
        let (doc, b) = in_world_by(doc, *bodies.last().unwrap(), at);
        let (doc, union) = fixture::union_over(doc, &[a, b]);
        let ev = corpus::eval::<f64>(&doc);
        println!("== {what}: union usable {:?}", ev.usable(union).is_ok());
        if let Ok(()) = ev.usable(union).map(|_| ()) { for r in ev.value(union).unwrap().coincidences.iter() { println!("   row {:?} {:?}", r.site, r.relation); } }
        let report = run_checks(&doc, &ev, &ChecksConfig::default(), &Stop::default(), Tol::witness()).unwrap();
        for f in report.findings.iter().filter(|f| f.check == CheckId::UnprovenCoincidence) {
            if let CheckEvidence::UnprovenCoincidence { row, .. } = &f.evidence { println!("   LOUD {:?} {:?}", row.site, row.relation); } else { println!("   LOUD other {}", format!("{:?}", f.evidence).chars().take(160).collect::<String>()); }
        }
    }
}

/// `ellipse(ra, rb)` standing on `ellipse(rb, ra)`, the sizes two
/// variables that are both 1: the walls are one cylinder only while
/// `ra = rb`, which nothing states.
#[test]
fn probe_lint_on_two_sizes_that_agree() {
    let var = |n: &'static str| Formula::named(VarName::from_static(n), Dimension::Length);
    let ell = |a: &'static str, b: &'static str| LoopProgram::Ellipse { centre: [Formula::zero(Dimension::Length), Formula::zero(Dimension::Length)], along: [scl(1.0), scl(0.0)], a: var(a), b: var(b) };
    let disc = |r: &'static str| LoopProgram::Circle { centre: [Formula::zero(Dimension::Length), Formula::zero(Dimension::Length)], radius: var(r) };
    for (what, lps) in [
        ("ellipse(ra, rb) under ellipse(rb, ra)", [ell("ra", "rb"), ell("rb", "ra")]),
        ("disc(ra) under disc(rb)", [disc("ra"), disc("rb")]),
        ("disc(ra) under disc(ra)", [disc("ra"), disc("ra")]),
    ] {
        let mut doc = ProfileDoc::empty_derived("review_10743", Tol::witness());
        for n in ["h", "ra", "rb"] {
            doc = fixture::step(doc, DocEdit::DeclareVar { name: VarName::from_static(n), def: VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: 1.0, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: None }) }).0;
        }
        let mut stood = Vec::new();
        for (k, lp) in lps.into_iter().enumerate() {
            let (d, profile) = insert(doc, Node::Profile(ProfileProgram { loops: vec![lp], ids: Vec::new(), on: None }));
            let (d, e) = insert(d, Node::Extrude { profile: profile.into(), distance: var("h") });
            let mut at = fixture::turned_to([0.0, 0.0, 0.0], &[]);
            if k == 1 { at[2] = (Coord::slide(TargetAxis::Z), var("h")); }
            let (d, s) = fixture::in_world_by(d, e, at);
            doc = d; stood.push(s);
        }
        let (doc, union) = fixture::union_over(doc, &stood);
        let ev = corpus::eval::<f64>(&doc);
        println!("== {what}: usable {}", ev.usable(union).is_ok());
        if ev.usable(union).is_ok() { for r in ev.value(union).unwrap().coincidences.iter() { println!("   row {:?} {:?}", r.site, r.relation); } }
        let report = run_checks(&doc, &ev, &ChecksConfig::default(), &Stop::default(), Tol::witness()).unwrap();
        for f in report.findings.iter().filter(|f| f.check == CheckId::UnprovenCoincidence) {
            if let CheckEvidence::UnprovenCoincidence { row, .. } = &f.evidence { println!("   LOUD {:?} {:?}", row.site, row.relation); } else { println!("   LOUD other"); }
        }
    }
}

/// `ellipse(a, 1)` with `a` a toleranced variable at 1, extruded, and the
/// gap from its wall to an edge that stands beside the end of `a`: the gap
/// is `1.5 - a`, so its slope is -1. The disc of radius `a` is the control.
#[test]
fn probe_the_sensitivity_at_the_circle() {
    use editor_core::stackup::sensitivities;
    let sized = |a0: f64, disc: bool| {
        let doc = ProfileDoc::empty_derived("review_10743", Tol::witness());
        let (doc, _) = fixture::step(doc, DocEdit::DeclareVar { name: VarName::from_static("a"), def: VarDecl::Free(FreeVar::Continuous { dim: Dimension::Length, value: a0, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: Some(Distribution::Uniform { lo: -1e-4, hi: 1e-4 }) }) });
        let a = Formula::named(VarName::from_static("a"), Dimension::Length);
        let lp = if disc { LoopProgram::Circle { centre: len2([0.0, 0.0]), radius: a } } else { LoopProgram::Ellipse { centre: len2([0.0, 0.0]), along: [scl(1.0), scl(0.0)], a, b: len(1.0) } };
        let ext = |doc, lp| { let (doc, p) = insert(doc, Node::Profile(ProfileProgram { loops: vec![lp], ids: Vec::new(), on: None })); insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0) }) };
        let still = fixture::turned_to([0.0, 0.0, 0.0], &[]);
        let (doc, pin) = ext(doc, lp);
        let (doc, pin) = fixture::in_world_by(doc, pin, still.clone());
        let run = corpus::eval::<f64>(&doc);
        let mut faces = select_where(&run, pin, &Selector::of(NamePat::of_kind(EntityKind::Face)), &[GeomPred::SurfaceKind(SurfaceKindSet::just(geom::SurfaceKind::Cylinder))], &ProfileDoc::empty_derived("np", Tol::witness()).var_env::<f64>(), Tol::witness()).expect("exact");
        let wall = SitedRef::new(pin, faces.remove(0));
        let (doc, block) = ext(doc, LoopProgram::polygon([(1.5, 0.0), (2.5, 0.0), (2.5, 1.0), (1.5, 1.0)]).unwrap());
        let (doc, stood) = fixture::in_world_by(doc, block, still);
        let edge = SitedRef::new(stood, fixture::ename(block, RoleSeg::LateralEdge(fixture::vpiece(&doc, block, 0, 0))));
        fixture::measure_node(&doc, MeasurePrimitive::Gap { outer: 0, inner: 1 }, vec![wall, edge])
    };
    for disc in [false, true] {
        let (doc, m) = sized(1.0, disc);
        let ev = corpus::eval::<f64>(&doc);
        if let Ok(v) = ev.usable(m) { if let ValuePayload::Measure { value, .. } = &v.payload { println!("disc {disc}: gap {value}"); } }
        let var = doc.output(m, 0).expect("a value");
        println!("   {:?}", sensitivities(&doc, var, None, None, false, None, &Stop::default(), Tol::witness()).map(|e| e.into_iter().map(|e| format!("{:?}", e.outcome)).collect::<Vec<_>>()));
    }
}
