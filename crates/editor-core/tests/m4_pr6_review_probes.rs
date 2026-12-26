//! The M4 PR 6 review's adversarial probe suite, ADOPTED as pins
//! (fix pass): the three attacks that landed (MAJOR-1 all-ones NaN,
//! MAJOR-2 duplicate map keys, NOTE-5 header lenience) now assert the
//! FIXED doors; the nine that held stay verbatim as regression pins.
//! Reviewer-authored (pr6-review-probe.rs); adapted with per-map
//! duplicate pins and DescToken structure/data non-aliasing pins.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::test_support::evaluate;
use editor_core::{
    AttrKind, CancelToken, Dimension, DocEdit, EntityKind, EvalOptions, ExprPath, Formula, FreeVar,
    Node, PersistError, ProfileDoc, ProfileProgram, RecipeNodeId, RoleSeg, SlotId, StableName,
    VarName, appearance::Attr, appearance::Rgba8, apply, load, meta::MetaValue, save,
    witness::BranchCertification, witness::WitnessDatum,
};
use fixture::{desc, insert, len, on_frame};
use geom_core::Tol;

fn small() -> (ProfileDoc, String) {
    let doc = ProfileDoc::empty_derived("m4_pr6_review_probes", Tol::witness());
    let (doc, p) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]],
    );
    let (doc, _) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let doc = apply(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static("q"),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, 2.5)),
        },
        Tol::witness(),
    )
    .unwrap()
    .doc;
    let text = save(&doc, Tol::witness()).unwrap();
    (doc, text)
}

/// ATTACK 1: the save-door NaN walk skips bits == u64::MAX (the
/// float_bits loop marker), but 0xFFFF_FFFF_FFFF_FFFF is itself a real
/// NaN and the payload is pub. Does save accept it?
///
/// **The attack surface is now empty**, and that is the claim. v4 made
/// program arguments `Expr`s, shrinking a profile's raw floats to the
/// 12 plane placement values; the sketch frame becoming a NODE removed
/// those too. A profile payload is an id and a list of programs — a
/// float has nowhere to sit — and the frame that carries the plane
/// holds `Expr`s, so the all-ones NaN is refused one layer EARLIER, at
/// the literal door, and never becomes document data at all.
#[test]
fn attack_all_ones_nan_slips_save_door() {
    let nan = f64::from_bits(u64::MAX);
    assert!(nan.is_nan(), "the marker bit pattern is a real NaN");
    // Every slot a frame is authored through refuses it, by dimension:
    // the origin is a Length, the two axes are Scalars.
    for dim in [Dimension::Length, Dimension::Scalar] {
        assert!(
            matches!(
                Formula::literal(nan, dim),
                Err(editor_core::DimensionError::NonFiniteLiteral)
            ),
            "the {dim:?} literal door must refuse the all-ones NaN"
        );
    }
    // And a document built the only way that is left saves clean: the
    // profile carries no float for the walk to miss.
    let doc = ProfileDoc::empty_derived("m4_pr6_review_probes", Tol::witness());
    let (doc, p) = on_frame(
        doc,
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]],
    );
    save(&doc, Tol::witness()).expect("a float-free profile saves");
    assert!(
        matches!(doc.node(p), Some(Node::Profile(_))),
        "the profile is in the document that saved"
    );
}

/// MAJOR-1's structural fix, restated at the v4 substrate: loop shape
/// is STRUCTURE (the program enum), so no float value can alias a
/// loop boundary — and the former NaN-payload attack is now refused
/// one layer EARLIER, at the Expr literal door, so the sentinel class
/// cannot even be built into program data.
#[test]
fn tokens_separate_structure_from_data() {
    // These two programs never enter a document — the comparison is
    // about loop STRUCTURE.
    let quad = |loops: Vec<Vec<(f64, f64)>>| desc(loops);
    // Loop shape stays structure-distinct: (2 loops of 1 point) vs
    // (1 loop of 2 points) — different programs, never a value alias.
    let two_loops = quad(vec![vec![(0.0, 0.0)], vec![(1.0, 1.0)]]);
    let one_loop = quad(vec![vec![(0.0, 0.0), (1.0, 1.0)]]);
    assert!(two_loops != one_loop);
    // The NaN payload class dies at construction (ruled door 1): a
    // program literal cannot carry the all-ones pattern at all.
    assert!(matches!(
        editor_core::Formula::literal(f64::from_bits(u64::MAX), editor_core::Dimension::Scalar),
        Err(editor_core::DimensionError::NonFiniteLiteral)
    ));
}

