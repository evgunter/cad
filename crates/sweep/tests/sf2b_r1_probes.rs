//! R1 review probes for VERBS-SHELLFIX PR-2b (#1180) — probe branch
//! only.
//!
//! Attacks, per the claims-to-falsify:
//! - the axis gate on a curved body that is not a body of revolution
//!   (a bulged box: one cylinder, side planes parallel to its axis and
//!   beside it, end planes normal to it) — axial in the gate's sense,
//!   and it hollows to its closed form;
//! - the thin partial-revolve wedge whose inward offset has NO cavity
//!   (the two moved meridian planes cross outside the shrunk wall):
//!   every corner solves locally, so the question is what global net
//!   catches the crossed cross-section;
//! - the cone mint's MIRROR-NAPPE consumer obligation, reproduced at
//!   the mint itself (the `ConeOffset` contract), against the door's
//!   corrected sign.
//!
//! `r1p5_the_axis_gates_third_outcome_is_unreachable_from_the_sweeps`
//! was added at the FIX PASS, on this file's own subject: R2-MIN-3's
//! planted red, which measures that the gate's escalation is not
//! reachable from any operand this crate builds and pins the two
//! definite verdicts instead.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use crate::common::charts::{charts, moves_by};
use crate::common::oracles::{bulge_loop_area, eroded_bulge_loop};
use geom_core::{Band, Point2, Tol, Vec2};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::test_support::finished;
use sweep::{Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::Body;

const T: f64 = 1.0 / 128.0;

/// The bulged box's profile: a box with ONE bulged side, CCW, each
/// vertex carrying the bulge of the edge leaving it.
const BULGED: [(f64, f64, f64); 4] = [
    (0.0, 0.0, 0.0),
    // The bulge on the (w,0)->(w,d) edge: sweep < pi, transversal at
    // both junctions.
    (0.05, 0.0, 0.5),
    (0.05, 0.04, 0.0),
    (0.0, 0.04, 0.0),
];
const DEPTH: f64 = 0.06;

/// A box with ONE bulged side: an extruded profile whose arc mints a
/// cylinder, while the straight sides mint planes parallel to that
/// cylinder's axis and its ends planes normal to it — every chart
/// expressible in the cylinder's axial frame.
fn bulged_box() -> Body<f64> {
    let lp = bulge_loop(
        BULGED
            .iter()
            .map(|&(x, y, b)| (Point2::new(x, y), b))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("the bulged profile validates");
    extrude(
        &profile,
        Extrusion::Distance {
            depth: DEPTH,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    )
    .expect("the bulged box extrudes")
    .body
    .into_body()
}

/// A partial revolve of `angle` radians: the drum meridian, wedge cut.
fn wedge_of(angle: f64, r: f64, h: f64) -> Body<f64> {
    let profile = Profile::new(
        SketchPlane::xy(),
        vec![bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r, 0.0), 0.0),
            (Point2::new(r, h), 0.0),
            (Point2::new(0.0, h), 0.0),
        ])],
    )
    .validate(Tol::witness())
    .expect("the meridian validates");
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Partial(angle),
        Tol::witness(),
    )
    .expect("the wedge revolves")
    .body
    .into_body()
}

