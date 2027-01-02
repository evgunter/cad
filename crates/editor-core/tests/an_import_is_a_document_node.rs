//! **An imported body is a document node** (DESIGN `[import.document]`,
//! `[import.revision]`): `Node::Import` holds the STEP file itself, its
//! value is the file's one solid named by the file's own entities, and
//! what reads the body reads one like any other.
//!
//! The files are committed exports of this kernel's: `cube.step`,
//! `notched.step`, and `voided.step`, which states a face at each number
//! that the cube does.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, len};
use editor_core::appearance::{Attr, Rgba8};
use editor_core::names::imported::{FaceOrigin, FaceSource, ImportedCell, ImportedOrigin};
use editor_core::names::{EntityKey, EntityRef, Entry, PlacedPart, Qualifier};
use editor_core::persist::{Version, canonical_bytes, files_named};
use editor_core::{
    AuthoredNode, DocEdit, EditError, EntityKind, EvalOptions, Evaluation, File, FileHash, FileId,
    FileIdBreak, Font, ImportHolds, ImportUncertainty, Maintenance, Node, NodeErrorKind, Operand,
    PersistError, ProfileDoc, RecipeNodeId, RoleSeg, SlotId, SnapshotError, StableName, Took,
    VarDecl, VarName, apply, load, save,
};
use geom_core::{Dual64, Interval, Tol};
use std::collections::{BTreeMap, BTreeSet};
use step_import::StepImportError;

const CUBE: &[u8] = include_bytes!("../../step-export/tests/fixtures/cube.step");
const NOTCHED: &[u8] = include_bytes!("../../step-export/tests/fixtures/notched.step");
const VOIDED: &[u8] = include_bytes!("../../step-export/tests/fixtures/voided.step");
const TWO_SOLIDS: &[u8] = include_bytes!("../../step-export/tests/fixtures/kiss_assembly.step");
const WIREFRAME: &[u8] = include_bytes!("../../step-export/tests/fixtures/nurbs_wireframe.step");

fn import(bytes: &[u8]) -> AuthoredNode {
    Node::Import {
        file: File::new(bytes),
        uncertainty: ImportUncertainty::Declared,
        id: None,
    }
}

fn empty(name: &str) -> ProfileDoc {
    ProfileDoc::empty_derived(name, Tol::witness())
}

fn edited(doc: &ProfileDoc, edit: &DocEdit<editor_core::ProfileProgram>) -> ProfileDoc {
    apply(doc, edit, Tol::witness())
        .expect("the edit applies")
        .doc
}

fn eval(doc: &ProfileDoc) -> Evaluation<f64> {
    fixture::run(doc, &EvalOptions::default())
}

fn refusal(doc: &ProfileDoc, node: RecipeNodeId) -> NodeErrorKind {
    let ev = eval(doc);
    match fixture::own_failure(&ev, node) {
        Some(e) => e.kind.clone(),
        None => panic!("expected a refusal at {node:?}, got {:?}", ev.stand(node)),
    }
}

fn file_id(doc: &ProfileDoc, node: RecipeNodeId) -> FileId {
    doc.node(node)
        .and_then(Node::import_file_id)
        .expect("an import")
        .expect("minted")
}

/// Every name of `node`'s table, of `kind`.
fn names(ev: &Evaluation<f64>, node: RecipeNodeId, kind: EntityKind) -> Vec<StableName> {
    ev.table_at(node)
        .expect("a table")
        .iter()
        .filter(|(n, _)| n.kind == kind)
        .map(|(n, _)| n.clone())
        .collect()
}

fn said_cell(name: &StableName) -> &ImportedCell {
    match name.path.as_slice() {
        [RoleSeg::Imported(cell)] => cell,
        other => panic!("an imported cell's name is one segment, got {other:?}"),
    }
}

/// The name of the import's face stated by entity `#entity`.
fn face(ev: &Evaluation<f64>, node: RecipeNodeId, entity: u64) -> StableName {
    names(ev, node, EntityKind::Face)
        .into_iter()
        .find(|n| {
            said_cell(n).of == ImportedOrigin::Face(FaceOrigin::Of(FaceSource::Stated(entity)))
        })
        .unwrap_or_else(|| panic!("#{entity} is a face of the file"))
}

/// The entity numbers a file states its faces by.
fn stated_faces(bytes: &[u8]) -> Vec<u64> {
    core::str::from_utf8(bytes)
        .expect("text")
        .lines()
        .filter(|l| l.contains("ADVANCED_FACE"))
        .map(|l| l[1..l.find(' ').unwrap()].parse().unwrap())
        .collect()
}

/// `faces` opened.
fn opening(faces: Operand) -> editor_core::ShellOpen<editor_core::Formula> {
    editor_core::ShellOpen::Faces(topo::Opening {
        faces,
        mode: topo::OpeningMode::Flat,
    })
}

/// A document of the cube imported, shelled open at one of its faces, and
/// that face painted: the document, the import, the shell and the face.
fn opened_cube() -> (ProfileDoc, RecipeNodeId, RecipeNodeId, StableName) {
    opened_cube_in(empty("imported"))
}

/// [`opened_cube`] in `doc`.
fn opened_cube_in(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, StableName) {
    let (doc, node) = fixture::insert(doc, import(CUBE));
    let top = face(&eval(&doc), node, stated_faces(CUBE)[0]);
    let (doc, shell) = fixture::insert(
        doc,
        Node::Shell {
            thickness: len(0.125),
            open: opening(Operand::select(Operand::output(node, 0), vec![top.clone()])),
        },
    );
    let doc = edited(
        &doc,
        &DocEdit::SetAppearance {
            body: doc.output(node, 0).unwrap(),
            name: top.clone(),
            attr: Attr::Color(Rgba8::opaque(200, 30, 30)),
        },
    );
    (doc, node, shell, top)
}

