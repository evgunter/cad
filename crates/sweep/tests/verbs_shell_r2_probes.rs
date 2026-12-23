//! **R2 review probes for VERBS-SHELLFIX PR-1 (#1099 / #1082).**
//!
//! Instruments, not acceptance. Each row prints what it measures so a
//! reader can see the shape rather than only a pass/fail bit. Rows that
//! assert do so only where the PR makes a load-bearing claim.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::approx::band;
use crate::common::census::{genus_of, rings_of};
use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::test_support::finished;
use sweep::{Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::{Body, FaceKey, ShellError};

/// Faces whose plane origin sits at height `y` (the revolve fixtures
/// sketch on xy and revolve about +y, so caps are planes at origin.y).
fn plane_chart_at_y(body: &Body<f64>, y: f64) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| {
            matches!(body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. }) if (frame.origin().y - y).abs() < 1e-12)
        })
        .map(|(k, _)| k)
        .collect()
}

/// Faces whose plane origin sits at height `z` (the extrude fixtures).
fn plane_chart_at_z(body: &Body<f64>, z: f64) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| {
            matches!(body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if (frame.origin().z - z).abs() < 1e-12 && frame.axis().x.abs() < 1e-9 && frame.axis().y.abs() < 1e-9)
        })
        .map(|(k, _)| k)
        .collect()
}

fn revolved(loops: Vec<ProfileLoop<f64>>, revolution: Revolution<f64>) -> Body<f64> {
    try_revolved(loops, revolution).expect("the meridian revolves")
}

/// [`revolved`] with the sweep door's own refusal kept.
///
/// The AXIS-TOUCHING fixtures below need this: `revolve`'s axis-contact
/// classification is decided against the RUN's epsilon, and a meridian
/// whose first vertex sits exactly on the axis is refused
/// `NonManifoldAxisContact` at eps = 1e-12 where it builds at the
/// default. That is a fact about the operand door, measured here rather
/// than asserted away — the row prints it and stops, because a fixture
/// the sweep will not build never reaches the verb these rows are
/// about. Moving the vertex off the axis to dodge it would delete the
/// property the row exists to exercise.
fn try_revolved(loops: Vec<ProfileLoop<f64>>, revolution: Revolution<f64>) -> Option<Body<f64>> {
    let profile = Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .expect("a valid meridian");
    match revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        revolution,
        Tol::witness(),
    ) {
        Ok(swept) => Some(swept.body.into_body()),
        Err(e) => {
            println!("[r2] the meridian does NOT revolve at this epsilon: {e:?}");
            None
        }
    }
}

fn poly(pts: &[(f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect())
}

/// A circle as a two-vertex bulge loop, CCW.
fn circle_loop(cx: f64, cy: f64, r: f64) -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(cx - r, cy), 1.0),
        (Point2::new(cx + r, cy), 1.0),
    ])
}

