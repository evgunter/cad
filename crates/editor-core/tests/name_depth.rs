//! **A stable name nested past every stack, through every door, on the
//! smallest stack a door runs on.**
//!
//! A name nests one whole name per derivation level: a chain of K
//! unions, each of the one before alone, names its faces K levels deep,
//! each level carrying its member's name in through its read.
//! Every door that holds such a name — evaluation and the drop of its
//! result, a name's `Debug`, the edit door, the split's re-map, save,
//! load and the content pin — runs here on a thread whose stack is the
//! wasm32 build's (one mebibyte), at a depth a walk that recursed once
//! per level could not reach on it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::{
    CapEnd, DocEdit, EntityKind, EvalOptions, Node, PersistError, ProfileDoc, RecipeNodeId,
    RoleSeg, StableName, VarId, all_faces, canonical_bytes, content_pin, load, meta::MetaValue,
    refactor::remap_name, save,
};
use fixture::{in_member, insert, len, on_frame, run, square};
use geom_core::Tol;
use test_utils::own_thread::on_the_smallest_stack;

/// A square extrude, then `k` unions each of the one before alone: the
/// top union names its faces `k` levels deep. Returns the document, the
/// extrude and the unions in order.
fn chain(label: &str, k: usize) -> (ProfileDoc, RecipeNodeId, Vec<RecipeNodeId>) {
    let doc = ProfileDoc::empty_derived(label, Tol::witness());
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, 1.0)],
    );
    let (mut doc, extrude) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let mut unions = Vec::with_capacity(k);
    let mut input = extrude;
    for _ in 0..k {
        let (next, union) = insert(
            doc,
            Node::Union {
                members: editor_core::Bodies::spelled(vec![input.into()]),
            },
        );
        doc = next;
        unions.push(union);
        input = union;
    }
    (doc, extrude, unions)
}

/// Past the depth a recursive `Debug` of one name reached on this
/// stack in a dev build (about 700 levels), and far past the reader's
/// recursion limit a saved name had to fit (41 levels for a bare name).
const LEVELS: usize = 1_000;

/// One chain, through every door that holds its names: evaluated, a
/// name printed, the evaluation dropped; then a fillet authoring the
/// deepest edge name through the edit door, and the document saved,
/// loaded, re-saved and pinned.
#[test]
fn a_chain_of_unions_names_past_every_stack_through_every_door_on_the_smallest_stack() {
    on_the_smallest_stack(|| {
        let tol = Tol::witness();
        let (doc, extrude, unions) = chain("name-depth", LEVELS);
        let top = *unions.last().expect("a union");
        let ev = run(&doc, &EvalOptions::default());
        let faces = all_faces(&ev, top);
        assert_eq!(faces.len(), 6, "the top union's body is a block's");
        let shown = format!("{:?}", faces[0]);
        assert_eq!(
            shown.matches("From").count(),
            LEVELS,
            "the name nests one read per union, and Debug renders each"
        );
        drop(faces);
        drop(ev);
        // An edge of the top union, named through every union: the
        // name a pick on it would author.
        let rim = fixture::rim_edge(
            extrude,
            editor_core::CapEnd::End,
            fixture::piece(&doc, extrude, 0, 0),
        );
        let mut member = extrude;
        let mut deep = rim;
        for &union in &unions {
            deep = StableName {
                kind: deep.kind,
                node: union,
                path: vec![RoleSeg::From {
                    read: fixture::out(&doc, member),
                    of: deep.into(),
                }],
            };
            member = union;
        }
        // Through the edit door, at the top union's body.
        let (doc, _) = insert(doc, Node::fillet(top, len(0.1), vec![deep.clone()]));
        let text = save(&doc, tol).expect("the document saves");
        let loaded = load(&text, tol).expect("and loads back");
        assert_eq!(loaded, doc, "the loaded document is the saved one");
        assert_eq!(
            canonical_bytes(&loaded, tol).unwrap(),
            canonical_bytes(&doc, tol).unwrap(),
            "and pins the same bytes"
        );
        assert_eq!(
            content_pin(&loaded, tol).unwrap(),
            content_pin(&doc, tol).unwrap()
        );
        let resaved = save(&loaded, tol).expect("the loaded document saves");
        assert_eq!(resaved, text, "and saves the same text");
        drop((doc, loaded, deep));
    });
}

