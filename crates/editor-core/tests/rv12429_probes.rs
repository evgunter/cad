//! Review probes of PR 12429. Throwaway.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::print_stdout)]
use std::collections::BTreeMap;
use std::time::Instant;
use editor_core::persist::{Version, canonical_bytes, files_named};
use editor_core::{
    CharId, DocEdit, DocumentId, File, FileHash, Font, ProfileDoc, ProfileProgram, ReaderId, TextDecl,
    VarDecl, VarName, apply, content_pin, load, save,
};
use geom_core::Tol;
fn tol() -> Tol { Tol::witness() }
fn n(s: &str) -> VarName { VarName::new(s).unwrap() }
fn font(b: &[u8]) -> Font { Font { reader: ReaderId([7; 32]), file: File::new(b) } }
fn declare(d: &ProfileDoc, name: &str, def: VarDecl) -> ProfileDoc {
    apply(d, &DocEdit::DeclareVar { name: n(name), def }, tol()).unwrap().doc
}
fn empty() -> ProfileDoc { ProfileDoc::empty_derived("rv", tol()) }
fn define(d: &ProfileDoc, name: &str, def: VarDecl) -> Result<ProfileDoc, editor_core::EditError> {
    let var = d.var_named(name).unwrap().into();
    apply(d, &DocEdit::DefineVar { var, def, fresh: vec![] }, tol()).map(|a| a.doc)
}
fn ids(d: &ProfileDoc, name: &str) -> Vec<CharId> {
    d.var(d.var_named(name).unwrap()).unwrap().def().text().unwrap().ids().to_vec()
}

/// Claim 2: a Font read through its public `Deserialize` goes in an edit.
#[test]
fn p_unfilled_font_reaches_a_document() {
    let good = declare(&empty(), "f", VarDecl::Font(font(b"one font")));
    let spelled = serde_json::to_string(&font(b"one font")).unwrap();
    println!("FONT SPELLED {spelled}");
    let hollow: Font = serde_json::from_str(&spelled).unwrap();
    println!("HOLLOW {hollow:?} equal {}", hollow == font(b"one font"));
    let bad = apply(&empty(), &DocEdit::DeclareVar { name: n("f"), def: VarDecl::Font(hollow) }, tol());
    println!("EDIT {:?}", bad.as_ref().map(|_| ()));
    let bad = bad.unwrap().doc;
    println!("EQUAL DOCS {} PINS {}", bad == good, content_pin(&bad, tol()) == content_pin(&good, tol()));
    let text = save(&bad, tol());
    println!("SAVE ok {}", text.is_ok());
    println!("LOAD {:?}", load(&text.unwrap(), tol()).map(|_| ()));
    let v = Version::of(&bad, tol());
    println!("VERSION {:?}", v.map(|v| v.files().clone()));
    // a whole VarDef too
    let def = serde_json::to_string(good.var(good.var_named("f").unwrap()).unwrap()).unwrap();
    let var: editor_core::Var = serde_json::from_str(&def).unwrap();
    println!("VAR {:?}", var.def().font());
}

#[test]
fn p_bad_files() {
    let doc = declare(&empty(), "f", VarDecl::Font(font(b"one font")));
    let text = save(&doc, tol()).unwrap();
    let h = FileHash::of_bytes(b"one font");
    let row = format!("\"{h}\": \"b25lIGZvbnQ=\"");
    let say = |l: &str, t: String| println!("{l}: {:?}", load(&t, tol()).map(|_| ()).map_err(|e| (format!("{e:?}").chars().take(60).collect::<String>(), e.to_string())));
    say("twice", text.replace(&row, &format!("{row}, {row}")));
    say("capitals", text.replace(&row, &format!("\"{}\": \"b25lIGZvbnQ=\"", h.hex().to_uppercase())));
    say("capitals in doc", text.replacen(&h.hex(), &h.hex().to_uppercase(), 1));
    say("bad base64", text.replace("b25lIGZvbnQ=", "b25lIGZvbnQ"));
    say("null", text.replace(&format!("{{\n    {row}\n  }}"), "null"));
    say("empty", text.replace(&row, ""));
    let i = text.find("\"files\"").unwrap();
    println!("TAIL {}", &text[i - 10..]);
    let nofont = save(&empty(), tol()).unwrap();
    println!("NOFONT TAIL {:?}", &nofont[nofont.len() - 30..]);
    let end = nofont.rfind('}').unwrap();
    let with = format!("{}, \"files\": {{}}}}\n", nofont[..end].trim_end());
    say("empty table, no font", with.clone());
    let again = load(&with, tol()).unwrap();
    println!("resaves canonical {}", save(&again, tol()).unwrap() == nofont);
    let e = declare(&empty(), "f", VarDecl::Font(font(b"")));
    println!("empty font file round trip {:?}", load(&save(&e, tol()).unwrap(), tol()).map(|d| d == e));
    println!("refused words: {}", load(&text.replace(&row, ""), tol()).unwrap_err());
}

