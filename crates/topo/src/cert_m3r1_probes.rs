//! **The M7-8 at-rest door table** — which door catches a corrupt plane ×
//! NURBS wall at `f64`, executed rather than argued.
//!
//! A reviewer probe, adopted. In-crate because the corruption route needs
//! `Body::surfaces` (`pub(crate)`): the wall is replaced UNDER its own key
//! after its four edges were attached through the lane, so the stored
//! certificates no longer hold and nothing else about the body moves.
//! `set_face_surface` cannot do it — `FaceSurface::New` mints a fresh key
//! and the description keeps the old surface alive.
//!
//! What the row pins is the split this unit landed: check 2 re-derives the
//! M7-8 class at every door whose BOUND names the certification right, and
//! at no door that does not. The header below is the adoption's only
//! addition — the sibling in-src probe module (`n2r1_probes.rs`) carries
//! the identical line, and without it a `#[cfg(test)]` module inside
//! `src/` is linted as production code.
//!
//! The cube this drives, its two construction steps and the chord-line
//! and Newell-plane specs under them are [`crate::test_support_fixtures`]'s
//! — the crate's shared Euler-op fixture family, named by path because
//! this module is in-crate. Nothing box-shaped is built here.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    dead_code,
    clippy::too_many_lines
)]

use crate::Body;
use crate::ContactRecords;
use crate::construction::FaceSurface;
use crate::test_support_fixtures::{describe_as_intersections, geometric_cube};
use crate::validate::{self, ValidationError};
use geom::{NurbsSurface, Surface};
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec, SurfacePair};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol};
use std::sync::Arc;

/// A degree-2 NURBS patch on the plane
/// `y = 0`, u along +x, v along +z (normal −y = the front wall's outward
/// normal). `bow` lifts the centre control point off the plane.
fn nurbs_wall(bow: f64) -> Surface<f64> {
    let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let ticks = [-1.0, 0.5, 2.0];
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for (i, &x) in ticks.iter().enumerate() {
        for (j, &z) in ticks.iter().enumerate() {
            let y = if i == 1 && j == 1 { bow } else { 0.0 };
            control.push(Point3::new(x, y, z));
            weights.push(1.0);
        }
    }
    let n = NurbsSurface::new(k.clone(), k, control, weights).unwrap();
    assert!(n.is_finite());
    Surface::Nurbs(Arc::new(n))
}

/// The unit cube with its front wall restated as a described NURBS and
/// the wall's four edges re-described as plane × NURBS `Intersection`s
/// through the lane (M7-8). Returns the wall's surface key and the
/// four edge keys.
pub(crate) fn m7_8_cube() -> (
    Body<f64>,
    crate::geometry::SurfaceKey,
    Vec<crate::entity::EdgeKey>,
) {
    let cube = geometric_cube::<f64>(Tol::witness());
    let mut body = cube.body;
    describe_as_intersections(&mut body, Tol::witness());
    let front = cube.mefs[1].face;
    // `mefs[1]` is the y = 0 wall by the bundle's ORDER, which is a
    // property of `CubeOps` and not of anything the lengths pin: a
    // reordering that kept `[MefCreated; 5]` full would move this probe
    // onto another face and still pass everything below.
    {
        let plane = body.proven_face(front).surface().unwrap();
        let Surface::Plane { frame, .. } = plane else {
            panic!("the cube's walls are planes");
        };
        let (origin, normal) = (frame.origin(), frame.axis());
        assert!(
            origin.y.abs() < 1e-12
                && normal.y < -0.5
                && normal.x.abs() < 1e-12
                && normal.z.abs() < 1e-12,
            "`CubeOps::mefs[1]` is the outward-−y wall this probe corrupts"
        );
    }
    // Lifts RechartStrandsDescriptions: the wall's edges are re-described next through the plane × NURBS lane.
    let wall = body
        .set_face_surface_unvouched_for_tests(
            front,
            FaceSurface::New {
                surface: nurbs_wall(0.0),
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .unwrap();
    let edges: Vec<_> = body.edges().map(|(k, _)| k).collect();
    let mut lane_edges = Vec::new();
    for edge_key in edges {
        let (s1, s2) = crate::readback::edge_sides(&body, edge_key)
            .unwrap()
            .surfaces();
        if s1 != wall && s2 != wall {
            continue;
        }
        let (start, end) = crate::query::edge_ends(&body, edge_key);
        let p0 = *body
            .get_point(body.get_vertex(start).unwrap().point)
            .unwrap();
        let p1 = *body.get_point(body.get_vertex(end).unwrap().point).unwrap();
        let witness = p0.lerp(p1, 0.5);
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let carrier = geom::Curve3::Nurbs(Arc::new(
            geom::NurbsCurve3::new(kv, vec![p0, p1], vec![1.0, 1.0]).unwrap(),
        ));
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(s1, s2),
                selector: geom_brep::CurveSelector::Witness(witness),
            },
            carrier: geom_brep::StatedCurve::new(carrier),
            param_start: 0.0,
            param_end: 1.0,
        };
        body.set_edge_curve(edge_key, spec, Tol::witness())
            .unwrap_or_else(|e| {
                panic!("the plane x flat-NURBS edge attaches through the lane: {e:?}")
            });
        lane_edges.push(edge_key);
    }
    assert_eq!(lane_edges.len(), 4, "the front wall has four edges");
    (body, wall, lane_edges)
}

