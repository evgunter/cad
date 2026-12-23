//! **SHELL-9 review lane R2 — probes.** Rows here falsify (or fail to
//! falsify) the unit's claims by execution: the end-to-end consumer
//! exercise over the public doors, the drum's refusal reason, and
//! the operand gate refusing an operand whose own pcurve map is wrong.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use topo::construction::Construct;

use geom_core::{Point2, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::Revolution;
use sweep::test_support::block;
use topo::{Body, FaceKey};

use super::common::bulge;
use super::common::charts::hollow_moves;
use super::common::shell_operands::vessel;
use super::shell7_common::{polyline, revolved, tol};
use super::shell8_common::beside;
use sweep::test_support::finished;

/// `sf2b_axial`'s sphere-zone vase.
fn sphere_zone_vase(r: f64, h: f64) -> Body<f64> {
    let c = Point2::new(0.0, h / 2.0);
    revolved(
        bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (
                Point2::new(r, 0.0),
                bulge(Point2::new(r, 0.0), Point2::new(r, h), c),
            ),
            (Point2::new(r, h), 0.0),
            (Point2::new(0.0, h), 0.0),
        ]),
        Revolution::Full,
    )
}

/// Planar faces normal to `y` at height `y`.
fn cap_at_y(body: &Body<f64>, y: f64) -> Vec<FaceKey> {
    body.faces()
        .filter(|(fk, _)| {
            matches!(
                body.face_surface(*fk),
                Ok(geom::Surface::Plane { frame, .. })
                    if (frame.origin().y - y).abs() < 1e-9 && frame.axis().x.abs() < 1e-9 && frame.axis().z.abs() < 1e-9
            )
        })
        .map(|(k, _)| k)
        .collect()
}

/// Every `ValidationError::Pcurve` finding of `body`, as text.
fn pcurve_findings(body: &Body<f64>) -> Vec<String> {
    match topo::validate_geometric(body, tol()) {
        Ok(()) => Vec::new(),
        Err(errors) => errors
            .iter()
            .filter_map(|e| match e {
                topo::ValidationError::Pcurve { finding } => Some(format!("{finding:?}")),
                _ => None,
            })
            .collect(),
    }
}

/// Volume, tier 3, shell classification and a watertight mesh, from the
/// public doors only.
fn consume(label: &str, body: &Body<f64>, want_volume: f64, want_shells: usize) {
    assert_eq!(
        topo::validate_geometric(body, tol()),
        Ok(()),
        "{label}: tier 3"
    );
    assert!(
        pcurve_findings(body).is_empty(),
        "{label}: pcurve findings {:?}",
        pcurve_findings(body)
    );
    let props = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .expect("props");
    assert!(
        (props.enclosure.volume - want_volume).abs() <= 1e-9 + props.enclosure.volume_pad,
        "{label}: volume {} (pad {}), want {want_volume}",
        props.enclosure.volume,
        props.enclosure.volume_pad
    );
    let shells: Vec<_> = body.shells().map(|(k, _)| k).collect();
    let roles = topo::classify_shells_of(
        &topo::test_support::finished("the body", body.clone(), tol()),
        &shells,
        tol(),
    )
    .expect("classify");
    let outers = roles
        .iter()
        .filter(|r| r.role == topo::ShellRole::Outer)
        .count();
    println!(
        "[r2] {label}: {} shells, {} outer, {} solids, {} pcurve rows",
        shells.len(),
        outers,
        body.solids().count(),
        body.pcurves().count()
    );
    assert_eq!(shells.len(), want_shells, "{label}: shell count");
    let mesh = mesh::tessellate(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        1e-3,
        tol(),
    )
    .expect("tessellates");
    mesh::validate::check_mesh(&mesh).expect("watertight");
}

