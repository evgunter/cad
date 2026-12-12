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
//! leave their shared ends along one ray and curve alike: tier 3 refuses
//! the tie (`TiedVertexUnread { CurveAlike }`), so the split refuses at
//! its finish, whatever records it makes of the arcs.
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

/// **Split by the keel's plane, the keel refuses at its tie; its section
/// has no spur** (module docs): the V turned −20°, 160° and −160°, its
/// tip on the plane, `0.6 ε` and `0.9 ε` either side of it, the plane's
/// normal either way up. Each split refuses `ResultNotAtRest` with the
/// keel's lips' ties alone ([`refuses_at_its_tie`]), and `plane_section`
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
                refuses_at_its_tie(&what, &body, &plane);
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

/// **The keel's two coincident arcs tie at higher order, so the split
/// refuses at its finish.** Split by the keel's plane, the side that
/// carries the keel holds it as two arcs of one circle, its slit's two
/// lips, which leave each of their shared ends along one ray and curve
/// alike: tier 3 refuses the tie `TiedVertexUnread { CurveAlike }` and
/// the split refuses `ResultNotAtRest` with it, nothing else
/// (`work/heldrecords/a-curved-slit-fails-tier-3-prime-on-its-two-coincident-arcs.md`
/// owes the slit its records). The poses: the V turned −20°, 160°, −160°,
/// −60° and 130°, its tip on the plane; turned −20° with its tip `0.6 ε`
/// either side of it; and turned −20° and 160° with the body turned over
/// about `x`, split at `y = −1`; each with the plane's normal either way
/// up, eighteen splits.
///
/// No half finishes, so neither its reversal nor `∖` can take it: the
/// refusal of coincident arcs before `∖` reverts, and tier 3′'s reading
/// of their sides, are pinned on an untied pair instead
/// (`a_cylinder_and_an_annulus_pinched_along_one_circle`). The shared-rim
/// union
/// (`a_closed_conic_in_the_partners_face::a_hole_sharing_the_rim_along_an_arc_then_leaving_it_tangent`)
/// refuses at its tie alike. Red if tier 3 passes a coincident curved tie.
#[test]
fn a_curved_keels_lips_tie_at_higher_order_and_the_split_refuses() {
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
            let got = topo::split(&body, &plane, tol()).map(drop);
            assert!(
                matches!(
                    &got,
                    Err(topo::SplitError::Finish(topo::SplitFinishError::ResultNotAtRest {
                        findings,
                        ..
                    })) if findings.as_slice().iter().all(|e| matches!(
                        e,
                        ValidationError::TiedVertexUnread {
                            cause: topo::TieRefused::CurveAlike,
                            ..
                        }
                    ))
                ),
                "{what}: {got:?}"
            );
        }
    }
}

/// **A split refuses with the keel's tie alone**: `body` split by
/// `plane` refuses `ResultNotAtRest` whose every finding is a tie of two
/// edges that curve alike, `TiedVertexUnread { CurveAlike }`. *Breaks
/// if* tier 3 passes a coincident curved tie, or the split refuses
/// anything else first.
fn refuses_at_its_tie(what: &str, body: &topo::AtRestBody<f64>, plane: &topo::SplitPlane<f64>) {
    let got = topo::split(body, plane, tol()).map(drop);
    assert!(
        matches!(
            &got,
            Err(topo::SplitError::Finish(topo::SplitFinishError::ResultNotAtRest {
                findings,
                ..
            })) if !findings.as_slice().is_empty()
                && findings.as_slice().iter().all(|e| matches!(
                    e,
                    ValidationError::TiedVertexUnread {
                        cause: topo::TieRefused::CurveAlike,
                        ..
                    }
                ))
        ),
        "{what}: {got:?}"
    );
}

/// **A curved keel closed at both ends refuses at its ring's ties.** The
/// V turned 60° about `y` lies inside the annulus's 270°, so the material
/// on the walls' side of `y = 1` joins round both ends of its keel and
/// would carry it as a zero-area ring of two coincident arcs, tied at
/// both ends and curving alike: either way up, with the V's tip on the
/// plane and `0.6 ε` either side, the split refuses at its tie
/// ([`refuses_at_its_tie`]), as the open keel's lips do
/// ([`a_curved_keels_lips_tie_at_higher_order_and_the_split_refuses`]).
#[test]
fn a_curved_keel_closed_at_both_ends_refuses_at_its_rings_ties() {
    for s in [0.0, 0.6, -0.6] {
        let body = finished("the body", keeled(s, 60.0), tol());
        for up in [1.0, -1.0] {
            let plane = topo::test_support::split_plane(
                Point3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, up, 0.0),
                tol(),
            );
            refuses_at_its_tie(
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
