//! **A shell that opens faces says how its walls end beside them**
//! (`crates/geom-brep/README.md`, O4 *Opened*), in the document as at the
//! kernel's door: the mode is stored with the faces, one edit writes both,
//! a file with no mode refuses with what to write, and a mode that is not
//! built refuses by name. Where a flat wall has no one place to end, the
//! refusal names the wall and the opened face as the document does.

#![allow(clippy::expect_used, clippy::panic, clippy::result_large_err)]

use crate::corpus::{MassPin, body_of, cup};
use crate::fixture::{self, len};
use editor_core::names::EntityKind;
use editor_core::persist::{PersistError, load, save};
use editor_core::resolve::apply_with_names;
use editor_core::test_support::evaluate;
use editor_core::{
    CancelToken, DocEdit, EditError, EvalOptions, Evaluation, Node, NodeErrorKind, Operand,
    ProfileDoc, RecipeNodeId, RoleSeg, ShellOpen, SiteName, StableName, apply,
};
use geom_core::Tol;
use topo::{Opening, OpeningMode, ShellError};

/// The cup, its blank and its shell.
fn scene() -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let d = cup::document();
    let blank = (d.doc.ids().iter().copied())
        .find(|&id| matches!(d.doc.node(id), Some(Node::Extrude { .. })))
        .expect("the cup's blank");
    (d.doc, blank, d.result.expect("the cup's shell"))
}

fn run(doc: &ProfileDoc, prior: Option<&Evaluation<f64>>) -> Evaluation<f64> {
    let opts = EvalOptions::default();
    evaluate(doc, prior, &CancelToken::new(), &opts, Tol::witness())
}

fn write(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    open: ShellOpen<editor_core::Formula>,
) -> ProfileDoc {
    try_write(doc, node, open).expect("the edit applies")
}

fn try_write(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    open: ShellOpen<editor_core::Formula>,
) -> Result<ProfileDoc, EditError> {
    let edit = DocEdit::SetShellOpen {
        node,
        open,
        fresh: Vec::new(),
    };
    apply(doc, &edit, Tol::witness()).map(|applied| applied.doc)
}

/// `shell` in `mode`, over the faces it opens in `doc`.
fn in_mode(doc: &ProfileDoc, shell: RecipeNodeId, mode: OpeningMode) -> ProfileDoc {
    let faces = opened(doc, shell).faces;
    let open = ShellOpen::Faces(Opening {
        faces: Operand::Var(faces),
        mode,
    });
    write(doc, shell, open)
}

fn opened(doc: &ProfileDoc, shell: RecipeNodeId) -> Opening<editor_core::VarId> {
    match doc.node(shell) {
        Some(Node::Shell { open, .. }) => open.opening().expect("an opened shell").clone(),
        other => panic!("a shell, got {other:?}"),
    }
}

/// The mode `shell` refused as not built, in `ev`.
fn not_built(ev: &Evaluation<f64>, shell: RecipeNodeId) -> OpeningMode {
    let error = fixture::own_failure(ev, shell).expect("the shell refuses");
    match &error.kind {
        NodeErrorKind::Shell { error: refusal, .. } => match **refusal {
            ShellError::ModeNotBuilt { mode } => mode,
            ref other => panic!("the mode's refusal, got {other:?}"),
        },
        other => panic!("the shell's refusal, got {other:?}"),
    }
}

fn faces_of(ev: &Evaluation<f64>, node: RecipeNodeId) -> Vec<StableName> {
    let table = ev.table_at(node).expect("a value");
    let mut names: Vec<_> = (table.iter())
        .map(|(name, _)| name.clone())
        .filter(|name| name.kind == EntityKind::Face)
        .collect();
    names.sort();
    names
}

