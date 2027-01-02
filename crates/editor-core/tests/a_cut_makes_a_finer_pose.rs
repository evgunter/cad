//! **A pose cut by one that crosses it is a finer pose**
//! (`docs/DESIGN.md` `[variables.poses]`): a plane or an axis cut to a
//! pivot and a flag cut to a frame, read off bodies and mated through the
//! document's doors, and the one mate that says what several say
//! together.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, ang, len};
use crate::flag_and_pivot_mates::{
    BASE, Cells, Driven, HOLE, block, bolted, cell, close, copy_of, cut, cut_by, empty, facing,
    flag, on_plane, p, plane, pose, prism, stands, stood_base, v, values, written,
};
use editor_core::mate::{FinerOrder, Gap, NoFinerMate, Paired, finer_mate, finer_pose};
use editor_core::pose::{
    PoseConstruction, PoseDef, PoseFault, PoseRole, RoleRead, cut_kind, cut_of,
};
use editor_core::{
    Coord, EditError, EvalOptions, Formula, Mate, MateFault, MateSense, Mating, Node,
    NodeErrorKind, Operand, Orientation, PoseValue, ProfileDoc, RecipeNodeId, Sensed, StableName,
    TargetAxis, VarKind,
};
use geom_core::Tol;
use geom_core::linalg::{Affine3, Point3, Vec3};

fn axis(body: RecipeNodeId, of: &StableName) -> Operand {
    fixture::axis(cell(body, of))
}

fn spun(what: Operand, about: Operand, by: Formula) -> Operand {
    pose(PoseDef::Spin {
        pose: what.into(),
        about: about.into(),
        by,
    })
}

/// `what`, turned over where `turned`.
fn flipped(what: Operand, turned: bool) -> Operand {
    if turned { fixture::flip(what) } else { what }
}

/// The base's cells a row reads.
struct Base {
    top: StableName,
    front: StableName,
    riser: StableName,
    /// The top's front edge, along x.
    low: StableName,
    /// The top's end edge, along y.
    end: StableName,
    /// The upright edge through `(1, 3)`.
    back: StableName,
}

