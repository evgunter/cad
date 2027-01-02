#![allow(warnings, clippy::all)]
#[path = "../blocks/mod.rs"]
mod blocks;
#[path = "../corpus/mod.rs"]
mod corpus;
#[path = "../fixture/mod.rs"]
mod fixture;
use editor_core::names::{EntityKey, EntityRef, Entry};
use editor_core::*;
use fixture::{insert, len, scl, table, tol};
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;
const HEIGHT: f64 = 0.007;
const DIR: &str = "/root/.local/share/cad-work/review-text-draws/fonts/";
fn n(s: &str) -> VarName {
    VarName::try_from(s.to_owned()).expect("name")
}
type Doc_ = ProfileDoc;
fn step(doc: &Doc_, e: &DocEdit<ProfileProgram>) -> Doc_ {
    apply(doc, e, tol()).expect("edit").doc
}
fn odd() -> Font {
    Font::new(std::fs::read(format!("{DIR}odd.ttf")).unwrap())
}
fn file(p: &str) -> Font {
    Font::new(std::fs::read(p).unwrap())
}
fn worded(label: &str, chars: &str, font: Font) -> Doc_ {
    let doc = ProfileDoc::empty_derived(label, tol());
    [
        ("word", VarDecl::text(chars)),
        ("font", VarDecl::Font(font)),
    ]
    .into_iter()
    .fold(doc, |d, (name, def)| {
        step(&d, &DocEdit::DeclareVar { name: n(name), def })
    })
}
fn entry() -> TextEntry<Formula> {
    TextEntry {
        text: Operand::Name(n("word")),
        font: Operand::Name(n("font")),
        height: len(HEIGHT),
        at: [len(0.0), len(0.0)],
        along: [scl(1.0), scl(0.0)],
        anchor: TextAnchor::default(),
    }
}
fn program(loops: Vec<LoopEntry<Formula>>) -> ProfileProgram<Formula> {
    ProfileProgram {
        loops,
        ids: vec![],
        on: None,
    }
}
fn extruded(
    doc: Doc_,
    loops: Vec<LoopEntry<Formula>>,
    d: f64,
) -> (Doc_, RecipeNodeId, RecipeNodeId) {
    let (doc, p) = insert(doc, Node::Profile(program(loops)));
    let (doc, e) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(d),
            slide: straight(),
        },
    );
    (doc, p, e)
}
fn raised(label: &str, chars: &str, font: Font, d: f64) -> (Doc_, RecipeNodeId, RecipeNodeId) {
    extruded(
        worded(label, chars, font),
        vec![LoopEntry::Text(entry())],
        d,
    )
}
fn plate(x: (f64, f64), y: (f64, f64)) -> Vec<LoopEntry<Formula>> {
    fixture::desc(vec![vec![(x.0, y.0), (x.1, y.0), (x.1, y.1), (x.0, y.1)]]).loops
}
fn rewritten(doc: &Doc_, chars: &str) -> Doc_ {
    define(doc, "word", VarDecl::text(chars))
}
fn define(doc: &Doc_, var: &str, def: VarDecl) -> Doc_ {
    step(
        doc,
        &DocEdit::DefineVar {
            var: doc.var_named(var).unwrap().into(),
            def,
            fresh: vec![],
        },
    )
}
fn ids(doc: &Doc_) -> Vec<CharId> {
    doc.var(doc.var_named("word").unwrap())
        .unwrap()
        .def()
        .text()
        .unwrap()
        .ids()
        .to_vec()
}
fn measure(body: &topo::Body<f64>) -> (f64, usize) {
    let pieces = body.solids().count();
    (
        topo::test_support::pinned_volume(
            "probe",
            &topo::test_support::finished("probe", body.clone(), tol()),
            tol(),
        )
        .volume,
        pieces,
    )
}
fn vol(doc: &Doc_, node: RecipeNodeId) -> Result<(f64, usize), String> {
    catch_unwind(AssertUnwindSafe(|| {
        let ev = fixture::run(doc, &EvalOptions::default());
        let bad = corpus::failures(&ev);
        if !bad.is_empty() {
            let id = ev
                .stands()
                .find_map(|(id, _)| ev.node_error(id).map(|e| e.kind.clone()));
            return Err(match id {
                Some(k) => test_support::said_text(&k),
                None => bad.join(";"),
            });
        }
        Ok(measure(&topo::Body::clone(&corpus::body_of(&ev, node))))
    }))
    .unwrap_or_else(|p| {
        Err(format!(
            "PANIC {}",
            p.downcast_ref::<String>()
                .cloned()
                .or(p.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default()
        ))
    })
}
fn account(f: &str) -> BTreeMap<char, (f64, usize, usize, f64)> {
    std::fs::read_to_string(format!("{DIR}{f}"))
        .unwrap()
        .lines()
        .map(|l| {
            let v: Vec<&str> = l.split('\t').collect();
            (
                char::from_u32(v[0].parse().unwrap()).unwrap(),
                (
                    v[1].parse().unwrap(),
                    v[2].parse().unwrap(),
                    v[3].parse().unwrap(),
                    v[4].parse().unwrap(),
                ),
            )
        })
        .collect()
}
fn names(doc: &Doc_, node: RecipeNodeId) -> BTreeSet<StableName> {
    let ev = fixture::run(doc, &EvalOptions::default());
    table(&ev, node).iter().map(|(n, _)| n.clone()).collect()
}

/// Every shipped character raised, engraved and embossed against the account.
#[test]
fn p1_shipped() {
    let acc = account("straight.tsv");
    let (mut ok, mut bad) = (0, 0);
    for (c, (area, pieces, holes, adv)) in &acc {
        if *pieces == 0 {
            continue;
        }
        let t = Instant::now();
        let (doc, _, tool) = raised("p1", &c.to_string(), Font::straight(), 0.001);
        let a = area * HEIGHT * HEIGHT;
        let r = vol(&doc, tool);
        let (pl, ph) = ((adv * HEIGHT + 0.01), 0.017);
        let (doc, _, pl_) = extruded(
            doc,
            plate((-0.005, adv * HEIGHT + 0.005), (-0.005, 0.012)),
            0.005,
        );
        let (doc2, t2) = fixture::slid(doc, pl_, tool, [0.0, 0.0, 0.0045]);
        let (e, eng) = insert(
            doc2.clone(),
            Node::Subtract {
                from: pl_.into(),
                tool: t2.into(),
            },
        );
        let (m, emb) = fixture::union_over(doc2, &[pl_, t2]);
        let rows = [
            (r, a * 0.001, *pieces),
            (vol(&e, eng), pl * ph * 0.005 - a * 0.0005, 1),
            (vol(&m, emb), pl * ph * 0.005 + a * 0.0005, 1),
        ];
        for (k, (got, want, p)) in rows.iter().enumerate() {
            match got {
                Ok((v, q)) if (v - want).abs() <= 1e-9 * want && q == p => ok += 1,
                other => {
                    bad += 1;
                    println!("BAD {c:?} row {k}: {other:?} want {want} {p}")
                }
            }
        }
        let _ = (holes, t);
    }
    println!("P1 ok={ok} bad={bad}");
}
#[test]
fn p2_odd() {
    let acc = account("odd.tsv");
    for c in "HABCDEFGIJKLefiUST".chars() {
        let (area, pieces, ..) = acc[&c];
        let (doc, _, t) = raised("p2", &c.to_string(), odd(), 0.001);
        println!(
            "P2 {c}: want area {area:.4} pieces {pieces}; got {:?}",
            vol(&doc, t).map(|(v, p)| (v / HEIGHT / HEIGHT / 0.001, p))
        );
    }
    for (s, want) in [
        ("MN", "0.7347 (the N lies in the M)"),
        ("OP", "0.7347"),
        ("QR", "0.4898"),
        ("fi", "lig 0.4082 3 pieces"),
        ("e\u{301}", "0.3265"),
        ("ST", "alt"),
        ("HA", ""),
    ] {
        let (doc, _, t) = raised("p2", s, odd(), 0.001);
        println!(
            "P2 {s}: want {want}; got {:?}",
            vol(&doc, t).map(|(v, p)| (v / HEIGHT / HEIGHT / 0.001, p))
        );
    }
    let (doc, _, t) = raised("p2", "A", file(&format!("{DIR}nocap.ttf")), 0.001);
    println!("P2 nocap {:?}", vol(&doc, t));
}
fn spans(doc: &Doc_, node: RecipeNodeId) -> String {
    let ev = fixture::run(doc, &EvalOptions::default());
    if let bad @ [_, ..] = &corpus::failures(&ev)[..] {
        return format!("{bad:?}");
    }
    let b = corpus::body_of(&ev, node);
    let (mut l, mut h) = ([1e9f64; 2], [-1e9f64; 2]);
    for (v, _) in b.vertices() {
        let p = fixture::point(&b, v);
        l = [l[0].min(p.x), l[1].min(p.y)];
        h = [h[0].max(p.x), h[1].max(p.y)];
    }
    format!("x {:.6}..{:.6} y {:.6}..{:.6}", l[0], h[0], l[1], h[1])
}
#[test]
fn p3_places() {
    let rules = || file("../text-outlines/tests/fonts/made/rules.ttf");
    for s in ["a", "αα", "אאא", "אaא"] {
        for a in [TextAlong::Start, TextAlong::Middle, TextAlong::End] {
            let (doc, _, t) = extruded(
                worded("p3", s, rules()),
                vec![LoopEntry::Text(TextEntry {
                    anchor: TextAnchor {
                        along: a,
                        across: TextAcross::Baseline,
                    },
                    ..entry()
                })],
                0.001,
            );
            println!(
                "P3 {s} {a:?} {}",
                catch_unwind(AssertUnwindSafe(|| spans(&doc, t))).unwrap_or("PANIC".into())
            );
        }
    }
    let acc = account("straight.tsv");
    let want: f64 = "Rg8%".chars().map(|c| acc[&c].0).sum();
    for (x, y) in [
        (3.0, 4.0),
        (-1.0, 0.3),
        (1e-200, 1e-200),
        (1e300, 1e300),
        (1e-310, 0.0),
        (1e-320, 3e-320),
        (0.0, -7.0),
        (1e-9, 1.0),
        (1.0, 1e-17),
    ] {
        for al in [TextAlong::Start, TextAlong::Middle, TextAlong::End] {
            for ac in [TextAcross::Baseline, TextAcross::Middle, TextAcross::Top] {
                let (doc, _, t) = extruded(
                    worded("p3", "Rg8%", Font::straight()),
                    vec![LoopEntry::Text(TextEntry {
                        along: [scl(x), scl(y)],
                        at: [len(0.1), len(-0.2)],
                        anchor: TextAnchor {
                            along: al,
                            across: ac,
                        },
                        ..entry()
                    })],
                    0.001,
                );
                match vol(&doc, t) {
                    Ok((v, p)) if (v / (want * HEIGHT * HEIGHT * 0.001) - 1.0).abs() < 1e-8 => {}
                    o => println!("P3 BAD along {x},{y} {al:?} {ac:?}: {o:?}"),
                }
            }
        }
    }
    for h in [
        1e-300, 1e-12, 1e-9, 1e-7, 1e-6, 1e-5, 1e-4, 1.0, 1e3, 1e6, 1e9, 1e150, 1e300,
    ] {
        let (doc, _, t) = extruded(
            worded("p3", "R8", Font::straight()),
            vec![LoopEntry::Text(TextEntry {
                height: len(h),
                ..entry()
            })],
            h.clamp(1e-4, 1e3),
        );
        let want: f64 = "R8".chars().map(|c| acc[&c].0).sum::<f64>() * h * h * h.clamp(1e-4, 1e3);
        println!(
            "P3 height {h:e}: {:?}",
            vol(&doc, t).map(|(v, p)| (v / want, p))
        );
    }
    for at in [1e3, 1e6, 1e9, 1e300] {
        let (doc, _, t) = extruded(
            worded("p3", "R8", Font::straight()),
            vec![LoopEntry::Text(TextEntry {
                at: [len(at), len(at)],
                ..entry()
            })],
            0.001,
        );
        println!("P3 at {at:e}: {:?}", vol(&doc, t));
    }
}
#[test]
fn p5_words() {
    let doc = ProfileDoc::empty_derived("w", tol());
    for (font, s) in [
        (Font::straight(), "OO"),
        (Font::straight(), "i:"),
        (odd(), "e\u{301}"),
        (odd(), "fi"),
    ] {
        let (doc, _, t) = raised("p5", s, font, 0.001);
        let all = names(&doc, t);
        let mut by: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for nm in &all {
            by.entry(test_support::said_text(&doc.spoken_name(nm)))
                .or_default()
                .push(serde_json::to_string(nm).unwrap());
        }
        let twice: Vec<_> = by.iter().filter(|(_, v)| v.len() > 1).collect();
        println!(
            "P5 {s:?}: {} names, {} words, {} said twice",
            all.len(),
            by.len(),
            twice.len()
        );
        if let Some((w, v)) = twice.first() {
            println!("   {w}\n     {}\n     {}", v[0], v[1]);
        }
        println!("   sample: {}", by.keys().next().unwrap());
        println!("   sample: {}", by.keys().last().unwrap());
    }
}
#[test]
fn p6_strings() {
    let long = "A".repeat(3000);
    for s in [
        "A\nB",
        "A\u{0}B",
        "A\u{200b}B",
        "\u{200b}",
        "\u{feff}",
        "\u{301}",
        "A\u{301}",
        "אA",
        "A א",
        "\u{1F600}",
        "\u{202e}AB",
        "\u{2028}",
        " A ",
        "A\u{ad}B",
        "A\u{a0}B",
        "A\u{fe0f}",
        "A\u{10ffff}",
        "\t",
    ] {
        for (fname, f) in [("straight", Font::straight()), ("odd", odd())] {
            let (doc, _, t) = raised("p6", s, f, 0.001);
            println!("P6 {fname} {s:?}: {:?}", vol(&doc, t));
        }
    }
    for (k, b) in [
        vec![],
        vec![0u8; 10],
        std::fs::read(format!("{DIR}odd.ttf")).unwrap()[..900].to_vec(),
    ]
    .into_iter()
    .enumerate()
    {
        let (doc, _, t) = raised("p6", "A", Font::new(b), 0.001);
        println!("P6 badfont {k}: {:?}", vol(&doc, t));
    }
    for f in [
        "NotoSansDevanagari-Regular.ttf",
        "Cantarell-Regular.otf",
        "JetBrainsMono-Regular-arrows.ttf",
        "EBGaramond08-Italic-capitals.otf",
    ] {
        let f2 = file(&format!("../text-outlines/tests/fonts/{f}"));
        for s in ["A", "l", "HIL", "->", "-"] {
            let (doc, _, t) = raised("p6", s, f2.clone(), 0.001);
            println!("P6 {f} {s}: {:?}", vol(&doc, t));
        }
    }
    let t0 = Instant::now();
    let (doc, p, _) = raised("p6", &long, Font::straight(), 0.001);
    let _ = (doc, p, t0);
}
#[test]
fn p8_cost() {
    for k in [1usize, 5, 10, 20, 50, 100] {
        let s: String = "PN104-B8R2".chars().cycle().take(k).collect();
        let (doc, _, tool) = raised("p8", &s, Font::straight(), 0.001);
        let t = Instant::now();
        let _ = fixture::run(&doc, &EvalOptions::default());
        let raise = t.elapsed();
        let adv = k as f64 * 0.006 + 0.01;
        let (doc, _, pl) = extruded(doc, plate((-0.005, adv), (-0.005, 0.012)), 0.005);
        let (doc, t2) = fixture::slid(doc, pl, tool, [0.0, 0.0, 0.0045]);
        let (doc, e) = insert(
            doc,
            Node::Subtract {
                from: pl.into(),
                tool: t2.into(),
            },
        );
        let t = Instant::now();
        let ev = fixture::run(&doc, &EvalOptions::default());
        let whole = t.elapsed();
        let bad = corpus::failures(&ev);
        let t = Instant::now();
        let doc2 = rewritten(&doc, &(s[..k - 1].to_owned() + "7"));
        let ev2 = evaluate::<f64>(
            &doc2,
            Some(&ev),
            &CancelToken::new(),
            &EvalOptions::default(),
            tol(),
        )
        .unwrap();
        let one = t.elapsed();
        let doc3 = step(
            &doc,
            &DocEdit::DeclareVar {
                name: n("other"),
                def: VarDecl::text("z"),
            },
        );
        let t = Instant::now();
        let _ = evaluate::<f64>(
            &doc3,
            Some(&ev),
            &CancelToken::new(),
            &EvalOptions::default(),
            tol(),
        )
        .unwrap();
        let none = t.elapsed();
        println!(
            "P8 {k} letters: raise {raise:?} engrave all {whole:?} edit one {one:?} unrelated {none:?} saved {} bytes bad {bad:?}",
            save(&doc, tol()).unwrap().len()
        );
        let _ = e;
        if whole.as_secs() > 240 {
            break;
        }
    }
}
fn letter_names(s: &BTreeSet<StableName>) -> usize {
    s.iter()
        .filter(|n| serde_json::to_string(n).unwrap().contains("Letter"))
        .count()
}
#[test]
fn p4_edits() {
    // where a name's face is, from its letter's start: kept names must keep their shape
    fn shapes(doc: &Doc_, node: RecipeNodeId) -> BTreeMap<String, Vec<[i64; 2]>> {
        let ev = fixture::run(doc, &EvalOptions::default());
        if !corpus::failures(&ev).is_empty() {
            return BTreeMap::new();
        }
        let body = corpus::body_of(&ev, node);
        let mut out = BTreeMap::new();
        for (nm, e) in table(&ev, node).iter() {
            if let Entry::Unique(EntityRef {
                key: EntityKey::Face(f),
                ..
            }) = e
            {
                let mut ps: Vec<[f64; 2]> = vec![];
                for v in fixture::face_vertices(&body, *f) {
                    let p = fixture::point(&body, v);
                    ps.push([p.x, p.y]);
                }
                let lo = ps.iter().fold(f64::INFINITY, |a, p| a.min(p[0]));
                let mut q: Vec<[i64; 2]> = ps
                    .iter()
                    .map(|p| {
                        [
                            ((p[0] - lo) * 1e9).round() as i64,
                            (p[1] * 1e9).round() as i64,
                        ]
                    })
                    .collect();
                q.sort();
                q.dedup();
                out.insert(serde_json::to_string(nm).unwrap(), q);
            }
        }
        out
    }
    for (font, a, b) in [
        (Font::straight(), "1001", "101"),
        (Font::straight(), "1001", "10001"),
        (Font::straight(), "AABA", "ABA"),
        (Font::straight(), "104", "204"),
        (Font::straight(), "i8%", "i8g%"),
        (Font::straight(), "i8%", "8%"),
        (odd(), "S", "ST"),
        (odd(), "ST", "S"),
        (odd(), "f", "fi"),
        (odd(), "fi", "f"),
        (odd(), "i", "fi"),
        (odd(), "e\u{301}", "e"),
        (odd(), "e", "e\u{301}"),
        (odd(), "He\u{301}", "e\u{301}"),
    ] {
        let (doc, _, t) = raised("p4", a, font, 0.001);
        let (x, y) = (shapes(&doc, t), shapes(&rewritten(&doc, b), t));
        let kept: Vec<_> = x.keys().filter(|k| y.contains_key(*k)).collect();
        let moved: Vec<_> = kept.iter().filter(|k| x[**k] != y[**k]).collect();
        println!(
            "P4 {a:?} -> {b:?}: {} then {}; kept {}, kept with another shape {}",
            x.len(),
            y.len(),
            kept.len(),
            moved.len()
        );
        if let Some(k) = moved.first() {
            println!("    {k}: {:?} -> {:?}", x[**k], y[**k]);
        }
    }
    let (doc, _, t) = raised("p4", "B8", Font::straight(), 0.001);
    let (x, y) = (
        shapes(&doc, t),
        shapes(&define(&doc, "font", VarDecl::Font(odd())), t),
    );
    println!("P4 font change B8: {} {}", x.len(), y.len());
    // an edit that states a character keeps an identity while the character differs
    let id = ids(&doc);
    let d2 = define(
        &doc,
        "word",
        VarDecl::Text(TextDecl {
            chars: "8B".into(),
            ids: Some(vec![Some(id[0]), Some(id[1])]),
        }),
    );
    let y = shapes(&d2, t);
    println!(
        "P4 stated ids: kept {} of {}",
        x.keys().filter(|k| y.contains_key(*k)).count(),
        x.len()
    );
}
#[test]
fn p10_reads_go() {
    let (doc, p, t) = raised("p10", "R2", Font::straight(), 0.001);
    for v in ["word", "font"] {
        match catch_unwind(AssertUnwindSafe(|| {
            apply(
                &doc,
                &DocEdit::DeleteVar {
                    var: doc.var_named(v).unwrap().into(),
                },
                tol(),
            )
            .map(|a| a.doc)
        })) {
            Ok(Ok(d)) => {
                println!("P10 delete {v}: {:?}", vol(&d, t));
                println!(
                    "   reload {:?}",
                    load(&save(&d, tol()).unwrap(), tol()).map(|l| l == d)
                );
            }
            Ok(Err(e)) => println!("P10 delete {v} refused {}", test_support::said_text(&e)),
            Err(_) => println!("P10 delete {v} PANIC"),
        }
        for (k, def) in [
            ("text", VarDecl::text("Q")),
            ("font", VarDecl::Font(Font::straight())),
            ("num", VarDecl::Defined(len(0.5))),
        ] {
            let r = catch_unwind(AssertUnwindSafe(|| {
                apply(
                    &doc,
                    &DocEdit::DefineVar {
                        var: doc.var_named(v).unwrap().into(),
                        def,
                        fresh: vec![],
                    },
                    tol(),
                )
                .map(|a| vol(&a.doc, t))
                .map_err(|e| test_support::said_text(&e))
            }));
            println!("P10 define {v} as {k}: {r:?}");
        }
        let r = apply(
            &doc,
            &DocEdit::RenameVar {
                var: doc.var_named(v).unwrap().into(),
                name: Some(n("renamed")),
            },
            tol(),
        )
        .map(|a| vol(&a.doc, t))
        .map_err(|e| test_support::said_text(&e));
        println!("P10 rename {v}: {r:?}");
    }
    // in place, then the loop goes
    let text = TextEntry {
        text: TextDecl::from("R2").into(),
        font: Font::straight().into(),
        ..entry()
    };
    let doc = ProfileDoc::empty_derived("p10b", tol());
    let mut loops = plate((-0.05, -0.02), (0.0, 0.01));
    loops.push(LoopEntry::Text(text.clone()));
    let (doc, p, t) = extruded(doc, loops, 0.001);
    let stored = match doc.node(p) {
        Some(Node::Profile(q)) => q.clone(),
        _ => panic!(),
    };
    println!("P10 vars {} files {}", doc.vars().len(), doc.files().len());
    let only = apply(
        &doc,
        &DocEdit::SetProgram {
            node: p,
            loops: plate((-0.05, -0.02), (0.0, 0.01)),
            ids: vec![stored.ids[0].iter().map(|i| Some(*i)).collect()],
            fresh: vec![],
        },
        tol(),
    );
    match only {
        Ok(a) => println!(
            "P10 loop gone: vars {} files {} {:?} reload {:?}",
            a.doc.vars().len(),
            a.doc.files().len(),
            vol(&a.doc, t),
            load(&save(&a.doc, tol()).unwrap(), tol()).map(|l| l == a.doc)
        ),
        Err(e) => println!("P10 loop gone refused {}", test_support::said_text(&e)),
    }
    // the same program written again with the text in place: do names hold?
    let before = names(&doc, t);
    let mut loops = plate((-0.05, -0.02), (0.0, 0.01));
    loops.push(LoopEntry::Text(text));
    let keep = stored
        .ids
        .iter()
        .map(|l| l.iter().map(|i| Some(*i)).collect())
        .collect::<Vec<Vec<_>>>();
    let again = step(
        &doc,
        &DocEdit::SetProgram {
            node: p,
            loops,
            ids: keep.clone(),
            fresh: vec![],
        },
    );
    let after = names(&again, t);
    println!(
        "P10 same in-place text restated: letter names {} kept {}",
        letter_names(&before),
        letter_names(&before.intersection(&after).cloned().collect())
    );
    // reordered, read by id
    let Some(Node::Profile(w)) = doc.node(p).map(|x| x.written(&doc)) else {
        panic!()
    };
    let mut l = w.loops.clone();
    l.reverse();
    let mut k = keep;
    k.reverse();
    let re = step(
        &doc,
        &DocEdit::SetProgram {
            node: p,
            loops: l,
            ids: k,
            fresh: vec![],
        },
    );
    println!(
        "P10 reordered: same names {} vars {}",
        names(&re, t) == before,
        re.vars().len()
    );
    // twice the same text variable in one profile, side by side
    let doc = worded("p10c", "R2", Font::straight());
    let up = TextEntry {
        at: [len(0.0), len(0.02)],
        ..entry()
    };
    let (doc, _, t) = extruded(
        doc,
        vec![LoopEntry::Text(entry()), LoopEntry::Text(up)],
        0.001,
    );
    println!(
        "P10 two texts of one string: {:?} names {}",
        vol(&doc, t),
        names(&doc, t).len()
    );
    let (doc2, _, t) = extruded(
        worded("p10d", "R2", Font::straight()),
        vec![LoopEntry::Text(entry()), LoopEntry::Text(entry())],
        0.001,
    );
    println!("P10 two texts in one place: {:?}", vol(&doc2, t));
    let mut loops = plate((-0.005, 0.02), (-0.005, 0.012));
    loops.push(LoopEntry::Text(entry()));
    let (d, _, t) = extruded(worded("p10e", "R8", Font::straight()), loops, 0.001);
    println!("P10 text in a plate (stencil): {:?}", vol(&d, t));
    let (d, _) = insert(
        worded("p10f", "R8", Font::straight()),
        Node::Profile(program(vec![LoopEntry::Text(entry())])),
    );
    let r = catch_unwind(AssertUnwindSafe(|| {
        apply(
            &d,
            &DocEdit::InsertNode {
                node: Box::new(Node::Path(program(vec![LoopEntry::Text(entry())]))),
                fresh: vec![],
            },
            tol(),
        )
        .map(|a| vol(&a.doc, t))
        .map_err(|e| test_support::said_text(&e))
    }));
    println!("P10 a path of a text: {r:?}");
    let huge = TextEntry {
        height: len(1e-8),
        ..entry()
    };
    let (d, _, t) = extruded(
        worded("p10g", "R8", Font::straight()),
        vec![LoopEntry::Text(huge)],
        0.001,
    );
    println!("P10 tiny: {:?}", vol(&d, t));
}
#[test]
fn p11_split() {
    for shared in [false, true] {
        p11(shared)
    }
}
fn p11(shared: bool) {
    let doc = worded("p11", "104", Font::straight());
    let doc = step(
        &doc,
        &DocEdit::DeclareVar {
            name: n("font2"),
            def: VarDecl::Font(Font::straight()),
        },
    );
    let doc = step(
        &doc,
        &DocEdit::DeclareVar {
            name: n("word3"),
            def: VarDecl::text("ABA"),
        },
    );
    let doc = step(
        &doc,
        &DocEdit::DeclareVar {
            name: n("word2"),
            def: VarDecl::text("7B"),
        },
    );
    let up = TextEntry {
        text: Operand::Name(n("word2")),
        at: [len(0.0), len(0.02)],
        ..entry()
    };
    let (doc, p1, e1) = extruded(
        doc,
        vec![LoopEntry::Text(entry()), LoopEntry::Text(up)],
        0.001,
    );
    let inplace = TextEntry {
        text: TextDecl::from("8").into(),
        font: Font::straight().into(),
        at: [len(0.0), len(0.1)],
        ..entry()
    };
    let (doc, p2, e2) = extruded(
        doc,
        vec![
            LoopEntry::Text(inplace),
            LoopEntry::Text(TextEntry {
                text: Operand::Name(n("word3")),
                at: [len(0.1), len(0.1)],
                font: Operand::Name(n(if shared { "font" } else { "font2" })),
                ..entry()
            }),
        ],
        0.001,
    );
    let doc = fixture::place(doc, e1).0;
    let doc = fixture::place(doc, e2).0;
    let out = fixture::split_world(
        &doc,
        &[p2, e2].into(),
        DocumentId::derive("p11-part"),
        tol(),
        None,
    );
    let out = match out {
        Ok(o) => o,
        Err(e) => {
            println!(
                "P11 shared={shared}: refused {}",
                test_support::said_text(&e)
            );
            return;
        }
    };
    println!(
        "P11 split: chars {} part vars {:?} files {} ; rest files {}",
        out.char_map.len(),
        out.part.var_names(),
        out.part.files().len(),
        out.remainder.files().len()
    );
    let (was, now) = (names(&doc, e2), names(&out.part, out.node_map[&e2]));
    let mapped: BTreeSet<StableName> = was
        .iter()
        .map(|nm| {
            refactor::remap_name(
                nm,
                &out.node_map,
                &out.step_map,
                &out.section_map,
                &out.strut_map,
                &out.char_map,
                &Default::default(),
            )
            .unwrap_or_else(|e| panic!("{e}"))
        })
        .collect();
    println!(
        "P11 names carried equal: {} of {}",
        mapped.intersection(&now).count(),
        now.len()
    );
    println!(
        "P11 volumes {:?} {:?}",
        vol(&doc, e2),
        vol(&out.part, out.node_map[&e2])
    );
    let part = out.part.clone();
    let (part2, inst) = (
        part,
        out.remainder
            .ids()
            .into_iter()
            .find(|i| matches!(out.remainder.node(*i), Some(Node::InstantiatePart { .. })))
            .unwrap(),
    );
    let store: std::sync::Arc<dyn PartResolver> = std::sync::Arc::new(test_support_store(part2));
    match inline(&out.remainder, inst, &store, tol()) {
        Ok(back) => {
            let node = back.node_map[&out.node_map[&e2]];
            let m: BTreeSet<StableName> = now
                .iter()
                .map(|nm| {
                    refactor::remap_name(
                        nm,
                        &back.node_map,
                        &back.step_map,
                        &back.section_map,
                        &back.strut_map,
                        &back.char_map,
                        &Default::default(),
                    )
                    .unwrap()
                })
                .collect();
            println!(
                "P11 inline: chars {} vars {:?} files {} names equal {}",
                back.char_map.len(),
                back.doc.var_names(),
                back.doc.files().len(),
                m == names(&back.doc, node)
            );
        }
        Err(e) => println!("P11 inline refused {}", test_support::said_text(&e)),
    }
    println!(
        "P11 reload part {:?}",
        load(&save(&out.part, tol()).unwrap(), tol()).map(|l| l == out.part)
    );
}
#[test]
fn p12_fillet() {
    for (a, b, want) in [
        ("B14", "X14", "holds"),
        ("B14", "B1", "gone"),
        ("B14", "B1Z4", "holds"),
        ("B14", "4", "holds"),
        ("444", "44", "?"),
        ("B14", "", "gone"),
    ] {
        let big = TextEntry {
            height: len(0.7),
            ..entry()
        };
        let (doc, _, t) = extruded(
            worded("p12", a, Font::straight()),
            vec![LoopEntry::Text(big)],
            0.2,
        );
        let id = *ids(&doc).last().unwrap();
        let all = names(&doc, t);
        let pick: Vec<StableName> = all
            .iter()
            .filter(|nm| {
                nm.kind == EntityKind::Edge
                    && serde_json::to_string(nm)
                        .unwrap()
                        .contains(&serde_json::to_string(&id).unwrap())
            })
            .filter(|nm| format!("{nm:?}").contains("LateralEdge"))
            .take(1)
            .cloned()
            .collect();
        if pick.is_empty() {
            println!(
                "P12 no vertical edge; e.g. {:?}",
                all.iter()
                    .filter(|n| n.kind == EntityKind::Edge)
                    .take(3)
                    .collect::<Vec<_>>()
            );
        }
        let (doc, f) = insert(
            doc,
            Node::Fillet {
                radius: len(0.01),
                selection: Operand::select(Operand::output(t, 0), pick.clone()),
            },
        );
        println!("P12 {a}->{b} ({want}): before {:?}", vol(&doc, f));
        println!("     after {:?}", vol(&rewritten(&doc, b), f));
    }
}

fn test_support_store(d: Doc_) -> fixture::resolver::PartStore {
    let mut s = fixture::resolver::PartStore::default();
    s.insert(d, tol());
    s
}
#[test]
fn p9_memo() {
    let (doc, _, t) = raised("p9", "A8", Font::straight(), 0.001);
    let ev = fixture::run(&doc, &EvalOptions::default());
    let first = names(&doc, t);
    for (k, d2) in [
        (
            "fresh ids",
            define(
                &doc,
                "word",
                VarDecl::Text(TextDecl {
                    chars: "A8".into(),
                    ids: Some(vec![None, None]),
                }),
            ),
        ),
        ("swapped ids", {
            let i = ids(&doc);
            define(
                &doc,
                "word",
                VarDecl::Text(TextDecl {
                    chars: "A8".into(),
                    ids: Some(vec![Some(i[1]), Some(i[0])]),
                }),
            )
        }),
        ("B8", rewritten(&doc, "B8")),
        ("blank", rewritten(&doc, "")),
        ("odd font", define(&doc, "font", VarDecl::Font(odd()))),
    ] {
        let warm = evaluate::<f64>(
            &d2,
            Some(&ev),
            &CancelToken::new(),
            &EvalOptions::default(),
            tol(),
        )
        .unwrap();
        let cold = fixture::run(&d2, &EvalOptions::default());
        let s = |e: &Evaluation<f64>| match e.node_error(t) {
            Some(k) => format!("{k:?}"),
            None => match e.table_at(t) {
                Some(tb) => format!(
                    "{:?}",
                    tb.iter().map(|(n, _)| n.clone()).collect::<Vec<_>>()
                ),
                None => format!("{:?}", corpus::failures(e)),
            },
        };
        println!(
            "P9 {k}: warm==cold {} same as first {}",
            s(&warm) == s(&cold),
            s(&cold) == s(&ev)
        );
    }
    // blank then missing character, warm from the failure
    let blank = rewritten(&doc, "");
    let evb = fixture::run(&blank, &EvalOptions::default());
    let miss = rewritten(&blank, "\u{6f22}");
    let w = evaluate::<f64>(
        &miss,
        Some(&evb),
        &CancelToken::new(),
        &EvalOptions::default(),
        tol(),
    )
    .unwrap();
    println!(
        "P9 failure after failure: {:?}",
        corpus::failures(&w)
            .iter()
            .map(|s| s.contains("NoCharacter"))
            .collect::<Vec<_>>()
    );
}

#[test]
fn p13_interval() {
    use geom_core::interval::Interval;
    for (s, h) in [("R8%", HEIGHT), ("B", 1.0), ("A", 100.0)] {
        let (doc, p, t) = extruded(
            worded("p13", s, Font::straight()),
            vec![LoopEntry::Text(TextEntry {
                height: len(h),
                along: [scl(3.0), scl(1.0)],
                anchor: TextAnchor {
                    along: TextAlong::Middle,
                    across: TextAcross::Middle,
                },
                ..entry()
            })],
            0.01,
        );
        let ev = evaluate::<Interval>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol(),
        )
        .unwrap();
        println!(
            "P13 {s} {h}: {:?} {:?}",
            ev.node_error(p).map(|e| test_support::said_text(&e.kind)),
            ev.node_error(t).map(|e| test_support::said_text(&e.kind))
        );
    }
}
#[test]
fn p13_box() {
    use geom_core::interval::Interval;
    for (lo, hi) in [(-1e-4, 1e-4), (-0.5, 0.5), (-2.0, 2.0)] {
        let doc = step(
            &worded("p13b", "R8", Font::straight()),
            &DocEdit::DeclareVar {
                name: n("h"),
                def: VarDecl::Free(FreeVar::Continuous {
                    dim: Dimension::Length,
                    value: 1.0,
                    display_unit: UnitSym::canonical_for(Dimension::Length),
                    distribution: Some(Distribution::Uniform { lo, hi }),
                }),
            },
        );
        let (doc, p, t) = extruded(
            doc,
            vec![LoopEntry::Text(TextEntry {
                height: Formula::named(n("h"), Dimension::Length),
                ..entry()
            })],
            0.1,
        );
        let root = analysis::ParamBox::of(&analysis::analyzed_box(
            &doc,
            &analysis::AnalysisPolicy::default(),
        ));
        let o = EvalOptions {
            param_box: Some(std::sync::Arc::new(root)),
            ..EvalOptions::default()
        };
        let r = catch_unwind(AssertUnwindSafe(|| {
            let ev =
                evaluate::<geom_core::Sym<Interval>>(&doc, None, &CancelToken::new(), &o, tol())
                    .unwrap();
            (
                ev.node_error(p).map(|e| test_support::said_text(&e.kind)),
                ev.node_error(t).map(|e| test_support::said_text(&e.kind)),
            )
        }));
        println!("P13 box h in 1+[{lo},{hi}]: {r:?}");
    }
}
#[test]
fn p15_keep() {
    let (doc, p, t) = raised("p15", "R2", Font::straight(), 0.001);
    let before = names(&doc, t);
    let Some(Node::Profile(w)) = doc.node(p).map(|x| x.written(&doc)) else {
        panic!()
    };
    let stored = match doc.node(p) {
        Some(Node::Profile(q)) => q.ids.clone(),
        _ => panic!(),
    };
    println!(
        "P15 shape of a text {:?}, steps {:?}",
        w.loops[0].shape(),
        stored
    );
    let grid = keep_grid(&w.loops, &[vec![]]).unwrap();
    println!("P15 grid {grid:?}");
    let e = step(
        &doc,
        &DocEdit::SetProgram {
            node: p,
            loops: w.loops.clone(),
            ids: grid,
            fresh: vec![],
        },
    );
    println!(
        "P15 letter names {} kept {}",
        letter_names(&before),
        letter_names(&before.intersection(&names(&e, t)).cloned().collect())
    );
}
