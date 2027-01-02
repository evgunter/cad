//! Review probes of PR 12429: stores.
use super::*;
use pncad::document as d;
use pncad::workspace::{Area, Backend, DirBackend, HistoryArea, HistoryNode, Missing, Replaces, Workspace, store, version_of};
use std::time::Instant;
fn t() -> Tol { Tol::witness() }
fn big() -> Vec<u8> { (0u32..1_048_576).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect() }
fn hollow(doc: &d::ProfileDoc, name: &str, bytes: &[u8]) -> d::ProfileDoc {
    let f = d::Font { reader: d::ReaderId([7; 32]), file: d::File::new(bytes) };
    let f: d::Font = serde_json::from_str(&serde_json::to_string(&f).unwrap()).unwrap();
    d::apply(doc, &d::DocEdit::DeclareVar { name: d::VarName::new(name).unwrap(), def: d::VarDecl::Font(f) }, t()).unwrap().doc
}
fn text(doc: &d::ProfileDoc, name: &str, s: &str) -> d::ProfileDoc {
    d::apply(doc, &d::DocEdit::DeclareVar { name: d::VarName::new(name).unwrap(), def: d::VarDecl::text(s) }, t()).unwrap().doc
}
fn sizes(dir: &std::path::Path) -> (u64, usize) {
    let mut out = (0, 0); let mut q = vec![dir.to_path_buf()];
    while let Some(p) = q.pop() { for e in std::fs::read_dir(p).unwrap() { let e = e.unwrap(); let m = e.metadata().unwrap(); if m.is_dir() { q.push(e.path()) } else { out.0 += m.len(); out.1 += 1; } } }
    out
}

/// A hollow font written to a store that holds the good one.
#[test]
fn p_hollow_font_writes_over_a_good_file() {
    let dir = WsDir::new("rv-hollow");
    let mut ws = Workspace::open(&dir.0).unwrap();
    let good = ws_with_font(&ws_part_at("rv-good", 1.0), b"one font");
    ws.create(&good, &[], Missing::Refuse, t()).unwrap();
    let r = ws_ref(&good);
    println!("before {:?}", ws.resolve(&r, t()).is_ok());
    let bad = hollow(&ws_part_at("rv-bad", 3.0), "face", b"one font");
    println!("create of the hollow one {:?}", ws.create(&bad, &[], Missing::Refuse, t()).is_ok());
    println!("file now {:?}", std::fs::read(store::file_path(&dir.0, d::FileHash::of_bytes(b"one font"))));
    let moved = ws_part_at("rv-good", 9.0);
    ws.resave(&moved, Replaces::Overwrite, &[], Missing::Refuse, t()).unwrap();
    println!("good version {:?}", ws.resolve(&r, t()).map(|_| ()).map_err(|e| e.to_string()));
}

#[test]
fn p_disk_store() {
    let dir = WsDir::new("rv-disk");
    let mut ws = Workspace::open(&dir.0).unwrap();
    let a = ws_with_font(&ws_part_at("rv-a", 1.0), b"one font");
    let b = ws_with_font(&ws_part_at("rv-a", 2.0), b"one font");
    let p = ws.create(&a, &[], Missing::Refuse, t()).unwrap();
    ws.resave(&b, Replaces::Overwrite, &[], Missing::Refuse, t()).unwrap();
    let name = d::FileHash::of_bytes(b"one font");
    let fp = store::file_path(&dir.0, name);
    for (l, v) in [("gone", None), ("empty", Some(&b""[..])), ("other", Some(b"zz"))] {
        match v { None => std::fs::remove_file(&fp).unwrap(), Some(x) => std::fs::write(&fp, x).unwrap() }
        let ws = Workspace::open(&dir.0).unwrap();
        println!("{l}: old {:?}", ws.resolve(&ws_ref(&a), t()).map(|_| ()).map_err(|e| e.to_string()));
        println!("{l}: head {:?}", ws.resolve(&ws_ref(&b), t()).map(|_| ()).map_err(|e| e.to_string()));
    }
    // a directory where the file is
    std::fs::remove_file(&fp).unwrap(); std::fs::create_dir(&fp).unwrap();
    println!("dir: {:?}", ws.resolve(&ws_ref(&a), t()).map(|_| ()).map_err(|e| e.to_string()));
    println!("dir head: {:?}", ws.resolve(&ws_ref(&b), t()).map(|_| ()).map_err(|e| e.to_string()));
    std::fs::remove_dir(&fp).unwrap();
    // a resave of anything naming the file heals it
    let c = ws_with_font(&ws_part_at("rv-a", 4.0), b"one font");
    println!("resave over missing: {:?}", ws.resave(&c, Replaces::Overwrite, &[], Missing::Refuse, t()).map(|_| ()).map_err(|e| e.to_string()));
    println!("healed old: {:?}", ws.resolve(&ws_ref(&a), t()).is_ok());
    let _ = p;
}

