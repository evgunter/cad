//! Claims 4, 5, 6: random layouts and edits against my own containment.
#![allow(clippy::all, clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::{corpus, fixture};
use editor_core::*;
use fixture::{fname, insert, len, table, tol};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, Debug)]
struct R { x: (f64, f64), y: (f64, f64), up: Vec<usize> }
struct G(u64);
impl G { fn n(&mut self, k: usize) -> usize { self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15); let mut z = self.0; z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9); z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb); ((z ^ (z >> 31)) >> 8) as usize % k } }
/// A layout of n rects: random forest, packed.
fn layout(g: &mut G, n: usize) -> Vec<R> {
    let order = { let mut v: Vec<usize> = (0..n).collect(); for i in (1..n).rev() { let j = g.n(i + 1); v.swap(i, j); } v };
    let mut par = vec![None; n]; for i in 0..n { if i > 0 && g.n(10) < 6 { par[order[i]] = Some(order[g.n(i)]); } }
    fn w(i: usize, p: &Vec<Option<usize>>) -> f64 { 0.75 + (0..p.len()).filter(|&c| p[c] == Some(i)).map(|c| w(c, p) + 0.5).sum::<f64>() }
    fn put(i: usize, x: f64, d: f64, up: &[usize], p: &Vec<Option<usize>>, ord: &[usize], out: &mut Vec<Option<R>>) { out[i] = Some(R { x: (x, x + w(i, p)), y: (d * 0.25, 5.0 - d * 0.25), up: up.to_vec() }); let mut u = up.to_vec(); u.push(i); let mut at = x + 0.5; for &c in ord { if p[c] == Some(i) { put(c, at, d + 1.0, &u, p, ord, out); at += w(c, p) + 0.5; } } }
    let mut out = vec![None; n]; let mut at = 1.0; for &i in &order { if par[i].is_none() { put(i, at, 0.0, &[], &par, &order, &mut out); at += w(i, &par) + 0.5; } }
    out.into_iter().map(Option::unwrap).collect()
}
fn pts(r: &R, turn: usize, cw: bool) -> Vec<(f64, f64)> { let mut v = vec![(r.x.0, r.y.0), (r.x.1, r.y.0), (r.x.1, r.y.1), (r.x.0, r.y.1)]; if cw { v.reverse(); } v.rotate_left(turn); v }
fn ids(doc: &ProfileDoc, p: RecipeNodeId) -> Vec<Vec<StepId>> { match doc.node(p) { Some(Node::Profile(p)) => p.ids.clone(), _ => panic!() } }
fn drawn(s: StepId) -> RegionRef { RegionRef::Drawn { step: s, member: vec![] } }
/// Every name with a cap in it, and the x and z spans of the face.
fn spans(ev: &Evaluation<f64>, node: RecipeNodeId) -> BTreeMap<StableName, [f64; 6]> {
    let b = corpus::body_of(ev, node); table(ev, node).iter().filter(|(n, _)| n.kind == EntityKind::Face).filter_map(|(n, _)| {
        let t = table(ev, node); if !matches!(t.lookup(n), Some(names::Entry::Unique(_))) { return None; }
        let mut s = [f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY]; for v in fixture::face_vertices(&b, fixture::face_of(t, "f", n)) { let p = fixture::point(&b, v); for (k, c) in [p.x, p.y, p.z].into_iter().enumerate() { s[2 * k] = s[2 * k].min(c); s[2 * k + 1] = s[2 * k + 1].max(c); } } Some((n.clone(), s)) }).collect()
}
fn cap_opener(n: &StableName) -> Option<(CapEnd, StepId)> { match &n.path[..] { [RoleSeg::Cap(e, RegionRef::Drawn { step, .. })] => Some((*e, *step)), [RoleSeg::From { of, .. }] => cap_opener(of), _ => None } }
fn check(doc: &ProfileDoc, p: RecipeNodeId, e: RecipeNodeId, l: &[(usize, R)], what: &str) -> BTreeSet<StableName> {
    let ev = fixture::run(doc, &EvalOptions::default()); let bad = corpus::failures(&ev); assert!(bad.is_empty(), "{what}: {bad:?}");
    let id = ids(doc, p); let mut want = BTreeMap::new();
    for (k, (_, r)) in l.iter().enumerate() { if r.up.len() % 2 == 0 { for (end, z) in [(CapEnd::Start, 0.0), (CapEnd::End, 1.0)] { want.insert(fname(e, RoleSeg::Cap(end, drawn(id[k][0]))), [r.x.0, r.x.1, r.y.0, r.y.1, z, z]); } } }
    let got: BTreeMap<_, _> = spans(&ev, e).into_iter().filter(|(n, _)| cap_opener(n).is_some()).collect();
    assert_eq!(got.keys().collect::<Vec<_>>(), want.keys().collect::<Vec<_>>(), "{what}: which caps are named");
    for (n, w) in &want { for k in 0..6 { assert!((got[n][k] - w[k]).abs() < 1e-9, "{what}: {n:?} names {:?}, wanted {w:?}", got[n]); } }
    got.into_keys().collect()
}
#[test]
fn names_follow_their_regions_under_random_edits() {
    let t0 = std::time::Instant::now(); let (mut docs, mut edits, mut kept_caps, mut flips) = (0, 0, 0, 0);
    for seed in 0..10_000u64 {
        if t0.elapsed().as_secs() > 45 { break; } docs += 1; let mut g = G(seed * 77 + 5); let n = 2 + g.n(6);
        let mut l: Vec<(usize, R)> = layout(&mut g, n).into_iter().enumerate().collect(); let mut next = n;
        let mut how: BTreeMap<usize, (usize, bool)> = (0..n).map(|i| (i, (g.n(4), g.n(2) == 1))).collect();
        let prog = |l: &[(usize, R)], how: &BTreeMap<usize, (usize, bool)>| fixture::desc(l.iter().map(|(i, r)| pts(r, how[i].0, how[i].1)).collect());
        let (doc, p) = insert(ProfileDoc::empty_derived(&format!("zz{seed}"), tol()), Node::Profile(prog(&l, &how)));
        let (mut doc, e) = insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0), slide: straight() });
        let mut before = check(&doc, p, e, &l, "start");
        for k in 0..5 {
            let old = ids(&doc, p); let mut keep: Vec<(usize, Vec<Option<StepId>>)> = l.iter().zip(&old).map(|((i, _), s)| (*i, s.iter().copied().map(Some).collect())).collect();
            let depth_before: BTreeMap<usize, bool> = l.iter().map(|(i, r)| (*i, r.up.len() % 2 == 0)).collect();
            let what = match g.n(4) { 0 if l.len() > 1 => { let at = g.n(l.len()); let gone = l.remove(at).0; keep.remove(at); how.remove(&gone); "delete" } 1 => { let at = g.n(l.len() + 1); l.insert(at, (next, l[0].1.clone())); keep.insert(at, (next, vec![None; 5])); how.insert(next, (g.n(4), g.n(2) == 1)); next += 1; "add" } 2 => { for i in (1..l.len()).rev() { let j = g.n(i + 1); l.swap(i, j); keep.swap(i, j); } "shuffle" } _ => "move" };
            // every edit also re-lays the loops: values move at will, delete and add included
            let r = layout(&mut g, l.len()); for (a, b) in l.iter_mut().zip(r) { a.1 = b; }
            let a = apply(&doc, &DocEdit::SetProgram { node: p, loops: prog(&l, &how).loops, ids: keep.into_iter().map(|x| x.1).collect(), fresh: vec![] }, tol()).unwrap(); doc = a.doc; edits += 1;
            let now = check(&doc, p, e, &l, &format!("seed {seed} edit {k} {what}"));
            for (i, r) in &l { if let Some(&was) = depth_before.get(i) { if was && r.up.len() % 2 == 0 { kept_caps += 1 } if was != (r.up.len() % 2 == 0) { flips += 1 } } }
            // whatever survived is exactly the loops that bound material before and after
            let surv = l.iter().filter(|(i, r)| r.up.len() % 2 == 0 && depth_before.get(i) == Some(&true)).count(); assert_eq!(before.intersection(&now).count(), 2 * surv, "seed {seed} {what}"); before = now;
        }
    }
    println!("ZZ docs {docs} edits {edits} caps kept {kept_caps} roles flipped {flips}");
}
fn fixed() -> (ProfileDoc, RecipeNodeId, RecipeNodeId, Vec<(usize, R)>) {
    let r = |x: (f64, f64), y: (f64, f64), up: &[usize]| R { x, y, up: up.to_vec() };
    let l: Vec<_> = vec![r((1.0, 7.0), (0.0, 6.0), &[]), r((2.0, 6.0), (1.0, 5.0), &[0]), r((3.0, 5.0), (2.0, 4.0), &[0, 1]), r((9.0, 11.0), (0.0, 3.0), &[])].into_iter().enumerate().collect();
    let (doc, p) = insert(ProfileDoc::empty_derived("zzf", tol()), Node::Profile(fixture::desc(l.iter().map(|(_, r)| pts(r, 0, false)).collect())));
    let (doc, e) = insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0), slide: straight() }); (doc, p, e, l)
}
/// A third kind of edit: delete the hole an island stands in, or move a loop into another.
#[test]
fn a_third_edit_takes_a_cap() {
    let (doc, p, e, l) = fixed(); let before = check(&doc, p, e, &l, "start"); let old = ids(&doc, p);
    let mut l2 = l.clone(); l2.remove(1); l2[1].1.up = vec![0]; let mut k = old.clone(); k.remove(1);
    let a = apply(&doc, &DocEdit::SetProgram { node: p, loops: fixture::desc(l2.iter().map(|(_, r)| pts(r, 0, false)).collect()).loops, ids: k.iter().map(|s| s.iter().copied().map(Some).collect()).collect(), fresh: vec![] }, tol()).unwrap();
    let now = check(&a.doc, p, e, &l2, "hole deleted"); println!("ZZ deleting the hole round an island: caps {} -> {}, island's cap kept: {}; maintenance {:?}", before.len(), now.len(), now.iter().any(|n| cap_opener(n).unwrap().1 == old[2][0]), a.maintenance.len());
    let mut l3 = l.clone(); l3[3].1 = R { x: (1.25, 1.75), y: (1.0, 2.0), up: vec![0] };
    let a = apply(&doc, &DocEdit::SetProgram { node: p, loops: fixture::desc(l3.iter().map(|(_, r)| pts(r, 0, false)).collect()).loops, ids: old.iter().map(|s| s.iter().copied().map(Some).collect()).collect(), fresh: vec![] }, tol()).unwrap();
    let now = check(&a.doc, p, e, &l3, "moved in"); println!("ZZ a value edit that moves a region into another: caps {} -> {}; maintenance {}", before.len(), now.len(), a.maintenance.len());
}
/// Through a save, a boolean, a pattern and a part.
#[test]
fn a_cap_is_its_own_downstream() {
    let (doc, p, e, l) = fixed(); let id = ids(&doc, p); let again = load(&save(&doc, tol()).unwrap(), tol()).unwrap(); 
    println!("ZZ round trip {:?}", fixture::same_as_written(&doc, &again)); check(&again, p, e, &l, "loaded");
    let opener_x: BTreeMap<StepId, (f64, f64)> = l.iter().zip(&id).map(|((_, r), s)| (s[0], r.x)).collect();
    // a cutter across all of them
    let (d2, cut) = insert(doc.clone(), Node::Profile(fixture::desc(vec![vec![(0.0, 2.5), (12.0, 2.5), (12.0, 3.5), (0.0, 3.5)]])));
    let (d2, tool) = insert(d2, Node::Extrude { profile: cut.into(), distance: len(1.0), slide: straight() }); let (d2, tool) = fixture::slid(d2, e, tool, [0.0, 0.0, 0.5]);
    let (d2, sub) = insert(d2, Node::Subtract { from: e.into(), tool: tool.into() }); let ev = fixture::run(&d2, &EvalOptions::default()); println!("ZZ subtract failures {:?}", corpus::failures(&ev));
    let mut seen = 0; for (n, s) in spans(&ev, sub) { if let Some((end, st)) = cap_opener(&n) { let Some(&(a, b)) = opener_x.get(&st) else { continue }; seen += 1; assert!(s[0] >= a - 1e-9 && s[1] <= b + 1e-9, "{n:?} {s:?}"); println!("ZZ  sub {end:?} {:?} in {:?}", &s[..2], (a, b)); } } assert!(seen > 0);
    for n in table(&ev, sub).iter().filter(|(n, _)| n.kind == EntityKind::Face && format!("{n:?}").contains("Cap(End")).map(|(n, _)| n) { println!("ZZ said: {}", sentence!(Speaker::of(&d2).within(&ev).at(sub).name(n))); }
    // a pattern of two
    let (d3, _, fam) = fixture::linear(doc.clone(), e, [0.0, 1.0, 0.0], 10.0, 2); let ev = fixture::run(&d3, &EvalOptions::default()); println!("ZZ pattern failures {:?} {:?}", corpus::failures(&ev), fam);
    // a part
    let mut store = fixture::resolver::PartStore::new(); let (r, _) = store.insert_part((doc.clone(), e), tol()); let o = fixture::resolver::with_resolver(store); let (d4, i) = insert(ProfileDoc::empty_derived("zzhost", tol()), fixture::mated_instance(r)); let d4 = fixture::pin(d4, i, &Frame::translation([100.0, 0.0, 0.0]), &o);
    let ev = fixture::run(&d4, &o); println!("ZZ part failures {:?}", corpus::failures(&ev)); let mut seen = 0; let mut said = BTreeMap::<String, usize>::new();
    for (n, s) in &spans(&ev, i) { let t = format!("{n:?}"); for (st, (a, b)) in &opener_x { if t.contains("Cap(") && t.contains(&format!("{st:?}")) { seen += 1; assert!((s[0] - 100.0 - a).abs() < 1e-9 && (s[1] - 100.0 - b).abs() < 1e-9, "{n:?} {s:?}"); *said.entry(sentence!(Speaker::of(&d4).within(&ev).at(i).name(n)).to_string()).or_default() += 1; } } } println!("ZZ part caps {seen}; said in the host: {said:?}"); 
    // the coincidence of a flush union
    let (d5, pl) = insert(doc, Node::Profile(fixture::desc(vec![vec![(0.0, -1.0), (12.0, -1.0), (12.0, 7.0), (0.0, 7.0)]]))); let (d5, plate) = insert(d5, Node::Extrude { profile: pl.into(), distance: len(1.0), slide: straight() }); let (d5, up) = fixture::slid(d5, plate, e, [0.0, 0.0, 1.0]); let (d5, u) = insert(d5, Node::Union { members: Bodies::spelled(vec![plate.into(), up.into()]) }); let ev = fixture::run(&d5, &EvalOptions::default()); println!("ZZ flush union failures {:?} solids {}", corpus::failures(&ev), corpus::body_of(&ev, u).solids().count());
}
/// Revolve caps, a half turn on the axis with one region off it.
#[test]
fn revolve_caps_by_region() {
    for turn in [1.0, core::f64::consts::PI] { for flip in [false, true] {
        let mut loops = vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 4.0), (0.0, 4.0)], vec![(2.0, 0.0), (6.0, 0.0), (6.0, 4.0), (2.0, 4.0)], vec![(3.0, 1.0), (5.0, 1.0), (5.0, 3.0), (3.0, 3.0)]]; if flip { loops.reverse(); }
        let (doc, p) = insert(ProfileDoc::empty_derived("zzr", tol()), Node::Profile(fixture::desc(loops.clone()))); let (doc, r) = insert(doc, fixture::revolve_about(p, (0.0, 0.0), fixture::along_y(), fixture::ang(turn)));
        let ev = fixture::run(&doc, &EvalOptions::default()); println!("ZZ revolve {turn} flip {flip}: {:?}", corpus::failures(&ev)); let id = ids(&doc, p);
        for (n, _) in table(&ev, r).iter() { if let [RoleSeg::RevolveCap(m, RegionRef::Drawn { step, .. })] = &n.path[..] { println!("ZZ  {m:?} over written loop {:?}: {}", id.iter().position(|s| s[0] == *step), sentence!(Speaker::of(&doc).within(&ev).at(r).name(n))); } } } }
}
/// Regions drawn by one step at each member of a block, named by the member.
#[test]
fn a_blocks_regions_are_named_by_member() {
    let doc = ProfileDoc::empty_derived("zzblock", tol());
    let doc = fixture::step(doc, DocEdit::DeclareVar { name: VarName::new("n").unwrap(), def: VarDecl::Free(FreeVar::Count { value: 3 }) }).0; let n = doc.var_named("n").unwrap();
    let (doc, k) = fixture::index_of(doc, "k", Formula::var(n, Dimension::Count), None);
    let x = Formula::mul(len(3.0), formula(&doc, "scalar(k)")).unwrap();
    let (doc, p) = insert(doc, Node::Profile(ProfileProgram { loops: vec![LoopProgram::rectangle(-9.0, 0.0, 2.0, 2.0).unwrap(), LoopProgram::Each { index: Formula::var(k, Dimension::Count), body: Box::new(LoopProgram::Circle { centre: [x, len(0.0)], radius: len(1.0) }) }], ids: vec![], on: None }));
    let (doc, e) = insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0), slide: straight() }); let step = ids(&doc, p)[1][0];
    for m in [3i64, 5, 1, 0] { let d = fixture::step(doc.clone(), DocEdit::SetVarValue { var: VarRef::Id(n), value: FreeValue::Count(m) }).0; let ev = fixture::run(&d, &EvalOptions::default()); assert!(corpus::failures(&ev).is_empty(), "{:?}", corpus::failures(&ev)); let b = corpus::body_of(&ev, e); let mut got = vec![];
        for (nm, _) in table(&ev, e).iter() { if let [RoleSeg::Cap(CapEnd::End, RegionRef::Drawn { step: s, member })] = &nm.path[..] { if *s != step { continue } let xs: Vec<f64> = fixture::face_vertices(&b, fixture::face_of(table(&ev, e), "f", nm)).into_iter().map(|v| fixture::point(&b, v).x).collect(); got.push((member.clone(), xs, sentence!(Speaker::of(&d).within(&ev).at(e).name(nm)).to_string())); } } println!("ZZ block {m}: {got:?}"); assert_eq!(got.len(), m as usize); for (mm, xs, _) in got { assert!(xs.iter().all(|x| (x - 3.0 * f64::from(mm[0].1)).abs() < 1.0 + 1e-9)); } }
}

