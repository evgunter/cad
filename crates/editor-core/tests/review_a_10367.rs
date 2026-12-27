//! **Shared ids make no difference** (review A of PR 10367): a host saved
//! from its part's file mints the part's ids, and one that minted
//! something first mints none of them. Every door should do the same to
//! both. Each row is one document, in a host of each kind where the two
//! differ.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/editor-core/src/appearance.rs",
    "crates/editor-core/src/continuation.rs",
    "crates/editor-core/src/doc.rs",
    "crates/editor-core/src/edit.rs",
    "crates/editor-core/src/refactor.rs",
    "crates/editor-core/src/persist/",
    "crates/editor-core/tests/fixture/",
];

use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, ang, insert, len, on_frame, place, square};
use editor_core::appearance::{Attr, Rgba8};
use editor_core::{
    BodyRead, CapEnd, DocEdit, DocRef, DocumentId, EntityKind, EvalOptions, Maintenance, Node,
    Operand, OperandSlot, PartResolver, ProfileDoc, ProfileProgram, RecipeNodeId, Recording,
    RoleSeg, SlotId, SlotValue, StableName, Stop, Took, VarDecl, VarName, continuation, inline,
    persist, split,
};
use geom_core::Tol;
use std::sync::Arc;

type Edit = DocEdit<ProfileProgram>;

/// An empty document; `apart`, one that minted ids no part here does.
fn empty(id: &str, apart: bool) -> ProfileDoc {
    let doc = ProfileDoc::empty(DocumentId::derive(id), Tol::witness());
    if !apart {
        return doc;
    }
    let name = VarName::from_static("apart");
    let doc = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: VarDecl::defined(ang(0.7)),
        },
    )
    .0;
    fixture::step(doc, DocEdit::DeleteVar { var: name.into() }).0
}

/// `doc` with a placed block, and its extrude.
fn block(doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, 0.5)],
    );
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    (place(doc, body).0, body)
}

/// A host with a block and a copy of a block: the host, its extrude, the
/// copy, and the options that find the part.
fn host(apart: bool) -> (ProfileDoc, RecipeNodeId, RecipeNodeId, EvalOptions) {
    let mut store = PartStore::new();
    let part = store.insert(block(empty("pin", false)).0, Tol::witness());
    let (doc, plate) = block(empty("host", apart));
    let (doc, copy) = insert(doc, fixture::mated_instance(part));
    let doc = fixture::assemble_world_copies(doc);
    (doc, plate, copy, with_resolver(store))
}

/// The first name of `at`'s body with a segment `is` answers to, whatever
/// carries it.
fn named(
    doc: &ProfileDoc,
    opts: &EvalOptions,
    at: RecipeNodeId,
    is: impl Fn(&RoleSeg) -> bool,
) -> StableName {
    let run = fixture::run(doc, opts);
    let found = run
        .table_at(at)
        .unwrap()
        .iter()
        .map(|(name, _)| name.clone())
        .find(|name| is(&name.path[0]));
    found.expect("the entity is drawn")
}

fn end_cap(doc: &ProfileDoc, opts: &EvalOptions, at: RecipeNodeId) -> StableName {
    named(doc, opts, at, |seg| {
        matches!(seg, RoleSeg::Cap(CapEnd::End, _))
    })
}

fn upright(doc: &ProfileDoc, opts: &EvalOptions, at: RecipeNodeId) -> StableName {
    named(doc, opts, at, |seg| matches!(seg, RoleSeg::LateralEdge(_)))
}

fn painted(doc: ProfileDoc, at: RecipeNodeId, name: StableName) -> ProfileDoc {
    let paint: Edit = DocEdit::SetAppearance {
        body: doc.output(at, 0).unwrap(),
        name,
        attr: Attr::Color(Rgba8::opaque(9, 8, 7)),
    };
    fixture::step(doc, paint).0
}

fn rounded(doc: ProfileDoc, on: RecipeNodeId, name: StableName) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(Operand::output(on, 0), vec![name]),
        },
    )
}

/// `doc` saved and opened, or why not.
fn reopened(doc: &ProfileDoc) -> Result<ProfileDoc, String> {
    let text = persist::save(doc, Tol::witness()).map_err(|e| format!("save: {e}"))?;
    persist::load(&text, Tol::witness()).map_err(|e| format!("load: {e}"))
}