/// Claim 6: a history beside 1 MB.
#[test]
fn p_history_costs() {
    let dir = WsDir::new("rv-cost");
    let area = HistoryArea::open(&dir.0).unwrap();
    let doc = ws_with_font(&ws_part_at("rv-cost", 1.0), &big());
    let mut ws = Workspace::open(&dir.0).unwrap();
    let st = Instant::now(); ws.create(&doc, &[], Missing::Refuse, t()).unwrap(); println!("create {:?}", st.elapsed());
    println!("store after one save {:?}", sizes(&dir.0));
    let mut parent = None; let mut pins = vec![]; let mut cur = text(&doc, "w", "A");
    let st = Instant::now();
    for i in 0..50 {
        let v: d::VarRef = cur.var_named("w").unwrap().into();
        cur = d::apply(&cur, &d::DocEdit::DefineVar { var: v, def: d::VarDecl::text(format!("PART {i}")), fresh: vec![] }, t()).unwrap().doc;
        let version = version_of(&cur, t()).unwrap();
        let node = HistoryNode { id: cur.id(), parent, pin: version.pin() };
        parent = Some(area.write(&node, &version).unwrap()); pins.push(version.pin());
    }
    println!("50 edits with history {:?}", st.elapsed());
    println!("store after {:?}", sizes(&dir.0));
    let st = Instant::now(); for p in &pins { area.state(cur.id(), *p, t()).unwrap(); } println!("50 undos {:?}", st.elapsed());
    let st = Instant::now(); ws.resave(&cur, Replaces::Overwrite, &[], Missing::Refuse, t()).unwrap(); println!("resave {:?}", st.elapsed());
    println!("store at end {:?}", sizes(&dir.0));
}

/// A part with a font and a text, pinned, inlined; and a store that takes it from another.
#[test]
fn p_part_pinned_and_inlined() {
    let one = WsDir::new("rv-pin1"); let two = WsDir::new("rv-pin2");
    let mut w1 = Workspace::open(&one.0).unwrap(); let mut w2 = Workspace::open(&two.0).unwrap();
    let part = text(&ws_with_font(&ws_part_at("rv-part", 1.0), b"one font"), "word", "AB");
    w1.create(&part, &[], Missing::Refuse, t()).unwrap();
    let (asm, ids) = asm2a_assembly("rv-asm", ws_ref(&part), 1);
    w2.create(&asm, &[&w1], Missing::Refuse, t()).unwrap();
    let got = w2.resolve(&ws_ref(&part), t()).unwrap();
    println!("taken over: equal {} bytes {:?}", got == part, got.files().values().map(|f| f.bytes().len()).collect::<Vec<_>>());
    let r: std::sync::Arc<dyn d::PartResolver> = std::sync::Arc::new(w2.clone());
    let out = d::inline(&asm, ids[0], &r, t()).unwrap();
    println!("inlined files {:?}", out.doc.files());
    for (id, v) in out.doc.vars() { if let Some(x) = v.def().text() { println!("text {:?} {:?} was {:?}", out.doc.var_name(*id), x.ids(), part.var(part.var_named("word").unwrap()).unwrap().def().text().unwrap().ids()); } }
    let back = d::load(&d::save(&out.doc, t()).unwrap(), t()).unwrap();
    println!("round trip {}", back == out.doc);
}

/// Two writers at once, on one folder.
#[test]
fn p_two_writers() {
    let dir = WsDir::new("rv-two"); let root = dir.0.clone();
    let hs: Vec<_> = (0..4).map(|k| { let root = root.clone(); std::thread::spawn(move || {
        let area = HistoryArea::open(&root).unwrap();
        for i in 0..8 {
            let doc = ws_with_font(&ws_part_at(&format!("rv-two-{k}"), 1.0 + f64::from(i)), &big());
            let v = version_of(&doc, t()).unwrap();
            area.write(&HistoryNode { id: doc.id(), parent: None, pin: v.pin() }, &v).unwrap();
            area.state(doc.id(), v.pin(), t()).unwrap();
        } }) }).collect();
    for h in hs { h.join().unwrap(); }
    println!("two writers: {:?}", std::fs::read_dir(dir.0.join(".pncad-store/files")).unwrap().count());
    let b = DirBackend::new(dir.0.clone()); let _ = b.version(Area::History, d::ContentPin::of_bytes(b"x"));
}
/// Files for the old build.
#[test]
fn p_write_for_the_old_build() {
    let Ok(out) = std::env::var("RV_OUT") else { return };
    let out = std::path::Path::new(&out);
    let _ = std::fs::remove_dir_all(out); std::fs::create_dir_all(out.join("s")).unwrap();
    let base = ws_part_at("rv-x", 1.0);
    for (n, doc) in [("plain", base.clone()), ("text", text(&base, "w", "AB")), ("font", ws_with_font(&base, b"one font"))] {
        std::fs::write(out.join(n), d::save(&doc, t()).unwrap()).unwrap();
    }
    let mut ws = Workspace::open(out.join("s")).unwrap();
    ws.create(&ws_with_font(&ws_part_at("rv-s", 1.0), b"one font"), &[], Missing::Refuse, t()).unwrap();
    ws.resave(&ws_part_at("rv-s", 2.0), Replaces::Overwrite, &[], Missing::Refuse, t()).unwrap();
    ws.create(&ws_part_at("rv-plain", 2.0), &[], Missing::Refuse, t()).unwrap();
}
