//! Probes of PR 11086, the reviewer's.
#![allow(clippy::unwrap_used, clippy::print_stderr)]
use super::*;
use pncad::document::{Doc, LoopProgram, Placed as P, ProfileProgram, TargetAxis, VarId};
use viewer::nodes::PickedEntity as _;
use viewer::placement::Offered;
use viewer::session::Hovered;

type Def = PoseDef<Operand, Formula>;
fn pose(def: Def) -> RoleRead<Operand> {
    RoleRead::plain(Operand::Pose(Box::new(def)))
}
fn flipped(of: RoleRead<Operand>) -> RoleRead<Operand> {
    pose(PoseDef::Flip { pose: of })
}
fn sel(scene: &Scene, body: usize, name: StableName) -> Operand {
    let copy = scene.copies[body];
    let doc = scene.session.committed_doc();
    if body == RIGHT {
        let copied = viewer::world::copy_source(doc, copy, 0).expect("a source");
        Operand::select(Operand::Var(copied.var), vec![name])
    } else {
        Operand::select(Operand::Node(copy), vec![name])
    }
}
fn flag(scene: &Scene, body: usize, dir: [f64; 3], z: f64) -> RoleRead<Operand> {
    let half = SIDE[body] / 2.0;
    pose(PoseDef::Flag {
        face: sel(scene, body, scene.face_named(body, dir)),
        edge: sel(scene, body, scene.edge_named(body, [0.0, -half, z], X)),
    })
}
fn plane(scene: &Scene, body: usize, dir: [f64; 3]) -> RoleRead<Operand> {
    pose(PoseDef::Plane {
        face: sel(scene, body, scene.face_named(body, dir)),
    })
}
fn cut(a: RoleRead<Operand>, b: RoleRead<Operand>) -> RoleRead<Operand> {
    pose(PoseDef::Cut { pose: a, by: b })
}
fn feet(scene: &Scene) -> String {
    let (f, h) = (
        scene.at([0.0, -HALF, 0.0]),
        scene.at([0.0, -HALF, MATING_HEIGHT[RIGHT]]),
    );
    format!("foot {:.4?} head {:.4?}", f, h)
}

/// Reopened with no change, and with a value typed: the mate as it was.
fn unchanged(scene: &mut Scene, said: &str) {
    let before = scene.bundle();
    let tool = scene.editor();
    let (doc, ev) = scene.session.landed_pair().expect("landed");
    match tool.proposal(doc, ev, scene.session.tol()) {
        Ok(p) => eprintln!(
            "{said}: unchanged {} values {} | {}",
            p.bundle == before,
            p.values.len(),
            feet(scene)
        ),
        Err(e) => eprintln!("{said}: REFUSED {e}"),
    }
}

#[test]
fn p1_a_side_picked_again_on_a_mate_whose_copys_side_was_flipped() {
    for both in [false, true] {
        for (side, body, dir, z) in [("to", LEFT, UP, TOP), ("on", RIGHT, DOWN, 0.0)] {
            let mut scene = Scene::blocks();
            let on = flipped(flag(&scene, RIGHT, DOWN, 0.0));
            let mut to = flag(&scene, LEFT, UP, TOP);
            if both {
                to = flipped(to);
            }
            scene.write(Mate {
                on,
                to,
                sensed: None,
            });
            let was = feet(&scene);
            unchanged(&mut scene, "p1");
            let mut tool = scene.editor();
            let flip0 = tool.rows()[0].flip();
            tool.focus(0);
            let picks = vec![scene.face(body, dir), scene.front_edge(body, z)];
            scene.give(&mut tool, picks);
            let flip = tool.rows()[0].flip();
            let ok = scene.offered(&mut tool);
            eprintln!(
                "p1 both={both} repick {side}: flip {flip0}->{flip} landed {ok} {:?}\n   was {was}\n   now {}",
                tool.pending().map(ToString::to_string),
                feet(&scene)
            );
        }
    }
}

#[test]
fn p2_a_named_pose_is_kept_and_takes_an_offset() {
    for what in ["flag", "cut", "plane-in-cut", "plane", "pivot"] {
        let mut scene = Scene::blocks();
        let (on, to, sensed) = match what {
            "flag" => (
                flipped(flag(&scene, RIGHT, DOWN, 0.0)),
                flag(&scene, LEFT, UP, TOP),
                None,
            ),
            "cut" => (
                flipped(flag(&scene, RIGHT, DOWN, 0.0)),
                cut(plane(&scene, LEFT, UP), plane(&scene, LEFT, FRONT)),
                None,
            ),
            "plane-in-cut" => (
                flipped(flag(&scene, RIGHT, DOWN, 0.0)),
                cut(plane(&scene, LEFT, UP), plane(&scene, LEFT, FRONT)),
                None,
            ),
            "plane" => (
                plane(&scene, RIGHT, DOWN),
                plane(&scene, LEFT, UP),
                Some(MateSense::Opposed),
            ),
            _ => {
                let at = |s: &Scene, b: usize, d, z| {
                    pose(PoseDef::PivotAt {
                        face: sel(s, b, s.face_named(b, d)),
                        vertex: sel(s, b, s.corner_named(b, [-SIDE[b] / 2.0, -SIDE[b] / 2.0, z])),
                    })
                };
                (
                    at(&scene, RIGHT, DOWN, 0.0),
                    at(&scene, LEFT, UP, TOP),
                    Some(MateSense::Opposed),
                )
            }
        };
        let sensed = sensed.map(|sense| Sensed {
            sense,
            orient: pncad::document::Orientation::IDENTITY,
        });
        scene.write(Mate { on, to, sensed });
        let raw: Vec<_> = scene.bundle();
        let to = &raw.iter().find_map(Constraint::mate).unwrap().to.read;
        let Operand::Var(mut var) = to.clone() else {
            panic!("{to:?}")
        };
        let doc = scene.session.committed_doc();
        if what == "plane-in-cut" {
            let Some(PoseDef::Cut { pose, .. }) = doc.var(var).and_then(|v| match v.def() {
                pncad::document::VarDef::Pose(d) => Some(d),
                _ => None,
            }) else {
                panic!()
            };
            var = pose.read;
        }
        let out = scene.session.perform(SessionOp::RenameVar {
            var,
            name: Some(pncad::document::VarName::new("seat").unwrap()),
        });
        eprintln!(
            "p2 {what}: rename refused {:?}",
            out.refusal.map(|r| r.to_string())
        );
        scene.session.pump();
        unchanged(&mut scene, what);
        let mut tool = scene.editor();
        eprintln!("   says {:?}", tool.pairs(0).len());
        tool.set_offset(0, Some(len(0.003)));
        let ok = scene.offered(&mut tool);
        eprintln!(
            "p2 {what}: offset landed {ok}: {:?} {}",
            tool.pending().map(ToString::to_string),
            feet(&scene)
        );
        // The sense, on a named side.
        let mut tool = scene.editor();
        let f = tool.rows()[0].flip();
        tool.set_sense(0, !f);
        let ok = scene.offered(&mut tool);
        eprintln!(
            "p2 {what}: turned landed {ok}: {:?} {}",
            tool.pending().map(ToString::to_string),
            feet(&scene)
        );
        // One seat of the named side picked again.
        let mut tool = scene.editor();
        tool.focus(0);
        let picks = vec![scene.face(LEFT, UP)];
        scene.give(&mut tool, picks);
        let ok = scene.offered(&mut tool);
        eprintln!(
            "p2 {what}: face again landed {ok}: {:?} {}",
            tool.pending().map(ToString::to_string),
            feet(&scene)
        );
    }
}