#[test]
fn a_split_remaps_a_name_past_every_stack_on_the_smallest_stack() {
    on_the_smallest_stack(|| {
        let depth = 20_000;
        let leaf = StableName {
            kind: editor_core::EntityKind::Face,
            node: RecipeNodeId::new(0, 1),
            path: vec![editor_core::test_support::synthetic_cap(
                editor_core::CapEnd::End,
            )],
        };
        let (k, moved_k) = (VarId::new(0, 7), VarId::new(0, 107));
        let name = (0..depth).fold(leaf, |n, level| {
            in_member(RecipeNodeId::new(0, 2 + level % 3), vec![(k, 0)], n)
        });
        let map = (1..=4)
            .map(|n| (RecipeNodeId::new(0, n), RecipeNodeId::new(0, n + 100)))
            .collect();
        let indices = [(k, moved_k)].into_iter().collect();
        let moved = remap_name(
            &name,
            &map,
            &Default::default(),
            &Default::default(),
            &Default::default(),
            &Default::default(),
            &indices,
        )
        .expect("every id is mapped");
        let expect = (0..depth).fold(
            StableName {
                kind: editor_core::EntityKind::Face,
                node: RecipeNodeId::new(0, 101),
                path: vec![editor_core::test_support::synthetic_cap(
                    editor_core::CapEnd::End,
                )],
            },
            |n, level| in_member(RecipeNodeId::new(0, 102 + level % 3), vec![(moved_k, 0)], n),
        );
        assert!(
            moved == expect,
            "every level moves to the other document's ids"
        );
    });
}

/// A square extrude, and the name of one of its rim edges and of its
/// end cap.
fn block(label: &str) -> (ProfileDoc, RecipeNodeId, StableName, StableName) {
    let doc = ProfileDoc::empty_derived(label, Tol::witness());
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, 1.0)],
    );
    let (doc, extrude) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let rim = fixture::rim_edge(extrude, CapEnd::End, fixture::piece(&doc, extrude, 0, 0));
    let cap = StableName {
        kind: EntityKind::Face,
        node: extrude,
        path: vec![editor_core::test_support::cap_role(
            &doc,
            extrude,
            CapEnd::End,
            geom_core::Tol::witness(),
        )],
    };
    (doc, extrude, rim, cap)
}

/// `name` under `levels` `Member` qualifiers, one family's member
/// wrapped in another's.
fn in_parts(name: StableName, levels: usize) -> StableName {
    (0..levels).fold(name, |of, _| StableName {
        kind: of.kind,
        node: of.node,
        path: vec![RoleSeg::Member {
            at: vec![(VarId::new(0, 9), 0)],
            of: of.into(),
        }],
    })
}

/// The block with a fillet over its rim edge and a metadata record on
/// its cap, each name `levels` member qualifiers deep, through the edit
/// door; saved, and the saved text loaded back.
fn names_in_parts(levels: usize) -> (ProfileDoc, String) {
    let tol = Tol::witness();
    let (doc, extrude, rim, cap) = block("names-in-parts");
    let (doc, _) = insert(
        doc,
        Node::fillet(extrude, len(0.1), vec![in_parts(rim, levels)]),
    );
    let read = doc.read_of_node(extrude).expect("the block's one output");
    let (doc, _) = fixture::step(
        doc,
        DocEdit::SetAppearanceMeta {
            body: read,
            name: in_parts(cap, levels),
            key: "probe".to_owned(),
            value: MetaValue::map([("v".to_owned(), MetaValue::Int(1.into()))].into())
                .expect("a shallow value"),
        },
    );
    let text = save(&doc, tol).expect("the document saves");
    (doc, text)
}

