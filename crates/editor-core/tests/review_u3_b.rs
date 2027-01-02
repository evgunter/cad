//! Probes of a step's point read off an earlier piece (PR 11664).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
use crate::fixture::{self, insert, len, len2, scl, step};
use editor_core::*;
use geom_core::Tol;
use profile::{ArcSweep, Step};
type Def = Pose2Def<Formula>;
type LoopF = LoopProgram<Formula>;
const LEG: PieceRole = PieceRole::Leg;
fn empty() -> ProfileDoc {
    ProfileDoc::empty_derived("review_u3_b", Tol::witness())
}
fn prog(loops: Vec<LoopF>) -> ProfileProgram<Formula> {
    ProfileProgram {
        loops,
        ids: Vec::new(),
        on: None,
    }
}
fn profile(loops: Vec<LoopF>) -> AuthoredNode {
    Node::Profile(prog(loops))
}
fn circle(c: impl Into<Operand>, r: f64) -> LoopF {
    LoopProgram::Circle {
        centre: c.into(),
        radius: len(r),
    }
}
fn start(at: impl Into<Operand>) -> ProgramStep<Formula> {
    ProgramStep::Start(at.into())
}
fn to(at: impl Into<Operand>) -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Point(at.into()))
}
fn close() -> ProgramStep<Formula> {
    ProgramStep::LineTo(ProgramTarget::Start)
}
fn at(loop_: u32, step: u32) -> StepRef {
    StepRef::Written { loop_, step }
}
fn rd(l: u32, s: u32, r: PieceRole) -> PieceRead<Formula> {
    PieceRead::new(at(l, s), r)
}
fn leg(l: u32, s: u32) -> PieceRead<Formula> {
    rd(l, s, LEG)
}
fn each(k: VarId, body: LoopF) -> LoopF {
    LoopProgram::Each {
        index: Formula::var(k, Dimension::Count),
        body: Box::new(body),
    }
}
fn ins(n: AuthoredNode) -> DocEdit<ProfileProgram> {
    DocEdit::InsertNode {
        node: Box::new(n),
        fresh: Vec::new(),
    }
}
fn program(doc: &ProfileDoc, n: RecipeNodeId) -> &ProfileProgram {
    match doc.node(n) {
        Some(Node::Profile(p) | Node::Path(p)) => p,
        _ => panic!(),
    }
}
fn drawn(doc: &ProfileDoc, n: RecipeNodeId) -> Result<Vec<Vec<Step<f64>>>, String> {
    program(doc, n)
        .resolve_with(&doc.var_env::<f64>(), Tol::witness().into(), None, doc)
        .map(|r| r.loops)
        .map_err(|e| e.to_string())
}
fn verdict(doc: &ProfileDoc, n: RecipeNodeId) -> String {
    let ev = fixture::run(doc, &EvalOptions::default());
    match fixture::own_failure(&ev, n) {
        None => format!("ok usable={}", ev.usable(n).is_ok()),
        Some(e) => format!("REFUSED {:?}", e.kind),
    }
}
fn tried(doc: &ProfileDoc, n: AuthoredNode) -> String {
    match apply(doc, &ins(n), Tol::witness()) {
        Err(e) => format!("DOOR {e}"),
        Ok(a) => {
            let id = a.record.minted.unwrap();
            format!("accepted; eval {}", verdict(&a.doc, id))
        }
    }
}
fn row_x(k: VarId, by: f64) -> Formula {
    let k = Formula::count_to_scalar(Formula::var(k, Dimension::Count)).unwrap();
    Formula::add(Formula::mul(k, len(10.0)).unwrap(), len(by)).unwrap()
}
/// The triangle with a seam fillet, its arc about the first leg's start.
fn seamed(k: VarId, read: Def, seam: bool) -> LoopF {
    let p = |x, y| [row_x(k, x), len(y)];
    let mut s = vec![
        start(p(1.0, 0.0)),
        to(p(5.0, 0.0)),
        ProgramStep::ArcTo(ProgramArcData::Center {
            c: read.into(),
            winding: ArcSweep::Ccw,
            target: ProgramTarget::Point(p(3.4, 3.2).into()),
        }),
    ];
    if seam {
        s.extend([
            to(p(0.0, 4.0)),
            ProgramStep::Toward {
                dx: scl(0.0),
                dy: scl(-1.0),
            },
            ProgramStep::Fillet(len(0.25)),
            ProgramStep::CloseTo,
        ]);
    } else {
        s.push(close());
    }
    LoopProgram::Chain(s)
}
fn count(doc: ProfileDoc, name: &str, value: i64) -> (ProfileDoc, VarId) {
    let (doc, _) = step(
        doc,
        DocEdit::DeclareVar {
            name: VarName::new(name).unwrap(),
            def: VarDecl::Free(FreeVar::Count { value }),
        },
    );
    let v = doc.var_named(name).unwrap();
    (doc, v)
}
#[test]
fn p1_seam_and_close_by_a_counted_key() {
    for n in [1, 2] {
        let (doc, k) = fixture::index(empty(), "k", n);
        let (doc, zero) = count(doc, "zero", 0);
        let kv = || Formula::var(k, Dimension::Count);
        let keys = [
            ("k", kv()),
            ("0", Formula::count(0)),
            (
                "k+zero",
                Formula::add(kv(), Formula::var(zero, Dimension::Count)).unwrap(),
            ),
            ("k+0", Formula::add(kv(), Formula::count(0)).unwrap()),
            ("zero", Formula::var(zero, Dimension::Count)),
        ];
        for (said, key) in keys {
            let d = Def::vertex(leg(0, 1).at(k, key.clone()));
            println!(
                "n={n} seam [{said}]: {}",
                tried(&doc, profile(vec![each(k, seamed(k, d, true))]))
            );
            let p = |x, y| [row_x(k, x), len(y)];
            let d = Def::vertex(leg(0, 1).at(k, key));
            let lp = LoopProgram::Chain(vec![
                start(p(0.0, 0.0)),
                to(p(4.0, 0.0)),
                to(p(0.0, 3.0)),
                to(d),
            ]);
            println!(
                "n={n} close [{said}]: {}",
                tried(&doc, profile(vec![each(k, lp)]))
            );
        }
    }
}
#[test]
fn p2_path_back_to_its_entry() {
    let path = |last: ProgramStep<Formula>| {
        Node::Path(prog(vec![LoopProgram::Chain(vec![
            start(len2([0.0, 0.0])),
            to(len2([4.0, 0.0])),
            to(len2([4.0, 4.0])),
            last,
        ])]))
    };
    for (s, l) in [
        ("written", to(len2([0.0, 0.0]))),
        ("Start", close()),
        ("read", to(Def::entry(at(0, 0)))),
    ] {
        println!("path last={s}: {}", tried(&empty(), path(l)));
    }
}
#[test]
fn p3_index_scope_and_strays() {
    let (doc, k) = fixture::index(empty(), "k", 2);
    let (doc, j) = fixture::index(doc, "j", 2);
    let kv = |v| Formula::var(v, Dimension::Count);
    let a = || each(k, circle([row_x(k, 0.0), len(0.0)], 1.0));
    let r = |key| Def::centre(rd(0, 0, PieceRole::Piece(0)).at(k, key));
    println!(
        "outside key [k]: {}",
        tried(&doc, profile(vec![a(), circle(r(kv(k)), 0.5)]))
    );
    println!(
        "outside key [1]: {}",
        tried(&doc, profile(vec![a(), circle(r(Formula::count(1)), 0.5)]))
    );
    println!(
        "outside key [-1]: {}",
        tried(&doc, profile(vec![a(), circle(r(Formula::count(-1)), 0.5)]))
    );
    println!(
        "block j key [j]: {}",
        tried(&doc, profile(vec![a(), each(j, circle(r(kv(j)), 0.5))]))
    );
    println!(
        "twice key: {}",
        tried(
            &doc,
            profile(vec![
                a(),
                circle(
                    Def::centre(
                        rd(0, 0, PieceRole::Piece(0))
                            .at(k, Formula::count(0))
                            .at(k, Formula::count(0))
                    ),
                    0.5
                )
            ])
        )
    );
    println!(
        "length key: {}",
        tried(&doc, profile(vec![a(), circle(r(len(1.0)), 0.5)]))
    );
}
/// Every role of a fused outline against the validated loop's own vertices.
#[test]
fn p4_roles_against_the_outline() {
    let corner = |k: usize| [[0.0, 0.0], [8.0, 0.0], [8.0, 6.0], [0.0, 6.0]][k];
    let arrive = |s: &mut Vec<ProgramStep<Formula>>| {
        s.push(ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        });
        s.push(ProgramStep::Fillet(len(1.0)));
        s.push(ProgramStep::At(len2([8.0, 3.0]).into()));
        s.push(ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(1.0),
        });
    };
    let mut s = vec![start(len2(corner(0)))];
    arrive(&mut s);
    s.extend([to(len2(corner(2))), to(len2(corner(3))), close()]);
    let base = s.clone();
    let doc = empty();
    println!(
        "base {}",
        tried(&doc, profile(vec![LoopProgram::Chain(base.clone())]))
    );
    let (d0, p0) = insert(doc.clone(), profile(vec![LoopProgram::Chain(base.clone())]));
    println!("steps {:?}", drawn(&d0, p0));
    for st in 0..base.len() as u32 {
        for role in [PieceRole::RunIn, PieceRole::Arc, PieceRole::RunOut, LEG] {
            for (w, def) in [
                ("vertex", Def::vertex(rd(0, st, role))),
                ("centre", Def::centre(rd(0, st, role))),
            ] {
                let n = profile(vec![LoopProgram::Chain(base.clone()), circle(def, 0.1)]);
                match apply(&doc, &ins(n), Tol::witness()) {
                    Err(_) => {}
                    Ok(a) => {
                        let id = a.record.minted.unwrap();
                        println!(
                            "{w} step {st} {role:?}: {:?}",
                            drawn(&a.doc, id).map(|l| l[1].clone())
                        );
                    }
                }
            }
        }
    }
    // Between the fillet verb and its arrival.
    let mut s = vec![
        start(len2([0.0, 0.0])),
        ProgramStep::Toward {
            dx: scl(1.0),
            dy: scl(0.0),
        },
        ProgramStep::Fillet(len(1.0)),
        ProgramStep::At(Def::centre(rd(0, 2, PieceRole::Arc)).into()),
        ProgramStep::Toward {
            dx: scl(0.0),
            dy: scl(1.0),
        },
    ];
    s.extend([to(len2([8.0, 6.0])), to(len2([0.0, 6.0])), close()]);
    println!(
        "between: {}",
        tried(&doc, profile(vec![LoopProgram::Chain(s)]))
    );
    for (n, lp) in [
        (
            "rect",
            LoopProgram::Rectangle {
                centre: len2([0.0, 0.0]).into(),
                width: len(4.0),
                height: len(2.0),
            },
        ),
        ("circle", circle(len2([1.0, 0.0]), 2.0)),
        (
            "split",
            LoopProgram::CircleSplit {
                centre: len2([0.0, 0.0]).into(),
                radius: len(2.0),
                n: 3,
                phase: fixture::ang(0.5),
            },
        ),
    ] {
        for k in 0..5 {
            for (w, def) in [
                ("vertex", Def::vertex(rd(0, 0, PieceRole::Piece(k)))),
                ("centre", Def::centre(rd(0, 0, PieceRole::Piece(k)))),
            ] {
                match apply(
                    &doc,
                    &ins(profile(vec![lp.clone(), circle(def, 0.1)])),
                    Tol::witness(),
                ) {
                    Err(e) => println!("{n} {w} {k} DOOR {e}"),
                    Ok(a) => {
                        let id = a.record.minted.unwrap();
                        println!("{n} {w} {k}: {:?}", drawn(&a.doc, id).map(|l| l[1].clone()));
                    }
                }
            }
        }
    }
}
/// A staircase of `n` corners, each via/centre read off the step before.
#[test]
fn p5_cost_of_many_reads() {
    let chain = |n: u32, read: bool| {
        let mut s = vec![start(len2([0.0, 0.0]))];
        for i in 1..=n {
            let x = f64::from(i);
            let y = if i % 2 == 0 { 0.0 } else { 1.0 };
            if i == 1 {
                s.push(to(len2([x, y])));
                continue;
            }
            // a half turn whose via point is written or read
            let c: Operand = if read {
                Def::vertex(leg(0, i - 1)).into()
            } else {
                let (px, py) = (x - 2.0, if i % 2 == 0 { 0.0 } else { 1.0 });
                len2([px, py]).into()
            };
            let _ = y;
            s.push(ProgramStep::ArcTo(ProgramArcData::Center {
                c,
                winding: ArcSweep::Ccw,
                target: ProgramTarget::Point(len2([x, y]).into()),
            }));
        }
        LoopProgram::Chain(s)
    };
    for n in [50u32, 100, 200, 400] {
        for read in [false, true] {
            // reads: only the first two are exact, so time resolution of reads whose target does not move them
            let mut s = vec![start(len2([0.0, 0.0]))];
            for i in 1..=n {
                let y = f64::from(i);
                if i % 2 == 1 {
                    s.push(to(len2([10.0 + y * 0.01, y])));
                } else {
                    let q: Operand = if read {
                        Def::vertex(leg(0, i - 1)).into()
                    } else {
                        len2([
                            if i == 2 { 0.0 } else { 0.0 },
                            if i == 2 { 0.0 } else { y - 2.0 },
                        ])
                        .into()
                    };
                    // a leg back to where the piece before started would fold, so read as a `Via`
                    s.push(ProgramStep::ArcTo(ProgramArcData::Via {
                        q: len2([5.0, y - 0.3]).into(),
                        target: ProgramTarget::Point(len2([0.0, y]).into()),
                    }));
                    let _ = q;
                }
            }
            let holes: Vec<LoopF> = (1..=n)
                .filter(|i| i % 2 == 0)
                .map(|i| {
                    circle(
                        if read {
                            Operand::from(Def::centre(leg(0, i)))
                        } else {
                            len2([5.0, f64::from(i)]).into()
                        },
                        0.01,
                    )
                })
                .collect();
            let mut loops = vec![LoopProgram::Chain(s)];
            loops.extend(holes);
            let t = std::time::Instant::now();
            let (doc, p) = insert(empty(), profile(loops));
            let door = t.elapsed();
            let t = std::time::Instant::now();
            let r = drawn(&doc, p);
            let res = t.elapsed();
            let t = std::time::Instant::now();
            let _ = count(doc, "unrelated", 1);
            let edit = t.elapsed();
            println!(
                "across loops n={n} read={read} insert={door:?} resolve={res:?} unrelated edit={edit:?} ok={}",
                r.is_ok()
            );
        }
    }
    let _ = chain;
    for n in [50u32, 100, 200, 400, 800] {
        for read in [false, true] {
            // a comb: every third leg goes back to a fresh corner, its own-loop read the end of an earlier leg
            let mut s = vec![start(len2([0.0, 0.0]))];
            for i in 1..=n {
                let x = f64::from(i);
                let centre = [x - 0.5, 0.0];
                let q: Operand = if read && i > 1 {
                    Def::centre(leg(0, 1)).into()
                } else {
                    len2(if i > 1 { [0.5, 0.0] } else { centre }).into()
                };
                if i == 1 {
                    s.push(ProgramStep::ArcTo(ProgramArcData::Center {
                        c: q,
                        winding: ArcSweep::Cw,
                        target: ProgramTarget::Point(len2([1.0, 0.0]).into()),
                    }));
                } else {
                    // alternate two concentric arcs
                    let t = if i % 2 == 0 { [0.0, 0.0] } else { [1.0, 0.0] };
                    s.push(ProgramStep::ArcTo(ProgramArcData::Center {
                        c: q,
                        winding: ArcSweep::Cw,
                        target: ProgramTarget::Point(len2(t).into()),
                    }));
                }
            }
            let path = Node::Path(prog(vec![LoopProgram::Chain(s)]));
            let t = std::time::Instant::now();
            let (doc, p) = insert(empty(), path);
            let door = t.elapsed();
            let t = std::time::Instant::now();
            let r = drawn(&doc, p);
            let res = t.elapsed();
            let t = std::time::Instant::now();
            let _ = count(doc, "unrelated", 1);
            let edit = t.elapsed();
            println!(
                "own loop n={n} read={read} insert={door:?} resolve={res:?} unrelated edit={edit:?} {:?}",
                r.map(|l| l[0].len())
            );
        }
    }
}
/// Undo, a second SetProgram, and reads by place in `SetProgram`.
#[test]
fn p6_set_program_by_place_and_reorder() {
    let (doc, p) = insert(
        empty(),
        profile(vec![
            circle(len2([1.0, 2.0]), 3.0),
            circle(len2([7.0, 8.0]), 1.0),
            circle(Def::centre(rd(0, 0, PieceRole::Piece(0))), 0.5),
        ]),
    );
    let pr = program(&doc, p).clone();
    let ids: Vec<Vec<Option<StepId>>> = pr
        .ids
        .iter()
        .map(|l| l.iter().copied().map(Some).collect())
        .collect();
    let lp: Vec<LoopF> = pr.loops.iter().map(LoopProgram::authored).collect();
    let set = |order: &[usize]| DocEdit::SetProgram {
        node: p,
        loops: order.iter().map(|&i| lp[i].clone()).collect(),
        ids: order.iter().map(|&i| ids[i].clone()).collect(),
        fresh: Vec::new(),
    };
    let (swapped, _) = step(doc.clone(), set(&[1, 0, 2]));
    println!(
        "reorder keeps: {:?}",
        drawn(&swapped, p).map(|l| l[2].clone())
    );
    println!(
        "reader first: {}",
        apply(&doc, &set(&[2, 0, 1]), Tol::witness()).err().unwrap()
    );
    // by place, at a program whose loops move at the same edit
    let e = DocEdit::SetProgram {
        node: p,
        loops: vec![
            lp[1].clone(),
            lp[0].clone(),
            circle(Def::centre(rd(0, 0, PieceRole::Piece(0))), 0.25),
        ],
        ids: vec![ids[1].clone(), ids[0].clone(), vec![None]],
        fresh: vec![],
    };
    let (d, _) = step(doc.clone(), e.clone());
    println!(
        "by place after the move: {:?}",
        drawn(&d, p).map(|l| l[2].clone())
    );
    println!("json round trip: {}", serde_json::to_string(&e).is_ok());
    println!(
        "preview: {:?}",
        resolve_written_loops(
            &[
                circle(len2([1.0, 2.0]), 3.0),
                circle(Def::centre(rd(0, 0, PieceRole::Piece(0))), 0.5)
            ],
            Tol::witness()
        )
        .map(|l| l[1].clone())
        .map_err(|_| ())
    );
    // a place in SetParam
    let w = DocEdit::SetParam {
        node: p,
        slot: SlotId::Operand(OperandSlot::Point {
            loop_: 2,
            step: 0,
            arg: PointArg::Center,
        }),
        value: SlotValue::Read(Def::centre(rd(1, 0, PieceRole::Piece(0))).into()),
        fresh: vec![],
    };
    let (d, _) = step(doc, w);
    println!(
        "SetParam by place: {:?}",
        drawn(&d, p).map(|l| l[2].clone())
    );
}
/// A named read that two steps of one program share, through a drop and back.
#[test]
fn p7_named_read_dropped_and_undone() {
    let c0 = || Def::centre(rd(0, 0, PieceRole::Piece(0)));
    let (doc, p) = insert(
        empty(),
        profile(vec![circle(len2([1.0, 2.0]), 3.0), circle(c0(), 0.5)]),
    );
    let seat = |l| {
        SlotId::Operand(OperandSlot::Point {
            loop_: l,
            step: 0,
            arg: PointArg::Center,
        })
    };
    let v = doc.slot(p, seat(1)).unwrap();
    let (doc, _) = step(
        doc,
        DocEdit::RenameVar {
            var: v.into(),
            name: Some(VarName::new("c").unwrap()),
        },
    );
    let pr = program(&doc, p).clone();
    let ids: Vec<Vec<Option<StepId>>> = pr
        .ids
        .iter()
        .map(|l| l.iter().copied().map(Some).collect())
        .collect();
    let lp: Vec<LoopF> = pr.loops.iter().map(LoopProgram::authored).collect();
    // the named point's own reader moved into the loop it reads
    println!(
        "loop 0 reads c: {}",
        apply(
            &doc,
            &DocEdit::SetParam {
                node: p,
                slot: seat(0),
                value: SlotValue::Read(Operand::Var(v)),
                fresh: vec![]
            },
            Tol::witness()
        )
        .err()
        .unwrap()
    );
    // another profile reads c
    println!(
        "another profile reads c: {}",
        tried(&doc, profile(vec![circle(Operand::Var(v), 1.0)]))
    );
    let drop = DocEdit::SetProgram {
        node: p,
        loops: vec![lp[1].clone(), circle(Operand::Var(v), 0.25)],
        ids: vec![ids[1].clone(), vec![None]],
        fresh: vec![],
    };
    let a = apply(&doc, &drop, Tol::witness()).unwrap();
    println!(
        "dropped: {} stranded; {}",
        a.maintenance.len(),
        verdict(&a.doc, p)
    );
    let (r, _) = step(
        a.doc.clone(),
        DocEdit::DefineVar {
            var: v.into(),
            def: VarDecl::Point2(len2([0.0, 0.0])),
            fresh: vec![],
        },
    );
    println!("mended by DefineVar: {}", verdict(&r, p));
}
/// A counted key at the copy being drawn: where the read stands, and where
/// a later loop finds the same piece's start.
#[test]
fn p8_seam_read_against_the_closed_loop() {
    let (doc, k) = fixture::index(empty(), "k", 1);
    let (doc, zero) = count(doc, "zero", 0);
    let key = || Formula::var(zero, Dimension::Count);
    let d = || Def::vertex(leg(0, 1).at(k, key()));
    let (doc, p) = insert(
        doc,
        profile(vec![each(k, seamed(k, d(), true)), circle(d(), 0.1)]),
    );
    let l = drawn(&doc, p).unwrap();
    println!(
        "in the loop {:?}\nafter it {:?}\n{}",
        l[0][2],
        l[1][0],
        verdict(&doc, p)
    );
}
/// Quarter arcs about one centre at growing radii, joined by radial legs:
/// each arc after the first takes its centre written, or read off the first.
#[test]
fn p9_cost_in_one_loop() {
    for n in [25u32, 50, 100, 200, 400] {
        for read in [false, true] {
            let mut s = vec![start(len2([1.0, 0.0]))];
            for i in 1..=n {
                let r = f64::from(i);
                let c: Operand = if read && i > 1 {
                    Def::centre(leg(0, 1)).into()
                } else {
                    len2([0.0, 0.0]).into()
                };
                let (winding, end, out) = if i % 2 == 1 {
                    (ArcSweep::Ccw, [0.0, r], [0.0, r + 1.0])
                } else {
                    (ArcSweep::Cw, [r, 0.0], [r + 1.0, 0.0])
                };
                s.push(ProgramStep::ArcTo(ProgramArcData::Center {
                    c,
                    winding,
                    target: ProgramTarget::Point(len2(end).into()),
                }));
                s.push(to(len2(out)));
            }
            let (doc, p) = insert(empty(), Node::Path(prog(vec![LoopProgram::Chain(s)])));
            let t = std::time::Instant::now();
            let r = drawn(&doc, p);
            let res = t.elapsed();
            let t = std::time::Instant::now();
            let v = verdict(&doc, p);
            let ev = t.elapsed();
            println!(
                "n={n} read={read} resolve={res:?} evaluate={ev:?} {:?} {}",
                r.map(|l| l[0].len()),
                &v[..v.len().min(60)]
            );
        }
    }
}
/// The recourse of a read point read in another profile on the same frame.
#[test]
fn p10_named_read_on_one_frame() {
    let (doc, on) = crate::a_point_argument_is_one_read::frame(empty());
    let framed = |loops| {
        Node::Profile(ProfileProgram {
            loops,
            ids: Vec::new(),
            on: Some(DrawnOn {
                frame: Operand::Var(on),
                faces: vec![],
            }),
        })
    };
    let (doc, p) = insert(
        doc,
        framed(vec![
            circle(len2([1.0, 2.0]), 3.0),
            circle(Def::centre(rd(0, 0, PieceRole::Piece(0))), 0.5),
        ]),
    );
    let v = doc
        .slot(
            p,
            SlotId::Operand(OperandSlot::Point {
                loop_: 1,
                step: 0,
                arg: PointArg::Center,
            }),
        )
        .unwrap();
    let (doc, _) = step(
        doc,
        DocEdit::RenameVar {
            var: v.into(),
            name: Some(VarName::new("c").unwrap()),
        },
    );
    println!(
        "one frame: {}",
        tried(&doc, framed(vec![circle(Operand::Var(v), 1.0)]))
    );
}