/// ATTACK 2: duplicate JSON object keys in serde-derived BTreeMaps
/// (vars / nodes / metadata / witnesses) — last-wins silently?
#[test]
fn attack_duplicate_json_keys() {
    let (doc, text) = small();
    // Duplicate the "q" variable's entry with a different value.
    let q = doc.var_named("q").expect("the fixture declares q");
    let key = format!("\"{}\": {{", q.0);
    let dup_param = text.replacen(
        &key,
        &format!(
            "{key}\"kind\":\"Length\",\"def\":{{\"Free\":{{\"Continuous\":{{\"dim\":\
             \"Length\",\"value\":9.75,\"display_unit\":\"m\"}}}}}}}}, {key}"
        ),
        1,
    );
    assert_ne!(dup_param, text, "fixture must contain the variable");
    match load(&dup_param, Tol::witness()) {
        Err(PersistError::Unreadable { detail, .. }) => {
            assert!(
                detail.contains("duplicate variable key") && detail.contains(&q.to_string()),
                "refusal must name key and section: {detail}"
            );
        }
        other => panic!("duplicate variable key must refuse typed, got {other:?}"),
    }
}

/// The node map's first two keys as the save spells them, `"<id>":`:
/// the map is keyed by id, so they are the two smallest ids.
fn first_two_node_keys(doc: &ProfileDoc) -> (String, String) {
    let mut ids = doc.ids().to_vec();
    ids.sort();
    let key = |i: usize| format!("\"{}\":", ids[i].0);
    (key(0), key(1))
}

/// ATTACK 2b: duplicate node-id keys (one key twice).
#[test]
fn attack_duplicate_node_keys() {
    let (doc, text) = small();
    // Find the node map's first entry and duplicate the whole entry:
    // it runs until the second key at the same level.
    let (first, second) = first_two_node_keys(&doc);
    let start = text.find(&first).expect("the first node key");
    let end = text.find(&second).expect("the second node key");
    let entry = &text[start..end];
    let doubled = format!(
        "{}{}{}",
        &text[..start],
        format_args!("{entry}{entry}"),
        &text[end..]
    );
    match load(&doubled, Tol::witness()) {
        Err(PersistError::Unreadable { detail, .. }) => {
            assert!(
                detail.contains("duplicate snapshot node key"),
                "refusal must name key and section: {detail}"
            );
        }
        other => panic!("duplicate node key must refuse typed, got {other:?}"),
    }
}

/// ATTACK 2c: non-canonical integer key text (a leading zero) — two
/// spellings of one id.
#[test]
fn attack_noncanonical_integer_keys() {
    let (doc, text) = small();
    let (first, second) = first_two_node_keys(&doc);
    let start = text.find(&first).expect("the first node key");
    let end = text.find(&second).expect("the second node key");
    let entry = &text[start..end];
    let alias = entry.replacen(&first, &first.replacen('"', "\"0", 1), 1);
    let doubled = format!(
        "{}{}{}",
        &text[..start],
        format_args!("{entry}{alias}"),
        &text[end..]
    );
    match load(&doubled, Tol::witness()) {
        Err(_) => {}
        Ok(_) => panic!("{first} and its zero-padded spelling both accepted — silent last-wins"),
    }
}

