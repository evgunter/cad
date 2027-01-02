//! **An inline and a flatten keep every pick of the copy they replace**:
//! each named body, each measure and the product say after either verb
//! what they said before it, and the document saves and loads, whichever
//! step of a pick's path the copy is, and whether a seat, a definition,
//! the product or nothing reads the pick.
//!
//! An id says nothing of its document. Two documents hold one id where one
//! goes on from the other
//! ([`a_step_of_a_nested_part_is_not_the_outer_parts`]): there a step read
//! in the wrong document's ids is a step of another body, and not one that
//! is missing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, fname, len, on_frame, square, step};
use editor_core::appearance::{Attr, Rgba8};
use editor_core::{
    Bodies, BodyRead, CapEnd, DocEdit, FlattenError, InlineError, MeasurePrimitive, Node, Operand,
    OperandSlot, PartResolver, ProfileDoc, RecipeNodeId, RoleSeg, StableName, ValuePayload,
    VarDecl, VarId, VarKind, VarName,
};
use geom_core::Tol;
use std::sync::Arc;

type Edit = DocEdit<editor_core::ProfileProgram>;

pub(crate) fn out(doc: &ProfileDoc, id: RecipeNodeId) -> VarId {
    doc.output(id, 0).expect("an output")
}

/// `node` inserted, and the product left as it is.
pub(crate) fn insert(
    doc: ProfileDoc,
    node: editor_core::AuthoredNode,
) -> (ProfileDoc, RecipeNodeId) {
    let edit = Edit::InsertNode {
        node: Box::new(node),
        fresh: Vec::new(),
    };
    let (doc, id) = step(doc, edit);
    (doc, id.expect("an insert mints"))
}

fn block(doc: ProfileDoc, half: f64, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, half)],
    );
    let node = Node::Extrude {
        profile: profile.into(),
        distance: len(height),
        slide: editor_core::straight(),
    };
    insert(doc, node)
}

fn shift(by: [f64; 3]) -> geom_core::RigidMotion<f64> {
    let by = geom_core::Vec3::new(by[0], by[1], by[2]);
    geom_core::RigidMotion::translation(by).expect("a slide")
}

/// The copy of `body` in the world, slid by `by`.
fn at(doc: ProfileDoc, body: impl Into<Operand>, by: [f64; 3]) -> (ProfileDoc, VarId) {
    let moves = editor_core::test_support::moves_at(&shift(by));
    let bundle = editor_core::Placed::of(&doc, Vec::new(), moves).bundle();
    let node = fixture::place_node(&doc, BodyRead::plain(body.into()), bundle);
    let (doc, id) = insert(doc, node);
    let copy = out(&doc, id);
    (doc, copy)
}

fn assemble(doc: ProfileDoc, of: Vec<Operand>) -> (ProfileDoc, VarId) {
    let members = Bodies::spelled(of.into_iter().map(BodyRead::plain).collect());
    let (doc, id) = insert(doc, Node::Assemble { members });
    let whole = out(&doc, id);
    (doc, whole)
}

fn product(doc: ProfileDoc, read: impl Into<Operand>) -> ProfileDoc {
    let product = Some(read.into());
    step(doc, Edit::SetProduct { product }).0
}

fn rename(doc: ProfileDoc, var: VarId, name: &str) -> ProfileDoc {
    let name = Some(VarName::new(name).expect("a name"));
    let var = var.into();
    step(doc, Edit::RenameVar { var, name }).0
}

fn delete(doc: ProfileDoc, id: RecipeNodeId) -> ProfileDoc {
    step(doc, Edit::DeleteNode { id }).0
}

/// The pick `read` under the name `name`, which nothing reads yet.
pub(crate) fn named(doc: ProfileDoc, read: Operand, name: &str) -> (ProfileDoc, VarId) {
    let (doc, seat) = at(doc, read, [0.0; 3]);
    let seat = doc.operation_of(seat).expect("a placement");
    let source = doc.copied_read(seat).expect("a placement's source");
    let pick = doc.source(source).expect("a source").read;
    (delete(rename(doc, pick, name), seat), pick)
}

pub(crate) fn source(doc: ProfileDoc, name: &str, read: VarId) -> (ProfileDoc, VarId) {
    let declare = Edit::DeclareVar {
        name: VarName::new(name).expect("a name"),
        def: VarDecl::Source(BodyRead::plain(Operand::Var(read))),
    };
    let doc = step(doc, declare).0;
    let var = doc.var_named(name).expect("just declared");
    (doc, var)
}

pub(crate) fn pick(copy: VarId, of: &[VarId]) -> Operand {
    Operand::pick(copy, of.to_vec())
}

fn cap(doc: &ProfileDoc, node: RecipeNodeId) -> StableName {
    fixture::cap_ref(doc, node, CapEnd::End).name
}

fn foot(doc: &ProfileDoc, node: RecipeNodeId) -> StableName {
    fixture::cap_ref(doc, node, CapEnd::Start).name
}

/// The faces that `read` selects, opened.
fn opened(read: Operand) -> editor_core::ShellOpen<editor_core::Formula> {
    let mode = topo::OpeningMode::Flat;
    editor_core::ShellOpen::Faces(topo::Opening { faces: read, mode })
}

/// The gap from `body`'s `face` up to a lid far above it.
fn gap(doc: ProfileDoc, body: impl Into<Operand>, face: StableName) -> (ProfileDoc, RecipeNodeId) {
    let (doc, lid) = block(doc, 0.1, 0.5);
    let (doc, above) = at(doc, lid, [0.0, 0.0, 40.0]);
    let foot = foot(&doc, lid);
    let refs = vec![
        Operand::select(body.into(), vec![face]),
        Operand::select(Operand::Var(above), vec![foot]),
    ];
    fixture::measure_node(&doc, MeasurePrimitive::Gap { outer: 0, inner: 1 }, refs)
}

/// The selection of `body`'s `face`, named `Top`, which nothing reads.
fn unread_selection(doc: ProfileDoc, body: Operand, face: StableName) -> (ProfileDoc, VarId) {
    let (doc, measure) = gap(doc, body, face);
    let top = first_read(&doc, measure);
    (delete(rename(doc, top, "Top"), measure), top)
}

/// The variable `node` reads first.
fn first_read(doc: &ProfileDoc, node: RecipeNodeId) -> VarId {
    doc.node(node).expect("live").operand_rows()[0].1
}

/// A part whose product lists the world copies `b` of a bolt and `q` of a
/// plate.
struct Part {
    doc: ProfileDoc,
    bolt: RecipeNodeId,
    /// The bolt's end cap.
    top: StableName,
    b: VarId,
    q: VarId,
}

fn part(label: &str) -> Part {
    let (doc, bolt) = block(ProfileDoc::empty_derived(label, Tol::witness()), 0.2, 1.0);
    let (doc, plate) = block(doc, 0.5, 0.25);
    let (doc, b) = at(doc, bolt, [0.0; 3]);
    let (doc, q) = at(doc, plate, [2.0, 0.0, 0.0]);
    let (doc, whole) = assemble(doc, vec![b.into(), q.into()]);
    Part {
        top: cap(&doc, bolt),
        doc: product(doc, whole),
        bolt,
        b,
        q,
    }
}

impl Part {
    /// The bolt's end cap as the part's product names it.
    fn whole_cap(&self) -> StableName {
        let whole = self.doc.product().expect("a product");
        let list = self.doc.operation_of(whole).expect("a list");
        let of = self.top.clone().into();
        fname(list, RoleSeg::From { read: self.b, of })
    }
}

/// A document whose product is its instance of a part.
struct Host {
    doc: ProfileDoc,
    store: PartStore,
    doc_ref: editor_core::DocRef,
    h: RecipeNodeId,
    c: VarId,
}

fn host(label: &str, mut store: PartStore, part: &ProfileDoc) -> Host {
    let doc_ref = store.insert(part.clone(), Tol::witness());
    let doc = ProfileDoc::empty_derived(label, Tol::witness());
    let (doc, _) = block(doc, 0.2, 1.0);
    let (doc, h) = insert(doc, fixture::mated_instance(doc_ref));
    let c = out(&doc, h);
    Host {
        doc: product(doc, c),
        store,
        doc_ref,
        h,
        c,
    }
}

impl Host {
    /// `name`, of the part, as the instance's copy has it.
    fn of(&self, name: StableName) -> StableName {
        fixture::marked(self.h, name)
    }
}

fn bolted(label: &str) -> (Part, Host) {
    let part = part(&format!("{label}-part"));
    let host = host(label, PartStore::default(), &part.doc);
    (part, host)
}

/// The corners of a body's box, and how many points it has.
fn extent(body: &topo::Body<f64>) -> String {
    let points = crate::p2_gauges::points(body);
    let mut corners = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    for p in &points {
        for i in 0..3 {
            corners[0][i] = corners[0][i].min(p[i]);
            corners[1][i] = corners[1][i].max(p[i]);
        }
    }
    // Adding zero folds the two signs of it.
    let rounded = corners.map(|c| c.map(|x| (x * 1e6).round() / 1e6 + 0.0));
    format!("{rounded:?} of {} points", points.len())
}

/// The names `doc` holds.
fn names(doc: &ProfileDoc) -> Vec<String> {
    let mut names: Vec<String> = (doc.vars().keys())
        .filter_map(|&var| Some(doc.var_name(var)?.as_str().to_owned()))
        .collect();
    names.sort();
    names
}

fn space(doc: ProfileDoc) -> (ProfileDoc, VarId) {
    let (doc, id) = insert(doc, Node::Space);
    let space = out(&doc, id);
    (doc, space)
}

/// `body` copied into `space`, slid by `by`; the identity as written where
/// `by` is `None`.
pub(crate) fn into(
    doc: ProfileDoc,
    body: impl Into<Operand>,
    space: VarId,
    by: Option<[f64; 3]>,
) -> (ProfileDoc, VarId) {
    let bundle = match by {
        None => editor_core::stand().bundle(),
        Some(by) => {
            let moves = editor_core::test_support::moves_at(&shift(by));
            editor_core::Placed::of(&doc, Vec::new(), moves).bundle()
        }
    };
    let (doc, id) = insert(
        doc,
        Node::place(BodyRead::plain(body.into()), Operand::Var(space), bundle),
    );
    let copy = out(&doc, id);
    (doc, copy)
}

pub(crate) fn union(doc: ProfileDoc, of: Vec<Operand>) -> (ProfileDoc, RecipeNodeId) {
    let members = Bodies::spelled(of.into_iter().map(BodyRead::plain).collect());
    insert(doc, Node::Union { members })
}

/// `name` painted on `body`.
fn paint(doc: ProfileDoc, body: VarId, name: StableName) -> ProfileDoc {
    let attr = Attr::Color(Rgba8::opaque(9, 8, 7));
    step(doc, Edit::SetAppearance { body, name, attr }).0
}

/// **What `doc` says**, asked of nodes put in for it: its measures, where
/// each painted face is, and each face, plane, set of edges or of faces and
/// body that one of `names` is of, and its product. `doc` saves, and loads
/// as itself. What says nothing is said so.
fn tells(doc: &ProfileDoc, store: &PartStore, names: &[String]) -> Vec<String> {
    let text = editor_core::save(doc, Tol::witness()).unwrap_or_else(|e| panic!("saves: {e}"));
    let back = editor_core::load(&text, Tol::witness()).unwrap_or_else(|e| panic!("loads: {e}"));
    assert!(back.bit_eq(doc), "loads as itself");
    let mut shown = doc.clone();
    let mut bodies = Vec::new();
    let mut faces: Vec<(String, Operand, MeasurePrimitive<u32>)> = Vec::new();
    let gap = MeasurePrimitive::Gap { outer: 0, inner: 1 };
    for (key, record) in doc.appearance() {
        let read = Operand::select(Operand::Var(key.at), vec![key.name.clone()]);
        let paint: Vec<_> = record.attrs.values().collect();
        faces.push((format!("paint {paint:?}"), read, gap));
    }
    for name in names {
        let var = doc
            .var_named(name)
            .unwrap_or_else(|| panic!("{name} is gone"));
        let read = Operand::Var(var);
        let small = || len(0.02);
        let node = match doc.var(var).unwrap().kind() {
            VarKind::Body => {
                let copy;
                (shown, copy) = at(shown, read, [0.0; 3]);
                bodies.push((name.clone(), shown.operation_of(copy).unwrap()));
                continue;
            }
            VarKind::Face => {
                faces.push((format!("face {name}"), read, gap));
                continue;
            }
            VarKind::Plane => {
                let distance = MeasurePrimitive::Distance { a: 0, b: 1 };
                faces.push((format!("plane {name}"), read, distance));
                continue;
            }
            VarKind::Edges => Node::Fillet {
                radius: small(),
                selection: read,
            },
            VarKind::Faces => Node::Shell {
                thickness: small(),
                open: opened(read),
            },
            _ => continue,
        };
        let id;
        (shown, id) = insert(shown, node);
        bodies.push((format!("what {name} selects, worked,"), id));
    }
    faces.sort_by(|a, b| a.0.cmp(&b.0));
    let mut asked = Vec::new();
    for (what, read, primitive) in faces {
        let (with, lid) = block(shown, 0.1, 0.5);
        let space = with.operand_space(&read).expect("it is somewhere");
        let (with, above) = into(with, lid, space, Some([0.0, 0.0, 40.0]));
        // A plane is measured to a corner of the lid, and a face to its foot.
        let foot = match primitive {
            MeasurePrimitive::Distance { .. } => {
                fixture::cap_vertex(lid, CapEnd::Start, fixture::vpiece(&with, lid, 0, 0))
            }
            _ => foot(&with, lid),
        };
        let refs = vec![read, Operand::select(Operand::Var(above), vec![foot])];
        let (with, id) = fixture::measure_node(&with, primitive, refs);
        shown = with;
        asked.push((what, id));
    }
    let ev = fixture::run(&shown, &with_resolver(store.clone()));
    let refusal = |id| match ev.node_error(id) {
        Some(error) => format!("REFUSED: {}", error.kind),
        None => "NOWHERE".to_owned(),
    };
    let value = |id| match ev.value(id).map(|v| &v.payload) {
        Some(ValuePayload::Measure { value, .. }) => format!("{value:.6}"),
        _ => refusal(id),
    };
    let mut said = Vec::new();
    for id in doc.ids() {
        if ev.node_error(id).is_some() {
            said.push(refusal(id));
        } else if matches!(doc.node(id), Some(Node::Measure { .. })) {
            said.push(format!("a measure of {}", value(id)));
        }
    }
    said.sort();
    said.extend((asked.into_iter()).map(|(what, id)| format!("{what} at {}", value(id))));
    bodies.sort();
    for (what, id) in bodies {
        let at = match ev.value(id) {
            Some(_) => extent(&crate::p2_gauges::body_of(&ev, id)),
            None => refusal(id),
        };
        said.push(format!("{what} at {at}"));
    }
    let whole = fixture::product_in_world(&shown, &ev, Tol::witness()).expect("gathers");
    let whole = topo::test_support::finished("product", whole, Tol::witness());
    said.push(format!("the product at {}", extent(&whole)));
    said
}

