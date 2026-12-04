//! **A curved keel lying in the plane splits sound and sections with no
//! spur.** A 270° partial revolve of the annulus `0.5..3 × 0..2` about
//! `y`, less a 150° partial revolve of a V whose tip lies at `y = 1` (to
//! within `0.9 ε`), turned about `y`. The keel is a circular arc of
//! radius 2 in the plane `y = 1`. Turned so that one end of the keel
//! opens through the annulus's end face, the material above the plane
//! runs round its closed end; turned so that both ends close inside the
//! annulus, it runs round both. Split by that plane either way up: with
//! one end open, each side keeps its volume and passes tier 3, and
//! `plane_section` reads one region, the 270° annular sector, which the
//! keel's arc leaves whole; with both ends closed, the split refuses.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::bores::halves_at_rest;
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::splitting::plane_section;
use topo::{
    Body, BooleanResult, Cell, CensusContact, ContactRecords, SplitPart, ValidationError, subtract,
    transform_rigid, validate_geometric, validate_pseudomanifold,
};

fn tol() -> Tol {
    Tol::witness()
}

/// The annulus less the V, its tip `s·ε` above `y = 1`, the V turned
/// `turn` about `y`.
fn keeled(s: f64, turn: f64) -> Body<f64> {
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    let ring = revolved_about_y(
        loop_of(&[(0.5, 0.0), (3.0, 0.0), (3.0, 2.0), (0.5, 2.0)]),
        Revolution::Partial(1.5 * PI),
        tol(),
    );
    let tip = 1.0 + s * tol().eps();
    let v = revolved_about_y(
        loop_of(&[(1.7, 2.5), (2.0, tip), (2.3, 2.5)]),
        Revolution::Partial(150f64.to_radians()),
        tol(),
    );
    let turn = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), turn.to_radians());
    let v = transform_rigid(&v, &geom_core::test_support::rigid(&turn, tol())).unwrap();
    match subtract(
        &finished("the annulus", ring, tol()),
        &finished("the V", v, tol()),
        tol(),
    ) {
        Ok(BooleanResult::Body(b)) => b.body.into_body(),
        other => panic!("the annulus less the V: {other:?}"),
    }
}

#[test]
fn a_curved_keel_in_the_plane_splits_sound_and_sections_with_no_spur() {
    // Pinned red at 1e-6: with the tip 0.6 ε off the plane the halves
    // hold 5.2e-7 less than the body, where the row wants them to keep
    // its volume to 1e-9 of it
    // (`work/onedoor/a-planar-faces-volume-term-reads-its-unweighted-mean-vertex-so-in-band-vertices-lever-over-the-face.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &[1e-6],
        "the curved keel in the plane",
        &[
            "the V turned -20°, its tip 0.6 ε off the plane, the plane's normal 1 y",
            "the halves hold 40.32583257",
            "the body 40.32583309",
        ],
        a_curved_keel_in_the_plane_splits_sound_and_sections_with_no_spur_row,
    );
}

/// The row [`a_curved_keel_in_the_plane_splits_sound_and_sections_with_no_spur`]
/// runs, under its pin.
fn a_curved_keel_in_the_plane_splits_sound_and_sections_with_no_spur_row() {
    let eps = tol().eps();
    // The 270° sector of the annulus between radii 0.5 and 3.
    let section = 0.75 * PI * (3.0f64.powi(2) - 0.5f64.powi(2));
    for turn in [-20.0, 160.0, -160.0] {
        for s in [0.0, 0.6, -0.6, 0.9, -0.9] {
            let what = format!("the V turned {turn}°, its tip {s} ε off the plane");
            let body = topo::test_support::finished("body", keeled(s, turn), tol());
            let whole = topo::test_support::pinned_volume("the measured body", &body, tol()).volume;
            for up in [1.0, -1.0] {
                let what = format!("{what}, the plane's normal {up} y");
                let plane = topo::test_support::split_plane(
                    Point3::new(0.0, 1.0, 0.0),
                    Vec3::new(0.0, up, 0.0),
                    tol(),
                );
                let halves = halves_at_rest(&what, &body, &plane);
                let sum: f64 = halves
                    .iter()
                    .map(|h| {
                        topo::test_support::pinned_volume(
                            "the measured body",
                            &topo::test_support::finished(
                                "the measured body",
                                topo::Body::clone(h),
                                tol(),
                            ),
                            tol(),
                        )
                        .volume
                    })
                    .sum();
                assert!(
                    (sum - whole).abs() < 1e-9 * whole,
                    "{what}: the halves hold {sum}, the body {whole}"
                );
                let cut = plane_section(
                    &finished("the body", topo::Body::clone(&body.clone()), tol()),
                    &plane,
                    tol(),
                )
                .unwrap_or_else(|e| panic!("{what}: the section refused: {e:?}"));
                let [region] = cut.regions.as_slice() else {
                    panic!("{what}: {} regions, not one", cut.regions.len());
                };
                assert!(
                    (region.area() - section).abs() < 1e-9 * section + eps,
                    "{what}: section area {}, closed form {section}",
                    region.area()
                );
                let points = region.outline.points();
                // Two corners closer than the escalation distance are one.
                let near = eps * tol().k();
                let repeated = (0..points.len())
                    .any(|i| (i + 1..points.len()).any(|j| points[i].distance(points[j]) <= near));
                // The sector's four, and the keel's open end on the
                // annulus's end face.
                assert!(
                    points.len() == 5 && !repeated,
                    "{what}: the outline {points:?}, not 5 distinct corners"
                );
            }
        }
    }
}

