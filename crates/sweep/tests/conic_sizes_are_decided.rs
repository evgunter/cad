//! **A door handed a size with no finite value refuses it typed.** The
//! blend arms and the offset doors mint the sizes of the circles they
//! state (`geom_core::Size`), and a size that is none refuses typed.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/sweep/src/blend/",
    "crates/geom-brep/src/growth.rs",
    "crates/geom-brep/src/growth/",
    "crates/topo/src/replace_face.rs",
    "crates/topo/src/offset_axial.rs",
    "crates/geom-brep/src/intersect.rs",
    "crates/geom/src/curves/conic.rs",
];

use geom::Surface;
use geom_core::{Band, Interval, Point2, Real, Tol, Vec3};
use sweep::Revolution;
use sweep::blend::BlendError;
use sweep::blend::build::fillet_edges;
use sweep::chamfer::chamfer_edges;
use sweep::test_support::{
    ball_poled_z, dome, dome_profile, finished, keyed, lantern_rims, revolved_about_y_at,
    sphere_zone,
};
use topo::{Body, FaceKey, ReplaceFaceError};

/// The lantern's lip is a cone × cap rim: two straight traces, which
/// cross at every radius, so no room is decided before the arm reads
/// the ball's centre.
///
/// Positive and past every length, it is no size: the door's one mint
/// refuses it unbounded (`BlendError::Size`), not as a size that is not
/// positive; a finite size is the lever, and the control follows it.
///
/// A door that skips the mint does not compile: the request holds a
/// `Size`, which no unbounded value is.
#[test]
fn a_blend_of_infinite_size_is_refused_at_the_door() {
    use geom_core::SizeRefusal;
    use sweep::blend::BlendSizeRefusal;
    let t = Tol::witness();
    let made = keyed::lantern(t);
    let body = finished("the lantern", made.body.clone(), t);
    let lip = made.rim_in(&body, 0, lantern_rims::LIP);
    let f = fillet_edges(&body, &lip, f64::INFINITY, t).expect_err("no ball is infinite");
    assert!(
        matches!(
            f.error,
            BlendError::Size {
                refusal: BlendSizeRefusal::Size(SizeRefusal::Unbounded { .. })
            }
        ),
        "fillet: {f:?}"
    );
    let c = chamfer_edges(&body, &lip, f64::INFINITY, t).expect_err("no setback is infinite");
    assert!(
        matches!(
            c.error,
            BlendError::Size {
                refusal: BlendSizeRefusal::Size(SizeRefusal::Unbounded { .. })
            }
        ),
        "chamfer: {c:?}"
    );
    assert!(
        f.to_string().contains("is not a finite length") && f.to_string().contains("finite radius"),
        "the refusal names its limit and its lever: {f}"
    );
    let finite = chamfer_edges(&body, &lip, 0.01, t);
    assert!(
        !matches!(
            finite.as_ref().map_err(|e| &e.error),
            Err(BlendError::Size { .. })
        ),
        "the control: a finite setback passes the door: {finite:?}"
    );
}

