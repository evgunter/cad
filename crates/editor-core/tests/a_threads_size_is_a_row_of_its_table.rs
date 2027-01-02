//! **A thread's size refers to a table** (DESIGN `[variables.threads]`):
//! the table's numbers stand there once, a formula reads a size's
//! lengths, and M6 becomes M8 by one edit of the size. The rows hold that
//! a file keeps the reference and no copy, that an edit rebuilds what
//! reads the lengths it changed and nothing else, and what each refusal
//! says.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::{
    Dimension, DimensionError, DocEdit, EditError, EvalError, Evaluation, Formula, FreeVar,
    FreshEntry, Node, NodeErrorKind, ParseError, PersistError, ProfileDoc, RecipeNodeId, SlotId,
    SnapshotError, Speaker, ThreadLength, ThreadName, ThreadRow, ThreadSize, ThreadTable,
    ThreadTableFault, VarDecl, VarId, VarKind, VarName, load, parse_formula, save,
};
use geom_core::Tol;
use quantity::{MM, WrittenLength};

use crate::blocks::{failure, run};
use crate::fixture::{self, insert, run_with_prior, scl, step};

const MM_M: f64 = 1.0e-3;

pub(crate) fn name(text: &str) -> ThreadName {
    ThreadName::new(text).expect("a thread's name")
}

pub(crate) fn row(text: &str) -> ThreadSize<Formula> {
    ThreadSize::Row(name(text))
}

pub(crate) fn mm(value: f64) -> Formula {
    Formula::length_in(value, MM).expect("a length")
}

pub(crate) fn written(diameter: f64, pitch: f64) -> ThreadSize<Formula> {
    ThreadSize::Written {
        diameter: mm(diameter),
        pitch: mm(pitch),
    }
}

/// `of` named by the size `size`, as a formula writes it.
pub(crate) fn length(size: &'static str, of: ThreadLength) -> Formula {
    Formula::named_size_length(VarName::from_static(size), of)
}

/// A block of 4 mm by 4 mm whose height is `height`.
pub(crate) fn post(doc: ProfileDoc, height: Formula) -> (ProfileDoc, RecipeNodeId) {
    let side = 4.0 * MM_M;
    let corners = vec![(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)];
    let (doc, section) = insert(doc, Node::Profile(fixture::desc(vec![corners])));
    insert(
        doc,
        Node::Extrude {
            profile: section.into(),
            distance: height,
            slide: editor_core::straight(),
        },
    )
}

pub(crate) fn declare(doc: ProfileDoc, name: &'static str, def: VarDecl) -> (ProfileDoc, VarId) {
    let name = VarName::from_static(name);
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def,
        },
    );
    let var = doc.var_named(name.as_str()).expect("the variable");
    (doc, var)
}

/// How high the block `post` stands, millimetres.
pub(crate) fn height(ev: &Evaluation<f64>, post: RecipeNodeId) -> f64 {
    let body = crate::corpus::finished_of(ev, post);
    let volume = topo::test_support::pinned_volume("the block", &body, Tol::witness()).volume;
    volume / (16.0 * MM_M * MM_M) / MM_M
}

pub(crate) fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

/// A document of the coarse table, the size `screw` at M6, the size
/// `other` at M10, and three blocks: one as high as `screw`'s pitch, one
/// as high as `other`'s diameter, one 2 mm high.
struct Three {
    doc: ProfileDoc,
    table: VarId,
    screw: VarId,
    posts: [RecipeNodeId; 3],
}

fn three() -> Three {
    let doc = ProfileDoc::empty_derived("a_threads_size", Tol::witness());
    let (doc, table) = declare(
        doc,
        "threads",
        VarDecl::Threads(ThreadTable::iso_metric_coarse()),
    );
    let (doc, screw) = declare(doc, "screw", VarDecl::size(table, row("M6")));
    let (doc, _) = declare(doc, "other", VarDecl::size(table, row("M10")));
    let (doc, a) = post(doc, length("screw", ThreadLength::Pitch));
    let (doc, b) = post(doc, length("other", ThreadLength::Diameter));
    let (doc, c) = post(doc, mm(2.0));
    Three {
        doc,
        table,
        screw,
        posts: [a, b, c],
    }
}

pub(crate) fn define(doc: ProfileDoc, var: VarId, def: VarDecl) -> ProfileDoc {
    step(
        doc,
        DocEdit::DefineVar {
            var: var.into(),
            def,
            fresh: Vec::new(),
        },
    )
    .0
}

