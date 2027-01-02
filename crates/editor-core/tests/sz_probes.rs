use crate::blocks::{failure, run};
use crate::fixture::{self, insert, len, run_with_prior, scl, step};
use editor_core::*;
use geom_core::Tol;
use quantity::{MM, WrittenLength};

fn vn(s: &str) -> VarName { VarName::new(s).unwrap() }
fn tn(s: &str) -> ThreadName { ThreadName::new(s).unwrap() }
fn row(s: &str) -> ThreadSize<Formula> { ThreadSize::Row(tn(s)) }
fn mm(v: f64) -> Formula { Formula::length_in(v, MM).unwrap() }
fn dia(s: &str) -> Formula { Formula::named_size_length(vn(s), ThreadLength::Diameter) }
fn pit(s: &str) -> Formula { Formula::named_size_length(vn(s), ThreadLength::Pitch) }
fn named(s: &str) -> Formula { Formula::named(vn(s), Dimension::Length) }
fn wr(d: Formula, p: Formula) -> ThreadSize<Formula> { ThreadSize::Written { diameter: d, pitch: p } }
fn decl(doc: ProfileDoc, n: &str, def: VarDecl) -> (ProfileDoc, VarId) {
    let (doc, _) = step(doc, DocEdit::DeclareVar { name: vn(n), def });
    let v = doc.var_named(n).unwrap();
    (doc, v)
}
fn define(doc: &ProfileDoc, var: VarId, def: VarDecl) -> Result<ProfileDoc, EditError> {
    doc.apply(&DocEdit::DefineVar { var: var.into(), def, fresh: vec![] }, Tol::witness()).map(|a| a.doc)
}
fn coarse(seed: &str) -> (ProfileDoc, VarId) {
    decl(ProfileDoc::empty_derived(seed, Tol::witness()), "threads", VarDecl::Threads(ThreadTable::iso_metric_coarse()))
}
fn post(doc: ProfileDoc, h: Formula) -> (ProfileDoc, RecipeNodeId) {
    let s = 0.004;
    let (doc, p) = insert(doc, Node::Profile(fixture::desc(vec![vec![(0.0, 0.0), (s, 0.0), (s, s), (0.0, s)]])));
    insert(doc, Node::Extrude { profile: p.into(), distance: h, slide: straight() })
}
fn say(doc: &ProfileDoc, e: &impl Say) -> String { Said(e, Speaker::of(doc)).sentence().to_string() }
fn rowm(n: &str, d: f64, p: f64) -> ThreadRow {
    ThreadRow { name: tn(n), diameter: WrittenLength::in_unit(d, quantity::M), pitch: WrittenLength::in_unit(p, quantity::M) }
}

/// D10: a construction reading a measured value, through a size against through a definition.
#[test]
fn p1_observed_through_a_size() {
    let (doc, table) = coarse("p1");
    let (doc, a) = post(doc, mm(3.0));
    let (doc, b) = post(doc, mm(2.0));
    let caps = vec![fixture::cap_ref(&doc, a, CapEnd::Start), fixture::cap_ref(&doc, a, CapEnd::End)];
    let (doc, m) = fixture::measure_node(&doc, MeasurePrimitive::Distance { a: 0, b: 1 }, caps);
    let out = fixture::output(&doc, m);
    let (doc, _) = step(doc, DocEdit::RenameVar { var: out.into(), name: Some(vn("m")) });
    let (doc, plain) = decl(doc, "plain", VarDecl::Defined(Formula::mul(scl(1.0), named("m")).unwrap()));
    let (doc, size) = decl(doc, "s", VarDecl::size(table, wr(named("m"), mm(1.0))));
    println!("observed has plain {} size {}", doc.observed().contains(&plain), doc.observed().contains(&size));
    println!("observed_outputs plain {:?} size {:?}", doc.observed_outputs(plain), doc.observed_outputs(size));
    for (what, f) in [("definition", named("plain")), ("size", dia("s"))] {
        let set = DocEdit::SetParam { node: b, slot: SlotId::Distance, value: f.into(), fresh: vec![] };
        match doc.apply(&set, Tol::witness()) {
            Ok(x) => {
                let ev = run(&x.doc);
                println!("DOOR {what}: ACCEPTED; run: {:?}", failure(&ev, b).map(|e| format!("{e:?}")));
                let t = save(&x.doc, Tol::witness());
                println!("   saves {} loads {}", t.is_ok(), t.ok().map_or(false, |t| load(&t, Tol::witness()).is_ok()));
            }
            Err(e) => println!("DOOR {what}: refused {}", say(&doc, &e)),
        }
    }
    for (what, f) in [("definition", named("plain")), ("size", dia("s")), ("def of size", Formula::mul(scl(1.0), dia("s")).unwrap())] {
        let claim = Node::Assertion(Claim::Value { value: f, bound: mm(1.0), relation: AssertionRelation::AtLeast });
        match doc.apply(&DocEdit::InsertNode { node: Box::new(claim), fresh: vec![] }, Tol::witness()) {
            Ok(x) => {
                let id = x.record.minted.unwrap();
                let ev = run(&x.doc);
                match ev.usable(id) {
                    Ok(v) => match &v.payload { ValuePayload::Assertion(v) => println!("CLAIM {what}: {v:?}"), _ => println!("??") },
                    Err(_) => println!("CLAIM {what}: FAILED {:?}", failure(&ev, id)),
                }
            }
            Err(e) => println!("CLAIM {what}: refused {}", say(&doc, &e)),
        }
    }
}

/// VR8: two values typed alike are not proven equal; two rows' equal numbers?
#[test]
fn p2_coincidence_door() {
    let cfg = ChecksConfig { connectedness: Advisory::Off, at_rest: Severity::Off, unproven_coincidence: Advisory::Warn, unused: Advisory::Off };
    let count = |doc: &ProfileDoc| {
        let ev = run(doc);
        let r = run_checks(doc, &ev, &cfg, &Stop::default(), Tol::witness()).expect("checks");
        r.findings.iter().map(|f| say(doc, f)).collect::<Vec<_>>()
    };
    let cd = crate::corpus::blocks_on_one_floor::document();
    println!("baseline typed twice: {:#?}", count(&cd.doc));
    let ex: Vec<_> = cd.doc.ids().into_iter().filter(|&i| matches!(cd.doc.node(i), Some(Node::Extrude { .. }))).collect();
    let set = |doc: ProfileDoc, n, f: Formula| step(doc, DocEdit::SetParam { node: n, slot: SlotId::Distance, value: f.into(), fresh: vec![] }).0;
    let t = ThreadTable::new("x", vec![rowm("X", 5.0, 1.0), rowm("Y", 6.0, 1.0), rowm("Z", 7.0, 1.25)]).unwrap();
    for (what, one, two) in [
        ("rows X and Y", row("X"), row("Y")),
        ("both X", row("X"), row("X")),
        ("written and X", wr(len(5.0), len(1.0)), row("X")),
        ("written twice", wr(len(5.0), len(1.0)), wr(len(5.0), len(1.0))),
    ] {
        let (doc, table) = decl(cd.doc.clone(), "t", VarDecl::Threads(t.clone()));
        let (doc, _) = decl(doc, "a", VarDecl::size(table, one));
        let (doc, _) = decl(doc, "b", VarDecl::size(table, two));
        let doc = set(set(doc, ex[1], pit("a")), ex[2], pit("b"));
        println!("{what}: findings {:#?}", count(&doc));
        let after = define(&doc, doc.var_named("b").unwrap(), VarDecl::size(table, row("Z"))).unwrap();
        let ev = run(&after);
        println!("   b becomes Z: union built {}", ev.usable(cd.result.unwrap()).is_ok());
    }
}