/// **A finite size past half the float range refuses typed, at the
/// predicate that refuses it at `1e200`.** The door passes it (it is
/// positive and finite); the lip's arm records its overflowed centre as
/// numbers, and predicate 1 reads the supports' curvature against the
/// radius first, as it does at any size: `RadiusHeadroom`. The chamfer's
/// foot runs far off its face, which its clearance reads. On the base this fillet panicked in
/// `Circle::new: radius NaN`.
///
/// Mutant: an arm minting its spine or trims as it computes them refuses
/// `ComputedSize` at the arm, before predicate 1, and reds the variant.
#[test]
fn a_blend_past_half_the_float_range_refuses_typed() {
    let t = Tol::witness();
    let made = keyed::lantern(t);
    let body = finished("the lantern", made.body.clone(), t);
    let lip = made.rim_in(&body, 0, lantern_rims::LIP);
    let f = fillet_edges(&body, &lip, 1e200, t).expect_err("no ball this large is built");
    assert!(
        matches!(f.error, BlendError::RadiusHeadroom { radius, .. } if radius == 1e200),
        "1e200: predicate 1 answers: {f:?}"
    );
    for size in [1.5e308, f64::MAX] {
        let f = fillet_edges(&body, &lip, size, t).expect_err("no ball this large is built");
        assert!(
            matches!(f.error, BlendError::RadiusHeadroom { radius, .. } if radius == size),
            "{size:e}: predicate 1 answers, as at 1e200: {f:?}"
        );
        let c = chamfer_edges(&body, &lip, size, t).expect_err("no setback this large is built");
        assert!(
            matches!(c.error, BlendError::FaceClearanceUncertified { .. }),
            "{size:e}: the chamfer's foot is far off its face: {c:?}"
        );
    }
}

/// **A setback past half the float range is judged as one a little too large
/// is**: the chamfer has no cone × cap arm, so its edge's growth is read, and
/// is proved some of the way. That it stops there is left open, since every
/// place of a round lip stops at once.
#[test]
fn a_chamfer_past_half_the_float_range_is_judged_by_its_growth() {
    use geom_core::{Dimension, Told};
    use sweep::blend::UngrownWhy;
    let t = Tol::witness();
    let made = keyed::lantern(t);
    let body = finished("the lantern", made.body.clone(), t);
    let lip = made.rim_in(&body, 0, lantern_rims::LIP);
    let c = chamfer_edges(&body, &lip, f64::MAX, t).expect_err("no setback this large is built");
    let BlendError::Ungrown(ungrown) = &c.error else {
        panic!("the growth answers: {c:?}");
    };
    assert!(
        matches!(&ungrown.why, UngrownWhy::Undecided { proved }
            if *proved != Told::computed(&0.0, Dimension::Length)),
        "proved some of the way: {c:?}"
    );
}

/// **A ball whose centre lands on the axis meets predicate 1 first, as
/// before records.** A cylinder × plane rim of radius `R` filleted at
/// `r = R` rests the ball's centre on the axis, a spine of radius zero.
/// The arm records that spine as a number, so the battery's first
/// predicate on the link, `sweep::blend::BlendDecision::RadiusHeadroom`, answers: the rim's
/// cylinder curves at `1/R = 1/r`. The narrowed boss at `R = 0.7`, the
/// domed boss and the domed cavity at `R = r = 1`, on their base and top
/// rims.
///
/// Mutant: an arm minting its spine into the record refuses
/// `ComputedSize { Spine, Zero }` at the arm, before predicate 1.
#[test]
fn a_ball_centred_on_the_axis_refuses_at_predicate_1() {
    use sweep::test_support::{boss_rims, domed_cavity_rims};
    let t = Tol::witness();
    for (name, made, r, rims) in [
        (
            "the narrowed boss",
            keyed::narrowed_boss(0.7, t),
            0.7,
            [boss_rims::BASE, boss_rims::TOP_OUTER],
        ),
        (
            "the domed boss",
            keyed::domed_boss(0.5, t),
            1.0,
            [boss_rims::BASE, boss_rims::TOP_OUTER],
        ),
        (
            "the domed cavity",
            keyed::domed_cavity(t),
            1.0,
            [domed_cavity_rims::BASE, domed_cavity_rims::TOP],
        ),
    ] {
        let body = finished(name, made.body.clone(), t);
        for v in rims {
            let rim = made.rim_in(&body, 0, v);
            let got = fillet_edges(&body, &rim, r, t).map(|_| ());
            assert!(
                matches!(
                    got.as_ref().map_err(|e| &e.error),
                    Err(BlendError::RadiusHeadroom { .. })
                ),
                "{name}, rim {v}, r = {r}: predicate 1 answers first, got {got:?}"
            );
        }
    }
}