/// **A name under a file id the document never minted is refused**, where
/// an edit writes one and where a saved document holds one.
#[test]
fn a_name_under_a_file_nobody_minted_is_refused() {
    let (doc, node, _, top) = opened_cube();
    let stray = FileId::new(99, 7);
    let mut name = top;
    let RoleSeg::Imported(cell) = &mut name.path[0] else {
        panic!("an imported cell: {name:?}")
    };
    cell.file = stray;
    let shell = DocEdit::InsertNode {
        node: Box::new(Node::Shell {
            thickness: len(0.125),
            open: opening(Operand::select(Operand::output(node, 0), vec![name])),
        }),
        fresh: Vec::new(),
    };
    assert!(matches!(
        apply(&doc, &shell, Tol::witness()),
        Err(EditError::NameFileNeverMinted { file, .. }) if file == stray
    ));

    let text = save(&doc, Tol::witness()).expect("saves");
    let held = serde_json::to_string(&file_id(&doc, node)).expect("an id's text");
    let bent = text.replace(
        &format!("\"file\": {held},"),
        &format!(
            "\"file\": {},",
            serde_json::to_string(&stray).expect("an id's text")
        ),
    );
    assert_ne!(bent, text, "the premise: a saved name spells the file's id");
    assert!(matches!(
        load(&bent, Tol::witness()),
        Err(PersistError::Snapshot(SnapshotError::NameFileNotMinted { file, .. })) if file == stray
    ));
}

fn faces_of(ev: &Evaluation<f64>, node: RecipeNodeId) -> usize {
    let value = ev
        .usable(node)
        .unwrap_or_else(|_| panic!("{node:?}: {:?}", ev.node_error(node)));
    let body = value.payload.output_body(0).expect("one body");
    body.body().faces().count()
}

// ---- What it builds. ----

/// **Each cell is named by the entity of the file that states it**, the
/// value says how the file was read, and an operation takes a face by that
/// name. Red if a cell has no name, or a name says another entity than
/// the one that states it.
#[test]
fn an_imported_body_is_named_by_its_file_and_read_like_any_other() {
    let (doc, node, shell, top) = opened_cube();
    let ev = eval(&doc);
    let value = ev.usable(node).expect("the import evaluates");

    let faces = names(&ev, node, EntityKind::Face);
    let mut stated: Vec<u64> = faces
        .iter()
        .map(|n| match &said_cell(n).of {
            ImportedOrigin::Face(FaceOrigin::Of(FaceSource::Stated(entity))) => *entity,
            other => panic!("a cube's face is one the file states, got {other:?}"),
        })
        .collect();
    stated.sort_unstable();
    assert_eq!(stated, stated_faces(CUBE));
    assert_eq!(names(&ev, node, EntityKind::Edge).len(), 12);
    assert_eq!(names(&ev, node, EntityKind::Vertex).len(), 8);
    let body = value.payload.output_body(0).unwrap().body();
    let table = ev.table_at(node).unwrap();
    for (key, _) in body.faces() {
        let at = EntityRef {
            body: 0,
            key: EntityKey::Face(key),
        };
        assert_eq!(
            said_cell(table.name_of(&at).unwrap()).file,
            file_id(&doc, node)
        );
    }

    let report = value.import.as_deref().expect("an import reports");
    assert!((report.uncertainty - 1e-9).abs() < 1e-24);
    let step_import::StepImport::Solid { normalizations, .. } =
        step_import::import_step(CUBE, &Default::default(), Tol::witness()).expect("a cube")
    else {
        panic!("a cube is a solid")
    };
    assert_eq!(report.normalizations, normalizations);
    assert_eq!(report.instance.solid, said_cell(&top).solid);

    // Five walls outside, five in, and the rim: the shell opened the face
    // the name says.
    assert_eq!(faces_of(&ev, shell), 11);
    assert!(ev.usable(shell).ok().unwrap().import.is_none());
}

/// **The document holds the file**: saved and loaded it is the same
/// document, with the same bytes, and evaluates to the same names under
/// the same content key. Red if the file or its id does not travel, or a
/// key reads something a load does not restore.
#[test]
fn an_import_saves_loads_and_evaluates_alike() {
    let (doc, node, shell, _) = opened_cube();
    let text = save(&doc, Tol::witness()).expect("saves");
    let back = load(&text, Tol::witness()).expect("loads");
    assert_eq!(back, doc);
    let Some(Node::Import { file, .. }) = back.node(node) else {
        panic!("the import is there")
    };
    assert_eq!(&**file.bytes(), CUBE);
    let (was, now) = (eval(&doc), eval(&back));
    for at in [node, shell] {
        let (was, now) = (was.usable(at).ok().unwrap(), now.usable(at).ok().unwrap());
        assert_eq!(was.content_key, now.content_key);
    }
    assert_eq!(
        was.table_at(shell).unwrap().iter().collect::<Vec<_>>(),
        now.table_at(shell).unwrap().iter().collect::<Vec<_>>()
    );
}

/// **A document spells its files by their hashes, and a save has each
/// once**: two imports and a font of the same bytes are one file, and the
/// canonical bytes are as long over a long file as over a short one.
#[test]
fn a_file_is_saved_once_and_spelled_by_its_hash_wherever_it_stands() {
    let tol = Tol::witness();
    let font = DocEdit::DeclareVar {
        name: VarName::from_static("face"),
        def: VarDecl::Font(Font::new(CUBE)),
    };
    let holding = |bytes| {
        let (doc, a) = fixture::insert(empty("once"), import(bytes));
        let (doc, _) = fixture::insert(doc, import(bytes));
        (edited(&doc, &font), a)
    };
    let (doc, a) = holding(CUBE);
    let name = FileHash::of_bytes(CUBE);
    let bytes = canonical_bytes(&doc, tol).unwrap();
    let spelled = core::str::from_utf8(&bytes).unwrap();
    assert_eq!(spelled.matches(&name.hex()).count(), 3, "{spelled}");
    assert!(!spelled.contains("ISO-10303"), "{spelled}");
    let text = save(&doc, tol).unwrap();
    // "ISO-10303-21;" in base64, less the digits that the next bytes share.
    assert_eq!(text.matches("SVNPLTEwMzAzLTIx").count(), 1);

    let (long, at) = holding(NOTCHED);
    let long = canonical_bytes(&long, tol).unwrap();
    assert_eq!((long.len(), at), (bytes.len(), at));
    assert_eq!(
        files_named(&long),
        [name, FileHash::of_bytes(NOTCHED)].into()
    );

    // What the bytes name is what the document holds, whoever holds it.
    let held = |doc: &ProfileDoc| doc.files().into_keys().collect::<BTreeSet<_>>();
    let other = edited(
        &doc,
        &DocEdit::ReplaceImportFile {
            node: a,
            file: File::new(NOTCHED),
        },
    );
    for doc in [empty("none"), doc, other] {
        let bytes = canonical_bytes(&doc, tol).unwrap();
        assert_eq!(files_named(&bytes), held(&doc));
        let version = Version::of(&doc, tol).unwrap();
        assert_eq!(version.load(doc.id(), tol).unwrap(), doc);
    }
}

