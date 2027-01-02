//! **What a direction says beside an axis that is held**
//! (`docs/DESIGN.md` `[variables.poses]`): which way the part faces about it,
//! and never how far a face stands from it. A pivot taken with one is a
//! frame, an axis a flag that keeps its slide, and a flag cut by an axis is a
//! frame; each read off bodies, mated through the document's doors, and
//! judged by where the copy's own faces and holes stand.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{self, ang, len};
use crate::flag_and_pivot_mates::{
    Cells, cell, close, copy_of, cut, cut_by, empty, facing, flag_parts, p, pivot, pivot_at, plane,
    pose, prism, refused, stands, v, values, written,
};
use editor_core::mate::{Gap, NoFinerMate, finer_mate, said_apart};
use editor_core::pose::{PoseDef, PoseRole, PoseValue, RoleRead};
use editor_core::{
    Coord, EvalOptions, Formula, LeverRefusal, LoopProgram, Mate, MateFault, MateSense, Mating,
    Node, NodeErrorKind, Operand, ProfileDoc, RecipeNodeId, Sensed, TargetAxis, VarKind,
};
use geom_core::Tol;
use geom_core::linalg::{Affine3, Point3, Vec3};

const UP: [f64; 3] = [0.0, 0.0, 1.0];

/// A plate one thick with a round hole of radius 0.2 through its own origin,
/// whose near side is `far` from the hole, looking `lean` about `z` off
/// `-y`, and a second hole of that size at `(second, 0)`.
struct Arm {
    far: f64,
    lean: f64,
    second: f64,
}

const LEVER: Arm = Arm {
    far: 0.6,
    lean: 0.0,
    second: 1.5,
};
/// What it is set on: its side stands further from the hole.
const PLATE: Arm = Arm {
    far: 1.4,
    lean: 0.0,
    second: 1.5,
};

impl Arm {
    /// The way its near side looks.
    fn side(&self) -> [f64; 3] {
        [self.lean.sin(), -self.lean.cos(), 0.0]
    }

    /// A point of its near side, nearest the hole.
    fn on_side(&self) -> [f64; 3] {
        self.side().map(|c| c * self.far)
    }

    fn insert(&self, doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
        let ([x, y, _], [nx, ny, _]) = (self.on_side(), self.side());
        // Along the side, `(-ny, nx)`, which runs to `+x`.
        let at = |along: f64| (x - ny * along, y + nx * along);
        let mut program = fixture::desc(vec![vec![at(-1.0), at(3.0), (3.0, 1.0), (-1.0, 1.0)]]);
        for x in [0.0, self.second] {
            let hole = LoopProgram::Circle {
                centre: [len(x), len(0.0)],
                radius: len(0.2),
            };
            program.loops.push(hole.into());
        }
        let (doc, profile) = fixture::insert(doc, Node::Profile(program));
        let slide = editor_core::straight();
        let extrude = Node::Extrude {
            profile: profile.into(),
            distance: len(1.0),
            slide,
        };
        fixture::insert(doc, extrude)
    }
}

/// A plate stood in the world, turned `turn` about its hole and tipped, and a
/// lever's copy to be set on it.
struct Scene {
    doc: ProfileDoc,
    /// The body of each, and the arm it is.
    lever: (RecipeNodeId, Arm),
    plate: (RecipeNodeId, Arm),
    stood: RecipeNodeId,
    copy: RecipeNodeId,
}

/// One of the scene's two bodies, where a mate reads it.
struct Reads<'a> {
    cells: Cells,
    on: RecipeNodeId,
    arm: &'a Arm,
}

impl Reads<'_> {
    fn side(&self) -> Operand {
        plane(
            self.on,
            &self.cells.face(self.arm.on_side(), self.arm.side()),
        )
    }

    fn top(&self) -> Operand {
        plane(self.on, &self.cells.face(UP, UP))
    }

    fn rim(&self, x: f64) -> editor_core::StableName {
        self.cells.edge([x, 0.0, 1.0], UP)
    }

    /// Its hole as a pivot at its top, and as an axis alone.
    fn pin(&self) -> Operand {
        pivot(self.on, &self.rim(0.0))
    }

    fn axis(&self, x: f64) -> Operand {
        fixture::axis(cell(self.on, &self.rim(x)))
    }
}