/// **A coaxial arm whose ball centre lies on the axis hands its spine to
/// predicate 3 unminted.** In the meridian of the axis `z` through the
/// rim `(1, 0, 0)`, a horizontal and a vertical trace meeting square put
/// a ball of radius 1 at `(0, 0, −1)` exactly: the spine `|s|` is zero.
/// The arm records it as a number and predicate 3 refuses it
/// `SpineIrregular`, as it did before records; no size refusal answers
/// first.
///
/// Mutant: `Meridian::blend` minting `|s|` into its record refuses at the
/// arm and reds the row.
#[test]
fn a_spine_on_the_axis_reaches_predicate_3() {
    use geom_brep::SurfaceSide;
    use sweep::blend::arms::{Branch, Meridian, SupportTrace};
    let sheet = Meridian::new(
        geom::Line {
            origin: geom_core::Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        },
        geom_core::Point3::new(1.0, 0.0, 0.0),
        Band::linear(Tol::witness()).unwrap(),
    )
    .expect("the sheet's frame mints");
    let trace = |n: Vec3<f64>| SupportTrace::Straight {
        normal: n,
        side: SurfaceSide::Inner,
    };
    let centre = sweep::blend::arms::sheet_center(
        sheet.rim(),
        sheet.sheet_normal(),
        trace(Vec3::new(1.0, 0.0, 0.0)),
        trace(Vec3::new(0.0, 0.0, 1.0)),
        1.0,
        Branch::Rim,
    );
    assert_eq!(
        centre.x, 0.0,
        "the premise: the ball centre is on the axis, {centre:?}"
    );
    let record = sheet.blend(
        trace(Vec3::new(1.0, 0.0, 0.0)),
        trace(Vec3::new(0.0, 0.0, 1.0)),
        geom_core::Size::fixture(1.0),
        Branch::Rim,
    );
    let sweep::blend::arms::BandRecord::Torus { spine, tube, .. } = record.band else {
        panic!("a coaxial band is a torus");
    };
    assert_eq!(spine, 0.0, "the spine on the axis");
    let band = Band::linear(Tol::witness()).unwrap();
    let got = sweep::blend::spine_regularity(
        record.band.spine(),
        tube,
        (sweep::blend::Meet::Edge(topo::EdgeKey::default()), band),
    );
    assert!(
        matches!(got, Err(BlendError::SpineIrregular { .. })),
        "predicate 3 refuses a spine of radius zero: {got:?}"
    );
}

/// **A chamfer frustum whose plane foot reaches the axis refuses its trim
/// circle at the mint.** A rim of radius 1 on a plane square to the axis,
/// chamfered by 1: the plane foot is the axis point, a trim circle of
/// radius zero. The battery refuses it first (the frustum's plane trim is
/// `sweep::blend::BlendDecision::FaceClearance`'s, decided before the band); the bare record
/// refuses at the post-battery mint.
///
/// The CYLINDER foot cannot reach the axis: it is the rim moved along the
/// axis, so its radius is the rim's own, and a rim of radius zero is no
/// circle. The plane foot is the frustum's one trim that can.
///
/// The refusal tells the radius as computed: mutant `arms::sized` minting
/// at the given role reds it, as no other row does (the trims and the
/// mixed corner's `r + r` are its only callers).
#[test]
fn a_frustum_trim_on_the_axis_is_no_size() {
    use sweep::blend::arms::{ArmSize, Meridian, RevolvedForm, Unminted, coaxial_chamfer};
    let sheet = Meridian::new(
        geom::Line {
            origin: geom_core::Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        },
        geom_core::Point3::new(1.0, 0.0, 0.0),
        Band::linear(Tol::witness()).unwrap(),
    )
    .expect("the sheet's frame mints");
    // The feet on the plane `z = 0` and the cylinder of radius 1, a
    // setback of 1 off the rim.
    let feet = [
        geom_core::Point3::new(0.0, 0.0, 0.0),
        geom_core::Point3::new(1.0, 0.0, -1.0),
    ];
    let record = coaxial_chamfer(&sheet, feet, 1.0, RevolvedForm::Cone);
    let regulated = record
        .ruled()
        .expect("a chamfer's band asks predicate 3 nothing");
    match regulated.mint() {
        Err(Unminted::Size(refused)) => {
            assert_eq!(refused.size, ArmSize::Trim);
            // A trim radius is the kernel's number, not the request's:
            // told as computed, never handed back as the caller's own.
            match &refused.refusal {
                geom_core::SizeRefusal::Zero { size } => {
                    assert_eq!(
                        size.as_given(),
                        None,
                        "a trim is told as computed: {refused:?}"
                    );
                }
                other => panic!("a trim of radius zero refuses as not positive: {other:?}"),
            }
        }
        other => panic!("a trim circle of radius zero is no size: {other:?}"),
    }
}