/// What an edit rebuilds.
#[test]
fn p3_rebuilds() {
    let (doc, t) = coarse("p3");
    let (doc, s) = decl(doc, "s", VarDecl::size(t, row("M6")));
    let (doc, t2) = decl(doc, "t2", VarDecl::Threads(ThreadTable::iso_metric_coarse()));
    let (doc, _) = post(doc, dia("s"));
    let (doc, _) = post(doc, pit("s"));
    let ev = run(&doc);
    let go = |from: &ProfileDoc, prior: &Evaluation<f64>, what: &str, size| {
        let d = define(from, s, size).unwrap();
        let e = run_with_prior(&d, prior);
        println!("{what}: recomputed {}", e.recomputed);
        (d, e)
    };
    go(&doc, &ev, "M6->M7 (pitch the same)", VarDecl::size(t, row("M7")));
    go(&doc, &ev, "M6 of another table of the same numbers", VarDecl::size(t2, row("M6")));
    let (d, e) = go(&doc, &ev, "M6->written 6, 0.75 (diameter the same)", VarDecl::size(t, wr(mm(6.0), mm(0.75))));
    go(&d, &e, "written 6,.75 -> written 6,.8 (diameter the same)", VarDecl::size(t, wr(mm(6.0), mm(0.8))));
    go(&d, &e, "written 6,.75 -> the same again", VarDecl::size(t, wr(mm(6.0), mm(0.75))));
}

/// The table or the size gone.
#[test]
fn p4_deletes() {
    let (doc, t) = coarse("p4");
    let (doc, s) = decl(doc, "s", VarDecl::size(t, row("M6")));
    let (doc, x) = decl(doc, "x", VarDecl::Defined(Formula::mul(scl(2.0), pit("s")).unwrap()));
    let (doc, p) = post(doc, pit("s"));
    let (doc, q) = post(doc, named("x"));
    let why = |d: &ProfileDoc, what: &str| {
        let ev = run(d);
        for n in [p, q] { println!("{what}: {}", failure(&ev, n).map_or("built".into(), |e| say(d, e))); }
        match save(d, Tol::witness()) { Ok(t) => println!("   loads {:?}", load(&t, Tol::witness()).map(|b| b.bit_eq(d)).map_err(|e| e.to_string())), Err(e) => println!("   save {e}") }
    };
    let (d, _) = step(doc.clone(), DocEdit::DeleteVar { var: t.into() });
    why(&d, "table deleted");
    println!("  a size written of the dead table: {:?}", define(&d, s, VarDecl::size(t, row("M8"))).map(|_| ()).map_err(|e| say(&d, &e)));
    println!("  written out, table dead: {:?}", define(&d, s, VarDecl::size(t, wr(mm(6.0), mm(1.0)))).map(|_| ()).map_err(|e| say(&d, &e)));
    println!("  repitch x while table dead: {:?}", define(&d, x, VarDecl::Defined(Formula::mul(scl(3.0), pit("s")).unwrap())).map(|_| ()).map_err(|e| say(&d, &e)));
    let (d2, t2) = decl(d.clone(), "threads", VarDecl::Threads(ThreadTable::iso_metric_coarse()));
    why(&d2, "table declared again by its name");
    why(&define(&d2, s, VarDecl::size(t2, row("M6"))).unwrap(), "size re-pointed");
    let w = define(&doc, s, VarDecl::size(t, wr(mm(6.0), mm(1.0)))).unwrap();
    why(&step(w, DocEdit::DeleteVar { var: t.into() }).0, "WRITTEN size, its table deleted");
    why(&step(doc.clone(), DocEdit::DeleteVar { var: s.into() }).0, "size deleted");
    // other doors
    for (w, e) in [
        ("set value of size", DocEdit::SetVarValue { var: s.into(), value: FreeValue::Continuous(1.0) }),
    ] { println!("{w}: {:?}", doc.apply(&e, Tol::witness()).map(|_| ()).map_err(|e| say(&doc, &e))); }
    println!("size to a length: {:?}", define(&doc, s, VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0))).map(|_| ()).map_err(|e| say(&doc, &e)));
    println!("whole size in a slot: {:?}", doc.apply(&DocEdit::SetParam { node: p, slot: SlotId::Distance, value: Operand::from(s).into(), fresh: vec![] }, Tol::witness()).map(|_| ()).map_err(|e| say(&doc, &e)));
    println!("s read as a length: {:?}", doc.apply(&DocEdit::SetParam { node: p, slot: SlotId::Distance, value: named("s").into(), fresh: vec![] }, Tol::witness()).map(|_| ()).map_err(|e| say(&doc, &e)));
    println!("x.pitch: {:?}", doc.apply(&DocEdit::SetParam { node: p, slot: SlotId::Distance, value: pit("x").into(), fresh: vec![] }, Tol::witness()).map(|_| ()).map_err(|e| say(&doc, &e)));
    println!("negative written: {:?}", define(&doc, s, VarDecl::size(t, wr(mm(-6.0), mm(0.0)))).map(|d| { let ev = run(&d); failure(&ev, p).map(|e| say(&d, e)) }).map_err(|e| say(&doc, &e)));
    // A cycle over two sizes.
    let (d, u) = decl(doc.clone(), "u", VarDecl::size(t, wr(pit("s"), mm(1.0))));
    let _ = u;
    println!("cycle: {:?}", define(&d, s, VarDecl::size(t, wr(dia("u"), mm(1.0)))).map(|_| ()).map_err(|e| say(&d, &e)));
    println!("pitch of its own diameter: {:?}", define(&d, s, VarDecl::size(t, wr(mm(6.0), Formula::mul(scl(0.1), dia("s")).unwrap()))).map(|_| ()).map_err(|e| say(&d, &e)));
}