impl Scene {
    fn new(name: &str, lever: Arm, plate: Arm, turn: f64) -> Self {
        let (doc, plate_body) = plate.insert(empty(name));
        let (doc, stood) = copy_of(doc, plate_body);
        let placed = editor_core::Placed::unmated(vec![
            (Coord::slide(TargetAxis::X), len(0.7)),
            (Coord::slide(TargetAxis::Z), len(-0.4)),
            (Coord::spin(TargetAxis::Z), ang(turn)),
            (Coord::spin(TargetAxis::X), ang(0.3)),
        ]);
        let (doc, _) = fixture::write_bundle(doc, stood, placed.bundle());
        let (doc, body) = lever.insert(doc);
        let (doc, copy) = copy_of(doc, body);
        Self {
            doc,
            lever: (body, lever),
            plate: (plate_body, plate),
            stood,
            copy,
        }
    }

    fn reads(&self) -> [Reads<'_>; 2] {
        [(&self.lever, self.lever.0), (&self.plate, self.stood)].map(|((body, arm), on)| Reads {
            cells: Cells::of(&self.doc, *body),
            on,
            arm,
        })
    }

    fn one(&self, held: &Mating, by: &Mating) -> Result<Mating, NoFinerMate> {
        let ev = fixture::run(&self.doc, &EvalOptions::default());
        finer_mate(&self.doc, &ev, (held, by), Tol::witness())
            .map(|one| one.expect("their kinds make a finer pose"))
    }

    fn placed(&self, one: &Mating, values: Vec<(Coord<Operand>, Formula)>) -> Stood<'_> {
        let mate = one.clone().oriented(editor_core::Orientation::IDENTITY);
        let doc = written(&self.doc, self.copy, vec![mate], values).expect("the door takes it");
        Stood {
            at: stands(&doc, self.copy),
            to: stands(&doc, self.stood),
            scene: self,
        }
    }
}

/// Where the two stand.
struct Stood<'a> {
    at: Affine3<f64>,
    to: Affine3<f64>,
    scene: &'a Scene,
}

impl Stood<'_> {
    /// From the plate's hole's mouth to the lever's.
    fn off(&self) -> Vec3<f64> {
        self.at.transform_point(p(UP)) - self.to.transform_point(p(UP))
    }

    fn on_the_axis(&self) -> bool {
        let up = self.to.linear * v(UP);
        close(self.at.linear * v(UP), up) && self.off().cross(up).norm() < 1e-9
    }

    /// The cosine of the angle between the two sides.
    fn sides(&self) -> f64 {
        let look = |at: &Affine3<f64>, arm: &Arm| at.linear * v(arm.side());
        look(&self.at, &self.scene.lever.1).dot(look(&self.to, &self.scene.plate.1))
    }
}

fn mated(on: impl Into<RoleRead<Operand>>, to: impl Into<RoleRead<Operand>>, o: bool) -> Mating {
    let sense = if o {
        MateSense::Opposed
    } else {
        MateSense::Same
    };
    Mating::from(Mate {
        on: on.into(),
        to: to.into(),
        sensed: Some(Sensed::new(sense)),
    })
}

/// **A flat ends the turn of a part on its pivot whatever the two flats'
/// distances from the axis**, in either sense: the lever stays on its hole,
/// its side looks the plate's way or against it, nothing is left to write,
/// and neither distance is held. It follows the plate where that is turned,
/// and stays where its side alone is moved.
#[test]
fn a_flat_sets_a_part_on_its_pivot_to_a_ledge_at_any_distance() {
    let far = Arm { far: 1.9, ..PLATE };
    let mut stood = Vec::new();
    for (name, plate, turn) in [
        ("turn_as_drawn", PLATE, 0.4),
        ("turn_turned", PLATE, 1.3),
        ("turn_moved", far, 0.4),
    ] {
        let scene = Scene::new(name, LEVER, plate, turn);
        let [on, to] = scene.reads();
        for opposed in [false, true] {
            let one = scene
                .one(
                    &mated(on.pin(), to.pin(), false),
                    &mated(facing(on.side()), facing(to.side()), opposed),
                )
                .expect("one mate says both");
            assert_eq!(one.sensed, None, "a frame");
            let at = scene.placed(&one, Vec::new());
            assert!(at.on_the_axis() && at.off().norm() < 1e-9, "{name}");
            let want = if opposed { -1.0 } else { 1.0 };
            assert!((at.sides() - want).abs() < 1e-12, "{name}: {}", at.sides());
            let said = said_apart(&scene.doc, &one);
            let kinds = said.iter().map(|m| m.on.role);
            assert_eq!(
                kinds.collect::<Vec<_>>(),
                [None, Some(PoseRole::Normal)],
                "the flats come back as the way they look"
            );
            stood.push(at.at.linear.c0);
        }
    }
    let [drawn, _, turned, _, moved, _] = stood[..] else {
        panic!("six")
    };
    assert!(
        (drawn.dot(turned) - 0.9_f64.cos()).abs() < 1e-9,
        "it follows"
    );
    assert!(close(drawn, moved), "it stays");
}

