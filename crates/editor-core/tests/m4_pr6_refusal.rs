//! M4 PR 6 — the refusal CI row: garbled headers, corrupt payloads and
//! truncated files refuse TYPED (position info included); non-finite
//! floats refuse typed at SAVE naming the site; the D4
//! one-process-one-ε doors refuse loudly. No silent best-effort
//! loads, ever.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;

use editor_core::expr::DimensionError;
use editor_core::persist::SnapshotError;
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, Dimension, DocEdit, EvalOptions, Formula, FreeVar, Node, NodeErrorKind,
    PersistError, ProfileDoc, VarName, apply, load, meta::MetaValue, save, witness::WitnessDatum,
};
use fixture::{insert, len, on_frame};
use geom_core::Tol;

/// A small valid document (profile + extrude + witness) and its save.
fn small() -> (ProfileDoc, String) {
    let doc = ProfileDoc::empty_derived("m4_pr6_refusal", Tol::witness());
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
        &DocEdit::ReWitness {
            node: p,
            witness: WitnessDatum {
                schema: 1,
                bytes: vec![0xab, 0xcd],
            },
        },
        Tol::witness(),
    )
    .expect("witness")
    .doc;
    let text = save(&doc, Tol::witness()).expect("save");
    (doc, text)
}

#[test]
fn missing_or_garbled_header_refuses_typed() {
    for text in ["", "not a save file", "id: banana\n{}"] {
        match load(text, Tol::witness()) {
            Err(PersistError::HeaderId { .. }) => {}
            other => panic!("expected HeaderId refusal for {text:?}, got {other:?}"),
        }
    }
}

#[test]
fn truncated_file_refuses_typed_with_position() {
    let (_, text) = small();
    let cut = &text[..text.len() * 2 / 3];
    match load(cut, Tol::witness()) {
        Err(PersistError::Parse {
            line,
            column,
            message,
        }) => {
            // serde_json's 1-based position; column is 0 exactly at a
            // line boundary (where an eps-dependent file length can
            // legitimately land the cut), so only the line is bounded.
            assert!(line >= 1, "position info must be real: {line}:{column}");
            assert!(!message.is_empty());
        }
        other => panic!("expected Parse with position, got {other:?}"),
    }
}

/// Valid JSON the typed shape rejects — a non-hex byte string, an
/// unknown field — is UNREADABLE by this build (the deserializer's own
/// rejection, recourse attached); only bytes that are not JSON at all
/// report as `Parse`. An ill-dimensioned expression is the one `Data`
/// failure that is neither: it has a typed refusal to carry and
/// carries it ([`dimension_refusals_cross_the_load_door_whole`]).
#[test]
fn corrupt_payloads_refuse_typed() {
    let (_, text) = small();
    // Non-hex witness bytes.
    let bad_hex = text.replace("\"abcd\"", "\"abxd\"");
    assert_ne!(bad_hex, text, "fixture must contain the hex bytes");
    assert!(
        matches!(
            load(&bad_hex, Tol::witness()),
            Err(PersistError::Unreadable { .. })
        ),
        "non-hex byte string must refuse"
    );
    // An unknown field (deny_unknown_fields — no silent tolerance).
    let extra = text.replace("\"snapshot\":", "\"extra\": 1, \"snapshot\":");
    assert!(
        matches!(
            load(&extra, Tol::witness()),
            Err(PersistError::Unreadable { .. })
        ),
        "unknown field must refuse"
    );
}

/// The save's text back out with the variable the extrude's distance
/// reads defined by the expression `wire`.
///
/// The tamper is STRUCTURAL rather than a string replacement: an
/// expression's spelling carries whatever fields `WireExpr` has today
/// (a `unit` arrived after this file was written) and the layout is
/// whatever `to_string_pretty` produces, so a needle written out in
/// full stops matching without stopping the test, and an assertion
/// nothing reaches is documentation. This one fails if the slot it
/// aims at is not there.
fn with_distance(text: &str, wire: serde_json::Value) -> String {
    let (header, body_text) = crate::wire::header_and_body(text);
    let mut body: serde_json::Value = serde_json::from_str(body_text).expect("a JSON body");
    let nodes = body["snapshot"]["nodes"]
        .as_object_mut()
        .expect("a node map");
    let distances: Vec<String> = nodes
        .values()
        .filter_map(|node| node.get("Extrude")?["distance"].as_str().map(str::to_owned))
        .collect();
    let [distance] = &distances[..] else {
        panic!("the fixture has exactly one extrude to tamper, got {distances:?}")
    };
    body["snapshot"]["vars"][distance.as_str()] = serde_json::json!({
        "kind": "Length",
        "def": { "Defined": wire },
    });
    format!(
        "{header}\n{}",
        serde_json::to_string(&body).expect("re-emit")
    )
}

