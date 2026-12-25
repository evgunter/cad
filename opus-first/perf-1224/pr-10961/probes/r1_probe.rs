// ================= R1: targeted =================

fn say(run: &Run, ev: &Evaluation<f64>, node: RecipeNodeId) {
    if let Some(e) = fixture::own_failure(ev, node) {
        println!("  {node:?} FAILED {:?}", e.kind);
        return;
    }
    for (n, e) in ev.table_at(node).unwrap().iter() {
        let pts = match e {
            Entry::Unique(r) => points(ev, node, r.key).map(|p| sorted(&p)),
            _ => None,
        };
        println!(
            "  {} {:?}",
            n,
            pts.map(|p| p
                .iter()
                .map(|q| q.map(|c| c as f64 / 1e7))
                .collect::<Vec<_>>())
        );
    }
}

/// a union above: the edge is divided by a slot and the corner is filleted upstream
#[test]
fn t1_line_fallback_over_a_union() {
    for with_fillet in [false, true] {
        let mut run = Run::plate();
        let hole = run.tool(9.0, 2.0, 0.2);
        let c1 = run.cut(&[hole]);
        // a block apart, joined
        let far = run.bar((20.0, 21.0), (0.0, 1.0));
        let read = |n: RecipeNodeId| BodyRead::plain(Operand::Node(n));
        let u = run.insert(Node::Union {
            members: Bodies::spelled(vec![read(c1), read(far)]),
        });
        run.end = u;
        let ev = eval(&run.doc);
        let front = one_on(&ev, u, EntityKind::Edge, TOP_FRONT);
        let front_c1 = one_on(&ev, c1, EntityKind::Edge, TOP_FRONT);
        println!(
            "selected at the union: {front}  {:?}",
            denotes(&run, &ev, u, &front).map(|p| span(&p))
        );
        let fillet = run.fillet(&front);
        assert!(eval(&run.doc).stand(fillet).is_ok());
        // edit upstream: slot across the front edge, then the corner filleted
        let slot = run.bar((5.0, 7.0), (-1.0, 1.0));
        let up = run.of_plate(EntityKind::Edge, FRONT_LEFT);
        let slotted = run.cut_of(run.plate, &[slot]);
        let last = if with_fillet {
            run.fillet(&up)
        } else {
            slotted
        };
        run.repoint(c1, last);
        let ev = eval(&run.doc);
        println!(
            "fillet upstream {with_fillet}: at the cut {:?}; at the union {:?}; downstream fillet ok {}",
            denotes(&run, &ev, c1, &front_c1).map(|p| span(&p)),
            denotes(&run, &ev, u, &front).map(|p| span(&p)),
            ev.stand(fillet).is_ok()
        );
    }
}

/// every operation that gathers, and the other end blended
#[test]
fn t1b_line_fallback_over_every_gatherer() {
    for kind in ["union", "intersect", "assemble"] {
        for blend in ["fillet", "chamfer"] {
            let mut run = Run::plate();
            let hole = run.tool(9.0, 2.0, 0.2);
            let c1 = run.cut(&[hole]);
            let read = |n: RecipeNodeId| BodyRead::plain(Operand::Node(n));
            let other = if kind == "intersect" {
                run.bar((-5.0, 25.0), (-5.0, 25.0))
            } else {
                run.bar((20.0, 21.0), (0.0, 1.0))
            };
            let members = Bodies::spelled(vec![read(c1), read(other)]);
            let u = run.insert(match kind {
                "union" => Node::Union { members },
                "intersect" => Node::Intersect { members },
                _ => Node::Assemble { members },
            });
            run.end = u;
            let ev = eval(&run.doc);
            if let Some(e) = fixture::own_failure(&ev, u) {
                println!("{kind} FAILED {:?}", e.kind);
                continue;
            }
            let front = one_on(&ev, u, EntityKind::Edge, TOP_FRONT);
            let slot = run.bar((5.0, 7.0), (-1.0, 1.0));
            let up = run.of_plate(EntityKind::Edge, FRONT_LEFT);
            run.cut_of(run.plate, &[slot]);
            let last = if blend == "fillet" {
                run.fillet(&up)
            } else {
                let end = run.end;
                run.insert(Node::Chamfer {
                    distance: len(R),
                    selection: Operand::select(end, vec![up]),
                })
            };
            run.repoint(c1, last);
            let ev = eval(&run.doc);
            let ctx = RunCtx {
                doc: &run.doc,
                eval: &ev,
            };
            println!(
                "{kind} {blend}: {:?}; resolve {}",
                denotes(&run, &ev, u, &front).map(|p| span(&p)),
                format!("{:?}", resolve(ctx, out(&run.doc, u), &front))
                    .chars()
                    .take(120)
                    .collect::<String>()
            );
        }
    }
}

fn store_plate(id: &str) -> (ProfileDoc, RecipeNodeId, RecipeNodeId) {
    let doc = ProfileDoc::empty_derived(id, Tol::witness());
    let (doc, plate) = block(doc, (0.0, L), (0.0, W), H);
    let (doc, stood) = fixture::insert(doc, fixture::stood(plate));
    (doc, plate, stood)
}
fn producing(doc: ProfileDoc, at: RecipeNodeId) -> ProfileDoc {
    doc.apply(
        &DocEdit::SetProduct {
            product: Some(Operand::Node(at)),
        },
        Tol::witness(),
    )
    .expect("product")
    .doc
}