#[test]
fn p_identities() {
    let d = declare(&empty(), "w", VarDecl::text("aab"));
    let old = ids(&d, "w");
    let ab = define(&d, "w", VarDecl::text("ab")).unwrap();
    println!("aab {old:?} -> ab {:?}", ids(&ab, "w"));
    println!("same text again: {:?}", define(&d, "w", VarDecl::text("aab")).map(|x| x == d));
    // combining
    let e = declare(&empty(), "w", VarDecl::text("e1"));
    let acc = define(&e, "w", VarDecl::text("e\u{301}1")).unwrap();
    println!("e1 {:?} -> e+accent {:?}", ids(&e, "w"), ids(&acc, "w"));
    // composed vs decomposed
    let c = define(&e, "w", VarDecl::text("\u{e9}1")).unwrap();
    println!("-> composed {:?}", ids(&c, "w"));
    // emoji ZWJ: two families share the ZWJ tails
    let f1 = declare(&empty(), "w", VarDecl::text("\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}"));
    println!("zwj {}", ids(&f1, "w").len());
    // delete an id in one text then reuse? whole rewrite then back
    let g = define(&define(&d, "w", VarDecl::text("")).unwrap(), "w", VarDecl::text("aab")).unwrap();
    assert!(ids(&g, "w").iter().all(|i| !old.contains(i)));
    // stated reorder
    let r = define(&d, "w", VarDecl::Text(TextDecl { chars: "baa".into(), ids: Some(vec![Some(old[2]), Some(old[1]), Some(old[0])]) })).unwrap();
    println!("reorder {:?}", ids(&r, "w"));
    // stated identity of a *different* character
    let x = define(&d, "w", VarDecl::Text(TextDecl { chars: "xyz".into(), ids: Some(old.iter().copied().map(Some).collect()) })).unwrap();
    println!("every letter changed, ids kept: {}", ids(&x, "w") == old);
    // stated ids on a declare
    println!("declare with ids {:?}", apply(&empty(), &DocEdit::DeclareVar { name: n("w"), def: VarDecl::Text(TextDecl { chars: "a".into(), ids: Some(vec![Some(old[0])]) }) }, tol()).map(|_| ()).map_err(|e| e.to_string()));
    // id of another text in the same document
    let two = declare(&d, "v", VarDecl::text("q"));
    let other = ids(&two, "v")[0];
    println!("another's id {:?}", define(&two, "w", VarDecl::Text(TextDecl { chars: "a".into(), ids: Some(vec![Some(other)]) })).map(|_| ()).map_err(|e| e.to_string()));
    // null chars, control, newline
    let nl = declare(&empty(), "w", VarDecl::text("a\nb\0\u{202e}"));
    println!("control chars accepted, round trip {}", load(&save(&nl, tol()).unwrap(), tol()).unwrap() == nl);
}