fn formula(doc: &ProfileDoc, text: &str) -> Formula { let params: BTreeMap<VarName, Dimension> = doc.var_ids().into_iter().filter_map(|id| { let name = doc.var_name(id)?.clone(); let dim = doc.var(id)?.kind().dimension()?; Some((name, dim)) }).collect(); parse_formula(text, &params).unwrap() }
/// The product and its at-rest check, over a body of several solids.
#[test]
fn the_product_of_several_regions_is_looked_at() {
    let (doc, _, _, _) = fixed(); let ev = fixture::run(&doc, &EvalOptions::default()); println!("ZZ product extrude: {:?}", fixture::could_look(&doc, &ev));
    let l = vec![vec![(1.0, 0.0), (5.0, 0.0), (5.0, 4.0), (1.0, 4.0)], vec![(2.0, 1.0), (4.0, 1.0), (4.0, 3.0), (2.0, 3.0)], vec![(2.5, 1.5), (3.5, 1.5), (3.5, 2.5), (2.5, 2.5)]];
    for th in [1.0, 6.0] { let (doc, p) = insert(ProfileDoc::empty_derived("zzpr", tol()), Node::Profile(fixture::desc(l.clone()))); let (doc, _) = insert(doc, fixture::revolve_about(p, (0.0, 0.0), fixture::along_y(), fixture::ang(th))); let ev = fixture::run(&doc, &EvalOptions::default()); println!("ZZ product revolve {th}: {:?} {:?}", corpus::failures(&ev), fixture::could_look(&doc, &ev)); }
}