/// Whether each paint `doc` holds is found, in a fresh run.
fn paint_is_found(doc: &ProfileDoc, opts: &EvalOptions) -> bool {
    doc.appearance().keys().count() > 0 && fixture::run(doc, opts).appearance.losses.is_empty()
}

/// **A painted copy is deleted, and the document still saves**: the
/// paint stays, stranded, spelled in the part's ids. Red if the load
/// door, which `save` asks too, takes the name for one of the host's once
/// no instance is left to say whose it is.
fn a_document_saves_once_its_painted_copy_is_deleted(apart: bool) {
    let (doc, _, copy, opts) = host(apart);
    let cap = end_cap(&doc, &opts, copy);
    let doc = painted(doc, copy, cap);
    reopened(&doc).expect("the premise: it saves with the copy");
    let doc = fixture::step(doc, DocEdit::DeleteNode { id: copy }).0;
    assert_eq!(reopened(&doc).map(drop), Ok(()));
}

#[test]
fn a_document_saves_once_its_painted_copy_is_deleted_ids_shared() {
    a_document_saves_once_its_painted_copy_is_deleted(false);
}

#[test]
fn a_document_saves_once_its_painted_copy_is_deleted_ids_apart() {
    a_document_saves_once_its_painted_copy_is_deleted(true);
}

/// **The viewer's Delete of a copy whose edge a feature rounds through
/// the product** goes through: with ids shared it does. Red if the
/// hand-over's own edit is refused for a step "this document never
/// minted".
fn a_copy_rounded_through_the_product_is_deleted(apart: bool) {
    let (doc, _, copy, opts) = host(apart);
    let product = doc.ids().into_iter().next_back().unwrap();
    let of_the_copy = doc.output(copy, 0).unwrap();
    let edge = named(&doc, &opts, product, |seg| {
        matches!(seg, RoleSeg::From { read, of }
            if *read == of_the_copy && of.kind == EntityKind::Edge)
    });
    let (doc, _) = rounded(doc, product, edge);
    let plan = continuation::splice(&doc, copy).unwrap().unwrap();
    let mut run = Recording::start(&doc, Tol::witness());
    assert_eq!(plan.apply(&mut run).map_err(|e| e.to_string()), Ok(()));
    assert_eq!(reopened(&run.finish().unwrap().doc).map(drop), Ok(()));
}

#[test]
fn a_copy_rounded_through_the_product_is_deleted_ids_shared() {
    a_copy_rounded_through_the_product_is_deleted(false);
}

#[test]
fn a_copy_rounded_through_the_product_is_deleted_ids_apart() {
    a_copy_rounded_through_the_product_is_deleted(true);
}

/// **The same through a union**: the host's block and the copy stand
/// apart and are united, and an edge the union carries from the copy is
/// rounded. Red as the row above.
fn a_copy_rounded_through_a_union_is_deleted(apart: bool) {
    let mut store = PartStore::new();
    let part = store.insert(block(empty("pin", false)).0, Tol::witness());
    let (doc, plate) = block(empty("host", apart));
    let at = editor_core::test_support::shift([4.0, 0.0, 0.0]);
    let (doc, stood) = fixture::in_world(doc, plate, &at);
    let (doc, copy) = insert(doc, fixture::mated_instance(part));
    let (doc, union) = insert(
        doc,
        Node::Union {
            members: editor_core::Bodies::spelled(vec![stood.into(), copy.into()]),
        },
    );
    let opts = with_resolver(store);
    let of_the_copy = doc.output(copy, 0).unwrap();
    let edge = named(&doc, &opts, union, |seg| {
        matches!(seg, RoleSeg::From { read, of }
            if *read == of_the_copy && of.kind == EntityKind::Edge)
    });
    let (doc, _) = rounded(doc, union, edge);
    let plan = continuation::splice(&doc, copy).unwrap().unwrap();
    let mut run = Recording::start(&doc, Tol::witness());
    assert_eq!(plan.apply(&mut run).map_err(|e| e.to_string()), Ok(()));
    assert_eq!(reopened(&run.finish().unwrap().doc).map(drop), Ok(()));
}

#[test]
fn a_copy_rounded_through_a_union_is_deleted_ids_shared() {
    a_copy_rounded_through_a_union_is_deleted(false);
}