/// A part cut out and put back.
#[test]
fn p5_split_inline() {
    use crate::fixture::resolver::PartStore;
    let (doc, t) = coarse("p5");
    let (doc, wide) = decl(doc, "wide", VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.006)));
    let _ = wide;
    let (doc, _) = decl(doc, "s", VarDecl::size(t, row("M6")));
    let (doc, _) = decl(doc, "w", VarDecl::size(t, wr(named("wide"), Formula::add(mm(0.5), pit("s")).unwrap())));
    let (doc, a) = post(doc, Formula::add(pit("s"), pit("w")).unwrap());
    let (doc, b) = post(doc, mm(2.0));
    let (doc, pa) = fixture::place(doc, a);
    let (doc, pb) = fixture::place(doc, b);
    let _ = pb;
    let prof = doc.ids().into_iter().find(|&i| matches!(doc.node(i), Some(Node::Profile(_)))).unwrap();
    let cut = [prof, a, pa].into_iter().collect();
    match split(&doc, &cut, DocumentId::derive("p5-part"), Tol::witness(), None, &Stop::default()) {
        Err(e) => println!("split refused: {e}"),
        Ok(out) => {
            let show = |d: &ProfileDoc| d.var_ids().into_iter().filter_map(|v| Some(format!("{}: {:?}", d.var_name(v)?, d.var(v)?.kind()))).collect::<Vec<_>>();
            println!("part {:?}\nremainder {:?}", show(&out.part), show(&out.remainder));
            let ev = run(&out.part);
            println!("part fails: {:?}", out.part.ids().into_iter().filter_map(|n| failure(&ev, n).map(|e| say(&out.part, e))).collect::<Vec<_>>());
            let mut store = PartStore::default();
            store.insert(out.part.clone(), Tol::witness());
            let store: std::sync::Arc<dyn PartResolver> = std::sync::Arc::new(store);
            match inline(&out.remainder, out.instance, &store, Tol::witness()) {
                Err(e) => println!("inline refused {e}"),
                Ok(back) => {
                    println!("inlined {:?}", show(&back.doc));
                    let ev = run(&back.doc);
                    println!("fails: {:?}", back.doc.ids().into_iter().filter_map(|n| failure(&ev, n).map(|e| say(&back.doc, e))).collect::<Vec<_>>());
                }
            }
        }
    }
}

/// The nearest names.
#[test]
fn p6_near() {
    let t = ThreadTable::iso_metric_coarse();
    let nines = "M".to_owned() + &"9".repeat(400);
    for n in ["M6x0.75", "M6 x 0.75", "m6", "M 6", "1/4-20", "#10-24", "M1.2.3", "M.5", nines.as_str(), "M0", "M30", "G1/4", "Tr8x1.5", "M6\nM7", "M6\u{7}", "M６", "six"] {
        match ThreadName::new(n) { Ok(n) => println!("{:?} -> {:?}", &n.as_str()[..n.as_str().len().min(12)], t.near(&n).iter().map(|x| x.as_str().to_owned()).collect::<Vec<_>>()), Err(e) => println!("{n:?} refused {e}") }
    }
    for r in t.rows() { println!("{} {} {}", r.name, r.diameter.meters(), r.pitch.meters()); }
}

/// Files that are wrong.
#[test]
fn p7_files() {
    let (doc, t) = coarse("p7");
    let (doc, s) = decl(doc, "s", VarDecl::size(t, row("M6")));
    let (doc, _) = decl(doc, "w", VarDecl::size(t, wr(mm(6.0), mm(0.75))));
    let (doc, _) = post(doc, pit("s"));
    let text = save(&doc, Tol::witness()).unwrap();
    println!("bytes {}", text.len());
    println!("{}", &text[text.find("Threads").unwrap() - 40..][..420]);
    if let Some(i) = text.find("\"Size\"") { println!("{}", &text[i - 40..][..400]); }
    let try_ = |what: &str, torn: String| {
        assert_ne!(torn, text, "{what}: no change");
        println!("{what}: {}", match load(&torn, Tol::witness()) { Ok(_) => "LOADED".to_owned(), Err(e) => format!("{e}  [{}]", format!("{e:?}").chars().take(60).collect::<String>()) });
    };
    let first = |from: &str, to: &str| text.replacen(from, to, 1);
    try_("zero", first("0.00035", "0.0"));
    try_("negative", first("0.00035", "-0.00035"));
    try_("infinite", first("0.00035", "1e999"));
    try_("name ' M6'", text.replace("\"M6\"", "\" M6\""));
    try_("name newline", text.replace("\"M6\"", "\"M6\\n\\u0007x\""));
    try_("size names nothing", { let i = text.rfind("\"M6\"").unwrap(); format!("{}\"M99\"{}", &text[..i], &text[i + 4..]) });
    let json: serde_json::Value = serde_json::from_str(&text).unwrap();
    let vars = json["snapshot"]["vars"].clone();
    println!("vars shape {}", serde_json::to_string(&vars).unwrap().chars().take(300).collect::<String>());
    for unit in ["deg", "parsec", "in"] {
        let i = text.find("Threads").unwrap();
        let (h, tail) = text.split_at(i);
        try_(unit, format!("{h}{}", tail.replacen("\"mm\"", &format!("\"{unit}\""), 1)));
    }
    let torn = crate::wire::doctored(&text, |w| { w["snapshot"]["var_names"].as_object_mut().unwrap().remove(&t.0.to_string()).unwrap(); });
    try_("table unnamed", torn);
    let st = s.0.to_string(); let tt = t.0.to_string();
    println!("ids {st} {tt} times {} {}", text.matches(&st).count(), text.matches(&tt).count());
}

/// A written size in the lanes: Monte Carlo and the symbolic one; a size over an index.
#[test]
fn p8_lanes() {
    use editor_core::analysis::{analyzed_box, var_env_over, AnalysisPolicy, ParamBox};
    let (doc, t) = coarse("p8");
    let (doc, w) = decl(doc, "w", VarDecl::Free(FreeVar::continuous_with(Dimension::Length, 0.006, Distribution::Normal { sigma: 0.0001 })));
    let _ = w;
    let (doc, _) = decl(doc, "s", VarDecl::size(t, wr(named("w"), mm(1.0))));
    let (doc, a) = post(doc, dia("s"));
    let (doc, _) = fixture::place(doc, a);
    let caps = vec![fixture::cap_ref(&doc, a, CapEnd::Start), fixture::cap_ref(&doc, a, CapEnd::End)];
    let (doc, _) = fixture::measure_node(&doc, MeasurePrimitive::Distance { a: 0, b: 1 }, caps);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let r = editor_core::mc::monte_carlo(&doc, &analyzed, &editor_core::mc::McConfig { samples: 64, seed: 1, parallel: false }, &Stop::default(), Tol::witness()).expect("mc");
    println!("mc {:?}", r.measures);
    println!("free reads of the post {:?}", doc.free_reads()[&a]);
    let env = var_env_over::<geom_core::Interval, _>(&doc, &ParamBox::of(&analyzed));
    println!("interval {:?}", env.map(|e| e.size(doc.var_named("s").unwrap()).cloned()).map_err(|e| format!("{e:?}")));
}

