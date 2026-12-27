//! The value chart reads a written orientation (D10 `[placement.values]`,
//! `work/msolve/the-value-chart-reads-a-written-orientation.md`).
//!
//! Beside a mate fixing a direction `d`, the mate's orientation `O` puts
//! the copy's mated direction at `O·d_c`, and the least turn carries that
//! onto `d`: the slides run along the target's axes as the least turn
//! carries them, and the spin is the turn left about the target's own
//! direction, whatever the mate's sense. The one pole is
//! the orientation written backwards, which refuses in its band, naming
//! the orientation to write; nothing refuses short of it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture;
use editor_core::pose::PoseDef;
use editor_core::{
    CapEnd, Coord, DocumentId, EvalOptions, MateFault, Node, Operand, Orientation, Placed,
    ProfileDoc, RecipeNodeId, SignedAxis, StableName, TargetAxis,
};
use editor_core::{Dimension, Formula};
use fixture::{head, head_at, insert, len, on_frame, solve};
use geom_core::Tol;

/// A box `x` by `y` by `z` on its own xy, at its own origin.
fn block(doc: ProfileDoc, x: f64, y: f64, z: f64) -> (ProfileDoc, RecipeNodeId) {
    let (doc, profile) = on_frame(
        doc,
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        vec![vec![(0.0, 0.0), (x, 0.0), (x, y), (0.0, y)]],
    );
    insert(
        doc,
        Node::Extrude {
            profile: profile.into(),
            distance: len(z),
            slide: editor_core::straight(),
        },
    )
}

/// The name of `body`'s planar face through `at` with outward normal
/// `normal`, both in its own coordinates.
fn face(doc: &ProfileDoc, body: RecipeNodeId, at: [f64; 3], normal: [f64; 3]) -> StableName {
    let read = editor_core::test_support::plane_on(doc, body, at, normal, Tol::witness()).read;
    let Operand::Pose(def) = read else {
        panic!("a plane read: {read:?}")
    };
    let PoseDef::Plane {
        face: Operand::Select { names, .. },
    } = *def
    else {
        panic!("a plane of one face")
    };
    names[0].clone()
}

/// What placing the hung boss came to: its frame, or the fault.
type Hung = Result<geom_core::RigidMotion<f64>, MateFault>;

/// **A unit boss hung under plate copy `B`**: a 20 × 10 × 2 plate in the
/// world turned `tilt` about the world's `about`, and a unit boss whose
/// top rests against `B`'s bottom face (outward `−z`, so the mated
/// direction, opposed, is `B`'s `+z`), under `orient`, with
/// `Slide(X) = 10` and the other slide and the spin `0`.
fn hung(tilt: f64, about: TargetAxis, orient: Orientation) -> Hung {
    let (doc, placement) = hung_doc(tilt, about, orient);
    let poses = solve(&doc, &EvalOptions::default(), Tol::witness());
    match poses.fault(placement) {
        Some(fault) => Err(fault.clone()),
        None => Ok(poses
            .placement(&doc, placement)
            .expect("the boss is placed")),
    }
}

/// The document [`hung`] solves, and the boss's placement.
fn hung_doc(tilt: f64, about: TargetAxis, orient: Orientation) -> (ProfileDoc, RecipeNodeId) {
    let doc = ProfileDoc::empty(DocumentId::derive("value-chart-hung"), Tol::witness());
    let (doc, plate) = block(doc, 20.0, 10.0, 2.0);
    let (doc, boss) = block(doc, 1.0, 1.0, 1.0);
    let bottom = face(&doc, plate, [10.0, 5.0, 0.0], [0.0, 0.0, -1.0]);
    let (doc, b) = fixture::in_world_by(
        doc,
        plate,
        Placed::unmated(vec![(Coord::Spin(Some(about)), fixture::ang(tilt))]).values,
    );
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(boss))),
    );
    let top = fixture::fname(
        boss,
        editor_core::test_support::cap_role(&doc, boss, CapEnd::End, geom_core::Tol::witness()),
    );
    let mut mate = fixture::rest(head(top), head_at(b, bottom));
    mate.sensed = Some(editor_core::Sensed {
        sense: editor_core::MateSense::Opposed,
        orient,
    });
    let placed = Placed {
        mates: vec![mate],
        values: vec![
            (Coord::slide(TargetAxis::X), len(10.0)),
            (
                Coord::slide(TargetAxis::Y),
                Formula::zero(Dimension::Length),
            ),
            (Coord::SPIN, Formula::zero(Dimension::Angle)),
        ],
    };
    let (doc, _) = fixture::write_bundle(doc, placement, placed.bundle());
    (doc, placement)
}

/// The orientation putting the copy's `x` along `x` and its `z` along
/// `z`.
fn oriented(x: SignedAxis, z: SignedAxis) -> Orientation {
    Orientation::new(x, z).expect("x and z lie along two axes")
}

/// **The antipode rows: a boss hung under a tilted plate stays put.** The
/// plate turned by a tilt from 1e-12 to 0.1 about the world's `x` or `y`,
/// either sign: the boss's origin stays within `O(tilt)` of `x = +10`,
/// and the map is continuous through zero — each tilt's origin within
/// `O(tilt)` of the untilted one's, on both sides.
///
/// *Breaks if* the chart has a pole short of the orientation written
/// backwards: a chart turning the target's `+z` onto a mated direction
/// near its `−z` puts the boss at `x ≈ −10` for a tilt of 1e-9.
#[test]
fn a_boss_hung_under_a_tilted_plate_stays_within_its_tilt_of_its_place() {
    let level = hung(0.0, TargetAxis::Y, Orientation::IDENTITY).expect("the boss hangs level");
    assert!(
        (level.origin().to_array()[0] - 10.0).abs() < 1e-12,
        "level, the boss stands at x = +10: {:?}",
        level.origin().to_array()
    );
    for about in [TargetAxis::X, TargetAxis::Y] {
        for magnitude in [1e-12, 1e-9, 1e-6, 1e-3, 0.1] {
            for tilt in [magnitude, -magnitude] {
                let at = hung(tilt, about, Orientation::IDENTITY)
                    .unwrap_or_else(|f| panic!("{about:?} {tilt:e}: the boss hangs: {f}"));
                // The slide runs along x carried by the least turn, and
                // the boss's origin sits one unit below the plate's
                // bottom along the mated direction: each moves by at most
                // its lever times the tilt.
                assert!(
                    (at.origin().to_array()[0] - 10.0).abs() <= 11.0 * tilt.abs() + 1e-12,
                    "{about:?} {tilt:e}: the boss stays near x = +10: {:?}",
                    at.origin().to_array()
                );
                let moved = (0..3)
                    .map(|i| (at.origin().to_array()[i] - level.origin().to_array()[i]).abs())
                    .fold(0.0_f64, f64::max);
                assert!(
                    moved <= 11.0 * tilt.abs() + 1e-12,
                    "{about:?} {tilt:e}: continuous through zero, moved {moved:e}"
                );
            }
        }
    }
}