/// A half turn whose regions stand on the axis: each region's two caps are one plane.
#[test]
fn half_turn_of_two_axis_regions() {
    for flip in [false, true] { let mut l = vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], vec![(0.0, 2.0), (2.0, 2.0), (2.0, 5.0), (0.0, 5.0)], vec![(0.5, 3.0), (1.5, 3.0), (1.5, 4.0), (0.5, 4.0)], vec![(0.75, 3.25), (1.25, 3.25), (1.25, 3.75), (0.75, 3.75)]]; if flip { l.reverse(); }
        let (doc, p) = insert(ProfileDoc::empty_derived("zzh", tol()), Node::Profile(fixture::desc(l))); let (doc, r) = insert(doc, fixture::revolve_about(p, (0.0, 0.0), fixture::along_y(), Formula::turn_over(2).unwrap()));
        let ev = fixture::run(&doc, &EvalOptions::default()); println!("ZZ half {:?}", corpus::failures(&ev)); let _ = ids(&doc, p); let b = corpus::body_of(&ev, r);
        for (n, _) in table(&ev, r).iter() { if n.kind == EntityKind::Face && format!("{n:?}").contains("RevolveCap") { let v = fixture::face_vertices(&b, fixture::face_of(table(&ev, r), "f", n)); println!("ZZ half {flip} {} y {:?} n {}", sentence!(Speaker::of(&doc).within(&ev).at(r).name(n)), v.iter().map(|&v| fixture::point(&b, v).y).fold((9.0f64, -9.0f64), |a, y| (a.0.min(y), a.1.max(y))), v.len()); } } }
}
/// A loft between words refuses in the document's words, under every match.
#[test]
fn a_loft_of_words_refuses() {
    for (m, what) in [(LoftMatch::InOrder, "in order"), (LoftMatch::Wrap, "wrapped")] {
        let sq = |x: f64, s: f64| vec![(x, 0.0), (x + s, 0.0), (x + s, s), (x, s)];
        let (doc, a) = insert(ProfileDoc::empty_derived("zzl", tol()), Node::Profile(fixture::desc(vec![sq(0.0, 1.0)]))); let (doc, b) = insert(doc, Node::Profile(fixture::desc(vec![sq(0.0, 1.0), sq(3.0, 1.0)])));
        let (doc, l) = insert(doc, Node::Loft { first: a.into(), first_id: None, then: vec![LoftSection { id: None, profile: b.into(), station: vec![StationMove::Slide { along: Axis3::Z, by: len(1.0) }] }], matching: m, v_degree: Formula::count(1) });
        let ev = fixture::run(&doc, &EvalOptions::default()); println!("ZZ loft {what}: {}", ev.node_error(l).map(|e| e.spoken(&doc, &ev).to_string()).unwrap_or("BUILT".into()));
    }
}
/// Claim 10 at the document: n regions with a hole each, beside one plate with 2n holes (which main draws too).
#[test]
fn scale_of_a_document() {
    let sq = |x: f64, y: f64, s: f64| vec![(x, y), (x + s, y), (x + s, y + s), (x, y + s)];
    for n in [25usize, 50, 100] { for word in [true, false] {
        let mut l = vec![]; if !word { l.push(vec![(-1.0, -1.0), (30.0, -1.0), (30.0, 60.0), (-1.0, 60.0)]); }
        for i in 0..n { let (x, y) = (2.0 * (i % 10) as f64, 2.0 * (i / 10) as f64); if word { l.push(sq(x, y, 1.5)); l.push(sq(x + 0.5, y + 0.5, 0.5)); } else { l.push(sq(x, y, 0.5)); l.push(sq(x + 1.0, y, 0.5)); } }
        let (doc, p) = insert(ProfileDoc::empty_derived("zzs", tol()), Node::Profile(fixture::desc(l))); let t = std::time::Instant::now(); let _ = fixture::run(&doc, &EvalOptions::default()); let tp = t.elapsed();
        let (doc, e) = insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0), slide: straight() }); let t = std::time::Instant::now(); let ev = fixture::run(&doc, &EvalOptions::default()); let te = t.elapsed(); assert!(corpus::failures(&ev).is_empty()); println!("ZZ scale n={n} {} loops {}: profile {tp:.2?} profile+extrude {te:.2?} names {}", if word { "word" } else { "plate" }, if word { 2 * n } else { 2 * n + 1 }, table(&ev, e).iter().count());
    } }
}
/// Which number a sweep's refusal calls a loop by, beside the number a cap's words and the profile give it.
#[test]
fn a_refusal_numbers_loops_as_written() {
    let b = |x: (f64, f64), y: (f64, f64)| vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)];
    // A, B, then A's hole: written loop 1 (B) is the one across the axis.
    let (doc, p) = insert(ProfileDoc::empty_derived("zzn", tol()), Node::Profile(fixture::desc(vec![b((1.0, 9.0), (0.0, 4.0)), b((-3.0, -1.0), (0.0, 1.0)), b((2.0, 3.0), (1.0, 2.0))])));
    let (doc, r) = insert(doc, fixture::revolve_about(p, (0.0, 0.0), fixture::along_y(), fixture::ang(1.0))); let ev = fixture::run(&doc, &EvalOptions::default());
    println!("ZZ number (written loop 1 is at fault): {}", ev.node_error(r).unwrap().spoken(&doc, &ev));
    let (doc, e) = insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0), slide: straight() }); let ev = fixture::run(&doc, &EvalOptions::default());
    for (n, s) in &spans(&ev, e) { if cap_opener(n).is_some() { println!("ZZ number: {} at x {:?}", sentence!(Speaker::of(&doc).within(&ev).at(e).name(n)), &s[..2]); } }
}