/// **A part on an axis turns to a flat and keeps its slide**, which is all
/// that is left.
#[test]
fn a_flat_sets_a_part_on_its_axis_and_leaves_the_slide() {
    let scene = Scene::new("axis_turn", LEVER, PLATE, 0.4);
    let [on, to] = scene.reads();
    for opposed in [false, true] {
        let one = scene
            .one(
                &mated(on.axis(0.0), to.axis(0.0), false),
                &mated(facing(on.side()), facing(to.side()), opposed),
            )
            .expect("one mate says both");
        let at = [0.0, 0.75].map(|by| scene.placed(&one, vec![(Coord::SLIDE, len(by))]));
        let want = if opposed { -1.0 } else { 1.0 };
        for at in &at {
            assert!(at.on_the_axis() && (at.sides() - want).abs() < 1e-12);
        }
        let slid = at[1].at.translation - at[0].at.translation;
        assert!((slid.norm() - 0.75).abs() < 1e-9, "{slid:?}");
    }
}

/// **A flag and an axis across its line are a frame**, which stands where
/// its line passes the axis: a lever laid on the plate by its top and its
/// side, and then along that by its hole. Where the holes stand further from
/// the side on one part, the refusal says how far apart they end, and the
/// mate that it carries leaves them so.
#[test]
fn a_flag_and_an_axis_make_a_frame() {
    for (name, far, apart) in [("flag_axis", 1.4, 0.0), ("flag_axis_off", 0.6, 0.8)] {
        let scene = Scene::new(name, Arm { far, ..LEVER }, PLATE, 0.4);
        let [on, to] = scene.reads();
        let flush = scene
            .one(
                &mated(on.top(), to.top(), false),
                &mated(on.side(), to.side(), false),
            )
            .expect("a flag");
        let pinned = scene.one(&flush, &mated(on.axis(0.0), to.axis(0.0), false));
        let one = match pinned {
            Ok(one) => one,
            Err(refused) => {
                let Some(Gap::Distance(by)) = refused.apart() else {
                    panic!("{refused:?}")
                };
                assert!((by - apart).abs() < 1e-9 && apart > 0.0, "{by}");
                let said = refused.to_string();
                assert!(said.contains("stands 0.8 m apart"), "{said}");
                refused.one().expect("the mate").clone()
            }
        };
        let at = scene.placed(&one, Vec::new());
        assert!((at.sides() - 1.0).abs() < 1e-12);
        let (off, look) = (at.off(), at.to.linear * v(PLATE.side()));
        assert!((off.norm() - apart).abs() < 1e-9, "{name}: {off:?}");
        assert!(
            (off.dot(look).abs() - apart).abs() < 1e-9,
            "across the line"
        );
    }
}