/// a part whose product is an assemble of (an instance of another part, a block); a pick of the first piece, cut.
#[test]
fn t2_a_piece_of_a_nested_part() {
    let mut store = PartStore::new();
    let (inner, iplate, istood) = store_plate("r1-inner");
    let inner = store.insert(producing(inner, istood), Tol::witness());
    let doc = ProfileDoc::empty_derived("r1-mid", Tol::witness());
    let (doc, copy) = fixture::insert(doc, fixture::mated_instance(inner));
    let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
    let (doc, bs) = fixture::insert(doc, fixture::stood(b));
    let (doc, moved) = fixture::slid(doc, bs, bs, [0.0, 20.0, 0.0]);
    let read = |n: RecipeNodeId| BodyRead::plain(Operand::Node(n));
    let (doc, both) = fixture::insert(
        doc,
        Node::Assemble {
            members: Bodies::spelled(vec![read(copy), read(moved)]),
        },
    );
    let piece = doc.output(copy, 0).unwrap();
    let mid = store.insert(producing(doc, both), Tol::witness());
    for pick in [false, true] {
        let (host, hplate, hstood) = store_plate("r1-host");
        let (doc, inst) = fixture::insert(host, fixture::mated_instance(mid));
        let mut run = Run {
            doc,
            plate: inst,
            space: hstood,
            end: inst,
        };
        let hole = run.tool(3.0, 2.0, 0.2);
        let from = if pick {
            BodyRead::plain(Operand::pick(Operand::Node(inst), vec![piece]))
        } else {
            read(inst)
        };
        let cut = run.insert(Node::Subtract {
            from,
            tool: Bodies::spelled(vec![read(hole)]),
        });
        let opts = with_resolver(store.clone());
        let ev = fixture::run(&run.doc, &opts);
        println!("pick {pick}: instance here {inst:?}; the inner instance in mid {copy:?}");
        if let Some(e) = fixture::own_failure(&ev, cut) {
            println!("FAILED {:?}", e.kind);
            continue;
        }
        let mut nodes = BTreeMap::new();
        for (n, _) in ev.table_at(cut).unwrap().iter() {
            *nodes
                .entry((
                    n.node,
                    run.doc.node(n.node).is_some(),
                    format!("{:?}", n.path.first())
                        .chars()
                        .take(12)
                        .collect::<String>(),
                ))
                .or_insert(0) += 1;
        }
        println!("minters of the cut's names (node, in this document?, head): {nodes:#?}");
        let edge = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
        println!("{edge}\n{}", serde_json::to_string(&edge).unwrap());
        run.end = cut;
        let f = Node::Fillet {
            radius: len(R),
            selection: Operand::select(cut, vec![edge.clone()]),
        };
        match run.doc.apply(
            &DocEdit::InsertNode {
                node: Box::new(f.clone()),
                fresh: Vec::new(),
            },
            Tol::witness(),
        ) {
            Err(e) => println!("INSERT REFUSED {e:?}"),
            Ok(a) => {
                run.doc = a.doc;
                let id = a.record.minted.unwrap();
                let ev = fixture::run(&run.doc, &opts);
                println!(
                    "fillet stands {:?} {:?}",
                    ev.stand(id).is_ok(),
                    ev.node_error(id)
                );
                // an operation put in between: the name should hold
                let other = run.tool(6.0, 2.0, 0.2);
                let from = if pick {
                    BodyRead::plain(Operand::pick(Operand::Node(inst), vec![piece]))
                } else {
                    read(inst)
                };
                let new = run.insert(Node::Subtract {
                    from,
                    tool: Bodies::spelled(vec![read(other)]),
                });
                run.repoint(cut, new);
                let ev = fixture::run(&run.doc, &opts);
                println!("after one in between: {:?}", ev.stand(id).is_ok());
                // the resolver, when the edge is taken off
                let off = run.bar((-1.0, 13.0), (-1.0, 1.0));
                let new2 = run.insert(Node::Subtract {
                    from: read(new),
                    tool: Bodies::spelled(vec![read(off)]),
                });
                run.repoint(cut, new2);
                let ev = fixture::run(&run.doc, &opts);
                let ctx = RunCtx {
                    doc: &run.doc,
                    eval: &ev,
                };
                println!(
                    "the edge gone: {:?}",
                    resolve(ctx, out(&run.doc, cut), &edge)
                );
            }
        }
    }
}

