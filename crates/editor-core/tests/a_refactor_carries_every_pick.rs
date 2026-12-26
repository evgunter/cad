//! probes
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::resolver::PartStore;
use crate::fixture::{self, fname, insert, len, on_frame, square, step, stood};
use editor_core::{
    Bodies, BodyRead, CapEnd, DocEdit, DocRef, EvalOptions, MeasurePrimitive, Node, Operand,
    PartResolver, ProfileDoc, RecipeNodeId, RoleSeg, StableName, ValuePayload, VarDecl, VarId,
    VarName,
};
use geom_core::Tol;
use std::sync::Arc;

type E = DocEdit<editor_core::ProfileProgram>;

fn t() -> Tol {
    Tol::witness()
}
fn out(doc: &ProfileDoc, id: RecipeNodeId) -> VarId {
    doc.output(id, 0).expect("an output")
}
fn name(s: &str) -> VarName {
    VarName::new(s).expect("a name")
}
fn block(doc: ProfileDoc, half: f64, height: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![square(0.0, 0.0, half)],
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(height),
            slide: editor_core::straight(),
        },
    )
}
/// A bare world copy of `body` at `at`.
fn at(doc: ProfileDoc, body: impl Into<Operand>, at: [f64; 3]) -> (ProfileDoc, RecipeNodeId) {
    let id = editor_core::Frame::translation(at);
    let (doc, p) = insert(
        doc.clone(),
        fixture::place_node(
            &doc,
            BodyRead::plain(body.into()),
            editor_core::Placed::of(&doc, Vec::new(), editor_core::test_support::moves_at(&id))
                .bundle(),
        ),
    );
    (doc, p)
}
fn assemble(doc: ProfileDoc, of: Vec<Operand>) -> (ProfileDoc, RecipeNodeId) {
    insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(of.into_iter().map(BodyRead::plain).collect()),
        },
    )
}
fn product(doc: ProfileDoc, read: Operand) -> ProfileDoc {
    step(doc, E::SetProduct { product: Some(read) }).0
}
fn named(doc: ProfileDoc, read: Operand, n: &str) -> (ProfileDoc, VarId) {
    let keep = doc.product();
    let doc = product(doc, read);
    let var = doc.product().unwrap();
    let doc = step(
        doc,
        E::RenameVar {
            var: var.into(),
            name: Some(name(n)),
        },
    )
    .0;
    let doc = step(
        doc,
        E::SetProduct {
            product: keep.map(Operand::Var),
        },
    )
    .0;
    (doc, var)
}
fn source(doc: ProfileDoc, n: &str, read: Operand) -> (ProfileDoc, VarId) {
    let doc = step(
        doc,
        E::DeclareVar {
            name: name(n),
            def: VarDecl::Source(BodyRead::plain(read)),
        },
    )
    .0;
    let var = doc.var_named(n).unwrap();
    (doc, var)
}
fn gap(doc: ProfileDoc, body: Operand, face: StableName) -> ProfileDoc {
    let (doc, lid_block) = block(doc, 0.1, 0.5);
    let (doc, lid) = at(doc, lid_block, [0.0, 0.0, 40.0]);
    fixture::measure_node(
        &doc,
        MeasurePrimitive::Gap { outer: 0, inner: 1 },
        vec![
            Operand::select(body, vec![face]),
            Operand::select(
                Operand::Node(lid),
                vec![fname(lid_block, RoleSeg::Cap(CapEnd::Start))],
            ),
        ],
    )
    .0
}
fn cap(node: RecipeNodeId) -> StableName {
    fname(node, RoleSeg::Cap(CapEnd::End))
}

