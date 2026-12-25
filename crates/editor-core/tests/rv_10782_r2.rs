//! Probes of flags and pivots against references of their own: solids
//! whose membership is written down, and rigid maps composed by hand.

use super::*;
use geom_core::linalg::Mat3;

/// A small deterministic generator.
struct Dice(u64);
impl Dice {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn span(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.unit()
    }
    fn of(&mut self, n: usize) -> usize {
        (self.next() >> 20) as usize % n
    }
    fn flip(&mut self) -> bool {
        self.of(2) == 1
    }
}

/// Every flag `body` gives off a flat face and a straight edge, held to
/// `inside`, the solid as a predicate on points of the body's space.
fn every_flag(
    name: &str,
    doc: &ProfileDoc,
    body: RecipeNodeId,
    inside: &dyn Fn(Vec3<f64>) -> bool,
) {
    let ev = fixture::run(doc, &EvalOptions::default());
    let faces: Vec<_> = editor_core::all_faces(&ev, body)
        .into_iter()
        .filter(|f| editor_core::face_carrier_kind(&ev, body, f) == Ok(geom::SurfaceKind::Plane))
        .collect();
    let edges: Vec<_> = editor_core::all_edges(&ev, body)
        .into_iter()
        .filter(|e| editor_core::edge_carrier_kind(&ev, body, e) == Ok(geom::CurveKind::Line))
        .collect();
    let corners: Vec<Vec3<f64>> = editor_core::all_vertices(&ev, body)
        .into_iter()
        .map(|n| editor_core::vertex_position(&ev, body, &n).unwrap() - Point3::origin())
        .collect();
    let mut asked = Vec::new();
    for f in &faces {
        let plane = editor_core::face_frame(&ev, body, f).unwrap();
        for e in &edges {
            // An edge off the face's plane is not asked: each read splits
            // the body once.
            let line = editor_core::edge_frame(&ev, body, e).unwrap();
            if (line.origin - plane.origin).dot(plane.axis).abs() > 1e-9
                || line.axis.dot(plane.axis).abs() > 1e-9
            {
                continue;
            }
            asked.push((f, e));
        }
    }
    let defs: Vec<_> = asked
        .iter()
        .map(|(f, e)| (flag(body, f, e), PoseRole::Line))
        .collect();
    let mut given = 0;
    for ((f, e), read) in asked.iter().zip(values(doc, body, &defs)) {
        match read {
            Ok(PoseValue::Flag(flag)) => {
                given += 1;
                let (d, s, n) = (
                    flag.line().dir().get(),
                    flag.side().get(),
                    flag.normal().get(),
                );
                let frame = editor_core::face_frame(&ev, body, f).unwrap();
                assert!(close(n, frame.axis * frame.sense.signed(1.0)));
                assert!(close(d.cross(s), n), "right handed");
                let foot = flag.line().foot() - Point3::origin();
                let edge = editor_core::edge_frame(&ev, body, e).unwrap();
                assert!((edge.origin - Point3::origin() - foot).cross(d).norm() < 1e-9);
                let mut at: Vec<f64> = corners
                    .iter()
                    .filter(|c| (**c - foot).cross(d).norm() < 1e-9)
                    .map(|c| (*c - foot).dot(d))
                    .collect();
                at.sort_by(f64::total_cmp);
                let (mut right, mut wrong) = (0, 0);
                for w in at.windows(2) {
                    let mid = foot + d * (0.5 * (w[0] + w[1]));
                    let h = 1e-4;
                    let on = |side: f64| {
                        inside(mid + s * (side * h) - n * (0.01 * h))
                            && !inside(mid + s * (side * h) + n * (0.01 * h))
                    };
                    match (on(1.0), on(-1.0)) {
                        (true, false) => right += 1,
                        (false, true) => wrong += 1,
                        _ => {}
                    }
                }
                assert!(
                    right > 0 && wrong == 0,
                    "{name}: {f:?} {e:?}: {right}/{wrong}"
                );
            }
            Err(NodeErrorKind::PoseRead {
                fault: PoseReadFault::NotOfTheFace { .. },
                ..
            }) => {}
            other => panic!("{name}: {other:?}"),
        }
    }
    println!(
        "{name}: {} faces {} edges {given} flags",
        faces.len(),
        edges.len()
    );
    assert!(given > 0);
}

fn rect(x: [f64; 2], y: [f64; 2]) -> Vec<(f64, f64)> {
    vec![(x[0], y[0]), (x[1], y[0]), (x[1], y[1]), (x[0], y[1])]
}