/// **A saved import without the bytes that it names refuses, and so does one
/// with others**, as a font does.
#[test]
fn a_save_whose_bytes_are_not_the_imports_refuses() {
    let tol = Tol::witness();
    let (doc, _) = fixture::insert(empty("bytes"), import(b"a file"));
    let text = save(&doc, tol).unwrap();
    let name = FileHash::of_bytes(b"a file");
    let row = format!("\"{name}\": \"YSBmaWxl\"");
    assert!(text.contains(&row), "{text}");
    assert_eq!(
        load(&text.replace(&row, ""), tol).unwrap_err(),
        PersistError::FileMissing { file: name }
    );
    let wrong = load(&text.replace("YSBmaWxl", "YSBmaWxm"), tol).unwrap_err();
    assert!(
        matches!(&wrong, PersistError::Unreadable { detail, .. }
            if detail.contains(&name.hex()) && detail.contains("not the ones")),
        "{wrong:?}"
    );
    let version = Version::of(&doc, tol).unwrap();
    assert_eq!(
        Version::of_bytes(version.bytes().to_vec(), &BTreeMap::new()).unwrap_err(),
        PersistError::FileMissing { file: name }
    );
}

/// **An edit carries an import's file whole**, since the document it is
/// applied to may not have it: read back from its text, an insert and a
/// replacement make the documents that they made, bytes and ids.
#[test]
fn an_edit_carries_an_imports_file_whole() {
    let through = |edit: &DocEdit<editor_core::ProfileProgram>| {
        let text = serde_json::to_string(edit).unwrap();
        let back: DocEdit<_> = serde_json::from_str(&text).unwrap();
        assert_eq!(&back, edit);
        back
    };
    let insert = DocEdit::InsertNode {
        node: Box::new(import(CUBE)),
        fresh: Vec::new(),
    };
    let doc = edited(&empty("carried"), &insert);
    let again = edited(&empty("carried"), &through(&insert));
    assert_eq!(again, doc);
    let node = *doc.ids().last().unwrap();
    let replace = DocEdit::ReplaceImportFile {
        node,
        file: File::new(NOTCHED),
    };
    let (was, now) = (edited(&doc, &replace), edited(&again, &through(&replace)));
    assert_eq!(was, now);
    assert_eq!(
        &**now.files()[&FileHash::of_bytes(NOTCHED)].bytes(),
        NOTCHED
    );
}

/// **Two imports of one file are two files**: neither's names are the
/// other's. Red if the scope were the file's bytes.
#[test]
fn one_file_imported_twice_is_named_twice() {
    let (doc, a) = fixture::insert(empty("twice"), import(CUBE));
    let (doc, b) = fixture::insert(doc, import(CUBE));
    assert_ne!(file_id(&doc, a), file_id(&doc, b));
    let ev = eval(&doc);
    let entity = stated_faces(CUBE)[0];
    let (a, b) = (face(&ev, a, entity), face(&ev, b, entity));
    assert_ne!(said_cell(&a).file, said_cell(&b).file);
}

// ---- What it refuses. ----

/// **A file that does not read is a valid document whose import refuses**
/// (`[recipe.doors]`): it inserts, saves and loads, byte for byte, and the
/// refusal is the importer's own; and a file of no solid, or of several,
/// refuses by how many it holds. Red if an edit or the load door judged
/// the file.
#[test]
fn a_file_that_is_no_one_solid_is_a_document_whose_import_refuses() {
    type Refused = fn(&NodeErrorKind) -> bool;
    let undeclared = core::str::from_utf8(CUBE)
        .unwrap()
        .replace("GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#158))", "");
    assert_ne!(undeclared.as_bytes(), CUBE, "the fixture declares one");
    let rows: [(&str, &[u8], Refused); 5] = [
        ("nothing", b"", |k| matches!(k, NodeErrorKind::Import(_))),
        ("no UTF-8", b"ISO-10303-21;\n\xff\xfe", |k| {
            matches!(k, NodeErrorKind::Import(_))
        }),
        ("no uncertainty", undeclared.as_bytes(), |k| {
            matches!(k, NodeErrorKind::Import(e)
                if matches!(**e, StepImportError::MissingUncertainty))
        }),
        ("a wireframe", WIREFRAME, |k| {
            matches!(
                k,
                NodeErrorKind::ImportNotOneSolid {
                    holds: ImportHolds::Curves
                }
            )
        }),
        ("two solids", TWO_SOLIDS, |k| {
            matches!(
                k,
                NodeErrorKind::ImportNotOneSolid {
                    holds: ImportHolds::Solids(2)
                }
            )
        }),
    ];
    for (what, bytes, refused) in rows {
        let (doc, node) = fixture::insert(empty(what), import(bytes));
        let back = load(&save(&doc, Tol::witness()).expect(what), Tol::witness()).expect(what);
        let Some(Node::Import { file, .. }) = back.node(node) else {
            panic!("{what}: the import is there")
        };
        assert_eq!(&**file.bytes(), bytes, "{what}");
        let kind = refusal(&back, node);
        assert!(refused(&kind), "{what}: {kind:?}");
        // Another file is all the repair a reader needs.
        let repaired = edited(
            &back,
            &DocEdit::ReplaceImportFile {
                node,
                file: File::new(CUBE),
            },
        );
        assert_eq!(faces_of(&eval(&repaired), node), 6, "{what}");
    }
}

