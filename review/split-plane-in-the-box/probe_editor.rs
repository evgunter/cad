//! Review probes: where a split's plane is stored, seen from the editor.
#![allow(clippy::all, clippy::pedantic, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture::{desc, insert, len, plane_on_frame, slid, step};
use crate::m10_3_driver_interval::uniform;
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::*;
use editor_core::test_support::evaluate;
use geom::Surface;
use geom_core::Tol;

fn run(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness())
}
fn block(doc: ProfileDoc, a: f64, b: f64, h: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, sq) = insert(doc, Node::Profile(desc(vec![vec![(a, a), (b, a), (b, b), (a, b)]])));
    insert(doc, Node::Extrude { profile: sq.into(), distance: len(h), slide: editor_core::straight() })
}
fn cut(doc: ProfileDoc, body: RecipeNodeId, at: [f64; 3], n: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let tool = plane_on_frame(&doc, body, at, n);
    insert(doc, Node::Split { target: body.into(), tool })
}
/// The stored points of the cut faces of `split`, in each half's own frame.
fn cut_points(ev: &Evaluation<f64>, split: RecipeNodeId, n: [f64; 3]) -> Vec<[f64; 3]> {
    let Some(v) = ev.value(split) else { return vec![] };
    let ValuePayload::Split { above, below } = &v.payload else { panic!() };
    let l = (n[0]*n[0]+n[1]*n[1]+n[2]*n[2]).sqrt();
    [above, below].into_iter().filter_map(|s| match s { SplitSide::Body(b) => Some(b), _ => None }).flat_map(|b| {
        let b = b.holding();
        b.faces().filter_map(|(f, _)| match b.face_surface(f) {
            Ok(Surface::Plane { frame }) if ((frame.axis().x*n[0]+frame.axis().y*n[1]+frame.axis().z*n[2])/l).abs() > 1.0 - 1e-9 => { let o = frame.origin(); Some([o.x, o.y, o.z]) }
            _ => None }).collect::<Vec<_>>()
    }).collect()
}
fn said(e: Option<&NodeError>) -> String { e.map_or("no error".into(), |e| format!("{e:?}").chars().take(420).collect()) }

/// Two cuts of one plane whose x and y tie, tilted apart by a rounding.
#[test]
fn tied_planes_join() {
    for (t, tie) in [(0.0f64, true), (1e-15, true), (1e-13, true), (-1e-13, true), (0.0, false), (1e-15, false), (1e-13, false), (3e-13, false), (-1e-13, false)] {
        let doc = ProfileDoc::empty_derived("review-tie", Tol::witness());
        let (doc, a) = block(doc, 980.0, 990.0, 900.0);
        let b = a;
        let (n1, n2) = ([1.0 + 1e-13, 1.0, 0.5], if tie { [1.0 + t, 1.0 + 1e-13, 0.5] } else { [1.0 + 1e-13 + t.max(-9e-14), 1.0, 0.5] });
        let at = [985.0, 985.0, 890.0];
        let (doc, s1) = cut(doc, a, at, n1);
        let (doc, s2) = cut(doc, b, at, n2);
        let (doc, u) = insert(doc, Node::Union { members: Bodies::spelled(vec![
            Operand::output(s1, SplitHalf::Above.port()).into(), Operand::output(s2, SplitHalf::Below.port()).into()]) });
        let ev = run(&doc);
        println!("PROBE tie {tie} {t:e}: {:?} | {:?}", cut_points(&ev, s1, n1), cut_points(&ev, s2, n2));
        match ev.value(u).map(|v| &v.payload) {
            Some(ValuePayload::Boolean(BooleanValue::Body { body, .. })) => { let b = body.holding().finished(Tol::witness()).unwrap();
                println!("PROBE tie {tie} {t:e}: union volume {:.6} of 90000, faces {} (halves {:?})", topo::test_support::pinned_volume("u", &b, Tol::witness()).volume, b.faces().count(), cut_points(&ev, s1, n1).len()); }
            Some(_) => println!("PROBE tie {tie} {t:e}: another payload"),
            None => println!("PROBE tie {tie} {t:e}: refused {}", said(ev.node_error(u))),
        }
    }
}

/// The far block cut at 30 deg, then its halves slid.
#[test]
fn a_cut_half_moved_a_little() {
    let (s, c) = 30f64.to_radians().sin_cos();
    for by in [0.0, 1.0, 3.0, 5.0, 9.0] {
        let doc = ProfileDoc::empty_derived("review-move", Tol::witness());
        let (doc, a) = block(doc, 980.0, 990.0, 10.0);
        let (doc, s1) = cut(doc, a, [985.0, 985.0, 0.0], [c, s, 0.0]);
        let (doc, base) = block(doc, 0.0, 1.0, 1.0);
        let (doc, m) = slid(doc, Operand::Node(base), Operand::output(s1, SplitHalf::Above.port()), [by, by, 0.0]);
        let ev = run(&doc);
        println!("PROBE move {by}: points {:?}; moved: {}", cut_points(&ev, s1, [c, s, 0.0]), if ev.value(m).is_some() { "stands".into() } else { said(ev.node_error(m)) });
        // the same block, uncut, moved as far
        let doc = ProfileDoc::empty_derived("review-move-2", Tol::witness());
        let (doc, a) = block(doc, 980.0, 990.0, 10.0);
        let (doc, base) = block(doc, 0.0, 1.0, 1.0);
        let (doc, m) = slid(doc, Operand::Node(base), Operand::Node(a), [by, by, 0.0]);
        let ev = run(&doc);
        println!("PROBE move {by}: uncut: {}", if ev.value(m).is_some() { "stands".into() } else { said(ev.node_error(m)) });
    }
}