/// ATTACK 3: long decimal strings that differ in the last ulp must
/// parse correctly rounded (float_roundtrip). Craft the file text.
#[test]
fn attack_long_decimal_strings() {
    let (_, text) = small();
    // 0.1 + tiny perturbations spelled with 25 digits: each must load
    // as the correctly-rounded nearest f64 (== Rust's own parse).
    for s in [
        "0.1000000000000000055511151231257827",  // == 0.1 exactly
        "0.1000000000000000055511151231257828",  // still 0.1
        "0.10000000000000000555111512312578271", // still 0.1
        "0.09999999999999999167332731531132594", // 0.1.next_down()
        "2.2250738585072011e-308",               // rounding-boundary
        "2.2250738585072012e-308",
        "4.9406564584124654e-324", // min subnormal spelled long
        "8.98846567431158e307",
    ] {
        let expect: f64 = s.parse().unwrap(); // Rust core: correctly rounded
        let crafted = text.replace("\"value\": 2.5", &format!("\"value\": {s}"));
        assert_ne!(crafted, text);
        let loaded = load(&crafted, Tol::witness()).expect("valid file");
        let Some(FreeVar::Continuous { value, .. }) = loaded.free_named("q") else {
            panic!("param lost")
        };
        assert_eq!(
            value.to_bits(),
            expect.to_bits(),
            "long decimal {s} misparsed: got {value:?} want {expect:?}"
        );
    }
}

/// ATTACK 4: inf via out-of-range exponent in the file text.
#[test]
fn attack_inf_via_big_exponent() {
    let (_, text) = small();
    for s in ["1e999", "-1e999", "1e309"] {
        let crafted = text.replace("\"value\": 2.5", &format!("\"value\": {s}"));
        assert_ne!(crafted, text);
        match load(&crafted, Tol::witness()) {
            Err(PersistError::Parse { .. }) => {}
            Ok(l) => panic!("{s} loaded as {:?}", l.free_named("q")),
            Err(e) => panic!("unexpected refusal for {s}: {e:?}"),
        }
    }
}