#[test]
fn p3_spellings_written_again() {
    let x_side = |s: &Scene, b: usize, d| plane(s, b, [d, 0.0, 0.0]);
    let cases: Vec<(
        &str,
        Box<dyn Fn(&Scene) -> (RoleRead<Operand>, RoleRead<Operand>)>,
    )> = vec![
        (
            "flip in the cut's first",
            Box::new(|s| {
                (
                    flag(s, RIGHT, DOWN, 0.0),
                    cut(flipped(plane(s, LEFT, UP)), plane(s, LEFT, FRONT)),
                )
            }),
        ),
        (
            "flip in the cut's second",
            Box::new(|s| {
                (
                    flipped(flag(s, RIGHT, DOWN, 0.0)),
                    cut(plane(s, LEFT, UP), flipped(plane(s, LEFT, FRONT))),
                )
            }),
        ),
        (
            "flips everywhere",
            Box::new(|s| {
                (
                    flipped(cut(flipped(plane(s, RIGHT, DOWN)), plane(s, RIGHT, FRONT))),
                    flipped(cut(
                        flipped(plane(s, LEFT, UP)),
                        flipped(plane(s, LEFT, FRONT)),
                    )),
                )
            }),
        ),
        (
            "cut off a flag's plane",
            Box::new(move |s| {
                let f = flag(s, LEFT, UP, TOP);
                let pl = RoleRead::through(f.read, pncad::document::pose::PoseRole::Plane);
                (
                    flipped(flag(s, RIGHT, DOWN, 0.0)),
                    cut(pl, x_side(s, LEFT, 1.0)),
                )
            }),
        ),
        (
            "a cut's plane cut",
            Box::new(move |s| {
                let c = cut(plane(s, LEFT, UP), plane(s, LEFT, FRONT));
                let pl = RoleRead::through(c.read, pncad::document::pose::PoseRole::Plane);
                (
                    flipped(flag(s, RIGHT, DOWN, 0.0)),
                    cut(pl, x_side(s, LEFT, 1.0)),
                )
            }),
        ),
    ];
    for (said, sides) in cases {
        let mut scene = Scene::blocks();
        let (on, to) = sides(&scene);
        scene.write(Mate {
            on,
            to,
            sensed: None,
        });
        unchanged(&mut scene, said);
        let was = feet(&scene);
        // an offset on and off, a sense on and off, one landing apart
        let (first, _) = scene.one_mate();
        for step in 0..2 {
            let mut tool = scene.editor();
            tool.set_offset(0, (step == 0).then(|| len(0.003)));
            let ok = scene.offered(&mut tool);
            eprintln!(
                "   offset step {step} {ok} {:?} row says {:?} {}",
                tool.pending().map(ToString::to_string),
                scene.editor().rows()[0].offset().is_some(),
                feet(&scene)
            );
        }
        eprintln!(
            "   offset round trip same mate: {}",
            scene.one_mate().0 == first
        );
        for step in 0..2 {
            let mut tool = scene.editor();
            let f = tool.rows()[0].flip();
            tool.set_sense(0, !f);
            let ok = scene.offered(&mut tool);
            eprintln!(
                "   sense step {step} {f}->{} {ok} {:?} {}",
                !f,
                tool.pending().map(ToString::to_string),
                feet(&scene)
            );
        }
        eprintln!(
            "   sense round trip same mate: {} was {was}",
            scene.one_mate().0 == first
        );
    }
}

fn faces_edges_of(scene: &Scene, node: RecipeNodeId, body: u32) -> Vec<MatePick> {
    let (_, ev) = scene.session.landed_pair().expect("landed");
    let var =
        viewer::marks::named_at(ev, viewer::nodes::DrawnBody::new(node, body)).expect("drawn");
    let mut out: Vec<MatePick> = Vec::new();
    for name in pncad::select::all_faces(ev, var) {
        out.push(FaceSelection { name, node, body }.into());
    }
    for name in pncad::select::all_edges(ev, var) {
        out.push(EdgeSelection { name, node, body }.into());
    }
    for name in pncad::select::all_vertices(ev, var) {
        out.push(VertexSelection { name, node, body }.into());
    }
    out
}

fn over(pick: &MatePick) -> Hovered {
    match pick.clone() {
        MatePick::Face(f) => Hovered::Face(f),
        MatePick::Edge(e) => Hovered::Edge(e),
        MatePick::Vertex(v) => Hovered::Vertex(v),
    }
}

/// Every sequence of three picks over both copies: what hover offers is lit
/// after the click.
#[test]
fn p10_hover_is_the_click_for_every_pick_of_a_sequence() {
    let scene = Scene::blocks();
    let mut picks = faces_edges_of(&scene, scene.copies[LEFT], 0);
    picks.extend(faces_edges_of(&scene, scene.copies[RIGHT], 0));
    // Thinned.
    let some: Vec<_> = picks.iter().step_by(4).cloned().collect();
    let landed = scene.session.landed_pair();
    let doc = scene.session.committed_doc();
    let (mut n, mut bad) = (0, 0);
    for kind in [
        VarKind::Flag,
        VarKind::Pivot,
        VarKind::Frame,
        VarKind::Plane,
    ] {
        for a in &some {
            for b in &some {
                let mut two = scene.editor();
                two.add_mate(kind);
                two.pick_drawn(doc, landed, a.clone());
                two.pick_drawn(doc, landed, b.clone());
                for c in &picks {
                    let offered = two.offered(landed, &over(c));
                    let mut after = two.clone();
                    after.pick_drawn(doc, landed, c.clone());
                    after.reconcile(doc, landed.unwrap());
                    let lit = after.pairs(0);
                    n += 1;
                    if let Some(Offered::Seats(pair)) = &offered {
                        if !lit.contains(pair) {
                            bad += 1;
                            if bad < 8 {
                                eprintln!(
                                    "p10 {kind:?}: {a:?}\n {b:?}\n {c:?}\n offered {pair:?}\n lit {lit:?}"
                                );
                            }
                        }
                    }
                }
            }
        }
    }
    eprintln!("p10: {n} hovers, {bad} differ");
}

/// Families, tilted targets: every (face, edge/face/vertex) picks land, reopen, and each seat re-picked.
fn drive_target(scene: &mut Scene, node: RecipeNodeId, body: u32, said: &str) {
    let mut picks = faces_edges_of(scene, node, body);
    if said.starts_with("member") {
        picks.retain(|p| format!("{:?}", p.name()).contains(&format!(", {body})")));
        eprintln!(
            "{} of the member, as {:?}",
            picks.len(),
            picks.first().map(|p| format!("{:?}", p.name()))
        );
    }
    let (_, ev) = scene.session.landed_pair().expect("landed");
    let at = |p: &MatePick| {
        viewer::marks::named_at(ev, viewer::nodes::DrawnBody::new(node, body))
            .map(|v| (v, p.name().clone()))
            .unwrap()
    };
    let tol = scene.session.tol();
    let mut trio: Vec<(MatePick, MatePick, VarKind)> = Vec::new();
    for f in picks.iter().filter(|p| matches!(p, MatePick::Face(_))) {
        for kind in [VarKind::Flag, VarKind::Pivot] {
            for shape in 0..3 {
                let hit = picks.iter().find(|p| {
                    let ok = matches!(
                        (shape, p),
                        (0, MatePick::Face(_)) | (1, MatePick::Edge(_)) | (2, MatePick::Vertex(_))
                    );
                    let ((v1, n1), (v2, n2)) = (at(f), at(p));
                    ok && matches!(
                        pncad::select::entity_pose_beside(ev, [(v1, &n1), (v2, &n2)], kind, tol),
                        Ok(Ok(Some(_)))
                    )
                });
                if let Some(p) = hit {
                    trio.push((f.clone(), p.clone(), kind));
                }
            }
        }
    }
    eprintln!("{said}: {} pairs", trio.len());
    for (f, p, kind) in trio.into_iter().step_by(4) {
        let mut tool = scene.editor();
        for r in 0..tool.rows().len() {
            tool.strike(r, true);
        }
        tool.add_mate(kind);
        let on = match kind {
            VarKind::Flag => vec![scene.face(RIGHT, DOWN), scene.front_edge(RIGHT, 0.0)],
            _ => vec![scene.face(RIGHT, DOWN), scene.corner(RIGHT, 0.0)],
        };
        let mut all = on.clone();
        all.extend([f.clone(), p.clone()]);
        scene.give(&mut tool, all);
        let ok = scene.offered(&mut tool);
        eprint!(
            "{said} {kind:?} {:?}: landed {ok} {:?} ",
            p.entity(),
            tool.pending().map(ToString::to_string)
        );
        if !ok {
            eprintln!();
            continue;
        }
        // rests: the copy's bottom against the face
        let (_, ev) = scene.session.landed_pair().expect("landed");
        let v = viewer::marks::named_at(ev, viewer::nodes::DrawnBody::new(node, body)).unwrap();
        let Ok(Ok(Some(PoseValue::Plane { normal, offset }))) =
            pncad::select::entity_pose(ev, v, f.name(), VarKind::Plane, tol)
        else {
            panic!()
        };
        let at = |q| {
            let a = Point3::from_array(scene.at(q)) - Point3::origin();
            a.dot(normal.get()) - offset
        };
        eprint!(
            "foot {:.6} head {:.6} ",
            at([0.0, 0.0, 0.0]),
            at([0.0, 0.0, MATING_HEIGHT[RIGHT]])
        );
        unchanged(scene, said);
        let mate = scene.one_mate().0;
        for again in [vec![p.clone()], vec![on[1].clone()], vec![f, p], on] {
            let mut tool = scene.editor();
            tool.focus(0);
            scene.give(&mut tool, again.clone());
            let ok = scene.offered(&mut tool);
            let same = scene.one_mate().0 == mate;
            if !ok && tool.pending().is_some() || !same {
                eprintln!(
                    "   REPICK {} x {:?} on {}: landed {ok} {:?} same {same}",
                    again.len(),
                    again[0].entity(),
                    again[0].node(),
                    tool.pending().map(ToString::to_string)
                );
            }
        }
    }
}

