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
        let s = match &a { Ok(c) => match &c.origin { Origin::Pose(v, r) => format!("AXIS {v:?} {r:?} maps {:?}", c.maps), Origin::Minted(_) => "own".into(), other => format!("{other:?}") }, Err(e) => e.clone() };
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
    let (doc, un) = insert(doc, Node::Union { members: Bodies::spelled(vec![BodyRead::plain(Operand::from(cut)), BodyRead::plain(Operand::from(far))]) });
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
    let whole = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| ev.named_outputs(fam).len()));
    eprintln!("a family of screws read whole: {:?}", whole.map_err(|_| "PANICS"));
    let (doc, copies) = fixture::place_each(doc, fam);
    let ev = eval(&doc);
    if fixture::own_failure(&ev, copies).is_none() { show_all("family placed", &doc, &ev, copies); }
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

/// A section drawn on a frame turned and moved in the world, in the stances a
/// profile has: the axis output is as far from every corner as was drawn, at both ends.
#[test]
fn p4_on_a_turned_and_moved_frame() {
    let mut bad = 0;
    for hand in [1.0, -1.0] {
        for across in [false, true] {
            let doc = empty();
            let at = [(Coord::slide(TargetAxis::X), len(0.31)), (Coord::slide(TargetAxis::Y), len(-0.17)), (Coord::spin(TargetAxis::X), ang(0.7)), (Coord::spin(TargetAxis::Z), ang(-0.4))];
            let bundle = Placed::of(&doc, Vec::new(), at.to_vec()).bundle();
            let (doc, datum) = insert(doc, Node::datum(Operand::Var(VarId::WORLD), bundle));
            let turned = Operand::output(datum, 0);
            let mut prog = program(&[(4.5e-3, -5e-4), (5.5e-3, -5e-4), (5.5e-3, 5e-4), (4.5e-3, 5e-4)], true);
            prog.on = Some(DrawnOn { frame: turned, faces: Vec::new() });
            let (doc, s) = insert(doc, Node::Profile(prog));
            let (stance, climb, at) = if across {
                (ScrewStance::Across { at: len2([1e-3, 2e-3]) }, 0.08 * hand, (1e-3, 2e-3))
            } else {
                (ScrewStance::Beside { axis: line(SketchAxis::Y, 0.3e-3, 0.0, 0.2).into() }, 2e-3 * hand, (0.3e-3, 0.0))
            };
            let (doc, w) = insert(doc, sweep(s, stance, climb, ScrewExtent::Turns(scl(0.3))));
            let ev = eval(&doc);
            if let Some(e) = fixture::own_failure(&ev, w) { eprintln!("hand {hand} across {across}: {e}"); bad += 1; continue; }
            let axis = Operand::output(w, 1);
            let corners: Vec<StableName> = fixture::table(&ev, w).iter().map(|(n, _)| n.clone()).filter(|n| matches!(n.path.as_slice(), [RoleSeg::CapVertex(..)])).collect();
            let mut d = doc; let mut ms = vec![];
            for c in &corners {
                let (n, r) = fixture::step(d, DocEdit::InsertNode { node: Box::new(Node::Measure { primitive: MeasurePrimitive::Distance { a: axis.clone(), b: Operand::select(Operand::output(w, 0), vec![c.clone()]) } }), fresh: Vec::new() });
                d = n; ms.push((c.clone(), r.unwrap()));
            }
            let ev = eval(&d);
            let mut got: Vec<(String, f64)> = ms.iter().map(|(c, m)| (format!("{:?}", c.path), match &ev.value(*m).unwrap_or_else(|| panic!("{:?}", fixture::own_failure(&ev, *m).map(|e| e.to_string()))).payload { ValuePayload::Measure { value, .. } => *value, _ => f64::NAN })).collect();
            got.sort_by(|a, b| a.1.total_cmp(&b.1));
            let u = (-(0.2f64).sin(), (0.2f64).cos());
            let mut want: Vec<f64> = [(4.5e-3, -5e-4), (5.5e-3, -5e-4), (5.5e-3, 5e-4), (4.5e-3, 5e-4)].iter().map(|&(x, y): &(f64, f64)| {
                let (dx, dy) = (x - at.0, y - at.1);
                if across { dx.hypot(dy) } else { (dx * u.1 - dy * u.0).abs() }
            }).flat_map(|v| [v, v]).collect();
            want.sort_by(f64::total_cmp);
            let off = got.iter().zip(&want).map(|(g, w)| (g.1 - w).abs()).fold(0.0, f64::max);
            eprintln!("hand {hand} across {across}: worst {off:e} of {} corners", got.len());
            if off > 5e-9 || got.len() != 8 { bad += 1; eprintln!("  BAD {got:?} want {want:?}"); }
        }
    }
    assert_eq!(bad, 0);
}