/// **A chamfer frustum whose generator runs along the axis, or square
/// to it, refuses its slope at the mint.** Two feet one above the
/// other put the generator at zero to the axis, a cylinder and no cone;
/// two at one height at a quarter turn, a plane and no cone. The battery
/// asks for a cone at neither (it decides which surface runs through
/// the feet first, `BlendDecision::ChamferForm`); the bare record
/// refuses at the post-battery mint, typed, as computed.
///
/// Mutant (M12): the frustum arm of `Regulated::mint` clamping its
/// slope into the range before the mint holds a cone at both poses, and
/// both reads fail. (A mint through `ConeSlope::fixture_half_angle` panics here
/// instead; one that skips the mint does not compile, the surface
/// holding the type.)
#[test]
fn a_frustum_along_or_across_its_axis_is_no_cone() {
    use sweep::blend::arms::{Meridian, RevolvedForm, Unminted, coaxial_chamfer};
    let band = Band::linear(Tol::witness()).unwrap();
    let sheet = Meridian::new(
        geom::Line {
            origin: geom_core::Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        },
        geom_core::Point3::new(1.0, 0.0, 0.0),
        band,
    )
    .expect("the sheet's frame mints");
    let frustum = |off: Vec3<f64>| {
        let feet = [sheet.rim() + off, sheet.rim() - off];
        coaxial_chamfer(&sheet, feet, 0.25, RevolvedForm::Cone)
            .ruled()
            .expect("a chamfer's band asks predicate 3 nothing")
            .mint()
    };
    match frustum(Vec3::new(0.0, 0.0, 0.25)) {
        Err(Unminted::Slope(geom::ConeSlopeRefusal::Zero { slope })) => {
            assert_eq!(slope.as_given(), None, "told as computed: {slope:?}");
        }
        other => panic!("feet along the axis are a line: {other:?}"),
    }
    match frustum(Vec3::new(0.25, 0.0, 0.0)) {
        Err(Unminted::Slope(geom::ConeSlopeRefusal::Unbounded { slope })) => {
            assert_eq!(slope.as_given(), None, "told as computed: {slope:?}");
        }
        other => panic!("feet across the axis are a plane: {other:?}"),
    }
}

fn sphere_faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(k, _)| k)
        .filter(|&k| matches!(body.face_surface(k), Ok(Surface::Sphere { .. })))
        .collect()
}