/// The records tier 3′ names on `body` under `held`, each the contact it
/// reports unrecorded, added to `held`; `None` where it finds anything
/// else, or nothing unrecorded.
fn completed(body: &Body<f64>, held: &ContactRecords) -> Option<ContactRecords> {
    let Err(found) = validate_pseudomanifold(body, held, tol()) else {
        return None;
    };
    let mut pairs = Vec::new();
    for e in &found {
        let ValidationError::UnrecordedContact { contact, .. } = e else {
            return None;
        };
        pairs.push(match *contact {
            CensusContact::EdgeEdgeOverlap { a, b } | CensusContact::EdgeEdgeCross { a, b, .. } => {
                (Cell::Edge(a), Cell::Edge(b))
            }
            CensusContact::VertexOnEdge { vertex, edge } => {
                (Cell::Vertex(vertex), Cell::Edge(edge))
            }
            CensusContact::VertexVertex { a, b } => (Cell::Vertex(a), Cell::Vertex(b)),
            _ => return None,
        });
    }
    let mut all = held.clone();
    all.extend(
        topo::test_support::records(body, pairs)
            .rows()
            .iter()
            .cloned(),
    );
    Some(all)
}

/// Whether `found` is `CoincidentWedgesOverlap` alone.
fn wedges_overlap(found: &Result<(), Vec<ValidationError>>) -> bool {
    found.as_ref().is_err_and(|es| {
        !es.is_empty()
            && es
                .iter()
                .all(|e| matches!(e, ValidationError::CoincidentWedgesOverlap { .. }))
    })
}