/// the part and the document both made one split, re-pointed at the instance
#[test]
fn t3_a_split_both_made() {
    let build = |id: &str| {
        let (doc, plate, stood) = store_plate(id);
        let tool = fixture::plane_on(&doc, stood, [6.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let (doc, split) = fixture::insert(
            doc,
            Node::Split {
                target: Operand::Node(stood).into(),
                tool,
            },
        );
        (doc, plate, stood, split)
    };
    let mut store = PartStore::new();
    let (p, plate, stood, split) = build("r1-split-part");
    let below = p
        .output(split, editor_core::SplitHalf::Below.port())
        .unwrap();
    let p = p
        .apply(
            &DocEdit::SetProduct {
                product: Some(Operand::Var(below)),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let part = store.insert(p, Tol::witness());
    let (host, hplate, hstood, hsplit) = build("r1-split-host");
    assert_eq!(split, hsplit);
    let (doc, inst) = fixture::insert(host, fixture::mated_instance(part));
    let mut run = Run {
        doc,
        plate: inst,
        space: hstood,
        end: inst,
    };
    // the document's split now cuts the instance, elsewhere
    let tool = fixture::plane_on(&run.doc, run.space, [3.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let opts = with_resolver(store.clone());
    for (slot, value) in [
        (OperandSlot::Target, Operand::Node(inst)),
        (OperandSlot::Tool, tool.read.clone()),
    ] {
        match run.doc.apply(
            &DocEdit::SetParam {
                node: hsplit,
                slot: SlotId::Operand(slot),
                value: SlotValue::Read(value),
                fresh: vec![],
            },
            Tol::witness(),
        ) {
            Ok(a) => run.doc = a.doc,
            Err(e) => {
                println!("SETPARAM {slot:?} {e:?}");
                return;
            }
        }
    }
    for half in [editor_core::SplitHalf::Above, editor_core::SplitHalf::Below] {
        let mut run = run.clone();
        let hv = run.doc.output(hsplit, half.port()).unwrap();
        let x = if half == editor_core::SplitHalf::Above {
            5.0
        } else {
            1.0
        };
        let hole = run.tool(x, 2.0, 0.2);
        let cut = run.insert(Node::Subtract {
            from: BodyRead::plain(Operand::Var(hv)),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(hole))]),
        });
        let ev = fixture::run(&run.doc, &opts);
        println!(
            "half {half:?} split err {:?}",
            ev.node_error(hsplit).map(|e| format!("{:?}", e.kind))
        );
        if let Some(e) = fixture::own_failure(&ev, cut) {
            println!("cut FAILED {:?}", e.kind);
            continue;
        }
        if ev.node_error(hsplit).is_some() {
            continue;
        }
        for (n, e) in ev.table_at(cut).unwrap().iter() {
            if n.kind == EntityKind::Face {
                let p = match e {
                    Entry::Unique(r) => points(&ev, cut, r.key),
                    _ => None,
                };
                println!(
                    "  {:?} marked {} : {} at {:?}",
                    n.node,
                    in_the_part_(inst, n),
                    n,
                    p.map(|p| span(&p))
                );
            }
        }
    }
}
fn in_the_part_(c: RecipeNodeId, n: &StableName) -> bool {
    n.node == c && matches!(n.path.first(), Some(RoleSeg::Copy(_)))
}

/// Two placed copies of one part, and a pick of the same piece of each: a cut re-pointed from
/// one copy's piece to the other's. And a host that shares the part's first edits.
#[test]
fn t2b_a_pick_reads_another_copy() {
    let mut store = PartStore::new();
    let (inner, _, istood) = store_plate("r1-inner");
    let inner = store.insert(producing(inner, istood), Tol::witness());
    let read = |n: RecipeNodeId| BodyRead::plain(Operand::Node(n));
    let mid = |id: &str| {
        let doc = ProfileDoc::empty_derived(id, Tol::witness());
        let (doc, copy) = fixture::insert(doc, fixture::mated_instance(inner));
        let (doc, b) = block(doc, (0.0, 1.0), (0.0, 1.0), 1.0);
        let (doc, bs) = fixture::insert(doc, fixture::stood(b));
        let (doc, moved) = fixture::slid(doc, bs, bs, [0.0, 20.0, 0.0]);
        let (doc, both) = fixture::insert(
            doc,
            Node::Assemble {
                members: Bodies::spelled(vec![read(copy), read(moved)]),
            },
        );
        (doc, copy, bs, both)
    };
    let (m, copy, _, both) = mid("r1-mid");
    let piece = m.output(copy, 0).unwrap();
    let mref = store.insert(producing(m, both), Tol::witness());
    let opts = with_resolver(store.clone());
    for pick in [false, true] {
        // the host's first edits are the part's
        let (host, own, hstood, _) = mid("r1-mid-host");
        assert_eq!(own, copy);
        let (doc, a) = fixture::insert(host, fixture::mated_instance(mref));
        let (doc, b) = fixture::insert(doc, fixture::mated_instance(mref));
        let mut run = Run {
            doc,
            plate: a,
            space: hstood,
            end: a,
        };
        let hole = run.tool(3.0, 2.0, 0.2);
        let of = |i: RecipeNodeId| {
            if pick {
                BodyRead::plain(Operand::pick(Operand::Node(i), vec![piece]))
            } else {
                read(i)
            }
        };
        let cut = run.insert(Node::Subtract {
            from: of(a),
            tool: Bodies::spelled(vec![read(hole)]),
        });
        let ev = fixture::run(&run.doc, &opts);
        let edge = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
        println!("pick {pick}: own instance {own}, a {a}, b {b}; selected {edge}");
        run.end = cut;
        let f = run.fillet(&edge);
        println!("  built {}", fixture::run(&run.doc, &opts).stand(f).is_ok());
        for (what, to) in [
            (
                "the other copy",
                if pick {
                    Operand::pick(Operand::Node(b), vec![piece])
                } else {
                    Operand::Node(b)
                },
            ),
            (
                "the document's own instance of the inner part",
                Operand::Node(own),
            ),
        ] {
            let mut run = run.clone();
            run.apply(&DocEdit::SetParam {
                node: cut,
                slot: SlotId::Operand(OperandSlot::From),
                value: SlotValue::Read(to),
                fresh: vec![],
            });
            let ev = fixture::run(&run.doc, &opts);
            println!(
                "  re-pointed to {what}: the selection {:?}, the fillet stands {}",
                denotes(&run, &ev, cut, &edge).map(|p| span(&p)),
                ev.stand(f).is_ok()
            );
        }
        let resolver =
            std::sync::Arc::new(store.clone()) as std::sync::Arc<dyn editor_core::PartResolver>;
        for (what, i) in [("the document's own instance", own), ("the picked copy", a)] {
            match editor_core::inline(&run.doc, i, &resolver, Tol::witness()) {
                Err(e) => println!(
                    "  inline of {what} refused {}",
                    format!("{e:?}").chars().take(300).collect::<String>()
                ),
                Ok(done) => {
                    let ev = fixture::run(&done.doc, &opts);
                    println!(
                        "  inline of {what}: the fillet stands {} {:?}",
                        ev.stand(f).is_ok(),
                        ev.node_error(f).map(|e| format!("{:?}", e.kind)
                            .chars()
                            .take(200)
                            .collect::<String>())
                    );
                }
            }
        }
    }
}

/// a document saved before: the tour die as main wrote it
#[test]
fn t5_a_document_saved_before() {
    let Ok(at) = std::env::var("R1_OLD") else {
        return;
    };
    let text = std::fs::read_to_string(at).unwrap();
    let doc = editor_core::persist::load(
        &editor_core::test_support::restamped_at(&text, Tol::witness()),
        Tol::witness(),
    )
    .unwrap();
    let ev = eval(&doc);
    let mut bad = 0;
    for id in doc.ids() {
        if let Some(e) = fixture::own_failure(&ev, id) {
            bad += 1;
            println!(
                "{id}: {}",
                format!("{}", e.kind).chars().take(500).collect::<String>()
            );
        }
    }
    println!("{bad} nodes fail of their own");
}

/// a family's member cut, the index moved; and the member cut, then an operation put in before
#[test]
fn t6_a_member_cut_and_its_index_moved() {
    for placed_part in [false, true] {
        let mut store = PartStore::new();
        let (base, space, opts) = if placed_part {
            let (inner, _, istood) = store_plate("r1-inner");
            let inner = store.insert(producing(inner, istood), Tol::witness());
            let (host, _, hstood) = store_plate("r1-host6");
            let (doc, inst) = fixture::insert(host, fixture::mated_instance(inner));
            ((doc, inst), hstood, with_resolver(store.clone()))
        } else {
            let (doc, p, _) = store_plate("r1-host6");
            ((doc, p), p, EvalOptions::default())
        };
        let (doc, k, xs) = fixture::row(base.0, base.1, ("k", 3), editor_core::TargetAxis::Y, 10.0);
        let member = |i: i64| BodyRead::indexed(xs, vec![editor_core::Formula::count(i)]);
        let mut run = Run {
            doc,
            plate: xs,
            space,
            end: xs,
        };
        let hole = run.tool(3.0, 2.0, 0.2);
        let cut = run.insert(Node::Subtract {
            from: member(0),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(hole))]),
        });
        let ev = fixture::run(&run.doc, &opts);
        if let Some(e) = fixture::own_failure(&ev, cut) {
            println!("FAILED {:?}", e.kind);
            continue;
        }
        let edge = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
        println!("part {placed_part}: {edge}");
        run.end = cut;
        let f = run.fillet(&edge);
        run.apply(&DocEdit::SetStructuralParam {
            node: cut,
            slot: SlotId::Index {
                seat: OperandSlot::From,
                k: 0,
            },
            expr: editor_core::Formula::count(1),
            fresh: vec![],
        });
        let ev = fixture::run(&run.doc, &opts);
        println!(
            "  moved to member 1: {:?}; fillet stands {}",
            denotes(&run, &ev, cut, &edge).map(|p| span(&p)),
            ev.stand(f).is_ok()
        );
    }
}

