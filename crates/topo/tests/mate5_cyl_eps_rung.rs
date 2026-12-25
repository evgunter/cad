//! **MATE-5 acceptance — issue 943's cylinder residue: the certified
//! everywhere-within-ε overlap enclosure for declared cylinder pairs**
//! (the sanctioned closing shape of
//! `crates/topo/README.md` Q2 + latitude note 2).
//!
//! These rows are about the PREDICATE (the census-consumption rows
//! live with the patch certifier's own in-src rows): they call
//! [`topo::glued_pair_overlap`] directly with Door 1's verdict in
//! hand, on pairs of independently authored cylinder-wall sheets whose
//! descriptions genuinely diverge — different `u_ref`, different
//! origin station, opposed axis directions — so no key is shared
//! and the cylinder enclosure arm is the only authority in play.
//!
//! **ε posture.** As the #1063 suite (`census_g2_carrier.rs`): the
//! SEAT rows are exact at every ε the matrix runs (both descriptions
//! place the shared carrier from the same `f64` literals, so the
//! carrier residues are bit-zeros); the CARRIER-GATE rows ride the
//! band ON PURPOSE and build their disagreements ε-RELATIVE from
//! [`Tol::witness`]`.eps()`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;
use crate::probe_support::wall_sheet;
use topo::construction::Construct;

use geom::Surface;
use geom_core::{Band, Point3, Tol, Vec3};
use topo::construction::FaceSurface;
use topo::test_support::{CylFrame, cyl_wall_sheet, set_sheet_sense};
use topo::{Body, ChartOverlap, ChartRegionError, FaceKey, glued_pair_overlap};

fn band() -> Band {
    let tol = Tol::witness();
    Band::linear(tol).unwrap()
}

/// The A-side sheet of the seat: an arc wall in the canonical frame,
/// world azimuth `[t0, t1]`, world height `[z0, z1]`.
fn sheet_a(t0: f64, t1: f64, z0: f64, z1: f64) -> (Body<f64>, FaceKey) {
    wall_sheet(CylFrame::canonical(1.0), t0, t1, z0, z1)
}

/// The B-side sheet: the SAME world region authored in `frame_b`. The
/// transfer between the charts is `θ_world = 0.7 − u_B`,
/// `z_world = 0.25 − v_B`, so the world window `[t0, t1] × [z0, z1]`
/// is the B-chart window `[0.7 − t1, 0.7 − t0] × [0.25 − z1, 0.25 − z0]`.
fn sheet_b(t0: f64, t1: f64, z0: f64, z1: f64) -> (Body<f64>, FaceKey) {
    wall_sheet(
        CylFrame::opposed(0.7),
        0.7 - t1,
        0.7 - t0,
        0.25 - z1,
        0.25 - z0,
    )
}

/// [`sheet_b`] at a radius that DISAGREES: the B instance of the
/// standard seat whose two descriptions differ in radius by `r - 1`,
/// which is what the rows calling this are about. The window is
/// `sheet_b(0.5, 1.3, 0.3, 0.7)`'s, written through the same chart
/// transfer so there is one spelling of it in this file.
fn sheet_b_at_radius(r: f64) -> (Body<f64>, FaceKey) {
    let (t0, t1, z0, z1) = (0.5, 1.3, 0.3, 0.7);
    wall_sheet(
        CylFrame {
            radius: r,
            ..CylFrame::opposed(0.7)
        },
        0.7 - t1,
        0.7 - t0,
        0.25 - z1,
        0.25 - z0,
    )
}