/// **The keel's two coincident arcs are read by their sides, right side
/// and wrong.** Each slit half of the split above carries the keel as
/// two arcs of one circle, its slit's two lips. The poses: the V turned
/// −20°, 160°, −160°, −60° and 130°, its tip on the plane; turned −20°
/// with its tip `0.6 ε` either side of it; and turned −20° and 160° with
/// the body turned over about `x`, split at `y = −1`; each split with the
/// plane's normal either way up, eighteen slit halves.
///
/// - **Right side.** The half passes tier 3, which leaves the lips' tie
///   to the census because their two wedges read disjoint, and tier 3′
///   with every contact it names recorded.
/// - **Wrong side.** The half turned inside out, as a cavity in a brick.
///   Each arc then bounds the turn less its own wedge, so the two wedges
///   overlap. Grafted reversed, tier 3 refuses it on the lips' tie with
///   the census's own `CoincidentWedgesOverlap`, as main refused the tie
///   for want of a reading. `subtract(brick, half)` refuses the half
///   before reverting it, `Revert { CoincidentArcs }`, as it refuses the
///   line keel's `CoincidentEdges`.
///
/// The shared-rim union
/// (`a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`)
/// is a right side whose record is missing. Red if tier 3 passes a
/// coincident curved tie without reading its sides, reads the right
/// side's lips as overlapping, or `∖` reverts coincident arcs.
#[test]
fn a_curved_keels_lips_are_read_by_their_sides_right_side_and_wrong() {
    let flip = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI);
    let mut slits = 0;
    for (s, turn, over) in [
        (0.0, -20.0, false),
        (0.0, 160.0, false),
        (0.0, -160.0, false),
        (0.0, -60.0, false),
        (0.0, 130.0, false),
        (0.6, -20.0, false),
        (-0.6, -20.0, false),
        (0.0, -20.0, true),
        (0.0, 160.0, true),
    ] {
        let mut keel = keeled(s, turn);
        if over {
            keel = transform_rigid(&keel, &geom_core::test_support::rigid(&flip, tol())).unwrap();
        }
        let y = if over { -1.0 } else { 1.0 };
        let body = finished("body", keel, tol());
        for up in [1.0, -1.0] {
            let what = format!(
                "the V turned {turn}°, its tip {s} ε off the plane, turned over {over}, the \
                 plane's normal {up} y"
            );
            let plane = topo::test_support::split_plane(
                Point3::new(0.0, y, 0.0),
                Vec3::new(0.0, up, 0.0),
                tol(),
            );
            let split = topo::split(&body, &plane, tol())
                .unwrap_or_else(|e| panic!("{what}: the split refused {e:?}"));
            for (side, part) in [("below", split.below), ("above", split.above)] {
                let SplitPart::Body(half) = part else {
                    continue;
                };
                let half = half.into_body();
                let what = format!("{what}, the half {side}");
                let none = ContactRecords::default();
                let overlaps = validate_pseudomanifold(&half, &none, tol()).is_err_and(|es| {
                    es.iter().any(|e| {
                        matches!(
                            e,
                            ValidationError::UnrecordedContact {
                                contact: CensusContact::EdgeEdgeOverlap { .. },
                                ..
                            }
                        )
                    })
                });
                if !overlaps {
                    continue;
                }
                slits += 1;
                assert_eq!(validate_geometric(&half, tol()), Ok(()), "{what}: tier 3");
                let records = completed(&half, &none)
                    .unwrap_or_else(|| panic!("{what}: tier 3′ finds more than contacts"));
                assert_eq!(
                    validate_pseudomanifold(&half, &records, tol()),
                    Ok(()),
                    "{what}: the right side, its records complete"
                );
                let lo = if over { (-3.0, 1.0) } else { (-1.0, 3.0) };
                let host = sweep::test_support::brick::<f64>((-4.0, 4.0), lo, (-4.0, 4.0), tol());
                let (solid, _) = host.solids().next().expect("the brick's solid");
                let grafted = topo::test_support::grafted_reverted_unrefused(&host, solid, &half);
                let tier3 = validate_geometric(&grafted, tol());
                assert!(wedges_overlap(&tier3), "{what}: grafted, tier 3 {tier3:?}");
                let cut = subtract(
                    &finished("the brick", host.clone(), tol()),
                    &finished("the half", half.clone(), tol()),
                    tol(),
                );
                assert!(
                    matches!(
                        cut,
                        Err(topo::BooleanError::Revert {
                            source: topo::RevertError::CoincidentArcs { .. },
                            ..
                        })
                    ),
                    "{what}: ∖ {:?}",
                    cut.map(drop)
                );
            }
        }
    }
    assert_eq!(slits, 18, "a slit half at every pose");
}

/// **A curved keel closed at both ends refuses, as a construction gap.**
/// The V turned 60° about `y`, so its 150° lies inside the annulus's
/// 270° and the material above `y = 1` joins round both ends of its
/// keel. The ring that side would carry is two coincident arcs, which no
/// contact record backs and tier 3′ refuses, so the split refuses the
/// trace instead of shipping it
/// (`work/heldrecords/a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs.md`):
/// either way up, with the V's tip on the plane and `0.6 ε` either side.
#[test]
fn a_curved_keel_closed_at_both_ends_refuses_as_a_construction_gap() {
    for s in [0.0, 0.6, -0.6] {
        let body = finished("the body", keeled(s, 60.0), tol());
        for up in [1.0, -1.0] {
            let what = format!("the V's tip {s} ε off the plane, the plane's normal {up} y");
            let plane = topo::test_support::split_plane(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, up, 0.0),
                tol(),
            );
            match topo::split(&body, &plane, tol()) {
                Err(topo::SplitError::Join(topo::JoinError::CurvedSlitTrace { .. })) => {}
                other => panic!(
                    "{what}: {:?}, not the curved slit trace's refusal",
                    other.map(drop)
                ),
            }
        }
    }
}

