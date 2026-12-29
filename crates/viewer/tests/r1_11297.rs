//! Reviewer probes of PR 11297: a second pair makes the mate finer.
#![allow(clippy::expect_used, clippy::panic, clippy::print_stderr, dead_code)]

use crate::flag_and_pivot::{Scene, flipped, posed};
use pncad::document::pose::{PoseDef, PoseRole, RoleRead};
use pncad::document::{
    Coord, Dimension, DocEdit, Formula, FreeVar, Mate, MateSense, Operand, ProfileProgram, Sensed,
    VarKind, VarName,
};
use pncad::geom_core::linalg::{Affine3, Point3, Vec3};
use viewer::placement::{MatePick, PlacementEditor};
use viewer::session::SessionOp;
use viewer::test_support::{MATING_AT, MATING_HEIGHT, ang, block_section, len};

const L: usize = 0;
const R: usize = 1;
const HALF: [f64; 2] = [0.025, 0.02];
type Dir = [f64; 3];
const X: Dir = [1.0, 0.0, 0.0];
const BX: Dir = [-1.0, 0.0, 0.0];
const FRONT: Dir = [0.0, -1.0, 0.0];
const REAR: Dir = [0.0, 1.0, 0.0];
const UP: Dir = [0.0, 0.0, 1.0];
const DOWN: Dir = [0.0, 0.0, -1.0];

