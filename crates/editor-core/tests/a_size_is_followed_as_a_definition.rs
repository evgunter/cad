//! **Whatever follows a definition follows a thread's size** (VR8, DESIGN
//! `[variables.threads]`): the proofs, the measured values, the members of
//! a family, a part cut out and a part pinned. A row's length is known by
//! its row, and a written one by what it reads.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::{
    AssertionRelation, AssertionVerdict, CapEnd, Claim, Coord, Dimension, DocEdit, DocumentId,
    EditError, EvalError, Evaluation, Formula, FreeValue, FreeVar, LoopProgram, MeasurePrimitive,
    Node, NodeErrorKind, ProfileDoc, ProfileProgram, RecipeNodeId, Said, Say, SlotId, Speaker,
    Stop, TargetAxis, ThreadLength, ThreadName, ThreadSize, ThreadTable, ValuePayload, VarDecl,
    VarId, VarName, coincide, inline, split,
};
use geom_core::Tol;

use crate::a_threads_size_is_a_row_of_its_table::{
    declare, define, height, length, mm, name, near, post, refused, row, written,
};
use crate::blocks::{failure, run};
use crate::fixture::{self, resolver, run_with_prior, scl, step};

fn coarse(seed: &str) -> (ProfileDoc, VarId) {
    declare(
        ProfileDoc::empty_derived(seed, Tol::witness()),
        "threads",
        VarDecl::Threads(ThreadTable::iso_metric_coarse()),
    )
}

fn set(doc: ProfileDoc, node: RecipeNodeId, value: Formula) -> ProfileDoc {
    step(doc, height_edit(node, value)).0
}

fn height_edit(node: RecipeNodeId, value: Formula) -> DocEdit<ProfileProgram> {
    DocEdit::SetParam {
        node,
        slot: SlotId::Distance,
        value: value.into(),
        fresh: Vec::new(),
    }
}

fn named(name: &'static str) -> Formula {
    Formula::named(VarName::from_static(name), Dimension::Length)
}

fn said(doc: &ProfileDoc, refusal: &impl Say) -> String {
    Said(refusal, Speaker::of(doc)).sentence().to_string()
}

/// What a size's own definition refused, under whatever reads it.
fn cause(ev: &Evaluation<f64>, node: RecipeNodeId) -> EvalError {
    let Some(NodeErrorKind::Expr { source, .. }) = failure(ev, node) else {
        panic!("the node is refused by an expression");
    };
    let mut fault = source.clone();
    while let EvalError::DefinitionRefused { source, .. } = fault {
        fault = *source;
    }
    fault
}

/// **Two blocks on one floor are flush by proof where their heights are one
/// length, and not where they are one number.** M6 and M7 have a pitch of 1
/// mm each, which two rows say apart, as two lengths typed `1 mm` do; two
/// sizes that both name M6 of one table read one length, as two variables
/// defined by one do.
#[test]
fn two_sizes_are_flush_by_proof_where_they_name_one_row() {
    let scene = crate::corpus::blocks_on_one_floor::document();
    let union = scene.result.expect("the union");
    let blocks: Vec<_> = scene
        .doc
        .ids()
        .into_iter()
        .filter(|&id| matches!(scene.doc.node(id), Some(Node::Extrude { .. })))
        .collect();
    let proven = |defs: [VarDecl; 2], doc: ProfileDoc, heights: [Formula; 2]| {
        let [one, two] = defs;
        let (doc, _) = declare(doc, "one", one);
        let (doc, _) = declare(doc, "two", two);
        let [low, high] = heights;
        let doc = set(set(doc, blocks[1], low), blocks[2], high);
        let ev = run(&doc);
        let rows = ev.value(union).expect("the union").coincidences.to_vec();
        let asked = [(union, &rows[..])];
        let proofs = coincide::prove(&doc, &asked, None, Tol::witness(), &Stop::default())
            .expect("the door answers")
            .remove(0);
        let structural = |proof: &&coincide::Proof| matches!(proof, coincide::Proof::Structural(_));
        let size = |name| doc.var_named(name).expect("a size");
        let sizes = [size("one"), size("two")];
        let one_row = |proof: &coincide::Proof| {
            matches!(proof, coincide::Proof::Unproven {
                recourse: coincide::Recourse::OneRow { sizes: said },
                ..
            } if said.iter().all(|size| sizes.contains(size)))
        };
        (
            proofs.iter().filter(structural).count(),
            proofs.len(),
            proofs.iter().any(one_row),
        )
    };
    let plain = || scene.doc.clone();
    let (base, wide) = declare(
        plain(),
        "wide",
        VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0e-3)),
    );
    let _ = wide;
    let typed = || VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0e-3));
    let apart = proven([typed(), typed()], plain(), [named("one"), named("two")]);
    let of_one = || VarDecl::Defined(named("wide"));
    let one = proven(
        [of_one(), of_one()],
        base.clone(),
        [named("one"), named("two")],
    );
    assert!(
        apart.0 < one.0,
        "the scene tells them apart: {apart:?} {one:?}"
    );
    // Two rows are told to be one; two variables, to be one variable.
    assert!(!apart.2 && !one.2);
    let two_rows = (apart.0, apart.1, true);

    let pitches = || {
        [
            length("one", ThreadLength::Pitch),
            length("two", ThreadLength::Pitch),
        ]
    };
    let sizes = |a: ThreadSize<Formula>, b: ThreadSize<Formula>, other: bool| {
        let threads = VarDecl::Threads(ThreadTable::iso_metric_coarse());
        let (doc, table) = declare(base.clone(), "threads", threads.clone());
        let (doc, second) = declare(doc, "others", threads);
        let of = if other { second } else { table };
        let defs = [VarDecl::size(table, a), VarDecl::size(of, b)];
        proven(defs, doc, pitches())
    };
    let reads_wide = || ThreadSize::Written {
        diameter: mm(6.0),
        pitch: named("wide"),
    };
    for (what, got, want) in [
        ("M6 and M7", sizes(row("M6"), row("M7"), false), two_rows),
        ("M6 twice", sizes(row("M6"), row("M6"), false), one),
        (
            "M6 of two tables",
            sizes(row("M6"), row("M6"), true),
            two_rows,
        ),
        (
            "one variable",
            sizes(reads_wide(), reads_wide(), false),
            one,
        ),
    ] {
        assert_eq!(got, want, "{what}");
    }
}