/// **An import is built at `f64` alone**: a box or a dual refuses typed,
/// so an analysis over an import says so rather than read one lane's body
/// in another.
#[test]
fn the_other_scalars_refuse() {
    let (doc, node) = fixture::insert(empty("lanes"), import(CUBE));
    fn scalar<T: editor_core::test_support::AnyEvaluate>(
        doc: &ProfileDoc,
        node: RecipeNodeId,
    ) -> NodeErrorKind {
        let ev = crate::corpus::eval::<T>(doc);
        fixture::own_failure(&ev, node)
            .expect("no lane but f64's")
            .kind
            .clone()
    }
    assert!(matches!(
        scalar::<Interval>(&doc, node),
        NodeErrorKind::ImportLaneUnsupported { scalar: "interval" }
    ));
    assert!(matches!(
        scalar::<Dual64>(&doc, node),
        NodeErrorKind::ImportLaneUnsupported { scalar: "dual" }
    ));
}

// ---- What its edits do. ----

/// **A replaced file keeps no name** (`[import.revision]`): the file gets
/// a new id, whether it states a face at the old file's number too or it
/// is the same bytes; the selection and the paint that named the old one
/// are reported and resolve to nothing; what reads the body still reads
/// it, and how it is read is kept. Red if a number were read across files,
/// or a stranded name went unsaid.
#[test]
fn a_replaced_file_keeps_no_name_and_reports_what_it_strands() {
    let (doc, node, shell, top) = opened_cube();
    let entity = stated_faces(CUBE)[0];
    let doc = edited(
        &doc,
        &DocEdit::SetImportUncertainty {
            node,
            uncertainty: ImportUncertainty::Written(len(1e-7)),
            fresh: Vec::new(),
        },
    );
    assert!(
        stated_faces(VOIDED).contains(&entity),
        "the premise: #{entity} is a face of both files"
    );
    for bytes in [VOIDED, CUBE] {
        let edit = DocEdit::ReplaceImportFile {
            node,
            file: File::new(bytes),
        };
        let applied = apply(&doc, &edit, Tol::witness()).expect("replaces");
        assert_ne!(file_id(&applied.doc, node), file_id(&doc, node));
        let mut took = Vec::new();
        for m in &applied.maintenance {
            match m {
                Maintenance::StrandedSelection { name, took: t, .. } => {
                    took.push(("selection", name.name().clone(), *t));
                }
                Maintenance::StrandedAppearance { name, took: t, .. } => {
                    took.push(("paint", name.name().clone(), *t));
                }
                other => panic!("nothing else is reported, got {other:?}"),
            }
        }
        assert_eq!(
            took,
            [
                ("selection", top.clone(), Took::File),
                ("paint", top.clone(), Took::File)
            ]
        );
        let ev = eval(&applied.doc);
        assert!(faces_of(&ev, node) >= 6, "the new file is read");
        let kind = refusal(&applied.doc, shell);
        assert!(
            matches!(kind, NodeErrorKind::SelectResolve { .. }),
            "the shell's face is no face of the new file: {kind:?}"
        );
        let Some(Node::Import { uncertainty, .. }) = applied.doc.node(node) else {
            panic!("still an import")
        };
        assert!(matches!(uncertainty, ImportUncertainty::Written(_)));
        // The document it leaves is one the load door admits.
        let back =
            load(&save(&applied.doc, Tol::witness()).unwrap(), Tol::witness()).expect("loads");
        assert_eq!(back, applied.doc);

        // A new choice of face repairs it.
        let now = names(&ev, node, EntityKind::Face)[0].clone();
        let repaired = edited(
            &applied.doc,
            &DocEdit::Rebind {
                body: doc.output(node, 0),
                from: top.clone(),
                to: now,
            },
        );
        assert!(faces_of(&eval(&repaired), shell) >= 11);
    }
}

/// What `ev` holds at `node`: its names and where each is, or its refusal.
fn held(ev: &Evaluation<f64>, node: RecipeNodeId) -> (Vec<(StableName, Entry)>, String) {
    let rows = ev
        .table_at(node)
        .map(|t| t.iter().map(|(n, at)| (n.clone(), at.clone())).collect())
        .unwrap_or_default();
    (rows, format!("{:?}", ev.node_error(node)))
}

/// **An evaluation that is handed the one before an edit answers as one
/// that is handed none**: after a shell's open face is another face of the
/// same file, and after a file is replaced, by another or by the same
/// bytes. Red if a node's key left out which cell a name says, or which
/// file the import holds.
#[test]
fn what_is_kept_from_before_an_edit_answers_as_afresh() {
    let (doc, node, shell, top) = opened_cube();
    let before = eval(&doc);
    let other = face(&before, node, stated_faces(CUBE)[1]);
    let rebound = DocEdit::Rebind {
        body: doc.output(node, 0),
        from: top,
        to: other,
    };
    let replace = |bytes: &[u8]| DocEdit::ReplaceImportFile {
        node,
        file: File::new(bytes),
    };
    for (edit, moves) in [
        (rebound, [false, true]),
        (replace(CUBE), [true, true]),
        (replace(VOIDED), [true, true]),
    ] {
        let doc = edited(&doc, &edit);
        let (kept, fresh) = (fixture::run_with_prior(&doc, &before), eval(&doc));
        for (at, moves) in [node, shell].into_iter().zip(moves) {
            assert_eq!(held(&kept, at), held(&fresh, at), "{edit:?}");
            assert_eq!(held(&fresh, at) != held(&before, at), moves, "{edit:?}");
        }
    }
}