/// `after`, which `edits` made of `doc`, tells all that `doc` does, beside
/// what a part brought, and nothing in it refuses; and the edits make it
/// again of `doc` and of `doc` saved and loaded.
#[track_caller]
fn compared(what: &str, doc: &ProfileDoc, after: &ProfileDoc, edits: &[Edit], store: &PartStore) {
    let names = names(doc);
    let before = tells(doc, store, &names);
    let sound = |line: &String| !line.contains("REFUSED") && !line.contains("NOWHERE");
    assert!(before.iter().all(sound), "{what}: the premise: {before:#?}");
    let told = tells(after, store, &names);
    assert!(told.iter().all(sound), "{what}: {told:#?}");
    let mut rest = told.clone();
    for line in &before {
        let Some(at) = rest.iter().position(|held| held == line) else {
            panic!("{what}: {line} is lost: {told:#?}");
        };
        rest.remove(at);
    }
    let text = editor_core::save(doc, Tol::witness()).expect("saves");
    let loaded = editor_core::load(&text, Tol::witness()).expect("loads");
    for from in [doc.clone(), loaded] {
        let again = edits.iter().fold(from, |doc, edit| {
            let applied = editor_core::apply(&doc, edit, Tol::witness());
            applied.expect("replays").doc
        });
        assert!(again.bit_eq(after), "{what}: replayed");
    }
}

/// `h` of `doc` inlined, and nothing it says changed.
#[track_caller]
fn inlined(doc: &ProfileDoc, h: RecipeNodeId, store: &PartStore) -> editor_core::InlineOutcome {
    let resolver: Arc<dyn PartResolver> = Arc::new(store.clone());
    let given = doc.clone();
    let after = editor_core::inline(doc, h, &resolver, Tol::witness())
        .unwrap_or_else(|e| panic!("inline: {e}"));
    assert!(given.bit_eq(doc));
    compared("inlined", doc, &after.doc, &after.edits, store);
    after
}

/// `placement` of `doc` flattened, and nothing it says changed.
#[track_caller]
fn flattened(doc: &ProfileDoc, placement: RecipeNodeId, store: &PartStore) -> ProfileDoc {
    let after = editor_core::flatten(doc, placement, Tol::witness())
        .unwrap_or_else(|e| panic!("flatten: {e}"));
    compared("flattened", doc, &after.doc, &after.edits, store);
    after.doc
}

/// `host.h` inlined into `doc`, and that flattened, with nothing `doc` says
/// changed by either.
#[track_caller]
fn kept(doc: &ProfileDoc, host: &Host) -> [ProfileDoc; 2] {
    let inlined = inlined(doc, host.h, &host.store);
    let flat = flattened(&inlined.doc, inlined.placement, &host.store);
    [inlined.doc, flat]
}

/// A new space `n` holding a list `m` of a low bolt `b` and a high post
/// `q`, and `x`, a copy of the list slid within `n`.
pub(crate) struct Scene {
    pub(crate) doc: ProfileDoc,
    pub(crate) bolt: RecipeNodeId,
    /// The end caps of the bolt and of the post.
    pub(crate) top: StableName,
    pub(crate) post_top: StableName,
    pub(crate) n: VarId,
    pub(crate) b: VarId,
    pub(crate) q: VarId,
    pub(crate) m: VarId,
    pub(crate) x: VarId,
}

pub(crate) fn scene(label: &str) -> Scene {
    let (doc, bolt) = block(ProfileDoc::empty_derived(label, Tol::witness()), 0.2, 1.0);
    let (doc, post) = block(doc, 0.5, 3.0);
    let (doc, n) = space(doc);
    let (doc, b) = into(doc, bolt, n, Some([0.0; 3]));
    let (doc, q) = into(doc, post, n, Some([2.0, 0.0, 0.0]));
    let (doc, m) = assemble(doc, vec![b.into(), q.into()]);
    let (doc, x) = into(doc, m, n, Some([0.0, 0.0, 5.0]));
    Scene {
        top: cap(&doc, bolt),
        post_top: cap(&doc, post),
        doc,
        bolt,
        n,
        b,
        q,
        m,
        x,
    }
}

fn from(at: RecipeNodeId, read: VarId, of: StableName) -> StableName {
    fname(
        at,
        RoleSeg::From {
            read,
            of: of.into(),
        },
    )
}

pub(crate) fn side_block(
    doc: ProfileDoc,
    height: f64,
    x: f64,
) -> (ProfileDoc, VarId, RecipeNodeId) {
    let (doc, y) = block(doc, 0.3, height);
    let (doc, copy) = at(doc, y, [x, 0.0, 0.0]);
    (doc, copy, y)
}

#[test]
fn a_named_pick_that_nothing_reads_is_kept() {
    let (part, host) = bolted("pick-unread");
    let (doc, _) = named(host.doc.clone(), pick(host.c, &[part.b]), "P");
    kept(&doc, &host);
}

/// The product, a seat, a source and two selections read the one pick.
#[test]
fn a_named_pick_is_kept_for_every_kind_of_reader() {
    let (part, host) = bolted("pick-readers");
    let (doc, p) = named(host.doc.clone(), pick(host.c, &[part.b]), "P");
    let (doc, s) = source(doc, "S", p);
    let (doc, _) = at(doc, s, [5.0, 0.0, 0.0]);
    let (doc, _) = at(doc, p, [9.0, 0.0, 0.0]);
    let (doc, _) = gap(doc, p, host.of(part.top.clone()));
    let (doc, _) = gap(doc, s, host.of(part.top.clone()));
    for after in kept(&product(doc, p), &host) {
        let read = after.source(after.var_named("S").unwrap()).unwrap().read;
        assert_eq!(Some(read), after.var_named("P"), "S reads P");
        assert_eq!(after.product(), after.var_named("P"), "so does the product");
    }
}

/// A placement's own source, the product and a selection each read a pick
/// written in place.
#[test]
fn a_pick_written_in_place_is_kept_at_every_seat() {
    let (part, host) = bolted("pick-in-place");
    let (doc, _) = at(host.doc.clone(), pick(host.c, &[part.b]), [5.0, 0.0, 0.0]);
    let (doc, _) = gap(doc, pick(host.c, &[part.b]), host.of(part.top.clone()));
    kept(&product(doc, pick(host.c, &[part.q])), &host);
}

/// Sources over the copy keep their links, and a pick through them the
/// piece it names.
#[test]
fn a_pick_through_a_chain_of_sources_is_kept() {
    let (part, host) = bolted("pick-sources");
    let (doc, s1) = source(host.doc.clone(), "S1", host.c);
    let (doc, s2) = source(doc, "S2", s1);
    let (doc, r) = at(doc, pick(s2, &[part.b]), [5.0, 0.0, 0.0]);
    for after in kept(&product(doc, r), &host) {
        let read = after.source(after.var_named("S2").unwrap()).unwrap().read;
        assert_eq!(Some(read), after.var_named("S1"), "S2 reads S1");
    }
}

/// The instance is a step of the path, and the step after it the part's:
/// a copy of a list that holds the instance, by one pick and by a pick of
/// a named pick.
#[test]
fn a_pick_whose_path_passes_through_the_instance_is_kept() {
    let (part, host) = bolted("pick-through");
    let (doc, y) = block(host.doc.clone(), 0.3, 0.7);
    let (doc, y) = at(doc, y, [-3.0, 0.0, 0.0]);
    let (doc, list) = assemble(doc, vec![host.c.into(), y.into()]);
    let (doc, c2) = at(doc, list, [0.0, 7.0, 0.0]);
    let (doc, p) = named(doc, pick(c2, &[host.c]), "P");
    let (doc, _) = named(doc, pick(p, &[part.b]), "Bolt");
    let (doc, _) = named(doc, pick(c2, &[host.c, part.q]), "Plate");
    let (doc, _) = gap(doc, p, host.of(part.whole_cap()));
    let (doc, r) = at(doc, pick(c2, &[host.c, part.b]), [5.0, 0.0, 0.0]);
    kept(&product(doc, r), &host);
}

/// The instance's copy is copied again, so the first step of the path is
/// already the part's though the pick is not of the instance's copy.
#[test]
fn a_pick_of_a_copy_of_the_instances_copy_is_kept() {
    let (part, host) = bolted("pick-copy");
    let (doc, c2) = at(host.doc.clone(), host.c, [0.0, 7.0, 0.0]);
    let (doc, _) = named(doc, pick(c2, &[part.q]), "P");
    let (doc, _) = gap(doc, pick(c2, &[part.b]), host.of(part.top.clone()));
    let (doc, r) = at(doc, pick(c2, &[part.b]), [5.0, 0.0, 0.0]);
    kept(&product(doc, r), &host);
}

/// A pick of the instance's copy is a member of a list, and so a step of a
/// pick of a copy of that list: one written in place, and one named.
#[test]
fn a_pick_that_is_a_step_of_a_pick_is_kept() {
    let (part, host) = bolted("pick-member");
    let (doc, p) = named(host.doc.clone(), pick(host.c, &[part.q]), "P");
    let (doc, list) = assemble(doc, vec![pick(host.c, &[part.b]), p.into()]);
    let here = first_read(&doc, doc.operation_of(list).unwrap());
    let (doc, c2) = at(doc, list, [0.0, 7.0, 0.0]);
    let (doc, _) = named(doc, pick(c2, &[here]), "Here");
    let (doc, _) = named(doc, pick(c2, &[p]), "ByName");
    kept(&product(doc, c2), &host);
}

/// Two instances of one part: the other's picks stay its own.
#[test]
fn a_part_instanced_twice_keeps_the_other_instances_picks() {
    let (part, host) = bolted("pick-twice");
    let (doc, h2) = insert(host.doc.clone(), fixture::mated_instance(host.doc_ref));
    let c2 = out(&doc, h2);
    let (doc, _) = named(doc, pick(host.c, &[part.b]), "Bolt");
    let (doc, _) = named(doc, pick(c2, &[part.b]), "OtherBolt");
    let (doc, _) = named(doc, pick(c2, &[part.q]), "OtherPlate");
    let (doc, _) = gap(doc, host.c, host.of(part.whole_cap()));
    let (doc, _) = gap(doc, c2, fixture::marked(h2, part.whole_cap()));
    for after in kept(&doc, &host) {
        for name in ["OtherBolt", "OtherPlate"] {
            assert_eq!(after.var_named(name), doc.var_named(name), "{name}'s id");
        }
    }
}

/// A part that instances the bolted part, and lists its copy: a step in
/// that part's ids crosses as it is.
#[test]
fn a_pick_into_a_nested_part_is_kept() {
    let (part, mid) = bolted("pick-nested");
    let (doc, y) = block(mid.doc.clone(), 0.3, 0.7);
    let (doc, y) = at(doc, y, [-3.0, 0.0, 0.0]);
    let (doc, list) = assemble(doc, vec![mid.c.into(), y.into()]);
    let host = host("pick-nested-host", mid.store, &product(doc, list));
    let marked = |name: StableName| fixture::marked(mid.h, name);
    let (doc, p) = named(host.doc.clone(), pick(host.c, &[mid.c]), "P");
    let (doc, _) = gap(doc, p, host.of(marked(part.whole_cap())));
    let (doc, bolt) = named(doc, pick(host.c, &[mid.c, part.b]), "Bolt");
    let (doc, _) = gap(doc, bolt, host.of(marked(part.top.clone())));
    let (doc, _) = named(doc, pick(p, &[part.q]), "Plate");
    kept(&product(doc, p), &host);
}

/// The piece is itself an instance's copy, whose names the pick marks and
/// that copy holds bare: a union over the pick carries them in.
#[test]
fn a_name_carried_in_through_a_pick_is_kept() {
    let solo = ProfileDoc::empty_derived("pick-carried-solo", Tol::witness());
    let (solo, bolt) = block(solo, 0.2, 1.0);
    let top = cap(&solo, bolt);
    let (solo, whole) = at(solo, bolt, [0.0; 3]);
    let mid = host(
        "pick-carried-mid",
        PartStore::default(),
        &product(solo, whole),
    );
    let (doc, y) = block(mid.doc.clone(), 0.3, 0.7);
    let (doc, y) = at(doc, y, [-3.0, 0.0, 0.0]);
    let (doc, list) = assemble(doc, vec![mid.c.into(), y.into()]);
    let host = host("pick-carried", mid.store, &product(doc, list));
    let (doc, p) = named(host.doc.clone(), pick(host.c, &[mid.c]), "P");
    let (doc, post) = block(doc, 0.1, 3.0);
    let (doc, post) = at(doc, post, [0.0; 3]);
    let members = Bodies::spelled(vec![BodyRead::plain(p), BodyRead::plain(post)]);
    let (doc, union) = insert(doc, Node::Union { members });
    let of = host.of(fixture::marked(mid.h, top)).into();
    let (doc, _) = gap(doc, union, fname(union, RoleSeg::From { read: p, of }));
    kept(&product(doc, union), &host);
}