/// The tilted-frame fixtures mint exact-structural iso chart images
/// only when the authored trig products round to exact zero bits — a
/// bit-structural property of the BUILDER, not of the arm (measured
/// via `r2_probes::r2_diag_mintable_tilts`: reliable below ~1e-7 rad,
/// a lottery above, so ε-relative tilts land here at the coarse ε
/// rows). The arm then refuses `NonPlanarTrim` at extraction —
/// honest, typed, and BEFORE the machinery such a row exercises — so
/// the row states it and stands down (the `m5_pr7_split_meter`
/// typed-fixture-refusal precedent). The parametric gates still ran;
/// only the transfer-row/walk expectations go unexercised at that ε.
fn fixture_minted_outside_inventory(r: &Result<ChartOverlap, ChartRegionError>) -> bool {
    matches!(r, Err(ChartRegionError::NonPlanarTrim { .. }))
}

/// The VERDICT of one call, as the thing a caller may branch on (the
/// `census_g2_carrier` convention: outcomes and refusal ROWS, never
/// margin bits).
fn verdict_class(r: Result<ChartOverlap, ChartRegionError>) -> String {
    match r {
        Ok(ChartOverlap::PositiveArea) => "PositiveArea".into(),
        Ok(ChartOverlap::Empty) => "Empty".into(),
        Err(ChartRegionError::Escalated(d)) => {
            format!(
                "Escalated({})",
                d.predicate.unwrap_or(geom_core::UNNAMED_PREDICATE)
            )
        }
        Err(other) => format!("{other:?}")
            .split([' ', '{', '('])
            .next()
            .unwrap()
            .to_string(),
    }
}

// ---------------------------------------------------------------------
// Red-first: the class's own shape (issue 943's cylinder residue)
// ---------------------------------------------------------------------

/// INVARIANT: a declared cylinder×cylinder pair whose two
/// descriptions genuinely diverge — distinct surface keys, different
/// `u_ref`/origin/axis sign — certifies its overlapping seat through
/// the certified-ε enclosure once Door 1 has verified the carrier.
#[test]
fn a_declared_cylinder_pair_with_divergent_descriptions_certifies() {
    // Overlapping arc seat: A holds azimuth [0.2, 1.6] × z [0.0, 1.0],
    // B holds [0.5, 1.3] × z [0.3, 0.7] of the same world locus.
    let (a, fa) = sheet_a(0.2, 1.6, 0.0, 1.0);
    let (b, fb) = sheet_b(0.5, 1.3, 0.3, 0.7);
    // The structural door still refuses the pair — the enclosure arm
    // is an ADDITION below that rung, never a weakening of it.
    match topo::chart_region_overlap(&a, fa, &b, fb, band()) {
        Err(ChartRegionError::ChartDivergence { .. }) => {}
        other => panic!("the structural rung must still refuse: {other:?}"),
    }
    assert_eq!(
        glued_pair_overlap(
            &a,
            fa,
            &b,
            fb,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band()
        )
        .unwrap(),
        ChartOverlap::PositiveArea,
    );
}

/// INVARIANT (the Refuted direction): a cylinder declaration the
/// geometry refutes — the two trims share the carrier but their
/// axial bands are definitely disjoint — answers `Empty`, which is
/// what the census turns into `StaleContactDeclaration` and the
/// assembly attribution into `Refuted` naming the mate.
#[test]
fn an_axially_disjoint_declared_cylinder_pair_is_definitely_empty() {
    let (a, fa) = sheet_a(0.2, 1.6, 0.0, 0.4);
    let (b, fb) = sheet_b(0.5, 1.3, 0.6, 1.0);
    assert_eq!(
        glued_pair_overlap(
            &a,
            fa,
            &b,
            fb,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band()
        )
        .unwrap(),
        ChartOverlap::Empty,
    );
}

// ---------------------------------------------------------------------
// Frame invariance (the lemma's row, run both ways)
// ---------------------------------------------------------------------