#[test]
fn p4_a_tilted_target_a_member_and_a_copy_of_a_copy() {
    let tol = Tol::witness();
    let ang = viewer::test_support::ang;
    // tilted
    let mut scene = Scene::blocks();
    let place = |scene: &mut Scene, copy: usize, by: Vec<(Coord<Operand>, Formula)>| {
        let tool =
            PlacementEditor::edit(scene.session.committed_doc(), scene.copies[copy]).unwrap();
        let op = SessionOp::SetBundle {
            placement: scene.copies[copy],
            base: tool.door().unwrap().base.clone(),
            target: tool.target().unwrap().clone(),
            constraints: P::unmated(by).bundle().to_vec(),
        };
        let out = scene.session.perform(op);
        assert!(out.refusal.is_none(), "{:?}", out.refusal);
        scene.session.pump();
    };
    let tilt = || {
        vec![
            (Coord::slide(TargetAxis::X), len(0.01)),
            (Coord::slide(TargetAxis::Z), len(0.02)),
            (Coord::Spin(Some(TargetAxis::X)), ang(0.3)),
            (Coord::Spin(Some(TargetAxis::Y)), ang(-0.7)),
            (Coord::Spin(Some(TargetAxis::Z)), ang(1.1)),
        ]
    };
    place(&mut scene, LEFT, tilt());
    let node = scene.copies[LEFT];
    drive_target(&mut scene, node, 0, "tilted");
    // a member of a row
    for inner in [LEFT, RIGHT] {
        let mut scene = Scene::blocks();
        let doc = scene.session.committed_doc().clone();
        let of = scene.copies[inner];
        let (doc, row) = viewer::test_support::row_of_copies(
            &doc,
            Operand::Node(of),
            3,
            (TargetAxis::Y, 0.06),
            tol,
        );
        scene.session = DocSession::inline(doc, tol);
        scene.session.pump();
        if inner == LEFT {
            drive_target(&mut scene, row, 1, "member of left's row");
            // a row of the row's member... and a copy of a member
        } else {
            // The row is of the copy being placed: its members move with it. The row edited itself.
            scene.copies[RIGHT] = row;
            let node = scene.copies[LEFT];
            for p in ["right's row placed"] {
                eprintln!("{p} {:?}", scene.editor().rows().len());
            }
            let picks: Vec<MatePick> = vec![
                FaceSelection {
                    name: member_name(&scene, row, 1, DOWN),
                    node: row,
                    body: 1,
                }
                .into(),
            ];
            let mut tool = scene.editor();
            tool.add_mate(VarKind::Flag);
            scene.give(&mut tool, picks);
            eprintln!(
                "   row {:?} side on seats {:?} pend {:?}",
                tool.rows().len(),
                tool.pairs(0).len(),
                tool.pending().map(ToString::to_string)
            );
            let _ = node;
        }
    }
    // a copy of a copy
    let mut scene = Scene::blocks();
    let doc = scene.session.committed_doc().clone();
    let (doc, copy) =
        viewer::test_support::placed_read(&doc, Operand::Node(scene.copies[LEFT]), tol);
    scene.session = DocSession::inline(doc, tol);
    scene.session.pump();
    let old = scene.copies[LEFT];
    scene.copies[LEFT] = copy;
    place(&mut scene, LEFT, tilt());
    scene.copies[LEFT] = old;
    drive_target(&mut scene, copy, 0, "copy of a copy");
}

fn member_name(scene: &Scene, node: RecipeNodeId, body: u32, dir: [f64; 3]) -> StableName {
    let (_, ev) = scene.session.landed_pair().expect("landed");
    let var = viewer::marks::named_at(ev, viewer::nodes::DrawnBody::new(node, body)).unwrap();
    pncad::select::all_faces(ev, var).into_iter().find(|name| matches!(pncad::select::entity_pose(ev, var, name, VarKind::Plane, scene.session.tol()), Ok(Ok(Some(PoseValue::Plane { normal, .. }))) if (normal.get() - Vec3::from_array(dir)).norm() < 1e-9)).unwrap()
}

/// A step: the block seated on its tread against its riser.
#[test]
fn p5_a_second_face_that_the_part_should_stand_against() {
    for by_edge in [false, true] {
        let l = |_: [f64; 2]| -> AuthoredNode {
            Node::Profile(crate::fixture::desc(vec![vec![
                (0.0, 0.0),
                (0.06, 0.0),
                (0.06, 0.02),
                (0.03, 0.02),
                (0.03, 0.06),
                (0.0, 0.06),
            ]]))
        };
        let mut scene = Scene::of([&l, &|at| block_section(at, SIDE[RIGHT])]);
        let find = |scene: &Scene, dir: [f64; 3], c: f64| {
            let (_, ev) = scene.session.landed_pair().unwrap();
            let node = scene.bodies[LEFT];
            let name = pncad::select::all_faces(ev, node).into_iter().find(|n| matches!(pncad::select::entity_pose(ev, node, n, VarKind::Plane, scene.session.tol()), Ok(Ok(Some(PoseValue::Plane { normal, offset }))) if (normal.get() - Vec3::from_array(dir)).norm() < 1e-9 && (offset - c).abs() < 1e-9)).unwrap();
            let p: MatePick = FaceSelection {
                name,
                node: scene.copies[LEFT],
                body: 0,
            }
            .into();
            p
        };
        let (tread, riser) = (find(&scene, [0.0, 1.0, 0.0], 0.02), find(&scene, X, 0.03));
        let back = scene.face(RIGHT, [-1.0, 0.0, 0.0]);
        let mut picks = vec![scene.face(RIGHT, DOWN), back, tread];
        if by_edge {
            picks[1] = scene.edge(
                RIGHT,
                scene.edge_named(RIGHT, [-HALF, 0.0, 0.0], [0.0, 1.0, 0.0]),
            );
            picks.push(scene.edge(LEFT, scene.edge_named(LEFT, [0.03, 0.02, 0.0], UP)));
        } else {
            picks.push(riser);
        }
        let mut tool = scene.picked(VarKind::Flag, picks);
        let ok = scene.offered(&mut tool);
        eprintln!(
            "p5 edge={by_edge} landed {ok} {:?}: block x {:.3} .. {:.3} (riser fills x<0.03 above y 0.02) y {:.3}",
            tool.pending().map(ToString::to_string),
            scene.at([-HALF, 0.0, 0.01])[0],
            scene.at([HALF, 0.0, 0.01])[0],
            scene.at([0.0, 0.0, 0.01])[1]
        );
    }
}

fn bolt_and_plate() -> Scene {
    bolt_headed(false, 0.0)
}