/// what is left of a shortened edge, past each operation that passes names on, and past a cut above it
#[test]
fn t7_the_record_is_carried() {
    let len_ = len;
    for between in ["placement", "mirror", "draft", "split", "assembled pick"] {
        let mut run = Run::plate();
        let front = run.of_plate(EntityKind::Edge, TOP_FRONT);
        let upright = run.of_plate(EntityKind::Edge, FRONT_LEFT);
        let hole0 = run.tool(9.0, 2.0, 0.2);
        run.cut(&[hole0]);
        let f = run.fillet(&upright);
        let from = match between {
            "placement" => {
                let (doc, s) = fixture::slid(run.doc.clone(), run.space, f, [0.0, 0.0, 0.0]);
                run.doc = doc;
                Operand::Node(s)
            }
            "mirror" => {
                let plane =
                    fixture::plane_on(&run.doc, run.space, [5.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                Operand::Node(run.insert(Node::Mirror {
                    body: Operand::Node(f).into(),
                    plane,
                }))
            }
            "draft" => {
                let ev = eval(&run.doc);
                let wall = one_on(&ev, f, EntityKind::Face, On([Some(L), None, None]));
                let read = Operand::output(f, 0);
                let level = fixture::plane_on(&run.doc, run.space, [0.0; 3], [0.0, 0.0, 1.0]);
                let pull = editor_core::pose::RoleRead::through(
                    level.read.clone(),
                    editor_core::pose::PoseRole::Normal,
                );
                Operand::Node(run.insert(Node::draft(
                    read,
                    vec![wall],
                    level,
                    pull,
                    fixture::ang(2f64.to_radians()),
                )))
            }
            "split" => {
                let tool =
                    fixture::plane_on(&run.doc, run.space, [13.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                let tool = if true {
                    fixture::plane_on(&run.doc, run.space, [6.0, 2.0, 0.0], [0.0, 1.0, 0.0])
                } else {
                    tool
                };
                let made = run.insert(Node::Split {
                    target: Operand::Node(f).into(),
                    tool,
                });
                Operand::Var(
                    run.doc
                        .output(made, editor_core::SplitHalf::Below.port())
                        .unwrap(),
                )
            }
            _ => {
                let far = run.bar((20.0, 21.0), (0.0, 1.0));
                let read = |n: RecipeNodeId| BodyRead::plain(Operand::Node(n));
                let u = run.insert(Node::Assemble {
                    members: Bodies::spelled(vec![read(f), read(far)]),
                });
                let (doc, s) = fixture::slid(run.doc.clone(), run.space, u, [0.0, 0.0, 0.0]);
                run.doc = doc;
                Operand::pick(Operand::Node(s), vec![run.doc.output(f, 0).unwrap()])
            }
        };
        let hole = run.tool(3.0, 1.0, 0.2);
        let cut = run.insert(Node::Subtract {
            from: BodyRead::plain(from.clone()),
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(hole))]),
        });
        let ev = eval(&run.doc);
        if let Some(e) = fixture::own_failure(&ev, cut) {
            println!("{between}: FAILED {:?}", e.kind);
            continue;
        }
        println!(
            "{between}: past a cut {:?}",
            denotes(&run, &ev, cut, &front).map(|p| span(&p))
        );
    }
}

/// inline: a selected edge that cites a marked face, of a part and of a part whose product is a copy
#[test]
fn t8_inline_a_cited_mark() {
    for nested in [false, true] {
        let mut store = PartStore::new();
        let (inner, _, istood) = store_plate("r1-inner");
        let mut part = store.insert(producing(inner, istood), Tol::witness());
        if nested {
            let doc = ProfileDoc::empty_derived("r1-mid8", Tol::witness());
            let (doc, copy) = fixture::insert(doc, fixture::mated_instance(part));
            part = store.insert(producing(doc, copy), Tol::witness());
        }
        let opts = with_resolver(store.clone());
        let (host, _, hstood) = store_plate("r1-host8");
        let (doc, inst) = fixture::insert(host, fixture::mated_instance(part));
        let mut run = Run {
            doc,
            plate: inst,
            space: hstood,
            end: inst,
        };
        let bar = run.bar((3.0, 5.0), (1.0, 2.0));
        let cut = run.cut(&[bar]);
        let ev = fixture::run(&run.doc, &opts);
        let seam = one_on(&ev, cut, EntityKind::Edge, On([Some(3.0), None, Some(H)]));
        let front = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
        println!("nested {nested}: {seam}");
        let f1 = run.fillet(&seam);
        run.end = cut;
        let f2 = run.fillet(&front);
        let ev = fixture::run(&run.doc, &opts);
        println!(
            "  before: seam's fillet {} {:?}, front's {}",
            ev.stand(f1).is_ok(),
            ev.node_error(f1).map(|e| format!("{:?}", e.kind)
                .chars()
                .take(100)
                .collect::<String>()),
            ev.stand(f2).is_ok()
        );
        let resolver =
            std::sync::Arc::new(store.clone()) as std::sync::Arc<dyn editor_core::PartResolver>;
        match editor_core::inline(&run.doc, inst, &resolver, Tol::witness()) {
            Err(e) => println!(
                "  inline refused {}",
                format!("{e:?}").chars().take(300).collect::<String>()
            ),
            Ok(done) => {
                let ev = fixture::run(&done.doc, &opts);
                for (w, f) in [("seam", f1), ("front", f2)] {
                    println!(
                        "  after inline: {w}'s fillet {} {:?}; the name resolves",
                        ev.stand(f).is_ok(),
                        ev.node_error(f).map(|e| format!("{:?}", e.kind)
                            .chars()
                            .take(160)
                            .collect::<String>())
                    );
                }
            }
        }
    }
}

/// a part's new version, with a hole put in early: what the assembly selected on the placed part
#[test]
fn t9_the_assembly_takes_the_new_version() {
    let version = |early: bool| {
        let mut run = Run::plate();
        if early {
            let t = run.tool(9.0, 2.0, 0.2);
            run.cut(&[t]);
        }
        let t = run.tool(3.0, 2.0, 0.2);
        let a = run.cut(&[t]);
        let t = run.tool(6.0, 2.0, 0.2);
        let b = run.cut(&[t]);
        let _ = (a, b);
        run.doc
    };
    // the early hole's edit in one lineage
    let mut run = Run::plate();
    let t = run.tool(3.0, 2.0, 0.2);
    let a = run.cut(&[t]);
    let t = run.tool(6.0, 2.0, 0.2);
    let b = run.cut(&[t]);
    let (doc, st) = fixture::insert(run.doc.clone(), fixture::stood(b));
    run.doc = producing(doc, st);
    let v1 = run.doc.clone();
    let e = run.tool(9.0, 2.0, 0.2);
    let early = run.cut_of(run.plate, &[e]);
    run.repoint(a, early);
    let v2 = run.doc.clone();
    let _ = version;
    let mut store = PartStore::new();
    let r1 = store.insert(v1, Tol::witness());
    let (host, _, hstood) = store_plate("r1-host9");
    let (doc, inst) = fixture::insert(host, fixture::mated_instance(r1));
    let mut h = Run {
        doc,
        plate: inst,
        space: hstood,
        end: inst,
    };
    let opts = with_resolver(store.clone());
    let ev = fixture::run(&h.doc, &opts);
    let on_the_copy = one_on(&ev, inst, EntityKind::Edge, TOP_FRONT);
    let f0 = h.fillet(&on_the_copy);
    let hole = {
        h.end = inst;
        h.tool(10.5, 2.0, 0.2)
    };
    let cut = h.cut_of(inst, &[hole]);
    let ev = fixture::run(&h.doc, &opts);
    let marked = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
    h.end = cut;
    let f1 = h.fillet(&marked);
    let r2 = store.insert(v2, Tol::witness());
    let opts = with_resolver(store.clone());
    println!(
        "before: {:?}",
        [f0, f1].map(|f| fixture::run(&h.doc, &opts).stand(f).is_ok())
    );
    h.apply(&DocEdit::UpdateReference {
        node: inst,
        new_pin: r2.pin,
    });
    let ev = fixture::run(&h.doc, &opts);
    println!(
        "after the new version: {:?}",
        [f0, f1].map(|f| (
            ev.stand(f).is_ok(),
            ev.node_error(f).map(|e| format!("{:?}", e.kind)
                .chars()
                .take(200)
                .collect::<String>())
        ))
    );
}

// ================= R1: the oracle, which reads no name =================

type I3 = [i32; 3];
const LO: I3 = [-2, -2, -2];
const HI: I3 = [10, 8, 5];

/// What made a facet: the operation, which of its tools, the side of it.
type Label = (RecipeNodeId, usize, u8);
#[derive(Clone, Default)]
struct Facet {
    out: i8,
    made: BTreeSet<Label>,
    soft: BTreeSet<Label>,
}

#[derive(Clone)]
struct Grid {
    solid: BTreeSet<I3>,
    facets: BTreeMap<(usize, I3), Facet>,
}

fn inside(b: &(I3, I3), c: I3) -> bool {
    (0..3).all(|k| b.0[k] <= c[k] && c[k] < b.1[k])
}

impl Grid {
    fn empty() -> Self {
        Self {
            solid: BTreeSet::new(),
            facets: BTreeMap::new(),
        }
    }
    fn step(&mut self, id: RecipeNodeId, add: bool, tools: &[(I3, I3)]) {
        let mut now = BTreeSet::new();
        for x in LO[0]..HI[0] {
            for y in LO[1]..HI[1] {
                for z in LO[2]..HI[2] {
                    let c = [x, y, z];
                    let t = tools.iter().any(|b| inside(b, c));
                    let s = self.solid.contains(&c);
                    if (add && (s || t)) || (!add && s && !t) {
                        now.insert(c);
                    }
                }
            }
        }
        let mut facets = BTreeMap::new();
        for axis in 0..3 {
            for x in LO[0]..HI[0] {
                for y in LO[1]..HI[1] {
                    for z in LO[2]..HI[2] {
                        let c = [x, y, z];
                        let mut b = c;
                        b[axis] -= 1;
                        let (cs, bs) = (now.contains(&c), now.contains(&b));
                        if cs == bs {
                            continue;
                        }
                        // outward direction along the axis
                        let out: i8 = if bs { 1 } else { -1 };
                        let (s, e) = if bs { (b, c) } else { (c, b) };
                        let mut f = match self.facets.get(&(axis, c)) {
                            Some(f) if f.out == out => f.clone(),
                            _ => Facet {
                                out,
                                ..Default::default()
                            },
                        };
                        let new = f.made.is_empty();
                        for (i, t) in tools.iter().enumerate() {
                            let bound = if add {
                                inside(t, s) && !inside(t, e)
                            } else {
                                inside(t, e) && !inside(t, s)
                            };
                            if bound {
                                let l = (id, i, (axis * 2) as u8 + u8::from(bs));
                                if new {
                                    f.made.insert(l);
                                } else {
                                    f.soft.insert(l);
                                }
                            }
                        }
                        facets.insert((axis, c), f);
                    }
                }
            }
        }
        self.solid = now;
        self.facets = facets;
    }
    /// The maximal faces.
    fn faces(&self) -> Vec<BTreeSet<(usize, I3)>> {
        let mut left: BTreeSet<(usize, I3)> = self.facets.keys().copied().collect();
        let mut all = Vec::new();
        while let Some(&s) = left.iter().next() {
            left.remove(&s);
            let mut comp = BTreeSet::from([s]);
            let mut q = vec![s];
            while let Some((a, c)) = q.pop() {
                for k in 0..3 {
                    if k == a {
                        continue;
                    }
                    for d in [-1, 1] {
                        let mut n = c;
                        n[k] += d;
                        if left.contains(&(a, n))
                            && self.facets[&(a, n)].out == self.facets[&(a, c)].out
                        {
                            left.remove(&(a, n));
                            comp.insert((a, n));
                            q.push((a, n));
                        }
                    }
                }
            }
            all.push(comp);
        }
        all
    }
}

fn corners_of(comp: &BTreeSet<(usize, I3)>) -> (BTreeSet<I3>, BTreeSet<I3>) {
    let mut n: BTreeMap<I3, Vec<I3>> = BTreeMap::new();
    for &(a, c) in comp {
        let ks: Vec<usize> = (0..3).filter(|&k| k != a).collect();
        for (i, j) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
            let mut p = c;
            p[ks[0]] += i;
            p[ks[1]] += j;
            n.entry(p).or_default().push(c);
        }
    }
    let corner = n
        .iter()
        .filter(|(_, v)| {
            v.len() == 1
                || v.len() == 3
                || (v.len() == 2 && (0..3).filter(|&k| v[0][k] != v[1][k]).count() == 2)
        })
        .map(|(p, _)| *p)
        .collect();
    (corner, n.keys().copied().collect())
}