/// **A flat that leans to the axis is read for its part across it**, and two
/// that lean alike are held whole. Where they differ, the refusal says by how
/// much and carries the mate, which stands the copy on its pivot with the
/// two flats in one upright plane but for their lean; and two that contradict
/// are told so, with no mate to take.
#[test]
fn a_flat_that_leans_is_read_for_its_part_across() {
    /// A block whose near side leans `by` over its height of one, by the
    /// corner of its foot that is its own origin.
    fn leaning(doc: ProfileDoc, by: f64) -> (ProfileDoc, RecipeNodeId) {
        let outline = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.5), (0.0, 1.5)];
        let (doc, body) = prism(doc, &outline, 1.0);
        let profile = match doc.node(body) {
            Some(Node::Extrude { profile, .. }) => *profile,
            other => panic!("{other:?}"),
        };
        fixture::insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(1.0),
                slide: [len(0.0), len(by)],
            },
        )
    }
    let turned = |by: f64| by.atan();
    for (on_by, to_by) in [(0.05, 0.05), (0.05, 0.0), (0.0, -0.05)] {
        let (doc, plate) = leaning(empty("lean"), to_by);
        let (doc, stood) = copy_of(doc, plate);
        let far = editor_core::Placed::unmated(vec![(Coord::spin(TargetAxis::Z), ang(0.4))]);
        let (doc, _) = fixture::write_bundle(doc, stood, far.bundle());
        let (doc, body) = leaning(doc, on_by);
        let (doc, copy) = copy_of(doc, body);
        let read = |body, on, by: f64| {
            let cells = Cells::of(&doc, body);
            let foot = cells.face([0.0; 3], [0.0, 0.0, -1.0]);
            let n = v([0.0, -1.0, by]) * (1.0 / 1.0_f64.hypot(by));
            let side = plane(on, &cells.face([0.0; 3], [n.x, n.y, n.z]));
            (
                pivot_at(on, &foot, &cells.vertex([0.0; 3])),
                facing(side),
                n,
            )
        };
        let (pin_on, side_on, n_on) = read(body, body, on_by);
        let (pin_to, side_to, n_to) = read(plate, stood, to_by);
        let ev = fixture::run(&doc, &EvalOptions::default());
        let ask = |opposed| {
            let held = mated(pin_on.clone(), pin_to.clone(), false);
            let by = mated(side_on.clone(), side_to.clone(), opposed);
            finer_mate(&doc, &ev, (&held, &by), Tol::witness())
        };
        let apart = (turned(on_by) - turned(to_by)).abs();
        let one = match ask(false) {
            Ok(one) => {
                assert!(apart == 0.0, "held whole");
                one.expect("a frame")
            }
            Err(refused) => {
                let Some(Gap::Angle(by)) = refused.apart() else {
                    panic!("{refused:?}")
                };
                assert!((by - apart).abs() < 1e-9, "{by} beside {apart}");
                assert!(
                    refused.to_string().contains("stands 2.862 deg apart"),
                    "{refused}"
                );
                refused.one().expect("the mate").clone()
            }
        };
        let mate = one.oriented(editor_core::Orientation::IDENTITY);
        let placed = written(&doc, copy, vec![mate], Vec::new()).expect("a frame mate");
        let (at, to) = (stands(&placed, copy), stands(&placed, stood));
        assert!(close(at.linear * v(UP), to.linear * v(UP)));
        let (a, b) = (at.linear * n_on, to.linear * n_to);
        assert!((a.cross(b).norm() - apart.sin()).abs() < 1e-9);
        assert!(
            a.cross(b).dot(to.linear * v(UP)).abs() < 1e-12,
            "no turn off"
        );
    }
}

/// **A direction along the axis ends no turn, and is refused**, by the way a
/// face looks and by the way an edge runs, beside a pivot and an axis.
#[test]
fn a_direction_along_the_axis_is_refused() {
    let scene = Scene::new("along", LEVER, PLATE, 0.4);
    let [on, to] = scene.reads();
    let run = |of: &Reads<'_>| RoleRead::through(of.axis(1.5), PoseRole::Direction);
    for held in [
        mated(on.pin(), to.pin(), false),
        mated(on.axis(0.0), to.axis(0.0), false),
    ] {
        for by in [
            mated(facing(on.top()), facing(to.top()), false),
            mated(run(&on), run(&to), false),
        ] {
            // `held` has that direction already, and says all the two do.
            let refused = scene.one(&held, &by).expect_err("no turn is ended");
            assert!(
                matches!(refused, NoFinerMate::OneSays { .. }),
                "{refused:?}"
            );
        }
        let askew = mated(facing(on.side()), facing(to.top()), false);
        let refused = scene.one(&held, &askew).expect_err("it runs along on one");
        let Some(NodeErrorKind::PoseDegenerate { construction }) = refused.error() else {
            panic!("{refused:?}")
        };
        assert!(
            construction
                .to_string()
                .contains("says nothing of the turn"),
            "{construction}"
        );
    }
}

