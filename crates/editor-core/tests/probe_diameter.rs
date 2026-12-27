//! Review probes of the diameter over a box and by draws (PR 11900), and of a screw's length at any ε (PR 11899).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]
use crate::fixture::{self, ang, insert, len, len2, scl};
use editor_core::*;
use geom_core::{Interval, Tol};

fn program(points: &[(f64, f64)], closed: bool) -> ProfileProgram<Formula> {
    let mut steps = vec![ProgramStep::Start(len2([points[0].0, points[0].1]))];
    for &(x, y) in &points[1..] {
        steps.push(ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]))));
    }
    if closed { steps.push(ProgramStep::LineTo(ProgramTarget::Start)); }
    ProfileProgram { loops: vec![LoopProgram::Chain(steps).into()], ids: Vec::new(), on: None }
}

/// A pin of radius r in ±20%: the diameter over the box, and its assertion's verdict.
#[test]
fn a_diameter_over_a_box() {
    use editor_core::analysis::{AnalysisPolicy, analyzed_box};
    let name = VarName::from_static("r");
    let doc = ProfileDoc::empty_derived("probe-dia", Tol::witness());
    let doc = fixture::step(doc, DocEdit::DeclareVar { name: name.clone(), def: VarDecl::Free(FreeVar::Continuous {
        dim: Dimension::Length, value: 0.2, display_unit: UnitSym::canonical_for(Dimension::Length),
        distribution: Some(Distribution::Uniform { lo: -0.02, hi: 0.03 }) }) }).0;
    let r = Formula::named(name.clone(), Dimension::Length);
    let mut circle = LoopProgram::circle(0.0, 0.0, 0.2).unwrap();
    if let LoopProgram::Circle { radius, .. } = &mut circle { *radius = r.clone(); }
    let (doc, p) = insert(doc, Node::Profile(ProfileProgram { loops: vec![circle.into()], ids: vec![], on: None }));
    let (doc, pin) = insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0), slide: straight() });
    let ev = fixture::run(&doc, &EvalOptions::default());
    let wall = fixture::table(&ev, pin).iter().map(|(n, _)| n.clone())
        .find(|n| matches!(n.path.as_slice(), [RoleSeg::Lateral(_)]) && n.kind == EntityKind::Face).unwrap();
    let (doc, m) = fixture::measure_node(&doc, MeasurePrimitive::Diameter { of: 0 }, vec![SitedRef::new(pin, wall)]);
    let value = fixture::value_of(&doc, m);
    let mut asserts = vec![];
    let mut d = doc;
    for (bound, rel) in [(0.461, AssertionRelation::AtMost), (0.45, AssertionRelation::AtMost), (0.359, AssertionRelation::AtLeast), (0.47, AssertionRelation::AtLeast)] {
        let (n, a) = insert(d, Node::Assertion(Claim::Value { value: value.clone(), bound: len(bound), relation: rel }));
        d = n; asserts.push((a, bound, rel));
    }
    let analyzed = analyzed_box(&d, &AnalysisPolicy::default());
    let verdict = editor_core::drive(&d, &analyzed, &editor_core::DriveConfig { max_leaves: 32, ..Default::default() }, &Stop::default(), Tol::witness());
    match verdict { Ok(v) => eprintln!("drive: {}", format!("{v:?}").chars().take(300).collect::<String>()), Err(e) => eprintln!("drive err {e:?}") }
    for (a, bound, rel) in &asserts {
        let v = editor_core::drive::assertion_at(&d, *a, &editor_core::analysis::ParamBox::of(&analyzed), Default::default(), &Stop::default(), Tol::witness());
        eprintln!("ASSERT {rel:?} {bound}: {}", format!("{v:?}").chars().take(400).collect::<String>());
    }
}

/// The far end's height is the length written, at the run's ε.
#[test]
fn a_length_at_this_epsilon() {
    let eps = Tol::witness().eps();
    eprintln!("eps {eps:e}");
    let mut bad = 0;
    let scale = 1.0;
    for hand in [1.0, -1.0] {
        for l in [0.1, 1.0 / 3.0, 1.0, 2.0, 3.7, 12.0] {
            let p = 1e-3 * scale;
            let doc = ProfileDoc::empty_derived("probe-len", Tol::witness());
            let (doc, s) = insert(doc, Node::Path(program(&[(3e-3, 0.0), (3e-3, 0.125 * p), (2.459e-3, 0.4375 * p), (2.459e-3, 0.6875 * p), (3e-3, p)], false)));
            let still = Formula::zero(Dimension::Angle);
            let axis = Pose2Def::moved(SketchAxis::Y, [len(0.0), len(0.0)], still).into();
            let (doc, w) = insert(doc, Node::Sweep { section: s.into(), motion: SweepMotion::Screw { stance: ScrewStance::Around { axis }, climb: len(hand * p), extent: ScrewExtent::Length(len(l * p)) } });
            let ev = fixture::run(&doc, &EvalOptions::default());
            if let Some(e) = fixture::own_failure(&ev, w) { eprintln!("{hand} {l}: {}", e.spoken(&doc, &ev)); continue; }
            let body = crate::corpus::body_of(&ev, w);
            let hs: Vec<f64> = fixture::table(&ev, w).iter().filter_map(|(n, _)| match n.path.as_slice() {
                [RoleSeg::CapVertex(CapEnd::End, _)] => match fixture::key_of(fixture::table(&ev, w), "v", n) { editor_core::names::EntityKey::Vertex(v) => Some(topo::readback::vertex_point(&body, v).unwrap().y), _ => None }, _ => None }).collect();
            let off = hs.iter().map(|h| (h - l * p).abs()).fold(0.0, f64::max);
            if off > 0.0 { bad += 1; }
            eprintln!("{hand} {l}: off by {off:e} over {} corners", hs.len());
        }
    }
    let _ = (ang(0.0), scl(1.0), bad);
    let _: Option<Interval> = None;
}

/// Two bars whose far number is the same bits, turns in one and metres in the other:
/// what keeps them apart in the memo is the form's tag alone.
#[test]
fn the_two_forms_with_one_number_have_two_keys() {
    let key = |extent: ScrewExtent<Formula>| {
        let doc = ProfileDoc::empty_derived("probe-key", Tol::witness());
        let q = 4e-3;
        let (doc, s) = insert(doc, Node::Profile(program(&[(-q, -q), (q, -q), (q, q), (-q, q)], true)));
        let (doc, w) = insert(doc, Node::Sweep { section: s.into(), motion: SweepMotion::Screw { stance: ScrewStance::Across { at: [len(0.0), len(0.0)] }, climb: len(0.08), extent } });
        let ev = fixture::run(&doc, &EvalOptions::default());
        ev.value(w).expect("it builds").content_key
    };
    assert_ne!(key(ScrewExtent::Turns(scl(0.02))), key(ScrewExtent::Length(len(0.02))));
}