pub(crate) fn refused(doc: &ProfileDoc, edit: DocEdit<editor_core::ProfileProgram>) -> EditError {
    doc.apply(&edit, Tol::witness())
        .map(|_| ())
        .expect_err("the edit is refused")
}

/// The coarse table with M10's row at `diameter` and `pitch`, and every
/// other row as it was.
fn with_m10(diameter: f64, pitch: f64) -> ThreadTable {
    let coarse = ThreadTable::iso_metric_coarse();
    let rows = coarse
        .rows()
        .iter()
        .map(|row| match row.name.as_str() {
            "M10" => ThreadRow {
                name: row.name.clone(),
                diameter: WrittenLength::in_unit(diameter, MM),
                pitch: WrittenLength::in_unit(pitch, MM),
            },
            _ => row.clone(),
        })
        .collect();
    ThreadTable::new(coarse.source(), rows).expect("a table")
}

/// The coarse table without the row `gone`.
fn without(gone: &str) -> ThreadTable {
    let coarse = ThreadTable::iso_metric_coarse();
    let rows = coarse.rows().iter().filter(|row| row.name.as_str() != gone);
    ThreadTable::new(coarse.source(), rows.cloned().collect()).expect("a table")
}

/// M6 becomes M8 by one edit, and only what reads the size is built
/// again.
#[test]
fn a_size_is_changed_by_one_edit() {
    let Three {
        doc,
        table,
        screw,
        posts,
    } = three();
    let before = run(&doc);
    assert!(near(height(&before, posts[0]), 1.0));
    assert!(near(height(&before, posts[1]), 10.0));
    let doc = define(doc, screw, VarDecl::size(table, row("M8")));
    let after = run_with_prior(&doc, &before);
    assert!(near(height(&after, posts[0]), 1.25));
    assert_eq!(after.recomputed, 1, "the one block that reads the size");
    // Written out, a size is what no row of the table is.
    let doc = define(doc, screw, VarDecl::size(table, written(6.0, 0.75)));
    let fine = run_with_prior(&doc, &after);
    assert!(near(height(&fine, posts[0]), 0.75));
    assert_eq!(fine.recomputed, 1);
}

/// An edit of one row rebuilds what reads that row; a row nothing reads,
/// and a length nothing reads, rebuild nothing.
#[test]
fn an_edit_of_a_row_rebuilds_its_readers_alone() {
    let Three {
        doc, table, posts, ..
    } = three();
    let before = run(&doc);
    let taller = define(doc.clone(), table, VarDecl::Threads(with_m10(11.0, 1.5)));
    let after = run_with_prior(&taller, &before);
    assert!(near(height(&after, posts[1]), 11.0));
    assert_eq!(after.recomputed, 1, "the one block that reads M10");
    // The block reads M10's diameter, and not its pitch.
    for table_ in [with_m10(10.0, 1.25), without("M12")] {
        let other = define(doc.clone(), table, VarDecl::Threads(table_));
        assert_eq!(run_with_prior(&other, &before).recomputed, 0);
    }
}

/// A rename of the size, or of the table, changes nothing built.
#[test]
fn a_rename_rebuilds_nothing() {
    let Three {
        doc,
        table,
        screw,
        posts,
    } = three();
    let before = run(&doc);
    let rename = |doc: ProfileDoc, var: VarId, to: &'static str| {
        let name = Some(VarName::from_static(to));
        step(
            doc,
            DocEdit::RenameVar {
                var: var.into(),
                name,
            },
        )
        .0
    };
    let doc = rename(rename(doc, screw, "bolt"), table, "metric");
    let after = run_with_prior(&doc, &before);
    assert_eq!(after.recomputed, 0);
    let height = doc
        .slot_expansion(posts[0], SlotId::Distance)
        .expect("the height's formula");
    assert_eq!(doc.unparse(&height), "bolt.pitch");
}

/// A file holds the table's rows once and the size as its name, and gives
/// back the document.
#[test]
fn a_file_holds_the_reference() {
    let Three {
        doc, table, screw, ..
    } = three();
    let doc = define(doc, screw, VarDecl::size(table, written(6.0, 0.75)));
    let text = save(&doc, Tol::witness()).expect("saves");
    let back = load(&text, Tol::witness()).expect("loads");
    assert!(back.bit_eq(&doc));
    assert_eq!(save(&back, Tol::witness()).expect("saves"), text);
    // M10's name is written twice: its row, and the size that names it.
    assert_eq!(text.matches("\"M10\"").count(), 2, "{text}");
}

