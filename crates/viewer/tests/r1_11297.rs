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
                    .expect("finite"),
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
                .expect("finite"),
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
        let Some(_) = pncad::document::SolvedPoses::of(doc, ev).relative_map(s.copies[R]) else {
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
        .expect("finite");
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
                .expect("finite");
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
                .expect("finite"),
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
    .expect("finite");
    let out = s.session.perform(SessionOp::EditSteps {
        node: profile,
        ids: base.kept_in_place(),
        base,
        loops: vec![lean],
    });
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    s.session.pump();
}