fn extruded(loops: Vec<ProfileLoop<f64>>, h: f64) -> Option<Body<f64>> {
    let profile = Profile::new(SketchPlane::xy(), loops)
        .validate(Tol::witness())
        .ok()?;
    Some(
        extrude(
            &profile,
            Extrusion::Distance {
                depth: h,
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        )
        .ok()?
        .body
        .into_body(),
    )
}

/// Report an opened body's shape, or the typed refusal.
fn report(what: &str, opened: &Result<topo::AtRestBody<f64>, ShellError<f64>>) {
    match opened {
        Ok(cup) => {
            let tier3 = topo::validate_geometric(cup, Tol::witness());
            let mesh_ok: Vec<String> = [1e-2, 1e-3, 2e-4]
                .iter()
                .map(|&d| match mesh::tessellate(cup, d, Tol::witness()) {
                    Ok(_) => format!("{d}:ok"),
                    Err(e) => format!("{d}:REFUSED({e:?})"),
                })
                .collect();
            println!(
                "  [{what}] OPENED shells={} faces={} rings={} genus={} tier3={} mesh=[{}]",
                cup.shells().count(),
                cup.faces().count(),
                rings_of(cup),
                genus_of(cup),
                if tier3.is_ok() {
                    "ok".to_string()
                } else {
                    format!("{tier3:?}")
                },
                mesh_ok.join(" ")
            );
        }
        Err(e) => println!(
            "  [{what}] REFUSED: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
}

// =====================================================================
// Claim 1 — the central inversion: an OPERAND artefact, not a surgery
// limit. Attacked with revolved shapes outside the PR's fixtures.
// =====================================================================

/// **A PARTIAL revolve's cap** — the seam is NOT a full-period slit:
/// the wedge's cap is one face bounded by two radial legs and an arc,
/// with no duplicate edge for `canonicalize_chart` to find. Either it
/// opens correctly or it refuses typed; never a validated wrong body.
#[test]
fn r2_partial_revolve_axis_touching_cap() {
    let tol = Tol::witness();
    let (r, h, t) = (0.5, 0.4, 0.05);
    for theta in [core::f64::consts::FRAC_PI_2, 2.4] {
        let Some(body) = try_revolved(
            vec![poly(&[(0.0, 0.0), (r, 0.0), (r, h), (0.0, h)])],
            Revolution::Partial(theta),
        ) else {
            continue;
        };
        let chart = plane_chart_at_y(&body, h);
        println!("theta={theta}: cap chart has {} face(s)", chart.len());
        let opened = topo::shell_open(
            &finished("the operand", body.clone(), tol),
            t,
            &chart,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .map(|shelled| shelled.body);
        report(&format!("partial axis-touching theta={theta}"), &opened);
        if let Ok(cup) = &opened {
            assert_eq!(
                topo::validate_geometric(cup, tol),
                Ok(()),
                "a partial revolve's cup must be valid or refuse"
            );
            for delta in [1e-2, 1e-3, 2e-4] {
                mesh::tessellate(cup, delta, tol).unwrap_or_else(|e| {
                    panic!("VALIDATED WRONG BODY: valid but no mesh at {delta}: {e:?}")
                });
            }
            let props = topo::mass_properties(
                &topo::test_support::finished("the measured body", topo::Body::clone(cup), tol),
                tol,
                topo::test_support::pinned_resolution(tol),
            )
            .expect("props");
            let want = 0.5 * theta * (r * r * h - (r - t) * (r - t) * (h - t));
            println!(
                "    volume got {} want (naive wedge closed form) {want}",
                props.enclosure.volume
            );
        } else {
            // Any TYPED refusal is the pass here — the row's claim is
            // "never a validated wrong body", not "refuses at one
            // named door". `Face` belongs in the list because a
            // partial revolve's meridian caps are planes CONTAINING
            // the axis, which is #1081's oblique-junction class, and
            // that door is epsilon-shielded: it lets this operand
            // through at the default band and refuses it at 1e-12.
            assert!(
                matches!(
                    opened,
                    Err(ShellError::OpenFaceRimNotExpressible { .. })
                        | Err(ShellError::Rim { .. })
                        | Err(ShellError::Lift { .. })
                        | Err(ShellError::Face { .. })
                        | Err(ShellError::WallClearance { .. })
                ),
                "the refusal must be typed, got {opened:?}"
            );
        }
    }
}

/// **A PARTIAL revolve of an ANNULAR meridian** — one wedge-annulus cap
/// face, no slit, a hole that is not a closed ring.
#[test]
fn r2_partial_revolve_annular_cap() {
    let tol = Tol::witness();
    let (ri, ro, h, t) = (0.30, 0.50, 0.40, 0.05);
    let body = revolved(
        vec![poly(&[(ri, 0.0), (ro, 0.0), (ro, h), (ri, h)])],
        Revolution::Partial(2.0),
    );
    let chart = plane_chart_at_y(&body, h);
    println!("partial annular: cap chart has {} face(s)", chart.len());
    let opened = topo::shell_open(
        &finished("the operand", body.clone(), tol),
        t,
        &chart,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .map(|shelled| shelled.body);
    report("partial annular cap", &opened);
    if let Ok(cup) = &opened {
        assert_eq!(topo::validate_geometric(cup, tol), Ok(()));
        for delta in [1e-2, 1e-3, 2e-4] {
            mesh::tessellate(cup, delta, tol).unwrap_or_else(|e| {
                panic!("VALIDATED WRONG BODY: valid but no mesh at {delta}: {e:?}")
            });
        }
    }
}

/// **A profile touching the axis at ONE end only.** The bottom cap is a
/// disc that owns the axis apex; the top cap is an annulus carrying its
/// bore as a ring. Both
/// designations are probed.
#[test]
fn r2_axis_at_one_end_only() {
    let tol = Tol::witness();
    let (r, a, h, t) = (0.5, 0.2, 0.4, 0.05);
    let Some(body) = try_revolved(
        vec![poly(&[(0.0, 0.0), (r, 0.0), (r, h), (a, h)])],
        Revolution::Full,
    ) else {
        return;
    };
    for (name, y) in [("the annular TOP", h), ("the axis-touching BOTTOM", 0.0)] {
        let chart = plane_chart_at_y(&body, y);
        println!("{name}: chart has {} face(s)", chart.len());
        if chart.is_empty() {
            continue;
        }
        let opened = topo::shell_open(
            &finished("the operand", body.clone(), tol),
            t,
            &chart,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .map(|shelled| shelled.body);
        report(name, &opened);
        if let Ok(cup) = &opened {
            assert_eq!(topo::validate_geometric(cup, tol), Ok(()), "{name}");
            for delta in [1e-2, 1e-3, 2e-4] {
                mesh::tessellate(cup, delta, tol)
                    .unwrap_or_else(|e| panic!("{name}: VALIDATED WRONG BODY at {delta}: {e:?}"));
            }
        }
    }
}

/// **A multi-segment (stepped) meridian's cap** — my own vase, five
/// segments, axis-touching at both ends. Claim 3's MINT on a fixture
/// the PR does not use.
#[test]
fn r2_stepped_meridian_vase_mints_one_annular_rim() {
    let tol = Tol::witness();
    let t = 0.04;
    let h = 0.62;
    let body = revolved(
        vec![poly(&[
            (0.0, 0.0),
            (0.44, 0.0),
            (0.44, 0.18),
            (0.31, 0.35),
            (0.37, h),
            (0.0, h),
        ])],
        Revolution::Full,
    );
    let chart = plane_chart_at_y(&body, h);
    println!("vase: mouth chart has {} face(s)", chart.len());
    let opened = topo::shell_open(
        &finished("the operand", body.clone(), tol),
        t,
        &chart,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .map(|shelled| shelled.body);
    report("stepped vase", &opened);
    // This meridian is OBLIQUE at two of its steps, which revolve into
    // CONES, so the SEALED offset used to meet #1081's re-anchor door
    // and this row recorded that refusal and stopped. **The sealed
    // offset now succeeds** — the axial door solves those corners — and
    // that half is asserted here rather than skipped.
    topo::shell(
        &finished("the operand", body.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the stepped vase's SEALED hollow is inside the axial door");

    // **And the OPENED arm succeeds too**, which this row asserts
    // rather than tolerating. An earlier cut of this change carried an
    // early-return arm for `ShellError::Lift { ReanchorOffCarrier }` —
    // the boundary the sealed fix moved the refusal TO — and then the
    // same PR routed the rim lift through the simultaneous door as
    // well, which retired it. A skipping arm that can no longer fire is
    // worse than none: it would `return` past every assertion below and
    // report green for a body it never looked at.
    let cup = opened.unwrap_or_else(|e| {
        panic!("the vase's stepped meridian must open (claim 3's MINT): {e:?}")
    });
    assert_eq!(topo::validate_geometric(&cup, tol), Ok(()), "tier 3");
    assert_eq!(cup.shells().count(), 1);
    assert_eq!(
        (rings_of(&cup), genus_of(&cup)),
        (1, 0),
        "one annular rim, one ring, genus 0"
    );
    assert_eq!(plane_chart_at_y(&cup, h).len(), 1, "ONE rim face");
    for delta in [1e-2, 1e-3, 2e-4] {
        mesh::tessellate(&cup, delta, tol)
            .unwrap_or_else(|e| panic!("the vase rim must mesh at {delta}: {e:?}"));
    }
}

// =====================================================================
// Claim 2 — the annular SPLIT, on my own radii, volume re-derived.
// =====================================================================

/// My own tube: different radii and thickness from the PR's fixture.
/// Closed form re-derived here rather than copied:
/// V = π[(ro²−ri²)h − ((ro−t)²−(ri+t)²)(h−t)].
#[test]
fn r2_my_own_annulus_splits_into_two_rims() {
    let tol = Tol::witness();
    let (ri, ro, h, t) = (0.12, 0.37, 0.55, 0.031);
    let body = revolved(
        vec![poly(&[(ri, 0.0), (ro, 0.0), (ro, h), (ri, h)])],
        Revolution::Full,
    );
    let chart = plane_chart_at_y(&body, h);
    assert_eq!(
        chart.len(),
        1,
        "a full revolve builds its annular cap whole"
    );
    let cup = topo::shell_open(
        &finished("the operand", body.clone(), tol),
        t,
        &chart,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("my tube opens")
    .body;
    assert_eq!(topo::validate_geometric(&cup, tol), Ok(()), "tier 3");
    assert_eq!(cup.shells().count(), 1);
    assert_eq!(
        (rings_of(&cup), genus_of(&cup)),
        (4, 1),
        "two rim annuli and two floor annuli; the bore keeps genus 1"
    );
    let mouth = plane_chart_at_y(&cup, h);
    assert_eq!(mouth.len(), 2, "two disjoint rim annuli");
    for delta in [1e-2, 1e-3, 2e-4] {
        mesh::tessellate(&cup, delta, tol)
            .unwrap_or_else(|e| panic!("the two rims must mesh at {delta}: {e:?}"));
    }
    let props = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(&cup), tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .expect("props");
    let want = core::f64::consts::PI
        * ((ro * ro - ri * ri) * h - ((ro - t).powi(2) - (ri + t).powi(2)) * (h - t));
    println!(
        "  my tube: V={} pad={} want={want} delta={}",
        props.enclosure.volume,
        props.enclosure.volume_pad,
        (props.enclosure.volume - want).abs()
    );
    assert!(
        (props.enclosure.volume - want).abs() <= 1e-9 + props.enclosure.volume_pad,
        "my tube cup volume: got {} want {want}",
        props.enclosure.volume
    );
}

/// **The deliberate single-hole limitation.** A designated face with
/// TWO holes must refuse typed, not guess.
#[test]
fn r2_two_holed_designation_refuses_typed() {
    let tol = Tol::witness();
    let outer = poly(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)]);
    let body = extruded(
        vec![
            outer,
            circle_loop(0.5, 0.5, 0.18),
            circle_loop(1.5, 0.5, 0.18),
        ],
        0.6,
    )
    .expect("a twice-holed rectangle extrudes");
    let top = plane_chart_at_z(&body, 0.6);
    println!("two-holed: top chart {} face(s)", top.len());
    let opened = topo::shell_open(
        &finished("the operand", body.clone(), tol),
        0.05,
        &top,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .map(|shelled| shelled.body);
    report("two-holed designation", &opened);
    match opened {
        Err(ShellError::OpenFaceRimNotExpressible { what, .. }) => {
            println!("  typed refusal: {what}");
            assert!(
                what.contains("single hole"),
                "the refusal must name the single-hole limitation, got {what}"
            );
        }
        // A door AHEAD of the pairing may take the operand first, and
        // that is a pass for this row too: the claim is "refuses
        // typed, never a wrong body", not "reaches the pairing". The
        // offset door's mapped-description lane is epsilon-shielded —
        // it lets this operand through at the default band and refuses
        // `CarrierLaneUnsupported` at 1e-12 — and that lane is the
        // tangent-adjacent third door the spec puts OUT of PR-1's
        // scope.
        Err(ShellError::Face { error, .. }) => {
            println!(
                "  refused earlier, typed, at the offset door: {error_at}",
                error_at = error.render(geom_brep::recourse::Reading::Build)
            );
        }
        other => panic!("a two-holed designation must refuse typed; got {other:?}"),
    }
}

/// **The ONE-holed control** (extruded, not revolved): the door's
/// single-hole pairing on a shape with no seam at all.
#[test]
fn r2_one_holed_extrusion_opens() {
    let tol = Tol::witness();
    let outer = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    let body =
        extruded(vec![outer, circle_loop(0.5, 0.5, 0.2)], 0.6).expect("a holed rectangle extrudes");
    let top = plane_chart_at_z(&body, 0.6);
    let opened = topo::shell_open(
        &finished("the operand", body.clone(), tol),
        0.05,
        &top,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .map(|shelled| shelled.body);
    report("one-holed extrusion", &opened);
    if let Ok(cup) = &opened {
        assert_eq!(topo::validate_geometric(cup, tol), Ok(()));
        for delta in [1e-2, 1e-3, 2e-4] {
            mesh::tessellate(cup, delta, tol)
                .unwrap_or_else(|e| panic!("VALIDATED WRONG BODY at {delta}: {e:?}"));
        }
    }
}

// =====================================================================
// Claim 5 — the tier-3 net (check 9, RingMeetsOuter). Attacks.
// =====================================================================

/// **A legitimate ring NEAR the outer loop must NOT refuse**, and the
/// ladder through the ambiguity band is printed rather than assumed.
/// Band at the default lane: zero = 1e-9, escalate = 1e-8. A gap in
/// `(zero, escalate)` is `Err(Indeterminate)` at the decide seam —
/// this row records what check 9 does with it.
#[test]
fn r2_check9_gap_ladder_on_a_near_ring() {
    let tol = Tol::witness();
    println!(
        "band: zero={:?} escalate={:?}",
        band().zero(),
        band().escalate()
    );
    for gap in [1e-2, 1e-4, 1e-7, 5e-9, 1e-11, 0.0] {
        // A square hole whose corner sits `gap` from the outer corner
        // along the diagonal.
        let g = gap / core::f64::consts::SQRT_2;
        let outer = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        let hole = poly(&[(g, g), (0.6, 0.2), (0.6, 0.6), (0.2, 0.6)]);
        // Holes wind the other way in a profile; try both windings.
        let hole_cw = poly(&[(g, g), (0.2, 0.6), (0.6, 0.6), (0.6, 0.2)]);
        let mut built = None;
        for h in [hole, hole_cw] {
            if let Some(b) = extruded(vec![outer.clone(), h], 0.4) {
                built = Some(b);
                break;
            }
        }
        let Some(body) = built else {
            println!("  gap={gap}: the PROFILE gate refused it (no body)");
            continue;
        };
        let v = topo::validate_geometric(&body, tol);
        let ring_meets = match &v {
            Ok(()) => "none".to_string(),
            Err(es) => {
                let hits: Vec<String> = es
                    .iter()
                    .filter(|e| matches!(e, topo::ValidationError::RingMeetsOuter { .. }))
                    .map(|e| e.render(geom_brep::recourse::Reading::AtRest))
                    .collect();
                if hits.is_empty() {
                    format!("none (other errors: {} of them)", es.len())
                } else {
                    hits.join("; ")
                }
            }
        };
        let meshes = mesh::tessellate(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            1e-3,
            tol,
        )
        .is_ok();
        println!("  gap={gap}: check9={ring_meets} | meshes={meshes}");
        if gap >= 1e-7 {
            assert!(
                !matches!(&v, Err(es) if es.iter().any(|e| matches!(e, topo::ValidationError::RingMeetsOuter { .. }))),
                "gap={gap} is far above the band: check 9 must NOT refuse a legitimate near ring"
            );
        }
    }
}

/// **A ring VERTEX standing on the INTERIOR of an outer edge.** Not a
/// shared vertex position, not an edge running along an edge — the two
/// shapes check 9 matches. This row records whether the net sees it.
#[test]
fn r2_check9_vertex_on_outer_edge_interior() {
    let tol = Tol::witness();
    for gap in [1e-3, 1e-7, 1e-11, 0.0] {
        let outer = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        // A triangular hole with one vertex reaching down to y = gap,
        // i.e. `gap` above the middle of the outer loop's bottom edge.
        let hole = poly(&[(0.5, gap), (0.75, 0.6), (0.25, 0.6)]);
        let hole_r = poly(&[(0.5, gap), (0.25, 0.6), (0.75, 0.6)]);
        let mut built = None;
        for h in [hole, hole_r] {
            if let Some(b) = extruded(vec![outer.clone(), h], 0.4) {
                built = Some(b);
                break;
            }
        }
        let Some(body) = built else {
            println!("  gap={gap}: the PROFILE gate refused it");
            continue;
        };
        let v = topo::validate_geometric(&body, tol);
        let saw_check9 = matches!(&v, Err(es) if es.iter().any(|e| matches!(e, topo::ValidationError::RingMeetsOuter { .. })));
        let meshes = mesh::tessellate(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            1e-3,
            tol,
        )
        .is_ok();
        println!(
            "  vertex-on-edge gap={gap}: check9_fired={saw_check9} tier3_ok={} meshes={meshes}",
            v.is_ok()
        );
    }
}

/// **A ring TANGENT to the outer loop at one point** — a circular hole
/// inside a square, touching one side. The overlap arm needs three
/// shared samples; a tangency shares one.
#[test]
fn r2_check9_tangent_ring() {
    let tol = Tol::witness();
    for gap in [1e-3, 1e-7, 1e-11, 0.0] {
        let outer = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
        let hole = circle_loop(0.5, 0.5, 0.5 - gap);
        let Some(body) = extruded(vec![outer, hole], 0.4) else {
            println!("  tangent gap={gap}: the PROFILE gate refused it");
            continue;
        };
        let v = topo::validate_geometric(&body, tol);
        let saw_check9 = matches!(&v, Err(es) if es.iter().any(|e| matches!(e, topo::ValidationError::RingMeetsOuter { .. })));
        let meshes = mesh::tessellate(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            1e-3,
            tol,
        )
        .is_ok();
        println!(
            "  tangent gap={gap}: check9_fired={saw_check9} tier3_ok={} meshes={meshes}",
            v.is_ok()
        );
    }
}

/// **A collinear ring edge overlapping an outer edge OFF the ring
/// edge's midpoint.** The `Line` trim step tests only `samples[1]`, the
/// ring edge's MIDDLE sample, against the outer edge's endpoints — so
/// an overlap that does not contain the ring edge's midpoint is not
/// matched by the trim step. Recorded as an instrument.
#[test]
fn r2_check9_offcentre_collinear_overlap() {
    let tol = Tol::witness();
    // A ring edge from x=0.0..0.9 on y=0 overlapping an outer edge
    // trimmed to x=0.7..1.0: the ring's midpoint x=0.45 is OUTSIDE the
    // outer edge's trim, but the two share a positive-length arc.
    // Built by hand is impossible through the profile door (the loops
    // touch), so this row only records that the shape is unreachable
    // here and names the code path.
    let outer = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);
    let hole = poly(&[(0.05, 1e-12), (0.9, 1e-12), (0.9, 0.5), (0.05, 0.5)]);
    match extruded(vec![outer, hole], 0.4) {
        Some(body) => {
            let v = topo::validate_geometric(&body, tol);
            let saw = matches!(&v, Err(es) if es.iter().any(|e| matches!(e, topo::ValidationError::RingMeetsOuter { .. })));
            println!(
                "  offcentre collinear: check9_fired={saw} tier3_ok={} meshes={}",
                v.is_ok(),
                mesh::tessellate(
                    &topo::test_support::finished(
                        "the body",
                        body.clone(),
                        geom_core::Tol::witness()
                    ),
                    1e-3,
                    tol
                )
                .is_ok()
            );
        }
        None => println!("  offcentre collinear: the PROFILE gate refused it"),
    }
}

// =====================================================================
// Claim 4 — the box control. A one-face unslit chart canonicalises to
// itself: dumped in canonical form so the R2 lane can diff it against
// the merge-base build.
// =====================================================================

/// Prints a canonical structural + metric fingerprint of the opened box
/// and of every other #1048-corpus shape that opens. Run at head and at
/// the merge base and diff the two outputs.
#[test]
fn r2_box_control_fingerprint() {
    let tol = Tol::witness();
    let cases: Vec<(&str, Body<f64>, Vec<FaceKey>)> = {
        let mut v = Vec::new();
        let bx = extruded(
            vec![poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 0.7), (0.0, 0.7)])],
            0.5,
        )
        .expect("box");
        let top = plane_chart_at_z(&bx, 0.5);
        v.push(("box top", bx, top));
        let bx2 = extruded(
            vec![poly(&[
                (0.0, 0.0),
                (1.0, 0.0),
                (1.0, 0.4),
                (0.4, 0.4),
                (0.4, 0.9),
                (0.0, 0.9),
            ])],
            0.5,
        )
        .expect("L");
        let top2 = plane_chart_at_z(&bx2, 0.5);
        v.push(("L top", bx2, top2));
        v
    };
    for (name, body, chart) in cases {
        let cup = topo::shell_open(
            &finished("the operand", body.clone(), tol),
            0.05,
            &chart,
            tol,
            geom_core::WorkAllowance::ONE,
        );
        match cup {
            Ok(topo::Shelled { body: cup, .. }) => {
                let props = topo::mass_properties(
                    &topo::test_support::finished(
                        "the measured body",
                        topo::Body::clone(&cup),
                        tol,
                    ),
                    tol,
                    topo::test_support::pinned_resolution(tol),
                )
                .expect("props");
                println!(
                    "FINGERPRINT {name}: v={} e={} f={} l={} r={} s={} genus={} V={:.17e} A={:.17e} tier3={}",
                    cup.vertices().count(),
                    cup.edges().count(),
                    cup.faces().count(),
                    cup.loops().count(),
                    rings_of(&cup),
                    cup.shells().count(),
                    genus_of(&cup),
                    props.enclosure.volume,
                    props.enclosure.surface_area,
                    topo::validate_geometric(&cup, tol).is_ok()
                );
            }
            Err(e) => println!(
                "FINGERPRINT {name}: REFUSED {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
}
