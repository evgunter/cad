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

/// The two refusals of a read of the loop's own start, at a key that only
/// evaluation counts.
#[test]
fn p1_own_start_at_a_counted_key() {
    let (doc, k) = fixture::index(empty(), "k", 1);
    let (doc, n) = count(doc, "n", 0);
    let here = || Formula::var(k, Dimension::Count);
    let named = || Formula::var(n, Dimension::Count);
    let plus = || Formula::add(here(), Formula::count(0)).unwrap();
    for (what, key) in [("k", here()), ("n", named()), ("k+0", plus()), ("0", Formula::count(0))] {
        let read = Def::vertex(leg(at(0, 1)).at(k, key.clone()));
        eprintln!("SEAM {what}: {}", verdict(&doc, profile(vec![each(k, seamed(read.clone()))])));
        let tri = LoopProgram::Chain(vec![
            start(len2([0.0, 0.0])),
            to(len2([4.0, 0.0])),
            to(len2([0.0, 3.0])),
            to(read),
        ]);
        eprintln!("CLOSE {what}: {}", verdict(&doc, profile(vec![each(k, tri)])));
        let later = Def::vertex(leg(at(0, 3)).at(k, key));
        eprintln!("ORDER {what}: {}", verdict(&doc, profile(vec![each(k, seamed(later))])));
    }
}

/// A read while an old fillet stands open, of a piece drawn before it.
#[test]
fn p5_a_read_past_an_open_fillet() {
    for (name, read) in [
        ("leg1 start", Def::vertex(leg(at(0, 1)))),
        ("runin", Def::vertex(PieceRead::new(at(0, 3), PieceRole::RunIn))),
        ("arc centre", Def::centre(PieceRead::new(at(0, 3), PieceRole::Arc))),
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
        ("in", Def::vertex(PieceRead::new(at(0, 5), PieceRole::RunIn))),
        ("fa", Def::vertex(PieceRead::new(at(0, 5), PieceRole::Arc))),
        ("fc", Def::centre(PieceRead::new(at(0, 5), PieceRole::Arc))),
    ];
    let mut loops = vec![body()];
    loops.extend(roles.iter().map(|(_, d)| circle(d.clone(), 0.01)));
    let (doc, p) = insert(empty(), profile(loops));
    let own = profile::replay(&drawn(&doc, p)[0], Tol::witness()).unwrap();
    eprintln!("LOOP {:?}", own.loop_.vertices);
    let wide = program(&doc, p)
        .resolve_with::<Interval>(&doc.var_env::<Interval>(), Tol::witness().into(), None, &doc)
        .unwrap()
        .loops;
    for (i, (name, _)) in roles.iter().enumerate() {
        let c = centre(&doc, p, i + 1);
        let Step::Circle { centre: Point2 { x, y }, .. } = &wide[i + 1][0] else { panic!() };
        eprintln!("ROLE {name}: {c:?} in {x:?} {y:?}");
    }
}

/// Complete-loop forms and each copy, as a later loop reads them.
#[test]
fn p7_carriers() {
    let (doc, k) = fixture::index(empty(), "k", 3);
    let piece = |l, i| PieceRead::new(at(l, 0), PieceRole::Piece(i));
    let rect = LoopProgram::Rectangle { centre: len2([1.0, 1.0]).into(), width: len(8.0), height: len(6.0) };
    let split = LoopProgram::CircleSplit { centre: len2([0.5, 0.0]).into(), radius: len(1.0), n: 3, phase: fixture::ang(0.0) };
    let reads = [
        Def::vertex(piece(0, 0)), Def::vertex(piece(0, 2)),
        Def::vertex(piece(1, 1)), Def::centre(piece(1, 2)),
        Def::vertex(piece(2, 0).at(k, Formula::count(2))),
    ];
    let mut loops = vec![rect, split, each(k, circle(along_the_row(k), 0.25))];
    loops.extend(reads.map(|d| circle(d, 0.01)));
    let (doc, p) = insert(doc, profile(loops));
    for i in 5..10 { eprintln!("CARRIER {i}: {:?}", centre(&doc, p, i)); }
}

/// The cost of a loop whose every arc reads the arc before it.
#[test]
fn p3_cost() {
    for n in [50u32, 100, 200, 400] {
        let chain = |reads: bool| {
            let mut steps = vec![start(len2([0.0, 0.0]))];
            for i in 0..n {
                let x = f64::from(i) * 2.0;
                let c: Operand = if reads && i > 0 {
                    // The start of the leg two back is where that arc began.
                    Def::vertex(leg(at(0, 2 * i))).into()
                } else { len2([x, 0.0]).into() };
                steps.push(to(len2([x + 1.0, 0.0])));
                steps.push(ProgramStep::ArcTo(ProgramArcData::Via {
                    q: if reads && i > 0 { c } else { len2([x + 1.5, 0.5]).into() },
                    target: ProgramTarget::Point(len2([x + 2.0, 0.0]).into()),
                }));
            }
            steps.push(to(len2([f64::from(n) * 2.0, 50.0])));
            steps.push(close());
            profile(vec![LoopProgram::Chain(steps)])
        };
        for reads in [false, true] {
            let t = std::time::Instant::now();
            let (doc, p) = insert(empty(), chain(reads));
            let door = t.elapsed();
            let t = std::time::Instant::now();
            let r = program(&doc, p).resolve_with(&doc.var_env::<f64>(), Tol::witness().into(), None, &doc);
            eprintln!("COST n={n} reads={reads} door={door:?} resolve={:?} ok={}", t.elapsed(), r.is_ok());
        }
    }
}