/// A list inside the part's list: a pick of the inner list is, flattened,
/// no pick at all, and a pick of that pick starts at its member.
#[test]
fn a_pick_of_a_list_within_the_list_is_kept() {
    let part = part("pick-inner-part");
    let pair = part.doc.product().unwrap();
    let (doc, y) = block(part.doc.clone(), 0.3, 0.7);
    let (doc, y) = at(doc, y, [-3.0, 0.0, 0.0]);
    let (doc, whole) = assemble(doc, vec![pair.into(), y.into()]);
    let host = host("pick-inner", PartStore::default(), &product(doc, whole));
    let (doc, p) = named(host.doc.clone(), pick(host.c, &[pair]), "Pair");
    let (doc, _) = named(doc, pick(host.c, &[pair, part.b]), "Bolt");
    let (doc, _) = at(doc, pick(p, &[part.q]), [5.0, 0.0, 0.0]);
    let (doc, _) = named(doc, pick(p, &[part.q]), "Plate");
    kept(&product(doc, p), &host);
}

/// The part's own picks cross with it, one that no node of it reads among
/// them, and so do the selections and the names that go through them.
#[test]
fn a_part_that_picks_is_inlined_with_its_picks() {
    let part = part("pick-of-part");
    let whole = part.doc.product().unwrap();
    let (doc, c) = at(part.doc.clone(), whole, [0.0, 3.0, 0.0]);
    let (doc, p) = named(doc, pick(c, &[part.b]), "P");
    let (doc, _) = source(doc, "S", p);
    let (doc, _) = named(doc, pick(c, &[part.q]), "Q");
    let (doc, _) = gap(doc, p, part.top.clone());
    let (doc, _) = gap(doc, pick(c, &[part.b]), part.top.clone());
    let (doc, y, _) = side_block(doc, 0.7, 0.0);
    let (doc, u) = union(doc, vec![pick(c, &[part.b]), y.into()]);
    let through = from(u, first_read(&doc, u), part.top.clone());
    let whole = out(&doc, u);
    let (doc, _) = gap(doc, whole, through);
    let (doc, x) = at(doc, p, [0.0; 3]);
    let inner = product(doc, x);
    let host = host("pick-of-part-host", PartStore::default(), &inner);
    let names = names(&inner);
    assert_eq!(names, ["P", "Q", "S"]);
    let before = tells(&inner, &host.store, &names);
    for after in kept(&host.doc, &host) {
        assert_eq!(tells(&after, &host.store, &names), before);
    }
}

/// A named pose and a named selection over the copy, each read by a node,
/// and a pose over a pick, which names the face as the whole copy does.
#[test]
fn a_named_pose_and_a_named_selection_over_the_copy_are_kept() {
    let (part, host) = bolted("pose-over-copy");
    let (doc, y) = block(host.doc.clone(), 0.3, 2.0);
    let (doc, y) = at(doc, y, [0.0; 3]);
    let split = |doc, tool: Operand| {
        let node = Node::Split {
            target: y.into(),
            tool: tool.into(),
        };
        insert(doc, node)
    };
    let tool = |doc: &ProfileDoc, split| {
        let rows = doc.node(split).unwrap().operand_rows();
        let is_tool = |&(slot, _): &(OperandSlot, VarId)| slot == OperandSlot::Tool;
        rows.into_iter().find(is_tool).unwrap().1
    };
    let face = Operand::select(host.c, vec![host.of(part.whole_cap())]);
    let (doc, first) = split(doc, fixture::plane(face));
    let level = tool(&doc, first);
    let (doc, second) = split(rename(doc, level, "Level"), Operand::Var(level));
    let face = Operand::select(pick(host.c, &[part.b]), vec![host.of(part.whole_cap())]);
    let (doc, _) = split(doc, fixture::plane(face));
    let (doc, measure) = gap(doc, pick(host.c, &[part.b]), host.of(part.top.clone()));
    let top = first_read(&doc, measure);
    let (doc, r) = at(
        rename(doc, top, "Top"),
        Operand::output(first, 0),
        [5.0, 0.0, 0.0],
    );
    for after in kept(&product(doc, r), &host) {
        let level = after.var_named("Level").expect("the pose is kept");
        assert_eq!([first, second].map(|s| tool(&after, s)), [level; 2]);
        assert_eq!(after.var_named("Top"), Some(first_read(&after, measure)));
    }
}

/// The instance rests on a face read through a pick written in place, by a
/// side of its own that is named: the new placement's bundle reads both as
/// the instance's did, and the name stays with the face of the copy.
#[test]
fn an_instance_mated_by_a_named_side_to_a_pick_is_kept() {
    let (part, host) = bolted("pick-mated");
    let (doc, y) = block(host.doc.clone(), 0.3, 0.7);
    let (doc, y) = at(doc, y, [4.0, 0.0, 0.0]);
    let (doc, list) = assemble(doc, vec![y.into()]);
    let (doc, c2) = at(doc, list, [0.0; 3]);
    let base = doc.copied_read(doc.operation_of(y).unwrap()).unwrap();
    let base = doc.operation_of(base).unwrap();
    // A pose reads a pick's face by the name the whole copy has for it
    // (`work/doctail/a-pose-off-a-picked-piece-reads-the-whole-copys-names.md`).
    let of = cap(&doc, base).into();
    let listed = fname(
        doc.operation_of(list).unwrap(),
        RoleSeg::From { read: y, of },
    );
    let mate = fixture::same(
        fixture::plane(Operand::select(host.c, vec![host.of(part.whole_cap())])),
        fixture::plane(Operand::select(pick(c2, &[y]), vec![listed])),
    );
    let (doc, _) = fixture::constrain_at(doc, host.h, mate);
    let own = (doc.node(host.h).unwrap().bundle().unwrap().iter())
        .find_map(editor_core::Constraint::mate)
        .expect("the mate just written")
        .on
        .read;
    let doc = rename(doc, own, "Own");
    let after = inlined(&doc, host.h, &host.store).doc;
    assert!(after.var_named("Own").is_some(), "the side keeps its name");
}

/// Two copies of the instance's copy and one of its bolt, each mated by a
/// side that selects what it copies, by the body or by the placement's own
/// source: the side moves with the source.
#[test]
fn a_mated_copy_of_the_instances_copy_is_kept() {
    let (part, host) = bolted("copy-mated");
    let (doc, base) = block(host.doc.clone(), 0.3, 0.7);
    let (doc, y) = at(doc, base, [4.0, 0.0, 0.0]);
    let mated = |doc, copied: Operand, by_source: bool, x: f64| {
        let node = fixture::stood(BodyRead::plain(copied));
        let (doc, copy) = insert(doc, node);
        let source = doc.copied_read(copy).unwrap();
        let body = if by_source { source } else { host.c };
        let on = Operand::select(body, vec![host.of(part.whole_cap())]);
        let to = Operand::select(y, vec![cap(&doc, base)]);
        let mate = fixture::same(fixture::plane(on), fixture::plane(to));
        let slide = editor_core::Coord::slide(editor_core::TargetAxis::X);
        fixture::mated(doc, copy, mate, &[(slide, len(x))]).0
    };
    let doc = mated(doc, host.c.into(), false, 5.0);
    let doc = mated(doc, host.c.into(), true, 10.0);
    let doc = mated(doc, pick(host.c, &[part.b]), true, 15.0);
    let (doc, list) = assemble(
        doc.clone(),
        (doc.placements().into_iter())
            .filter(|&id| doc.node_space(id) == Some(VarId::WORLD))
            .map(|id| out(&doc, id).into())
            .collect(),
    );
    kept(&product(doc, list), &host);
}

/// `doc` with a plane, a set of edges and a set of faces of `body`, a bolt
/// of `part` whose names are `of` the part's, each named and read by nothing.
fn unread(
    doc: ProfileDoc,
    body: Operand,
    part: &Part,
    of: &dyn Fn(StableName) -> StableName,
) -> ProfileDoc {
    let mut edges = fixture::prism_edges(&part.doc, part.bolt, 4);
    edges.truncate(2);
    let mut edges: Vec<_> = edges.into_iter().map(of).collect();
    edges.sort();
    let face = Operand::select(body.clone(), vec![of(part.top.clone())]);
    let distance = MeasurePrimitive::Distance { a: 0, b: 1 };
    let plane = fixture::plane(face.clone());
    let (doc, plane) = fixture::measure_node(&doc, distance, vec![plane, face]);
    let fillet = Node::Fillet {
        radius: len(0.02),
        selection: Operand::select(body.clone(), edges),
    };
    let (doc, fillet) = insert(doc, fillet);
    let shell = Node::Shell {
        thickness: len(0.02),
        open: opened(Operand::select(body, vec![of(part.top.clone())])),
    };
    let (doc, shell) = insert(doc, shell);
    [(plane, "Level"), (fillet, "Rims"), (shell, "Mouth")]
        .into_iter()
        .fold(doc, |doc, (reader, name)| {
            let read = first_read(&doc, reader);
            delete(rename(doc, read, name), reader)
        })
}

/// Two unions read the copy of a pick, and each has a selection that names
/// the copy's face by that read. Of an unnamed pick each then has one of its
/// own; a named pick, or a copy that is named itself, they share.
#[test]
fn unions_over_a_copy_of_a_pick_keep_their_names() {
    for kind in ["unnamed", "named pick", "named copy"] {
        println!("{kind}");
        let s = scene("two-unions");
        let source = pick(s.x, &[s.b]);
        let (doc, source) = if kind == "named pick" {
            let (doc, p) = named(s.doc, source, "P");
            (doc, p.into())
        } else {
            (s.doc, source)
        };
        let (mut doc, c) = into(doc, source, VarId::WORLD, None);
        if kind == "named copy" {
            doc = rename(doc, c, "C");
        }
        for height in [0.7, 0.8] {
            let (with, y, _) = side_block(doc, height, 0.0);
            let (with, u) = union(with, vec![c.into(), y.into()]);
            let through = from(u, c, s.top.clone());
            let whole = out(&with, u);
            let (with, _) = gap(with, whole, through.clone());
            doc = product(paint(with, whole, through), whole);
        }
        let placement = doc.operation_of(c).unwrap();
        let after = flattened(&doc, placement, &PartStore::default());
        assert_eq!(after.var_named("C").is_some(), kind == "named copy");
    }
}

/// A union and one more thing read the copy of an unnamed pick, before the
/// union or after it.
#[test]
fn a_union_and_another_reader_of_a_copy_of_a_pick_are_kept() {
    for second in [
        "a copy before",
        "a copy after",
        "a named source",
        "a measure",
    ] {
        println!("{second}");
        let s = scene("one-union");
        let (doc, c) = into(s.doc, pick(s.x, &[s.b]), VarId::WORLD, None);
        let (mut doc, y, _) = side_block(doc, 0.7, 0.0);
        if second == "a copy before" {
            doc = at(doc, c, [5.0, 0.0, 0.0]).0;
        }
        let (doc, u) = union(doc, vec![c.into(), y.into()]);
        let whole = out(&doc, u);
        let doc = paint(doc, whole, from(u, c, s.top.clone()));
        let doc = match second {
            "a copy after" => at(doc, c, [5.0, 0.0, 0.0]).0,
            "a named source" => {
                let (doc, v) = source(doc, "S", c);
                at(doc, v, [5.0, 0.0, 0.0]).0
            }
            "a measure" => gap(doc, c, s.top.clone()).0,
            _ => doc,
        };
        let placement = doc.operation_of(c).unwrap();
        flattened(&product(doc, whole), placement, &PartStore::default());
    }
}

/// A pick holds no appearance, so a painted copy of one is refused as that,
/// and flattens once the paint is off.
#[test]
fn a_painted_copy_of_a_pick_refuses() {
    let s = scene("painted-copy");
    let (doc, c) = into(s.doc, pick(s.x, &[s.b]), VarId::WORLD, None);
    let doc = product(doc, c);
    let placement = doc.operation_of(c).unwrap();
    let painted = paint(doc.clone(), c, s.top.clone());
    match editor_core::flatten(&painted, placement, Tol::witness()) {
        Err(FlattenError::AppearanceUncarried { placement: said }) => {
            assert_eq!(said.id(), placement);
        }
        other => panic!("{other:?}"),
    }
    flattened(&doc, placement, &PartStore::default());
}

/// What is copied is a pick of a list in a list, of a copy that is moved: a
/// pick of that copy stays where the move put it.
#[test]
fn a_pick_of_a_copy_of_a_pick_stays_where_it_was_moved() {
    let s = scene("pick-of-pick");
    let (doc, whole) = assemble(s.doc, vec![s.m.into(), s.x.into()]);
    let (doc, moved) = into(doc, whole, s.n, Some([0.0, 0.0, 9.0]));
    let (doc, c) = into(doc, pick(moved, &[s.m]), VarId::WORLD, None);
    let (doc, _) = named(doc, pick(c, &[s.b]), "Bolt");
    let (doc, _) = gap(doc, pick(c, &[s.q]), s.post_top.clone());
    let doc = product(doc, c);
    flattened(&doc, doc.operation_of(c).unwrap(), &PartStore::default());
}

/// The list holds a named source over a copy that moved, and a named pick,
/// and picks go through both.
#[test]
fn a_path_through_a_named_member_is_kept() {
    let s = scene("named-member");
    let (doc, src) = source(s.doc, "S", s.x);
    let (doc, p) = named(doc, pick(s.x, &[s.q]), "P");
    let (doc, l) = assemble(doc, vec![src.into(), p.into(), s.b.into()]);
    let (doc, c) = into(doc, l, VarId::WORLD, None);
    let (doc, _) = named(doc, pick(c, &[src]), "All");
    let (doc, _) = named(doc, pick(c, &[src, s.b]), "Up");
    let (doc, _) = named(doc, pick(c, &[s.b]), "Down");
    let (doc, _) = named(doc, pick(c, &[p]), "Post");
    let (doc, _) = gap(doc, pick(c, &[src, s.b]), s.top.clone());
    let (doc, _) = gap(doc, pick(c, &[s.b]), s.top.clone());
    let (doc, _) = gap(doc, pick(c, &[p]), s.post_top.clone());
    let (doc, c3) = at(doc, c, [0.0, 0.0, 9.0]);
    let (doc, _) = named(doc, pick(c3, &[src, s.q]), "Copied");
    let (doc, _) = gap(doc, pick(c3, &[src, s.q]), s.post_top.clone());
    let doc = product(doc, c3);
    let at = doc.operation_of(c).unwrap();
    flattened(&doc, at, &PartStore::default());
}