/// ATTACK 5: a document every DocEdit variant authored — round-trip +
/// evaluation fingerprint identity (independent of the shipped kitchen
/// sink).
#[test]
fn attack_all_fourteen_edit_variants_round_trip() {
    let quad = |o: f64| {
        desc(vec![vec![
            (o, 0.0),
            (o + 1.0, 0.0),
            (o + 1.0, 1.0),
            (o, 1.0),
        ]])
    };
    let mut doc = ProfileDoc::empty_derived("m4_pr6_review_probes", Tol::witness());
    let push = |doc: &mut ProfileDoc, e: DocEdit<ProfileProgram>| -> Option<RecipeNodeId> {
        let a = apply(doc, &e, Tol::witness())
            .unwrap_or_else(|err| panic!("edit {e:?} refused: {err:?}"));
        *doc = a.doc;
        a.record.minted
    };
    // 1 DeclareVar
    push(
        &mut doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("d"),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.5)),
        },
    );
    // 2 InsertNode xN — the two quads sit at different x offsets.
    let p0 = push(
        &mut doc,
        DocEdit::InsertNode {
            node: Box::new(Node::Profile(quad(0.0))),
            fresh: Vec::new(),
        },
    )
    .unwrap();
    let e0 = push(
        &mut doc,
        DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: p0.into(),
                distance: Formula::named(VarName::from_static("d"), Dimension::Length),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
    )
    .unwrap();
    let p1 = push(
        &mut doc,
        DocEdit::InsertNode {
            node: Box::new(Node::Profile(quad(1.0))),
            fresh: Vec::new(),
        },
    )
    .unwrap();
    let e1 = push(
        &mut doc,
        DocEdit::InsertNode {
            node: Box::new(Node::Extrude {
                profile: p1.into(),
                distance: len(1.5),
                slide: editor_core::straight(),
            }),
            fresh: Vec::new(),
        },
    )
    .unwrap();
    // `e1` joins `e0`'s space, as an operator's operands share one.
    let in_e0 = doc
        .node_space(e0)
        .expect("a construction is in its own space");
    let e1_in = push(
        &mut doc,
        DocEdit::InsertNode {
            node: Box::new(Node::place(
                editor_core::BodyRead::plain(editor_core::Operand::from(e1)),
                editor_core::Operand::Var(in_e0),
                editor_core::stand().bundle(),
            )),
            fresh: Vec::new(),
        },
    )
    .unwrap();
    let boole = push(
        &mut doc,
        DocEdit::InsertNode {
            node: Box::new(Node::Union {
                members: editor_core::Bodies::spelled(vec![e0.into(), e1_in.into()]),
            }),
            fresh: Vec::new(),
        },
    )
    .unwrap();
    // A doomed node for DeleteNode.
    let doomed = push(
        &mut doc,
        DocEdit::InsertNode {
            node: Box::new(Node::Profile(quad(5.0))),
            fresh: Vec::new(),
        },
    )
    .unwrap();
    // 3 DeleteNode
    push(&mut doc, DocEdit::DeleteNode { id: doomed });
    // 4 SetParam (continuous slot)
    push(
        &mut doc,
        DocEdit::SetParam {
            node: e1,
            slot: SlotId::Distance,
            value: len(2.0).into(),
            fresh: Vec::new(),
        },
    );
    // 5 SetExpression (whole-slot path)
    push(
        &mut doc,
        DocEdit::SetExpression {
            path: ExprPath {
                node: e1,
                slot: SlotId::Distance,
                path: vec![],
            },
            expr: len(1.75),
        },
    );
    // 6 a row of the union and a copy of its member 0, for
    // SetStructuralParam on the copy's index
    push(
        &mut doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("k"),
            def: editor_core::VarDecl::Index {
                count: Formula::count(2),
                after: None,
            },
        },
    );
    let k = doc.var_named("k").expect("the index");
    let slide = Formula::mul(crate::fixture::scalar_of(k), len(4.0)).unwrap();
    let placed = editor_core::Placed::of(
        &doc,
        Vec::new(),
        vec![(editor_core::Coord::slide(editor_core::TargetAxis::X), slide)],
    );
    let row = push(
        &mut doc,
        DocEdit::InsertNode {
            node: Box::new(Node::place(
                editor_core::BodyRead::plain(editor_core::Operand::from(boole)),
                editor_core::Operand::Var(in_e0),
                placed.bundle(),
            )),
            fresh: Vec::new(),
        },
    )
    .unwrap();
    // SetYields: the index's binder yields the row (D10 `[repetition]`).
    let row_copy = doc.output(row, 0).expect("the row's copy");
    push(
        &mut doc,
        DocEdit::SetYields {
            binder: k.into(),
            yields: vec![row_copy.into()],
        },
    );
    let pat = push(
        &mut doc,
        DocEdit::InsertNode {
            node: Box::new(Node::place(
                editor_core::BodyRead::indexed(row, vec![Formula::count(0)]),
                editor_core::Operand::Var(in_e0),
                editor_core::stand().bundle(),
            )),
            fresh: Vec::new(),
        },
    )
    .unwrap();
    push(
        &mut doc,
        DocEdit::SetStructuralParam {
            node: pat,
            slot: SlotId::Index {
                seat: editor_core::OperandSlot::Source,
                k: 0,
            },
            expr: Formula::count(1),
            fresh: Vec::new(),
        },
    );
    // 7 ReWitness
    push(
        &mut doc,
        DocEdit::ReWitness {
            node: p0,
            witness: WitnessDatum {
                schema: 1,
                bytes: vec![0xff; 8],
            }, // NaN-looking bytes: opaque, must NOT be scanned
        },
    );
    // 8 ReWitnessBulk
    push(
        &mut doc,
        DocEdit::ReWitnessBulk {
            entries: vec![
                (
                    p0,
                    WitnessDatum {
                        schema: 1,
                        bytes: vec![0x00, 0x80],
                    },
                ),
                (
                    p1,
                    WitnessDatum {
                        schema: 1,
                        bytes: vec![],
                    },
                ),
            ],
            certification: BranchCertification {
                schema: 1,
                bytes: vec![0xaa, 0xbb],
            },
        },
    );
    // 9 SetAppearance + 10 SetAppearanceMeta on the union body
    let body = StableName {
        kind: EntityKind::Body,
        node: boole,
        path: vec![RoleSeg::OutputBody],
    };
    let read = crate::fixture::painted_in(&doc, &body);
    push(
        &mut doc,
        DocEdit::SetAppearance {
            body: read,
            name: body.clone(),
            attr: Attr::Color(Rgba8::opaque(1, 2, 3)),
        },
    );
    let mut m = std::collections::BTreeMap::new();
    m.insert("v".to_owned(), MetaValue::Int(1.into()));
    m.insert("neg".to_owned(), MetaValue::Float(-0.0));
    let read = crate::fixture::painted_in(&doc, &body);
    push(
        &mut doc,
        DocEdit::SetAppearanceMeta {
            body: read,
            name: body.clone(),
            key: "adv/probe".into(),
            value: MetaValue::map(m.clone()).expect("a shallow value"),
        },
    );
    let read = crate::fixture::painted_in(&doc, &body);
    push(
        &mut doc,
        DocEdit::SetAppearanceMeta {
            body: read,
            name: body.clone(),
            key: "adv/probe2".into(),
            value: MetaValue::map(m).expect("a shallow value"),
        },
    );
    // 11 ClearAppearanceMeta
    let read = crate::fixture::painted_in(&doc, &body);
    push(
        &mut doc,
        DocEdit::ClearAppearanceMeta {
            body: read,
            name: body.clone(),
            key: "adv/probe2".into(),
        },
    );
    // 12 Rebind: repair the body name onto the member copy's output
    // body.
    let to = StableName {
        kind: EntityKind::Body,
        node: pat,
        path: vec![RoleSeg::OutputBody],
    };
    push(
        &mut doc,
        DocEdit::Rebind {
            body: None,
            from: body,
            to: to.clone(),
        },
    );
    // 13 ClearAppearance (attr moved with the record to `to`)
    let read = crate::fixture::painted_in(&doc, &to);
    push(
        &mut doc,
        DocEdit::ClearAppearance {
            body: read,
            name: to,
            kind: AttrKind::Color,
        },
    );
    // 14 SetTolerance (ambient value: keeps this process evaluable)
    let amb = geom_core::Tol::witness().get().eps;
    push(&mut doc, DocEdit::SetTolerance { eps: amb });

    let text = save(&doc, Tol::witness()).expect("save");
    let loaded = load(&text, Tol::witness()).expect("load");
    assert!(loaded.bit_eq(&doc), "loaded doc bit-identical");
    // Evaluation identity fingerprint.
    let fp = |d: &ProfileDoc| {
        let ev = evaluate::<f64>(
            d,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            Tol::witness(),
        );
        let held: Vec<_> = ev
            .stands()
            .map(|(id, stand)| (id, stand, ev.node_error(id)))
            .collect();
        format!("{:?}|{:?}|{:?}", ev.order, held, ev.appearance)
    };
    assert_eq!(fp(&doc), fp(&loaded), "evaluation fingerprint");
    // Canonical bytes.
    assert_eq!(save(&loaded, Tol::witness()).unwrap(), text);
}

