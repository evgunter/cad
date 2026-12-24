//! Probes of a document's screw (PR 10708). Each prints what it finds.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::{BTreeMap, BTreeSet};

use editor_core::{
    AuthoredNode, CapEnd, DocEdit, Dimension, EvalOptions, Evaluation, Formula, LineMove, LoopProgram,
    NamedCell, NamedCoincidence, Node, Operand, OperandSlot, PieceRole, Pose2Def, ProfileDoc,
    ProfileEdgeRef, ProfileProgram, ProgramStep, ProgramTarget, Proof, RecipeNodeId, RoleSeg,
    ScrewStance, SketchAxis, SlotId, SlotValue, StableName, SweepMotion, VarDecl, VarName, load, save,
};
use geom_core::Tol;
use topo::{DecisionSite, Relation};

use crate::fixture::{self, ang, insert, len, len2, scl, step};

const MM: f64 = 1.0e-3;

fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("probe_screw", Tol::witness())
}
fn chain(points: &[(f64, f64)], closed: bool) -> LoopProgram<Formula> {
    let at = |(x, y): (f64, f64)| len2([x * MM, y * MM]);
    let mut steps = vec![ProgramStep::At(at(points[0]))];
    for &p in &points[1..] {
        steps.push(ProgramStep::LineTo(ProgramTarget::Point(at(p))));
    }
    if closed {
        steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    }
    LoopProgram::Chain(steps)
}
fn drawn(loops: Vec<LoopProgram<Formula>>) -> ProfileProgram<Formula> {
    ProfileProgram { loops, ids: Vec::new(), on: None }
}
fn upright() -> Pose2Def<Formula> {
    Pose2Def::moved(SketchAxis::Y, [len(0.0), len(0.0)], Formula::zero(Dimension::Angle))
}
fn beside() -> ScrewStance<Operand, Formula> {
    ScrewStance::Beside { axis: upright().into() }
}
fn around() -> ScrewStance<Operand, Formula> {
    ScrewStance::Around { axis: upright().into() }
}
fn screw_f(section: RecipeNodeId, stance: ScrewStance<Operand, Formula>, climb: Formula, turns: Formula) -> AuthoredNode {
    Node::Sweep { section: section.into(), motion: SweepMotion::Screw { stance, climb, turns } }
}
fn screw(section: RecipeNodeId, stance: ScrewStance<Operand, Formula>, climb: f64, turns: f64) -> AuthoredNode {
    screw_f(section, stance, len(climb * MM), scl(turns))
}
fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}
fn said(doc: &ProfileDoc, node: RecipeNodeId) -> String {
    let ev = eval(doc);
    match fixture::own_failure(&ev, node) {
        Some(e) => e.spoken(doc, &ev).to_string(),
        None => match ev.value(node) {
            Some(_) => "BUILT".into(),
            None => "no value and no own failure".into(),
        },
    }
}
fn square() -> [(f64, f64); 4] {
    [(4.5, -0.5), (5.5, -0.5), (5.5, 0.5), (4.5, 0.5)]
}
fn m6() -> [(f64, f64); 5] {
    [(3.0, 0.0), (3.0, 0.125), (2.459, 0.4375), (2.459, 0.6875), (3.0, 1.0)]
}
fn set(doc: &ProfileDoc, node: RecipeNodeId, slot: SlotId, value: Formula) -> ProfileDoc {
    step(doc.clone(), DocEdit::SetParam { node, slot, value: SlotValue::Formula(value), fresh: Vec::new() }).0
}
fn digest(ev: &Evaluation<f64>, node: RecipeNodeId) -> String {
    match ev.value(node) {
        Some(v) => format!("{:?} {:?}", v.content_key, fixture::value_channel::placed_body_digest(ev, node)),
        None => "none".into(),
    }
}

