//! **A sphere against a torus or a cone, certified on the no-crossings
//! path by the section pass.**
//!
//! With no crossing anywhere, the fallback's vertex probe is sound only
//! when every face pair is certified disjoint. The sphere extent scan
//! did that for a sphere's pairs, and refused every torus or cone face
//! its ball's box met: its only certificates are box separation and the
//! plane escape, and neither kind is ever an escape face. The section
//! certificate answers the question the scan was asking — with no
//! event anywhere, "every component cleared" is disjointness — so those
//! pairs are now the section pass's, and the scan steps past them.
//!
//! - **Sphere × torus** answers where the certificate clears: a ball in
//!   the donut's hole, a ball around the whole donut, a ball inside the
//!   tube. Each union is checked against its closed-form volume and
//!   `point_in_solid`. A ball scraping the tube in an oval interior to
//!   both faces is certified a loop inside both (R-loop), and builds
//!   through a cut-in of the ball's face whose cut the output stage
//!   closes (`topo::boolean::slit`).
//! - **Sphere × cone** is examined by the pass: a ball strictly inside
//!   the cone is certified apart, and a ball meeting the lateral face in
//!   a loop with no crossing is certified R-loop and builds through a
//!   cut-in of the ball's face, as the scraping ball does.
//!
//! The mutant is the scan stepping past the pair without the pass
//! taking it up: then nothing examines the pair, the scraping ball's
//! union comes back a valid body that counts the lens twice, and the
//! cone rows certify a pair no one looked at.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::revolve_common;

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, test_support::bulge_loop};
use revolve_common::{axis_y, validated};
use sweep::test_support::finished;
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, Body, BooleanError, BooleanOp, SolidContainment};

/// A ball of radius `r` centred at `c`, poled along `y`: its seam
/// meridians lie in the plane `z = c.z`.
fn ball_at(r: f64, c: Vec3<f64>) -> AtRestBody<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, -r), 1.0),
        (Point2::new(0.0, r), 0.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let ball = revolve(&vp, axis, Revolution::Full, Tol::witness())
        .unwrap()
        .body;
    let placed =
        topo::transform_rigid(&ball, &geom_core::RigidMotion::translation(c).unwrap()).unwrap();
    finished("the ball", placed, Tol::witness())
}

/// A ball of radius `r` centred at `c`, poled along `z`: its seam
/// meridians lie in the plane `y = c.y`. Centred on the donut's axis,
/// each is a circle coaxial with the donut, which the crossing layer's
/// torus residual bounds exactly; a `y`-poled ball's meridians pass
/// through that axis, where the bound is honestly infinite and the
/// circle rung refuses before the no-crossings path is reached.
fn ball_poled_z(r: f64, c: Vec3<f64>) -> AtRestBody<f64> {
    let ball = ball_at(r, Vec3::new(0.0, 0.0, 0.0));
    let turn = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), Vec3::unit_x(), PI / 2.0);
    let placed = topo::transform_rigid(
        &ball,
        &geom_core::test_support::rigid(&turn, Tol::witness()),
    )
    .unwrap();
    let placed =
        topo::transform_rigid(&placed, &geom_core::RigidMotion::translation(c).unwrap()).unwrap();
    finished("the z-poled ball", placed, Tol::witness())
}

