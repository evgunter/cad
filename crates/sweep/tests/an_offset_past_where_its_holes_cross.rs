//! **A wall that an offset moves past the place where two holes cross**: the
//! holes' rims stand apart on the wall again, and the holes cross behind it.
//! Such an offset refuses and names the two. The same parts moved less far
//! are made, at their closed forms.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Vec3, WorkAllowance};
use sweep::test_support::crossed_run::rod_of_arcs;
use sweep::test_support::keyed_shaft::{Shaft, keyway};
use sweep::test_support::{ball_poled_y, lofted_cylinder};
use topo::{Body, ChartMove, FaceKey, ReplaceFaceError};

use super::draft_curved_neighbours::{bar, ends, volume_is};
use crate::common::charts::charts_of;
use crate::common::draft_scene::{Lane, all_facing, at_rest, block, boxed, facing, less, tol};

/// The part with its `x = 4` wall moved out by `d`.
fn moved<T: Lane>(part: &Body<T>, d: f64) -> Result<Body<T>, ReplaceFaceError<T>> {
    let mut out = part.clone();
    let [wall, _] = ends(part);
    topo::replace_face_offset(&mut out, wall, T::from_f64(d), tol(), WorkAllowance::ONE)?;
    Ok(out)
}

/// [`moved`], by the door that moves every chart named at once.
fn moved_by_charts<T: Lane>(
    part: &Body<T>,
    moves: &[ChartMove<T>],
    door: impl Fn(&mut Body<T>, &[ChartMove<T>]) -> Result<topo::OffsetOutcome, ReplaceFaceError<T>>,
) -> Result<Body<T>, ReplaceFaceError<T>> {
    let mut out = part.clone();
    door(&mut out, moves)?;
    Ok(out)
}

