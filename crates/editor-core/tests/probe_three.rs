//! Review probes of PRs 11897, 11899, 11900.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stderr)]

use crate::fixture::{self, ang, insert, len, len2, scl};
use editor_core::coincide::{self, Construction, Origin};
use editor_core::names::EntityKey;
use editor_core::*;
use geom_core::{Point3, Tol, Vec3};
use std::collections::BTreeMap;
use std::f64::consts::TAU;

const P: f64 = 1.0e-3;
fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("probe_three", Tol::witness())
}
fn program(points: &[(f64, f64)], closed: bool) -> ProfileProgram<Formula> {
    let mut steps = vec![ProgramStep::Start(len2([points[0].0, points[0].1]))];
    for &(x, y) in &points[1..] {
        steps.push(ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]))));
    }
    if closed {
        steps.push(ProgramStep::LineTo(ProgramTarget::Start));
    }
    ProfileProgram { loops: vec![LoopProgram::Chain(steps).into()], ids: Vec::new(), on: None }
}
fn line(axis: SketchAxis, x: f64, y: f64, spin: f64) -> Pose2Def<Formula> {
    Pose2Def::moved(axis, [len(x), len(y)], ang(spin))
}
fn sweep(section: RecipeNodeId, stance: ScrewStance<Operand, Formula>, climb: f64, extent: ScrewExtent<Formula>) -> AuthoredNode {
    Node::Sweep { section: section.into(), motion: SweepMotion::Screw { stance, climb: len(climb), extent } }
}
fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}
fn axis_out(doc: &ProfileDoc, ev: &Evaluation<f64>, node: RecipeNodeId) -> (Point3<f64>, Vec3<f64>) {
    let var = doc.output(node, 1).expect("second");
    match editor_core::eval::bound_pose(doc, ev, OperandSlot::Axis, var, Tol::witness()) {
        Ok(editor_core::pose::PoseValue::Axis(l)) => (l.foot(), l.dir().get()),
        other => panic!("{other:?}"),
    }
}
/// The worst miss of `R(axis, hand * angle) low + rise dir = high`.
fn miss(doc: &ProfileDoc, at: RecipeNodeId, climb: f64, rise: f64) -> (f64, f64) {
    let ev = eval(doc);
    if let Some(e) = fixture::own_failure(&ev, at) { panic!("does not build: {e}"); }
    let (foot, d) = axis_out(doc, &ev, at);
    let body = crate::corpus::body_of(&ev, at);
    let table = fixture::table(&ev, at);
    let th = rise / climb * TAU;
    let mut c: BTreeMap<_, BTreeMap<CapEnd, Point3<f64>>> = BTreeMap::new();
    for (n, _) in table.iter() {
        if let [RoleSeg::CapVertex(end, corner)] = n.path.as_slice() {
            let EntityKey::Vertex(v) = fixture::key_of(table, "c", n) else { panic!() };
            c.entry(corner.clone()).or_default().insert(*end, topo::readback::vertex_point(&body, v).unwrap());
        }
    }
    assert!(!c.is_empty());
    let (mut worst, mut arm) = (0.0f64, 0.0f64);
    for ends in c.values() {
        let (a, b) = (ends[&CapEnd::Start] - foot, ends[&CapEnd::End]);
        let ax = d * a.dot(d);
        let r = a - ax;
        arm = arm.max(r.norm());
        let turned = ax + r * th.cos() + d.cross(r) * th.sin() + d * rise;
        worst = worst.max((b - (foot + turned)).norm());
    }
    (worst, arm)
}