fn faces(s: &Scene, on: Dir, to: Dir) -> Vec<MatePick> {
    vec![s.face(R, on), s.face(L, to)]
}
fn upright(s: &Scene) -> Vec<MatePick> {
    [R, L]
        .map(|b| {
            let h = HALF[b];
            s.edge(b, s.edge_named(b, [-h, -h, 0.0], UP))
        })
        .to_vec()
}
/// How far apart two places of the copy are, over its corners.
fn apart(a: Affine3<f64>, b: Affine3<f64>) -> f64 {
    let mut far = 0.0_f64;
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            for z in [0.0, MATING_HEIGHT[R]] {
                let p = Point3::new(MATING_AT[R] + x * HALF[R], y * HALF[R], z);
                far = far.max((a.transform_point(p) - b.transform_point(p)).norm());
            }
        }
    }
    far
}
fn say(s: &mut Scene, tool: &mut PlacementEditor, what: &str) -> bool {
    let was = s.stands();
    let ok = s.offered(tool);
    if ok {
        eprintln!(
            "{what}: LANDS, moved {:.6}; rows {}",
            apart(was, s.stands()),
            rows(tool)
        );
    } else {
        let way = s.session.way_out(tool);
        eprintln!(
            "{what}: HELD\n   why {:?}\n   said {}\n   opposite {}\n   offer {:?}\n   door {}",
            way.why.as_ref().map(|w| &w.why),
            way.why.as_ref().map_or(String::new(), ToString::to_string),
            way.opposite
                .as_ref()
                .map_or(String::new(), ToString::to_string),
            way.one.as_ref().map(|o| o.label()),
            tool.pending().map_or("nothing pending".into(), |p| p
                .said(
                    pncad::document::Speaker::of(s.session.committed_doc()),
                    None
                )
                .to_string()),
        );
    }
    ok
}
fn rows(tool: &PlacementEditor) -> String {
    (0..tool.rows().len())
        .map(|r| {
            let row = &tool.rows()[r];
            format!(
                "[{} {} {}]",
                tool.numbered(r),
                row.kind(),
                if tool.chooses_sense(r) {
                    if row.flip() { "turned" } else { "plain" }
                } else {
                    "-"
                }
            )
        })
        .collect()
}
fn proposal_goes(s: &Scene, tool: &PlacementEditor) -> Vec<String> {
    let (doc, ev) = s.session.landed_pair().expect("landed");
    match tool.proposal(doc, ev, s.session.tol()) {
        Ok(p) => p
            .lets_go(doc)
            .into_iter()
            .map(|(n, by)| format!("{n} = {}", viewer::placement::value_text(doc, by)))
            .collect(),
        Err(e) => vec![format!("ERR {e}")],
    }
}
fn values(s: &Scene, tool: &PlacementEditor) -> Vec<(Coord<Operand>, String)> {
    let (doc, ev) = s.session.landed_pair().expect("landed");
    tool.proposal(doc, ev, s.session.tol())
        .expect("bundle")
        .values
        .iter()
        .map(|v| (v.coord.clone(), viewer::placement::value_text(doc, &v.by)))
        .collect()
}
fn declare(s: &mut Scene, name: &str, dim: Dimension, v: f64) {
    let out = s.session.perform(SessionOp::DeclareVar {
        name: VarName::new(name).expect("name"),
        value: FreeVar::continuous(dim, v),
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    s.session.pump();
}
fn rename_to_side(s: &mut Scene, name: &str) {
    let mate = s
        .bundle()
        .iter()
        .find_map(|c| c.mate().cloned())
        .expect("mate");
    let Operand::Var(side) = mate.to.read else {
        panic!("var")
    };
    let (doc, _) = viewer::test_support::edited(
        s.session.committed_doc(),
        DocEdit::RenameVar {
            var: side.into(),
            name: Some(VarName::new(name).expect("n")),
        },
        s.session.tol(),
    );
    s.session = viewer::session::DocSession::inline(doc, s.session.tol());
    s.session.pump();
}

/// What each refusal says of tops picked over a rest, and a small lean.
#[test]
fn p1_words_of_refusals() {
    let mut s = Scene::blocks();
    let mut t = s.editor();
    s.give(&mut t, faces(&s, DOWN, UP));
    say(&mut s, &mut t, "rest");
    s.give(&mut t, faces(&s, UP, UP));
    say(
        &mut s,
        &mut t,
        "tops picked after a rest (they are 30mm apart)",
    );
    for lean in [3e-3, 2e-6, 9e-7, 5e-7, 1e-7, 3e-8_f64] {
        let mut s = Scene::of([&|at| block_section(at, 2.0 * HALF[L]), &move |[x, y]| {
            let h = HALF[R];
            let out = 2.0 * h * lean.tan();
            pncad::document::Node::Profile(ProfileProgram {
                loops: vec![
                    pncad::document::LoopProgram::polygon([
                        (x - h, y - h),
                        (x + h, y - h),
                        (x + h + out, y + h),
                        (x - h, y + h),
                    ])
                    .expect("finite").into(),
                ],
                ids: Vec::new(),
                on: None,
            })
        }]);
        let mut t = s.editor();
        s.give(&mut t, faces(&s, FRONT, FRONT));
        say(&mut s, &mut t, "front");
        let name = [lean.cos(), -lean.sin(), 0.0];
        s.give(&mut t, vec![s.face(R, name), s.face(L, X)]);
        say(&mut s, &mut t, &format!("lean {lean:e} rad"));
    }
}

/// A rest on a named plane, then an edge of the resting face.
#[test]
fn p2_named_plane_and_an_edge_of_it() {
    let edges = |s: &Scene| vec![s.front_edge(R, 0.0), s.front_edge(L, MATING_HEIGHT[L])];
    let mut s = Scene::blocks();
    let mut t = s.editor();
    s.give(&mut t, faces(&s, DOWN, UP));
    say(&mut s, &mut t, "rest");
    rename_to_side(&mut s, "deck");
    let mut t = s.editor();
    s.give(&mut t, edges(&s));
    say(&mut s, &mut t, "edge of the resting face, `to` named deck");
    let mut t = s.editor();
    s.give(&mut t, upright(&s));
    say(&mut s, &mut t, "upright edge, `to` named deck");
}

/// Turned round twice, removed, picked again, with numbers on what is left.
#[test]
fn p3_there_and_back() {
    let third: [(&str, fn(&Scene) -> Vec<MatePick>); 3] = [
        ("level", |s| faces(s, X, X)),
        ("upright", upright),
        ("edge", |s| {
            vec![s.front_edge(R, 0.0), s.front_edge(L, MATING_HEIGHT[L])]
        }),
    ];
    for (name, second) in third {
        for rest_first in [true, false] {
            for spun in [false, true] {
                let mut s = Scene::blocks();
                let mut t = s.editor();
                let mut pairs = vec![faces(&s, DOWN, UP), second(&s)];
                if !rest_first {
                    pairs.reverse();
                }
                s.give(&mut t, pairs[0].clone());
                assert!(s.offered(&mut t));
                if spun {
                    for (coord, _) in values(&s, &t) {
                        let by = match coord.dimension() {
                            Dimension::Angle => ang(0.3),
                            _ => len(0.006),
                        };
                        t.type_value(coord, by);
                    }
                    s.offered(&mut t);
                }
                let what = format!("{name} rest_first={rest_first} spun={spun}");
                let before = s.stands();
                s.give(&mut t, pairs[1].clone());
                let heading = format!("{what}: joined, lets go {:?}", proposal_goes(&s, &t));
                if !say(&mut s, &mut t, &heading) {
                    continue;
                }
                let _ = before;
                for (coord, _) in values(&s, &t) {
                    let by = match coord.dimension() {
                        Dimension::Angle => ang(0.7),
                        _ => len(0.009),
                    };
                    t.type_value(coord, by);
                }
                assert!(s.offered(&mut t));
                let stood = s.stands();
                for row in 0..t.rows().len() {
                    if !t.chooses_sense(row) {
                        continue;
                    }
                    let mut u = t.clone();
                    let was = u.rows()[row].flip();
                    u.set_sense(row, !was);
                    let gone = proposal_goes(&s, &u);
                    if !s.offered(&mut u) {
                        eprintln!("{what} row {row}: turn HELD {:?}", u.pending().map(|_| ()));
                        continue;
                    }
                    let mid = apart(stood, s.stands());
                    u.set_sense(row, was);
                    if s.offered(&mut u) {
                        let off = apart(stood, s.stands());
                        eprintln!(
                            "{what} row {row}: turned moved {mid:.4}, turned back off by {off:.2e} {} values {:?} gone {gone:?}",
                            if off > 1e-9 { "<<<<" } else { "" },
                            values(&s, &u)
                                .iter()
                                .map(|v| v.1.clone())
                                .collect::<Vec<_>>()
                        );
                    }
                    for _ in 0..2 {
                        s.session.perform(SessionOp::Undo);
                        s.session.pump();
                    }
                    t = s.editor();
                }
                for row in 0..t.rows().len() {
                    if t.rows().len() < 2 {
                        break;
                    }
                    let mut u = s.editor();
                    u.strike(row, true);
                    let gone = proposal_goes(&s, &u);
                    assert!(s.offered(&mut u));
                    let off = apart(stood, s.stands());
                    let again = if (row == 0) == rest_first {
                        faces(&s, DOWN, UP)
                    } else {
                        second(&s)
                    };
                    s.give(&mut u, again);
                    let back = s.offered(&mut u);
                    let off2 = apart(stood, s.stands());
                    eprintln!(
                        "{what} remove row {row}: off {off:.2e} {}gone {gone:?}; again lands={back} off {off2:.2e} {}",
                        if off > 1e-9 { "<<<< " } else { "" },
                        if off2 > 1e-9 { "<<<<" } else { "" }
                    );
                    for _ in 0..(1 + usize::from(back)) {
                        s.session.perform(SessionOp::Undo);
                        s.session.pump();
                    }
                }
            }
        }
    }
}

/// A pair's kind changed to an axis, so a joined flag is picked by an edge.
#[test]
fn p4_a_flags_line_by_an_edge_after_it_landed() {
    let mut s = Scene::blocks();
    let mut t = s.editor();
    s.give(&mut t, faces(&s, DOWN, UP));
    s.offered(&mut t);
    s.give(&mut t, faces(&s, FRONT, FRONT));
    say(&mut s, &mut t, "flag of two pairs");
    t.choose_kind(1, VarKind::Axis, s.session.landed_pair());
    say(&mut s, &mut t, "pair 2 made an axis, before a pick");
    t.focus(1);
    s.give(
        &mut t,
        vec![s.front_edge(R, 0.0), s.front_edge(L, MATING_HEIGHT[L])],
    );
    say(&mut s, &mut t, "pair 2's edge picked");
}

/// Undo, cancel and another copy between two picks.
#[test]
fn p5_half_a_pair() {
    let mut s = Scene::blocks();
    let mut t = s.editor();
    s.give(&mut t, faces(&s, DOWN, UP));
    s.offered(&mut t);
    let half = faces(&s, X, X);
    s.give(&mut t, half[..1].to_vec());
    eprintln!(
        "half: offered {} rows {} prompt {}",
        s.offered(&mut t),
        rows(&t),
        t.prompt(s.session.committed_doc())
    );
    s.session.perform(SessionOp::Undo);
    s.session.pump();
    let said = t.landed(s.session.committed_doc());
    eprintln!("undone: {said:?} rows {}", rows(&t));
    eprintln!("offers again: {}", s.offered(&mut t));
    eprintln!("rows {}", rows(&t));
}

/// A variable or an expression that stops acting, by every gesture.
#[test]
fn p6_what_goes_by_variable() {
    let mut s = Scene::blocks();
    declare(&mut s, "px", Dimension::Length, 0.0);
    declare(&mut s, "a", Dimension::Angle, 0.4);
    let mut t = s.editor();
    s.give(&mut t, faces(&s, DOWN, UP));
    s.offered(&mut t);
    let coords = values(&s, &t);
    for ((coord, _), text) in coords.iter().zip(["px", "0 mm * 3 + px", "a"]) {
        match viewer::placement::typed_value(s.session.committed_doc(), coord.clone(), text) {
            Ok(by) => t.type_value(coord.clone(), by),
            Err(e) => eprintln!("typed {text}: {e}"),
        }
    }
    say(&mut s, &mut t, "typed px (0), an expression and a");
    eprintln!(
        "values {:?}",
        values(&s, &t)
            .iter()
            .map(|v| v.1.clone())
            .collect::<Vec<_>>()
    );
    let was = s.stands();
    s.give(&mut t, faces(&s, X, X));
    eprintln!("a level pair lets go {:?}", proposal_goes(&s, &t));
    say(&mut s, &mut t, "level");
    eprintln!(
        "moved {:.5}; values {:?}",
        apart(was, s.stands()),
        values(&s, &t)
            .iter()
            .map(|v| v.1.clone())
            .collect::<Vec<_>>()
    );
    s.session.perform(SessionOp::Undo);
    s.session.pump();
    let mut t = s.editor();
    let was = s.stands();
    s.give(&mut t, upright(&s));
    eprintln!("an upright pair lets go {:?}", proposal_goes(&s, &t));
    say(&mut s, &mut t, "upright");
    eprintln!(
        "moved {:.5}; values {:?}",
        apart(was, s.stands()),
        values(&s, &t)
            .iter()
            .map(|v| v.1.clone())
            .collect::<Vec<_>>()
    );
    // The spin is a variable: turn the held pair twice.
    let stood = s.stands();
    for _ in 0..2 {
        let row = (0..t.rows().len())
            .find(|&r| t.chooses_sense(r))
            .expect("sense");
        let f = t.rows()[row].flip();
        t.set_sense(row, !f);
        eprintln!("goes {:?}", proposal_goes(&s, &t));
        s.offered(&mut t);
        eprintln!(
            "turned: off {:.5} values {:?}",
            apart(stood, s.stands()),
            values(&s, &t)
                .iter()
                .map(|v| v.1.clone())
                .collect::<Vec<_>>()
        );
    }
    // An offset by a variable on a pair, and the pair re-picked or removed.
    let mut t = s.editor();
    let by = viewer::placement::typed_offset(s.session.committed_doc(), "px + 2 mm");
    if let Ok(by) = by {
        let row = (0..t.rows().len())
            .find(|&r| t.rows()[r].kind() == VarKind::Plane)
            .expect("plane");
        t.set_offset(row, by);
        say(&mut s, &mut t, "offset px + 2 mm");
        t.strike(row, true);
        eprintln!("offset pair removed lets go {:?}", proposal_goes(&s, &t));
    }
}

/// Which way a pair opens where the copy stands turned, and whether the two
/// bodies then overlap: a wall and a block turned about its foot.
#[test]
fn p7_a_block_and_a_wall() {
    // An L: a base 50 long and a wall at its -x end, 10 thick, 40 high (in the
    // profile's plane), so its inner faces look +X and +Y.
    let ell = |[x, y]: [f64; 2]| {
        let h = HALF[L];
        pncad::document::Node::Profile(ProfileProgram {
            loops: vec![
                pncad::document::LoopProgram::polygon([
                    (x - h, y - h),
                    (x + h, y - h),
                    (x + h, y - h + 0.01),
                    (x - h + 0.01, y - h + 0.01),
                    (x - h + 0.01, y + h),
                    (x - h, y + h),
                ])
                .expect("finite").into(),
            ],
            ids: Vec::new(),
            on: None,
        })
    };
    for deg in [0.0_f64, 90.0, 180.0, 60.0, 120.0] {
        for (back, on) in [("-x", BX), ("+x", X)] {
            let mut s = Scene::of([&ell, &|at| block_section(at, 2.0 * HALF[R])]);
            let inner = |s: &Scene, dir: Dir, at: f64| {
                let (_, ev) = s.session.landed_pair().expect("l");
                let node = s.bodies[L];
                pncad::select::all_faces(ev, node)
                    .into_iter()
                    .find(|name| {
                        let read = pncad::select::entity_pose(ev, node, name, VarKind::Plane, s.session.tol());
                        matches!(read, Ok(Ok(Some(pncad::document::pose::PoseValue::Plane { offset, normal })))
                            if (normal.get() - Vec3::from_array(dir)).norm() < 1e-9
                                && (offset - at).abs() < 1e-9)
                    })
                    .map(|name| viewer::session::FaceSelection { name, node: s.copies[L], body: 0 }.into())
                    .expect("inner face")
            };
            let base: MatePick = inner(&s, REAR, -HALF[L] + 0.01);
            let wall: MatePick = inner(&s, X, MATING_AT[L] - HALF[L] + 0.01);
            let mut t = s.editor();
            s.give(&mut t, vec![s.face(R, FRONT), base]);
            assert!(s.offered(&mut t));
            for (coord, _) in values(&s, &t) {
                if coord.dimension() == Dimension::Angle {
                    t.type_value(coord, ang(deg.to_radians()));
                }
            }
            s.offered(&mut t);
            let pick = s.face(R, on);
            s.give(&mut t, vec![pick, wall]);
            let ok = s.offered(&mut t);
            // Where the block's middle stands from the wall's inner face.
            let mid = s.at([0.0, 0.0, MATING_HEIGHT[R] / 2.0]);
            let off = mid[0] - (MATING_AT[L] - HALF[L] + 0.01);
            eprintln!(
                "spun {deg}, back {back}: lands {ok} rows {} middle stands {off:.4} off the wall {}",
                rows(&t),
                if off < 0.0 { "<<<< IN THE WALL" } else { "" }
            );
        }
    }
}

struct Built {
    mate: Mate<Formula>,
    what: String,
}

impl Scene {
    fn cell(&self, body: usize, name: pncad::prelude::StableName) -> Operand {
        let node = [self.copies[L], self.bodies[R]][body];
        Operand::select(
            pncad::document::BodyRead::plain(Operand::output(node, 0)),
            vec![name],
        )
    }
    fn pl(&self, body: usize, dir: Dir) -> RoleRead<Operand> {
        posed(PoseDef::Plane {
            face: self.cell(body, self.face_named(body, dir)),
        })
    }
    fn up(&self, body: usize) -> RoleRead<Operand> {
        let h = HALF[body];
        posed(PoseDef::Axis {
            of: self.cell(body, self.edge_named(body, [-h, -h, 0.0], UP)),
        })
    }
}

fn slid(side: RoleRead<Operand>, along: RoleRead<Operand>, by: f64) -> RoleRead<Operand> {
    posed(PoseDef::Slide {
        pose: side,
        along,
        by: len(by),
    })
}

/// Cuts written by hand, at random: opened, written unchanged, and each
/// pair touched and put back.
#[test]
fn p8_cuts_by_hand() {
    let mut rng = test_utils::fuzz::start("r1-cuts-by-hand");
    let (mut one_row, mut several, mut refused) = (0, 0, 0);
    let mut bad = Vec::new();
    let rounds = std::env::var("R1_ROUNDS")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(160);
    for round in 0..rounds {
        let mut s = Scene::blocks();
        let shape = rng.below(5);
        let mut said = format!("round {round} shape {shape}");
        let mut coin = |of: usize| rng.below(of) == 0;
        let mut side = |s: &Scene, body: usize, dirs: [Dir; 3], said: &mut String| {
            let mut plane = |d: usize| {
                let bare = s.pl(body, dirs[d]);
                let mut p = bare.clone();
                if coin(3) {
                    p = slid(
                        p.clone(),
                        RoleRead::through(bare.read.clone(), PoseRole::Normal),
                        0.002,
                    );
                    said.push_str(&format!(" slid{body}{d}"));
                }
                if coin(3) {
                    p = flipped(p);
                    said.push_str(&format!(" flip{body}{d}"));
                }
                p
            };
            let axis = s.up(body);
            let cut = |a, b| posed(PoseDef::Cut { pose: a, by: b });
            let mut whole = match shape {
                0 => cut(plane(0), plane(1)),
                1 => cut(plane(0), axis),
                2 => cut(axis, plane(0)),
                3 | 4 => cut(cut(plane(0), plane(1)), plane(2)),
                _ => unreachable!(),
            };
            if coin(4) {
                whole = flipped(whole);
                said.push_str(&format!(" FLIP{body}"));
            }
            whole
        };
        let on = side(&s, R, [DOWN, X, FRONT], &mut said);
        let to = side(&s, L, [UP, X, FRONT], &mut said);
        let pivot = matches!(shape, 1 | 2);
        let opposed = pivot && rng.below(2) == 0;
        said.push_str(&format!(" opposed={opposed}"));
        let mate = Mate {
            on,
            to,
            sensed: pivot.then(|| {
                Sensed::new(if opposed {
                    MateSense::Opposed
                } else {
                    MateSense::Same
                })
            }),
        };
        let doc = s.session.committed_doc();
        let tool = s.editor();
        let op = SessionOp::SetBundle {
            placement: s.copies[R],
            base: tool.door().expect("open").base.clone(),
            target: tool.target().expect("open").clone(),
            constraints: pncad::document::Placed::of(doc, vec![mate], Vec::new())
                .bundle()
                .to_vec(),
        };
        let out = s.session.perform(op);
        if out.refusal.is_some() {
            refused += 1;
            continue;
        }
        s.session.pump();
        let Some((doc, ev)) = s.session.landed_pair() else {
            refused += 1;
            continue;
        };
        let Some(_) = pncad::document::SolvedPoses::of(doc, ev).relative(s.copies[R]) else {
            refused += 1;
            continue;
        };
        let before = s.bundle();
        let tool = s.editor();
        let p = match tool.proposal(doc, ev, s.session.tol()) {
            Ok(p) => p,
            Err(e) => {
                bad.push(format!("{said}: no proposal {e}"));
                continue;
            }
        };
        if p.bundle != before {
            bad.push(format!("{said}: opened, writes another bundle"));
        }
        if !p.apart.is_empty() {
            bad.push(format!("{said}: says apart {:?}", p.apart));
        }
        let n = tool.rows().len();
        if n > 1 {
            several += 1
        } else {
            one_row += 1;
        }
        let stood = s.stands();
        for row in 0..n {
            if n == 1 {
                break;
            }
            let mut t = s.editor();
            if t.rows()[row].offset_role().is_none() {
                continue;
            }
            let was = t.rows()[row].offset().cloned();
            t.set_offset(row, Some(len(0.0071)));
            if !s.offered(&mut t) {
                bad.push(format!(
                    "{said} row {row}: offset held: {:?}",
                    t.pending().map(ToString::to_string)
                ));
                continue;
            }
            t.set_offset(row, was);
            if !s.offered(&mut t) {
                bad.push(format!("{said} row {row}: offset back held"));
                continue;
            }
            let off = apart(stood, s.stands());
            if off > 1e-9 {
                bad.push(format!(
                    "{said} row {row}: offset and back off by {off:.3e}"
                ));
            }
            let mut t = s.editor();
            t.strike(row, true);
            if !s.offered(&mut t) {
                bad.push(format!(
                    "{said} row {row}: removal held: {:?}",
                    t.pending().map(ToString::to_string)
                ));
            } else {
                let off = apart(stood, s.stands());
                if off > 1e-9 {
                    bad.push(format!("{said} row {row}: removal moves it {off:.3e}"));
                }
                s.session.perform(SessionOp::Undo);
                s.session.pump();
            }
            for _ in 0..2 {
                s.session.perform(SessionOp::Undo);
                s.session.pump();
            }
        }
    }
    eprintln!("one row {one_row}, several {several}, refused {refused}");
    for b in &bad {
        eprintln!("BAD {b}");
    }
}

/// A flag row, picked by two faces, joined to a rest: three pairs, the rest
/// last. What a refused text in the rest's row would then stand in.
#[test]
fn p9_a_flag_row_beside_a_rest() {
    let mut s = Scene::blocks();
    let mut t = s.editor();
    s.give(&mut t, faces(&s, DOWN, UP));
    s.offered(&mut t);
    t.set_offset(0, Some(len(0.003)));
    s.offered(&mut t);
    eprintln!(
        "keys {:?}",
        t.rows().iter().map(|r| r.key()).collect::<Vec<_>>()
    );
    t.add_mate(VarKind::Flag);
    s.give(
        &mut t,
        vec![
            s.face(R, X),
            s.face(R, FRONT),
            s.face(L, X),
            s.face(L, FRONT),
        ],
    );
    say(&mut s, &mut t, "flag of sides beside a rest");
    for r in t.rows() {
        eprintln!(
            "  {:?} {} offset {:?}",
            r.key(),
            r.kind(),
            r.offset().and_then(Formula::literal_value)
        );
    }
}

/// The block's `x` side leaned after the mate is made, for every kind: what
/// can still be edited, and what the rows say.
#[test]
fn p10_angles_part_later() {
    let by = 3.0_f64.to_radians();
    let lean_side = |s: &mut Scene, by: f64| {
        let doc = s.session.committed_doc();
        let [profile] = doc.upstream(s.bodies[R])[..] else {
            panic!("one")
        };
        let Some(pncad::document::Node::Profile(program)) = doc.node(profile) else {
            panic!("p")
        };
        let base = viewer::sketch::written_program(doc, program);
        let (x, h) = (MATING_AT[R], HALF[R]);
        let lean = pncad::document::LoopProgram::polygon([
            (x - h, -h),
            (x + h, -h),
            (x + h + 2.0 * h * by.tan(), h),
            (x - h, h),
        ])
        .expect("finite").into();
        let out = s.session.perform(SessionOp::EditSteps {
            node: profile,
            ids: base.kept_in_place(),
            base,
            loops: vec![lean],
        });
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        s.session.pump();
    };
    for (name, order) in [
        (
            "frame rest front right",
            vec![(DOWN, UP), (FRONT, FRONT), (X, X)],
        ),
        (
            "frame front right rest",
            vec![(FRONT, FRONT), (X, X), (DOWN, UP)],
        ),
        (
            "frame right front rest",
            vec![(X, X), (FRONT, FRONT), (DOWN, UP)],
        ),
        ("flag front right", vec![(FRONT, FRONT), (X, X)]),
    ] {
        let mut s = Scene::blocks();
        let mut t = s.editor();
        for &(a, b) in &order {
            s.give(&mut t, faces(&s, a, b));
            assert!(s.offered(&mut t));
        }
        lean_side(&mut s, by);
        let t = s.editor();
        let (doc, ev) = s.session.landed_pair().expect("l");
        let p = t.proposal(doc, ev, s.session.tol());
        match &p {
            Ok(p) => eprintln!(
                "{name}: parted; apart {:?} unchanged {}",
                p.apart
                    .iter()
                    .map(|a| (a.0, a.1.to_degrees()))
                    .collect::<Vec<_>>(),
                p.bundle == s.bundle()
            ),
            Err(e) => eprintln!("{name}: parted; ERR {e}"),
        }
        for row in 0..t.rows().len() {
            let stood = s.stands();
            let mut u = s.editor();
            u.set_offset(row, Some(len(0.002)));
            let a = s.offered(&mut u);
            eprintln!(
                "   offset row {row}: lands {a} moved {:.5}",
                apart(stood, s.stands())
            );
            if a {
                s.session.perform(SessionOp::Undo);
                s.session.pump();
            }
            let mut u = s.editor();
            u.strike(row, true);
            let a = s.offered(&mut u);
            eprintln!(
                "   remove row {row}: lands {a} moved {:.5} rows {}",
                apart(stood, s.stands()),
                rows(&u)
            );
            if a {
                s.session.perform(SessionOp::Undo);
                s.session.pump();
            }
            let mut u = s.editor();
            if u.chooses_sense(row) {
                let f = u.rows()[row].flip();
                u.set_sense(row, !f);
                say(&mut s, &mut u, &format!("   turn row {row}"));
                if apart(s.stands(), stood) > 1e-12 {
                    s.session.perform(SessionOp::Undo);
                    s.session.pump();
                }
            }
        }
    }
    // A pivot: the upright edge leaned, by the profile's plane tilted, cannot be
    // made here by an extrude; the far upright edge moves instead.
    let mut s = Scene::blocks();
    let mut t = s.editor();
    s.give(&mut t, faces(&s, DOWN, UP));
    s.offered(&mut t);
    s.give(&mut t, upright(&s));
    s.offered(&mut t);
    lean_side(&mut s, by);
    let t = s.editor();
    let (doc, ev) = s.session.landed_pair().expect("l");
    let p = t.proposal(doc, ev, s.session.tol()).expect("p");
    eprintln!("pivot: apart {:?}", p.apart);
}

/// Two mates before it, and a pair that joins the second alone.
#[test]
fn p11_a_point_a_direction_and_a_plane() {
    let mut s = Scene::blocks();
    let corner = |s: &Scene| vec![s.corner(R, 0.0), s.corner(L, MATING_HEIGHT[L])];
    let mut t = s.editor();
    s.give(&mut t, corner(&s));
    say(&mut s, &mut t, "corner on corner");
    s.give(&mut t, faces(&s, DOWN, UP));
    say(&mut s, &mut t, "then a rest");
    let mut s = Scene::blocks();
    let mut t = s.editor();
    s.give(&mut t, faces(&s, DOWN, UP));
    say(&mut s, &mut t, "rest");
    s.give(&mut t, corner(&s));
    say(&mut s, &mut t, "then corner on corner");
    let mut s = Scene::blocks();
    let mut t = s.editor();
    s.give(&mut t, upright(&s));
    say(&mut s, &mut t, "upright edges");
    s.give(&mut t, corner(&s));
    say(&mut s, &mut t, "then corner on corner");
    // The keyed shaft.
    let mut s = Scene::blocks();
    let mut t = s.editor();
    for p in [faces(&s, DOWN, UP), upright(&s), faces(&s, X, X)] {
        s.give(&mut t, p);
        say(&mut s, &mut t, "rest, upright, side: next");
    }
    // An upright edge, then a side through it.
    let mut s = Scene::blocks();
    let mut t = s.editor();
    s.give(&mut t, upright(&s));
    say(&mut s, &mut t, "upright edges");
    s.give(&mut t, faces(&s, FRONT, FRONT));
    say(&mut s, &mut t, "then the front, whose edge it is");
    s.give(&mut t, faces(&s, DOWN, UP));
    say(&mut s, &mut t, "then the rest");
    // Sides first, then the rest.
    let mut s = Scene::blocks();
    let mut t = s.editor();
    for p in [
        faces(&s, X, X),
        faces(&s, FRONT, FRONT),
        faces(&s, DOWN, UP),
    ] {
        s.give(&mut t, p);
        say(&mut s, &mut t, "side, front, rest: next");
    }
}

/// An edge of the resting face, over every edge of each face, each sense of
/// the rest, and an offset: the copy's edge on the target's line, the faces
/// as they rest.
#[test]
fn p12_every_edge_of_the_resting_face() {
    let (mut landed, mut held) = (0, 0);
    for flush in [false, true] {
        for by in [None, Some(0.004)] {
            for (ec, dc) in [(FRONT, X), (REAR, X), (X, FRONT), (BX, FRONT)] {
                for (et, dt) in [(FRONT, X), (REAR, X), (X, FRONT), (BX, FRONT)] {
                    for edge_first in [false, true] {
                        let mut s = Scene::blocks();
                        let mut t = s.editor();
                        // Flush reads the copy's top, whose edge is up there.
                        let own = if flush { UP } else { DOWN };
                        let zc = if flush { MATING_HEIGHT[R] } else { 0.0 };
                        let at = |b: usize, e: Dir, z: f64| [HALF[b] * e[0], HALF[b] * e[1], z];
                        let edges = vec![
                            s.edge(R, s.edge_named(R, at(R, ec, zc), dc)),
                            s.edge(L, s.edge_named(L, at(L, et, MATING_HEIGHT[L]), dt)),
                        ];
                        let what = format!(
                            "flush {flush} by {by:?} {ec:?} on {et:?} edge first {edge_first}"
                        );
                        let rest = faces(&s, own, UP);
                        if edge_first {
                            s.give(&mut t, edges);
                            assert!(s.offered(&mut t));
                            t.add_mate(VarKind::Plane);
                            t.set_sense(1, !flush);
                            s.give(&mut t, rest);
                        } else {
                            t.add_mate(VarKind::Plane);
                            t.set_sense(0, !flush);
                            t.set_offset(0, by.map(len));
                            s.give(&mut t, rest);
                            assert!(s.offered(&mut t));
                            t = s.editor();
                            s.give(&mut t, edges);
                        }
                        if !s.offered(&mut t) {
                            held += 1;
                            let way = s.session.way_out(&t);
                            eprintln!(
                                "{what}: HELD {:?} {:?} {:?}",
                                way.why.map(|w| w.why),
                                way.opposite.map(|o| o.to_string()),
                                way.one.map(|o| o.label())
                            );
                            continue;
                        }
                        landed += 1;
                        // Both ends of the copy's edge lie on the target's line.
                        let z = MATING_HEIGHT[L] + if edge_first { 0.0 } else { by.unwrap_or(0.0) };
                        for end in [-1.0, 1.0] {
                            let p = at(R, ec, zc);
                            let p = [
                                p[0] + end * HALF[R] * dc[0],
                                p[1] + end * HALF[R] * dc[1],
                                p[2],
                            ];
                            let q = s.at(p);
                            let on_line = (q[0] - MATING_AT[L]) * et[0] + q[1] * et[1] - HALF[L];
                            if on_line.abs() > 1e-9 || (q[2] - z).abs() > 1e-9 {
                                eprintln!(
                                    "{what}: WRONG {q:?} line off {on_line:.4} rows {}",
                                    rows(&t)
                                );
                            }
                        }
                        let up = s.stands().linear * Vec3::from_array(own);
                        if (up.z - if flush { 1.0 } else { -1.0 }).abs() > 1e-9 {
                            eprintln!("{what}: WRONG way up {up:?}");
                        }
                    }
                }
            }
        }
    }
    eprintln!("landed {landed}, held {held}");
}

/// Removing one of three pairs, once the block's side leans by `by`: how far
/// the copy is thrown, and which way round the pairs left are then read.
#[test]
fn p13_a_removal_after_a_small_lean() {
    for by in [0.0_f64, 1e-12, 1e-8, 1e-5, 0.0005, 0.02] {
        for order in [
            [(DOWN, UP), (X, X), (FRONT, FRONT)],
            [(DOWN, UP), (FRONT, FRONT), (X, X)],
            [(DOWN, UP), (BX, X), (FRONT, FRONT)],
        ] {
            for goes in 0..3 {
                let mut s = Scene::blocks();
                let mut t = s.editor();
                for (a, b) in order {
                    s.give(&mut t, faces(&s, a, b));
                    assert!(s.offered(&mut t));
                }
                let made = rows(&t);
                let doc = s.session.committed_doc();
                let [profile] = doc.upstream(s.bodies[R])[..] else {
                    panic!("one")
                };
                let Some(pncad::document::Node::Profile(program)) = doc.node(profile) else {
                    panic!("p")
                };
                let base = viewer::sketch::written_program(doc, program);
                let (x, h) = (MATING_AT[R], HALF[R]);
                let out = 2.0 * h * by.tan();
                // Both `x` sides lean, so whichever is picked parts.
                let lean = pncad::document::LoopProgram::polygon([
                    (x - h, -h),
                    (x + h, -h),
                    (x + h + out, h),
                    (x - h + out, h),
                ])
                .expect("finite").into();
                let done = s.session.perform(SessionOp::EditSteps {
                    node: profile,
                    ids: base.kept_in_place(),
                    base,
                    loops: vec![lean],
                });
                assert!(done.refusal.is_none(), "{:?}", done.refusal);
                s.session.pump();
                let stood = s.stands();
                let mut t = s.editor();
                t.strike(goes, true);
                let gone = proposal_goes(&s, &t);
                let ok = s.offered(&mut t);
                let far = apart(stood, s.stands());
                eprintln!(
                    "lean {by:e} {order:?} remove {goes}: lands {ok} thrown {far:.5} {}\n      {made} -> {} goes {gone:?}",
                    if far > 0.005 { "<<<<" } else { "" },
                    rows(&t)
                );
            }
        }
    }
}

/// A pivot, a rest first or an axis first, whose block is slanted after: what
/// can still be edited, and where the copy goes.
#[test]
fn p14_a_pivot_parts_later() {
    for rest_first in [true, false] {
        for whole in [false, true] {
            for slant in [1e-9, 0.002] {
                let mut s = Scene::blocks();
                let mut t = s.editor();
                let mut pairs = vec![faces(&s, DOWN, UP), upright(&s)];
                if !rest_first {
                    pairs.reverse();
                }
                for p in pairs {
                    s.give(&mut t, p);
                    assert!(s.offered(&mut t));
                }
                if whole {
                    let (mut mate, _) = s.one_mate();
                    mate.to = slid(
                        mate.to.clone(),
                        RoleRead::through(mate.to.read.clone(), PoseRole::Axis),
                        0.004,
                    );
                    s.write(mate);
                }
                let out = s.session.perform(SessionOp::SetSlot {
                    node: s.bodies[R],
                    slot: pncad::document::SlotId::Slide(pncad::document::SketchAxis::X),
                    value: viewer::SlotValue::Continuous(slant),
                });
                assert!(out.refusal.is_none(), "{:?}", out.refusal);
                s.session.pump();
                let t = s.editor();
                let what = format!("pivot rest_first {rest_first} whole {whole} slant {slant:e}");
                let (doc, ev) = s.session.landed_pair().expect("l");
                match t.proposal(doc, ev, s.session.tol()) {
                    Ok(p) => eprintln!(
                        "{what}: {} apart {:?} unchanged {}",
                        rows(&t),
                        p.apart,
                        p.bundle == s.bundle()
                    ),
                    Err(e) => eprintln!("{what}: ERR {e}"),
                }
                for row in 0..t.rows().len() {
                    for gesture in 0..3 {
                        let stood = s.stands();
                        let mut u = s.editor();
                        match gesture {
                            0 if u.rows()[row].offset_role().is_some() => {
                                u.set_offset(row, Some(len(0.002)))
                            }
                            1 => u.strike(row, true),
                            2 if whole => u.set_whole_offset(row, Some(len(0.006))),
                            _ => continue,
                        }
                        let gone = proposal_goes(&s, &u);
                        let ok = s.offered(&mut u);
                        let far = apart(stood, s.stands());
                        eprintln!(
                            "   row {row} {}: lands {ok} moved {far:.5} {} -> {} goes {gone:?} {}",
                            ["offset 2 mm", "remove", "whole offset 6 mm"][gesture],
                            if far > 0.0045 { "<<<<" } else { "" },
                            rows(&u),
                            u.pending()
                                .map(|_| format!(
                                    "{:?}",
                                    s.session.way_out(&u).why.map(|w| w.to_string())
                                ))
                                .unwrap_or_default(),
                        );
                        if ok {
                            s.session.perform(SessionOp::Undo);
                            s.session.pump();
                        }
                    }
                }
            }
        }
    }
}

/// Two documents to open in the window: a plate and an L bracket modelled
/// lying on its side, and two tubes.
#[test]
#[ignore = "writes files"]
fn write_documents() {
    let dir = std::env::var("R1_OUT").expect("R1_OUT");
    let l_section = |[x, y]: [f64; 2]| {
        pncad::document::Node::Profile(ProfileProgram {
            loops: vec![
                pncad::document::LoopProgram::polygon([
                    (x, y),
                    (x + 0.03, y),
                    (x + 0.03, y + 0.005),
                    (x + 0.005, y + 0.005),
                    (x + 0.005, y + 0.025),
                    (x, y + 0.025),
                ])
                .expect("finite").into(),
            ],
            ids: Vec::new(),
            on: None,
        })
    };
    let save = |mut s: Scene, name: &str| {
        std::fs::create_dir_all(format!("{dir}/{name}")).expect("a folder");
        let out = s
            .session
            .perform(SessionOp::Save(format!("{dir}/{name}/{name}.pncad").into()));
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
    };
    save(
        Scene::of([&|at| block_section(at, 0.05), &l_section]),
        "bracket",
    );
    save(Scene::tubes(), "tubes");
    save(Scene::blocks(), "blocks");
    let mut s = Scene::blocks();
    let mut t = s.editor();
    for (a, b) in [(DOWN, UP), (X, X), (FRONT, FRONT)] {
        s.give(&mut t, faces(&s, a, b));
        assert!(s.offered(&mut t));
    }
    save(s, "seated");
    // The same, and then half a degree of lean on the block's side.
    let mut s = Scene::blocks();
    let mut t = s.editor();
    for (a, b) in [(DOWN, UP), (X, X), (FRONT, FRONT)] {
        s.give(&mut t, faces(&s, a, b));
        assert!(s.offered(&mut t));
    }
    lean_the_block(&mut s, 0.5_f64.to_radians());
    save(s, "parted");
}

/// The block's `+x` side turned by `by` about its near upright edge.
fn lean_the_block(s: &mut Scene, by: f64) {
    let doc = s.session.committed_doc();
    let [profile] = doc.upstream(s.bodies[R])[..] else {
        panic!("one")
    };
    let Some(pncad::document::Node::Profile(program)) = doc.node(profile) else {
        panic!("p")
    };
    let base = viewer::sketch::written_program(doc, program);
    let (x, h) = (MATING_AT[R], HALF[R]);
    let lean = pncad::document::LoopProgram::polygon([
        (x - h, -h),
        (x + h, -h),
        (x + h + 2.0 * h * by.tan(), h),
        (x - h, h),
    ])
    .expect("finite").into();
    let out = s.session.perform(SessionOp::EditSteps {
        node: profile,
        ids: base.kept_in_place(),
        base,
        loops: vec![lean],
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    s.session.pump();
}

/// Remove, undo, redo: whether the editor then thinks that something waits.
#[test]
fn q1_rows_and_what_they_were_loaded_as() {
    let mut s = Scene::blocks();
    let mut t = s.editor();
    for (a, b) in [(DOWN, UP), (X, X), (FRONT, FRONT)] {
        s.give(&mut t, faces(&s, a, b));
        assert!(s.offered(&mut t));
    }
    let keys = |t: &PlacementEditor| t.rows().iter().map(|r| format!("{:?}", r.key())).collect::<Vec<_>>();
    let mut step = |s: &mut Scene, t: &mut PlacementEditor, op: Option<SessionOp>, what: &str| {
        if let Some(op) = op {
            let out = s.session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            s.session.pump();
        }
        let said = t.reconcile(s.session.committed_doc(), s.session.landed_pair().expect("landed"));
        let offers = s.offered(t);
        eprintln!(
            "{what}: keys {:?} holds_changes {} closing loses {} offers {offers} pending {} events {}",
            keys(t),
            t.holds_changes(),
            t.closing_loses().is_some(),
            t.pending().is_some(),
            said.len(),
        );
    };
    step(&mut s, &mut t, None, "three pairs");
    t.strike(0, true);
    assert!(s.offered(&mut t));
    step(&mut s, &mut t, None, "pair 1 removed");
    step(&mut s, &mut t, Some(SessionOp::Undo), "undone");
    step(&mut s, &mut t, Some(SessionOp::Redo), "redone");
    step(&mut s, &mut t, Some(SessionOp::Undo), "undone again");
    step(&mut s, &mut t, Some(SessionOp::Redo), "redone again");
}

fn l_with(section: &'static [[f64; 2]]) -> impl Fn([f64; 2]) -> pncad::document::AuthoredNode {
    move |[x, y]| {
        pncad::document::Node::Profile(ProfileProgram {
            loops: vec![pncad::document::LoopProgram::polygon(
                section.iter().map(|&[a, b]| (x + a, y + b)).collect::<Vec<_>>(),
            )
            .expect("finite").into()],
            ids: Vec::new(),
            on: None,
        })
    }
}

/// The two bodies' extents along the target's `axis`, and whether they
/// overlap along all three: boxes of the copy and of each block of `target`.
fn overlap(s: &Scene, blocks: &[[[f64; 2]; 3]]) -> bool {
    let mut lo = [f64::MAX; 3];
    let mut hi = [f64::MIN; 3];
    for x in [-1.0, 1.0] {
        for y in [-1.0, 1.0] {
            for z in [0.0, MATING_HEIGHT[R]] {
                let p = s.at([x * HALF[R], y * HALF[R], z]);
                for k in 0..3 {
                    lo[k] = lo[k].min(p[k]);
                    hi[k] = hi[k].max(p[k]);
                }
            }
        }
    }
    blocks.iter().any(|b| {
        (0..3).all(|k| hi[k].min(b[k][1]) - lo[k].max(b[k][0]) > 1e-6)
    })
}

/// A block on an L's base, its end brought level with the L's own end, whose
/// face takes in the wall's end too; and the like on a long plate with a
/// post, where the block stands clear of the post.
#[test]
fn q2_level_with_an_end_that_reaches_up_the_wall() {
    // In the profile's plane: base 100 long, 10 thick; wall 10 thick, 60 high.
    const ELL: [[f64; 2]; 6] = [
        [-0.05, -0.02],
        [0.05, -0.02],
        [0.05, -0.01],
        [-0.04, -0.01],
        [-0.04, 0.04],
        [-0.05, 0.04],
    ];
    for start in [0.0, 0.03] {
        for (name, on, to) in [("ends that look one way (top)", UP, UP), ("ends that look one way (bottom)", DOWN, DOWN)] {
            let ell = l_with(&ELL);
            let mut s = Scene::of([&ell, &|at| block_section(at, 2.0 * HALF[R])]);
            let base = {
                let (_, ev) = s.session.landed_pair().expect("l");
                let node = s.bodies[L];
                pncad::select::all_faces(ev, node)
                    .into_iter()
                    .find(|name| {
                        let read = pncad::select::entity_pose(ev, node, name, VarKind::Plane, s.session.tol());
                        matches!(read, Ok(Ok(Some(pncad::document::pose::PoseValue::Plane { offset, normal })))
                            if (normal.get() - Vec3::from_array(REAR)).norm() < 1e-9 && (offset + 0.01).abs() < 1e-9)
                    })
                    .map(|name| viewer::session::FaceSelection { name, node: s.copies[L], body: 0 }.into())
                    .expect("the base's top")
            };
            let mut t = s.editor();
            s.give(&mut t, vec![s.face(R, FRONT), base]);
            assert!(s.offered(&mut t));
            for (coord, _) in values(&s, &t) {
                if coord == Coord::slide(pncad::document::TargetAxis::X) {
                    t.type_value(coord, len(-MATING_AT[R] + MATING_AT[L] + start));
                }
            }
            s.offered(&mut t);
            let was = s.stands();
            s.give(&mut t, faces(&s, on, to));
            let ok = s.offered(&mut t);
            let h = MATING_HEIGHT[L];
            let x = MATING_AT[L];
            let blocks = [
                [[x - 0.05, x + 0.05], [-0.02, -0.01], [0.0, h]],
                [[x - 0.05, x - 0.04], [-0.02, 0.04], [0.0, h]],
            ];
            let turned = (s.stands().linear * Vec3::from_array(UP)).dot(was.linear * Vec3::from_array(UP));
            eprintln!(
                "{name}, slid {start}: lands {ok} rows {} moved {:.4} end kept its way {:.1} overlaps {}",
                rows(&t), apart(was, s.stands()), turned, overlap(&s, &blocks)
            );
            // What level would be.
            let row = t.rows().len() - 1;
            if t.rows()[row].flip() {
                t.set_sense(row, false);
                let ok = s.offered(&mut t);
                eprintln!("    pressed flush: lands {ok} moved {:.4} overlaps {}", apart(was, s.stands()), overlap(&s, &blocks));
            }
        }
    }
}

/// Faces at almost one angle, and square but for a hair.
#[test]
fn q3_near_square_and_near_level() {
    for deg in [0.0_f64, 1e-7, 89.0, 89.9999, 90.0, 90.0001, 91.0, 180.0] {
        let mut s = Scene::blocks();
        let mut t = s.editor();
        s.give(&mut t, faces(&s, DOWN, UP));
        assert!(s.offered(&mut t));
        for (coord, _) in values(&s, &t) {
            if coord.dimension() == Dimension::Angle {
                t.type_value(coord, ang(deg.to_radians()));
            }
        }
        s.offered(&mut t);
        let was = s.stands();
        s.give(&mut t, faces(&s, X, X));
        let ok = s.offered(&mut t);
        eprintln!("spun {deg}: lands {ok} {} moved {:.4}", rows(&t), apart(was, s.stands()));
    }
}

/// A base with a post on it, square or round-topped: the block's end level
/// with the base's, in each.
#[test]
fn q4_a_round_post_and_a_square_one() {
    use pncad::document::{ProgramArcData, ProgramStep, ProgramTarget};
    for round in [false, true] {
        let base = move |[x, y]: [f64; 2]| {
            let p = |a: f64, b: f64| [len(x + a), len(y + b)];
            let line = |a, b| ProgramStep::LineTo(ProgramTarget::Point(p(a, b)));
            let mut steps = vec![ProgramStep::Start(p(-0.05, -0.02)), line(0.05, -0.02), line(0.05, -0.01)];
            if round {
                steps.push(line(0.0, -0.01));
                steps.push(ProgramStep::ArcTo(ProgramArcData::Center {
                    c: p(-0.02, -0.01),
                    winding: pncad::prelude::ArcSweep::Ccw,
                    target: ProgramTarget::Point(p(-0.04, -0.01)),
                }));
            } else {
                steps.extend([line(0.0, -0.01), line(0.0, 0.01), line(-0.04, 0.01), line(-0.04, -0.01)]);
            }
            steps.push(line(-0.05, -0.01));
            steps.push(ProgramStep::LineTo(ProgramTarget::Start));
            pncad::document::Node::Profile(ProfileProgram {
                loops: vec![pncad::document::LoopProgram::Chain(steps).into()],
                ids: Vec::new(),
                on: None,
            })
        };
        let mut s = Scene::of([&base, &|at| block_section(at, 2.0 * HALF[R])]);
        let floor = {
            let (_, ev) = s.session.landed_pair().expect("l");
            let node = s.bodies[L];
            pncad::select::all_faces(ev, node)
                .into_iter()
                .find(|name| {
                    let read = pncad::select::entity_pose(ev, node, name, VarKind::Plane, s.session.tol());
                    matches!(read, Ok(Ok(Some(pncad::document::pose::PoseValue::Plane { offset, normal })))
                        if (normal.get() - Vec3::from_array(REAR)).norm() < 1e-9 && (offset + 0.01).abs() < 1e-9)
                })
                .map(|name| viewer::session::FaceSelection { name, node: s.copies[L], body: 0 }.into())
                .expect("the floor")
        };
        let mut t = s.editor();
        s.give(&mut t, vec![s.face(R, FRONT), floor]);
        assert!(s.offered(&mut t));
        s.give(&mut t, faces(&s, UP, UP));
        let ok = s.offered(&mut t);
        eprintln!("round post {round}: lands {ok} {}", rows(&t));
    }
}

/// Upright edges and then a face beside them, on each side, in both orders
/// and at both heights; and what the way out offers where it is held.
#[test]
fn q5_an_upright_edge_and_a_face_it_bounds() {
    for lifted in [false, true] {
        for (side, to) in [(FRONT, FRONT), (BX, BX), (FRONT, BX)] {
            for edge_first in [true, false] {
                let mut s = Scene::blocks();
                let mut t = s.editor();
                let mut pairs = vec![upright(&s), faces(&s, side, to)];
                if !edge_first {
                    pairs.reverse();
                }
                s.give(&mut t, pairs[0].clone());
                assert!(s.offered(&mut t));
                if lifted {
                    for (coord, _) in values(&s, &t) {
                        if coord.dimension() == Dimension::Length {
                            t.type_value(coord, len(MATING_HEIGHT[L]));
                        }
                    }
                    s.offered(&mut t);
                }
                s.give(&mut t, pairs[1].clone());
                say(&mut s, &mut t, &format!("lifted {lifted} {side:?} on {to:?} edge first {edge_first}"));
            }
        }
    }
}

/// A plate that a neighbour already stands on, one body with it: the block
/// rested on the plate and its front brought level with the neighbour's.
#[test]
fn q6_level_with_a_neighbour() {
    // Drawn in the plan: the plate's front is stepped back from the
    // neighbour's, so that the neighbour's front is a face of its own.
    const PLATE: [[f64; 2]; 8] = [
        [-0.06, -0.02],
        [0.06, -0.02],
        [0.06, -0.01],
        [-0.01, -0.01],
        [-0.01, 0.03],
        [-0.05, 0.03],
        [-0.05, -0.01],
        [-0.06, -0.01],
    ];
    let plate = l_with(&PLATE);
    let mut s = Scene::of([&plate, &|at| block_section(at, 2.0 * HALF[R])]);
    let face = |s: &Scene, dir: Dir, at: f64| -> MatePick {
        let (_, ev) = s.session.landed_pair().expect("l");
        let node = s.bodies[L];
        pncad::select::all_faces(ev, node)
            .into_iter()
            .find(|name| {
                let read = pncad::select::entity_pose(ev, node, name, VarKind::Plane, s.session.tol());
                matches!(read, Ok(Ok(Some(pncad::document::pose::PoseValue::Plane { offset, normal })))
                    if (normal.get() - Vec3::from_array(dir)).norm() < 1e-9 && (offset - at).abs() < 1e-9)
            })
            .map(|name| viewer::session::FaceSelection { name, node: s.copies[L], body: 0 }.into())
            .expect("a face")
    };
    let mut t = s.editor();
    let floor = face(&s, REAR, -0.01);
    s.give(&mut t, vec![s.face(R, FRONT), floor]);
    assert!(s.offered(&mut t));
    for (coord, _) in values(&s, &t) {
        if coord == Coord::slide(pncad::document::TargetAxis::X) {
            t.type_value(coord, len(MATING_AT[L] + 0.035 - MATING_AT[R]));
        }
    }
    s.offered(&mut t);
    let was = s.stands();
    // The tops, which look the same way: level with the neighbour's end.
    s.give(&mut t, faces(&s, UP, UP));
    let lands = s.offered(&mut t);
    let up = |s: &Scene| (s.stands().linear * Vec3::from_array(UP)).z;
    eprintln!("beside a neighbour: lands {lands} {} moved {:.4} its end now looks {:.0}", rows(&t), apart(was, s.stands()), up(&s));
}

/// The same as `q1`, on a mate that the editor loads from the document, so
/// that its rows' keys are the first ones.
#[test]
fn q7_a_loaded_mates_rows_through_remove_undo_redo() {
    for goes in 0..3 {
        let mut s = Scene::blocks();
        let mut t = s.editor();
        for (a, b) in [(DOWN, UP), (X, X), (FRONT, FRONT)] {
            s.give(&mut t, faces(&s, a, b));
            assert!(s.offered(&mut t));
        }
        let mut t = s.editor();
        t.strike(goes, true);
        assert!(s.offered(&mut t));
        for (what, op) in [("undo", SessionOp::Undo), ("redo", SessionOp::Redo), ("undo", SessionOp::Undo), ("redo", SessionOp::Redo)] {
            let out = s.session.perform(op);
            assert!(out.refusal.is_none(), "{:?}", out.refusal);
            s.session.pump();
            let _ = t.reconcile(s.session.committed_doc(), s.session.landed_pair().expect("landed"));
            let offers = s.offered(&mut t);
            eprintln!(
                "removed {goes}, {what}: keys {:?} holds_changes {} closing loses {} offers {offers} pending {}",
                t.rows().iter().map(|r| format!("{:?}", r.key())).collect::<Vec<_>>(),
                t.holds_changes(), t.closing_loses().is_some(), t.pending().is_some()
            );
        }
        // And whether a row then picked again on its own faces is known so.
        let last = t.rows().len() - 1;
        t.focus(last);
        let pair = if goes == 2 { (X, X) } else { (FRONT, FRONT) };
        let picks = faces(&s, pair.0, pair.1);
        s.give(&mut t, picks);
        eprintln!("   picked again where it is: writes a step {}", s.offered(&mut t));
    }
}

/// Held for its sense: whether `flush` pressed then lands it.
#[test]
fn q8_an_edge_then_its_face_pressed_flush() {
    let mut s = Scene::blocks();
    let mut t = s.editor();
    s.give(&mut t, upright(&s));
    assert!(s.offered(&mut t));
    s.give(&mut t, faces(&s, FRONT, FRONT));
    let lands = s.offered(&mut t);
    t.set_sense(1, false);
    eprintln!("lands {lands}; pressed flush: lands {}", s.offered(&mut t));
}

/// `q7`'s first walk, on pairs that stand off by numbers of their own: what
/// each row then shows, beside what the document holds.
#[test]
fn q9_swapped_rows_and_their_offsets() {
    let mut s = Scene::blocks();
    let mut t = s.editor();
    for (a, b) in [(DOWN, UP), (X, X), (FRONT, FRONT)] {
        s.give(&mut t, faces(&s, a, b));
        assert!(s.offered(&mut t));
    }
    t.set_offset(1, Some(len(0.002)));
    assert!(s.offered(&mut t));
    t.set_offset(2, Some(len(0.003)));
    assert!(s.offered(&mut t));
    let shown = |t: &PlacementEditor| t.rows().iter().map(|r| (format!("{:?}", r.key()), r.flip(), r.offset().and_then(Formula::literal_value))).collect::<Vec<_>>();
    let mut t = s.editor();
    t.strike(0, true);
    assert!(s.offered(&mut t));
    eprintln!("removed: {:?}", shown(&t));
    for (what, op) in [("undo", SessionOp::Undo), ("redo", SessionOp::Redo), ("undo", SessionOp::Undo), ("redo", SessionOp::Redo), ("undo", SessionOp::Undo)] {
        s.session.perform(op);
        s.session.pump();
        let _ = t.reconcile(s.session.committed_doc(), s.session.landed_pair().expect("landed"));
        let was = s.stands();
        let offers = s.offered(&mut t);
        eprintln!("{what}: {:?} holds {} offers {offers} moved {:.4}\n    a fresh editor {:?}", shown(&t), t.holds_changes(), apart(was, s.stands()), shown(&s.editor()));
    }
}

const ELL_WALL: [[f64; 2]; 6] = [
    [-0.025, -0.025], [0.025, -0.025], [0.025, -0.015], [-0.015, -0.015], [-0.015, 0.025], [-0.025, 0.025],
];

/// A flat face of the target by its normal and how far along it stands from
/// the target's middle `mid`.
fn target_face(s: &Scene, dir: Dir, at: f64) -> MatePick {
    let (_, ev) = s.session.landed_pair().expect("l");
    let node = s.bodies[L];
    pncad::select::all_faces(ev, node)
        .into_iter()
        .find(|name| {
            let read = pncad::select::entity_pose(ev, node, name, VarKind::Plane, s.session.tol());
            matches!(read, Ok(Ok(Some(pncad::document::pose::PoseValue::Plane { offset, normal })))
                if (normal.get() - Vec3::from_array(dir)).norm() < 1e-9 && (offset - at).abs() < 1e-7)
        })
        .map(|name| viewer::session::FaceSelection { name, node: s.copies[L], body: 0 }.into())
        .expect("a face")
}

/// The block's back and an L's wall, by how far off the L is drawn, how the
/// block is turned, whether the rest is on a named plane, whether the editor
/// is opened again, and how far the block is slid along the wall first.
#[test]
fn t1_walls_far_named_and_reopened() {
    let (mut buried, mut n) = (0, 0);
    for far in [0.0, 3.0, 40.0] {
        for deg in [0.0_f64, 37.0, 90.0, 120.0] {
            for (named, reopened, slide) in [(false, false, 0.0), (true, true, 0.0), (false, true, 0.2), (true, true, 0.2), (false, false, -0.2)] {
                let ell = move |[x, y]: [f64; 2]| l_with(&ELL_WALL)([x + far, y + far]);
                let mut s = Scene::of([&ell, &|at| block_section(at, 2.0 * HALF[R])]);
                let wx = MATING_AT[L] + far - 0.015;
                let (base, wall) = (target_face(&s, REAR, far - 0.015), target_face(&s, X, wx));
                let mut t = s.editor();
                s.give(&mut t, vec![s.face(R, FRONT), base]);
                assert!(s.offered(&mut t));
                for (coord, _) in values(&s, &t) {
                    if coord.dimension() == Dimension::Angle {
                        t.type_value(coord, ang(deg.to_radians()));
                    } else if coord == Coord::slide(pncad::document::TargetAxis::Z) && slide != 0.0 {
                        t.type_value(coord, len(slide));
                    }
                }
                s.offered(&mut t);
                if named {
                    rename_to_side(&mut s, "deck");
                }
                if reopened || named {
                    t = s.editor();
                }
                let picks = vec![s.face(R, X), wall];
                s.give(&mut t, picks);
                let ok = s.offered(&mut t);
                n += 1;
                let mid = s.at([0.0, 0.0, MATING_HEIGHT[R] / 2.0]);
                if !ok || mid[0] < wx {
                    buried += 1;
                    eprintln!("far {far} spun {deg} named {named} reopened {reopened} slid {slide}: lands {ok}, middle {:.4} off the wall's face, z {:.3} {}", mid[0] - wx, mid[2], rows(&t));
                }
            }
        }
    }
    eprintln!("t1: {buried} of {n} in the wall's plane or held");
}

/// Two blocks alike, their fronts flush by a press, and then two sides that
/// look the same way: level lays one wholly in the other.
#[test]
fn t2_two_blocks_alike() {
    for far in [0.0, 40.0] {
        let mut s = Scene::of([&|[x, y]: [f64; 2]| block_section([x + far, y + far], 0.04), &|at| block_section(at, 0.04)]);
        let mut t = s.editor();
        t.add_mate(VarKind::Plane);
        t.set_sense(0, false);
        s.give(&mut t, faces(&s, FRONT, FRONT));
        assert!(s.offered(&mut t));
        s.give(&mut t, faces(&s, X, X));
        let ok = s.offered(&mut t);
        eprintln!("t2 alike, far {far}: lands {ok} {} (opposed keeps them apart)", rows(&t));
    }
}

/// A wall over part of the base's length only, and the block drawn off the
/// end: what the middle says, and where the block then is.
#[test]
fn t3_off_the_end_of_a_base_with_a_post_off_its_middle() {
    // Posts at the left third and at the right third of the base's length.
    const LEFT_POST: [[f64; 2]; 8] = [
        [-0.09, -0.02], [0.09, -0.02], [0.09, -0.01], [-0.03, -0.01], [-0.03, 0.03], [-0.07, 0.03], [-0.07, -0.01], [-0.09, -0.01],
    ];
    for (what, slide) in [("clear of the post", 0.05), ("into the post", -0.05), ("off the end", 0.5), ("off the other end", -0.5)] {
        let base = l_with(&LEFT_POST);
        let mut s = Scene::of([&base, &|at| block_section(at, 2.0 * HALF[R])]);
        let floor = {
            let (_, ev) = s.session.landed_pair().expect("l");
            let node = s.bodies[L];
            let mut found: Vec<_> = pncad::select::all_faces(ev, node)
                .into_iter()
                .filter(|name| {
                    let read = pncad::select::entity_pose(ev, node, name, VarKind::Plane, s.session.tol());
                    matches!(read, Ok(Ok(Some(pncad::document::pose::PoseValue::Plane { offset, normal })))
                        if (normal.get() - Vec3::from_array(REAR)).norm() < 1e-9 && (offset + 0.01).abs() < 1e-9)
                })
                .collect();
            // The longer piece of floor, right of the post.
            found.sort_by(|a, b| {
                let mid = |n| {
                    let e = pncad::select::boundary_corners(ev, node, &[], n).expect("edges");
                    e.iter().map(|e| e.ends[0].1.x).fold(f64::MIN, f64::max)
                };
                mid(b).total_cmp(&mid(a))
            });
            viewer::session::FaceSelection { name: found[0].clone(), node: s.copies[L], body: 0 }.into()
        };
        let mut t = s.editor();
        s.give(&mut t, vec![s.face(R, FRONT), floor]);
        assert!(s.offered(&mut t));
        for (coord, _) in values(&s, &t) {
            if coord == Coord::slide(pncad::document::TargetAxis::X) {
                t.type_value(coord, len(MATING_AT[L] + slide - MATING_AT[R]));
            }
        }
        s.offered(&mut t);
        let was = s.stands();
        s.give(&mut t, faces(&s, UP, UP));
        let ok = s.offered(&mut t);
        eprintln!("t3 {what}: lands {ok} {} moved {:.4}", rows(&t), apart(was, s.stands()));
    }
}

/// The unnamed reasons in the panel's words, and a removal that waits.
#[test]
fn t4_words() {
    let corner = |s: &Scene| vec![s.corner(R, 0.0), s.corner(L, MATING_HEIGHT[L])];
    for first in ["rest", "upright"] {
        let mut s = Scene::blocks();
        let mut t = s.editor();
        let picks = if first == "rest" { faces(&s, DOWN, UP) } else { upright(&s) };
        s.give(&mut t, picks);
        s.offered(&mut t);
        s.give(&mut t, corner(&s));
        say(&mut s, &mut t, &format!("{first}, then a corner"));
    }
}

/// A lip a hair high along the base's right end, and a slanted wall: which
/// way the block's side opens beside each.
#[test]
fn t5_a_thin_lip_and_a_slanted_wall() {
    const LIP: [[f64; 2]; 6] = [
        [-0.05, -0.02], [0.05, -0.02], [0.05, -0.00995], [0.045, -0.00995], [0.045, -0.01], [-0.05, -0.01],
    ];
    const NO_LIP: [[f64; 2]; 4] = [[-0.05, -0.02], [0.05, -0.02], [0.05, -0.01], [-0.05, -0.01]];
    // The end face's outline slants from the floor's far end up to the left.
    const SLANT: [[f64; 2]; 5] = [[-0.05, -0.02], [0.05, -0.02], [0.05, -0.01], [0.0, -0.01], [-0.05, 0.04]];
    for (what, section, end) in [("no lip", &NO_LIP[..], false), ("lip", &LIP[..], false), ("slant, clear", &SLANT[..], true)] {
        let base = move |[x, y]: [f64; 2]| {
            pncad::document::Node::Profile(ProfileProgram {
                loops: vec![pncad::document::LoopProgram::polygon(section.iter().map(|&[a, b]| (x + a, y + b)).collect::<Vec<_>>()).expect("finite").into()],
                ids: Vec::new(),
                on: None,
            })
        };
        let mut s = Scene::of([&base, &|at| block_section(at, 2.0 * HALF[R])]);
        let mut t = s.editor();
        let floor = target_face(&s, REAR, -0.01);
        s.give(&mut t, vec![s.face(R, FRONT), floor]);
        assert!(s.offered(&mut t));
        for x in if end { vec![0.025, -0.01] } else { vec![0.0] } {
            let mut t = t.clone();
            for (coord, _) in values(&s, &t) {
                if coord == Coord::slide(pncad::document::TargetAxis::X) {
                    t.type_value(coord, len(MATING_AT[L] + x - MATING_AT[R]));
                }
            }
            let slid = s.offered(&mut t);
            let picks = if end { faces(&s, UP, UP) } else { vec![s.face(R, X), target_face(&s, X, MATING_AT[L] + 0.05)] };
            s.give(&mut t, picks);
            let ok = s.offered(&mut t);
            eprintln!("t5 {what} at {x}: lands {ok} {}", rows(&t));
            for _ in 0..(usize::from(ok) + usize::from(slid)) {
                s.session.perform(SessionOp::Undo);
                s.session.pump();
            }
        }
    }
}