fn with_disc(axis: Pose2Def<Formula>) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, RecipeNodeId, RecipeNodeId) {
    let low = 2.459e-3;
    let pts = [(3e-3, 0.0), (3e-3, 0.125 * P), (low, 0.4375 * P), (low, 0.6875 * P), (3e-3, P)];
    let (doc, s) = insert(empty(), Node::Path(program(&pts, false)));
    let (doc, rod) = insert(doc, sweep(s, ScrewStance::Around { axis: axis.into() }, P, ScrewExtent::Length(len(1.5 * P))));
    let half = program(&[(7e-3, 0.9 * P), (12e-3, 0.9 * P), (12e-3, 2.0 * P), (7e-3, 2.0 * P)], true);
    let (doc, p) = insert(doc, Node::Profile(half));
    let (doc, disc) = insert(doc, Node::Revolve { profile: p.into(), axis: line(SketchAxis::Y, 7e-3, 0.0, 0.0).into(), angle: ang(TAU) });
    let space = doc.operand_space(&Operand::output(rod, 0)).unwrap();
    let placed = Placed { mates: vec![fixture::same(Operand::output(disc, 1), Operand::output(rod, 1))],
        values: vec![(Coord::SLIDE, Formula::zero(Dimension::Length)), (Coord::SPIN, Formula::zero(Dimension::Angle))] };
    let (doc, copy) = insert(doc, Node::place(BodyRead::plain(Operand::output(disc, 0)), Operand::Var(space), placed.bundle()));
    let (doc, cut) = insert(doc, Node::Subtract { from: Operand::output(rod, 0).into(), tool: Operand::output(copy, 0).into() });
    (doc, s, rod, copy, cut)
}
fn vol(ev: &Evaluation<f64>, at: RecipeNodeId) -> f64 {
    if let Some(e) = fixture::own_failure(ev, at) { eprintln!("   fails: {e}"); return f64::NAN; }
    let tol = Tol::witness();
    let body = topo::test_support::finished("v", crate::corpus::body_of(ev, at), tol);
    topo::mass_properties(&body, tol, topo::test_support::pinned_resolution(tol)).unwrap().enclosure.volume
}
fn verts(ev: &Evaluation<f64>, at: RecipeNodeId) -> Vec<[u64; 3]> {
    if fixture::own_failure(ev, at).is_some() { return vec![] }
    let body = crate::corpus::body_of(ev, at);
    let t = fixture::table(ev, at);
    let mut v: Vec<_> = t.iter().filter(|(n, _)| n.kind == EntityKind::Vertex).map(|(n, _)| fixture::key_of(t, "v", n)).filter_map(|k| match k { EntityKey::Vertex(v) => Some(topo::readback::vertex_point(&body, v).unwrap()), _ => None }).map(|p| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()]).collect();
    v.sort(); v
}
/// The mated disc after an edit, over a prior run, stands where a fresh run puts it.
#[test]
fn p5_an_edit_over_a_prior_run_moves_what_reads_the_axis() {
    let (doc, _s, rod, copy, cut) = with_disc(line(SketchAxis::Y, 0.0, 0.0, 0.0));
    let ev = eval(&doc);
    eprintln!("cut {:e}", vol(&ev, cut));
    for (what, slot, value) in [
        ("slide x", SlotId::AxisLine(LineMove::SlideX), len(0.05e-3)),
        ("slide y", SlotId::AxisLine(LineMove::SlideY), len(0.4e-3)),
        ("length", SlotId::ScrewLength, len(1.7 * P)),
        ("climb", SlotId::Climb, len(-P)),
    ] {
        let d = fixture::step(doc.clone(), DocEdit::SetParam { node: rod, slot, value: SlotValue::Formula(value), fresh: vec![] }).0;
        let fresh = eval(&d);
        let memo = fixture::run_with_prior(&d, &ev);
        let back = load(&save(&d, Tol::witness()).unwrap(), Tol::witness()).unwrap();
        for at in [rod, copy, cut] {
            assert_eq!(verts(&fresh, at), verts(&memo, at), "{what} {at:?}");
            assert_eq!(verts(&fresh, at), verts(&eval(&back), at), "{what} {at:?} saved");
        }
        eprintln!("{what}: rod {:e} cut {:e} disc moved {}", vol(&fresh, rod), vol(&fresh, cut), verts(&fresh, copy) != verts(&ev, copy));
    }
}