/// **The pole band refuses, naming the orientation to write.** The boss
/// hung under the plate with its orientation written backwards (its `z`
/// along `−z`, so the least turn would have to carry `−z` onto the mated
/// `+z`): at the plate's tilt of 0 and of 1e-12, inside the band about the
/// pole, the placement refuses `Backwards`, naming the orientation it
/// was written with and the identity to write; at a tilt of 0.1, clear of
/// the band, it is placed — by the least turn, nearly a half turn — and
/// does not refuse.
///
/// *Breaks if* the pole is answered (a half turn about an arbitrary
/// axis), a refusal names another orientation, or a tilt short of the
/// band refuses.
#[test]
fn the_pole_band_refuses_naming_the_orientation_to_write() {
    let backwards = oriented(SignedAxis::PlusX, SignedAxis::MinusZ);
    for tilt in [0.0, 1e-12] {
        match hung(tilt, TargetAxis::Y, backwards) {
            Err(MateFault::Backwards { orient, write, .. }) => {
                assert_eq!(orient, backwards, "{tilt:e}: names the orientation written");
                assert_eq!(
                    write,
                    Orientation::IDENTITY,
                    "{tilt:e}: names the one to write"
                );
                let said = MateFault::Backwards {
                    mate: editor_core::MateRef::new(
                        RecipeNodeId::WORLD,
                        editor_core::ConstraintId::placeholder(1),
                    ),
                    orient,
                    write,
                }
                .to_string();
                assert!(
                    said.contains("x: +x, z: +z"),
                    "{tilt:e}: the sentence names it: {said}"
                );
            }
            other => panic!("{tilt:e}: the pole band refuses Backwards, got {other:?}"),
        }
    }
    let clear = hung(0.1, TargetAxis::Y, backwards);
    assert!(
        clear.is_ok(),
        "a tilt clear of the band is placed: {clear:?}"
    );
}

/// **A floor swept through a quarter turn moves its copy continuously.**
/// A box resting on a floor turned about the world's `x` by every
/// degree from 0° to 90°, at values `(3, 4, 30°)`: from one degree to
/// the next the box's origin and axes move by at most the floor's own
/// lever on them — no jump anywhere on the sweep, the quarter turn,
/// where the floor is a wall, included.
///
/// *Breaks if* the chart has a branch short of the pole: a reference
/// axis chosen per direction jumps where its choice changes.
#[test]
fn a_floor_swept_through_a_quarter_turn_moves_its_copy_continuously() {
    let at = |degrees: f64| -> geom_core::RigidMotion<f64> {
        let doc = ProfileDoc::empty(DocumentId::derive("value-chart-sweep"), Tol::witness());
        let (doc, body) = block(doc, 1.0, 1.0, 1.0);
        let (doc, floor, _) = fixture::floor(
            doc,
            vec![(
                Coord::Spin(Some(TargetAxis::X)),
                fixture::ang(degrees.to_radians()),
            )],
        );
        let (doc, placement) = insert(
            doc,
            fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
        );
        let bottom = fixture::fname(
            body,
            editor_core::test_support::cap_role(
                &doc,
                body,
                CapEnd::Start,
                geom_core::Tol::witness(),
            ),
        );
        let mate = fixture::opposed(fixture::plane(head(bottom)), floor);
        let placed = Placed {
            mates: vec![mate],
            values: vec![
                (Coord::slide(TargetAxis::X), len(3.0)),
                (Coord::slide(TargetAxis::Y), len(4.0)),
                (Coord::SPIN, fixture::ang(30.0_f64.to_radians())),
            ],
        };
        let (doc, _) = fixture::write_bundle(doc, placement, placed.bundle());
        solve(&doc, &EvalOptions::default(), Tol::witness())
            .placement(&doc, placement)
            .unwrap_or_else(|r| panic!("{degrees}°: the box rests on the floor: {r:?}"))
    };
    let step = 1.0_f64.to_radians();
    let mut last = at(0.0);
    for degree in 1..=90 {
        let now = at(f64::from(degree));
        let moved = (0..3)
            .map(|i| (now.origin().to_array()[i] - last.origin().to_array()[i]).abs())
            .chain((0..3).flat_map(|c| {
                (0..3).map(move |r| {
                    (now.linear().to_cols_array()[c][r] - last.linear().to_cols_array()[c][r]).abs()
                })
            }))
            .fold(0.0_f64, f64::max);
        // The origin sits at most five units from the floor's axis, so a
        // degree of the floor moves it by at most 5·step, and an axis by
        // at most 2·step.
        assert!(
            moved <= 6.0 * step,
            "{degree}°: the copy moved {moved:e} for one degree of the floor"
        );
        last = now;
    }
}

/// **A rest spins about the target's own direction, and a flip on
/// either side refuses.** A unit box rests on a level floor at values
/// `(3, 4, 0.5)`, an opposed plane mate: the positive spin turns it
/// counter-clockwise seen from `+z`, the floor's own normal, so its `x`
/// lies at `(cos 0.5, sin 0.5, 0)`. The same contact spelled as a plain
/// mate with a flip on either side — on the floor's plane, or on the
/// box's bottom — refuses at the door `Reversed`, naming the side and
/// the sense to write: a mate's sense is held, never spelled by a flip
/// on its side (D10 `[placement.mates]`).
///
/// *Breaks if* the spin turns about the mated direction reversed, which
/// points down and turns the box clockwise, or the door admits a
/// reversing flip on a side of a mate that holds a sense.
#[test]
fn a_rest_spins_about_its_targets_direction_and_a_flip_on_a_side_refuses() {
    let spin = 0.5_f64;
    let doc = ProfileDoc::empty(DocumentId::derive("value-chart-flip-side"), Tol::witness());
    let (doc, body) = block(doc, 1.0, 1.0, 1.0);
    let (doc, floor, _) = fixture::floor(doc, Vec::new());
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
    );
    let bottom = fixture::plane(head(fixture::fname(
        body,
        editor_core::test_support::cap_role(&doc, body, CapEnd::Start, geom_core::Tol::witness()),
    )));
    let placed = |mate| Placed {
        mates: vec![mate],
        values: vec![
            (Coord::slide(TargetAxis::X), len(3.0)),
            (Coord::slide(TargetAxis::Y), len(4.0)),
            (Coord::SPIN, fixture::ang(spin)),
        ],
    };
    let rest = placed(fixture::opposed(bottom.clone(), floor.clone()));
    let (rested, _) = fixture::write_bundle(doc.clone(), placement, rest.bundle());
    let at = solve(&rested, &EvalOptions::default(), Tol::witness())
        .placement(&rested, placement)
        .unwrap_or_else(|r| panic!("the box rests: {r:?}"));
    let x = at.linear().to_cols_array()[0];
    assert!(
        (x[0] - spin.cos()).abs() < 1e-12
            && (x[1] - spin.sin()).abs() < 1e-12
            && x[2].abs() < 1e-12,
        "a positive spin turns the box counter-clockwise seen from +z: x = {x:?}"
    );
    assert!(
        (at.origin().to_array()[0] - 3.0).abs() < 1e-12
            && (at.origin().to_array()[1] - 4.0).abs() < 1e-12,
        "the box stands at its slides: {at:?}"
    );
    for (side, mate) in [
        (
            editor_core::MateSide::On,
            fixture::same(fixture::flip(bottom.clone()), floor.clone()),
        ),
        (
            editor_core::MateSide::To,
            fixture::same(bottom.clone(), fixture::flip(floor.clone())),
        ),
    ] {
        let fault = fixture::bundle_refusal(&doc, placement, placed(mate).bundle());
        assert!(
            matches!(
                fault,
                MateFault::Reversed { how: editor_core::mate::Reversal { side: s, write: editor_core::MateSense::Opposed, .. }, .. } if s == side
            ),
            "a flip on the {side:?} side refuses Reversed, naming the sense opposed: {fault:?}"
        );
        assert!(
            fault.to_string().contains("write the sense opposed"),
            "the refusal names the sense to write: {fault}"
        );
    }
}