fn in_rect(p: Vec3<f64>, x: [f64; 2], y: [f64; 2]) -> bool {
    p.x > x[0] && p.x < x[1] && p.y > y[0] && p.y < y[1]
}

/// A plate with an L outline, two holes and a triangular one, and one
/// with a pocket let into its top and front, and a mirror of it.
#[test]
fn rv_every_flag_of_a_body_lies_on_its_face() {
    let tri = [(0.2, 0.2), (0.8, 0.2), (0.2, 0.7)];
    let in_tri =
        |p: Vec3<f64>| p.x > 0.2 && p.y > 0.2 && (p.x - 0.2) / 0.6 + (p.y - 0.2) / 0.5 < 1.0;
    let solid = move |p: Vec3<f64>| {
        (in_rect(p, [0.0, 4.0], [0.0, 1.0])
            || in_rect(p, [0.0, 1.0], [0.0, 3.0])
            || (p.y == 1.0 && p.x > 0.0 && p.x < 1.0))
            && p.z > 0.0
            && p.z < 1.0
            && !in_rect(p, [1.5, 2.5], [0.3, 0.6])
            && !in_tri(p)
    };
    let mut loops = vec![BASE.to_vec(), rect([1.5, 2.5], [0.3, 0.6]), tri.to_vec()];
    // Holes drawn both ways round.
    loops[1].reverse();
    let (doc, profile) = fixture::insert(empty("rv_holes"), Node::Profile(fixture::desc(loops)));
    let (doc, body) = fixture::insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
        },
    );
    every_flag("holed", &doc, body, &solid);

    // Drawn downward.
    let (down, profile) = fixture::insert(
        empty("rv_down"),
        Node::Profile(fixture::desc(vec![BASE.to_vec()])),
    );
    let (down, sunk) = fixture::insert(
        down,
        Node::Extrude {
            profile: profile.into(),
            distance: len(-1.0),
        },
    );
    let ev = fixture::run(&down, &EvalOptions::default());
    if ev.usable(sunk).is_ok() {
        every_flag("sunk", &down, sunk, &|p| {
            (in_rect(p, [0.0, 4.0], [0.0, 1.0]) || in_rect(p, [0.0, 1.0], [0.0, 3.0]))
                && p.z < 0.0
                && p.z > -1.0
        });
    } else {
        println!("a negative extrude is refused");
    }

    // A pocket through the top's front edge, so that edge is in two.
    let (doc, tool) = prism(doc, &rect([2.8, 3.4], [-0.5, 0.45]), 1.0);
    let (doc, tool) = fixture::slid(doc, body, tool, [0.0, 0.0, 0.6]);
    let (doc, cutout) = fixture::insert(
        doc,
        Node::Subtract {
            from: body.into(),
            tool: editor_core::Bodies::spelled(vec![tool.into()]),
        },
    );
    let pocketed =
        move |p: Vec3<f64>| solid(p) && !(in_rect(p, [2.8, 3.4], [-0.5, 0.45]) && p.z > 0.6);
    every_flag("pocketed", &doc, cutout, &pocketed);

    let ev = fixture::run(&doc, &EvalOptions::default());
    let wall = editor_core::all_faces(&ev, cutout)
        .into_iter()
        .find(|n| {
            let f = editor_core::face_frame(&ev, cutout, n).unwrap();
            close(f.axis * f.sense.signed(1.0), v([1.0, 0.0, 0.0]))
                && (f.origin.x - 4.0).abs() < 1e-9
        })
        .unwrap();
    let (doc, image) = fixture::insert(
        doc,
        Node::Mirror {
            body: Operand::output(cutout, 0).into(),
            plane: plane(cutout, &wall).into(),
        },
    );
    every_flag("mirrored", &doc, image, &move |p| {
        pocketed(v([8.0 - p.x, p.y, p.z]))
    });
}

/// The least data of a frame of a flag, by hand: line, side, normal and a
/// point, in the body's own coordinates.
#[derive(Clone, Copy, Debug)]
struct Hand {
    at: Vec3<f64>,
    line: Vec3<f64>,
    side: Vec3<f64>,
    normal: Vec3<f64>,
}