/// Claim 3: the step a refusal says, for each shape of section.
#[test]
fn p3_segments() {
    let turns_meet = |what: &str, node: Node<ProfileProgram<Formula>, Formula>, stance, climb: f64| {
        let (doc, s) = insert(empty(), node);
        let (doc, at) = insert(doc, screw(s, stance, climb, 2.0));
        println!("P3 {what}: {}", said(&doc, at));
    };
    let mut cw = square();
    cw.reverse();
    let hole = [(4.8, -0.2), (5.2, -0.2), (5.2, 0.2), (4.8, 0.2)];
    turns_meet("ccw", Node::Profile(drawn(vec![chain(&square(), true)])), beside(), 1.0);
    turns_meet("cw", Node::Profile(drawn(vec![chain(&cw, true)])), beside(), 1.0);
    // The first step's corner is the top right, so the canonical first segment differs.
    let mut turned = square();
    turned.rotate_left(2);
    turns_meet("rotated", Node::Profile(drawn(vec![chain(&turned, true)])), beside(), 1.0);
    turns_meet("hole second", Node::Profile(drawn(vec![chain(&square(), true), chain(&hole, true)])), beside(), 1.0);
    turns_meet("hole first", Node::Profile(drawn(vec![chain(&hole, true), chain(&square(), true)])), beside(), 1.0);
    let circle = LoopProgram::Circle { centre: len2([5.0 * MM, 0.0]), radius: len(0.5 * MM) };
    turns_meet("circle", Node::Profile(drawn(vec![circle])), beside(), 0.9);
    let rect = LoopProgram::Rectangle { centre: len2([5.0 * MM, 0.0]), width: len(MM), height: len(MM) };
    turns_meet("rectangle", Node::Profile(drawn(vec![rect])), beside(), 1.0);
    // An outline that turns back on itself, so one turn meets another.
    let hook = [(3.0, 0.0), (3.0, 1.6), (2.4, 1.6), (2.4, -0.4), (2.2, -0.4), (2.2, 1.8), (3.4, 1.8), (3.4, 1.0), (3.0, 1.0)];
    turns_meet("outline", Node::Path(drawn(vec![chain(&hook, false)])), around(), 1.0);
    let down = m6().map(|(r, y)| (r, -y));
    turns_meet("outline down, right hand", Node::Path(drawn(vec![chain(&down, false)])), around(), 1.0);
    turns_meet("outline short", Node::Path(drawn(vec![chain(&m6(), false)])), around(), 1.1);
    turns_meet("axis through", Node::Profile(drawn(vec![chain(&[(-1.0, 0.0), (1.0, 0.0), (1.0, 0.4)], true)])), beside(), 1.0);
}

/// Claim 2: a hand-written file whose stance does not read its section.
#[test]
fn p2_bytes() {
    let tol = Tol::witness();
    let (doc, s) = insert(empty(), Node::Profile(drawn(vec![chain(&square(), true)])));
    let (doc, at) = insert(doc, screw(s, beside(), 2.0, 0.25));
    let text = save(&doc, tol).unwrap();
    let swapped = text.replace("\"Beside\"", "\"Around\"");
    assert_ne!(text, swapped);
    println!("P2 profile under Around: {:?}", load(&swapped, tol).map(|_| "LOADED").map_err(|e| e.to_string()));
    let (doc, s) = insert(empty(), Node::Path(drawn(vec![chain(&m6(), false)])));
    let (doc2, rod) = insert(doc, screw(s, around(), 1.0, 0.25));
    let text = save(&doc2, tol).unwrap();
    println!("P2 path under Beside: {:?}", load(&text.replace("\"Around\"", "\"Beside\""), tol).map(|_| "LOADED").map_err(|e| e.to_string()));
    // Each door, by an edit of the operand.
    let (doc3, sq) = insert(doc2.clone(), Node::Profile(drawn(vec![chain(&square(), true)])));
    for (node, seat, to) in [(rod, OperandSlot::Outline, sq), (rod, OperandSlot::Profile, sq)] {
        let edit = DocEdit::SetParam { node, slot: SlotId::Operand(seat), value: SlotValue::Read(to.into()), fresh: Vec::new() };
        println!("P2 edit {seat:?}: {:?}", doc3.apply(&edit, tol).map(|_| "APPLIED").map_err(|e| e.to_string()));
    }
    let _ = at;
}

