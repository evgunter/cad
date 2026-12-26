//! TEMP profiling harness.
#![allow(warnings, clippy::all)]
mod fixture {
    use editor_core::*; use geom_core::Tol;
    pub fn insert(doc: ProfileDoc, node: AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
        let a = doc.apply(&DocEdit::InsertNode { node: Box::new(node), fresh: Vec::new() }, Tol::witness()).unwrap();
        let (doc, id) = (a.doc, a.record.minted.unwrap());
        let joins = matches!(doc.node(id), Some(Node::Place { .. })) && doc.node_space(id) == Some(VarId::WORLD);
        (if joins { test_support::assemble_world_copies(doc, Tol::witness()) } else { doc }, id)
    }
    pub use editor_core::test_support::{len, len2, scl};
    pub fn slid(doc: ProfileDoc, t: RecipeNodeId, b: RecipeNodeId, by: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
        test_support::against(doc, t, b, &Frame::translation(by), Tol::witness())
    }
    pub fn rest_all(doc: ProfileDoc, rod: RecipeNodeId, plate: RecipeNodeId) -> ProfileDoc {
        let (doc, rod) = insert(doc, Node::place(BodyRead::plain(Operand::Node(rod)), Operand::Var(VarId::WORLD), stand().bundle()));
        let (doc, _) = test_support::against(doc, rod, plate, &Frame::translation([0.0, 0.0, -5e-3]), Tol::witness());
        test_support::assemble_world_copies(doc, Tol::witness())
    }
    pub fn place_all(doc: ProfileDoc, bodies: &[RecipeNodeId]) -> ProfileDoc {
        bodies.iter().fold(doc, |doc, &b| insert(doc, Node::place(BodyRead::plain(Operand::Node(b)), Operand::Var(VarId::WORLD), stand().bundle())).0)
    }
}
use editor_core::*;
use fixture::{insert, len, len2, scl};
use geom_core::Tol;
use std::time::Instant;
const P: f64 = 1.0e-3;
const R: f64 = 3.0e-3;
const DEPTH: f64 = 0.541_265_877e-3;
fn program(points: &[(f64, f64)], closed: bool) -> ProfileProgram<Formula> {
    let mut steps = vec![ProgramStep::At(len2([points[0].0, points[0].1]))];
    for &(x, y) in &points[1..] {
        steps.push(ProgramStep::LineTo(ProgramTarget::Point(len2([x, y]))));
    }
    if closed { steps.push(ProgramStep::LineTo(ProgramTarget::Start)); }
    ProfileProgram { loops: vec![LoopProgram::Chain(steps)], ids: Vec::new(), on: None }
}
fn rod(turns: f64) -> (ProfileDoc, RecipeNodeId) {
    let low = R - DEPTH;
    let m6 = [(R, 0.0), (R, 0.125 * P), (low, 0.4375 * P), (low, 0.6875 * P), (R, P)];
    let doc = ProfileDoc::empty_derived("zz", Tol::witness());
    let (doc, section) = insert(doc, Node::Path(program(&m6, false)));
    let still = Formula::zero(Dimension::Angle);
    let axis = Pose2Def::moved(SketchAxis::Y, [len(0.0), len(0.0)], still).into();
    insert(doc, Node::Sweep { section: section.into(), motion: SweepMotion::Screw {
        stance: ScrewStance::Around { axis }, climb: len(P), turns: scl(turns) } })
}
fn plate(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let r = program(&[(-5e-3, -2e-3), (5e-3, -2e-3), (5e-3, 0.0), (-5e-3, 0.0)], true);
    let (doc, p) = insert(doc, Node::Profile(r));
    insert(doc, Node::Extrude { profile: p.into(), distance: len(10e-3) })
}
fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    evaluate::<f64>(doc, None, &CancelToken::new(), &EvalOptions::default(), Tol::witness())
}
fn words(p: &Proof) -> String {
    match p { Proof::Structural(r) => format!("{r:?}"),
        Proof::Unproven { residual, recourse } => format!("unproven/{:?}/{recourse:?}", residual.replay) }
}
fn prove(doc: &ProfileDoc, n: RecipeNodeId, rows: &[NamedCoincidence]) -> Vec<Proof> {
    coincide::prove(doc, &[(n, rows)], None, Tol::witness(), &Stop::default()).unwrap().pop().unwrap()
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let turns: f64 = a[2].parse().unwrap();
    let (doc, screw) = if a.get(3).is_some() {
        let (doc, p) = insert(ProfileDoc::empty_derived("zz", Tol::witness()), Node::Profile(program(&[(-3e-3, 0.0), (3e-3, 0.0), (3e-3, 4e-3), (-3e-3, 4e-3)], true)));
        insert(doc, Node::Extrude { profile: p.into(), distance: len(3e-3) })
    } else { rod(turns) };
    let t0 = Instant::now();
    let ev = eval(&doc);
    println!("{turns} f64 build {:?}", t0.elapsed());
    match a[1].as_str() {
        "union" => {
            let (doc, b) = plate(doc);
            let (doc, b) = fixture::slid(doc, screw, b, [0.0, 0.0, -5e-3]);
            let (doc, u) = insert(doc, Node::Union { members: Bodies::spelled(vec![screw.into(), b.into()]) });
            let t0 = Instant::now();
            let ev = eval(&doc);
            println!("{turns} union f64 {:?}", t0.elapsed());
            let Some(v) = ev.value(u) else { panic!("{:?}", ev.node_error(u)) };
            let rows = v.coincidences.to_vec();
            let t0 = Instant::now();
            let p = prove(&doc, u, &rows);
            println!("{turns} union door {:?}", t0.elapsed());
            for (r, p) in rows.iter().zip(&p) { println!("ROW {:?} {:?} {}", r.relation, r.site, words(p)); }
        }
        "rest" => {
            let (doc, b) = plate(doc);
            let doc = fixture::rest_all(doc, screw, b);
            let t0 = Instant::now();
            let ev = eval(&doc);
            println!("{turns} rest f64 {:?}", t0.elapsed());
            let t0 = Instant::now();
            let product = product_recorded(&doc, &ev, Tol::witness()).unwrap();
            println!("{turns} product {:?}", t0.elapsed());
            println!("CENSUS {}: {:?}", product.census.len(), product.census.first());
            for c in product.census.iter() { println!("  F {}", format!("{c:?}").chars().take(700).collect::<String>()); }
            for a in &product.assembles { println!("ASM {}", match &a.gather { Ok(g) => format!("ok {}", g.coincidences.len()), Err(e) => format!("{e:?}") }); }
            for (n, _) in ev.stands() { if let Some(e) = ev.node_error(n) { println!("FAIL {n:?} {:?}", e.kind); } if let Some(v) = ev.value(n) { println!("VAL {} rows {}", n.0.ordinal(), v.coincidences.len()); } }
            for r in product.coincidences.iter().chain(product.assembles.iter().filter_map(|a| a.gather.as_ref().ok()).flat_map(|g| g.coincidences.iter())) {
                let t0 = Instant::now();
                let p = prove(&doc, r.copies.0.node, std::slice::from_ref(&r.row));
                println!("ROW {:?} {:?} {} {:?}", r.row.relation, r.row.site, words(&p[0]), t0.elapsed());
            }
            let cfg = ChecksConfig { connectedness: Advisory::Off, at_rest: Severity::Off,
                unproven_coincidence: Advisory::Warn, unused: Advisory::Off };
            let t0 = Instant::now();
            let f = run_checks(&doc, &ev, &cfg, &Stop::default(), Tol::witness()).unwrap();
            println!("{turns} rest check {:?} {}", t0.elapsed(), f.findings.len());
        }
        "door" => {
            // The row the census would record, asked of the door as it stands.
            let (doc, b) = plate(doc);
            let doc = fixture::rest_all(doc, screw, b);
            let ev = eval(&doc);
            let copies: Vec<RecipeNodeId> = doc.placements().into_iter().collect();
            let cell = |copy: RecipeNodeId, body: RecipeNodeId, want: &dyn Fn(&StableName) -> bool| {
                let out = doc.output(copy, 0).unwrap();
                let name = ev.table_at(copy).unwrap().iter().map(|(n, _)| n.clone()).find(|n| want(n)).unwrap();
                NamedCell::Entity { input: out, name }
            };
            let cap = |n: &StableName| matches!(n.path.last(), Some(RoleSeg::Cap(CapEnd::Start))) && n.kind == EntityKind::Face;
            let mut row = NamedCoincidence {
                cells: vec![cell(copies[0], screw, &cap), cell(copies[1], b, &cap)],
                origin: RowOrigin::Node, relation: topo::Relation::SameOpposite, site: topo::DecisionSite::CensusAtRest,
                margin: geom_core::MarginDiag::value(0.0), discharge: topo::Discharge::Numeric };
            // The plate's top is its third leg's wall.
            let walls: Vec<StableName> = ev.table_at(copies[1]).unwrap().iter().map(|(n, _)| n.clone())
                .filter(|n| n.kind == EntityKind::Face).collect();
            for w in &walls {
                let NamedCell::Entity { name, .. } = &mut row.cells[1] else { unreachable!() };
                *name = w.clone();
                let t0 = Instant::now();
                let p = prove(&doc, copies[0], std::slice::from_ref(&row));
                println!("{turns} door {:?} {}", t0.elapsed(), words(&p[0]).chars().take(90).collect::<String>());
                if a.get(4).is_none() { break; }
            }
        }
        _ => {}
    }
}