/// **Two that contradict are refused with no mate to take**: a flat that
/// looks up along the axis on one part and as far down it on the other, with
/// the sense that would agree still to be written.
#[test]
fn senses_that_contradict_carry_no_mate() {
    let scene = Scene::new("contradict", LEVER, PLATE, 0.4);
    let [on, to] = scene.reads();
    let steep = |of: &Reads<'_>, by: f64| {
        pose(PoseDef::Spin {
            pose: RoleRead::through(of.axis(0.0), PoseRole::Direction),
            about: fixture::axis(cell(
                of.on,
                &of.cells.edge(
                    [of.arm.on_side()[0], of.arm.on_side()[1], 1.0],
                    [1.0, 0.0, 0.0],
                ),
            ))
            .into(),
            by: ang(by),
        })
    };
    let held = mated(on.pin(), to.pin(), false);
    let by = |o| mated(steep(&on, 0.5), steep(&to, core::f64::consts::PI - 0.5), o);
    let refused = scene.one(&held, &by(false)).expect_err("they contradict");
    assert!(matches!(refused, NoFinerMate::Opposite), "{refused:?}");
    assert!(refused.one().is_none() && refused.apart().is_none());
    assert!(scene.one(&held, &by(true)).is_ok(), "in the other sense");
}

/// **How near its axis a direction may run is what the copy it turns needs**:
/// its sine is held to the copy's arm over the run's rounding reach
/// (geom-core README, "Float rounding"), beside the band that every
/// direction is. A lever a few metres long is refused at a twentieth of that
/// and placed at fifty times it, on its hole and turned as asked; the
/// refusal names the direction to read instead.
#[test]
fn a_direction_near_its_axis_ends_the_turn_of_a_copy_it_can_hold() {
    let tol = Tol::witness();
    let scene = Scene::new("near", LEVER, PLATE, 0.4);
    let [on, to] = scene.reads();
    // The lever is about four metres across, and the two poses' own feet
    // stand within two of their origins.
    let least = 4.0 / tol.rounding_reach().get();
    let near = |of: &Reads<'_>, by: f64| {
        let side = of.cells.edge(
            [of.arm.on_side()[0], of.arm.on_side()[1], 1.0],
            [1.0, 0.0, 0.0],
        );
        pose(PoseDef::Spin {
            pose: RoleRead::through(of.axis(0.0), PoseRole::Direction),
            about: fixture::axis(cell(of.on, &side)).into(),
            by: ang(by),
        })
    };
    let tried = |by: f64| {
        let faced = |of: &Reads<'_>| cut_by(of.pin(), near(of, by).into());
        let mate = fixture::mate(faced(&on), faced(&to));
        written(&scene.doc, scene.copy, vec![mate], Vec::new()).expect("the door reads no angle")
    };
    let doc = tried(50.0 * least.max(tol.k() * tol.eps()));
    let (at, stood) = (stands(&doc, scene.copy), stands(&doc, scene.stood));
    assert!(
        close(at.linear * v(PLATE.side()), stood.linear * v(PLATE.side())),
        "turned as asked"
    );
    let short = least / 20.0;
    if short <= 2.0 * tol.k() * tol.eps() {
        test_utils::vacuity::stood_down(
            "a_direction_near_its_axis",
            "that a direction past the band is refused over the copy's reach: the band refuses it",
        );
        return;
    }
    let fault = refused(&tried(short), scene.copy);
    assert!(
        matches!(&fault, MateFault::Unleverable { refusal, .. }
            if matches!(**refusal, LeverRefusal::AlongItsAxis { .. })),
        "{fault:?}"
    );
    assert!(
        fault.to_string().contains("stands further across the axis")
            && fault.to_string().contains(" deg off it"),
        "{fault}"
    );
}