/// **P1 — the axis gate on a curved body that is not a body of
/// revolution but IS axial.** The bulged box's cylinder fixes an axis,
/// and its side planes are parallel to it (beside it, not through it)
/// and its ends normal to it, so the gate admits it: every corner is a
/// cylinder line, an end's station and a side's azimuth. The hollow is
/// the prism less its eroded profile's prism, in closed form
/// ([`eroded_bulge_loop`]), through `shell` and through the door
/// called directly alike.
#[test]
fn r1p1_a_bulged_box_is_axial_and_hollows_to_its_closed_form() {
    let tol = Tol::witness();
    let body = topo::test_support::finished("body", bulged_box(), tol);
    assert!(
        topo::is_axial(&body, band()).expect("the axis gate decides"),
        "planes parallel and normal to the cylinder's axis are axial"
    );
    let outer = bulge_loop_area(&BULGED);
    let inner = bulge_loop_area(&eroded_bulge_loop(&BULGED, T));
    let operand = topo::test_support::pinned_volume("the operand's props", &body, tol).volume;
    assert!(
        (operand - outer * DEPTH).abs() <= 1e-15,
        "the oracle's own profile area: {operand} against {}",
        outer * DEPTH
    );
    let want = outer * DEPTH - inner * (DEPTH - 2.0 * T);
    let hollow = topo::shell(
        &finished("the operand", topo::Body::clone(&body.clone()), tol),
        T,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .unwrap_or_else(|e| panic!("the bulged box hollows: {e:?}"))
    .body;
    assert_eq!(topo::validate_geometric(&hollow, tol), Ok(()), "tier 3");
    let got = topo::test_support::pinned_volume(
        "props",
        &topo::test_support::finished("the measured body", topo::Body::clone(&hollow), tol),
        tol,
    )
    .volume;
    println!("[r1p1] bulged box hollow: {got}, closed form {want}");
    assert!((got - want).abs() <= 1e-15, "hollow {got}, want {want}");

    // The door called directly: the cavity's charts, every one moved.
    let moves = moves_by(charts(&body), -T);
    let mut work = topo::Body::clone(&body);
    topo::offset_charts_together(&mut work, &moves, band(), tol)
        .unwrap_or_else(|e| panic!("the axial door takes the bulged box: {e:?}"));
    assert_eq!(
        topo::test_support::validate_completed(&work, tol),
        Ok(()),
        "the door's tier 3"
    );
    let cavity = topo::test_support::pinned_volume(
        "props",
        &topo::test_support::finished("the measured body", topo::Body::clone(&work), tol),
        tol,
    )
    .volume;
    let shrunk = inner * (DEPTH - 2.0 * T);
    assert!(
        (cavity - shrunk).abs() <= 1e-15,
        "the moved charts bound the eroded prism: {cavity} against {shrunk}"
    );
}

/// **P2 — the wedge at an angle whose inward offset has NO cavity.**
/// At `angle = 0.3`, `t = 1/128`, the two moved meridian planes cross
/// at `t / sin(angle/2) ≈ 0.052` from the axis — OUTSIDE the shrunk
/// wall radius `r − t ≈ 0.031` — so the offset cross-section is empty
/// and there is no cavity to build. Every rim corner still solves
/// locally (each meets only ONE meridian plane), so this is the global
/// shape the local meters cannot see. A typed refusal is the only
/// right answer; a returned body here is a validated wrong body.
#[test]
fn r1p2_a_sliver_wedge_with_no_cavity_must_refuse() {
    let tol = Tol::witness();
    let (r, h) = (3.0 / 64.0, 8.0 / 64.0);
    for angle in [0.3, 0.45, core::f64::consts::FRAC_PI_2] {
        let body = topo::test_support::finished("body", wedge_of(angle, r, h), tol);
        let cross = T / (angle / 2.0).sin();
        println!(
            "[r1p2] angle {angle}: moved meridians cross at rho {cross:.6}, wall at {:.6}",
            r - T
        );
        match topo::shell(
            &finished("the operand", topo::Body::clone(&body.clone()), tol),
            T,
            tol,
            geom_core::WorkAllowance::ONE,
        ) {
            Ok(topo::Shelled { body: hollow, .. }) => {
                let props = topo::mass_properties(
                    &topo::test_support::finished(
                        "the measured body",
                        topo::Body::clone(&hollow),
                        tol,
                    ),
                    tol,
                    topo::test_support::pinned_resolution(tol),
                )
                .expect("props");
                let outer = topo::test_support::pinned_volume("props", &body, tol).volume;
                println!(
                    "[r1p2] angle {angle}: HOLLOWS, wall volume {} of outer {outer}",
                    props.enclosure.volume
                );
                assert!(
                    cross < r - T,
                    "angle {angle}: the cavity's cross-section is EMPTY (meridians cross at \
                     {cross} > wall {}), yet a body shipped with wall volume {}",
                    r - T,
                    props.enclosure.volume
                );
                assert_eq!(
                    topo::validate_geometric(&hollow, tol),
                    Ok(()),
                    "angle {angle}: tier 3"
                );
            }
            Err(e) => {
                println!("[r1p2] angle {angle}: refuses: {e:?}");
                assert!(
                    cross >= r - T,
                    "angle {angle}: a real cavity exists and must hollow, got {e:?}"
                );
            }
        }
    }
}

/// **P3 — the cone mint's nappe contract, reproduced at the mint.**
/// `offset_surface(cone, d)` slides the apex by `−axis·(d/sin α)`,
/// which moves the `v < 0` nappe's material `−d` along its own chart
/// normal — the ConeOffset home documents exactly this. The frustum's
/// wall is below its apex, so an inward `−t` request GROWS it at the
/// mint: the mint is nappe-blind by contract.
///
/// The correction is `topo::Nappe`'s turn, applied by every consumer
/// from the one answer `topo::face_nappe` decides for the face
/// (`shell6_nappe_home` pins that both doors take it). This row spells
/// the turn itself, so the contract and its discharge stay pinned
/// against each other at the mint, off any door.
#[test]
fn r1p3_the_cone_mint_is_nappe_blind_and_the_door_corrects_it() {
    use geom::Surface;
    let band = band();
    // The sf2b frustum's own cone: r0 = 4/64 at y = 0, r1 = 2/64 at
    // y = h — apex ABOVE the body, wall on the negative nappe.
    let (r0, r1, h): (f64, f64, f64) = (4.0 / 64.0, 2.0 / 64.0, 8.0 / 64.0);
    let tan_a = (r0 - r1) / h;
    let alpha = tan_a.atan();
    let apex_y = r0 / tan_a;
    let cone: Surface<f64> = Surface::Cone {
        frame: geom::Frame::new(
            geom_core::Point3::new(0.0, apex_y, 0.0),
            geom_core::Vec3::new(0.0, 1.0, 0.0),
            geom_core::Vec3::new(1.0, 0.0, 0.0),
        ),
        half_angle: geom::HalfAngle::fixture(alpha),
    };
    let moved = geom_brep::offset_surface(&cone, -T, band).expect("the cone offsets");
    let Surface::Cone {
        frame: carrier_frame,
        ..
    } = moved
    else {
        panic!("a cone's offset is a cone");
    };
    let apex = carrier_frame.origin();
    // The raw mint slides the apex UP for d = −t, so the radius at any
    // station below it GROWS: the mint answered the OPPOSITE nappe.
    let grown = (apex.y - 0.0) * tan_a;
    println!(
        "[r1p3] raw mint at d = -t: base radius {r0} -> {grown} (apex {apex_y} -> {})",
        apex.y
    );
    assert!(
        grown > r0,
        "the raw mint must grow the below-apex wall on an inward request: {grown} vs {r0}"
    );
    // And the turned sign shrinks it by exactly t/cos α at the base
    // station — which is the offset frustum the closed-form row pins.
    // The wall is on the mirror nappe, so the turn is a negation.
    let turned = geom_brep::Nappe::Mirror.turn(-T);
    assert_eq!(
        turned.to_bits(),
        T.to_bits(),
        "the mirror nappe's turn is a negation"
    );
    let corrected = geom_brep::offset_surface(&cone, turned, band).expect("the cone offsets");
    let Surface::Cone {
        frame: carrier_frame,
        ..
    } = corrected
    else {
        panic!("a cone's offset is a cone");
    };
    let apex_c = carrier_frame.origin();
    let shrunk = apex_c.y * tan_a;
    println!("[r1p3] corrected sign: base radius {r0} -> {shrunk}");
    assert!(
        (r0 - shrunk - T / alpha.cos()).abs() < 1e-15,
        "the corrected offset shrinks the base radius by t/cos α"
    );
}

/// **P5 (added at the fix pass, for R2-MIN-3): the axis gate's third
/// outcome, and the measurement that it is not reachable from here.**
///
/// `is_axial` returns `Result<bool, _>` now: an ambiguity-band margin
/// escalates instead of folding into `false`, because folding it would
/// turn "I cannot tell" into a silent branch choice. This row is the
/// planted red for that — and it reports, rather than asserts, the
/// escalation, because the escalation cannot be reached on any operand
/// this crate's own sweeps will build:
///
/// - every margin the gate takes is EXACTLY zero on a revolve. The
///   caps' normals, the wall's axis and the frame's direction are all
///   minted from ONE `AxisFrame`, so `n̂ × â` and `m̂ · â` are exact
///   zeros rather than small numbers — the sweep below reads `Ok(true)`
///   from `1e-30` to `1e-12`, eighteen decades, with no band anywhere;
/// - and the obvious way to perturb one — revolving about a 2-D axis
///   that is not `±x`/`±y` — does not get past `revolve` at all, which
///   this row also records rather than assumes.
///
/// So the definite verdicts are what is pinned (`Ok(true)` here,
/// `Ok(false)` on P1's non-axial body), and the day a door mints an
/// axial body from more than one frame this row is where the third
/// outcome shows up.
#[test]
fn r1p5_the_axis_gates_third_outcome_is_unreachable_from_the_sweeps() {
    let tol = Tol::witness();
    let (r, h) = (3.0 / 64.0, 8.0 / 64.0);
    let meridian = || {
        Profile::new(
            SketchPlane::xy(),
            vec![bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(r, 0.0), 0.0),
                (Point2::new(r, h), 0.0),
                (Point2::new(0.0, h), 0.0),
            ])],
        )
        .validate(tol)
        .expect("meridian")
    };
    let wedge = revolve(
        &meridian(),
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Partial(core::f64::consts::FRAC_PI_2),
        tol,
    )
    .expect("a quarter revolve")
    .body;

    // ε is the ladder's, K is the run's — `Band::linear_at`: the gate's
    // verdicts are what this row pins, and a verdict is `Err` exactly
    // when a margin lands in (ε, K·ε), so the escalate edge is the
    // assertion's other half and has to be the K the run is configured
    // at, not the default.
    let mut escalations = 0;
    for e in [1e-30, 1e-24, 1e-20, 1e-18, 1e-17, 1e-16, 1e-14, 1e-12] {
        let verdict = topo::is_axial(&wedge, Band::linear_at(tol, e).expect("band"));
        println!("[r1p5] wedge at eps={e:e}: {verdict:?}");
        match verdict {
            Ok(true) => {}
            Ok(false) => panic!("this wedge IS axial at every scale; got false at {e:e}"),
            Err(_) => escalations += 1,
        }
    }
    assert_eq!(
        escalations, 0,
        "if this ever fires, the third outcome became reachable and the row's own prose \
         is what needs re-deriving — not the assertion"
    );

    // And the obvious perturbation is refused by the SWEEP, not by the
    // gate: there is no constructible tilted-axis revolve to feed it.
    for ax in [Vec2::new(3.0, 4.0), Vec2::new(1.0, 3.0)] {
        assert!(
            revolve(
                &meridian(),
                RevolveAxis {
                    origin: Point2::new(0.0, 0.0),
                    dir: ax,
                },
                Revolution::Partial(core::f64::consts::FRAC_PI_2),
                tol,
            )
            .is_err(),
            "a non-axis-aligned revolve axis is refused upstream of this gate: {ax:?}"
        );
    }
}