/// One entity of a body as the grid knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Geo {
    Face(BTreeSet<(usize, I3)>),
    Edge(I3, I3),
    Vertex(I3),
}

struct Known {
    geo: BTreeMap<EntityKey, Geo>,
    grid: Grid,
}

fn know(ev: &Evaluation<f64>, node: RecipeNodeId, grid: &Grid) -> Option<Known> {
    let framed = ev.value(node)?.payload.one_body()??;
    let body = fixture::in_space(framed);
    let at = |v| {
        let p: Point3<f64> = *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        [p.x.round() as i32, p.y.round() as i32, p.z.round() as i32]
    };
    let comps: Vec<_> = grid
        .faces()
        .into_iter()
        .map(|c| {
            let k = corners_of(&c);
            (c, k)
        })
        .collect();
    let mut geo = BTreeMap::new();
    let mut matched = 0;
    for (f, _) in body.faces() {
        let vs: BTreeSet<I3> = fixture::face_vertices(&body, f)
            .into_iter()
            .map(at)
            .collect();
        let hit: Vec<_> = comps
            .iter()
            .filter(|(_, (c, all))| c.is_subset(&vs) && vs.is_subset(all))
            .collect();
        if let [(c, _)] = hit.as_slice() {
            geo.insert(EntityKey::Face(f), Geo::Face(c.clone()));
            matched += 1;
        }
    }
    if matched != comps.len() {
        return None;
    }
    for (e, _) in body.edges() {
        if let Some((a, b)) = body.edge_vertices(e) {
            let (a, b) = (at(a), at(b));
            if a != b && (0..3).filter(|&k| a[k] != b[k]).count() == 1 {
                geo.insert(EntityKey::Edge(e), Geo::Edge(a.min(b), a.max(b)));
            }
        }
    }
    for (v, _) in body.vertices() {
        geo.insert(EntityKey::Vertex(v), Geo::Vertex(at(v)));
    }
    Some(Known {
        geo,
        grid: grid.clone(),
    })
}