/// **A line that a direction was taken with is still the axis**: the pivot
/// that a plane cuts the flag's line to is the axis's own.
#[test]
fn a_flag_of_an_axis_has_the_axis_for_its_line() {
    let scene = Scene::new("line", LEVER, PLATE, 0.4);
    let [_, to] = scene.reads();
    let faced = cut_by(to.axis(0.0), facing(to.side()));
    let line = RoleRead::through(faced, PoseRole::Line);
    let made = pose(PoseDef::Cut {
        pose: line,
        by: to.top().into(),
    });
    let kind = |side: &RoleRead<Operand>| editor_core::mate::pin::side_kind(&scene.doc, side);
    assert_eq!(kind(&made.clone().into()), Some(VarKind::Pivot));
    let [on, _] = scene.reads();
    let mate = fixture::same(cut(on.axis(0.0), on.top()), made);
    let doc = written(
        &scene.doc,
        scene.copy,
        vec![mate],
        vec![(Coord::SPIN, ang(0.3))],
    )
    .expect("a pivot mate");
    let at = Stood {
        at: stands(&doc, scene.copy),
        to: stands(&doc, scene.stood),
        scene: &scene,
    };
    assert!(at.on_the_axis() && at.off().norm() < 1e-9);
}

/// **What each of the three cuts is**, over a plate whose near side leans
/// from its own axes. An axis taken with the side is the flag whose line is
/// the axis, whose plane faces as the side does. A pivot taken with it is the
/// frame at the pivot's point, the axis its `z` and the side's direction its
/// `x`. The side's flag, cut by a hole's axis, is the flag's own frame, stood
/// where its line comes nearest that hole.
#[test]
fn a_turn_ended_reads_as_the_axis_and_the_direction_it_was_given() {
    let arm = Arm { lean: 0.3, ..PLATE };
    let far = arm.far;
    let scene = Scene::new("turn_values", LEVER, arm, 0.0);
    let on = scene.plate.0;
    let read = Reads {
        cells: Cells::of(&scene.doc, on),
        on,
        arm: &scene.plate.1,
    };
    let flush = cut(read.side(), read.top());
    let made = values(
        &scene.doc,
        on,
        &[
            (cut_by(read.axis(0.0), facing(read.side())), PoseRole::Line),
            (cut_by(read.pin(), facing(read.side())), PoseRole::Z),
            (flush.clone(), PoseRole::Line),
            (cut(flush, read.axis(1.5)), PoseRole::Z),
        ],
    );
    let [flag, pivot, edge, stood] = <[_; 4]>::try_from(made).expect("four");
    let (side, up) = (v(read.arm.side()), v(UP));

    let [line, across, normal, foot] = flag_parts(flag);
    assert!(
        line.cross(up).norm() < 1e-9 && foot.norm() < 1e-9,
        "{line:?}"
    );
    assert!(close(normal, side), "faces as the side does: {normal:?}");
    assert!(close(across, normal.cross(line)), "{across:?}");

    let frame = |value| match value {
        Ok(PoseValue::Frame(at)) => at,
        other => panic!("a frame, not {other:?}"),
    };
    let pivot = frame(pivot);
    assert!(close(pivot.origin() - Point3::origin(), up));
    assert!(pivot.w().get().cross(up).norm() < 1e-9);
    assert!(close(pivot.u().get(), side), "{:?}", pivot.u());

    let stood = frame(stood);
    let [line, across, normal, _] = flag_parts(edge);
    let own = [stood.u(), stood.v(), stood.w()].map(|axis| axis.get());
    assert!(
        close(own[0], line) && close(own[1], across) && close(own[2], normal),
        "the flag's own frame: {own:?}"
    );
    // On the side's plane and the top's, beside the hole at (1.5, 0).
    let hole = v([1.5, 0.0, 1.0]);
    let nearest = hole - side * (hole.dot(side) - far);
    let at = stood.origin() - Point3::origin();
    assert!(close(at, nearest), "{at:?} beside {nearest:?}");
}