/// The full-revolution twin of [`keeled`]: the whole annulus less the
/// whole V, so the keel is one closed circle of radius 2 in `y = 1`.
fn keeled_round(s: f64) -> Body<f64> {
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    let ring = revolved_about_y(
        loop_of(&[(0.5, 0.0), (3.0, 0.0), (3.0, 2.0), (0.5, 2.0)]),
        Revolution::Full,
        tol(),
    );
    let tip = 1.0 + s * tol().eps();
    let v = revolved_about_y(
        loop_of(&[(1.7, 2.5), (2.0, tip), (2.3, 2.5)]),
        Revolution::Full,
        tol(),
    );
    match subtract(
        &finished("the annulus", ring, tol()),
        &finished("the V", v, tol()),
        tol(),
    ) {
        Ok(BooleanResult::Body(b)) => b.body.into_body(),
        other => panic!("the annulus less the V: {other:?}"),
    }
}

/// **A round keel splits sound, and its section reads the side it is
/// read from.** The [`keeled_round`] body, its tip on `y = 1` and `0.6 ε`
/// either side, split by that plane either way up. The halves keep the
/// body's volume.
///
/// - **Read from below the keel** (the plane's normal `+y`, the side
///   whose material runs on under the circle): one annulus, `0.5..3`.
///   That side's two section loops at the circle are its one edge walked
///   both ways and bound no area (`section::closed_keels`), as the finish
///   merges that half's section into one face. *Breaks if* the reading
///   keeps the two loops, which reads the two annuli either side of the
///   circle.
/// - **Read from the V's side** (normal `−y`): that side is two pieces
///   touching along the circle, and the section reads them as they are
///   built, the two annuli `0.5..2` and `2..3`, by `plane_section`'s
///   contract: it reads the reading side's section faces, and takes out
///   only the slits where a piece touches itself (`drop_slits`), which
///   two pieces touching each other are not.
#[test]
fn a_round_keel_in_the_plane_reads_the_side_it_is_read_from() {
    // Pinned red at 1e-6, read from the V's side alone: with the tip
    // 0.6 ε off the plane each piece's boundary is its wall's trace on the
    // plane, 0.2 × 0.6 ε off the keel, so the two regions overlap and each
    // reads 1.5e-6 over its annulus, where the row holds them to 1e-8
    // (`work/onehome/the-v-sides-keel-regions-read-their-walls-plane-traces-off-the-keel.md`).
    test_utils::pinned_red::row(
        tol().eps(),
        &[1e-6],
        "the round keel in the plane",
        &[
            "the V's tip 0.6 ε off the plane, the plane's normal -1 y",
            "the section's regions hold [11.78097395",
            "15.70796477",
        ],
        a_round_keel_in_the_plane_reads_the_side_it_is_read_from_row,
    );
}

/// The row [`a_round_keel_in_the_plane_reads_the_side_it_is_read_from`]
/// runs, under its pin.
fn a_round_keel_in_the_plane_reads_the_side_it_is_read_from_row() {
    // Read from under the keel first, at every tip, then from the V's
    // side: the pin at 1e-6 is the V's side's alone.
    for up in [1.0, -1.0] {
        for s in [0.0, 0.6, -0.6] {
            let body = keeled_round(s);
            let whole = topo::test_support::pinned_volume(
                "the measured body",
                &finished("the body", body.clone(), tol()),
                tol(),
            )
            .volume;
            let what = format!("the V's tip {s} ε off the plane, the plane's normal {up} y");
            let plane = topo::test_support::split_plane(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, up, 0.0),
                tol(),
            );
            let sum: f64 = halves_at_rest(&what, &body, &plane)
                .iter()
                .map(|h| {
                    topo::test_support::pinned_volume(
                        "the measured body",
                        &finished("the measured body", h.clone(), tol()),
                        tol(),
                    )
                    .volume
                })
                .sum();
            assert!(
                (sum - whole).abs() < 1e-9 * whole,
                "{what}: the halves hold {sum}, the body {whole}"
            );
            let cut = plane_section(&finished("the body", body.clone(), tol()), &plane, tol())
                .unwrap_or_else(|e| panic!("{what}: the section refused: {e:?}"));
            let mut areas: Vec<f64> = cut.regions.iter().map(|r| r.area()).collect();
            areas.sort_by(f64::total_cmp);
            let want: &[f64] = if up > 0.0 {
                &[PI * (9.0 - 0.25)]
            } else {
                &[PI * (4.0 - 0.25), PI * (9.0 - 4.0)]
            };
            assert!(
                areas.len() == want.len()
                    && areas.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-8)
                    && cut.regions.iter().all(|r| r.holes.len() == 1),
                "{what}: the section's regions hold {areas:?}, not {want:?}"
            );
        }
    }
}
