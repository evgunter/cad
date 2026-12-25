/// The seam along a wall that two tools made: which edits divide it, and what the selection takes.
#[test]
fn d3_merged_wall() {
    let ends = |run: &Run, ev: &Evaluation<f64>, at, n: &StableName| {
        denotes(run, ev, at, n).map(|p| {
            sorted(&p)
                .iter()
                .map(|q| (q[0] as f64 / 1e7, q[1] as f64 / 1e7))
                .collect::<Vec<_>>()
        })
    };
    for listed in [false, true] {
        for (ya, yb) in [
            ((-1.0, 1.0), (-1.0, 5.0)),
            ((-1.0, 1.0), (1.0, 5.0)),
            ((-1.0, 2.0), (1.0, 5.0)),
        ] {
            for how in [
                "value",
                "inserted cut",
                "inserted slot",
                "cut after, re-pointed",
            ] {
                let mut run = Run::plate();
                let base = run.plate;
                // the hole's tool, slid by a value
                let profile = run.insert(Node::Profile(ProfileProgram {
                    loops: vec![LoopProgram::Circle {
                        centre: [len(2.0), len(3.0)],
                        radius: len(0.2),
                    }],
                    ids: Vec::new(),
                    on: None,
                }));
                let ext = run.insert(Node::Extrude {
                    profile: profile.into(),
                    distance: len(3.0),
                    slide: editor_core::straight(),
                });
                let (doc, tool) = fixture::slid(run.doc.clone(), run.space, ext, [1.0, 0.0, -1.0]);
                run.doc = doc;
                let hole = run.cut(&[tool]);
                let a = run.bar((7.0, 13.0), ya);
                let b = run.bar((7.0, 13.0), yb);
                let (first, end) = if listed {
                    let c = run.cut(&[a, b]);
                    (c, c)
                } else {
                    let c = run.cut(&[a]);
                    (c, run.cut(&[b]))
                };
                let ev = eval(&run.doc);
                if let Some(e) = fixture::own_failure(&ev, end) {
                    println!("FAILED {:?}", e.kind);
                    continue;
                }
                let on = On([Some(7.0), None, Some(H)]);
                let found = named_on(&ev, end, EntityKind::Edge, on);
                let [edge] = found.as_slice() else {
                    println!(
                        "listed {listed} {ya:?} {yb:?}: {} edges on the line",
                        found.len()
                    );
                    continue;
                };
                match how {
                    "value" => {
                        let slot = fixture::value_slot(
                            &run.doc,
                            tool,
                            editor_core::Coord::slide(editor_core::TargetAxis::X),
                        );
                        run.apply(&DocEdit::SetParam {
                            node: tool,
                            slot,
                            value: len(5.0).into(),
                            fresh: vec![],
                        });
                    }
                    "inserted cut" => {
                        let t = run.tool(7.0, 3.0, 0.2);
                        let n = run.cut_of(base, &[t]);
                        run.repoint(hole, n);
                    }
                    "inserted slot" => {
                        let t = run.bar((4.0, 9.0), (2.5, 3.0));
                        let n = run.cut_of(hole, &[t]);
                        run.repoint(first, n);
                    }
                    _ => continue,
                }
                let ev = eval(&run.doc);
                if let Some(e) = fixture::own_failure(&ev, end) {
                    println!(
                        "{how} FAILED {:?}",
                        format!("{:?}", e.kind)
                            .chars()
                            .take(200)
                            .collect::<String>()
                    );
                    continue;
                }
                let pieces: Vec<_> = named_on(&ev, end, EntityKind::Edge, on)
                    .iter()
                    .map(|n| (format!("{n}").len(), ends(&run, &ev, end, n)))
                    .collect();
                println!(
                    "listed {listed} {ya:?} {yb:?} {how}: the selection {:?}; there {:?}",
                    ends(&run, &ev, end, edge),
                    pieces
                );
            }
        }
    }
}

/// a family of a placed part, its source re-pointed to the part's other copy; and one placement of it
#[test]
fn d6_a_familys_source_re_pointed() {
    let mut store = PartStore::new();
    let plate = |id: &str| {
        let doc = ProfileDoc::empty_derived(id, Tol::witness());
        let (doc, p) = block(doc, (0.0, L), (0.0, W), H);
        fixture::insert(doc, fixture::stood(p))
    };
    let (inner, st) = plate("d6-part");
    let inner = inner
        .apply(
            &DocEdit::SetProduct {
                product: Some(Operand::Node(st)),
            },
            Tol::witness(),
        )
        .unwrap()
        .doc;
    let part = store.insert(inner, Tol::witness());
    let (host, space) = plate("d6-host");
    let (doc, a) = fixture::insert(host, fixture::mated_instance(part));
    let (doc, b) = fixture::insert(doc, fixture::mated_instance(part));
    let opts = with_resolver(store.clone());
    for family in [false, true] {
        let mut run = Run {
            doc: doc.clone(),
            plate: a,
            space,
            end: a,
        };
        let (xs, from) = if family {
            let (doc, _, xs) = fixture::row(
                run.doc.clone(),
                a,
                ("k", 2),
                editor_core::TargetAxis::Y,
                10.0,
            );
            run.doc = doc;
            (
                xs,
                BodyRead::indexed(xs, vec![editor_core::Formula::count(0)]),
            )
        } else {
            let s = run.insert(fixture::stood(a));
            (s, BodyRead::plain(Operand::Node(s)))
        };
        let hole = run.tool(3.0, 2.0, 0.2);
        let cut = run.insert(Node::Subtract {
            from,
            tool: Bodies::spelled(vec![BodyRead::plain(Operand::Node(hole))]),
        });
        let ev = fixture::run(&run.doc, &opts);
        let edge = one_on(&ev, cut, EntityKind::Edge, TOP_FRONT);
        run.apply(&DocEdit::SetParam {
            node: xs,
            slot: SlotId::Operand(OperandSlot::Source),
            value: SlotValue::Read(Operand::Node(b)),
            fresh: vec![],
        });
        let ev = fixture::run(&run.doc, &opts);
        println!(
            "family {family}: {edge}; source re-pointed: {:?} {:?}",
            denotes(&run, &ev, cut, &edge).map(|p| span(&p)),
            ev.node_error(cut).map(|e| format!("{:?}", e.kind))
        );
    }
}