/// **A direction turned over beneath a flag leaves the flag's line alone**,
/// inside a pose that a copy carries too: the line is the axis, which reads no
/// flip of the direction, so a mate of it is taken and slides the same way.
#[test]
fn a_direction_turned_over_leaves_the_axis_it_was_taken_with() {
    let scene = Scene::new("carried", LEVER, PLATE, 0.4);
    let (plate, arm) = &scene.plate;
    let cells = Cells::of(&scene.doc, *plate);
    let [on, _] = scene.reads();
    let hole = || fixture::axis(cell(*plate, &cells.edge([0.0, 0.0, 1.0], UP)));
    let ahead = facing(plane(*plate, &cells.face(arm.on_side(), arm.side())));
    let turned = pose(PoseDef::Flip {
        pose: ahead.clone(),
    });
    let at = [ahead, turned.into()].map(|by| {
        let line = RoleRead::through(cut_by(hole(), by), PoseRole::Line);
        let to = pose(PoseDef::Carried {
            copy: Operand::output(scene.stood, 0),
            pose: line,
        });
        let mate = fixture::same(on.axis(0.0), to);
        let values = vec![(Coord::SLIDE, len(0.3)), (Coord::SPIN, ang(0.2))];
        let doc = written(&scene.doc, scene.copy, vec![mate], values).expect("the line's sense");
        stands(&doc, scene.copy)
    });
    let [plain, over] = at;
    assert!(
        close(plain.translation, over.translation),
        "{plain:?} {over:?}"
    );
    assert!(close(plain.linear.c0, over.linear.c0), "{plain:?} {over:?}");
}

/// A block with no edge along its own axes: its foot turned by `turn` in its
/// plane, and its uprights leaning.
struct Askew {
    turn: f64,
}

impl Askew {
    fn corner(&self, x: f64, y: f64) -> (f64, f64) {
        let (s, c) = self.turn.sin_cos();
        (x * c - y * s, x * s + y * c)
    }

    fn up(&self) -> [f64; 3] {
        let (x, y) = self.corner(0.35, -0.2);
        [x, y, 0.9]
    }

    fn insert(&self, doc: ProfileDoc) -> (ProfileDoc, RecipeNodeId) {
        let feet = [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (0.0, 2.0)];
        let outline: Vec<_> = feet.iter().map(|&(x, y)| self.corner(x, y)).collect();
        let (doc, profile) = fixture::insert(doc, Node::Profile(fixture::desc(vec![outline])));
        let [x, y, z] = self.up();
        fixture::insert(
            doc,
            Node::Extrude {
                profile: profile.into(),
                distance: len(z),
                slide: [len(x), len(y)],
            },
        )
    }
}