/// A stored wire leaf read at `dim`: a reader of a variable, whose id
/// nothing reads before the rebuild has checked the tree's dimensions.
fn wire_leaf(dim: &str) -> serde_json::Value {
    serde_json::json!({ "Var": { "var": "1:0000000000000001", "dim": dim } })
}

/// An expression the document layer's dimension checker refuses crosses
/// the load door WHOLE: `PersistError::Dimension` carries the
/// `DimensionError` itself, not a sentence about it.
///
/// The refusal is the one the AUTHORING constructors raise for the same
/// tree, because the rebuild runs those constructors.
#[test]
fn dimension_refusals_cross_the_load_door_whole() {
    let (_, text) = small();
    let length = wire_leaf("Length");
    let angle = wire_leaf("Angle");
    let cases: [(serde_json::Value, DimensionError); 4] = [
        (
            serde_json::json!({ "Add": [length.clone(), angle.clone()] }),
            DimensionError::Mismatch {
                op: "add",
                left: Dimension::Length,
                right: Dimension::Angle,
            },
        ),
        (
            serde_json::json!({ "Mul": [length.clone(), length.clone()] }),
            DimensionError::MulNeedsScalar {
                left: Dimension::Length,
                right: Dimension::Length,
            },
        ),
        (
            serde_json::json!({ "Sin": length.clone() }),
            DimensionError::TrigNeedsAngle {
                op: "sin",
                found: Dimension::Length,
            },
        ),
        (
            serde_json::json!({ "Ratio": { "num": 2, "den": 4 } }),
            DimensionError::RatioNotReduced { num: 2, den: 4 },
        ),
    ];
    for (wire, expected) in cases {
        let tampered = with_distance(&text, wire.clone());
        match load(&tampered, Tol::witness()) {
            Err(PersistError::Dimension {
                line,
                column,
                error,
            }) => {
                assert_eq!(error, expected, "the refusal crosses whole: {wire}");
                assert!(
                    line >= 1,
                    "serde_json's position rides along: {line}:{column}"
                );
            }
            other => panic!("expected a Dimension refusal for {wire}, got {other:?}"),
        }
    }
}

/// The recourse belongs to a file this build cannot READ, and an
/// ill-dimensioned expression is not one: regenerating it produces the
/// same refusal, because what is wrong is the expression.
#[test]
fn a_dimension_refusal_does_not_advise_regenerating_the_file() {
    let (_, text) = small();
    let tampered = with_distance(
        &text,
        serde_json::json!({ "Add": [wire_leaf("Length"), wire_leaf("Angle")] }),
    );
    let refusal = load(&tampered, Tol::witness()).expect_err("must refuse");
    let message = refusal.to_string();
    assert!(
        !message.contains("regenerate"),
        "a dimension refusal carries no regenerate recourse: {message}"
    );
    assert!(
        message.contains("cannot apply `add` to length and angle"),
        "the checker's own prose is the human half: {message}"
    );
}

/// **An off-table display-unit symbol is the document layer's fault,
/// not vocabulary this build lacks.** It reaches the load door on a
/// document PARAMETER, through `UnitSym`'s own `Deserialize`, and
/// refuses typed as `Dimension` with no regenerate recourse — advice
/// that would reproduce the refusal.
#[test]
fn an_off_table_display_unit_refuses_typed_without_the_regenerate_recourse() {
    let (doc, _) = small();
    // A document parameter carries a display unit of its own, so its
    // symbol is on the wire beside the expression literals'.
    let doc = apply(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::from_static("bore"),
            def: editor_core::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.01)),
        },
        Tol::witness(),
    )
    .expect("the parameter applies")
    .doc;
    let text = save(&doc, Tol::witness()).expect("save");
    let unknown = DimensionError::UnknownDisplayUnit {
        symbol: "furlong".to_owned(),
    };

    // The parameter's own display unit, refused at the token.
    let on_param = text.replace(r#""display_unit": "m""#, r#""display_unit": "furlong""#);
    assert_ne!(on_param, text, "the parameter's unit must be on the wire");
    match load(&on_param, Tol::witness()) {
        Err(PersistError::Dimension { error, .. }) => assert_eq!(error, unknown),
        other => panic!("a parameter's off-table unit must refuse typed, got {other:?}"),
    }

    // And it does not send the caller to regenerate a file whose
    // symbol would be just as absent from the table the second time.
    let message = load(&on_param, Tol::witness())
        .expect_err("must refuse")
        .to_string();
    assert!(!message.contains("regenerate"), "{message}");
}

