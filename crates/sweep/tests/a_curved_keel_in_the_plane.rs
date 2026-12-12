//! **A curved keel lying in the plane splits sound and sections with no
//! spur.** A 270° partial revolve of the annulus `0.5..3 × 0..2` about
//! `y`, less a 150° partial revolve of a V whose tip lies at `y = 1` (to
//! within `0.9 ε`), turned about `y`. The keel is a circular arc of
//! radius 2 in the plane `y = 1`. Turned so that one end of the keel
//! opens through the annulus's end face, the material above the plane
//! runs round its closed end; turned so that both ends close inside the
//! annulus, it runs round both. With one end open, `plane_section` reads
//! one region, the 270° annular sector, which the keel's arc leaves
//! whole. Split by that plane either way up, the side round the keel
//! holds it as two coincident arcs, a slit or a zero-area ring, which
//! leave their shared ends along one circle: a coincidence, not a tie.
//! Tier 3 hands the pair to the side's gate, and the split's edge–edge
//! record of the two arcs backs it there, so the side finishes at tier 3′
//! with the arcs' sides read; the same side handed no record refuses
//! `UnrecordedContact`, and grafted reversed as a cavity, its record
//! carried, refuses its overlapping wedges.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::bores::halves_at_rest;
use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::splitting::plane_section;
use topo::{Body, BooleanResult, ValidationError, subtract, transform_rigid};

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

/// **Split by the keel's plane, the keel's lips are recorded; its section
/// has no spur** (module docs): the V turned −20°, 160° and −160°, its
/// tip on the plane, `0.6 ε` and `0.9 ε` either side of it, the plane's
/// normal either way up. Each split finishes, the side round the keel
/// holding its lips' record ([`lips_recorded`]), and `plane_section`
/// reads one region, the 270° annular sector, with the keel's open end
/// its one corner past the sector's four.
#[test]
fn a_curved_keel_in_the_plane_splits_sound_and_sections_with_no_spur() {
    let eps = tol().eps();
    // The 270° sector of the annulus between radii 0.5 and 3.
    let section = 0.75 * PI * (3.0f64.powi(2) - 0.5f64.powi(2));
    for turn in [-20.0, 160.0, -160.0] {
        for s in [0.0, 0.6, -0.6, 0.9, -0.9] {
            let what = format!("the V turned {turn}°, its tip {s} ε off the plane");
            let body = topo::test_support::finished("body", keeled(s, turn), tol());
            for up in [1.0, -1.0] {
                let what = format!("{what}, the plane's normal {up} y");
                let plane = topo::test_support::split_plane(
                    Point3::new(0.0, 1.0, 0.0),
                    Vec3::new(0.0, up, 0.0),
                    tol(),
                );
                lips_recorded(&what, &body, &plane);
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

/// **The keel's two coincident arcs are a coincidence the split records
/// and its gate reads.** Split by the keel's plane, the side that
/// carries the keel holds it as two arcs of one circle, its slit's two
/// lips, which leave each of their shared ends along one circle: tier 3
/// hands the pair on, and the side finishes at tier 3′ on the split's
/// edge–edge record of it, as [`lips_recorded`] reads. The poses: the V
/// turned −20°, 160°, −160°, −60° and 130°, its tip on the plane; turned
/// −20° with its tip `0.6 ε` either side of it; and turned −20° and 160°
/// with the body turned over about `x`, split at `y = −1`; each with the
/// plane's normal either way up, eighteen splits.
#[test]
fn a_curved_keels_lips_are_a_coincidence_the_split_records_and_its_gate_reads() {
    let flip = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), PI);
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
            lips_recorded(&what, &body, &plane);
        }
    }
}