/// Rows that two walls share an axis, asked of the door, and whether it proves them.
#[test]
fn p6_false_rows_of_one_axis() {
    let coax = |a: (VarId, StableName), b: (VarId, StableName)| NamedCoincidence {
        cells: vec![NamedCell::Entity { input: a.0, name: a.1 }, NamedCell::Entity { input: b.0, name: b.1 }],
        origin: RowOrigin::Node, relation: topo::Relation::Coaxial, site: topo::DecisionSite::CarrierLadder,
        margin: geom_core::MarginDiag::value(0.0), discharge: topo::Discharge::Numeric };
    let wall = |ev: &Evaluation<f64>, at| fixture::table(ev, at).iter().map(|(n, _)| n.clone()).filter(|n| n.kind == EntityKind::Face && format!("{:?}", n.path).contains("Lateral")).collect::<Vec<_>>();
    // Two rods, one about y and one a millimetre off; then on one written line.
    for dx in [1e-3, 0.0] {
        let (doc, a) = thread(empty());
        let low = 2.459e-3;
        let pts: Vec<_> = [(3e-3, 0.0), (3e-3, 0.125 * P), (low, 0.4375 * P), (low, 0.6875 * P), (3e-3, P)].iter().map(|&(r, y)| (r + dx, y)).collect();
        let (doc, s) = insert(doc, Node::Path(program(&pts, false)));
        let (doc, b) = insert(doc, sweep(s, ScrewStance::Around { axis: line(SketchAxis::Y, dx, 0.0, 0.0).into() }, P, ScrewExtent::Turns(scl(1.5))));
        let (doc, ca) = fixture::place(doc, a);
        let (doc, cb) = fixture::place(doc, b);
        let (doc, un) = insert(doc, Node::Union { members: Bodies::spelled(vec![BodyRead::plain(Operand::from(ca)), BodyRead::plain(Operand::from(cb))]) });
        let ev = eval(&doc);
        let rows = [coax((fixture::out(&doc, ca), wall(&ev, a)[0].clone()), (fixture::out(&doc, cb), wall(&ev, b)[0].clone()))];
        eprintln!("two rods {dx}: {:?}", crate::coincidence_door::proofs(&doc, un, &rows).iter().map(|p| matches!(p, Proof::Structural(_))).collect::<Vec<_>>());
    }
    // Two members of a row, and one member with itself.
    let (doc, rod) = thread(empty());
    let (doc, k, row) = fixture::linear(doc, rod, [1.0, 0.0, 0.0], 9e-3, 2);
    let ev = eval(&doc);
    let w = wall(&ev, rod)[0].clone();
    let whole = fixture::out(&doc, row); let (doc, un) = insert(doc, Node::Union { members: Bodies::Spelled(vec![editor_core::Spell::all(BodyRead::plain(Operand::Var(whole)))]) });
    let input = fixture::out(&doc, row);
    let at = |i| (input, fixture::in_copy(row, k, i, w.clone()));
    let p = crate::coincidence_door::proofs(&doc, un, &[coax(at(0), at(1)), coax(at(0), at(0))]);
    eprintln!("members 0-1, 0-0: {:?}", p.iter().map(|p| matches!(p, Proof::Structural(_))).collect::<Vec<_>>());
    assert!(!matches!(p[0], Proof::Structural(_)), "two members of a row stand nine millimetres apart");
}