/// **Names nested past the load door's limit save and load, on the
/// smallest stack, and the file stays linear in their depth**: a
/// fillet's edge and a metadata record's face each named 1 024
/// member qualifiers deep round-trip through save and load, byte for byte and pin
/// for pin. Twice as deep writes a file under twice as long: the pretty
/// layout stops indenting where only a name nests.
#[test]
fn names_a_thousand_member_qualifiers_deep_save_and_load_on_the_smallest_stack() {
    on_the_smallest_stack(|| {
        let tol = Tol::witness();
        let (doc, text) = names_in_parts(1_024);
        let loaded = load(&text, tol).expect("the document loads back");
        assert!(loaded == doc, "the loaded document is the saved one");
        assert_eq!(
            save(&loaded, tol).expect("the loaded document saves"),
            text,
            "and saves the same text"
        );
        assert_eq!(
            content_pin(&loaded, tol).unwrap(),
            content_pin(&doc, tol).unwrap(),
            "and pins the same"
        );
        let (_, twice) = names_in_parts(2_048);
        assert!(
            twice.len() * 10 < text.len() * 21,
            "twice as deep, {} bytes against {}: the file grows linearly",
            twice.len(),
            text.len()
        );
        drop((doc, loaded));
    });
}

/// `value` wrapped `levels` times in `wrap`, a JSON object or array
/// around its one member.
fn nested(
    value: serde_json::Value,
    levels: usize,
    wrap: fn(serde_json::Value) -> serde_json::Value,
) -> serde_json::Value {
    (0..levels).fold(value, |v, _| wrap(v))
}

/// The first object under `at` holding every key of `keys`, mutably.
fn holding<'v>(
    at: &'v mut serde_json::Value,
    keys: &[&str],
) -> Option<&'v mut serde_json::Map<String, serde_json::Value>> {
    let here =
        matches!(&*at, serde_json::Value::Object(o) if keys.iter().all(|k| o.contains_key(*k)));
    match at {
        serde_json::Value::Object(o) => {
            if here {
                Some(o)
            } else {
                o.values_mut().find_map(|v| holding(v, keys))
            }
        }
        serde_json::Value::Array(a) => a.iter_mut().find_map(|v| holding(v, keys)),
        _ => None,
    }
}