/// The donut: `R = 2`, `r = 1/2` about `y`. Its seam meridians lie in
/// the plane `z = 0`, and its two parallels at `y = ±1/2`.
fn donut() -> AtRestBody<f64> {
    let donut = revolve(
        &validated(vec![revolve_common::donut_profile()]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body;
    finished("the donut", donut, Tol::witness())
}

/// `2π²Rr²`.
const DONUT_VOLUME: f64 = PI * PI;

fn ball_volume(r: f64) -> f64 {
    4.0 / 3.0 * PI * r * r * r
}

fn volume(b: &Body<f64>) -> f64 {
    topo::test_support::pinned_volume(
        "the volume integrates",
        &topo::test_support::finished("the measured body", topo::Body::clone(b), Tol::witness()),
        Tol::witness(),
    )
    .volume
}

fn close(got: f64, want: f64, what: &str) {
    assert!(
        (got - want).abs() <= 1e-9 * want.abs().max(1.0),
        "{what}: {got} against the closed form {want}"
    );
}

fn pis(b: &Body<f64>, q: Point3<f64>) -> SolidContainment {
    let band = geom_core::Band::linear(Tol::witness()).unwrap();
    topo::point_in_solid(b, q, band, Tol::witness()).unwrap()
}

/// The union's one body, its volume against `want`, and each named
/// point's containment.
fn union_answers(
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    want: f64,
    points: &[(Point3<f64>, SolidContainment)],
    what: &str,
) {
    for (x, y, order) in [(a, b, "a ∪ b"), (b, a, "b ∪ a")] {
        let r =
            topo::union(x, y, Tol::witness()).unwrap_or_else(|e| panic!("{what}, {order}: {e:?}"));
        let body = &r.body().expect("a union is never empty").body;
        close(volume(body), want, &format!("{what}, {order}"));
        for &(q, c) in points {
            assert_eq!(pis(body, q), c, "{what}, {order}: {q:?}");
        }
    }
}

/// **A ball in the donut's hole** (`r = 1` at the origin; the hole's
/// radius is `3/2`). The ball's box meets the donut's inner faces, so
/// the scan refused; the certificate finds no component (W0). The union
/// is the two solids side by side.
#[test]
fn a_ball_in_the_donuts_hole_unions_by_its_closed_form() {
    union_answers(
        &donut(),
        &ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0)),
        DONUT_VOLUME + ball_volume(1.0),
        &[
            (Point3::new(0.0, 0.0, 0.0), SolidContainment::In),
            (Point3::new(0.0, 0.3, 2.0), SolidContainment::In),
            (Point3::new(1.25, 0.0, 0.0), SolidContainment::Out),
            (Point3::new(0.0, 0.0, 3.0), SolidContainment::Out),
        ],
        "ball in the hole",
    );
}

/// **A ball around the whole donut** (`r = 3 > R + r`): no component
/// again, and the union is the ball.
#[test]
fn a_ball_around_the_donut_unions_to_the_ball() {
    union_answers(
        &donut(),
        &ball_poled_z(3.0, Vec3::new(0.0, 0.0, 0.0)),
        ball_volume(3.0),
        &[
            (Point3::new(0.0, 0.0, 0.0), SolidContainment::In),
            (Point3::new(0.0, 0.0, 2.0), SolidContainment::In),
            (Point3::new(2.9, 0.0, 0.0), SolidContainment::In),
            (Point3::new(0.0, 3.1, 0.0), SolidContainment::Out),
        ],
        "ball around the donut",
    );
}

/// **A ball inside the tube** (`r = 1/5` on the core circle, clear of
/// every donut edge): the union is the donut.
#[test]
fn a_ball_inside_the_tube_unions_to_the_donut() {
    union_answers(
        &donut(),
        &ball_at(0.2, Vec3::new(0.0, 0.0, 2.0)),
        DONUT_VOLUME,
        &[
            (Point3::new(0.0, 0.0, 2.0), SolidContainment::In),
            (Point3::new(0.0, 0.0, 2.45), SolidContainment::In),
            (Point3::new(0.0, 0.0, 0.0), SolidContainment::Out),
        ],
        "ball inside the tube",
    );
}

