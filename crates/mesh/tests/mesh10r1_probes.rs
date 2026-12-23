//! **R1 review probes for MESH-10** (issue 1562) — body-level rows
//! against the torus meridian fold, written to falsify.
//!
//! The unit pins the split-seam donut through every consumer and pins
//! the partition premise on `split_edge`. The rows here ask what those
//! leave open:
//!
//! * the premise the fold rests on — "the pieces of a split edge
//!   partition the parent's own parametrisation" — is a property of
//!   `split_edge`, not an invariant the fold checks. `set_edge_curve`
//!   is public and does not clear an edge's split lineage. What does
//!   the fold answer for a split child whose interval has been moved
//!   through that door?
//! * the same, on a body where the moved interval is congruent mod 2π,
//!   so the folded span's SIN/COS still place the rims at the extremes
//!   while the span itself is wrong: does any consumer notice?
//! * the matrix the unit reports (every donut edge × both split
//!   patterns), measured here independently, including the second
//!   seam-side copy of the meridian and a three-piece chain.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::print_stdout
)]

use crate::common;
use topo::construction::Construct;

use common::*;
use geom_core::Tol;
use topo::Body;

fn band() -> geom_core::Band {
    geom_core::Band::linear(Tol::witness()).unwrap()
}

/// Every face's `(door, flux bits, area bits, side)` on a body.
type Receipt = (
    String,
    Result<(), String>,
    Result<(u64, u64), String>,
    Result<String, String>,
);
/// Whether two bodies' receipts are one: every answer bitwise but a
/// flux, which is held to four ulps ([`r1_every_donut_split_is_the_donut`]).
fn same_receipts(a: &[Receipt], b: &[Receipt]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| {
            let props = match (&a.2, &b.2) {
                (Ok((fa, aa)), Ok((fb, ab))) => {
                    let (fa, fb) = (f64::from_bits(*fa), f64::from_bits(*fb));
                    aa == ab && (fa - fb).abs() <= 4.0 * f64::EPSILON * fb.abs()
                }
                (a, b) => a == b,
            };
            props && (&a.0, &a.1, &a.3) == (&b.0, &b.1, &b.3)
        })
}
fn receipts(body: &Body<f64>) -> Vec<Receipt> {
    body.faces()
        .map(|(fk, f)| {
            let (outer, _) =
                topo::props::loop_edges(body.cycle_loop(f.outer).expect("a cycle loop")).unwrap();
            let s = body.face_surface(fk).unwrap();
            (
                format!("{fk:?}"),
                geom_brep::props::require_iso_rectangle(s, &outer, band())
                    .map_err(|e| format!("{e:?}")),
                geom_brep::props::curved_face(s, &outer, f.sense, band())
                    .map(|c| (c.flux.to_bits(), c.area.to_bits()))
                    .map_err(|e| format!("{e:?}")),
                geom_brep::props::boundary_material_sign(s, &outer, band())
                    .map(|m| format!("{m:?}"))
                    .map_err(|e| format!("{e:?}")),
            )
        })
        .collect()
}