/// A member of the list is a named source, and a named pick picks it: they
/// stay two names, in a document written so and in one a part comes into.
#[test]
fn a_named_source_in_the_list_keeps_its_name() {
    let s = scene("named-source");
    let (doc, src) = source(s.doc, "Bolts", s.x);
    let (doc, l) = assemble(doc, vec![src.into(), s.b.into()]);
    let (doc, c) = into(doc, l, VarId::WORLD, None);
    let (doc, _) = named(doc, pick(c, &[src]), "Left");
    let doc = product(doc, c);
    let after = flattened(&doc, doc.operation_of(c).unwrap(), &PartStore::default());
    let [left, bolts] = ["Left", "Bolts"].map(|name| after.var_named(name).unwrap());
    assert_eq!(after.source(left).unwrap().read, bolts, "Left reads Bolts");

    let empty = ProfileDoc::empty_derived("named-source-part", Tol::witness());
    let (doc, bolt) = block(empty, 0.2, 1.0);
    let (doc, first) = at(doc, bolt, [0.0; 3]);
    let (doc, src) = source(doc, "Bolt", first);
    let (doc, second) = at(doc, src, [3.0, 0.0, 0.0]);
    let (doc, whole) = assemble(doc, vec![src.into(), second.into()]);
    let host = host(
        "named-source-host",
        PartStore::default(),
        &product(doc, whole),
    );
    let (doc, _) = named(host.doc.clone(), pick(host.c, &[src]), "Left");
    for after in kept(&doc, &host) {
        assert!(after.var_named("Bolt").is_some(), "the part's name");
    }
}

/// Everything at once over a nested part placed twice, taken to the bottom
/// in both orders.
#[test]
fn a_nested_part_placed_twice_is_kept_all_the_way_down() {
    let part = part("twice-nested-part");
    let mid = host("twice-nested-mid", PartStore::default(), &part.doc);
    let (doc, y, _) = side_block(mid.doc.clone(), 0.7, -3.0);
    let (doc, list) = assemble(doc, vec![mid.c.into(), y.into()]);
    let host = host("twice-nested", mid.store, &product(doc, list));
    let marked = |name: StableName| fixture::marked(mid.h, name);
    let doc = host.doc.clone();
    let (doc, h2) = insert(doc, fixture::mated_instance(host.doc_ref));
    let g = out(&doc, h2);
    let (doc, high) = at(doc, g, [0.0, 0.0, 6.0]);
    let (doc, all) = assemble(doc, vec![host.c.into(), high.into()]);
    let (doc, top) = at(doc, all, [0.0, 0.0, 1.5]);
    let mut doc = doc;
    let paths: Vec<(&str, VarId, Vec<VarId>)> = vec![
        ("A", host.c, vec![]),
        ("B", top, vec![host.c]),
        ("C", top, vec![high]),
    ];
    for (n, copy, head) in paths {
        let through = |face: StableName| match n {
            "C" => fixture::marked(h2, face),
            _ => host.of(face),
        };
        for (m, tail, face) in [
            ("bolt", vec![mid.c, part.b], Some(marked(part.top.clone()))),
            ("mid", vec![mid.c], None),
            ("side", vec![y], None),
        ] {
            let of: Vec<VarId> = head.iter().copied().chain(tail).collect();
            let p;
            (doc, p) = named(doc, pick(copy, &of), &format!("{n}{m}"));
            if let Some(face) = face.map(through) {
                (doc, _) = gap(doc, p, face.clone());
                let (d, m1) = gap(doc, pick(copy, &of), face);
                let top = first_read(&d, m1);
                doc = rename(d, top, &format!("{n}{m}Face"));
            }
        }
    }
    let doc = product(doc, top);
    // One outer instance has its nested part inlined within the new space,
    // the other once that space is flattened.
    let one = inlined(&doc, h2, &host.store);
    let nested = inlined(&one.doc, one.node_map[&mid.h], &host.store);
    let doc = flattened(&nested.doc, nested.placement, &host.store);
    let doc = flattened(&doc, one.placement, &host.store);
    let two = inlined(&doc, host.h, &host.store);
    let doc = flattened(&two.doc, two.placement, &host.store);
    let nested = inlined(&doc, two.node_map[&mid.h], &host.store);
    flattened(&nested.doc, nested.placement, &host.store);
}

/// The instance's own side is a named pose over a named face, which another
/// node reads too or does not. The names stay with the face of the copy,
/// where what reads them finds it.
#[test]
fn the_names_on_an_instances_own_side_stay_with_the_copy() {
    let (part, host) = bolted("own-side");
    let (doc, y, base) = side_block(host.doc.clone(), 0.7, 4.0);
    let own = |doc: &ProfileDoc| {
        (doc.node(host.h).unwrap().bundle().unwrap().iter())
            .find_map(editor_core::Constraint::mate)
            .unwrap()
            .on
            .read
    };
    let mate = fixture::same(
        fixture::plane(Operand::select(host.c, vec![host.of(part.whole_cap())])),
        fixture::plane(Operand::select(y, vec![cap(&doc, base)])),
    );
    let (doc, _) = fixture::constrain_at(doc, host.h, mate);
    let face = doc.definition_reads(own(&doc))[0];
    let doc = rename(doc, face, "Seat");
    let doc = rename(doc.clone(), own(&doc), "SeatPlane");
    let (lidded, lid) = block(doc.clone(), 0.1, 0.5);
    let (lidded, above) = at(lidded, lid, [0.0, 0.0, 40.0]);
    let foot = foot(&lidded, lid);
    let refs = vec![Operand::Var(face), Operand::select(above, vec![foot])];
    let gap = MeasurePrimitive::Gap { outer: 0, inner: 1 };
    let (read, _) = fixture::measure_node(&lidded, gap, refs);
    for doc in [doc, read] {
        let after = inlined(&doc, host.h, &host.store).doc;
        let [face, plane] = ["Seat", "SeatPlane"].map(|name| after.var_named(name).unwrap());
        assert_eq!(after.definition_reads(plane), [face], "still a plane of it");
    }
}

/// Placements mated to a face of the copy, by the copy and by a pick of it,
/// and a family over it with one member left out of a list.
#[test]
fn mates_to_the_copy_and_a_list_less_a_member_are_kept() {
    let (part, host) = bolted("mates-to-copy");
    let (doc, base) = block(host.doc.clone(), 0.3, 0.7);
    let mut doc = doc;
    let mut held = Vec::new();
    for (i, body) in [Operand::Var(host.c), pick(host.c, &[part.b])]
        .into_iter()
        .enumerate()
    {
        let (d, id) = insert(doc, fixture::stood(BodyRead::plain(base)));
        let foot = foot(&d, base);
        let on = fixture::plane(Operand::select(
            Operand::Var(d.copied_read(id).unwrap()),
            vec![foot],
        ));
        let to = fixture::plane(Operand::select(body, vec![host.of(part.whole_cap())]));
        let slide = editor_core::Coord::slide(editor_core::TargetAxis::X);
        let (d, _) = fixture::mated(
            d,
            id,
            fixture::opposed(on, to),
            &[(slide, len(5.0 + 4.0 * i as f64))],
        );
        held.push(out(&d, id));
        doc = d;
    }
    let (doc, s) = source(doc, "S", host.c);
    let (doc, k) = fixture::index(doc, "k", 3);
    let slide = editor_core::Formula::mul(fixture::scalar_of(k), len(20.0)).unwrap();
    let values = vec![(editor_core::Coord::slide(editor_core::TargetAxis::Y), slide)];
    let (doc, xs) = {
        let placed = editor_core::Placed::of(&doc, Vec::new(), values);
        let (doc, id) = insert(
            doc,
            Node::place(
                BodyRead::plain(s),
                Operand::Var(VarId::WORLD),
                placed.bundle(),
            ),
        );
        (fixture::yielded(doc, id), id)
    };
    let less = editor_core::Spell::less(xs, vec![vec![editor_core::Formula::count(1)]]);
    let mut entries: Vec<_> = held
        .iter()
        .map(|&h| editor_core::Spell::One(BodyRead::plain(h)))
        .collect();
    entries.push(less);
    entries.push(editor_core::Spell::One(BodyRead::plain(host.c)));
    let (doc, rest) = insert(
        doc,
        Node::Assemble {
            members: Bodies::Spelled(entries),
        },
    );
    let doc = product(doc.clone(), out(&doc, rest));
    let (doc, _) = gap(
        doc.clone(),
        out(&doc, rest),
        from(rest, host.c, host.of(part.whole_cap())),
    );
    kept(&doc, &host);
}

/// A face of a union over the copy is selected and painted, and a face of
/// the copy itself measured, before the union in the document or after it.
#[test]
fn a_face_of_the_copy_and_a_face_of_a_union_over_it_are_kept() {
    for order in [
        "no measure of the copy",
        "measured before",
        "measured after",
    ] {
        println!("{order}");
        let (part, host) = bolted("face-and-union");
        let (doc, y, _) = side_block(host.doc.clone(), 0.7, 0.0);
        let face = host.of(part.whole_cap());
        let doc = if order == "measured before" {
            gap(doc, host.c, face.clone()).0
        } else {
            doc
        };
        let (doc, u) = union(doc, vec![host.c.into(), y.into()]);
        let uo = out(&doc, u);
        let through = from(u, host.c, face.clone());
        let doc = paint(doc, uo, through.clone());
        let (doc, _) = gap(doc, uo, through);
        let doc = if order == "measured after" {
            gap(doc, host.c, face).0
        } else {
            doc
        };
        kept(&product(doc, uo), &host);
    }
}

/// The copy is a step of a pick's path, and a face of the copy is measured
/// or is not.
#[test]
fn a_face_of_the_copy_and_a_pick_through_it_are_kept() {
    for measured in [false, true] {
        let (part, host) = bolted("face-and-pick");
        let (doc, y, _) = side_block(host.doc.clone(), 0.7, -3.0);
        let (doc, l) = assemble(doc, vec![host.c.into(), y.into()]);
        let doc = if measured {
            gap(doc, host.c, host.of(part.whole_cap())).0
        } else {
            doc
        };
        let (doc, c2) = at(doc, l, [0.0, 7.0, 0.0]);
        let (doc, _) = named(doc, pick(c2, &[host.c, part.b]), "Bolt");
        let (doc, r) = at(doc, pick(c2, &[host.c, part.q]), [5.0, 0.0, 0.0]);
        kept(&product(doc, r), &host);
    }
}

/// The copy itself is named and painted.
#[test]
fn a_named_and_painted_copy_is_kept() {
    let (part, host) = bolted("named-painted");
    let doc = rename(host.doc.clone(), host.c, "Whole");
    let doc = paint(doc, host.c, host.of(part.whole_cap()));
    let (doc, _) = named(doc, pick(host.c, &[part.b]), "Bolt");
    let (doc, _) = gap(doc, host.c, host.of(part.whole_cap()));
    kept(&doc, &host);
}

/// A list holds the copy and a pick of it: a pick of the list's copy by the
/// step that is the copy stays the whole, whatever else reads the copy.
#[test]
fn a_step_that_is_the_copy_stays_the_whole() {
    let (part, host) = bolted("whole-step");
    let (doc, l) = assemble(
        host.doc.clone(),
        vec![host.c.into(), pick(host.c, &[part.b])],
    );
    let (doc, _) = gap(doc, host.c, host.of(part.whole_cap()));
    let (doc, c2) = at(doc, l, [0.0, 7.0, 0.0]);
    let (doc, _) = named(doc, pick(c2, &[host.c]), "Whole");
    kept(&doc, &host);
}

/// The middle part is the inner one saved as another document and gone on
/// with, so it holds the inner part's `b` as a copy of its own: a step in
/// the nested part's ids is not that one.
#[test]
fn a_step_of_a_nested_part_is_not_the_outer_parts() {
    let part = part("ids-meet");
    let mut store = PartStore::default();
    let inner = store.insert(part.doc.clone(), Tol::witness());
    let saved_as = part
        .doc
        .clone()
        .under_identity(editor_core::DocumentId::derive("ids-meet-mid"));
    let (doc, h) = insert(saved_as, fixture::mated_instance(inner));
    let c = out(&doc, h);
    let (doc, high) = at(doc, c, [0.0, 0.0, 6.0]);
    let (doc, list) = assemble(doc, vec![part.b.into(), high.into()]);
    let mid = product(doc, list);
    assert!(mid.var(part.b).is_some(), "the ids meet");
    let host = host("ids-meet-host", store, &mid);
    let (doc, _) = named(host.doc.clone(), pick(host.c, &[high, part.b]), "High");
    let (doc, _) = named(doc, pick(host.c, &[part.b]), "Low");
    let (doc, _) = named(doc, pick(host.c, &[high, part.q]), "Plate");
    kept(&doc, &host);
}

/// A refactor that carries what nothing reads reports nothing of the seats
/// that it makes for it and takes away.
#[test]
fn the_seats_a_refactor_makes_are_not_reported() {
    let (part, host) = bolted("unreported");
    let (doc, p) = named(host.doc.clone(), pick(host.c, &[part.b]), "P");
    let (doc, _) = source(doc, "S", p);
    let (doc, _) = unread_selection(doc, host.c.into(), host.of(part.whole_cap()));
    let r: Arc<dyn PartResolver> = Arc::new(host.store.clone());
    let o = editor_core::inline(&doc, host.h, &r, Tol::witness()).unwrap();
    let f = editor_core::flatten(&o.doc, o.placement, Tol::witness()).unwrap();
    for (before, after) in [(&doc, &o.maintenance), (&o.doc, &f.maintenance)] {
        for told in after {
            match told {
                editor_core::Maintenance::AnonymousVarRemoved { var, .. } => {
                    assert!(
                        before.var(var.id()).is_some(),
                        "{told:?} is of the refactor's own"
                    );
                }
                other => panic!("{other:?}"),
            }
        }
    }
}