/// [`moved`], where the door is given every chart of the solid, and the others
/// hold. It moves all the faces of `wall`'s chart.
fn moved_with_every_wall<T: Lane>(
    part: &Body<T>,
    wall: FaceKey,
    d: f64,
) -> Result<Body<T>, ReplaceFaceError<T>> {
    let solid = part.solid_of_face(wall).unwrap();
    let moves: Vec<_> = (charts_of(part, solid).into_iter())
        .map(|faces| ChartMove {
            distance: T::from_f64(if faces.contains(&wall) { d } else { 0.0 }),
            faces,
        })
        .collect();
    moved_by_charts(part, &moves, |body, moves| {
        topo::offset_surfaces_together(body, moves, band(), tol(), WorkAllowance::ONE)
    })
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// The surface kinds of the two faces that a refusal names.
#[track_caller]
fn crossing<T: Lane>(part: &Body<T>, d: f64) -> [geom::SurfaceKind; 2] {
    let error = moved(part, d).map(|_| ()).expect_err("the holes cross");
    let ReplaceFaceError::MovedFacesMeet { face, other } = error else {
        panic!("{d}: {error}\n{error:?}")
    };
    [face, other].map(|f: FaceKey| part.face_surface(f).unwrap().kind())
}

const ROUND: [geom::SurfaceKind; 2] = [geom::SurfaceKind::Cylinder; 2];

/// A square pocket in the top and a slot in the `x = 4` side, both of flat
/// faces alone, and the pocket's floor moved from `z = 1.5` to `to`. The slot
/// starts at `x` and at `y = from`, with its top at `z = 1`, and the pocket ends
/// at `x = 3.5` and `y = 2`.
fn a_pocket_sunk_beside_a_slot<T: Lane>(
    x: f64,
    from: f64,
    to: f64,
) -> Result<(), ReplaceFaceError<T>> {
    let part: Body<T> = less(
        less(block(), boxed((2.0, 3.5), (1.0, 2.0), (1.5, 3.0))),
        boxed((x, 5.0), (from, 2.8), (0.5, 1.0)),
    );
    let floor = facing::<T>(&part, [0.0, 0.0, 1.0], [2.0, 1.0, 1.5]);
    let mut out = part.clone();
    let by = T::from_f64(to - 1.5);
    topo::replace_face_offset(&mut out, floor, by, tol(), WorkAllowance::ONE).map(|_| ())
}

/// **Two flat faces refuse only where they are shown to overlap.** A pocket
/// sunk into a slot refuses, and so does one that ends on the slot's own side and
/// shares a part of it. Where it comes within a few ε of the slot, from
/// above or by its end, whether they meet is not decided, and it is served. So is a pocket that
/// touches the slot at one corner.
fn flat_faces_that_come_close<T: Lane>() {
    let near = 3.0 * tol().eps();
    for (from, to) in [(1.9, 0.9), (1.5, 0.7), (2.0, 0.9)] {
        let refused = a_pocket_sunk_beside_a_slot::<T>(3.0, from, to).expect_err("they cross");
        assert!(
            matches!(refused, ReplaceFaceError::MovedFacesMeet { .. }),
            "{from}, {to}: {refused:?}"
        );
    }
    for (x, from, to) in [
        (3.0, 1.9, 1.2),
        (3.0, 1.9, 1.0 + near),
        (3.0, 2.1, 0.9),
        (3.0, 2.0 - near, 0.9),
        (3.5, 2.0, 1.0),
    ] {
        a_pocket_sunk_beside_a_slot::<T>(x, from, to)
            .unwrap_or_else(|e| panic!("{x}, {from}, {to}: {e}\n{e:?}"));
    }
}

#[test]
fn flat_faces_refuse_only_where_they_overlap() {
    flat_faces_that_come_close::<f64>();
}

#[test]
fn flat_faces_refuse_only_where_they_overlap_at_interval() {
    flat_faces_that_come_close::<Interval>();
}

/// Two blind holes in the wall, one square to it and one at 45° that comes
/// up to it and passes behind it.
fn a_hole_past_a_hole<T: Lane>() {
    let (r, s) = (0.1, 0.04);
    let slant = bar([3.7, 0.9, 1.5], [5.0, 2.2, 1.5], r);
    let part: Body<T> = less(
        less(block(), slant),
        bar([3.7, 1.45, 1.5], [6.0, 1.45, 1.5], s),
    );
    for d in [-0.1, 0.05] {
        let deep = 0.3 + d;
        let holes = PI * (r * r * 2.0_f64.sqrt() + s * s) * deep;
        volume_is::<T>(&at_rest(moved(&part, d).unwrap()), 6.0 * (4.0 + d) - holes);
    }
    for d in [0.5, 0.8] {
        assert_eq!(crossing(&part, d), ROUND, "{d}");
    }
}

#[test]
fn a_hole_moved_past_another_refuses() {
    a_hole_past_a_hole::<f64>();
}

#[test]
fn a_hole_moved_past_another_refuses_at_interval() {
    a_hole_past_a_hole::<Interval>();
}

/// A notch in the wall's top edge that slants along it, over a small hole. The
/// notch's corner is sought behind its old place here.
fn a_notch_past_a_hole<T: Lane>() {
    let (r, s, x) = (0.09, 0.026, 3.8);
    let (z, run) = (1.975, [0.62, 0.784_601_809_837_321]);
    let notch = bar([x, 0.96, z], [x + 5.0 * run[0], 0.96 + 5.0 * run[1], z], r);
    let part: Body<T> = less(
        less(block(), notch),
        bar([3.7, 1.415, 1.889], [9.0, 1.415, 1.889], s),
    );
    let below = 2.0 - z;
    let across = r * r * (PI - (below / r).acos()) + below * (r * r - below * below).sqrt();
    let d = 0.02;
    let holes = across * (4.0 + d - x) / run[0] + PI * s * s * (0.3 + d);
    volume_is::<T>(&at_rest(moved(&part, d).unwrap()), 6.0 * (4.0 + d) - holes);
    for d in [0.28, 0.34, 0.5] {
        assert_eq!(crossing(&part, d), ROUND, "{d}");
    }
}

#[test]
fn a_notch_moved_past_a_hole_refuses() {
    a_notch_past_a_hole::<f64>();
}

#[test]
fn a_notch_moved_past_a_hole_refuses_at_interval() {
    a_notch_past_a_hole::<Interval>();
}

/// A blind hole from the far wall, whose floor the wall crosses as it moves in.
/// The two share no edge and no corner, so no edge of either is written.
fn a_wall_through_a_floor<T: Lane>() {
    let r = 0.3;
    let part: Body<T> = less(block(), bar([-1.0, 1.5, 1.0], [3.0, 1.5, 1.0], r));
    let d = -0.5;
    let hole = PI * r * r * 3.0;
    volume_is::<T>(&at_rest(moved(&part, d).unwrap()), 6.0 * (4.0 + d) - hole);
    for d in [-1.2, -2.0] {
        let round = [geom::SurfaceKind::Plane, geom::SurfaceKind::Cylinder];
        assert_eq!(crossing(&part, d), round, "{d}");
    }
}

#[test]
fn a_wall_moved_in_past_a_holes_floor_refuses() {
    a_wall_through_a_floor::<f64>();
}

#[test]
fn a_wall_moved_in_past_a_holes_floor_refuses_at_interval() {
    a_wall_through_a_floor::<Interval>();
}

/// A ball's void whose crest alone reaches over the wall that moves in: every
/// corner and edge of the ball's faces is below it or on it, or the far side.
/// The corners say a touch, and the two cross.
fn a_wall_through_a_crest<T: Lane>() {
    let r = 0.5;
    let at = Vec3::new(2.0, 1.5, 1.0).map(T::from_f64);
    let part: Body<T> = less(block(), ball_poled_y(T::from_f64(r), at, tol()));
    let top = facing(&part, [0.0, 0.0, 1.0], [0.1, 0.1, 2.0]);
    let lowered = |d: f64| {
        let mut out = part.clone();
        topo::replace_face_offset(&mut out, top, T::from_f64(d), tol(), WorkAllowance::ONE)
            .map(|_| out)
    };
    let ball = 4.0 / 3.0 * PI * r.powi(3);
    volume_is::<T>(&at_rest(lowered(-0.4).unwrap()), 12.0 * 1.6 - ball);
    for d in [-0.55, -0.8] {
        match lowered(d).map(|_| ()) {
            Err(ReplaceFaceError::MovedFacesMeet { face, other }) => {
                assert_eq!(face, top, "{d}");
                let kind = part.face_surface(other).unwrap().kind();
                assert_eq!(kind, geom::SurfaceKind::Sphere, "{d}");
            }
            other => panic!("{d}: {other:?}"),
        }
    }
}

#[test]
fn a_wall_moved_in_past_a_balls_crest_refuses() {
    a_wall_through_a_crest::<f64>();
}

#[test]
fn a_wall_moved_in_past_a_balls_crest_refuses_at_interval() {
    a_wall_through_a_crest::<Interval>();
}

/// The end of a round void moved onto the wall that it faces, as an opening is
/// made: the void's side touches the wall along its rim and does not cross it.
/// Moved further, it does.
fn an_end_onto_a_wall<T: Lane>() {
    let part: Body<T> = less(block(), bar([2.0, 1.5, 0.5], [2.0, 1.5, 1.5], 0.4));
    let end = facing(&part, [0.0, 0.0, -1.0], [2.0, 1.5, 1.5]);
    // The end faces into the void, down.
    let raised = |by: f64| {
        let mut out = part.clone();
        topo::replace_face_offset(&mut out, end, T::from_f64(-by), tol(), WorkAllowance::ONE)
            .map(|_| ())
    };
    raised(0.4).expect("short of the wall");
    raised(0.5).expect("on the wall");
    let through = raised(0.6).expect_err("through the wall");
    assert!(
        matches!(through, ReplaceFaceError::MovedFacesMeet { .. }),
        "{through:?}"
    );
}

#[test]
fn an_end_moved_onto_a_wall_touches_it() {
    an_end_onto_a_wall::<f64>();
}

#[test]
fn an_end_moved_onto_a_wall_touches_it_at_interval() {
    an_end_onto_a_wall::<Interval>();
}

/// A thin hole that leans to a wide one in the wall: its rim passes the wide
/// one's as the wall moves out, over a seam of it, so the move takes that cut
/// off and lays it again. `(lean, radius, out)`.
const OVER_A_SEAM: [(f64, f64, f64); 3] = [
    (2.0, 0.0125, 0.283),
    (3.0, 0.025, 0.231),
    (5.0, 0.0125, 0.13),
];

fn a_hole_past_a_wide_one<T: Lane>() {
    let wide = 0.25;
    for (lean, r, d) in OVER_A_SEAM {
        let start = wide + 1.2 * r * (1.0_f64 + lean * lean).sqrt();
        let deep = r / lean + 0.1 * wide;
        let at = [4.0 - deep, 1.5 + start + deep * lean, 1.0];
        let past = [at[0] + 1.0, at[1] - lean, 1.0];
        let part: Body<T> = less(
            less(block(), bar([-1.0, 1.5, 1.0], [5.0, 1.5, 1.0], wide)),
            bar(at, past, r),
        );
        assert_eq!(crossing(&part, d), ROUND, "by one wall: lean {lean}");
        let by_every_wall = moved_with_every_wall(&part, ends(&part)[0], d);
        assert!(
            matches!(
                by_every_wall,
                Err(ReplaceFaceError::MovedFacesMeet { face, other })
                    if [face, other].map(|f| part.face_surface(f).unwrap().kind()) == ROUND
            ),
            "by every wall: lean {lean}"
        );
    }
}

#[test]
fn a_hole_moved_over_the_seam_of_a_wide_one_refuses() {
    a_hole_past_a_wide_one::<f64>();
}

#[test]
fn a_hole_moved_over_the_seam_of_a_wide_one_refuses_at_interval() {
    a_hole_past_a_wide_one::<Interval>();
}

/// A keyed shaft with a round void about its axis, which grows as the shaft
/// is inset: into the keyway's floor, it refuses. With the seam at 20° the
/// inset carries it into the keyway, so a cut comes off; at 90° none does.
#[test]
fn a_void_grown_through_a_keyways_floor_refuses() {
    let (wall, r, half) = (0.001, 0.003, 0.01);
    for seam in [20.0, 90.0] {
        let slots = [keyway(0.0)];
        let shaft = Shaft {
            arcs: 2,
            seam,
            slots: &slots,
        };
        let whole: &Body<f64> = &shaft.inset(0.0, tol()).unwrap();
        let void = rod_of_arcs(r, (-half, half), 1, 200.0, tol());
        let part = less(whole.clone(), void);
        let solid = part.solids().next().unwrap().0;
        let is_void = |f: FaceKey| {
            let round = matches!(
                part.face_surface(f).unwrap(),
                geom::Surface::Cylinder { radius, .. } if (radius.get() - r).abs() < 1e-9
            );
            let end = topo::face_normal::face_plane(&part, f)
                .is_some_and(|p| (p.origin.z.abs() - half).abs() < 1e-9 && p.normal.z.abs() > 0.5);
            (round, end)
        };
        let grown = |by: f64| {
            let moves: Vec<_> = (charts_of(&part, solid).into_iter())
                .map(|faces| {
                    let into = match is_void(faces[0]) {
                        (true, _) => by,
                        (_, true) => 0.0,
                        _ => wall,
                    };
                    let sense = part.get_face(faces[0]).unwrap().sense;
                    ChartMove {
                        faces,
                        distance: sense.signed(-into),
                    }
                })
                .collect();
            moved_by_charts(&part, &moves, |body, moves| {
                topo::offset_charts_together(body, moves, band(), tol())
            })
        };
        // The keyway's floor is 5.5 mm off the axis once it is inset.
        let want = shaft.volume(wall) - PI * 0.005_f64.powi(2) * 2.0 * half;
        let made = at_rest(grown(0.002).unwrap());
        let got = topo::mass_properties(&made, tol(), topo::test_support::pinned_resolution(tol()))
            .unwrap()
            .enclosure
            .volume;
        assert!(
            (got - want).abs() <= 1e-5 * want,
            "seam {seam}: {got}, {want}"
        );
        match grown(0.0035) {
            Err(ReplaceFaceError::MovedFacesMeet { face, other }) => {
                // The void's side or its end, and the floor.
                let of_void = [face, other].map(|f| is_void(f) != (false, false));
                assert!(of_void[0] != of_void[1], "seam {seam}: {of_void:?}");
            }
            other => panic!("seam {seam}: {:?}", other.map(|_| ())),
        }
    }
}

/// A box with a box-shaped void, one side of which moves out through the box's
/// own, by the door of planes alone.
fn a_void_through_a_side<T: Lane>() {
    let part: Body<T> = less(block(), boxed((1.0, 3.0), (1.0, 2.0), (0.5, 1.5)));
    let side = facing(&part, [0.0, 0.0, -1.0], [1.5, 1.5, 1.5]);
    let solid = part.solid_of_face(side).unwrap();
    let sense = part.get_face(side).unwrap().sense;
    let raised = |by: f64| {
        let moves: Vec<_> = (charts_of(&part, solid).into_iter())
            .map(|faces| ChartMove {
                distance: if faces.contains(&side) {
                    sense.signed(T::from_f64(-by))
                } else {
                    T::zero()
                },
                faces,
            })
            .collect();
        moved_by_charts(&part, &moves, |body, moves| {
            topo::offset_planes_together(body, moves, band(), tol())
        })
    };
    volume_is::<T>(&at_rest(raised(0.3).unwrap()), 24.0 - 2.0 * 1.3);
    let through = raised(0.7).map(|_| ());
    assert!(
        matches!(through, Err(ReplaceFaceError::MovedFacesMeet { .. })),
        "{through:?}"
    );
}

#[test]
fn a_void_moved_out_through_a_side_refuses() {
    a_void_through_a_side::<f64>();
}

#[test]
fn a_void_moved_out_through_a_side_refuses_at_interval() {
    a_void_through_a_side::<Interval>();
}

/// A round tool of radius 1 about `(x, 2, 2)`, past `x = 0` and `x = 4`, in four
/// walls of splines.
fn of_splines() -> Body<f64> {
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::unit_y(),
        core::f64::consts::FRAC_PI_2,
    );
    let wide = lofted_cylinder(6.0, tol());
    let wide = topo::transform_rigid(&wide, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    let to = geom_core::RigidMotion::translation(Vec3::new(-0.5, 2.0, 2.0)).unwrap();
    topo::transform_rigid(&wide, &to).unwrap()
}

/// The wide hole's wall is a spline, which the offset does not read against
/// the thin one: it refuses where the thin one's rim passed the wide one's.
#[test]
fn a_hole_moved_past_one_of_splines_refuses() {
    let at = [3.8, 4.3, 2.0];
    let part = less(
        less(boxed((0.0, 4.0), (-2.0, 6.0), (0.0, 4.0)), of_splines()),
        bar(at, [at[0] + 3.0, at[1] - 9.0, 2.0], 0.2),
    );
    at_rest(moved(&part, 0.01).unwrap());
    for d in [1.15, 1.4] {
        match moved(&part, d).map(|_| ()) {
            Err(ReplaceFaceError::MovedFacesUnread { face, other }) => {
                let mut kinds = [face, other].map(|f| part.face_surface(f).unwrap().kind());
                kinds.sort_by_key(|k| *k != geom::SurfaceKind::Cylinder);
                let want = [geom::SurfaceKind::Cylinder, geom::SurfaceKind::Nurbs];
                assert_eq!(kinds, want, "{d}");
            }
            other => panic!("{d}: {other:?}"),
        }
    }
}

/// **A hole that opens onto a spline wall** slides with its own wall, and is
/// served: no rim of the spline is on that wall for it to pass.
#[test]
fn a_hole_that_opens_onto_splines_slides_with_its_wall() {
    let (r, lean) = (0.05, 0.4_f64);
    let corner = less(boxed((0.0, 4.0), (-2.0, 2.0), (0.0, 2.0)), of_splines());
    let (from, to) = ([5.0, 0.5, 0.5], [2.25, 1.6, 1.6]);
    let part = less(corner, bar(from, to, r));
    let volume = |body: Body<f64>| {
        let body = at_rest(body);
        topo::mass_properties(&body, tol(), topo::test_support::pinned_resolution(tol()))
            .unwrap()
            .enclosure
            .volume_bracket()
    };
    let before = volume(part.clone());
    // The wall, less the spline's quarter of it and the hole's mouth.
    let wall = 8.0 - PI / 4.0 - PI * r * r * (1.0 + 2.0 * lean * lean).sqrt();
    for d in [0.1, 0.3] {
        let after = volume(moved(&part, d).unwrap());
        let (lo, hi) = (after.lo() - before.hi(), after.hi() - before.lo());
        assert!(lo <= wall * d && wall * d <= hi, "{d}: [{lo}, {hi}]");
        // At ε 1e-6 a spline wall's own flux is read this wide.
        assert!(hi - lo < 0.04, "{d}: [{lo}, {hi}]");
    }
}

/// The hole of splines of radius 1 along `(1, -1, 0)`, which crosses `x = 4`
/// about `y = 1.585`.
fn leaning_splines() -> Body<f64> {
    let eighth = core::f64::consts::FRAC_PI_4;
    let o = Point3::new(0.0, 0.0, 0.0);
    let turned = |body: &Body<f64>, axis, by| {
        let turn = geom_core::Affine3::rotation_about_axis(o, axis, by);
        topo::transform_rigid(body, &geom_core::test_support::rigid(&turn, tol())).unwrap()
    };
    let splines = turned(&lofted_cylinder(40.0, tol()), Vec3::unit_z(), 0.3);
    let splines = turned(&splines, Vec3::unit_y(), 2.0 * eighth);
    let splines = turned(&splines, Vec3::unit_z(), -eighth);
    let to = geom_core::RigidMotion::translation(Vec3::new(2.9, 2.685, 0.0)).unwrap();
    topo::transform_rigid(&splines, &to).unwrap()
}

/// A cone with its tip at `(9, 0, 21)`, which opens by 0.4 along
/// `(-1, 0, -0.6)`: a hole that closes as the `x = 4` wall moves out.
fn closing_cone() -> Body<f64> {
    let at = |x: f64, y: f64| (geom_core::Point2::new(x, y), 0.0);
    let h = 12.0;
    let raw = sweep::test_support::revolved_about_y_at(
        vec![at(0.0, 0.0), at(0.4 * h, h), at(0.0, h)],
        sweep::Revolution::Full,
        tol(),
    );
    // The turn that takes `y` to the cone's axis.
    let axis = Vec3::new(-0.6, 0.0, 1.0);
    let turn = geom_core::Affine3::rotation_about_axis(
        Point3::new(0.0, 0.0, 0.0),
        axis,
        core::f64::consts::FRAC_PI_2,
    );
    let raw = topo::transform_rigid(&raw, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    let to = geom_core::RigidMotion::translation(Vec3::new(9.0, 0.0, 21.0)).unwrap();
    topo::transform_rigid(&raw, &to).unwrap()
}

/// **A leaning hole of splines that passes a thin one refuses, whatever else
/// the wall has in it**: nothing, a round hole that slides past its own width,
/// or a cone that closes and slides by less. Each of those two by itself is
/// served. Stopped with the thin one's mouth inside the other's, it refuses as
/// well.
#[test]
fn a_hole_of_splines_moved_past_another_refuses() {
    let wall = || boxed((0.0, 4.0), (-12.0, 12.0), (-3.0, 30.0));
    let pair = || {
        let thin = bar([-0.5, 0.0, 0.0], [20.0, 0.0, 0.0], 0.1);
        less(less(wall(), thin), leaning_splines())
    };
    let far = || bar([3.3, 0.0, 6.0], [13.3, 5.0, 6.0], 0.2);
    let d = 3.4;
    for alone in [far(), closing_cone()] {
        at_rest(moved(&less(wall(), alone), d).unwrap());
    }
    at_rest(moved(&pair(), 0.05).unwrap());
    let refuses = |part: &Body<f64>, d: f64| match moved(part, d).map(|_| ()) {
        Err(ReplaceFaceError::MovedFacesUnread { face, other }) => {
            let kinds = [face, other].map(|f| part.face_surface(f).unwrap().kind());
            assert!(kinds.contains(&geom::SurfaceKind::Nurbs), "{d}: {kinds:?}");
        }
        other => panic!("{d}: {other:?}"),
    };
    for part in [pair(), less(pair(), far()), less(pair(), closing_cone())] {
        refuses(&part, d);
    }
    refuses(&pair(), 1.5);
}

/// The volume of a moved part is that of the same part cut from the wider
/// block.
#[track_caller]
fn is_as_cut(moved: Body<f64>, cut: Body<f64>) {
    let volume = |body: Body<f64>| {
        let body = at_rest(body);
        topo::mass_properties(&body, tol(), topo::test_support::pinned_resolution(tol()))
            .unwrap()
            .enclosure
            .volume_bracket()
    };
    let (a, b) = (volume(moved), volume(cut));
    assert!(a.lo() <= b.hi() && b.lo() <= a.hi(), "{a:?}, {b:?}");
}

/// **A hole that slides far past nothing takes no other with it.** A straight
/// hole of splines and a groove 0.15 beside it, which both stand still, and far
/// from them a notch that slides past its own width: the part is served. The
/// groove leaves the wall in two faces.
#[test]
fn a_notch_that_slides_far_leaves_splines_beside_a_groove_served() {
    let part = |x: f64| {
        let wall = less(boxed((0.0, x), (-8.0, 8.0), (-4.0, 8.0)), splines_at_zero());
        let wall = less(wall, bar([5.0, -25.0, 2.4], [5.0, 25.0, 2.4], 1.25));
        less(wall, bar([2.0, -9.0, 8.0], [7.0, 6.0, 8.0], 0.3))
    };
    let wide = part(4.0);
    let wall = all_facing(&wide, [1.0, 0.0, 0.0], [4.0, 0.1, 0.1]);
    assert_eq!(wall.len(), 2);
    let out = moved_with_every_wall(&wide, wall[0], 0.5);
    is_as_cut(out.unwrap(), part(4.5));
}

/// [`of_splines`] about the `x` axis.
fn splines_at_zero() -> Body<f64> {
    let to = geom_core::RigidMotion::translation(Vec3::new(0.0, -2.0, -2.0)).unwrap();
    topo::transform_rigid(&of_splines(), &to).unwrap()
}

/// **A notch that all but leaves its edge keeps its turn.** Its rim goes from
/// three quarters of an ellipse to one, each corner by a quarter turn, so that
/// the two together move by half a turn.
#[test]
fn a_notch_that_all_but_leaves_its_edge_keeps_its_turn() {
    let part = |x: f64| {
        let notch = bar([1.5, 0.0, 5.3], [9.0, 0.0, 12.8], 0.2);
        less(boxed((0.0, x), (-8.0, 8.0), (4.0, 8.0)), notch)
    };
    for d in [0.35, 0.4, 0.45] {
        is_as_cut(moved(&part(4.0), d).unwrap(), part(4.0 + d));
    }
}