/// ATTACK 6: truncation ladder — typed refusal at every cut, never a
/// partial document.
#[test]
fn attack_truncation_ladder() {
    let (_, text) = small();
    let n = text.len();
    for i in 1..=10 {
        let cut = &text[..(n * i / 11)];
        match load(cut, Tol::witness()) {
            Err(PersistError::Parse { .. } | PersistError::HeaderId { .. }) => {}
            Ok(_) => panic!("truncation at {} loaded", n * i / 11),
            Err(e) => panic!("untyped-ish refusal at {}: {e:?}", n * i / 11),
        }
    }
}

/// ATTACK 7: structural byte flips refuse; float-digit flips either
/// refuse or load a VALID different value (no panics, no partials).
#[test]
fn attack_byte_flips() {
    let (_, text) = small();
    let bytes = text.as_bytes();
    for pos in (10..text.len()).step_by(text.len() / 17) {
        let mut b = bytes.to_vec();
        b[pos] = match b[pos] {
            b'{' => b'[',
            b'"' => b'\'',
            b':' => b';',
            b',' => b'.',
            c if c.is_ascii_digit() => b'x',
            c => c ^ 0x01,
        };
        let Ok(s) = String::from_utf8(b) else {
            continue;
        };
        let _ = load(&s, Tol::witness()); // must not panic; Result either way
    }
}