/// **A carried flip turns the spin as the sense does** (D10
/// `[placement.values]`: the spin undoes every flip along the target's
/// definition, carried or not). A unit box rests on a plate copy's top,
/// read through the copy as a carried pose, at values `(3, 4, 30°)`:
/// once opposed to the carried top, once the same way as the carried
/// top flipped — the flip inside the carried pose, which the door's
/// walk does not reach. The two land as one, to the rounding.
///
/// *Breaks if* the spin's axis stops its walk at a carried pose, which
/// turns the second box the other way about the plate's normal.
#[test]
fn a_carried_flip_and_an_opposed_sense_spin_alike() {
    let spin = 30.0_f64.to_radians();
    let doc = ProfileDoc::empty(DocumentId::derive("value-chart-carried"), Tol::witness());
    let (doc, plate) = block(doc, 20.0, 10.0, 2.0);
    let (doc, body) = block(doc, 1.0, 1.0, 1.0);
    let top = face(&doc, plate, [10.0, 5.0, 2.0], [0.0, 0.0, 1.0]);
    let (doc, sub) = fixture::in_world_by(
        doc,
        plate,
        Placed::unmated(vec![(Coord::Spin(Some(TargetAxis::X)), fixture::ang(0.3))]).values,
    );
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
    );
    let own_top = fixture::plane(Operand::select(Operand::output(plate, 0), vec![top]));
    let carried = |pose: Operand| {
        Operand::Pose(Box::new(PoseDef::Carried {
            copy: Operand::output(sub, 0),
            pose: pose.into(),
        }))
    };
    let bottom = fixture::plane(head(fixture::fname(
        body,
        editor_core::test_support::cap_role(&doc, body, CapEnd::Start, geom_core::Tol::witness()),
    )));
    let at = |mate| -> geom_core::RigidMotion<f64> {
        let placed = Placed {
            mates: vec![mate],
            values: vec![
                (Coord::slide(TargetAxis::X), len(3.0)),
                (Coord::slide(TargetAxis::Y), len(4.0)),
                (Coord::SPIN, fixture::ang(spin)),
            ],
        };
        let (doc, _) = fixture::write_bundle(doc.clone(), placement, placed.bundle());
        solve(&doc, &EvalOptions::default(), Tol::witness())
            .placement(&doc, placement)
            .unwrap_or_else(|r| panic!("the box rests on the carried top: {r:?}"))
    };
    let opposed = at(fixture::opposed(bottom.clone(), carried(own_top.clone())));
    let same = at(fixture::same(bottom, carried(fixture::flip(own_top))));
    for c in 0..3 {
        for r in 0..3 {
            assert!(
                (opposed.linear().to_cols_array()[c][r] - same.linear().to_cols_array()[c][r])
                    .abs()
                    < 1e-12,
                "one turn: {opposed:?} vs {same:?}"
            );
        }
        assert!(
            (opposed.origin().to_array()[c] - same.origin().to_array()[c]).abs() < 1e-12,
            "one place: {opposed:?} vs {same:?}"
        );
    }
}

/// **A standoff runs along its target's own direction** (D10
/// `[placement.mates]`). A unit box rests, opposed, on a level floor's
/// top slid `0.5` along its own normal: the box stands at `z = 0.5`,
/// above the floor. The two spellings that used to carry the rest's flip
/// inside the standoff — the slid top flipped, and the flipped top slid
/// along its own (flipped) normal, which stood the box at `0.5` and at
/// `−0.5` — each read the target reversed, and refuse at the door
/// `Reversed`, naming the sense to write.
///
/// *Breaks if* the standoff's sign depends on where a flip was nested.
#[test]
fn a_standoff_runs_along_its_targets_own_direction() {
    use editor_core::pose::{PoseRole, RoleRead};
    let doc = ProfileDoc::empty(DocumentId::derive("value-chart-standoff"), Tol::witness());
    let (doc, body) = block(doc, 1.0, 1.0, 1.0);
    let (doc, floor, _) = fixture::floor(doc, Vec::new());
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
    );
    let bottom = fixture::plane(head(fixture::fname(
        body,
        editor_core::test_support::cap_role(&doc, body, CapEnd::Start, geom_core::Tol::witness()),
    )));
    let slid = |pose: Operand| {
        Operand::Pose(Box::new(PoseDef::Slide {
            pose: RoleRead::plain(pose.clone()),
            along: RoleRead::through(pose, PoseRole::Normal),
            by: len(0.5),
        }))
    };
    let placed = |mate| {
        Placed {
            mates: vec![mate],
            values: vec![
                (Coord::slide(TargetAxis::X), len(0.0)),
                (Coord::slide(TargetAxis::Y), len(0.0)),
                (Coord::SPIN, fixture::ang(0.0)),
            ],
        }
        .bundle()
    };
    let (stood, _) = fixture::write_bundle(
        doc.clone(),
        placement,
        placed(fixture::opposed(bottom.clone(), slid(floor.clone()))),
    );
    let at = solve(&stood, &EvalOptions::default(), Tol::witness())
        .placement(&stood, placement)
        .unwrap_or_else(|r| panic!("the box stands off the floor: {r:?}"));
    assert!(
        (at.origin().to_array()[2] - 0.5).abs() < 1e-12,
        "the standoff stands the box 0.5 above the floor: {at:?}"
    );
    for (what, to) in [
        ("the slid top flipped", fixture::flip(slid(floor.clone()))),
        ("the flipped top slid", slid(fixture::flip(floor.clone()))),
    ] {
        let fault =
            fixture::bundle_refusal(&doc, placement, placed(fixture::same(bottom.clone(), to)));
        assert!(
            matches!(
                fault,
                MateFault::Reversed {
                    how: editor_core::mate::Reversal {
                        side: editor_core::MateSide::To,
                        write: editor_core::MateSense::Opposed,
                        ..
                    },
                    ..
                }
            ),
            "{what}: refuses Reversed, naming the sense opposed: {fault:?}"
        );
    }
}