/// INVARIANT (frame invariance, the spec's binding obligation): the
/// verdict is a property of the pair, not of which description is the
/// representative — `overlap(A, B)` and `overlap(B, A)` agree in
/// verdict class on every fixture of the battery. Each fixture also
/// pins its EXPECTED class, so the row cannot be satisfied by both
/// orders refusing for a shared wrong reason (the fix-pass teeth): the
/// certifying fixtures must certify, the empty ones must answer Empty.
#[test]
fn the_verdict_does_not_depend_on_which_description_is_representative() {
    type Sheet = (Body<f64>, FaceKey);
    let cases: Vec<(&str, &str, Sheet, Sheet)> = vec![
        (
            "overlapping arc seat",
            "PositiveArea",
            sheet_a(0.2, 1.6, 0.0, 1.0),
            sheet_b(0.5, 1.3, 0.3, 0.7),
        ),
        (
            "axially disjoint",
            "Empty",
            sheet_a(0.2, 1.6, 0.0, 0.4),
            sheet_b(0.5, 1.3, 0.6, 1.0),
        ),
        (
            "azimuthally disjoint arcs",
            "Empty",
            sheet_a(0.2, 0.9, 0.0, 1.0),
            sheet_b(1.4, 2.0, 0.2, 0.8),
        ),
        (
            "nested arc",
            "PositiveArea",
            sheet_a(0.2, 2.2, 0.0, 1.0),
            sheet_b(0.8, 1.4, 0.3, 0.7),
        ),
    ];
    for (name, expected, (a, fa), (b, fb)) in cases {
        let ab = verdict_class(glued_pair_overlap(
            &a,
            fa,
            &b,
            fb,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band(),
        ));
        let ba = verdict_class(glued_pair_overlap(
            &b,
            fb,
            &a,
            fa,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band(),
        ));
        assert_eq!(ab, expected, "{name}: wrong verdict class");
        assert_eq!(ab, ba, "{name}: the two orders disagree");
        println!("{name}: {ab} (both orders)");
    }
}

// ---------------------------------------------------------------------
// The carrier gates, at the pair's own extent
// ---------------------------------------------------------------------

/// INVARIANT (the extent lever, #1063's `one_tilt_two_extents`
/// pattern, RE-DERIVED at the fix pass): the same axis tilt is
/// absorbed by a pair whose transfer lever `hyp = √(reach² + r²)` is
/// genuinely small — a peg is small in RADIUS as well as height,
/// because the tilt's first-order transfer error `r·θ` is levered by
/// the radius (the review's bilateral finding) — and refused for a
/// pair whose lever reaches metres. Door 1's pinned 1 m arm does not
/// price the pair; the enclosure's own gate does. The absorbed arm
/// asserts the CERTIFIED answer, not merely the absence of one
/// refusal (the fix-pass teeth: the pre-fix spelling was vacuously
/// satisfiable by any other decline).
#[test]
fn one_axis_tilt_two_levers_two_answers() {
    let eps = Tol::witness().eps();
    let tilt = 40.0 * Tol::witness().k() * eps;
    let tilted = |r: f64, u0: f64, u1: f64, z0: f64, z1: f64| {
        wall_sheet(CylFrame::tilted(r, tilt), u0, u1, z0, z1)
    };
    let small =
        |u0: f64, u1: f64, z0: f64, z1: f64| wall_sheet(CylFrame::canonical(1e-3), u0, u1, z0, z1);
    // The PEG: radius 1 mm, wall 1 mm — hyp ≈ 1.4 mm, so the tilt's
    // displacement anywhere on the pair is ≤ ~6e-10 m, inside the
    // band. B's window strictly inside A's, so the geometry DECIDES:
    // the seat CERTIFIES through the tilt.
    let (a_s, fa_s) = small(0.2, 1.4, 0.0, 1e-3);
    let (b_s, fb_s) = tilted(1e-3, 0.4, 1.2, 2e-4, 8e-4);
    let short = glued_pair_overlap(
        &a_s,
        fa_s,
        &b_s,
        fb_s,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    );
    if fixture_minted_outside_inventory(&short) {
        println!("peg fixture minted outside the inventory at this ε — the peg arm stands down");
    } else {
        assert_eq!(
            short.unwrap(),
            ChartOverlap::PositiveArea,
            "a peg absorbs the tilt and the seat certifies",
        );
    }
    // The TABLE: the same tilt at radius 1 m — hyp ≈ 1 m regardless
    // of wall height, the transfer error is ~4e-7 m, and the arm
    // refuses typed. (This is exactly the pre-fix defect fixture: a
    // 1 mm wall on a 1 m cylinder is NOT a peg.)
    let (a_l, fa_l) = sheet_a(0.15, 1.65, 0.0, 1e-3);
    let (b_l, fb_l) = tilted(1.0, 0.2, 1.6, 0.0, 1e-3);
    let long = glued_pair_overlap(
        &a_l,
        fa_l,
        &b_l,
        fb_l,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    );
    match long {
        Err(ChartRegionError::CarrierTilt) => {}
        // The tilt gate runs BEFORE extraction, so an
        // outside-inventory mint cannot mask a missing refusal here —
        // this arm never stands down.
        other => panic!("a metre-lever pair must refuse the same tilt: {other:?}"),
    }
}