/// The donut with edge `i` split at the given fractions of its stored
/// interval.
fn split_donut(i: usize, fracs: &[f64]) -> Body<f64> {
    let tol = Tol::witness();
    let mut body = donut().into_body();
    let ek = body.edges().nth(i).unwrap().0;
    let c = body
        .get_curve_geom(body.get_edge(ek).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap();
    let (t0, t1) = c.params();
    for f in fracs {
        body.split_edge(ek, t0 + f * (t1 - t0), tol).unwrap();
    }
    body
}

/// **The matrix, re-measured.** Every edge of the tour donut at both
/// of the issue-653 sweep's patterns: the door, each face's area, the
/// side and `mass_properties`' area, each compared BITWISE against the
/// unsplit donut, each face's flux within four ulps of its own, and the
/// volume within `f64::EPSILON` of the unsplit donut's relative, about an
/// ulp. Independent of the unit's own row.
///
/// A face's flux is not held bitwise because its vector area sums each
/// piece's arc apart, so a split rounds it once more. The volume is not
/// because each face is read closed
/// through its carriers and its vertices' stored points
/// (`[geom-brep.face-anchored.closed]`): the donut's seam meridian ends
/// about 4.9e-16 off its vertices, the segments that join them are summed
/// with each edge in its loop's running sum, and a split groups them
/// differently, so edge 3 split twice reads one ulp off
/// (`a-split-donut-seam-moves-the-volume-an-ulp-through-its-closure-segments`).
#[test]
fn r1_every_donut_split_is_the_donut() {
    let tol = Tol::witness();
    let base = donut();
    let r0 = receipts(&base);
    let mp0 = topo::mass_properties(
        &topo::test_support::finished("the measured body", base.clone(), tol),
        tol,
        topo::test_support::pinned_resolution(tol),
    )
    .unwrap();
    let n = base.edges().count();
    println!("donut edges: {n}");
    let mut bad = Vec::new();
    for i in 0..n {
        for fracs in [&[0.5][..], &[0.3129, 0.15645][..]] {
            let body = split_donut(i, fracs);
            let r = receipts(&body);
            let mp = match topo::finish(topo::Built::of(body.clone()), tol) {
                Ok(finished) => topo::mass_properties(
                    &finished,
                    tol,
                    topo::test_support::pinned_resolution(tol),
                ),
                Err(errors) => {
                    assert!(
                        errors.iter().all(|e| matches!(
                            e,
                            topo::ValidationError::JoinableVertexAtRest { .. }
                        )),
                        "edge {i} @{fracs:?}: tier 3 refuses the split body for more than its joinable vertices: {errors:?}"
                    );
                    // Raw door: a split that leaves joinable vertices at rest, which tier 3 refuses (JoinableVertexAtRest), as the assert above admits.
                    topo::test_support::measure_unvalidated(
                        &body,
                        tol,
                        topo::test_support::pinned_resolution(tol),
                    )
                }
            };
            let vol_ok = mp
                .as_ref()
                .map(|m| {
                    (m.enclosure.volume - mp0.enclosure.volume).abs()
                        <= f64::EPSILON * mp0.enclosure.volume.abs()
                        && m.enclosure.surface_area.to_bits()
                            == mp0.enclosure.surface_area.to_bits()
                })
                .unwrap_or(false);
            let faces_ok = same_receipts(&r, &r0);
            println!(
                "edge {i} @{fracs:?}: faces_held={faces_ok} mp_held={vol_ok} mp={:?}",
                mp.as_ref().map(|m| m.enclosure.volume)
            );
            if !(vol_ok && faces_ok) {
                bad.push(format!("edge {i} @{fracs:?}: faces={r:?} mp={mp:?}"));
            }
        }
    }
    assert!(bad.is_empty(), "not the donut: {bad:#?}");
}

/// The same door, on an UNSPLIT edge given the same shifted interval —
/// the control that says whether the fold widened the reach of a
/// caller-stated interval or merely inherited it.
#[test]
fn r1_a_reparametrised_unsplit_edge_control() {
    let tol = Tol::witness();
    let mut body = donut().into_body();
    let ek = body.edges().next().unwrap().0;
    let cert = body
        .get_curve_geom(body.get_edge(ek).unwrap().curve)
        .unwrap()
        .certified()
        .unwrap()
        .clone();
    let (t0, t1) = cert.params();
    let mut spec = cert.restated_spec();
    spec.param_start = t0;
    spec.param_end = t1 + core::f64::consts::TAU;
    match body.set_edge_curve(ek, spec, tol) {
        Err(e) => println!("unsplit +2π span: set_edge_curve REFUSED: {e:?}"),
        Ok(_) => {
            let mp = topo::mass_properties(
                &topo::test_support::finished("the measured body", body.clone(), tol),
                tol,
                topo::test_support::pinned_resolution(tol),
            );
            println!(
                "unsplit +2π span accepted; mass_properties {:?}",
                mp.map(|m| m.enclosure.volume)
            );
        }
    }
}

/// **The class sweep, measured rather than argued.** The unit reports
/// the sphere, cylinder and cone extent derivations immune to a split
/// meridian (the sphere folds each arc's own poles; the linear kinds
/// are `min_max` over endpoint levels). This row splits EVERY edge of
/// every curved witness body in the corpus at both of the issue-653
/// sweep's patterns and compares each face's door / flux / area /
/// side and the body's `mass_properties` BITWISE against the unsplit
/// body — the receipt the dispositions are claims about.
#[test]
fn r1_the_class_sweep_measured_over_the_curved_corpus() {
    let tol = Tol::witness();
    type Make = fn() -> topo::AtRestBody<f64>;
    let corpus: Vec<(&str, Make)> = vec![
        ("ball", ball as Make),
        ("cone", cone),
        ("washer", washer),
        ("wedge", wedge),
        ("axis_wedge", axis_wedge),
        ("rounded_prism", rounded_prism),
        ("donut", donut),
    ];
    let mut moved = Vec::new();
    for (name, make) in corpus {
        let base = make();
        let r0 = receipts(&base);
        let mp0 = topo::mass_properties(
            &topo::test_support::finished("the measured body", base.clone(), tol),
            tol,
            topo::test_support::pinned_resolution(tol),
        )
        .map(|m| {
            (
                m.enclosure.volume.to_bits(),
                m.enclosure.surface_area.to_bits(),
            )
        })
        .map_err(|e| format!("{e:?}"));
        let n = base.edges().count();
        for i in 0..n {
            for fracs in [&[0.5][..], &[0.3129, 0.15645][..]] {
                let mut body = make().into_body();
                let ek = body.edges().nth(i).unwrap().0;
                let c = body
                    .get_curve_geom(body.get_edge(ek).unwrap().curve)
                    .unwrap()
                    .certified()
                    .unwrap();
                let (t0, t1) = c.params();
                let mut ok = true;
                for f in fracs {
                    if body.split_edge(ek, t0 + f * (t1 - t0), tol).is_err() {
                        ok = false;
                    }
                }
                if !ok {
                    println!("{name} edge {i} @{fracs:?}: split refused (skipped)");
                    continue;
                }
                let r = receipts(&body);
                let mp = match topo::finish(topo::Built::of(body.clone()), tol) {
                    Ok(finished) => topo::mass_properties(
                        &finished,
                        tol,
                        topo::test_support::pinned_resolution(tol),
                    ),
                    Err(errors) => {
                        assert!(
                            errors.iter().all(|e| matches!(
                                e,
                                topo::ValidationError::JoinableVertexAtRest { .. }
                            )),
                            "{name} edge {i} @{fracs:?}: tier 3 refuses the split body for more than its joinable vertices: {errors:?}"
                        );
                        // Raw door: a split that leaves joinable vertices at rest, which tier 3 refuses (JoinableVertexAtRest), as the assert above admits.
                        topo::test_support::measure_unvalidated(
                            &body,
                            tol,
                            topo::test_support::pinned_resolution(tol),
                        )
                    }
                };
                let mp = mp
                    .map(|m| {
                        (
                            m.enclosure.volume.to_bits(),
                            m.enclosure.surface_area.to_bits(),
                        )
                    })
                    .map_err(|e| format!("{e:?}"));
                let same = r == r0 && mp == mp0;
                if !same {
                    println!("{name} edge {i} @{fracs:?}: MOVED  mp={mp:?} vs {mp0:?}");
                    moved.push(format!("{name} edge {i} @{fracs:?}"));
                } else {
                    println!("{name} edge {i} @{fracs:?}: bitwise identical");
                }
            }
        }
    }
    println!("configurations whose props answer moved: {}", moved.len());
}