#[test]
fn p_doors() {
    let d = declare(&declare(&empty(), "w", VarDecl::text("aab")), "f", VarDecl::Font(font(b"x")));
    let v = d.var_named("w").unwrap();
    let gone = apply(&d, &DocEdit::<ProfileProgram>::DeleteVar { var: v.into() }, tol()).unwrap().doc;
    println!("log after the text is deleted {}", String::from_utf8(canonical_bytes(&gone, tol()).unwrap()).unwrap().split("\"nodes\"").next().unwrap());
    for (l, e) in [
        ("unname", DocEdit::<ProfileProgram>::RenameVar { var: v.into(), name: None }),
        ("rename", DocEdit::RenameVar { var: v.into(), name: Some(n("z")) }),
        ("delete", DocEdit::DeleteVar { var: v.into() }),
    ] {
        println!("{l}: {:?}", apply(&d, &e, tol()).map(|a| a.record.structural).map_err(|e| e.to_string()));
    }
    println!("same font {:?}", define(&d, "f", VarDecl::Font(font(b"x"))).map(|x| x == d).map_err(|e| e.to_string()));
    println!("reads as formula {:?}", define(&declare(&d, "q", VarDecl::Free(editor_core::FreeVar::continuous(editor_core::Dimension::Length, 1.0))), "q", VarDecl::defined(editor_core::Formula::var(v, editor_core::Dimension::Length))).map(|_|()).map_err(|e| e.to_string()));
}

/// Claim 6.
#[test]
fn p_costs() {
    let big: Vec<u8> = (0u32..1_048_576).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
    let d = declare(&empty(), "f", VarDecl::Font(font(&big)));
    let e = DocEdit::<ProfileProgram>::DeclareVar { name: n("f"), def: VarDecl::Font(font(&big)) };
    println!("EDIT JSON bytes {}", serde_json::to_string(&e).unwrap().len());
    let mut d = declare(&d, "w", VarDecl::text("A"));
    let t = Instant::now();
    for i in 0..50 { d = define(&d, "w", VarDecl::text(format!("PART {i}"))).unwrap(); }
    println!("50 text edits {:?}", t.elapsed());
    let t = Instant::now(); let text = save(&d, tol()).unwrap(); println!("save {:?} {} bytes", t.elapsed(), text.len());
    let t = Instant::now(); let b = load(&text, tol()).unwrap(); println!("load {:?} {}", t.elapsed(), b == d);
    let t = Instant::now(); let c = canonical_bytes(&d, tol()).unwrap(); println!("canonical {:?} {} bytes", t.elapsed(), c.len());
    let t = Instant::now(); let _ = content_pin(&d, tol()).unwrap(); println!("pin {:?}", t.elapsed());
    // a long text, typed a letter at a time in the middle
    let mut d = declare(&empty(), "w", VarDecl::text("x".repeat(200)));
    for i in 0..200 { d = define(&d, "w", VarDecl::text(format!("{}{}", "y".repeat(i + 1), "x".repeat(200)))).unwrap(); }
    println!("canonical after 200 typed letters {}", canonical_bytes(&d, tol()).unwrap().len());
    let mut d = declare(&empty(), "w", VarDecl::text("x".repeat(200)));
    for i in 0..50u32 { let c = char::from_u32(65 + i % 26).unwrap(); d = define(&d, "w", VarDecl::text(c.to_string().repeat(200))).unwrap(); }
    println!("canonical after 50 rewrites of 200 letters {}", canonical_bytes(&d, tol()).unwrap().len());
}

#[test]
fn p_files_named_falls_back() {
    let d = declare(&empty(), "f", VarDecl::Font(font(b"x")));
    let b = canonical_bytes(&d, tol()).unwrap();
    println!("CANON {}", String::from_utf8_lossy(&b));
    let v = Version::of_bytes(b.clone(), &BTreeMap::new());
    println!("no files {v:?}");
    let t = String::from_utf8(b).unwrap().replacen("\"vars\":{", "\"vars\":{\"bad\":5,", 1);
    println!("one var unreadable: named {:?}", files_named(t.as_bytes()));
    let v = Version::of_bytes(t.into_bytes(), &BTreeMap::new()).unwrap();
    println!("load says {:?}", v.load(DocumentId::derive("rv"), tol()).map(|_| ()).map_err(|e| e.to_string()));
}