/// **A replaced file strands a name of its own at any depth, and no other
/// file's**: a shell that opens a fillet's face names the edge that the
/// fillet rounded. Red if such a name went unsaid, or if what reads the
/// other import were reported.
#[test]
fn a_replaced_file_strands_what_names_it_at_any_depth_and_no_other_files() {
    let (doc, a) = fixture::insert(empty("two"), import(CUBE));
    let (doc, b) = fixture::insert(doc, import(CUBE));
    let ev = eval(&doc);
    let rounded = names(&ev, a, EntityKind::Edge)[0].clone();
    let (doc, fillet) = fixture::insert(
        doc,
        Node::Fillet {
            radius: len(0.125),
            selection: Operand::select(Operand::output(a, 0), vec![rounded]),
        },
    );
    let bead = names(&eval(&doc), fillet, EntityKind::Face)
        .into_iter()
        .find(|n| n.node == fillet && !matches!(n.path[0], RoleSeg::Imported(_)))
        .expect("the fillet's own face");
    let open = |body, face| Node::Shell {
        thickness: len(0.0625),
        open: opening(Operand::select(Operand::output(body, 0), vec![face])),
    };
    let (doc, over_bead) = fixture::insert(doc, open(fillet, bead));
    let (doc, over_b) = fixture::insert(doc, open(b, face(&ev, b, stated_faces(CUBE)[0])));
    for (node, strands) in [(a, vec![fillet, over_bead]), (b, vec![over_b])] {
        let edit = DocEdit::ReplaceImportFile {
            node,
            file: File::new(NOTCHED),
        };
        let applied = apply(&doc, &edit, Tol::witness()).expect("replaces");
        let readers: Vec<_> = (applied.maintenance.iter())
            .flat_map(|m| match m {
                Maintenance::StrandedSelection {
                    readers,
                    took: Took::File,
                    ..
                } => readers.iter().map(editor_core::SpokenNode::id),
                other => panic!("a stranded selection alone, got {other:?}"),
            })
            .collect();
        assert_eq!(readers, strands);
    }
}

/// **Two files put in one place are two files**: two branches that part
/// there mint two ids, by an insert and by a replacement. Red if what an
/// edit mints from left out which file it puts there.
#[test]
fn two_branches_that_put_two_files_in_one_place_mint_two_ids() {
    let (doc, node) = fixture::insert(empty("branches"), import(CUBE));
    let replaced = |bytes| {
        let edit = DocEdit::ReplaceImportFile {
            node,
            file: File::new(bytes),
        };
        file_id(&edited(&doc, &edit), node)
    };
    assert_ne!(replaced(NOTCHED), replaced(VOIDED));
    assert_eq!(replaced(NOTCHED), replaced(NOTCHED));
    let (other, at) = fixture::insert(empty("branches"), import(NOTCHED));
    assert_ne!(file_id(&doc, node), file_id(&other, at));
}

/// **A written uncertainty that is no distance refuses by what it is**, and
/// the edit that sets how the file is read is the repair; the same edit is
/// what a slot that is not there is refused by. Red if either recourse
/// named something that a document does not have.
#[test]
fn a_written_uncertainty_that_is_no_distance_says_so() {
    let (doc, node) = fixture::insert(empty("written"), import(CUBE));
    let slot = DocEdit::SetParam {
        node,
        slot: SlotId::ImportUncertainty,
        value: len(1e-6).into(),
        fresh: Vec::new(),
    };
    let said = apply(&doc, &slot, Tol::witness())
        .expect_err("the import reads at the file's own")
        .to_string();
    assert!(
        said.contains("Recourse: set how the import reads its file"),
        "{said}"
    );
    for (written, says) in [(0.0, "0 m"), (-1.0, "-1 m")] {
        let set = |uncertainty| DocEdit::SetImportUncertainty {
            node,
            uncertainty,
            fresh: Vec::new(),
        };
        let doc = edited(&doc, &set(ImportUncertainty::Written(len(written))));
        let said = fixture::own_failure(&eval(&doc), node)
            .expect("refuses")
            .to_string();
        assert!(
            said.contains(&format!(
                "the uncertainty stated to read it at, {says}, is not a positive length. \
                 Recourse: state a positive one, or none"
            )),
            "{said}"
        );
        let mended = edited(&doc, &set(ImportUncertainty::Declared));
        assert_eq!(faces_of(&eval(&mended), node), 6);
    }
}

/// **A change of the reading keeps every name**: the file is the same one.
/// A written distance is a slot, and the file's own comes back by the same
/// edit. Red if the reading minted an id or reported a name.
#[test]
fn a_changed_reading_keeps_the_names() {
    let (doc, node, shell, _) = opened_cube();
    let read = |doc: &ProfileDoc| {
        let ev = eval(doc);
        assert_eq!(faces_of(&ev, shell), 11);
        ev.usable(node)
            .ok()
            .unwrap()
            .import
            .as_ref()
            .unwrap()
            .uncertainty
    };
    let set = |doc: &ProfileDoc, uncertainty| {
        let edit = DocEdit::SetImportUncertainty {
            node,
            uncertainty,
            fresh: Vec::new(),
        };
        let applied = apply(doc, &edit, Tol::witness()).expect("sets");
        assert!(
            applied
                .maintenance
                .iter()
                .all(|m| matches!(m, Maintenance::AnonymousVarRemoved { .. })),
            "at most the old length goes: {:?}",
            applied.maintenance
        );
        assert_eq!(file_id(&applied.doc, node), file_id(doc, node));
        applied.doc
    };
    let written = set(&doc, ImportUncertainty::Written(len(1e-6)));
    assert!((read(&written) - 1e-6).abs() < 1e-18);
    let slotted = edited(
        &written,
        &DocEdit::SetParam {
            node,
            slot: SlotId::ImportUncertainty,
            value: len(1e-7).into(),
            fresh: Vec::new(),
        },
    );
    assert!((read(&slotted) - 1e-7).abs() < 1e-18);
    let declared = set(&slotted, ImportUncertainty::Declared);
    assert!((read(&declared) - 1e-9).abs() < 1e-24);
}