/// ATTACK 8: ε as -0.0 and tiny-but-positive in the file text.
#[test]
fn attack_epsilon_doors_in_file() {
    let (doc, text) = small();
    let amb = format!("{:?}", doc.epsilon());
    let neg = text.replace(&format!("\"epsilon\": {amb}"), "\"epsilon\": -0.0");
    assert_ne!(neg, text, "epsilon field present as {amb}");
    match load(&neg, Tol::witness()) {
        Err(PersistError::Snapshot(_)) => {}
        other => panic!("-0.0 epsilon must refuse as snapshot invariant, got {other:?}"),
    }
}

/// ATTACK 9: header lenience — non-canonical spellings of the `id:`
/// line.
#[test]
fn attack_header_spellings() {
    let (doc, text) = small();
    let (header, body) = crate::wire::header_and_body(&text);
    let hex = doc.id().to_string();
    assert_eq!(header, format!("id: {hex}"));
    for h in [
        format!("id:{hex}"),
        format!("id:  {hex}"),
        format!("id: {hex} "),
        format!("ID: {hex}"),
        format!("id: {}", hex.to_uppercase()),
        format!("id: {}", &hex[1..]),
    ] {
        let t = format!("{h}\n{body}");
        match load(&t, Tol::witness()) {
            Err(PersistError::HeaderId { .. }) => {}
            other => panic!("non-canonical header {h:?} must refuse typed, got {other:?}"),
        }
    }
    // The canonical spelling still loads.
    assert!(load(&format!("id: {hex}\n{body}"), Tol::witness()).is_ok());
}