fn coaxial(a: (VarId, StableName), b: (VarId, StableName)) -> NamedCoincidence {
    NamedCoincidence {
        cells: vec![NamedCell::Entity { input: a.0, name: a.1 }, NamedCell::Entity { input: b.0, name: b.1 }],
        origin: RowOrigin::Node, relation: topo::Relation::Coaxial, site: topo::DecisionSite::CarrierLadder,
        margin: geom_core::MarginDiag::value(0.0), discharge: topo::Discharge::Numeric }
}
fn walls(ev: &Evaluation<f64>, var: VarId) -> Vec<StableName> {
    ev.table(var).unwrap().iter().map(|(n, _)| n.clone()).filter(|n| n.kind == EntityKind::Face && format!("{:?}", n.path).contains("Lateral") || n.kind == EntityKind::Face && format!("{:?}", n.path).contains("Band")).collect()
}

/// A repeated bar whose axis moves with its index: member 0's axis is not member 1's.
#[test]
fn p7_a_repeated_screw_whose_axis_moves() {
    let (doc, s) = insert(empty(), Node::Profile(program(&[(-4e-3, -4e-3), (4e-3, -4e-3), (4e-3, 4e-3), (-4e-3, 4e-3)], true)));
    let (doc, k) = fixture::index(doc, "k", 2);
    let x = Formula::mul(fixture::scalar_of(k), len(1e-3)).unwrap();
    let (doc, fam) = insert(doc, Node::Sweep { section: s.into(), motion: SweepMotion::Screw { stance: ScrewStance::Across { at: [x, len(0.0)] }, climb: len(0.08), extent: ScrewExtent::Turns(scl(0.1)) } });
    let doc = fixture::yielded(doc, fam);
    let (doc, copies) = fixture::place_each(doc, fam);
    let whole = fixture::out(&doc, copies);
    let ev = eval(&doc);
    let w = walls(&ev, whole);
    let (doc, un) = insert(doc, Node::Union { members: Bodies::Spelled(vec![editor_core::Spell::all(BodyRead::plain(Operand::Var(whole)))]) });
    let of = |i: usize| (0..w.len()).filter(move |j| (j * 2 / 8) == i);
    for (i, j) in [(0, 0), (0, 1), (1, 1)] {
        let (a, b) = (of(i).next().unwrap(), of(j).next_back().unwrap());
        let p = crate::coincidence_door::proofs(&doc, un, &[coaxial((whole, w[a].clone()), (whole, w[b].clone()))]);
        let yes = matches!(p[0], Proof::Structural(_));
        eprintln!("bars {i}-{j}: {yes}   {:?} / {:?}", w[a].path, w[b].path);
        assert!(i == j || !yes, "two axes a millimetre apart");
    }
}