/// A named face, plane, set of edges and set of faces of a pick, and a face
/// of the copy whole, outlive what read them: in the document, and in the
/// part.
#[test]
fn a_named_selection_or_pose_that_nothing_reads_is_kept() {
    let (part, host) = bolted("unread");
    let doc = unread(host.doc.clone(), pick(host.c, &[part.b]), &part, &|name| {
        host.of(name)
    });
    let (doc, _) = unread_selection(doc, host.c.into(), host.of(part.whole_cap()));
    kept(&doc, &host);

    let inner = unread(part.doc.clone(), part.b.into(), &part, &|name| name);
    let host = self::host("unread-in-part", PartStore::default(), &inner);
    let before = tells(&inner, &host.store, &names(&inner));
    for after in kept(&host.doc, &host) {
        assert_eq!(tells(&after, &host.store, &names(&inner)), before);
    }
}

/// A plane that slides along a direction, both over `face` of `body`, and
/// the node that reads it. The direction is named `Up`.
fn sliding(
    doc: ProfileDoc,
    body: VarId,
    face: StableName,
) -> (ProfileDoc, RecipeNodeId, [VarId; 2]) {
    let normal = editor_core::pose::RoleRead {
        read: fixture::plane(Operand::select(body, vec![face.clone()])),
        role: Some(editor_core::pose::PoseRole::Normal),
    };
    let flip = editor_core::pose::PoseDef::Flip { pose: normal };
    let by = editor_core::pose::PoseDef::Slide {
        pose: editor_core::pose::RoleRead::plain(fixture::plane(Operand::select(
            body,
            vec![face.clone()],
        ))),
        along: editor_core::pose::RoleRead::plain(Operand::Pose(Box::new(flip))),
        by: len(1.0),
    };
    let refs = vec![
        Operand::Pose(Box::new(by)),
        Operand::select(body, vec![face]),
    ];
    let distance = MeasurePrimitive::Distance { a: 0, b: 1 };
    let (doc, reader) = fixture::measure_node(&doc, distance, refs);
    let slid = first_read(&doc, reader);
    let up = (doc.definition_reads(slid).into_iter())
        .find(|&var| doc.var(var).unwrap().kind() == VarKind::Direction)
        .expect("the direction it slides along");
    (rename(doc, up, "Up"), reader, [slid, up])
}

/// That direction, its reader gone.
fn direction(doc: ProfileDoc, body: VarId, face: StableName) -> (ProfileDoc, VarId) {
    let (doc, reader, [_, up]) = sliding(doc, body, face);
    (delete(doc, reader), up)
}

/// One that a named plane reads is written with the plane, in the document
/// and in the part.
#[test]
fn a_named_direction_that_only_a_named_plane_reads_is_kept() {
    let slid = |doc: ProfileDoc, body: VarId, face: StableName| {
        let (doc, reader, [slid, _]) = sliding(doc, body, face);
        delete(rename(doc, slid, "Slid"), reader)
    };
    let (part, host) = bolted("direction-read");
    kept(
        &slid(host.doc.clone(), host.c, host.of(part.whole_cap())),
        &host,
    );
    let inner = slid(part.doc.clone(), part.b, part.top.clone());
    let host = self::host("direction-read-in-part", PartStore::default(), &inner);
    let before = tells(&inner, &host.store, &names(&inner));
    for after in kept(&host.doc, &host) {
        assert_eq!(tells(&after, &host.store, &names(&inner)), before);
        let [slid, up] = ["Slid", "Up"].map(|name| after.var_named(name).unwrap());
        assert!(after.definition_reads(slid).contains(&up), "still along it");
    }
}

/// A direction is of a kind that no seat made for it takes, so one that
/// nothing reads refuses, in the document and in the part.
#[test]
fn a_named_direction_that_nothing_reads_refuses() {
    let (part, host) = bolted("direction");
    let store: Arc<dyn PartResolver> = Arc::new(host.store.clone());
    let (doc, up) = direction(host.doc.clone(), host.c, host.of(part.whole_cap()));
    match editor_core::inline(&doc, host.h, &store, Tol::witness()) {
        Err(InlineError::UnreadUncarried { var }) => assert_eq!(var.id(), up),
        other => panic!("{other:?}"),
    }
    let after = editor_core::inline(&host.doc, host.h, &store, Tol::witness()).unwrap();
    let copy = out(&after.doc, after.placement);
    let list = after.doc.copied_read(after.placement).unwrap();
    let list = after.doc.operation_of(list).unwrap();
    let read = first_read(&after.doc, list);
    let face = from(list, read, cap(&after.doc, after.node_map[&part.bolt]));
    let (doc, up) = direction(after.doc, copy, face);
    match editor_core::flatten(&doc, after.placement, Tol::witness()) {
        Err(FlattenError::UnreadUncarried { var }) => assert_eq!(var.id(), up),
        other => panic!("{other:?}"),
    }
    let (inner, up) = direction(part.doc.clone(), part.b, part.top.clone());
    let host = self::host("direction-in-part", PartStore::default(), &inner);
    let store: Arc<dyn PartResolver> = Arc::new(host.store.clone());
    match editor_core::inline(&host.doc, host.h, &store, Tol::witness()) {
        Err(InlineError::UnreadInPart { var }) => assert_eq!(var.id(), up),
        other => panic!("{other:?}"),
    }
}

/// The instance's own side reads its copy through a source or a pick of it,
/// written in place or named.
#[test]
fn an_own_side_through_a_source_or_a_pick_is_kept() {
    for kind in ["source", "named source", "pick", "named pick"] {
        println!("{kind}");
        let (part, host) = bolted("own-through");
        let (doc, y, base) = side_block(host.doc.clone(), 0.7, 4.0);
        let picked = pick(host.c, &[part.b]);
        let (doc, body): (_, Operand) = match kind {
            "source" => (doc, Operand::source(BodyRead::plain(host.c))),
            "named source" => {
                let (doc, v) = source(doc, "S", host.c);
                (doc, v.into())
            }
            "pick" => (doc, picked),
            _ => {
                let (doc, v) = named(doc, picked, "P");
                (doc, v.into())
            }
        };
        let mate = fixture::same(
            fixture::plane(Operand::select(body, vec![host.of(part.whole_cap())])),
            fixture::plane(Operand::select(y, vec![cap(&doc, base)])),
        );
        let (doc, _) = fixture::constrain_at(doc, host.h, mate);
        inlined(&doc, host.h, &host.store);
    }
}

/// What is copied is one member of a row: every reader of the copy reads
/// that member, and none the row. The product can read no member, so one
/// that reads the copy refuses.
#[test]
fn a_copy_of_one_member_of_a_row_is_kept() {
    for name in [None, Some("C")] {
        println!("{name:?}");
        let s = scene("member");
        let (doc, k, row) = fixture::row(s.doc, s.bolt, ("k", 3), editor_core::TargetAxis::X, 2.0);
        let here = fixture::member_here(&doc, row.into());
        let node = Node::place(here, Operand::Var(s.n), editor_core::stand().bundle());
        let (doc, p) = insert(doc, node);
        let doc = fixture::yielded(doc, p);
        let read = BodyRead::member(out(&doc, p), &[1]);
        let node = Node::place(
            read,
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        );
        let (doc, placement) = insert(doc, node);
        let c = out(&doc, placement);
        let of = s.top.clone().into();
        let top = fname(
            p,
            RoleSeg::Member {
                at: vec![(k, 1)],
                of,
            },
        );
        let doc = match name {
            Some(name) => rename(doc, c, name),
            None => doc,
        };
        let (doc, _) = gap(doc, c, top.clone());
        let (doc, v) = source(doc, "S", c);
        let (doc, _) = at(doc, v, [5.0, 0.0, 0.0]);
        let (doc, y, _) = side_block(doc, 0.7, 2.0);
        let (doc, u) = union(doc, vec![c.into(), y.into()]);
        let whole = out(&doc, u);
        let doc = paint(product(doc, whole), whole, from(u, c, top));
        let after = flattened(&doc, placement, &PartStore::default());
        if let Some(name) = name {
            let read = after.source(after.var_named("S").unwrap()).unwrap().read;
            assert_eq!(Some(read), after.var_named(name), "S reads {name}");
        }
        match editor_core::flatten(&product(doc, c), placement, Tol::witness()) {
            Err(FlattenError::ProductOfMember { placement: said }) => {
                assert_eq!(said.id(), placement);
            }
            other => panic!("{other:?}"),
        }
    }
}

/// A split writes what it carries as an inline does: a selection over a pick
/// goes with the measure that reads it, through named sources too.
#[test]
fn a_selection_over_a_pick_goes_with_a_cut() {
    for through_sources in [false, true] {
        let part = part("split-pick");
        let whole = part.doc.product().unwrap();
        let (doc, c) = at(part.doc.clone(), whole, [0.0, 3.0, 0.0]);
        let (doc, read) = if through_sources {
            let (doc, s1) = source(doc, "S1", c);
            let (doc, _) = gap(doc, pick(s1, &[part.b]), part.top.clone());
            source(doc, "S2", s1)
        } else {
            (doc, c)
        };
        let (doc, _) = gap(doc, pick(read, &[part.b]), part.top.clone());
        let cut = (doc.ids().into_iter())
            .filter(|&id| id != RecipeNodeId::WORLD)
            .collect();
        let (doc, kept, _) = side_block(doc, 0.7, 9.0);
        let split = cut_out(&product(doc, kept), &cut).unwrap_or_else(|e| panic!("{e}"));
        if through_sources {
            let [s1, s2] = ["S1", "S2"].map(|name| split.part.var_named(name).unwrap());
            assert_eq!(split.part.source(s2).unwrap().read, s1);
        }
        let measures: Vec<String> = (tells(&split.part, &PartStore::default(), &[]).into_iter())
            .filter(|line| line.contains("measure") || line.contains("REFUSED"))
            .collect();
        let read = if through_sources { 2 } else { 1 };
        assert_eq!(measures, vec!["a measure of 39.000000"; read]);
    }
}

/// `cut` of `doc` split out of it.
fn cut_out(
    doc: &ProfileDoc,
    cut: &std::collections::BTreeSet<RecipeNodeId>,
) -> Result<editor_core::SplitOutcome, editor_core::SplitError> {
    editor_core::split(
        doc,
        cut,
        editor_core::DocumentId::derive("cut-out-part"),
        Tol::witness(),
        None,
        &editor_core::Stop::default(),
    )
}

/// What stands over the named sources `S1`, `S2` and `S3` of a copy.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Chain {
    /// `PS`, a source of an unnamed pick of `S3`, and `APS` over it.
    SourceOfAPick,
    /// The same, of a named pick `P`.
    SourceOfANamedPick,
}

/// `doc` with sources over sources of its copy `c`, each named: `S1` of the
/// copy, `S2` of it, `S3` and `A3` of that, and what `kind` says over a pick
/// of `S3`. A measure and two unions read them, or with `unread` nothing.
fn chain(
    doc: ProfileDoc,
    c: VarId,
    (b, face, whole): (VarId, StableName, StableName),
    (kind, unread): (Chain, bool),
) -> ProfileDoc {
    let (doc, s1) = source(doc, "S1", c);
    let (doc, s2) = source(doc, "S2", s1);
    let (doc, s3) = source(doc, "S3", s2);
    let (doc, _) = source(doc, "A3", s2);
    let picked = pick(s3, &[b]);
    let (doc, picked) = match kind {
        Chain::SourceOfAPick => (doc, picked),
        Chain::SourceOfANamedPick => {
            let (doc, p) = named(doc, picked, "P");
            (doc, p.into())
        }
    };
    let (doc, copy) = at(doc, picked, [0.0; 3]);
    let seat = doc.operation_of(copy).unwrap();
    let ps = doc.copied_read(seat).unwrap();
    let doc = delete(rename(doc, ps, "PS"), seat);
    let (doc, last) = source(doc, "APS", ps);
    if unread {
        return doc;
    }
    let (doc, _) = gap(doc, s1, whole.clone());
    let (doc, _) = gap(doc, last, face.clone());
    let (doc, y, _) = side_block(doc, 0.7, 0.0);
    let (doc, u) = union(doc, vec![s2.into(), y.into()]);
    let body = out(&doc, u);
    let doc = paint(doc, body, from(u, s2, whole));
    let (doc, u) = union(doc, vec![y.into(), last.into()]);
    let body = out(&doc, u);
    let doc = paint(doc, body, from(u, last, face));
    product(doc, body)
}

/// Each source of a [`chain`] reads the one it read.
fn linked(after: &ProfileDoc) {
    let held = |name: &str| after.var_named(name);
    for (over, under) in [
        ("S2", "S1"),
        ("S3", "S2"),
        ("A3", "S2"),
        ("PS", "P"),
        ("APS", "PS"),
    ] {
        let read = after.source(held(over).unwrap()).unwrap().read;
        if let Some(under) = held(under) {
            assert_eq!(read, under, "{over}");
        }
    }
}

const CHAINS: [(Chain, bool); 4] = [
    (Chain::SourceOfAPick, false),
    (Chain::SourceOfAPick, true),
    (Chain::SourceOfANamedPick, false),
    (Chain::SourceOfANamedPick, true),
];

/// Sources over sources of the copy, with a pick under some, keep their
/// names and what each reads.
#[test]
fn a_chain_of_named_sources_through_a_pick_is_kept_by_an_inline() {
    for case in CHAINS {
        println!("{case:?}");
        let (part, host) = bolted("chain");
        let of = (part.b, host.of(part.top.clone()), host.of(part.whole_cap()));
        for after in kept(&chain(host.doc.clone(), host.c, of, case), &host) {
            linked(&after);
        }
    }
}