/// **A ball scraping the tube's outer equator** (`r = 3/10` at
/// `(0, 0, 2.7)`): it meets the torus in one oval, interior to both
/// faces — clear of the donut's seams and parallels, and of the ball's
/// own meridians in the plane `z = 2.7`. No crossing sees it, and the
/// certificate proves it a loop inside both faces (R-loop). The ball's
/// face is cut in along a meridian of its chart the oval's tube is read
/// crossing, the op re-enters on the crossings, and the output
/// stage closes the cut (`topo::boolean::slit`). Every op builds in both operand orders, with
/// no trace of the cut. The lens is the intersection: the union and the
/// differences answer the operands' closed forms with it, and it answers
/// its integral over slices across the donut's axis
/// (`sweep::test_support::lens`) within the volume claim and ten times
/// the integral's estimated error. (A result is not
/// read by `point_in_solid`, which refuses the ball's face bounded by the
/// oval: `work/inside/point-in-solid-refuses-a-sphere-face-bounded-by-a-spline-chord.md`.)
#[test]
fn a_ball_scraping_the_tube_builds_through_a_cut_in() {
    let (d, b) = (donut(), ball_at(0.3, Vec3::new(0.0, 0.0, 2.7)));
    let (vd, vb) = (DONUT_VOLUME, ball_volume(0.3));
    // The lens over slices across the donut's axis (major radius 2,
    // tube 1/2, about `y`), the ball's centre 2.7 off it at height 0.
    let (slice, ends) = sweep::test_support::lens::torus_slice(2.0, 0.5);
    let (integral, error) =
        sweep::test_support::lens::ball_in_revolved(0.3, (2.7, 0.0), (slice, &ends), 2000);
    let claim = 1e-6 * (vd + vb);
    for (x, y, order) in [(&d, &b, "d, b"), (&b, &d, "b, d")] {
        let built = |op: BooleanOp, r: Result<topo::BooleanResult<f64>, BooleanError>| {
            let label = format!("{order}, {op:?}");
            let r = r.unwrap_or_else(|e| panic!("{label}: the op builds, got {e:?}"));
            sweep::test_support::cut_trace::assert_no_cut_trace(&label, &r, [x, y]);
            let v = volume(&r.body().expect("a body").body);
            (label, v)
        };
        let lens = built(BooleanOp::Intersect, topo::intersect(x, y, Tol::witness()));
        let l = lens.1;
        assert!(
            (l - integral).abs() <= claim + 10.0 * error,
            "{}: the lens {l} against its integral {integral} ± {error}",
            lens.0
        );
        let (vx, vy) = if order == "d, b" { (vd, vb) } else { (vb, vd) };
        for ((label, v), want) in [
            (
                built(BooleanOp::Union, topo::union(x, y, Tol::witness())),
                vd + vb - l,
            ),
            (lens, l),
            (
                built(BooleanOp::Subtract, topo::subtract(x, y, Tol::witness())),
                vx - l,
            ),
            (
                built(BooleanOp::Subtract, topo::subtract(y, x, Tol::witness())),
                vy - l,
            ),
        ] {
            assert!(
                (v - want).abs() <= claim,
                "{label}: {v} against the closed forms with the lens, {want}"
            );
        }
    }
}

// -------------------------------------------------------------------
// Sphere × cone: examined by the pass.
// -------------------------------------------------------------------