fn edge_cert_count(r: &Result<(), Vec<ValidationError>>) -> String {
    match r {
        Ok(()) => "Ok".to_owned(),
        Err(errs) => {
            let n = errs
                .iter()
                .filter(|e| matches!(e, ValidationError::EdgeCertification { .. }))
                .count();
            let other: Vec<_> = errs
                .iter()
                .filter(|e| !matches!(e, ValidationError::EdgeCertification { .. }))
                .map(|e| format!("{e:?}"))
                .map(|s| s.chars().take(60).collect::<String>())
                .collect();
            format!("Err({} EdgeCertification, other={other:?})", n)
        }
    }
}

/// Six at-rest doors — the three passes' plain forms and their three
/// `_structural` twins, in that order; the full roster is
/// `validate.rs`'s module-doc table.
const DOOR_NAMES: [&str; 6] = [
    "validate_geometric",
    "validate_pseudomanifold",
    "contact_marks",
    "validate_geometric_structural",
    "validate_pseudomanifold_structural",
    "contact_marks_structural",
];

fn six_doors(body: &Body<f64>) -> [String; 6] {
    let tol = Tol::witness();
    let records = ContactRecords::default();
    [
        edge_cert_count(&validate::validate_geometric(body, tol)),
        edge_cert_count(&validate::validate_pseudomanifold(body, &records, tol)),
        edge_cert_count(&validate::contact_marks(body, tol).map(|_| ())),
        edge_cert_count(&validate::validate_geometric_structural(body, tol)),
        edge_cert_count(&validate::validate_pseudomanifold_structural(
            body, &records, tol,
        )),
        edge_cert_count(&validate::contact_marks_structural(body, tol).map(|_| ())),
    ]
}

/// **A corrupt plane × NURBS wall at `f64`: which at-rest door catches
/// it.** The wall's four edges certified through the lane at attach
/// time; the wall then bows 0.05 under its own key, so every one of those
/// certificates is false. Check 2 is the check that re-derives them.
///
/// The row asserts the WHOLE table rather than one door: check 2 runs
/// through the scalar's edge door at every at-rest door (C2:
/// certification is a property of the scalar's type, never an argument a
/// door may omit), so at `f64` the three `_structural` twins catch it
/// as the three certified doors do.
#[test]
fn m3_a_corrupt_m7_8_wall_is_caught_at_every_door_at_f64() {
    let (mut body, wall, _) = m7_8_cube();
    let before = six_doors(&body);
    for (name, d) in DOOR_NAMES.iter().zip(&before) {
        eprintln!("[m3 door table] certified body  {name:34} {d}");
    }
    // The described-NURBS face has no flux the closed form computes, and
    // no certified flux lane either, so check 7 answers
    // `VolumeUncomputable` at every door that reaches it; what this row
    // measures is check 2, so the premise is "no EdgeCertification".
    for d in &before {
        assert!(
            !d.contains("EdgeCertification") || d.contains("(0 EdgeCertification"),
            "the certified body must raise no EdgeCertification anywhere: {d}"
        );
    }
    // CORRUPT: the wall bows 0.05 at its centre, under its own key.
    *body.surface_mut(wall).unwrap() = nurbs_wall(0.05);
    let after = six_doors(&body);
    let caught =
        |d: &String| d.contains("EdgeCertification") && !d.contains("(0 EdgeCertification");
    for (name, d) in DOOR_NAMES.iter().zip(&after) {
        eprintln!(
            "[m3 door table] CORRUPT wall    {name:34} {d}  catches={}",
            caught(d)
        );
    }
    for (name, d) in DOOR_NAMES.iter().zip(&after) {
        assert!(
            caught(d),
            "{name} re-derives the class through the scalar's edge door: {d}"
        );
    }
}