/// **A split records the keel's lips, and its gate reads them**: `body`
/// split by `plane` finishes, one side holding one record, the edge–edge
/// pair of the keel's two arcs citing the keel's one `SplitOn` row, and
/// finishing at tier 3′ on it; that side
/// handed no record refuses `UnrecordedContact { EdgeEdgeOverlap }`
/// naming the pair alone. The side it returns is that one. *Breaks if*
/// tier 3 refuses the coincidence, or passes it to a gate that reads
/// shared bounds as its record.
fn lips_recorded(
    what: &str,
    body: &topo::AtRestBody<f64>,
    plane: &topo::SplitPlane<f64>,
) -> topo::AtRestBody<f64> {
    let cut =
        topo::split(body, plane, tol()).unwrap_or_else(|e| panic!("{what}: the split: {e:?}"));
    let rows = cut.coincidences;
    let mut held = [cut.above, cut.below]
        .into_iter()
        .filter_map(|side| match side {
            topo::SplitPart::Body(b) if !topo::FinishedBody::records(&b).is_empty() => Some(b),
            _ => None,
        });
    let (Some(lips), None) = (held.next(), held.next()) else {
        panic!("{what}: not one side holding the keel's record");
    };
    let [row] = topo::FinishedBody::records(&lips).rows() else {
        panic!(
            "{what}: the side holds {:?}",
            topo::FinishedBody::records(&lips)
        );
    };
    let topo::ContactKind::EdgeEdge(a, b) = row.kind() else {
        panic!("{what}: the side's record is {row:?}, not an edge pair");
    };
    let split_on: Vec<_> = row
        .cites
        .iter()
        .filter_map(|c| match c {
            topo::Backing::Decided(k) => Some(rows[k as usize].site),
            topo::Backing::Carried { .. } => None,
        })
        .collect();
    assert!(
        matches!(split_on.as_slice(), [topo::DecisionSite::SplitOn]),
        "{what}: the record cites the keel's one `SplitOn` row, not {split_on:?}"
    );
    assert_eq!(lips.bar(), topo::Bar::Tier3Prime, "{what}: the side's bar");
    let bare = topo::finish(topo::Built::of(lips.clone().into_body()), tol()).map(drop);
    assert!(
        matches!(
            &bare,
            Err(findings) if findings.len() == 1 && findings.iter().all(|f| matches!(
                f,
                ValidationError::UnrecordedContact {
                    contact: topo::CensusContact::EdgeEdgeOverlap { a: x, b: y },
                    ..
                } if [*x, *y] == [a, b] || [*x, *y] == [b, a]
            ))
        ),
        "{what}: the side handed no record: {bare:?}"
    );
    lips
}

/// **A curved keel closed at both ends records its ring.** The V turned
/// 60° about `y` lies inside the annulus's 270°, so the material on the
/// walls' side of `y = 1` joins round both ends of its keel and carries
/// it as a zero-area ring of two coincident arcs, a coincidence at both
/// ends: either way up, with the V's tip on the plane and `0.6 ε` either
/// side, the split records it and its gate reads it ([`lips_recorded`]),
/// as the open keel's lips
/// ([`a_curved_keels_lips_are_a_coincidence_the_split_records_and_its_gate_reads`]).
#[test]
fn a_curved_keel_closed_at_both_ends_records_its_ring() {
    for s in [0.0, 0.6, -0.6] {
        let body = finished("the body", keeled(s, 60.0), tol());
        for up in [1.0, -1.0] {
            let plane = topo::test_support::split_plane(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, up, 0.0),
                tol(),
            );
            lips_recorded(
                &format!("the V turned 60°, its tip {s} ε off the plane, normal {up} y"),
                &body,
                &plane,
            );
        }
    }
}

/// The full-revolution twin of [`keeled`]: the whole annulus less the
/// whole V, so the keel is one closed circle of radius 2 in `y = 1`.
fn keeled_round(s: f64) -> Body<f64> {
    keeled_whole_v(s, Revolution::Full)
}

/// The 270° annulus less the whole V: the keel is an arc of radius 2 in
/// `y = 1` open at both of the annulus's end faces.
fn keeled_open(s: f64) -> Body<f64> {
    keeled_whole_v(s, Revolution::Partial(1.5 * PI))
}

