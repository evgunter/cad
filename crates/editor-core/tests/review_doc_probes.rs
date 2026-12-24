//! Review probes, beside the draft's suite. Not for merging.
use super::*;
use editor_core::coincide::{Map, construction};
use editor_core::{BodyRead, DocEdit, Formula, SlotValue, VarId};

fn walked(doc: &ProfileDoc, node: RecipeNodeId, name: &StableName) -> String {
    let read = doc.output(node, 0).expect("a body");
    match construction(doc, read, name, Tol::witness()) {
        Ok(c) => format!("Ok({c:?})"),
        Err(e) => format!("Err({e})"),
    }
}

fn node_ok(doc: &ProfileDoc, node: RecipeNodeId) {
    let ev = eval::<f64>(doc);
    let _ = body(&ev, node);
}

/// A draft of a pick of a copy: is a face it left alone the source's?
#[test]
fn p1_draft_of_a_pick() {
    let (doc, bolt) = block();
    let (doc, plate) = slab(doc, vec![rect((10.0, 12.0), (0.0, 1.0))], 1.0);
    // pair = copy(bolt) ⊔ copy(plate), in one space
    let (doc, ca) = fixture::insert(doc, fixture::stood(Operand::output(bolt, 0)));
    let (doc, cb) = fixture::insert(doc, fixture::stood(Operand::output(plate, 0)));
    let (doc, pair) = fixture::insert(
        doc,
        Node::Assemble {
            members: editor_core::Bodies::Spelled(vec![
                editor_core::Spell::One(BodyRead::plain(Operand::output(ca, 0))),
                editor_core::Spell::One(BodyRead::plain(Operand::output(cb, 0))),
            ]),
        },
    );
    let (doc, copy) = fixture::insert(doc, fixture::stood(Operand::output(pair, 0)));
    let of = doc.output(ca, 0).unwrap();
    let pick = || Operand::pick(Operand::Node(copy), vec![of]);
    let cap = fname(bolt, RoleSeg::Cap(CapEnd::End));
    let plane = fixture::plane(Operand::select(pick(), vec![cap.clone()]));
    let low = fixture::plane(Operand::select(
        pick(),
        vec![fname(bolt, RoleSeg::Cap(CapEnd::Start))],
    ));
    let walls = sides(&doc, bolt);
    let (doc, draft) = fixture::insert(
        doc,
        Node::draft(
            pick(),
            walls,
            low,
            RoleRead::through(plane, PoseRole::Normal),
            ang(TWO),
        ),
    );
    let edge = fixture::prism_edges(&doc, bolt, 4)[2].clone();
    let (doc, fillet) = fixture::insert(doc, Node::fillet(pick(), len(0.1), vec![edge]));
    let ev = eval::<f64>(&doc);
    volume_is(body(&ev, draft), block_volume(0.0, TWO));
    let _ = body(&ev, fillet);
    println!("draft of a pick, cap : {}", walked(&doc, draft, &cap));
    let t = ev.table_at(fillet).unwrap();
    for (n, _) in t
        .iter()
        .filter(|(n, _)| n.kind == EntityKind::Face && format!("{n:?}").contains("Cap(End)"))
    {
        println!("fillet of a pick, cap: {}", walked(&doc, fillet, n));
    }
    // a second reader straight at the pick, through a source copy
    let (doc, straight) = fixture::insert(doc, fixture::stood(BodyRead::plain(pick())));
    println!("copy of the pick, cap: {}", walked(&doc, straight, &cap));
}