#[test]
fn a_copy_rounded_through_a_union_is_deleted_ids_apart() {
    a_copy_rounded_through_a_union_is_deleted(true);
}

/// **An inline of an assembly keeps the paint its part put on a copy of
/// its own**, whose name is a third document's. Red if the part's paint
/// is read through the splice's maps without asking whose the name is:
/// ids shared, it lands on another feature and is lost; ids apart, the
/// inline is refused.
fn an_inline_keeps_the_paint_on_a_copy_in_the_part(apart: bool) {
    let mut store = PartStore::new();
    let pin = store.insert(block(empty("pin", false)).0, Tol::witness());
    let opts = with_resolver(store.clone());
    let (asm, held) = insert(
        block(empty("assembly", apart)).0,
        fixture::mated_instance(pin),
    );
    let cap = end_cap(&asm, &opts, held);
    let asm = fixture::assemble_world_copies(painted(asm, held, cap));
    assert!(paint_is_found(&asm, &opts), "the premise");
    let asm: DocRef = store.insert(asm, Tol::witness());
    let (doc, copy) = insert(empty("host", false), fixture::mated_instance(asm));
    let opts = with_resolver(store.clone());
    let resolver = Arc::new(store) as Arc<dyn PartResolver>;
    let done = inline(&doc, copy, &resolver, Tol::witness())
        .map_err(|e| e.to_string())
        .expect("inlined");
    assert!(paint_is_found(&done.doc, &opts), "the paint is lost");
}

#[test]
fn an_inline_keeps_the_paint_on_a_copy_in_the_part_ids_shared() {
    an_inline_keeps_the_paint_on_a_copy_in_the_part(false);
}

#[test]
fn an_inline_keeps_the_paint_on_a_copy_in_the_part_ids_apart() {
    an_inline_keeps_the_paint_on_a_copy_in_the_part(true);
}