/// **A frame's flip counts where a sensed side reads its reversed
/// plane.** A frame's flip is a half-turn about its own x: read whole it
/// is another frame, but read through its xy or zx plane it reverses
/// that plane, so a rest on `(Flip F).xy` refuses `Reversed`, naming
/// the sense to write, as a rest on a flipped plane does. Its yz plane,
/// normal the kept x, is the unflipped frame's, and the door admits it.
///
/// *Breaks if* a flip reaches a sensed side through a frame's role
/// uncounted, so the mate places the copy against the sense it holds.
#[test]
fn a_frames_flip_counts_through_a_plane_it_reverses() {
    use editor_core::pose::{PoseRole, RoleRead};
    let doc = ProfileDoc::empty(DocumentId::derive("value-chart-frame-flip"), Tol::witness());
    let (doc, body) = block(doc, 1.0, 1.0, 1.0);
    let (doc, _, slab) = fixture::floor(doc, Vec::new());
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
    );
    let bottom = fixture::plane(head(fixture::fname(
        body,
        editor_core::test_support::cap_role(&doc, body, CapEnd::Start, geom_core::Tol::witness()),
    )));
    let frame =
        fixture::plane_on_frame(&doc, Operand::output(slab, 0), [0.0; 3], [0.0, 0.0, 1.0]).read;
    let placed = |to| {
        Placed {
            mates: vec![fixture::opposed(bottom.clone(), to)],
            values: vec![
                (Coord::slide(TargetAxis::X), len(0.0)),
                (Coord::slide(TargetAxis::Y), len(0.0)),
                (Coord::SPIN, fixture::ang(0.0)),
            ],
        }
        .bundle()
    };
    for role in [PoseRole::Xy, PoseRole::Zx] {
        let fault = fixture::bundle_refusal(
            &doc,
            placement,
            placed(RoleRead::through(fixture::flip(frame.clone()), role)),
        );
        assert!(
            matches!(
                fault,
                MateFault::Reversed {
                    how: editor_core::mate::Reversal {
                        side: editor_core::MateSide::To,
                        other: None,
                        write: editor_core::MateSense::Same,
                        ..
                    },
                    ..
                }
            ),
            "{role:?} of the flipped frame refuses Reversed, naming the sense same: {fault:?}"
        );
    }
    // The yz plane's normal is the frame's x, which its flip keeps.
    let _ = fixture::write_bundle(
        doc,
        placement,
        placed(RoleRead::through(fixture::flip(frame), PoseRole::Yz)),
    );
}

/// **A flip on each side of a sensed mate sends the author round once.**
/// Both sides read reversed: the two flips cancel, so the recourse reads
/// both unflipped and keeps the sense the mate holds, rather than
/// writing the other sense and refusing again on the other side.
///
/// *Breaks if* the recourse names one side and the other sense, so the
/// mate written as it says refuses again.
#[test]
fn a_flip_on_each_side_keeps_the_sense() {
    let doc = ProfileDoc::empty(
        DocumentId::derive("value-chart-both-flipped"),
        Tol::witness(),
    );
    let (doc, body) = block(doc, 1.0, 1.0, 1.0);
    let (doc, floor, _) = fixture::floor(doc, Vec::new());
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
    );
    let bottom = fixture::plane(head(fixture::fname(
        body,
        editor_core::test_support::cap_role(&doc, body, CapEnd::Start, geom_core::Tol::witness()),
    )));
    let fault = fixture::bundle_refusal(
        &doc,
        placement,
        Placed {
            mates: vec![fixture::opposed(
                fixture::flip(bottom),
                fixture::flip(floor),
            )],
            values: vec![
                (Coord::slide(TargetAxis::X), len(0.0)),
                (Coord::slide(TargetAxis::Y), len(0.0)),
                (Coord::SPIN, fixture::ang(0.0)),
            ],
        }
        .bundle(),
    );
    assert!(
        matches!(
            fault,
            MateFault::Reversed {
                how: editor_core::mate::Reversal {
                    side: editor_core::MateSide::On,
                    other: Some(_),
                    write: editor_core::MateSense::Opposed,
                    ..
                },
                ..
            }
        ),
        "both sides reversed: read both unflipped, keep the sense: {fault:?}"
    );
    assert!(
        fault
            .to_string()
            .contains("read both unflipped, and keep the sense opposed"),
        "{fault}"
    );
}

/// **A side a load hands reversed under a sensed mate refuses, typed, at
/// evaluation.** The load door does not walk a side's definition, so a
/// document whose mate reads a flipped standoff loads; its placement
/// refuses `Reversed` where its bundle folds, naming the `to` side and
/// the sense to write. The document is written legal (the box resting
/// opposed on a standoff, a split of the floor by a flipped plane) and
/// the two reads swapped in its saved nodes.
///
/// *Breaks if* a reversed side reaches the fold and places the copy by
/// the flipped plane, turned over against the sense the mate holds.
#[test]
fn a_side_a_load_hands_reversed_refuses_typed_at_evaluation() {
    use editor_core::pose::{PoseRole, RoleRead};
    use editor_core::{load, save};
    fn swap(v: &mut serde_json::Value, a: &serde_json::Value, b: &serde_json::Value) -> usize {
        if v == a {
            *v = b.clone();
            return 1;
        }
        if v == b {
            *v = a.clone();
            return 1;
        }
        match v {
            serde_json::Value::Object(map) => map.values_mut().map(|x| swap(x, a, b)).sum(),
            serde_json::Value::Array(items) => items.iter_mut().map(|x| swap(x, a, b)).sum(),
            _ => 0,
        }
    }
    let doc = ProfileDoc::empty(
        DocumentId::derive("value-chart-reversed-load"),
        Tol::witness(),
    );
    let (doc, body) = block(doc, 1.0, 1.0, 1.0);
    let (doc, floor, slab) = fixture::floor(doc, Vec::new());
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
    );
    let slid = |pose: Operand, by: f64| {
        Operand::Pose(Box::new(PoseDef::Slide {
            pose: RoleRead::plain(pose.clone()),
            along: RoleRead::through(pose, PoseRole::Normal),
            by: len(by),
        }))
    };
    let (doc, split) = insert(
        doc,
        Node::Split {
            target: editor_core::BodyRead::plain(Operand::output(slab, 0)),
            tool: RoleRead::plain(fixture::flip(slid(floor.clone(), -0.5))),
        },
    );
    let bottom = fixture::plane(head(fixture::fname(
        body,
        editor_core::test_support::cap_role(&doc, body, CapEnd::Start, geom_core::Tol::witness()),
    )));
    let (doc, mates) = fixture::write_bundle(
        doc,
        placement,
        Placed {
            mates: vec![fixture::opposed(bottom, slid(floor, 0.5))],
            values: vec![
                (Coord::slide(TargetAxis::X), len(0.0)),
                (Coord::slide(TargetAxis::Y), len(0.0)),
                (Coord::SPIN, fixture::ang(0.0)),
            ],
        }
        .bundle(),
    );
    let to = fixture::constraint(&doc, mates[0]).to.read;
    let Some(Node::Split { tool, .. }) = doc.node(split) else {
        panic!("the split is a split")
    };
    let flipped = tool.read;
    let text = save(&doc, Tol::witness()).expect("saves");
    let (header, body) = crate::wire::header_and_body(&text);
    let mut v: serde_json::Value = serde_json::from_str(body).expect("the body is JSON");
    let swapped = swap(
        &mut v["snapshot"]["nodes"],
        &serde_json::to_value(to).expect("an id writes"),
        &serde_json::to_value(flipped).expect("an id writes"),
    );
    assert_eq!(
        swapped, 2,
        "the mate's `to` and the split's tool, each read once"
    );
    let handed = format!(
        "{header}\n{}",
        serde_json::to_string_pretty(&v).expect("writes")
    );
    let loaded = load(&handed, Tol::witness()).expect("the load door does not walk a side");
    match standing(&loaded, placement) {
        Err(MateFault::Reversed {
            how:
                editor_core::mate::Reversal {
                    side: editor_core::MateSide::To,
                    other: None,
                    write: editor_core::MateSense::Same,
                    ..
                },
            var,
            ..
        }) => assert_eq!(var, flipped, "the fault names the variable the side reads"),
        other => panic!("the fold refuses the reversed side typed, got {other:?}"),
    }
}