/// Two members of one family of extrudes of two heights, each read by a
/// one-body verb: are their caps "one construction"?
#[test]
fn p2_members() {
    let doc = empty("probe_members");
    let (doc, k) = fixture::index(doc, "k", 2);
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![rect((0.0, 4.0), (0.0, 3.0))])),
    );
    let h = Formula::add(
        len(2.0),
        Formula::mul(fixture::scalar_of(k), len(0.5)).unwrap(),
    )
    .unwrap();
    let (doc, fam) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: h,
        },
    );
    let doc = fixture::yielded(doc, fam);
    let cap = fname(fam, RoleSeg::Cap(CapEnd::End));
    let walls = sides(&doc, fam);
    let mut doc = doc;
    let mut drafts = Vec::new();
    let mut fillets = Vec::new();
    let mut splits = Vec::new();
    for i in 0..2 {
        let read = || BodyRead::member(fam, &[i]);
        let sel =
            |end| fixture::plane(Operand::select(read(), vec![fname(fam, RoleSeg::Cap(end))]));
        let (d, n) = fixture::insert(
            doc,
            Node::draft(
                read(),
                walls.clone(),
                sel(CapEnd::Start),
                RoleRead::through(sel(CapEnd::End), PoseRole::Normal),
                ang(TWO),
            ),
        );
        drafts.push(n);
        let edge = fixture::prism_edges(&d, fam, 4)[2].clone();
        let (d, n) = fixture::insert(d, Node::fillet(read(), len(0.1), vec![edge]));
        fillets.push(n);
        let mid = fixture::plane(Operand::select(read(), vec![walls[1].clone()]));
        let _ = &mid;
        let tool = Operand::Pose(Box::new(editor_core::pose::PoseDef::Slide {
            pose: sel(CapEnd::Start).into(),
            along: RoleRead::through(sel(CapEnd::End), PoseRole::Normal),
            by: len(1.0),
        }));
        let (d, n) = fixture::insert(
            d,
            Node::Split {
                target: read(),
                tool: tool.into(),
            },
        );
        splits.push(n);
        doc = d;
    }
    let ev = eval::<f64>(&doc);
    for (&d, h) in drafts.iter().zip([2.0, 2.5]) {
        volume_is(body(&ev, d), frustum(4.0, 3.0, -2.0 * TWO.tan(), 0.0, h));
    }
    for n in &drafts {
        println!("draft  {}", walked(&doc, *n, &cap));
    }
    for (what, ns) in [("fillet", &fillets), ("split", &splits)] {
        for n in ns {
            let t = ev.table_at(*n);
            let Some(t) = t else {
                println!("{what}: no table");
                continue;
            };
            for (nm, _) in t.iter().filter(|(n, _)| {
                n.kind == EntityKind::Face && format!("{n:?}").contains("Cap(End)")
            }) {
                println!("{what} {}", walked(&doc, *n, nm));
            }
        }
    }
    let one = walked(&doc, drafts[0], &cap) == walked(&doc, drafts[1], &cap);
    println!("caps at z = 2 and z = 2.5 called one construction by two drafts: {one}");
}

/// A family draft whose angle reads the index.
#[test]
fn p3_family_of_drafts() {
    let (doc, block) = block();
    let (doc, k) = fixture::index(doc, "k", 3);
    let walls = sides(&doc, block);
    let read = Operand::output(block, 0);
    let level =
        |doc: &ProfileDoc, z| fixture::plane_on(doc, read.clone(), [0.0, 0.0, z], [0.0, 0.0, 1.0]);
    let angle = Formula::mul(fixture::scalar_of(k), ang(TWO)).unwrap();
    let (n0, n1) = (level(&doc, 1.0), level(&doc, 0.0));
    let (doc, fam) = fixture::insert(
        doc,
        Node::draft(
            read,
            walls.clone(),
            n0,
            RoleRead::through(n1.read, PoseRole::Normal),
            angle,
        ),
    );
    let doc = fixture::yielded(doc, fam);
    let ev = eval::<f64>(&doc);
    println!("family stands: {:?}", ev.node_error(fam));
    for i in 0..3_i64 {
        let (d, copy) = fixture::member(doc.clone(), fam, i);
        let ev = eval::<f64>(&d);
        volume_is(body(&ev, copy), block_volume(1.0, TWO * i as f64));
        println!("member {i} wall: {}", walked(&d, copy, &walls[0]));
        let t = ev.table_at(copy).unwrap();
        println!(
            "  name0 {:?}",
            t.iter()
                .find(|(n, _)| n.kind == EntityKind::Face)
                .map(|(n, _)| n.clone())
        );
    }
}

