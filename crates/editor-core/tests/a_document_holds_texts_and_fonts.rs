//! **Texts and fonts as a document holds them** (DESIGN
//! `[variables.text]`, `crates/editor-core/VARIABLES.md` VR3): a text's
//! characters keep their identities while others are edited, a font is
//! spelled by its hashes, and its bytes are in the saved file once.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use editor_core::persist::{SnapshotError, Version, canonical_bytes, files_named};
use editor_core::{
    CharId, ContentPin, DocEdit, EditError, File, FileHash, Font, PersistError, ProfileDoc,
    ProfileProgram, ReaderId, TextDecl, TextIdFault, VarDecl, VarKind, VarName, apply, content_pin,
    load, save,
};
use geom_core::Tol;
use text_outlines::Segment;

fn tol() -> Tol {
    Tol::witness()
}

fn n(name: &'static str) -> VarName {
    VarName::from_static(name)
}

fn step(doc: &ProfileDoc, edit: DocEdit<ProfileProgram>) -> Result<ProfileDoc, EditError> {
    apply(doc, &edit, tol()).map(|a| a.doc)
}

fn declare(doc: &ProfileDoc, name: &'static str, def: VarDecl) -> ProfileDoc {
    step(doc, DocEdit::DeclareVar { name: n(name), def }).expect("the declare applies")
}

fn write(doc: &ProfileDoc, text: TextDecl) -> Result<ProfileDoc, EditError> {
    let var = doc.var_named("word").expect("declared").into();
    step(
        doc,
        DocEdit::DefineVar {
            var,
            def: VarDecl::Text(text),
            fresh: Vec::new(),
        },
    )
}

/// A document whose variable `word` is the text `chars`.
fn worded(chars: &str) -> ProfileDoc {
    let doc = ProfileDoc::empty_derived("texts-and-fonts", tol());
    declare(&doc, "word", VarDecl::text(chars))
}

fn ids(doc: &ProfileDoc) -> Vec<CharId> {
    let var = doc.var_named("word").expect("declared");
    let text = doc.var(var).and_then(|var| var.def().text());
    text.expect("a text").ids().to_vec()
}

/// A font of `bytes`, which no reader reads: no edit and no load asks.
fn font(bytes: &[u8]) -> Font {
    Font {
        reader: ReaderId([7; 32]),
        file: File::new(bytes),
    }
}

/// That `got` is `doc`, and holds the same files byte for byte: two
/// documents are equal when their files have one name.
fn assert_whole(got: &ProfileDoc, doc: &ProfileDoc) {
    assert_eq!(got, doc);
    let bytes = |doc: &ProfileDoc| -> Vec<_> {
        (doc.files().values())
            .map(|file| file.bytes().to_vec())
            .collect()
    };
    assert_eq!(bytes(got), bytes(doc));
}

/// `doc` through its saved text, which it comes back from unchanged.
fn through_a_save(doc: &ProfileDoc) -> ProfileDoc {
    let loaded = load(&save(doc, tol()).expect("saves"), tol()).expect("loads");
    assert_whole(&loaded, doc);
    loaded
}

#[test]
fn a_text_keeps_the_ids_of_the_beginning_and_the_end_that_it_shares() {
    let doc = worded("BOLT");
    let bolt = ids(&doc);
    assert_eq!(bolt.len(), 4);
    let longer = write(&doc, "BOLTS".into()).unwrap();
    assert_eq!(ids(&longer)[..4], bolt[..], "the new letter is the last");
    assert!(!bolt.contains(&ids(&longer)[4]));

    let shorter = write(&doc, "BLT".into()).unwrap();
    assert_eq!(ids(&shorter), [bolt[0], bolt[2], bolt[3]]);

    // The beginning is matched first, and the end of what is left.
    let doubled = write(&worded("ABA"), "ABABA".into()).unwrap();
    let aba = ids(&worded("ABA"));
    let new = ids(&doubled);
    assert_eq!(new[..3], aba[..]);
    assert!(!aba.contains(&new[3]) && !aba.contains(&new[4]));
}