/// ATTACK 10: appearance key referencing a DELETED node (minted,
/// not live) in a crafted snapshot — and metadata insertion-order
/// canonicalization.
#[test]
fn attack_meta_order_canonical() {
    let (doc, _) = small();
    let name = StableName {
        kind: EntityKind::Body,
        node: doc.ids()[1],
        path: vec![RoleSeg::OutputBody],
    };
    let tree = |order: bool| {
        let mut m = std::collections::BTreeMap::new();
        if order {
            m.insert("v".to_owned(), MetaValue::Int(1.into()));
            m.insert("a".to_owned(), MetaValue::Int(2.into()));
        } else {
            m.insert("a".to_owned(), MetaValue::Int(2.into()));
            m.insert("v".to_owned(), MetaValue::Int(1.into()));
        }
        MetaValue::map(m).expect("a shallow value")
    };
    let mk = |order: bool| {
        let d = apply(
            &doc,
            &DocEdit::SetAppearanceMeta {
                body: crate::fixture::painted_in(&doc, &name),
                name: name.clone(),
                key: "k".into(),
                value: tree(order),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
        save(&d, Tol::witness()).unwrap()
    };
    assert_eq!(
        mk(true),
        mk(false),
        "insertion order must not leak into bytes"
    );
}

/// MAJOR-2, pinned PER MAP (fix pass): every serde-derived map in the
/// format refuses duplicate keys typed, naming key + section.
#[test]
fn duplicate_keys_refuse_in_every_map() {
    // A fixture whose save exercises witnesses, doc metadata slot,
    // appearance attrs and metadata, and a MetaValue map.
    let (doc, _) = small();
    let doc = apply(
        &doc,
        &DocEdit::ReWitness {
            node: doc.ids()[0],
            witness: WitnessDatum {
                schema: 1,
                bytes: vec![0x11],
            },
        },
        Tol::witness(),
    )
    .unwrap()
    .doc;
    let body = StableName {
        kind: EntityKind::Body,
        node: doc.ids()[1],
        path: vec![RoleSeg::OutputBody],
    };
    let doc = apply(
        &doc,
        &DocEdit::SetAppearance {
            body: crate::fixture::painted_in(&doc, &body),
            name: body.clone(),
            attr: Attr::Color(Rgba8::opaque(1, 2, 3)),
        },
        Tol::witness(),
    )
    .unwrap()
    .doc;
    let mut m = std::collections::BTreeMap::new();
    m.insert("v".to_owned(), MetaValue::Int(1.into()));
    let doc = apply(
        &doc,
        &DocEdit::SetAppearanceMeta {
            body: crate::fixture::painted_in(&doc, &body),
            name: body,
            key: "k".into(),
            value: MetaValue::map(m).expect("a shallow value"),
        },
        Tol::witness(),
    )
    .unwrap()
    .doc;
    let text = save(&doc, Tol::witness()).unwrap();
    // The key the document ALREADY carries (the profile's): the row is
    // about the strict map's duplicate refusal, and a second, unused
    // node id would be a witness on a node that cannot hold one — a
    // different door (`WitnessSite`).
    let witness_again = format!(
        "\"witnesses\": {{\"{}\": {{\"schema\": 9, \"bytes\": \"22\"}}, ",
        doc.ids()[0].0
    );

    // (surgery pattern, expected section words)
    let cases: [(&str, &str, &str); 5] = [
        (
            "\"witnesses\": {",
            &witness_again,
            "duplicate witness node key",
        ),
        (
            "\"metadata\": {},",
            "\"metadata\": {\"a\": \"x\", \"a\": \"y\"},",
            "duplicate document metadata key",
        ),
        (
            "\"attrs\": {",
            "\"attrs\": {\"Color\": {\"Color\": {\"r\":9,\"g\":9,\"b\":9,\"a\":255}}, ",
            "duplicate appearance attribute key",
        ),
        (
            "\"metadata\": {\n            \"k\"",
            "\"metadata\": {\n            \"k\": {\"Map\":{\"v\":{\"Int\":2}}},\n            \"k\"",
            "duplicate appearance metadata key",
        ),
        (
            "\"v\": {",
            "\"v\": {\"Int\": 7}, \"v\": {",
            "duplicate metadata map key",
        ),
    ];
    for (needle, replacement, expected) in cases {
        let crafted = text.replacen(needle, replacement, 1);
        assert_ne!(crafted, text, "fixture must contain {needle:?}");
        match load(&crafted, Tol::witness()) {
            Err(PersistError::Unreadable { detail, .. }) => assert!(
                detail.contains(expected),
                "expected {expected:?} in refusal, got: {detail}"
            ),
            other => panic!("{expected}: must refuse typed, got {other:?}"),
        }
    }
}

/// MAJOR-2's interchange twin: the ε-audit verdict summaries refuse
/// duplicate keys too (same strict-map door).
#[test]
fn duplicate_keys_refuse_in_verdict_summaries() {
    let json = r#"{"nodes":{"0:0000000000000000":{"status":"Ok","populations":{"p":[1,0,0],"p":[0,1,0]}}}}"#;
    let r: Result<editor_core::resolve::VerdictSummary, _> = serde_json::from_str(json);
    let e = r
        .expect_err("duplicate population key must refuse")
        .to_string();
    assert!(e.contains("duplicate verdict population key"), "{e}");
    let json = r#"{"nodes":{"0:0000000000000000":{"status":"Ok","populations":{}},"0:0000000000000000":{"status":"Failed","populations":{}}}}"#;
    let r: Result<editor_core::resolve::VerdictSummary, _> = serde_json::from_str(json);
    let e = r
        .expect_err("duplicate summary node key must refuse")
        .to_string();
    assert!(e.contains("duplicate verdict summary node key"), "{e}");
}