/// A land that one tool cuts off, divided upstream: what a selection of the land takes.
#[test]
fn d7_a_land_divided_upstream() {
    for shape in [
        "an L-shaped slot",
        "a slot and an end trim, listed",
        "a slot, then an end trim",
    ] {
        for how in ["value", "inserted cut"] {
            let mut run = Run::plate();
            let base = run.plate;
            // a notch in the front edge, elsewhere: slid by a value to x = 1..2
            let (doc, bar) = block(run.doc.clone(), (9.0, 10.0), (-1.0, 2.2), 3.0);
            let (doc, notch) = fixture::slid(doc, run.space, bar, [1.0, 0.0, -1.0]);
            run.doc = doc;
            let first = run.cut(&[notch]);
            let end = match shape {
                "an L-shaped slot" => {
                    let (doc, prof) = fixture::on_frame(
                        run.doc.clone(),
                        [0.0, 0.0, 0.0],
                        [1.0, 0.0, 0.0],
                        [0.0, 1.0, 0.0],
                        vec![vec![
                            (-1.0, 2.0),
                            (4.0, 2.0),
                            (4.0, -1.0),
                            (4.5, -1.0),
                            (4.5, 2.5),
                            (-1.0, 2.5),
                        ]],
                    );
                    run.doc = doc;
                    let t = run.swept(prof);
                    run.cut(&[t])
                }
                "a slot and an end trim, listed" => {
                    let a = run.bar((-1.0, 4.5), (2.0, 2.5));
                    let b = run.bar((4.0, 4.5), (-1.0, 2.5));
                    run.cut(&[a, b])
                }
                _ => {
                    let a = run.bar((-1.0, 4.5), (2.0, 2.5));
                    let b = run.bar((4.0, 4.5), (-1.0, 2.5));
                    run.cut(&[a]);
                    run.cut(&[b])
                }
            };
            let ev = eval(&run.doc);
            if let Some(e) = fixture::own_failure(&ev, end) {
                println!("{shape} FAILED {:?}", e.kind);
                continue;
            }
            let lands = |ev: &Evaluation<f64>| -> Vec<(StableName, (f64, f64), (f64, f64))> {
                ev.table_at(end)
                    .unwrap()
                    .iter()
                    .filter(|(n, _)| n.kind == EntityKind::Face)
                    .filter_map(|(n, e)| {
                        let Entry::Unique(r) = e else { return None };
                        let p = points(ev, end, r.key)?;
                        let ys: Vec<f64> = p.iter().map(|q| q[1]).collect();
                        let y1 = ys.iter().copied().fold(f64::MIN, f64::max);
                        let y0 = ys.iter().copied().fold(f64::MAX, f64::min);
                        (p.iter().all(|q| (q[2] - H).abs() < 1e-9) && y1 < 2.1 && span(&p).1 < 4.1)
                            .then(|| (n.clone(), span(&p), (y0, y1)))
                    })
                    .collect()
            };
            let was = lands(&ev);
            let [(land, at, _)] = was.as_slice() else {
                println!("{shape}: {} lands", was.len());
                continue;
            };
            let (land, at) = (land.clone(), *at);
            match how {
                "value" => {
                    let slot = fixture::value_slot(
                        &run.doc,
                        notch,
                        editor_core::Coord::slide(editor_core::TargetAxis::X),
                    );
                    run.apply(&DocEdit::SetParam {
                        node: notch,
                        slot,
                        value: len(-8.0).into(),
                        fresh: vec![],
                    });
                }
                _ => {
                    let t = run.bar((1.0, 2.0), (-1.0, 2.2));
                    let n = run.cut_of(base, &[t]);
                    run.repoint(first, n);
                }
            }
            let ev = eval(&run.doc);
            if let Some(e) = fixture::own_failure(&ev, end) {
                println!(
                    "{shape} {how} FAILED {}",
                    format!("{:?}", e.kind)
                        .chars()
                        .take(200)
                        .collect::<String>()
                );
                continue;
            }
            println!(
                "{shape}, {how}: the land {at:?} is in {:?}; the selection takes {:?}",
                lands(&ev).iter().map(|l| l.1).collect::<Vec<_>>(),
                denotes(&run, &ev, end, &land).map(|p| span(&p))
            );
        }
    }
}