/// Claim 8: the old shape of a path sweep.
#[test]
fn p8_old_shape() {
    let tol = Tol::witness();
    let (doc, s) = insert(empty(), Node::Profile(drawn(vec![chain(&[(-0.5, -0.5), (0.5, -0.5), (0.5, 0.5), (-0.5, 0.5)], true)])));
    let (doc, p) = insert(doc, Node::Path(drawn(vec![chain(&[(0.0, 0.0), (0.0, 5.0)], false)])));
    let (doc, _) = insert(doc, Node::Sweep { section: s.into(), motion: SweepMotion::Path { path: p.into(), heading: ang(0.0) } });
    let text = save(&doc, tol).unwrap();
    let old = crate::wire::doctored(&text, |v| {
        fn walk(v: &mut serde_json::Value) {
            match v {
                serde_json::Value::Object(m) => {
                    if let Some(serde_json::Value::Object(sweep)) = m.get_mut("Sweep") {
                        if let Some(section) = sweep.remove("section") {
                            let motion = sweep.remove("motion").unwrap();
                            sweep.insert("profile".into(), section);
                            sweep.insert("path".into(), motion["Path"]["path"].clone());
                            sweep.insert("heading".into(), motion["Path"]["heading"].clone());
                        }
                    }
                    m.values_mut().for_each(walk);
                }
                serde_json::Value::Array(a) => a.iter_mut().for_each(walk),
                _ => {}
            }
        }
        walk(v);
    });
    assert_ne!(old, text);
    println!("P8 {:?}", load(&old, tol).map(|_| "LOADED").map_err(|e| e.to_string()));
}

/// Claim 1: every rod slot, a variable behind each slot, there and back,
/// and a stance swapped under one node id.
#[test]
fn p1_keys() {
    let tol = Tol::witness();
    let check = |what: &str, a: &ProfileDoc, b: &ProfileDoc, at: RecipeNodeId, moves: bool| {
        let (ea, eb) = (eval(a), eval(b));
        let over = fixture::run_with_prior(b, &ea);
        let back = fixture::run_with_prior(a, &over);
        let ok = digest(&over, at) == digest(&eb, at) && digest(&back, at) == digest(&ea, at);
        let moved = digest(&ea, at) != digest(&eb, at);
        println!("P1 {what}: replay {} moved {moved} ({})", if ok { "ok" } else { "WRONG" }, said(b, at));
        assert!(ok, "{what}");
        assert_eq!(moved, moves, "{what}");
    };
    let (doc, s) = insert(empty(), Node::Path(drawn(vec![chain(&m6(), false)])));
    let (rod, at) = insert(doc, screw(s, around(), 1.0, 0.25));
    println!("P1 rod slots {:?}", rod.slots(at));
    for (slot, v) in [
        (SlotId::AxisLine(LineMove::SlideX), len(0.2 * MM)),
        (SlotId::AxisLine(LineMove::SlideY), len(0.2 * MM)),
        (SlotId::AxisLine(LineMove::Spin), ang(std::f64::consts::PI)),
        (SlotId::Climb, len(-MM)),
        (SlotId::Turns, scl(0.3)),
    ] {
        check(&format!("rod {slot:?}"), &rod, &set(&rod, at, slot, v), at, true);
    }
    // One variable behind the climb and one behind the turns.
    let declare = |doc: ProfileDoc, name: &'static str, dim, v| {
        step(doc, DocEdit::DeclareVar { name: VarName::from_static(name), def: VarDecl::Free(editor_core::FreeVar::continuous(dim, v)) }).0
    };
    let doc = declare(declare(empty(), "c", Dimension::Length, 2.0 * MM), "n", Dimension::Scalar, 0.25);
    let (doc, s) = insert(doc, Node::Profile(drawn(vec![chain(&square(), true)])));
    let read = |n: &'static str, d| Formula::named(VarName::from_static(n), d);
    let (doc, at) = insert(doc, screw_f(s, beside(), read("c", Dimension::Length), read("n", Dimension::Scalar)));
    for (name, v) in [("c", 3.0 * MM), ("n", 0.3)] {
        let var = doc.var_named(name).unwrap();
        let edited = step(doc.clone(), DocEdit::SetVarValue { var: var.into(), value: editor_core::FreeValue::Continuous(v) }).0;
        check(&format!("var {name}"), &doc, &edited, at, true);
    }
    // The stance swapped in the bytes, under one node id.
    let (doc, s) = insert(empty(), Node::Profile(drawn(vec![chain(&[(1.0, -0.5), (2.0, -0.5), (2.0, 0.5), (1.0, 0.5)], true)])));
    let (across, at) = insert(doc, screw(s, ScrewStance::Across { at: len2([1.5 * MM, 0.0]) }, 20.0, 0.25));
    let _ = (across, at, tol);
}

