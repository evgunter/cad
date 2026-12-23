//! **OFF-D PR-2 review probes (ordinal 82)** — claims-to-falsify rows
//! for `shell` sealed/opened. Each row carries the claim it attacks.
//!
//! Not part of the PR under review; lives on the probe branch only.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::operands;
use crate::common::shell_operands::{disc_drum, hollow_box, vessel};
use crate::common::torus_walls::klein_elbow;
use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use sweep::test_support::finished;
use sweep::test_support::{block, corners, prism};
use topo::readback::{EulerCounts, euler_counts};
use topo::{Body, FaceKey, ShellError};

fn plane_face_at(body: &Body<f64>, z: f64) -> FaceKey {
    body.faces()
        .find(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if (frame.origin().z - z).abs() < 1e-9 && frame.axis().x.abs() < 1e-9 && frame.axis().y.abs() < 1e-9
            )
        })
        .map(|(k, _)| k)
        .unwrap_or_else(|| panic!("no z = {z} cap"))
}

/// A face whose plane has the given outward axis-aligned normal
/// component dominant and origin coordinate near `c`.
fn plane_face_x(body: &Body<f64>, x: f64) -> FaceKey {
    body.faces()
        .find(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if (frame.origin().x - x).abs() < 1e-9 && frame.axis().y.abs() < 1e-9 && frame.axis().z.abs() < 1e-9
            )
        })
        .map(|(k, _)| k)
        .unwrap_or_else(|| panic!("no x = {x} wall"))
}

// ---------------------------------------------------------------------
// Claim 1 — the evidence discipline: every-margin-positive-but-no-room
// bodies must fail LOUD, never return a silently self-intersecting
// "valid" body. Planes have NO margin at all, so plane-walled fixtures
// are the pure form of the honesty gap the PR names.
// ---------------------------------------------------------------------

/// A box shelled far past half its smallest dimension: every plane
/// face offsets (no margin exists), the cavity is inside-out.
#[test]
fn probe_overthick_box_fails_loud() {
    let r = topo::shell(
        &finished(
            "the operand",
            block::<f64>(2.0, 3.0, 4.0, Tol::witness()),
            Tol::witness(),
        ),
        1.9,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    );
    match r {
        Err(e) => println!(
            "[probe] overthick box: LOUD: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
        Ok(topo::Shelled { body, .. }) => panic!(
            "overthick box returned Ok — silent wrong answer; shells = {}, volume = {:?}",
            body.shells().count(),
            // Raw door: a failure message, reading the body the shell should have refused whatever tier 3 says of it.
            topo::test_support::measure_unvalidated(
                &body,
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness())
            )
            .map(|p| p.enclosure.volume)
        ),
    }
}

/// A slab shelled past half its thickness (t = 0.6 > h/2 = 0.5): the
/// PR's own named gap fixture. Every per-face margin is positive.
#[test]
fn probe_overhalf_slab_fails_loud() {
    let r = topo::shell(
        &finished("the operand", operands::slab::<f64>(), Tol::witness()),
        0.6,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    );
    match r {
        Err(e) => println!(
            "[probe] over-half slab: LOUD: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
        Ok(topo::Shelled { body, .. }) => panic!(
            "over-half slab returned Ok — silent wrong answer; shells = {}, volume = {:?}",
            body.shells().count(),
            // Raw door: a failure message, reading the body the shell should have refused whatever tier 3 says of it.
            topo::test_support::measure_unvalidated(
                &body,
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness())
            )
            .map(|p| p.enclosure.volume)
        ),
    }
}

/// Exactly half the thickness: the cavity's top and bottom coincide.
#[test]
fn probe_exact_half_slab_fails_loud() {
    let r = topo::shell(
        &finished("the operand", operands::slab::<f64>(), Tol::witness()),
        0.5,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    );
    match r {
        Err(e) => println!(
            "[probe] exact-half slab: LOUD: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
        Ok(topo::Shelled { body, .. }) => panic!(
            "exact-half slab returned Ok — degenerate cavity; shells = {}, volume = {:?}",
            body.shells().count(),
            // Raw door: a failure message, reading the body the shell should have refused whatever tier 3 says of it.
            topo::test_support::measure_unvalidated(
                &body,
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness())
            )
            .map(|p| p.enclosure.volume)
        ),
    }
}