/// So does a flatten, of a copy of a list and of a copy of a copy.
#[test]
fn a_chain_of_named_sources_through_a_pick_is_kept_by_a_flatten() {
    for of_a_copy in [false, true] {
        for case in CHAINS {
            println!("{of_a_copy} {case:?}");
            let s = scene("chain-flatten");
            let copied = if of_a_copy { s.x } else { s.m };
            let (doc, c) = into(s.doc, copied, VarId::WORLD, None);
            let list = doc.operation_of(s.m).unwrap();
            let of = (s.b, s.top.clone(), from(list, s.b, s.top.clone()));
            let doc = chain(doc, c, of, case);
            let doc = if case.1 { product(doc, c) } else { doc };
            let placement = doc.operation_of(c).unwrap();
            linked(&flattened(&doc, placement, &PartStore::default()));
        }
    }
}

/// And so does an inline of the part that holds them, read there or not.
#[test]
fn a_chain_of_named_sources_through_a_pick_crosses_with_its_part() {
    for case in CHAINS {
        println!("{case:?}");
        let inner = part("chain-in-part");
        let whole = inner.doc.product().unwrap();
        let (doc, c) = at(inner.doc.clone(), whole, [0.0, 3.0, 0.0]);
        let list = doc.operation_of(whole).unwrap();
        let of = (
            inner.b,
            inner.top.clone(),
            from(list, inner.b, inner.top.clone()),
        );
        let doc = product(chain(doc, c, of, case), c);
        let before = tells(&doc, &PartStore::default(), &names(&doc));
        let host = host("chain-in-part-host", PartStore::default(), &doc);
        for after in kept(&host.doc, &host) {
            assert_eq!(tells(&after, &host.store, &names(&doc)), before);
            linked(&after);
        }
    }
}

/// The copy is an entry of a list, and of a list in a list, each copied and
/// picked down to it and through it, while a measure reads its face.
#[test]
fn steps_through_lists_of_the_copy_are_kept() {
    let steps = |doc: ProfileDoc, c: VarId, b: VarId, face: StableName| {
        let (doc, y, _) = side_block(doc, 0.7, -3.0);
        let (doc, z, _) = side_block(doc, 0.9, -5.0);
        let (doc, _) = gap(doc, c, face.clone());
        let (doc, l1) = assemble(doc, vec![c.into(), y.into()]);
        let (doc, l2) = assemble(doc, vec![z.into(), c.into(), l1.into()]);
        let (doc, k1) = at(doc, l1, [0.0, 7.0, 0.0]);
        let (doc, k2) = at(doc, l2, [0.0, 14.0, 0.0]);
        let mut doc = doc;
        for (n, copy, head) in [
            ("A", k1, vec![c]),
            ("B", k2, vec![c]),
            ("C", k2, vec![l1, c]),
        ] {
            let down: Vec<VarId> = head.iter().copied().chain([b]).collect();
            doc = named(doc, pick(copy, &head), &format!("{n}Whole")).0;
            doc = named(doc, pick(copy, &down), &format!("{n}Bolt")).0;
        }
        let (doc, _) = named(doc, pick(k2, &[l1, y]), "Side");
        let [n1, n2] = [l1, l2].map(|list| doc.operation_of(list).unwrap());
        let (doc, _) = gap(doc, l2, from(n2, l1, from(n1, c, face.clone())));
        let (doc, _) = gap(doc, k1, from(n1, c, face));
        product(doc, k2)
    };
    let (part, host) = bolted("steps");
    kept(
        &steps(host.doc.clone(), host.c, part.b, host.of(part.whole_cap())),
        &host,
    );
    for of_a_copy in [false, true] {
        let s = scene("steps-flatten");
        let list = s.doc.operation_of(s.m).unwrap();
        let copied = if of_a_copy { s.x } else { s.m };
        let (doc, c) = into(s.doc, copied, VarId::WORLD, None);
        let doc = steps(doc, c, s.b, from(list, s.b, s.top.clone()));
        flattened(&doc, doc.operation_of(c).unwrap(), &PartStore::default());
    }
}

/// A named face of a union over the copy, which nothing reads, is named by
/// what the union reads.
#[test]
fn a_named_face_of_a_union_that_nothing_reads_is_kept() {
    let (part, host) = bolted("union-unread");
    let (doc, y, _) = side_block(host.doc.clone(), 0.7, 0.0);
    let (doc, u) = union(doc, vec![host.c.into(), y.into()]);
    let whole = out(&doc, u);
    let through = from(u, host.c, host.of(part.whole_cap()));
    let (doc, _) = unread_selection(doc, whole.into(), through);
    kept(&product(doc, whole), &host);
}

/// A family of lists, `{k: b[k] ⊔ q[k]}` with each member 4 further along
/// `y`, or of moved copies of them, and the world's copy of the one at 1.
/// Every read of a piece of that copy would lose the index, so it refuses.
#[test]
fn a_pick_of_a_copy_of_one_member_of_a_family_refuses() {
    for of_copies in [false, true] {
        println!("{of_copies}");
        let (doc, bolt) = block(ProfileDoc::empty_derived("lists", Tol::witness()), 0.2, 1.0);
        let (doc, post) = block(doc, 0.5, 3.0);
        let (doc, n) = space(doc);
        let (doc, k) = fixture::index(doc, "k", 3);
        let here = || vec![editor_core::Formula::var(k, editor_core::Dimension::Count)];
        let placed = |doc: ProfileDoc, read, moves| {
            let bundle = editor_core::Placed::of(&doc, Vec::new(), moves).bundle();
            let (doc, id) = insert(doc, Node::place(read, Operand::Var(n), bundle));
            let doc = fixture::yielded(doc, id);
            let copy = out(&doc, id);
            (doc, copy)
        };
        let along = || {
            let by = editor_core::Formula::mul(fixture::scalar_of(k), len(4.0)).unwrap();
            vec![(editor_core::Coord::slide(editor_core::TargetAxis::Y), by)]
        };
        let (doc, b) = placed(doc, BodyRead::plain(bolt), along());
        let (doc, q) = placed(doc, BodyRead::plain(post), along());
        let of = [b, q].map(|v| BodyRead {
            read: Operand::Var(v),
            at: here(),
        });
        let members = Bodies::spelled(of.to_vec());
        let (doc, list) = insert(doc, Node::Assemble { members });
        let doc = fixture::yielded(doc, list);
        let lists = out(&doc, list);
        let (doc, family) = if of_copies {
            let up = (
                editor_core::Coord::slide(editor_core::TargetAxis::Z),
                len(1.0),
            );
            let read = BodyRead {
                read: Operand::Var(lists),
                at: here(),
            };
            placed(doc, read, vec![up])
        } else {
            (doc, lists)
        };
        let node = Node::place(
            BodyRead::member(family, &[1]),
            Operand::Var(VarId::WORLD),
            editor_core::stand().bundle(),
        );
        let (doc, placement) = insert(doc, node);
        let c = out(&doc, placement);
        let (doc, y, _) = side_block(doc, 0.7, 30.0);
        let doc = product(at(doc, c, [0.0, 0.0, 20.0]).0, y);
        flattened(&doc, placement, &PartStore::default());
        let (listed, all) = assemble(doc.clone(), vec![pick(c, &[b]), y.into()]);
        let listed = product(listed, all);
        let (named, _) = named(doc, pick(c, &[b]), "Bolt");
        for doc in [listed, named] {
            match editor_core::flatten(&doc, placement, Tol::witness()) {
                Err(FlattenError::PickOfMember { placement: said }) => {
                    assert_eq!(said.id(), placement);
                }
                other => panic!("{other:?}"),
            }
        }
    }
}

/// A family's own placement names its copies' entities as its members, and
/// no name says that once it is gone. A document that holds such a name
/// refuses, and one that reads the copies by nothing of theirs is kept.
#[test]
fn a_name_that_a_familys_placement_gives_refuses() {
    let s = scene("family-names");
    let (doc, k, row) = fixture::row(s.doc, s.bolt, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let here = fixture::member_here(&doc, row.into());
    let node = Node::place(here, Operand::Var(s.n), editor_core::stand().bundle());
    let (doc, inner) = insert(doc, node);
    let doc = fixture::yielded(doc, inner);
    let here = fixture::member_here(&doc, inner.into());
    let node = Node::place(
        here,
        Operand::Var(VarId::WORLD),
        editor_core::stand().bundle(),
    );
    let (doc, placement) = insert(doc, node);
    let doc = fixture::yielded(doc, placement);
    let c = out(&doc, placement);
    let members = Bodies::spelled(vec![BodyRead::member(c, &[0]), BodyRead::member(c, &[1])]);
    let (doc, u) = insert(doc, Node::Union { members });
    let whole = out(&doc, u);
    let doc = product(doc, whole);
    flattened(&doc, placement, &PartStore::default());
    let of = s.top.clone().into();
    let member = fname(
        placement,
        RoleSeg::Member {
            at: vec![(k, 1)],
            of,
        },
    );
    let painted = paint(doc, whole, from(u, c, member));
    match editor_core::flatten(&painted, placement, Tol::witness()) {
        Err(FlattenError::MemberNameUncarried {
            placement: said, ..
        }) => assert_eq!(said.id(), placement),
        other => panic!("{other:?}"),
    }
}

/// A cut beside a union whose names say a source or a pick keeps them, with
/// its measure and its paint, in the remainder.
#[test]
fn a_cut_beside_names_keyed_by_a_source_and_a_pick_keeps_them() {
    for by_pick in [false, true] {
        for by_name in [false, true] {
            println!("{by_pick} {by_name}");
            let part = part("cut-beside");
            let whole = part.doc.product().unwrap();
            let (doc, c) = at(part.doc.clone(), whole, [0.0, 3.0, 0.0]);
            let (read, face) = if by_pick {
                (pick(c, &[part.b]), part.top.clone())
            } else {
                (Operand::source(BodyRead::plain(c)), part.whole_cap())
            };
            let (doc, read) = match (by_name, by_pick) {
                (false, _) => (doc, read),
                (true, true) => {
                    let (doc, p) = named(doc, read, "P");
                    (doc, p.into())
                }
                (true, false) => {
                    let (doc, s) = source(doc, "S", c);
                    (doc, s.into())
                }
            };
            let (doc, y) = block(doc, 0.3, 0.7);
            let (doc, y) = at(doc, y, [0.0, 3.0, 0.0]);
            let (doc, u) = union(doc, vec![read, y.into()]);
            let through = from(u, first_read(&doc, u), face);
            let body = out(&doc, u);
            let (doc, _) = gap(doc, body, through.clone());
            let doc = product(paint(doc, body, through), body);
            let before: Vec<RecipeNodeId> = doc.ids();
            let (doc, _, _) = side_block(doc, 0.7, 9.0);
            let cut = (doc.ids().into_iter())
                .filter(|id| !before.contains(id))
                .collect();
            let doc = product(doc, body);
            let split = cut_out(&doc, &cut).unwrap_or_else(|e| panic!("{e}"));
            let mut store = PartStore::default();
            store.insert(split.part.clone(), Tol::witness());
            let held = names(&doc);
            assert_eq!(
                tells(&split.remainder, &store, &held),
                tells(&doc, &store, &held)
            );
        }
    }
}

/// Where the named pick `P` of the copy stands in a chain of named sources.
#[derive(Clone, Copy, Debug)]
enum Place {
    /// Under `S1`, `S2` and `S3`.
    Under,
    /// Over `S1` and `S2`, and under `S3` and `S4`.
    Among,
    /// Over `S1`, `S2` and `S3`.
    Over,
}

impl Place {
    /// Each name of the chain, and what it reads, from the copy up.
    fn links(self) -> Vec<&'static str> {
        match self {
            Self::Under => vec!["P", "S1", "S2", "S3"],
            Self::Among => vec!["S1", "S2", "P", "S3", "S4"],
            Self::Over => vec!["S1", "S2", "S3", "P"],
        }
    }
}

const PLACES: [(Place, bool); 4] = [
    (Place::Under, false),
    (Place::Among, false),
    (Place::Among, true),
    (Place::Over, true),
];

/// `doc` with the chain `place` says over its copy `c`, each link read by a
/// measure and a copy of its own, in the chain's order or with `back` in the
/// other, and the last by a union.
fn each_link_read(
    doc: ProfileDoc,
    c: VarId,
    (b, face, whole): (VarId, StableName, StableName),
    (place, back): (Place, bool),
    painted: bool,
) -> ProfileDoc {
    let (mut doc, mut under, mut shown) = (doc, c, whole);
    let mut links = Vec::new();
    for name in place.links() {
        (doc, under) = if name == "P" {
            shown = face.clone();
            named(doc, pick(under, &[b]), name)
        } else {
            source(doc, name, under)
        };
        links.push((under, shown.clone()));
    }
    if back {
        links.reverse();
    }
    let (last, last_face) = links.last().expect("a link").clone();
    for (i, (link, face)) in links.into_iter().enumerate() {
        doc = gap(doc, link, face).0;
        doc = at(doc, link, [10.0 * (i + 1) as f64, 0.0, 0.0]).0;
    }
    let (doc, y, _) = side_block(doc, 0.7, 0.0);
    let (doc, u) = union(doc, vec![last.into(), y.into()]);
    let body = out(&doc, u);
    let through = from(u, last, last_face);
    let (doc, _) = gap(doc, body, through.clone());
    let doc = match painted {
        true => paint(doc, body, through),
        false => doc,
    };
    product(doc, body)
}

/// Each link of the chain `place` says reads the one under it; but the pick,
/// where the copy it reached into is gone, reads what it picked.
#[track_caller]
fn still_linked(after: &ProfileDoc, place: Place) {
    let held = |name: &str| after.var_named(name).unwrap_or_else(|| panic!("no {name}"));
    for pair in place.links().windows(2) {
        let (under, over) = (held(pair[0]), held(pair[1]));
        let read = match after.pick(over) {
            Some(pick) => pick.placement,
            None if pair[1] == "P" => continue,
            None => after.source(over).expect("a source").read,
        };
        assert_eq!(read, under, "{} reads {}", pair[1], pair[0]);
    }
}

