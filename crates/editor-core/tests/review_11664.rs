//! Probes of the review of PR 11664: a step's point read off an earlier
//! piece of its own profile.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::a_point_reads_an_earlier_piece::*;
use crate::fixture::{self, insert, len, len2, scl, step};
use editor_core::*;
use geom_core::{Interval, Point2, Tol};
use profile::{ArcSweep, Step};

fn count(doc: ProfileDoc, name: &str, value: i64) -> (ProfileDoc, VarId) {
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::new(name).unwrap(),
            def: VarDecl::Free(FreeVar::Count { value }),
        },
    );
    let var = doc.var_named(name).unwrap();
    (doc, var)
}

fn toward(x: f64, y: f64) -> ProgramStep<Formula> {
    ProgramStep::Toward {
        dx: scl(x),
        dy: scl(y),
    }
}

/// A triangle whose arc is about `read`, closed by the seam fillet.
fn seamed(read: Def) -> LoopF {
    LoopProgram::Chain(vec![
        start(len2([1.0, 0.0])),
        to(len2([5.0, 0.0])),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: read.into(),
            winding: ArcSweep::Ccw,
            target: ProgramTarget::Point(len2([3.4, 3.2]).into()),
        }),
        to(len2([0.0, 4.0])),
        toward(0.0, -1.0),
        ProgramStep::Fillet(len(0.25)),
        ProgramStep::CloseTo,
    ])
}

fn verdict(doc: &ProfileDoc, node: AuthoredNode) -> String {
    match editor_core::apply(doc, &insertion(node), Tol::witness()) {
        Err(e) => format!("DOOR {e}"),
        Ok(a) => {
            let id = *a.doc.ids().last().unwrap();
            let ev = fixture::run(&a.doc, &EvalOptions::default());
            match ev.usable(id) {
                Ok(_) => format!("STANDS {:?}", drawn(&a.doc, id)),
                Err(_) => format!("EVAL {}", fixture::own_failure(&ev, id).unwrap()),
            }
        }
    }
}

/// **A read of the first piece's start is refused under the seam fillet at
/// every key that is the reader's own copy**, one that only evaluation
/// counts included: resolved there, it is a place where no piece starts.
#[test]
fn p1_own_start_at_a_counted_key() {
    let (doc, k) = fixture::index(empty(), "k", 1);
    let (doc, n) = count(doc, "n", 0);
    let here = || Formula::var(k, Dimension::Count);
    let plus = Formula::add(here(), Formula::count(0)).unwrap();
    let keys = [
        ("k", here()),
        ("0", Formula::count(0)),
        ("n", Formula::var(n, Dimension::Count)),
        ("k + 0", plus),
    ];
    let mut stands = Vec::new();
    for (what, key) in keys {
        let read = Def::vertex(leg(at(0, 1)).at(k, key));
        let said = verdict(&doc, profile(vec![each(k, seamed(read))]));
        if said.starts_with("STANDS") {
            stands.push(what);
        }
    }
    assert!(stands.is_empty(), "stands at {stands:?}");
}

/// **One named point is one point**, whichever step reads it.
#[test]
fn p1b_a_named_read_is_one_point() {
    let (doc, k) = fixture::index(empty(), "k", 1);
    let (doc, n) = count(doc, "n", 0);
    let read = Def::vertex(leg(at(0, 1)).at(k, Formula::var(n, Dimension::Count)));
    let (doc, p) = insert(doc, profile(vec![each(k, seamed(read))]));
    let seat = SlotId::Operand(OperandSlot::Point {
        loop_: 0,
        step: 2,
        arg: PointArg::Center,
    });
    let point = doc.slot(p, seat).unwrap();
    let (doc, _) = step(
        doc,
        DocEdit::RenameVar {
            var: point.into(),
            name: Some(VarName::new("c").unwrap()),
        },
    );
    let mut loops: Vec<LoopF> = program(&doc, p)
        .loops
        .iter()
        .map(LoopProgram::authored)
        .collect();
    let mut ids = kept(&doc, p);
    loops.push(circle(Operand::Var(point), 0.1));
    ids.push(vec![None]);
    let (doc, _) = step(doc, set(p, loops, ids));
    let Step::ArcTo(profile::ArcData::Center { c, .. }) = &drawn(&doc, p)[0][2] else {
        panic!()
    };
    assert_eq!([c.x, c.y], centre(&doc, p, 1));
}