/// The bolt revolved about its axis read one way or the other, off to a side.
fn bolt_headed(down: bool, x: f64) -> Scene {
    let turn = Formula::turn_over(4).unwrap();
    let turn = if down {
        Formula::neg(turn).unwrap()
    } else {
        turn
    };
    let tol = Tol::witness();
    let mut doc: Doc<ProfileProgram> = Doc::empty_derived("bolt", tol);
    let mut bodies = [RecipeNodeId::WORLD; 2];
    let mut copies = bodies;
    let plate = Node::Profile(ProfileProgram {
        loops: vec![
            viewer::test_support::rectangle_loop([-0.025, -0.025], 0.05, 0.05),
            LoopProgram::circle(0.0, 0.0, 0.004).unwrap(),
        ],
        ids: Vec::new(),
        on: None,
    });
    let (d, p) = viewer::test_support::inserted(&doc, plate, tol);
    let (d, b) = viewer::test_support::inserted(
        &d,
        Node::Extrude {
            profile: p.into(),
            distance: len(0.01),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let (d, c) = viewer::test_support::placed(&d, b, tol);
    (doc, bodies[0], copies[0]) = (d, b, c);
    // The head drawn at the foot, the shank up from it.
    let half = Node::Profile(crate::fixture::desc(vec![vec![
        (0.0 + x, 0.0),
        (0.008 + x, 0.0),
        (0.008 + x, 0.005),
        (0.004 + x, 0.005),
        (0.004 + x, 0.025),
        (0.0 + x, 0.025),
    ]]));
    let (d, p) = viewer::test_support::inserted(&doc, half, tol);
    let (d, b) = viewer::test_support::inserted(
        &d,
        crate::fixture::revolve_about(p, (x, 0.0), turn, Formula::turn_over(1).unwrap()),
        tol,
    );
    let (d, c) = viewer::test_support::placed_read(&d, Operand::output(b, 0), tol);
    (doc, bodies[1], copies[1]) = (d, b, c);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    Scene {
        session,
        bodies,
        copies,
    }
}

#[test]
fn p6_a_bolt_by_its_rim() {
    let scene0 = bolt_and_plate();
    let rims = |scene: &Scene, body: usize| -> Vec<(MatePick, String)> {
        let (_, ev) = scene.session.landed_pair().unwrap();
        let of = viewer::marks::named_at(ev, viewer::nodes::DrawnBody::new(scene.copies[body], 0))
            .unwrap();
        pncad::select::all_edges(ev, of)
            .into_iter()
            .filter_map(|name| {
                match pncad::select::entity_pose(ev, of, &name, VarKind::Pivot, scene.session.tol())
                {
                    Ok(Ok(Some(PoseValue::Pivot { point, dir }))) => Some((
                        scene.edge(body, name),
                        format!(
                            "at ({:.3},{:.3},{:.3}) dir ({:.0},{:.0},{:.0})",
                            point.x,
                            point.y,
                            point.z,
                            dir.get().x,
                            dir.get().y,
                            dir.get().z
                        ),
                    )),
                    _ => None,
                }
            })
            .collect()
    };
    for (_, s) in rims(&scene0, LEFT) {
        eprintln!("plate rim {s}");
    }
    for (_, s) in rims(&scene0, RIGHT) {
        eprintln!("bolt rim {s}");
    }
    for kind in [VarKind::Axis, VarKind::Pivot] {
        for i in 0..rims(&scene0, LEFT).len() {
            for j in 0..rims(&scene0, RIGHT).len() {
                let mut scene = bolt_and_plate();
                let (l, ls) = rims(&scene, LEFT)[i].clone();
                let (r, rs) = rims(&scene, RIGHT)[j].clone();
                let mut tool = scene.picked(kind, vec![r, l]);
                let flip = tool.rows()[0].flip();
                let ok = scene.offered(&mut tool);
                let at = |y: f64| {
                    let p = scene.stands().transform_point(Point3::new(0.0, y, 0.0));
                    format!("({:.3},{:.3},{:.3})", p.x, p.y, p.z)
                };
                eprintln!(
                    "{kind:?} plate rim {ls} | bolt {rs}: flip {flip} landed {ok}: head top {} underhead {} tip {}",
                    at(0.0),
                    at(0.005),
                    at(0.025)
                );
            }
        }
    }
}

/// The documents the panel is driven over.
#[test]
fn p7_saved_for_the_driver() {
    let Ok(dir) = std::env::var("REVIEW_OUT") else {
        return;
    };
    for (name, mut scene) in [
        ("blocks", Scene::blocks()),
        ("bolt", bolt_and_plate()),
        ("tubes", Scene::tubes()),
        ("bolt-up", bolt_headed(false, 0.05)),
        ("bolt-down", bolt_headed(true, 0.05)),
    ] {
        std::fs::create_dir_all(std::path::Path::new(&dir).join(name)).unwrap();
        let saved = scene.session.perform(SessionOp::Save(
            std::path::Path::new(&dir).join(name).join("doc.pncad"),
        ));
        assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
    }
}

/// Undo midway, a first pick changed, a third face, another part's.
#[test]
fn p8_states_midway() {
    let mut scene = Scene::blocks();
    let before = scene.bundle();
    // Wrong first face, then the right one: it is taken for the line.
    let mut tool = scene.picked(
        VarKind::Flag,
        vec![scene.face(RIGHT, FRONT), scene.face(RIGHT, DOWN)],
    );
    let more = vec![scene.face(LEFT, UP), scene.front_edge(LEFT, TOP)];
    scene.give(&mut tool, more);
    let ok = scene.offered(&mut tool);
    eprintln!(
        "p8 a misclicked first face: landed {ok} {:?} {}",
        tool.pending().map(ToString::to_string),
        feet(&scene)
    );
    let was = scene.session.perform(SessionOp::Undo);
    scene.session.pump();
    let ev = tool.reconcile(
        scene.session.committed_doc(),
        scene.session.landed_pair().unwrap(),
    );
    eprintln!(
        "p8 undone {:?} events {:?} rows {} bundle back {}",
        was.refusal,
        ev.len(),
        tool.rows().len(),
        scene.bundle() == before
    );
    let ok = scene.offered(&mut tool);
    eprintln!(
        "p8 offered after undo: {ok} {:?} bundle still {}",
        tool.pending().map(ToString::to_string),
        scene.bundle() == before
    );

    // Opened pivot: flat face each, then one side turned to a rim, the sense follows what is read.
    let mut tool = scene.picked(
        VarKind::Pivot,
        vec![
            scene.face(RIGHT, DOWN),
            scene.corner(RIGHT, 0.0),
            scene.face(LEFT, UP),
        ],
    );
    eprintln!("p8 pivot half picked: flip {}", tool.rows()[0].flip());
    let c = vec![scene.face(LEFT, FRONT)];
    scene.give(&mut tool, c);
    let c = vec![scene.corner(LEFT, TOP)];
    scene.give(&mut tool, c);
    let ok = scene.offered(&mut tool);
    eprintln!(
        "p8 pivot face replaced: landed {ok} {:?} {}",
        tool.pending().map(ToString::to_string),
        feet(&scene)
    );
    // The second plate's edge beside the first's face.
    let _ = VarId::WORLD;
}

/// What is drawn against what the landed definition evaluates to.
#[test]
fn p9_the_drawn_pose_is_the_landed_one() {
    let tol = Tol::witness();
    let ang = viewer::test_support::ang;
    for tilt in [false, true] {
        for bolt in [false, true] {
            let mut scene = if bolt {
                bolt_and_plate()
            } else {
                Scene::blocks()
            };
            if tilt {
                let by = vec![
                    (Coord::slide(TargetAxis::X), len(0.01)),
                    (Coord::slide(TargetAxis::Z), len(0.02)),
                    (Coord::Spin(Some(TargetAxis::X)), ang(0.3)),
                    (Coord::Spin(Some(TargetAxis::Y)), ang(-0.7)),
                    (Coord::Spin(Some(TargetAxis::Z)), ang(1.1)),
                ];
                let tool = PlacementEditor::edit(scene.session.committed_doc(), scene.copies[LEFT])
                    .unwrap();
                let op = SessionOp::SetBundle {
                    placement: scene.copies[LEFT],
                    base: tool.door().unwrap().base.clone(),
                    target: tool.target().unwrap().clone(),
                    constraints: P::unmated(by).bundle().to_vec(),
                };
                assert!(scene.session.perform(op).refusal.is_none());
                scene.session.pump();
            }
            let node = scene.copies[LEFT];
            let picks = faces_edges_of(&scene, node, 0);
            let (mut same, mut off, mut both, mut split) = (0, 0.0_f64, 0, 0);
            for f in picks.iter().filter(|p| matches!(p, MatePick::Face(_))) {
                for p in &picks {
                    let kind = if matches!(p, MatePick::Vertex(_)) {
                        VarKind::Pivot
                    } else {
                        VarKind::Flag
                    };
                    let read =
                        |x: &MatePick| Operand::select(Operand::Node(node), vec![x.name().clone()]);
                    let pl = |x: &MatePick| pose(PoseDef::Plane { face: read(x) });
                    let def = match p {
                        MatePick::Vertex(_) => PoseDef::PivotAt {
                            face: read(f),
                            vertex: read(p),
                        },
                        MatePick::Edge(_) => PoseDef::Flag {
                            face: read(f),
                            edge: read(p),
                        },
                        MatePick::Face(_) => PoseDef::Cut {
                            pose: pl(f),
                            by: pl(p),
                        },
                    };
                    let (doc, ev) = scene.session.landed_pair().unwrap();
                    let at = viewer::marks::named_at(ev, viewer::nodes::DrawnBody::new(node, 0))
                        .unwrap();
                    let got = pncad::select::entity_pose_beside(
                        ev,
                        [(at, f.name()), (at, p.name())],
                        kind,
                        tol,
                    )
                    .unwrap();
                    let want = evaluated(doc, ev, def, tol);
                    match (got, want) {
                        (Ok(Some(a)), Ok(b)) => {
                            same += 1;
                            off = off.max(apart(&a, &b));
                        }
                        (Err(a), Err(b)) => {
                            both += 1;
                            if a.to_string() != b {
                                split += 1;
                                if split < 4 {
                                    eprintln!("  says differ: beside `{a}`\n     evaluator `{b}`");
                                }
                            }
                        }
                        (a, b) => {
                            eprintln!("  SPLIT {:?} {:?}: {a:?} against {b:?}", f.name(), p.name())
                        }
                    }
                }
            }
            eprintln!(
                "p9 tilt={tilt} bolt={bolt}: {same} poses agree to {off:e}, {both} refused by both, {split} in other words"
            );
        }
    }
}

fn evaluated(
    doc: &Doc<ProfileProgram>,
    _ev: &pncad::document::Evaluation<f64>,
    def: Def,
    tol: Tol,
) -> Result<PoseValue<f64>, String> {
    let kind = match def {
        PoseDef::PivotAt { .. } => VarKind::Pivot,
        _ => VarKind::Flag,
    };
    // Bound by a box of the space: a split's plane, or a frame's axis.
    let node = doc
        .ids()
        .into_iter()
        .find(|&id| matches!(doc.node(id), Some(Node::Place { .. })))
        .unwrap();
    let role = pncad::document::pose::PoseRole::Plane;
    let tool = if kind == VarKind::Flag {
        RoleRead::through(Operand::Pose(Box::new(def)), role)
    } else {
        // A plane cut across the pivot's axis is none; read its axis as a frame's.
        let PoseDef::PivotAt { ref face, .. } = def else {
            panic!()
        };
        let other = Operand::Pose(Box::new(PoseDef::Plane { face: face.clone() }));
        let slid = PoseDef::Slide {
            pose: RoleRead::plain(other),
            along: RoleRead::through(
                Operand::Pose(Box::new(def)),
                pncad::document::pose::PoseRole::Axis,
            ),
            by: len(0.0001),
        };
        RoleRead::plain(Operand::Pose(Box::new(slid)))
    };
    let made = editor_core::apply(
        doc,
        &editor_core::DocEdit::InsertNode {
            node: Box::new(Node::Split {
                target: Operand::Node(node).into(),
                tool,
            }),
            fresh: vec![],
        },
        tol,
    )
    .map_err(|e| format!("door {e:?}"))?;
    let ev = editor_core::test_support::evaluate::<f64>(
        &made.doc,
        None,
        &editor_core::CancelToken::new(),
        &editor_core::EvalOptions::default(),
        tol,
    );
    let var = made
        .doc
        .vars()
        .iter()
        .filter(|(id, held)| held.kind() == kind && doc.var(**id).is_none())
        .map(|(&id, _)| id)
        .next()
        .ok_or("no var")?;
    editor_core::eval::bound_pose(
        &made.doc,
        &ev,
        editor_core::OperandSlot::Tool,
        RoleRead::plain(var),
        tol,
    )
    .map_err(|e| e.to_string())
}

fn apart(a: &PoseValue<f64>, b: &PoseValue<f64>) -> f64 {
    match (a, b) {
        (PoseValue::Flag(a), PoseValue::Flag(b)) => (a.line().foot() - b.line().foot())
            .norm()
            .max((a.line().dir().get() - b.line().dir().get()).norm())
            .max((a.frame().w().get() - b.frame().w().get()).norm()),
        (PoseValue::Pivot { point: p, dir: d }, PoseValue::Pivot { point: q, dir: e }) => {
            (*p - *q).norm().max((d.get() - e.get()).norm())
        }
        _ => f64::INFINITY,
    }
}

/// A frame loaded with its copy's side flipped, for comparison.
#[test]
fn p11_a_frames_flip_on_the_copys_side() {
    let mut scene = Scene::blocks();
    let frame = |s: &Scene, b: usize, z: f64| {
        let half = SIDE[b] / 2.0;
        pose(PoseDef::Through {
            axis: pose(PoseDef::Axis {
                of: sel(s, b, s.edge_named(b, [0.0, -half, z], X)),
            }),
            point: pose(PoseDef::Point {
                of: sel(s, b, s.corner_named(b, [-half, half, z])),
            }),
        })
    };
    let (on, to) = (flipped(frame(&scene, RIGHT, 0.0)), frame(&scene, LEFT, TOP));
    scene.write(Mate {
        on,
        to,
        sensed: None,
    });
    let was = feet(&scene);
    let mut tool = scene.editor();
    tool.focus(0);
    let half = SIDE[LEFT] / 2.0;
    let v: MatePick = VertexSelection {
        name: scene.corner_named(LEFT, [-half, half, TOP]),
        node: scene.copies[LEFT],
        body: 0,
    }
    .into();
    let picks = vec![scene.front_edge(LEFT, TOP), v];
    scene.give(&mut tool, picks);
    let ok = scene.offered(&mut tool);
    eprintln!(
        "p11 frame: landed {ok} {:?}\n was {was}\n now {}",
        tool.pending().map(ToString::to_string),
        feet(&scene)
    );
}

/// A tube on a tube, by whichever rims are clicked.
#[test]
fn p12_the_sense_a_rim_opens_in() {
    let rims = |scene: &Scene, body: usize, z: f64| -> Vec<(&'static str, MatePick)> {
        let (_, ev) = scene.session.landed_pair().unwrap();
        let of = scene.bodies[body];
        let mut out = Vec::new();
        for name in pncad::select::all_edges(ev, of) {
            let Ok(Ok(Some(PoseValue::Pivot { point, dir }))) =
                pncad::select::entity_pose(ev, of, &name, VarKind::Pivot, scene.session.tol())
            else {
                continue;
            };
            if (point.z - z).abs() > 1e-9 {
                continue;
            }
            let ends = pncad::select::boundary_corners(ev, of, &[], &name).unwrap();
            let r = ends
                .iter()
                .flat_map(|e| &e.ends)
                .map(|(_, at)| (at.x - MATING_AT[body]).hypot(at.y))
                .fold(0.0, f64::max);
            let which = if r > 0.009 { "outer" } else { "bore" };
            if out.iter().any(|(w, _)| *w == which) {
                continue;
            }
            eprintln!("  body {body} z {z} {which} runs {:+.0}", dir.get().z);
            out.push((which, scene.edge(body, name)));
        }
        out
    };
    for i in 0..2 {
        for j in 0..2 {
            let mut scene = Scene::tubes();
            let (r, l) = (
                rims(&scene, RIGHT, 0.0)[i].clone(),
                rims(&scene, LEFT, TOP)[j].clone(),
            );
            let mut tool = scene.picked(VarKind::Pivot, vec![r.1, l.1]);
            let flip = tool.rows()[0].flip();
            let ok = scene.offered(&mut tool);
            eprintln!(
                "p12 its foot's {} rim on the top's {} rim: turned {flip} landed {ok}: foot z {:.3}, head z {:.3} (the other fills 0 to {TOP})",
                r.0,
                l.0,
                scene.at([0.0; 3])[2],
                scene.at([0.0, 0.0, MATING_HEIGHT[RIGHT]])[2]
            );
        }
    }
}

/// A mate taken out and another picked on the opposite face.
#[test]
fn p13_a_mate_replaced_by_one_on_the_other_face() {
    for kind in [VarKind::Plane, VarKind::Flag] {
        let mut scene = Scene::blocks();
        let picks = |s: &Scene, up: bool| {
            let (dir, z) = if up { (UP, TOP) } else { (DOWN, 0.0) };
            let mut p = vec![s.face(RIGHT, DOWN)];
            if kind == VarKind::Flag {
                p.push(s.front_edge(RIGHT, 0.0));
            }
            p.push(s.face(LEFT, dir));
            if kind == VarKind::Flag {
                p.push(s.front_edge(LEFT, z));
            }
            p
        };
        let mut tool = scene.picked(kind, picks(&scene, true));
        scene.lands(&mut tool);
        eprintln!("p13 {kind:?} on the top: {}", feet(&scene));
        let mut tool = scene.editor();
        tool.strike(0, true);
        tool.add_mate(kind);
        let p = picks(&scene, false);
        scene.give(&mut tool, p);
        let ok = scene.offered(&mut tool);
        eprintln!(
            "p13 {kind:?} struck, then on the underside: {ok} {:?} {} (the plate fills z 0 to {TOP})",
            tool.pending().map(ToString::to_string),
            feet(&scene)
        );
    }
}

/// The bolt's under-head rim on the hole's top rim, its axis run each way.
#[test]
fn p14_a_bolt_whose_axis_runs_the_other_way() {
    for down in [false, true] {
        let mut scene = bolt_headed(down, 0.0);
        let rim = |scene: &Scene, body: usize, at: [f64; 3]| -> MatePick {
            let (_, ev) = scene.session.landed_pair().unwrap();
            let of =
                viewer::marks::named_at(ev, viewer::nodes::DrawnBody::new(scene.copies[body], 0))
                    .unwrap();
            let name = pncad::select::all_edges(ev, of).into_iter().find(|name| {
                let ends = pncad::select::boundary_corners(ev, of, &[], name).unwrap();
                let small = ends.iter().flat_map(|e| &e.ends).all(|(_, p)| ((p.x * p.x + p.y * p.y + p.z * p.z) - (at[1].powi(2) + at[2].powi(2) + 0.004f64.powi(2))).abs() < 1e-9);
                small && matches!(pncad::select::entity_pose(ev, of, name, VarKind::Pivot, scene.session.tol()), Ok(Ok(Some(PoseValue::Pivot { point, .. }))) if (point - Point3::from_array(at)).norm() < 1e-9)
            }).unwrap();
            scene.edge(body, name)
        };
        let picks = vec![
            rim(&scene, RIGHT, [0.0, 0.005, 0.0]),
            rim(&scene, LEFT, [0.0, 0.0, 0.01]),
        ];
        let mut tool = scene.picked(VarKind::Pivot, picks);
        let ok = scene.offered(&mut tool);
        let at = |y: f64| scene.stands().transform_point(Point3::new(0.0, y, 0.0)).z;
        eprintln!(
            "p14 axis reversed {down}: landed {ok}: head top z {:.3} under the head {:.3} tip {:.3} (the plate fills 0 to 0.01)",
            at(0.0),
            at(0.005),
            at(0.025)
        );
    }
}

/// Where the hole and the bolt are cut and joined by combines.
fn combined(cut_hole: bool, joined_bolt: bool, x: f64) -> Scene {
    use viewer::test_support::{inserted, placed_read, rectangle_loop};
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("combined", tol);
    let body = |doc: &Doc<ProfileProgram>, loops: Vec<LoopProgram<Formula>>, h: f64| {
        let (d, p) = inserted(doc, Node::Profile(ProfileProgram { loops, ids: Vec::new(), on: None }), tol);
        inserted(&d, Node::Extrude { profile: p.into(), distance: len(h), slide: pncad::document::straight() }, tol)
    };
    let disc = |x: f64, r| LoopProgram::circle(x, 0.0, r).unwrap();
    let square = rectangle_loop([-0.025, -0.025], 0.05, 0.05);
    let (doc, plate) = if cut_hole {
        let (d, slab) = body(&doc, vec![square], 0.01);
        let (d, drill) = body(&d, vec![disc(0.0, 0.004)], 0.03);
        let (d, drill) = crate::fixture::slid(d, slab, drill, [0.0, 0.0, -0.01]);
        inserted(&d, Node::Subtract { from: Operand::output(slab, 0).into(), tool: Operand::output(drill, 0).into() }, tol)
    } else {
        body(&doc, vec![square, disc(0.0, 0.004)], 0.01)
    };
    let (doc, on_plate) = placed_read(&doc, Operand::output(plate, 0), tol);
    let (doc, bolt) = if joined_bolt {
        let (d, head) = body(&doc, vec![disc(x, 0.008)], 0.005);
        let (d, shank) = body(&d, vec![disc(x, 0.004)], 0.022);
        let (d, shank) = crate::fixture::slid(d, head, shank, [0.0, 0.0, 0.003]);
        inserted(&d, Node::Union { members: pncad::document::Bodies::spelled(vec![Operand::output(head, 0).into(), Operand::output(shank, 0).into()]) }, tol)
    } else {
        // A pin: the shank alone, its foot's rim.
        body(&doc, vec![disc(x, 0.004)], 0.025)
    };
    let (doc, on_bolt) = placed_read(&doc, Operand::output(bolt, 0), tol);
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    Scene { session, bodies: [plate, bolt], copies: [on_plate, on_bolt] }
}

#[test]
fn p15_a_bolt_and_a_hole_made_by_combines() {
    for (cut_hole, joined) in [(false, true), (true, true), (true, false), (false, false)] {
        let mut scene = combined(cut_hole, joined, 0.0);
        let rim = |scene: &Scene, body: usize, z: f64| -> (MatePick, f64) {
            let (_, ev) = scene.session.landed_pair().unwrap();
            let of = viewer::marks::named_at(ev, viewer::nodes::DrawnBody::new(scene.copies[body], 0)).unwrap();
            pncad::select::all_edges(ev, of).into_iter().find_map(|name| {
                let Ok(Ok(Some(PoseValue::Pivot { point, dir }))) = pncad::select::entity_pose(ev, of, &name, VarKind::Pivot, scene.session.tol()) else { return None };
                let ends = pncad::select::boundary_corners(ev, of, &[], &name).unwrap();
                let r = ends.iter().flat_map(|e| &e.ends).map(|(_, p)| p.x.hypot(p.y)).fold(0.0, f64::max);
                ((point.z - z).abs() < 1e-9 && (r - 0.004).abs() < 1e-9).then(|| (scene.edge(body, name), dir.get().z))
            }).unwrap()
        };
        let seat = if joined { 0.005 } else { 0.0 };
        let ((b, bd), (h, hd)) = (rim(&scene, RIGHT, seat), rim(&scene, LEFT, 0.01));
        let mut tool = scene.picked(VarKind::Pivot, vec![b, h]);
        let ok = scene.offered(&mut tool);
        let at = |z: f64| scene.stands().transform_point(Point3::new(0.0, 0.0, z)).z;
        eprintln!("p15 hole cut {cut_hole} bolt joined {joined}: rims run {bd:+.0} and {hd:+.0}; landed {ok} {:?}; z of its foot {:.3} its seat {:.3} its tip {:.3} (the plate fills 0 to 0.01)", tool.pending().map(ToString::to_string), at(0.0), at(seat), at(0.025));
        if let Ok(dir) = std::env::var("REVIEW_OUT") {
            let mut scene = combined(cut_hole, joined, 0.05);
            let dir = std::path::Path::new(&dir).join(format!("combined-{cut_hole}-{joined}"));
            std::fs::create_dir_all(&dir).unwrap();
            let saved = scene.session.perform(SessionOp::Save(dir.join("doc.pncad")));
            assert!(saved.refusal.is_none(), "{:?}", saved.refusal);
        }
    }
}

/// A pick on another part midway, a part deleted midway, a re-click.
#[test]
fn p16_midway_with_a_third_part() {
    let tol = Tol::witness();
    let third = || {
        let scene = Scene::blocks();
        let doc = scene.session.committed_doc().clone();
        let (doc, copy) = viewer::test_support::placed_read(&doc, Operand::Node(scene.bodies[LEFT]), tol);
        let (bodies, copies) = (scene.bodies, scene.copies);
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let mut scene = Scene { session, bodies, copies };
        // The third stands apart.
        let tool = PlacementEditor::edit(scene.session.committed_doc(), copy).unwrap();
        let op = SessionOp::SetBundle { placement: copy, base: tool.door().unwrap().base.clone(), target: tool.target().unwrap().clone(), constraints: P::unmated(vec![(Coord::slide(TargetAxis::Y), len(0.07)), (Coord::slide(TargetAxis::Z), len(0.005))]).bundle().to_vec() };
        assert!(scene.session.perform(op).refusal.is_none());
        scene.session.pump();
        (scene, copy)
    };
    let on_third = |scene: &Scene, copy, dir| -> MatePick { FaceSelection { name: scene.face_named(LEFT, dir), node: copy, body: 0 }.into() };
    let run = |said: &str, scene: &mut Scene, tool: &mut PlacementEditor| {
        let ok = scene.offered(tool);
        eprintln!("p16 {said}: landed {ok} {:?} {}", tool.pending().map(ToString::to_string), feet(scene));
    };
    // A face on one part, the edge of another.
    let (mut scene, copy) = third();
    let e: MatePick = EdgeSelection { name: scene.edge_named(LEFT, [0.0, -SIDE[LEFT] / 2.0, TOP], X), node: copy, body: 0 }.into();
    let mut tool = scene.picked(VarKind::Flag, vec![scene.face(RIGHT, DOWN), scene.front_edge(RIGHT, 0.0), scene.face(LEFT, UP), e]);
    run("face here, edge on the third", &mut scene, &mut tool);
    let again = vec![scene.front_edge(LEFT, TOP)];
    scene.give(&mut tool, again);
    run("  then this part's edge", &mut scene, &mut tool);
    // Two faces, each of its own part: this one's top, the third's front.
    let (mut scene, copy) = third();
    let f = on_third(&scene, copy, FRONT);
    let mut tool = scene.picked(VarKind::Flag, vec![scene.face(RIGHT, DOWN), scene.front_edge(RIGHT, 0.0), scene.face(LEFT, UP), f]);
    run("this top cut by the third's front (its front is at y 0.045)", &mut scene, &mut tool);
    // A plane misclicked on the third: the right face then is its line.
    let (mut scene, copy) = third();
    let f = on_third(&scene, copy, UP);
    let mut tool = scene.picked(VarKind::Flag, vec![scene.face(RIGHT, DOWN), scene.front_edge(RIGHT, 0.0), f, scene.face(LEFT, UP)]);
    run("the wrong part's top, then the right one's", &mut scene, &mut tool);
    let again = vec![scene.front_edge(LEFT, TOP)];
    scene.give(&mut tool, again);
    run("  then its edge", &mut scene, &mut tool);
    // Deleted midway.
    let (mut scene, copy) = third();
    let f = on_third(&scene, copy, UP);
    let e: MatePick = EdgeSelection { name: scene.edge_named(LEFT, [0.0, -SIDE[LEFT] / 2.0, TOP], X), node: copy, body: 0 }.into();
    for picks in [vec![f.clone()], vec![f, e]] {
        let half = picks.len() == 1;
        let mut tool = scene.picked(VarKind::Flag, vec![scene.face(RIGHT, DOWN), scene.front_edge(RIGHT, 0.0)]);
        scene.give(&mut tool, picks);
        let mut dead = Scene { session: DocSession::inline(scene.session.committed_doc().clone(), tol), bodies: scene.bodies, copies: scene.copies };
        dead.session.pump();
        let out = dead.session.perform(SessionOp::DeleteNode { node: copy });
        dead.session.pump();
        let ev = tool.reconcile(dead.session.committed_doc(), dead.session.landed_pair().unwrap());
        eprintln!("p16 deleted, half {half}: {:?} events {:?}", out.refusal.map(|r| r.to_string()), ev.iter().map(|e| format!("{e:?}").chars().take(160).collect::<String>()).collect::<Vec<_>>());
        run("  offered then", &mut dead, &mut tool);
        let more = vec![dead.face(LEFT, UP), dead.front_edge(LEFT, TOP)];
        dead.give(&mut tool, more);
        run("  the plate's instead", &mut dead, &mut tool);
    }
    // The held face clicked again.
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(VarKind::Flag, vec![scene.face(RIGHT, DOWN), scene.front_edge(RIGHT, 0.0), scene.face(LEFT, UP), scene.face(LEFT, UP)]);
    run("the same face twice", &mut scene, &mut tool);
}

/// A face on one copy and the edge or the corner of another copy of the
/// same body: what the door answers, what hover offers, what the click makes.
#[test]
fn p17_two_copies_of_one_body() {
    let tol = Tol::witness();
    for (same_body, kind) in [(true, VarKind::Flag), (true, VarKind::Pivot), (false, VarKind::Flag)] {
        let scene = Scene::blocks();
        let doc = scene.session.committed_doc().clone();
        let of = scene.bodies[LEFT];
        let (doc, body) = if same_body { (doc, of) } else {
            let (d, p) = viewer::test_support::inserted(&doc, block_section([0.0, 0.0], SIDE[LEFT]), tol);
            viewer::test_support::inserted(&d, Node::Extrude { profile: p.into(), distance: len(MATING_HEIGHT[LEFT]), slide: pncad::document::straight() }, tol)
        };
        let (doc, copy) = viewer::test_support::placed_read(&doc, Operand::Node(body), tol);
        let (bodies, copies) = (scene.bodies, scene.copies);
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let mut scene = Scene { session, bodies, copies };
        let third = Scene { session: DocSession::inline(scene.session.committed_doc().clone(), tol), bodies: [body, bodies[RIGHT]], copies: [copy, copies[RIGHT]] };
        let mut third = third;
        third.session.pump();
        let beside = if kind == VarKind::Flag { third.front_edge(LEFT, TOP) } else { third.corner(LEFT, TOP) };
        let up = scene.face(LEFT, UP);
        let (_, ev) = scene.session.landed_pair().unwrap();
        let at = |p: &MatePick| viewer::marks::named_at(ev, p.on()).unwrap();
        let door = pncad::select::entity_pose_beside(ev, [(at(&up), up.name()), (at(&beside), beside.name())], kind, tol).unwrap();
        eprintln!("p17 same body {same_body} {kind:?}: the door {}", match &door { Ok(p) => format!("answers {}", p.is_some()), Err(e) => format!("refuses: {e}") });
        let on = if kind == VarKind::Flag { vec![scene.face(RIGHT, DOWN), scene.front_edge(RIGHT, 0.0), up] } else { vec![scene.face(RIGHT, DOWN), scene.corner(RIGHT, 0.0), up] };
        let mut tool = scene.picked(kind, on);
        let offered = tool.offered(scene.session.landed_pair(), &over(&beside));
        eprintln!("   hover offers {:?}", matches!(offered, Some(Offered::Seats(p)) if matches!(p.gives, Some(viewer::marks::Gives::Beside(..)))));
        scene.give(&mut tool, vec![beside]);
        let ok = scene.offered(&mut tool);
        eprintln!("   click: landed {ok} {:?}", tool.pending().map(ToString::to_string));
    }
}

/// Small fixed-seed generator.
struct Lcg(u64);
impl Lcg {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % n
    }
}

/// Random changes over a side of any spelling: what the row says, the
/// document read again, the drawing and where the copy stands agree.
#[test]
fn p18_the_row_the_document_and_the_picture_agree() {
    const DIRS: [[f64; 3]; 6] = [UP, DOWN, FRONT, [0.0, 1.0, 0.0], X, [-1.0, 0.0, 0.0]];
    let seed: u64 = std::env::var("REVIEW_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(1);
    let (mut landed, mut held, mut bad) = (0, 0, 0);
    let mut held_by = std::collections::BTreeMap::<String, usize>::new();
    for run in 0..18_u64 {
        let mut rng = Lcg(seed * 1000 + run);
        let mut scene = Scene::blocks();
        let named = rng.below(4) == 0;
        let spell = |s: &Scene, rng: &mut Lcg, b: usize, dir, z| {
            let mut said = String::new();
            let mut side = if rng.below(2) == 0 { flag(s, b, dir, z) } else {
                let mut first = plane(s, b, dir);
                if rng.below(3) == 0 { first = flipped(first); said.push_str("in-first "); }
                let mut second = plane(s, b, FRONT);
                if rng.below(4) == 0 { second = flipped(second); said.push_str("in-second "); }
                said.push_str("cut ");
                cut(first, second)
            };
            if rng.below(2) == 0 { side = flipped(side); said.push_str("outside "); }
            (side, said)
        };
        let (on, a) = spell(&scene, &mut rng, RIGHT, DOWN, 0.0);
        let (mut to, b) = spell(&scene, &mut rng, LEFT, UP, TOP);
        let slide = rng.below(3) == 0;
        if slide {
            to = pose(PoseDef::Slide { pose: to, along: RoleRead::through(plane(&scene, LEFT, UP).read, pncad::document::pose::PoseRole::Normal), by: len(0.002) });
        }
        let said = format!("run {run} on[{a}] to[{b}] slid {slide} named {named}");
        scene.write(Mate { on, to, sensed: None });
        if named {
            let raw = scene.bundle();
            let side = &raw.iter().find_map(Constraint::mate).unwrap().to.read;
            if let Operand::Var(var) = side.clone() {
                let out = scene.session.perform(SessionOp::RenameVar { var, name: Some(pncad::document::VarName::new("seat").unwrap()) });
                assert!(out.refusal.is_none());
                scene.session.pump();
            }
        }
        // The resting face of each side.
        let mut rest = [UP, DOWN];
        let mut trail = Vec::new();
        for _ in 0..8 {
            let mut tool = scene.editor();
            let before = (scene.stands(), rest, tool.rows()[0].flip());
            let op = rng.below(6);
            let body = rng.below(2);
            let mut keeps = false;
            match op {
                // The same face and an edge or a face beside it again.
                0 | 1 => {
                    let dir = if op == 0 { rest[body] } else { DIRS[rng.below(6)] };
                    let beside = loop { let d = DIRS[rng.below(6)]; if (0..3).all(|k| d[k] * dir[k] == 0.0) { break d; } };
                    tool.focus(0);
                    let face = scene.face(body, dir);
                    if tool.rows()[0].side(if body == RIGHT { pncad::document::MateSide::On } else { pncad::document::MateSide::To }).pick(viewer::placement::MateSeat::Plane).is_none() || true {
                        let (_, ev) = scene.session.landed_pair().unwrap();
                        let at = viewer::marks::named_at(ev, face.on()).unwrap();
                        let second = if rng.below(2) == 0 { scene.face(body, beside) } else {
                            faces_edges_of(&scene, scene.copies[body], 0).into_iter().filter(|p| matches!(p, MatePick::Edge(_))).find(|p| matches!(pncad::select::entity_pose_beside(ev, [(at, face.name()), (at, p.name())], VarKind::Flag, scene.session.tol()), Ok(Ok(Some(_))))).unwrap()
                        };
                        trail.push(format!("{} rests {dir:?} beside {:?}", ["to", "on"][body], second.entity()));
                        scene.give(&mut tool, vec![face, second]);
                    }
                    rest[body] = dir;
                }
                2 | 3 => { let f = tool.rows()[0].flip(); tool.set_sense(0, !f); trail.push("sense".into()); }
                4 => {
                    let by = [None, Some(len(0.003)), Some(len(-0.001))][rng.below(3)].clone();
                    trail.push(format!("offset {by:?}").chars().take(40).collect());
                    if tool.rows()[0].offset_role().is_none() { trail.push("(not offered)".into()); }
                    tool.set_offset(0, by);
                }
                _ => {
                    // The seats as they are, the face alone picked again and
                    // undone.
                    tool.focus(0);
                    let f = scene.face(body, rest[body]);
                    scene.give(&mut tool, vec![f]);
                    let _ = scene.offered(&mut tool);
                    let mut other = scene.editor();
                    let flip = other.rows()[0].flip();
                    other.set_sense(0, !flip);
                    if scene.offered(&mut other) {
                        assert!(scene.session.perform(SessionOp::Undo).refusal.is_none());
                        scene.session.pump();
                    }
                    trail.push("sense, undone".into());
                    keeps = true;
                    tool = scene.editor();
                }
            }
            let (flip, offset) = (tool.rows()[0].flip(), tool.rows()[0].offset().cloned());
            if !keeps {
                if !scene.offered(&mut tool) {
                    if let Some(p) = tool.pending() {
                        held += 1;
                        eprintln!("p18 HELD {said} after {trail:?}");
                        *held_by.entry(p.to_string().chars().take(150).collect()).or_default() += 1;
                        rest = before.1;
                        continue;
                    }
                }
                landed += 1;
            }
            // Read again.
            let again = scene.editor();
            let now = (again.rows()[0].flip(), again.rows()[0].offset().cloned());
            let (_, ev) = scene.session.landed_pair().unwrap();
            let n = |b: usize, dir| {
                let v = viewer::marks::named_at(ev, viewer::nodes::DrawnBody::new(scene.copies[b], 0)).unwrap();
                match pncad::select::entity_pose(ev, v, &scene.face_named(b, dir), VarKind::Plane, scene.session.tol()) { Ok(Ok(Some(PoseValue::Plane { normal, offset }))) => (normal.get(), offset), other => panic!("{other:?}") }
            };
            let ((nt, ct), (no, co)) = (n(LEFT, rest[LEFT]), n(RIGHT, rest[RIGHT]));
            let dot = nt.dot(no);
            let sense = if flip { -1.0 } else { 1.0 };
            let gap = co * dot - ct;
            let want = match &offset { None => 0.0, Some(f) if *f == len(0.003) => 0.003, Some(f) if *f == len(0.002) => 0.002, Some(_) => -0.001 };
            let lit = again.pairs(0).len();
            let ok = now == (flip, offset.clone()) && (dot - sense).abs() < 1e-9 && (gap - want).abs() < 1e-9 && lit >= 2;
            if !ok {
                bad += 1;
                if bad <= 6 { eprintln!("p18 {said}\n   after {trail:?}\n   row {flip} {:?}, read again {} {:?}; normals {dot:.3}, gap {gap:.4}, lit {lit}", want, now.0, now.1.is_some()); }
                break;
            }
        }
    }
    eprintln!("p18 seed {seed}: {landed} landings agree less {bad}, {held} held: {held_by:#?}");
}

/// A landed pivot by rims, one side picked again on the tube's other rim.
#[test]
fn p20_a_landed_pivot_picked_again_on_the_other_rim() {
    for (body, z, name) in [(LEFT, TOP, "to"), (RIGHT, 0.0, "on")] {
        let mut scene = Scene::tubes();
        let rim = |s: &Scene, b: usize, z: f64, r: f64| s.edge(b, s.rim_of(b, z, r));
        let [bore, outer] = TUBE_RADII;
        let picks = vec![rim(&scene, RIGHT, 0.0, outer), rim(&scene, LEFT, TOP, outer)];
        let mut tool = scene.picked(VarKind::Pivot, picks);
        scene.lands(&mut tool);
        let up = |s: &Scene| (s.at([0.0; 3])[2], s.at([0.0, 0.0, MATING_HEIGHT[RIGHT]])[2]);
        let was = up(&scene);
        let mut tool = scene.editor();
        tool.focus(0);
        let picks = vec![rim(&scene, body, z, bore)];
        scene.give(&mut tool, picks);
        let ok = scene.offered(&mut tool);
        eprintln!("p20 {name} again on the bore: landed {ok}, foot and head {was:.3?} -> {:.3?}, turned {}", up(&scene), scene.editor().rows()[0].flip());
    }
}

fn turned_pair(plate: Vec<(f64, f64)>, bolt: Vec<(f64, f64)>) -> Scene {
    let tol = Tol::witness();
    let mut doc: Doc<ProfileProgram> = Doc::empty_derived("turned", tol);
    let (mut bodies, mut copies) = ([RecipeNodeId::WORLD; 2], [RecipeNodeId::WORLD; 2]);
    for (i, half) in [plate, bolt].into_iter().enumerate() {
        let (d, p) = viewer::test_support::inserted(&doc, Node::Profile(crate::fixture::desc(vec![half])), tol);
        let (d, b) = viewer::test_support::inserted(&d, crate::fixture::revolve_about(p, (0.0, 0.0), Formula::turn_over(4).unwrap(), Formula::turn_over(1).unwrap()), tol);
        let (d, c) = viewer::test_support::placed_read(&d, Operand::output(b, 0), tol);
        (doc, bodies[i], copies[i]) = (d, b, c);
    }
    let mut session = DocSession::inline(doc, tol);
    session.pump();
    Scene { session, bodies, copies }
}

/// Countersinks, chamfers: every pivot on every pivot.
#[test]
fn p19_rims_that_bound_no_flat_face() {
    let plate = || vec![(0.004, 0.0), (0.02, 0.0), (0.02, 0.01), (0.008, 0.01), (0.004, 0.006)];
    // Drawn head down, so seated it is turned over: its tip under the plate.
    let bolt = || vec![(0.0, 0.0), (0.008, 0.0), (0.004, 0.004), (0.004, 0.02), (0.0, 0.02)];
    let of = |s: &Scene, b: usize| {
        let mut out: Vec<(MatePick, String)> = Vec::new();
        let (_, ev) = s.session.landed_pair().unwrap();
        let at = viewer::marks::named_at(ev, viewer::nodes::DrawnBody::new(s.copies[b], 0)).unwrap();
        for p in faces_edges_of(s, s.copies[b], 0) {
            if let Ok(Ok(Some(PoseValue::Pivot { point, dir }))) = pncad::select::entity_pose(ev, at, p.name(), VarKind::Pivot, s.session.tol()) {
                let r = pncad::select::boundary_corners(ev, at, &[], p.name()).map(|e| e.iter().flat_map(|e| &e.ends).map(|(_, q)| q.x.hypot(q.z)).fold(0.0, f64::max)).unwrap_or(0.0);
                let facing = pncad::select::edge_facing(ev, at, p.name()).ok().flatten().map(|n| n.y);
                let said = format!("{:?} y {:.3} r {r:.3} runs {:+.0} flat {facing:?}", p.entity(), point.y, dir.get().y);
                if !out.iter().any(|(_, o)| *o == said) { out.push((p, said)); }
            }
        }
        out
    };
    let scene = turned_pair(plate(), bolt());
    let (n, m) = (of(&scene, LEFT), of(&scene, RIGHT));
    for (_, s) in &n { eprintln!("plate {s}"); }
    for (_, s) in &m { eprintln!("bolt {s}"); }
    let want = [("Face", "Face"), ("y 0.010 r 0.008", "y 0.000 r 0.008"), ("y 0.006 r 0.004", "y 0.004 r 0.004")];
    for (l, r) in want {
        for (a, sa) in n.iter().filter(|(_, s)| s.contains(l) && (l == "Face") == s.starts_with("Face")) {
            for (b, sb) in m.iter().filter(|(_, s)| s.contains(r) && (r == "Face") == s.starts_with("Face")) {
                let mut scene = turned_pair(plate(), bolt());
                let mut tool = scene.picked(VarKind::Pivot, vec![b.clone(), a.clone()]);
                let ok = scene.offered(&mut tool);
                let at = |y: f64| scene.stands().transform_point(Point3::new(0.0, y, 0.0)).y;
                eprintln!("p19 [{sa}] with [{sb}]: landed {ok}, head's flat y {:.3}, tip {:.3} (plate 0 to 0.01; seated is 0.010 and -0.010)", at(0.0), at(0.02));
            }
        }
    }
}

/// A half-made row with a wrong edge beside a landed one: does it stop the
/// rest?
#[test]
fn p21_a_half_made_misfit_beside_other_changes() {
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(VarKind::Plane, vec![scene.face(RIGHT, DOWN), scene.face(LEFT, UP)]);
    scene.lands(&mut tool);
    for (what, picks) in [("a fit", vec![scene.face(RIGHT, FRONT), scene.front_edge(RIGHT, 0.0)]), ("a misfit", vec![scene.face(RIGHT, FRONT), scene.edge(RIGHT, scene.edge_named(RIGHT, [0.0, HALF, 0.0], X))])] {
        let mut tool = scene.editor();
        tool.add_mate(VarKind::Flag);
        scene.give(&mut tool, picks);
        let value = scene.bundle().iter().find_map(|c| c.value().map(|v| v.coord.clone())).unwrap();
        tool.type_value(value, len(0.004));
        let ok = scene.offered(&mut tool);
        eprintln!("p21 {what} on the copy alone, then a value typed: landed {ok} {:?}", tool.pending().map(ToString::to_string));
    }
    // The third face after two parallel ones; and a wrong edge, then a face
    // parallel to the first.
    let mut scene = Scene::blocks();
    let mut tool = scene.picked(VarKind::Flag, vec![scene.face(RIGHT, DOWN), scene.edge(RIGHT, scene.edge_named(RIGHT, [0.0, HALF, MATING_HEIGHT[RIGHT]], X))]);
    let step = |scene: &mut Scene, tool: &mut PlacementEditor, said: &str, p: MatePick| {
        let _ = scene.offered(tool);
        scene.give(tool, vec![p]);
        let _ = scene.offered(tool);
        let on = tool.rows()[0].side(pncad::document::MateSide::On);
        let held = |s| on.pick(s).map(|h| h.pick().clone());
        eprintln!("p21 {said}: plane {:?} line {:?} pending {:?}", held(viewer::placement::MateSeat::Plane).map(|p| format!("{:?}", p.name().path)), held(viewer::placement::MateSeat::Line).map(|p| format!("{:?}", p.name().path)), tool.pending().map(ToString::to_string));
    };
    let p = scene.face(RIGHT, UP);
    step(&mut scene, &mut tool, "wrong edge, then the parallel face", p);
    let p = scene.face(RIGHT, FRONT);
    step(&mut scene, &mut tool, "then a crossing face", p);
}

/// A named side that is a flip: its sense changed, the other side picked
/// again.
#[test]
fn p22_a_named_side_that_is_a_flip() {
    for (what, on_flipped) in [("to alone flipped", false), ("both flipped", true)] {
        for op in ["sense", "on again", "on again, the other way"] {
            let mut scene = Scene::blocks();
            let on = flag(&scene, RIGHT, DOWN, 0.0);
            let on = if on_flipped { flipped(on) } else { on };
            let to = flipped(flag(&scene, LEFT, UP, TOP));
            scene.write(Mate { on, to, sensed: None });
            let side = scene.bundle().iter().find_map(Constraint::mate).unwrap().to.read.clone();
            let Operand::Var(var) = side else { panic!() };
            assert!(scene.session.perform(SessionOp::RenameVar { var, name: Some(pncad::document::VarName::new("seat").unwrap()) }).refusal.is_none());
            scene.session.pump();
            let was = feet(&scene);
            for step in 0..2 {
                let mut tool = scene.editor();
                let flip = tool.rows()[0].flip();
                if op == "sense" { tool.set_sense(0, !flip); } else {
                    tool.focus(0);
                    let picks = vec![scene.face(RIGHT, DOWN), scene.front_edge(RIGHT, 0.0)];
                    scene.give(&mut tool, picks);
                    if op.ends_with("way") { tool.set_sense(0, !flip); }
                }
                let ok = scene.offered(&mut tool);
                eprintln!("p22 {what}, {op}, step {step}: flip {flip} landed {ok} {:?} was {was} now {}", tool.pending().map(ToString::to_string), feet(&scene));
            }
        }
    }
}