/// Every link of a chain keeps its name and what it reads, wherever the pick
/// is in it and whichever link is read first.
#[test]
fn a_chain_read_at_every_link_is_kept() {
    for case in PLACES {
        println!("{case:?}");
        let (part, host) = bolted("every-link");
        let of = (part.b, host.of(part.top.clone()), host.of(part.whole_cap()));
        let doc = each_link_read(host.doc.clone(), host.c, of, case, true);
        let after = kept(&doc, &host);
        let inlined = &after[0];
        assert!(inlined.pick(inlined.var_named("P").unwrap()).is_some());
        for after in &after {
            assert_eq!(names(after), names(&doc));
            still_linked(after, case.0);
        }
    }
}

/// The part `label` with the chain over a copy of its product.
fn part_read_at_every_link(label: &str, case: (Place, bool), painted: bool) -> (ProfileDoc, VarId) {
    let inner = part(label);
    let whole = inner.doc.product().unwrap();
    let (doc, c) = at(inner.doc.clone(), whole, [0.0; 3]);
    let list = doc.operation_of(whole).unwrap();
    let of = (
        inner.b,
        inner.top.clone(),
        from(list, inner.b, inner.top.clone()),
    );
    (each_link_read(doc, c, of, case, painted), c)
}

/// The chain is in the part.
#[test]
fn a_chain_read_at_every_link_crosses_with_its_part() {
    for case in PLACES {
        println!("{case:?}");
        let (doc, c) = part_read_at_every_link("every-link-in-part", case, true);
        let doc = product(doc, c);
        let before = tells(&doc, &PartStore::default(), &names(&doc));
        let host = host("every-link-host", PartStore::default(), &doc);
        for after in kept(&host.doc, &host) {
            assert_eq!(tells(&after, &host.store, &names(&doc)), before);
            assert_eq!(names(&after), names(&doc));
            still_linked(&after, case.0);
        }
    }
}

/// The chain and all that reads it are cut out.
#[test]
fn a_chain_read_at_every_link_goes_with_a_cut() {
    for case in PLACES {
        println!("{case:?}");
        let (doc, _) = part_read_at_every_link("every-link-cut", case, false);
        let cut = doc.ids().into_iter().collect();
        let (doc, other, _) = side_block(doc, 0.7, 90.0);
        let doc = product(doc, other);
        let split = cut_out(&doc, &cut).unwrap_or_else(|e| panic!("{e}"));
        let less_product = |of: &ProfileDoc| -> Vec<String> {
            (tells(of, &PartStore::default(), &names(&doc)).into_iter())
                .filter(|line| !line.starts_with("the product"))
                .collect()
        };
        assert_eq!(less_product(&split.part), less_product(&doc));
        assert_eq!(names(&split.part), names(&doc));
        assert!(names(&split.remainder).is_empty());
        still_linked(&split.part, case.0);
        assert!(split.part_maintenance.is_empty());
        let empty = ProfileDoc::empty(split.part.id(), Tol::witness());
        let again = (split.part_edits.iter()).fold(empty, |doc, edit| {
            let applied = editor_core::apply(&doc, edit, Tol::witness());
            applied.expect("replays").doc
        });
        assert!(again.bit_eq(&split.part), "replayed");
    }
}

/// `name`, a source of the member at 1 of the family `of`.
fn member_source(doc: ProfileDoc, name: &str, of: VarId) -> (ProfileDoc, VarId) {
    let declare = Edit::DeclareVar {
        name: VarName::new(name).expect("a name"),
        def: VarDecl::Source(BodyRead::member(of, &[1])),
    };
    let doc = step(doc, declare).0;
    let var = doc.var_named(name).expect("just declared");
    (doc, var)
}

/// `after` holds `doc`'s sources `S1`, `S2`, … where they were, `S1` still of
/// one member and each other of the one before it.
#[track_caller]
fn sources_of_a_member_kept(doc: &ProfileDoc, after: &ProfileDoc) {
    let sources: Vec<String> = (names(doc).into_iter())
        .filter(|name| name.starts_with('S'))
        .collect();
    let told = |of: &ProfileDoc| -> Vec<String> {
        (tells(of, &PartStore::default(), &sources).into_iter())
            .filter(|line| line.starts_with('S'))
            .collect()
    };
    assert_eq!(told(after), told(doc));
    let mut under = None;
    for name in &sources {
        let var = after.var_named(name).unwrap_or_else(|| panic!("no {name}"));
        let read = after.source(var).expect("a source");
        match under {
            None => assert!(read.is_indexed(), "{name}"),
            Some(under) => assert_eq!(read.read, under, "{name}"),
        }
        under = Some(var);
    }
}

/// A named source of one member of a row crosses, alone or under others, read
/// or not. One that nothing reads does not go with a cut, and `split` says so.
#[test]
fn a_named_source_of_one_member_crosses() {
    // How many sources there are, and which are read, in which order.
    let cases: [(usize, &[usize]); 6] = [
        (1, &[0]),
        (1, &[]),
        (2, &[1]),
        (2, &[0, 1]),
        (3, &[0, 1, 2]),
        (3, &[2, 1, 0]),
    ];
    for (count, read) in cases {
        println!("{count} {read:?}");
        let (doc, bolt) = block(
            ProfileDoc::empty_derived("member-source", Tol::witness()),
            0.2,
            1.0,
        );
        let (doc, _, row) = fixture::row(doc, bolt, ("k", 3), editor_core::TargetAxis::Y, 2.0);
        let family = out(&doc, row);
        let (mut doc, first) = member_source(doc, "S1", family);
        let mut sources = vec![first];
        for i in 1..count {
            let (with, next) = source(doc, &format!("S{}", i + 1), sources[i - 1]);
            doc = with;
            sources.push(next);
        }
        for (i, &link) in read.iter().enumerate() {
            doc = at(doc, sources[link], [10.0 * (i + 1) as f64, 0.0, 0.0]).0;
        }
        let (doc, last) = at(doc, bolt, [50.0, 0.0, 0.0]);
        let doc = product(doc, last);

        let cut = doc.ids().into_iter().collect();
        let (whole, other, _) = side_block(doc.clone(), 0.7, 90.0);
        match cut_out(&product(whole, other), &cut) {
            Ok(split) => {
                assert!(!read.is_empty());
                sources_of_a_member_kept(&doc, &split.part);
                assert!(split.part_maintenance.is_empty());
            }
            Err(editor_core::SplitError::NamedReadUncarried { var, .. }) if read.is_empty() => {
                assert_eq!(var.id(), first);
            }
            Err(refused) => panic!("{refused}"),
        }

        let inner = editor_core::test_support::assemble_world_copies(doc.clone(), Tol::witness());
        let host = host("member-source-host", PartStore::default(), &inner);
        for after in kept(&host.doc, &host) {
            sources_of_a_member_kept(&doc, &after);
        }
    }
}

/// The seat's role, and how many indices it reads its body at.
fn as_read(
    doc: &ProfileDoc,
    node: RecipeNodeId,
    seat: OperandSlot,
) -> (Option<editor_core::pose::PoseRole>, usize) {
    let node = doc.node(node).expect("the reader stays");
    let indices = node.body_read(seat).map_or(0, |read| read.at.len());
    (node.seat_role(seat), indices)
}

/// The mirror of `family`'s member at 1 across the plane of a flag on that
/// member's end, whose block `bolt` is.
fn flag_mirrored(doc: ProfileDoc, family: VarId, bolt: RecipeNodeId) -> (ProfileDoc, RecipeNodeId) {
    let one = || BodyRead::member(family, &[1]);
    let edge = fixture::prism_edges(&doc, bolt, 4)[4].clone();
    let flag = editor_core::pose::PoseDef::Flag {
        face: Operand::select(one(), vec![cap(&doc, bolt)]),
        edge: Operand::select(one(), vec![edge]),
    };
    let plane = editor_core::pose::RoleRead::through(
        Operand::Pose(Box::new(flag)),
        editor_core::pose::PoseRole::Plane,
    );
    insert(doc, Node::Mirror { body: one(), plane })
}

/// A mirror that reads one member of a family, across a plane read through a
/// role, reads that member through that role after each verb: over the copies
/// a flatten takes away, in a part, and in a cut.
#[test]
fn a_role_and_a_members_index_are_kept() {
    let s = scene("role-and-index");
    let (doc, _, row) = fixture::row(s.doc, s.bolt, ("k", 2), editor_core::TargetAxis::X, 2.0);
    let here = fixture::member_here(&doc, row.into());
    let node = Node::place(here, Operand::Var(s.n), editor_core::stand().bundle());
    let (doc, inner) = insert(doc, node);
    let doc = fixture::yielded(doc, inner);
    let here = fixture::member_here(&doc, inner.into());
    let node = Node::place(
        here,
        Operand::Var(VarId::WORLD),
        editor_core::stand().bundle(),
    );
    let (doc, copies) = insert(doc, node);
    let doc = fixture::yielded(doc, copies);
    let family = out(&doc, copies);
    let (doc, image) = flag_mirrored(doc, family, s.bolt);
    let body = out(&doc, image);
    let doc = product(doc, body);
    let kept_whole = |doc: &ProfileDoc| {
        let image = (doc.ids().into_iter())
            .find(|&id| matches!(doc.node(id), Some(Node::Mirror { .. })))
            .expect("the mirror");
        assert_eq!(as_read(doc, image, OperandSlot::Body), (None, 1));
        let plane = as_read(doc, image, OperandSlot::Plane);
        assert_eq!(plane, (Some(editor_core::pose::PoseRole::Plane), 0));
    };
    kept_whole(&doc);
    kept_whole(&flattened(&doc, copies, &PartStore::default()));

    let host = host("role-and-index-host", PartStore::default(), &doc);
    for after in kept(&host.doc, &host) {
        kept_whole(&after);
    }

    let cut = doc.ids().into_iter().collect();
    let (whole, other, _) = side_block(doc, 0.7, 90.0);
    let split = cut_out(&product(whole, other), &cut).unwrap_or_else(|e| panic!("{e}"));
    kept_whole(&split.part);
}

/// The instance is copied, and a piece picked out of that copy by a cut and
/// by a family.
#[test]
fn a_piece_of_a_placed_copy_is_kept_for_a_cut_and_a_family() {
    let (part, host) = bolted("placed-copy");
    let (doc, c2) = at(host.doc.clone(), host.c, [0.0, 7.0, 0.0]);
    let (doc, k) = fixture::index(doc, "k", 2);
    let by = editor_core::Formula::mul(fixture::scalar_of(k), len(4.0)).unwrap();
    let along = vec![(editor_core::Coord::slide(editor_core::TargetAxis::X), by)];
    let bundle = editor_core::Placed::of(&doc, Vec::new(), along).bundle();
    let of = BodyRead::plain(pick(c2, &[part.b]));
    let (doc, row) = insert(doc, Node::place(of, Operand::Var(VarId::WORLD), bundle));
    let doc = fixture::yielded(doc, row);
    let (doc, y) = block(doc, 0.1, 0.7);
    let (doc, y) = at(doc, y, [0.0, 7.0, 0.0]);
    let cut = Node::Subtract {
        from: BodyRead::plain(pick(c2, &[part.b])),
        tool: Bodies::spelled(vec![BodyRead::plain(y)]),
    };
    let (doc, cut) = insert(doc, cut);
    let doc = product(doc.clone(), out(&doc, cut));
    kept(&doc, &host);
}

/// The copy that a flatten takes away is a row's, and a named source is of one
/// member of it.
#[test]
fn a_named_source_of_one_member_of_the_copy_is_kept() {
    for how in ["read", "unread", "chain"] {
        println!("{how}");
        let s = scene("member-of-copy");
        let (doc, _, row) = fixture::row(s.doc, s.bolt, ("k", 2), editor_core::TargetAxis::X, 2.0);
        let mut doc = doc;
        let mut of = row;
        for space in [s.n, VarId::WORLD] {
            let here = fixture::member_here(&doc, of.into());
            let node = Node::place(here, Operand::Var(space), editor_core::stand().bundle());
            (doc, of) = insert(doc, node);
            doc = fixture::yielded(doc, of);
        }
        let family = out(&doc, of);
        let (doc, s1) = member_source(doc, "S1", family);
        let doc = match how {
            "read" => at(doc, s1, [10.0, 0.0, 0.0]).0,
            "chain" => source(doc, "S2", s1).0,
            _ => doc,
        };
        let (doc, y, _) = side_block(doc, 0.7, 30.0);
        let doc = product(doc, y);
        sources_of_a_member_kept(&doc, &flattened(&doc, of, &PartStore::default()));
    }
}

/// A pick of the copy names no piece once its list lets the piece go or holds
/// it twice. A flatten reads a piece of a copied list as the piece itself, and
/// would make such a pick good, so it refuses, whatever reads the pick.
#[test]
fn a_pick_that_names_no_piece_is_not_mended() {
    for (gone, reader) in [
        (true, "a name"),
        (false, "a name"),
        (true, "a name, two steps"),
        (true, "a placement"),
        (true, "a measure"),
        (true, "the product"),
    ] {
        println!("{gone} {reader}");
        let s = scene("no-piece");
        let (doc, copied, path, at_step) = if reader == "a name, two steps" {
            let (doc, lists) = assemble(s.doc, vec![s.m.into(), s.x.into()]);
            (doc, lists, vec![s.m, s.b], 1)
        } else {
            (s.doc, s.m, vec![s.b], 0)
        };
        let (doc, c) = into(doc, copied, VarId::WORLD, None);
        let doc = product(doc, c);
        let picked = pick(c, &path);
        let doc = match reader {
            "a placement" => at(doc, picked, [5.0, 0.0, 0.0]).0,
            "a measure" => gap(doc, picked, s.top.clone()).0,
            "the product" => product(doc, picked),
            _ => named(doc, picked, "P").0,
        };
        let placement = doc.operation_of(c).unwrap();
        assert!(editor_core::flatten(&doc, placement, Tol::witness()).is_ok());
        let held = match gone {
            true => vec![s.q],
            false => vec![s.b, s.b, s.q],
        };
        let members = Bodies::spelled(held.into_iter().map(BodyRead::plain).collect());
        let node = doc.operation_of(s.m).unwrap();
        let (doc, _) = step(doc, Edit::SetMembers { node, members });
        match editor_core::flatten(&doc, placement, Tol::witness()) {
            Err(FlattenError::PickOfNoPiece { pick, at }) => {
                assert_eq!(doc.pick(pick.id()).unwrap().of, path);
                assert_eq!(at, at_step);
            }
            other => panic!("{other:?}"),
        }
    }
}