/// The far block, one corner toleranced, driven over its box.
#[test]
fn a_far_cut_over_a_box() {
    let (s, c) = 30f64.to_radians().sin_cos();
    for half in [1e-6, 1e-3, 1e-1] {
        let name = || VarName::from_static("w");
        let doc = ProfileDoc::empty_derived("review-box", Tol::witness());
        let (doc, _) = step(doc, DocEdit::DeclareVar { name: name(), def: VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length, value: 990.0, display_unit: UnitSym::canonical_for(Dimension::Length), distribution: Some(uniform(half)) }) });
        let mut outline = [(980.0, 980.0), (990.0, 980.0), (990.0, 990.0), (980.0, 990.0)].map(|(x, y)| [len(x), len(y)]);
        outline[2][0] = Formula::named(name(), Dimension::Length);
        let (doc, p) = insert(doc, Node::Profile(ProfileProgram { loops: vec![LoopProgram::polygon_expr(outline).into()], ids: Vec::new(), on: None }));
        let (doc, b) = insert(doc, Node::Extrude { profile: p.into(), distance: len(10.0), slide: editor_core::straight() });
        let (doc, _) = cut(doc, b, [985.0, 985.0, 0.0], [c, s, 0.0]);
        let v = drive(&doc, &analyzed_box(&doc, &AnalysisPolicy::default()), &DriveConfig { max_leaves: 32, ..DriveConfig::default() }, &Stop::default(), Tol::witness());
        match v { Ok(v) => println!("PROBE box ±{half:e}: {} certified, refused {:?}", v.certified().len(), v.refused().iter().map(|l| format!("{:?}", l.reason).chars().take(200).collect::<String>()).take(2).collect::<Vec<_>>()),
            Err(e) => println!("PROBE box ±{half:e}: {}", format!("{e:?}").chars().take(300).collect::<String>()) }
    }
}

/// A block modelled at the origin, placed far, and cut there.
#[test]
fn a_placed_block_cut() {
    let (s, c) = 30f64.to_radians().sin_cos();
    let doc = ProfileDoc::empty_derived("review-placed", Tol::witness());
    let (doc, a) = block(doc, 0.0, 10.0, 10.0);
    let (doc, base) = block(doc, 0.0, 1.0, 1.0);
    let (doc, m) = slid(doc, Operand::Node(base), Operand::Node(a), [980.0, 980.0, 0.0]);
    let (doc, s1) = cut(doc, m, [5.0, 5.0, 0.0], [c, s, 0.0]);
    let ev = run(&doc);
    println!("PROBE placed: {:?} {}", cut_points(&ev, s1, [c, s, 0.0]), said(ev.node_error(s1)));
    let (doc, s1) = cut(doc, m, [985.0, 985.0, 0.0], [c, s, 0.0]);
    let ev = run(&doc);
    println!("PROBE placed, world coords: {:?} {}", cut_points(&ev, s1, [c, s, 0.0]), said(ev.node_error(s1)));
}

/// One cut dragged 2 mm across the edge of the rule, its face asked of a wall.
#[test]
fn a_dragged_cut_answers() {
    let (s, c) = 30f64.to_radians().sin_cos();
    let tol = Tol::witness();
    for offset in [1154.699, 1154.701, 1154.703] {
        let ring = vec![(900.0, 740.0), (910.0, 740.0), (910.0, 750.0), (900.0, 750.0)];
        let doc = ProfileDoc::empty_derived("review-drag", tol);
        let (doc, sq) = insert(doc, Node::Profile(desc(vec![ring])));
        let (doc, b) = insert(doc, Node::Extrude { profile: sq.into(), distance: len(10.0), slide: editor_core::straight() });
        let x = (offset - 745.0 * s) / c;
        let (doc, split) = cut(doc, b, [x, 745.0, 0.0], [c, s, 0.0]);
        let ev = run(&doc);
        let half = doc.output(split, SplitHalf::Above.port()).unwrap();
        let faces = editor_core::all_faces(&ev, half);
        let find = |n: [f64; 3], at: Option<f64>| faces.iter().find(|name| editor_core::face_frame(&ev, half, name).is_ok_and(|p| {
            let a = p.axis * p.sense.signed(1.0);
            (a.x * n[0] + a.y * n[1] + a.z * n[2] - 1.0).abs() < 1e-9 && at.is_none_or(|y| (p.origin.y - y).abs() < 1e-9) })).unwrap().clone();
        let (face, wall) = (find([-c, -s, 0.0], None), find([0.0, 1.0, 0.0], Some(750.0)));
        let o = editor_core::face_frame(&ev, half, &face).unwrap().origin;
        let every = Selector::of(NamePat::of_kind(EntityKind::Face));
        let said: Vec<_> = [(Cmp::Less, "inside"), (Cmp::Approx, "on"), (Cmp::Greater, "outside")].into_iter().filter(|(cmp, _)|
            select_where(&ev, half, &every, &[GeomPred::PlaneDistance { face: wall.clone(), cmp: *cmp, value: len(0.0) }], &VarEnv::default(), tol).unwrap().contains(&face)).map(|(_, w)| w).collect();
        println!("PROBE drag {offset}: face at ({:.3}, {:.3}, {:.3}), against the wall y=750: {said:?}", o.x, o.y, o.z);
    }
}