/// A `Deserialize` impl driven from somewhere other than the load door
/// records NOTHING, because the refusal frame belongs to a parse and
/// there is no parse open.
///
/// Without that, a bare `from_str` of one wire type would arm the
/// channel for whatever this thread loaded next — the hazard the guard
/// exists to make unreachable rather than to document.
#[test]
fn a_refusal_outside_a_parse_arms_nothing() {
    let bad = r#"{"Add":[{"Quantity":{"value":1.0,"dim":"Length","unit":"m"}},"#.to_owned()
        + r#"{"Quantity":{"value":1.0,"dim":"Angle","unit":"rad"}}]}"#;
    let refused: Result<Formula, _> = serde_json::from_str(&bad);
    assert!(refused.is_err(), "the tree is ill-dimensioned");
    // Now a clean load on the same thread. If that refusal had been
    // recorded anywhere a later parse could read, this would answer a
    // dimension refusal for a document that has nothing wrong with it.
    let (_, text) = small();
    load(&text, Tol::witness()).expect("the clean document still loads");
}

/// A load after one that refused does not inherit the refusal: the
/// channel the structure crosses on belongs to ONE parse
/// (`persist::refusal`), and a slot left dirty would make the next load
/// answer with the last one's fault.
#[test]
fn a_recorded_refusal_does_not_reach_the_next_load() {
    let (_, text) = small();
    let tampered = with_distance(
        &text,
        serde_json::json!({ "Add": [wire_leaf("Length"), wire_leaf("Angle")] }),
    );
    assert!(matches!(
        load(&tampered, Tol::witness()),
        Err(PersistError::Dimension { .. })
    ));
    load(&text, Tol::witness()).expect("the clean document still loads");
    // And an unrelated `Data` failure after one is still `Unreadable`,
    // rather than the earlier refusal wearing a new position.
    let extra = text.replace("\"snapshot\":", "\"extra\": 1, \"snapshot\":");
    assert_ne!(extra, text, "the fixture must carry the snapshot key");
    assert!(matches!(
        load(&extra, Tol::witness()),
        Err(PersistError::Unreadable { .. })
    ));
}

#[test]
fn snapshot_invariant_violations_refuse_typed() {
    let (doc, text) = small();
    let (header, body) = crate::wire::header_and_body(&text);
    let body: serde_json::Value = serde_json::from_str(body).expect("the body is JSON");
    let edited = |edit: &dyn Fn(&mut serde_json::Value)| {
        let mut v = body.clone();
        edit(&mut v);
        format!("{header}\n{v}\n")
    };
    // A live node the mint log does not hold as a node's: the last
    // insert's entry retagged a step's, so the log still counts up.
    let last = *doc.ids().last().expect("the fixture inserts");
    let unlogged = edited(&|v| {
        let log = v["snapshot"]["mint"]["log"]
            .as_array_mut()
            .expect("the file carries its mint log");
        let spelled = serde_json::Value::from(last.0.to_string());
        let held = log
            .iter_mut()
            .filter(|entry| entry["node"] == spelled)
            .count();
        assert_eq!(held, 1, "the log held the node once");
        for entry in log.iter_mut() {
            if entry["node"] == spelled {
                *entry = serde_json::json!({ "step": spelled.clone() });
            }
        }
    });
    match load(&unlogged, Tol::witness()) {
        Err(PersistError::Snapshot(SnapshotError::NodeNotMinted { id })) => {
            assert_eq!(id.id(), last);
        }
        other => panic!("expected NodeNotMinted, got {other:?}"),
    }
}

/// A profile has no raw float to carry a non-finite to the save door:
/// its plane is a NODE and its programs are `Expr`s, so a non-finite
/// is refused a layer earlier, when the frame's slot is authored. (The
/// save door's own sites — a parameter's, a metadata value's — are
/// `persist::check`'s rows: no public door hands it a NaN.)
#[test]
fn a_non_finite_literal_refuses_at_its_own_door() {
    assert!(
        matches!(
            Formula::literal(f64::INFINITY, Dimension::Length),
            Err(editor_core::DimensionError::NonFiniteLiteral)
        ),
        "the frame's origin slot refuses a non-finite at its literal door"
    );
}