/// **A body is split out from under a painted mirror of it**: the paint
/// stays on the mirror, which now reads the instance's copy. Red if the
/// repair is an unsited `Rebind`, which takes no part's name.
fn a_split_keeps_the_paint_on_a_mirror_of_the_cut(apart: bool) {
    let (doc, body) = block(empty("host", apart));
    let plane = fixture::plane_on(&doc, body, [2.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let (doc, image) = insert(
        doc,
        Node::Mirror {
            body: Operand::output(body, 0).into(),
            plane,
        },
    );
    let cap = end_cap(&doc, &EvalOptions::default(), image);
    let doc = painted(doc, image, cap);
    let mut cut = std::collections::BTreeSet::from([body]);
    cut.extend(doc.upstream(body));
    let cut = fixture::with_placements(&doc, &cut);
    let done = split(
        &doc,
        &cut,
        DocumentId::derive("cut"),
        Tol::witness(),
        None,
        &Stop::default(),
    )
    .map_err(|e| e.to_string())
    .expect("split");
    let mut store = PartStore::new();
    store.insert(done.part, Tol::witness());
    assert!(paint_is_found(&done.remainder, &with_resolver(store)));
}

#[test]
fn a_split_keeps_the_paint_on_a_mirror_of_the_cut_ids_shared() {
    a_split_keeps_the_paint_on_a_mirror_of_the_cut(false);
}

#[test]
fn a_split_keeps_the_paint_on_a_mirror_of_the_cut_ids_apart() {
    a_split_keeps_the_paint_on_a_mirror_of_the_cut(true);
}

/// **A re-point's notices are what the evaluation then says**: a
/// placement read the host's block, a fillet and a paint its copy, and
/// the placement is handed the part's copy, or the other way. Red if a
/// notice says the fillet refuses and it builds, or it fails unsaid.
fn a_repoint_says_what_it_strands(apart: bool, onto_the_copy: bool) {
    let (doc, plate, copy, opts) = host(apart);
    let reads = match onto_the_copy {
        true => (plate, copy),
        false => (copy, plate),
    };
    a_repoint_is_said(doc, reads, &opts);
}

/// A placement of `from` with a fillet on an edge of it, handed `to`:
/// whether the edit says the fillet's edge strands is whether it fails.
/// Where the host's name is now read in the copy, only the part can say
/// whether it has one alike, so the notice is given and says that.
fn a_repoint_is_said(
    doc: ProfileDoc,
    (from, to): (RecipeNodeId, RecipeNodeId),
    opts: &EvalOptions,
) {
    let (doc, stood) = insert(
        doc,
        fixture::stood(BodyRead::plain(Operand::output(from, 0))),
    );
    let edge = upright(&doc, opts, stood);
    let (doc, fillet) = rounded(doc, stood, edge);
    let applied = doc
        .apply(
            &DocEdit::SetParam {
                node: stood,
                slot: SlotId::Operand(OperandSlot::Source),
                value: SlotValue::from(Operand::source(BodyRead::plain(Operand::output(to, 0)))),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap();
    let took: Vec<Took> = applied
        .maintenance
        .iter()
        .filter_map(|m| match m {
            Maintenance::StrandedSelection { took, .. } => Some(*took),
            _ => None,
        })
        .collect();
    let failed = fixture::run(&applied.doc, opts)
        .node_error(fillet)
        .is_some();
    let into_a_part = matches!(doc.node(to), Some(Node::InstantiatePart { .. }));
    match into_a_part {
        true => assert_eq!(took, [Took::IntoPart], "said, and on what it hangs"),
        false => assert_eq!(!took.is_empty(), failed, "said stranded, and failed"),
    }
    assert_eq!(reopened(&applied.doc).map(drop), Ok(()));
}

#[test]
fn a_repoint_onto_a_copy_says_what_it_strands_ids_shared() {
    a_repoint_says_what_it_strands(false, true);
}

#[test]
fn a_repoint_onto_a_copy_says_what_it_strands_ids_apart() {
    a_repoint_says_what_it_strands(true, true);
}

#[test]
fn a_repoint_off_a_copy_says_what_it_strands_ids_shared() {
    a_repoint_says_what_it_strands(false, false);
}

#[test]
fn a_repoint_off_a_copy_says_what_it_strands_ids_apart() {
    a_repoint_says_what_it_strands(true, false);
}

/// **A split's crossing onto a copy inlines back**: the host's placement
/// rests on the copy, the copy is split out, and the new part's name for
/// the face is a third document's. Red if the inline reads the
/// crossing's inner name through the splice's maps without asking whose
/// it is.
fn a_crossing_onto_a_copy_inlines(apart: bool) {
    let mut store = PartStore::new();
    let pin = store.insert(block(empty("pin", false)).0, Tol::witness());
    let (doc, copy) = insert(empty("host", apart), fixture::mated_instance(pin));
    let (doc, plate) = block(doc);
    let (doc, stood) = insert(
        doc,
        fixture::stood(BodyRead::plain(Operand::output(plate, 0))),
    );
    let opts = with_resolver(store.clone());
    let sited = |at: RecipeNodeId, end: CapEnd| {
        let name = named(
            &doc,
            &opts,
            at,
            |seg| matches!(seg, RoleSeg::Cap(cap, _) if *cap == end),
        );
        editor_core::SitedFace::new(at, editor_core::FaceName::new(name).unwrap())
    };
    let rest = fixture::rest(sited(plate, CapEnd::Start), sited(copy, CapEnd::End));
    let doc = fixture::constrain_at(doc.clone(), stood, rest).0;
    let done = split(
        &doc,
        &std::collections::BTreeSet::from([copy]),
        DocumentId::derive("cut"),
        Tol::witness(),
        Some(&(Arc::new(store.clone()) as Arc<dyn PartResolver>)),
        &Stop::default(),
    )
    .map_err(|e| e.to_string())
    .expect("split");
    let Some(Node::InstantiatePart { interface, .. }) = done.remainder.node(done.instance) else {
        panic!("an instance")
    };
    assert_eq!(
        interface.crossings.len(),
        1,
        "the premise: the rest crosses"
    );
    store.insert(done.part, Tol::witness());
    let resolver = Arc::new(store) as Arc<dyn PartResolver>;
    let back = inline(&done.remainder, done.instance, &resolver, Tol::witness());
    assert_eq!(back.map(drop).map_err(|e| e.to_string()), Ok(()));
}

#[test]
fn a_crossing_onto_a_copy_inlines_ids_shared() {
    a_crossing_onto_a_copy_inlines(false);
}

#[test]
fn a_crossing_onto_a_copy_inlines_ids_apart() {
    a_crossing_onto_a_copy_inlines(true);
}

/// **An unsited `Rebind` moves the host's paint and leaves the copy's**,
/// spelled alike where ids are shared. Red if the store's keys are moved
/// by spelling alone.
fn an_unsited_rebind_leaves_a_copys_paint(apart: bool) {
    let (doc, plate, copy, opts) = host(apart);
    let start = named(&doc, &opts, plate, |seg| {
        matches!(seg, RoleSeg::Cap(CapEnd::Start, _))
    });
    let (of_plate, of_copy) = (end_cap(&doc, &opts, plate), end_cap(&doc, &opts, copy));
    let doc = painted(painted(doc, plate, of_plate.clone()), copy, of_copy.clone());
    let rebind: Edit = DocEdit::Rebind {
        body: None,
        from: of_plate,
        to: start.clone(),
    };
    let doc = fixture::step(doc, rebind).0;
    let held: Vec<_> = doc
        .appearance()
        .keys()
        .map(|key| (doc.operation_of(key.at).unwrap(), key.name.clone()))
        .collect();
    assert_eq!(held.len(), 2);
    assert!(held.contains(&(plate, start)), "{held:?}");
    assert!(held.contains(&(copy, of_copy)), "{held:?}");
}

#[test]
fn an_unsited_rebind_leaves_a_copys_paint_ids_shared() {
    an_unsited_rebind_leaves_a_copys_paint(false);
}

#[test]
fn an_unsited_rebind_leaves_a_copys_paint_ids_apart() {
    an_unsited_rebind_leaves_a_copys_paint(true);
}

/// **A paint on a copy is found though the host's feature of the same id
/// does not build.** Red if the paint asks that feature's standing.
#[test]
fn a_copys_paint_outlives_a_failed_feature_of_the_hosts() {
    let mut store = PartStore::new();
    let part = store.insert(block(empty("pin", false)).0, Tol::witness());
    let (doc, plate) = block(empty("host", false));
    let (doc, copy) = insert(doc, fixture::mated_instance(part));
    let doc = fixture::assemble_world_copies(doc);
    let opts = with_resolver(store);
    let cap = end_cap(&doc, &opts, copy);
    assert_eq!(cap.node, plate, "the premise: the ids collide");
    let doc = painted(doc, copy, cap);
    let flat: Edit = DocEdit::SetParam {
        node: plate,
        slot: SlotId::Distance,
        value: SlotValue::Formula(len(0.0)),
        fresh: Vec::new(),
    };
    let doc = fixture::step(doc, flat).0;
    assert!(
        fixture::run(&doc, &opts).node_error(plate).is_some(),
        "the premise"
    );
    assert!(paint_is_found(&doc, &opts), "the copy's paint is lost");
}

/// **The host's block goes from the product, and a fillet the product
/// carries from a copy is not said stranded**: the delete hands the
/// fillet to what is left. Red if the re-point reads the part's id in
/// the name as the block's.
#[test]
fn a_member_deleted_strands_no_feature_on_a_copy() {
    let mut store = PartStore::new();
    let part = store.insert(block(empty("pin", false)).0, Tol::witness());
    let (doc, plate) = block(empty("host", false));
    let (doc, copy) = insert(doc, fixture::mated_instance(part));
    let doc = fixture::assemble_world_copies(doc);
    let opts = with_resolver(store);
    let product = doc.ids().into_iter().next_back().unwrap();
    let of_the_copy = doc.output(copy, 0).unwrap();
    let edge = named(&doc, &opts, product, |seg| {
        matches!(seg, RoleSeg::From { read, of }
            if *read == of_the_copy && of.kind == EntityKind::Edge)
    });
    let (doc, fillet) = rounded(doc, product, edge);
    let plan = continuation::splice(&doc, plate).unwrap().unwrap();
    let mut run = Recording::start(&doc, Tol::witness());
    plan.apply(&mut run).unwrap();
    let done = run.finish().unwrap();
    let said = done
        .maintenance
        .iter()
        .any(|m| matches!(m, Maintenance::StrandedSelection { .. }));
    let failed = fixture::run(&done.doc, &opts).node_error(fillet).is_some();
    assert_eq!((said, failed), (false, false));
}