impl Known {
    fn made(&self, f: &BTreeSet<(usize, I3)>, soft: bool) -> BTreeSet<Label> {
        f.iter()
            .flat_map(|k| {
                let f = &self.grid.facets[k];
                f.made
                    .iter()
                    .chain(f.soft.iter().filter(move |_| soft))
                    .copied()
                    .collect::<Vec<_>>()
            })
            .collect()
    }
    /// the makers on either side, per unit of an edge
    fn sides(&self, a: I3, b: I3) -> BTreeMap<I3, Vec<BTreeSet<Label>>> {
        let k = (0..3).find(|&k| a[k] != b[k]).unwrap();
        let mut out = BTreeMap::new();
        for t in a[k]..b[k] {
            let mut c = a;
            c[k] = t;
            let mut fs = Vec::new();
            for axis in (0..3).filter(|&x| x != k) {
                let other = 3 - k - axis;
                for d in [0, -1] {
                    let mut p = c;
                    p[other] += d;
                    if let Some(f) = self.grid.facets.get(&(axis, p)) {
                        fs.push(f.made.clone());
                    }
                }
            }
            out.insert(c, fs);
        }
        out
    }
}
fn fit(a: &[BTreeSet<Label>], b: &[BTreeSet<Label>]) -> bool {
    // each side of a has a side of b that shares a maker
    a.iter().all(|x| b.iter().any(|y| !x.is_disjoint(y)))
        && b.iter().all(|x| a.iter().any(|y| !x.is_disjoint(y)))
}

/// Judges that a name for `was` (in `k0`) now denotes `is` (in `k1`).
fn judge(k0: &Known, was: &Geo, k1: &Known, is: &Geo) -> Option<&'static str> {
    match (was, is) {
        (Geo::Vertex(a), Geo::Vertex(b)) => (a != b).then_some("VERTEX MOVED"),
        (Geo::Face(a), Geo::Face(b)) => {
            let (m0, m1) = (k0.made(a, false), k1.made(b, false));
            if m0.is_disjoint(&m1) {
                return Some("FACE OF ANOTHER MAKER");
            }
            // the faces of the new body that hold area of the old one by a maker of it
            let of: Vec<_> = k1
                .geo
                .values()
                .filter_map(|g| match g {
                    Geo::Face(f) => Some(f),
                    _ => None,
                })
                .filter(|f| {
                    f.iter()
                        .any(|x| a.contains(x) && !k1.grid.facets[x].made.is_disjoint(&m0))
                })
                .collect();
            if a.is_disjoint(b) && !of.is_empty() {
                return Some("FACE: A SIBLING");
            }
            if a.is_disjoint(b) {
                return Some("face elsewhere, none left");
            }
            if of.len() > 1 {
                return Some("FACE DIVIDED, ONE TAKEN");
            }
            if !m1.is_subset(&k0.made(a, true)) {
                return Some("face merged into more");
            }
            None
        }
        (Geo::Edge(a, b), Geo::Edge(c, d)) => {
            let k = (0..3).find(|&k| a[k] != b[k]).unwrap();
            if (0..3).any(|x| x != k && (a[x] != c[x] || c[x] != d[x])) {
                return Some("EDGE ON ANOTHER LINE");
            }
            let (s0, s1) = (k0.sides(*a, *b), k1.sides(*c, *d));
            if !s0.values().any(|x| s1.values().any(|y| fit(x, y))) {
                return Some("EDGE OF OTHER FACES");
            }
            let over = |p: I3, q: I3| p[k].max(a[k]) < q[k].min(b[k]);
            let of: Vec<_> = k1
                .geo
                .values()
                .filter_map(|g| match g {
                    Geo::Edge(p, q) => Some((*p, *q)),
                    _ => None,
                })
                .filter(|(p, q)| {
                    p[k] != q[k]
                        && (0..3).all(|x| x == k || p[x] == a[x])
                        && over(*p, *q)
                        && k1
                            .sides(*p, *q)
                            .iter()
                            .any(|(at, y)| s0.get(at).is_some_and(|x| fit(x, y)))
                })
                .collect::<BTreeSet<_>>()
                .into_iter()
                .collect::<Vec<_>>();
            if !over(*c, *d) {
                return Some(if of.is_empty() {
                    "edge elsewhere, none left"
                } else {
                    "EDGE: A SIBLING"
                });
            }
            if of.len() > 1 {
                return Some("EDGE DIVIDED, ONE TAKEN");
            }
            if c[k] < a[k] || d[k] > b[k] {
                return Some("edge longer than it was");
            }
            None
        }
        _ => Some("ANOTHER KIND"),
    }
}

#[derive(Clone, Debug)]
enum K {
    Cut(Vec<usize>),
    Fillet,
    Place,
    Union(usize),
}
#[derive(Clone, Debug)]
struct O {
    id: RecipeNodeId,
    k: K,
}

struct Rng(u64);
impl Rng {
    fn n(&mut self, m: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 11) as usize % m
    }
}

const PLATE: (I3, I3) = ([0, 0, 0], [8, 5, 3]);