fn assert_mass(ev: &Evaluation<f64>, node: RecipeNodeId, pin: MassPin) {
    let body = topo::Body::clone(&body_of(ev, node));
    let tol = Tol::witness();
    let mass = topo::mass_properties(
        &topo::test_support::finished("the shell", body, tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .expect("mass properties");
    assert_eq!(mass.enclosure.volume, pin.volume);
}

/// **The mode is an edit like any other**: written, it asks the shell
/// again rather than serving the body it had, keeps the faces the shell
/// reads, and written back gives the same body under the same names. The
/// document before the edit is untouched, which is what an undo returns to.
#[test]
fn a_mode_written_asks_the_shell_again_and_back_gives_the_same_body() {
    let (doc, _, shell) = scene();
    let flat = run(&doc, None);
    let square = in_mode(&doc, shell, OpeningMode::SquareToWall);
    assert_eq!(opened(&doc, shell).mode, OpeningMode::Flat);
    assert_eq!(opened(&square, shell).mode, OpeningMode::SquareToWall);
    assert_eq!(opened(&square, shell).faces, opened(&doc, shell).faces);
    assert!(!square.bit_eq(&doc));

    // The cup's walls are upright, so the two modes end them alike.
    let at_square = run(&square, Some(&flat));
    assert_eq!(faces_of(&at_square, shell), faces_of(&flat, shell));
    assert_mass(&at_square, shell, cup::closed_forms(cup::L, cup::H, cup::T));
    assert_ne!(
        at_square.value(shell).expect("built").content_key,
        flat.value(shell).expect("built").content_key
    );
    // A value is not served to another mode, and neither is a failure.
    let mitred = in_mode(&square, shell, OpeningMode::Mitred);
    let at_mitred = run(&mitred, Some(&at_square));
    assert_eq!(not_built(&at_mitred, shell), OpeningMode::Mitred);

    let back = in_mode(&mitred, shell, OpeningMode::Flat);
    assert!(back.bit_eq(&doc));
    let again = run(&back, Some(&at_mitred));
    assert_eq!(faces_of(&again, shell), faces_of(&flat, shell));
    assert_eq!(
        again.value(shell).expect("built").content_key,
        flat.value(shell).expect("built").content_key
    );
    assert_mass(&again, shell, cup::closed_forms(cup::L, cup::H, cup::T));
}

/// **One edit opens and closes a shell**: closed, it has no rim, a key of
/// its own and the names of the blank's faces the opened one also carries;
/// opened again, the rim has the name it had.
#[test]
fn a_shell_closed_and_opened_again_has_the_names_it_had() {
    let (doc, blank, shell) = scene();
    let before = run(&doc, None);
    let closed = write(&doc, shell, ShellOpen::authored(blank, None));
    let sealed = run(&closed, Some(&before));
    assert_mass(&sealed, shell, cup::sealed_forms(cup::L, cup::H, cup::T));
    let key = |ev: &Evaluation<f64>| ev.value(shell).expect("built").content_key;
    assert_ne!(key(&sealed), key(&before));

    let is_rim = |name: &StableName| matches!(name.path.as_slice(), [RoleSeg::Rim(_), ..]);
    let (with, without) = (faces_of(&before, shell), faces_of(&sealed, shell));
    assert!(with.iter().any(is_rim) && !without.iter().any(is_rim));
    for name in with.iter().filter(|name| !is_rim(name)) {
        assert!(without.contains(name), "{name:?} is lost with the opening");
    }

    let open = Opening::of([cup::top(blank)], OpeningMode::Flat);
    let opened = write(&closed, shell, ShellOpen::authored(blank, Some(open)));
    assert_eq!(faces_of(&run(&opened, Some(&sealed)), shell), with);
}

/// **An unbuilt mode refuses before anything is read**: a face name that
/// resolves to nothing, or a wall that is none, is not what a mitred shell
/// says. The words name the mode asked and the one to ask instead.
#[test]
fn a_mode_not_built_refuses_before_the_faces_and_the_wall_are_read() {
    let (doc, blank, shell) = scene();
    let ghost = fixture::fname(blank, RoleSeg::Cap(editor_core::CapEnd::End));
    let ghost = StableName {
        path: vec![RoleSeg::Inner(ghost.into())],
        ..cup::top(blank)
    };
    for mode in OpeningMode::ALL.into_iter().filter(|mode| !mode.is_built()) {
        let open = Opening::of([ghost.clone()], mode);
        let (doc, wrong) = fixture::insert(doc.clone(), Node::shell(blank, len(-1.0), Some(open)));
        let ev = run(&doc, None);
        assert_eq!(not_built(&ev, wrong), mode);
        assert!(ev.value(shell).is_some(), "the flat one beside it stands");
        let said = fixture::own_failure(&ev, wrong)
            .expect("refused")
            .kind
            .to_string();
        assert!(
            said.contains(mode.word()) && said.contains("square"),
            "{said}"
        );
    }
}

/// **Only a shell takes the edit**, and an opening of no faces is no
/// selection a door admits.
#[test]
fn the_edit_refuses_what_is_no_shell_and_an_opening_of_nothing() {
    let (doc, blank, shell) = scene();
    let refused = try_write(&doc, blank, ShellOpen::authored(blank, None)).err();
    assert!(
        matches!(refused, Some(EditError::SetShellOpenOnNonShell { .. })),
        "{refused:?}"
    );
    let nothing = ShellOpen::Faces(Opening {
        faces: Operand::select(blank, Vec::new()),
        mode: OpeningMode::Flat,
    });
    let refused = try_write(&doc, shell, nothing).err();
    assert!(
        matches!(
            refused,
            Some(EditError::SelectionShape {
                fault: editor_core::SelectionFault::Count { .. },
                ..
            })
        ),
        "{refused:?}"
    );
}

/// **Every shape round-trips**, in each mode, and closed.
#[test]
fn every_mode_and_the_closed_shell_round_trip() {
    let (doc, blank, shell) = scene();
    let mut docs: Vec<_> = (OpeningMode::ALL.into_iter())
        .map(|mode| in_mode(&doc, shell, mode))
        .collect();
    docs.push(write(&doc, shell, ShellOpen::authored(blank, None)));
    for doc in docs {
        let text = save(&doc, Tol::witness()).expect("saves");
        assert!(load(&text, Tol::witness()).expect("loads").bit_eq(&doc));
    }
}

/// **A file that says no mode refuses, and says what to write**: the read
/// alone, as a shell was saved before it had one, and an opening whose mode
/// is missing. Written as told, it loads.
#[test]
fn a_file_with_no_mode_refuses_with_what_to_write() {
    let (doc, _, _) = scene();
    let text = save(&doc, Tol::witness()).expect("saves");
    let at = text.find("\"open\"").expect("the shell reaches the wire");
    let start = at + text[at..].find('{').expect("a map");
    let end = start + {
        let inner = text[start..].find('}').expect("the opening's end") + 1;
        inner + text[start + inner..].find('}').expect("the map's end") + 1
    };
    let stored = &text[start..end];
    let faces = stored.split("\"faces\": ").nth(1).expect("the faces");
    let faces = faces.split(',').next().expect("the read");
    let holding = |open: &str| format!("{}{open}{}", &text[..start], &text[end..]);

    let said = |open: &str| match load(&holding(open), Tol::witness()) {
        Err(PersistError::Unreadable { detail, .. }) => detail,
        other => panic!("{open} must refuse to load, got {other:?}"),
    };
    let bare = said(faces);
    let told = format!("{{\"Faces\": {{\"faces\": {faces}, \"mode\": \"flat\"}}}}");
    assert!(bare.contains(&told), "{bare}");
    let missing = said(&format!("{{\"Faces\": {{\"faces\": {faces}}}}}"));
    assert!(missing.contains("\"mode\": \"flat\""), "{missing}");
    let unknown = said(&format!(
        "{{\"Faces\": {{\"faces\": {faces}, \"mode\": \"round\"}}}}"
    ));
    assert!(
        OpeningMode::ALL
            .iter()
            .all(|mode| unknown.contains(mode.word())),
        "{unknown}"
    );

    let loaded = load(&holding(&told), Tol::witness()).expect("written as told, it loads");
    assert!(loaded.bit_eq(&doc));
}

/// **A closed shell saved before a shell said how its walls end**: it is
/// the read of a selection of no names. Done as told, all of it, the file
/// loads as the closed shell it was.
#[test]
fn a_closed_shell_with_no_mode_loads_once_written_as_told() {
    use serde_json::{Value, json};
    /// Runs `write` on each value under `key`, at any depth.
    fn each(value: &mut Value, key: &str, write: &mut impl FnMut(&mut Value)) {
        match value {
            Value::Object(map) => {
                if let Some(found) = map.get_mut(key) {
                    write(found);
                }
                map.values_mut().for_each(|value| each(value, key, write));
            }
            Value::Array(list) => list.iter_mut().for_each(|value| each(value, key, write)),
            _ => {}
        }
    }
    let (doc, blank, shell) = scene();
    let text = save(&doc, Tol::witness()).expect("saves");
    let (head, body) = text.split_at(text.find("\n{").expect("the body") + 1);
    let body: Value = serde_json::from_str(body).expect("the body is JSON");
    let load = |body: &Value| load(&format!("{head}{body:#}\n"), Tol::witness());
    assert!(load(&body).expect("loads").bit_eq(&doc), "the harness");

    let mut old = body;
    let mut faces = Value::Null;
    each(&mut old, "open", &mut |open| {
        faces = open["Faces"]["faces"].take();
        *open = faces.clone();
    });
    let read = faces.as_str().expect("the read of the faces").to_owned();
    let mut hollowed = Value::Null;
    each(&mut old, "vars", &mut |vars| {
        let select = &mut vars[&read]["def"]["Select"];
        select["names"] = json!([]);
        hollowed = select["body"].clone();
    });
    let Err(PersistError::Unreadable { detail, .. }) = load(&old) else {
        panic!("a file with no mode refuses to load")
    };
    assert!(
        detail.contains(&format!(
            "Where the entry {faces} of \"vars\" holds no \"names\", the shell is closed: write \
             \"open\": {{\"Closed\": {{\"target\": …}}}} with the \"body\" of that entry, and \
             delete the entry"
        )),
        "{detail}"
    );

    let mut told = old;
    each(&mut told, "open", &mut |open| {
        *open = json!({ "Closed": { "target": hollowed } });
    });
    each(&mut told, "vars", &mut |vars| {
        vars.as_object_mut()
            .expect("the variables")
            .remove(&read)
            .expect("the entry");
    });
    let loaded = load(&told).expect("written as told, it loads");
    let closed = write(&doc, shell, ShellOpen::authored(blank, None));
    let stated = |doc: &ProfileDoc| run(doc, None).value(shell).expect("built").content_key;
    assert_eq!(stated(&loaded), stated(&closed));
}

/// **The mode crosses a split and an inline**, each of the three.
#[test]
fn a_split_and_an_inline_keep_each_mode() {
    use crate::fixture::resolver::PartStore;
    let (doc, _, shell) = scene();
    let cut = doc.ids().iter().copied().collect();
    let doc = fixture::place(doc, shell).0;
    let modes = |doc: &ProfileDoc| -> Vec<OpeningMode> {
        let open = |id: &RecipeNodeId| match doc.node(*id) {
            Some(Node::Shell { open, .. }) => open.opening().map(|open| open.mode),
            _ => None,
        };
        doc.ids().iter().filter_map(open).collect()
    };
    for mode in OpeningMode::ALL {
        let doc = in_mode(&doc, shell, mode);
        let id = editor_core::DocumentId::derive("the cup's part");
        let out = fixture::split_world(&doc, &cut, id, Tol::witness(), None).expect("splits");
        assert_eq!(
            (modes(&out.part), modes(&out.remainder)),
            (vec![mode], vec![])
        );
        let mut store = PartStore::default();
        store.insert(out.part.clone(), Tol::witness());
        let store: std::sync::Arc<dyn editor_core::PartResolver> = std::sync::Arc::new(store);
        let back = editor_core::inline(&out.remainder, out.instance, &store, Tol::witness())
            .expect("inlines");
        assert_eq!(modes(&back.doc), [mode]);
    }
}

/// **The faces an edit opens are checked against the bodies as they
/// stand**, as an insert's are.
#[test]
fn a_face_that_is_not_there_refuses_the_edit() {
    let (doc, blank, shell) = scene();
    let ev = run(&doc, None);
    let ghost = StableName {
        path: vec![RoleSeg::Inner(cup::top(blank).into())],
        ..cup::top(blank)
    };
    let written = |name: &StableName| {
        let open = Opening::of([name.clone()], OpeningMode::Flat);
        let edit = DocEdit::SetShellOpen {
            node: shell,
            open: ShellOpen::authored(blank, Some(open)),
            fresh: Vec::new(),
        };
        apply_with_names(&doc, &edit, &ev, Tol::witness()).map(|_| ())
    };
    assert_eq!(written(&cup::top(blank)), Ok(()));
    assert_eq!(
        written(&ghost),
        Err(EditError::NameUnresolvedInEvaluation {
            name: doc.spoken_name(&ghost)
        })
    );
}

/// **A shell opened on what is built from it is the node the refusal
/// names**, whichever node of the loop it is.
#[test]
fn a_shell_made_to_read_itself_is_named() {
    let (doc, blank, first) = scene();
    let (doc, second) = fixture::insert(doc, Node::shell(first, len(0.01), None));
    let (doc, third) = fixture::insert(doc, Node::shell(blank, len(0.01), None));
    for (doc, node, onto) in [
        (doc.clone(), first, second),
        (
            write(&doc, first, ShellOpen::authored(third, None)),
            third,
            second,
        ),
    ] {
        match try_write(&doc, node, ShellOpen::authored(onto, None)) {
            Err(EditError::WouldCycle { at }) => assert_eq!(at.id(), node),
            other => panic!("a loop refuses, got {other:?}"),
        }
    }
}

/// **A wall with no one place to end is said by the document's names**, and
/// the opened face as well: the blank with one upright edge round, opened
/// at each face in turn, refuses at the two that the round runs into, at the
/// round, and at no other.
#[test]
fn a_wall_with_no_flat_end_is_named_with_the_opened_face() {
    let (doc, blank, _) = scene();
    let upright = fixture::prism_edges(&doc, blank, 4)
        .into_iter()
        .find(|edge| matches!(edge.path.as_slice(), [RoleSeg::LateralEdge(_)]))
        .expect("an upright edge");
    let (doc, round) = fixture::insert(doc, Node::fillet(blank, len(0.1), vec![upright]));
    let ev = run(&doc, None);
    let mut refused = 0;
    for opened in faces_of(&ev, round) {
        let open = Opening::of([opened.clone()], OpeningMode::Flat);
        let (doc, shell) = fixture::insert(doc.clone(), Node::shell(round, len(0.05), Some(open)));
        let ev = run(&doc, None);
        let Some(error) = fixture::own_failure(&ev, shell) else {
            continue;
        };
        refused += 1;
        assert!(
            matches!(&error.kind, NodeErrorKind::Shell { error, .. }
                if matches!(**error, ShellError::NoFlatEnd { why: topo::NoFlatEnd::Smooth, .. })),
            "{:?}",
            error.kind
        );
        let named: Vec<_> = (error.kind.site().iter())
            .map(|entry| match &entry.cited {
                SiteName::Named(name) => name.clone(),
                other => panic!("a face of the operand is named, got {other:?}"),
            })
            .collect();
        let [wall, face] = &named[..] else {
            panic!("the wall and the opened face, got {named:?}")
        };
        assert!(*face == opened && *wall != opened);
        let said = error.kind.to_string();
        let words = [
            "the shell op refused: the wall of ",
            " has no one place to end flat in ",
            ", which is open and runs smoothly into it. ",
        ];
        assert!(words.iter().all(|words| said.contains(words)), "{said}");
        assert!(!said.contains("FaceKey") && !said.contains("v1)"), "{said}");
    }
    assert_eq!(refused, 3, "the round and its two neighbours");
}