#[test]
fn p9_repetition() {
    let (doc, t) = coarse("p9");
    let (doc, i) = fixture::index(doc, "i", 3);
    let p = Formula::mul(Formula::add(scl(1.0), fixture::scalar_of(i)).unwrap(), mm(1.0)).unwrap();
    let (doc, _) = decl(doc, "s", VarDecl::size(t, wr(mm(6.0), p)));
    let (doc, _) = decl(doc, "u", VarDecl::size(t, wr(mm(6.0), Formula::mul(scl(2.0), pit("s")).unwrap())));
    let (doc, a) = post(doc, mm(0.5));
    let (doc, fam) = fixture::family_of(doc, a, vec![(Coord::slide(TargetAxis::X), Formula::mul(scl(5.0), pit("u")).unwrap())]);
    let ev = run(&doc);
    println!("family {:?} fail {:?}", ev.usable(fam).is_ok(), failure(&ev, fam).map(|e| say(&doc, e)));
    if let Ok(v) = ev.usable(fam) { println!("{}", format!("{:?}", v.payload).len()); 
        println!("volumes {:?}", fixture::bodies_x(&ev, fam)); }
}

#[test]
fn p10_parse() {
    let none = std::collections::BTreeMap::new();
    for t in ["s.pitch", "s . pitch", "s.pitch.x", "s.pitch.pitch", "2.pitch", "s.Pitch", "sin.pitch", "turn.pitch", "mm.pitch", "2*s.pitch", "2 mm.pitch", "s.pitch mm", "-s.pitch", "s.5", "s.diameter/s.pitch", "s..pitch", "pitch", "s.pitch(1)"] {
        println!("{t:?}: {}", match parse_formula(t, &none) { Ok(f) => format!("{:?} {}", f.dim(), unparse(&f, &|_| None)), Err(e) => format!("ERR {e}") });
    }
}

// ---------------------------------------------------------------- round two

/// The proof the door gives two rows' equal pitches, named.
#[test]
fn q1_false_proof() {
    let cd = crate::corpus::blocks_on_one_floor::document();
    let ex: Vec<_> = cd.doc.ids().into_iter().filter(|&i| matches!(cd.doc.node(i), Some(Node::Extrude { .. }))).collect();
    let set = |doc: ProfileDoc, n, f: Formula| step(doc, DocEdit::SetParam { node: n, slot: SlotId::Distance, value: f.into(), fresh: vec![] }).0;
    let t = ThreadTable::new("x", vec![rowm("X", 5.0, 1.0), rowm("Y", 6.0, 1.0)]).unwrap();
    let two_free = |doc: ProfileDoc| { let d = |doc, n| decl(doc, n, VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0))).0; d(d(doc, "a"), "b") };
    let sized = |doc: ProfileDoc| { let (doc, t) = decl(doc, "t", VarDecl::Threads(t.clone())); let doc = decl(doc, "a", VarDecl::size(t, row("X"))).0; decl(doc, "b", VarDecl::size(t, row("Y"))).0 };
    for (what, doc) in [
        ("two free lengths", set(set(two_free(cd.doc.clone()), ex[1], named("a")), ex[2], named("b"))),
        ("pitches of X and Y", set(set(sized(cd.doc.clone()), ex[1], pit("a")), ex[2], pit("b"))),
    ] {
        let ev = run(&doc);
        let node = cd.result.unwrap();
        let rows = ev.value(node).unwrap().coincidences.to_vec();
        let proofs = coincide::prove(&doc, &[(node, &rows)], None, Tol::witness(), &Stop::default()).unwrap().pop().unwrap();
        for (r, p) in rows.iter().zip(&proofs) {
            let cells = format!("{:?}", r.cells);
            if cells.matches("End").count() >= 2 && !cells.contains("ertex") { println!("{what}: end caps -> {}", format!("{p:?}").chars().take(160).collect::<String>()); }
        }
        println!("{what}: structural {} of {}", proofs.iter().filter(|p| matches!(p, coincide::Proof::Structural(_))).count(), proofs.len());
    }
}

/// A shank as wide as the size: its profile's radius is flow-bearing.
#[test]
fn q2_round_shank() {
    let (doc, t) = coarse("q2");
    let (doc, s) = decl(doc, "s", VarDecl::size(t, row("M6")));
    let half = Formula::mul(scl(0.5), dia("s")).unwrap();
    let (doc, p) = insert(doc, Node::Profile(ProfileProgram { loops: vec![LoopProgram::Circle { centre: [mm(0.0), mm(0.0)], radius: half }.into()], ids: vec![], on: None, ..fixture::desc(vec![]) }));
    let (doc, e) = insert(doc, Node::Extrude { profile: p.into(), distance: mm(10.0), slide: straight() });
    let ev = run(&doc);
    println!("built {}", ev.usable(e).is_ok());
    let w = |d, p| VarDecl::size(t, wr(mm(d), mm(p)));
    let d1 = define(&doc, s, w(6.0, 0.75)).unwrap();
    let e1 = run_with_prior(&d1, &ev);
    println!("M6 -> 6 x 0.75, only the pitch changes: recomputed {}", e1.recomputed);
    let d2 = define(&d1, s, w(6.0, 0.5)).unwrap();
    let e2 = run_with_prior(&d2, &e1);
    println!("6 x 0.75 -> 6 x 0.5, only the pitch changes: recomputed {}", e2.recomputed);
    let d3 = define(&doc, s, VarDecl::size(t, row("M8"))).unwrap();
    println!("M6 -> M8: recomputed {} nodes {}", run_with_prior(&d3, &ev).recomputed, doc.ids().len());
}

/// A block as high as the size that reads its own height.
#[test]
fn q3_measures_itself() {
    let (doc, t) = coarse("q3");
    let (doc, a) = post(doc, mm(3.0));
    let caps = vec![fixture::cap_ref(&doc, a, CapEnd::Start), fixture::cap_ref(&doc, a, CapEnd::End)];
    let (doc, m) = fixture::measure_node(&doc, MeasurePrimitive::Distance { a: 0, b: 1 }, caps);
    let out = fixture::output(&doc, m);
    let (doc, _) = step(doc, DocEdit::RenameVar { var: out.into(), name: Some(vn("m")) });
    let (doc, _) = decl(doc, "s", VarDecl::size(t, wr(named("m"), mm(1.0))));
    let set = DocEdit::SetParam { node: a, slot: SlotId::Distance, value: dia("s").into(), fresh: vec![] };
    match doc.apply(&set, Tol::witness()) { Ok(x) => { let ev = run(&x.doc); println!("accepted; {:?}", failure(&ev, a).map(|e| say(&x.doc, e))); } Err(e) => println!("refused {}", say(&doc, &e)) }
}