/// **A sphere face moved past every finite radius refuses as a limit**
/// (DESIGN `[sizes]` Q6), each case pinned to its one variant and its
/// standing:
/// - moved by an infinite distance, the offset's radius is no size
///   (`Offset { RadiusBeyondRange }`);
/// - the zone, moved by `1e306` or `MAX`, has no circle to meet its cap
///   in: the section circle's mint refuses (`EdgeSection { Closed(Size) }`);
/// - the dome, moved as far, solves its pole's points finite and past
///   the range apart, which the corner agreement reads first
///   (`VertexBeyondRange`), where it escalated on an infinite margin.
///
/// Mutants: `plane_sphere_section_read` mapping its mint's refusal to an
/// escalation reads red on the zone; the corner's overflow read as a gap
/// (the escalation) reads red on the dome; either standing delegation
/// dropped reads red on its case.
#[test]
fn a_sphere_face_moved_past_every_finite_radius_refuses() {
    let t = Tol::witness();
    let limit =
        |e: &ReplaceFaceError<f64>| e.standing_for_tests() == Ok(geom_core::ladder::Refusal::Limit);
    for (name, body) in [
        ("the dome", dome(1.0, t)),
        ("the zone", sphere_zone(0.6, Revolution::Full, t)),
    ] {
        let faces = sphere_faces(&body);
        assert!(!faces.is_empty(), "{name} has a sphere face");
        for face in faces {
            for d in [f64::INFINITY, f64::MAX, 1e306] {
                let mut moved = body.clone();
                let got = topo::replace_face_offset(
                    &mut moved,
                    face,
                    d,
                    t,
                    geom_core::WorkAllowance::ONE,
                );
                let reached = match (&got, d.is_infinite(), name) {
                    (
                        Err(
                            e @ ReplaceFaceError::Offset {
                                error: geom_brep::OffsetError::RadiusBeyondRange { .. },
                                ..
                            },
                        ),
                        true,
                        _,
                    ) => limit(e),
                    (
                        Err(
                            e @ ReplaceFaceError::EdgeSection {
                                verdict:
                                    topo::SectionVerdict::Closed(geom_brep::SectionError::Size {
                                        refusal: geom_core::SizeRefusal::Unbounded { .. },
                                        ..
                                    }),
                                ..
                            },
                        ),
                        false,
                        "the zone",
                    ) => limit(e),
                    (Err(e @ ReplaceFaceError::VertexBeyondRange { .. }), false, "the dome") => {
                        limit(e)
                    }
                    _ => false,
                };
                assert!(
                    reached,
                    "{name}, {d:e}: refuses past the range, a limit: {got:?}"
                );
            }
        }
    }
}

/// A ball moved by an infinite distance has no radius its sphere's
/// witness holds: the offset mint refuses it before any seam is moved.
#[test]
fn a_ball_moved_by_an_infinite_distance_refuses() {
    let t = Tol::witness();
    let band = Band::linear(t).unwrap();
    let body = ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), t);
    let faces = sphere_faces(&body);
    assert!(!faces.is_empty(), "a ball has its sphere faces");
    let mut moved = body.clone();
    let got = topo::offset_charts_together(
        &mut moved,
        &[topo::ChartMove {
            faces,
            distance: f64::INFINITY,
        }],
        band,
        t,
    );
    assert!(
        matches!(
            &got,
            Err(e @ ReplaceFaceError::Offset {
                error: geom_brep::OffsetError::RadiusBeyondRange { .. },
                ..
            }) if e.standing_for_tests() == Ok(geom_core::ladder::Refusal::Limit)
        ),
        "the moved radius is no size, a limit: {got:?}"
    );
}