/// **Each edit is an import's**, a written distance is a length, and a
/// file's id is the document's to mint.
#[test]
fn the_edits_refuse_what_is_no_import() {
    let (doc, node, shell, top) = opened_cube();
    let refused = |edit| apply(&doc, &edit, Tol::witness()).expect_err("refuses");
    let written = |node, by| DocEdit::SetImportUncertainty {
        node,
        uncertainty: ImportUncertainty::Written(by),
        fresh: Vec::new(),
    };
    let replace = |node| DocEdit::ReplaceImportFile {
        node,
        file: File::new(CUBE),
    };
    for edit in [replace(shell), written(shell, len(1e-6))] {
        let e = refused(edit);
        assert!(
            matches!(&e, EditError::ImportEditOnNonImport { node } if node.id() == shell),
            "{e:?}"
        );
    }
    let gone = RecipeNodeId::new(9, 9);
    for edit in [replace(gone), written(gone, len(1e-6))] {
        let e = refused(edit);
        assert!(
            matches!(&e, EditError::UnknownNode { id } if id.id() == gone),
            "{e:?}"
        );
    }
    let e = refused(written(node, fixture::ang(1.0)));
    assert!(
        matches!(e, EditError::SlotDimensionMismatch { .. }),
        "{e:?}"
    );
    let e = refused(DocEdit::InsertNode {
        node: Box::new(Node::Import {
            file: File::new(CUBE),
            uncertainty: ImportUncertainty::Declared,
            id: Some(said_cell(&top).file),
        }),
        fresh: Vec::new(),
    });
    assert!(matches!(e, EditError::ImportFileIdSupplied { .. }), "{e:?}");
}

/// **The load door admits the ids the edits mint and no other**: a file
/// with none, one the document never minted, and one that stands for two
/// files each refuse.
#[test]
fn a_saved_files_id_is_one_the_document_minted() {
    let (doc, a) = fixture::insert(empty("ids"), import(CUBE));
    let (doc, b) = fixture::insert(doc, import(NOTCHED));
    let node = a;
    let text = save(&doc, Tol::witness()).expect("saves");
    let spelled = |id| serde_json::to_string(&Some(file_id(&doc, id))).unwrap();
    let (a, b) = (spelled(a), spelled(b));
    let at = format!("\"id\": {b}");
    assert_eq!(text.matches(&at).count(), 1, "the second import's own id");
    let fault = |with: &str| match load(&text.replace(&at, with), Tol::witness()) {
        Err(PersistError::Snapshot(SnapshotError::ImportFileId { fault, .. })) => fault,
        other => panic!("the load door refuses the id, got {other:?}"),
    };
    assert_eq!(fault("\"id\": null"), FileIdBreak::Unminted);
    assert!(matches!(
        fault(&format!("\"id\": {a}")),
        FileIdBreak::Repeated { .. }
    ));
    // One that nothing minted, and one minted for a node.
    for stray in [FileId::new(7, 7), FileId(node.0)] {
        let spelled = serde_json::to_string(&Some(stray)).unwrap();
        assert_eq!(
            fault(&format!("\"id\": {spelled}")),
            FileIdBreak::NotMinted { file: stray }
        );
    }
}