/// INVARIANT (the lever's pivot): the peg of
/// [`one_axis_tilt_two_levers_two_answers`], both sheets moved 990 m
/// along `x̂`, still certifies through the tilt. The tilt is pinned at
/// the descriptions' own origins, so its lever is the pair's reach from
/// there, about 1.4 mm wherever the pair stands; read from the world
/// origin it would be most of a kilometre, and the gate would refuse.
/// The pair stands inside the session box: moved a full kilometre, its
/// walls' edges reach a millimetre past it and refuse at certification.
#[test]
fn a_far_peg_levers_its_tilt_from_its_own_origins() {
    let eps = Tol::witness().eps();
    let tilt = 40.0 * Tol::witness().k() * eps;
    let far = Vec3::new(990.0, 0.0, 0.0);
    let moved = |frame: CylFrame| CylFrame {
        origin: frame.origin + far,
        ..frame
    };
    let (a, fa) = wall_sheet(moved(CylFrame::canonical(1e-3)), 0.2, 1.4, 0.0, 1e-3);
    let (b, fb) = wall_sheet(moved(CylFrame::tilted(1e-3, tilt)), 0.4, 1.2, 2e-4, 8e-4);
    let got = glued_pair_overlap(
        &a,
        fa,
        &b,
        fb,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    );
    if fixture_minted_outside_inventory(&got) {
        println!("far peg fixture minted outside the inventory at this ε — standing down");
        return;
    }
    assert_eq!(
        got.unwrap(),
        ChartOverlap::PositiveArea,
        "a peg 990 m out absorbs the tilt as it does at the origin",
    );
}

/// INVARIANT (three-outcome honesty at the gates): a radius
/// disagreement definitely outside the band refuses typed
/// (`CarrierTilt` — the carriers are definitely apart), and one
/// inside the sliver band escalates naming its row, never decides.
#[test]
fn radius_disagreement_is_three_outcome_honest() {
    let eps = Tol::witness().eps();
    let (a, fa) = sheet_a(0.2, 1.6, 0.0, 1.0);
    let (b_far, fb_far) = sheet_b_at_radius(1.0 + 1e-3);
    match glued_pair_overlap(
        &a,
        fa,
        &b_far,
        fb_far,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    ) {
        Err(ChartRegionError::CarrierTilt) => {}
        other => panic!("a definite radius disagreement refuses typed: {other:?}"),
    }
    let (b_sliver, fb_sliver) = sheet_b_at_radius(1.0 + 3.0 * eps);
    match glued_pair_overlap(
        &a,
        fa,
        &b_sliver,
        fb_sliver,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    ) {
        Err(ChartRegionError::Escalated(d)) => {
            assert_eq!(
                d.predicate,
                Some(topo::ChartRegionRead::CylinderRadius.erased())
            );
        }
        other => panic!("an in-band radius disagreement escalates named: {other:?}"),
    }
}