impl Base {
    fn of(doc: &ProfileDoc, body: RecipeNodeId) -> Self {
        let cells = Cells::of(doc, body);
        Self {
            top: cells.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]),
            front: cells.face([0.0, 0.0, 0.0], [0.0, -1.0, 0.0]),
            riser: cells.face([1.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
            low: cells.edge([0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            end: cells.edge([4.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
            back: cells.edge([1.0, 3.0, 0.0], [0.0, 0.0, 1.0]),
        }
    }
}

/// A pose's point, and its three directions as it has them.
fn parts(value: &PoseValue<f64>) -> (Point3<f64>, Vec<Vec3<f64>>) {
    match value {
        PoseValue::Pivot { point, dir } => (*point, vec![dir.get()]),
        PoseValue::Frame(f) => (
            f.origin(),
            vec![f.linear().c0, f.linear().c1, f.linear().c2],
        ),
        other => panic!("a pivot or a frame, not {other:?}"),
    }
}

/// **A cut holds the first pose whole, and its point is the one the second
/// crosses it at**: over a plane and an axis square to each other nowhere,
/// a pivot of the plane's normal, a pivot of the axis, and a frame of a
/// flag, whose axes are its line, its side and its normal. Turned over,
/// the cutting pose gives the same pose to the bit.
#[test]
fn a_cut_holds_the_first_pose_whole_and_takes_a_point_from_the_second() {
    let (doc, body) = prism(empty("cut_values"), &BASE, 1.0);
    let at = Base::of(&doc, body);
    let leaning = || spun(plane(body, &at.top), axis(body, &at.end), ang(0.4));
    let tilted = || spun(axis(body, &at.back), axis(body, &at.low), ang(-0.7));
    let across = || spun(plane(body, &at.riser), axis(body, &at.back), ang(0.3));
    let held = || flag(body, &at.top, &at.low);
    let (a, r) = (PoseRole::Axis, PoseRole::X);
    let read = values(
        &doc,
        body,
        &[
            (leaning(), PoseRole::Normal),
            (tilted(), PoseRole::Direction),
            (across(), PoseRole::Normal),
            (held(), PoseRole::Line),
            (cut(leaning(), tilted()), a),
            (cut(leaning(), fixture::flip(tilted())), a),
            (cut(tilted(), leaning()), a),
            (cut(tilted(), fixture::flip(leaning())), a),
            (cut(held(), across()), r),
            (cut(held(), fixture::flip(across())), r),
        ],
    );
    let read: Vec<_> = read.into_iter().map(|v| v.expect("it evaluates")).collect();
    let [
        PoseValue::Plane { normal, offset },
        PoseValue::Axis(line),
        PoseValue::Plane {
            normal: wall,
            offset: wall_at,
        },
        PoseValue::Flag(seat),
        made @ ..,
    ] = &read[..]
    else {
        panic!("{read:?}")
    };
    let off_plane = |q: Point3<f64>, n: Vec3<f64>, d: f64| (q - Point3::origin()).dot(n) - d;
    for (pair, dir) in [(&made[0..2], normal.get()), (&made[2..4], line.dir().get())] {
        let (point, dirs) = parts(&pair[0]);
        assert_eq!(format!("{:?}", pair[0]), format!("{:?}", pair[1]));
        assert!(close(dirs[0], dir), "{dirs:?} beside {dir:?}");
        assert!(off_plane(point, normal.get(), *offset).abs() < 1e-12);
        assert!((point - line.foot()).cross(line.dir().get()).norm() < 1e-12);
        assert!((point - line.foot()).norm() > 0.1, "premise: not the foot");
    }
    let (origin, axes) = parts(&made[4]);
    assert_eq!(format!("{:?}", made[4]), format!("{:?}", made[5]));
    let want = [
        seat.line().dir().get(),
        seat.side().get(),
        seat.normal().get(),
    ];
    for (axis, want) in axes.into_iter().zip(want) {
        assert!(close(axis, want), "{axis:?} beside {want:?}");
    }
    // On the front edge, where the turned riser reaches it.
    let x = 1.0 + 3.0 * 0.3_f64.tan();
    assert!(
        close(origin - Point3::origin(), v([x, 0.0, 1.0])),
        "{origin:?}"
    );
    assert!(off_plane(origin, wall.get(), *wall_at).abs() < 1e-12);
}

/// **A side reads its own sense reversed exactly where its value is**: of
/// each part of each cut, and of a frame through an axis, over every
/// choice of the flips inside it, the door refuses a sensed mate where the
/// direction read evaluates the other way round, and nowhere else.
#[test]
fn a_sensed_mate_refuses_a_cut_exactly_where_its_flips_reverse_what_it_reads() {
    use PoseRole as R;
    let (doc, base, stood) = stood_base(empty("cut_senses"));
    let (doc, body, copy) = block(doc);
    let at = Base::of(&doc, base);
    let corner = Cells::of(&doc, base).vertex([4.0, 0.0, 1.0]);
    type Made<'a> = Box<dyn Fn(RecipeNodeId, u32) -> Operand + 'a>;
    let on = |bits: u32, k: u32| bits >> k & 1 == 1;
    let planes = |b, f| {
        cut(
            flipped(plane(b, &at.top), on(f, 0)),
            flipped(plane(b, &at.front), on(f, 1)),
        )
    };
    // The way the front looks, flipped where `turned`.
    let ahead = |b, turned| {
        let front = facing(plane(b, &at.front));
        match turned {
            true => pose(PoseDef::Flip { pose: front }).into(),
            false => front,
        }
    };
    let made: [(u32, &[R], Made<'_>); 8] = [
        (
            2,
            &[R::Line, R::Plane],
            Box::new(|b, f| cut_by(flipped(axis(b, &at.back), on(f, 0)), ahead(b, on(f, 1)))),
        ),
        (
            4,
            &[R::X, R::Y, R::Z, R::Xy, R::Yz, R::Zx],
            Box::new(|b, f| {
                let pivot = cut(flipped(plane(b, &at.top), on(f, 0)), axis(b, &at.back));
                let made = cut_by(flipped(pivot, on(f, 1)), ahead(b, on(f, 2)));
                flipped(made, on(f, 3))
            }),
        ),
        (
            4,
            &[R::X, R::Y, R::Z, R::Xy, R::Yz, R::Zx],
            Box::new(|b, f| {
                let by = flipped(axis(b, &at.back), on(f, 2));
                flipped(cut(planes(b, f), by), on(f, 3))
            }),
        ),
        (
            2,
            &[R::Axis],
            Box::new(|b, f| {
                cut(
                    flipped(plane(b, &at.top), on(f, 0)),
                    flipped(axis(b, &at.back), on(f, 1)),
                )
            }),
        ),
        (
            2,
            &[R::Axis],
            Box::new(|b, f| {
                cut(
                    flipped(axis(b, &at.back), on(f, 0)),
                    flipped(plane(b, &at.top), on(f, 1)),
                )
            }),
        ),
        (2, &[R::Line, R::Plane], Box::new(planes)),
        (
            5,
            &[R::X, R::Y, R::Z, R::Xy, R::Yz, R::Zx],
            Box::new(|b, f| {
                let flag = flipped(planes(b, f), on(f, 2));
                let by = flipped(plane(b, &at.riser), on(f, 3));
                flipped(cut(flag, by), on(f, 4))
            }),
        ),
        (
            2,
            &[R::X, R::Y, R::Z, R::Xy, R::Yz, R::Zx],
            Box::new(|b, f| {
                let axis = flipped(axis(b, &at.back), on(f, 0));
                let point = fixture::point_of(cell(b, &corner));
                let through = PoseDef::Through {
                    axis: axis.into(),
                    point: point.into(),
                };
                flipped(pose(through), on(f, 1))
            }),
        ),
    ];
    let facing = |value: &PoseValue<f64>, role: R| match role.read(value) {
        Some(PoseValue::Axis(line)) => line.dir().get(),
        Some(PoseValue::Plane { normal, .. }) => normal.get(),
        other => panic!("{role}: {other:?}"),
    };
    let edge = Cells::of(&doc, body).edge([0.0; 3], [1.0, 0.0, 0.0]);
    let foot = Cells::of(&doc, body).face([0.0; 3], [0.0, 0.0, -1.0]);
    let mut seen = [0, 0];
    for (nth, (flips, roles, def)) in made.iter().enumerate() {
        let read_as = if roles.contains(&R::Plane) {
            R::Line
        } else {
            roles[0]
        };
        let asked: Vec<_> = (0..1 << flips).map(|f| (def(base, f), read_as)).collect();
        let read = values(&doc, base, &asked);
        let read: Vec<_> = read.into_iter().map(|v| v.expect("it evaluates")).collect();
        for &role in *roles {
            for (f, value) in (0..).zip(&read) {
                let turned = facing(value, role).dot(facing(&read[0], role));
                assert!(
                    (turned.abs() - 1.0).abs() < 1e-9,
                    "{nth} {role} {f:b}: {turned}"
                );
                let own = match role.kind() {
                    VarKind::Plane => plane(body, &foot),
                    _ => axis(body, &edge),
                };
                let mate = Mate {
                    on: own.into(),
                    to: RoleRead::through(def(stood, f), role),
                    sensed: Some(Sensed::new(MateSense::Same)),
                };
                let placed = editor_core::Placed::of(&doc, vec![mate], Vec::new());
                let answer = written(&doc, copy, placed.mates, placed.values);
                let reversed = matches!(&answer, Err(EditError::MateRefused { fault, .. })
                    if matches!(**fault, MateFault::Reversed { .. }));
                assert!(reversed || answer.is_ok(), "{answer:?}");
                assert_eq!(reversed, turned < 0.0, "{nth}, {role}, flips {f:b}");
                seen[usize::from(reversed)] += 1;
            }
        }
    }
    assert!(
        seen[0] > 50 && seen[1] > 50,
        "premise: both answers, {seen:?}"
    );
}

/// **A cut whose two do not cross refuses by the angle between them**:
/// each pair with the second turned out of the first by a multiple of the
/// tolerance. Along it, and within the tolerance, it is refused as the
/// pair it is; inside the band it is too close to call; past it, it cuts.
#[test]
fn a_cut_that_does_not_cross_refuses_with_the_bands_margin() {
    let (doc, body) = prism(empty("cut_margins"), &BASE, 1.0);
    let at = Base::of(&doc, body);
    let eps = Tol::witness().eps();
    let turned = |what: Operand, by: f64| spun(what, axis(body, &at.end), ang(by * eps));
    let top = || plane(body, &at.top);
    let line = || axis(body, &at.low);
    // The pivot of that line at the prism's end.
    let end = Cells::of(&doc, body).face([4.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let along = |by: f64| {
        pose(PoseDef::Spin {
            pose: RoleRead::through(line(), PoseRole::Direction),
            about: axis(body, &at.end).into(),
            by: ang(by * eps),
        })
    };
    let steps = [0.0, 0.5, -0.5, 5.0, -5.0, 20.0, -20.0];
    let pairs = [
        (VarKind::Plane, VarKind::Plane),
        (VarKind::Plane, VarKind::Axis),
        (VarKind::Axis, VarKind::Plane),
        (VarKind::Flag, VarKind::Plane),
        (VarKind::Flag, VarKind::Axis),
        (VarKind::Axis, VarKind::Direction),
        (VarKind::Pivot, VarKind::Direction),
    ];
    let asked: Vec<_> = pairs
        .into_iter()
        .flat_map(|pair| steps.map(|by| (pair, by)))
        .map(|((held, by_kind), by)| {
            let held_pose = match held {
                VarKind::Plane => top(),
                VarKind::Axis => line(),
                VarKind::Pivot => cut(line(), plane(body, &end)),
                _ => flag(body, &at.top, &at.low),
            };
            let by = match by_kind {
                VarKind::Axis => turned(line(), by),
                VarKind::Direction => along(by),
                _ => turned(top(), by),
            };
            let role = match cut_kind(held, by_kind) {
                Some(VarKind::Frame) => PoseRole::X,
                Some(VarKind::Flag) => PoseRole::Line,
                _ => PoseRole::Axis,
            };
            (cut(held_pose, by), role)
        })
        .collect();
    let read = values(&doc, body, &asked);
    let recourse = [
        "cut the plane by one that crosses it",
        "cut the plane by an axis that crosses it, or take the axis with the plane's normal",
        "cut the axis by a plane that crosses it",
        "cut the flag by a plane that crosses its line",
        "cut the flag by an axis that is not parallel to its line",
        "take the axis with a direction across it",
        "take the pivot with a direction across its axis",
    ];
    for (((pose, by), says), read) in pairs
        .into_iter()
        .zip(recourse)
        .zip(read.chunks(steps.len()))
    {
        for (step, read) in steps.into_iter().zip(read) {
            match read {
                Err(NodeErrorKind::PoseDegenerate { construction }) if step.abs() < 1.0 => {
                    assert_eq!(
                        *construction,
                        PoseConstruction::Cut {
                            cut: cut_of(pose, by).expect("a cut")
                        }
                    );
                    let said = construction.to_string();
                    assert!(said.contains(says), "{said}");
                }
                Err(NodeErrorKind::PoseDirectionEscalated { .. }) if step.abs() == 5.0 => {}
                Ok(value) if step.abs() == 20.0 => {
                    assert_eq!(Some(value.kind()), cut_kind(pose, by));
                }
                other => panic!("{pose} by {by} at {step}ε: {other:?}"),
            }
        }
    }
}

/// **A pair that makes no finer pose refuses where it is written**, naming
/// the two kinds and what cuts them, and a file holding one refuses to
/// load.
#[test]
fn a_cut_of_a_pair_that_makes_nothing_refuses_at_both_doors() {
    let (doc, base, stood) = stood_base(empty("no_cut"));
    let (doc, body, copy) = block(doc);
    let at = Base::of(&doc, base);
    let edge = Cells::of(&doc, body).edge([0.0; 3], [1.0, 0.0, 0.0]);
    let mated = |to: Operand| {
        let mate = Mate {
            on: axis(body, &edge).into(),
            to: RoleRead::through(to, PoseRole::Axis),
            sensed: Some(Sensed::new(MateSense::Same)),
        };
        let values = vec![
            (Coord::slide(TargetAxis::X), len(0.0)),
            (Coord::SPIN, ang(0.0)),
        ];
        written(&doc, copy, vec![mate], values)
    };
    let line = || axis(stood, &at.low);
    let pivot = || cut(plane(stood, &at.top), axis(stood, &at.back));
    for (held, kind, says) in [
        (line(), VarKind::Axis, "by a direction across it"),
        (pivot(), VarKind::Pivot, "by a direction across its axis"),
    ] {
        let refused = mated(cut(held, line())).expect_err("no such cut");
        assert!(
            matches!(&refused, EditError::PoseShape { fault: PoseFault::NoCut { pose, by: VarKind::Axis }, .. }
                if *pose == kind),
            "{refused:?}"
        );
        assert!(refused.to_string().contains(says), "{refused}");
    }
    // The pivot of the axis by the top, its cutter then read as the axis.
    let doc = mated(cut(axis(stood, &at.back), plane(stood, &at.top))).expect("a pivot's axis");
    let text = editor_core::persist::save(&doc, Tol::witness()).expect("saves");
    assert!(editor_core::persist::load(&text, Tol::witness()).is_ok());
    // A definition of no known form is refused by its name.
    let retired = text.replace("\"Cut\"", "\"Meet\"");
    let refused = editor_core::persist::load(&retired, Tol::witness());
    let said = refused.expect_err("no such definition").to_string();
    assert!(said.contains("Meet"), "{said}");
    let (head, body_text) = crate::wire::header_and_body(&text);
    let mut file: serde_json::Value = serde_json::from_str(body_text).expect("json");
    assert_eq!(recut(&mut file), 1, "one cut in the file");
    let refused = editor_core::persist::load(&format!("{head}\n{file}\n"), Tol::witness());
    let said = format!("{:?}", refused.expect_err("no such cut"));
    assert!(said.contains("NoCut"), "{said}");
}

/// Every cut in `file` made to cut by what it cuts; how many.
fn recut(file: &mut serde_json::Value) -> usize {
    use serde_json::Value;
    match file {
        Value::Object(map) => {
            let here = match map.get_mut("Cut") {
                Some(Value::Object(cut)) => {
                    cut["by"] = cut["pose"].clone();
                    1
                }
                _ => 0,
            };
            here + map.values_mut().map(recut).sum::<usize>()
        }
        Value::Array(all) => all.iter_mut().map(recut).sum(),
        _ => 0,
    }
}

/// The three pairs of faces that put a block in the base's inner corner:
/// its bottom on the tread, its side against the riser, and its front
/// level with the base's top. Each the copy's, the target's, and whether
/// they face each other.
type Pair = (([f64; 3], [f64; 3]), ([f64; 3], [f64; 3]), bool);
const CORNER: [Pair; 3] = [
    (
        ([0.5, 0.5, 0.0], [0.0, 0.0, -1.0]),
        ([2.0, 1.0, 0.5], [0.0, 1.0, 0.0]),
        true,
    ),
    (
        ([0.0, 0.5, 0.2], [-1.0, 0.0, 0.0]),
        ([1.0, 2.0, 0.5], [1.0, 0.0, 0.0]),
        true,
    ),
    (
        ([0.5, 0.0, 0.2], [0.0, -1.0, 0.0]),
        ([0.5, 0.5, 1.0], [0.0, 0.0, 1.0]),
        false,
    ),
];

/// The three plain plane mates [`CORNER`] writes.
fn corner_mates(
    doc: &ProfileDoc,
    (body, base, stood): (RecipeNodeId, RecipeNodeId, RecipeNodeId),
) -> [Mate<Formula>; 3] {
    let (over, under) = (Cells::of(doc, body), Cells::of(doc, base));
    CORNER.map(|((a, n), (b, m), opposed)| {
        let (on, to) = (
            plane(body, &over.face(a, n)),
            plane(stood, &under.face(b, m)),
        );
        match opposed {
            true => fixture::opposed(on, to),
            false => fixture::same(on, to),
        }
    })
}

/// `held` and `by` said as one, read off the document evaluated.
fn said_as_one(doc: &ProfileDoc, held: &Mating, by: &Mating) -> Result<Mating, NoFinerMate> {
    let ev = fixture::run(doc, &EvalOptions::default());
    finer_mate(doc, &ev, (held, by), Tol::witness())
        .map(|one| one.expect("their kinds make a finer pose"))
}

/// `mates` said as one, each cut by the next.
fn as_one(doc: &ProfileDoc, mates: &[Mate<Formula>]) -> Mate<Formula> {
    let mut mates = mates.iter().cloned().map(Mating::from);
    let first = mates.next().expect("a mate");
    mates
        .fold(first, |held, by| {
            said_as_one(doc, &held, &by).expect("they are said as one")
        })
        .oriented(Orientation::IDENTITY)
}

fn assert_in_the_corner(at: &Affine3<f64>, to: &Affine3<f64>, what: &str) {
    for ((a, n), (b, m), opposed) in CORNER {
        assert!(
            on_plane((at, a, n), (to, b, m), opposed),
            "{what}: {n:?} on {m:?}"
        );
    }
}

/// **Three pairs of faces place a block in a corner, with no value left**:
/// written as a flag cut from two and cut again by the third, with the
/// held plane and the one the side is read off turned over where the faces
/// meet; and as the one mate that says what the three plain mates say. The
/// three written apart are refused, and the refusal names that mate.
#[test]
fn three_pairs_of_faces_place_a_block_in_a_corner() {
    let (doc, base, stood) = stood_base(empty("cut_corner"));
    let (doc, body, copy) = block(doc);
    let mates = corner_mates(&doc, (body, base, stood));
    let [foot, side, front] = &mates;
    let read = |side: &RoleRead<Operand>| side.read.clone();
    let turned = |side: &RoleRead<Operand>| fixture::flip(side.read.clone());
    let by_hand = fixture::mate(
        cut(cut(read(&foot.on), read(&side.on)), read(&front.on)),
        cut(cut(turned(&foot.to), turned(&side.to)), read(&front.to)),
    );
    for (what, mate) in [("by hand", by_hand), ("as one", as_one(&doc, &mates))] {
        let doc = written(&doc, copy, vec![mate], Vec::new()).expect("nothing is left");
        assert_in_the_corner(&stands(&doc, copy), &stands(&doc, stood), what);
    }

    let refused = written(&doc, copy, mates.to_vec(), Vec::new()).expect_err("overconstrained");
    let EditError::MateRefused { fault, .. } = &refused else {
        panic!("{refused:?}")
    };
    let MateFault::Overconstrained {
        constraints,
        finer: Some(FinerOrder { kind, order }),
        ..
    } = &**fault
    else {
        panic!("{fault:?}")
    };
    assert_eq!(*kind, VarKind::Frame);
    let want: Vec<_> = constraints.iter().map(|&id| (id, VarKind::Plane)).collect();
    assert_eq!(*order, want, "the bundle's order");
    let said = fault.to_string();
    for want in [
        "write one frame mate",
        "'s plane cut by constraint",
        ", then by constraint",
    ] {
        assert!(said.contains(want), "{said}");
    }
}

/// **The same where the block's edges are rounded**, so no picked face
/// shares an edge with another: the faces still lie in the corner.
#[test]
fn a_block_with_rounded_edges_is_placed_in_the_corner_by_the_same_faces() {
    let (doc, base, stood) = stood_base(empty("cut_rounded"));
    let (doc, body, _) = block(doc);
    let ev = fixture::run(&doc, &EvalOptions::default());
    let edges = editor_core::all_edges(&ev, body);
    assert_eq!(edges.len(), 12);
    let (doc, round) = fixture::insert(
        doc,
        Node::Fillet {
            radius: len(0.1),
            selection: Operand::select(Operand::output(body, 0), edges),
        },
    );
    let (doc, copy) = copy_of(doc, round);
    let mates = corner_mates(&doc, (round, base, stood));
    let doc = written(&doc, copy, vec![as_one(&doc, &mates)], Vec::new()).expect("one mate");
    assert_in_the_corner(&stands(&doc, copy), &stands(&doc, stood), "rounded");
}

/// **A drafted side lands along the line, and nothing refuses**: a wedge's
/// foot rests on the tread, and the foot's edge, where its leaning side
/// crosses it, lies in the riser, though the side does not. The flag mate
/// is written by hand: no copy holds the two plane mates, so they are not
/// said as one.
#[test]
fn a_drafted_side_lands_along_the_line() {
    let (doc, base, stood) = stood_base(empty("cut_drafted"));
    let lean: f64 = 0.1;
    let outline = [(0.0, 0.0), (2.0, 0.0), (2.0, 0.5), (lean, 0.5)];
    let (doc, body) = prism(doc, &outline, 1.5);
    let (doc, copy) = copy_of(doc, body);
    let (over, under) = (Cells::of(&doc, body), Cells::of(&doc, base));
    let tilt = v([-0.5, lean, 0.0]) * (1.0 / 0.5_f64.hypot(lean));
    let side_n = [tilt.x, tilt.y, tilt.z];
    let foot = over.face([0.0; 3], [0.0, -1.0, 0.0]);
    let side = over.face([0.0; 3], side_n);
    let tread = under.face([4.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
    let riser = under.face([1.0, 1.0, 0.0], [1.0, 0.0, 0.0]);
    let mates = [
        fixture::opposed(plane(body, &foot), plane(stood, &tread)),
        fixture::opposed(plane(body, &side), plane(stood, &riser)),
    ];
    let [a, b] = mates.map(Mating::from);
    let refused = said_as_one(&doc, &a, &b).expect_err("two angles");
    assert!(
        matches!(
            refused,
            NoFinerMate::Misfit {
                kind: VarKind::Flag,
                ..
            }
        ),
        "{refused:?}"
    );
    let Some(Gap::Angle(apart)) = refused.apart() else {
        panic!("an angle, not {:?}", refused.apart())
    };
    assert!((apart - (lean / 0.5).atan()).abs() < 1e-9, "{apart}");
    let turned = |face| fixture::flip(plane(stood, face));
    let one = fixture::mate(
        cut(plane(body, &foot), plane(body, &side)),
        cut(turned(&tread), turned(&riser)),
    );
    let carried = refused.one().expect("the mate it would have written");
    assert_eq!(*carried, Mating::from(one.clone()));
    let doc = written(&doc, copy, vec![one], vec![(Coord::SLIDE, len(0.4))]).expect("a flag mate");
    let (at, to) = (stands(&doc, copy), stands(&doc, stood));
    let on_tread = (&to, [4.0, 1.0, 0.0], [0.0, 1.0, 0.0]);
    assert!(on_plane((&at, [0.0; 3], [0.0, -1.0, 0.0]), on_tread, true));
    let out = to.linear * v([1.0, 0.0, 0.0]);
    let from_riser =
        |q: [f64; 3]| (at.transform_point(p(q)) - to.transform_point(p([1.0, 1.0, 0.0]))).dot(out);
    for end in [[0.0; 3], [0.0, 0.0, 1.5]] {
        assert!(from_riser(end).abs() < 1e-9, "the edge lies in the riser");
    }
    assert!(
        (from_riser([lean, 0.5, 0.0]) - lean).abs() < 1e-9,
        "the side leans off it"
    );
}

/// **A bolt is seated by its axis and its end**, whichever is held: a
/// pivot off the plane and the axis, its foot level with the plate's
/// bottom and coaxial with the hole, with the spin left; and an axis and a
/// plane mate are said as one so, in the sense of the one held, where the
/// two differ.
#[test]
fn an_axis_and_a_face_seat_a_bolt_and_leave_its_spin() {
    let b = bolted("cut_bolt");
    let (bolt, plate) = (Cells::of(&b.doc, b.bolt), Cells::of(&b.doc, b.plate));
    let down = [0.0, 0.0, -1.0];
    let end = bolt.face([0.0; 3], down);
    let rim = bolt.edge([0.0; 3], [0.0, 0.0, 1.0]);
    let under = plate.face([0.0; 3], down);
    let hole = plate.edge(HOLE, [0.0, 0.0, 1.0]);
    // The hole's rim runs down, the bolt's up.
    let coaxial = fixture::opposed(axis(b.bolt, &rim), axis(b.stood, &hole));
    let level = fixture::same(plane(b.bolt, &end), plane(b.stood, &under));
    for (what, pair) in [
        ("the axis held", [coaxial.clone(), level.clone()]),
        ("the plane held", [level, coaxial]),
    ] {
        let one = as_one(&b.doc, &pair);
        assert_eq!(
            one.sense(),
            pair[0].sense(),
            "{what}: the held mate's sense"
        );
        let mut across = Vec::new();
        for by in [0.0, 0.7] {
            let spin = vec![(Coord::SPIN, ang(by))];
            let doc = written(&b.doc, b.copy, vec![one.clone()], spin)
                .expect("a pivot mate leaves the spin");
            let (at, to) = (stands(&doc, b.copy), stands(&doc, b.stood));
            let foot = to.transform_point(p([HOLE[0], HOLE[1], 0.0]));
            assert!(
                close(at.translation, foot - Point3::origin()),
                "{what}: in the hole"
            );
            assert!(
                on_plane((&at, [0.0; 3], down), (&to, [0.0; 3], down), false),
                "{what}: level"
            );
            across.push(at.linear.c0);
        }
        assert!(
            (across[0].dot(across[1]) - 0.7_f64.cos()).abs() < 1e-9,
            "{what}"
        );
    }
}

/// **A pivot mate says an axis mate and a plane mate only where the axis is
/// square to the plane**: over a wedge set on its twin by an edge that
/// leans to the face, a pivot leaves a turn off the face, so the two are
/// not said as one, whichever is held, and the reason names the angle.
/// The refusal of the two written apart, which measures nothing, says
/// where the pivot does.
#[test]
fn an_axis_leaning_to_the_plane_is_not_said_as_a_pivot() {
    let outline = [(0.0, 0.0), (2.0, 0.0), (1.6, 1.5), (0.0, 1.5)];
    let (doc, body) = prism(empty("cut_leaning"), &outline, 1.0);
    let (doc, stood) = copy_of(doc, body);
    let far = editor_core::Placed::unmated(vec![(Coord::slide(TargetAxis::X), len(9.0))]);
    let (doc, _) = fixture::write_bundle(doc, stood, far.bundle());
    let (doc, copy) = copy_of(doc, body);
    let at = Cells::of(&doc, body);
    let foot = at.face([0.0; 3], [0.0, -1.0, 0.0]);
    let run = v([-0.4, 1.5, 0.0]) * (1.0 / 0.4_f64.hypot(1.5));
    let lean = at.edge([2.0, 0.0, 0.0], [run.x, run.y, run.z]);
    let level = fixture::same(plane(body, &foot), plane(stood, &foot));
    let along = fixture::same(axis(body, &lean), axis(stood, &lean));
    for pair in [[&level, &along], [&along, &level]] {
        let [held, by] = pair.map(|m| Mating::from(m.clone()));
        let refused = said_as_one(&doc, &held, &by).expect_err("a turn is left");
        assert!(matches!(refused, NoFinerMate::NotSquare), "{refused:?}");
        let said = refused.to_string();
        assert!(said.contains("not square to the plane"), "{said}");
    }
    let refused = written(&doc, copy, vec![level, along], Vec::new()).expect_err("two mates");
    let said = refused.to_string();
    for want in [
        "unless the axis is square to the plane, where it leaves a spin",
        "where the axis is square to the plane, write one pivot mate",
        "write the spin it leaves as a value",
    ] {
        assert!(said.contains(want), "{said}");
    }
}

/// **Two mates whose senses contradict are not said as one**: a bolt's axis
/// guessed the wrong way round asks it to face opposite to what its end
/// does, and the refusal says so, whichever is held.
#[test]
fn a_bolt_asked_to_face_both_ways_is_told_so() {
    let b = bolted("cut_contradicts");
    let (bolt, plate) = (Cells::of(&b.doc, b.bolt), Cells::of(&b.doc, b.plate));
    let down = [0.0, 0.0, -1.0];
    let (end, under) = (bolt.face([0.0; 3], down), plate.face([0.0; 3], down));
    let rim = bolt.edge([0.0; 3], [0.0, 0.0, 1.0]);
    let hole = plate.edge(HOLE, [0.0, 0.0, 1.0]);
    let wrong = fixture::same(axis(b.bolt, &rim), axis(b.stood, &hole));
    let level = fixture::same(plane(b.bolt, &end), plane(b.stood, &under));
    for pair in [[&wrong, &level], [&level, &wrong]] {
        let [held, by] = pair.map(|m| Mating::from(m.clone()));
        let refused = said_as_one(&b.doc, &held, &by).expect_err("two ways round");
        assert!(matches!(refused, NoFinerMate::Opposite), "{refused:?}");
        assert!(refused.to_string().contains("face opposite ways"));
    }
}

/// **A mate the bundle's door refuses alone is refused as half of a pair,
/// in the door's words**: one with no sense, a flag mate with one, one of
/// two kinds, and one reading a side reversed, held or read for the rest.
/// None is completed, which would seat the copy inside its plate.
#[test]
fn a_mate_refused_alone_is_refused_in_a_pair_in_the_same_words() {
    let (doc, base, stood) = stood_base(empty("cut_unfit"));
    let (doc, body, copy) = block(doc);
    let at = Base::of(&doc, base);
    let over = Cells::of(&doc, body);
    let bottom = || plane(body, &over.face([0.0; 3], [0.0, 0.0, -1.0]));
    let near = plane(body, &over.face([0.0; 3], [0.0, -1.0, 0.0]));
    let level = fixture::same(near.clone(), plane(stood, &at.front));
    let unsensed = |on: Operand, to: Operand| Mate {
        on: on.into(),
        to: to.into(),
        sensed: None,
    };
    let top = || plane(stood, &at.top);
    let flags = fixture::opposed(
        cut(bottom(), near),
        cut(fixture::flip(top()), plane(stood, &at.front)),
    );
    for (what, unfit, from) in [
        ("no sense", unsensed(bottom(), top()), " holds no sense"),
        ("a flag's sense", flags, " holds a sense"),
        (
            "two kinds",
            fixture::same(bottom(), axis(stood, &at.low)),
            " equates an",
        ),
        (
            "a flipped side",
            fixture::same(bottom(), fixture::flip(top())),
            " reversed, by an odd count",
        ),
    ] {
        let alone = written(&doc, copy, vec![unfit.clone()], Vec::new()).expect_err(what);
        let EditError::MateRefused { fault, .. } = &alone else {
            panic!("{what}: {alone:?}")
        };
        let door = fault.to_string();
        let (_, words) = door.split_once(from).expect(what);
        let (unfit, level) = (Mating::from(unfit), Mating::from(level.clone()));
        for (which, held, by) in [(Paired::Held, &unfit, &level), (Paired::By, &level, &unfit)] {
            let said = said_as_one(&doc, held, by).expect_err(what).to_string();
            assert!(
                said.starts_with(&format!("the `{}` mate", which.name())),
                "{said}"
            );
            assert!(said.ends_with(words), "{what}: {said:?} beside {door:?}");
        }
    }
}

/// **The one mate keeps the orientation its held mate is written with**,
/// where it holds one.
#[test]
fn a_pivot_keeps_the_held_mates_orientation() {
    let b = bolted("cut_oriented");
    let (bolt, plate) = (Cells::of(&b.doc, b.bolt), Cells::of(&b.doc, b.plate));
    let down = [0.0, 0.0, -1.0];
    let rim = bolt.edge([0.0; 3], [0.0, 0.0, 1.0]);
    let hole = plate.edge(HOLE, [0.0, 0.0, 1.0]);
    let level = fixture::same(
        plane(b.bolt, &bolt.face([0.0; 3], down)),
        plane(b.stood, &plate.face([0.0; 3], down)),
    );
    let coaxial = fixture::opposed(axis(b.bolt, &rim), axis(b.stood, &hole));
    let turned = Orientation::all()[1];
    let [mut held, by] = [level, coaxial].map(Mating::from);
    held.sensed.as_mut().expect("sensed").orient = Some(turned);
    let one = said_as_one(&b.doc, &held, &by).expect("a pivot");
    assert_eq!(one.sensed, held.sensed);
}

/// **A cut by a plane of another body reads it where that body stands**:
/// a block's corner on a top of one copy, a front and a riser of another
/// stood its own way.
#[test]
fn a_cut_reads_a_plane_of_another_body_where_it_stands() {
    let (doc, base, stood) = stood_base(empty("cut_across"));
    let (doc, other) = copy_of(doc, base);
    let placed = editor_core::Placed::unmated(vec![
        (Coord::slide(TargetAxis::X), len(5.0)),
        (Coord::spin(TargetAxis::Z), ang(1.0)),
        (Coord::spin(TargetAxis::Y), ang(0.3)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, other, placed.bundle());
    let (doc, body, copy) = block(doc);
    let (at, over) = (Base::of(&doc, base), Cells::of(&doc, body));
    let own = |n| plane(body, &over.face([0.0; 3], n));
    let on = cut(
        cut(own([0.0, 0.0, -1.0]), own([0.0, -1.0, 0.0])),
        own([-1.0, 0.0, 0.0]),
    );
    let to = cut(
        cut(plane(stood, &at.top), plane(other, &at.front)),
        plane(other, &at.riser),
    );
    let doc = written(&doc, copy, vec![fixture::mate(on, to)], Vec::new()).expect("a frame mate");
    let corner = stands(&doc, copy).transform_point(Point3::origin());
    for (of, q, n) in [
        (stood, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]),
        (other, [0.0; 3], [0.0, 1.0, 0.0]),
        (other, [1.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
    ] {
        let of = stands(&doc, of);
        let off = (corner - of.transform_point(p(q))).dot(of.linear * v(n));
        assert!(off.abs() < 1e-9, "{off} off {n:?}");
    }
}

/// **A flip a mate read past before refuses inside a carried pose too**:
/// of the plane a line is cut by, and of the axis a frame is built through.
/// The copy would else turn the other way about it by a spin already
/// written, with nothing said. A flip of the plane cut is the carried
/// pose's own, as every other flip inside one is.
#[test]
fn a_flip_once_uncounted_refuses_inside_a_carried_pose() {
    let (doc, base, stood) = stood_base(empty("cut_carried"));
    let (doc, body, copy) = block(doc);
    let (at, under) = (Base::of(&doc, base), Cells::of(&doc, base));
    let corner = under.vertex([4.0, 0.0, 1.0]);
    let edge = Cells::of(&doc, body).edge([0.0; 3], [1.0, 0.0, 0.0]);
    let carried = |what: Operand| {
        pose(PoseDef::Carried {
            copy: Operand::output(stood, 0),
            pose: what.into(),
        })
    };
    let line = |a, b| {
        let made = cut(
            flipped(plane(base, &at.top), a),
            flipped(plane(base, &at.front), b),
        );
        RoleRead::through(carried(made), PoseRole::Line)
    };
    let through = |turned, role| {
        let made = pose(PoseDef::Through {
            axis: flipped(axis(base, &at.back), turned).into(),
            point: fixture::point_of(cell(base, &corner)).into(),
        });
        RoleRead::through(carried(made), role)
    };
    // The same of a line cut by a plane that is itself carried.
    let beside = |b| {
        let by = carried(flipped(plane(base, &at.front), b));
        RoleRead::through(cut(plane(stood, &at.top), by), PoseRole::Line)
    };
    for (what, to, refuses) in [
        ("neither", line(false, false), false),
        ("the plane cut", line(true, false), false),
        ("the plane it is cut by", line(false, true), true),
        ("both", line(true, true), true),
        ("a carried cutter", beside(false), false),
        ("a carried cutter turned", beside(true), true),
        ("the axis", through(false, PoseRole::Z), false),
        ("the axis turned", through(true, PoseRole::Z), true),
        ("its x", through(true, PoseRole::X), false),
    ] {
        let mate = Mate {
            on: axis(body, &edge).into(),
            to,
            sensed: Some(Sensed::new(MateSense::Same)),
        };
        let placed = editor_core::Placed::of(&doc, vec![mate], Vec::new());
        let answer = written(&doc, copy, placed.mates, placed.values);
        let reversed = matches!(&answer, Err(EditError::MateRefused { fault, .. })
            if matches!(**fault, MateFault::Reversed { how, .. } if how.write == MateSense::Opposed));
        assert!(reversed || answer.is_ok(), "{what}: {answer:?}");
        assert_eq!(reversed, refuses, "{what}");
    }
}

/// **Which pose two reads make, and in which order**: every pair of the
/// seven kinds, and what a cut of each gives.
#[test]
fn the_pairs_that_make_a_finer_pose_are_these() {
    use VarKind as K;
    let poses = editor_core::pose::PoseAdmits::Any.kinds();
    let mut made = Vec::new();
    for &held in poses {
        for &by in poses {
            let reads = [held, by].map(RoleRead::<K>::plain);
            let finer: Option<PoseDef<K, ()>> =
                finer_pose(&reads[0], &reads[1], |read| Some(read.read));
            if let Some(def) = finer {
                let kind = def.kind_over(|&kind| Some(kind)).expect("a kind");
                assert!(
                    kind.symmetry().unwrap().dimension() < held.symmetry().unwrap().dimension(),
                    "{held} by {by} is finer"
                );
                made.push((held, by, kind));
            }
        }
    }
    assert_eq!(
        made,
        [
            (K::Axis, K::Point, K::Frame),
            (K::Axis, K::Direction, K::Flag),
            (K::Axis, K::Plane, K::Pivot),
            (K::Plane, K::Axis, K::Pivot),
            (K::Plane, K::Plane, K::Flag),
            (K::Pivot, K::Direction, K::Frame),
            (K::Flag, K::Axis, K::Frame),
            (K::Flag, K::Plane, K::Frame),
        ]
    );
}

/// Six copies of a block, each mated by a cut whose cutting pose
/// `moved` turns about or slides along what it is handed, on a base stood by
/// `stand`: a pivot of the top, a pivot of an upright, a frame of the flag of
/// the top and its front edge, cut by a plane and by an axis, and the upright
/// and a pivot on it, each taken with the way the riser looks.
fn driven(
    dimension: editor_core::Dimension,
    stand: impl Fn(Formula) -> Vec<(Coord<Operand>, Formula)>,
    moved: impl Fn(Operand, Operand, Operand, Formula) -> Operand,
) -> Driven<6> {
    use crate::flag_and_pivot_mates::named;
    use editor_core::Dimension::{Angle, Length};
    let (doc, q) = named(empty("cut_lanes"), "q", dimension, 0.0);
    let (doc, s) = named(doc, "s", Length, 0.8);
    let (doc, t) = named(doc, "t", Angle, 0.4);
    let (doc, base) = prism(doc, &BASE, 1.0);
    let (doc, stood) = copy_of(doc, base);
    let placed = editor_core::Placed::unmated(stand(q.clone()));
    let (doc, _) = fixture::write_bundle(doc, stood, placed.bundle());
    let (doc, body, first) = block(doc);
    let (doc, second) = copy_of(doc, body);
    let (doc, third) = copy_of(doc, body);
    let (doc, fourth) = copy_of(doc, body);
    let (doc, fifth) = copy_of(doc, body);
    let (doc, sixth) = copy_of(doc, body);
    let copies = [first, second, third, fourth, fifth, sixth];
    let (at, over) = (Base::of(&doc, base), Cells::of(&doc, body));
    let bottom = plane(body, &over.face([0.0; 3], [0.0, 0.0, -1.0]));
    let near = plane(body, &over.face([0.0; 3], [0.0, -1.0, 0.0]));
    let left = plane(body, &over.face([0.0; 3], [-1.0, 0.0, 0.0]));
    let upright = axis(body, &over.edge([0.0; 3], [0.0, 0.0, 1.0]));
    let top = || plane(stood, &at.top);
    let back = || axis(stood, &at.back);
    let low = || axis(stood, &at.low);
    // Along neither face and neither axis.
    let oblique = || spun(low(), axis(stood, &at.end), ang(0.9));
    // Stood off by `s`, the cutting pose of the frame beside `q`.
    let far = pose(PoseDef::Slide {
        pose: plane(stood, &at.riser).into(),
        along: RoleRead::through(plane(stood, &at.riser), PoseRole::Normal),
        by: s.clone(),
    });
    let beside = |what, by: &Formula| facing(moved(what, back(), oblique(), by.clone()));
    let pinned = cut(bottom.clone(), upright.clone());
    let mates = [
        (
            fixture::opposed(
                cut(bottom.clone(), upright.clone()),
                cut(top(), moved(back(), low(), oblique(), q.clone())),
            ),
            vec![(Coord::SPIN, t.clone())],
        ),
        (
            fixture::same(
                cut(upright.clone(), bottom.clone()),
                cut(back(), moved(top(), low(), oblique(), q.clone())),
            ),
            vec![(Coord::SPIN, t)],
        ),
        (
            fixture::mate(
                cut(cut(bottom.clone(), near.clone()), left.clone()),
                cut(
                    fixture::flip(flag(stood, &at.top, &at.low)),
                    moved(far.clone(), back(), oblique(), q.clone()),
                ),
            ),
            Vec::new(),
        ),
        (
            fixture::mate(
                cut(cut(bottom, near), upright.clone()),
                cut(
                    fixture::flip(flag(stood, &at.top, &at.low)),
                    moved(back(), low(), oblique(), q.clone()),
                ),
            ),
            Vec::new(),
        ),
        (
            fixture::mate(
                cut_by(upright, facing(left.clone())),
                cut_by(back(), beside(far.clone(), &q)),
            ),
            vec![(Coord::SLIDE, s)],
        ),
        (
            fixture::mate(
                cut_by(pinned, facing(left)),
                cut_by(fixture::flip(cut(top(), back())), beside(far, &q)),
            ),
            Vec::new(),
        ),
    ];
    let doc = mates
        .into_iter()
        .zip(copies)
        .fold(doc, |doc, ((mate, values), copy)| {
            written(&doc, copy, vec![mate], values).expect("the door admits it")
        });
    Driven { doc, copies }
}

/// **Each cut carries the tangent of a target that moves, of the pose it
/// is cut by turning beside it, and of its own value.**
#[test]
fn each_cut_carries_its_tangents() {
    driven(
        editor_core::Dimension::Angle,
        |q| {
            vec![
                (Coord::slide(TargetAxis::X), len(0.3)),
                (Coord::slide(TargetAxis::Z), len(1.1)),
                (Coord::spin(TargetAxis::Z), q.clone()),
                (Coord::spin(TargetAxis::Y), q),
            ]
        },
        |what, about, _, q| spun(what, about, q),
    )
    .carries_its_tangents();
}

/// **Each cut encloses its members over a box** in which the target moves,
/// and the pose it is cut by moves beside it and stands oblique to it.
#[test]
fn each_cut_encloses_each_member_of_a_box() {
    driven(
        editor_core::Dimension::Length,
        |q| {
            vec![
                (Coord::slide(TargetAxis::X), q.clone()),
                (Coord::slide(TargetAxis::Y), q),
                (Coord::spin(TargetAxis::Z), ang(0.37)),
                (Coord::spin(TargetAxis::Y), ang(-0.8)),
            ]
        },
        |what, about, along, q| {
            pose(PoseDef::Slide {
                pose: spun(what, about, ang(0.3)).into(),
                along: along.into(),
                by: q,
            })
        },
    )
    .encloses_its_members();
}

/// **The axis two planes meet in is the line of their cut**: along the
/// cross of their normals and in both, wherever the second is turned, and
/// enclosed over a box of it by little more than its members reach.
#[test]
fn a_cuts_line_is_the_axis_its_planes_meet_in() {
    let (doc, body) = prism(empty("meet_line"), &BASE, 1.0);
    let at = Base::of(&doc, body);
    let second = |by| spun(plane(body, &at.front), axis(body, &at.end), ang(by));
    let turns = [0.02, 0.4, -1.1, 2.9];
    let asked: Vec<_> = turns
        .into_iter()
        .flat_map(|by| {
            [
                (second(by), PoseRole::Normal),
                (cut(plane(body, &at.top), second(by)), PoseRole::Line),
            ]
        })
        .collect();
    for pair in values(&doc, body, &asked).chunks(2) {
        let [
            Ok(PoseValue::Plane { normal, offset }),
            Ok(PoseValue::Flag(flag)),
        ] = pair
        else {
            panic!("{pair:?}")
        };
        let across = v([0.0, 0.0, 1.0]).cross(normal.get());
        let line = flag.line();
        assert!(close(line.dir().get() * across.norm(), across));
        let foot = line.foot() - Point3::origin();
        assert!((foot.z - 1.0).abs() < 1e-12 && (foot.dot(normal.get()) - offset).abs() < 1e-12);
    }

    use crate::flag_and_pivot_mates::named;
    use editor_core::Dimension::{Angle, Length};
    let (doc, q) = named(empty("meet_box"), "q", Length, 0.0);
    let (doc, _) = named(doc, "s", Length, 0.8);
    let (doc, _) = named(doc, "t", Angle, 0.4);
    let (doc, base) = prism(doc, &BASE, 1.0);
    let (doc, stood) = copy_of(doc, base);
    let at = Base::of(&doc, base);
    let (doc, body, copy) = block(doc);
    let edge = Cells::of(&doc, body).edge([0.0; 3], [1.0, 0.0, 0.0]);
    let front = || plane(stood, &at.front);
    let by = pose(PoseDef::Slide {
        pose: spun(front(), axis(stood, &at.back), ang(0.3)).into(),
        along: RoleRead::through(front(), PoseRole::Normal),
        by: q,
    });
    let line = RoleRead::through(cut(plane(stood, &at.top), by), PoseRole::Line);
    let mate = fixture::same(axis(body, &edge), line);
    let (doc, _) = fixture::mated(doc, copy, mate, &[]);
    let driven = Driven {
        doc,
        copies: [copy],
    };
    let reach = driven.boxed_over_members();
    assert!(reach < 2.0, "{reach} times what its members reach");
}

/// **A cut's line is enclosed over a box no wider than its two planes give
/// it**, where the first of them turns with a variable: its direction is
/// the one the cross of their normals mints, and none of what squaring the
/// flag's frame against the normal adds. The widths it is held against are
/// main's at `9d271fca7`, before cuts were one, where the line was a
/// construction of its own (`PoseDef::Meet`): the widest entry of a copy's
/// placement over the box's half-width. Two copies are mated to a line, and
/// still evaluate at a half-width of 0.2 as they did there. One is mated to
/// the flag, which main refuses at 0.1.
#[test]
fn a_cuts_line_is_enclosed_as_closely_as_its_two_planes_give_it() {
    use crate::flag_and_pivot_mates::named;
    use editor_core::Dimension::{Angle, Length};
    use geom_core::test_support::RawEnds as _;
    let (doc, q) = named(empty("cut_line_box"), "q", Length, 0.0);
    let (doc, s) = named(doc, "s", Length, 0.8);
    let (doc, t) = named(doc, "t", Angle, 0.4);
    let (doc, base) = prism(doc, &BASE, 1.0);
    let (doc, stood) = copy_of(doc, base);
    let placed = editor_core::Placed::unmated(vec![
        (Coord::slide(TargetAxis::X), q.clone()),
        (Coord::slide(TargetAxis::Y), q),
        (Coord::spin(TargetAxis::X), ang(0.6)),
        (Coord::spin(TargetAxis::Z), ang(0.37)),
        (Coord::spin(TargetAxis::Y), ang(-0.8)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, stood, placed.bundle());
    let (doc, body, first) = block(doc);
    let (doc, second) = copy_of(doc, body);
    let (doc, third) = copy_of(doc, body);
    let (at, over) = (Base::of(&doc, base), Cells::of(&doc, body));
    let top = || plane(stood, &at.top);
    let front = || plane(stood, &at.front);
    let turned = || spun(top(), axis(stood, &at.end), t.clone());
    let moved = |what: Operand| {
        pose(PoseDef::Slide {
            pose: what.into(),
            along: RoleRead::through(front(), PoseRole::Normal),
            by: s.clone(),
        })
    };
    let leaning = || spun(front(), axis(stood, &at.low), ang(0.2));
    let line = |a, b| RoleRead::through(cut(a, b), PoseRole::Line);
    let edge = || axis(body, &over.edge([0.0; 3], [1.0, 0.0, 0.0]));
    let own = |n| plane(body, &over.face([0.0; 3], n));
    let end = || spun(plane(stood, &at.riser), axis(stood, &at.end), t.clone());
    let mates = [
        fixture::same(RoleRead::plain(edge()), line(turned(), moved(front()))),
        fixture::same(RoleRead::plain(edge()), line(moved(leaning()), end())),
        fixture::mate(
            cut(own([0.0, 0.0, -1.0]), own([0.0, -1.0, 0.0])),
            cut(turned(), moved(front())),
        ),
    ];
    let copies = [first, second, third];
    let doc = mates
        .into_iter()
        .zip(copies)
        .fold(doc, |doc, (mate, copy)| {
            let placed = editor_core::Placed::of(&doc, vec![mate], Vec::new());
            written(&doc, copy, placed.mates, placed.values).expect("the door admits it")
        });
    let widest = |copy, half: f64| {
        let driven = Driven {
            doc: doc.clone(),
            copies: [copy],
        };
        let varying = editor_core::BoxAxis::Varying {
            lo: -half,
            hi: half,
        };
        let axes = ["q", "s", "t"].map(|name| (driven.var(name), varying));
        let boxed = EvalOptions {
            param_box: Some(std::sync::Arc::new(editor_core::ParamBox::from_axes(
                std::collections::BTreeMap::from(axes),
            ))),
            ..EvalOptions::default()
        };
        let [at] = driven.held(&boxed);
        let wide = at.iter().map(|b| b.hi() - b.lo());
        wide.fold(0.0, f64::max) / half
    };
    for (copy, half, main) in [
        (first, 0.01, 302.19),
        (second, 0.01, 184.2),
        (third, 0.01, 432.75),
        (first, 0.2, 260_774.57),
        (second, 0.2, 165_491_657.71),
    ] {
        // The wide boxes' lever is thousands of units, past the reach that
        // a turn's rounding is levered over at a tolerance this fine.
        if half > 0.1 && Tol::witness().eps() < 1e-10 {
            continue;
        }
        let now = widest(copy, half);
        assert!(
            now <= main * 1.001,
            "{now} beside main's {main}, at {half} of {copy:?}"
        );
    }
}

/// **The advice of a refused flip, followed, keeps the copy where it
/// stood**: main at `9d271fca7` took a mate on the line of the top cut by
/// the front turned over, and stood the copy where this says at a slide of
/// 0.3 and a spin of 0.5.
#[test]
fn a_line_read_unflipped_stands_the_copy_where_main_did() {
    let (doc, base, stood) = stood_base(empty("mv_spin"));
    let (doc, body, copy) = block(doc);
    let at = Base::of(&doc, base);
    let edge = Cells::of(&doc, body).edge([0.0; 3], [1.0, 0.0, 0.0]);
    let line = cut(plane(stood, &at.top), plane(stood, &at.front));
    let to = RoleRead::through(line, PoseRole::Line);
    let mate = fixture::opposed(RoleRead::plain(axis(body, &edge)), to);
    let main = [
        v([-0.921060994002885, -0.38941834230865047, 0.0]),
        v([0.34174674649032755, -0.808307066774345, 0.47942553860420306]),
        v([0.09761580867767422, -1.0012628358990183, 2.080066577841242]),
    ];
    let numbers = vec![(Coord::SLIDE, len(-0.3)), (Coord::SPIN, ang(-0.5))];
    let doc = written(&doc, copy, vec![mate], numbers).expect("as advised");
    let at = stands(&doc, copy);
    for (now, main) in [at.linear.c0, at.linear.c1, at.translation]
        .into_iter()
        .zip(main)
    {
        assert!((now - main).norm() < 1e-12, "{now:?} beside {main:?}");
    }
}

/// **Each refused flip's advice, followed, stands the copy where the mate
/// asked**, over each shape a flip is refused in: the flips it names taken
/// out and no other, the sense it says, and the slide and the spin negated
/// where it says so. Held against the same line written the other way round
/// with no flip, the front cut by the top, which main read as this mate
/// was read there.
#[test]
fn the_advice_of_each_refused_flip_keeps_the_copy() {
    use MateSense::{Opposed, Same};
    let (doc, base, stood) = stood_base(empty("cut_advice"));
    let (doc, body, copy) = block(doc);
    let (at, over) = (Base::of(&doc, base), Cells::of(&doc, body));
    let off = Cells::of(&doc, base).vertex([1.0, 3.0, 0.0]);
    let line = |b, x: &StableName, y: &StableName, f: [bool; 2]| {
        cut(flipped(plane(b, x), f[0]), flipped(plane(b, y), f[1]))
    };
    let of = |f| line(base, &at.top, &at.front, f);
    let back = || line(base, &at.front, &at.top, [false; 2]);
    let carried = |what: Operand| {
        pose(PoseDef::Carried {
            copy: Operand::output(stood, 0),
            pose: what.into(),
        })
    };
    let run = |what| RoleRead::through(what, PoseRole::Line);
    let through = |along: Operand, turned| {
        let axis = match turned {
            true => pose(PoseDef::Flip { pose: run(along) }).into(),
            false => run(along),
        };
        pose(PoseDef::Through {
            axis,
            point: fixture::point_of(cell(base, &off)).into(),
        })
    };
    let up = |what| RoleRead::through(carried(what), PoseRole::Z);
    let own = || RoleRead::plain(axis(body, &over.edge([0.0; 3], [1.0, 0.0, 0.0])));
    let (low, near) = (
        over.face([0.0; 3], [0.0, 0.0, -1.0]),
        over.face([0.0; 3], [0.0, -1.0, 0.0]),
    );
    let (f, t) = (false, true);
    let inside = "take out that flip and no other";
    let unflip = "read it unflipped";
    let there = |f| line(stood, &at.top, &at.front, f);
    // Each: the two sides refused, the two advised, whether the advice
    // negates, its words, and the mate it is to stand as.
    let shapes = [
        (
            [own(), run(there([f, t]))],
            [own(), run(there([f, f]))],
            (t, unflip),
            (own(), run(line(stood, &at.front, &at.top, [f; 2])), Same),
        ),
        (
            [own(), run(carried(of([f, t])))],
            [own(), run(carried(of([f, f])))],
            (t, inside),
            (own(), run(carried(back())), Same),
        ),
        (
            [own(), run(carried(of([t, t])))],
            [own(), run(carried(of([t, f])))],
            (t, inside),
            (own(), run(carried(back())), Opposed),
        ),
        (
            [own(), up(through(of([f, f]), t))],
            [own(), up(through(of([f, f]), f))],
            (t, inside),
            (own(), up(through(back(), f)), Same),
        ),
        (
            [own(), up(fixture::flip(through(of([f, f]), t)))],
            [own(), up(fixture::flip(through(of([f, f]), f)))],
            (t, inside),
            (own(), up(through(back(), f)), Opposed),
        ),
        // One flip outside and one inside: main refused this one.
        (
            [own(), run(fixture::flip(carried(of([f, t]))))],
            [own(), run(carried(of([f, f])))],
            (f, "take out both, and no other"),
            (own(), run(carried(of([f, f]))), Same),
        ),
        // The copy's own side: the target's direction is as it was.
        (
            [run(line(body, &low, &near, [f, t])), run(there([f, f]))],
            [run(line(body, &low, &near, [f, f])), run(there([f, f]))],
            (f, unflip),
            (
                run(line(body, &near, &low, [f; 2])),
                run(there([f, f])),
                Same,
            ),
        ),
        // Both sides, by different flips.
        (
            [
                run(line(body, &low, &near, [f, t])),
                run(carried(of([f, t]))),
            ],
            [
                run(line(body, &low, &near, [f, f])),
                run(carried(of([f, f]))),
            ],
            (
                t,
                "for `on`, read it unflipped; for `to`, take out that flip",
            ),
            (
                run(line(body, &near, &low, [f; 2])),
                run(carried(back())),
                Same,
            ),
        ),
    ];
    let mated = |[on, to]: [RoleRead<Operand>; 2], sense, by: f64| {
        let mate = Mate {
            on,
            to,
            sensed: Some(Sensed::new(sense)),
        };
        let numbers = vec![(Coord::SLIDE, len(0.3 * by)), (Coord::SPIN, ang(0.5 * by))];
        written(&doc, copy, vec![mate], numbers)
    };
    for (k, (refused, advised, (negated, words), (on, to, sense))) in shapes.into_iter().enumerate()
    {
        let answer = mated(refused, Same, 1.0).expect_err("a refused flip");
        let EditError::MateRefused { fault, .. } = &answer else {
            panic!("{k}: {answer:?}")
        };
        let MateFault::Reversed { how, .. } = **fault else {
            panic!("{k}: {fault:?}")
        };
        let said = fault.to_string();
        assert!(said.contains(words), "{k}: {said}");
        assert_eq!(said.contains("negate its spin"), negated, "{k}: {said}");
        assert_eq!(how.negate, negated, "{k}");
        let by = if negated { -1.0 } else { 1.0 };
        let now = mated(advised, how.write, by).expect("as advised");
        let want = mated([on, to], sense, 1.0).expect("no flip");
        let (now, want) = (stands(&now, copy), stands(&want, copy));
        for (now, want) in [
            (now.linear.c0, want.linear.c0),
            (now.linear.c1, want.linear.c1),
            (now.translation, want.translation),
        ] {
            assert!((now - want).norm() < 1e-9, "{k}: {now:?} beside {want:?}");
        }
    }
}

/// **A side that is a flip already, of a flag's plane read through its
/// role, is said in a pair**: turned over again it is that plane, and no
/// flip of a flip, which the door does not take. Held or read for the rest,
/// the copy stands as by the plain faces. Where a variable holds the flip
/// the one mate has no such spelling, and the refusal says so.
#[test]
fn a_side_turned_over_twice_is_the_side() {
    let (doc, base, stood) = stood_base(empty("cut_twice"));
    let (doc, body, copy) = block(doc);
    let (at, over) = (Base::of(&doc, base), Cells::of(&doc, body));
    let top = || plane(stood, &at.top);
    let front = || plane(stood, &at.front);
    let inner = cut(fixture::flip(top()), front());
    let twice = pose(PoseDef::Flip {
        pose: RoleRead::through(inner, PoseRole::Plane),
    });
    let bottom = || plane(body, &over.face([0.0; 3], [0.0, 0.0, -1.0]));
    let near = plane(body, &over.face([0.0; 3], [0.0, -1.0, 0.0]));
    let level = fixture::same(near, front());
    // The same definition held by a mate the document has, read by its
    // variable.
    let (doc, other) = copy_of(doc, body);
    let alone = editor_core::Placed::of(
        &doc,
        vec![fixture::opposed(bottom(), twice.clone())],
        Vec::new(),
    );
    let doc = written(&doc, other, alone.mates, alone.values).expect("the door takes it");
    let bundle = doc.node(other).and_then(|node| node.bundle());
    let held = bundle.expect("a bundle").iter().find_map(|c| c.mate());
    let held = Operand::Var(held.expect("its mate").to.read);
    for pair in [true, false] {
        let rest = Mating::from(fixture::opposed(bottom(), held.clone()));
        let level = Mating::from(level.clone());
        let (a, b) = if pair {
            (&rest, &level)
        } else {
            (&level, &rest)
        };
        let refused = said_as_one(&doc, a, b).expect_err("no spelling");
        assert!(
            matches!(
                refused,
                NoFinerMate::Unwritten {
                    side: editor_core::MateSide::To
                }
            ),
            "{refused:?}"
        );
        assert!(
            refused
                .to_string()
                .contains("no pose that a document stores")
        );
    }
    for to in [top(), twice] {
        let rest = fixture::opposed(bottom(), to);
        for pair in [[&rest, &level], [&level, &rest]] {
            let [a, b] = pair.map(|m| Mating::from(m.clone()));
            let one = said_as_one(&doc, &a, &b).expect("one mate");
            let one = one.oriented(Orientation::IDENTITY);
            let slide = vec![(Coord::SLIDE, len(0.25))];
            let doc = written(&doc, copy, vec![one], slide).expect("a flag mate");
            let (at, to) = (stands(&doc, copy), stands(&doc, stood));
            let on_top = (&to, [0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
            assert!(on_plane((&at, [0.0; 3], [0.0, 0.0, -1.0]), on_top, true));
            let flush = (&to, [0.0; 3], [0.0, -1.0, 0.0]);
            assert!(on_plane((&at, [0.0; 3], [0.0, -1.0, 0.0]), flush, false));
        }
    }
}

/// **A pair that needs no finer mate, or that no copy holds, is told so**:
/// where one mate already holds what the other asks, it alone; and where an
/// axis leans to its plane on one body and not on the other, that no copy
/// holds both, which no frame mends.
#[test]
fn a_pair_one_mate_says_or_no_copy_holds_is_told_so() {
    let outline = [(0.0, 0.0), (2.0, 0.0), (1.6, 1.5), (0.0, 1.5)];
    let (doc, body) = prism(empty("cut_enough"), &outline, 1.0);
    let (doc, stood) = copy_of(doc, body);
    let at = Cells::of(&doc, body);
    let foot = at.face([0.0; 3], [0.0, -1.0, 0.0]);
    let up = |b| axis(b, &at.edge([0.0; 3], [0.0, 1.0, 0.0]));
    let run = v([-0.4, 1.5, 0.0]) * (1.0 / 0.4_f64.hypot(1.5));
    let lean = at.edge([2.0, 0.0, 0.0], [run.x, run.y, run.z]);
    let level = fixture::same(plane(body, &foot), plane(stood, &foot));
    let square = fixture::same(up(body), up(stood));
    let pairs = |a: &Mate<Formula>, b: &Mate<Formula>| {
        [[a, b], [b, a]].map(|pair| {
            let [held, by] = pair.map(|m| Mating::from(m.clone()));
            said_as_one(&doc, &held, &by).expect_err("no one mate")
        })
    };
    for refused in pairs(&level, &level) {
        assert!(
            matches!(refused, NoFinerMate::OneSays { mate: Paired::Held }),
            "{refused:?}"
        );
        assert!(refused.to_string().contains("write it alone"), "{refused}");
    }
    assert!(
        said_as_one(&doc, &level.clone().into(), &square.into()).is_ok(),
        "premise: square on both, a pivot"
    );
    for (on, to) in [
        (axis(body, &lean), up(stood)),
        (up(body), axis(stood, &lean)),
    ] {
        // An edge runs either way, and read the wrong way round it is the
        // sense that is at fault.
        let read = [
            fixture::same(on.clone(), to.clone()),
            fixture::opposed(on, to),
        ];
        for held_first in [0, 1] {
            let both = read
                .each_ref()
                .map(|by| pairs(&level, by)[held_first].clone());
            let apart: Vec<_> = both.iter().map(NoFinerMate::apart).collect();
            let ((Some(Gap::Angle(by)), None) | (None, Some(Gap::Angle(by)))) =
                (apart[0], apart[1])
            else {
                panic!("one sense leaves them near: {both:?}")
            };
            assert!((by - (0.4_f64 / 1.5).atan()).abs() < 1e-9, "{by}");
            assert!(
                both.iter().any(|r| matches!(r, NoFinerMate::Misfit { .. }))
                    && both.iter().any(|r| matches!(r, NoFinerMate::Opposite)),
                "{both:?}"
            );
        }
    }
}

/// **A flag moved keeps its line as closely enclosed as the line moved
/// alone is**, which no frame's squaring touches: slid, spun and carried,
/// where the plane cut turns with a variable.
#[test]
fn a_moved_flags_line_is_enclosed_as_closely_as_the_line_moved() {
    use crate::flag_and_pivot_mates::named;
    use editor_core::Dimension::{Angle, Length};
    use geom_core::test_support::RawEnds as _;
    let (doc, _) = named(empty("cut_moved_box"), "q", Length, 0.0);
    let (doc, s) = named(doc, "s", Length, 0.8);
    let (doc, t) = named(doc, "t", Angle, 0.4);
    let (doc, base) = prism(doc, &BASE, 1.0);
    let (doc, stood) = copy_of(doc, base);
    let placed = editor_core::Placed::unmated(vec![
        (Coord::slide(TargetAxis::X), len(0.3)),
        (Coord::spin(TargetAxis::X), ang(0.6)),
        (Coord::spin(TargetAxis::Z), ang(0.37)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, stood, placed.bundle());
    let (doc, body, copy) = block(doc);
    let (at, over) = (Base::of(&doc, base), Cells::of(&doc, body));
    let edge = || axis(body, &over.edge([0.0; 3], [1.0, 0.0, 0.0]));
    let flag = |b| {
        let turned = spun(plane(b, &at.top), axis(b, &at.end), t.clone());
        let moved = pose(PoseDef::Slide {
            pose: plane(b, &at.front).into(),
            along: RoleRead::through(plane(b, &at.front), PoseRole::Normal),
            by: s.clone(),
        });
        cut(turned, moved)
    };
    type Moved<'a> = Box<dyn Fn(RoleRead<Operand>) -> Operand + 'a>;
    let moves: [(&str, RecipeNodeId, Moved<'_>); 3] = [
        (
            "slid",
            stood,
            Box::new(|what| {
                pose(PoseDef::Slide {
                    pose: what,
                    along: RoleRead::through(plane(stood, &at.riser), PoseRole::Normal),
                    by: len(0.3),
                })
            }),
        ),
        (
            "spun",
            stood,
            Box::new(|what| {
                pose(PoseDef::Spin {
                    pose: what,
                    about: axis(stood, &at.back).into(),
                    by: ang(0.3),
                })
            }),
        ),
        (
            "carried",
            base,
            Box::new(|what| {
                pose(PoseDef::Carried {
                    copy: Operand::output(stood, 0),
                    pose: what,
                })
            }),
        ),
    ];
    let half = 0.01;
    let widths = |to: RoleRead<Operand>| {
        let mate = fixture::same(RoleRead::plain(edge()), to);
        let placed = editor_core::Placed::of(&doc, vec![mate], Vec::new());
        let doc = written(&doc, copy, placed.mates, placed.values).expect("the door admits it");
        let driven = Driven {
            doc,
            copies: [copy],
        };
        let varying = editor_core::BoxAxis::Varying {
            lo: -half,
            hi: half,
        };
        let axes = ["s", "t"].map(|name| (driven.var(name), varying));
        let boxed = EvalOptions {
            param_box: Some(std::sync::Arc::new(editor_core::ParamBox::from_axes(
                std::collections::BTreeMap::from(axes),
            ))),
            ..EvalOptions::default()
        };
        let [at] = driven.held(&boxed);
        at.map(|b| b.hi() - b.lo())
    };
    for (what, on, moved) in moves {
        let line = RoleRead::through(flag(on), PoseRole::Line);
        let whole = widths(RoleRead::through(moved(flag(on).into()), PoseRole::Line));
        let alone = widths(RoleRead::plain(moved(line)));
        // The turn alone: a flag's foot is projected on its own line again.
        for (k, (whole, alone)) in whole.into_iter().zip(alone).enumerate().take(9) {
            assert!(
                whole <= alone * 1.001 + 1e-13,
                "{what}, entry {k}: {whole} beside {alone}"
            );
        }
    }
}

/// **A cut mate comes apart into the mates it was made of**, each with its
/// sense where the one mate reads it, and what those make in turn is the
/// mate again: a flag of two planes in either sense of each, a pivot in
/// either order, a frame of three planes, and an axis or a pivot taken with a
/// direction, each in either sense. A flag turned over whole is its held
/// plane turned over, or the axis and the direction it is made of; a frame of
/// a pivot turned over is the pivot turned over. What is no cut comes back as
/// it is.
#[test]
fn a_cut_mate_comes_apart_into_the_mates_it_says() {
    use editor_core::mate::{finer_written, said_apart};
    let (doc, base, stood) = stood_base(empty("cut_apart"));
    let (doc, body, _) = block(doc);
    let (at, over) = (Base::of(&doc, base), Cells::of(&doc, body));
    let own = |n| plane(body, &over.face([0.0; 3], n));
    let ([down, near, left], rim) = (
        [[0.0, 0.0, -1.0], [0.0, -1.0, 0.0], [-1.0, 0.0, 0.0]].map(own),
        axis(body, &over.edge([0.0; 3], [0.0, 0.0, 1.0])),
    );
    let mate = |opposed, on: &Operand, to: Operand| {
        let mate = match opposed {
            true => fixture::opposed(on.clone(), to),
            false => fixture::same(on.clone(), to),
        };
        Mating::from(mate)
    };
    let foot = |o| mate(o, &down, plane(stood, &at.top));
    let front = |o| mate(o, &near, plane(stood, &at.front));
    let end = |o| mate(o, &left, plane(stood, &at.riser));
    let pin = |o| mate(o, &rim, axis(stood, &at.back));
    let ahead = |o| Mating {
        on: facing(near.clone()),
        to: facing(plane(stood, &at.front)),
        ..front(o)
    };
    let sense = |of: &Mating| of.sensed.map(|s| s.sense);
    let both = [false, true];
    let mut cases = Vec::new();
    for (a, b) in both.into_iter().flat_map(|a| both.map(|b| (a, b))) {
        cases.push((vec![foot(a), front(b)], 2));
        cases.push((vec![foot(a), front(b), end(false)], 2));
        cases.push((vec![foot(a), pin(false)], 1));
        cases.push((vec![pin(a), foot(false)], 1));
        cases.push((vec![pin(a), ahead(b)], 2));
        cases.push((vec![foot(a), front(b), pin(false)], 2));
    }
    for (mates, sensed) in cases {
        let one = |mates: &[Mating]| {
            let (first, rest) = mates.split_first().expect("a mate");
            rest.iter().fold(first.clone(), |held, by| {
                finer_written(&doc, &held, by).expect("their kinds make one")
            })
        };
        let made = one(&mates);
        let parts = said_apart(&doc, &made);
        assert_eq!(parts.len(), mates.len(), "{made:?}");
        for (nth, (part, mate)) in parts.iter().zip(&mates).enumerate() {
            assert_eq!((&part.on, &part.to), (&mate.on, &mate.to), "part {nth}");
            let read = (nth < sensed).then(|| sense(mate)).flatten();
            assert_eq!(sense(part), read, "part {nth} of {made:?}");
        }
        assert_eq!(one(&parts), made, "made again");
    }
    let over = |mate: Mating| Mating {
        to: fixture::flip(mate.to.read).into(),
        ..mate
    };
    let flag_of = |a, b| finer_written(&doc, &foot(a), &front(b)).expect("a flag");
    let turned = said_apart(&doc, &over(flag_of(false, false)));
    assert_eq!(turned, said_apart(&doc, &flag_of(true, false)));
    // A pivot of a plane and an axis, whose own sense is the plane's.
    let seated = |o| finer_written(&doc, &foot(o), &pin(false)).expect("a pivot");
    for (a, b) in both.into_iter().flat_map(|a| both.map(|b| (a, b))) {
        let framed = |a, b| finer_written(&doc, &seated(a), &ahead(b)).expect("a frame");
        let parts = said_apart(&doc, &framed(a, b));
        let read: Vec<_> = parts.iter().map(sense).collect();
        assert_eq!(read, [sense(&foot(a)), None, sense(&ahead(b))], "{parts:?}");
        assert_eq!(
            said_apart(&doc, &over(framed(a, b))),
            said_apart(&doc, &framed(!a, b))
        );
        let faced = |a, b| finer_written(&doc, &pin(a), &ahead(b)).expect("a flag");
        assert_eq!(
            said_apart(&doc, &over(faced(a, b))),
            said_apart(&doc, &faced(!a, !b))
        );
    }
    let frame = finer_written(&doc, &flag_of(true, false), &end(false)).expect("a frame");
    let edge = Mating::from(fixture::mate(
        flag(body, &foot_face(&doc, body), &foot_edge(&doc, body)),
        flag(stood, &at.top, &at.low),
    ));
    for whole in [over(frame), edge, foot(true)] {
        assert_eq!(said_apart(&doc, &whole), std::slice::from_ref(&whole));
    }
}

/// The block's bottom.
fn foot_face(doc: &ProfileDoc, body: RecipeNodeId) -> StableName {
    Cells::of(doc, body).face([0.0; 3], [0.0, 0.0, -1.0])
}

/// The bottom's near edge, along x.
fn foot_edge(doc: &ProfileDoc, body: RecipeNodeId) -> StableName {
    Cells::of(doc, body).edge([0.0; 3], [1.0, 0.0, 0.0])
}

/// **A face, and an edge of it, are one flag mate**, in either order, stood
/// off as the plane is: an edge along a face cuts it nowhere. An edge that
/// the face does not have is refused as that, and one that the two parts run
/// opposite ways as opposite.
#[test]
fn a_plane_and_an_edge_of_its_face_are_one_flag() {
    let (doc, base, stood) = stood_base(empty("cut_edge"));
    let (doc, body, copy) = block(doc);
    let (at, cells) = (Base::of(&doc, base), Cells::of(&doc, body));
    let bottom = foot_face(&doc, body);
    let gap = pose(PoseDef::Slide {
        pose: plane(stood, &at.top).into(),
        along: RoleRead::through(plane(stood, &at.top), PoseRole::Normal),
        by: len(0.25),
    });
    let rest = Mating::from(fixture::opposed(plane(body, &bottom), gap));
    let level = |edge: &StableName, opposed| {
        let (on, to) = (axis(body, edge), axis(stood, &at.low));
        Mating::from(match opposed {
            true => fixture::opposed(on, to),
            false => fixture::same(on, to),
        })
    };
    let near = foot_edge(&doc, body);
    let answers = [false, true].map(|opposed| {
        let level = level(&near, opposed);
        [(&rest, &level), (&level, &rest)].map(|(held, by)| said_as_one(&doc, held, by))
    });
    let mut made = 0;
    for answer in answers.iter().flatten() {
        match answer {
            Err(refused) => assert!(matches!(refused, NoFinerMate::Opposite), "{refused:?}"),
            Ok(one) => {
                made += 1;
                let mate = one.clone().oriented(Orientation::IDENTITY);
                let doc = written(&doc, copy, vec![mate], vec![(Coord::Slide(None), len(0.0))])
                    .expect("one flag mate");
                let (copy, target) = (stands(&doc, copy), stands(&doc, stood));
                let foot = copy.transform_point(Point3::origin())
                    - target.transform_point(p([0.0, 0.0, 1.25]));
                let across =
                    [v([0.0, 0.0, 1.0]), v([0.0, 1.0, 0.0])].map(|n| foot.dot(target.linear * n));
                assert!(across.iter().all(|off| off.abs() < 1e-9), "{across:?}");
            }
        }
    }
    assert_eq!(made, 2, "one sense, either order");
    let top = cells.edge([0.0, 0.0, 0.5], [1.0, 0.0, 0.0]);
    let refused = said_as_one(&doc, &rest, &level(&top, false)).expect_err("no edge of it");
    assert!(
        refused.to_string().contains("does not bound the face"),
        "{refused}"
    );
}

/// **A flag of a face and its edge does not hold the two edges on one line
/// where the plane mate stands off**: they stand off by as much, one over the
/// other, since a flag's line lies in its plane. Asked for no offset, they
/// are on one line. An offset on the edge's own side has no place in a flag,
/// and is refused.
#[test]
fn an_offset_beside_an_edge_stands_the_edge_off_too() {
    let (doc, base, stood) = stood_base(empty("cut_edge_off"));
    let (doc, body, copy) = block(doc);
    let at = Base::of(&doc, base);
    let (bottom, near) = (foot_face(&doc, body), foot_edge(&doc, body));
    let slid = |pose_: Operand, along: RoleRead<Operand>, by: f64| {
        pose(PoseDef::Slide {
            pose: pose_.into(),
            along,
            by: len(by),
        })
    };
    let normal = |of: &StableName| RoleRead::through(plane(stood, of), PoseRole::Normal);
    let rest = |by: Option<f64>| {
        let to = plane(stood, &at.top);
        let to = by.map_or(to.clone(), |by| slid(to, normal(&at.top), by));
        Mating::from(fixture::opposed(plane(body, &bottom), to))
    };
    let level = |to: Operand| {
        // The one of the two senses that the faces allow.
        [false, true].map(|opposed| {
            let on = axis(body, &near);
            Mating::from(match opposed {
                true => fixture::opposed(on, to.clone()),
                false => fixture::same(on, to.clone()),
            })
        })
    };
    let one_of = |rest: &Mating, level: [Mating; 2]| {
        level.map(|level| [(rest, &level), (&level, rest)].map(|(a, b)| said_as_one(&doc, a, b)))
    };
    for by in [0.0, 0.25] {
        let answers = one_of(
            &rest((by != 0.0).then_some(by)),
            level(axis(stood, &at.low)),
        );
        let made: Vec<&Mating> = answers
            .iter()
            .flatten()
            .filter_map(|a| a.as_ref().ok())
            .collect();
        assert_eq!(made.len(), 2, "one sense, either order, off by {by}");
        for one in made {
            let mate = one.clone().oriented(Orientation::IDENTITY);
            let doc = written(&doc, copy, vec![mate], vec![(Coord::Slide(None), len(0.0))])
                .expect("one flag mate");
            let (copy, target) = (stands(&doc, copy), stands(&doc, stood));
            // From a point of the target's edge to one of the copy's.
            let apart =
                copy.transform_point(Point3::origin()) - target.transform_point(p([0.0, 0.0, 1.0]));
            let [over, across] =
                [v([0.0, 0.0, 1.0]), v([0.0, 1.0, 0.0])].map(|n| apart.dot(target.linear * n));
            assert!(across.abs() < 1e-9, "one over the other: {across}");
            assert!((over - by).abs() < 1e-9, "{over} apart, not {by}");
        }
    }
    let raised = slid(axis(stood, &at.low), normal(&at.top), 0.25);
    for answer in one_of(&rest(None), level(raised)).iter().flatten() {
        assert!(
            matches!(answer, Err(NoFinerMate::NoFinerPose { .. })),
            "{answer:?}"
        );
    }
}

/// **A face that a variable names is read through the name**, for the flag it
/// makes with an edge of its own.
#[test]
fn an_edge_of_a_named_face_makes_a_flag_too() {
    let (doc, base, stood) = stood_base(empty("cut_edge_named"));
    let (doc, body, copy) = block(doc);
    let at = Base::of(&doc, base);
    let (bottom, near) = (foot_face(&doc, body), foot_edge(&doc, body));
    let rest = fixture::opposed(plane(body, &bottom), plane(stood, &at.top));
    let (doc, _) = fixture::constrain_at(doc, copy, rest);
    let to = |doc: &ProfileDoc| {
        let held = fixture::bundle(doc, copy);
        held.iter()
            .find_map(|c| Some(c.mate()?.to))
            .expect("a mate")
    };
    let rename = editor_core::DocEdit::RenameVar {
        var: to(&doc).read.into(),
        name: Some(editor_core::VarName::from_static("deck")),
    };
    let doc = editor_core::apply(&doc, &rename, Tol::witness())
        .unwrap()
        .doc;
    let deck = Operand::Var(to(&doc).read);
    let rest = Mating::from(fixture::opposed(plane(body, &bottom), deck));
    let made = [false, true]
        .map(|opposed| {
            let (on, to) = (axis(body, &near), axis(stood, &at.low));
            Mating::from(match opposed {
                true => fixture::opposed(on, to),
                false => fixture::same(on, to),
            })
        })
        .iter()
        .filter(|level| said_as_one(&doc, &rest, level).is_ok())
        .count();
    assert_eq!(made, 1, "one sense");
}

/// **Two directions can be brought together beside a mate where they stand
/// at one angle to what it holds**, whichever way about that they lie: a
/// plane's normal held leaves the turn about it, and a flag leaves none.
#[test]
fn directions_stand_alike_where_their_angles_agree() {
    use editor_core::mate::{mate_implies, stand_alike};
    let band = geom_core::Band::linear(Tol::witness()).expect("a band");
    let unit = |v: Vec3<f64>| {
        geom_core::UnitVec3::new(v, topo::PoseQueryRead::UnitNorm, band).expect("a direction")
    };
    let held = PoseValue::Plane {
        normal: unit(v([0.0, 0.0, 1.0])),
        offset: 0.0,
    };
    let at = |lean: f64, about: f64| {
        let (out, up) = lean.sin_cos();
        unit(v([out * about.cos(), out * about.sin(), up]))
    };
    let alike = |a, b| stand_alike((&held, &held), (a, b), band);
    assert_eq!(alike(at(1.1, 0.3), at(1.1, 2.0)), Some(true), "one angle");
    assert_eq!(alike(at(1.1, 0.3), at(1.2, 0.3)), Some(false), "two angles");
    assert_eq!(
        alike(at(0.0, 0.0), at(0.0, 0.0)),
        Some(true),
        "the normal's"
    );
    assert_eq!(
        alike(at(0.0, 0.0), at(0.1, 0.0)),
        Some(false),
        "one of them"
    );
    // As the kernel says of the mates themselves, with no turn left.
    let frame = PoseValue::Frame(geom_core::RigidMotion::identity());
    let (a, b) = (at(1.1, 0.3), at(1.1, 2.0));
    let asks = [a, b].map(|dir| PoseValue::Direction { dir });
    assert_eq!(
        stand_alike((&frame, &frame), (a, b), band),
        mate_implies((&frame, &frame), (&asks[0], &asks[1]), band)
    );
}

/// **Whether mates repeat an equation is what the door says of them**: every
/// pair of kinds that hold.
#[test]
fn what_repeats_an_equation_is_off_the_kinds() {
    use VarKind::{Axis, Direction, Flag, Frame, Pivot, Plane, Point};
    use editor_core::mate::repeat_an_equation;
    for kind in [Axis, Direction, Flag, Frame, Pivot, Plane, Point] {
        assert!(!repeat_an_equation(&[kind]));
        for other in [Axis, Direction, Flag, Frame, Pivot, Plane, Point] {
            let apart = matches!((kind, other), (Point, Direction) | (Direction, Point));
            assert_eq!(repeat_an_equation(&[kind, other]), !apart, "{kind} {other}");
        }
    }
}

/// **A pivot of an axis and a plane that do not agree is carried only where
/// it is as near as the two come.** With the axis square to the plane on one
/// part, every spin leaves the faces as far apart as the other part leans.
/// Leaning on both, by however little the leans differ, the spin moves the one
/// against the other, so no pivot is offered for the pair.
#[test]
fn a_pivot_that_lets_a_lean_turn_away_is_not_offered() {
    let scene = |name: &str, ends: [f64; 2]| {
        let wedge = |doc, end: f64| {
            let outline = [(0.0, 0.0), (2.0, 0.0), (end, 1.5), (0.0, 1.5)];
            prism(doc, &outline, 1.0)
        };
        let (doc, plate) = wedge(empty(name), ends[1]);
        let (doc, stood) = copy_of(doc, plate);
        let far = editor_core::Placed::unmated(vec![(Coord::slide(TargetAxis::X), len(9.0))]);
        let (doc, _) = fixture::write_bundle(doc, stood, far.bundle());
        let (doc, body) = wedge(doc, ends[0]);
        let (doc, copy) = copy_of(doc, body);
        let read = |body, on, end: f64| {
            let at = Cells::of(&doc, body);
            let run = v([end - 2.0, 1.5, 0.0]) * (1.0 / (end - 2.0).hypot(1.5));
            let edge = at.edge([2.0, 0.0, 0.0], [run.x, run.y, run.z]);
            (
                plane(on, &at.face([0.0; 3], [0.0, -1.0, 0.0])),
                axis(on, &edge),
            )
        };
        let (own, its) = (read(body, body, ends[0]), read(plate, stood, ends[1]));
        let pair = [fixture::same(own.0, its.0), fixture::same(own.1, its.1)];
        (doc, [copy, stood], pair.map(Mating::from))
    };
    let lean = |end: f64| ((2.0 - end) / 1.5).atan();
    for (name, ends) in [
        ("lean_far", [1.6, 1.7]),
        ("lean_near", [1.6, 1.6 + 1e-5]),
        ("lean_swapped", [1.7, 1.6]),
    ] {
        let (doc, _, [level, along]) = scene(name, ends);
        for (held, by) in [(&level, &along), (&along, &level)] {
            let refused = said_as_one(&doc, held, by).expect_err("a turn is left");
            assert!(
                matches!(refused, NoFinerMate::NotSquare),
                "{name}: {refused:?}"
            );
            assert!(refused.one().is_none());
        }
    }
    let down = v([0.0, -1.0, 0.0]);
    for (name, ends) in [("lean_on", [1.6, 2.0]), ("lean_to", [2.0, 1.6])] {
        let (doc, [copy, stood], [level, along]) = scene(name, ends);
        let refused = said_as_one(&doc, &along, &level).expect_err("one leans");
        let Some(editor_core::mate::Gap::Angle(by)) = refused.apart() else {
            panic!("{refused:?}")
        };
        let off = lean(ends[0]).max(lean(ends[1]));
        assert!((by - off).abs() < 1e-9, "{by} beside {off}");
        let one = refused.one().expect("the pivot").clone();
        for spin in [0.0, 2.0] {
            let mate = one.clone().oriented(editor_core::Orientation::IDENTITY);
            let values = vec![(Coord::SPIN, ang(spin))];
            let placed = written(&doc, copy, vec![mate], values).expect("a pivot mate");
            let (at, to) = (stands(&placed, copy), stands(&placed, stood));
            let apart = (at.linear * down).cross(to.linear * down).norm();
            assert!(
                (apart - off.sin()).abs() < 1e-9,
                "{name} at {spin}: {apart}"
            );
        }
    }
}