/// A character is one Unicode scalar value, whatever its length in bytes.
#[test]
fn a_character_of_two_bytes_has_one_id() {
    let doc = worded("Ø 6 µ");
    let old = ids(&doc);
    assert_eq!(old.len(), 5);
    let new = ids(&write(&doc, "Ø 8 µ".into()).unwrap());
    assert_eq!(
        [new[0], new[1], new[3], new[4]],
        [old[0], old[1], old[3], old[4]]
    );
    assert_ne!(new[2], old[2]);
}

/// Which of two equal letters went is what only the author knows.
#[test]
fn an_edit_says_which_characters_are_the_old_ones() {
    let doc = worded("AAB");
    let old = ids(&doc);
    let said = |ids| {
        write(
            &doc,
            TextDecl {
                chars: "AB".to_owned(),
                ids: Some(ids),
            },
        )
    };
    let first_deleted = said(vec![Some(old[1]), Some(old[2])]).unwrap();
    assert_eq!(ids(&first_deleted), old[1..]);
    // Without a word on it the beginning is kept.
    let unsaid = write(&doc, "AB".into()).unwrap();
    assert_eq!(ids(&unsaid), [old[0], old[2]]);

    let fault = |ids| match said(ids) {
        Err(EditError::TextIdsRefused { fault, .. }) => fault,
        other => panic!("not refused: {other:?}"),
    };
    assert_eq!(
        fault(vec![Some(old[0])]),
        TextIdFault::Count {
            characters: 2,
            given: 1
        }
    );
    assert_eq!(
        fault(vec![Some(old[0]), Some(old[0])]),
        TextIdFault::Repeated { id: old[0] }
    );
    // An identity that this text gave up is no longer one of its own.
    let stale = write(
        &write(&doc, "A".into()).unwrap(),
        TextDecl {
            chars: "AB".to_owned(),
            ids: Some(vec![Some(old[0]), Some(old[2])]),
        },
    );
    assert!(matches!(
        stale,
        Err(EditError::TextIdsRefused { fault: TextIdFault::NotThisTexts { id }, .. })
            if id == old[2]
    ));
}

/// The same letters written twice are two texts, and a retyped one is new.
#[test]
fn an_id_is_never_used_twice() {
    let doc = declare(&worded("AB"), "other", VarDecl::text("AB"));
    let other = doc.var(doc.var_named("other").unwrap()).unwrap();
    let other = other.def().text().unwrap().ids().to_vec();
    assert!(ids(&doc).iter().all(|id| !other.contains(id)));
    let gone = write(&doc, "".into()).unwrap();
    let back = write(&gone, "AB".into()).unwrap();
    assert!(ids(&back).iter().all(|id| !ids(&doc).contains(id)));
}

#[test]
fn a_text_and_a_font_keep_their_kinds() {
    let doc = worded("AB");
    let var = doc.var_named("word").unwrap();
    assert_eq!(doc.var(var).unwrap().kind(), VarKind::Text);
    let refused = step(
        &doc,
        DocEdit::DefineVar {
            var: var.into(),
            def: VarDecl::Font(font(b"f")),
            fresh: Vec::new(),
        },
    );
    assert!(
        matches!(refused, Err(EditError::VarKindFixed { .. })),
        "{refused:?}"
    );
}

#[test]
fn a_text_comes_back_from_a_save() {
    let doc = through_a_save(&worded("Ø6 \"µ\"\\"));
    // And is edited after it as before it.
    let next = |doc| write(doc, "Ø8 \"µ\"\\".into()).unwrap();
    assert_eq!(next(&doc), next(&worded("Ø6 \"µ\"\\")));
}

