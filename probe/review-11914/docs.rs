//! Two towers (or one block) trimmed by boxes that touch near a tower's wall,
//! as an assembly and as a list; and the seat over a box of places.
use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use editor_core::test_support::{against, axes_at, evaluate, len};
use editor_core::{BodyRead, BooleanValue, CancelToken, Dimension, DocEdit, EvalOptions, Formula, FreeVar, LoopProgram, Node,
    Operand, ProfileDoc, ProfileProgram, RecipeNodeId, UnitSym, ValuePayload, VarName, names::{EntityKey, Entry}};
use geom_core::Tol;
fn t() -> Tol { Tol::witness() }
fn step(doc: ProfileDoc, e: DocEdit<ProfileProgram>) -> (ProfileDoc, Option<RecipeNodeId>) { let a = doc.apply(&e, t()).unwrap(); (a.doc, a.record.minted) }
fn insert(doc: ProfileDoc, node: editor_core::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
    let (d, m) = step(doc, DocEdit::InsertNode { node: Box::new(node), fresh: vec![] }); (d, m.unwrap())
}
type Outline = Vec<[Formula; 2]>;
fn pts(v: &[(f64, f64)]) -> Outline { v.iter().map(|&(x, y)| [len(x), len(y)]).collect() }
fn extrude(doc: ProfileDoc, o: Outline, by: f64) -> (ProfileDoc, RecipeNodeId) {
    let p = LoopProgram::polygon_expr(o);
    let (doc, profile) = insert(doc, Node::Profile(ProfileProgram { loops: vec![p.into()], ids: vec![], on: None }));
    insert(doc, Node::Extrude { profile: profile.into(), distance: len(by), slide: editor_core::straight() })
}
fn over(a: Formula, b: Formula) -> Outline { vec![[a.clone(), len(1.0)], [b.clone(), len(1.0)], [b, len(3.0)], [a, len(3.0)]] }
/// `seats`: where one box ends and the next begins; `half` a spread on the first.
fn doc(part: &[(f64, f64)], seats: &[f64], assembled: bool, swapped: bool, half: Option<f64>) -> (ProfileDoc, Vec<RecipeNodeId>, RecipeNodeId) {
    let mut d = ProfileDoc::empty_derived("towers", t());
    let mut ends: Vec<Formula> = std::iter::once(-1.0).chain(seats.iter().copied()).chain([6.0]).map(len).collect();
    if let Some(h) = half {
        let name = || VarName::new("w").unwrap();
        d = step(d, DocEdit::DeclareVar { name: name(), def: editor_core::VarDecl::Free(FreeVar::Continuous {
            dim: Dimension::Length, value: seats[0], display_unit: UnitSym::canonical_for(Dimension::Length),
            distribution: Some(editor_core::Distribution::Uniform { lo: -h, hi: h }) }) }).0;
        ends[1] = Formula::named(name(), Dimension::Length);
    }
    let (mut d, part) = extrude(d, pts(part), 2.0);
    let ahead = axes_at([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let mut boxes = vec![];
    for w in ends.windows(2) {
        let (e, b) = extrude(d, over(w[0].clone(), w[1].clone()), 4.0);
        let (e, b) = against(e, part, b, &ahead, t());
        d = e; boxes.push(b);
    }
    let mut listed = boxes.clone();
    if swapped { listed.reverse(); }
    let members = editor_core::Bodies::spelled(listed.iter().map(|&n| BodyRead::plain(Operand::output(n, 0))).collect());
    let (d, tool) = if assembled { let (d, all) = insert(d, Node::Assemble { members }); (d, all.into()) } else { (d, members) };
    let (d, cut) = insert(d, Node::Subtract { from: part.into(), tool });
    (d, boxes, cut)
}
fn read(d: &ProfileDoc, boxes: &[RecipeNodeId], cut: RecipeNodeId) -> String {
    let ev = evaluate::<f64>(d, None, &CancelToken::new(), &EvalOptions::default(), t());
    let Some(v) = ev.value(cut) else {
        let e = format!("{:?}", ev.node_error(cut)); let keys = ["HoldingsUnread", "SharedRim", "FusedToolEdge", "ChordOffRim", "Escalated", "ToolFuseRefused", "Meeting", "Senses", "Placement"];
        return format!("REFUSED {:?} {}", keys.iter().filter(|k| e.contains(**k)).collect::<Vec<_>>(), e.chars().take(170).collect::<String>()); };
    let body = match &v.payload { ValuePayload::Boolean(BooleanValue::Body { body, .. }) => body.body(), _ => return "no body".into() };
    let table = ev.table_at(cut).unwrap();
    let mut out = vec![]; let mut n = 0;
    for (name, e) in table.iter() {
        n += 1;
        let ks: Vec<(EntityKey, bool)> = match e { Entry::Unique(h) => vec![(h.key, false)], _ => vec![] };
        for (k, _) in ks { if let EntityKey::Face(f) = k {
            let at: Vec<_> = body.loop_vertices(body.get_face(f).unwrap().outer).unwrap().into_iter().map(|v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap()).collect();
            if at.iter().all(|p| (p.y - 1.0).abs() < 1e-7) {
                let lo = at.iter().map(|p| p.x).fold(9., f64::min);
                let s = format!("{name:?}");
                let cited: Vec<usize> = boxes.iter().enumerate().filter(|(_, b)| ev.table_at(**b).unwrap().iter().any(|(m, _)| s.contains(&format!("{m:?}")))).map(|(i, _)| i).collect();
                out.push(format!("top@{lo:.2}:{cited:?}"));
            }
        } }
    }
    out.sort();
    format!("ok names={n} {out:?}")
}
fn quiet<R>(f: impl FnOnce() -> R) -> Result<R, String> {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)).map_err(|e| format!("PANIC {}", e.downcast_ref::<String>().cloned().or(e.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default().chars().take(200).collect::<String>()))
}
const TOWERS: [(f64, f64); 8] = [(0.0, 0.0), (5.0, 0.0), (5.0, 1.5), (3.0, 1.5), (3.0, 0.5), (2.0, 0.5), (2.0, 1.5), (0.0, 1.5)];
fn main() { std::panic::set_hook(Box::new(|_| {}));
    let which = std::env::args().nth(1).unwrap_or("near".into());
    let eps = t().eps();
    if which == "near" {
        for w in [0.0, 0.5, 1.5, 3.0, 9.0, 11.0, 100.0] {
            for sign in [1.0, -1.0] {
                for assembled in [true, false] { for swapped in [false, true] {
                    let (d, b, c) = doc(&TOWERS, &[2.0 + sign * w * eps], assembled, swapped, None);
                    let r = quiet(|| read(&d, &b, c)).unwrap_or_else(|e| e);
                    println!("seat 2.0{:+.1}eps {} swap={swapped}: {r}", sign * w, if assembled { "ASSEMBLY" } else { "LIST    " });
                } }
            }
        }
        // Three boxes, the middle one's far seat near the wall.
        for w in [3.0, -3.0] { for assembled in [true, false] { if std::env::var("ONLY").is_ok_and(|o| (o == "a") != assembled) { continue; }
            let (d, b, c) = doc(&TOWERS, &[1.0, 3.0 + w * eps], assembled, false, None);
            println!("three, seat 3.0{w:+}eps assembled={assembled}: {}", quiet(|| read(&d, &b, c)).unwrap_or_else(|e| e));
        } }
    } else if which == "rand" {
        rand(std::env::args().nth(2).unwrap().parse().unwrap(), std::env::args().nth(3).unwrap().parse().unwrap());
    } else {
        let arg = |i: usize| std::env::args().nth(i).unwrap();
        if which == "say" { let (d, _, c) = doc(&TOWERS, &[2.0 + 3.0 * eps], arg(2) == "a", false, None); let ev = evaluate::<f64>(&d, None, &CancelToken::new(), &EvalOptions::default(), t()); println!("{}", ev.node_error(c).map(|e| e.kind.to_string()).unwrap_or("builds".into())); return; }
        for at in [arg(2).parse::<f64>().unwrap()] { for half in [arg(3).parse::<f64>().unwrap()] { for assembled in [true, false] { if std::env::var("ONLY").is_ok_and(|o| (o == "a") != assembled) { continue; }
            let (d, b, c) = doc(&TOWERS, &[at], assembled, false, Some(half));
            let _ = (&b, c);
            let s = std::time::Instant::now();
            let r = quiet(|| match drive(&d, &analyzed_box(&d, &AnalysisPolicy::default()), &DriveConfig { max_leaves: std::env::var("LEAVES").ok().and_then(|v| v.parse().ok()).unwrap_or(32), ..DriveConfig::default() }, &editor_core::Stop::default(), t()) {
                Ok(v) => { let why: std::collections::BTreeMap<String, usize> = v.refused().iter().map(|l| format!("{:?}", l.reason).chars().take(260).collect::<String>()).fold(Default::default(), |mut m, k| { *m.entry(k).or_default() += 1; m });
                    format!("certified {} refused {} {:?}", v.certified().len(), v.refused().len(), why.iter().next()) }
                Err(e) => format!("drive refused {:.200}", format!("{e:?}")) }).unwrap_or_else(|e| e);
            println!("BOX seat {at}±{half:e} assembled={assembled} {:.1}s: {r}", s.elapsed().as_secs_f64());
        } } }
    }
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9); z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB); z ^ (z >> 31) }
    fn n(&mut self, n: usize) -> usize { (self.next() % n as u64) as usize }
}
fn rect(x: [f64; 2], y: [f64; 2]) -> Vec<(f64, f64)> { vec![(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])] }
/// One order's outcome: a class, and the names with where each stands.
fn outcome(prisms: &[(Vec<(f64, f64)>, [f64; 2])], block: &(Vec<(f64, f64)>, [f64; 2]), order: &[usize]) -> (String, Vec<String>) {
    let r = quiet(|| {
        let mut d = ProfileDoc::empty_derived("rand", t());
        let mut made = vec![];
        let (e, base) = extrude(d, pts(&block.0), block.1[1] - block.1[0]); d = e;
        for (o, z) in prisms {
            let (e, b) = extrude(d, pts(o), z[1] - z[0]);
            let (e, b) = against(e, base, b, &axes_at([0., 0., z[0] - block.1[0]], [1., 0., 0.], [0., 1., 0.]), t());
            d = e; made.push(b);
        }
        let members = editor_core::Bodies::spelled(order.iter().map(|&i| BodyRead::plain(Operand::output(made[i], 0))).collect());
        let (d, all) = insert(d, Node::Assemble { members });
        let (d, cut) = insert(d, Node::Subtract { from: base.into(), tool: all.into() });
        let ev = evaluate::<f64>(&d, None, &CancelToken::new(), &EvalOptions::default(), t());
        let Some(v) = ev.value(cut) else {
            let k = ev.node_error(cut).map(|e| e.kind.to_string()).unwrap_or("no error".into());
            let tail: String = k.chars().filter(|c| !c.is_ascii_digit()).collect();
            return (format!("REFUSED {}", tail.chars().rev().take(150).collect::<String>().chars().rev().collect::<String>()), vec![]);
        };
        let ValuePayload::Boolean(BooleanValue::Body { body, .. }) = &v.payload else { return ("empty".into(), vec![]) };
        let body = body.body(); let mut names = vec![];
        for (name, e) in ev.table_at(cut).unwrap().iter() {
            let at = |v| { let p = *body.get_point(body.get_vertex(v).unwrap().point).unwrap(); format!("{:.2},{:.2},{:.2}", p.x, p.y, p.z) };
            let place = match e { Entry::Unique(h) => match h.key {
                EntityKey::Face(f) => { let mut a: Vec<_> = body.loop_vertices(body.get_face(f).unwrap().outer).unwrap().into_iter().map(at).collect(); a.sort(); format!("F {a:?}") }
                EntityKey::Edge(e) => { let (a, b) = body.edge_vertices(e).unwrap(); let mut a = vec![at(a), at(b)]; a.sort(); format!("E {a:?}") }
                EntityKey::Vertex(v) => format!("V {}", at(v)), _ => continue }, _ => "TIED".into() };
            names.push(format!("{place} = {name:?}"));
        }
        names.sort();
        ("ok".into(), names)
    });
    r.unwrap_or_else(|e| (e.chars().filter(|c| !c.is_ascii_digit()).take(140).collect(), vec![]))
}
/// Prisms in two layers whose walls run flush, less from a block: every order.
fn rand(from: u64, n: u64) {
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for seed in from..from + n {
        let mut r = Rng(seed ^ 0xabcdef);
        let c = [0.0, 0.2, 0.5, 1.0]; let (a, b) = (c[1 + r.n(2)], c[1 + r.n(2)]);
        let ell = vec![(0., 0.), (1., 0.), (1., b), (a, b), (a, 1.), (0., 1.)];
        let mut ps = match r.n(4) {
            0 => vec![(rect([0., 1.], [0., b]), [0., 1.]), (rect([0., a], [b, 1.]), [0., 1.]), (ell, [1., 2.])],
            1 => vec![(rect([0., a], [0., 1.]), [0., 1.]), (rect([a, 1.], [0., 1.]), [0., [1., 2.][r.n(2)]]), (rect([0., a], [0., [b, 1.][r.n(2)]]), [1., 2.])],
            2 => vec![(rect([0., 1.], [0., b]), [0., 1.]), (rect([0., a], [b, 1.]), [0., 1.]), (rect([0., 1.], [0., b]), [1., 2.]), (rect([0., a], [b, 1.]), [1., 2.])],
            _ => vec![(ell, [0., 1.]), (rect([a, 1.], [b, 1.]), [0., 1.]), (rect([0., [a, 1.][r.n(2)]], [0., 1.]), [1., 2.])],
        };
        if ps.len() == 4 && r.n(2) == 0 { ps.pop(); }
        let lo = [-0.2, 0.1, 0.3][r.n(3)]; let hi = [0.4, 0.8, 1.2][r.n(3)];
        let (l2, h2) = ([-0.2, 0.1, 0.3][r.n(3)], [0.6, 0.8, 1.2][r.n(3)]);
        let z = [[0.4, 0.6], [1.3, 1.6], [0.4, 1.6], [-0.3, 0.5], [1.5, 2.3]][r.n(5)];
        let block = (rect([lo, hi], [l2, h2]), z);
        let k = ps.len();
        let orders: Vec<Vec<usize>> = if k == 3 { vec![vec![0, 1, 2], vec![0, 2, 1], vec![1, 0, 2], vec![1, 2, 0], vec![2, 0, 1], vec![2, 1, 0]] } else { vec![vec![0, 1, 2, 3], vec![3, 2, 1, 0], vec![2, 0, 3, 1], vec![1, 3, 0, 2]] };
        let mut tables = std::collections::BTreeSet::new();
        for o in &orders {
            let (class, names) = outcome(&ps, &block, o);
            *tally.entry(class.clone()).or_default() += 1;
            if class == "ok" { tables.insert(names.clone()); }
            println!("{seed} {o:?} {class} {}", names.len());
        }
        if tables.len() > 1 { *tally.entry("== more than one set of names over the orders".into()).or_default() += 1; println!("{seed} TABLES {}", tables.len()); }
    }
    println!("TALLY {tally:#?}");
}