/// Claim 4: names over the turns, the axis turned round, and the two walls of a round wire.
#[test]
fn p4_names() {
    let place = |doc: &ProfileDoc, at: RecipeNodeId| {
        let ev = eval(doc);
        let body = crate::corpus::body_of(&ev, at);
        let mut out: BTreeMap<String, BTreeSet<(i64, i64)>> = BTreeMap::new();
        for (n, _) in fixture::table(&ev, at).iter() {
            if n.kind != editor_core::EntityKind::Face { continue; }
            let f = fixture::face_of(fixture::table(&ev, at), "f", n);
            let vs = fixture::face_vertices(&body, f).into_iter().map(|v| {
                let p = topo::readback::vertex_point(&body, v).unwrap();
                ((p.x.hypot(p.z) * 1e6).round() as i64, (p.y * 1e6).round() as i64)
            }).collect();
            out.insert(format!("{:?}", n.path).chars().take(90).collect(), vs);
        }
        out
    };
    let (doc, s) = insert(empty(), Node::Path(drawn(vec![chain(&m6(), false)])));
    let (rod, at) = insert(doc, screw(s, around(), 1.0, 3.0));
    let was = place(&rod, at);
    for (what, d) in [
        ("turns 20", set(&rod, at, SlotId::Turns, scl(20.0))),
        ("left", set(&rod, at, SlotId::Climb, len(-MM))),
        ("axis turned", set(&rod, at, SlotId::AxisLine(LineMove::Spin), ang(std::f64::consts::PI))),
    ] {
        let now = place(&d, at);
        assert_eq!(was.keys().collect::<Vec<_>>(), now.keys().collect::<Vec<_>>(), "{what}");
        println!("P4 {what}");
        for (k, v) in &now {
            let radii = |v: &BTreeSet<(i64, i64)>| v.iter().map(|x| x.0).collect::<BTreeSet<_>>();
            println!("   {} radii {:?} was {:?}  heights {:?}", k, radii(v), radii(&was[k]), v.iter().map(|x| x.1).collect::<BTreeSet<_>>());
        }
    }
}