struct World {
    run: Run,
    tools: Vec<(RecipeNodeId, (I3, I3))>,
    ops: Vec<O>,
}

fn boxed(run: &mut Run, b: (I3, I3)) -> RecipeNodeId {
    let f = |i: i32| f64::from(i);
    let (doc, bar) = block(
        run.doc.clone(),
        (f(b.0[0]), f(b.1[0])),
        (f(b.0[1]), f(b.1[1])),
        f(b.1[2] - b.0[2]),
    );
    let (doc, placed) = fixture::slid(doc, run.space, bar, [0.0, 0.0, f(b.0[2])]);
    run.doc = doc;
    placed
}

fn grids(
    plate: RecipeNodeId,
    tools: &[(RecipeNodeId, (I3, I3))],
    ops: &[O],
) -> BTreeMap<RecipeNodeId, Grid> {
    let mut g = Grid::empty();
    g.step(plate, true, &[PLATE]);
    let mut out = BTreeMap::new();
    for o in ops {
        match &o.k {
            K::Cut(ts) => g.step(
                o.id,
                false,
                &ts.iter().map(|&t| tools[t].1).collect::<Vec<_>>(),
            ),
            K::Union(t) => g.step(o.id, true, &[tools[*t].1]),
            _ => {}
        }
        out.insert(o.id, g.clone());
    }
    out
}

fn random_box(r: &mut Rng) -> (I3, I3) {
    let mut lo = [0; 3];
    let mut hi = [0; 3];
    for k in 0..3 {
        let m = PLATE.1[k];
        let through = r.n(if k == 2 { 2 } else { 4 }) == 0;
        if through {
            lo[k] = -1;
            hi[k] = m + 1;
            continue;
        }
        lo[k] = r.n(m as usize + 1) as i32 - 1;
        hi[k] = (lo[k] + 1 + r.n(3) as i32).min(m + 1);
    }
    (lo, hi)
}

#[derive(Default, Debug)]
struct Tally {
    recipes: usize,
    unknown: usize,
    edits: usize,
    refused_base: usize,
    held: usize,
    gone: usize,
    tied: usize,
    soft: BTreeMap<String, usize>,
    failures: BTreeMap<String, usize>,
    wrong: Vec<String>,
}