/// **A document saved in a mate's older shape refuses at load, naming
/// it.** A mate holding its orientation bare beside its poses
/// (`{on, to, orient}`, before a mate held its sense) is no mate of
/// this build: the load refuses `Unreadable`, naming the field, its
/// recourse once.
///
/// *Breaks if* an older mate loads with a sense read off nothing, or
/// with its orientation dropped.
#[test]
fn a_mate_in_its_older_shape_refuses_at_load_naming_it() {
    use editor_core::{PersistError, REGENERATE_RECOURSE, load, save};
    fn older(v: &mut serde_json::Value) -> usize {
        match v {
            serde_json::Value::Object(map) => {
                let here = match map.remove("sensed") {
                    Some(serde_json::Value::Object(mut sensed)) => {
                        let orient = sensed
                            .remove("orient")
                            .expect("a sense holds its orientation");
                        map.insert("orient".to_owned(), orient);
                        1
                    }
                    Some(other) => panic!("a mate's sense is an object: {other}"),
                    None => 0,
                };
                here + map.values_mut().map(older).sum::<usize>()
            }
            serde_json::Value::Array(items) => items.iter_mut().map(older).sum(),
            _ => 0,
        }
    }
    let (doc, _) = hung_doc(0.0, TargetAxis::Y, Orientation::IDENTITY);
    let text = save(&doc, Tol::witness()).expect("saves");
    let (header, body) = crate::wire::header_and_body(&text);
    let mut v: serde_json::Value = serde_json::from_str(body).expect("the body is JSON");
    assert!(older(&mut v) > 0, "the save carries a sensed mate");
    let text = format!(
        "{header}\n{}",
        serde_json::to_string_pretty(&v).expect("writes")
    );
    match load(&text, Tol::witness()) {
        Err(err @ PersistError::Unreadable { .. }) => {
            let msg = err.to_string();
            assert_eq!(msg.matches(REGENERATE_RECOURSE).count(), 1, "{msg}");
            let PersistError::Unreadable { detail, .. } = err else {
                unreachable!()
            };
            assert!(
                detail.contains("unknown field `orient`"),
                "the refusal names the field: {detail}"
            );
        }
        other => panic!("a mate in its older shape refuses unreadable, got {other:?}"),
    }
}

/// **A document written before a mate carried its orientation refuses
/// at load, naming it.** The hung boss's document saved, and every
/// `orient` taken off its mates — the shape a build before the
/// orientation wrote: the load refuses `Unreadable`, its detail naming
/// the missing field, its recourse once.
///
/// *Breaks if* a mate without its orientation loads as the identity,
/// silently placing an older document's copies by a chart it was not
/// written for.
#[test]
fn a_document_whose_mates_carry_no_orientation_refuses_naming_it() {
    use editor_core::{PersistError, REGENERATE_RECOURSE, load, save};
    fn strip(v: &mut serde_json::Value) -> usize {
        match v {
            serde_json::Value::Object(map) => {
                let here = usize::from(map.remove("orient").is_some());
                here + map.values_mut().map(strip).sum::<usize>()
            }
            serde_json::Value::Array(items) => items.iter_mut().map(strip).sum(),
            _ => 0,
        }
    }
    let (doc, _) = hung_doc(0.0, TargetAxis::Y, Orientation::IDENTITY);
    let text = save(&doc, Tol::witness()).expect("saves");
    let (header, body) = crate::wire::header_and_body(&text);
    let mut v: serde_json::Value = serde_json::from_str(body).expect("the body is JSON");
    assert!(strip(&mut v) > 0, "the save carries the mate's orientation");
    let older = format!(
        "{header}\n{}",
        serde_json::to_string_pretty(&v).expect("writes")
    );
    match load(&older, Tol::witness()) {
        Err(err @ PersistError::Unreadable { .. }) => {
            let msg = err.to_string();
            assert_eq!(msg.matches(REGENERATE_RECOURSE).count(), 1, "{msg}");
            let PersistError::Unreadable { detail, .. } = err else {
                unreachable!()
            };
            assert!(
                detail.contains("missing field `orient`"),
                "the refusal names the field: {detail}"
            );
        }
        other => panic!("a mate with no orientation refuses unreadable, got {other:?}"),
    }
}

/// **A wall, and a unit box stood beside it**: the document, the box's
/// placement, and the rest of the box's `−x` face on the wall's `+x`
/// face under `orient`, not yet written.
fn wall_and_box(
    orient: Orientation,
) -> (
    ProfileDoc,
    RecipeNodeId,
    editor_core::Mate<editor_core::Formula>,
) {
    wall_and_box_on(orient, [0.0, -1.0])
}

/// [`wall_and_box`], the box's face resting on the wall the one at
/// `x = at` with outward normal `nx` along `x`.
fn wall_and_box_on(
    orient: Orientation,
    [at, nx]: [f64; 2],
) -> (
    ProfileDoc,
    RecipeNodeId,
    editor_core::Mate<editor_core::Formula>,
) {
    let doc = ProfileDoc::empty(DocumentId::derive("value-chart-wall"), Tol::witness());
    let (doc, body) = block(doc, 1.0, 1.0, 1.0);
    let (doc, wall) = block(doc, 2.0, 10.0, 10.0);
    let wall_face = face(&doc, wall, [2.0, 5.0, 5.0], [1.0, 0.0, 0.0]);
    let (doc, w) = fixture::in_world_by(doc, wall, Placed::unmated(Vec::new()).values);
    let (doc, placement) = insert(
        doc,
        fixture::stood(editor_core::BodyRead::plain(Operand::from(body))),
    );
    let side = face(&doc, body, [at, 0.5, 0.5], [nx, 0.0, 0.0]);
    let mut mate = fixture::rest(head(side), head_at(w, wall_face));
    mate.sensed = Some(editor_core::Sensed {
        sense: editor_core::MateSense::Opposed,
        orient,
    });
    (doc, placement, mate)
}

/// The placement's fault in `doc`, or its frame in its target space.
fn standing(doc: &ProfileDoc, placement: RecipeNodeId) -> Hung {
    let poses = solve(doc, &EvalOptions::default(), Tol::witness());
    match poses.fault(placement) {
        Some(fault) => Err(fault.clone()),
        None => Ok(poses.relative(placement).expect("the box is placed")),
    }
}

/// The box rested on the wall under `orient`, written with `slides`
/// (each `0`) and the spin `0`: the placement's fault, or its frame.
fn on_the_wall(orient: Orientation, slides: [TargetAxis; 2]) -> Hung {
    let (doc, placement, mate) = wall_and_box(orient);
    let placed = Placed {
        mates: vec![mate],
        values: slides
            .into_iter()
            .map(|a| (Coord::slide(a), Formula::zero(Dimension::Length)))
            .chain([(Coord::SPIN, Formula::zero(Dimension::Angle))])
            .collect(),
    };
    let (doc, _) = fixture::write_bundle(doc, placement, placed.bundle());
    standing(&doc, placement)
}