/// Two variables of one font file, a third of another: each file is in the
/// saved text once, and in neither the canonical bytes nor the pin's.
#[test]
fn a_file_is_saved_once_and_spelled_by_its_hash() {
    let doc = ProfileDoc::empty_derived("two-fonts", tol());
    let doc = declare(&doc, "a", VarDecl::Font(font(b"one font")));
    let mut again = font(b"one font");
    again.reader = ReaderId([8; 32]);
    let doc = declare(&doc, "b", VarDecl::Font(again));
    let doc = declare(&doc, "c", VarDecl::Font(font(b"another font")));
    let loaded = through_a_save(&doc);
    let held = |doc: &ProfileDoc, name| {
        let font = doc.var(doc.var_named(name).unwrap()).unwrap().def().font();
        font.unwrap().clone()
    };
    assert_eq!(&*held(&loaded, "b").file.bytes().clone(), b"one font");
    assert_eq!(held(&loaded, "b").reader, ReaderId([8; 32]));
    assert_eq!(&*held(&loaded, "c").file.bytes().clone(), b"another font");

    let text = save(&doc, tol()).unwrap();
    // "one font" and "another font" in base64.
    assert_eq!(text.matches("b25lIGZvbnQ=").count(), 1);
    assert_eq!(text.matches("YW5vdGhlciBmb250").count(), 1);
    let bytes = canonical_bytes(&doc, tol()).unwrap();
    let canonical = String::from_utf8(bytes.clone()).unwrap();
    assert!(!canonical.contains("b25lIGZvbnQ") && !canonical.contains("YW5vdGhlciBmb250"));
    let names = [
        FileHash::of_bytes(b"one font"),
        FileHash::of_bytes(b"another font"),
    ];
    assert_eq!(canonical.matches(&names[0].hex()).count(), 2);
    assert_eq!(files_named(&bytes), names.into());
    assert_eq!(
        content_pin(&loaded, tol()).unwrap(),
        ContentPin::of_bytes(&bytes)
    );

    // Another file is another version.
    let other = declare(
        &ProfileDoc::empty_derived("two-fonts", tol()),
        "a",
        VarDecl::Font(font(b"1ne font")),
    );
    let one = declare(
        &ProfileDoc::empty_derived("two-fonts", tol()),
        "a",
        VarDecl::Font(font(b"one font")),
    );
    assert_ne!(
        content_pin(&other, tol()).unwrap(),
        content_pin(&one, tol()).unwrap()
    );
}

/// A saved text without files has no table of them, as before there was one.
#[test]
fn a_document_without_a_font_saves_no_table() {
    assert!(!save(&worded("AB"), tol()).unwrap().contains("\"files\""));
}

#[test]
fn a_save_whose_files_are_not_the_documents_refuses() {
    let doc = ProfileDoc::empty_derived("one-font", tol());
    let doc = declare(&doc, "a", VarDecl::Font(font(b"one font")));
    let text = save(&doc, tol()).unwrap();
    let name = FileHash::of_bytes(b"one font");
    let row = format!("\"{name}\": \"b25lIGZvbnQ=\"");
    assert!(
        text.contains(&row),
        "the table's row is spelled {row}: {text}"
    );

    // Other bytes under its name.
    let wrong = load(&text.replace("b25lIGZvbnQ=", "b25lIGZvbnU="), tol()).unwrap_err();
    assert!(
        matches!(&wrong, PersistError::Unreadable { detail, .. }
            if detail.contains(&name.hex()) && detail.contains("not the ones")),
        "{wrong:?}"
    );
    // No bytes under its name, and a file that nothing names.
    assert_eq!(
        load(&text.replace(&row, ""), tol()).unwrap_err(),
        PersistError::FileMissing { file: name }
    );
    let other = FileHash::of_bytes(b"f");
    assert_eq!(
        load(
            &text.replace(&row, &format!("{row}, \"{other}\": \"Zg==\"")),
            tol()
        )
        .unwrap_err(),
        PersistError::FileUnnamed { file: other }
    );
    // One name twice.
    assert!(matches!(
        load(&text.replace(&row, &format!("{row}, {row}")), tol()),
        Err(PersistError::Parse { .. } | PersistError::Unreadable { .. })
    ));
}