#[test]
fn p1_axis_against_the_built_body() {
    let sq = |cx: f64, cy: f64| [(cx - 5e-4, cy - 5e-4), (cx + 5e-4, cy - 5e-4), (cx + 5e-4, cy + 5e-4), (cx - 5e-4, cy + 5e-4)];
    let mut bad = 0;
    let mut show = |what: String, r: std::thread::Result<(f64, f64)>| match r {
        Ok((w, arm)) => { let ok = w < 5e-9; if !ok { bad += 1 } eprintln!("{} {what}: miss {w:.3e} arm {arm:.3e}", if ok {"ok "} else {"BAD"}) }
        Err(e) => { let s = e.downcast_ref::<String>().cloned().unwrap_or_default(); eprintln!("ref {what}: {}", s.chars().take(230).collect::<String>()) }
    };
    for climb in [2.0e-3, -2.0e-3] {
        for turns in [0.3, 1.2] {
            for (cx, cy) in [(5e-3, 0.0), (-5e-3, 0.0), (5.0e-3, 0.4e-3)] {
                for (ax, x, y, sp) in [
                    (SketchAxis::Y, 0.0, 0.0, 0.0),
                    (SketchAxis::Y, 0.2e-3, 0.7e-3, 0.3),
                    (SketchAxis::Y, 0.0, 0.0, 3.0),
                    (SketchAxis::X, 0.0, 6e-3, 0.0),
                    (SketchAxis::X, 0.0, -7e-3, 0.4),
                    (SketchAxis::Y, 40e-3, 0.0, 0.0),
                ] {
                    let what = format!("beside climb {climb} turns {turns} at {cx},{cy} axis {ax:?} {x} {y} {sp}");
                    let r = std::panic::catch_unwind(|| {
                        let (doc, s) = insert(empty(), Node::Profile(program(&sq(cx, cy), true)));
                        let (doc, w) = insert(doc, sweep(s, ScrewStance::Beside { axis: line(ax, x, y, sp).into() }, climb, ScrewExtent::Turns(scl(turns))));
                        miss(&doc, w, climb, climb.abs() * turns)
                    });
                    show(what, r);
                }
            }
        }
    }
    for hand in [1.0, -1.0] {
        for flip in [1.0, -1.0] {
            for side in [1.0, -1.0] {
              for run in [1.0f64, -1.0] {
                let what = format!("around hand {hand} axis-turn {flip} side {side} outline-runs {run}");
                let r = std::panic::catch_unwind(|| {
                    let low = 2.459e-3;
                    let pts: Vec<_> = [(3e-3, 0.0), (3e-3, 0.125 * P), (low, 0.4375 * P), (low, 0.6875 * P), (3e-3, P)]
                        .iter().map(|&(r, y)| (side * r, run * y)).collect();
                    let (doc, s) = insert(empty(), Node::Path(program(&pts, false)));
                    let sp = if flip > 0.0 { 0.0 } else { std::f64::consts::PI };
                    let (doc, w) = insert(doc, sweep(s, ScrewStance::Around { axis: line(SketchAxis::Y, 0.0, 0.0, sp).into() }, hand * P, ScrewExtent::Length(len(1.3 * P))));
                    miss(&doc, w, hand * P, 1.3 * P)
                });
                show(what, r);
              }
            }
        }
    }
    for hand in [1.0, -1.0] {
        for at in [[0.0, 0.0], [1e-3, 0.5e-3], [30e-3, -20e-3]] {
            let what = format!("across hand {hand} at {at:?}");
            let r = std::panic::catch_unwind(|| {
                let (doc, s) = insert(empty(), Node::Profile(program(&sq(5e-3, 0.0), true)));
                let (doc, w) = insert(doc, sweep(s, ScrewStance::Across { at: len2(at) }, hand * 0.08, ScrewExtent::Turns(scl(0.3))));
                miss(&doc, w, hand * 0.08, 0.024)
            });
            show(what, r);
        }
    }
    assert_eq!(bad, 0);
}

fn faces(ev: &Evaluation<f64>, at: RecipeNodeId) -> Vec<(StableName, EntityKind)> {
    fixture::table(ev, at).iter().map(|(n, _)| (n.clone(), n.kind)).collect()
}
fn about(doc: &ProfileDoc, body: RecipeNodeId, name: &StableName) -> Result<Construction, String> {
    let read = fixture::out(doc, body);
    coincide::construction(doc, read, name, Tol::witness()).map(|c| coincide::axis_of(doc, &c)).map_err(|e| format!("{e:?}"))
}
fn show_all(what: &str, doc: &ProfileDoc, ev: &Evaluation<f64>, at: RecipeNodeId) {
    if let Some(e) = fixture::own_failure(ev, at) { eprintln!("== {what}: FAILED {e}"); return; }
    eprintln!("== {what} (node {at:?})");
    for (n, k) in faces(ev, at) {
        let a = about(doc, at, &n);
        let s = match &a { Ok(c) => match &c.origin { Origin::Pose(v, r) => format!("AXIS {v:?} {r:?} maps {:?}", c.maps), Origin::Minted(_) => "own".into(), }, Err(e) => e.clone() };
        if s != "own" || k == EntityKind::Face { eprintln!("  {k:?} {:?} -> {s}", n.path); }
    }
}
fn thread(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let low = 2.459e-3;
    let pts = [(3e-3, 0.0), (3e-3, 0.125 * P), (low, 0.4375 * P), (low, 0.6875 * P), (3e-3, P)];
    let (doc, s) = insert(doc, Node::Path(program(&pts, false)));
    insert(doc, sweep(s, ScrewStance::Around { axis: line(SketchAxis::Y, 0.0, 0.0, 0.0).into() }, P, ScrewExtent::Turns(scl(1.5))))
}