/// **An import cut into a part takes its file with it**: the part mints
/// the file an id of its own, the names over it move with it, and the part
/// builds. Red if a split left a name spelling the other document's file.
#[test]
fn a_split_carries_the_file_and_renames_its_cells() {
    // A document's first edits mint the ids that the part's first do, so
    // something stands before the import.
    let (doc, _) = fixture::insert(empty("split"), import(NOTCHED));
    let (doc, node, shell, top) = opened_cube_in(doc);
    // The paint is on the import's body, which no placement places.
    let doc = edited(
        &doc,
        &DocEdit::ClearAppearance {
            body: doc.output(node, 0).unwrap(),
            name: top,
            kind: editor_core::appearance::AttrKind::Color,
        },
    );
    let (doc, placed) = fixture::place(doc, shell);
    let out = editor_core::split(
        &doc,
        &[node, shell, placed].into_iter().collect(),
        editor_core::DocumentId::derive("imported-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .unwrap_or_else(|e| panic!("splits: {e}"));
    let (there, opened) = (out.node_map[&node], out.node_map[&shell]);
    let was = file_id(&doc, node);
    assert_eq!(out.file_map[&was], file_id(&out.part, there));
    assert_ne!(out.file_map[&was], was);
    assert_eq!(faces_of(&eval(&out.part), opened), 11);
}

/// **A part's own ids may be ids of the document that it was cut from**,
/// for other files: three imports of one cube, the last two cut out, so the
/// part's first is under the id of the one that stays and its second under
/// the id of its first. Red if a name were carried through two ids, or if an
/// id that the part holds were taken for one that needs no carrying.
#[test]
fn a_split_whose_ids_collide_keeps_each_name_on_its_own_file() {
    let (doc, stays) = fixture::insert(empty("split"), import(CUBE));
    let (doc, a) = fixture::insert(doc, import(CUBE));
    let (doc, b) = fixture::insert(doc, import(CUBE));
    let (mut doc, ev, mut cut) = (doc.clone(), eval(&doc), vec![a, b]);
    for node in [a, b] {
        let top = face(&ev, node, stated_faces(CUBE)[0]);
        let (next, shell) = fixture::insert(
            doc,
            Node::Shell {
                thickness: len(0.125),
                open: opening(Operand::select(Operand::output(node, 0), vec![top])),
            },
        );
        let (next, placed) = fixture::place(next, shell);
        doc = next;
        cut.extend([shell, placed]);
    }
    let out = editor_core::split(
        &doc,
        &cut.iter().copied().collect(),
        editor_core::DocumentId::derive("two-of-three"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
    .unwrap_or_else(|e| panic!("splits: {e}"));
    let file = |node| file_id(&doc, node);
    assert_eq!(
        (out.file_map[&file(a)], out.file_map[&file(b)]),
        (file(stays), file(a)),
        "the premise: the part mints the ids that the document did"
    );
    let ev = eval(&out.part);
    for (node, shell) in [(a, cut[2]), (b, cut[4])] {
        let (node, shell) = (out.node_map[&node], out.node_map[&shell]);
        assert_eq!(faces_of(&ev, shell), 11, "{:?}", ev.node_error(shell));
        let of_its_file = names(&ev, node, EntityKind::Face);
        assert!(
            (of_its_file.iter()).all(|n| said_cell(n).file == file_id(&out.part, node)),
            "{of_its_file:?}"
        );
    }
}

/// **A name of a file that a later node brings is refused by that**, and
/// not as a name of a file that is gone: a cut carries each node in order,
/// and such a file is not in the part yet.
#[test]
fn a_name_of_a_file_that_comes_later_refuses_a_split_by_the_order() {
    let (doc, node, shell, top) = opened_cube();
    let (doc, later) = fixture::insert(doc, import(CUBE));
    let (doc, placed) = fixture::place(doc, shell);
    let mut name = top.clone();
    let RoleSeg::Imported(cell) = &mut name.path[0] else {
        panic!("an imported cell: {name:?}")
    };
    cell.file = file_id(&doc, later);
    let doc = edited(
        &doc,
        &DocEdit::Rebind {
            body: doc.output(node, 0),
            from: top,
            to: name.clone(),
        },
    );
    let split = editor_core::split(
        &doc,
        &[node, shell, later, placed].into_iter().collect(),
        editor_core::DocumentId::derive("imported-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    );
    match split {
        Err(editor_core::SplitError::PartEdit { error }) => assert!(
            matches!(&*error, EditError::DeclareNamesMissingNode { name: said } if *said.name() == name),
            "{error:?}"
        ),
        other => panic!("expected DeclareNamesMissingNode, got {other:?}"),
    }
}

/// **A name of a file that was replaced crosses neither a split nor an
/// inline**: no carried import holds the file, so its map has no id for it,
/// and each refuses by the name and the file.
#[test]
fn a_name_of_a_replaced_file_refuses_a_split_and_an_inline() {
    use crate::fixture::resolver::{PartStore, with_resolver};
    let (doc, node, shell, top) = opened_cube();
    let was = file_id(&doc, node);
    let (doc, placed) = fixture::place(doc, shell);
    let doc = edited(
        &doc,
        &DocEdit::ReplaceImportFile {
            node,
            file: File::new(CUBE),
        },
    );
    let split = editor_core::split(
        &doc,
        &[node, shell, placed].into_iter().collect(),
        editor_core::DocumentId::derive("imported-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    );
    match split {
        Err(editor_core::SplitError::NameOnReplacedFile { name, file }) => {
            assert_eq!((name.name(), file), (&top, was));
        }
        other => panic!("expected NameOnReplacedFile, got {other:?}"),
    }

    let mut store = PartStore::default();
    let doc_ref = store.insert(fixture::assemble_world_copies(doc), Tol::witness());
    let (host, instance) = fixture::insert_pinned(
        empty("host"),
        fixture::mated_instance(doc_ref),
        &with_resolver(store.clone()),
    );
    let inlined = editor_core::inline(
        &host,
        instance,
        &(std::sync::Arc::new(store) as std::sync::Arc<dyn editor_core::PartResolver>),
        Tol::witness(),
    );
    match inlined {
        Err(editor_core::InlineError::NameOnReplacedFile { name, file }) => {
            assert_eq!((name.name(), file), (&top, was));
        }
        other => panic!("expected NameOnReplacedFile, got {other:?}"),
    }
}

// ---- What is done to its names. ----

/// **An instance marks the names of an imported body as any other's**
/// (names README, N1): under the mark stands the part's own name, in the
/// part's file id. The host answers for no id there, so it paints such a
/// name and is saved, whether or not it minted the same id itself; its own
/// file, replaced, strands its own names and none of the part's; and an
/// inline gives the file an id of the host's. Red if the file of a marked
/// name were read as the host's.
#[test]
fn an_instances_copy_of_an_imported_cell_is_named_under_its_mark() {
    use crate::fixture::resolver::{PartStore, with_resolver};
    let whole = |doc| {
        let (doc, node) = fixture::insert(doc, import(CUBE));
        let (doc, _) = fixture::place(doc, node);
        (doc, node)
    };
    let paint = |doc: &ProfileDoc, at, name: &StableName| DocEdit::SetAppearance {
        body: doc.output(at, 0).unwrap(),
        name: name.clone(),
        attr: Attr::Color(Rgba8::opaque(200, 30, 30)),
    };
    let (part, there) = whole(empty("part"));
    let theirs = face(&eval(&part), there, stated_faces(CUBE)[0]);
    let file = file_id(&part, there);
    let mut store = PartStore::default();
    let doc_ref = store.insert(fixture::assemble_world_copies(part), Tol::witness());
    let opts = with_resolver(store.clone());
    let instance = |doc| fixture::insert_pinned(doc, fixture::mated_instance(doc_ref), &opts);

    // A host that minted no such file, and one whose own first import is
    // under the very id that the part's is.
    let (bare, at) = instance(empty("host"));
    let (held, own) = fixture::insert(empty("host"), import(CUBE));
    assert_eq!(
        file_id(&held, own),
        file,
        "the premise: one id, two documents"
    );
    let (held, beside) = instance(held);

    for (doc, at, mints) in [(bare, at, false), (held, beside, true)] {
        assert_eq!(doc.mint().has_file(file), mints);
        let ev = fixture::run(&doc, &opts);
        let marked = PlacedPart { instance: at }.marked(theirs.clone());
        let faces = names(&ev, at, EntityKind::Face);
        assert_eq!(faces.len(), 6);
        assert!(faces.contains(&marked), "{faces:?}");

        let painted = edited(&doc, &paint(&doc, at, &marked));
        let text = save(&painted, Tol::witness()).expect("saves");
        assert_eq!(load(&text, Tol::witness()).expect("loads"), painted);
        if mints {
            let replaced = apply(
                &edited(&painted, &paint(&painted, own, &theirs)),
                &DocEdit::ReplaceImportFile {
                    node: own,
                    file: File::new(NOTCHED),
                },
                Tol::witness(),
            )
            .expect("replaces");
            let stranded: Vec<_> = (replaced.maintenance.iter())
                .map(|m| match m {
                    Maintenance::StrandedAppearance { name, took, .. } => (name.name(), *took),
                    other => panic!("only the host's own paint strands, got {other:?}"),
                })
                .collect();
            assert_eq!(stranded, [(&theirs, Took::File)]);
        }

        let store = std::sync::Arc::new(store.clone());
        let inlined = editor_core::inline(
            &painted,
            at,
            &(store as std::sync::Arc<dyn editor_core::PartResolver>),
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("inlines: {e}"));
        let here = inlined.node_map[&there];
        assert_eq!(inlined.file_map[&file], file_id(&inlined.doc, here));
        assert_ne!(inlined.file_map[&file], file);
        let painted: Vec<_> = (inlined.doc.appearance().keys())
            .map(|key| (key.name.node, said_cell(&key.name).file))
            .collect();
        assert_eq!(painted, [(here, inlined.file_map[&file])]);
    }
}

/// **An inline leaves a host's own files as they are**, in a name that holds
/// a cell of the host's and one of the part's: an edge where a cut by the
/// host's import meets the instance. The part's takes its new id, and the edge
/// has that name still. Red if the host's file were given another id.
#[test]
fn an_inline_keeps_the_hosts_own_file_in_a_name_that_holds_both() {
    use crate::fixture::resolver::{PartStore, with_resolver};
    let (part, there) = fixture::insert(empty("part"), import(CUBE));
    let (part, _) = fixture::place(part, there);
    let theirs = file_id(&part, there);
    let mut store = PartStore::default();
    let doc_ref = store.insert(fixture::assemble_world_copies(part), Tol::witness());
    let opts = with_resolver(store.clone());
    let (doc, at) = fixture::insert_pinned(empty("host"), fixture::mated_instance(doc_ref), &opts);
    let (doc, own) = fixture::insert(doc, import(CUBE));
    let ours = file_id(&doc, own);
    let (doc, tool) =
        fixture::in_world(doc, own, &editor_core::test_support::shift([0.5, 0.5, 0.5]));
    let (doc, cut) = fixture::insert(
        doc,
        Node::Subtract {
            from: at.into(),
            tool: tool.into(),
        },
    );
    let both = |ev: &_, files: [FileId; 2]| {
        names(ev, cut, EntityKind::Edge).into_iter().find(|name| {
            let text = serde_json::to_string(name).expect("encodes");
            (files.iter()).all(|f| text.contains(&serde_json::to_string(f).expect("encodes")))
        })
    };
    let ev = fixture::run(&doc, &opts);
    let met = both(&ev, [ours, theirs]).expect("an edge where the two meet");
    let (doc, rounded) = fixture::insert(
        doc,
        Node::Fillet {
            radius: len(0.0625),
            selection: Operand::select(Operand::output(cut, 0), vec![met]),
        },
    );
    let out = editor_core::inline(
        &doc,
        at,
        &(std::sync::Arc::new(store) as std::sync::Arc<dyn editor_core::PartResolver>),
        Tol::witness(),
    )
    .unwrap_or_else(|e| panic!("inlines: {e}"));
    assert_eq!(file_id(&out.doc, own), ours);
    let ev = eval(&out.doc);
    assert!(both(&ev, [ours, out.file_map[&theirs]]).is_some());
    // The fillet finds its edge by the name that the inline wrote.
    assert!(faces_of(&ev, rounded) > faces_of(&ev, cut));
}

/// **An imported face or edge that an operation divides is a parent like any
/// other** (names README, N2): each part is its name with what tells the part,
/// the walls that bound a face's and the ends of an edge's, and no part has
/// the name that the whole had. Red if a part's name lost the entity of the
/// file, or the whole's name stayed on one.
#[test]
fn a_part_of_an_imported_cell_says_which_it_is() {
    let (doc, node) = fixture::insert(empty("divided"), import(CUBE));
    let slot = fixture::desc(vec![vec![
        (0.375, -1.0),
        (0.625, -1.0),
        (0.625, 2.0),
        (0.375, 2.0),
    ]]);
    let (doc, slot) = fixture::insert(doc, Node::Profile(slot));
    let (doc, slot) = fixture::insert(
        doc,
        Node::Extrude {
            profile: slot.into(),
            distance: len(2.0),
            slide: editor_core::straight(),
        },
    );
    let (doc, slot) = fixture::slid(doc, node, slot, [0.0, 0.0, 0.5]);
    let (doc, cut) = fixture::insert(
        doc,
        Node::Subtract {
            from: node.into(),
            tool: slot.into(),
        },
    );
    let ev = eval(&doc);
    for (kind, divided) in [(EntityKind::Face, 1), (EntityKind::Edge, 2)] {
        let kept = names(&ev, cut, kind);
        let mut parts = std::collections::BTreeMap::<StableName, usize>::new();
        for name in &kept {
            if let [whole @ RoleSeg::Imported(_), RoleSeg::Fragment(told)] = name.path.as_slice() {
                assert!(
                    match kind {
                        EntityKind::Face =>
                            matches!(told, Qualifier::Borders(walls) if walls.len() == 1),
                        _ => matches!(told, Qualifier::Ends(ends) if ends.len() == 2),
                    },
                    "{name:?}"
                );
                let mut of = name.clone();
                of.path = vec![whole.clone()];
                *parts.entry(of).or_default() += 1;
            }
        }
        assert_eq!(
            parts.values().copied().collect::<Vec<_>>(),
            vec![2; divided]
        );
        let was = names(&ev, node, kind);
        for whole in parts.keys() {
            assert!(was.contains(whole), "{whole:?}");
            assert!(!kept.contains(whole), "{whole:?} is on a part");
        }
    }
}