#[test]
fn tolerance_conflict_refuses_on_load_and_at_evaluate() {
    let (doc, _) = small();
    let ambient = geom_core::Tol::witness().get().eps;
    // A recorded ε that disagrees with the committed process ε: the
    // LOAD door refuses (one process = one ε, D4).
    let other_eps = ambient * 2.0;
    let retol = apply(
        &doc,
        &DocEdit::SetTolerance { eps: other_eps },
        Tol::witness(),
    )
    .expect("SetTolerance applies as a pure doc edit")
    .doc;
    let text = save(&retol, Tol::witness()).expect("save");
    match load(&text, Tol::witness()) {
        Err(PersistError::ToleranceConflict { process, document }) => {
            assert_eq!(process.to_bits(), ambient.to_bits());
            assert_eq!(document.to_bits(), other_eps.to_bits());
        }
        other => panic!("expected ToleranceConflict, got {other:?}"),
    }
    // The EVALUATE door refuses the same conflict per node, typed.
    let ev = evaluate::<f64>(
        &retol,
        None,
        &CancelToken::new(),
        &EvalOptions::default(),
        Tol::witness(),
    );
    assert_eq!(ev.stands().count(), 2, "the profile and the extrude");
    for (id, result) in ev.stands() {
        assert!(
            matches!(
                fixture::own_failure(&ev, id),
                Some(e) if matches!(e.kind, NodeErrorKind::ToleranceConflict { .. })
            ),
            "every node must refuse typed on an ε conflict, got {result:?}"
        );
    }
    // And SetTolerance itself validates its value.
    assert!(
        apply(&doc, &DocEdit::SetTolerance { eps: -1.0 }, Tol::witness()).is_err(),
        "non-positive ε must refuse"
    );
    assert!(
        apply(
            &doc,
            &DocEdit::SetTolerance { eps: f64::NAN },
            Tol::witness()
        )
        .is_err(),
        "NaN ε must refuse"
    );
}

#[test]
fn metadata_convention_doors_refuse_typed() {
    let (doc, _) = small();
    let name = editor_core::StableName {
        kind: editor_core::EntityKind::Body,
        node: doc.ids()[1],
        path: vec![editor_core::RoleSeg::OutputBody],
    };
    // No "v" field → refused at the edit door (D7 convention).
    let mut m = std::collections::BTreeMap::new();
    m.insert("x".to_owned(), MetaValue::Int(3.into()));
    let no_v = apply(
        &doc,
        &DocEdit::SetAppearanceMeta {
            body: crate::fixture::painted_in(&doc, &name),
            name: name.clone(),
            key: "k".into(),
            value: MetaValue::map(m).expect("a shallow value"),
        },
        Tol::witness(),
    );
    assert!(
        matches!(no_v, Err(editor_core::EditError::MetaUnversioned { .. })),
        "missing v field must refuse, got {no_v:?}"
    );
    // Non-map top level → refused.
    let scalar = apply(
        &doc,
        &DocEdit::SetAppearanceMeta {
            body: crate::fixture::painted_in(&doc, &name),
            name,
            key: "k".into(),
            value: MetaValue::Int(1.into()),
        },
        Tol::witness(),
    );
    assert!(
        matches!(scalar, Err(editor_core::EditError::MetaUnversioned { .. })),
        "non-map value must refuse, got {scalar:?}"
    );
}

#[test]
fn program_structure_doors_refuse_typed_at_load() {
    // A wrong-dimension argument ROLE is decided for every node kind by
    // the shared slot walk, on the parsed document. Craft a valid file,
    // then mutate the JSON body.
    let (doc, circle) = insert(
        ProfileDoc::empty_derived("m4_pr6_refusal", Tol::witness()),
        Node::Profile(editor_core::ProfileProgram {
            loops: vec![
                editor_core::LoopProgram::circle(0.0, 0.0, 0.5)
                    .expect("finite")
                    .into(),
            ],
            ids: Vec::new(),
            on: None,
        }),
    );
    let text = save(&doc, Tol::witness()).expect("save");
    // The header is the id line; split it off.
    let (header, body) = crate::wire::header_and_body(&text);
    let mut v: serde_json::Value = serde_json::from_str(body).expect("body parses");
    // Retype the circle's centre-x literal
    // as an Angle. The Expr door accepts an Angle literal per se; the
    // point the circle reads is defined by two lengths and refuses it.
    // The UNIT moves with the dim: since v20 a literal names its
    // notation, so leaving `"m"` beside an `Angle` dim would be caught
    // one door earlier as a display-unit mismatch, and this row is
    // about the NUMBER's role, not the literal's own coherence.
    crate::wire::retype_slot_var(
        &mut v,
        |v| {
            let loops = &v["snapshot"]["nodes"][circle.0.to_string()]["Profile"]["loops"];
            crate::wire::coordinate(v, &loops[0]["Drawn"]["Circle"]["centre"], 0)
        },
        "Angle",
        "rad",
    );
    let mangled = format!("{header}\n{}\n", serde_json::to_string_pretty(&v).unwrap());
    // A coordinate is a number of the point's definition, so the check of
    // the definition decides it, at the point.
    let Some(Node::Profile(program)) = doc.node(circle) else {
        panic!("the profile")
    };
    let editor_core::LoopEntry::Drawn(editor_core::LoopProgram::Circle { centre: point, .. }) =
        program.loops[0]
    else {
        panic!("a circle")
    };
    match load(&mangled, Tol::witness()) {
        Err(PersistError::Snapshot(editor_core::SnapshotError::Pose2Shape { var, fault })) => {
            assert!(
                matches!(
                    &fault,
                    editor_core::Pose2Fault::Scalar {
                        found: Some(editor_core::VarKind::Angle),
                        ..
                    }
                ),
                "{fault:?}"
            );
            assert_eq!(var.id(), point, "the point the circle reads");
        }
        other => panic!("wrong-dimension role must refuse typed at load, got {other:?}"),
    }
    // The unmangled file loads and the program survives bit-exactly.
    let loaded = load(&text, Tol::witness()).expect("canonical program loads");
    let Some(Node::Profile(prog)) = loaded.node(circle) else {
        panic!("profile lost");
    };
    assert_eq!(prog.loops.len(), 1);
}