/// A table, a size and its reader in one edit.
#[test]
fn q4_fresh() {
    let doc = ProfileDoc::empty_derived("q4", Tol::witness());
    let s = 0.004;
    let (doc, p) = insert(doc, Node::Profile(fixture::desc(vec![vec![(0.0, 0.0), (s, 0.0), (s, s), (0.0, s)]])));
    let fresh = vec![
        FreshEntry { name: Some(vn("threads")), decl: VarDecl::Threads(ThreadTable::iso_metric_coarse()) },
        FreshEntry { name: Some(vn("s")), decl: VarDecl::size(vn("threads"), row("M6")) },
    ];
    for (what, h) in [("by name", pit("s")), ("fresh[1]", Formula::fresh(1, Dimension::Length))] {
        let e = DocEdit::InsertNode { node: Box::new(Node::Extrude { profile: p.into(), distance: h, slide: straight() }), fresh: fresh.clone() };
        println!("{what}: {:?}", doc.apply(&e, Tol::witness()).map(|a| { let id = a.record.minted.unwrap(); run(&a.doc).usable(id).is_ok() }).map_err(|e| say(&doc, &e)));
    }
}

/// Duals through a size.
#[test]
fn q5_stackup() {
    let (doc, t) = coarse("q5");
    let dist = |v: f64| VarDecl::Free(FreeVar::continuous_with(Dimension::Length, v, Distribution::Normal { sigma: 0.0001 }));
    let (doc, _) = decl(doc, "w", dist(0.006));
    let (doc, _) = decl(doc, "s", VarDecl::size(t, wr(Formula::mul(scl(2.0), named("w")).unwrap(), mm(1.0))));
    let (doc, v) = decl(doc, "v", VarDecl::Defined(Formula::sub(Formula::mul(scl(3.0), dia("s")).unwrap(), pit("s")).unwrap()));
    let r = editor_core::stackup::sensitivities(&doc, v, None, None, false, None, &Stop::default(), Tol::witness());
    println!("want d = 6: {:?}", r.map(|r| r.into_iter().map(|s| format!("{s:?}").chars().take(300).collect::<String>()).collect::<Vec<_>>()).map_err(|e| format!("{e:?}")));
    println!("unused {:?}", doc.unused().vars.iter().map(|v| doc.var_name(*v).map(|n| n.to_string())).collect::<Vec<_>>());
}

/// Wrong files, by path.
#[test]
fn q6_files() {
    let (doc, t) = coarse("q6");
    let (doc, s) = decl(doc, "s", VarDecl::size(t, row("M6")));
    let (doc, w) = decl(doc, "w", VarDecl::size(t, wr(mm(6.0), mm(0.75))));
    let (doc, wide) = decl(doc, "wide", VarDecl::Free(FreeVar::continuous(Dimension::Scalar, 6.0)));
    let (doc, _) = post(doc, pit("s"));
    let text = save(&doc, Tol::witness()).unwrap();
    let id = |v: VarId| v.0.to_string();
    let go = |what: &str, f: &dyn Fn(&mut serde_json::Value)| {
        let torn = crate::wire::doctored(&text, |j| f(j));
        println!("{what}: {}", match load(&torn, Tol::witness()) { Ok(_) => "LOADED".to_owned(), Err(e) => format!("{}", e.to_string().chars().take(330).collect::<String>()) });
    };
    fn keyed(j: &mut serde_json::Value, v: VarId) -> &mut serde_json::Value { &mut j["snapshot"]["vars"][v.0.to_string()]["def"] }
    for unit in ["deg", "parsec", "in"] { go(unit, &|j| keyed(j, t)["Threads"]["rows"][0]["pitch"]["display_unit"] = unit.into()); }
    go("extra key in a row", &|j| keyed(j, t)["Threads"]["rows"][0]["class"] = "6g".into());
    go("no source", &|j| keyed(j, t)["Threads"]["source"] = "".into());
    go("twice", &|j| keyed(j, t)["Threads"]["rows"][0]["name"] = "M6".into());
    go("no rows", &|j| keyed(j, t)["Threads"]["rows"] = serde_json::json!([]));
    go("name with control characters", &|j| keyed(j, t)["Threads"]["rows"][0]["name"] = "M1\n\u{1b}[31m.6".into());
    go("table unnamed", &|j| { j["snapshot"]["var_names"].as_object_mut().unwrap().remove(&id(t)).unwrap(); });
    go("size of a scalar", &|j| keyed(j, s)["Size"]["table"] = id(wide).into());
    go("size of a size", &|j| keyed(j, s)["Size"]["table"] = id(w).into());
    go("size of itself", &|j| keyed(j, s)["Size"]["table"] = id(s).into());
    go("size's pitch a scalar", &|j| { let k = keyed(j, w); println!("   written {}", k); k["Size"]["size"]["Written"]["pitch"] = serde_json::json!({"Var": {"var": id(wide), "dim": "Scalar"}}); });
    go("size's pitch its own", &|j| keyed(j, w)["Size"]["size"]["Written"]["pitch"] = serde_json::json!({"Size": {"size": id(w), "length": "Pitch"}}));
    go("kind and def differ", &|j| j["snapshot"]["vars"][id(s)]["kind"] = "ThreadTable".into());
    go("size length named lead", &|j| keyed(j, w)["Size"]["size"]["Written"]["pitch"] = serde_json::json!({"Size": {"size": id(s), "length": "Lead"}}));
}

/// The words.
#[test]
fn q7_words() {
    let (doc, t) = coarse("q7");
    let (doc, s) = decl(doc, "s", VarDecl::size(t, row("M6")));
    let (doc, p) = post(doc, pit("s"));
    for n in ["M6x0.75", "1/4-20", "M6\nx: built", "M24 "] {
        let Ok(name) = ThreadName::new(n) else { println!("{n:?} no name"); continue };
        let d = define(&doc, s, VarDecl::size(t, ThreadSize::Row(name))).unwrap();
        println!("{n:?}: {}", say(&d, failure(&run(&d), p).unwrap()));
    }
    println!("value on table: {:?}", doc.apply(&DocEdit::SetVarValue { var: t.into(), value: FreeValue::Continuous(1.0) }, Tol::witness()).map(|_| ()).map_err(|e| say(&doc, &e)));
    println!("its recourse: {:?}", define(&doc, t, VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0))).map(|_| ()).map_err(|e| say(&doc, &e)));
}