/// A name that the table does not have is refused in the run, by name,
/// with the threads nearest to it: written so, or left so by an edit of
/// the table. What reads another size is built.
#[test]
fn a_name_the_table_lacks_is_refused_by_name() {
    let Three {
        doc,
        table,
        screw,
        posts,
    } = three();
    let before = run(&doc);
    let gone = define(doc.clone(), table, VarDecl::Threads(without("M6")));
    let never = define(doc.clone(), screw, VarDecl::size(table, row("M6.5")));
    for (doc, asked, near) in [
        (&gone, "M6", ["M5", "M7", "M4.5"]),
        (&never, "M6.5", ["M6", "M7", "M5"]),
    ] {
        let after = run_with_prior(doc, &before);
        let Some(NodeErrorKind::Expr { source, .. }) = failure(&after, posts[0]) else {
            panic!("the block of `screw` is refused by an expression");
        };
        let mut fault = source;
        while let EvalError::DefinitionRefused { source, .. } = fault {
            fault = source;
        }
        let EvalError::NoThread(missing) = fault else {
            panic!("not the refusal of a name: {fault:?}");
        };
        let editor_core::NoThread {
            table: held,
            name: named,
            near: listed,
            of_another_pitch: None,
        } = &**missing
        else {
            panic!("{asked} asks for no pitch: {missing:?}");
        };
        assert_eq!((*held, named.as_str()), (table, asked));
        assert!(listed.iter().map(ThreadName::as_str).eq(near), "{listed:?}");
        let said = editor_core::Said(fault, Speaker::of(doc))
            .sentence()
            .to_string();
        assert!(
            said.contains(&format!("the table threads has no thread {asked}"))
                && said.contains("add this one to it, or write out a diameter and a pitch"),
            "{said}"
        );
        assert!(near_ten(&after, posts[1]));
    }
    // The row put back, the block is what it was.
    let healed = define(
        gone,
        table,
        VarDecl::Threads(ThreadTable::iso_metric_coarse()),
    );
    assert!(near(height(&run(&healed), posts[0]), 1.0));
}

fn near_ten(ev: &Evaluation<f64>, post: RecipeNodeId) -> bool {
    near(height(ev, post), 10.0)
}

/// A formula reads a size's lengths through any arithmetic, and a written
/// size's lengths read variables as any formula does.
#[test]
fn a_formula_reads_a_sizes_lengths() {
    let doc = ProfileDoc::empty_derived("a_threads_size", Tol::witness());
    let (doc, table) = declare(
        doc,
        "threads",
        VarDecl::Threads(ThreadTable::iso_metric_coarse()),
    );
    let (doc, wide) = declare(
        doc,
        "wide",
        VarDecl::Free(FreeVar::continuous(Dimension::Length, 6.0 * MM_M)),
    );
    let own = ThreadSize::Written {
        diameter: Formula::named(VarName::from_static("wide"), Dimension::Length),
        pitch: Formula::mul(
            scl(0.125),
            Formula::named(VarName::from_static("wide"), Dimension::Length),
        )
        .expect("a length"),
    };
    let (doc, screw) = declare(doc, "screw", VarDecl::size(table, own));
    let text = "screw.diameter - 2 * screw.pitch";
    let depth = parse_formula(text, &std::collections::BTreeMap::new()).expect("parses");
    let (doc, block) = post(doc, depth);
    let before = run(&doc);
    assert!(near(height(&before, block), 4.5));
    let doc = define(
        doc,
        wide,
        VarDecl::Free(FreeVar::continuous(Dimension::Length, 8.0 * MM_M)),
    );
    let after = run_with_prior(&doc, &before);
    assert!(near(height(&after, block), 6.0));
    let doc = define(doc, screw, VarDecl::size(table, row("M8")));
    assert!(near(height(&run_with_prior(&doc, &after), block), 5.5));
}