fn fuzz(seed: u64, n: usize, placed_part: bool, unions: bool, fillets: bool, tl: &mut Tally) {
    let mut r = Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) | 1);
    for _ in 0..n {
        let tag = r.0;
        let mut store = PartStore::new();
        let mut run;
        {
            let drawn = |id: &str| {
                let doc = ProfileDoc::empty_derived(id, Tol::witness());
                let (doc, plate) = block(
                    doc,
                    (0.0, PLATE.1[0] as f64),
                    (0.0, PLATE.1[1] as f64),
                    PLATE.1[2] as f64,
                );
                let (doc, stood) = fixture::insert(doc, fixture::stood(plate));
                (producing(doc, stood), plate, stood)
            };
            if placed_part {
                let part = store.insert(drawn("r1-fuzz-part").0, Tol::witness());
                let (host, _, space) = drawn("r1-fuzz-host");
                let (doc, copy) = fixture::insert(host, fixture::mated_instance(part));
                run = Run {
                    doc,
                    plate: copy,
                    space,
                    end: copy,
                };
            } else {
                let (doc, plate, stood) = drawn("r1-fuzz-host");
                run = Run {
                    doc,
                    plate: stood,
                    space: stood,
                    end: stood,
                };
            }
        }
        let opts = if placed_part {
            with_resolver(store.clone())
        } else {
            EvalOptions::default()
        };
        let evals = |doc: &ProfileDoc| fixture::run(doc, &opts);
        let mut tools = Vec::new();
        for _ in 0..6 {
            let b = random_box(&mut r);
            tools.push((boxed(&mut run, b), b));
        }
        let len_ = 3 + r.n(4);
        let mut ops: Vec<O> = Vec::new();
        let cut_tools = |r: &mut Rng| -> Vec<usize> {
            let k = [1, 1, 1, 2, 2, 3][r.n(6)];
            let mut v = Vec::new();
            while v.len() < k {
                let t = r.n(6);
                if !v.contains(&t) {
                    v.push(t);
                }
            }
            v
        };
        for i in 0..len_ {
            let w = r.n(10);
            let k = if w == 0 {
                K::Place
            } else if w <= 2 && unions && i > 0 {
                K::Union(r.n(6))
            } else if w <= 4 && fillets {
                K::Fillet
            } else {
                K::Cut(cut_tools(&mut r))
            };
            let id = match &k {
                K::Cut(t) => {
                    let t: Vec<_> = t.iter().map(|&t| tools[t].0).collect();
                    run.cut(&t)
                }
                K::Place => {
                    run.end = run.insert(fixture::stood(run.end));
                    run.end
                }
                K::Union(t) => {
                    let read = |n: RecipeNodeId| BodyRead::plain(Operand::Node(n));
                    run.end = run.insert(Node::Union {
                        members: Bodies::spelled(vec![read(run.end), read(tools[*t].0)]),
                    });
                    run.end
                }
                K::Fillet => {
                    let ev = evals(&run.doc);
                    let Some(t) = ev.table_at(run.end) else { break };
                    // an upright, or any, edge of the body
                    let es: Vec<StableName> = t.iter().filter(|(n, e)| n.kind == EntityKind::Edge && matches!(e, Entry::Unique(x) if points(&ev, run.end, x.key).is_some_and(|p| (p[0][2]-p[1][2]).abs() > 0.5))).map(|(n, _)| n.clone()).collect();
                    if es.is_empty() {
                        break;
                    }
                    let e = es[r.n(es.len())].clone();
                    run.fillet(&e)
                }
            };
            ops.push(O { id, k });
        }
        let ev0 = evals(&run.doc);
        tl.recipes += 1;
        let g0 = grids(run.plate, &tools, &ops);
        let mut known0 = BTreeMap::new();
        for o in &ops {
            if let Some(e) = fixture::own_failure(&ev0, o.id) {
                let s = format!("{:?}", e.kind);
                let s: String = s
                    .chars()
                    .take(if s.contains("Naming") { 150 } else { 40 })
                    .collect();
                *tl.failures.entry(s).or_default() += 1;
                tl.refused_base += 1;
                break;
            }
            if let Some(k) = know(&ev0, o.id, &g0[&o.id]) {
                known0.insert(o.id, k);
            } else {
                tl.unknown += 1;
            }
        }
        if known0.is_empty() {
            continue;
        }
        // edits
        for _ in 0..4 {
            let is_cut = |i: usize| ops.get(i).is_some_and(|o| matches!(o.k, K::Cut(_)));
            let mut run = run.clone();
            let mut ops = ops.clone();
            let prev = |ops: &[O], i: usize| if i == 0 { run.plate } else { ops[i - 1].id };
            let i = r.n(ops.len());
            let what;
            match r.n(4) {
                0 | 1 => {
                    if !is_cut(i) {
                        continue;
                    }
                    let t = cut_tools(&mut r);
                    let ts: Vec<_> = t.iter().map(|&t| tools[t].0).collect();
                    let p = prev(&ops, i);
                    let id = run.cut_of(p, &ts);
                    run.repoint(ops[i].id, id);
                    what = format!("insert {t:?} before {i}");
                    ops.insert(i, O { id, k: K::Cut(t) });
                }
                2 => {
                    if !is_cut(i + 1) {
                        continue;
                    }
                    let p = prev(&ops, i);
                    run.repoint(ops[i + 1].id, p);
                    what = format!("delete {i}");
                    ops.remove(i);
                }
                _ => {
                    if !(is_cut(i) && is_cut(i + 1) && is_cut(i + 2)) {
                        continue;
                    }
                    let p = prev(&ops, i);
                    let (a, b, c) = (ops[i].id, ops[i + 1].id, ops[i + 2].id);
                    run.repoint(b, p);
                    run.repoint(a, b);
                    run.repoint(c, a);
                    ops.swap(i, i + 1);
                    what = format!("swap {i}");
                }
            }
            let ev1 = evals(&run.doc);
            tl.edits += 1;
            let g1 = grids(run.plate, &tools, &ops);
            for o in &ops {
                if let Some(e) = fixture::own_failure(&ev1, o.id) {
                    let s = format!("{:?}", e.kind);
                    let s: String = s
                        .chars()
                        .take(if s.contains("Naming") { 150 } else { 40 })
                        .collect();
                    *tl.failures.entry(s).or_default() += 1;
                    break;
                }
                let Some(k0) = known0.get(&o.id) else {
                    continue;
                };
                let Some(k1) = know(&ev1, o.id, &g1[&o.id]) else {
                    tl.unknown += 1;
                    continue;
                };
                let (t0, t1) = (ev0.table_at(o.id).unwrap(), ev1.table_at(o.id).unwrap());
                for (n, e) in t0.iter() {
                    let Entry::Unique(e) = e else { continue };
                    let Some(was) = k0.geo.get(&e.key) else {
                        continue;
                    };
                    match t1.denotes(n) {
                        None => tl.gone += 1,
                        Some(Entry::Tied(_)) => tl.tied += 1,
                        Some(Entry::Unique(x)) => {
                            let Some(is) = k1.geo.get(&x.key) else {
                                *tl.soft
                                    .entry("resolved to what the grid has not".into())
                                    .or_default() += 1;
                                continue;
                            };
                            tl.held += 1;
                            if let Some(why) = judge(k0, was, &k1, is) {
                                *tl.soft.entry(why.into()).or_default() += 1;
                                if why.chars().next().unwrap().is_uppercase()
                                    && why.chars().nth(1).unwrap().is_uppercase()
                                    && tl.wrong.len() < 400
                                {
                                    let boxes: Vec<_> = tools.iter().map(|t| t.1).collect();
                                    tl.wrong.push(format!("{why} [{tag}] {what}, at {:?} ops {:?} row {} tools {boxes:?}\n   {n}\n   {} -> {}", o.id, ops, t1.lookup(n).is_some(), brief(was), brief(is)));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
fn brief(g: &Geo) -> String {
    match g {
        Geo::Face(f) => {
            let a = f.iter().next().unwrap();
            let (c, _) = corners_of(f);
            format!("face axis {} at {} corners {c:?}", a.0, a.1[a.0])
        }
        o => format!("{o:?}"),
    }
}

fn fuzzed(part: bool, unions: bool, fillets: bool) {
    let seed: u64 = std::env::var("R1_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let n: usize = std::env::var("R1_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(20);
    let mut tl = Tally::default();
    let t = std::time::Instant::now();
    for s in 0..n as u64 {
        let mut one = Tally::default();
        fuzz(seed * 1000 + s, 5, part, unions, fillets, &mut one);
        tl.recipes += one.recipes;
        tl.unknown += one.unknown;
        tl.edits += one.edits;
        tl.refused_base += one.refused_base;
        tl.held += one.held;
        tl.gone += one.gone;
        tl.tied += one.tied;
        for (k, v) in one.soft {
            *tl.soft.entry(k).or_default() += v;
        }
        for (k, v) in one.failures {
            *tl.failures.entry(k).or_default() += v;
        }
        tl.wrong.extend(one.wrong);
    }
    let mut per: BTreeMap<String, usize> = BTreeMap::new();
    for w in &tl.wrong {
        let k = w.split(" [").next().unwrap().to_string();
        let c = per.entry(k).or_default();
        *c += 1;
        if *c <= 4 {
            println!("{w}");
        }
    }
    let wrong = tl.wrong.len();
    tl.wrong.clear();
    println!(
        "part {part} unions {unions} fillets {fillets}: {tl:#?}\nWRONG {wrong} in {:?}",
        t.elapsed()
    );
}
#[test]
fn fz_plain() {
    fuzzed(false, false, false);
}
#[test]
fn fz_part() {
    fuzzed(true, false, false);
}
#[test]
fn fz_union() {
    fuzzed(false, true, false);
}
#[test]
fn fz_fillet() {
    fuzzed(false, false, true);
}
#[test]
fn fz_all() {
    fuzzed(true, true, true);
}

#[inline(never)]
fn r1_last(doc: &ProfileDoc, prior: &Evaluation<f64>) -> Evaluation<f64> {
    fixture::run_with_prior(doc, prior)
}
#[test]
fn cg() {
    let n: i32 = std::env::var("R1_HOLES")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(5);
    let doc = ProfileDoc::empty_derived("r1-cg", Tol::witness());
    let (doc, plate) = block(doc, (0.0, 11.0), (0.0, 21.0), H);
    let mut run = Run {
        doc,
        plate,
        space: plate,
        end: plate,
    };
    let mut at = |run: &mut Run, i: i32| {
        let t = run.tool(f64::from(1 + i % 10), f64::from(1 + i / 10), 0.2);
        run.cut(&[t])
    };
    for i in 0..n - 1 {
        at(&mut run, i);
    }
    let prior = eval(&run.doc);
    let last = at(&mut run, n - 1);
    let ev = r1_last(&run.doc, &prior);
    assert!(ev.stand(last).is_ok());
    println!("{} names", ev.table_at(last).unwrap().iter().count());
}
