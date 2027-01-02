//! **What stands at a bulge that is not 1 — the nominal pins.** The
//! form-level mechanism's reach is the UNIT bulge (`sym.rs`'s "The
//! form-level algebra" section; `work/decide/rule-d-reaches-the-unit-bulge-only`):
//! every document M10-10 measured authors its arcs through
//! `LoopProgram::Circle`/`CircleSplit(2)`, kernel bulge `1`. These rows
//! hold the per-predicate split AT THE NOMINAL, under the shipped set
//! and WHOLE (`m10_8_harness::assert_split`: every predicate that
//! decided, at its counts, and a predicate outside the table reds
//! naming it), of the three documents that measure the limit — R1's
//! circular-segment boss (a literal `bulge = 2`, `segment_boss`), R2's
//! D-tab with its bulge a literal `0.4` and the same D-tab with the
//! bulge a document parameter (`d_tab`) — so that the next unit's claim
//! "this rule takes the boss's 6 and 27" has a before-number a test
//! holds. What each number stands on is diagnosed on the item, from
//! the renders `m10_10_evidence_interval` makes of these documents
//! (`CAD_M10_10_DOC=r1_segment_boss|r2_d_tab_literal|r2_d_tab_parameter`,
//! and the dyadic controls `r2_d_tab_literal_dyadic|r2_d_tab_parameter_dyadic`);
//! `m10_bulge_renders.txt` beside this file is the record of those
//! renders at the tree that shipped rule G. It is stale: it has not been
//! re-rendered since PCERT B1 renamed the frame row to
//! `geom::AzimuthCut::Chart`. Per document the whole split, then every
//! decision the tier was asked and left numeric on an arc-family
//! predicate with its freeze causes and its attributed cause — every
//! form attributed to the sign of `b` or of the apothem UNCUT, so the
//! attribution is re-checked by evaluating it, the frozen ones cut —
//! and the boss's former value-free residual, rendered at the base and
//! gone here.
//!
//! The split is the same at ε = 1e-6, 1e-9 and 1e-12 (the atoms a
//! residual carries do not depend on the band), so the rows assert
//! one table at every row of the matrix. Cost: three nominal replays,
//! about a second each for the boss and the literal D-tab and three
//! for the parameter D-tab in a dev build.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{SymRules, Tol};

use crate::m10_8_harness::{assert_split, split_at_the_nominal};