/// A flat face of a box `[0, s]`, normal along `sign·e_k`, with its edge
/// on the face facing `sgn·e_j`.
fn box_flag(s: [f64; 3], (k, up): (usize, bool), (j, over): (usize, bool)) -> Hand {
    let e = |k: usize, up: bool| {
        let mut out = [0.0; 3];
        out[k] = if up { 1.0 } else { -1.0 };
        v(out)
    };
    let normal = e(k, up);
    let side = -e(j, over);
    let mut at = [0.0; 3];
    if up {
        at[k] = s[k];
    }
    if over {
        at[j] = s[j];
    }
    Hand {
        at: v(at),
        side,
        normal,
        line: side.cross(normal),
    }
}

fn random_flag(dice: &mut Dice, cells: &Cells, of: RecipeNodeId, s: [f64; 3]) -> (Operand, Hand) {
    let k = dice.of(3);
    let j = (k + 1 + dice.of(2)) % 3;
    let (up, over) = (dice.flip(), dice.flip());
    let hand = box_flag(s, (k, up), (j, over));
    let a = |x: Vec3<f64>| [x.x, x.y, x.z];
    let face = cells.face(a(hand.at), a(hand.normal));
    let across = cells.face(a(hand.at), a(-hand.side));
    let edge = cells.edge(a(hand.at), a(hand.line));
    let made = if dice.flip() {
        flag(of, &face, &edge)
    } else {
        cut(plane(of, &face), plane(of, &across))
    };
    (made, hand)
}

/// A named length or angle.
fn var(doc: ProfileDoc, name: &str, dim: editor_core::Dimension, at: f64) -> (ProfileDoc, Formula) {
    let named = editor_core::VarName::new(name).unwrap();
    let (doc, _) = fixture::step(
        doc,
        DocEdit::DeclareVar {
            name: named.clone(),
            def: editor_core::VarDecl::Free(editor_core::FreeVar::continuous(dim, at)),
        },
    );
    (doc, Formula::named(named, dim))
}

const PLATE: [f64; 3] = [4.0, 3.0, 1.0];
const BLOCK: [f64; 3] = [2.0, 1.5, 0.5];

/// A plate stood anywhere and a loose block.
fn pair(dice: &mut Dice, name: &str) -> (ProfileDoc, [RecipeNodeId; 4]) {
    let (doc, plate) = prism(
        empty(name),
        &rect([0.0, PLATE[0]], [0.0, PLATE[1]]),
        PLATE[2],
    );
    let (doc, stood) = copy_of(doc, plate);
    let mut turns = vec![];
    for a in [TargetAxis::X, TargetAxis::Y, TargetAxis::Z] {
        turns.push((Coord::slide(a), len(dice.span(-3.0, 3.0))));
    }
    for a in [TargetAxis::X, TargetAxis::Y, TargetAxis::Z] {
        turns.push((Coord::spin(a), ang(dice.span(-1.5, 1.5))));
    }
    let placed = editor_core::Placed::unmated(turns);
    let (doc, _) = fixture::write_bundle(doc, stood, placed.bundle());
    let (doc, body, copy) = block(doc);
    (doc, [plate, stood, body, copy])
}

/// Random flag mates, flipped on either side, the target turned about its
/// own line and stood off, against the map composed by hand.
#[test]
fn rv_random_flag_mates_stand_where_the_hand_puts_them() {
    let mut dice = Dice(0x9e37_79b9_7f4a_7c15);
    for round in 0..120 {
        let (doc, [plate, stood, body, copy]) = pair(&mut dice, "rv_flags");
        let (under, over) = (Cells::of(&doc, plate), Cells::of(&doc, body));
        let (on, c) = random_flag(&mut dice, &over, body, BLOCK);
        let (to, t) = random_flag(&mut dice, &under, stood, PLATE);
        let at = stands(&doc, stood);
        let world = |x: Vec3<f64>| at.linear * x;
        let mut hand = Hand {
            at: at.transform_point(Point3::origin() + t.at) - Point3::origin(),
            line: world(t.line),
            side: world(t.side),
            normal: world(t.normal),
        };
        let own = hand.line;
        let mut to = to;
        let mut turned = false;
        if dice.flip() {
            to = fixture::flip(to);
            turned = !turned;
            hand.line = -hand.line;
            hand.normal = -hand.normal;
        }
        if dice.flip() {
            // Stood off along the normal of the target as it stands.
            let by = dice.span(-0.7, 0.7);
            to = pose(PoseDef::Slide {
                along: RoleRead::through(
                    pose(PoseDef::Plane {
                        face: cell(
                            stood,
                            &under.face(
                                [t.at.x, t.at.y, t.at.z],
                                [t.normal.x, t.normal.y, t.normal.z],
                            ),
                        ),
                    }),
                    PoseRole::Normal,
                ),
                pose: to.into(),
                by: len(by),
            });
            hand.at = hand.at + world(t.normal) * by;
        }
        if dice.flip() {
            to = fixture::flip(to);
            turned = !turned;
            hand.line = -hand.line;
            hand.normal = -hand.normal;
        }
        let near = dice.flip();
        let on = if near { fixture::flip(on) } else { on };
        let s = if near { -1.0 } else { 1.0 };
        let by = dice.span(-2.0, 2.0);
        let (doc, _) = fixture::mated(
            doc,
            copy,
            fixture::mate(on, to),
            &[(Coord::Slide(None), len(by))],
        );
        let got = stands(&doc, copy);
        assert!(close(got.linear * c.line * s, hand.line), "{round}");
        assert!(close(got.linear * c.side, hand.side), "{round}");
        assert!(close(got.linear * c.normal * s, hand.normal), "{round}");
        let foot = got.transform_point(Point3::origin() + c.at) - Point3::origin();
        assert!((foot - hand.at).cross(own).norm() < 1e-9, "{round}");
        assert!(
            (got.translation.dot(own) - by).abs() < 1e-9,
            "{round} {turned}"
        );
        assert!((got.linear.determinant() - 1.0).abs() < 1e-12);
        // The gesture reads the number back it stands at.
    }
}