/// A read while an old fillet stands open, of a piece drawn before it.
#[test]
fn p5_a_read_past_an_open_fillet() {
    for (name, read) in [
        ("leg1 start", Def::vertex(leg(at(0, 1)))),
        (
            "runin",
            Def::vertex(PieceRead::new(at(0, 3), PieceRole::RunIn)),
        ),
        (
            "arc centre",
            Def::centre(PieceRead::new(at(0, 3), PieceRole::Arc)),
        ),
        ("entry", Def::entry(at(0, 0))),
    ] {
        // Up the right side, a fillet, and an arrival anchored at the read.
        let lp = LoopProgram::Chain(vec![
            start(len2([0.0, 4.0])),
            to(len2([4.0, 0.0])),
            toward(0.0, 1.0),
            ProgramStep::Fillet(len(0.25)),
            ProgramStep::At(read.into()),
            toward(-1.0, 0.0),
            ProgramStep::Line(len(1.0)),
            close(),
        ]);
        eprintln!("OPEN {name}: {}", verdict(&empty(), profile(vec![lp])));
    }
}

/// Each named piece's start and centre read by a later loop is the
/// canonical loop's own corner, at f64 and inside the interval's.
#[test]
fn p6_every_piece_of_a_filleted_loop() {
    let body = || seamed(Def::entry(at(0, 0)));
    let roles = [
        ("leg1", Def::vertex(leg(at(0, 1)))),
        ("arc c", Def::centre(leg(at(0, 2)))),
        ("arc v", Def::vertex(leg(at(0, 2)))),
        ("leg3", Def::vertex(leg(at(0, 3)))),
        (
            "in",
            Def::vertex(PieceRead::new(at(0, 5), PieceRole::RunIn)),
        ),
        ("fa", Def::vertex(PieceRead::new(at(0, 5), PieceRole::Arc))),
        ("fc", Def::centre(PieceRead::new(at(0, 5), PieceRole::Arc))),
    ];
    let mut loops = vec![body()];
    loops.extend(roles.iter().map(|(_, d)| circle(d.clone(), 0.01)));
    let (doc, p) = insert(empty(), profile(loops));
    let own = profile::replay(&drawn(&doc, p)[0], Tol::witness()).unwrap();
    eprintln!("LOOP {:?}", own.vertices());
    let wide = program(&doc, p)
        .resolve_with::<Interval>(
            &doc.var_env::<Interval>(),
            Tol::witness().into(),
            None,
            &doc,
        )
        .unwrap()
        .loops;
    assert_eq!(own.vertices().len(), 5);
    let want = [
        [0.25, 0.0],
        [1.0, 0.0],
        [5.0, 0.0],
        [3.4, 3.2],
        [0.0, 4.0],
        [0.0, 0.25],
        [0.25, 0.25],
    ];
    for (i, (name, _)) in roles.iter().enumerate() {
        close_to(centre(&doc, p, i + 1), want[i]);
        let Step::Circle {
            centre: Point2 { x, y },
            ..
        } = &wide[i + 1][0]
        else {
            panic!("{name}")
        };
        for (held, at) in [(x, want[i][0]), (y, want[i][1])] {
            assert!(
                geom_core::interval::certified_lo(*held) - 1e-12 <= at
                    && at <= geom_core::interval::certified_hi(*held) + 1e-12,
                "{name}: {held:?} {at}"
            );
        }
    }
}

/// Complete-loop forms and each copy, as a later loop reads them.
#[test]
fn p7_carriers() {
    let (doc, k) = fixture::index(empty(), "k", 3);
    let piece = |l, i| PieceRead::new(at(l, 0), PieceRole::Piece(i));
    let rect = LoopProgram::Rectangle {
        centre: len2([1.0, 1.0]).into(),
        width: len(8.0),
        height: len(6.0),
    };
    let split = LoopProgram::CircleSplit {
        centre: len2([0.5, 0.0]).into(),
        radius: len(1.0),
        n: 3,
        phase: fixture::ang(0.0),
    };
    let reads = [
        Def::vertex(piece(0, 0)),
        Def::vertex(piece(0, 2)),
        Def::vertex(piece(1, 1)),
        Def::centre(piece(1, 2)),
        Def::vertex(piece(2, 0).at(k, Formula::count(2))),
    ];
    let mut loops = vec![rect, split, each(k, circle(along_the_row(k), 0.25))];
    loops.extend(reads.map(|d| circle(d, 0.01)));
    let (doc, p) = insert(doc, profile(loops));
    for i in 5..10 {
        eprintln!("CARRIER {i}: {:?}", centre(&doc, p, i));
    }
}