/// **Slides that do not span what a plane leaves refuse, naming the
/// pair to write.** The box rests on the wall under `(x: +y, z: +z)`,
/// which puts its mated `−x` on the target's `−y`: the plane fixes the
/// slide along `y`, so `y` and `z` written refuse `SlidesDoNotSpan`,
/// naming `y` as the slide the mate fixes and `x` and `z` as the pair to
/// write, and the sentence says so. Written, that pair places the box
/// flush on the wall.
///
/// *Breaks if* the refusal names no pair, or a pair that does not place.
#[test]
fn slides_that_do_not_span_refuse_naming_the_pair_to_write() {
    use editor_core::{NoChartWhy, SlideAxes};
    let orient = oriented(SignedAxis::PlusY, SignedAxis::PlusZ);
    match on_the_wall(orient, [TargetAxis::Y, TargetAxis::Z]) {
        Err(
            fault @ MateFault::NoChart {
                why: NoChartWhy::SlidesDoNotSpan { along, write },
                ..
            },
        ) => {
            assert_eq!(along, Some(TargetAxis::Y), "the plane fixes y");
            assert_eq!(write, SlideAxes::of([TargetAxis::X, TargetAxis::Z]));
            let said = fault.to_string();
            assert!(said.contains("write the slides along x and z"), "{said}");
        }
        other => panic!("y and z do not span the wall: {other:?}"),
    }
    let placed = on_the_wall(orient, [TargetAxis::X, TargetAxis::Z])
        .unwrap_or_else(|f| panic!("the pair named places: {f}"));
    // The box's `−x` face passes through its own origin, so the origin
    // lies on the wall's face, at `x = 2`.
    assert_eq!(
        placed.origin().to_array()[0],
        2.0,
        "flush on the wall: {placed:?}"
    );
}

/// **The structural door refuses a rest on a wall, naming the pair to
/// write; the gesture writes that pair.** The box's `−x` face rests on
/// the wall's `+x` face under the identity, so the plane fixes the slide
/// along `x`:
/// - `DocEdit::AddConstraint`, which reads no geometry, keeps the stood
///   copy's slides in axis order, `x` and `y`, and the solve refuses
///   `SlidesDoNotSpan`, naming `y` and `z`;
/// - the gesture (`Recording::constrain`) reads the copy's geometry and
///   writes `y` and `z`, and the box stands flush on the wall.
///
/// *Breaks if* the structural door's refusal names no pair, or the
/// gesture writes the slide the plane fixes.
#[test]
fn a_rest_on_a_wall_refuses_at_the_raw_door_and_places_through_the_gesture() {
    use editor_core::{NoChartWhy, SlideAxes};
    let (doc, placement, mate) = wall_and_box(Orientation::IDENTITY);
    let raw = editor_core::DocEdit::AddConstraint {
        placement,
        mate: Box::new(mate.clone()),
        fresh: Vec::new(),
    };
    let raw = editor_core::apply(&doc, &raw, Tol::witness())
        .expect("the door admits the rest")
        .doc;
    match standing(&raw, placement) {
        Err(MateFault::NoChart {
            why: NoChartWhy::SlidesDoNotSpan { along, write },
            ..
        }) => {
            assert_eq!(along, Some(TargetAxis::X), "the plane fixes x");
            assert_eq!(write, SlideAxes::of([TargetAxis::Y, TargetAxis::Z]));
        }
        other => panic!("the raw door's x and y do not span the wall: {other:?}"),
    }
    let mut action = editor_core::Recording::start(&doc, Tol::witness());
    action
        .constrain(
            placement,
            mate,
            &EvalOptions::default(),
            &editor_core::CancelToken::new(),
        )
        .expect("the gesture lands");
    let doc = action.finish().expect("one action").doc;
    let placed = standing(&doc, placement).unwrap_or_else(|f| panic!("the gesture places: {f}"));
    assert_eq!(
        placed.origin().to_array()[0],
        2.0,
        "flush on the wall: {placed:?}"
    );
}

/// **Taking a constraint out, as a gesture, writes the slides the
/// bundle leaves.** The structural door's rest on the wall holds the
/// slides along `x` and `y`, and refuses. Taking the `x` slide out
/// through the structural door (`DocEdit::RemoveConstraint`) writes it
/// back as the constant `0` in its own place, which still refuses. The
/// gesture (`Recording::remove_mate`) reads the copy's geometry: it
/// takes the `x` slide out, keeps `y`, writes `z`, and the box stands
/// flush on the wall.
///
/// *Breaks if* the gesture keeps the slide the plane fixes.
#[test]
fn taking_a_slide_out_as_a_gesture_writes_the_slides_the_bundle_leaves() {
    let (doc, placement, mate) = wall_and_box(Orientation::IDENTITY);
    let raw = editor_core::DocEdit::AddConstraint {
        placement,
        mate: Box::new(mate),
        fresh: Vec::new(),
    };
    let doc = editor_core::apply(&doc, &raw, Tol::witness())
        .expect("the door admits the rest")
        .doc;
    let slide_x = fixture::bundle(&doc, placement)
        .iter()
        .find(|c| {
            c.value()
                .is_some_and(|v| v.coord == Coord::slide(TargetAxis::X))
        })
        .map(|c| c.id)
        .expect("the structural fill wrote x");
    let take_x = editor_core::DocEdit::RemoveConstraint {
        placement,
        constraint: slide_x,
    };
    let still = editor_core::apply(&doc, &take_x, Tol::witness())
        .expect("the door takes it out")
        .doc;
    assert!(
        standing(&still, placement).is_err(),
        "the structural door writes x back, and still refuses"
    );
    let mut action = editor_core::Recording::start(&doc, Tol::witness());
    action
        .remove_mate(
            placement,
            slide_x,
            &EvalOptions::default(),
            &editor_core::CancelToken::new(),
        )
        .expect("the gesture lands");
    let done = action.finish().expect("one action");
    let slides: Vec<Coord> = fixture::bundle(&done.doc, placement)
        .iter()
        .filter_map(|c| c.value().map(|v| v.coord))
        .filter(|c| matches!(c, Coord::Slide(_)))
        .collect();
    assert_eq!(
        slides,
        [Coord::slide(TargetAxis::Y), Coord::slide(TargetAxis::Z)],
        "the slides the wall leaves"
    );
    let placed = standing(&done.doc, placement).unwrap_or_else(|f| panic!("placed: {f}"));
    assert_eq!(
        placed.origin().to_array()[0],
        2.0,
        "flush on the wall: {placed:?}"
    );
}