/// A family whose place reads a size that reads the index, against the same by plain definitions.
#[test]
fn q8_family() {
    for through in [false, true] {
        let (doc, t) = coarse("q8");
        let (doc, slab) = crate::blocks::block(doc, (-1.0, 9.0), (-1.0, 9.0), 1.0);
        let (doc, i) = fixture::index(doc, "i", 3);
        let along = Formula::mul(fixture::scalar_of(i), len(2.0)).unwrap();
        let (doc, x) = if through {
            let (doc, _) = decl(doc, "s", VarDecl::size(t, wr(along, mm(1.0))));
            (decl(doc, "u", VarDecl::size(t, wr(Formula::mul(scl(1.0), dia("s")).unwrap(), mm(1.0)))).0, dia("u"))
        } else { (decl(doc, "u", VarDecl::Defined(along)).0, named("u")) };
        let (doc, b) = crate::blocks::block(doc, (0.0, 1.0), (0.0, 1.0), 0.5);
        let (doc, fam) = fixture::family_of(doc, b, vec![(Coord::slide(TargetAxis::X), x)]);
        let _ = slab;
        let ev = run(&doc);
        println!("through {through}: {:?}", match ev.usable(fam) { Ok(v) => format!("{:?}", v.payload).chars().take(120).collect::<String>(), Err(e) => format!("{e:?}") });
        println!("   recomputed {}", ev.recomputed);
    }
}

// ---- The reread of the mends.

struct Scene { doc: ProfileDoc, union: RecipeNodeId, x: RecipeNodeId, y: RecipeNodeId }
fn scene() -> Scene {
    let cd = crate::corpus::blocks_on_one_floor::document();
    let ex: Vec<_> = cd.doc.ids().into_iter().filter(|&i| matches!(cd.doc.node(i), Some(Node::Extrude { .. }))).collect();
    let t = VarDecl::Threads(ThreadTable::iso_metric_coarse());
    let (doc, a) = decl(cd.doc, "t", t.clone());
    let (doc, _) = decl(doc, "u", t);
    let (doc, _) = decl(doc, "wide", VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0e-3)));
    let (doc, _) = decl(doc, "a", VarDecl::size(a, row("M6")));
    let (doc, _) = decl(doc, "b", VarDecl::size(a, row("M6")));
    Scene { doc, union: cd.result.unwrap(), x: ex[1], y: ex[2] }
}
fn high(doc: ProfileDoc, n: RecipeNodeId, f: Formula) -> ProfileDoc {
    step(doc, DocEdit::SetParam { node: n, slot: SlotId::Distance, value: f.into(), fresh: vec![] }).0
}
fn caps(s: &Scene, doc: &ProfileDoc, ev: &Evaluation<f64>, kept: &coincide::KeptProofs) -> String {
    let Ok(v) = ev.usable(s.union) else { return format!("union not built: {:?}", failure(ev, s.union).map(|e| say(doc, e))) };
    let rows = v.coincidences.to_vec();
    let asked = [(s.union, &rows[..])];
    let proofs = coincide::prove_keeping(doc, &asked, None, Tol::witness(), &Stop::default(), kept).unwrap().remove(0);
    let ends: Vec<_> = rows.iter().zip(&proofs).filter(|(r, _)| { let c = format!("{:?}", r.cells); c.matches("End").count() >= 2 && !c.contains("ertex") })
        .map(|(_, p)| matches!(p, coincide::Proof::Structural(_))).collect();
    format!("caps proven {ends:?}, {} of {}", proofs.iter().filter(|p| matches!(p, coincide::Proof::Structural(_))).count(), proofs.len())
}

#[test]
fn r1_proofs() {
    let s = scene();
    let t = s.doc.var_named("t").unwrap();
    let u = s.doc.var_named("u").unwrap();
    let two = || scl(2.0);
    let (p, d) = (pit as fn(&str) -> Formula, dia as fn(&str) -> Formula);
    let add = |a, b| Formula::add(a, b).unwrap();
    let mul = |a, b| Formula::mul(a, b).unwrap();
    let cases: Vec<(&str, bool, VarDecl, Formula, Formula)> = vec![
        ("M6 M6", true, VarDecl::size(t, row("M6")), p("a"), p("b")),
        ("M6 M7", false, VarDecl::size(t, row("M7")), p("a"), p("b")),
        ("M6 of two tables", false, VarDecl::size(u, row("M6")), p("a"), p("b")),
        ("pitch and wide", false, VarDecl::size(t, row("M6")), p("a"), named("wide")),
        ("pitch and 1 mm", false, VarDecl::size(t, row("M6")), p("a"), mm(1.0)),
        ("2p and p+p, M6 M6", true, VarDecl::size(t, row("M6")), mul(two(), p("a")), add(p("b"), p("b"))),
        ("2p and p+p, M6 M7", false, VarDecl::size(t, row("M7")), mul(two(), p("a")), add(p("b"), p("b"))),
        ("d and 6p of M6", false, VarDecl::size(t, row("M6")), d("a"), mul(scl(6.0), p("b"))),
        ("p+d and d+p, M6 M6", true, VarDecl::size(t, row("M6")), add(p("a"), d("a")), add(d("b"), p("b"))),
        ("written reading a", true, VarDecl::size(u, wr(d("a"), p("a"))), p("a"), p("b")),
        ("written reading a's pitch as diameter", true, VarDecl::size(u, wr(p("a"), d("a"))), p("a"), d("b")),
        ("written 1 mm", false, VarDecl::size(t, wr(mm(6.0), mm(1.0))), p("a"), p("b")),
    ];
    let b = s.doc.var_named("b").unwrap();
    for (what, want, def, x, y) in cases {
        let doc = define(&s.doc, b, def).unwrap();
        let doc = high(high(doc, s.x, x), s.y, y);
        let ev = run(&doc);
        let got = caps(&s, &doc, &ev, &coincide::KeptProofs::default());
        let back = load(&save(&doc, Tol::witness()).unwrap(), Tol::witness()).unwrap();
        let again = caps(&s, &back, &run(&back), &coincide::KeptProofs::default());
        let (named, _) = step(doc.clone(), DocEdit::RenameVar { var: t.into(), name: Some(vn("other_name")) });
        let renamed = caps(&s, &named, &run(&named), &coincide::KeptProofs::default());
        println!("{} {what}: want {want}; {got}; loaded same {}; renamed same {}", if got.contains(&format!("[{want}]")) { "ok  " } else { "BAD " }, again == got, renamed == got);
    }
}