/// A cut list holds a named source, a named pick or an unnamed pick of
/// another cut copy, and the remainder picks it out of the list's copy.
#[test]
fn a_piece_of_a_cut_list_that_is_a_definition_is_kept_by_a_split() {
    for kind in ["named source", "named pick", "unnamed pick"] {
        println!("{kind}");
        let part = part("cut-definition");
        let whole = part.doc.product().unwrap();
        let (doc, k) = at(part.doc.clone(), whole, [0.0, 3.0, 0.0]);
        let picked = pick(k, &[part.b]);
        let (doc, entry): (_, Operand) = match kind {
            "named source" => {
                let (doc, s) = source(doc, "S", k);
                (doc, s.into())
            }
            "named pick" => {
                let (doc, p) = named(doc, picked, "Q");
                (doc, p.into())
            }
            _ => (doc, picked),
        };
        let (doc, l) = assemble(doc, vec![entry, part.q.into()]);
        let member = first_read(&doc, doc.operation_of(l).unwrap());
        let (doc, c) = at(doc, l, [0.0, 0.0, 9.0]);
        let cut = (doc.ids().into_iter())
            .filter(|&id| id != RecipeNodeId::WORLD)
            .collect();
        let (doc, r) = at(doc, pick(c, &[member]), [5.0, 0.0, 0.0]);
        let doc = product(doc, r);
        let split = cut_out(&doc, &cut).unwrap_or_else(|e| panic!("{e}"));
        let mut store = PartStore::default();
        store.insert(split.part.clone(), Tol::witness());
        assert_eq!(
            tells(&split.remainder, &store, &[]),
            tells(&doc, &store, &[])
        );
    }
}

/// `cut` of `doc` split out of it, and nothing it says changed.
#[track_caller]
fn split_kept(doc: &ProfileDoc, cut: &std::collections::BTreeSet<RecipeNodeId>) -> ProfileDoc {
    let split = cut_out(doc, cut).unwrap_or_else(|e| panic!("split: {e}"));
    let mut store = PartStore::default();
    store.insert(split.part.clone(), Tol::witness());
    compared(
        "split",
        doc,
        &split.remainder,
        &split.remainder_edits,
        &store,
    );
    split.remainder
}

/// A cut of `x`, a copy of a list of one bolt, and of `z`, and a kept list `u`
/// of them and a block, with a copy `c`.
struct Members {
    doc: ProfileDoc,
    cut: std::collections::BTreeSet<RecipeNodeId>,
    /// The bolt's end cap as `x` names it.
    top: StableName,
    bolt: VarId,
    x: VarId,
    /// The copy of a plate, or `x` with `alone`, and the plate's end cap.
    z: VarId,
    flat: StableName,
    u: VarId,
    c: VarId,
}

fn members(alone: bool, source_named: bool) -> Members {
    let (doc, bolt) = block(
        ProfileDoc::empty_derived("cut-members", Tol::witness()),
        0.2,
        1.0,
    );
    let (doc, plate) = block(doc, 0.5, 0.25);
    let (doc, n) = space(doc);
    let (doc, b) = into(doc, bolt, n, None);
    let (doc, list) = assemble(doc, vec![b.into()]);
    let (doc, x) = into(doc, list, VarId::WORLD, None);
    let top = from(doc.operation_of(list).unwrap(), b, cap(&doc, bolt));
    let flat = cap(&doc, plate);
    let (doc, z) = match alone {
        true => (delete(doc, plate), x),
        false => at(doc, plate, [0.0, 3.0, 0.0]),
    };
    let cut = (doc.ids().into_iter())
        .filter(|&id| id != RecipeNodeId::WORLD)
        .collect();
    let (doc, y, _) = side_block(doc, 0.7, 4.0);
    let (doc, x) = match source_named {
        true => source(doc, "M", x),
        false => (doc, x),
    };
    let mut listed = vec![x.into(), y.into()];
    if !alone {
        listed.push(z.into());
    }
    let (doc, u) = assemble(doc, listed);
    let (doc, c) = at(doc, u, [0.0, 7.0, 0.0]);
    Members {
        doc: product(doc, c),
        cut,
        top,
        bolt: b,
        x,
        z: if alone { x } else { z },
        flat,
        u,
        c,
    }
}

/// A split carries each pick whose path goes through a member it cuts, one
/// member or two, whether a named source or the copy itself is listed.
#[test]
fn a_pick_through_a_cut_member_is_kept_by_a_split() {
    for (alone, source_named) in [(true, false), (true, true), (false, false), (false, true)] {
        println!("alone {alone}, a source {source_named}");
        let m = members(alone, source_named);
        let piece = || pick(m.c, &[m.x]);
        let inner = || pick(m.c, &[m.x, m.bolt]);
        let (doc, _) = at(m.doc.clone(), piece(), [5.0, 0.0, 0.0]);
        let (doc, _) = at(doc, inner(), [6.0, 0.0, 0.0]);
        let (doc, _) = at(doc, pick(m.c, &[m.z]), [7.0, 0.0, 0.0]);
        let (doc, p) = named(doc, piece(), "P");
        let (doc, s) = source(doc, "S", p);
        let (doc, _) = at(doc, s, [8.0, 0.0, 0.0]);
        let (doc, _) = named(doc, inner(), "Unread");
        let (doc, _) = unread_selection(doc, piece(), m.top.clone());
        let doc = gap(doc, piece(), m.top.clone()).0;
        // Through a copy of the copy, and through a list that lists the pick.
        let (doc, again) = at(doc, m.c, [0.0, 20.0, 0.0]);
        let (doc, _) = named(doc, pick(again, &[m.x]), "Again");
        let (doc, whole) = assemble(doc, vec![m.u.into()]);
        let (doc, over) = at(doc, whole, [0.0, 30.0, 0.0]);
        let (doc, q) = named(doc, pick(over, &[m.u]), "Q");
        let (doc, _) = named(doc, pick(q, &[m.x]), "OfNamed");
        let (doc, picks) = assemble(doc, vec![piece()]);
        let step = first_read(&doc, doc.operation_of(picks).unwrap());
        let (doc, d) = at(doc, picks, [0.0, 40.0, 0.0]);
        let (doc, _) = named(doc, pick(d, &[step]), "OfAPick");
        split_kept(&doc, &m.cut);
        split_kept(&product(doc, piece()), &m.cut);
    }
}

/// A union names a face by the pick it read it through, and the name goes on
/// with the pick.
#[test]
fn a_face_keyed_by_a_pick_through_a_cut_member_is_kept_by_a_split() {
    let m = members(false, false);
    let (doc, other, _) = side_block(m.doc, 0.7, 50.0);
    let (doc, u) = union(doc, vec![pick(m.c, &[m.z]), other.into()]);
    let face = from(u, first_read(&doc, u), m.flat);
    let body = out(&doc, u);
    let doc = paint(doc, body, face.clone());
    let doc = gap(doc, body, face).0;
    split_kept(&doc, &m.cut);
}

/// A named pick of what is cut, a source of it, and a selection in it, each
/// of which a kept node, the product or nothing reads, stay in the remainder.
#[test]
fn a_named_read_of_what_is_cut_is_kept_by_a_split() {
    for alone in [true, false] {
        let m = members(alone, false);
        let (doc, p) = named(m.doc, pick(m.x, &[m.bolt]), "P");
        let (doc, s) = source(doc, "S", p);
        let (doc, _) = named(doc, pick(m.x, &[m.bolt]), "Unread");
        let (doc, _) = source(doc, "Whole", m.x);
        let (doc, _) = unread_selection(doc, m.x.into(), m.top.clone());
        let (doc, _) = at(doc, p, [5.0, 0.0, 0.0]);
        let (doc, _) = at(doc, s, [6.0, 0.0, 0.0]);
        split_kept(&doc, &m.cut);
        let after = split_kept(&product(doc, s), &m.cut);
        let [p, s] = ["P", "S"].map(|name| after.var_named(name).unwrap());
        assert_eq!(after.source(s).unwrap().read, p, "still over it");
    }
}

/// A named selection that only cut nodes read goes with them, and one of a
/// kind that no seat made for it takes refuses. So does a name that both
/// sides read.
#[test]
fn a_named_read_of_both_sides_or_of_the_cut_alone_is_not_kept() {
    let m = members(true, false);
    let was = m.doc.ids();
    let (doc, measure) = gap(m.doc.clone(), m.x, m.top.clone());
    let top = first_read(&doc, measure);
    let doc = rename(doc, top, "Top");
    let mut cut = m.cut.clone();
    cut.extend(doc.ids().into_iter().filter(|id| !was.contains(id)));
    let split = cut_out(&doc, &cut).unwrap_or_else(|e| panic!("{e}"));
    assert!(split.part.var_named("Top").is_some());
    assert!(split.remainder.var_named("Top").is_none());

    let refused = |doc: &ProfileDoc, cut: &_, named: VarId, because| match cut_out(doc, cut) {
        Err(editor_core::SplitError::NamedReadUncarried { var, why }) => {
            assert_eq!((var.id(), why), (named, because));
        }
        other => panic!("{other:?}"),
    };
    let (doc, up) = direction(m.doc.clone(), m.x, m.top);
    refused(&doc, &m.cut, up, editor_core::NamedUncarried::Unread);

    // The plate's one copy is not where the plate is.
    let posed = members(false, false);
    let plate = posed.flat.node;
    let body = || Operand::Var(out(&posed.doc, plate));
    let refs = vec![
        Operand::select(body(), vec![posed.flat.clone()]),
        Operand::select(body(), vec![foot(&posed.doc, plate)]),
    ];
    let thick = MeasurePrimitive::Gap { outer: 0, inner: 1 };
    let (doc, measure) = fixture::measure_node(&posed.doc, thick, refs);
    let top = first_read(&doc, measure);
    let doc = delete(rename(doc, top, "Top"), measure);
    refused(&doc, &posed.cut, top, editor_core::NamedUncarried::NoCopy);

    let (doc, s) = source(m.doc, "S", m.x);
    let (doc, copy) = at(doc, s, [30.0, 0.0, 0.0]);
    let mut cut = m.cut;
    cut.insert(doc.operation_of(copy).unwrap());
    let (doc, _) = at(doc, s, [33.0, 0.0, 0.0]);
    refused(&doc, &cut, s, editor_core::NamedUncarried::Shared);
}

/// An instance that an index repeats, `c[0]` and `c[1]`, is inlined with
/// every reader of one of its copies, of a list or of one body.
#[test]
fn a_repeated_instance_is_inlined_with_every_reader_of_a_copy() {
    for listed in [true, false] {
        println!("a list {listed}");
        let part = part("repeated-part");
        let (inner, face) = match listed {
            true => (part.doc.clone(), part.whole_cap()),
            false => {
                let whole = product(part.doc.clone(), part.b);
                (whole, part.top.clone())
            }
        };
        let mut store = PartStore::default();
        let doc_ref = store.insert(inner, Tol::witness());
        let doc = ProfileDoc::empty_derived("repeated", Tol::witness());
        let (doc, k) = fixture::index(doc, "k", 2);
        let slide = editor_core::Formula::mul(fixture::scalar_of(k), len(9.0)).expect("a length");
        let values = vec![(editor_core::Coord::slide(editor_core::TargetAxis::Y), slide)];
        let bundle = editor_core::Placed::of(&doc, Vec::new(), values).bundle();
        let world = Operand::Var(VarId::WORLD);
        let (doc, h) = insert(doc, Node::instantiate_part(doc_ref, world.clone(), bundle));
        let doc = fixture::yielded(doc, h);
        let c = out(&doc, h);
        let copy = |i: u32| BodyRead::member(c, &[i]);
        let both = || Bodies::spelled(vec![copy(1), copy(0)]);

        let (doc, u) = insert(doc, Node::Union { members: both() });
        let (doc, a) = insert(doc, Node::Assemble { members: both() });
        let stand = || editor_core::stand().bundle();
        let (doc, whole) = insert(doc, Node::place(copy(1), world.clone(), stand()));
        let (doc, _) = member_source(doc, "S", c);
        let (doc, lid) = block(doc, 0.1, 0.5);
        let (doc, above) = at(doc, lid, [0.0, 0.0, 40.0]);
        let refs = vec![
            Operand::select(copy(1), vec![fixture::marked(h, face)]),
            Operand::select(Operand::Var(above), vec![foot(&doc, lid)]),
        ];
        let gap = MeasurePrimitive::Gap { outer: 0, inner: 1 };
        let (mut doc, _) = fixture::measure_node(&doc, gap, refs);
        if listed {
            let piece = pick(out(&doc, whole), &[part.b]);
            doc = named(doc, piece, "P").0;
        }
        // The feet of the copy, and of the union over the copies, as their
        // own tables name them.
        let ev = fixture::run(&doc, &with_resolver(store.clone()));
        for node in [u, whole] {
            let body = out(&doc, node);
            let foot = (ev.table(body).expect("a table").iter())
                .map(|(name, _)| name)
                .find(|name| {
                    name.kind == editor_core::EntityKind::Face
                        && format!("{name:?}").contains("Cap(Start")
                })
                .expect("a foot")
                .clone();
            doc = paint(doc, body, foot);
        }
        let list = out(&doc, a);
        inlined(&product(doc, list), h, &store);
    }
}