// ---------------------------------------------------------------------
// The declines the enclosure states (issues 1191 / 1435 territory)
// ---------------------------------------------------------------------

/// INVARIANT (the fold serving a wrapping pair): a pair whose windows
/// CAN co-inhabit one period-wide window after the whole-period fold
/// certifies through it — B's window sits a near-period away in raw
/// coordinates and genuinely overlaps A only THROUGH the seam.
#[test]
fn the_fold_windows_a_seam_wrapping_pair_and_certifies() {
    // A holds [0.0, 3.0]; B holds [3.5, 6.5] of the same locus — the
    // spans sum below τ, the fold shifts B̃ a full period down, and
    // the genuine overlap [0, ~0.217] certifies.
    let (a, fa) = sheet_a(0.0, 3.0, 0.0, 1.0);
    let (b, fb) = sheet_b(3.5, 6.5, 0.2, 0.8);
    assert_eq!(
        glued_pair_overlap(
            &a,
            fa,
            &b,
            fb,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band()
        )
        .unwrap(),
        ChartOverlap::PositiveArea,
    );
}

/// INVARIANT (the decline posture, stated): a pair whose folded
/// windows cannot co-inhabit one period-wide branch window declines
/// typed (`SeamBranch`) even though the quotient geometry is
/// decidable — the one-global-fold schedule's disclosed
/// incompleteness (the issue-1435 pattern: a decline on decidable
/// geometry, said out loud rather than sampled around). Issue 1435's
/// own instance has since been closed on the PLANAR side, and this one
/// is untouched by that: branch normalization is what this decline
/// wants, and it is a fold question rather than a candidate one.
#[test]
fn a_pair_no_single_window_serves_declines_typed() {
    // Spans 3.5 + 3.2 > τ: the two arcs overlap at BOTH seam sides of
    // the quotient ([3.3, 3.5] and [0, ~0.217]), so no single
    // period-wide window holds both trims and the walk declines.
    let (a, fa) = sheet_a(0.0, 3.5, 0.0, 1.0);
    let (b, fb) = sheet_b(3.3, 6.5, 0.2, 0.8);
    match glued_pair_overlap(
        &a,
        fa,
        &b,
        fb,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    ) {
        Err(ChartRegionError::SeamBranch { .. }) => {}
        other => panic!("the un-windowable pair declines typed: {other:?}"),
    }
}

/// INVARIANT (Door 1's premise is CONSUMED): a carrier Door 1 read in
/// band has already spent part of the ε budget at Door 1's
/// own rows, so the enclosure tightens its premise budget — the gate
/// rows decide against a half-zero-edge band. Pinned from both sides:
///
/// - a pair whose gate margin sits in `[zero/2, zero)` (a radius
///   disagreement of 0.7·ε here) CERTIFIES on the run's band and
///   ESCALATES on the in-band premise, naming the tightened row;
/// - on a clean seat (margins ≈ 0) the two premises agree — the
///   tightening moves outcomes only near the budget's edge, and only
///   toward escalation (the conservative direction, demonstrated).
#[test]
fn a_bridged_verdict_tightens_the_premise_budget() {
    let eps = Tol::witness().eps();
    // The edge case: |Δr| = 0.7·ε — Zero at the run band, in-band at
    // the halved budget.
    let (a, fa) = sheet_a(0.2, 1.6, 0.0, 1.0);
    let (b, fb) = sheet_b_at_radius(1.0 + 0.7 * eps);
    assert_eq!(
        glued_pair_overlap(
            &a,
            fa,
            &b,
            fb,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band()
        )
        .unwrap(),
        ChartOverlap::PositiveArea,
        "at the run band a 0.7·eps radius residue is Zero and the seat certifies",
    );
    match glued_pair_overlap(
        &a,
        fa,
        &b,
        fb,
        topo::CarrierPremise::InBand(topo::Facing::Opposite),
        band(),
    ) {
        Err(ChartRegionError::Escalated(d)) => {
            assert_eq!(
                d.predicate,
                Some(topo::ChartRegionRead::CylinderRadius.erased())
            );
        }
        other => panic!("the bridged budget must escalate the same pair: {other:?}"),
    }
    // The clean seat: both verdicts agree (the tightening bites only
    // at the edge).
    let (b2, fb2) = sheet_b(0.5, 1.3, 0.3, 0.7);
    let definite = verdict_class(glued_pair_overlap(
        &a,
        fa,
        &b2,
        fb2,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    ));
    let bridged = verdict_class(glued_pair_overlap(
        &a,
        fa,
        &b2,
        fb2,
        topo::CarrierPremise::InBand(topo::Facing::Opposite),
        band(),
    ));
    assert_eq!(definite, bridged);
    assert_eq!(definite, "PositiveArea");
}