/// The part: a bolt and a plate, each a world copy, its product their ⊔.
struct Part {
    doc: ProfileDoc,
    bolt: RecipeNodeId,
    b: VarId,
    q: VarId,
}
fn part(label: &str) -> Part {
    let doc = ProfileDoc::empty_derived(label, t());
    let (doc, bolt) = block(doc, 0.2, 1.0);
    let (doc, plate) = block(doc, 0.5, 0.25);
    let (doc, b) = at(doc, bolt, [0.0; 3]);
    let (doc, q) = at(doc, plate, [2.0, 0.0, 0.0]);
    let (doc, whole) = assemble(doc, vec![b.into(), q.into()]);
    let doc = product(doc, Operand::Node(whole));
    let (b, q) = (out(&doc, b), out(&doc, q));
    Part { doc, bolt, b, q }
}
struct Host {
    doc: ProfileDoc,
    store: PartStore,
    h: RecipeNodeId,
    c: VarId,
    p: Part,
}
fn inst(doc: ProfileDoc, r: DocRef) -> (ProfileDoc, RecipeNodeId) {
    insert(doc, fixture::mated_instance(r))
}
/// Whether the host begins as the part does, so the two share ids.
fn host(label: &str, alike: bool) -> Host {
    let p = part(&format!("{label}-part"));
    let mut store = PartStore::default();
    let r = store.insert(p.doc.clone(), t());
    let doc = ProfileDoc::empty_derived(label, t());
    let doc = if alike { block(doc, 0.2, 1.0).0 } else { doc };
    let (doc, h) = inst(doc, r);
    let c = out(&doc, h);
    let doc = product(doc, Operand::Var(c));
    Host { doc, store, h, c, p }
}
fn opts(store: &PartStore) -> EvalOptions {
    fixture::resolver::with_resolver(store.clone())
}
fn extent(doc: &ProfileDoc, store: &PartStore) -> Result<String, String> {
    let ev = fixture::run(doc, &opts(store));
    let body = fixture::product_in_world(doc, &ev, t()).map_err(|e| e.to_string())?;
    let body = topo::test_support::finished("body", body, t());
    let pts = crate::p2_gauges::points(&body);
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for p in &pts {
        for i in 0..3 {
            lo[i] = lo[i].min(p[i]);
            hi[i] = hi[i].max(p[i]);
        }
    }
    Ok(format!("{lo:.6?} {hi:.6?} {}", pts.len()))
}
/// What `doc` says: its product, each named body, each measure, each error.
fn says(doc: &ProfileDoc, store: &PartStore) -> Result<Vec<String>, String> {
    let text = editor_core::save(doc, t()).map_err(|e| format!("SAVE: {e}"))?;
    let loaded = editor_core::load(&text, t()).map_err(|e| format!("LOAD: {e}"))?;
    let _ = loaded;
    let mut said = Vec::new();
    let ev = fixture::run(doc, &opts(store));
    for id in doc.ids() {
        if let Some(e) = ev.node_error(id) {
            return Err(format!("NODE {id}: {}", e.kind));
        }
        if let Some(ValuePayload::Measure { value, .. }) = ev.value(id).map(|v| &v.payload) {
            said.push(format!("measure {value:.6}"));
        }
    }
    said.push(format!("product {}", extent(doc, store)?));
    let mut names: Vec<(String, VarId)> = doc
        .vars()
        .keys()
        .filter_map(|&v| Some((doc.var_name(v)?.as_str().to_string(), v)))
        .filter(|&(_, v)| doc.var(v).unwrap().kind() == editor_core::VarKind::Body)
        .collect();
    names.sort();
    for (n, v) in names {
        let d = doc
            .apply(&E::SetProduct { product: Some(Operand::Var(v)) }, t())
            .map_err(|e| format!("{n}: {e}"))?
            .doc;
        said.push(format!("{n} {}", extent(&d, store).map_err(|e| format!("{n}: {e}"))?));
    }
    Ok(said)
}
/// `h` inlined, then flattened, each saying what `doc` said.
fn kept(label: &str, doc: &ProfileDoc, h: RecipeNodeId, store: &PartStore) -> Vec<String> {
    let r: Arc<dyn PartResolver> = Arc::new(store.clone());
    let mut bad = Vec::new();
    let before = match says(doc, store) {
        Ok(s) => s,
        Err(e) => return vec![format!("{label}: PREMISE {e}")],
    };
    let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut bad = Vec::new();
        let back = match editor_core::inline(doc, h, &r, t()) {
            Ok(b) => b,
            Err(e) => return vec![format!("{label}: INLINE refused {e}")],
        };
        match says(&back.doc, store) {
            Ok(s) if s == before => {}
            Ok(s) => bad.push(format!("{label}: inline says {s:?} not {before:?}")),
            Err(e) => bad.push(format!("{label}: inline {e}")),
        }
        match editor_core::flatten(&back.doc, back.placement, t()) {
            Err(e) => bad.push(format!("{label}: FLATTEN refused {e}")),
            Ok(f) => match says(&f.doc, store) {
                Ok(s) if s == before => {}
                Ok(s) => bad.push(format!("{label}: flatten says {s:?} not {before:?}")),
                Err(e) => bad.push(format!("{label}: flatten {e}")),
            },
        }
        bad
    }));
    match got {
        Ok(b) => bad.extend(b),
        Err(e) => bad.push(format!(
            "{label}: PANIC {:?}",
            e.downcast_ref::<String>().map(String::as_str).or(e.downcast_ref::<&str>().copied())
        )),
    }
    bad
}
fn pick(c: impl Into<Operand>, of: &[VarId]) -> Operand {
    Operand::pick(c, of.to_vec())
}

