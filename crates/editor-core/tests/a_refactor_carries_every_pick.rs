//! **An inline and a flatten keep every pick of the copy they replace**:
//! each named body, each measure and the product say after either verb
//! what they said before it, and the document saves and loads, whichever
//! step of a pick's path the copy is, and whether a seat, a definition,
//! the product or nothing reads the pick.
//!
//! The host begins as its part does, so the two hold some of the same ids:
//! a step read in the wrong document's ids is then a step of another body,
//! and not one that is missing.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::resolver::{PartStore, with_resolver};
use crate::fixture::{self, fname, len, on_frame, square, step};
use editor_core::{
    Bodies, BodyRead, CapEnd, DocEdit, FlattenError, InlineError, MeasurePrimitive, Node, Operand,
    OperandSlot, PartResolver, ProfileDoc, RecipeNodeId, RoleSeg, StableName, ValuePayload,
    VarDecl, VarId, VarName,
};
use geom_core::Tol;
use std::sync::Arc;

type Edit = DocEdit<editor_core::ProfileProgram>;

fn out(doc: &ProfileDoc, id: RecipeNodeId) -> VarId {
    doc.output(id, 0).expect("an output")
}

/// `node` inserted, and the product left as it is.
fn insert(doc: ProfileDoc, node: editor_core::AuthoredNode) -> (ProfileDoc, RecipeNodeId) {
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

/// The copy of `body` in the world, slid by `by`.
fn at(doc: ProfileDoc, body: impl Into<Operand>, by: [f64; 3]) -> (ProfileDoc, VarId) {
    let moves = editor_core::test_support::moves_at(&editor_core::Frame::translation(by));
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
fn named(doc: ProfileDoc, read: Operand, name: &str) -> (ProfileDoc, VarId) {
    let (doc, seat) = at(doc, read, [0.0; 3]);
    let seat = doc.operation_of(seat).expect("a placement");
    let source = doc.copied_read(seat).expect("a placement's source");
    let pick = doc.source(source).expect("a source").read;
    (delete(rename(doc, pick, name), seat), pick)
}

fn source(doc: ProfileDoc, name: &str, read: VarId) -> (ProfileDoc, VarId) {
    let declare = Edit::DeclareVar {
        name: VarName::new(name).expect("a name"),
        def: VarDecl::Source(BodyRead::plain(Operand::Var(read))),
    };
    let doc = step(doc, declare).0;
    let var = doc.var_named(name).expect("just declared");
    (doc, var)
}

fn pick(copy: VarId, of: &[VarId]) -> Operand {
    Operand::pick(copy, of.to_vec())
}

fn cap(node: RecipeNodeId) -> StableName {
    fname(node, RoleSeg::Cap(CapEnd::End))
}

/// The gap from `body`'s `face` up to a lid far above it.
fn gap(doc: ProfileDoc, body: impl Into<Operand>, face: StableName) -> (ProfileDoc, RecipeNodeId) {
    let (doc, lid) = block(doc, 0.1, 0.5);
    let (doc, above) = at(doc, lid, [0.0, 0.0, 40.0]);
    let foot = fname(lid, RoleSeg::Cap(CapEnd::Start));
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
        let of = cap(self.bolt).into();
        fname(list, RoleSeg::From { read: self.b, of })
    }
}

/// A part instanced in a document that begins as it does.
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

/// The names of the bodies `doc` holds.
fn body_names(doc: &ProfileDoc) -> Vec<String> {
    let mut names: Vec<String> = (doc.vars().iter())
        .filter(|(_, held)| held.kind() == editor_core::VarKind::Body)
        .filter_map(|(&var, _)| Some(doc.var_name(var)?.as_str().to_owned()))
        .collect();
    names.sort();
    names
}

/// **What `doc` says**: its measures, its product, and where the body
/// under each of `names` is. `doc` saves and loads, and no node refuses.
fn says(doc: &ProfileDoc, store: &PartStore, names: &[String]) -> Vec<String> {
    let text = editor_core::save(doc, Tol::witness()).expect("saves");
    editor_core::load(&text, Tol::witness()).expect("loads");
    let mut shown = doc.clone();
    let mut copies = Vec::new();
    for name in names {
        let var = doc
            .var_named(name)
            .unwrap_or_else(|| panic!("{name} is gone"));
        let copy;
        (shown, copy) = at(shown, var, [0.0; 3]);
        copies.push((name, shown.operation_of(copy).expect("a placement")));
    }
    let ev = fixture::run(&shown, &with_resolver(store.clone()));
    let mut said = Vec::new();
    for id in shown.ids() {
        if let Some(error) = ev.node_error(id) {
            panic!("{id} refuses: {}", error.kind);
        }
        if let Some(ValuePayload::Measure { value, .. }) = ev.value(id).map(|v| &v.payload) {
            said.push(format!("a measure of {value:.6}"));
        }
    }
    let whole = fixture::product_in_world(&shown, &ev, Tol::witness()).expect("gathers");
    let whole = topo::test_support::finished("product", whole, Tol::witness());
    said.push(format!("the product at {}", extent(&whole)));
    for (name, copy) in copies {
        let body = crate::p2_gauges::body_of(&ev, copy);
        said.push(format!("{name} at {}", extent(&body)));
    }
    said
}

/// `host.h` inlined into `doc`, checked to say `before`.
fn inlined(doc: &ProfileDoc, host: &Host, before: &[String]) -> editor_core::InlineOutcome {
    let store: Arc<dyn PartResolver> = Arc::new(host.store.clone());
    let inlined = editor_core::inline(doc, host.h, &store, Tol::witness())
        .unwrap_or_else(|e| panic!("inline: {e}"));
    let after = says(&inlined.doc, &host.store, &body_names(doc));
    assert_eq!(after, before, "inlined");
    inlined
}

/// `host.h` inlined into `doc`, and that flattened, each checked to say
/// what `doc` does.
fn kept(doc: &ProfileDoc, host: &Host) -> [ProfileDoc; 2] {
    let names = body_names(doc);
    let before = says(doc, &host.store, &names);
    let inlined = inlined(doc, host, &before);
    let flat = editor_core::flatten(&inlined.doc, inlined.placement, Tol::witness())
        .unwrap_or_else(|e| panic!("flatten: {e}"));
    assert_eq!(says(&flat.doc, &host.store, &names), before, "flattened");
    [inlined.doc, flat.doc]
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
    let (doc, _) = gap(doc, p, cap(part.bolt));
    let (doc, _) = gap(doc, s, cap(part.bolt));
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
    let (doc, _) = gap(doc, pick(host.c, &[part.b]), cap(part.bolt));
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
    let marked = fname(host.h, RoleSeg::Copy(part.whole_cap().into()));
    let (doc, _) = gap(doc, p, marked);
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
    let (doc, _) = gap(doc, pick(c2, &[part.b]), cap(part.bolt));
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
    let (doc, _) = gap(doc, host.c, part.whole_cap());
    let (doc, _) = gap(doc, c2, part.whole_cap());
    for after in kept(&doc, &host) {
        for name in ["OtherBolt", "OtherPlate"] {
            assert_eq!(after.var_named(name), doc.var_named(name), "{name}'s id");
        }
    }
}

/// A part that instances the bolted part, and lists its copy: a step in
/// that part's ids crosses as it is, though the outer part has the same id.
#[test]
fn a_pick_into_a_nested_part_is_kept() {
    let (part, mid) = bolted("pick-nested");
    let (doc, y) = block(mid.doc.clone(), 0.3, 0.7);
    let (doc, y) = at(doc, y, [-3.0, 0.0, 0.0]);
    let (doc, list) = assemble(doc, vec![mid.c.into(), y.into()]);
    let host = host("pick-nested-host", mid.store, &product(doc, list));
    let marked = |name: StableName| fname(mid.h, RoleSeg::Copy(name.into()));
    let (doc, p) = named(host.doc.clone(), pick(host.c, &[mid.c]), "P");
    let (doc, _) = gap(doc, p, marked(part.whole_cap()));
    let (doc, bolt) = named(doc, pick(host.c, &[mid.c, part.b]), "Bolt");
    let (doc, _) = gap(doc, bolt, marked(cap(part.bolt)));
    let (doc, _) = named(doc, pick(p, &[part.q]), "Plate");
    kept(&product(doc, p), &host);
}

/// The piece is itself an instance's copy, whose names the pick marks and
/// that copy holds bare: a union over the pick carries them in.
#[test]
fn a_name_carried_in_through_a_pick_is_kept() {
    let solo = ProfileDoc::empty_derived("pick-carried-solo", Tol::witness());
    let (solo, bolt) = block(solo, 0.2, 1.0);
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
    let of = fname(mid.h, RoleSeg::Copy(cap(bolt).into())).into();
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
/// them.
#[test]
fn a_part_that_picks_is_inlined_with_its_picks() {
    let part = part("pick-of-part");
    let whole = part.doc.product().unwrap();
    let (doc, c) = at(part.doc.clone(), whole, [0.0, 3.0, 0.0]);
    let (doc, p) = named(doc, pick(c, &[part.b]), "P");
    let (doc, _) = source(doc, "S", p);
    let (doc, _) = named(doc, pick(c, &[part.q]), "Q");
    let (doc, x) = at(doc, p, [0.0; 3]);
    let inner = product(doc, x);
    let host = host("pick-of-part-host", PartStore::default(), &inner);
    let names = body_names(&inner);
    assert_eq!(names, ["P", "Q", "S"]);
    let before = says(&inner, &host.store, &names);
    for after in kept(&host.doc, &host) {
        assert_eq!(says(&after, &host.store, &names), before);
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
    let face = Operand::select(host.c, vec![part.whole_cap()]);
    let (doc, first) = split(doc, fixture::plane(face));
    let level = tool(&doc, first);
    let (doc, second) = split(rename(doc, level, "Level"), Operand::Var(level));
    let face = Operand::select(pick(host.c, &[part.b]), vec![part.whole_cap()]);
    let (doc, _) = split(doc, fixture::plane(face));
    let (doc, measure) = gap(doc, pick(host.c, &[part.b]), cap(part.bolt));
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
/// the instance's did, and has the name.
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
    let of = cap(base).into();
    let listed = fname(
        doc.operation_of(list).unwrap(),
        RoleSeg::From { read: y, of },
    );
    let mate = fixture::same(
        fixture::plane(Operand::select(host.c, vec![part.whole_cap()])),
        fixture::plane(Operand::select(pick(c2, &[y]), vec![listed])),
    );
    let (doc, _) = fixture::constrain_at(doc, host.h, mate);
    let own = (doc.node(host.h).unwrap().bundle().unwrap().iter())
        .find_map(editor_core::Constraint::mate)
        .expect("the mate just written")
        .on
        .read;
    let doc = rename(doc, own, "Own");
    let before = says(&doc, &host.store, &[]);
    let after = inlined(&doc, &host, &before).doc;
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
        let on = Operand::select(body, vec![part.whole_cap()]);
        let to = Operand::select(y, vec![cap(base)]);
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

/// Only a seat mints a selection, so one that nothing reads cannot be
/// written again, and either verb refuses rather than leave it reading a
/// pick of nothing.
#[test]
fn a_named_selection_that_nothing_reads_refuses() {
    let (part, host) = bolted("selection-unread");
    let store: Arc<dyn PartResolver> = Arc::new(host.store.clone());
    let body = pick(host.c, &[part.b]);
    let (doc, top) = unread_selection(host.doc.clone(), body, cap(part.bolt));
    match editor_core::inline(&doc, host.h, &store, Tol::witness()) {
        Err(InlineError::UnreadOfCopy { var }) => assert_eq!(var.id(), top),
        other => panic!("{other:?}"),
    }
    let inlined = editor_core::inline(&host.doc, host.h, &store, Tol::witness()).unwrap();
    let doc = inlined.doc;
    let copied = doc.copied_read(inlined.placement).unwrap();
    let list = doc.operation_of(copied).unwrap();
    let body = pick(out(&doc, inlined.placement), &[first_read(&doc, list)]);
    let (doc, top) = unread_selection(doc, body, cap(inlined.node_map[&part.bolt]));
    match editor_core::flatten(&doc, inlined.placement, Tol::witness()) {
        Err(FlattenError::UnreadOfCopy { var }) => assert_eq!(var.id(), top),
        other => panic!("{other:?}"),
    }
}

/// The part's, for the same reason, refuses as an unread pose of it does.
#[test]
fn a_named_selection_nothing_in_the_part_reads_refuses() {
    let part = part("part-selection");
    let (doc, top) = unread_selection(part.doc.clone(), part.b.into(), cap(part.bolt));
    let host = host("part-selection-host", PartStore::default(), &doc);
    let store: Arc<dyn PartResolver> = Arc::new(host.store.clone());
    match editor_core::inline(&host.doc, host.h, &store, Tol::witness()) {
        Err(InlineError::UnreadPose { var }) => assert_eq!(var.id(), top),
        other => panic!("{other:?}"),
    }
}