/// Claim 5: pairs that line up at the values and not by construction.
#[test]
fn p5_coincidence() {
    let doc = empty();
    let (doc, s) = insert(doc, Node::Profile(drawn(vec![chain(&square(), true)])));
    let (doc, whole) = insert(doc, screw(s, beside(), 2.0, 1.0));
    let (doc, twin) = insert(doc, screw(s, beside(), 2.0, 1.0));
    let (doc, half) = insert(doc, screw(s, beside(), 4.0, 0.5));
    let (doc, mirrored) = insert(doc, screw(s, beside(), -2.0, 1.0));
    let ScrewLeg { edited } = ScrewLeg { edited: set(&doc, whole, SlotId::Climb, len(3.0 * MM)) };
    let on = (Relation::OnCarrier, DecisionSite::VertexFusion);
    let same = (Relation::SameOriented, DecisionSite::PlaneLadder);
    let against = (Relation::SameOpposite, DecisionSite::PlaneLadder);
    for (label, doc) in [("as written", &doc), ("after the climb is edited", &edited)] {
        let Some(Node::Profile(p)) = doc.node(s) else { panic!() };
        let piece = |at: usize| ProfileEdgeRef::Piece { step: p.ids[0][at], role: PieceRole::Leg, member: Vec::new() };
        let cell = |node, name: StableName| NamedCell::Entity { input: fixture::out(doc, node), name };
        let corner = |n, end, k: usize| cell(n, fixture::vname(n, RoleSeg::CapVertex(end, piece(k).start())));
        let cap = |n, end| cell(n, fixture::fname(n, RoleSeg::Cap(end)));
        let wall = |n, k: usize| cell(n, fixture::fname(n, RoleSeg::Lateral(piece(k).into())));
        let (lo, hi) = (CapEnd::Start, CapEnd::End);
        let asked: Vec<(&str, (Relation, DecisionSite), Vec<NamedCell>)> = vec![
            ("corner on own cap", on, vec![corner(whole, lo, 2), cap(whole, lo)]),
            ("corner on own far cap", on, vec![corner(whole, hi, 2), cap(whole, hi)]),
            ("corner on the twin's near cap", on, vec![corner(whole, lo, 2), cap(twin, lo)]),
            ("corner on the twin's far cap", on, vec![corner(whole, hi, 2), cap(twin, hi)]),
            ("far cap of 2x1 and of 4x0.5", same, vec![cap(whole, hi), cap(half, hi)]),
            ("near caps of two screws", same, vec![cap(whole, lo), cap(half, lo)]),
            ("near caps of either hand", same, vec![cap(whole, lo), cap(mirrored, lo)]),
            ("far caps of either hand", same, vec![cap(whole, hi), cap(mirrored, hi)]),
            ("near cap against far cap", against, vec![cap(whole, lo), cap(whole, hi)]),
            ("far caps of two alike", same, vec![cap(whole, hi), cap(twin, hi)]),
            ("wall and its twin", same, vec![wall(whole, 2), wall(twin, 2)]),
            ("wall and the other hand's", same, vec![wall(whole, 2), wall(mirrored, 2)]),
            ("far corner on the other hand's wall", on, vec![corner(whole, hi, 2), wall(mirrored, 2)]),
            ("far corner on 4x0.5's cap", on, vec![corner(whole, hi, 2), cap(half, hi)]),
        ];
        let rows: Vec<NamedCoincidence> = asked.iter().map(|(_, (relation, site), cells)| NamedCoincidence {
            cells: cells.clone(),
            origin: editor_core::RowOrigin::Node,
            relation: *relation,
            site: *site,
            margin: geom_core::MarginDiag::value(0.0),
            discharge: topo::Discharge::Numeric,
        }).collect();
        for ((what, ..), proof) in asked.iter().zip(&crate::coincidence_door::proofs(doc, whole, &rows)) {
            let word = match proof {
                Proof::Structural(r) => format!("STRUCTURAL {r:?}"),
                Proof::Unproven { residual, .. } => format!("unproven {:?}", residual.replay),
            };
            println!("P5 [{label}] {what}: {}", word.chars().take(150).collect::<String>());
        }
    }
}
struct ScrewLeg {
    edited: ProfileDoc,
}

/// Claim 6: a caps' distance over a screw whose climb has a law, asked of
/// Monte Carlo, the sensitivities, the drive, the stackup and a range.
fn lawed(turns: f64) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    use editor_core::{Distribution, FreeVar, MeasurePrimitive, UnitSym};
    let name = VarName::from_static("c");
    let doc = step(empty(), DocEdit::DeclareVar {
        name: name.clone(),
        def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length,
            value: 2.0 * MM,
            display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(Distribution::Uniform { lo: -1e-5, hi: 1e-5 }),
        }),
    }).0;
    let (doc, s) = insert(doc, Node::Profile(drawn(vec![chain(&square(), true)])));
    let (doc, at) = insert(doc, screw_f(s, beside(), Formula::named(name, Dimension::Length), scl(turns)));
    let cap = |end| Operand::Pose(Box::new(editor_core::pose::PoseDef::Plane {
        face: Operand::select(at, vec![fixture::fname(at, RoleSeg::Cap(end))]),
    }));
    let (doc, m) = insert(doc, Node::Measure { primitive: MeasurePrimitive::Distance { a: cap(CapEnd::Start), b: cap(CapEnd::End) } });
    (doc, at, m)
}
fn timed<R>(what: &str, f: impl FnOnce() -> R) -> R {
    let t = std::time::Instant::now();
    let r = f();
    println!("P6 {what}: {:.1}s", t.elapsed().as_secs_f64());
    r
}
fn cut(s: String) -> String { s.chars().take(700).collect() }