#[test]
fn probes() {
    let mut bad: Vec<String> = Vec::new();
    for alike in [false, true] {
        let l = |s: &str| format!("{s}{}", if alike { "-alike" } else { "" });
        let mk = |s: &str| host(&l(s), alike);
        let mut go = |s: &str, doc: &ProfileDoc, h, store: &PartStore| {
            let b = kept(&l(s), doc, h, store);
            println!("{} {}", l(s), if b.is_empty() { "ok" } else { "BAD" });
            for x in &b {
                println!("    {x}");
            }
            bad.extend(b);
        };
        {
            let k = mk("anon-product");
            let d = product(k.doc, pick(k.c, &[k.p.b]));
            go("anon-product", &d, k.h, &k.store);
        }
        {
            let k = mk("named-product");
            let (d, v) = named(k.doc, pick(k.c, &[k.p.b]), "P");
            go("named-product", &product(d, v.into()), k.h, &k.store);
        }
        {
            let k = mk("named-unread");
            let (d, _) = named(k.doc, pick(k.c, &[k.p.b]), "P");
            go("named-unread", &d, k.h, &k.store);
        }
        {
            let k = mk("named-two-seats");
            let (d, v) = named(k.doc, pick(k.c, &[k.p.b]), "P");
            let (d, a) = assemble(d, vec![v.into()]);
            let (d, r) = at(d, v, [5.0, 0.0, 0.0]);
            let (d, w) = assemble(d, vec![a.into(), r.into()]);
            go("named-two-seats", &product(d, w.into()), k.h, &k.store);
        }
        {
            let k = mk("anon-placed");
            let (d, r) = at(k.doc, pick(k.c, &[k.p.b]), [5.0, 0.0, 0.0]);
            go("anon-placed", &product(d, r.into()), k.h, &k.store);
        }
        {
            let k = mk("source-of-named");
            let (d, v) = named(k.doc, pick(k.c, &[k.p.b]), "P");
            let (d, s) = source(d, "S", v.into());
            let (d, r) = at(d, s, [5.0, 0.0, 0.0]);
            let d = gap(d, s.into(), cap(k.p.bolt));
            let d = gap(d, v.into(), cap(k.p.bolt));
            go("source-of-named", &product(d, r.into()), k.h, &k.store);
        }
        {
            let k = mk("select-anon");
            let d = gap(k.doc, pick(k.c, &[k.p.b]), cap(k.p.bolt));
            go("select-anon", &d, k.h, &k.store);
        }
        {
            let k = mk("select-named");
            let (d, v) = named(k.doc, pick(k.c, &[k.p.b]), "P");
            let d = gap(d, v.into(), cap(k.p.bolt));
            let d = gap(d, v.into(), cap(k.p.bolt));
            go("select-named", &d, k.h, &k.store);
        }
        for by_name in [false, true] {
            let s = format!("through-assembly-{by_name}");
            let k = mk(&s);
            let (d, y) = block(k.doc, 0.3, 0.7);
            let (d, y) = at(d, y, [-3.0, 0.0, 0.0]);
            let (d, u) = assemble(d, vec![k.c.into(), y.into()]);
            let (d, c2) = at(d, u, [0.0, 7.0, 0.0]);
            let c2 = out(&d, c2);
            let bolt = pick(c2, &[k.c, k.p.b]);
            let (d, r) = if by_name {
                let (d, p) = named(d, pick(c2, &[k.c]), "P");
                let (d, _) = named(d, pick(p, &[k.p.b]), "PB");
                let (d, _) = source(d, "S", p.into());
                at(d, pick(p, &[k.p.b]), [5.0, 0.0, 0.0])
            } else {
                at(d, bolt, [5.0, 0.0, 0.0])
            };
            let whole = StableName {
                kind: editor_core::EntityKind::Face,
                node: k.h,
                path: vec![RoleSeg::Copy(
                    StableName {
                        kind: editor_core::EntityKind::Face,
                        node: k.p.doc.operation_of(k.p.doc.product().unwrap()).unwrap(),
                        path: vec![RoleSeg::From {
                            read: k.p.b,
                            of: cap(k.p.bolt).into(),
                        }],
                    }
                    .into(),
                )],
            };
            let d = gap(d, pick(c2, &[k.c]), whole);
            go(&s, &product(d, r.into()), k.h, &k.store);
        }
        for by_name in [false, true] {
            let s = format!("member-is-a-pick-{by_name}");
            let k = mk(&s);
            let (d, y) = block(k.doc, 0.3, 0.7);
            let (d, y) = at(d, y, [-3.0, 0.0, 0.0]);
            let (d, m) = if by_name {
                let (d, p) = named(d, pick(k.c, &[k.p.b]), "P");
                (d, Operand::Var(p))
            } else {
                (d, pick(k.c, &[k.p.b]))
            };
            let (d, u) = assemble(d, vec![m, y.into()]);
            let Some(Node::Assemble { members }) = d.node(u) else { panic!() };
            let v = members.seated()[0].1.read;
            let (d, c2) = at(d, u, [0.0, 7.0, 0.0]);
            let (d, r) = at(d.clone(), pick(out_op(&d, c2), &[v]), [5.0, 0.0, 0.0]);
            go(&s, &product(d, r.into()), k.h, &k.store);
        }
        {
            let k = mk("copy-of-the-instance");
            let (d, c2) = at(k.doc, k.c, [0.0, 7.0, 0.0]);
            let c2 = out(&d, c2);
            let (d, p) = named(d, pick(c2, &[k.p.q]), "P");
            let (d, r) = at(d, pick(c2, &[k.p.b]), [5.0, 0.0, 0.0]);
            let d = gap(d, pick(c2, &[k.p.b]), cap(k.p.bolt));
            let _ = p;
            go("copy-of-the-instance", &product(d, r.into()), k.h, &k.store);
        }
        {
            let k = mk("pick-of-a-source");
            let (d, s) = source(k.doc, "S", k.c.into());
            let (d, p) = named(d, pick(s, &[k.p.b]), "P");
            go("pick-of-a-source", &product(d, p.into()), k.h, &k.store);
        }
        {
            let k = mk("twice");
            let r = match k.doc.node(k.h) {
                Some(Node::InstantiatePart { doc_ref, .. }) => *doc_ref,
                _ => panic!(),
            };
            let (d, h2) = inst(k.doc, r);
            let c2 = out(&d, h2);
            let (d, _) = named(d, pick(k.c, &[k.p.b]), "P1");
            let (d, _) = named(d, pick(c2, &[k.p.b]), "P2");
            let (d, u) = assemble(d, vec![pick(k.c, &[k.p.b]), pick(c2, &[k.p.q])]);
            go("twice", &product(d, u.into()), k.h, &k.store);
        }
        {
            let k = mk("appearance");
            let (d, v) = named(k.doc, pick(k.c, &[k.p.b]), "P");
            let applied = d.apply(
                &E::SetAppearance {
                    body: v,
                    name: cap(k.p.bolt),
                    attr: editor_core::appearance::Attr::Color(editor_core::appearance::Rgba8::opaque(1, 2, 3)),
                },
                t(),
            );
            match applied {
                Ok(d) => {
                    let d = d.doc;
                    go("appearance", &d, k.h, &k.store);
                    let r: Arc<dyn PartResolver> = Arc::new(k.store.clone());
                    let f = |d: &ProfileDoc| {
                        println!("   appearance {:?}", d.appearance().iter().map(|(k, _)| (k.at, d.var_name(k.at), k.name.clone())).collect::<Vec<_>>());
                    };
                    f(&d);
                    if let Ok(b) = editor_core::inline(&d, k.h, &r, t()) {
                        f(&b.doc);
                        if let Ok(x) = editor_core::flatten(&b.doc, b.placement, t()) {
                            f(&x.doc);
                        }
                    }
                }
                Err(e) => println!("appearance at a pick refused: {e}"),
            }
        }
        {
            let k = mk("union-of-named");
            let (d, v) = named(k.doc, pick(k.c, &[k.p.b]), "P");
            let (d, y) = block(d, 0.1, 3.0);
            let (d, y) = at(d, y, [0.0, 0.0, 0.0]);
            let (d, u) = insert(d, Node::Union { members: Bodies::spelled(vec![BodyRead::plain(v), y.into()]) });
            let ev = fixture::run(&d, &opts(&k.store));
            if let Some(e) = ev.node_error(u) {
                println!("union premise {}", e.kind);
            }
            let n = editor_core::all_faces(&ev, u).into_iter().find(|n| format!("{n:?}").contains("Cap(End)")).expect("a cap");
            println!("   union face {n:?}");
            let d = gap(d, u.into(), n);
            go("union-of-named", &product(d, u.into()), k.h, &k.store);
        }
        // A part of a part.
        for deep in [false, true] {
            let s = format!("nested-{deep}");
            let k = mk(&s);
            // k.doc is the middle part: ⊔(k.c, y).
            let (d, y) = block(k.doc, 0.3, 0.7);
            let (d, y) = at(d, y, [-3.0, 0.0, 0.0]);
            let (d, u) = assemble(d, vec![k.c.into(), y.into()]);
            let mid = product(d, u.into());
            let mut store = k.store.clone();
            let r = store.insert(mid.clone(), t());
            let doc = ProfileDoc::empty_derived(&l(&format!("{s}-outer")), t());
            let doc = if alike { block(doc, 0.2, 1.0).0 } else { doc };
            let (doc, h) = inst(doc, r);
            let c = out(&doc, h);
            let read = if deep { pick(c, &[k.c, k.p.b]) } else { pick(c, &[k.c]) };
            let (doc, p) = named(doc, read.clone(), "P");
            let ev = fixture::run(&product(doc.clone(), p.into()), &opts(&store));
            let _ = ev;
            let bare = if deep { cap(k.p.bolt) } else {
                StableName {
                        kind: editor_core::EntityKind::Face,
                        node: k.p.doc.operation_of(k.p.doc.product().unwrap()).unwrap(),
                        path: vec![RoleSeg::From {
                            read: k.p.b,
                            of: cap(k.p.bolt).into(),
                        }],
                    }
            };
            let marked = StableName { kind: editor_core::EntityKind::Face, node: k.h, path: vec![RoleSeg::Copy(bare.into())] };
            let doc = gap(doc, read, marked);
            go(&s, &product(doc, p.into()), h, &store);
        }
        // An inner ⊔.
        {
            let doc = ProfileDoc::empty_derived(&l("inner-part"), t());
            let (doc, bolt) = block(doc, 0.2, 1.0);
            let (doc, plate) = block(doc, 0.5, 0.25);
            let (doc, b) = at(doc, bolt, [0.0; 3]);
            let (doc, q) = at(doc, plate, [2.0, 0.0, 0.0]);
            let (doc, pair) = assemble(doc, vec![b.into(), q.into()]);
            let (doc, c) = at(doc, plate, [-2.0, 0.0, 0.0]);
            let (doc, whole) = assemble(doc, vec![pair.into(), c.into()]);
            let sub = product(doc, whole.into());
            let mut store = PartStore::default();
            let r = store.insert(sub.clone(), t());
            let doc = ProfileDoc::empty_derived(&l("inner"), t());
            let (doc, h) = inst(doc, r);
            let c = out(&doc, h);
            let (doc, p) = named(doc, pick(c, &[out(&sub, pair), out(&sub, b)]), "P");
            let (doc, pp) = named(doc, pick(c, &[out(&sub, pair)]), "PP");
            let (doc, x) = at(doc, pick(pp, &[out(&sub, q)]), [4.0; 3]);
            let _ = p;
            go("inner", &product(doc, x.into()), h, &store);
        }
        // A union over a pick of a whole instance: its mark goes.
        for by_name in [false, true] {
            let s = format!("solo-{by_name}");
            let solo = ProfileDoc::empty_derived(&l(&format!("{s}-in")), t());
            let (solo, bolt) = block(solo, 0.2, 1.0);
            let (solo, w) = at(solo, bolt, [0.0; 3]);
            let solo = product(solo, w.into());
            let mut store = PartStore::default();
            let r = store.insert(solo.clone(), t());
            let mid = ProfileDoc::empty_derived(&l(&format!("{s}-mid")), t());
            let (mid, y) = block(mid, 0.3, 0.7);
            let (mid, y) = at(mid, y, [-3.0, 0.0, 0.0]);
            let (mid, i) = inst(mid, r);
            let i = out(&mid, i);
            let (mid, u) = assemble(mid, vec![i.into(), y.into()]);
            let mid = product(mid, u.into());
            let r = store.insert(mid, t());
            let doc = ProfileDoc::empty_derived(&l(&format!("{s}-outer")), t());
            let doc = if alike { block(doc, 0.2, 1.0).0 } else { doc };
            let (doc, h) = inst(doc, r);
            let c = out(&doc, h);
            let read = pick(c, &[i]);
            let (doc, read) = if by_name {
                let (d, p) = named(doc, read, "P");
                (d, Operand::Var(p))
            } else { (doc, read) };
            let (doc, x) = at(doc, read.clone(), [0.0; 3]);
            let (doc, z) = block(doc, 0.1, 3.0);
            let (doc, z) = at(doc, z, [0.0; 3]);
            let (doc, un) = insert(doc, Node::Union { members: Bodies::spelled(vec![BodyRead::plain(read.clone()), z.into()]) });
            let ev = fixture::run(&doc, &opts(&store));
            if let Some(e) = ev.node_error(un) { println!("solo premise {}", e.kind); }
            let top = |n: &StableName| format!("{n:?}").contains("Cap(End)");
            let of_pick = editor_core::all_faces(&ev, x).into_iter().find(top).expect("cap");
            let of_union: Vec<_> = editor_core::all_faces(&ev, un).into_iter().filter(top).collect();
            println!("   pick {of_pick:?}\n   union {of_union:?}");
            let mut doc = gap(doc, read, of_pick);
            for n in of_union { doc = gap(doc, un.into(), n); }
            go(&s, &product(doc, un.into()), h, &store);
        }
        for named_pose in [false, true] {
            let s = format!("pose-{named_pose}");
            let k = mk(&s);
            let (d, y) = block(k.doc, 0.3, 2.0);
            let (d, y) = at(d, y, [0.0; 3]);
            let tool = Operand::Pose(Box::new(editor_core::pose::PoseDef::Plane {
                face: Operand::select(pick(k.c, &[k.p.b]), vec![cap(k.p.bolt)]),
            }));
            let (d, sp) = insert(d, Node::Split { target: y.into(), tool: tool.into() });
            let d = if named_pose {
                let var = d.node(sp).unwrap().operand_rows().into_iter()
                    .find(|(s, _)| *s == editor_core::OperandSlot::Tool).unwrap().1;
                step(d, E::RenameVar { var: var.into(), name: Some(name("mid")) }).0
            } else { d };
            let (d, r) = at(d, Operand::output(sp, 0), [5.0, 0.0, 0.0]);
            go(&s, &product(d, r.into()), k.h, &k.store);
        }
        {
            let k = mk("named-selection");
            let d = gap(k.doc, pick(k.c, &[k.p.b]), cap(k.p.bolt));
            let (id, var) = d.ids().into_iter().find_map(|id| {
                let n = d.node(id)?;
                matches!(n, Node::Measure { .. }).then(|| (id, n.operand_rows()[0].1))
            }).unwrap();
            let d = step(d, E::RenameVar { var: var.into(), name: Some(name("top")) }).0;
            go("named-selection", &d, k.h, &k.store);
            let d = step(d, E::DeleteNode { id }).0;
            println!("unread selection held {}", d.var_named("top").is_some());
            go("named-selection-unread", &d, k.h, &k.store);
        }
        // The part has picks of its own.
        for (s, unread) in [("part-picks", false), ("part-picks-unread", true)] {
            let p = part(&l(s));
            let whole = p.doc.product().unwrap();
            let (d, c) = at(p.doc, whole, [0.0, 3.0, 0.0]);
            let c = out(&d, c);
            let (d, v) = named(d, pick(c, &[p.b]), "P");
            let d = if unread { product(d, c.into()) } else {
                let (d, x) = at(d, v, [0.0; 3]);
                let (d, y) = at(d, pick(c, &[p.q]), [0.0; 3]);
                let (d, w) = assemble(d, vec![x.into(), y.into()]);
                product(d, w.into())
            };
            let mut store = PartStore::default();
            let r = store.insert(d.clone(), t());
            let doc = ProfileDoc::empty_derived(&l(&format!("{s}-h")), t());
            let doc = if alike { block(doc, 0.2, 1.0).0 } else { doc };
            let (doc, h) = inst(doc, r);
            let c = out(&doc, h);
            go(s, &product(doc, c.into()), h, &store);
        }
    }
    let _ = stood(BodyRead::plain(Operand::Var(VarId::WORLD)));
    println!("{} BAD", bad.len());
}
fn out_op(doc: &ProfileDoc, id: RecipeNodeId) -> Operand {
    Operand::Var(out(doc, id))
}