/// **The D-tab's whole table at the nominal**, the literal's and the
/// parameter's alike on every row but one — asserted on both, so the
/// equality is a pinned fact and not a copy, and the one row that
/// PARTS is supplied per document by [`d_tab_table`]. What stands:
/// `geom_brep::CertifyRead::MappedSource` 10 of 180 on the literal and 14 on
/// the parameter (it was 18 on both until SYM-5's rule E; two more
/// reach the door since the certification schedule assigns its last
/// sample `t₁` itself, `geom_brep::schedule_param`).
/// `geom_brep::CertifyRead::EndpointStart`'s last 4 of 36 went with SYM-5's
/// rule E (the quotient's common factor): they are 24/0/12/0 now, the
/// rim identity `‖q − c‖ = r` through the DOOR at every sample — the
/// rule cancels the shared factor in the rim's re-normalised quotient,
/// so the residual the registrant states about reaches the form
/// instead of freezing. No theorem moved; four NUMERIC decisions
/// became registered ones. On the
/// coefficient ring — `fl(0.4) = 3602879701896397·2^-53` puts an odd
/// 52-bit denominator under every sagitta coefficient, the radius
/// `L(1+b²)/(4b)` folds (A0) to a constant with a 156-bit numerator on
/// the literal, and its square — the on-surface residual's `R²` — is
/// past the 256-bit ring; `geom_brep::CertifyRead::OnSurface2` 27 of 144,
/// `geom_brep::CertifyRead::OnSurface1` 9, `geom_brep::CertifyRead::WitnessOnSurface2` 3 and
/// `geom_brep::CertifyRead::WitnessOnSurface1` 1 on the same ring and, on the parameter,
/// the radius's `abs(R(b))`. At the dyadic control `bulge = 0.5`
/// (evidence only) the ring is out of the way on the on-surface
/// residuals — on the parameter control `geom_brep::CertifyRead::OnSurface2` 27 → 4
/// under the drive's ladder (all four frozen on terms and degree; 6
/// with one attempt per rung), `geom_brep::CertifyRead::OnSurface1` 9 → 0,
/// `geom_brep::CertifyRead::WitnessOnSurface2` 3 → 0, `geom_brep::CertifyRead::WitnessOnSurface1` 1 → 0,
/// `geom_brep::CertifyRead::EndpointStart` 4 → 0 — and `geom_brep::CertifyRead::MappedSource`
/// is 6 there under the ladder (8 with one attempt per rung), every one
/// frozen. The carrier's span is spelled from the decided turn
/// (`sweep`'s `arc_span`), so the decisions that stood on the sign
/// of `b` in the open, and those whose freeze stood on the bulk of the
/// sign's second atom, are gone (`m10_bulge_renders.txt` attributes
/// what is left). A 512-bit ring
/// (SYM-3's measurement, before rule E) took the literal's
/// `geom_brep::CertifyRead::OnSurface2` to 18 and its `geom_brep::CertifyRead::OnSurface1` to 0.
/// The literal's shipped CEILING is not the residue: 0.56 of
/// its real study, bounded by `profile::Gate::ArcDiameterClearance` (the annulus's
/// real-margin class); the parameter's is `3.52e2·ε`, on and off
/// alike. Both are unmeasured with the extrude's closing pcurve mint in
/// the build, whose three `pcurve_*` rows below are its wall rows'
/// certificate; the re-measure is
/// `work/sym/pcurve-certificate-checks-widen-past-the-band-over-a-parameter-box.md`'s.
///
/// **PCERT's incidence-and-fidelity unit (PR 3812) moved seven of the
/// `pcurve_*` rows**, on both spellings. Against the pins it replaced:
///
/// - `pcurve_chart_azimuth_frame` 6/0/0/14 -> 12/0/0/26,
///   `geom_brep::ChartClass::Orientation` 0/0/0/6 -> 0/0/0/12 and
///   `geom_brep::ChartClass::RadialMoving` 8/0/0/6 -> 14/0/0/12: check 4
///   re-derives each row's image (on the stored chart), so the
///   derivation's decisions are taken twice.
/// - `geom_brep::EnvelopeRead::MapResidual` 0/0/28/98 -> 0/0/18/0: on a harmonic row the
///   schedule is check 4's cross-check, run on the witness lane and not
///   at this scalar; what is left is the rows of the lanes that keep
///   their schedule.
/// - `geom_brep::EnvelopeRead::Envelope` 0/0/2/10 -> 8/0/0/4: incidence plus fidelity in
///   place of the image pushed through the chart, and, with the loop
///   walk's branch a literal `k` (`geom_brep::Period::decide`), the
///   stored azimuth is `α + k·τ`; the envelope is a theorem on eight
///   of its twelve rows.
///
/// **PCERT's placement unit (C4: a row is its image placed over the
/// edge's span in the chart's principal window) moved two rows**, on
/// every spelling:
///
/// - `pcurve_chart_azimuth_frame` 12/0/0/26 -> 0/0/0/26: a cylinder's
///   meridian azimuth is read only on a meridian, so a rim circle
///   centred on the axis no longer reads the frame of its zero radial
///   offset (the 12 the tier proved zero).
/// - `geom_brep::PlacementRead::ChartPlacement` is new, 0/0/0/52: each of the 26 placed
///   azimuths reads its two half-period marks about the window's
///   centre ([`geom_brep::Period::decide`]), each decided numerically.
///
/// **PCERT unit B2a (a harmonic row's windings are structure, `[ev]`
/// PR 5113's first decision) retired three rows** on every spelling:
/// `pcurve_chart_azimuth_affine` 24/0/0/0, `pcurve_chart_winding`
/// 12/0/0/18 and `geom_brep::ProjectedRead::AzimuthPeriod` 0/0/0/12 decide nothing now.
/// An angle channel stores its phase and its windings, an integer
/// certification compares exactly, so no decision reads a winding off
/// a slope, and the harmonic lane's period gate is gone with the slope
/// it read.
/// - `pcurve_fidelity_branch` is new, 0/0/0/24: fidelity's branch, two
///   sign decisions per row at the half-period marks, definite, read
///   off the value.
/// - `topo::PcurveJointRead::Branch` is new, 0/0/0/18: the walk's own branch
///   decisions, definite.
/// - `topo::PcurveJointRead::Continuity` 9/0/0/9 -> 9/0/4/5: with no `floor`
///   node between them, four joints' two ends go through the door.
///
/// **The frame decided across the window's cut** renames one row and
/// moves no count: `pcurve_chart_azimuth_frame` 0/0/0/26 ->
/// `geom::AzimuthCut::Chart` 0/0/0/26, the side of the principal window's
/// cut line each of the 26 azimuths lies on.
///
/// **Check 4 decides no whole period** (PCERT B2b): a row is its
/// placed image, so fidelity reads its offsets raw and
/// `pcurve_fidelity_branch` 0/0/0/24 decides nothing now, on every
/// spelling; no other row moves.
///
/// **The circles store their authored carrier.** Each hole's rim is the
/// authored centre and `|r|`, so the rim at a vertex folds onto the
/// radius as the tier's own algebra: 8 of `geom_brep::CertifyRead::EndpointEnd`'s and
/// `geom_brep::CertifyRead::EndpointStart`'s door decisions, all 18 of
/// `geom_brep::EnvelopeRead::MapResidual`'s and 36 of `geom_brep::CertifyRead::MappedSource`'s
/// are THEOREMS now, on this table and on the boss's alike. No numeric
/// decision moved. On the merged tree (PCERT's restated certificate) the
/// same fold takes four of `topo::PcurveJointRead::Continuity`'s door decisions to
/// theorems as well, on both tables.
///
/// **The `*_on_surface_1`/`_2` slots are the pair's key order**
/// (`geom_brep::SurfacePair`), not the order a builder named the
/// surfaces in, so their decisions split evenly: `carrier_on_surface_*`
/// read `[126, 0, 0, 18]` each (they were `[135, 0, 0, 9]` and
/// `[117, 0, 0, 27]`, the same sum) and `witness_on_surface_*`
/// `[14, 0, 0, 2]` each (they were `[15, 0, 0, 1]` and `[13, 0, 0, 3]`).
/// No other row moved with it; the table below holds both changes.
///
/// **PCERT's chart-angle unit** retires the loop's chart-space angle
/// comparisons and check 5: `topo::PcurveJointRead::Continuity` (16/0/0/8; the
/// boss's 16/0/2/6), `pcurve_trim_containment` (24/0/0/24; 0/24/0/24)
/// and `topo::PcurveJointRead::PoleJoint` (0/0/0/12 on both) leave both tables. A
/// joint's element is decided as integers with its 3-D coincidence
/// following from the rows' envelopes, the certificate tests no row
/// against a window, and a cylinder has no singular set, so no joint of
/// it decides one.
///
/// **The extrude fits no plane**: its caps are its sketch frame and its
/// line walls the frame turning their segments, so `geom_brep::NewellRead::PlaneResidual`
/// (30/0/0/0 here, 18/0/0/0 on the boss) and `cap_plane_orientation`
/// (0/0/0/4 on both), which each cap decided once, leave both tables.
///
/// **Validation reads a missed contact candidate's segment ends.** Where
/// a span definitely misses a tangency or crossing candidate, each
/// segment end is asked whether it touches the other segment, and its
/// span only where it is not definitely off the carrier: `profile::Gate::CircleSide`
/// is new, 0/0/2/2, its registered rows the ends the arc shares with
/// its neighbours, whose rim (`Arc2::rim`) the arc registers; `profile::Gate::ChordSide`
/// 4/0/0/10 -> 6/0/0/12, `profile::Gate::LineSpan` 4/0/0/4 -> 6/0/0/4, `profile::Gate::ArcSpan`
/// 4/0/0/4 -> 4/0/2/4 and `profile::Gate::ContactAtSharedVertex` 8/0/0/4 ->
/// 12/0/0/4.
///
/// **The final non-finite check decides nothing**
/// (`expr-non-finite-asks-value-times-zero`): it asks boundedness, not
/// `value · 0` against a band, so `expr_non_finite` (37/0/0/0) leaves
/// the table. Nothing else moves.
///
/// **The joint pass reads its turn** (#5354's ruling): validation
/// decides each joint by `profile::Gate::PathJunctionTurn` after carrier identity,
/// so the two line/arc joints' `profile::Gate::CarrierLineCircle` reads move to it
/// and the two line/line joints add one each: `profile::Gate::CarrierLineCircle`
/// 0/5 -> 0/3, `profile::Gate::PathJunctionTurn` 0/4 -> 0/8. Its fix pass reads
/// each junction a departing leg follows again at the shorter leg's
/// arm once that leg is stored, three more: 0/8 -> 0/11.
///
/// **INTENT stage 3 D** (a construction stands in the world by a mate
/// and the values it leaves): the copy's plane mate reads its chart,
/// which decides its three directions (`topo::PoseQueryRead::UnitNorm` 0/2 -> 0/5),
/// the two swings onto the mated direction
/// (`mate_chart_reference_antipode`, new at 2/0) and the one at-rest
/// verdict of the solved map (`solve_copy_at_identity`, new at 1/0).
/// Nothing else moves.
///
/// **A placement whose bundle reads a declared or toleranced variable
/// runs its map at the nominal** (C-5 narrowed, the orchestrator's
/// ruling). The parameter D-tab's copy reads the bulge parameter, so it
/// is no longer snapped at rest (`solve_copy_at_identity` leaves its
/// table) but run, and its transform's decisions count here as at every
/// box, then held as an overlay on this table. The literal's reads no declared or
/// toleranced variable and still snaps, so the two
/// spellings part on every row the transform decides as well as on
/// `geom_brep::CertifyRead::MappedSource`.
///
/// **FORK-REST** (only the identity bundle as written places by no
/// map): the literal D-tab's copy runs its map at the nominal too, so
/// both spellings decide the transform's rigidity (`transform_rigid_*`,
/// 1/0 each) and re-certify the copied body (`carrier_endpoint_*` 36 ->
/// 42, `carrier_on_surface_*` 126 -> 162, `witness_*` 4 more each,
/// `dihedral_*` 0/128 -> 0/156, `interval_span_*` and the `pcurve_*`
/// rows of the moved faces' charts), and `solve_copy_at_identity` is
/// gone with the snap. The two spellings now part on
/// `geom_brep::CertifyRead::MappedSource` alone. The parameter D-tab's
/// map-running rows are main's since its merge: `geom::AzimuthCut::Chart`
/// 0/26 -> 0/42, `geom_brep::PlacementRead::ChartPlacement` 0/52 -> 0/84, and the four
/// `pcurve_*azimuth*`/`pcurve_chart_winding` rows no longer decide.
///
/// Check 4 decides no whole period (PCERT B2b: a row is its placed
/// image), so `pcurve_fidelity_branch` 0/40 decides nothing (measured on
/// INTENT stage 3 D after merging main at `557e581a64`).
///
/// **D′2** (a value charts on the target space): the fold no longer
/// takes the mated direction back through the target body's motion, so
/// the chart decides one direction fewer (`topo::PoseQueryRead::UnitNorm` 0/5 -> 0/4).
/// Nothing else moved. `profile::Gate::SegmentGap` is the tab profile's own
/// validation, the screen of its line pairs that share no vertex
/// (`profile::seg`'s `line_line`): counted here, and on no record.
///
/// **Every mint reads incidence first** (D3): as on the boss,
/// `geom_brep::ChartIncidence::Cylinder` 16/4 and `geom_brep::ChartIncidence::Line`
/// 18/4 (both new). Nothing else moved. The stated image an edge's
/// certificate carries is read on its chart before it is metered, so
/// `geom_brep::ChartIncidence::Line` 18/4 -> 20/4, both of them theorems. A
/// pcurve row is read on its chart before check 3 meters it
/// (`PcurveCache::certify`), so a row the mint certifies there reads its
/// carrier a second time: `geom_brep::ChartIncidence::Cylinder` 16/4 -> 24/6 and
/// `geom_brep::ChartIncidence::Line` 20/4 -> 28/6.
///
/// **ONEHOME, a move carries its verdict** (`topo::FinishedBody::moved`): the placed copy is its source's body under the map,
/// its certificates, rows and verdict carried. Its edges are not
/// re-certified after the transform, its rows are not re-minted, and it
/// is not finished again where it is taken. That removes the copy's
/// share of every row the certificate, the pcurve mint and tier 3 read:
/// `carrier_on_surface` 162/18 -> 126/18 per slot, `dihedral_*` 0/156 ->
/// 0/128, the `pcurve_*` rows about four in ten, `geom_brep::SectionLimbRead::HullSup` 36/4 ->
/// 28/4, `geom_brep::CertifyRead::MappedSource` 18 symbolic fewer in both
/// spellings, and the rest as listed. `geom_brep::ChartClass::RadialMoving` loses
/// 8/8 to it: main pins it at 18/24 (four of PR 6504's decisions read
/// numeric, the one ruling reading), and the carried verdict takes it to
/// 10/16.
///
/// PCERT's closed-form bound (a stated harmonic image bounded by its
/// residual's coefficients, main's `4121c920`, `geom_brep::ClosedBoundRead::Bound`)
/// moves none of these counts: the copy's stated images are carried with
/// its certificates, so none is metered again where it is placed.
///
/// **The decided least-turn mint** (fork 270) reads no exactness off the
/// nominal: this copy's mated directions agree, and their identity turn
/// decides its pole verdict and its conditioning like any other pair,
/// `MateRead::ChartPole` 0/1 and `least_turn_conditioning` 0/1.
///
/// **An adjacent line pair's shared vertex is not read**
/// (`profile::seg`'s `line_line`): the tab's two straight corners each
/// lose their two `profile::Gate::ChordSide` sides, two `profile::Gate::LineSpan` spans and two
/// `profile::Gate::ContactAtSharedVertex` coincidences, all of which the tier proved,
/// so `profile::Gate::ChordSide` 6/12 -> 2/12, `profile::Gate::LineSpan` 6/4 -> 2/4 and
/// `profile::Gate::ContactAtSharedVertex` 12/4 -> 8/4, in both spellings and at every
/// ε row. What stands of the three is read elsewhere, the tab's
/// line × arc joints among them, whose shared vertex is still read
/// (`profile/an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root`).
/// Nothing else moved.
///
/// **A pair's screens come first** (`profile::seg`'s `line_arc`): each line
/// × arc pair asks whether the carriers miss, then whether either keeps clear
/// of the other's carrier, before it asks how the carriers meet, so a pair
/// that is not clear reads the miss twice. `profile::Gate::ChordSide` 2/12 ->
/// 2/19, `profile::Gate::CarrierLineCircle` 0/3 -> 0/5, and
/// `profile::Gate::CircleExtremePastArc` and
/// `profile::Gate::CircleFootPastSegment` 0/2, new.
///
/// **Every sweep finishes where it is built**: the tab's and its base's
/// extrudes each finish at their own node at every scalar, where at a box
/// scalar they stopped after tier 2 and only the result was finished. Each
/// finish certifies again the edges and the chart rows its build has just
/// certified, and reads its body whole: how its loops lie, where its faces
/// meet, and which side its material is on. That is every
/// rise in the table, and the block at its end but for what follows. Main
/// had moved four of these counts already, by merges not named:
/// `geom_brep::ChartClass::CylinderAxial` 12/0, `geom_brep::ContactRead::Crossing`
/// 0/203 and `geom_brep::ContactRead::Touch` 0/116 were new, and of the six
/// `geom_brep::WithinBandRead::SecondHarmonic` two were read numerically
/// (6/0 -> 4/2, here 8/4). `profile::Gate::PathArcChord` is the profile's own,
/// as on main. What a finish asks moved with main between `4e34dc8ad8d` and
/// `19e6194f885`, by its own changes to the face pair's, the edge pair's and
/// the side reader's questions: most of the block reads less than it did, a
/// ray's crossings more, and that two edges lie parallel is read as a number
/// where it was proved.
///
/// An edge that is a row of both its walls' charts is stored and certified as
/// that row (PR 10868, and main's since), which main's own count of this
/// table reads too: fewer samples, wedge stations and witnesses
/// (`geom_brep::CertifyRead`, `geom_brep::WedgeRead`), more chart rows, and
/// `geom_brep::RowChannel` and `geom_brep::WedgeRead::RunsOn` new. What is
/// new past main's are the finishes': the corner readings
/// `topo::TiedVertexRead::IntoCorner…` and `topo::FaceNormalRead::OnChart`.
///
/// **An arc's radius is asked its reach, and its pairs charge nothing**
/// (`profile::seg`'s `length_within_reach` and `misses_nearest`): 6 more of
/// `geom_brep::SessionBoxRead::StoredReach`, one for each time that an arc is
/// read. Whether an arc misses its nearest point is asked first and its ends'
/// sides only where it does, so `profile::Gate::CircleExtremePastArc` 0/2 ->
/// 0/4 and `profile::Gate::ChordSide` 2/19 -> 5/14, two fewer in all; with no
/// charge added, three more of the sides are proved.
const D_TAB_AT_THE_NOMINAL: &[(geom_core::Predicate, [u64; 2])] = &[
    (profile::Gate::ArcApexIdentity.erased(), [0, 1]),
    (profile::Gate::ArcDiameterClearance.erased(), [0, 6]),
    // The bulge arc against the lines it meets: two `profile::Gate::ArcSpan` and two
    // `profile::Gate::CircleSide` decisions the registered rim used to carry are
    // numeric at the nominal, the crossing found through the half
    // chord's root
    // (`work/boxwidth/a-bulge-arc-beside-a-line-stops-in-validations-span-readers-over-a-box.md`).
    (profile::Gate::ArcSpan.erased(), [4, 6]),
    (editor_core::AssertionRead::Bound.erased(), [0, 1]),
    (profile::Gate::CarrierCirclesIdentity.erased(), [3, 0]),
    (geom_brep::CertifyRead::EndpointEnd.erased(), [54, 0]),
    (geom_brep::CertifyRead::EndpointStart.erased(), [54, 0]),
    (profile::Gate::CarrierLineCircle.erased(), [0, 5]),
    (geom_brep::CertifyRead::OnSurface1.erased(), [234, 18]),
    (geom_brep::CertifyRead::OnSurface2.erased(), [234, 18]),
    (geom_brep::PoseRead::AxesParallel.erased(), [1, 0]),
    (profile::Gate::ChordSide.erased(), [5, 14]),
    (profile::Gate::CircleExtremePastArc.erased(), [0, 4]),
    (profile::Gate::CircleFootPastSegment.erased(), [0, 2]),
    // Two of the four were theorems through the registered rim; the
    // rim is not registered, and the D-tab's bulge outruns the
    // coefficient ring, so the gap reads them numerically.
    (profile::Gate::CircleSide.erased(), [0, 4]),
    (profile::Gate::ContactAtSharedVertex.erased(), [8, 4]),
    (topo::PoseQueryRead::UnitNorm.erased(), [0, 2]),
    // The extrude reads each of its 16 edges by its whole wedge, the
    // arm, the wedge and a corner's sign at 7 stations, where it read
    // the class at one witness: [0, 128] -> [0, 224], and the sign new.
    (geom_brep::WedgeRead::Arm.erased(), [0, 294]),
    (geom_brep::WedgeRead::Sign.erased(), [0, 210]),
    (geom_brep::WedgeRead::Wedge.erased(), [0, 294]),
    (sweep::ExtrusionRead::NormalComponent.erased(), [0, 2]),
    (geom_brep::IntervalSpan::Forward.erased(), [0, 54]),
    (geom_brep::IntervalSpan::Winding.erased(), [0, 18]),
    (geom_core::LeastTurn::Conditioning.erased(), [0, 1]),
    (profile::Gate::LineSpan.erased(), [2, 4]),
    (editor_core::mate::MateRead::ChartPole.erased(), [0, 1]),
    (profile::Gate::PathCircleRadius.erased(), [0, 1]),
    (profile::Gate::PathJunctionTurn.erased(), [0, 11]),
    (geom::AzimuthCut::Chart.erased(), [0, 52]),
    (geom_brep::ChartClass::Orientation.erased(), [0, 24]),
    (geom_brep::PlacementRead::ChartPlacement.erased(), [0, 104]),
    (geom_brep::ChartClass::RadialMoving.erased(), [14, 38]),
    // PCERT E1c (every mint reads incidence first, PR 5889):
    // one read per carrier, the twin re-read gone: [24, 6] -> [16, 4]
    // and [28, 6] -> [20, 4].
    (geom_brep::ChartIncidence::Cylinder.erased(), [16, 8]),
    (geom_brep::EnvelopeRead::Envelope.erased(), [20, 12]),
    (geom_brep::PcurveInterval::Forward.erased(), [0, 32]),
    (geom_brep::ChartIncidence::Line.erased(), [42, 14]),
    (topo::PcurveJointRead::Branch.erased(), [0, 50]),
    (geom_brep::EnvelopeRead::MapResidual.erased(), [18, 0]),
    // The direction mint asks each of its three straight sides' chords
    // whether a component is zero as an expression (no decision) and
    // reads the other's sign (audit row F43); the bulge's sign, which
    // is the way its arc turns, is decided on the log.
    (profile::Gate::SegmentDirectionAxis.erased(), [0, 3]),
    (profile::Gate::PathArcBulge.erased(), [0, 1]),
    (profile::Gate::SegmentGap.erased(), [0, 2]),
    (profile::Gate::SegmentStraightness.erased(), [6, 6]),
    // The d-tab's placement asks the session box of where it stands
    // (`topo::session_box_at`, PR 7088: the door that places a copy asks
    // it, its measure does not), one numeric decision; and each edge's
    // certification asks it of the edge first, 36 more.
    (geom_brep::SessionBoxRead::Reach.erased(), [0, 57]),
    (geom_brep::SessionBoxRead::StoredReach.erased(), [0, 98]),
    (sweep::CosurfaceRead::SideCylinders.erased(), [2, 0]),
    (sweep::CosurfaceRead::SidePlanes.erased(), [0, 2]),
    // The radius witness's mint (`geom::Radius::of`, GERM's PR 7998):
    // the extrude mints each curved wall's radius through it
    // (`sweep::extrude`), two numeric decisions per document.
    (geom::RadiusMint::Convention.erased(), [0, 2]),
    // A line against a plane is asked at its two ends, each end a theorem,
    // and no carrier of this table is left to limb 2's distance bound
    // (`geom_brep::SectionLimbRead::HullSup`).
    (geom_brep::WithinBandRead::LineEnd.erased(), [64, 0]),
    // ONEHOME (`mate::solve::admitted` removed: a placement composed as
    // motions decides no rigidity margin): the placement's seven
    // `transform_rigid_*` margins, [1, 0] each at this scalar, log no row.
    (profile::Gate::VertexSeparation.erased(), [0, 12]),
    (geom_brep::CertifyRead::WitnessAtMid.erased(), [28, 0]),
    (geom_brep::CertifyRead::WitnessOnSurface1.erased(), [26, 2]),
    (geom_brep::CertifyRead::WitnessOnSurface2.erased(), [26, 2]),
    // The within-band reader (`[ev]` PR 7898) reads an Intersection
    // carrier's rims before limb 2: its closed forms answer the six
    // plane sections (`within_band_plane_*`) and the six cylinder rims
    // (`geom_brep::WithinBandRead::SecondHarmonic`, `_coaxial`, `_noise`,
    // `_constant`), so those twelve read no `geom_brep::SectionLimbRead::HullSup`.
    // The rims' first-harmonic constant (`geom_brep::WithinBandRead::Constant`, two a
    // rim) and its noise are numeric at the shipped rules.
    (geom_brep::WithinBandRead::Coaxial.erased(), [12, 0]),
    (geom_brep::WithinBandRead::Constant.erased(), [0, 24]),
    (geom_brep::WithinBandRead::Noise.erased(), [0, 12]),
    (geom_brep::WithinBandRead::PlaneOffset.erased(), [24, 0]),
    (geom_brep::WithinBandRead::PlaneParallel.erased(), [12, 0]),
    (geom_brep::WithinBandRead::SecondHarmonic.erased(), [8, 4]),
    // What the two extrudes' finishes read of their bodies.
    (geom::AzimuthCut::Near.erased(), [0, 44]),
    (geom::CarrierRead::Clear.erased(), [0, 8]),
    (geom::CarrierRead::Gap.erased(), [8, 8]),
    (geom::ConicRead::HarmonicCrest.erased(), [0, 4]),
    (geom_brep::ChartClass::CylinderAxial.erased(), [24, 0]),
    (geom_brep::ChartIncidence::Plane.erased(), [12, 0]),
    (geom_brep::ChartIncidence::Point.erased(), [24, 0]),
    (geom_brep::ChartLoopRead::AxisInside.erased(), [0, 6]),
    (geom_brep::ChartLoopRead::JunctionClosed.erased(), [16, 8]),
    (geom_brep::ChartLoopRead::LoopTurns.erased(), [0, 6]),
    (geom_brep::ChartLoopRead::LoopWhole.erased(), [4, 2]),
    (geom_brep::ClosedBoundRead::Bound.erased(), [2, 0]),
    (geom_brep::ContactRead::Crossing.erased(), [0, 348]),
    (geom_brep::ContactRead::Touch.erased(), [0, 210]),
    (geom_brep::CylinderFaceRead::CircleOffAxis.erased(), [12, 0]),
    (geom_brep::CylinderFaceRead::CircleTilt.erased(), [12, 0]),
    (geom_brep::EdgeFacePose::Clearance.erased(), [0, 3]),
    (geom_brep::EdgePairPose::Bend.erased(), [0, 4]),
    (geom_brep::EdgePairPose::FoundRun.erased(), [0, 4]),
    (geom_brep::EdgePairPose::Gap.erased(), [0, 8]),
    (geom_brep::EdgePairPose::LevelFlat.erased(), [0, 4]),
    (geom_brep::EdgePairPose::Offset.erased(), [4, 0]),
    (geom_brep::EdgePairPose::OneCurve.erased(), [4, 0]),
    (geom_brep::EdgePairPose::Parallel.erased(), [0, 4]),
    (geom_brep::EdgePairPose::PastEnd.erased(), [0, 24]),
    (geom_brep::EdgePairPose::PlaneApart.erased(), [16, 0]),
    (geom_brep::EdgePairPose::Sense.erased(), [0, 4]),
    (geom_brep::EdgePairPose::Swing.erased(), [8, 4]),
    (geom_brep::EdgePairPose::Tilt.erased(), [4, 0]),
    (geom_brep::EdgePairPose::TouchZero.erased(), [0, 8]),
    (geom_brep::EdgePairPose::Turn.erased(), [0, 8]),
    (geom_brep::FaceRead::AreaSide.erased(), [0, 3]),
    (geom_brep::FaceRead::CircleAxisClass.erased(), [0, 12]),
    (geom_brep::FaceRead::Extent.erased(), [0, 6]),
    (geom_brep::MeetRead::Order.erased(), [0, 8]),
    (geom_brep::MeetRead::Same.erased(), [36, 34]),
    (geom_brep::MeridianRead::Axial.erased(), [12, 0]),
    (geom_brep::MeridianRead::OnSurface.erased(), [8, 4]),
    (geom_brep::PlaneEqRead::Parallel.erased(), [0, 8]),
    (geom_brep::props::PointOrder::Coordinate.erased(), [1, 2]),
    (geom_brep::RimRead::AxisParallel.erased(), [12, 0]),
    (geom_brep::RimRead::Fit.erased(), [12, 0]),
    (geom_brep::RimRead::SpanForward.erased(), [0, 12]),
    (geom_brep::RimRead::SpanWinding.erased(), [0, 12]),
    (geom_brep::SpanRead::EndChord.erased(), [12, 60]),
    (geom_brep::SpanRead::EndSide.erased(), [0, 32]),
    (geom_core::period::PeriodRow::NearMark.erased(), [0, 126]),
    (geom_core::period::PeriodRow::NearerEnd.erased(), [0, 12]),
    (geom_core::period::PeriodRow::WindowEnd.erased(), [0, 12]),
    (profile::Gate::PathArcChord.erased(), [0, 1]),
    (topo::AtRestRead::VolumeExact.erased(), [0, 2]),
    (topo::CensusSpeedRead::Floor.erased(), [0, 4]),
    (topo::CensusSpeedRead::Highest.erased(), [0, 4]),
    (topo::LoopTurnRead::Area.erased(), [0, 7]),
    (topo::PcurveMintRead::RowInterval.erased(), [24, 0]),
    (topo::SideAtInfinityRead::Advance.erased(), [0, 20]),
    (topo::SideAtInfinityRead::Denom.erased(), [0, 7]),
    (topo::SideAtInfinityRead::Edge.erased(), [0, 6]),
    (topo::SideAtInfinityRead::EdgeSpan.erased(), [0, 17]),
    (topo::SideAtInfinityRead::Order.erased(), [0, 12]),
    (topo::SideAtInfinityRead::Vertex.erased(), [0, 1]),
    (topo::SideAtInfinityRead::Winding.erased(), [0, 7]),
    (topo::TiedVertexRead::Ray.erased(), [12, 40]),
    (topo::TiedVertexRead::Sense.erased(), [0, 16]),
    (geom_brep::RowChannel::Harmonic.erased(), [78, 0]),
    (geom_brep::RowChannel::Slope.erased(), [3, 12]),
    (geom_brep::WedgeRead::RunsOn.erased(), [0, 68]),
    (topo::FaceNormalRead::OnChart.erased(), [12, 0]),
    (
        topo::TiedVertexRead::IntoCornerAfterLeaving.erased(),
        [4, 4],
    ),
    (
        topo::TiedVertexRead::IntoCornerBeforeArriving.erased(),
        [4, 4],
    ),
    (topo::TiedVertexRead::IntoCornerRise.erased(), [8, 28]),
    (topo::TiedVertexRead::IntoCornerStraddle.erased(), [0, 8]),
    (topo::TiedVertexRead::IntoCornerTurn.erased(), [0, 8]),
];

