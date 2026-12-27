//! **M10-8's positive pins**, asserting the measured STATE of the atom
//! algebra rather than a hoped-for number — the gating half of the
//! arc-family measurement (`m10_8_arc_family_interval` is the evidence
//! half, `#[ignore]`d; `m10_8_harness` the shared probe).
//!
//! What M10-8 shipped, and these rows pin: the constant fold A0
//! (`geom_core::SymRules::shipped` carries it, beside the later units'
//! rules), over an arbitrary-precision coefficient ring. The rows here
//! pin the A0 set itself and that the shipped set is inert on straight
//! geometry. (M10-8 also built rule C, a sign fold in the early walk,
//! dial-off; it is retired.)
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use editor_core::analysis::{AnalysisPolicy, analyzed_box};
use editor_core::drive::{DriveConfig, drive};
use geom_core::{SymRules, Tol};

use crate::m10_7_plate::plate;
use crate::m10_8_harness::dials;

/// **M10-8's set is A0 alone, alongside** — the shipped set with the
/// form-level algebra off (`SymRules::without_the_algebra`) and the
/// door shut, which is that tier bit for bit: A0 in the early walk
/// beside an untouched plain form; nothing else on. The shipped set
/// builds on it (the door, then rules A/B per node and rule D —
/// `m10_9_pins_interval`, `m10_10_pins_interval`), and one default
/// carries the shipped set.
#[test]
fn m10_8_the_a0_set_is_a0_alone() {
    let s = a0_alone();
    assert!(
        s.const_fold && s.early,
        "A0, in the early walk alongside the plain form"
    );
    // BY CONSTRUCTION, not by a list: a dial this row forgot to name
    // would be one A0-alone silently carried. `SymRules::none()` is
    // every dial off, so A0 alone IS `none()` with the two A0 needs
    // turned on — and a ninth dial reds here the day it is added
    // rather than the day someone re-reads this assertion.
    assert_eq!(
        s,
        SymRules {
            const_fold: true,
            early: true,
            ..SymRules::none()
        },
        "nothing else: {s:?}"
    );
    assert_eq!(SymRules::default(), SymRules::shipped(), "one default");
    // A default drive serializes exactly what a `shipped()` drive does.
    let tol = Tol::witness();
    let doc = plate(5.0e-5 * 1.0e-6, 1.0e-5 * 1.0e-6, tol).0;
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let run = |rules: SymRules| {
        drive(
            &doc,
            &analyzed,
            &DriveConfig {
                max_leaves: 4,
                symbolic: dials(rules),
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            tol,
        )
        .expect("the plate builds")
        .serialize()
    };
    assert_eq!(run(SymRules::default()), run(SymRules::shipped()));
}

/// **M10-8's set (A0 alone) is exactly the tier with the algebra off
/// and the door shut**, and with it the read door, which M10-8's tier
/// did not have. "The algebra" is the early-walk dials
/// `without_the_algebra` names — rules A/B per node, rule D, rule E,
/// rule F, rule G and the decision read — and the census above asserts
/// the WHOLE dial set by construction, so a ninth rule added to the
/// early walk without a line here reds.
fn a0_alone() -> SymRules {
    SymRules {
        registered: false,
        read_door: false,
        ..SymRules::without_the_algebra()
    }
}

/// **What the shipped set reaches on straight geometry, and it is
/// eight THEOREMS.** The M10-3 slab has no `sqrt` of a constant and no
/// `sqrt` of a square to fold, so every rule of the form-level algebra
/// is inert on it — and that was the whole of this row until A0 learned
/// to decide a `max`/`min` of two rational CONSTANTS, which is what
/// the slab's conditioning floors are made of.
///
/// So the row's claim is now the one that was always load-bearing, and
/// it is stronger than byte-identity was: the eight come out of
/// `numeric` and NOTHING is gated. A comparison of two rationals is a
/// fact of the form, arithmetic in the coefficient ring; answering it
/// as a certified READ would report that fact as conditional on the
/// leaf's box, and the earlier cut of this unit did exactly that
/// (`work/decide/a0-leaves-max-and-min-of-constants-opaque` measured
/// it). Byte-identity with `none()` could not tell the two apart and
/// said "no gain" where a gain is what happened.
///
/// The third arm pins what IS still inert, and byte-identity is still
/// how: the shipped tier serialises byte for byte what **A0 alone**
/// does on this document, so rules A/B, D, E, F, G, the decision read
/// and the registered-identity door reach nothing here and the eight
/// are A0's own yield.
///
/// The symbolic counts fell by 26 in both tiers (482 -> 456, 490 -> 464)
/// when the final non-finite check stopped deciding `value · 0` and
/// started asking boundedness (`expr-non-finite-asks-value-times-zero`):
/// those 26 were its theorems on the slab. Numeric and frozen do not move.
///
/// Numeric rose by four in both tiers (265 -> 269, 257 -> 261) when the
/// profile's joint pass began reading each joint's turn
/// (`profile::Gate::PathJunctionTurn`) after carrier identity: the slab's four
/// line/line joints each decide one more, numerically. They rose by
/// three more (269 -> 272, 261 -> 264) when the path door began reading
/// each junction a departing leg follows again at the shorter of its
/// two legs' arms, once that leg is stored.
///
/// Under INTENT stage 3 D the slab's placement decides two fewer
/// numeric comparisons in both tiers (272 -> 270, 264 -> 262), at every
/// ε row. Symbolic and frozen do not move, and neither does A0's yield.
/// They rose by twelve (270 -> 282, 262 -> 274) when the simplicity pass
/// began reading each line/line pair's gap along either one first
/// (`profile::Gate::SegmentGap`, which this tally counts and the node's
/// record does not hold).
///
/// Under limb 2 for every carrier (C2, fork row 204) the slab no longer
/// certifies its box in one leaf: plain 456/282 → 2898/1668, shipped
/// 464/274 → 2954/1612, over four leaves and three splits. At the root
/// box the tilted face's normal, read over the box, is ±1.73 wide and
/// its chart frame's in-plane axes do not certify, so limb 2's
/// composite has no net to read (`CarrierEnclosure`) and the drive
/// bisects; each half refuses the same way and each quarter certifies,
/// every limb-2 decision there a theorem on the line's free-parameter
/// residual. The counts are seven replays' (the root, two halves, four
/// quarters), not one's. A0's yield is still the shipped tier's whole
/// difference.
///
/// Each replay's simplicity pass no longer reads a gap on the
/// profile's four corner pairs, which share a vertex: 8 numeric
/// decisions fewer per replay in both tiers, 1668 → 1612 and
/// 1612 → 1556.
///
/// Then the extrude and revolve read each edge they write by its whole wedge, the arm, the wedge
/// and a corner's sign at each of its 7 interior stations, where they read the class at one
/// witness: plain 2898/1612 → 2835/2803, shipped 2954/1556 →
/// 2891/2747. The symbolic count falls by the witness reads the tier
/// proved, which no station's read reproduces; A0's yield holds at 56.
///
/// Then a validated segment began recording its directions, and
/// validation's mint reads each side chord's components and the other's
/// sign exactly and outside the log (audit row F43): plain 2835/2803 →
/// 2863/2831, shipped 2891/2747 → 2919/2775, the same at every ε row;
/// A0's yield holds at 56.
///
/// Then a line rim's span and direction are stated from its sketch
/// segment (PR 6953): plain 2863/2831 → 2926/2894, shipped 2919/2775 →
/// 2982/2838 (it moved 2835/2803 → 2898/2866 before F43, the same 63 on
/// each channel: the two compose). Over the slab's box a replay's extrude no longer refuses
/// at segment 0's rim corner (`geom_brep::WedgeRead::Sign`); it reads one edge further
/// (`carrier_endpoint_*` +1, `carrier_on_surface_*` +9, the wedge reads
/// +7/+6/+7, `geom_brep::IntervalSpan::Forward` and `geom_brep::SectionLimbRead::HullSup` +1, over the
/// whole box with no rule) before refusing for its own later reason, so
/// each channel decides 63 more. Every leaf's verdict, and A0's yield of
/// 56, hold.
/// Then the extrude keeps its sketch frame: its caps are the frame and
/// its walls the frame turning their segments, so the tilted face's
/// normal is exact over the box, limb 2 reads its net, and the root box
/// certifies in ONE leaf again, fitting no plane on the way: plain
/// 2863/2831 → 460/504, shipped 2919/2775 → 468/496. A0's yield is 8,
/// one replay's.
/// Then validation stopped reading an adjacent line pair's shared vertex
/// (`profile::seg`'s `line_line`), 24 decisions on the slab's four
/// corners: plain 460/504 → 444/496, and shipped 468/496 → 444/496. A0's
/// eight were comparisons at those corners, so it yields nothing here
/// and the shipped tier decides what the plain one does.
/// Then the profile's direction mint asks the chord's expression whether
/// it is zero (`geom_core::Expression::proves_zero`, no decision) and
/// reads one sign per axis: the four sides' proved-Zero readings leave
/// the count, 444/496 → 440/496 in both tiers.
/// Then each edge's certification asks the session box of the edge first
/// (`geom_brep::SessionBoxRead::Reach`, one numeric decision per certification of the
/// slab's 12 edges, at its mint and its re-certification): plain and
/// shipped 440/496 → 440/520.
/// Then each reading of an edge's class, at its certifications and at
/// the fold that marks it, reads the edge's two faces' contact over the
/// whole edge (C7's reader, `geom_brep::ContactRead::Crossing`): 440/520 → 440/577.
/// The reader then asks each piece's touch before its crossing, so a
/// cover that only touches never reads a spline face's arm: one touch
/// more per crossing read, 440/577 → 440/601.
/// Then a line against a plane is asked at its two ends where it was asked
/// once along its length (`geom_brep::WithinBandRead::LineEnd` for
/// `geom_brep::SectionLimbRead::HullSup`), at the slab's 12 edges against
/// their two faces: 440/601 → 464/601.
/// After its box, each certification asks the one length the edge's line
/// carrier stores against the rounding reach (`geom_brep::SessionBoxRead::StoredReach`):
/// 464/601 → 464/625.
/// Then the extrude finishes its slab at the box scalar as at `f64`, and
/// logs that finish at its own node: one leaf decides the finish's 373
/// symbolic and 636 numeric beside the build's, 464/625 → 837/1261, with
/// the read door open. With it shut the finish leaves a reading undecided
/// over the root box and the drive splits to eight leaves, so the door is
/// the one shipped rule the slab needs, and it is in the plain side here.
/// Then the rays that the finish casts, to say which side of the slab is
/// out, ask more of each edge they pass and are aimed past the farthest
/// point: 62 numeric more, 837/1261 → 837/1323. They multiply an
/// advance's quotient by coordinates over the root box, and 30 forms on the
/// way pass the coefficient bound and freeze. No decision needs one: each of
/// the rays' is a definite number, and at a leaf's width none freezes.
#[test]
fn m10_8_the_shipped_set_is_inert_on_straight_geometry() {
    use crate::m10_3_driver_interval::slab;
    let tol = Tol::witness();
    let doc = slab(1.0, 0.25);
    let analyzed = analyzed_box(&doc, &AnalysisPolicy::default());
    let run = |rules: SymRules| {
        drive(
            &doc,
            &analyzed,
            &DriveConfig {
                max_leaves: 8,
                symbolic: dials(rules),
                ..DriveConfig::default()
            },
            &editor_core::Stop::default(),
            tol,
        )
        .expect("the slab builds")
        .serialize()
    };
    let door = SymRules {
        read_door: true,
        ..SymRules::none()
    };
    let (shipped, plain) = (run(SymRules::shipped()), run(door));
    let line = |s: &str| {
        s.lines()
            .find(|l| l.starts_with("decisions "))
            .unwrap_or_default()
            .to_owned()
    };
    assert_eq!(
        line(&plain),
        "decisions symbolic=837 numeric=1323 frozen=30",
        "the plain tier on straight geometry"
    );
    assert_eq!(
        line(&shipped),
        "decisions symbolic=837 numeric=1323 frozen=30",
        "the shipped tier on straight geometry: no numeric refusal is a comparison of two \
         rational constants for A0 to decide"
    );
    // But for the count of forms that freeze: thirty with the door alone,
    // twenty with A0 beside it, thirty under the shipped set. No verdict, leaf
    // or key differs.
    let but_for_frozen = |s: &str| {
        let kept = |l: &str| l.split(" frozen=").next().unwrap_or_default().to_owned();
        s.lines().map(kept).collect::<Vec<_>>()
    };
    let a0 = run(SymRules {
        const_fold: true,
        ..door
    });
    assert_eq!(
        but_for_frozen(&shipped),
        but_for_frozen(&a0),
        "and the FORM-LEVEL rules are inert on the slab: the shipped tier serialises what A0 \
         beside the read door does, so rules A/B, D, E, F, G and the decision read decide \
         nothing here"
    );
}