#[test]
fn p2_who_has_an_axis() {
    let (doc, rod) = thread(empty());
    show_all("rod", &doc, &eval(&doc), rod);
    // a round wire: one segment, two faces
    let (doc, c) = insert(empty(), Node::Profile(ProfileProgram { loops: vec![LoopProgram::circle(5e-3, 0.0, 5e-4).unwrap().into()], ids: vec![], on: None }));
    let (doc, w) = insert(doc, sweep(c, ScrewStance::Beside { axis: line(SketchAxis::Y, 0.0, 0.0, 0.0).into() }, 2e-3, ScrewExtent::Turns(scl(0.4))));
    show_all("round wire", &doc, &eval(&doc), w);
    let (doc, e) = insert(doc, Node::Extrude { profile: c.into(), distance: len(1e-3), slide: straight() });
    show_all("extrude", &doc, &eval(&doc), e);
    let (doc, path) = insert(doc, Node::Path(program(&[(0.0, 0.0), (0.02, 0.0)], false)));
    let (doc, ps) = insert(doc, Node::Sweep { section: c.into(), motion: SweepMotion::Path { path: path.into(), heading: ang(0.0) } });
    show_all("path sweep", &doc, &eval(&doc), ps);
    // a thread cut by a disc, and a block unioned on the cut
    let (doc, rod) = thread(empty());
    let half = program(&[(0.0, 0.9 * P), (4e-3, 0.9 * P), (4e-3, 2.0 * P), (0.0, 2.0 * P)], true);
    let (doc, p) = insert(doc, Node::Profile(half));
    let (doc, disc) = insert(doc, Node::Revolve { profile: p.into(), axis: line(SketchAxis::Y, 0.0, 0.0, 0.0).into(), angle: ang(TAU) });
    let (doc, cr) = fixture::place(doc, rod);
    let (doc, cd) = fixture::place(doc, disc);
    let (doc, cut) = insert(doc, Node::Subtract { from: cr.into(), tool: cd.into() });
    show_all("cut", &doc, &eval(&doc), cut);
    let (doc, far) = fixture::in_world(doc, Operand::output(disc, 0), &editor_core::test_support::shift([9e-3, 0.0, 0.0]));
    let (doc, un) = insert(doc, Node::Union { members: Bodies::spelled(vec![BodyRead::plain(cut.into()), BodyRead::plain(far.into())]) });
    show_all("union", &doc, &eval(&doc), un);
}

#[test]
fn p3_members_and_copies_are_told_apart() {
    // A family of twisted bars, each about an axis of its own index.
    let (doc, s) = insert(empty(), Node::Profile(program(&[(-4e-3, -4e-3), (4e-3, -4e-3), (4e-3, 4e-3), (-4e-3, 4e-3)], true)));
    let (doc, k) = fixture::index(doc, "k", 2);
    let x = Formula::mul(fixture::scalar_of(k), len(1e-3)).unwrap();
    let node = Node::Sweep { section: s.into(), motion: SweepMotion::Screw { stance: ScrewStance::Across { at: [x, len(0.0)] }, climb: len(0.08), extent: ScrewExtent::Turns(scl(0.1)) } };
    let (doc, fam) = insert(doc, node);
    let doc = fixture::yielded(doc, fam);
    let ev = eval(&doc);
    show_all("family", &doc, &ev, fam);
    let (doc, copies) = fixture::place_each(doc, fam);
    show_all("family placed", &doc, &eval(&doc), copies);
    // a row of one rod, and its mirror
    let (doc, rod) = thread(empty());
    let (doc, _k, row) = fixture::linear(doc, rod, [1.0, 0.0, 0.0], 9e-3, 2);
    show_all("row", &doc, &eval(&doc), row);
    let own = fixture::space(&doc, rod);
    for role in [editor_core::pose::PoseRole::Yz, editor_core::pose::PoseRole::Xy, editor_core::pose::PoseRole::Zx] {
        let r = std::panic::catch_unwind(|| insert(doc.clone(), Node::Mirror { body: Operand::output(rod, 0).into(), plane: editor_core::pose::RoleRead::through(Operand::Var(own), role) }));
        match r { Ok((doc, m)) => show_all(&format!("mirror {role:?}"), &doc, &eval(&doc), m), Err(_) => eprintln!("mirror {role:?} refused") }
    }
}