/// **The boss at `bulge = 2`, whole.** `geom_brep::CertifyRead::MappedSource`
/// is 72/0/54/0 since SYM-5's rule E: the last 6 of 54 numeric — the
/// samples at `q = 3/2, 5/2, 7/2` of both rims, whose odd
/// half-multiples' closed forms over the chord's 50-bit mantissa froze
/// at the coefficient ring's width — are through the DOOR once the
/// shared factor in the quotient is cancelled and the coefficients
/// stay inside the ring (a 512-bit ring used to be what took them, and
/// moved the ceiling `8.26e2 → 9.36e2·ε` onto `profile::Gate::LineSpan`). No theorem
/// moved; eighteen `geom_brep::CertifyRead::OnSurface2` decisions and two
/// `geom_brep::CertifyRead::WitnessOnSurface2` became THEOREMS with it. What stands:
/// `geom_brep::CertifyRead::OnSurface2` 9 of 90 (it was 27), `geom_brep::CertifyRead::WitnessOnSurface2`
/// 1 of 10 (it was 3), `geom_brep::CertifyRead::OnSurface1` 9 of 90 and
/// `geom_brep::CertifyRead::WitnessOnSurface1` 1 of 10 — the arc carrier's radius `abs(signed_radius)` (the
/// profile's `seg.rs`), `abs((5/8)·sqrt(L²))` with `L` the chord, a
/// non-constant argument A0 does not fold, standing squared against
/// its own square spelled without the `abs`; and behind the `abs`, the
/// ring again (folding it takes 20 and uncovers 20 freezes). The rim
/// identity is the door's here (`geom_brep::CertifyRead::EndpointStart` 12/0/12/0),
/// as is the chart phase, as on the plate.
///
/// **This history is a record**, each paragraph in the receipt's
/// columns of its day (theorem / gated / registered / numeric, or
/// `sign_gated` by name); DECIDE-10 made the first three one column,
/// `symbolic`. A move between them recorded below is which walk
/// answered then, and is no move in today's receipt.
///
/// **DECIDE-3 takes one more of `profile::Gate::ArcSpan`**, 4/0/0/2 -> 5/0/0/1, and
/// **DECIDE-3 takes the `abs` wall the paragraph above describes.**
/// The canonical root spells `sqrt(L²)` as `|L|`, which is the atom
/// the carrier's own `abs` mints, so the radius `abs(signed_radius)`
/// and the square it used to stand against meet on ONE indeterminate
/// instead of two: `geom_brep::CertifyRead::OnSurface1` and `geom_brep::CertifyRead::OnSurface2`
/// go 81/0/0/9 -> 90/0/0/0 each, `geom_brep::CertifyRead::WitnessOnSurface1` and
/// `geom_brep::CertifyRead::WitnessOnSurface2` 9/0/0/1 -> 10/0/0/0, `profile::Gate::ArcSpan` 4/0/0/2 ->
/// 5/0/0/1 and `profile::Gate::ContactAtSharedVertex` 4/0/0/5 -> 6/0/0/3 — every
/// one of them a THEOREM, none of them a read. `profile::Gate::LineSpan` gains four
/// THEOREMS, `[0, 0, 0, 8] -> [4, 0, 0, 4]`: four of its eight
/// comparisons are between two rational CONSTANTS, and A0 now decides
/// those exactly — the fix
/// `work/decide/a0-leaves-max-and-min-of-constants-opaque` asked for.
/// The other four carry a parameter and no form settles them.
///
/// **Rule G's exact quotient takes the last of `profile::Gate::ArcSpan`**, 5/0/0/1
/// -> 6/0/0/0, a THEOREM. It was the one value-free residual on the
/// boss and the decision that bounds its ceiling:
/// `2^-59·sqrt(5)·|c + 2^59·h| − sqrt(P/Q)` with `Q = (1 + h/a)⁴`
/// dividing `P = 5a²(1 + h/a)⁶` exactly (`a = c·2^-59` the chord half,
/// `h` its deviation) — a polynomial factor both halves share, which
/// rule E's monomial cancellation does not see. Minted over the
/// quotient `5(a + h)²`, the root is the first term's atom
/// (`m10_bulge_renders.txt` carries the form uncut). Nothing else on
/// the boss, either D-tab or either control moves.
///
/// **PCERT's incidence-and-fidelity unit (PR 3812)** moves the same
/// seven `pcurve_*` rows as on the D-tab, for the same reasons; the
/// boss's own numbers: `geom_brep::EnvelopeRead::MapResidual` 0/0/37/89 -> 0/0/18/0,
/// `geom_brep::EnvelopeRead::Envelope` 0/0/3/9 -> 6/6/0/0 (every one decided by the
/// form, six theorems and six gated on a sign), the three derivation
/// rows doubled, `pcurve_fidelity_branch` new at 0/0/0/24,
/// `topo::PcurveJointRead::Branch` new at 0/0/0/18, and `topo::PcurveJointRead::Continuity`
/// 9/0/0/9 -> 9/0/6/3.
///
/// **DECIDE-9** (a product with an ungated zero factor rests on that
/// factor alone), merged in after PR 3812, makes the six gated
/// `geom_brep::EnvelopeRead::Envelope` decisions theorems: 6/6/0/0 -> 12/0/0/0. They are
/// the six `sym_9` counts on the boss (`sign_gated` 26 -> 20).
///
/// **INTENT-LITERALS PR C** (a slot holds a variable): a formula
/// written at a slot — the boss's `−chord_half` — lowers to an
/// anonymous defined variable, which the environment binds through the
/// non-finite door like every definition, so `expr_non_finite` gains
/// those bindings' theorems: 29/0/0/0 -> 33/0/0/0. Nothing else moves.
///
/// **The final non-finite check decides nothing**
/// (`expr-non-finite-asks-value-times-zero`): it asks boundedness, so
/// `expr_non_finite` (33/0/0/0) leaves the table. Nothing else moves.
///
/// **The joint pass reads its turn** (#5354's ruling): the two
/// line/arc joints' `profile::Gate::CarrierLineCircle` reads move to
/// `profile::Gate::PathJunctionTurn`, 0/3 -> 0/1 and 0/2 -> 0/4. Its fix pass reads
/// each door junction again at the shorter leg's arm once the leaving
/// leg is stored, one more for the boss's arc junction: 0/4 -> 0/5.
///
/// **INTENT stage 3 D** (a construction stands in the world by a mate
/// and the values it leaves): the copy's plane mate reads its chart,
/// which decides its three directions (`topo::PoseQueryRead::UnitNorm` 0/2 -> 0/5),
/// the two swings onto the mated direction
/// (`mate_chart_reference_antipode`, new at 2/0) and the one at-rest
/// verdict of the solved map (`solve_copy_at_identity`, new at 1/0).
/// Nothing else moves.
///
/// **A placement whose bundle reads a declared or toleranced variable
/// runs its map at the nominal** (C-5 narrowed, the orchestrator's
/// ruling), as on the parameter D-tab: `solve_copy_at_identity` leaves, `transform_rigid_*` are new
/// at 1/0 each, and the copied body's re-certification raises
/// `carrier_endpoint_*` 24 -> 30, `geom_brep::CertifyRead::MappedSource` 126
/// -> 144, `carrier_on_surface_*` 90 -> 126, `witness_*` 10 -> 14,
/// `dihedral_*` 0/80 -> 0/108, `interval_span_*` and the eleven
/// `pcurve_*` rows. Every row rose; no symbolic decision went numeric.
///
/// **Main's charts of a moved face** (merged into D): a copy whose
/// placement runs its map derives its moved faces' charts again on
/// main's pcurve rows, `geom::AzimuthCut::Chart` 0/26 -> 0/42,
/// `geom_brep::ChartClass::Orientation` 0/12 -> 0/20, `geom_brep::PlacementRead::ChartPlacement`
/// 0/52 -> 0/84, `geom_brep::ChartClass::RadialMoving` 14/12 -> 22/20,
/// `geom_brep::EnvelopeRead::Envelope` 12/0 -> 20/0, `pcurve_fidelity_branch` 0/24 ->
/// 0/40, `geom_brep::PcurveInterval::Forward` 0/12 -> 0/20, `topo::PcurveJointRead::Branch`
/// 0/25 -> 0/42 and `geom_brep::EnvelopeRead::MapResidual` 18/0 -> 36/0, as on the
/// D-tab. Under FORK-REST the boss's copy, mated and not the identity
/// bundle, runs its map, as it did under the narrowing.
///
/// Check 4 decides no whole period (PCERT B2b: a row is its placed
/// image), so `pcurve_fidelity_branch` 0/40 decides nothing (measured on
/// INTENT stage 3 D after merging main at `557e581a64`).
///
/// **D′2** (a value charts on the target space): the fold no longer
/// takes the mated direction back through the target body's motion, so
/// the chart decides one direction fewer (`topo::PoseQueryRead::UnitNorm` 0/5 -> 0/4).
/// Nothing else moved.
///
/// **Every mint reads incidence first** (D3): the cylinder wall's
/// carriers are read on the wall before they image,
/// `geom_brep::ChartIncidence::Cylinder` 16/4 and `geom_brep::ChartIncidence::Line`
/// 18/4 (both new). Nothing else moved.
///
/// **A stated image is read on its chart first**: the edge certificate's
/// stated image is read for incidence before it is metered, so
/// `geom_brep::ChartIncidence::Line` 18/4 -> 20/4, both of them theorems.
/// Nothing else moved.
///
/// **A pcurve row is read on its chart before check 3 meters it**
/// (`PcurveCache::certify`): a row the mint certifies there reads its
/// carrier a second time, `geom_brep::ChartIncidence::Cylinder` 16/4 -> 24/6 and
/// `geom_brep::ChartIncidence::Line` 20/4 -> 28/6. Nothing else moved.
///
/// **ONEHOME, a move carries its verdict** (`topo::FinishedBody::moved`): as on the D-tab, the placed copy's edges are not
/// re-certified, its rows not re-minted and it is not finished again
/// where it is taken: `carrier_on_surface` 126/0 -> 90/0 per slot,
/// `dihedral_*` 0/108 -> 0/80, `geom_brep::CertifyRead::MappedSource` 144/0 ->
/// 126/0, `geom_brep::ChartClass::RadialMoving` 22/20 -> 14/12, the other
/// `pcurve_*` rows about four in ten, `geom_brep::SectionLimbRead::HullSup` 28/0 -> 20/0.
///
/// **The decided least-turn mint** (fork 270) reads no exactness off the
/// nominal: this copy's mated directions agree, and their identity turn
/// decides its pole verdict and its conditioning like any other pair,
/// `MateRead::ChartPole` 0/1 and `least_turn_conditioning` 0/1.
///
/// **Every sweep finishes where it is built**: as on the D-tab, the rises
/// and the block at the table's end are the two extrudes' finishes. Main
/// had `geom_brep::ChartClass::CylinderAxial` 12/0,
/// `geom_brep::ContactRead::Crossing` 0/175, `geom_brep::ContactRead::Touch`
/// 0/104 and `profile::Gate::PathArcChord` 0/1 already. The edges stored as a
/// row of both walls' charts move it as they move the D-tab's.
#[test]
fn m10_bulge_the_bosss_split_at_the_nominal() {
    let tol = Tol::witness();
    let (doc, _, _) = crate::m10_10_r1_probes_interval::segment_boss(1.0, tol);
    assert_split(
        "segment_boss",
        &split_at_the_nominal(&doc, SymRules::shipped(), tol),
        &[
            (profile::Gate::ArcApexIdentity.erased(), [0, 1]),
            (profile::Gate::ArcDiameterClearance.erased(), [0, 6]),
            // The screens of its line × arc pair (the d-tab's table says how).
            (profile::Gate::ArcSpan.erased(), [6, 0]),
            (profile::Gate::CircleExtremePastArc.erased(), [0, 2]),
            (profile::Gate::ChordSide.erased(), [1, 0]),
            (profile::Gate::CircleFootPastSegment.erased(), [0, 1]),
            (editor_core::AssertionRead::Bound.erased(), [0, 1]),
            (profile::Gate::CarrierCirclesIdentity.erased(), [3, 0]),
            (geom_brep::CertifyRead::EndpointEnd.erased(), [36, 0]),
            (geom_brep::CertifyRead::EndpointStart.erased(), [36, 0]),
            (profile::Gate::CarrierLineCircle.erased(), [0, 2]),
            (geom_brep::CertifyRead::MappedSource.erased(), [144, 0]),
            (geom_brep::CertifyRead::OnSurface1.erased(), [144, 0]),
            (geom_brep::CertifyRead::OnSurface2.erased(), [144, 0]),
            (geom_brep::PoseRead::AxesParallel.erased(), [1, 0]),
            (profile::Gate::ContactAtSharedVertex.erased(), [6, 3]),
            (topo::PoseQueryRead::UnitNorm.erased(), [0, 2]),
            // The extrude's 10 edges read whole: [0, 80] -> [0, 140],
            // and the sign new (the d-tab's table says how).
            (geom_brep::WedgeRead::Arm.erased(), [0, 210]),
            (geom_brep::WedgeRead::Sign.erased(), [0, 126]),
            (geom_brep::WedgeRead::Wedge.erased(), [0, 210]),
            (sweep::ExtrusionRead::NormalComponent.erased(), [0, 2]),
            (geom_brep::IntervalSpan::Forward.erased(), [0, 36]),
            (geom_brep::IntervalSpan::Winding.erased(), [0, 18]),
            (geom_core::LeastTurn::Conditioning.erased(), [0, 1]),
            (profile::Gate::LineSpan.erased(), [2, 0]),
            (editor_core::mate::MateRead::ChartPole.erased(), [0, 1]),
            (profile::Gate::PathCircleRadius.erased(), [0, 1]),
            (profile::Gate::PathJunctionTurn.erased(), [0, 5]),
            (geom::AzimuthCut::Chart.erased(), [0, 52]),
            (geom_brep::ChartClass::Orientation.erased(), [0, 24]),
            (geom_brep::PlacementRead::ChartPlacement.erased(), [0, 104]),
            (geom_brep::ChartClass::RadialMoving.erased(), [28, 24]),
            // PCERT E1c (every mint reads incidence first, PR 5889):
            // one read per carrier, the twin re-read gone: [24, 6] -> [16, 4]
            // and [28, 6] -> [20, 4].
            (geom_brep::ChartIncidence::Cylinder.erased(), [24, 0]),
            (geom_brep::EnvelopeRead::Envelope.erased(), [32, 0]),
            (geom_brep::PcurveInterval::Forward.erased(), [0, 32]),
            (geom_brep::ChartIncidence::Line.erased(), [44, 0]),
            (topo::PcurveJointRead::Branch.erased(), [0, 50]),
            (geom_brep::EnvelopeRead::MapResidual.erased(), [18, 0]),
            // The direction mint reads the sign of its one straight
            // side's chord along its axis (audit row F43), and the
            // bulge's sign, the way its arc turns, is decided.
            (profile::Gate::SegmentDirectionAxis.erased(), [0, 1]),
            (profile::Gate::PathArcBulge.erased(), [0, 1]),
            (profile::Gate::SegmentStraightness.erased(), [2, 6]),
            // The boss's placement asks the session box of where it
            // stands (`topo::session_box_at`, PR 7088: the door that
            // places a copy asks it, its measure does not), one numeric
            // decision; and each edge's certification asks it of the
            // edge first, 24 more.
            (geom_brep::SessionBoxRead::Reach.erased(), [0, 39]),
            (geom_brep::SessionBoxRead::StoredReach.erased(), [0, 72]),
            (sweep::CosurfaceRead::SideCylinders.erased(), [2, 0]),
            // The radius witness's mint (`geom::Radius::of`, GERM's PR 7998):
            // the extrude mints each curved wall's radius through it
            // (`sweep::extrude`), two numeric decisions per document.
            (geom::RadiusMint::Convention.erased(), [0, 6]),
            // Limb 2's distance bound (C2), owed by every Intersection
            // carrier: 28 = the 14 Intersection edges (one witness each,
            // below) × 2 operands. Each a theorem on the carrier's
            // free-parameter residual (fork row 204). The within-band
            // reader's closed forms answer twelve of them first (as on
            // the D-tab): 20/0 -> 8/0. Six of the eight are lines against
            // planes, asked at their two ends (as on the D-tab): 8/0 -> 2/0.
            (geom_brep::WithinBandRead::LineEnd.erased(), [16, 0]),
            // ONEHOME (`mate::solve::admitted` removed: a placement composed
            // as motions decides no rigidity margin): the placement's seven
            // `transform_rigid_*` margins, [1, 0] each at this scalar, log no
            // row.
            (profile::Gate::VertexSeparation.erased(), [0, 8]),
            (geom_brep::CertifyRead::WitnessAtMid.erased(), [16, 0]),
            (geom_brep::CertifyRead::WitnessOnSurface1.erased(), [16, 0]),
            (geom_brep::CertifyRead::WitnessOnSurface2.erased(), [16, 0]),
            // The within-band reader's closed forms, as on the D-tab.
            (geom_brep::WithinBandRead::Coaxial.erased(), [12, 0]),
            (geom_brep::WithinBandRead::Constant.erased(), [0, 24]),
            (geom_brep::WithinBandRead::Noise.erased(), [0, 12]),
            (geom_brep::WithinBandRead::PlaneOffset.erased(), [24, 0]),
            (geom_brep::WithinBandRead::PlaneParallel.erased(), [12, 0]),
            (geom_brep::WithinBandRead::SecondHarmonic.erased(), [12, 0]),
            // What the two extrudes' finishes read of their bodies.
            (geom::AzimuthCut::Near.erased(), [0, 30]),
            (geom::CarrierRead::Clear.erased(), [0, 4]),
            (geom::CarrierRead::Gap.erased(), [8, 4]),
            (geom::ConicRead::HarmonicCrest.erased(), [0, 2]),
            (geom_brep::ChartClass::CylinderAxial.erased(), [24, 0]),
            (geom_brep::ChartIncidence::Plane.erased(), [12, 0]),
            (geom_brep::ChartIncidence::Point.erased(), [12, 0]),
            (geom_brep::ChartLoopRead::AxisInside.erased(), [0, 6]),
            (geom_brep::ChartLoopRead::JunctionClosed.erased(), [24, 0]),
            (geom_brep::ChartLoopRead::LoopTurns.erased(), [0, 6]),
            (geom_brep::ChartLoopRead::LoopWhole.erased(), [6, 0]),
            (geom_brep::ClosedBoundRead::Bound.erased(), [2, 0]),
            (geom_brep::ContactRead::Crossing.erased(), [0, 324]),
            (geom_brep::ContactRead::Touch.erased(), [0, 198]),
            (geom_brep::CylinderFaceRead::CircleOffAxis.erased(), [12, 0]),
            (geom_brep::CylinderFaceRead::CircleTilt.erased(), [12, 0]),
            (geom_brep::EdgeFacePose::Clearance.erased(), [0, 3]),
            (geom_brep::EdgePairPose::FoundRun.erased(), [0, 4]),
            (geom_brep::EdgePairPose::Gap.erased(), [0, 4]),
            (geom_brep::EdgePairPose::LevelFlat.erased(), [0, 2]),
            (geom_brep::EdgePairPose::Offset.erased(), [2, 0]),
            (geom_brep::EdgePairPose::OneCurve.erased(), [4, 0]),
            (geom_brep::EdgePairPose::Parallel.erased(), [0, 2]),
            (geom_brep::EdgePairPose::PlaneApart.erased(), [16, 0]),
            (geom_brep::EdgePairPose::RootSide.erased(), [0, 2]),
            (geom_brep::EdgePairPose::Sense.erased(), [0, 4]),
            (geom_brep::EdgePairPose::Swing.erased(), [8, 2]),
            (geom_brep::EdgePairPose::Tilt.erased(), [2, 0]),
            (geom_brep::EdgePairPose::TouchZero.erased(), [0, 4]),
            (geom_brep::EndRunRead::At.erased(), [44, 8]),
            (geom_brep::EndRunRead::Plane.erased(), [0, 4]),
            (geom_brep::EndRunRead::Run.erased(), [0, 4]),
            (geom_brep::FaceRead::AreaSide.erased(), [0, 3]),
            (geom_brep::FaceRead::CircleAxisClass.erased(), [0, 12]),
            (geom_brep::FaceRead::Extent.erased(), [0, 6]),
            (geom_brep::MeetRead::Order.erased(), [0, 12]),
            (geom_brep::MeetRead::Same.erased(), [36, 28]),
            (geom_brep::MeridianRead::Axial.erased(), [12, 0]),
            (geom_brep::MeridianRead::OnSurface.erased(), [12, 0]),
            (geom_brep::PlaneEqRead::Parallel.erased(), [0, 2]),
            (geom_brep::props::PointOrder::Coordinate.erased(), [0, 2]),
            (geom_brep::RimRead::AxisParallel.erased(), [12, 0]),
            (geom_brep::RimRead::Fit.erased(), [12, 0]),
            (geom_brep::RimRead::SpanForward.erased(), [0, 12]),
            (geom_brep::RimRead::SpanWinding.erased(), [0, 12]),
            (geom_brep::SpanRead::EndChord.erased(), [12, 36]),
            (geom_brep::SpanRead::EndSide.erased(), [0, 16]),
            (geom_brep::WallRead::Frame.erased(), [0, 4]),
            (geom_core::period::PeriodRow::NearMark.erased(), [0, 82]),
            (geom_core::period::PeriodRow::NearerEnd.erased(), [0, 8]),
            (geom_core::period::PeriodRow::WindowEnd.erased(), [0, 8]),
            (profile::Gate::PathArcChord.erased(), [0, 1]),
            (topo::AtRestRead::VolumeExact.erased(), [0, 2]),
            (topo::CensusSpeedRead::Floor.erased(), [0, 4]),
            (topo::CensusSpeedRead::Highest.erased(), [0, 4]),
            (topo::LoopTurnRead::Area.erased(), [0, 5]),
            (topo::PcurveMintRead::RowInterval.erased(), [24, 0]),
            (topo::SideAtInfinityRead::Advance.erased(), [0, 10]),
            (topo::SideAtInfinityRead::Denom.erased(), [0, 5]),
            (topo::SideAtInfinityRead::Edge.erased(), [0, 2]),
            (topo::SideAtInfinityRead::EdgeSpan.erased(), [0, 4]),
            (topo::SideAtInfinityRead::Order.erased(), [0, 8]),
            (topo::SideAtInfinityRead::Vertex.erased(), [0, 1]),
            (topo::SideAtInfinityRead::Winding.erased(), [0, 5]),
            (topo::TiedVertexRead::Ray.erased(), [12, 28]),
            (topo::TiedVertexRead::Sense.erased(), [0, 20]),
            (geom_brep::RowChannel::Harmonic.erased(), [78, 0]),
            (geom_brep::RowChannel::Slope.erased(), [3, 12]),
            (geom_brep::WedgeRead::RunsOn.erased(), [0, 68]),
            (topo::FaceNormalRead::OnChart.erased(), [12, 0]),
            (
                topo::TiedVertexRead::IntoCornerAfterLeaving.erased(),
                [4, 4],
            ),
            (
                topo::TiedVertexRead::IntoCornerBeforeArriving.erased(),
                [4, 4],
            ),
            (topo::TiedVertexRead::IntoCornerRise.erased(), [8, 16]),
            (topo::TiedVertexRead::IntoCornerStraddle.erased(), [0, 8]),
            (topo::TiedVertexRead::IntoCornerTurn.erased(), [0, 8]),
        ],
    );
}