#[test]
fn p6_sampled_and_differentiated() {
    use editor_core::analysis::{AnalysisPolicy, analyzed_box};
    use editor_core::mc::{McConfig, monte_carlo};
    let (tol, stop) = (Tol::witness(), editor_core::Stop::default());
    let (doc, at, m) = lawed(0.25);
    println!("P6 nominal: {}", said(&doc, at));
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let config = McConfig { samples: 6, parallel: false, ..McConfig::default() };
    let mc = timed("monte carlo of 6", || monte_carlo(&doc, &analyzed, &config, &stop, tol));
    println!("P6 mc {}", cut(format!("{:?}", mc.map(|r| r.measures.iter().map(|r| (r.measured, r.min, r.max)).collect::<Vec<_>>()).map_err(|e| e.to_string()))));
    let distance = doc.output(m, 0).unwrap();
    let s = timed("sensitivities", || editor_core::stackup::sensitivities(&doc, distance, None, None, false, None, &stop, tol));
    match s {
        Ok(rows) => for r in rows { println!("P6 sensitivity {}", cut(format!("{r:?}"))) },
        Err(e) => println!("P6 sensitivity refused: {}", cut(e.to_string())),
    }
}
#[test]
fn p6_driven() {
    use editor_core::analysis::{AnalysisPolicy, analyzed_box};
    let (tol, stop) = (Tol::witness(), editor_core::Stop::default());
    let (doc, _, m) = lawed(0.25);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let dials = editor_core::drive::DriveConfig { max_leaves: 2, ..Default::default() };
    let verdict = timed("drive of 2 leaves", || editor_core::drive::drive(&doc, &analyzed, &dials, &stop, tol));
    let verdict = match verdict { Ok(v) => v, Err(e) => { println!("P6 drive refused {}", cut(e.to_string())); return; } };
    let distance = doc.output(m, 0).unwrap();
    let r = timed("stackup", || editor_core::stackup::stackup(&doc, distance, &analyzed, &verdict, None, false, None, &stop, tol));
    match r { Ok(r) => println!("P6 stackup nominal {} worst {:?} per {}", r.nominal, r.worst_case, cut(format!("{:?}", r.per_param))), Err(e) => println!("P6 stackup refused {}", cut(e.to_string())) }
}

/// Claim 6 and the walk's cost: how long the check takes on a rod of three
/// turns that a block's top is flush with.
#[test]
fn p6_checks_cost() {
    for turns in [1.0, 3.0] {
        let (doc, s) = insert(empty(), Node::Path(drawn(vec![chain(&m6(), false)])));
        let (doc, rod) = insert(doc, screw(s, around(), 1.0, turns));
        let row = NamedCoincidence {
            cells: vec![
                NamedCell::Entity { input: fixture::out(&doc, rod), name: fixture::fname(rod, RoleSeg::Cap(CapEnd::Start)) },
                NamedCell::Entity { input: fixture::out(&doc, rod), name: fixture::fname(rod, RoleSeg::Cap(CapEnd::End)) },
            ],
            origin: editor_core::RowOrigin::Node,
            relation: Relation::SameOpposite,
            site: DecisionSite::PlaneLadder,
            margin: geom_core::MarginDiag::value(0.0),
            discharge: topo::Discharge::Numeric,
        };
        let t = std::time::Instant::now();
        let p = crate::coincidence_door::proofs(&doc, rod, &[row]);
        println!("P6 walk {turns} turns {:.1}s structural {}", t.elapsed().as_secs_f64(), matches!(p[0], Proof::Structural(_)));
    }
}