/// **Two sizes' pitches are one length where they name one row or read one
/// variable**, and not where they are one number.
#[test]
fn two_pitches_are_one_length_where_they_name_one_row() {
    let (doc, table) = coarse("two_pitches");
    let (doc, others) = declare(
        doc,
        "others",
        VarDecl::Threads(ThreadTable::iso_metric_coarse()),
    );
    let free = VarDecl::Free(FreeVar::continuous(Dimension::Length, 1.0e-3));
    let (doc, _) = declare(doc, "wide", free);
    let reads_wide = || ThreadSize::Written {
        diameter: mm(6.0),
        pitch: named("wide"),
    };
    for (what, one, two, of, alike) in [
        ("M6 and M7", row("M6"), row("M7"), table, false),
        ("M6 twice", row("M6"), row("M6"), table, true),
        ("M6 of two tables", row("M6"), row("M6"), others, false),
        (
            "M6 and its numbers",
            row("M6"),
            written(6.0, 1.0),
            table,
            false,
        ),
        (
            "one number written twice",
            written(6.0, 1.0),
            written(6.0, 1.0),
            table,
            false,
        ),
        ("one variable", reads_wide(), reads_wide(), table, true),
    ] {
        let (doc, _) = declare(doc.clone(), "one", VarDecl::size(table, one));
        let (doc, _) = declare(doc, "two", VarDecl::size(of, two));
        let pitch = |name| VarDecl::Defined(length(name, ThreadLength::Pitch));
        let (doc, a) = declare(doc, "a", pitch("one"));
        let (doc, b) = declare(doc, "b", pitch("two"));
        assert_eq!(doc.lower_alike(a, b), alike, "{what}");
    }
}

/// **The two lengths of one row are two lengths**, in a proof and in a
/// key: a row as wide as its pitch is a row all the same.
#[test]
fn a_rows_diameter_is_not_its_pitch() {
    let (doc, table) = coarse("a_rows_diameter");
    let (doc, size) = declare(doc, "screw", VarDecl::size(table, row("M6")));
    let (doc, other) = declare(doc, "other", VarDecl::size(table, row("M6")));
    let of = |name, which| VarDecl::Defined(length(name, which));
    let (doc, across) = declare(doc, "across", of("screw", ThreadLength::Diameter));
    let (doc, along) = declare(doc, "along", of("screw", ThreadLength::Pitch));
    let (doc, same) = declare(doc, "same", of("other", ThreadLength::Pitch));
    assert!(!doc.lower_alike(across, along));
    assert!(doc.lower_alike(along, same));
    // No number of a table is a constant of the document.
    assert!(!doc.lowers_to_constant(along));
    // Both read their table, so its loss reaches whoever reads them.
    for size in [size, other] {
        assert_eq!(doc.definition_reads(size), [table]);
    }
}