#[test]
fn a_saved_text_whose_ids_no_edit_wrote_refuses() {
    let doc = worded("AB");
    let text = save(&doc, tol()).unwrap();
    let (header, body) = text.split_at(text.find('{').expect("a body"));
    let var = doc.var_named("word").unwrap();
    // The fault that a load finds where the text is spelled otherwise.
    let fault = |write: &dyn Fn(&mut serde_json::Value)| {
        let mut body: serde_json::Value = serde_json::from_str(body).unwrap();
        let vars = body["snapshot"]["vars"].as_object_mut().unwrap();
        let (_, held) = vars.iter_mut().next().expect("one variable");
        write(&mut held["def"]["Text"]);
        match load(&format!("{header}{body}\n"), tol()) {
            Err(PersistError::Snapshot(SnapshotError::TextIds { var: at, fault })) => {
                assert_eq!(at.id(), var);
                fault
            }
            other => panic!("not refused: {other:?}"),
        }
    };
    assert_eq!(
        fault(&|text| text["chars"] = "ABC".into()),
        TextIdFault::Count {
            characters: 3,
            given: 2
        }
    );
    assert_eq!(
        fault(&|text| text["ids"][1] = text["ids"][0].clone()),
        TextIdFault::Repeated { id: ids(&doc)[0] }
    );
    // An identity that the document minted, for the variable.
    assert_eq!(
        fault(&|text| text["ids"][1] = serde_json::to_value(var).unwrap()),
        TextIdFault::NotThisTexts { id: CharId(var.0) }
    );
}

/// A version is its canonical bytes and the files that they name.
#[test]
fn a_version_loads_with_its_files_and_refuses_without_one() {
    let doc = declare(&worded("AB"), "a", VarDecl::Font(font(b"one font")));
    let version = Version::of(&doc, tol()).unwrap();
    assert_eq!(version.pin(), content_pin(&doc, tol()).unwrap());
    assert_whole(&version.load(doc.id(), tol()).unwrap(), &doc);
    let bytes = version.bytes().to_vec();
    assert_eq!(
        Version::of_bytes(bytes.clone(), version.files()).unwrap(),
        version
    );
    assert_eq!(
        Version::of_bytes(bytes, &BTreeMap::new()).unwrap_err(),
        PersistError::FileMissing {
            file: FileHash::of_bytes(b"one font")
        }
    );
}

/// A version goes through the checks of a load: here a text with one
/// identity for its two characters.
#[test]
fn a_version_that_no_edit_wrote_refuses() {
    let doc = worded("AB");
    let version = Version::of(&doc, tol()).unwrap();
    let canonical = String::from_utf8(version.bytes().to_vec()).unwrap();
    let [a, b] = ids(&doc)[..] else {
        panic!("two characters")
    };
    let spelled = |id: CharId| serde_json::to_string(&id).unwrap();
    let pair = format!("[{},{}]", spelled(a), spelled(b));
    assert!(canonical.contains(&pair), "{canonical}");
    let twice = canonical.replace(&pair, &format!("[{},{}]", spelled(a), spelled(a)));
    let version = Version::of_bytes(twice.into_bytes(), &BTreeMap::new()).unwrap();
    assert!(matches!(
        version.load(doc.id(), tol()),
        Err(PersistError::Snapshot(SnapshotError::TextIds {
            fault: TextIdFault::Repeated { id },
            ..
        })) if id == a
    ));
}

/// One identity is one character's of the whole document, so a load refuses
/// two texts that share one.
#[test]
fn a_saved_id_in_two_texts_refuses() {
    let doc = declare(&worded("A"), "other", VarDecl::text("A"));
    let other = doc.var_named("other").unwrap();
    let theirs = doc.var(other).unwrap().def().text().unwrap().ids()[0];
    let text = save(&doc, tol()).unwrap();
    let spelled = |id: CharId| serde_json::to_string(&id).unwrap();
    // The log has each once, and then its text.
    let (log, texts) = text.split_at(text.find("\"vars\"").expect("the variables"));
    assert_eq!(texts.matches(&spelled(theirs)).count(), 1, "{texts}");
    let mine = ids(&doc)[0];
    let shared = format!("{log}{}", texts.replace(&spelled(theirs), &spelled(mine)));
    assert!(matches!(
        load(&shared, tol()),
        Err(PersistError::Snapshot(SnapshotError::TextIds {
            var,
            fault: TextIdFault::Repeated { id },
        })) if id == mine && var.id() == other
    ));
}

