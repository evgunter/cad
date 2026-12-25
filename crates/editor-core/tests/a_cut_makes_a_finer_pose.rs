//! **A pose cut by one that crosses it is a finer pose**
//! (`docs/DESIGN.md` `[variables.poses]`): a plane or an axis cut to a
//! pivot and a flag cut to a frame, read off bodies and mated through the
//! document's doors, and the one mate that says what several say
//! together.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, ang, len};
use crate::flag_and_pivot_mates::{
    BASE, Cells, Driven, HOLE, block, bolted, cell, close, copy_of, cut, empty, flag, on_plane, p,
    plane, pose, prism, stands, stood_base, v, values, written,
};
use editor_core::mate::{FinerMate, finer_mate, finer_pose};
use editor_core::pose::{PoseConstruction, PoseDef, PoseFault, PoseRole, RoleRead, cut_kind};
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
        PoseValue::Frame(f) => (f.origin(), vec![f.u().get(), f.v().get(), f.w().get()]),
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
    let made: [(u32, &[R], Made<'_>); 5] = [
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
    let steps = [0.0, 0.5, -0.5, 5.0, -5.0, 20.0, -20.0];
    let pairs = [
        (VarKind::Plane, VarKind::Plane),
        (VarKind::Plane, VarKind::Axis),
        (VarKind::Axis, VarKind::Plane),
        (VarKind::Flag, VarKind::Plane),
    ];
    let asked: Vec<_> = pairs
        .into_iter()
        .flat_map(|pair| steps.map(|by| (pair, by)))
        .map(|((held, by_kind), by)| {
            let held_pose = match held {
                VarKind::Plane => top(),
                VarKind::Axis => line(),
                _ => flag(body, &at.top, &at.low),
            };
            let by = match by_kind {
                VarKind::Axis => turned(line(), by),
                _ => turned(top(), by),
            };
            let role = match held {
                VarKind::Flag => PoseRole::X,
                _ if by_kind == held => PoseRole::Line,
                _ => PoseRole::Axis,
            };
            (cut(held_pose, by), role)
        })
        .collect();
    let read = values(&doc, body, &asked);
    let recourse = [
        "cut the plane by one that crosses it",
        "cut the plane by an axis that crosses it",
        "cut the axis by a plane that crosses it",
        "cut the flag by a plane that crosses its line",
    ];
    for (((pose, by), says), read) in pairs
        .into_iter()
        .zip(recourse)
        .zip(read.chunks(steps.len()))
    {
        for (step, read) in steps.into_iter().zip(read) {
            match read {
                Err(NodeErrorKind::PoseDegenerate { construction }) if step.abs() < 1.0 => {
                    assert_eq!(*construction, PoseConstruction::Cut { pose, by });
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
    for (held, kind) in [
        (line(), VarKind::Axis),
        (flag(stood, &at.top, &at.low), VarKind::Flag),
    ] {
        let refused = mated(cut(held, line())).expect_err("no such cut");
        assert!(
            matches!(&refused, EditError::PoseShape { fault: PoseFault::NoCut { pose, by: VarKind::Axis }, .. }
                if *pose == kind),
            "{refused:?}"
        );
        assert!(
            refused.to_string().contains("cut it by a plane"),
            "{refused}"
        );
    }
    // The pivot of the axis by the top, its cutter then read as the axis.
    let doc = mated(cut(axis(stood, &at.back), plane(stood, &at.top))).expect("a pivot's axis");
    let text = editor_core::persist::save(&doc, Tol::witness()).expect("saves");
    assert!(editor_core::persist::load(&text, Tol::witness()).is_ok());
    let (head, body_text) = text.split_once('\n').expect("a header line");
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

/// `mates` said as one, each cut by the next.
fn as_one(doc: &ProfileDoc, mates: &[Mate<Formula>]) -> Mate<Formula> {
    let mut mates = mates.iter().cloned().map(Mating::from);
    let first = mates.next().expect("a mate");
    mates
        .fold(first, |held, by| {
            finer_mate(doc, &held, &by).expect("a finer mate")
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
        finer: Some(FinerMate { kind, order }),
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
/// crosses it, lies in the riser, though the side does not.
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
    let one = as_one(&doc, &mates);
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
/// pivot off the plane and the axis, centre on centre and coaxial, with
/// the spin left; and an axis and a plane mate are said as one so.
#[test]
fn an_axis_and_a_face_seat_a_bolt_and_leave_its_spin() {
    let b = bolted("cut_bolt");
    let (bolt, plate) = (Cells::of(&b.doc, b.bolt), Cells::of(&b.doc, b.plate));
    let end = bolt.face([0.0; 3], [0.0, 0.0, -1.0]);
    let rim = bolt.edge([0.0; 3], [0.0, 0.0, 1.0]);
    let top = plate.face([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]);
    let hole = plate.edge(HOLE, [0.0, 0.0, 1.0]);
    // The hole's rim runs down, the bolt's up.
    let coaxial = fixture::opposed(axis(b.bolt, &rim), axis(b.stood, &hole));
    let rest = fixture::opposed(plane(b.bolt, &end), plane(b.stood, &top));
    for (what, pair) in [
        ("the axis held", [coaxial.clone(), rest.clone()]),
        ("the plane held", [rest, coaxial]),
    ] {
        let one = as_one(&b.doc, &pair);
        assert_eq!(
            one.sense(),
            pair[0].sense(),
            "{what}: the held mate's sense"
        );
        let mut across = Vec::new();
        for by in [0.0, 0.7] {
            let doc = written(
                &b.doc,
                b.copy,
                vec![one.clone()],
                vec![(Coord::SPIN, ang(by))],
            )
            .expect("a pivot mate leaves the spin");
            let (at, to) = (stands(&doc, b.copy), stands(&doc, b.stood));
            assert!(
                close(
                    at.translation,
                    to.transform_point(p(HOLE)) - Point3::origin()
                ),
                "{what}: centre on centre"
            );
            let foot = (&at, [0.0; 3], [0.0, 0.0, -1.0]);
            assert!(
                on_plane(foot, (&to, HOLE, [0.0, 0.0, 1.0]), true),
                "{what}: on the top"
            );
            across.push(at.linear.c0);
        }
        assert!(
            (across[0].dot(across[1]) - 0.7_f64.cos()).abs() < 1e-9,
            "{what}"
        );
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
            let reads = [held, by].map(|kind| RoleRead::<K>::plain(kind));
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
            (K::Axis, K::Plane, K::Pivot),
            (K::Plane, K::Axis, K::Pivot),
            (K::Plane, K::Plane, K::Flag),
            (K::Flag, K::Plane, K::Frame),
        ]
    );
}

/// Three copies of a block, each mated by a cut whose cutting pose
/// `moved` turns about or slides along what it is handed, on a base stood by
/// `stand`: a pivot of the top, a pivot of an upright, and a frame of the
/// flag of the top and its front edge.
fn driven(
    dimension: editor_core::Dimension,
    stand: impl Fn(Formula) -> Vec<(Coord<Operand>, Formula)>,
    moved: impl Fn(Operand, Operand, Operand, Formula) -> Operand,
) -> Driven<3> {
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
    let copies = [first, second, third];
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
        by: s,
    });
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
                cut(upright, bottom.clone()),
                cut(back(), moved(top(), low(), oblique(), q.clone())),
            ),
            vec![(Coord::SPIN, t)],
        ),
        (
            fixture::mate(
                cut(cut(bottom, near), left),
                cut(
                    fixture::flip(flag(stood, &at.top, &at.low)),
                    moved(far, back(), oblique(), q),
                ),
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

/// **The line of a plane cut by a plane is the axis the two meet in**: two
/// copies on it, one by `Meet` and one by the cut's line, stand alike at a
/// value, by its tangents and over a box, wherever the second plane is
/// turned; and the two refuse at the same margin.
#[test]
fn a_cuts_line_is_the_meet_of_its_planes() {
    let (doc, base, stood) = stood_base(empty("meet_line"));
    let _ = stood;
    let at = Base::of(&doc, base);
    let eps = Tol::witness().eps();
    let line = |by: f64| {
        let second = spun(plane(base, &at.top), axis(base, &at.end), ang(by));
        let first = || plane(base, &at.top);
        [
            (
                pose(PoseDef::Meet {
                    a: first().into(),
                    b: second.clone().into(),
                }),
                PoseRole::Direction,
            ),
            (cut(first(), second), PoseRole::Line),
        ]
    };
    let steps = [0.0, 0.5, 3.0, 5.0, 9.0, 11.0, 20.0, -5.0, -11.0];
    let mut angles: Vec<f64> = steps.iter().map(|by| by * eps).collect();
    let mut at_random = 0.37_f64;
    angles.extend((0..40).map(|_| {
        at_random = (at_random * 997.13).fract();
        (at_random - 0.5) * 6.0
    }));
    let asked: Vec<_> = angles.iter().flat_map(|&by| line(by)).collect();
    let read = values(&doc, base, &asked);
    for (by, pair) in angles.iter().zip(read.chunks(2)) {
        match pair {
            [Ok(PoseValue::Axis(meet)), Ok(PoseValue::Flag(flag))] => {
                assert!(
                    close(meet.dir().get(), flag.line().dir().get())
                        && close(
                            meet.foot() - Point3::origin(),
                            flag.line().foot() - Point3::origin()
                        ),
                    "{by}"
                );
            }
            [
                Err(NodeErrorKind::PoseDegenerate { .. }),
                Err(NodeErrorKind::PoseDegenerate { .. }),
            ] => {}
            [Err(a), Err(b)] => assert_eq!(format!("{a:?}"), format!("{b:?}"), "{by}"),
            other => panic!("{by}: {other:?}"),
        }
    }

    // Tangents and a box: the second plane turning beside the first.
    use editor_core::Dimension;
    for dimension in [Dimension::Angle, Dimension::Length] {
        use crate::flag_and_pivot_mates::named;
        let (doc, q) = named(empty("meet_lanes"), "q", dimension, 0.0);
        let (doc, _) = named(doc, "s", Dimension::Length, 0.8);
        let (doc, _) = named(doc, "t", Dimension::Angle, 0.4);
        let (doc, base) = prism(doc, &BASE, 1.0);
        let (doc, stood) = copy_of(doc, base);
        let values = vec![
            (Coord::spin(TargetAxis::Z), ang(0.37)),
            (Coord::spin(TargetAxis::Y), ang(-0.8)),
        ];
        let (doc, _) =
            fixture::write_bundle(doc, stood, editor_core::Placed::unmated(values).bundle());
        let at = Base::of(&doc, base);
        let (doc, body, first) = block(doc);
        let (doc, second) = copy_of(doc, body);
        let edge = Cells::of(&doc, body).edge([0.0; 3], [1.0, 0.0, 0.0]);
        let front = || plane(stood, &at.front);
        let by = || match dimension {
            Dimension::Angle => spun(front(), axis(stood, &at.back), q.clone()),
            _ => pose(PoseDef::Slide {
                pose: spun(front(), axis(stood, &at.back), ang(0.3)).into(),
                along: RoleRead::through(front(), PoseRole::Normal),
                by: q.clone(),
            }),
        };
        let top = || plane(stood, &at.top);
        let to = [
            RoleRead::plain(pose(PoseDef::Meet {
                a: top().into(),
                b: by().into(),
            })),
            RoleRead::through(cut(top(), by()), PoseRole::Line),
        ];
        let copies = [first, second];
        let doc = to.into_iter().zip(copies).fold(doc, |doc, (to, copy)| {
            fixture::mated(doc, copy, fixture::same(axis(body, &edge), to), &[]).0
        });
        let driven = Driven { doc, copies };
        driven.meets_alike(dimension == Dimension::Angle);
    }
}