/// **A written size is keyed by what it reads**: made to read another
/// variable of the same value, it rebuilds the circle drawn by it, whose
/// wall would be proven the same as another's by the length it reads.
#[test]
fn a_written_size_that_reads_another_variable_rebuilds_its_reader() {
    let (mut doc, table) = coarse("a_written_size_is_keyed");
    for name in ["near", "far"] {
        let free = VarDecl::Free(FreeVar::continuous(Dimension::Length, 5.0e-3));
        doc = declare(doc, name, free).0;
    }
    let reads = |name| {
        let (diameter, pitch) = (named(name), mm(1.0));
        VarDecl::size(table, ThreadSize::Written { diameter, pitch })
    };
    let (doc, size) = declare(doc, "screw", reads("near"));
    let drawn = ProfileProgram {
        loops: vec![
            LoopProgram::Circle {
                centre: [mm(0.0), mm(0.0)],
                radius: length("screw", ThreadLength::Diameter),
            }
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    };
    let (doc, _) = fixture::insert(doc, Node::Profile(drawn));
    let before = run(&doc);
    let after = run_with_prior(&define(doc, size, reads("far")), &before);
    assert_eq!(after.recomputed, 1);
}

/// A block 3 mm high, one 2 mm high, and the height measured off the
/// first, which the document names `high`.
fn measured() -> (ProfileDoc, VarId, [RecipeNodeId; 2]) {
    let (doc, table) = coarse("a_measured_size");
    let (doc, a) = post(doc, mm(3.0));
    let (doc, b) = post(doc, mm(2.0));
    let caps = [CapEnd::Start, CapEnd::End].map(|end| fixture::cap_ref(&doc, a, end));
    let between = MeasurePrimitive::Distance { a: 0, b: 1 };
    let (doc, measure) = fixture::measure_node(&doc, between, caps.to_vec());
    let high = fixture::output(&doc, measure);
    let (doc, _) = step(
        doc,
        DocEdit::RenameVar {
            var: high.into(),
            name: Some(VarName::from_static("high")),
        },
    );
    let own = ThreadSize::Written {
        diameter: named("high"),
        pitch: mm(1.0),
    };
    let (doc, size) = declare(doc, "screw", VarDecl::size(table, own));
    (doc, size, [a, b])
}

/// **A size that reads a measured length is measured**: a construction is
/// refused it, the one measured with the other, and an assertion reads it.
#[test]
fn a_measured_size_is_an_assertions_alone() {
    let (doc, size, [a, b]) = measured();
    let high = doc.var_named("high").expect("the measured height");
    assert!(doc.observed().contains(&size));
    assert_eq!(doc.observed_outputs(size), [high]);
    let across = || length("screw", ThreadLength::Diameter);
    for block in [a, b] {
        assert!(matches!(
            refused(&doc, height_edit(block, across())),
            EditError::ConstructionReadsObserved { .. }
        ));
    }
    let claim = |least| {
        Node::Assertion(Claim::Value {
            value: across(),
            bound: mm(least),
            relation: AssertionRelation::AtLeast,
        })
    };
    let (doc, holds) = fixture::insert(doc, claim(2.5));
    let (doc, fails) = fixture::insert(doc, claim(3.5));
    let ev = run(&doc);
    let verdict = |node| match &ev.usable(node).expect("the claim is read").payload {
        ValuePayload::Assertion(verdict) => matches!(verdict, AssertionVerdict::Holds { .. }),
        other => panic!("no verdict: {other:?}"),
    };
    assert!(verdict(holds) && !verdict(fails));
}

/// **A size that reads an index is a size for each member**, and so is a
/// size that reads that one.
#[test]
fn a_family_has_a_size_for_each_member() {
    let (doc, table) = coarse("a_size_for_each_member");
    let (doc, index) = fixture::index(doc, "i", 3);
    let across = |diameter| ThreadSize::Written {
        diameter,
        pitch: mm(1.0),
    };
    let wider = Formula::add(
        mm(10.0),
        Formula::mul(fixture::scalar_of(index), mm(20.0)).expect("a length"),
    )
    .expect("a length");
    let (doc, _) = declare(doc, "screw", VarDecl::size(table, across(wider)));
    let twice = Formula::mul(scl(2.0), length("screw", ThreadLength::Diameter));
    let twice = VarDecl::size(table, across(twice.expect("a length")));
    let (doc, other) = declare(doc, "other", twice);
    assert_eq!(doc.var_reach(other), doc.var_reach(index));
    let (doc, block) = post(doc, length("other", ThreadLength::Diameter));
    let mut doc = fixture::yielded(doc, block);
    for (i, want) in [(0, 20.0), (1, 60.0), (2, 100.0)] {
        let (next, member) = fixture::member(doc, block, i);
        doc = next;
        let high = height(&run(&doc), member);
        assert!(near(high, want), "{i}: {high}");
    }
}

/// **A count reads no size**: a size's lengths are lengths, and no formula
/// makes a count of one.
#[test]
fn no_count_is_made_of_a_size() {
    let pitch = length("screw", ThreadLength::Pitch);
    assert!(Formula::count_to_scalar(pitch.clone()).is_err());
    let (doc, table) = coarse("no_count_of_a_size");
    let (doc, _) = declare(doc, "screw", VarDecl::size(table, row("M6")));
    let (doc, index) = fixture::index(doc, "i", 3);
    let (doc, block) = post(doc, mm(0.5));
    let along = Formula::mul(fixture::scalar_of(index), mm(5.0)).expect("a length");
    let along = (Coord::slide(TargetAxis::X), along);
    let (doc, _) = fixture::family_of(doc, block, vec![along]);
    assert!(
        doc.apply(&fixture::recount_edit(&doc, index, pitch), Tol::witness())
            .is_err()
    );
}

/// **A length written of zero or less is refused in the run, by the
/// size**, wherever it came from.
#[test]
fn a_size_of_no_width_is_refused_by_name() {
    let (doc, table) = coarse("a_size_of_no_width");
    let (doc, size) = declare(doc, "screw", VarDecl::size(table, row("M6")));
    let (doc, block) = post(doc, mm(2.0));
    for (across, along, which) in [
        (6.0, 0.0, ThreadLength::Pitch),
        (6.0, -1.0, ThreadLength::Pitch),
        (0.0, 1.0, ThreadLength::Diameter),
        (-6.0, 1.0, ThreadLength::Diameter),
    ] {
        // Whichever of its lengths is read: the size is not one.
        for read in ThreadLength::ALL {
            let doc = define(
                doc.clone(),
                size,
                VarDecl::size(table, written(across, along)),
            );
            let doc = set(doc, block, length("screw", read));
            let refusal = cause(&run(&doc), block);
            assert_eq!(refusal, EvalError::ThreadLengthNotPositive { size, which });
            let words = said(&doc, &refusal);
            assert!(
                words.contains(&format!("the {which} of the thread's size screw")),
                "{words}"
            );
        }
    }
}

/// **The value doors say what a table and a size are, and the way through
/// that they name works.**
#[test]
fn the_value_doors_name_a_way_through() {
    let (doc, table) = coarse("the_value_doors");
    let (doc, size) = declare(doc, "screw", VarDecl::size(table, row("M6")));
    for (var, is, recourse) in [
        (
            table,
            "a table of threads",
            "redefine threads as another table",
        ),
        (size, "a thread's size", "redefine screw as another thread"),
    ] {
        let edit = DocEdit::SetVarValue {
            var: var.into(),
            value: FreeValue::Continuous(1.0),
        };
        let words = said(&doc, &refused(&doc, edit));
        assert!(words.contains(is) && words.contains(recourse), "{words}");
    }
    let doc = define(doc, size, VarDecl::size(table, row("M8")));
    define(
        doc,
        table,
        VarDecl::Threads(ThreadTable::iso_metric_coarse()),
    );
}

/// **A part cut out takes its sizes and their table with it, and a part
/// put back brings them**, each a variable of the document that it is in.
#[test]
fn a_part_carries_its_sizes_and_their_table() {
    let (doc, table) = coarse("a_part_carries_its_sizes");
    let (doc, _) = declare(doc, "screw", VarDecl::size(table, row("M6")));
    let (doc, a) = post(doc, length("screw", ThreadLength::Diameter));
    let (doc, b) = post(doc, mm(2.0));
    let (doc, placed) = fixture::place(doc, a);
    let (doc, _) = fixture::place(doc, b);
    let profile = doc.upstream(a);
    let cut = profile.into_iter().chain([a, placed]).collect();
    let id = DocumentId::derive("a-threads-part");
    let parts = split(&doc, &cut, id, Tol::witness(), None, &Stop::default()).expect("cuts");
    let holds = |doc: &ProfileDoc| {
        let size = doc.var_named("screw").expect("the size");
        let table = doc.var_named("threads").expect("the table");
        let def = doc.var(size).and_then(|held| held.def().size());
        let def = def.expect("a size");
        assert_eq!(
            def.table(),
            table,
            "the size is one of its document's table"
        );
        assert_eq!(def.size(), &ThreadSize::Row(name("M6")));
    };
    holds(&parts.part);
    let built = |doc: &ProfileDoc| {
        let ev = run(doc);
        doc.ids()
            .into_iter()
            .all(|node| failure(&ev, node).is_none())
    };
    assert!(built(&parts.part));
    let mut store = resolver::PartStore::new();
    store.insert(parts.part.clone(), Tol::witness());
    let store: std::sync::Arc<dyn editor_core::PartResolver> = std::sync::Arc::new(store);
    let back = inline(&parts.remainder, parts.instance, &store, Tol::witness()).expect("inlines");
    let sizes = back.doc.var_ids().into_iter().filter(|&var| {
        let def = back.doc.var(var).and_then(|held| held.def().size());
        def.is_some_and(|def| {
            let table = back.doc.var(def.table());
            assert!(table.is_some_and(|held| held.def().threads().is_some()));
            true
        })
    });
    assert_eq!(sizes.count(), 1, "the part's");
    assert!(built(&back.doc));
}

/// **A document that holds a part reads the part's own sizes**: the part's
/// M6 is its own table's, whatever the host's sizes are.
#[test]
fn a_pinned_part_reads_its_own_table() {
    let (part, table) = coarse("a_pinned_part");
    let (part, _) = declare(part, "screw", VarDecl::size(table, row("M6")));
    let (part, block) = post(part, length("screw", ThreadLength::Diameter));
    let mut store = resolver::PartStore::new();
    let (pinned, _) = store.insert_part((part, block), Tol::witness());
    let (host, table) = coarse("a_host_of_a_pinned_part");
    let (host, _) = declare(host, "screw", VarDecl::size(table, row("M10")));
    let (host, own) = post(host, length("screw", ThreadLength::Diameter));
    let (host, instance) = fixture::insert(host, fixture::mated_instance(pinned));
    let ev = fixture::run(&host, &resolver::with_resolver(store));
    assert!(near(height(&ev, own), 10.0));
    assert!(near(height(&ev, instance), 6.0));
}

/// **A name asks for a thread of its own pattern.** The nearest offered
/// are the table's of the same letters, a name of another standard is
/// offered none, and one that asks for another pitch is told so.
#[test]
fn a_name_is_offered_threads_of_its_own_pattern() {
    let table = ThreadTable::iso_metric_coarse();
    let long = format!("M{}", "9".repeat(400));
    for (asked, want) in [
        ("M6.5", &["M6", "M7", "M5"][..]),
        ("m6", &["M6", "M5", "M7"]),
        ("M 6", &["M6", "M5", "M7"]),
        ("M30", &["M24", "M22", "M20"]),
        ("M6x1", &["M6", "M5", "M7"]),
        ("1/4-20", &[]),
        ("G1/4", &[]),
        ("#10-24", &[]),
        ("Tr8x1.5", &[]),
        ("six", &[]),
        (&long, &[]),
    ] {
        let near = table.near(&name(asked));
        assert!(
            near.iter().map(ThreadName::as_str).eq(want.iter().copied()),
            "{asked}: {near:?}"
        );
    }
    for (asked, want) in [
        ("M6x0.75", Some("M6")),
        ("M6 x 0.75", Some("M6")),
        ("m10×1", Some("M10")),
        ("M6x1", None),
        ("M6.5x1", None),
        ("M6", None),
        ("G1/4x1", None),
    ] {
        let held = table.of_another_pitch(&name(asked));
        assert_eq!(held.map(ThreadName::as_str), want, "{asked}");
    }

    let (doc, table) = coarse("a_name_of_another_pitch");
    let (doc, size) = declare(doc, "screw", VarDecl::size(table, row("M6x0.75")));
    let (doc, block) = post(doc, length("screw", ThreadLength::Pitch));
    let refusal = cause(&run(&doc), block);
    let words = said(&doc, &refusal);
    for part in [
        "the table threads has no thread M6x0.75, and its M6 has another pitch",
        "write out a diameter and a pitch",
    ] {
        assert!(words.contains(part), "{words}");
    }
    // The way through that it names.
    let doc = define(doc, size, VarDecl::size(table, written(6.0, 0.75)));
    assert!(near(height(&run(&doc), block), 0.75));
}