// ---------------------------------------------------------------------
// Per-kind honesty: what stays refused, restated per kind
// ---------------------------------------------------------------------

/// `s` charted from another reference direction: the same locus, a
/// description that does not read bit-identical, so no one chart holds
/// both (`chart_region::declared_chart`).
fn recharted(s: &Surface<f64>) -> Surface<f64> {
    let y = geom_core::Vec3::unit_y();
    match s.clone() {
        Surface::Sphere {
            frame: carrier_frame,
            radius,
            ..
        } => {
            let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
            Surface::Sphere {
                frame: geom::Frame::new(center, axis, y),
                radius,
            }
        }
        Surface::Cone {
            frame: carrier_frame,
            slope,
            ..
        } => {
            let (apex, axis) = (carrier_frame.origin(), carrier_frame.axis());
            Surface::Cone {
                frame: geom::Frame::new(apex, axis, y),
                slope,
            }
        }
        Surface::Torus {
            frame: carrier_frame,
            ring,
            ..
        } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (carrier_frame.origin(), carrier_frame.axis());
            Surface::Torus {
                frame: geom::Frame::new(center, axis, y),
                ring: geom::RingTorus::fixture(
                    major_radius,
                    minor_radius,
                    geom_core::Tol::witness(),
                ),
            }
        }
        other => other,
    }
}