/// The cost of a loop whose every leg ends at a read of an earlier leg.
#[test]
#[ignore = "a measurement, minutes in a debug build"]
fn p3_cost() {
    for n in [50u32, 100, 200, 400] {
        let corner = [[4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
        let chain = |reads: bool| {
            let mut steps = vec![start(len2([0.0, 0.0]))];
            for i in 1..=n {
                steps.push(if reads && i > 3 {
                    to(Def::vertex(leg(at(0, i - 2))))
                } else {
                    to(len2(corner[(i as usize - 1) % 3]))
                });
            }
            steps.push(close());
            LoopProgram::Chain(steps)
        };
        let after = |reads: bool| {
            let mut loops = vec![chain(false)];
            loops.extend((1..=n).map(|i| {
                circle(
                    if reads {
                        Operand::from(Def::vertex(leg(at(0, i))))
                    } else {
                        len2([0.0, 0.0]).into()
                    },
                    1.0,
                )
            }));
            loops
        };
        for (what, loops) in [
            ("own plain", vec![chain(false)]),
            ("own read", vec![chain(true)]),
            ("later plain", after(false)),
            ("later read", after(true)),
        ] {
            let t = std::time::Instant::now();
            let (doc, p) = insert(empty(), profile(loops));
            let door = t.elapsed();
            let t = std::time::Instant::now();
            let r = program(&doc, p)
                .resolve_with(&doc.var_env::<f64>(), Tol::witness().into(), None, &doc)
                .unwrap();
            let took = t.elapsed();
            assert_eq!(r.loops[0].len(), n as usize + 2);
            eprintln!("COST n={n} {what}: door={door:?} resolve={took:?}");
        }
    }
}

/// **Every read, at every key, at every reader**: accepted where each
/// copy's piece is drawn before the copy that reads it, and nowhere else,
/// and then it is where the piece starts.
#[test]
fn p9_order_exhaustive() {
    let (doc, k) = fixture::index(empty(), "k", 3);
    let (doc, n) = count(doc, "n", 1);
    let here = || Formula::var(k, Dimension::Count);
    let pts = [[0.0, 0.0], [4.0, 0.0], [4.0, 3.0], [0.0, 3.0]];
    let x = |by: f64| {
        let s = Formula::count_to_scalar(here()).unwrap();
        Formula::add(Formula::mul(s, len(10.0)).unwrap(), len(by)).unwrap()
    };
    // Loops 0 and 3 are written once, 1 and 2 once a copy.
    let chain = |copied: bool, y: f64, via: Option<Def>| {
        let p = |i: usize| -> [Formula; 2] {
            [
                if copied { x(pts[i][0]) } else { len(pts[i][0]) },
                len(pts[i][1] + y),
            ]
        };
        let fourth = match via {
            Some(q) => ProgramStep::ArcTo(ProgramArcData::Via {
                q: q.into(),
                target: ProgramTarget::Point(p(3).into()),
            }),
            None => to(p(3)),
        };
        LoopProgram::Chain(vec![start(p(0)), to(p(1)), to(p(2)), fourth, close()])
    };
    let blocked = [false, true, true, false];
    let y = [0.0, 20.0, 40.0, 60.0];
    let (mut sound, mut unsound, mut cut, mut bad) = (0, 0, 0, Vec::new());
    for lr in 0..4usize {
        for lp in 0..4usize {
            for sp in 0..5u32 {
                if lp == 2 && sp > 0 {
                    continue;
                }
                for key in [
                    "none", "k", "0", "1", "2", "3", "-1", "k-1", "k+1", "n", "k-k",
                ] {
                    let value = |c: i64| match key {
                        "k" => c,
                        "k-1" => c - 1,
                        "k+1" => c + 1,
                        "n" => 1,
                        "k-k" => 0,
                        "none" => 0,
                        other => other.parse().unwrap(),
                    };
                    let form = || match key {
                        "k" => here(),
                        "k-1" => Formula::add(here(), Formula::count(-1)).unwrap(),
                        "k+1" => Formula::add(here(), Formula::count(1)).unwrap(),
                        "k-k" => Formula::mul(here(), Formula::count(0)).unwrap(),
                        "n" => Formula::var(n, Dimension::Count),
                        other => Formula::count(other.parse().unwrap()),
                    };
                    let role = if lp == 2 {
                        PieceRole::Piece(0)
                    } else {
                        PieceRole::Leg
                    };
                    let read = if sp == 0 && lp != 2 {
                        Def::Vertex {
                            of: VertexRead::Entry {
                                step: at(lp as u32, 0),
                                at: if key == "none" {
                                    vec![]
                                } else {
                                    vec![(k, form())]
                                },
                            },
                        }
                    } else {
                        let piece = PieceRead::new(at(lp as u32, sp), role);
                        let piece = if key == "none" {
                            piece
                        } else {
                            piece.at(k, form())
                        };
                        if lp == 2 {
                            Def::centre(piece)
                        } else {
                            Def::vertex(piece)
                        }
                    };
                    let q = |l: usize| (l == lr).then(|| read.clone());
                    let loops = vec![
                        chain(false, y[0], q(0)),
                        each(k, chain(true, y[1], q(1))),
                        each(
                            k,
                            circle(
                                q(2).map_or_else(
                                    || Operand::from([x(0.0), len(y[2])]),
                                    Operand::from,
                                ),
                                1.0,
                            ),
                        ),
                        chain(false, y[3], q(3)),
                    ];
                    let sr = if lr == 2 { 0 } else { 3 };
                    let copies = if blocked[lr] { 3 } else { 1 };
                    let expect = blocked[lp] == (key != "none")
                        && !(key.contains('k') && !blocked[lr])
                        && (0..copies).all(|c| {
                            let v = value(c);
                            let drawn = !blocked[lp] || (0..3).contains(&v);
                            drawn
                                && (lp < lr
                                    || lp == lr
                                        && (blocked[lp] && v < c
                                            || (!blocked[lp] || v == c) && sp < sr))
                        });
                    let name = format!("reader {lr} piece {lp}.{sp} key {key}");
                    let node = match editor_core::apply(
                        &doc,
                        &insertion(profile(loops)),
                        Tol::witness(),
                    ) {
                        Err(e) => {
                            unsound += 1;
                            if expect {
                                bad.push(format!("{name}: sound, door says {e}"));
                            }
                            continue;
                        }
                        Ok(a) => a,
                    };
                    let p = *node.doc.ids().last().unwrap();
                    match program(&node.doc, p).resolve_with(
                        &node.doc.var_env::<f64>(),
                        Tol::witness().into(),
                        None,
                        &node.doc,
                    ) {
                        Err(e) => {
                            unsound += 1;
                            if expect {
                                bad.push(format!("{name}: sound, evaluation says {e}"));
                            } else if matches!(key, "k" | "0" | "1" | "2" | "none") {
                                eprintln!("LATE {name}: {e}");
                            }
                        }
                        Ok(r) => {
                            if !expect {
                                bad.push(format!("{name}: unsound, resolves"));
                                continue;
                            }
                            sound += 1;
                            for c in 0..copies {
                                let at = [0, 1, 4, 7][lr] + c as usize;
                                let got = match r.loops[at].get(sr as usize) {
                                    Some(Step::ArcTo(profile::ArcData::Via { q, .. })) => *q,
                                    Some(Step::Circle { centre, .. }) => *centre,
                                    None => {
                                        cut += 1;
                                        continue;
                                    }
                                    other => panic!("{other:?}"),
                                };
                                let i = if sp == 0 { 0 } else { sp as usize - 1 };
                                let v = if blocked[lp] { value(c) as f64 } else { 0.0 };
                                let want = if lp == 2 {
                                    [10.0 * v, y[2]]
                                } else {
                                    [10.0 * v + pts[i][0], y[lp] + pts[i][1]]
                                };
                                if (got.x - want[0]).abs() + (got.y - want[1]).abs() > 1e-12 {
                                    bad.push(format!("{name} copy {c}: {got:?} is not {want:?}"));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!(
        "ORACLE sound={sound} unsound={unsound} cut={cut} bad={}",
        bad.len()
    );
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// A named read of a block's copy that three steps read crosses and comes
/// back as one variable.
#[test]
fn p4_a_named_keyed_read_crosses() {
    for (key_named, seats) in [(false, 3usize), (true, 3)] {
        let (doc, k) = fixture::index(empty(), "k", 3);
        let (doc, n) = count(doc, "n", 1);
        let key = if key_named {
            Formula::var(n, Dimension::Count)
        } else {
            Formula::count(1)
        };
        let read = Def::centre(PieceRead::new(at(1, 0), PieceRole::Piece(0)).at(k, key));
        let outer = LoopProgram::Rectangle {
            centre: len2([3.0, 0.0]).into(),
            width: len(20.0),
            height: len(6.0),
        };
        let (doc, p) = insert(
            doc,
            profile(vec![
                outer,
                each(k, circle(along_the_row(k), 0.25)),
                circle(read, 0.1),
            ]),
        );
        let seat = |loop_| {
            SlotId::Operand(OperandSlot::Point {
                loop_,
                step: 0,
                arg: PointArg::Center,
            })
        };
        let point = doc.slot(p, seat(2)).unwrap();
        let (doc, _) = step(
            doc,
            DocEdit::RenameVar {
                var: point.into(),
                name: Some(VarName::new("c").unwrap()),
            },
        );
        let mut ids = kept(&doc, p);
        let mut loops: Vec<LoopF> = program(&doc, p)
            .loops
            .iter()
            .map(LoopProgram::authored)
            .collect();
        for i in 1..seats {
            loops.push(circle(Operand::Var(point), 0.1 / (i as f64 + 1.0)));
            ids.push(vec![None]);
        }
        let (doc, _) = step(doc, set(p, loops, ids));
        for i in 2..2 + seats as u32 {
            assert_eq!(doc.slot(p, seat(i)), Some(point));
        }
        let back = load(&save(&doc, Tol::witness()).unwrap(), Tol::witness()).unwrap();
        assert!(back.bit_eq(&doc));
        let (doc, body) = insert(
            doc,
            Node::Extrude {
                profile: p.into(),
                distance: len(1.0),
                slide: editor_core::straight(),
            },
        );
        let (doc, placed) = step(
            doc,
            DocEdit::place(
                BodyRead::plain(Operand::output(body, 0)),
                Operand::Var(VarId::WORLD),
                editor_core::stand().bundle(),
            ),
        );
        let out =
            crate::refactor_pose_definitions::split(&doc, &[p, body, placed.unwrap()], "keyed");
        let there = out
            .part
            .ids()
            .into_iter()
            .find(|&i| matches!(out.part.node(i), Some(Node::Profile(_))))
            .unwrap();
        let v = out.part.slot(there, seat(2)).unwrap();
        for i in 2..2 + seats as u32 {
            assert_eq!(out.part.slot(there, seat(i)), Some(v), "{key_named} {i}");
        }
        assert!(out.part.var_name(v).is_some());
        assert_eq!(centre(&out.part, there, 4), centre(&doc, p, 4));
        crate::refactor_pose_definitions::round_trips(&doc, &out, "keyed");
    }
}

/// Edits at the read point's coordinate and at its key.
#[test]
fn p25_edits_at_the_seats_of_a_read() {
    let (doc, k) = fixture::index(empty(), "k", 3);
    let read =
        |n| Def::centre(PieceRead::new(at(0, 0), PieceRole::Piece(0)).at(k, Formula::count(n)));
    let (doc, p) = insert(
        doc,
        profile(vec![
            each(k, circle(along_the_row(k), 0.25)),
            circle(read(1), 0.1),
        ]),
    );
    let seat = OperandSlot::Point {
        loop_: 1,
        step: 0,
        arg: PointArg::Center,
    };
    let put = |slot, value: SlotValue| DocEdit::SetParam {
        node: p,
        slot,
        value,
        fresh: Vec::new(),
    };
    let show = |what: &str, edit| match editor_core::apply(&doc, &edit, Tol::witness()) {
        Err(e) => eprintln!("SEAT {what}: refused {e}"),
        Ok(a) => {
            let ev = fixture::run(&a.doc, &EvalOptions::default());
            eprintln!(
                "SEAT {what}: ok {:?}",
                fixture::own_failure(&ev, p).map(ToString::to_string)
            );
        }
    };
    show(
        "x",
        put(
            SlotId::Profile {
                loop_: 1,
                step: 0,
                arg: PointArg::Center.x(),
            },
            len(2.0).into(),
        ),
    );
    show(
        "key 2",
        put(SlotId::Index { seat, k: 0 }, Formula::count(2).into()),
    );
    show(
        "key 5",
        put(SlotId::Index { seat, k: 0 }, Formula::count(5).into()),
    );
    show(
        "key 1",
        put(SlotId::Index { seat, k: 1 }, Formula::count(1).into()),
    );
    show("del k", DocEdit::DeleteVar { var: k.into() });
    // The document's edits as JSON, a written place included.
    let edit = insertion(profile(vec![
        circle(len2([0.0, 0.0]), 1.0),
        circle(
            Def::centre(PieceRead::new(at(0, 0), PieceRole::Piece(0))),
            0.1,
        ),
    ]));
    let text = serde_json::to_string(&edit).unwrap();
    let back: DocEdit<ProfileProgram> = serde_json::from_str(&text).unwrap();
    assert_eq!(serde_json::to_string(&back).unwrap(), text);
    editor_core::apply(&empty(), &back, Tol::witness()).unwrap();
}

/// A first piece that is a fillet's run in, under a seam fillet.
#[test]
fn p18_first_piece_is_a_run_in() {
    let lp = |c: Def| {
        LoopProgram::Chain(vec![
            start(len2([1.0, 0.0])),
            toward(1.0, 0.0),
            ProgramStep::Fillet(len(0.25)),
            ProgramStep::At(len2([5.0, 1.0]).into()),
            toward(0.0, 1.0),
            ProgramStep::Line(len(3.0)),
            ProgramStep::ArcTo(ProgramArcData::Via {
                q: c.into(),
                target: ProgramTarget::Point(len2([0.0, 4.0]).into()),
            }),
            toward(0.0, -1.0),
            ProgramStep::Fillet(len(0.25)),
            ProgramStep::CloseTo,
        ])
    };
    for role in [PieceRole::RunIn, PieceRole::Arc] {
        eprintln!(
            "RUNIN {role}: {}",
            verdict(
                &empty(),
                profile(vec![lp(Def::vertex(PieceRead::new(at(0, 2), role)))])
            )
        );
    }
}

/// A read of a fillet's arc, in its own loop and off an earlier one,
/// stands at each scalar, over a box that moves the fillet.
#[test]
fn p6b_a_fillet_read_over_a_box() {
    use crate::a_revolve_turns_about_a_line_of_its_profile::stands_at_the_other_scalars;
    let (doc, _) = step(
        empty(),
        DocEdit::DeclareVar {
            name: VarName::new("r").unwrap(),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.25)),
        },
    );
    let r = doc.var_named("r").unwrap();
    let fc = |l| Def::centre(PieceRead::new(at(l, 2), PieceRole::Arc));
    let lp = LoopProgram::Chain(vec![
        start(len2([0.0, 0.0])),
        toward(1.0, 0.0),
        ProgramStep::Fillet(Formula::var(r, Dimension::Length)),
        ProgramStep::At(len2([4.0, 1.0]).into()),
        toward(0.0, 1.0),
        ProgramStep::Line(len(2.0)),
        to(fc(0)),
        to(len2([0.0, 3.0])),
        close(),
    ]);
    let plate = LoopProgram::rectangle(-9.0, -9.0, 18.0, 18.0);
    let _ = plate;
    let (doc, p) = insert(doc, profile(vec![lp]));
    eprintln!("FC {:?}", drawn(&doc, p)[0][6]);
    let (doc, body) = insert(
        doc,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    stands_at_the_other_scalars(&doc, body, true);
    let o = EvalOptions {
        param_box: Some(std::sync::Arc::new(ParamBox::from_axes(
            std::collections::BTreeMap::from([(
                r,
                BoxAxis::Varying {
                    lo: -0.01,
                    hi: 0.01,
                },
            )]),
        ))),
        ..EvalOptions::default()
    };
    let ev = fixture::run_over(&doc, &o);
    eprintln!(
        "BOX {:?}",
        ev.usable(body)
            .map(|_| ())
            .map_err(|_| fixture::own_failure(&ev, p).map(ToString::to_string))
    );
}

/// A profile evaluated over the run before it is the one evaluated alone,
/// after the read piece moves and after the read is another.
#[test]
fn p11_incremental_replayed_and_written() {
    use editor_core::test_support::evaluate;
    let edit = insertion(slot_and(&[(Def::centre(leg(at(0, 2))), 0.3)]));
    let once = editor_core::apply(&empty(), &edit, Tol::witness())
        .unwrap()
        .doc;
    let text = serde_json::to_string(&edit).unwrap();
    let again: DocEdit<ProfileProgram> = serde_json::from_str(&text).unwrap();
    assert!(
        once.bit_eq(
            &editor_core::apply(&empty(), &again, Tol::witness())
                .unwrap()
                .doc
        )
    );
    let p = *once.ids().last().unwrap();
    let (doc, body) = insert(
        once,
        Node::Extrude {
            profile: p.into(),
            distance: len(1.0),
            slide: editor_core::straight(),
        },
    );
    let (t, o) = (CancelToken::new(), EvalOptions::default());
    let was = evaluate::<f64>(&doc, None, &t, &o, Tol::witness());
    let ids = program(&doc, p).ids.clone();
    let seat = OperandSlot::Point {
        loop_: 1,
        step: 0,
        arg: PointArg::Center,
    };
    let put = |slot, value| DocEdit::SetParam {
        node: p,
        slot,
        value,
        fresh: Vec::new(),
    };
    for (what, edit) in [
        (
            "arc moved",
            put(
                SlotId::Profile {
                    loop_: 0,
                    step: 1,
                    arg: PointArg::Target.x(),
                },
                len(5.5).into(),
            ),
        ),
        (
            "other read",
            put(
                SlotId::Operand(seat),
                SlotValue::Read(Def::centre(PieceRead::new(ids[0][4], PieceRole::Leg)).into()),
            ),
        ),
    ] {
        let (next, _) = step(doc.clone(), edit);
        let warm = evaluate::<f64>(&next, Some(&was), &t, &o, Tol::witness());
        let cold = evaluate::<f64>(&next, None, &t, &o, Tol::witness());
        let w = |ev: &Evaluation<f64>| match &ev
            .usable(body)
            .unwrap_or_else(|_| panic!("{:?}", fixture::own_failure(ev, p)))
            .payload
        {
            ValuePayload::Body(b) => b
                .body()
                .faces()
                .map(|(f, _)| format!("{:?}", b.body().face_surface(f)))
                .collect::<Vec<_>>(),
            _ => panic!(),
        };
        assert_eq!(w(&warm), w(&cold), "{what}");
        assert_ne!(w(&warm), w(&was), "{what}");
    }
}

/// A read that names its step by the place the same `SetProgram` writes
/// it at, and the same program previewed with no document.
#[test]
fn p13_a_written_place_in_set_program_and_in_the_preview() {
    let (doc, p) = insert(empty(), profile(vec![circle(len2([9.0, 9.0]), 1.0)]));
    let loops = vec![slot(), circle(Def::centre(leg(at(0, 2))), 0.3)];
    let old = kept(&doc, p)[0][0];
    let ids = vec![vec![None; 5], vec![old]];
    let (next, _) = step(doc.clone(), set(p, loops.clone(), ids.clone()));
    close_to(centre(&next, p, 1), [5.25, 1.0]);
    let shown = resolve_written_loops(&loops, Tol::witness()).unwrap();
    assert_eq!(format!("{shown:?}"), format!("{:?}", drawn(&next, p)));
    let astray = vec![slot(), circle(Def::centre(leg(at(0, 9))), 0.3)];
    assert_eq!(
        fault_of(&doc, &set(p, astray.clone(), ids)),
        PointFault::NoSuchStep { loop_: 0, step: 9 }
    );
    assert!(matches!(
        resolve_written_loops(&astray, Tol::witness()),
        Err(WrittenLoopFault::Read(_))
    ));
    // The preview asks no order: a read of a later loop is the replay's to refuse.
    let later = vec![circle(Def::centre(leg(at(1, 2))), 0.3), slot()];
    assert!(matches!(
        resolve_written_loops(&later, Tol::witness()),
        Err(WrittenLoopFault::Read(_))
    ));
    // The seam, previewed as the insert door judges it.
    let seam = vec![seamed(Def::vertex(leg(at(0, 1))))];
    assert!(matches!(
        fault(seam.clone()),
        PointFault::SeamMovesStart { .. }
    ));
    assert!(matches!(
        resolve_written_loops(&seam, Tol::witness()),
        Err(WrittenLoopFault::Read(_))
    ));
}