/// One store and one prior through a run of edits, against a fresh door and a fresh run each time.
#[test]
fn r2_edits_in_a_row() {
    let s = scene();
    let t = s.doc.var_named("t").unwrap();
    let u = s.doc.var_named("u").unwrap();
    let b = s.doc.var_named("b").unwrap();
    let table = |f: &dyn Fn(&ThreadRow) -> ThreadRow| VarDecl::Threads(ThreadTable::new("x", ThreadTable::iso_metric_coarse().rows().iter().map(f).collect()).unwrap());
    let pitch = |n: &'static str, v: f64| table(&move |r: &ThreadRow| if r.name == tn(n) { ThreadRow { pitch: WrittenLength::in_unit(v, MM), ..r.clone() } } else { r.clone() });
    let swapped = table(&|r: &ThreadRow| if r.name == tn("M6") { ThreadRow { name: tn("M7"), ..r.clone() } } else if r.name == tn("M7") { ThreadRow { name: tn("M6"), ..r.clone() } } else { r.clone() });
    let gone = VarDecl::Threads(ThreadTable::new("x", ThreadTable::iso_metric_coarse().rows().iter().filter(|r| r.name != tn("M6")).cloned().collect()).unwrap());
    let all = VarDecl::Threads(ThreadTable::iso_metric_coarse());
    let kept = coincide::KeptProofs::default();
    let mut doc = high(high(s.doc.clone(), s.x, pit("a")), s.y, pit("b"));
    let mut ev = run(&doc);
    println!("start: {}", caps(&s, &doc, &ev, &kept));
    let say_ev = |doc: &ProfileDoc, e: &Evaluation<f64>| doc.ids().into_iter().map(|n| match e.usable(n) { Ok(v) => format!("{:?}{:?}", v.coincidences, v.content_key), Err(_) => format!("{:?}", failure(e, n)) }).collect::<Vec<_>>();
    for (what, var, def) in [
        ("b to M7", b, VarDecl::size(t, row("M7"))),
        ("t's M6 and M7 swap", t, swapped),
        ("t back", t, all.clone()),
        ("b to M6", b, VarDecl::size(t, row("M6"))),
        ("t's M6 pitch 1.2", t, pitch("M6", 1.2)),
        ("t's M6 gone", t, gone),
        ("t back", t, all.clone()),
        ("b to u", b, VarDecl::size(u, row("M6"))),
        ("u's M6 pitch 1.2", u, pitch("M6", 1.2)),
        ("t's M6 pitch 1.2", t, pitch("M6", 1.2)),
        ("b to t", b, VarDecl::size(t, row("M6"))),
    ] {
        doc = define(&doc, var, def).unwrap();
        ev = run_with_prior(&doc, &ev);
        let fresh = run(&doc);
        let (got, cold) = (caps(&s, &doc, &ev, &kept), caps(&s, &doc, &fresh, &coincide::KeptProofs::default()));
        println!("{what}: recomputed {}; {got}; fresh door same {}; fresh run same {}", ev.recomputed, got == cold, say_ev(&doc, &ev) == say_ev(&doc, &fresh));
    }
}

/// Circles drawn by sizes, whose radii are flow-bearing: one prior through a run of edits.
#[test]
fn r3_circles() {
    let (doc, t) = coarse("r3");
    let (doc, u) = decl(doc, "u", VarDecl::Threads(ThreadTable::iso_metric_coarse()));
    let (doc, s) = decl(doc, "s", VarDecl::size(t, row("M6")));
    let (doc, v) = decl(doc, "v", VarDecl::size(t, row("M6")));
    let _ = v;
    let mut doc = doc;
    let mut ex = vec![];
    for (f, x) in [(pit("s"), 0.0), (pit("v"), 20.0), (Formula::mul(scl(0.5), dia("s")).unwrap(), 40.0)] {
        let (d, p) = insert(doc, Node::Profile(ProfileProgram { loops: vec![LoopProgram::Circle { centre: [mm(x), mm(0.0)], radius: f }.into()], ids: vec![], on: None, ..fixture::desc(vec![]) }));
        let (d, e) = insert(d, Node::Extrude { profile: p.into(), distance: mm(10.0), slide: straight() });
        doc = d;
        ex.push(e);
    }
    let mut ev = run(&doc);
    for (what, def) in [
        ("M6 to M7, pitch alike", VarDecl::size(t, row("M7"))), ("M7 to M7 of u", VarDecl::size(u, row("M7"))),
        ("to written 7 x 1", VarDecl::size(t, wr(mm(7.0), mm(1.0)))), ("to v's lengths", VarDecl::size(t, wr(dia("v"), pit("v")))),
        ("to M6", VarDecl::size(t, row("M6"))), ("M6 again", VarDecl::size(t, row("M6"))),
    ] {
        doc = define(&doc, s, def).unwrap();
        ev = run_with_prior(&doc, &ev);
        let fresh = run(&doc);
        let key = |e: &Evaluation<f64>| ex.iter().map(|&n| format!("{:?}", e.usable(n).ok().map(|v| v.content_key))).collect::<Vec<_>>();
        println!("{what}: recomputed {}, keys as a fresh run's {}", ev.recomputed, key(&ev) == key(&fresh));
    }
}

/// The spelling: lower_alike over a family, a split part against its host, and back.
#[test]
fn r4_parts() {
    use crate::fixture::resolver::PartStore;
    let (doc, t) = coarse("r4");
    let (doc, _) = decl(doc, "s", VarDecl::size(t, row("M6")));
    let (doc, _) = decl(doc, "h", VarDecl::size(t, row("M6")));
    let (doc, a) = post(doc, pit("s"));
    let (doc, b) = post(doc, pit("h"));
    let (doc, pa) = fixture::place(doc, a);
    let (doc, _pb) = fixture::place(doc, b);
    let cut = doc.upstream(a).into_iter().chain([a, pa]).collect();
    match split(&doc, &cut, DocumentId::derive("r4-part"), Tol::witness(), None, &Stop::default()) {
        Err(e) => println!("split refused: {e}"),
        Ok(out) => {
            let tables = |d: &ProfileDoc| d.var_ids().into_iter().filter(|&v| d.var(v).unwrap().def().threads().is_some()).map(|v| (v, d.var_name(v).map(|n| n.to_string()))).collect::<Vec<_>>();
            let sizes = |d: &ProfileDoc| d.var_ids().into_iter().filter_map(|v| Some((d.var_name(v)?.to_string(), d.var(v)?.def().size()?.table()))).collect::<Vec<_>>();
            println!("part {:?} {:?}", tables(&out.part), sizes(&out.part));
            println!("rest {:?} {:?}", tables(&out.remainder), sizes(&out.remainder));
            let mut store = PartStore::default();
            store.insert(out.part.clone(), Tol::witness());
            let store: std::sync::Arc<dyn PartResolver> = std::sync::Arc::new(store);
            match inline(&out.remainder, out.instance, &store, Tol::witness()) {
                Err(e) => println!("inline refused {e}"),
                Ok(back) => println!("back {:?} {:?}", tables(&back.doc), sizes(&back.doc)),
            }
        }
    }
}