/// The whole D-tab table for one of the two spellings:
/// [`D_TAB_AT_THE_NOMINAL`] plus `geom_brep::CertifyRead::MappedSource`.
fn d_tab_table(mapped_source: [u64; 2]) -> Vec<(geom_core::Predicate, [u64; 2])> {
    let mut out = D_TAB_AT_THE_NOMINAL.to_vec();
    out.push((geom_brep::CertifyRead::MappedSource.erased(), mapped_source));
    out
}

/// The D-tab with its bulge a literal `0.4`: [`D_TAB_AT_THE_NOMINAL`],
/// with `geom_brep::CertifyRead::MappedSource` 126/0/44/10 (188/10 since its
/// map runs, 192/6 with rule H's angle sums) — six of the
/// eighteen that used to stand went to the DOOR with SYM-5's rule E,
/// and two more with the schedule's assigned last sample.
#[test]
fn m10_bulge_the_d_tabs_literal_split_at_the_nominal() {
    let tol = Tol::witness();
    let (doc, _, _) = crate::m10_10_r2_probes_interval::d_tab(1.0, false, tol);
    assert_split(
        "d_tab (bulge a literal)",
        &split_at_the_nominal(&doc, SymRules::shipped(), tol),
        &d_tab_table([192, 6]),
    );
}