/// **The fold's content, pinned as the exact verdict at the four plain
/// tier-3′/marks names** — not only which side of the line each door
/// falls on, but what each says on the corrupt wall and what it no
/// longer says. `validate_pseudomanifold`, `validate_pseudomanifold_certificate`
/// and `contact_marks` each report ONE
/// `EdgeCertification` per lane edge and nothing else but check 3's
/// `CornerOffFace` at each of the wall's four corners and the pcurve
/// pass's refusal of the rowless corrupt wall's boundary: check 2
/// re-derives the four certificates through the plane × NURBS lane and
/// every one is false, so the pass stops there and check 7 — gated on
/// checks 1–6 — is never made. The lane-keeping bodies that used to
/// carry these names skipped the class and answered a single
/// `VolumeUncomputable` (the described-NURBS face has no certified flux
/// lane) with no `EdgeCertification` at all; that verdict is the
/// `_structural` twins' now, and a plain name that answered it here
/// would have dropped check 2's lane. The bodies these four names carry
/// are `f64`-only in production: the `pncad` prelude, `pncad-py`'s
/// `Body.validate_pseudomanifold`, `step-import`'s aggregate gate and
/// the tour's scenes all read through them, and no public door can
/// build this body (the corruption writes `Body::surfaces`, which is
/// `pub(crate)`), which is why the pin is in-crate.
#[test]
fn m3_the_plain_names_report_the_corrupt_m7_8_wall_edge_by_edge_and_nothing_else() {
    let (mut body, wall, lane_edges) = m7_8_cube();
    let bow = 0.05;
    *body.surface_mut(wall).unwrap() = nurbs_wall(bow);
    // The bowed wall's height over y = 0 is `bow · B(u) · B(v)` with
    // `B(t) = 2t(1 − t)`, and the cube's edges lie at u or v = 1/3 or
    // 2/3 (`x = 3u − 1`), where B = 4/9, the other parameter in
    // [1/3, 2/3], where B ≤ 1/2. A sample's distance from the wall is at
    // most that height, so an off read's margin lies in (0, bow · 2/9].
    let off_bound = bow * (4.0 / 9.0) * 0.5;
    let tol = Tol::witness();
    let records = ContactRecords::default();
    let verdicts: [(&str, Result<(), Vec<ValidationError>>); 3] = [
        (
            "validate_pseudomanifold",
            validate::validate_pseudomanifold(&body, &records, tol),
        ),
        (
            "validate_pseudomanifold_certificate",
            validate::validate_pseudomanifold_certificate(&body, &records, tol).map(|_| ()),
        ),
        (
            "contact_marks",
            validate::contact_marks(&body, tol).map(|_| ()),
        ),
    ];
    let mut expect = lane_edges.clone();
    expect.sort();
    let on_wall = |he: crate::entity::HalfEdgeKey| {
        body.face_of_half_edge(he)
            .is_some_and(|f| body.get_face(f).unwrap().surface == wall)
    };
    for (door, verdict) in verdicts {
        let errors = verdict.expect_err("the corrupt wall is refused at every plain name");
        // The bow stands `bow · (4/9)²` over the plane at each corner.
        let mut corners: Vec<_> = errors
            .iter()
            .filter_map(|e| match e {
                ValidationError::CornerOffFace { face, vertex }
                    if body.get_face(*face).unwrap().surface == wall =>
                {
                    Some(*vertex)
                }
                _ => None,
            })
            .collect();
        corners.sort();
        corners.dedup();
        assert_eq!(corners.len(), 4, "{door}: the wall's corners: {errors:?}");
        let wall_rows = errors
            .iter()
            .filter(|e| matches!(e, ValidationError::Pcurve { .. }))
            .count();
        assert_eq!(
            wall_rows, 1,
            "{door}: the rowless corrupt wall's derivation refusal is reported, once"
        );
        let mut edges: Vec<_> = errors
            .iter()
            .filter_map(|e| match e {
                ValidationError::EdgeCertification { edge, .. } => Some(*edge),
                // Counted above, on the wall alone.
                ValidationError::CornerOffFace { face, .. }
                    if body.get_face(*face).unwrap().surface == wall =>
                {
                    None
                }
                // The rowless wall is re-derived at tier 3, and its
                // derivation reads the corrupt surface off its own
                // boundary: the chart's incidence read, read by its one
                // classifier, at a margin the bow can account for.
                ValidationError::Pcurve {
                    finding:
                        crate::pcurves::PcurveMintError::Certify {
                            half_edge, error, ..
                        },
                } if on_wall(*half_edge)
                    && let Some(geom_brep::IncidenceRead::Off(Some(m))) =
                        geom_brep::IncidenceRead::of(error) =>
                {
                    let margin = m.diagnostic_f64_for_error_text().value();
                    assert!(
                        margin.is_some_and(|m| m > 0.0 && m <= off_bound),
                        "{door}: the off read's margin {margin:?} is in (0, {off_bound:e}], \
                         the bow's height over the wall's edges"
                    );
                    None
                }
                // Check 4 reads a spline face beside an edge on the
                // edge's image there, and the rowless wall's derivation
                // is refused above, so the wall's edges have no image on
                // it: a kernel gap, read at the image.
                ValidationError::SliverDihedral {
                    edge,
                    check: crate::validate::WedgeCheck::Image,
                    ..
                } => {
                    assert!(
                        expect.contains(edge),
                        "{door}: an edge off the wall reads no image: {edge:?}"
                    );
                    None
                }
                // Check 6 reads the wall's side off its rows, and it stores none.
                ValidationError::CurvedSideUnread {
                    face,
                    why: crate::CurvedSideWhy::Unlifted,
                } => {
                    assert_eq!(body.get_face(*face).unwrap().surface, wall, "{door}");
                    None
                }
                other => panic!(
                    "{door}: reports {other:?} beside the edge findings — a `VolumeUncomputable` \
                     here is the lane-keeping body's answer, which this name no longer gives"
                ),
            })
            .collect();
        edges.sort();
        assert_eq!(
            edges, expect,
            "{door}: one `EdgeCertification` per lane edge, each lane edge once"
        );
    }
}