/// INVARIANT (kind honesty, the spec's deliverable 6): cross-instance
/// declared SPHERE, CONE and TORUS pairs stay refused exactly as
/// before — `ChartDivergence`, the enclosure arm never engaging — with
/// each kind's residue restated at the refusal site (the sanctioned
/// closing shape stays recorded per kind in `chart_region.rs`).
#[test]
fn sphere_cone_and_torus_cross_instance_pairs_stay_refused() {
    let kinds: Vec<(&str, Surface<f64>)> = vec![
        (
            "sphere",
            Surface::Sphere {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
        ),
        (
            "cone",
            Surface::Cone {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
                slope: geom::ConeSlope::fixture_half_angle(0.5),
            },
        ),
        (
            "torus",
            Surface::Torus {
                frame: geom::Frame::new(Point3::new(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
                ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
            },
        ),
    ];
    for (kind, surface) in kinds {
        // Two independently authored prisms whose interface faces are
        // re-described as one curved locus on two charts — the
        // census_g2_carrier fixture shape, per kind. (One description
        // in both would be one chart by its bits.)
        let a: common::Prism<f64> = common::prism_z(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
            0.0,
            1.0,
            Tol::witness(),
        );
        let b: common::Prism<f64> = common::prism_z(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)],
            1.0,
            2.0,
            Tol::witness(),
        );
        let (mut a_body, mut b_body) = (a.body, b.body);
        // Lifts RechartStrandsDescriptions: two independently authored curved descriptions are the declared pair.
        a_body
            .set_face_surface_unvouched_for_tests(
                a.top_face,
                FaceSurface::New {
                    surface: surface.clone(),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        // Lifts RechartStrandsDescriptions: two independently authored curved descriptions are the declared pair.
        b_body
            .set_face_surface_unvouched_for_tests(
                b.bottom_face,
                FaceSurface::New {
                    surface: recharted(&surface),
                    sense: geom_brep::FaceSense::ALONG,
                },
            )
            .unwrap();
        match glued_pair_overlap(
            &a_body,
            a.top_face,
            &b_body,
            b.bottom_face,
            topo::CarrierPremise::Decided(topo::Facing::Opposite),
            band(),
        ) {
            Err(ChartRegionError::ChartDivergence { .. }) => {}
            other => panic!("a declared {kind} cross-instance pair stays refused: {other:?}"),
        }
    }
}

// ---------------------------------------------------------------------
// The fold at a half-period tie
// ---------------------------------------------------------------------

/// Two descriptions of one unit cylinder: A's wall over `a` in azimuth
/// at heights `[0, 1]`, and B's over `b`, stored with its origin half
/// way up the axis (its window moved down to match) so the two do not
/// read bit-identical and the pair takes the enclosure arm.
fn tie_pair<T: geom_core::Decide + topo::AtRestPolicy + geom_core::real::CertifiedBounds>(
    a: (f64, f64),
    b: (f64, f64),
) -> Result<ChartOverlap, ChartRegionError> {
    let mut body_a = Body::<T>::new();
    let fa = cyl_wall_sheet(
        &mut body_a,
        CylFrame::canonical(1.0),
        a,
        (0.0, 1.0),
        Tol::witness(),
    );
    let sense = geom_brep::FaceSense::AGAINST;
    set_sheet_sense(&mut body_a, fa, sense, Tol::witness());
    let mut body_b = Body::<T>::new();
    let fb = cyl_wall_sheet(
        &mut body_b,
        CylFrame {
            origin: Point3::new(0.0, 0.0, 0.5),
            ..CylFrame::canonical(1.0)
        },
        b,
        (-0.3, 0.3),
        Tol::witness(),
    );
    set_sheet_sense(&mut body_b, fb, sense, Tol::witness());
    glued_pair_overlap(
        &body_a,
        fa,
        &body_b,
        fb,
        topo::CarrierPremise::Decided(topo::Facing::Opposite),
        band(),
    )
}

/// **A fold astride a half-period mark answers on both branches.** Two
/// windows whose midpoints sit a half period apart (or within the band
/// of it) are a tie between two folds; each fold sees the mirror image
/// of the other's overlap, so the pair is answered on both and the
/// answer kept where they agree, at `f64` and at `Interval` alike: the
/// two half-cylinders touch along their meridians, and windows a half
/// period apart are disjoint. A window clear of the tie is answered on
/// its one branch, and reads the same.
#[test]
fn a_half_period_tie_answers_on_both_branches() {
    let pi = core::f64::consts::PI;
    let rows = [
        (
            (0.0, pi),
            (pi, 2.0 * pi),
            Err(ChartRegionError::TouchingBoundary),
        ),
        ((0.0, 0.4), (pi, pi + 0.4), Ok(ChartOverlap::Empty)),
        (
            (0.0, 0.4),
            (pi + 1e-12, pi + 0.4 + 1e-12),
            Ok(ChartOverlap::Empty),
        ),
        (
            (0.0, 0.4),
            (pi + 1e-6, pi + 0.4 + 1e-6),
            Ok(ChartOverlap::Empty),
        ),
        ((0.0, 0.4), (pi - 0.3, pi + 0.1), Ok(ChartOverlap::Empty)),
    ];
    for (a, b, want) in rows {
        let at_f64 = tie_pair::<f64>(a, b);
        assert_eq!(at_f64, want, "f64: A {a:?} against B {b:?}");
        let at_interval = tie_pair::<geom_core::Interval>(a, b);
        assert_eq!(
            at_interval.as_ref().map_err(core::mem::discriminant),
            want.as_ref().map_err(core::mem::discriminant),
            "Interval: A {a:?} against B {b:?}: {at_interval:?}"
        );
    }
}