/// The edit door asks what a size and a read of one are.
#[test]
fn the_door_refuses_what_is_no_size() {
    let Three {
        doc, table, screw, ..
    } = three();
    let declare_size = |table: VarId, size| DocEdit::DeclareVar {
        name: VarName::from_static("third"),
        def: VarDecl::size(table, size),
    };
    // A size of what is no table.
    assert!(matches!(
        refused(&doc, declare_size(screw, row("M6"))),
        EditError::DefinitionVarKind {
            declared: VarKind::ThreadSize,
            referenced: VarKind::ThreadTable,
            ..
        }
    ));
    // A pitch that is no length.
    let turns = ThreadSize::Written {
        diameter: mm(6.0),
        pitch: scl(1.0),
    };
    assert!(matches!(
        refused(&doc, declare_size(table, turns)),
        EditError::Dimension(DimensionError::ThreadLengthOther {
            which: ThreadLength::Pitch,
            found: Dimension::Scalar,
        })
    ));
    let wide = ThreadSize::Written {
        diameter: scl(6.0),
        pitch: mm(1.0),
    };
    assert!(matches!(
        refused(&doc, declare_size(table, wide)),
        EditError::Dimension(DimensionError::ThreadLengthOther {
            which: ThreadLength::Diameter,
            found: Dimension::Scalar,
        })
    ));
    // A pitch that reads its own size.
    let looped = ThreadSize::Written {
        diameter: mm(6.0),
        pitch: length("screw", ThreadLength::Diameter),
    };
    assert!(matches!(
        refused(
            &doc,
            DocEdit::DefineVar {
                var: screw.into(),
                def: VarDecl::size(table, looped),
                fresh: Vec::new(),
            }
        ),
        EditError::DefinitionCycle { .. }
    ));
    // A length of a variable that is no size.
    let of_table = DocEdit::DeclareVar {
        name: VarName::from_static("third"),
        def: VarDecl::Defined(length("threads", ThreadLength::Pitch)),
    };
    assert!(matches!(
        refused(&doc, of_table),
        EditError::DefinitionVarKind {
            declared: VarKind::ThreadTable,
            referenced: VarKind::ThreadSize,
            ..
        }
    ));
    // Neither stands without a name.
    for var in [table, screw] {
        let unnamed = DocEdit::RenameVar {
            var: var.into(),
            name: None,
        };
        assert!(matches!(
            refused(&doc, unnamed),
            EditError::ThreadsUnnamed { .. }
        ));
    }
    let third = VarDecl::Defined(length("screw", ThreadLength::Pitch));
    let (doc, third) = declare(doc, "third", third);
    let unnamed = DocEdit::DefineVar {
        var: third.into(),
        def: VarDecl::Defined(mm(1.0)),
        fresh: vec![FreshEntry {
            name: None,
            decl: VarDecl::size(table, row("M6")),
        }],
    };
    assert!(matches!(
        refused(&doc, unnamed),
        EditError::ThreadsUnnamed { .. }
    ));
}

/// **A count that a written size reads is told not to be written back**, as
/// one that any definition reads is: written there it reads as a constant.
#[test]
fn a_count_a_written_size_reads_does_not_reproduce() {
    let Three {
        doc, table, screw, ..
    } = three();
    assert_eq!(doc.written_would_not_reproduce(), []);
    let turns = Formula::count_to_scalar(Formula::fresh(0, Dimension::Count)).expect("a number");
    let counted = ThreadSize::Written {
        diameter: mm(6.0),
        pitch: Formula::mul(mm(0.5), turns).expect("a length"),
    };
    let edit = DocEdit::DefineVar {
        var: screw.into(),
        def: VarDecl::size(table, counted),
        fresh: vec![VarDecl::Free(FreeVar::Count { value: 2 }).into()],
    };
    let done = doc.apply(&edit, Tol::witness()).expect("the edit");
    let [count] = done.record.fresh[..] else {
        panic!("one entry: {:?}", done.record.fresh)
    };
    assert_eq!(done.doc.written_would_not_reproduce(), [count]);
}

/// A size that an edit mints is bounded as one that it declares.
#[test]
fn a_fresh_size_past_the_expansion_bound_refuses() {
    let Three { mut doc, table, .. } = three();
    let named = |text: &str| Formula::named(VarName::new(text).expect("a name"), Dimension::Length);
    let twice = |text: &str| Formula::add(named(text), named(text)).expect("a length");
    doc = declare(
        doc,
        "h0",
        VarDecl::Free(FreeVar::continuous(Dimension::Length, MM_M)),
    )
    .0;
    for k in 0..11 {
        let def = VarDecl::Defined(twice(&format!("h{k}")));
        let name = VarName::new(&format!("h{}", k + 1)).expect("a name");
        doc = step(doc, DocEdit::DeclareVar { name, def }).0;
    }
    let side = 4.0 * MM_M;
    let corners = vec![(0.0, 0.0), (side, 0.0), (side, side), (0.0, side)];
    let (doc, section) = insert(doc, Node::Profile(fixture::desc(vec![corners])));
    let size = ThreadSize::Written {
        diameter: twice("h11"),
        pitch: mm(1.0),
    };
    let edit = DocEdit::InsertNode {
        node: Box::new(Node::Extrude {
            profile: section.into(),
            distance: length("fresh", ThreadLength::Diameter),
            slide: editor_core::straight(),
        }),
        fresh: vec![FreshEntry {
            name: Some(VarName::from_static("fresh")),
            decl: VarDecl::size(table, size),
        }],
    };
    assert!(matches!(
        refused(&doc, edit),
        EditError::DefinitionTooLarge { .. }
    ));
}