/// The `revolve_cone` triangle revolved a quarter turn: apex
/// `(0, 1, 0)`, base radius `1` at `y = 0`, the quadrant `x > 0, z < 0`.
fn quarter_cone() -> Body<f64> {
    revolve(
        &validated(vec![ProfileLoop::polygon([
            Point2::new(0.0, 0.0),
            Point2::new(1.0, 0.0),
            Point2::new(0.0, 1.0),
        ])]),
        axis_y(),
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// The lateral ball's eight ops at ε 1e-6 (∩, ∪ and both differences,
/// the cone first, then the ball first): each escalates, typed, at the
/// pierce curvature (`BooleanDecision::PierceCurvature`), a margin of
/// `1.26e-6` read in the band `[1e-6, 1e-5]` on a ball of radius `0.05`.
/// Measured. Before the cone's cut-in, every op refused at the section
/// pass at every ε.
const LATERAL_COARSE: [&str; 8] = ["escalated PierceCurvature at 1.260e-6 in Band { zero: 1e-6, escalate: 9.999999999999999e-6 }";
    8];

/// **A ball strictly inside the cone, and one meeting its lateral face
/// in a loop with no crossing.** Both boxes meet the cone face's, so the
/// pass takes both up. The ball inside meets the double cone nowhere
/// (W0), and the path certifies it with no re-cut. The ball on the
/// lateral face meets it in one null loop whose witness lies inside
/// both faces, with no event: R-loop, and the pass asks for one cut-in of
/// the ball's face, whose every op builds at the volumes a slice-by-slice
/// integral of the ball's part gives at ε 1e-9 and 1e-12, and escalates,
/// typed, at 1e-6 ([`LATERAL_COARSE`]). The mutant reading that loop's arc
/// of generators as the whole circle claims two essential curves, which
/// W2 clears on the apex-closed face: the certificates pass with no
/// cut-in, red.
#[test]
fn a_ball_against_a_cone_face_is_the_section_passs() {
    let cone = quarter_cone();
    let inside = ball_at(0.05, Vec3::new(0.2, 0.3, -0.2));
    for (a, b) in [(&cone, &*inside), (&*inside, &cone)] {
        assert_eq!(
            topo::test_support::no_crossings_certificates(BooleanOp::Union, a, b, Tol::witness())
                .unwrap(),
            (0, 0),
            "the ball inside is apart"
        );
    }
    let cone_face =
        |f: topo::FaceKey| matches!(cone.face_surface(f), Ok(geom::Surface::Cone { .. }));
    let pairs: Vec<String> = topo::test_support::no_crossings_section_report(
        BooleanOp::Union,
        &cone,
        &inside,
        Tol::witness(),
    )
    .unwrap()
    .into_iter()
    .filter(|(fa, _, _)| cone_face(*fa))
    .map(|(_, _, v)| v)
    .collect();
    assert!(
        !pairs.is_empty() && pairs.iter().all(|v| v == "Ok([])"),
        "the ball inside meets the double cone nowhere (W0): {pairs:?}"
    );
    // The foot `(0.45 cos φ, 0.55, 0.45 sin φ)` at `φ = −π/4`, and the
    // centre `0.045` out along the outward normal `(r̂ + ŷ)/√2`: the ball
    // meets the face in a cap of half-angle `acos 0.9 ≈ 26°`, clear of
    // its own meridians (30° off) and poles (45° off).
    let h = 0.5_f64.sqrt();
    let foot = Vec3::new(0.45 * h, 0.55, -0.45 * h);
    let centre = foot + Vec3::new(0.5, h, -0.5) * 0.045;
    // The ball on the lateral face: the pass reads its loop (R-loop) and
    // asks for one cut-in of the ball's face, nothing deferred.
    let lateral = ball_at(0.05, centre);
    for (a, b) in [(&cone, &*lateral), (&*lateral, &cone)] {
        assert_eq!(
            topo::test_support::no_crossings_certificates(BooleanOp::Union, a, b, Tol::witness())
                .unwrap(),
            (1, 0),
            "the ball on the lateral face is cut in"
        );
    }
    // Every op builds, at the volumes the ball's part of the cone gives,
    // that part integrated over slices across the cone's axis (the cone's
    // slice the disc of radius `1 − y`, the quadrant holding the ball's
    // whole slice).
    let cone = finished("the quarter cone", cone, Tol::witness());
    let (vc, vb) = (PI / 12.0, ball_volume(0.05));
    let e = (centre.x.powi(2) + centre.z.powi(2)).sqrt();
    let (integral, error) = sweep::test_support::lens::ball_in_revolved(
        0.05,
        (e, centre.y),
        (
            |y: f64| (0.0..=1.0).contains(&y).then_some((0.0, 1.0 - y)),
            &[],
        ),
        2000,
    );
    // Each volume is read against its own size: within its pad, the
    // oracle's error estimate and `1e-9` of itself, so a cut-in losing a
    // part in a million of the ball's part reds. Each pad is held under
    // `1e-6` of its volume (the widest measured is `3.4e-7`, ∩ at ε 1e-12).
    let near =
        |v: f64, pad: f64, want: f64| (v - want).abs() <= pad + 10.0 * error + 1e-9 * want.abs();
    let mut got = Vec::new();
    for (x, y, (vx, vy), order) in [
        (&cone, &lateral, (vc, vb), "the cone first"),
        (&lateral, &cone, (vb, vc), "the ball first"),
    ] {
        // Each op's volume as its certified bracket, `(volume, pad)` (a
        // ball this small does not meet the pinned resolution at a fine
        // ε), or its refusal by kind.
        let run = |op: &str, r: Result<topo::BooleanResult<f64>, BooleanError>| {
            let label = format!("{order}, {op}");
            match r {
                Ok(r) => {
                    sweep::test_support::cut_trace::assert_no_cut_trace(&label, &r, [x, y]);
                    let body = finished(
                        "the measured body",
                        r.body().expect("a body").body.clone(),
                        Tol::witness(),
                    );
                    let m = topo::mass_properties(
                        &body,
                        Tol::witness(),
                        topo::test_support::pinned_resolution(Tol::witness()),
                    )
                    .unwrap_or_else(|e| panic!("{label}: the body does not measure: {e:?}"))
                    .enclosure;
                    assert!(
                        m.volume_pad <= 1e-6 * m.volume.abs(),
                        "{label}: the volume {} carries a pad {} past its ceiling",
                        m.volume,
                        m.volume_pad
                    );
                    (label, Some((m.volume, m.volume_pad)), "built".to_owned())
                }
                Err(
                    e @ (BooleanError::JoinDesync { .. }
                    | BooleanError::ClassificationInvariant { .. }),
                ) => {
                    panic!("{label}: a defect: {e:?}")
                }
                // An escalation by its decision, its margin to three
                // figures, and its band.
                Err(BooleanError::Escalated { decision, diag }) => {
                    let shown = format!("{:?}", diag.margin);
                    let margin: f64 = shown
                        .split("Value(")
                        .nth(1)
                        .and_then(|rest| rest.split([',', ')']).next())
                        .and_then(|v| v.trim().parse().ok())
                        .unwrap_or_else(|| panic!("{label}: a margin with a value: {shown}"));
                    (
                        label,
                        None,
                        format!("escalated {decision:?} at {margin:.3e} in {:?}", diag.band),
                    )
                }
                Err(e) => (label, None, format!("{e:?}")),
            }
        };
        let runs = [
            run("∩", topo::intersect(x, y, Tol::witness())),
            run("∪", topo::union(x, y, Tol::witness())),
            run("x ∖ y", topo::subtract(x, y, Tol::witness())),
            run("y ∖ x", topo::subtract(y, x, Tol::witness())),
        ];
        for (label, v, outcome) in &runs {
            println!("[lateral] {label}: {outcome} {v:?}");
            got.push(outcome.clone());
        }
        // Every op against the oracle's integral of the ball's part, `I`:
        // ∩ is `I`, ∪ is `|cone| + |ball| − I`, each difference its first
        // operand less `I`.
        let wants = [integral, vc + vb - integral, vx - integral, vy - integral];
        for ((label, v, _), want) in runs.iter().zip(wants) {
            if let Some((v, pad)) = *v {
                assert!(
                    near(v, pad, want),
                    "{label}: {v} ± {pad:e} against {want} (the ball's part {integral} ± {error:e})"
                );
            }
        }
    }
    // Every op builds at ε 1e-9 and 1e-12; at ε 1e-6 every op escalates,
    // typed ([`LATERAL_COARSE`]).
    let want: Vec<String> = if Tol::witness().eps() >= 1e-6 {
        LATERAL_COARSE.iter().map(|s| (*s).to_owned()).collect()
    } else {
        vec!["built".to_owned(); 8]
    };
    assert_eq!(got, want, "the ball on the lateral face: each op's outcome");
}

/// **A cone face bounded by a spline places its own points.** The quarter
/// cone less nothing but a small ball on its side: `∩` is a lens whose
/// cone face is a disc inside one closed spline. The face's door
/// (`topo::cell_region::station_region`) places the disc's middle in it,
/// a point of the cone past the disc and the middle's image through the
/// apex out of it. Red where the cone's region reads no spline edge
/// (`None` at all three).
#[test]
fn a_cone_disc_inside_a_spline_places_its_middle() {
    let tol = Tol::witness();
    let h = 0.5_f64.sqrt();
    let foot = Vec3::new(0.45 * h, 0.55, -0.45 * h);
    let ball = ball_at(0.05, foot + Vec3::new(0.5, h, -0.5) * 0.045);
    let cone = finished("the quarter cone", quarter_cone(), tol);
    let lens = topo::intersect(&cone, &ball, tol);
    if test_utils::kernel_limit::at_row(tol.eps(), &[1e-6]) {
        assert!(
            matches!(&lens, Err(e) if format!("{e:?}").contains("PierceCurvature")),
            "pinned to refuse at ε 1e-6: {:?}",
            lens.map(|_| "a result")
        );
        test_utils::vacuity::stood_down(
            "the cone disc's middle at ε 1e-6",
            "where the face's door places the disc's middle: the lens does not build at \
             this ε (`LATERAL_COARSE`); it is read at ε 1e-9 and 1e-12",
        );
        return;
    }
    let lens = lens.expect("the lens builds");
    let lens = &lens.body().expect("a body").body;
    let band = geom_core::Band::linear(tol).expect("the run's band");
    let (face, surface) = lens
        .faces()
        .find_map(|(f, _)| match lens.face_surface(f) {
            Ok(s @ geom::Surface::Cone { .. }) => Some((f, s.clone())),
            _ => None,
        })
        .expect("a cone face");
    let at = |p: Vec3<f64>| {
        surface
            .chart_point(Point3::origin() + p, band)
            .expect("a foot")
            .uv
    };
    let middle = at(foot);
    let place = |u: f64, v: f64| topo::cell_region::station_region(lens, face, (u, v), band);
    use topo::FaceContainment::{In, Out};
    assert_eq!(place(middle.x, middle.y), Some(In), "the disc's middle");
    assert_eq!(place(middle.x + 0.5, middle.y), Some(Out), "past the disc");
    assert_eq!(place(middle.x, -middle.y), Some(Out), "the mirror nappe");
}

/// **A cone less a ball scraped past its apex is the cone less the
/// lens.** A ball of radius 0.05 centred on the lateral face `0.05 + d`
/// down a
/// generator, so that its section passes the apex by about `d`, `10⁻⁴` here:
/// `A ∖ B` places its shells through a cone face the section's spline
/// bounds, near the apex and on one nappe. Its volume and the
/// intersection's sum to the cone's.
#[test]
fn a_ball_scraping_past_a_cones_apex_subtracts() {
    let tol = Tol::witness();
    let height = 1.2 / (PI / 6.0).tan();
    let cone = revolve(
        &validated(vec![ProfileLoop::polygon([
            Point2::new(0.0, 0.0),
            Point2::new(1.2, 0.0),
            Point2::new(0.0, height),
        ])]),
        axis_y(),
        Revolution::Full,
        tol,
    )
    .unwrap()
    .body
    .into_body();
    let whole = volume(&cone);
    let cone = finished("the cone", cone, tol);
    let down = Vec3::new(1.2, -height, 0.0);
    let down = down / down.norm();
    let (c, s) = (0.7f64.cos(), 0.7f64.sin());
    let down = Vec3::new(down.x * c, down.y, -down.x * s);
    let ball = ball_at(0.05, Vec3::new(0.0, height, 0.0) + down * (0.05 + 1e-4));
    let less = topo::subtract(&cone, &ball, tol);
    if test_utils::kernel_limit::at_row(tol.eps(), &[1e-6]) {
        assert!(
            matches!(&less, Err(BooleanError::GermSectionUnbuilt { .. })),
            "pinned to refuse at ε 1e-6: {:?}",
            less.map(|_| "a result")
        );
        test_utils::vacuity::stood_down(
            "the cone less the ball past its apex at ε 1e-6",
            "that the difference and the lens fill the cone: the section does not march \
             at this ε; it is read at ε 1e-9 and 1e-12",
        );
        return;
    }
    let measured = |label: &str, r: Result<topo::BooleanResult<f64>, BooleanError>| {
        let r = r.unwrap_or_else(|e| panic!("{label}: {e:?}"));
        volume(&r.body().expect("a body").body)
    };
    let less = measured("A ∖ B", less);
    let lens = measured("A ∩ B", topo::intersect(&cone, &ball, tol));
    assert!(lens > 1e-4, "the ball cuts the cone: {lens}");
    close(less + lens, whole, "the cone in its two parts");
}