/// What the door says to do about M6 against M7.
#[test]
fn r5_recourse() {
    let s = scene();
    let t = s.doc.var_named("t").unwrap();
    for (what, other, y) in [("M6 and M7", row("M7"), pit("b")), ("M6 and wide", row("M6"), named("wide"))] {
        let doc = define(&s.doc, s.doc.var_named("b").unwrap(), VarDecl::size(t, other)).unwrap();
        let doc = high(high(doc, s.x, pit("a")), s.y, y);
        let ev = run(&doc);
        let rows = ev.value(s.union).unwrap().coincidences.to_vec();
        let asked = [(s.union, &rows[..])];
        let proofs = coincide::prove(&doc, &asked, None, Tol::witness(), &Stop::default()).unwrap().remove(0);
        for (r, p) in rows.iter().zip(&proofs) {
            let c = format!("{:?}", r.cells);
            if c.matches("End").count() >= 2 && !c.contains("ertex") { let p = format!("{p:?}"); println!("{what}: {} … {}", &p[..p.len().min(200)], &p[p.len().saturating_sub(300)..]); }
        }
    }
}

/// A part that holds a table, inlined twice into a host that holds its own.
#[test]
fn r6_inlined() {
    use crate::fixture::resolver::PartStore;
    let (part, t) = coarse("r6-part");
    let (part, _) = decl(part, "s", VarDecl::size(t, row("M6")));
    let (part, block) = post(part, pit("s"));
    let mut store = PartStore::new();
    let (pinned, _) = store.insert_part((part, block), Tol::witness());
    let (host, t) = coarse("r6-host");
    let (host, _) = decl(host, "own", VarDecl::size(t, row("M6")));
    let (host, i) = insert(host, fixture::mated_instance(pinned.clone()));
    let (host, j) = insert(host, fixture::mated_instance(pinned));
    let store: std::sync::Arc<dyn PartResolver> = std::sync::Arc::new(store);
    let (host, _) = step(host, DocEdit::RenameVar { var: t.into(), name: Some(vn("host_threads")) });
    let one = inline(&host, i, &store, Tol::witness()).map_err(|e| e.to_string()).unwrap().doc;
    let mut one = one;
    for n in ["threads", "s"] { one = step(one.clone(), DocEdit::RenameVar { var: one.var_named(n).unwrap().into(), name: Some(vn(&format!("{n}_1"))) }).0; }
    let doc = inline(&one, j, &store, Tol::witness()).map_err(|e| e.to_string()).unwrap().doc;
    let sizes: Vec<VarId> = doc.var_ids().into_iter().filter(|&v| doc.var(v).unwrap().def().size().is_some()).collect();
    for &v in &sizes { let d = doc.var(v).unwrap().def().size().unwrap(); println!("{:?} of table {:?}", doc.var_name(v).map(|n| n.to_string()), doc.var_name(d.table()).map(|n| n.to_string())); }
    let mut doc = doc;
    let mut p = vec![];
    for (k, &v) in sizes.iter().enumerate() {
        let n = doc.var_name(v).unwrap().to_string();
        let (d, id) = decl(doc, &format!("p{k}"), VarDecl::Defined(Formula::mul(scl(1.0), pit(&n)).unwrap()));
        doc = d; p.push(id);
    }
    for a in 0..p.len() { for b in a + 1..p.len() { println!("{a} {b} alike {}", doc.lower_alike(p[a], p[b])); } }
}

/// Controls: two free lengths for r1's 2p, and for r5's recourse.
#[test]
fn r7_controls() {
    let s = scene();
    let show = |what: &str, doc: ProfileDoc| {
        let ev = run(&doc);
        let rows = ev.value(s.union).unwrap().coincidences.to_vec();
        let asked = [(s.union, &rows[..])];
        let proofs = coincide::prove(&doc, &asked, None, Tol::witness(), &Stop::default()).unwrap().remove(0);
        for (r, p) in rows.iter().zip(&proofs) {
            let c = format!("{:?}", r.cells);
            if c.matches("End").count() >= 2 && !c.contains("ertex") { let p = format!("{p:?}"); println!("{what}: {} … {}", &p[..p.len().min(12)], &p[p.len().saturating_sub(200)..]); }
        }
        let cfg = ChecksConfig { connectedness: Advisory::Off, at_rest: Severity::Off, unproven_coincidence: Advisory::Warn, unused: Advisory::Off };
        let r = run_checks(&doc, &ev, &cfg, &Stop::default(), Tol::witness()).expect("checks");
        let f: Vec<_> = r.findings.iter().map(|f| say(&doc, f)).filter(|f| f.contains("the end cap of")).collect();
        println!("   {f:?}");
    };
    let w = || named("wide");
    show("2w and w+w", high(high(s.doc.clone(), s.x, Formula::mul(scl(2.0), w()).unwrap()), s.y, Formula::add(w(), w()).unwrap()));
    let (doc, _) = decl(s.doc.clone(), "thick", VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0e-3)));
    show("wide and thick", high(high(doc, s.x, w()), s.y, named("thick")));
    let doc = define(&s.doc, s.doc.var_named("b").unwrap(), VarDecl::size(s.doc.var_named("t").unwrap(), row("M7"))).unwrap();
    show("M6 and M7", high(high(doc, s.x, pit("a")), s.y, pit("b")));
}

/// An index counted by a measured count: who may read it now that `observed` follows an index.
#[test]
fn r8_measured_index() {
    let (doc, _) = coarse("r8");
    let (doc, a) = post(doc, mm(3.0));
    let (doc, b) = post(doc, mm(2.0));
    let (doc, m) = insert(doc, Node::measure(&MeasurePrimitive::Solids { of: Operand::Node(a) }));
    let n = fixture::value_of(&doc, m);
    let (doc, i) = fixture::index_of(doc, "i", n, None);
    println!("observed index {}; outputs {}", doc.observed().contains(&i), doc.observed_outputs(i).len());
    let wide = Formula::add(mm(5.0), Formula::mul(fixture::scalar_of(i), mm(2.0)).unwrap()).unwrap();
    let set = DocEdit::SetParam { node: b, slot: SlotId::Distance, value: wide.clone().into(), fresh: vec![] };
    match doc.apply(&set, Tol::witness()) {
        Ok(x) => { let t = save(&x.doc, Tol::witness()); println!("construction accepted; loads {}; run {:?}", t.ok().is_some_and(|t| load(&t, Tol::witness()).is_ok()), { let ev = run(&x.doc); failure(&ev, b).map(|e| say(&x.doc, e)) }); }
        Err(e) => println!("construction refused: {}", say(&doc, &e)),
    }
    let claim = Node::Assertion(Claim::Value { value: wide, bound: mm(1.0), relation: AssertionRelation::AtLeast });
    match doc.apply(&DocEdit::InsertNode { node: Box::new(claim), fresh: vec![] }, Tol::witness()) {
        Ok(x) => { let id = x.record.minted.unwrap(); let ev = run(&x.doc); println!("claim: {:?}; {:?}", ev.usable(id).is_ok(), failure(&ev, id).map(|e| say(&x.doc, e))); }
        Err(e) => println!("claim refused: {}", say(&doc, &e)),
    }
}