/// The text of a size's length parses to what it prints.
#[test]
fn a_sizes_length_is_written_with_a_point() {
    let none = std::collections::BTreeMap::new();
    let read = parse_formula("screw.pitch", &none).expect("parses");
    assert!(read.bit_eq(&length("screw", ThreadLength::Pitch)));
    assert!(matches!(
        parse_formula("screw.lead", &none),
        Err(ParseError::UnknownSizeLength { pos: 6, word }) if word == "lead"
    ));
    assert!(matches!(
        parse_formula("screw.", &none),
        Err(ParseError::UnexpectedEnd { .. })
    ));
    // A point that no name stands before is no part of a formula.
    assert!(matches!(
        parse_formula("(screw).pitch", &none),
        Err(ParseError::UnknownParam { .. } | ParseError::UnexpectedChar { .. })
    ));
    assert!(VarName::new("screw.pitch").is_err());
}

/// A table names its source, names each thread once, and holds positive
/// lengths; a file that does not is refused as the constructor refuses.
#[test]
fn a_table_is_checked_as_it_is_written() {
    let coarse = ThreadTable::iso_metric_coarse();
    let rows = coarse.rows().to_vec();
    assert_eq!(
        ThreadTable::new(" ", rows.clone()),
        Err(ThreadTableFault::NoSource)
    );
    let twice = [rows.clone(), vec![rows[0].clone()]].concat();
    assert_eq!(
        ThreadTable::new("a source", twice),
        Err(ThreadTableFault::Twice { name: name("M1.6") })
    );
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        for (diameter, pitch, length) in [
            (6.0, bad, ThreadLength::Pitch),
            (bad, 1.0, ThreadLength::Diameter),
        ] {
            let flat = ThreadRow {
                name: name("M6"),
                diameter: WrittenLength::in_unit(diameter, MM),
                pitch: WrittenLength::in_unit(pitch, MM),
            };
            assert_eq!(
                ThreadTable::new("a source", vec![flat]),
                Err(ThreadTableFault::NotPositive {
                    name: name("M6"),
                    length,
                })
            );
        }
    }
    for text in ["", " M6", "M6 ", "M6\nM7", "M6\u{7}"] {
        let offered = text.to_owned();
        assert_eq!(
            ThreadName::new(text),
            Err(ThreadTableFault::Name { offered })
        );
    }
    let Three { doc, .. } = three();
    let text = save(&doc, Tol::witness()).expect("saves");
    let torn = text.replacen("\"M12\"", "\"M14\"", 1);
    assert_ne!(torn, text);
    let refused = load(&torn, Tol::witness()).expect_err("two rows of one name");
    assert!(
        refused.to_string().contains("two rows named M14"),
        "{refused}"
    );
}

/// A file whose size has lost its name is refused: a formula writes a
/// size by its name.
#[test]
fn a_file_names_its_sizes() {
    let Three { doc, screw, .. } = three();
    let text = save(&doc, Tol::witness()).expect("saves");
    let torn = crate::wire::doctored(&text, |wire| {
        let names = wire["snapshot"]["var_names"].as_object_mut();
        let held = names.expect("the names").remove(&screw.0.to_string());
        assert!(held.is_some(), "the size had a name");
    });
    let refused = load(&torn, Tol::witness()).expect_err("a size with no name");
    let PersistError::Snapshot(SnapshotError::ThreadsUnnamed { var }) = refused else {
        panic!("{refused:?}")
    };
    assert_eq!(var.id(), screw);
}