/// **What nests outside a name is bounded as before, whatever keys sit
/// beside it**: an index's count, which sits beside its `within`; a
/// metadata value under a user's `"kind"` key; and a metadata
/// object spelled like a name, its `"path"` an array. Each nested past
/// the load door's limit is refused by the scan, on the smallest stack,
/// before a reader descends into it.
#[test]
fn what_nests_outside_a_name_is_refused_past_the_limit_whatever_keys_sit_beside_it() {
    let tol = Tol::witness();
    let (doc, extrude, _, cap) = block("outside-names");
    let (doc, k, _) = crate::fixture::linear(doc, extrude, [1.0, 0.0, 0.0], 2.0, 2);
    // An index within `k`, so a saved count sits beside a `within`.
    let (doc, _) = crate::fixture::index_of(doc, "j", editor_core::Formula::count(2), Some(k));
    let read = crate::fixture::painted_in(&doc, &cap);
    let (doc, _) = fixture::step(
        doc,
        DocEdit::SetAppearanceMeta {
            body: read,
            name: cap,
            key: "probe".to_owned(),
            value: MetaValue::map(
                [
                    ("v".to_owned(), MetaValue::Int(1.into())),
                    ("kind".to_owned(), MetaValue::Str("mine".to_owned())),
                ]
                .into(),
            )
            .expect("a shallow value"),
        },
    );
    let text = save(&doc, tol).expect("the document saves");
    let (header, body) = crate::wire::header_and_body(&text);
    let past = editor_core::test_support::BODY_NESTING + 10;
    let edited = |edit: &dyn Fn(&mut serde_json::Value)| {
        let mut value: serde_json::Value = serde_json::from_str(body).expect("a body is JSON");
        edit(&mut value);
        format!(
            "{header}\n{}\n",
            serde_json::to_string(&value).expect("it writes")
        )
    };
    let neg = |v| serde_json::json!({ "Neg": v });
    let list = |v| serde_json::json!({ "List": [v] });
    let array = |v| serde_json::json!([v]);
    let cases = [
        (
            "an index's count beside its seat",
            edited(&|v| {
                let index = holding(v, &["count", "seat"]).expect("the index's fields");
                let count = index.remove("count").expect("a count");
                index.insert("count".to_owned(), nested(count, past, neg));
            }),
        ),
        (
            "a metadata value under a user's kind",
            edited(&|v| {
                let meta = holding(v, &["v", "kind"]).expect("the metadata map");
                meta.insert(
                    "kind".to_owned(),
                    nested(serde_json::json!({ "Int": 1 }), past, list),
                );
            }),
        ),
        (
            "a metadata object spelled like a name",
            edited(&|v| {
                let meta = holding(v, &["v", "kind"]).expect("the metadata map");
                meta.insert("node".to_owned(), serde_json::json!(1));
                meta.insert(
                    "path".to_owned(),
                    nested(serde_json::json!([]), past, array),
                );
            }),
        ),
    ];
    for (what, text) in cases {
        let refused = on_the_smallest_stack(move || load(&text, Tol::witness()).err());
        assert!(
            matches!(
                &refused,
                Some(PersistError::Parse { message, .. }) if message.starts_with("the body nests deeper than")
            ),
            "{what}: refused by the scan, got {refused:?}"
        );
    }
}

/// **A malformed name nested deep in a document refuses where it is
/// written**, in the words the derived form gives there: a misspelled
/// variant at the bottom of a name 1 024 member qualifiers deep, and an
/// unknown field in a name nested a few levels down, each at its own
/// line and column of the body.
#[test]
fn a_malformed_name_nested_deep_in_a_document_refuses_where_it_is_written() {
    let place = |text: &str, token: &str| {
        let body = crate::wire::header_and_body(text).1;
        let at = body.find(token).expect("the token") + token.len();
        let line = 1 + body[..at].matches('\n').count();
        let column = at - body[..at].rfind('\n').map_or(0, |nl| nl + 1);
        (line, column)
    };
    for levels in [3, 1_024] {
        let (_, text) = names_in_parts(levels);
        let bad = text.replacen("\"RimEdge\"", "\"RimEdgf\"", 1);
        let (line, column) = place(&bad, "\"RimEdgf\"");
        let refused = on_the_smallest_stack(move || load(&bad, Tol::witness()).err());
        match refused {
            Some(PersistError::Unreadable {
                line: l,
                column: c,
                detail,
            }) => {
                assert_eq!(
                    (l, c),
                    (line, column),
                    "{levels} deep: where the variant is written"
                );
                assert!(
                    detail.starts_with("unknown variant `RimEdgf`")
                        && detail.ends_with(&format!(" at line {line} column {column}")),
                    "{levels} deep: the derived form's words, placed: {detail}"
                );
            }
            other => panic!("{levels} deep: unreadable, got {other:?}"),
        }
        let bad = text.replacen("\"Member\": {", "\"Member\": {\n\"x\": 0,", 2);
        let refused = load(&bad, Tol::witness()).err();
        assert!(
            matches!(&refused, Some(PersistError::Unreadable { detail, .. }) if detail.starts_with("unknown field `x`, expected `at` or `of`")),
            "{levels} deep: an unknown field in a nested segment, got {refused:?}"
        );
    }
}