/// The D-tab with its bulge a document parameter: the same table as
/// the literal's ([`D_TAB_AT_THE_NOMINAL`]) except on ONE row. At the
/// nominal the bulge's sign is not what blocks on any of the shared
/// rows, the ring is, on the same nodes — but with SYM-5's rule E the
/// two part on `geom_brep::CertifyRead::MappedSource`: 126/0/44/10 on the
/// literal against 126/0/40/14 here, so four of the six the rule takes
/// on the literal it does not take when the bulge is a parameter. The
/// sign
/// entered, where the dyadic control showed it, through the carrier's
/// span while that was spelled `4·atan|b|`: `abs(b)` and
/// `sqrt(1 + abs(b)²)` against the pushforward's `sqrt(1 + b²)`. The
/// span is now the stored sweep signed by the decided turn
/// (`sweep`'s `arc_span`), one `atan b` atom on both sides, and this
/// row's split did not move with it: the ring blocks first. The sign
/// still rides in the radius `abs(L(1+b²)/(4b))`. With the normal form
/// in lowest terms (`work/sym/the-mitres-feet-distance-freezes-at-sym.md`)
/// six more are theorems here (`[166, 14] -> [172, 8]`); the literal's
/// `[174, 6]` did not move.
#[test]
fn m10_bulge_the_d_tabs_parameter_split_at_the_nominal() {
    let tol = Tol::witness();
    let (doc, _, _) = crate::m10_10_r2_probes_interval::d_tab(1.0, true, tol);
    assert_split(
        "d_tab (bulge a parameter)",
        &split_at_the_nominal(&doc, SymRules::shipped(), tol),
        &d_tab_table([190, 8]),
    );
}
