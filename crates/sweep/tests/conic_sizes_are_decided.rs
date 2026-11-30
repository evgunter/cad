//! **A door handed a size with no finite value refuses it typed.** The
//! blend arms and the offset doors mint circles from the size they are
//! handed, and `geom::Circle::new` panics on a radius that is not
//! finite.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

test_utils::gated_to![
    "crates/sweep/src/blend/",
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
/// Positive and past every length, it is a limit of its own
/// (`SizeBeyondRange`, naming the end that fails), not a size that is
/// not positive; a finite size is the lever, and the control follows it.
///
/// Mutant: `nonpositive_size_gate` without its finite upper end panics
/// in `Circle::new: radius NaN` on the fillet.
#[test]
fn a_blend_of_infinite_size_is_refused_at_the_door() {
    let t = Tol::witness();
    let made = keyed::lantern(t);
    let body = finished("the lantern", made.body.clone(), t);
    let lip = made.rim_in(&body, 0, lantern_rims::LIP);
    let f = fillet_edges(&body, &lip, f64::INFINITY, t).expect_err("no ball is infinite");
    assert!(
        matches!(f.error, BlendError::SizeBeyondRange { size } if size == f64::INFINITY),
        "fillet: {f:?}"
    );
    let c = chamfer_edges(&body, &lip, f64::INFINITY, t).expect_err("no setback is infinite");
    assert!(
        matches!(c.error, BlendError::SizeBeyondRange { size } if size == f64::INFINITY),
        "chamfer: {c:?}"
    );
    assert!(
        f.to_string().contains("beyond the representable range"),
        "the refusal names its limit: {f}"
    );
    let finite = chamfer_edges(&body, &lip, 0.01, t);
    assert!(
        !matches!(
            finite.as_ref().map_err(|e| &e.error),
            Err(BlendError::SizeBeyondRange { .. } | BlendError::NonpositiveSize { .. })
        ),
        "the control: a finite setback passes the gate: {finite:?}"
    );
}

/// **A finite size past half the float range refuses typed.** The
/// door passes it (it is positive and finite), the lip's two straight
/// traces decide no room, and the sheet's centre overflows: the arm's
/// sizes are minted as they are computed, so the overflow is the arm's
/// own refusal, or a predicate's before it, and never a panic. On the
/// base this panicked in `Circle::new: radius NaN`; an unminted size no
/// longer type-checks into a record, so the row has no mutant short of
/// the type.
#[test]
fn a_blend_past_half_the_float_range_refuses_typed() {
    let t = Tol::witness();
    let made = keyed::lantern(t);
    let body = finished("the lantern", made.body.clone(), t);
    let lip = made.rim_in(&body, 0, lantern_rims::LIP);
    for size in [1.5e308, f64::MAX] {
        let f = fillet_edges(&body, &lip, size, t).expect_err("no ball this large is built");
        assert!(
            !matches!(
                f.error,
                BlendError::SizeBeyondRange { .. } | BlendError::NonpositiveSize { .. }
            ),
            "{size:e}: the door passes a finite positive size: {f:?}"
        );
        let c = chamfer_edges(&body, &lip, size, t).expect_err("no setback this large is built");
        assert!(
            !matches!(
                c.error,
                BlendError::SizeBeyondRange { .. } | BlendError::NonpositiveSize { .. }
            ),
            "{size:e}: the door passes a finite positive setback: {c:?}"
        );
    }
}

/// **A coaxial arm whose ball centre lies on the axis refuses its spine
/// at the mint.** In the meridian of the axis `z` through the rim
/// `(1, 0, 0)`, a horizontal and a vertical trace meeting square put a
/// ball of radius 1 at `(0, 0, −1)` exactly: the spine `|s| = 0` is no
/// size. The refusal is the arm's, told as computed and as not positive.
///
/// Mutant: `arms::sized` minting at the given role reds the told role.
#[test]
fn a_spine_on_the_axis_is_no_size() {
    use geom_brep::SurfaceSide;
    use sweep::blend::arms::{ArmSize, Branch, Meridian, SupportTrace};
    let sheet = Meridian {
        axis: geom::Line {
            origin: geom_core::Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        },
        rim: geom_core::Point3::new(1.0, 0.0, 0.0),
    };
    let trace = |n: Vec3<f64>| SupportTrace::Straight {
        normal: n,
        side: SurfaceSide::Inner,
    };
    let centre = sweep::blend::arms::sheet_center(
        sheet.rim,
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
    let refused = sheet
        .blend(
            trace(Vec3::new(1.0, 0.0, 0.0)),
            trace(Vec3::new(0.0, 0.0, 1.0)),
            1.0,
            Branch::Rim,
        )
        .expect_err("a spine of radius zero is no size");
    assert_eq!(refused.size, ArmSize::Spine);
    let geom_core::SizeRefusal::Zero { size } = &refused.refusal else {
        panic!("an exact zero refuses as zero: {refused:?}");
    };
    assert_eq!(size.as_given(), None, "the spine is told as computed");
    assert!(
        refused.refusal.to_string().ends_with("is not positive"),
        "{}",
        refused.refusal
    );
}

/// **A chamfer frustum whose plane foot reaches the axis refuses its trim
/// circle at the mint.** A rim of radius 1 on a plane square to the axis,
/// chamfered by 1: the plane foot is the axis point, a trim circle of
/// radius zero. The battery refuses it first (the frustum's plane trim is
/// `fillet3_face_clearance`'s, decided before the band); the bare arm
/// refuses it on its own.
#[test]
fn a_frustum_trim_on_the_axis_is_no_size() {
    use sweep::blend::arms::{ArmSize, Meridian, chamfer_frustum};
    let sheet = Meridian {
        axis: geom::Line {
            origin: geom_core::Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        },
        rim: geom_core::Point3::new(1.0, 0.0, 0.0),
    };
    // The plane `z = 0` (outward `+z`) and the cylinder of radius 1
    // (outward `+x` at the rim), traversed along `+y`.
    let refused = chamfer_frustum(
        &sheet,
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
        1.0,
    )
    .expect_err("a trim circle of radius zero is no size");
    assert_eq!(refused.size, ArmSize::Trim);
    assert!(
        matches!(refused.refusal, geom_core::SizeRefusal::Zero { .. }),
        "{refused:?}"
    );
}

fn sphere_faces(body: &Body<f64>) -> Vec<FaceKey> {
    body.faces()
        .map(|(k, _)| k)
        .filter(|&k| matches!(body.face_surface(k), Ok(Surface::Sphere { .. })))
        .collect()
}

/// A sphere moved by an infinite distance, or by one whose section
/// radius is past the float range, has no circle to meet its cap in.
///
/// Mutant: `plane_sphere_section_read` without the read of the radius'
/// width panics in `Circle::new: radius inf` at the first move.
#[test]
fn a_sphere_face_moved_past_every_finite_radius_refuses() {
    let t = Tol::witness();
    for (name, body) in [
        ("the dome", dome(1.0, t)),
        ("the zone", sphere_zone(0.6, Revolution::Full, t)),
    ] {
        let faces = sphere_faces(&body);
        assert!(!faces.is_empty(), "{name} has a sphere face");
        for face in faces {
            for d in [f64::INFINITY, f64::MAX, 1e306] {
                let mut moved = body.clone();
                let got = topo::replace_face_offset(&mut moved, face, d, t);
                assert!(
                    matches!(got, Err(ReplaceFaceError::Escalated { .. })),
                    "{name}, {d:e}: the move escalates: {got:?}"
                );
            }
        }
    }
}

/// A ball's seam is a great circle of its sphere, moved concentrically:
/// its radius is the stored circle's plus the distance.
///
/// Mutant: `offset_axial::moved_seam` storing its radius undecided
/// panics in `Circle::new: radius inf`.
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
        matches!(got, Err(ReplaceFaceError::Escalated { .. })),
        "the move escalates: {got:?}"
    );
}

/// **The dome at `Interval`**: a moved sphere whose section radius is
/// past the float range has an infinite upper end, whose own width is not poison;
/// each site reads it through the constructors' predicate
/// (`geom::conic_size_read`) and escalates.
///
/// Mutant: `conic_size_read` asking `is_finite_length` panics in
/// `Circle::new` at every distance.
#[test]
fn the_dome_moved_past_the_float_range_escalates_at_interval() {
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
            let got = topo::replace_face_offset(&mut moved, face, iv(d), t);
            assert!(
                matches!(got, Err(ReplaceFaceError::Escalated { .. })),
                "{d:e}: the move escalates: {got:?}"
            );
        }
    }
}