/// A named read of a block's copy that three steps read crosses and comes
/// back as one variable.
#[test]
fn p4_a_named_keyed_read_crosses() {
    for (key_named, seats) in [(false, 3usize), (true, 3)] {
        let (doc, k) = fixture::index(empty(), "k", 3);
        let (doc, n) = count(doc, "n", 1);
        let key = if key_named { Formula::var(n, Dimension::Count) } else { Formula::count(1) };
        let read = Def::centre(PieceRead::new(at(1, 0), PieceRole::Piece(0)).at(k, key));
        let outer = LoopProgram::Rectangle { centre: len2([3.0, 0.0]).into(), width: len(20.0), height: len(6.0) };
        let (doc, p) = insert(doc, profile(vec![outer, each(k, circle(along_the_row(k), 0.25)), circle(read, 0.1)]));
        let seat = |loop_| SlotId::Operand(OperandSlot::Point { loop_, step: 0, arg: PointArg::Center });
        let point = doc.slot(p, seat(2)).unwrap();
        let (doc, _) = step(doc, DocEdit::RenameVar { var: point.into(), name: Some(VarName::new("c").unwrap()) });
        let mut ids = kept(&doc, p);
        let mut loops: Vec<LoopF> = program(&doc, p).loops.iter().map(LoopProgram::authored).collect();
        for i in 1..seats {
            loops.push(circle(Operand::Var(point), 0.1 / (i as f64 + 1.0)));
            ids.push(vec![None]);
        }
        let (doc, _) = step(doc, set(p, loops, ids));
        for i in 2..2 + seats as u32 { assert_eq!(doc.slot(p, seat(i)), Some(point)); }
        let back = load(&save(&doc, Tol::witness()).unwrap(), Tol::witness()).unwrap();
        assert!(back.bit_eq(&doc));
        let (doc, body) = insert(doc, Node::Extrude { profile: p.into(), distance: len(1.0), slide: editor_core::straight() });
        let (doc, placed) = step(doc, DocEdit::place(BodyRead::plain(Operand::output(body, 0)), Operand::Var(VarId::WORLD), editor_core::stand().bundle()));
        let out = crate::refactor_pose_definitions::split(&doc, &[p, body, placed.unwrap()], "keyed");
        let there = out.part.ids().into_iter().find(|&i| matches!(out.part.node(i), Some(Node::Profile(_)))).unwrap();
        let v = out.part.slot(there, seat(2)).unwrap();
        for i in 2..2 + seats as u32 { assert_eq!(out.part.slot(there, seat(i)), Some(v), "{key_named} {i}"); }
        assert!(out.part.var_name(v).is_some());
        assert_eq!(centre(&out.part, there, 4), centre(&doc, p, 4));
        crate::refactor_pose_definitions::round_trips(&doc, &out, "keyed");
    }
}

/// Edits at the read point's coordinate and at its key.
#[test]
fn p25_edits_at_the_seats_of_a_read() {
    let (doc, k) = fixture::index(empty(), "k", 3);
    let read = |n| Def::centre(PieceRead::new(at(0, 0), PieceRole::Piece(0)).at(k, Formula::count(n)));
    let (doc, p) = insert(doc, profile(vec![each(k, circle(along_the_row(k), 0.25)), circle(read(1), 0.1)]));
    let seat = OperandSlot::Point { loop_: 1, step: 0, arg: PointArg::Center };
    let put = |slot, value: SlotValue| DocEdit::SetParam { node: p, slot, value, fresh: Vec::new() };
    let show = |what: &str, edit| match editor_core::apply(&doc, &edit, Tol::witness()) {
        Err(e) => eprintln!("SEAT {what}: refused {e}"),
        Ok(a) => {
            let ev = fixture::run(&a.doc, &EvalOptions::default());
            eprintln!("SEAT {what}: ok {:?}", fixture::own_failure(&ev, p).map(ToString::to_string));
        }
    };
    show("x", put(SlotId::Profile { loop_: 1, step: 0, arg: PointArg::Center.x() }, len(2.0).into()));
    show("key 2", put(SlotId::Index { seat, k: 0 }, Formula::count(2).into()));
    show("key 5", put(SlotId::Index { seat, k: 0 }, Formula::count(5).into()));
    show("key 1", put(SlotId::Index { seat, k: 1 }, Formula::count(1).into()));
    show("del k", DocEdit::DeleteVar { var: k.into() });
    // The document's edits as JSON, a written place included.
    let edit = insertion(profile(vec![circle(len2([0.0, 0.0]), 1.0), circle(Def::centre(PieceRead::new(at(0, 0), PieceRole::Piece(0))), 0.1)]));
    let text = serde_json::to_string(&edit).unwrap();
    let back: DocEdit<ProfileProgram> = serde_json::from_str(&text).unwrap();
    assert_eq!(serde_json::to_string(&back).unwrap(), text);
    editor_core::apply(&empty(), &back, Tol::witness()).unwrap();
}

/// A first piece that is a fillet's run in, under a seam fillet.
#[test]
fn p18_first_piece_is_a_run_in() {
    let lp = |c: Def| LoopProgram::Chain(vec![
        start(len2([1.0, 0.0])),
        toward(1.0, 0.0),
        ProgramStep::Fillet(len(0.25)),
        ProgramStep::At(len2([5.0, 1.0]).into()),
        toward(0.0, 1.0),
        ProgramStep::Line(len(3.0)),
        ProgramStep::ArcTo(ProgramArcData::Via { q: c.into(), target: ProgramTarget::Point(len2([0.0, 4.0]).into()) }),
        toward(0.0, -1.0),
        ProgramStep::Fillet(len(0.25)),
        ProgramStep::CloseTo,
    ]);
    for role in [PieceRole::RunIn, PieceRole::Arc] {
        eprintln!("RUNIN {role}: {}", verdict(&empty(), profile(vec![lp(Def::vertex(PieceRead::new(at(0, 2), role)))])));
    }
}