/// **The gesture writes the orientation the pole refusal names.** The
/// box's `+x` face rests on the wall's `+x`, so the identity stands the
/// box's mated direction opposite the mated one. Written with the
/// slides `y` and `z`, which span what the plane leaves, the bundle
/// refuses `Backwards`, naming the orientation to write. The gesture
/// (`Recording::constrain`, the orientation unwritten) writes the seat's
/// for the box where it stands, at the identity: the one named. The box
/// then stands turned over, its `+x` face flush on the wall at `x = 2`.
///
/// *Breaks if* the seat's nearest rule and the refusal's part ways, or
/// the gesture writes the identity for an unwritten orientation.
#[test]
fn the_gesture_writes_the_orientation_the_pole_refusal_names() {
    let (doc, placement, mate) = wall_and_box_on(Orientation::IDENTITY, [1.0, 1.0]);
    let raw = Placed {
        mates: vec![mate.clone()],
        values: [TargetAxis::Y, TargetAxis::Z]
            .into_iter()
            .map(|a| (Coord::slide(a), Formula::zero(Dimension::Length)))
            .chain([(Coord::SPIN, Formula::zero(Dimension::Angle))])
            .collect(),
    };
    let (raw, _) = fixture::write_bundle(doc.clone(), placement, raw.bundle());
    let named = match standing(&raw, placement) {
        Err(MateFault::Backwards { write, .. }) => write,
        other => panic!("the identity stands the box backwards: {other:?}"),
    };
    let unwritten = editor_core::Mating {
        sensed: mate.sense().map(editor_core::SenseWritten::new),
        ..editor_core::Mating::from(mate)
    };
    let mut action = editor_core::Recording::start(&doc, Tol::witness());
    let minted = action
        .constrain(
            placement,
            unwritten,
            &EvalOptions::default(),
            &editor_core::CancelToken::new(),
        )
        .expect("the gesture lands");
    let doc = action.finish().expect("one action").doc;
    let written = fixture::bundle(&doc, placement)
        .iter()
        .find(|c| c.id == minted[0])
        .and_then(|c| c.mate().map(|m| m.orient()))
        .expect("the gesture's mate is held");
    assert_eq!(
        written, named,
        "the gesture writes the orientation the refusal names"
    );
    let placed = standing(&doc, placement).unwrap_or_else(|f| panic!("the gesture places: {f}"));
    assert!(
        (placed.origin().to_array()[0] - 3.0).abs() < 1e-12,
        "the box's +x face flush on the wall, the box turned over: {placed:?}"
    );
}

/// `doc` with the length variable `name` declared, defined as `metres`.
fn named(doc: ProfileDoc, name: &str, metres: f64) -> (ProfileDoc, editor_core::VarId) {
    let name = editor_core::VarName::new(name).expect("a valid name");
    let (doc, _) = fixture::step(
        doc,
        editor_core::DocEdit::DeclareVar {
            name: name.clone(),
            def: editor_core::VarDecl::Defined(len(metres)),
        },
    );
    let var = doc.var_named(name.as_str()).expect("declared");
    (doc, var)
}

/// **A unit box placed by `stand` and a 2 × 10 × 10 wall standing in
/// the world**, and the rest of the box's face through `on` (outward
/// normal `on_n`, its own coordinates) on the wall's through `at`
/// (outward `at_n`), its orientation unwritten.
fn box_resting(
    doc: ProfileDoc,
    stand: Placed,
    (on, on_n): ([f64; 3], [f64; 3]),
    (at, at_n): ([f64; 3], [f64; 3]),
) -> (ProfileDoc, RecipeNodeId, editor_core::Mating) {
    let (doc, body) = block(doc, 1.0, 1.0, 1.0);
    let (doc, wall) = block(doc, 2.0, 10.0, 10.0);
    let wall_face = face(&doc, wall, at, at_n);
    let (doc, w) = fixture::in_world_by(doc, wall, Placed::unmated(Vec::new()).values);
    let (doc, placement) = insert(
        doc,
        Node::place(
            editor_core::BodyRead::plain(Operand::from(body)),
            Operand::Var(editor_core::VarId::WORLD),
            stand.bundle(),
        ),
    );
    let side = face(&doc, body, on, on_n);
    let mate = fixture::rest(head(side), head_at(w, wall_face));
    let unwritten = editor_core::Mating {
        sensed: mate.sense().map(editor_core::SenseWritten::new),
        ..editor_core::Mating::from(mate)
    };
    (doc, placement, unwritten)
}

/// `mating` added to `placement`'s bundle in `doc` as a gesture
/// (`Recording::constrain`): the action's record, and the mate's id.
fn constrained(
    doc: &ProfileDoc,
    placement: RecipeNodeId,
    mating: editor_core::Mating,
) -> (
    editor_core::Recorded<editor_core::ProfileProgram>,
    editor_core::ConstraintId,
) {
    let mut action = editor_core::Recording::start(doc, Tol::witness());
    let minted = action
        .constrain(
            placement,
            mating,
            &EvalOptions::default(),
            &editor_core::CancelToken::new(),
        )
        .expect("the gesture lands");
    (action.finish().expect("one action"), minted[0])
}

/// The orientation `placement`'s mate `id` holds in `doc`.
fn written_orient(
    doc: &ProfileDoc,
    placement: RecipeNodeId,
    id: editor_core::ConstraintId,
) -> Orientation {
    fixture::bundle(doc, placement)
        .iter()
        .find(|c| c.id == id)
        .and_then(|c| c.mate().map(|m| m.orient()))
        .expect("the gesture's mate is held")
}

/// The number `placement`'s value on a freedom `which` picks holds in
/// `doc`, as written, and the variable it reads.
fn written_number(
    doc: &ProfileDoc,
    placement: RecipeNodeId,
    which: impl Fn(&Coord) -> bool,
) -> (Option<f64>, editor_core::VarId) {
    let value = fixture::bundle(doc, placement)
        .iter()
        .find_map(|c| c.value().filter(|v| which(&v.coord)).cloned())
        .expect("the bundle holds the value");
    let dim = value.coord.dimension();
    let written = doc.written(&editor_core::Expr::var(value.by, dim));
    let number = if written.is_zero() {
        Some(0.0)
    } else {
        written.literal_value()
    };
    (number, value.by)
}