/// A text and a font are structure, as a count is.
#[test]
fn an_edit_of_a_text_or_a_font_is_structural() {
    let doc = declare(&worded("AB"), "face", VarDecl::Font(font(b"one font")));
    let rewrites = [
        ("word", VarDecl::text("AC")),
        ("face", VarDecl::Font(font(b"another font"))),
    ];
    for (name, def) in rewrites {
        let edit = DocEdit::<ProfileProgram>::DefineVar {
            var: doc.var_named(name).unwrap().into(),
            def,
            fresh: Vec::new(),
        };
        let applied = apply(&doc, &edit, tol()).unwrap();
        assert!(applied.record.structural, "{name}");
    }
}

/// A text is written back as its string, and a font as it is.
#[test]
fn a_text_and_a_font_are_authored_as_they_are_held() {
    let doc = declare(&worded("AB"), "face", VarDecl::Font(font(b"one font")));
    let authored = |name| {
        let var = doc.var_named(name).unwrap();
        VarDecl::authored(doc.var(var).unwrap().def().clone())
    };
    assert_eq!(authored("word"), Some(VarDecl::text("AB")));
    assert_eq!(authored("face"), Some(VarDecl::Font(font(b"one font"))));
}

/// Nothing of an edit's own reads a text, so its fresh table takes none,
/// and the refusal says what was there.
#[test]
fn a_fresh_text_refuses_by_its_kind() {
    for (decl, its) in [
        (VarDecl::text("AB"), VarKind::Text),
        (VarDecl::Font(font(b"one font")), VarKind::Font),
    ] {
        let edit = DocEdit::DefineVar {
            var: worded("AB").var_named("word").unwrap().into(),
            def: VarDecl::text("B"),
            fresh: vec![decl.into()],
        };
        match step(&worded("AB"), edit) {
            Err(EditError::FreshUnreadable { kind, .. }) => assert_eq!(kind, its),
            other => panic!("not refused: {other:?}"),
        }
    }
}

/// An edit spells a font with its file, since the document may not have it.
#[test]
fn an_edit_carries_a_font_whole() {
    let edit = DocEdit::<ProfileProgram>::DeclareVar {
        name: n("a"),
        def: VarDecl::Font(font(b"one font")),
    };
    let text = serde_json::to_string(&edit).unwrap();
    let back: DocEdit<ProfileProgram> = serde_json::from_str(&text).unwrap();
    let doc = step(&ProfileDoc::empty_derived("carried", tol()), back).unwrap();
    let held = doc
        .var(doc.var_named("a").unwrap())
        .unwrap()
        .def()
        .font()
        .unwrap();
    assert_eq!(&**held.file.bytes(), b"one font");
}

/// **The font that ships reads**: every character of it draws straight
/// strokes, and its capitals are 0.7 of its square.
#[test]
fn the_font_of_straight_lines_is_read_by_the_newest_reader() {
    let font = Font::straight();
    assert_eq!(font.reader, text_outlines::newest());
    let mut every: String = (' '..='~').collect();
    every.push_str("°±×Øµ\u{3bc}");
    let word = text_outlines::outlines(font.reader, font.file.bytes(), &every)
        .expect("it has each of them");
    assert_eq!(word.glyphs.len(), every.chars().count());
    assert_eq!(
        (word.units_per_em, word.capital_height),
        (1000, Some(700.0))
    );
    for (glyph, letter) in word.glyphs.iter().zip(every.chars()) {
        assert_eq!(glyph.contours.is_empty(), letter == ' ', "{letter:?}");
        for contour in &glyph.contours {
            for segment in &contour.segments {
                assert!(
                    matches!(segment, Segment::Line { .. }),
                    "{letter:?} is curved"
                );
            }
        }
    }
}
