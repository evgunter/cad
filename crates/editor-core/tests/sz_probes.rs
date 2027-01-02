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