/// The annulus turned `ring` less the whole V, its tip `s·ε` above
/// `y = 1`.
fn keeled_whole_v(s: f64, ring: Revolution<f64>) -> Body<f64> {
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    let ring = revolved_about_y(
        loop_of(&[(0.5, 0.0), (3.0, 0.0), (3.0, 2.0), (0.5, 2.0)]),
        ring,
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

/// **A curved keel's two copies are recorded on the V's side.** The
/// [`keeled_round`] body (the keel one closed circle), and the 270°
/// annulus less the whole V ([`keeled_open`], the keel an arc open at
/// both of the annulus's end faces), each with its tip on `y = 1` and
/// `0.6 ε` either side, split by that plane either way up. The V's side
/// (the plane's normal `−y` below it, `+y` above it) is two pieces
/// touching along the keel, each holding its own curved edge there; the
/// split records the pair, one edge–edge record, citing the keel's
/// `SplitOn` row. Tier 3′ against the side's records then finds no
/// unrecorded contact: what it still finds is the census's cross-solid
/// curved reading alone, `CensusUndecidable { MayOverlap }` between the
/// two pieces' curved faces
/// (`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
/// With the side's records withheld, tier 3′ finds the pair as
/// `UnrecordedContact { EdgeEdgeOverlap }`, so the record is what clears
/// it. The side under the keel holds no record and passes tier 3′.
///
/// Red where the split records no pair: tier 3′ on the V's side's records
/// finds `UnrecordedContact { EdgeEdgeOverlap }` on the keel.
#[test]
fn a_curved_keels_two_copies_are_recorded_on_the_vs_side() {
    for (keel, s, body) in [0.0, 0.6, -0.6]
        .into_iter()
        .flat_map(|s| [("round", s, keeled_round(s)), ("open", s, keeled_open(s))])
    {
        let body = finished("the body", body, tol());
        for up in [1.0, -1.0] {
            let what = format!(
                "the {keel} keel, the V's tip {s} ε off the plane, the plane's normal {up} y"
            );
            let plane = topo::test_support::split_plane(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, up, 0.0),
                tol(),
            );
            let cut = topo::split(&body, &plane, tol())
                .unwrap_or_else(|e| panic!("{what}: the split refused: {e:?}"));
            let (v_side, under) = if up > 0.0 {
                (cut.above, cut.below)
            } else {
                (cut.below, cut.above)
            };
            let (topo::SplitPart::Body(v_side), topo::SplitPart::Body(under)) = (v_side, under)
            else {
                panic!("{what}: a side is empty");
            };
            let records = topo::FinishedBody::records(&v_side);
            let findings = topo::validate_pseudomanifold(&v_side, records, tol())
                .expect_err("the census reads the two pieces' curved faces as undecidable");
            assert!(
                findings.iter().all(|f| matches!(
                    f,
                    ValidationError::CensusUndecidable {
                        reason: topo::Undecidable::MayOverlap,
                        ..
                    }
                )),
                "{what}: the V's side's tier 3′ on its records finds more than the census's \
                 curved reading: {findings:?}"
            );
            let bare =
                topo::validate_pseudomanifold(&v_side, &topo::ContactRecords::default(), tol());
            assert!(
                bare.as_ref().is_err_and(|f| f.iter().any(|f| matches!(
                    f,
                    ValidationError::UnrecordedContact {
                        contact: topo::CensusContact::EdgeEdgeOverlap { .. },
                        ..
                    }
                ))),
                "{what}: the V's side's tier 3′ with its records withheld finds no unrecorded \
                 edge pair: {bare:?}"
            );
            assert!(
                matches!(
                    records.rows(),
                    [r] if matches!(r.kind(), topo::ContactKind::EdgeEdge(..))
                ),
                "{what}: the V's side records {records:?}, not the keel's one edge pair"
            );
            assert!(
                topo::FinishedBody::records(&under).is_empty(),
                "{what}: the side under the keel records {:?}",
                topo::FinishedBody::records(&under)
            );
            assert_eq!(
                topo::validate_pseudomanifold(&under, topo::FinishedBody::records(&under), tol()),
                Ok(()),
                "{what}: the side under the keel"
            );
        }
    }
}

/// **The keel's side grafted reversed refuses its wedges at the gate.**
/// The side round the open keel ([`lips_recorded`], the V turned −20°,
/// its tip on the plane, normal `+y`) grafted into a box as a cavity,
/// each face's side reversed and no sheet re-paired, so each lip bounds
/// the whole turn less its own wedge and the two overlap. Handed the
/// keel's record re-keyed to the graft, the gate's confirmation reads
/// the arcs' wedges and refuses `CoincidentWedgesOverlap` naming them
/// alone; handed none, it refuses the pair unrecorded. *Breaks if* the
/// gate reads no sides of a recorded curved overlap, or tier 3 refuses
/// the pair before the gate reads it.
#[test]
fn the_keels_side_grafted_reversed_refuses_its_wedges_at_the_gate() {
    let what = "the V turned -20°, its side grafted reversed";
    let body = finished("body", keeled(0.0, -20.0), tol());
    let plane = topo::test_support::split_plane(
        Point3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        tol(),
    );
    let lips = lips_recorded(what, &body, &plane);
    let host = topo::test_support::meeting::posed_box(
        what,
        [(-4.0, 4.0), (0.0, 3.0), (-4.0, 4.0)],
        &topo::test_support::meeting::Pose::rest(),
        tol(),
    )
    .into_body();
    let (solid, _) = host.solids().next().unwrap();
    let grafted = topo::test_support::grafted_reverted_unrefused(&host, solid, &lips);
    let arcs: Vec<_> = grafted
        .edges()
        .map(|(k, _)| k)
        .filter(|&k| {
            let (v0, v1) = grafted.edge_vertices(k).unwrap();
            let near_keel = |v| {
                let p = *grafted
                    .get_point(grafted.get_vertex(v).unwrap().point)
                    .unwrap();
                ((p.x * p.x + p.z * p.z).sqrt() - 2.0).abs() < 1e-9 && (p.y - 1.0).abs() < 1e-9
            };
            v0 != v1
                && near_keel(v0)
                && near_keel(v1)
                && !matches!(
                    grafted.edge(k).unwrap().certified().map(|c| c.carrier()),
                    Some(geom::Curve3::Line(_))
                )
        })
        .collect();
    let [a, b] = arcs[..] else {
        panic!("{what}: the keel is two arcs: {arcs:?}");
    };
    let records =
        topo::test_support::records(&grafted, [(topo::Cell::Edge(a), topo::Cell::Edge(b))]);
    let named = |x: topo::EdgeKey, y: topo::EdgeKey| [x, y] == [a, b] || [x, y] == [b, a];
    let recorded =
        topo::finish(topo::Built::of(grafted.clone()).recording(records), tol()).map(drop);
    assert!(
        matches!(
            &recorded,
            Err(f) if matches!(
                f.as_slice(),
                [ValidationError::CoincidentWedgesOverlap { edges: [x, y], .. }] if named(*x, *y)
            )
        ),
        "{what}, recorded: {recorded:?}"
    );
    let bare = topo::finish(topo::Built::of(grafted), tol()).map(drop);
    assert!(
        matches!(
            &bare,
            Err(f) if matches!(
                f.as_slice(),
                [ValidationError::UnrecordedContact {
                    contact: topo::CensusContact::EdgeEdgeOverlap { a: x, b: y },
                    ..
                }] if named(*x, *y)
            )
        ),
        "{what}, unrecorded: {bare:?}"
    );
}

/// R2 review probes of PR 8844 (not part of the PR).
mod r2_probes {
    use super::*;

    fn lips() -> topo::AtRestBody<f64> {
        let body = finished("body", keeled(0.0, -20.0), tol());
        let plane = topo::test_support::split_plane(
            Point3::new(0.0, 1.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            tol(),
        );
        lips_recorded("r2", &body, &plane)
    }

    /// Claim 1: the tier-3-only door on the keel's side, no record in
    /// sight; and claim 4e: the census names the pair.
    #[test]
    fn r2_the_tier_3_only_door_on_an_unrecorded_curved_coincidence() {
        let lips = lips().into_body();
        let tier3 = topo::validate_geometric(&lips, tol());
        println!("[r2] curved lips, validate_geometric: {tier3:?}");
        let census = topo::validate_pseudomanifold(&lips, &topo::ContactRecords::default(), tol());
        println!("[r2] curved lips, census with no record: {census:?}");
    }

    /// Claim 5: a curved wrong-side pair beside a confirmed record.
    #[test]
    fn r2_a_curved_wrong_side_pair_beside_a_confirmed_record() {
        use topo::test_support::meeting::{Pose, posed_box};
        let what = "r2 curved bar";
        let lips = lips();
        let q1 = posed_box(what, [(-4.0, 4.0), (0.0, 3.0), (-4.0, 4.0)], &Pose::rest(), tol());
        let q3 = posed_box(what, [(-6.0, -4.0), (-2.0, 0.0), (-4.0, 3.5)], &Pose::rest(), tol());
        let BooleanResult::Body(pinch) = topo::union(&q1, &q3, tol()).unwrap() else {
            panic!("empty");
        };
        let records = topo::FinishedBody::records(&pinch.body).clone();
        println!("[r2] pinch records: {}", records.len());
        assert!(!records.is_empty());
        let host = pinch.body.into_body();
        let corner = Point3::new(4.0, 3.0, 4.0);
        let solid = host
            .vertices()
            .find(|(_, v)| host.get_point(v.point).unwrap().distance(corner) < 1e-9)
            .and_then(|(v, _)| host.faces_of_vertex(v))
            .and_then(|faces| host.solid_of_face(faces[0]))
            .unwrap();
        let grafted = topo::test_support::grafted_reverted_unrefused(&host, solid, &lips);
        let got = topo::finish(topo::Built::of(grafted).recording(records), tol()).map(|d| d.bar());
        println!("[r2] curved wrong-side pair beside the pinch's records: {got:?}");
        assert!(
            matches!(&got, Err(f) if f.iter().any(|f| matches!(f,
                ValidationError::UnrecordedContact {
                    contact: topo::CensusContact::EdgeEdgeOverlap { .. }, .. }))),
            "{got:?}"
        );
    }
}