/// **Each pitch that ships is the one that `bd-warehouse` 0.4.0 lists for
/// that diameter**, whose names are a diameter and a pitch: a list that the
/// table was not typed from.
#[test]
fn every_row_that_ships_is_in_a_second_table() {
    let second = "M1.6-0.35 M1.8-0.35 M2-0.4 M2.2-0.45 M2.5-0.45 M3-0.5 M3.5-0.6 M4-0.7 \
                  M4.5-0.75 M5-0.8 M6-1 M7-1 M8-1.25 M9-1.25 M10-1.5 M11-1.5 M12-1.75 M14-2 \
                  M16-2 M18-2.5 M20-2.5 M22-2.5 M24-3";
    let coarse = ThreadTable::iso_metric_coarse();
    let shipped = coarse.rows().iter().map(|row| {
        let of = |length: WrittenLength| length.unit().def().quotient(length.meters());
        assert_eq!(row.name.as_str(), format!("M{}", of(row.diameter)));
        format!("{}-{}", row.name, of(row.pitch))
    });
    assert!(shipped.eq(second.split_whitespace()));
}

/// **A file keeps the unit that a row was written in**, and a size that it
/// gives a table which is no table is refused as the door refuses it.
#[test]
fn a_file_keeps_a_rows_unit_and_checks_a_sizes_table() {
    let inch = ThreadRow {
        name: name("1/4-20"),
        diameter: WrittenLength::in_unit(0.25, quantity::IN),
        pitch: WrittenLength::in_unit(0.05, quantity::IN),
    };
    let doc = ProfileDoc::empty_derived("a_rows_unit", Tol::witness());
    let table = ThreadTable::new("a source", vec![inch.clone()]).expect("a table");
    let (doc, table) = declare(doc, "threads", VarDecl::Threads(table));
    let (doc, screw) = declare(doc, "screw", VarDecl::size(table, row("1/4-20")));
    let (doc, other) = declare(doc, "other", VarDecl::size(table, row("1/4-20")));
    let text = save(&doc, Tol::witness()).expect("saves");
    let back = load(&text, Tol::witness()).expect("loads");
    let rows = back.var(table).and_then(|held| held.def().threads());
    assert_eq!(rows.expect("the table").rows(), [inch]);
    let torn = crate::wire::doctored(&text, |wire| {
        let def = &mut wire["snapshot"]["vars"][screw.0.to_string()]["def"];
        def["Size"]["table"] = other.0.to_string().into();
    });
    let refused = load(&torn, Tol::witness()).expect_err("a size of what is no table");
    let PersistError::Snapshot(SnapshotError::DefinitionVarKind {
        declared,
        referenced,
        ..
    }) = refused
    else {
        panic!("{refused:?}")
    };
    assert_eq!(
        (declared, referenced),
        (VarKind::ThreadSize, VarKind::ThreadTable)
    );
}

/// A file whose table or size has no name is refused as the door refuses it.
/// Each has one reader, so that is the whole of what is wrong with it.
#[test]
fn a_file_names_its_tables_and_its_sizes() {
    let doc = ProfileDoc::empty_derived("unnamed_threads", Tol::witness());
    let coarse = VarDecl::Threads(ThreadTable::iso_metric_coarse());
    let (doc, table) = declare(doc, "threads", coarse);
    let (doc, screw) = declare(doc, "screw", VarDecl::size(table, row("M6")));
    let pitch = VarDecl::Defined(length("screw", ThreadLength::Pitch));
    let (doc, _) = declare(doc, "pitch", pitch);
    let text = save(&doc, Tol::witness()).expect("saves");
    for var in [table, screw] {
        let unnamed = crate::wire::doctored(&text, |wire| {
            let names = wire["snapshot"]["var_names"].as_object_mut();
            names.expect("the names").remove(&var.0.to_string());
        });
        assert!(matches!(
            load(&unnamed, Tol::witness()),
            Err(PersistError::Snapshot(SnapshotError::ThreadsUnnamed { .. }))
        ));
    }
}

/// **A size named where a number belongs is told how it is read.** The
/// parser knows the numbers alone, and the document says what the name is.
#[test]
fn a_size_read_as_a_number_is_told_its_lengths() {
    let Three { doc, .. } = three();
    let refused = doc.parse_formula("2 * screw").expect_err("no number");
    let words = refused.to_string();
    assert!(
        words.contains("screw is a thread's size") && words.contains("screw.pitch"),
        "{words}"
    );
    assert!(matches!(
        doc.parse_formula("2 * threads"),
        Err(ParseError::NoNumber {
            pos: 4,
            kind: VarKind::ThreadTable,
            ..
        })
    ));
    assert!(matches!(
        doc.parse_formula("lost"),
        Err(ParseError::UnknownParam { .. })
    ));
    assert!(doc.parse_formula("2 * screw.pitch").is_ok());
}