/// **A turn read off a turn is divided by both sines**: a direction ends a
/// turn a little off one axis, and the pose it makes ends a second as little
/// off another. Each alone is far enough across for the copy, and the two in a
/// row are held to their product: refused where that is too little, from
/// either side of the mate, and where they are not, on the copy's twin to the
/// tolerance. The axes lie along none of the parts' own, where rounding
/// would leave the error out.
#[test]
fn two_turns_in_a_row_are_held_to_the_product_of_their_sines() {
    let tol = Tol::witness();
    let (mine, its) = (Askew { turn: 0.7311 }, Askew { turn: 0.2093 });
    let (doc, plate) = its.insert(empty("in_a_row"));
    let (doc, stood) = copy_of(doc, plate);
    let bundle = editor_core::Placed::unmated(vec![
        (Coord::spin(TargetAxis::Z), ang(1.1)),
        (Coord::spin(TargetAxis::Y), ang(-0.6)),
    ]);
    let (doc, _) = fixture::write_bundle(doc, stood, bundle.bundle());
    let (doc, body) = mine.insert(doc);
    let (doc, copy) = copy_of(doc, body);
    let cells = [(&mine, body), (&its, plate)].map(|(of, body)| (of, Cells::of(&doc, body)));
    // The pin at the foot's corner about the front's normal, leaned `by`
    // about the front's low edge; and what ends its turn, by how many turns
    // `by` off an axis: the front's own normal, or a normal that was itself
    // the way an upright leaned by as much looks from the upright.
    let side = |nth: usize, node, by: f64, twice: bool| {
        let (of, at) = &cells[nth];
        let (run, up) = (of.corner(1.0, 0.0), of.up());
        let along = [run.0, run.1, 0.0];
        let out = v(along).cross(v(up));
        let out = out * (1.0 / out.norm());
        let front = at.face([0.0; 3], [out.x, out.y, out.z]);
        let low = || fixture::axis(cell(node, &at.edge([0.0; 3], along)));
        let long = v(up).norm();
        let upright = || fixture::axis(cell(node, &at.edge([0.0; 3], up.map(|c| c / long))));
        let leaned = |pose: RoleRead<Operand>| {
            self::pose(PoseDef::Spin {
                pose,
                about: low().into(),
                by: ang(by),
            })
        };
        let pin = leaned(pivot_at(node, &front, &at.vertex([0.0; 3])).into());
        let looks = facing(plane(node, &front));
        if !twice {
            return cut_by(pin, looks);
        }
        let near = leaned(RoleRead::through(upright(), PoseRole::Direction));
        let flag = cut_by(upright(), near.into());
        let read = pose(PoseDef::Slide {
            pose: RoleRead::through(flag, PoseRole::Plane),
            along: looks,
            by: len(0.0),
        });
        cut_by(pin, facing(read))
    };
    let placed =
        |on, to| written(&doc, copy, vec![fixture::mate(on, to)], Vec::new()).expect("the door");
    let both = |by, twice| placed(side(0, body, by, twice), side(1, stood, by, twice));
    // The copy is about five metres across.
    let least = 5.0 / tol.rounding_reach().get();
    let floor = tol.k() * tol.eps();
    let near = (0.3 * least.sqrt()).max(1.5 * floor);
    assert!(near > 4.0 * least, "one alone is far enough");
    assert!(near * near < least / 3.0, "and two are not");

    let off = |doc: &ProfileDoc| {
        let (at, to) = (stands(doc, copy), stands(doc, stood));
        let feet = [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (0.0, 2.0)];
        feet.into_iter()
            .map(|(x, y)| {
                let corner = |of: &Askew| p([of.corner(x, y).0, of.corner(x, y).1, 0.0]);
                (at.transform_point(corner(&mine)) - to.transform_point(corner(&its))).norm()
            })
            .fold(0.0, f64::max)
    };
    let one = off(&both(near, false));
    assert!(one < tol.eps(), "one near its axis: {one:e}");
    let far = off(&both(20.0 * near, true));
    assert!(far < tol.eps(), "two, far enough together: {far:e}");
    // The line of a flag of such a frame's own `x` is that `x`, however far
    // across it the flag's direction runs.
    let flag_of_x = |nth: usize, node| {
        let (of, at) = &cells[nth];
        let run = of.corner(1.0, 0.0);
        let low = fixture::axis(cell(node, &at.edge([0.0; 3], [run.0, run.1, 0.0])));
        pose(PoseDef::Cut {
            pose: RoleRead::through(side(nth, node, near, true), PoseRole::X),
            by: RoleRead::through(low, PoseRole::Direction),
        })
    };
    let x_of = |nth, node| RoleRead::through(flag_of_x(nth, node), PoseRole::Line);
    // And the flag's turn, though its direction is square to the axis, is no
    // better known than the axis.
    let faced = fixture::mate(flag_of_x(0, body), flag_of_x(1, stood));
    let faced = written(&doc, copy, vec![faced], vec![(Coord::SLIDE, len(0.0))]);
    let faced = faced.expect("the door");
    let along = fixture::same(x_of(0, body), x_of(1, stood));
    let free = vec![(Coord::SLIDE, len(0.0)), (Coord::SPIN, ang(0.0))];
    let along = written(&doc, copy, vec![along], free).expect("the door");
    let level = 1.0;
    for (what, doc) in [
        ("both sides", both(near, true)),
        ("the line of an axis turned so", along),
        ("a direction square to such an axis", faced),
        (
            "the copy's",
            placed(side(0, body, near, true), side(1, stood, level, true)),
        ),
        (
            "the target's",
            placed(side(0, body, level, true), side(1, stood, near, true)),
        ),
    ] {
        let fault = refused(&doc, copy);
        assert!(
            matches!(&fault, MateFault::Unleverable { refusal, .. }
                if matches!(**refusal, LeverRefusal::AlongItsAxis { across, least: held, turns: 2.. }
                    if across < held)),
            "{what}: {fault:?}"
        );
        // It names the earlier turn, and no angle, since none is so small.
        let said = fault.to_string();
        assert!(
            said.contains("the earliest of those turns") && !said.contains(" deg"),
            "{said}"
        );
    }
}