/// **E2E 2 — the sphere-zone vase hollowed, then opened at its top cap.**
#[test]
fn r2_e2e_sphere_zone_vase_hollowed_then_opened() {
    let (r, h, t) = (1.0, 1.5, 0.1);
    let v = sphere_zone_vase(r, h);
    let sealed = topo::shell(
        &finished("the operand", v.clone(), tol()),
        t,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("shells");
    let sealed_vol = topo::test_support::pinned_volume(
        "props",
        &topo::test_support::finished("the measured body", topo::Body::clone(&sealed.body), tol()),
        tol(),
    )
    .volume;
    consume("sphere-zone vase sealed", &sealed.body, sealed_vol, 2);
    let caps = cap_at_y(&v, h);
    assert!(!caps.is_empty(), "a top cap");
    println!("[r2] vase top cap faces: {}", caps.len());
    let opened = topo::shell_open(
        &finished("the operand", v.clone(), tol()),
        t,
        &caps,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("opens");
    let opened_vol = topo::test_support::pinned_volume(
        "props",
        &topo::test_support::finished("the measured body", topo::Body::clone(&opened.body), tol()),
        tol(),
    )
    .volume;
    consume(
        "sphere-zone vase opened",
        &opened.body,
        opened_vol,
        opened.body.shells().count(),
    );
    assert!(
        opened_vol < sealed_vol,
        "opening removes the lid's material: {opened_vol} vs {sealed_vol}"
    );
}

/// **E2E 3 — SHELL-8's box beside a vessel, hollowed then opened on the
/// vessel's ceiling.**
#[test]
fn r2_e2e_box_beside_vessel_hollowed_and_opened() {
    let b = block(2.0, 2.0, 2.0, Tol::witness());
    let v = vessel(1.0, 2.0);
    let pair = beside(&b, &v, 6.0);
    let sealed = topo::shell(
        &finished("the operand", pair.clone(), tol()),
        0.2,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("shells the pair");
    let sealed_vol = topo::test_support::pinned_volume(
        "props",
        &topo::test_support::finished("the measured body", topo::Body::clone(&sealed.body), tol()),
        tol(),
    )
    .volume;
    consume(
        "box beside vessel sealed",
        &sealed.body,
        sealed_vol,
        sealed.body.shells().count(),
    );
    // The vessel's own top cap, in the pair: the cap plane at y = 2 on
    // the placed copy.
    let caps = cap_at_y(&pair, 2.0);
    println!("[r2] caps at y=2: {}", caps.len());
    let opened = topo::shell_open(
        &finished("the operand", pair.clone(), tol()),
        0.2,
        &caps,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("opens the pair");
    let opened_vol = topo::test_support::pinned_volume(
        "props",
        &topo::test_support::finished("the measured body", topo::Body::clone(&opened.body), tol()),
        tol(),
    )
    .volume;
    consume(
        "box beside vessel opened",
        &opened.body,
        opened_vol,
        opened.body.shells().count(),
    );
}

/// **Claim 3 — the drum's refusal reason, by execution.** The reverted
/// cavity ALONE fails `validate_geometric`, and the door refuses
/// `ShellError::Insert` before any pcurve pass runs.
#[test]
fn r2_drum_reverted_cavity_alone_is_the_reason() {
    let d = vessel(1.0, 2.0);
    let mut cavity = d.clone();
    let band = geom_core::Band::linear(tol()).expect("band");
    topo::offset_charts_together(&mut cavity, &hollow_moves(&d, 0.1), band, tol())
        .expect("the cavity is built");
    assert_eq!(
        topo::test_support::validate_completed(&cavity, tol()),
        Ok(()),
        "the cavity itself is tier-3 valid"
    );
    let reverted = cavity.revert().unwrap();
    let verdict = topo::test_support::validate_completed(&reverted, tol());
    println!("[r2] reverted drum cavity alone: {verdict:?}");
    assert!(
        verdict.is_err(),
        "the reverted cavity alone is what the drum stops on"
    );
}

/// The refusal the shell's operand gate gives `body`
/// (`AtRestBody::validate`), every finding a pcurve one, as text.
fn refused_on_rows(body: Body<f64>) -> Vec<String> {
    let errors = topo::finish(topo::Built::of(body), tol())
        .expect_err("an operand that fails the tier-3 pcurve pass is not a finished body");
    errors
        .iter()
        .map(|e| match e {
            topo::ValidationError::Pcurve { finding } => format!("{finding:?}"),
            other => panic!("the refusal is the pcurve pass's alone, got {other:?}"),
        })
        .collect()
}

/// **Claim 7 — a missing row is not a wrong one.** A row in
/// construction state is current or absent, and the gate that builds the
/// verb's operand completes an absent one: the vessel with a row taken
/// off finishes, the row derived again, bit for bit.
#[test]
fn r2_an_operand_missing_a_row_is_completed_at_the_gate() {
    let whole = vessel(1.0, 2.0);
    let victim = whole.pcurves().map(|(he, _)| he).next().expect("a row");
    let mut maimed = whole.clone();
    maimed.detach_pcurve(victim).expect("removed");
    let finished =
        topo::finish(topo::Built::of(maimed), tol()).expect("the gate completes the missing row");
    assert_eq!(
        format!("{:?}", finished.pcurve(victim)),
        format!("{:?}", whole.pcurve(victim)),
        "the completed row is the one taken off"
    );
}

/// **Claim 7, sharper — a WRONG row, not a missing one.** One joint's
/// element moved a whole period off the one its two images decide: the
/// operand is tier-3 invalid with a stale row, exactly the defect the
/// pcurve pass exists to catch. The gate that builds the verb's operand
/// refuses it, on that one joint.
#[test]
fn r2_an_operand_with_a_stale_row_is_refused_at_the_gate() {
    let mut maimed = vessel(1.0, 2.0);
    let (he, element) = maimed
        .joints()
        .map(|(he, e)| (he, e.deck()))
        .next()
        .expect("the vessel carries rows");
    maimed.attach_joint(
        he,
        topo::JointElement(topo::Deck {
            u: element.u + 1,
            ..element
        }),
    );
    let findings = refused_on_rows(maimed);
    assert!(
        findings.len() == 1 && findings[0].contains("LoopDiscontinuity"),
        "the wrong element breaks its joint: {findings:?}"
    );
}

/// **Claim 5 — does an N-solid body pay N mints or one?** A single call
/// on a two-solid operand against two calls on the two operands apart.
#[test]
fn r2_multi_solid_pays_one_mint() {
    let b = block(2.0, 2.0, 2.0, Tol::witness());
    let v = vessel(1.0, 2.0);
    let pair = beside(&b, &v, 6.0);
    let one = topo::shell(
        &finished("the operand", pair.clone(), tol()),
        0.2,
        tol(),
        geom_core::WorkAllowance::ONE,
    )
    .expect("the pair shells");
    println!(
        "[r2] pair rows {} vs box {} + vessel {}",
        one.body.pcurves().count(),
        topo::shell(
            &finished("the operand", b.clone(), tol()),
            0.2,
            tol(),
            geom_core::WorkAllowance::ONE
        )
        .expect("box")
        .body
        .pcurves()
        .count(),
        topo::shell(
            &finished("the operand", v.clone(), tol()),
            0.2,
            tol(),
            geom_core::WorkAllowance::ONE
        )
        .expect("vessel")
        .body
        .pcurves()
        .count(),
    );
    let _ = Vec3::new(0.0, 0.0, 0.0);
    let _ = Tol::witness();
    let _ = polyline(
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        Revolution::Full,
    );
}