/// **The dome at `Interval`**, each distance pinned to its one variant
/// and its standing, a limit (DESIGN `[sizes]` Q6): at `1e200` and
/// `1e306` the pole's solved points are finite enclosures whose distance
/// overflows (`VertexBeyondRange`), read before any circle is minted; at
/// `MAX` the moved radius's own enclosure reaches `∞`, which the offset
/// mint refuses first (`Offset { RadiusBeyondRange }`).
#[test]
fn the_dome_moved_past_the_float_range_refuses_as_a_limit_at_interval() {
    let t = Tol::witness();
    let iv = <Interval as Real>::from_f64;
    let profile = dome_profile(1.0)
        .into_iter()
        .map(|(p, bulge)| (Point2::new(iv(p.x), iv(p.y)), iv(bulge)))
        .collect();
    let body: Body<Interval> = revolved_about_y_at(profile, Revolution::Full, t);
    let faces: Vec<FaceKey> = body
        .faces()
        .map(|(k, _)| k)
        .filter(|&k| matches!(body.face_surface(k), Ok(Surface::Sphere { .. })))
        .collect();
    assert!(!faces.is_empty(), "the dome has a sphere face");
    for face in faces {
        for d in [1e306, 1e200, f64::MAX] {
            let mut moved = body.clone();
            let got = topo::replace_face_offset(
                &mut moved,
                face,
                iv(d),
                t,
                geom_core::WorkAllowance::ONE,
            );
            let variant = matches!(
                (&got, d == f64::MAX),
                (Err(ReplaceFaceError::VertexBeyondRange { .. }), false)
                    | (
                        Err(ReplaceFaceError::Offset {
                            error: geom_brep::OffsetError::RadiusBeyondRange { .. },
                            ..
                        }),
                        true,
                    )
            );
            let standing = got.as_ref().err().map(|e| e.standing_for_tests());
            assert!(
                variant && standing == Some(Ok(geom_core::ladder::Refusal::Limit)),
                "{d:e}: the move refuses past the range, a limit: {got:?} ({standing:?})"
            );
        }
    }
}

/// **A circle between two moving charts whose one side's image is past
/// the range refuses as one** (`carried_alike`): the domed vessel's wall
/// and dome moved together by `d` near `MAX` carry the joint circle each
/// by its own action. The wall's `r + d` is a length, but the dome's
/// homothety `(R + d)/R` at `R = ½` overflows, so the dome side's moved
/// radius is no size, `MovedCircleBeyondRange` (a limit, DESIGN `[sizes]`
/// Q6), and the edge is not handed to the section as if that side had
/// no image. A move of `1` plans the circle: the control.
///
/// Mutant: the `Beyond` arm folded into "no image" (`Ok(None)`) reads
/// red here.
#[test]
fn a_joint_circle_moved_past_the_range_on_one_side_refuses() {
    let body = crate::common::shell_operands::domed_vessel(0.5, 1.0);
    let wall: Vec<FaceKey> = body
        .faces()
        .map(|(k, _)| k)
        .filter(|&k| matches!(body.face_surface(k), Ok(Surface::Cylinder { .. })))
        .collect();
    let dome = sphere_faces(&body);
    assert!(wall.len() == 1 && dome.len() == 1, "one wall, one dome");
    let joint = |d: f64| {
        let moves: [(&[FaceKey], f64); 2] = [(&wall, d), (&dome, d)];
        topo::offset_charts_edge_plans_for_tests(
            &body,
            &moves,
            Tol::witness(),
            geom_core::WorkAllowance::ONE,
        )
        .into_iter()
        .filter(|(edge, _)| {
            let halves = body.get_edge(*edge).expect("the edge resolves");
            let sides: Vec<FaceKey> = [halves.he_plus, halves.he_minus]
                .into_iter()
                .filter_map(|he| body.face_of_half_edge(he))
                .collect();
            sides.contains(&wall[0]) && sides.contains(&dome[0])
        })
        .map(|(_, plan)| plan)
        .collect::<Vec<_>>()
    };
    let far = joint(f64::MAX);
    assert!(
        !far.is_empty()
            && far.iter().all(|plan| matches!(
                plan,
                Err(ReplaceFaceError::MovedCircleBeyondRange {
                    refusal: geom_core::SizeRefusal::Unbounded { .. },
                    ..
                })
            )),
        "the joint past the range on the dome's side: {far:?}"
    );
    let near = joint(1.0);
    assert!(
        !near.is_empty() && near.iter().all(|plan| matches!(plan, Ok(None))),
        "the joint moved by one plans: {near:?}"
    );
}