/// A rod with a block beside it, and its mirror across the block's far side.
#[test]
fn p8_a_rod_and_its_mirror_beside_it() {
    let (doc, rod) = thread(empty());
    let (doc, q) = insert(doc, Node::Profile(program(&[(5e-3, 0.0), (7e-3, 0.0), (7e-3, 1e-3), (5e-3, 1e-3)], true)));
    let (doc, block) = insert(doc, Node::Extrude { profile: q.into(), distance: len(1e-3), slide: straight() });
    let world = Operand::Var(VarId::WORLD);
    let _ = world;
    let (doc, a) = fixture::place(doc, rod);
    let (doc, b) = fixture::place(doc, block);
    let (doc, both) = insert(doc, Node::Union { members: Bodies::spelled(vec![BodyRead::plain(Operand::from(a)), BodyRead::plain(Operand::from(b))]) });
    let plane = fixture::plane_on(&doc, both, [7e-3, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (doc, image) = insert(doc, Node::Mirror { body: Operand::from(both).into(), plane });
    let (doc, un) = insert(doc, Node::Union { members: Bodies::spelled(vec![BodyRead::plain(Operand::from(both)), BodyRead::plain(Operand::from(image))]) });
    let ev = eval(&doc);
    let (bo, im) = (fixture::out(&doc, both), fixture::out(&doc, image));
    let (wb, wi) = (walls(&ev, bo), walls(&ev, im));
    let thread_of = |v: &Vec<StableName>| v.iter().filter(|n| format!("{n:?}").contains("ordinal: 24")).cloned().collect::<Vec<_>>();
    let (tb, ti) = (thread_of(&wb), thread_of(&wi));
    eprintln!("walls {} {} thread {} {}", wb.len(), wi.len(), tb.len(), ti.len());
    let p = crate::coincidence_door::proofs(&doc, un, &[coaxial((bo, tb[0].clone()), (im, ti[0].clone())), coaxial((bo, tb[0].clone()), (bo, tb[1].clone())), coaxial((im, ti[0].clone()), (im, ti[1].clone()))]);
    let yes: Vec<bool> = p.iter().map(|p| matches!(p, Proof::Structural(_))).collect();
    eprintln!("rod and image, rod's two walls, image's two walls: {yes:?}");
    assert!(!yes[0], "a rod and its image stand 14 mm apart");
}

/// p8 reduced. `ROW` 0 rod/image, 1 rod/rod, 2 image/image; `KIND` screw or revolve; `BLOCK` joins the block first.
#[test]
fn p9_mirror_reduced() {
    let get = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
    let (kind, row, block) = (get("KIND", "screw"), get("ROW", "0"), get("BLOCK", "0") == "1");
    let x: f64 = get("X", "7e-3").parse().unwrap();
    let (doc, rod) = if kind == "screw" { thread(empty()) } else {
        let (doc, s) = insert(empty(), Node::Profile(program(&[(1e-3, 0.0), (3e-3, 0.0), (3e-3, 1e-3), (1e-3, 1e-3)], true)));
        insert(doc, Node::Revolve { profile: s.into(), axis: line(SketchAxis::Y, 0.0, 0.0, 0.0).into() , angle: ang(get("ANGLE", "1.0").parse().unwrap()) })
    };
    let (doc, a) = fixture::place(doc, rod);
    let (doc, both) = if block {
        let (doc, q) = insert(doc, Node::Profile(program(&[(5e-3, 0.0), (x, 0.0), (x, 1e-3), (5e-3, 1e-3)], true)));
        let (doc, e) = insert(doc, Node::Extrude { profile: q.into(), distance: len(1e-3), slide: straight() });
        let (doc, b) = fixture::place(doc, e);
        insert(doc, Node::Union { members: Bodies::spelled(vec![BodyRead::plain(Operand::from(a)), BodyRead::plain(Operand::from(b))]) })
    } else { (doc, a) };
    if !block { panic!("BLOCK=1 only") }
    let plane = fixture::plane_on(&doc, both, [x, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (doc, image) = insert(doc, Node::Mirror { body: Operand::from(both).into(), plane });
    let (doc, un) = insert(doc, Node::Union { members: Bodies::spelled(vec![BodyRead::plain(Operand::from(both)), BodyRead::plain(Operand::from(image))]) });
    let t = std::time::Instant::now();
    let ev = eval(&doc);
    eprintln!("evaluated in {:?}", t.elapsed());
    let (bo, im) = (fixture::out(&doc, both), fixture::out(&doc, image));
    let of = |v: VarId| walls(&ev, v).into_iter().filter(|n| format!("{n:?}").contains(&format!("{:?}", rod))).collect::<Vec<_>>();
    let (tb, ti) = (of(bo), of(im));
    let r = match row.as_str() { "0" => coaxial((bo, tb[0].clone()), (im, ti[0].clone())), "1" => coaxial((bo, tb[0].clone()), (bo, tb[1].clone())), _ => coaxial((im, ti[0].clone()), (im, ti[1].clone())) };
    let t = std::time::Instant::now();
    let p = crate::coincidence_door::proofs(&doc, if get("AT", "un") == "un" { un } else { image }, &[r]);
    eprintln!("RESULT {kind} row {row} block {block} x {x}: proved {} in {:?}", matches!(p[0], Proof::Structural(_)), t.elapsed());
}