/// **A chain that has not closed is held by the load door**, as by the
/// edit door: a saved triangle whose closing step is taken out of the
/// file loads, and evaluation refuses it as unfinished, one past its last
/// step. Red if the load door refuses it.
#[test]
fn an_unclosed_chain_in_a_file_loads_and_is_unfinished_when_evaluated() {
    let (doc, chain) = on_frame(
        ProfileDoc::empty_derived("m4_pr6_refusal", Tol::witness()),
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]],
    );
    let text = save(&doc, Tol::witness()).expect("save");
    let mut n_left = 0;
    let mangled = crate::wire::doctored(&text, |v| {
        let node = &mut v["snapshot"]["nodes"][chain.0.to_string()]["Profile"];
        let steps = node["loops"][0]["Drawn"]["Chain"]
            .as_array_mut()
            .expect("steps");
        steps.pop();
        n_left = steps.len();
        let ids = node["ids"][0].as_array_mut().expect("the steps' ids");
        ids.pop();
    });
    let loaded = load(&mangled, Tol::witness()).expect("the load door holds it");
    assert_unfinished(&loaded, chain, n_left);
}

/// **A step that cannot follow is held by the edit door**, and by the
/// save door after it: `tangent` at the entry inserts, saves, loads and is
/// refused at its step when evaluated. Red if any door refuses it.
#[test]
fn a_step_that_cannot_follow_is_held_by_every_door() {
    use editor_core::{LoopProgram, NodeErrorKind, ProgramStep};
    let (doc, id) = insert(
        ProfileDoc::empty_derived("m4_pr6_refusal", Tol::witness()),
        Node::Profile(editor_core::ProfileProgram {
            loops: vec![LoopProgram::Chain(vec![ProgramStep::Tangent]).into()],
            ids: Vec::new(),
            on: None,
        }),
    );
    let text = save(&doc, Tol::witness()).expect("it saves");
    let loaded = load(&text, Tol::witness()).expect("it loads");
    for (door, doc) in [("insert", &doc), ("load", &loaded)] {
        let ev = crate::corpus::eval::<f64>(doc);
        let kind = crate::fixture::own_failure(&ev, id).map(|e| &e.kind);
        assert!(
            matches!(
                kind,
                Some(NodeErrorKind::ProfileReplay { loop_: 0, error, .. })
                    if error.raised_at() == 0
                        && matches!(
                            error.kind,
                            profile::ReplayErrorKind::Transition {
                                verb: Some(profile::Verb::Tangent),
                                ..
                            }
                        )
            ),
            "{door}: {kind:?}"
        );
        assert!(!ev.unfinished(id), "{door}: a wrong step is said at once");
    }
}

/// `id` is unfinished in `doc`, its steps ending at `ends`.
fn assert_unfinished(doc: &ProfileDoc, id: editor_core::RecipeNodeId, ends: usize) {
    let ev = crate::corpus::eval::<f64>(doc);
    let kind = crate::fixture::own_failure(&ev, id).map(|e| &e.kind);
    assert!(
        matches!(
            kind,
            Some(editor_core::NodeErrorKind::ProfileReplay { error, .. })
                if error.is_unfinished() && error.raised_at() == ends
        ),
        "{kind:?}"
    );
    assert!(ev.unfinished(id));
}