/// An L-prism whose legs are 1.0 wide, shelled at t = 0.6: the inward
/// offset of the L self-intersects at the reflex corner. Every single
/// face's margin is positive (planes have none).
#[test]
fn probe_lshape_colliding_cavity_fails_loud() {
    let l = prism(
        corners(&[
            (0.0, 0.0),
            (3.0, 0.0),
            (3.0, 1.0),
            (1.0, 1.0),
            (1.0, 3.0),
            (0.0, 3.0),
        ]),
        2.0,
        Tol::witness(),
    );
    let r = topo::shell(
        &finished("the operand", l.clone(), Tol::witness()),
        0.6,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    );
    match r {
        Err(e) => println!(
            "[probe] L-shape: LOUD: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
        Ok(topo::Shelled { body, .. }) => panic!(
            "L-shape returned Ok — colliding cavity; shells = {}, volume = {:?}",
            body.shells().count(),
            // Raw door: a failure message, reading the body the shell should have refused whatever tier 3 says of it.
            topo::test_support::measure_unvalidated(
                &body,
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness())
            )
            .map(|p| p.enclosure.volume)
        ),
    }
}

/// The dumbbell: two 2x2 blobs joined by a 0.4-wide neck, shelled at
/// t = 0.3. The neck's two cavity walls CROSS while every face's own
/// loop stays simple and consistently wound — the hardest instance of
/// the class: no per-face margin fails, no per-face winding inverts.
#[test]
fn probe_dumbbell_neck_collision_fails_loud() {
    let db = prism(
        corners(&[
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 0.8),
            (3.0, 0.8),
            (3.0, 0.0),
            (5.0, 0.0),
            (5.0, 2.0),
            (3.0, 2.0),
            (3.0, 1.2),
            (2.0, 1.2),
            (2.0, 2.0),
            (0.0, 2.0),
        ]),
        2.0,
        Tol::witness(),
    );
    let r = topo::shell(
        &finished("the operand", db.clone(), Tol::witness()),
        0.3,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    );
    // **MAJ-1, closed (ordinal 82 -> fix pass).** At `259fde04` this
    // returned Ok, tier-3 VALIDATED, and reported volume 11.76 against
    // a true erosion volume of 11.312: the cavity's neck walls
    // (y = 0.8 + 0.3 = 1.1 and y = 1.2 - 0.3 = 0.9) had CROSSED. No
    // per-face margin could see it — a plane's reach is unbounded — and
    // tier 3 could not either, because every per-face loop stays simple
    // and consistently wound while the walls march through each other.
    //
    // The closed-form planar clearance gate is what sees it now: the
    // neck's two facing walls are 0.4 apart and two 0.3 walls need 0.6.
    let e = r.expect_err("the neck is thinner than two walls");
    assert!(
        matches!(e, ShellError::WallClearance { .. }),
        "expected the wall-clearance gate, got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
    println!(
        "[probe] MAJ-1: dumbbell refuses LOUD: {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
}

/// Shelling an ALREADY-HOLLOW body: the operand has two shells, the
/// verb's cavity clone offsets both — the outer inward, the void
/// OUTWARD — and the two clone shells land in the operand's solid
/// beside the operand's own two. The ruled semantics is "thicken EVERY
/// boundary" (issue #1056), never "offset the outer shell only".
///
/// The wrong shape this row pins against is four shells under ONE
/// solid — the void's dilated twin inserted as a cavity of the outer
/// wall, overlapping the void it was offset from, with strict-inside
/// evidence asserted for a shell that was never in material (volume
/// 4.362, tier-3 valid). The right shape is two solids: the outer
/// wall with its eroded twin as a cavity, and the wall around the
/// void with the dilated twin as its OUTER shell.
#[test]
fn probe_shell_of_a_hollow_thickens_every_boundary() {
    let hollow = hollow_box();
    let shelled = topo::shell(
        &finished("the operand", hollow.clone(), Tol::witness()),
        0.05,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("a hollow operand thickens every boundary")
    .body;
    assert_eq!(
        topo::validate_geometric(&shelled, Tol::witness()),
        Ok(()),
        "tier 3"
    );
    assert_eq!(
        shelled.solids().count(),
        2,
        "one thin solid per operand shell"
    );
    assert_eq!(shelled.shells().count(), 4, "two shells per thin solid");
    let shelled_at_rest = topo::test_support::finished(
        "the measured body",
        topo::Body::clone(&shelled),
        Tol::witness(),
    );
    let roles = topo::classify_shells(&shelled_at_rest, Tol::witness()).expect("classifies");
    for (solid, _) in shelled.solids() {
        let mut kinds: Vec<topo::ShellRole> = roles
            .iter()
            .filter(|c| c.solid == solid)
            .map(|c| c.role)
            .collect();
        kinds.sort_by_key(|r| format!("{r:?}"));
        assert_eq!(
            kinds,
            vec![topo::ShellRole::Outer, topo::ShellRole::Void],
            "{solid:?}: one outer boundary and one cavity"
        );
    }
    let props = topo::mass_properties(
        &shelled_at_rest,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect("props");
    let v = |w: f64, d: f64, h: f64| w * d * h;
    let want = (v(2.0, 3.0, 4.0) - v(1.9, 2.9, 3.9)) + (v(1.6, 2.6, 3.6) - v(1.5, 2.5, 3.5));
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-12,
        "two walls: got {}, want {want}",
        props.enclosure.volume
    );
    println!(
        "[probe] MAJ-2: shell-of-hollow thickens every boundary: volume {}",
        props.enclosure.volume
    );
}

// ---------------------------------------------------------------------
// Claim 2 — the opened arm: census accounting, and designations the
// acceptance lacks (adjacent pair; a revolved body's cap).
// ---------------------------------------------------------------------

/// Census on the opened box: V − E + F − R = 2(S − G) must hold with
/// the numbers the rim surgery predicts (16, 24, 11, 1, 1; genus 0).
#[test]
fn probe_opened_box_census() {
    let (w, d, h, t) = (2.0, 3.0, 4.0, 0.25);
    let body = block(w, d, h, Tol::witness());
    let top = plane_face_at(&body, h);
    let cup = topo::shell_open(
        &finished("the operand", body.clone(), Tol::witness()),
        t,
        &[top],
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the PR's own green fixture")
    .body;
    let counts = euler_counts(&cup);
    let EulerCounts { v, e, f, r, s } = counts;
    println!("[probe] cup census: V={v} E={e} F={f} R={r} S={s}");
    assert_eq!(
        (v, e, f, r, s),
        (16, 24, 11, 1, 1),
        "the rim surgery's census"
    );
    assert_eq!(counts.h(), Ok(0), "Euler–Poincaré at genus 0");

    // And the tube (two opposite rims): genus 1.
    let bottom = plane_face_at(&body, 0.0);
    let tube = topo::shell_open(
        &finished("the operand", body.clone(), Tol::witness()),
        t,
        &[top, bottom],
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the PR's own green fixture")
    .body;
    let counts = euler_counts(&tube);
    let EulerCounts { v, e, f, r, s } = counts;
    println!("[probe] tube census: V={v} E={e} F={f} R={r} S={s}");
    assert_eq!(counts.h(), Ok(1), "Euler–Poincaré at genus 1");
}

/// TWO ADJACENT faces designated open — the designation the acceptance
/// lacks. Every gate passes (both resolve, distinct, remainder is 4
/// connected faces). Either the rim surgery handles the shared edge or
/// it must refuse TYPED — an invalid or wrong-volume Ok is the miss.
#[test]
fn probe_adjacent_two_face_opening() {
    let (w, d, h, t) = (2.0, 3.0, 4.0, 0.25);
    let body = block(w, d, h, Tol::witness());
    let top = plane_face_at(&body, h);
    let side = plane_face_x(&body, w);
    match topo::shell_open(
        &finished("the operand", body.clone(), Tol::witness()),
        t,
        &[top, side],
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    ) {
        Err(e) => println!(
            "[probe] adjacent pair: typed refusal: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
        Ok(topo::Shelled { body: open, .. }) => {
            assert_eq!(
                topo::validate_geometric(&open, Tol::witness()),
                Ok(()),
                "adjacent-pair opening returned an INVALID body"
            );
            let props = topo::mass_properties(
                &topo::test_support::finished(
                    "the measured body",
                    topo::Body::clone(&open),
                    Tol::witness(),
                ),
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness()),
            )
            .expect("props");
            // Cavity runs to the top AND to the x = w side.
            let want = w * d * h - (w - t) * (d - 2.0 * t) * (h - t);
            assert!(
                (props.enclosure.volume - want).abs() <= 1e-12,
                "adjacent-pair volume: got {}, want {want}",
                props.enclosure.volume
            );
            println!(
                "[probe] adjacent pair: Ok and coherent (volume {})",
                props.enclosure.volume
            );
        }
    }
}

/// The opened arm on a REVOLVED body: the vessel's planar cap over
/// cylinder walls (plane x cylinder IS routable). The acceptance only
/// ever opens boxes; this is the first curved-walled cup.
///
/// **Extended after #1082**, whose transferable lesson this row IS: as
/// first written it checked tier 3, the shell count and the volume —
/// every one of which the wrong body satisfied — and never the rings,
/// the genus or the mesh, so it blessed a rim carrying its own cavity
/// counterpart's boundary as a ring for a whole milestone. A probe
/// that checks only the quantities that are right is not evidence
/// about the quantities that are wrong. All three are now here.
#[test]
fn probe_opened_vessel_cup() {
    let (r, h, t) = (1.0, 2.0, 0.2);
    let v = vessel(r, h);
    // A full revolve splits each planar cap into TWO faces on one
    // plane chart (4 planar faces total). Designate the whole top cap:
    // both of its faces.
    // **The cap coordinate is `y`, not `z`.** This fixture revolves an
    // xy-sketch meridian about `dir = (0, 1)`, so the body's axis is
    // `y` and BOTH cap planes sit at `origin.z == 0`. Keying the
    // selection on `z` (as this row first did) selects all four planar
    // faces, designates both caps, and builds a two-ended TUBE — whose
    // volume is `pi*(r^2*h - (r-t)^2*h)`, not the cup's. The verb was
    // right and the selector was wrong; corrected here rather than
    // loosening the volume the row checks.
    let mut caps: Vec<(FaceKey, f64)> = v
        .faces()
        .filter_map(|(k, _)| match v.face_surface(k) {
            Ok(geom::Surface::Plane { frame, .. }) => {
                let origin = frame.origin();
                Some((k, origin.y))
            }
            _ => None,
        })
        .collect();
    println!("[probe] vessel planar faces: {}", caps.len());
    caps.sort_by(|a, b| b.1.total_cmp(&a.1));
    let ymax = caps[0].1;
    let top: Vec<FaceKey> = caps
        .iter()
        .filter(|(_, y)| (*y - ymax).abs() < 1e-9)
        .map(|(k, _)| *k)
        .collect();
    // The refusal arm is an ASSERT, not a print. As a print it made
    // this row unfalsifiable in the one direction that matters: a
    // regression that turned the revolved cup into a typed refusal
    // would have read as a green probe. The verb builds this rim, so
    // anything else reds here.
    match topo::shell_open(
        &finished("the operand", v.clone(), Tol::witness()),
        t,
        &top,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    ) {
        Err(e) => panic!(
            "the revolved vessel cup must BUILD ({} top faces designated); the verb \
             refused with {e_at}",
            top.len(),
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
        Ok(topo::Shelled { body: cup, .. }) => {
            assert_eq!(
                topo::validate_geometric(&cup, Tol::witness()),
                Ok(()),
                "the vessel cup must validate"
            );
            assert_eq!(cup.shells().count(), 1, "one shell after the rim fuses");
            // THE RINGS: one, and on the mouth plane — the rim is the
            // annulus between the wall's two radii, not a copy of the
            // cavity cap's own boundary laid over the designated face.
            let counts = euler_counts(&cup);
            let mouth: Vec<FaceKey> = cup
                .faces()
                .filter(|(fk, _)| {
                    matches!(cup.face_surface(*fk),
                        Ok(geom::Surface::Plane { frame, .. }) if (frame.origin().y - h).abs() < 1e-12)
                })
                .map(|(k, _)| k)
                .collect();
            assert_eq!(mouth.len(), 1, "the mouth chart is ONE rim face");
            assert_eq!(
                cup.get_face(mouth[0]).expect("the rim").rings.len(),
                1,
                "the rim carries exactly one ring"
            );
            assert_eq!(counts.r, 1, "and that is the body's only ring");
            // THE GENUS: `topo::shell`'s own docs say a cup is 0.
            assert_eq!(
                counts.h(),
                Ok(0),
                "one opening gives a cup, which is genus 0"
            );
            // THE MESH: the consumer that discovered #1082, run here.
            for delta in [1e-2, 1e-3] {
                mesh::tessellate(&cup, delta, Tol::witness()).unwrap_or_else(|err| {
                    panic!("the vessel cup must triangulate at delta = {delta}, got {err:?}")
                });
            }
            let props = topo::mass_properties(
                &topo::test_support::finished(
                    "the measured body",
                    topo::Body::clone(&cup),
                    Tol::witness(),
                ),
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness()),
            )
            .expect("props");
            let want = core::f64::consts::PI * (r * r * h - (r - t) * (r - t) * (h - t));
            assert!(
                (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
                "vessel cup volume: got {} (pad {}), want {want}",
                props.enclosure.volume,
                props.enclosure.volume_pad
            );
            println!(
                "[probe] vessel cup: Ok and coherent (volume {}, rings {})",
                props.enclosure.volume, counts.r
            );
        }
    }
}

/// `OpenFaceStale` — the one designation gate the acceptance never
/// fires. A key minted past the operand's face count cannot resolve.
#[test]
fn probe_stale_designation_refuses_typed() {
    let body = block::<f64>(2.0, 3.0, 4.0, Tol::witness());
    let big = prism(
        corners(&[
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 0.8),
            (3.0, 0.8),
            (3.0, 0.0),
            (5.0, 0.0),
            (5.0, 2.0),
            (3.0, 2.0),
            (3.0, 1.2),
            (2.0, 1.2),
            (2.0, 2.0),
            (0.0, 2.0),
        ]),
        2.0,
        Tol::witness(),
    );
    let foreign = big
        .faces()
        .map(|(k, _)| k)
        .last()
        .expect("the prism has more faces than the box");
    assert!(body.get_face(foreign).is_none(), "the key must not resolve");
    let e = topo::shell_open(
        &finished("the operand", body.clone(), Tol::witness()),
        0.25,
        &[foreign],
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("a stale designation must refuse");
    assert!(
        matches!(e, topo::ShellError::OpenFaceStale { .. }),
        "expected OpenFaceStale, got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
}

// ---------------------------------------------------------------------
// Claim 3 — the chart-group door: partial-group refusal and the
// bit-untouched-on-Err contract, checked on whole-body Debug.
// ---------------------------------------------------------------------

/// Replacing only ONE of the two faces wearing the disc drum's cylinder
/// chart must still refuse `SharedSurfaceKey`, and the body must be
/// bit-untouched across the Err. (A full revolve's wall is one face, so
/// the drum, extruded from two half arcs, is the body whose curved
/// chart two faces wear.)
#[test]
fn probe_partial_group_refuses_and_leaves_body_untouched() {
    let v = disc_drum(1.0, 2.0);
    let cyl: Vec<FaceKey> = v
        .faces()
        .filter(|(fk, _)| matches!(v.face_surface(*fk), Ok(geom::Surface::Cylinder { .. })))
        .map(|(k, _)| k)
        .collect();
    assert_eq!(cyl.len(), 2, "the drum wears one cylinder on two faces");

    let mut work = v.clone();
    let before = format!("{work:?}");
    let e = topo::replace_faces_offset(
        &mut work,
        &cyl[..1],
        -0.2,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("a partial group must refuse");
    assert!(
        matches!(e, topo::ReplaceFaceError::SharedSurfaceKey { .. }),
        "expected SharedSurfaceKey for the partial group, got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
    assert_eq!(
        before,
        format!("{work:?}"),
        "body moved across a partial-group Err"
    );

    // A mixed group refuses too, untouched.
    let cap = v
        .faces()
        .find(|(fk, _)| matches!(v.face_surface(*fk), Ok(geom::Surface::Plane { .. })))
        .map(|(k, _)| k)
        .unwrap();
    let mixed = vec![cyl[0], cap];
    let e = topo::replace_faces_offset(
        &mut work,
        &mixed,
        -0.2,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("a mixed group must refuse");
    assert!(
        matches!(e, topo::ReplaceFaceError::GroupChartsDiffer { .. }),
        "expected GroupChartsDiffer, got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
    assert_eq!(
        before,
        format!("{work:?}"),
        "body moved across a mixed-group Err"
    );

    // The empty group.
    let e = topo::replace_faces_offset(
        &mut work,
        &[],
        -0.2,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("an empty group must refuse");
    assert!(
        matches!(e, topo::ReplaceFaceError::EmptyGroup),
        "got {e_at}",
        e_at = e.render(geom_brep::recourse::Reading::Build)
    );
    assert_eq!(
        before,
        format!("{work:?}"),
        "body moved across an empty-group Err"
    );
}

/// A LATE Err path through the group door (a refusal decided after the
/// mint, inside the boundary plan): whole-body Debug still untouched —
/// the decided-then-mutated clone discipline.
///
/// **The elbow's cap: a refusal the per-chart door decides late.** A
/// partial revolve's torus wall: its planar caps contain the torus
/// axis. Offset, a cap is parallel to the axis and OFF it, and cuts a
/// spiric — a pose the plane×torus arm serves (its two ovals), and the
/// per-chart door derives the rim as that section and its corners as
/// roots. What stops it is later still: a wall seam's declared sketch
/// record is an arc, which the re-anchor cannot redraw to the moved
/// corner. The C5 table's own `plane × torus` note is held row by row
/// in `intersect_table::route_inventory`.
#[test]
fn probe_late_err_leaves_body_untouched() {
    let elbow = klein_elbow(vec![bulge_loop(vec![
        (Point2::new(-0.3, 0.0), 1.0),
        (Point2::new(0.3, 0.0), 1.0),
    ])]);
    let cap = elbow
        .faces()
        .find(|(fk, _)| matches!(elbow.face_surface(*fk), Ok(geom::Surface::Plane { .. })))
        .map(|(k, _)| k)
        .unwrap();
    let mut work = elbow.clone();
    let before = format!("{work:?}");
    let e = topo::replace_face_offset(
        &mut work,
        cap,
        -0.05,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
    .expect_err("a seam's arc record cannot follow the moved corner");
    let topo::ReplaceFaceError::CarrierLaneUnsupported { what, .. } = e else {
        panic!(
            "expected the arc record's refusal, got {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        );
    };
    assert!(what.contains("sketch arc"), "{what}");
    assert_eq!(
        before,
        format!("{work:?}"),
        "body moved across the gate's Err"
    );
}
