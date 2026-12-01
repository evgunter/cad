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

/// **A finite size past half the float range refuses typed, at the
/// predicate that refuses it at `1e200`.** The door passes it (it is
/// positive and finite); the lip's arm records its overflowed centre as
/// numbers, and predicate 1 reads the supports' curvature against the
/// radius first, as it does at any size: `RadiusHeadroom`. The chamfer's
/// table has no cone × cap row. On the base this fillet panicked in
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
    for size in [1.5e308, f64::MAX] {
        let f = fillet_edges(&body, &lip, size, t).expect_err("no ball this large is built");
        assert!(
            matches!(f.error, BlendError::RadiusHeadroom { radius, .. } if radius == size),
            "{size:e}: predicate 1 answers, as at 1e200: {f:?}"
        );
        let c = chamfer_edges(&body, &lip, size, t).expect_err("no setback this large is built");
        assert!(
            matches!(c.error, BlendError::ChamferArmUnsupported { .. }),
            "{size:e}: the chamfer has no cone × cap arm: {c:?}"
        );
    }
}

/// **Every requested edge is classified before predicate 1 reads any of
/// them.** A barrel with a torus wall under a rod of radius `0.5`:
/// `(0,0) (1,0)[wall] (1,1) (0.5,1) (0.5,1.5) (0,1.5)` revolved fully.
/// The rod's top rim at `r = 0.5` is headroom-short (its cylinder curves
/// at `1/r`), and the barrel's base rim is torus × plane, a pair no arm
/// covers. Asked together, the rod's rim first, the base rim's
/// `SpineUnsupported` answers; each alone answers for itself.
///
/// Mutant: predicate 1 run on each link as it resolves refuses
/// `RadiusHeadroom` on the rod's rim before the base rim is classified.
#[test]
fn an_uncovered_pair_refuses_before_an_earlier_links_headroom() {
    const BASE: usize = 1;
    const ROD_TOP: usize = 4;
    let t = Tol::witness();
    // The wall's arc, centred off the axis at `(0.8, 0.5)`, the short
    // way round from `(1, 0)` to `(1, 1)`.
    let (cx, cy) = (0.8f64, 0.5f64);
    let sweep = 2.0 * ((1.0 - cy) / (1.0 - cx)).atan();
    let wall = (sweep / 4.0).tan();
    let made = keyed::revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), wall),
            (Point2::new(1.0, 1.0), 0.0),
            (Point2::new(0.5, 1.0), 0.0),
            (Point2::new(0.5, 1.5), 0.0),
            (Point2::new(0.0, 1.5), 0.0),
        ],
        Revolution::Full,
        t,
    );
    let body = finished("the rodded barrel", made.body.clone(), t);
    assert!(
        body.faces()
            .any(|(f, _)| matches!(body.face_surface(f), Ok(Surface::Torus { .. }))),
        "the barrel's wall is a torus"
    );
    let rod = made.rim_in(&body, 0, ROD_TOP);
    let base = made.rim_in(&body, 0, BASE);
    let refusal = |edges: &[topo::EdgeKey]| {
        fillet_edges(&body, edges, 0.5, t)
            .map(|_| ())
            .expect_err("no request here builds")
            .error
    };
    let alone = refusal(&rod);
    assert!(
        matches!(alone, BlendError::RadiusHeadroom { .. }),
        "the rod's rim alone is headroom-short: {alone:?}"
    );
    let alone = refusal(&base);
    assert!(
        matches!(alone, BlendError::SpineUnsupported { edge, .. } if base.contains(&edge)),
        "the base rim alone has no arm: {alone:?}"
    );
    let both = refusal(&[rod.as_slice(), base.as_slice()].concat());
    assert!(
        matches!(both, BlendError::SpineUnsupported { edge, .. } if base.contains(&edge)),
        "the base rim's classification answers before the rod's headroom: {both:?}"
    );
}

/// **A ball whose centre lands on the axis meets predicate 1 first, as
/// before records.** A cylinder × plane rim of radius `R` filleted at
/// `r = R` rests the ball's centre on the axis, a spine of radius zero.
/// The arm records that spine as a number, so the battery's first
/// predicate on the link, `fillet3_radius_headroom`, answers: the rim's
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
    let record = sheet
        .blend(
            trace(Vec3::new(1.0, 0.0, 0.0)),
            trace(Vec3::new(0.0, 0.0, 1.0)),
            1.0,
            Branch::Rim,
        )
        .expect("the arm records the spine as a number");
    let sweep::blend::arms::BandRecord::Torus { spine, tube, .. } = record.band else {
        panic!("a coaxial band is a torus");
    };
    assert_eq!(spine, 0.0, "the spine on the axis");
    let band = Band::linear(Tol::witness()).unwrap();
    let got = sweep::blend::battery::spine_regularity(
        record.band.spine(),
        tube,
        (topo::EdgeKey::default(), band),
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
/// `fillet3_face_clearance`'s, decided before the band); the bare record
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
    use sweep::blend::arms::{ArmSize, Meridian, Unminted, chamfer_frustum};
    let sheet = Meridian::new(
        geom::Line {
            origin: geom_core::Point3::new(0.0, 0.0, 0.0),
            dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        },
        geom_core::Point3::new(1.0, 0.0, 0.0),
        Band::linear(Tol::witness()).unwrap(),
    )
    .expect("the sheet's frame mints");
    // The plane `z = 0` (outward `+z`) and the cylinder of radius 1
    // (outward `+x` at the rim), traversed along `+y`.
    let record = chamfer_frustum(
        &sheet,
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
        1.0,
    );
    match record.mint(None, Band::linear(Tol::witness()).unwrap()) {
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