/// **A copy turned past its target's axes is written the orientation
/// nearest where its least turn stands it.** The box stands turned 50°
/// about `y` and 50° about `z`, its slide along `y` the literal `0.3`
/// and along `z` the named `lift`, and its `+x` face rests, as a
/// gesture, on the wall's `−x` face, the orientation unwritten. The
/// least turn carrying the box's `+x` onto the mated direction stands
/// it about 25° from the identity, about `x`; the orientation nearest
/// where the box stands, turned toward the mated direction (the pole
/// refusal's rule), is a quarter turn about `x` from the identity, and
/// would leave the spin about 65°. So:
/// - the identity is written, and the spin left is within 45°;
/// - the box rests flush on the wall, its `+x` face at `x = 0`;
/// - the literal `0.3`, read through the chart the rest changed, is
///   measured again where the box stands, and reported
///   `ValueRemeasured`;
/// - the slide along `z` still reads `lift`.
///
/// *Breaks if* the seat writes the refusal's rule off the pole, keeps a
/// constant read through a changed chart or re-measures it unreported,
/// or writes over a named value.
#[test]
fn a_copy_turned_past_the_targets_axes_is_written_the_orientation_nearest_its_least_turn() {
    let doc = ProfileDoc::empty(DocumentId::derive("value-chart-turned"), Tol::witness());
    let (doc, lift) = named(doc, "lift", 0.2);
    let tilt = fixture::ang(50f64.to_radians());
    let stand = Placed::unmated(vec![
        (Coord::Spin(Some(TargetAxis::Y)), tilt.clone()),
        (Coord::Spin(Some(TargetAxis::Z)), tilt),
        (Coord::slide(TargetAxis::Y), len(0.3)),
        (
            Coord::slide(TargetAxis::Z),
            Formula::var(lift, Dimension::Length),
        ),
    ]);
    let (doc, placement, mating) = box_resting(
        doc,
        stand,
        ([1.0, 0.5, 0.5], [1.0, 0.0, 0.0]),
        ([0.0, 5.0, 5.0], [-1.0, 0.0, 0.0]),
    );
    let r0 = standing(&doc, placement)
        .unwrap_or_else(|f| panic!("the box stands turned: {f}"))
        .to_affine()
        .linear;
    let x = geom_core::linalg::Vec3::new(1.0, 0.0, 0.0);
    assert_ne!(
        Orientation::nearest(&r0).toward(x, x),
        Orientation::IDENTITY,
        "the pole refusal's rule writes another orientation here"
    );
    let (done, mate) = constrained(&doc, placement, mating);
    assert_eq!(
        written_orient(&done.doc, placement, mate),
        Orientation::IDENTITY,
        "the orientation nearest where the least turn stands the box"
    );
    let (spin, _) = written_number(&done.doc, placement, |c| matches!(c, Coord::Spin(_)));
    let spin = spin.expect("the spin is a number");
    assert!(
        spin.abs() <= std::f64::consts::FRAC_PI_4,
        "the spin left is within 45°: {}°",
        spin.to_degrees()
    );
    let placed =
        standing(&done.doc, placement).unwrap_or_else(|f| panic!("the gesture places: {f}"));
    assert!(
        (placed.origin().to_array()[0] + 1.0).abs() < 1e-12,
        "the box's +x face flush on the wall: {placed:?}"
    );
    let (y, _) = written_number(&done.doc, placement, |c| *c == Coord::slide(TargetAxis::Y));
    let y = y.expect("the slide along y is a number");
    assert!(
        (y - 0.3).abs() > 1e-6,
        "the slide along y measured again where the box stands: {y}"
    );
    assert!(
        done.maintenance.iter().any(|row| matches!(
            row,
            editor_core::Maintenance::ValueRemeasured { coord, .. }
                if *coord == Coord::slide(TargetAxis::Y)
        )),
        "the re-measured constant is reported: {:?}",
        done.maintenance
    );
    let (_, z) = written_number(&done.doc, placement, |c| *c == Coord::slide(TargetAxis::Z));
    assert_eq!(z, lift, "the named value is kept as written");
}

/// **At the least turn's pole the gesture writes the refusal's
/// suggestion for where the copy stands.** The box stands turned a half
/// turn about `z` and 30° about `x`, so its `+x` stands on the target's
/// `−x`, and its `+x` face rests, as a gesture, on the wall's `−x` face:
/// the box's mated direction stands opposite the mated one, where the
/// least turn is undetermined. Written raw under the orientation
/// nearest where the box stands, the bundle refuses `Backwards`, naming
/// the orientation to write; the gesture, the orientation unwritten,
/// writes that one, and the box rests flush on the wall.
///
/// *Breaks if* the fallback reads the orientation from the identity
/// rather than where the copy stands, or parts from the refusal's rule.
#[test]
fn at_the_pole_the_gesture_writes_the_refusals_suggestion_for_where_the_copy_stands() {
    let doc = ProfileDoc::empty(DocumentId::derive("value-chart-pole"), Tol::witness());
    let stand = Placed::unmated(vec![
        (
            Coord::Spin(Some(TargetAxis::Z)),
            fixture::ang(std::f64::consts::PI),
        ),
        (
            Coord::Spin(Some(TargetAxis::X)),
            fixture::ang(30f64.to_radians()),
        ),
    ]);
    let (doc, placement, mating) = box_resting(
        doc,
        stand,
        ([1.0, 0.5, 0.5], [1.0, 0.0, 0.0]),
        ([0.0, 5.0, 5.0], [-1.0, 0.0, 0.0]),
    );
    let r0 = standing(&doc, placement)
        .unwrap_or_else(|f| panic!("the box stands turned: {f}"))
        .to_affine()
        .linear;
    let stood = Orientation::nearest(&r0);
    let raw = Placed {
        mates: vec![mating.clone().oriented(stood)],
        values: [TargetAxis::Y, TargetAxis::Z]
            .into_iter()
            .map(|a| (Coord::slide(a), Formula::zero(Dimension::Length)))
            .chain([(Coord::SPIN, Formula::zero(Dimension::Angle))])
            .collect(),
    };
    let (raw, _) = fixture::write_bundle(doc.clone(), placement, raw.bundle());
    let named = match standing(&raw, placement) {
        Err(MateFault::Backwards { write, .. }) => write,
        other => panic!("the box stands backwards: {other:?}"),
    };
    assert_ne!(
        named,
        Orientation::IDENTITY.toward(
            geom_core::linalg::Vec3::new(1.0, 0.0, 0.0),
            geom_core::linalg::Vec3::new(1.0, 0.0, 0.0)
        ),
        "the suggestion read where the box stands is not the identity's"
    );
    let (done, mate) = constrained(&doc, placement, mating);
    assert_eq!(
        written_orient(&done.doc, placement, mate),
        named,
        "the gesture writes the orientation the refusal names"
    );
    let placed =
        standing(&done.doc, placement).unwrap_or_else(|f| panic!("the gesture places: {f}"));
    assert!(
        (placed.origin().to_array()[0] + 1.0).abs() < 1e-12,
        "the box's +x face flush on the wall: {placed:?}"
    );
}

/// **At the pole the orientation written is the refusal's, not the
/// seat's half turn.** The box's `+y` face rests, as a gesture, on the
/// wall's `+y` face, the box at the identity, so its mated `+y` stands
/// on the mated `−y`. Two orientations a half turn from the identity
/// put it there: the half turn about `x` (the refusal's rule, which
/// keeps the identity's `x`) and the half turn about `z` (the seat's
/// turn, about the axis across `y`). The refusal's is written, and the
/// box rests flush on the wall's `+y` face at `y = 10`.
///
/// *Breaks if* the gesture writes the seat's half turn, or the two
/// spellings change which one names the pole's orientation.
#[test]
fn at_the_pole_the_refusals_half_turn_is_written_not_the_seats() {
    let doc = ProfileDoc::empty(DocumentId::derive("value-chart-pole-y"), Tol::witness());
    let (doc, placement, mating) = box_resting(
        doc,
        editor_core::stand(),
        ([0.5, 1.0, 0.5], [0.0, 1.0, 0.0]),
        ([1.0, 10.0, 5.0], [0.0, 1.0, 0.0]),
    );
    let (done, mate) = constrained(&doc, placement, mating);
    let written = written_orient(&done.doc, placement, mate);
    assert_eq!(
        written,
        oriented(SignedAxis::PlusX, SignedAxis::MinusZ),
        "the half turn about x"
    );
    assert_ne!(
        written,
        oriented(SignedAxis::MinusX, SignedAxis::PlusZ),
        "not the half turn about z"
    );
    let placed =
        standing(&done.doc, placement).unwrap_or_else(|f| panic!("the gesture places: {f}"));
    assert!(
        (placed.origin().to_array()[1] - 11.0).abs() < 1e-12,
        "the box's +y face flush on the wall's: {placed:?}"
    );
}