/// Edits, over a prior and fresh: one body, one table.
#[test]
fn p4_replay_is_the_fresh_build() {
    let (doc, part) = pocketed();
    let walls = upright(&eval::<f64>(&doc), part);
    let node = from_level(&doc, part, walls.clone(), 1.0, TWO);
    let (doc, draft) = fixture::insert(doc, node);
    let edge = {
        let ev = eval::<f64>(&doc);
        let b = body(&ev, draft);
        let _ = b;
        fixture::prism_edges(&doc, base_of(&doc), 4)[2].clone()
    };
    let named = {
        let ev = eval::<f64>(&doc);
        ev.table_at(draft)
            .unwrap()
            .iter()
            .map(|(n, _)| n.clone())
            .find(|n| {
                n.kind == EntityKind::Edge
                    && format!("{n:?}").contains(&format!("{:?}", edge.path[0]))
            })
            .expect("the block's strut, carried")
    };
    let (doc, fillet) = fixture::insert(
        doc,
        Node::fillet(Operand::output(draft, 0), len(0.1), vec![named]),
    );
    let mut docs = vec![("start", doc.clone())];
    docs.push(("angle 3", at_angle(&doc, draft, 3.0 * DEG)));
    docs.push(("angle -1", at_angle(&doc, draft, -DEG)));
    docs.push(("angle 0", at_angle(&doc, draft, 0.0)));
    let set = |doc: &ProfileDoc, slot, value: Operand| {
        apply(
            doc,
            &DocEdit::SetParam {
                node: draft,
                slot: SlotId::Operand(slot),
                value: value.into(),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .map(|a| a.doc)
    };
    let read = Operand::output(part, 0);
    docs.push((
        "neutral 1.5",
        set(
            &doc,
            OperandSlot::Neutral,
            fixture::plane_on(&doc, read.clone(), [0.0, 0.0, 1.5], [0.0, 0.0, 1.0]).read,
        )
        .unwrap(),
    ));
    // the same plane, faced the other way: one geometry
    docs.push((
        "neutral flipped",
        set(
            &doc,
            OperandSlot::Neutral,
            fixture::plane_on(&doc, read.clone(), [0.0, 0.0, 1.0], [0.0, 0.0, -1.0]).read,
        )
        .unwrap(),
    ));
    match set(
        &doc,
        OperandSlot::Pull,
        fixture::axis_on(&doc, read.clone(), [0.0; 3], [0.0, 0.0, -1.0]).read,
    ) {
        Ok(d) => docs.push(("pull down", d)),
        Err(e) => println!("pull edit: {e}"),
    }
    match set(
        &doc,
        OperandSlot::Walls,
        Operand::select(read.clone(), walls[..4].to_vec()),
    ) {
        Ok(d) => docs.push(("four walls", d)),
        Err(e) => println!("walls edit: {e}"),
    }
    let base = base_of(&doc);
    let ex = |d: &ProfileDoc, h| {
        apply(
            d,
            &DocEdit::SetParam {
                node: base,
                slot: SlotId::Distance,
                value: len(h).into(),
                fresh: Vec::new(),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc
    };
    docs.push(("taller", ex(&doc, 2.25)));
    let mut keys = std::collections::BTreeMap::new();
    let evs: Vec<_> = docs.iter().map(|(_, d)| eval::<f64>(d)).collect();
    for ((n, _), ev) in docs.iter().zip(&evs) {
        for id in [draft, fillet] {
            println!(
                "{n:>16} {id:?}: {}",
                match ev.value(id) {
                    Some(v) => format!("key {:?}", v.content_key),
                    None => format!("{:?}", ev.node_error(id).map(|e| e.kind.to_string())),
                }
            );
        }
        if let Some(v) = ev.value(draft) {
            keys.entry(format!("{:?}", v.content_key))
                .or_insert_with(Vec::new)
                .push((*n, fixture::built_bits(ev, draft)));
        }
    }
    for (k, at) in &keys {
        assert!(
            at.iter().all(|(_, b)| *b == at[0].1),
            "key {k} served two bodies: {:?}",
            at.iter().map(|a| a.0).collect::<Vec<_>>()
        );
    }
    for (i, (from, _)) in docs.iter().enumerate() {
        for (j, (to, d)) in docs.iter().enumerate() {
            let over = fixture::run_with_prior(d, &evs[i]);
            for id in [draft, fillet] {
                match (over.value(id), evs[j].value(id)) {
                    (Some(_), Some(_)) => {
                        assert_eq!(
                            fixture::built_bits(&over, id),
                            fixture::built_bits(&evs[j], id),
                            "{from} -> {to} {id:?}"
                        );
                        assert_eq!(
                            format!("{:?}", over.table_at(id).unwrap()),
                            format!("{:?}", evs[j].table_at(id).unwrap()),
                            "{from} -> {to}"
                        );
                    }
                    (None, None) => {}
                    _ => panic!("{from} -> {to}: one builds and one does not at {id:?}"),
                }
            }
        }
    }
}

fn base_of(doc: &ProfileDoc) -> RecipeNodeId {
    doc.ids()
        .into_iter()
        .find(|&n| matches!(doc.node(n), Some(Node::Extrude { .. })))
        .unwrap()
}

/// Undone, saved, deleted: what is left.
#[test]
fn p5_delete_what_it_reads() {
    let (doc, draft) = drafted_block();
    let block = doc.selected_names_body(draft);
    let gone = apply(&doc, &DocEdit::DeleteNode { id: block }, Tol::witness());
    match gone {
        Ok(a) => {
            let ev = eval::<f64>(&a.doc);
            println!(
                "kernel delete of the block: {:?}",
                ev.node_error(draft).map(|e| e.kind.to_string())
            );
        }
        Err(e) => println!("kernel delete refused: {e}"),
    }
    println!(
        "splice of the block: {:?}",
        editor_core::continuation::splice(&doc, block).map(|s| s.is_some())
    );
}

/// A wall the draft TURNED, on a family's member: is it called the
/// source's own? Its body's name wraps the bare one the selection holds.
#[test]
fn p6_a_members_turned_wall_is_not_the_sources() {
    let doc = empty("probe_member_wall");
    let (doc, k) = fixture::index(doc, "k", 2);
    let (doc, profile) = fixture::insert(
        doc,
        Node::Profile(fixture::desc(vec![rect((0.0, 4.0), (0.0, 3.0))])),
    );
    let h = Formula::add(
        len(2.0),
        Formula::mul(fixture::scalar_of(k), len(0.5)).unwrap(),
    )
    .unwrap();
    let (doc, fam) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: h,
        },
    );
    let doc = fixture::yielded(doc, fam);
    let walls = sides(&doc, fam);
    let read = || BodyRead::member(fam, &[0]);
    let sel = |end| fixture::plane(Operand::select(read(), vec![fname(fam, RoleSeg::Cap(end))]));
    let (doc, draft) = fixture::insert(
        doc,
        Node::draft(
            read(),
            walls,
            sel(CapEnd::Start),
            RoleRead::through(sel(CapEnd::End), PoseRole::Normal),
            ang(TWO),
        ),
    );
    let ev = eval::<f64>(&doc);
    for (name, _) in ev
        .table_at(draft)
        .unwrap()
        .iter()
        .filter(|(n, _)| n.kind == EntityKind::Face)
    {
        let said = walked(&doc, draft, name);
        println!("{name:?} -> {said}");
        if format!("{name:?}").contains("Lateral") {
            assert!(
                said.contains("Drafted"),
                "a wall the draft turned is walked to the source with no draft between: {said}"
            );
        }
    }
}

/// A copy turned a quarter about x drafts as its source does.
#[test]
fn p7_a_turned_copy() {
    let (doc, block) = block();
    let walls = sides(&doc, block);
    let (doc, copy) = fixture::insert(doc, fixture::stood(Operand::output(block, 0)));
    let at = editor_core::Frame {
        columns: [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, -1.0, 0.0]],
        translation: [7.0, -2.0, 5.0],
    };
    let doc = fixture::pin(doc, copy, &at, &EvalOptions::default());
    let read = Operand::output(copy, 0);
    let plane = fixture::plane(Operand::select(
        read.clone(),
        vec![fname(block, RoleSeg::Cap(CapEnd::Start))],
    ));
    let (doc, draft) = fixture::insert(
        doc,
        Node::draft(
            read,
            walls,
            plane.clone(),
            RoleRead::through(fixture::flip(plane), PoseRole::Normal),
            ang(TWO),
        ),
    );
    volume_is(body(&eval::<f64>(&doc), draft), block_volume(0.0, TWO));
}