/// A flip inside a cut's first plane beside a flip of the cut: one pose,
/// two spellings.
#[test]
fn rv_a_flip_inside_a_cut_reads_as_a_flip_of_it() {
    let mut dice = Dice(0x1234_5678_9abc_def1);
    let (doc, [plate, stood, body, copy]) = pair(&mut dice, "rv_flip_in");
    let (under, over) = (Cells::of(&doc, plate), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.face([0.0; 3], [0.0, -1.0, 0.0]);
    let bottom = over.face([0.0; 3], [0.0, 0.0, -1.0]);
    let near = over.face([0.0; 3], [0.0, -1.0, 0.0]);
    let on = || cut(plane(body, &bottom), plane(body, &near));
    let outside = fixture::flip(cut(plane(stood, &top), plane(stood, &front)));
    let within = cut(fixture::flip(plane(stood, &top)), plane(stood, &front));
    let read = |def: &Operand| flag_parts(value(&doc, stood, def, PoseRole::Line));
    let (a, b) = (read(&outside), read(&within));
    println!("the pose: {a:?}\n          {b:?}");
    for (x, y) in a.into_iter().zip(b) {
        assert!(close(x, y), "one pose");
    }
    let at = |to: Operand| {
        let (doc, _) = fixture::mated(
            doc.clone(),
            copy,
            fixture::mate(on(), to),
            &[(Coord::Slide(None), len(0.8))],
        );
        stands(&doc, copy).translation
    };
    let (p, q) = (at(outside.clone()), at(within.clone()));
    println!(
        "SLIDE 0.8: flip(cut) at {p:?}, cut(flip) at {q:?}, apart {}",
        (p - q).norm()
    );

    // A plane mate reading each one's plane.
    let rest = |to: Operand, sense| Mate {
        on: plane(body, &bottom).into(),
        to: RoleRead::through(to, PoseRole::Plane),
        sensed: Some(Sensed {
            sense,
            orient: Orientation::IDENTITY,
        }),
    };
    let vals = || {
        vec![
            (Coord::slide(TargetAxis::X), len(0.0)),
            (Coord::slide(TargetAxis::Y), len(0.0)),
            (Coord::SPIN, ang(0.5)),
        ]
    };
    for (said, to, sense) in [
        ("flip(cut).plane same", outside, MateSense::Same),
        ("cut(flip).plane same", within, MateSense::Same),
        (
            "cut.plane opposed",
            cut(plane(stood, &top), plane(stood, &front)),
            MateSense::Opposed,
        ),
    ] {
        for spin in [0.0, 0.5] {
            let mut vals = vals();
            vals[2].1 = ang(spin);
            match written(&doc, copy, vec![rest(to.clone(), sense)], vals) {
                Err(e) => println!("PLANE {said}: door {e}"),
                Ok(doc) => {
                    let poses = fixture::solve(&doc, &EvalOptions::default(), Tol::witness());
                    match poses.fault(copy) {
                        Some(f) => println!("PLANE {said}: refuses {f}"),
                        None => println!(
                            "PLANE {said} spin {spin}: x -> {:?}",
                            poses.relative_map(copy).unwrap().linear.c0
                        ),
                    }
                }
            }
        }
    }
}

/// A pivot mate turns its copy as the axis mate of its axis does, over
/// every orientation the seat takes, and holds point on point.
#[test]
fn rv_a_pivot_mate_turns_as_its_axis_mate_does() {
    let mut dice = Dice(0x5555_1234_9abc_def1);
    let mut refusals = [0; 2];
    for round in 0..60 {
        let (doc, [plate, stood, body, copy]) = pair(&mut dice, "rv_pivots");
        let (under, over) = (Cells::of(&doc, plate), Cells::of(&doc, body));
        let bare = |cells: &Cells, of, s: [f64; 3], dice: &mut Dice| {
            let k = dice.of(3);
            let mut n = [0.0; 3];
            let mut at = [0, 1, 2].map(|j| if dice.flip() { s[j] } else { 0.0 });
            let up = dice.flip();
            n[k] = if up { 1.0 } else { -1.0 };
            at[k] = if up { s[k] } else { 0.0 };
            (pivot_at(of, &cells.face(at, n), &cells.vertex(at)), at, n)
        };
        let (on, a, n) = bare(&over, body, BLOCK, &mut dice);
        let (to, b, m) = bare(&under, stood, PLATE, &mut dice);
        let sense = [MateSense::Same, MateSense::Opposed][dice.of(2)];
        let orient = {
            let r = Mat3::rotation_about(v([0.0, 0.0, 1.0]), dice.span(-3.0, 3.0))
                * Mat3::rotation_about(v([1.0, 0.0, 0.0]), dice.span(-3.0, 3.0));
            Orientation::nearest(&r)
        };
        let spin = dice.span(-3.0, 3.0);
        let sensed = Some(Sensed { sense, orient });
        let whole = Mate {
            on: on.clone().into(),
            to: to.clone().into(),
            sensed,
        };
        let bare = Mate {
            on: RoleRead::through(on, PoseRole::Axis),
            to: RoleRead::through(to, PoseRole::Axis),
            sensed,
        };
        let ask = |mate, vals: Vec<Slide>| {
            let doc = written(&doc, copy, vec![mate], vals).expect("the door");
            let poses = fixture::solve(&doc, &EvalOptions::default(), Tol::witness());
            match poses.fault(copy) {
                Some(f) => Err(format!("{f}")
                    .split(" holds")
                    .next()
                    .unwrap_or("")
                    .len()
                    .min(1)),
                None => Ok(poses.relative_map(copy).unwrap()),
            }
        };
        let p1 = ask(whole, vec![(Coord::SPIN, ang(spin))]);
        let p2 = ask(
            bare,
            vec![(Coord::SPIN, ang(spin)), (Coord::Slide(None), len(0.3))],
        );
        let at = stands(&doc, stood);
        match (p1, p2) {
            (Ok(x), Ok(y)) => {
                refusals[0] += 1;
                assert!(
                    close(x.linear.c0, y.linear.c0) && close(x.linear.c1, y.linear.c1),
                    "{round}"
                );
                let (q, w) = (x.transform_point(p(a)), at.transform_point(p(b)));
                assert!(close(q - w, Vec3::zero()), "{round}: point on point");
                let s = if sense == MateSense::Same { 1.0 } else { -1.0 };
                assert!(
                    close(x.linear * v(n), at.linear * v(m) * s),
                    "{round}: sense"
                );
            }
            (Err(_), Err(_)) => refusals[1] += 1,
            other => panic!("{round}: {other:?}"),
        }
    }
    println!("PIVOT stood {} refused {}", refusals[0], refusals[1]);
}

/// The whole relative map at a scalar.
fn map_at<T: editor_core::test_support::AnyEvaluate>(
    doc: &ProfileDoc,
    at: RecipeNodeId,
    o: &EvalOptions,
) -> [T; 12] {
    let ev = editor_core::test_support::evaluate_any::<T>(
        doc,
        None,
        &editor_core::CancelToken::new(),
        o,
        Tol::witness(),
    );
    let v = match ev.usable(at) {
        Ok(v) => v,
        Err(e) => panic!("{e:?}"),
    };
    let m = v.motion.expect("a motion").to_affine();
    let (a, b, c, t) = (m.linear.c0, m.linear.c1, m.linear.c2, m.translation);
    [a.x, a.y, a.z, b.x, b.y, b.z, c.x, c.y, c.z, t.x, t.y, t.z]
}

/// The tangent and the enclosure of a mate of either kind, the target
/// turned by the seeded variable, at a nominal where its line lies along
/// an axis of the space and at one where it does not.
#[test]
fn rv_a_turning_target_carries_its_tangent_and_its_box() {
    for nominal in [0.0, 0.37] {
        for kind in 0..4 {
            let build = |angle: f64| {
                let (doc, a) = var(empty("rv_dual"), "a", editor_core::Dimension::Angle, angle);
                let (doc, plate) = prism(doc, &rect([0.0, PLATE[0]], [0.0, PLATE[1]]), PLATE[2]);
                let (doc, stood) = copy_of(doc, plate);
                let values = editor_core::Placed::unmated(vec![
                    (Coord::slide(TargetAxis::X), len(0.3)),
                    (Coord::slide(TargetAxis::Y), len(-0.7)),
                    (Coord::slide(TargetAxis::Z), len(1.1)),
                    (Coord::spin(TargetAxis::Z), a.clone()),
                    (Coord::spin(TargetAxis::Y), a),
                ]);
                let (doc, _) = fixture::write_bundle(doc, stood, values.bundle());
                let (doc, body, copy) = block(doc);
                let (under, over) = (Cells::of(&doc, plate), Cells::of(&doc, body));
                let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
                let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
                let end = under.face([4.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                let wall = under.face([0.0; 3], [0.0, -1.0, 0.0]);
                let bottom = over.face([0.0; 3], [0.0, 0.0, -1.0]);
                let low = over.edge([0.0; 3], [1.0, 0.0, 0.0]);
                let corner = under.vertex([4.0, 0.0, 1.0]);
                let foot = over.vertex([2.0, 0.0, 0.0]);
                let on = flag(body, &bottom, &low);
                let along =
                    Coord::SlideAlong(RoleRead::through(plane(stood, &end), PoseRole::Normal));
                let (mate, value) = match kind {
                    0 => (
                        fixture::mate(on, fixture::flip(flag(stood, &top, &front))),
                        (Coord::Slide(None), len(0.8)),
                    ),
                    1 => (
                        fixture::mate(on, fixture::flip(flag(stood, &top, &front))),
                        (along, len(0.8)),
                    ),
                    2 => (
                        fixture::mate(
                            on,
                            fixture::flip(cut(plane(stood, &top), plane(stood, &wall))),
                        ),
                        (Coord::Slide(None), len(0.8)),
                    ),
                    _ => (
                        fixture::opposed(
                            pivot_at(body, &bottom, &foot),
                            pivot_at(stood, &top, &corner),
                        ),
                        (Coord::SPIN, ang(0.4)),
                    ),
                };
                let doc = written(&doc, copy, vec![mate], vec![value]).expect("the door");
                (doc, copy)
            };
            let (doc, copy) = build(nominal);
            let h = 1e-6;
            let [lo, hi] = [-h, h].map(|d| {
                let (doc, copy) = build(nominal + d);
                map_at::<f64>(&doc, copy, &EvalOptions::default())
            });
            let id = doc.var_named("a").unwrap();
            let seeded = EvalOptions {
                seeding: editor_core::Seeding::one(id),
                ..EvalOptions::default()
            };
            let dual = map_at::<geom_core::Dual64>(&doc, copy, &seeded);
            for (k, d) in dual.iter().enumerate() {
                let want = (hi[k] - lo[k]) / (2.0 * h);
                assert!(
                    (d.deriv - want).abs() < 1e-6,
                    "kind {kind} at {nominal} entry {k}: {d:?} beside {want}"
                );
            }
        }
    }
}

/// The same four mates on a tilted target that moves by a length: the box
/// encloses each member's map. An angle takes no box at `Interval`.
#[test]
fn rv_a_moving_target_carries_its_box() {
    for nominal in [0.0, 0.37] {
        for kind in 0..4 {
            let build = |angle: f64| {
                let (doc, a) = var(empty("rv_dual"), "a", editor_core::Dimension::Length, angle);
                let (doc, plate) = prism(doc, &rect([0.0, PLATE[0]], [0.0, PLATE[1]]), PLATE[2]);
                let (doc, stood) = copy_of(doc, plate);
                let values = editor_core::Placed::unmated(vec![
                    (Coord::slide(TargetAxis::X), a.clone()),
                    (Coord::slide(TargetAxis::Y), a),
                    (Coord::slide(TargetAxis::Z), len(1.1)),
                    (Coord::spin(TargetAxis::Z), ang(0.37)),
                    (Coord::spin(TargetAxis::Y), ang(-0.8)),
                ]);
                let (doc, _) = fixture::write_bundle(doc, stood, values.bundle());
                let (doc, body, copy) = block(doc);
                let (under, over) = (Cells::of(&doc, plate), Cells::of(&doc, body));
                let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
                let front = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
                let end = under.face([4.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
                let wall = under.face([0.0; 3], [0.0, -1.0, 0.0]);
                let bottom = over.face([0.0; 3], [0.0, 0.0, -1.0]);
                let low = over.edge([0.0; 3], [1.0, 0.0, 0.0]);
                let corner = under.vertex([4.0, 0.0, 1.0]);
                let foot = over.vertex([2.0, 0.0, 0.0]);
                let on = flag(body, &bottom, &low);
                let along =
                    Coord::SlideAlong(RoleRead::through(plane(stood, &end), PoseRole::Normal));
                let (mate, value) = match kind {
                    0 => (
                        fixture::mate(on, fixture::flip(flag(stood, &top, &front))),
                        (Coord::Slide(None), len(0.8)),
                    ),
                    1 => (
                        fixture::mate(on, fixture::flip(flag(stood, &top, &front))),
                        (along, len(0.8)),
                    ),
                    2 => (
                        fixture::mate(
                            on,
                            fixture::flip(cut(plane(stood, &top), plane(stood, &wall))),
                        ),
                        (Coord::Slide(None), len(0.8)),
                    ),
                    _ => (
                        fixture::opposed(
                            pivot_at(body, &bottom, &foot),
                            pivot_at(stood, &top, &corner),
                        ),
                        (Coord::SPIN, ang(0.4)),
                    ),
                };
                let doc = written(&doc, copy, vec![mate], vec![value]).expect("the door");
                (doc, copy)
            };
            let (doc, copy) = build(nominal);
            let id = doc.var_named("a").unwrap();
            let half = 0.01;
            let boxed = EvalOptions {
                param_box: Some(std::sync::Arc::new(editor_core::ParamBox::from_axes(
                    std::collections::BTreeMap::from([(
                        id,
                        editor_core::BoxAxis::Varying {
                            lo: -half,
                            hi: half,
                        },
                    )]),
                ))),
                ..EvalOptions::default()
            };
            let tol = Tol::witness();
            let dials = editor_core::drive::SymbolicDials::default();
            let (ev, _) = geom_core::sym::with_session_retry(
                dials.budget(),
                dials.rules,
                dials.retry,
                || {
                    editor_core::test_support::evaluate::<geom_core::Sym<geom_core::Interval>>(
                        &doc,
                        None,
                        &editor_core::CancelToken::new(),
                        &boxed,
                        tol,
                    )
                },
            );
            if ev.usable(copy).is_err() {
                panic!(
                    "kind {kind} at {nominal}: {:?}",
                    ev.node_error(copy)
                        .map(|e| format!("{:.700}", format!("{:?}", e.kind)))
                );
            }
            let m = ev
                .usable(copy)
                .unwrap_or_else(|e| panic!("{e:?}"))
                .motion
                .expect("a motion")
                .to_affine();
            let held = [m.linear.c0, m.linear.c1, m.linear.c2, m.translation]
                .into_iter()
                .flat_map(|c| [c.x, c.y, c.z])
                .map(|c| c.value())
                .collect::<Vec<_>>();
            let mut widest: f64 = 0.0;
            for step in 0..5 {
                let (doc, copy) = build(nominal + half * (f64::from(step) / 2.0 - 1.0) * 0.999);
                let member = map_at::<f64>(&doc, copy, &EvalOptions::default());
                for (b, m) in held.iter().zip(member) {
                    assert!(
                        b.lo() - 1e-13 <= m && m <= b.hi() + 1e-13,
                        "kind {kind} at {nominal}: {b:?} {m}"
                    );
                    widest = widest.max(b.hi() - b.lo());
                }
            }
            println!("BOX kind {kind} at {nominal}: widest {widest}");
        }
    }
}

/// Planes a small angle apart: a cut refuses where the meeting line does.
#[test]
fn rv_a_cut_refuses_nearly_parallel_planes_as_a_meet_does() {
    let (doc, body) = prism(empty("rv_near"), &rect([0.0, 4.0], [0.0, 3.0]), 1.0);
    let cells = Cells::of(&doc, body);
    let top = cells.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let edge = cells.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    for e in 0..14 {
        for s in [1.0, 3.0] {
            let by = s * 10f64.powi(-e - 1);
            let turned = || {
                pose(PoseDef::Spin {
                    pose: plane(body, &top).into(),
                    about: fixture::axis(cell(body, &edge)).into(),
                    by: ang(by),
                })
            };
            let meet = pose(PoseDef::Meet {
                a: plane(body, &top).into(),
                b: turned().into(),
            });
            let made = cut(plane(body, &top), turned());
            let read = values(
                &doc,
                body,
                &[(meet, PoseRole::Direction), (made.clone(), PoseRole::Line)],
            );
            println!(
                "CUT at {by:e}: meet {} cut {}",
                read[0].is_ok(),
                read[1].is_ok()
            );
            assert_eq!(read[0].is_ok(), read[1].is_ok());
        }
    }
}

/// A run over the document it was, after a cut's two planes change
/// places: a prior's value is not served for another definition.
#[test]
fn rv_a_prior_run_serves_no_other_definition() {
    let (doc, base, stood) = stood_base(empty("rv_keys"));
    let (doc, body, copy) = block(doc);
    let (under, over) = (Cells::of(&doc, base), Cells::of(&doc, body));
    let top = under.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let front = under.face([0.0; 3], [0.0, -1.0, 0.0]);
    let bottom = over.face([0.0; 3], [0.0, 0.0, -1.0]);
    let near = over.face([0.0; 3], [0.0, -1.0, 0.0]);
    let on = || cut(plane(body, &bottom), plane(body, &near));
    let low = under.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
    let a = plane(stood, &top);
    let b = plane(stood, &front);
    let tos = [
        cut(a.clone(), b.clone()),
        cut(b.clone(), a.clone()),
        fixture::flip(cut(a.clone(), b.clone())),
        cut(a.clone(), fixture::flip(b.clone())),
        flag(stood, &top, &low),
        flag(stood, &front, &low),
    ];
    let docs: Vec<_> = tos
        .iter()
        .map(|to| {
            written(
                &doc,
                copy,
                vec![fixture::mate(on(), to.clone())],
                vec![(Coord::Slide(None), len(0.0))],
            )
            .unwrap()
        })
        .collect();
    for x in &docs {
        let prior = fixture::run(x, &EvalOptions::default());
        for y in &docs {
            let fresh = fixture::run(y, &EvalOptions::default());
            let over = fixture::run_with_prior(y, &prior);
            let m = |ev: &editor_core::Evaluation<f64>| {
                format!("{:?}", ev.usable(copy).unwrap().motion.unwrap().to_affine())
            };
            assert_eq!(m(&fresh), m(&over));
        }
    }
}

/// What the gesture writes keeps the copy's place along the line, over
/// random stands and flips.
#[test]
fn rv_a_gesture_seats_a_flag_the_least_way() {
    let mut dice = Dice(0x7777_1234_9abc_def1);
    for round in 0..40 {
        let (doc, [plate, stood, body, copy]) = pair(&mut dice, "rv_gesture");
        let (under, over) = (Cells::of(&doc, plate), Cells::of(&doc, body));
        let moved = editor_core::Placed::of(
            &doc,
            Vec::new(),
            vec![
                (Coord::slide(TargetAxis::X), len(dice.span(-3.0, 3.0))),
                (Coord::slide(TargetAxis::Y), len(dice.span(-3.0, 3.0))),
                (Coord::slide(TargetAxis::Z), len(dice.span(-3.0, 3.0))),
                (Coord::spin(TargetAxis::Y), ang(dice.span(-3.0, 3.0))),
            ],
        );
        let (doc, _) = fixture::write_bundle(doc, copy, moved.bundle());
        let (on, c) = random_flag(&mut dice, &over, body, BLOCK);
        let (to, t) = random_flag(&mut dice, &under, stood, PLATE);
        let to = if dice.flip() { fixture::flip(to) } else { to };
        let before = stands(&doc, copy);
        let mut run = Recording::start(&doc, Tol::witness());
        run.constrain(
            copy,
            Mating {
                on: on.into(),
                to: to.into(),
                sensed: None,
            },
            &EvalOptions::default(),
            &editor_core::CancelToken::new(),
        )
        .expect("written");
        let after = stands(run.doc(), copy);
        let line = stands(&doc, stood).linear * t.line;
        // The nearest point of the copy's own line to the target's origin
        // is what the seat carries: its foot in its own coordinates.
        let foot = Point3::origin() + (c.at - c.line * c.at.dot(c.line));
        let gone = (after.transform_point(foot) - before.transform_point(foot)).dot(line);
        assert!(gone.abs() < 1e-9, "{round}: {gone}");
    }
}
