//! **Contact verification** — the C4 per-class tables, executable.
//!
//! Each door reads a face pair's geometry as the glue door reads it
//! and returns a verdict: the class holds, on its margin; a definite
//! "no", on the row that decided it and its reading; or in band. Each
//! class states two lists, and this module is where each becomes code:
//!
//! - *must-verify-DEFINITE* — the geometry must definitely satisfy
//!   these;
//! - *rulings* — definite counter-evidence, a typed row.
//!
//! An in-band margin on either list escalates: nothing is bridged. A
//! ruling is a verdict, not a contradiction: only a record at rest is
//! contradicted by one (`ValidationError::ContactContradicted`).
//!
//! `Rest` goes down the carrier ladder ([`rest_pair_verdict`],
//! [`mod@geom_brep::carrier_eq`]), `Tangent` down the jet schedule
//! ([`tangent_pair_relation`]).
//!
//! **One `Tangent` table, two readings** (`tangent_table`): a contact
//! claims opposed senses and a void crescent ([`tangent_locus_relation`]);
//! the glue door's tangency ([`tangency_reading`]) claims neither. Both
//! read the second-order margin `κ_rel` as the glue door does: it must
//! be definite (jet-determinate), and in band, or exactly zero at an
//! isolated point, it escalates. A rim the glue door glues a junction
//! (the routing's π seam, opposite departures, both operands' rim edges
//! convex) never reaches this table: the door decides the rim's identity
//! and its wedge, as tier 3 decides the edge it becomes, and a G1 tube
//! chain's neutral meridian points are no question there. Any other rim
//! both faces end on is read here along its whole turn, as a tangency.
//!
//! **The Tangent lane reuses the jet machinery, it does not restate
//! it.** `tangent_jet`, `tangent_certificate_lane`,
//! `tangent_span_bounds` (the drift), the certification schedule's own
//! stations (`schedule_param`) and C2's limb 2 for the witness between
//! samples (`NurbsLane::tangent_witness`) all come from `geom_brep` — the lane
//! this gates on is the certificate's own, which is C3's order-k boundary
//! as a fact about the code rather than a promise about it. Outside the lane, this
//! reads [`TangentVerdict::NotCertifiable`]: an order-k > 1 contact
//! has no record type, so it gets no verdict either.
//!
//! **What this lane does NOT check, named** (C4's "definite crossing
//! (II_rel definitely indefinite)"): a crossing at first order, the
//! surfaces running into each other's material at a sample, is the
//! touch's negative side (`touching`), and a crossing between two
//! tangent samples whose normals agree at one and oppose at the other
//! is [`TangentRuling::SidesMixed`]; a crossing at second order is
//! decided only through the transverse `κ_rel` the jet computes along
//! the locus tangent's perpendicular. A full second-fundamental-form
//! indefiniteness test over all tangent directions needs machinery
//! that does not exist yet. The honest consequence: a tangency whose
//! relative shape operator is indefinite only in a direction the jet
//! does not sample passes every arm this lane runs. The list of rulings
//! is narrower than C4's, and a configuration outside the sampled
//! direction is missed.

use geom::Curve3;
use geom_brep::{
    CERT_SAMPLES, PairSide, SampledSeparation, schedule_param, tangent_certificate_lane,
    tangent_jet, tangent_span_bounds,
};
use geom_core::{Band, Decide, Decided, Indeterminate, Margin, Sign};

use crate::body::Body;
use crate::contact::{
    ContactRefusal, ContactVerifyRead, ContactVerifyUnraisedRead, RestRow, RestRuling, RestVerdict,
    TangentInBand, TangentMargin, TangentRow, TangentRuling, TangentVerdict, Uncertified,
};
use crate::entity::FaceKey;

use crate::carrier_pair::PairVerdict;
use geom_brep::CarrierEqError;

/// **The `Rest` contact door**: do these two faces rest on one
/// carrier, opposed? The table (C4): one carrier through the face-pair
/// door's reading ([`crate::carrier_pair::carrier_pair_decided`]), plus opposed
/// senses. [`RestVerdict::Rest`] carries the margin the carrier was
/// decided one on.
///
/// **Aligned senses rule it out** ([`RestRow::SensesAligned`]). Two
/// faces on one carrier whose material sides agree are not in contact:
/// they are the same material, or one contains the other (the C1 lemma).
/// The carrier ladder reports that honestly as `SameOriented`, a
/// legitimate and exercised answer at the classification/merge site
/// (flush walls); only a claim of contact rules it out. Two carriers
/// ([`RestRow::TwoCarriers`]) carry the reading of the point known on a
/// face that stands past the band from the other's carrier, where one
/// was read, with its side where its reading is signed (one read by an
/// unsigned distance has none, and the ruling quotes no decision); a
/// sense is a bit, and two kinds decide no point.
///
/// # Errors
///
/// [`ContactRefusal`] — escalation (a pair read in band), not
/// certifiable where no point inside either face is known
/// ([`PAIR_INSIDE_UNREAD`]), or a configuration outside the class's
/// certificate lane.
pub fn rest_pair_verdict<T: geom_brep::ScalarLanes>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    band: Band,
) -> Result<RestVerdict, ContactRefusal> {
    let outcome =
        crate::carrier_pair::carrier_pair_decided(a, fa, b, fb, band).map_err(|unread| {
            // A kind outside the inventory has no description to
            // compare: nothing is read. An extent that cannot be read is
            // a reading that failed.
            match unread {
                crate::carrier_pair::PairUnread::OutsideInventory => {
                    ContactRefusal::NotCertifiable {
                        what: geom_brep::carrier_eq::OUTSIDE_REST_INVENTORY,
                        reach: crate::contact::ContactReach::NoLane,
                    }
                }
                crate::carrier_pair::PairUnread::Extent(_) => ContactRefusal::NotCertifiable {
                    what: crate::merge_faces::extent_unread!("a recorded face's"),
                    reach: crate::contact::ContactReach::Unread,
                },
                super::carrier_pair::PairUnread::InsideDisagrees { .. } => {
                    ContactRefusal::NotCertifiable {
                        what: "a point placed inside a recorded face stands past the band off \
                               the face's own cover: two readings of the face disagree (its sense \
                               against its loops, or its boundary off its own carrier)",
                        reach: crate::contact::ContactReach::Unread,
                    }
                }
            }
        })?;
    let ruled = |row, by| Ok(RestVerdict::Ruled(RestRuling { row, by }));
    match outcome {
        Ok(PairVerdict::One(verdict)) if !verdict.aligned() => {
            Ok(RestVerdict::Rest(verdict.margin()))
        }
        Ok(PairVerdict::One(_)) => ruled(RestRow::SensesAligned, None),
        // A point past the band read by an unsigned distance has no
        // side: the ruling then quotes no decision.
        Ok(PairVerdict::Two(parted)) => ruled(
            RestRow::TwoCarriers,
            parted.side().map(|side| {
                geom_core::SettledSign {
                    sign: side.into(),
                    margin: parted.margin(),
                }
                .named(crate::CarrierPairRead::SomePoint.erased())
            }),
        ),
        Ok(PairVerdict::TwoKinds) => ruled(RestRow::TwoCarriers, None),
        // Neither says the two do not rest: two faces on two patches of
        // one surface that overlap in part have no one record.
        Ok(PairVerdict::NoOneRecord(_) | PairVerdict::NetsUndecided(_)) => {
            Err(ContactRefusal::NotCertifiable {
                what: "two spline faces are not decided on one surface",
                reach: crate::contact::ContactReach::NoLane,
            })
        }
        Err(CarrierEqError::Escalated { diag, .. }) => Err(ContactRefusal::Escalated { diag }),
        // No point inside either face is known: nothing was read that a
        // move of the faces would decide, so this is no escalation.
        Err(CarrierEqError::Undecided {
            coincidence: geom_brep::CoincidenceMeasure::Unread(_),
            ..
        }) => Err(ContactRefusal::NotCertifiable {
            what: PAIR_INSIDE_UNREAD,
            reach: crate::contact::ContactReach::Unread,
        }),
        Err(CarrierEqError::Undecided { coincidence, .. }) => Err(ContactRefusal::Escalated {
            diag: coincidence.reported(),
        }),
    }
}

/// What the `Rest` door says of a pair the face-pair door left unread
/// ([`geom_brep::CoincidenceMeasure::Unread`]).
const PAIR_INSIDE_UNREAD: &str = "no point is known inside either face of the pair: \
     their boundaries read in band against each other's carriers, and the placement door placed \
     no point inside either face (a face too thin or degenerate for one is a common reason)";

/// **The Tangent verify door** — C4's `Tangent` table run over the
/// jet schedule.
///
/// Per sample on the certification schedule (`geom_brep::schedule_param`:
/// the nine stations, and the finer schedules a span past ε is read
/// again on, [`tangent_table`]):
///
/// - **must-verify-DEFINITE**: the two surfaces touch, their
///   separation along the shared normal within ε (`touching` at each
///   sample, and between samples a bound of the separation over the
///   whole span, [`geom_brep::TouchMargin`]); the witness lies within ε of each surface (`on_surface_at`
///   at each sample, C2's limb 2 between them); and the two outward normals are parallel
///   within the derived angle at lever arm `1/κ_rel`, the C7 threshold
///   verbatim, and definitely OPPOSED;
/// - **rules out** ([`TangentVerdict::Ruled`]): definite separation or
///   definite crossing (the separation definitely positive or negative),
///   a bad witness (a residual definitely nonzero where the pair
///   touches), definite normal independence (`sin θ` definitely nonzero
///   at that arm, or the normals perpendicular), or aligned normals at
///   a tangent sample (containment, not tangency);
/// - **is in band**: an in-band margin on ANY arm (the touch at a
///   sample or between them, a residual, limb 2, the senses, first-order
///   parallelism, the second-order `κ_rel`, in band or exactly zero), and
///   the drift still in band on the finest schedule;
/// - **is not certifiable**, every other reading decided: limb 2's bound
///   not reaching the band ([`Uncertified::WitnessUnbounded`]), a scalar
///   with no lane to read it through ([`Uncertified::NoLane`], a dual), a
///   circle off a torus's or cone's axis ([`Uncertified::DriftUnargued`]),
///   or the drift still beyond the band on the finest schedule.
///
/// Limb 2 and the drift are the edge certifier's own readings, so the
/// discipline between samples is shared rather than mirrored.
/// [`TangentVerdict::Touch`] carries the touch's margin
/// ([`tangent_locus_relation`]). Its lever arms reach over the two
/// faces' meet ([`TouchReach`]), and a face whose cover does not read
/// refuses (`NotCertifiable`).
#[allow(clippy::too_many_arguments)]
pub fn tangent_pair_relation<T: Decide + crate::props::AtRestPolicy>(
    a: &Body<T>,
    fa: FaceKey,
    b: &Body<T>,
    fb: FaceKey,
    carrier: &Curve3<T>,
    t0: T,
    t1: T,
    band: Band,
) -> Result<TangentVerdict, ContactRefusal> {
    // This is a public door, so a stale face key is the caller's input
    // and refuses typed.
    let (face_a, face_b) = (
        a.face(fa).ok_or(ContactRefusal::NotCertifiable {
            what: "the A-side face does not resolve",
            reach: crate::contact::ContactReach::Unread,
        })?,
        b.face(fb).ok_or(ContactRefusal::NotCertifiable {
            what: "the B-side face does not resolve",
            reach: crate::contact::ContactReach::Unread,
        })?,
    );
    // The arms reach over the two faces' meet, as the glue door's and the
    // census's do; a face whose cover does not read refuses.
    let faces = crate::faces_meet::faces_meet((a, fa), (b, fb), band)
        .map_err(|_| crate::touch_at_rest::MEET_UNREAD)?;
    let reach = crate::touch_at_rest::touch_reach_of(&faces, (carrier, (t0, t1)), band)
        .map_err(|_| crate::touch_at_rest::MEET_UNREAD)?;
    Ok(tangent_locus_relation_within(
        face_a.expect_described(),
        face_a.sense().same_sense(),
        face_b.expect_described(),
        face_b.sense().same_sense(),
        carrier,
        (t0, t1),
        Some(reach),
        band,
    ))
}

/// [`tangent_pair_relation`]'s body, at the SURFACE level: the two
/// oriented surfaces (each with its face's material-side bit), the
/// locus and its parameter range.
///
/// The face-level door resolves keys and calls this; the geometry is
/// all here, so a fixture can drive the C4 table on raw surfaces
/// without building a body around a configuration whose whole point is
/// the surface pair. One ladder, two entry points.
///
/// A CONTACT claims two materials touching along the locus, so where
/// `κ_rel` is definitely nonzero its sign is read against the material
/// sides too ([`geom_brep::TangentJet::material_bend`]): the two sheets must
/// leave the locus apart, the gap between them void, never crossing so
/// that their materials overlap (an internal tangency whose senses put
/// both materials in the crescent between the walls). A definite
/// overlap rules it out ([`TangentRow::Overlap`]).
/// [`TangentVerdict::Touch`] carries the margin the touch was decided
/// on: a bound of the signed separation between samples
/// (`ContactVerifyRead::Touch`), the margin a verified pair's row records.
#[allow(clippy::too_many_arguments)]
#[must_use]
pub fn tangent_locus_relation<T: Decide + crate::props::AtRestPolicy>(
    s1: &geom::Surface<T>,
    sense1: bool,
    s2: &geom::Surface<T>,
    sense2: bool,
    carrier: &Curve3<T>,
    t0: T,
    t1: T,
    band: Band,
) -> TangentVerdict {
    tangent_locus_relation_within(s1, sense1, s2, sense2, carrier, (t0, t1), None, band)
}

/// [`tangent_locus_relation`] with its lever arms capped from above by
/// `reach`, the extent the verdict is used over, where the caller names
/// one: its diameter for every arm but the second order's, and its reach
/// across the locus for that ([`table_extent`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn tangent_locus_relation_within<T: Decide + crate::props::AtRestPolicy>(
    s1: &geom::Surface<T>,
    sense1: bool,
    s2: &geom::Surface<T>,
    sense2: bool,
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    reach: Option<TouchReach<T>>,
    band: Band,
) -> TangentVerdict {
    tangent_table(
        s1,
        sense1,
        s2,
        sense2,
        carrier,
        (t0, t1, reach),
        Claim::MaterialsOpposed,
        band,
    )
}

/// **The boolean glue door's tangency**: the C4 `Tangent` table along
/// `carrier` with no claim about the materials. It keeps the touch, the
/// witness on both surfaces, first-order parallelism and the
/// second-order margin, which must be DEFINITE (jet-determinate). The
/// outward normals may agree or oppose, so long as they do one along
/// the whole locus, and the crescent between the sheets may be void or
/// shared.
///
/// The touch is read at every sample of the held locus, the residual
/// every carrier owes however its pair decided its tangency: a pair's
/// pose decides whether the surfaces are tangent and where
/// (`geom_brep::pair_section::gap`), not that the held rim stands within
/// ε of both all the way round, so a rim of a pair its pose decides
/// tangent can still escalate here. A rim the glue door glued a
/// junction is never read here.
#[allow(clippy::too_many_arguments)]
pub(crate) fn tangency_reading<T: Decide + crate::props::AtRestPolicy>(
    s1: &geom::Surface<T>,
    sense1: bool,
    s2: &geom::Surface<T>,
    sense2: bool,
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    reach: Option<TouchReach<T>>,
    band: Band,
) -> TangentVerdict {
    tangent_table(
        s1,
        sense1,
        s2,
        sense2,
        carrier,
        (t0, t1, reach),
        Claim::TangencyAlone,
        band,
    )
}

/// **The extent a face pair's touch along its locus is read over**
/// (`crates/topo/README.md`, tier 3′): the two faces' meet, read two ways
/// ([`crate::touch_at_rest::touch_reach_of`], the one constructor). The readings that
/// move in every direction are levered at the meet's diameter. Along a
/// line, and round a coaxial circle, the two carriers do not part, so the
/// second order, a sagitta across the locus, is levered at how far both
/// faces run off it ([`geom_brep::shared_run()`]).
#[derive(Clone, Copy, Debug)]
pub struct TouchReach<T: geom_core::Real> {
    /// The meet's diameter.
    pub(crate) whole: geom_core::Lever<T>,
    /// How far both faces run off the locus, decided.
    pub(crate) across: geom_brep::SharedRun<T>,
    /// How far both run on each side of it, where the faces' runs read.
    pub(crate) sides: Option<crate::touch_at_rest::RunSides<T>>,
}

/// **The arm the table's second order reads at** ([`table_extent`]).
#[derive(Clone, Copy, Debug)]
enum SecondArm<T: geom_core::Real> {
    /// A sagitta levered at this length off the locus.
    Beside(geom_core::Lever<T>),
    /// No second order along the locus is read, and the pair holds its
    /// tangency on the first-order readings: the faces' run off it is
    /// Zero, or their interiors share no length of it and cross it at a
    /// point (`SharedRun::NoLength`).
    LocusOnly,
    /// The faces' run off the locus is in the band: the second order
    /// reads in band.
    Sliver(TangentInBand),
}

/// The caps [`table_extent`] reads: `(extent, second, far)`.
type TableCaps<T> = (geom_core::Lever<T>, SecondArm<T>, Option<SecondArm<T>>);

/// The caps on the table's lever arms ([`tangent_table`]), `(extent,
/// second, far)`: the first caps every arm but the second order's, and
/// the second is the second order's ([`SecondArm`]), at the near end of
/// the faces' run where `far` is its far end and they differ. With no
/// `reach` both are the locus's extent over `[t0, t1]`, which its samples
/// span: the surface-level door ([`tangent_locus_relation`]), which knows
/// no faces, the glue door's overlaps that are no length, and its rim arm
/// with the bend's reading ([`bend_changes_sign`]). With one, `extent` is
/// the larger of the locus's extent and the meet's diameter, and the
/// second order is levered at the faces' shared run off the locus
/// ([`TouchReach`]), each from above over what the verdict is consumed
/// on, the run at both ends of its enclosure.
///
/// # Errors
///
/// [`Uncertified::RunUnread`] where the faces' run off the locus cannot be
/// read: no wider extent stands in for it; [`Uncertified::RunStraddles`]
/// where its two ends decide apart.
fn table_extent<T: Decide>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    reach: Option<TouchReach<T>>,
) -> Result<TableCaps<T>, Uncertified> {
    let locus = geom_brep::edge_extent_sup(carrier, t0, t1);
    let Some(reach) = reach else {
        return Ok((locus, SecondArm::Beside(locus), None));
    };
    let (second, far) = match reach.across {
        geom_brep::SharedRun::Arm(arm) => match arm.beside() {
            None => (SecondArm::LocusOnly, None),
            Some((near, far)) => {
                let one = (far.length() - near.length()).point_value() == Some(0.0);
                (
                    SecondArm::Beside(near),
                    (!one).then_some(SecondArm::Beside(far)),
                )
            }
        },
        // Faces that share no length of the locus cross it at a point:
        // no second order along it is read.
        geom_brep::SharedRun::NoLength => (SecondArm::LocusOnly, None),
        geom_brep::SharedRun::InBand(diag) => (
            SecondArm::Sliver(TangentInBand::Lower(TangentMargin::of(diag))),
            None,
        ),
        geom_brep::SharedRun::Straddles => return Err(Uncertified::RunStraddles),
        geom_brep::SharedRun::Unread(_) => return Err(Uncertified::RunUnread),
    };
    Ok((locus.max(reach.whole), second, far))
}

/// **Whether the table's reading `in_band` is a bend that changes
/// sign along `carrier`**: the table refused on its second-order row
/// (`ContactVerifyRead::SecondOrder`), and on the certification schedule over `[t0, t1]`
/// the signed relative curvature `κ_rel` reads definitely positive at one
/// sample and definitely negative at another ([`signs_both_ways`]), each
/// levered as the table levers it. Only a change of sign is asked, so it
/// is read in no face's material frame ([`geom_brep::TangentJet::bend`]).
///
/// **The tangency is the caller's premise**, not this reading's: the
/// table stops at its first refusing sample, so it has not read the
/// first-order rows at every sample. The glue door asks this only of a
/// rim the routing read as the seam all round
/// ([`crate::rim_wedge::RimRouting::Seam`]: tangent planes, outward
/// normals aligned, at every station). There `κ_rel` is continuous along
/// the rim, so opposite signs pass through zero between them and the
/// sheets cross there, a decided pose that no tolerance makes one contact.
/// The schedule is the table's first, not its refinement
/// (`work/tang/the-bend-sign-reading-keeps-its-own-copy-of-the-tables-schedule.md`).
/// A rim's table names no reach, so its arm is the rim's own extent
/// ([`table_extent`]).
#[allow(clippy::too_many_arguments)]
pub(crate) fn bend_changes_sign<T: Decide>(
    in_band: &TangentInBand,
    s1: &geom::Surface<T>,
    s2: &geom::Surface<T>,
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> bool {
    match in_band {
        TangentInBand::Read(why) if why.decision() == ContactVerifyRead::SecondOrder => {}
        TangentInBand::Read(_) | TangentInBand::NoLength(_) | TangentInBand::Lower(_) => {
            return false;
        }
    }
    let Ok((_, SecondArm::Beside(across), _)) = table_extent(carrier, (t0, t1), None) else {
        unreachable!("a table with no reach levers its second order at the locus's extent")
    };
    signs_both_ways((0..CERT_SAMPLES).map(|i| {
        let (p, tau) = carrier.ders1(schedule_param(t0, t1, i, CERT_SAMPLES));
        let arm = geom_brep::folded_lever(s1, s2, p, across);
        tangent_jet(s1, s2, p, tau)
            .bend()
            .decide(ContactVerifyUnraisedRead::BendSign, arm, band)
            .map(|decided| decided.sign)
            .map_err(geom_core::Escalation::erased)
    }))
}

/// Whether `readings` hold a definite positive and a definite negative.
/// A zero, an in-band reading and a poisoned one are evidence of neither
/// sign.
fn signs_both_ways(readings: impl IntoIterator<Item = Result<Sign, Indeterminate>>) -> bool {
    let mut seen = [false; 2];
    for reading in readings {
        match reading {
            Ok(Sign::Positive) => seen[0] = true,
            Ok(Sign::Negative) => seen[1] = true,
            // discard: not-a-search — a station whose signed bend is in band or poisoned is no
            // evidence of either sign; where no two stations decide opposite signs the table's own
            // in-band reading is the refusal, kept whole (and a poisoned datum is the table's to
            // refuse on its own rows).
            Ok(Sign::Zero) | Err(_) => {}
        }
    }
    seen == [true, true]
}

/// What the table is asked to verify.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Claim {
    /// A contact: senses opposed and the crescent void (C4's `Tangent`).
    MaterialsOpposed,
    /// A tangency alone, claiming nothing of the materials.
    TangencyAlone,
}

/// The C4 `Tangent` table along `carrier` over `[t0, t1]` under `claim`,
/// its lever arms capped by the two caps of [`table_extent`]: with
/// `reach`, the larger of the locus's extent and the meet's diameter for
/// every arm but the second order's, and the meet's reach across the
/// locus for that; without, the locus's extent for both.
///
/// A pass whose only unsettled reading is the curvature drift between
/// samples ([`Unsettled::Sag`]) is read again on a schedule twice as
/// fine, its drift half as large, up to [`REFINE_HALVINGS`] times; the
/// passes it supersedes keep their verdicts and drop their escalations
/// (`k_stats::splice_superseded`). Every sample decided, the witness
/// between samples is C2's limb 2 against each surface and the touch the
/// pair's signed separation ([`span_witness`]), read once over the
/// locus. Then the drift refuses where it has no argument
/// ([`Uncertified::DriftUnargued`]), and past the finest schedule where
/// it does not reach: an in-band reading is that reading, and one beyond
/// the band is the certificate not reaching the span
/// ([`Uncertified::SagUnreached`]).
#[allow(clippy::too_many_arguments)]
fn tangent_table<T: Decide + crate::props::AtRestPolicy>(
    s1: &geom::Surface<T>,
    sense1: bool,
    s2: &geom::Surface<T>,
    sense2: bool,
    carrier: &Curve3<T>,
    (t0, t1, reach): (T, T, Option<TouchReach<T>>),
    claim: Claim,
    band: Band,
) -> TangentVerdict {
    // The lane gate FIRST: the lane is the certificate's own, so a
    // configuration whose span bounds do not exist gets no
    // per-sample verdict either — refusing here is the order-k
    // boundary, not a missing feature.
    if !tangent_certificate_lane(carrier, s1, s2) {
        return TangentVerdict::NotCertifiable(Uncertified::OutsideLane);
    }
    // The caps from above on every lever arm the schedule uses
    // ([`table_extent`]): without them a planar carrier's curvature lever
    // arm is `f64::MAX` and every angular margin reads definite at a lever
    // no configuration is consumed over. From above, because the parallel
    // reading's Zero is what verifies the contact; for the second order a
    // longer arm reads definite sooner, so its cap is the region both
    // faces occupy, not either face's reach.
    let (extent, second, far) = match table_extent(carrier, (t0, t1), reach) {
        Ok(caps) => caps,
        Err(why) => return TangentVerdict::NotCertifiable(why),
    };
    let at = |second| {
        tangent_table_at(
            (s1, sense1),
            (s2, sense2),
            (carrier, t0, t1),
            (extent, second),
            claim,
            band,
        )
    };
    let Some(far) = far else {
        return at(second);
    };
    at_both_ends([second, far], at)
}

/// **The table over a run that is an enclosure**, read by `at` at its near and
/// its far end. It answers only where the two agree ([`same_answer`]); where
/// they do not, the refusal rests on both.
///
/// **Of two that agree, the far one is the record.** What the arm moves is
/// the second order's readings and how often the schedule is halved for them,
/// and a longer arm moves each one way. So where the two ends record one list
/// of verdicts every member's run between them records it too, once, and the
/// near one is dropped. Two that agree may still record apart, as where both
/// refuse in band on one row and a reading ahead of it is decided at one arm
/// alone. A member then records either, so the near one's verdicts stay, and
/// its escalations are superseded.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the table's near end read with its far end: dropped where the two record alike, superseded where they only agree, spliced where a refusal rests on both"
)]
fn at_both_ends<T: geom_core::Real>(
    ends: [SecondArm<T>; 2],
    at: impl Fn(SecondArm<T>) -> TangentVerdict,
) -> TangentVerdict {
    let [near, far] = ends.map(|arm| geom_core::k_stats::sealed(|| at(arm)));
    let agree = same_answer(near.look(), far.look());
    let alike = {
        let (near, far) = (near.recorded(), far.recorded());
        near.verdicts == far.verdicts && near.marks == far.marks
    };
    let far = far.splice();
    if !agree {
        let _refused = near.splice();
        return TangentVerdict::NotCertifiable(Uncertified::RunStraddles);
    }
    let _far_says_it = if alike {
        near.dropped_under("F99")
    } else {
        near.superseded()
    };
    far
}

/// Whether the table read at the two ends of the faces' run answers
/// alike: the same verdict, ruled on the same row and sign, in band at
/// both, or refused for the same reason.
fn same_answer(a: &TangentVerdict, b: &TangentVerdict) -> bool {
    match (a, b) {
        (TangentVerdict::Touch(_), TangentVerdict::Touch(_))
        | (TangentVerdict::InBand(_), TangentVerdict::InBand(_)) => true,
        (TangentVerdict::NotCertifiable(x), TangentVerdict::NotCertifiable(y)) => x == y,
        (TangentVerdict::Ruled(x), TangentVerdict::Ruled(y)) => match (x, y) {
            (TangentRuling::Row { row: r, by: p }, TangentRuling::Row { row: q, by: o }) => {
                r == q && p.sign == o.sign
            }
            (TangentRuling::SidesMixed { .. }, TangentRuling::SidesMixed { .. }) => true,
            _ => false,
        },
        _ => false,
    }
}

/// [`tangent_table`] at one arm of its second order: its passes, the
/// witness between samples, and its verdict.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: one arm's pass of the second order, superseded where the drift alone answers, spliced where the pass is the answer"
)]
fn tangent_table_at<T: Decide + crate::props::AtRestPolicy>(
    (s1, sense1): (&geom::Surface<T>, bool),
    (s2, sense2): (&geom::Surface<T>, bool),
    (carrier, t0, t1): (&Curve3<T>, T, T),
    (extent, second): (geom_core::Lever<T>, SecondArm<T>),
    claim: Claim,
    band: Band,
) -> TangentVerdict {
    // Off the axis of a torus or cone the drift has no argument, so no
    // pass reads it, and no finer schedule is read for it.
    let mut argued = None;
    let mut halvings = 0;
    let settled = loop {
        let samples = (CERT_SAMPLES - 1) * (1 << halvings) + 1;
        // The drift reads the carrier and the step and never where the
        // span stands on it, so the schedule's first span bounds every
        // one.
        let span_end = schedule_param(t0, t1, CERT_SAMPLES - 1, samples);
        let Some(bounds) = tangent_span_bounds(s1, s2, carrier, t0, span_end) else {
            return TangentVerdict::NotCertifiable(Uncertified::NoSpanBounds);
        };
        let argued = *argued.get_or_insert_with(|| bounds.argued_drift(band));
        let mut sag_runs = geom_core::k_stats::OpenRuns::default();
        let (pass, log) = geom_core::k_stats::detached(|| {
            tangent_pass(
                (s1, sense1),
                (s2, sense2),
                (carrier, t0, t1, samples),
                argued.unwrap_or_else(|_| T::zero()),
                (extent, second),
                claim,
                band,
                &mut sag_runs,
            )
        });
        let refine =
            matches!(pass, Err(Unsettled::Sag(..))) && halvings < REFINE_HALVINGS && argued.is_ok();
        // The drift's own runs: what a drift-only answer rests on, and
        // nothing a refusal or a finer pass does.
        if refine || !matches!(pass, Err(Unsettled::Sag(..))) {
            sag_runs.passed("a refusal or a finer pass answers, and not the drift");
        } else {
            sag_runs.stands();
        }
        if refine {
            geom_core::k_stats::splice_superseded(log);
            halvings += 1;
            continue;
        }
        geom_core::k_stats::splice(log);
        match pass {
            Err(Unsettled::Ruled(ruling)) => return TangentVerdict::Ruled(ruling),
            Err(Unsettled::InBand(diag)) => return TangentVerdict::InBand(diag),
            Err(Unsettled::Sag(reading, agree)) => break (Some(reading), agree),
            Ok(agree) => break (None, agree),
        }
    };
    let (settled, agree) = settled;
    // The touch reads the faces as the samples did (`touching`): the
    // second reversed where the outward normals agree, which they do, or
    // do not, along the whole locus.
    let sides = [(s1, sense1), (s2, sense2 != agree)];
    let touch = match span_witness(sides, carrier, (t0, t1), band) {
        Ok(touch) => touch,
        Err(verdict) => return verdict,
    };
    if let Some(Err(surface)) = argued {
        return TangentVerdict::NotCertifiable(Uncertified::DriftUnargued(surface));
    }
    match settled {
        None => TangentVerdict::Touch(touch),
        Some(reading) => reading.map_or(
            TangentVerdict::NotCertifiable(Uncertified::SagUnreached),
            TangentVerdict::InBand,
        ),
    }
}

/// **The witness and the touch between samples** (C7): C2's limb 2 of
/// `carrier` against each surface over `params`, through the scalar's
/// certification lane, then the touch, the pair's separation `ε₁d₁ + ε₂d₂`
/// (each `dᵢ` the carrier's signed distance from its surface, `εᵢ` its
/// face's side as `sides` gives it) bounded over the span
/// ([`geom_brep::TouchMargin`]) and decided at ε (`ContactVerifyRead::Touch`, the edge
/// certifier's `geom_brep::CertifyRead::TangentGapHullSup`). Returns the touch's margin.
///
/// A measured miss of the witness at a break of the composite rules the
/// pair out on that side ([`TangentRow::Off`]), as a sample's does; an
/// escalated or undecided limb is in band; a bound that does not reach
/// the band, or no bound, is [`Uncertified::WitnessUnbounded`], and a
/// scalar with no lane (a dual) reads [`Uncertified::NoLane`].
fn span_witness<T: Decide + crate::props::AtRestPolicy>(
    sides: [(&geom::Surface<T>, bool); 2],
    carrier: &Curve3<T>,
    params: (T, T),
    band: Band,
) -> Result<geom_core::MarginDiag, TangentVerdict> {
    use geom_brep::{AnalyticRung3Refusal as Refusal, NurbsLaneOf};
    let Some(lane) = T::nurbs_lane() else {
        return Err(TangentVerdict::NotCertifiable(Uncertified::NoLane));
    };
    let unread = |refusal| match refusal {
        Refusal::Escalated { cause, .. } | Refusal::Stalled { cause, .. } => {
            TangentVerdict::InBand(TangentInBand::Lower(TangentMargin::of(cause)))
        }
        _ => TangentVerdict::NotCertifiable(Uncertified::WitnessUnbounded),
    };
    for ((s, _), side) in sides.into_iter().zip([PairSide::First, PairSide::Second]) {
        lane.tangent_witness(carrier, params, s, band)
            .map_err(|refusal| match refusal {
                // Limb 2 measures a distance, not a side: its miss is the
                // floor of `|d|`, reported positive. No reader takes a side
                // off an `Off` ruling (`TangentRuling::fact` reads its row).
                Refusal::Limb { margin, .. } => TangentVerdict::Ruled(TangentRuling::Row {
                    row: TangentRow::Off(side),
                    by: geom_core::SettledSign {
                        sign: Sign::Positive,
                        margin,
                    },
                }),
                other => unread(other),
            })?;
    }
    let touch = lane
        .tangent_touch(carrier, params, sides, band)
        .map_err(unread)?;
    // The separation is signed (`ε₁d₁ + ε₂d₂`): either sign past the
    // band is a gap the witness does not close.
    match touch.decide(ContactVerifyRead::Touch, band) {
        Ok(Decided {
            sign: Sign::Zero,
            margin,
            ..
        }) => Ok(margin),
        Ok(Decided { .. }) => Err(TangentVerdict::NotCertifiable(
            Uncertified::WitnessUnbounded,
        )),
        Err(why) => Err(TangentVerdict::InBand(TangentInBand::Read(why))),
    }
}

/// How many times [`tangent_table`] halves its schedule's step before a
/// span bound refuses: sixty-four spans to each of the nine-sample
/// schedule's, the sag down by 4096.
// work-bound: cap — the sag is left unsettled: a boolean refuses as `BooleanError::TangencyUnsupported`, and the census as `ContactRefusal::NotCertifiable`
pub const REFINE_HALVINGS: u32 = 6;

/// Why a pass of the table did not settle.
enum Unsettled {
    /// A ruling no finer schedule changes.
    Ruled(TangentRuling),
    /// An in-band reading no finer schedule changes.
    InBand(TangentInBand),
    /// Every sample decided, and the curvature drift between them keeping
    /// the second order from deciding: its reading where it was in band,
    /// `None` where beyond; and whether the outward normals agree along
    /// the locus.
    Sag(Option<TangentInBand>, bool),
}

/// [`TangentRuling::Row`] on `row`, as a pass ends.
fn ruled(row: TangentRow, by: Decided) -> Unsettled {
    Unsettled::Ruled(TangentRuling::Row { row, by: by.into() })
}

/// One pass of [`tangent_table`] on a uniform `samples`-point schedule
/// over `[t0, t1]`, `drift` its certified curvature drift between
/// samples. Answers whether the outward normals agree along the locus.
#[allow(clippy::too_many_arguments)]
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the second and first orders and the sag arm, each held until the pass knows which one its outcome rests on"
)]
fn tangent_pass<T: Decide>(
    (s1, sense1): (&geom::Surface<T>, bool),
    (s2, sense2): (&geom::Surface<T>, bool),
    (carrier, t0, t1, samples): (&Curve3<T>, T, T, u32),
    drift: T,
    (extent, second): (geom_core::Lever<T>, SecondArm<T>),
    claim: Claim,
    band: Band,
    sag_runs: &mut geom_core::k_stats::OpenRuns,
) -> Result<bool, Unsettled> {
    // The first tangent sample's senses: whether its outward normals
    // agree, and the reading that decided it.
    let mut sides: Option<(bool, Decided)> = None;
    // The drift left unsettled is the pass's answer only where every
    // other reading on every sample decides: a later verdict or
    // escalation answers instead. An in-band reading stands before one
    // beyond the band.
    let mut sag: Option<Option<TangentInBand>> = None;
    let mut unsettled = |reading: Option<TangentInBand>| {
        if !matches!(sag, Some(Some(_))) {
            sag = Some(reading.or(sag.flatten()));
        }
    };
    for i in 0..samples {
        let t = schedule_param(t0, t1, i, samples);
        let (p, tau) = carrier.ders1(t);
        let (r1, r2) = (
            geom_brep::implicit_residual(s1, p),
            geom_brep::implicit_residual(s2, p),
        );
        // (1) Which way the two outward normals point, metered over the extent
        // as the edge certifier reads it (`geom_brep::CertifyRead::TangentGapOrientation`,
        // through the same door): a surface curving on a scale near ε
        // still has an orientation, and its refusal is the second-order
        // arm's, below. Perpendicular normals past an extent decided
        // positive are definite normal INDEPENDENCE, C4's first trigger;
        // whether the faces' materials agree or oppose is read against
        // the claim once the sample reads tangent (3).
        let arm = geom_brep::folded_lever(s1, s2, p, extent);
        // The second order's arm: a sagitta across the locus at the
        // faces' shared run ([`TouchReach`]), none where they meet only on
        // it ([`SecondArm`]).
        let sag_arm = match second {
            SecondArm::Beside(run) => Some(geom_brep::folded_lever(s1, s2, p, run)),
            SecondArm::LocusOnly | SecondArm::Sliver(_) => None,
        };
        let reading = geom_brep::gradient_alignment(
            ContactVerifyRead::Opposed,
            s1,
            s2,
            p,
            [
                geom_brep::FaceSense::of_same_sense(sense1),
                geom_brep::FaceSense::of_same_sense(sense2),
            ],
            extent,
            band,
        )
        .map_err(|why| {
            Unsettled::InBand(match why {
                geom_brep::AlignmentUnread::Cosine(why) => TangentInBand::Read(why),
                geom_brep::AlignmentUnread::Lever(why) => {
                    TangentInBand::NoLength(TangentMargin::of(why.erased()))
                }
            })
        })?;
        let senses = reading.decided();
        let agree = match reading.alignment() {
            geom_brep::GradientAlignment::Same => true,
            geom_brep::GradientAlignment::Reversed => false,
            geom_brep::GradientAlignment::Perpendicular => {
                return Err(ruled(TangentRow::Independent, senses));
            }
        };
        // (2) The touch, before the witness: the pair's separation
        // along the shared normal ([`touching`]), its orientation σ the
        // one (1) decided, the second face read as reversed where the
        // normals agree so the touch reads one convention.
        touching(r1, sense1, r2, sense2 != agree, band)?;
        // The witness on both surfaces at the sample ([`on_surface_at`]);
        // between samples it is limb 2's ([`span_witness`]).
        on_surface_at(PairSide::First, r1, band)?;
        on_surface_at(PairSide::Second, r2, band)?;
        let jet = tangent_jet(s1, s2, p, tau);
        // The second order is read before the first, whose lever it picks
        // ([`geom_brep::TangentJet::parallelism`]), and acted on after it
        // (4): it must not refuse before a first-order defect has spoken.
        // Both run detached, so an escalation reaches the frame's log only
        // where the outcome rests on it. A run in the band is the second
        // order in band; a pair meeting only on the locus reads none.
        let mut second_order_run = geom_core::k_stats::OpenRuns::default();
        let second_order = second_order_run.hold(|| match second {
            SecondArm::Sliver(diag) => Some(Err(diag)),
            SecondArm::LocusOnly => None,
            SecondArm::Beside(_) => sag_arm.map(|sag_arm| {
                jet.separation_past(drift)
                    .decide(ContactVerifyRead::SecondOrder, sag_arm, band)
                    .map_err(TangentInBand::Read)
            }),
        });
        // Past its drift, so apart at the sample too: the drift is never
        // negative.
        let past_drift = matches!(
            second_order,
            Some(Ok(Decided {
                sign: Sign::Positive,
                ..
            }))
        );
        let sampled = match (second_order, sag_arm) {
            (Some(_), _) if past_drift => SampledSeparation::Decided(Sign::Positive),
            (Some(_), Some(sag_arm)) => {
                let (at, log) = geom_core::k_stats::detached(|| {
                    jet.separation()
                        .decide(ContactVerifyUnraisedRead::SecondOrderAt, sag_arm, band)
                });
                // This verdict is the answer's only record: a splice that
                // dropped it would let two runs answer differently unseen.
                geom_core::k_stats::splice_superseded(log);
                SampledSeparation::of(&at)
            }
            (Some(_), None) | (None, _) => SampledSeparation::NotRead,
        };
        // (3) First-order tangency, the edge certifier's own margin at its
        // own lever. Without a definitely positive second order it is
        // still the first-order verdict here, so an in-band reading
        // escalates; there it only names a refusal already made.
        let parallel = jet.parallelism(sampled, arm);
        let (first_order, first_order_log) = geom_core::k_stats::detached(|| {
            crate::validate::decide_reported(ContactVerifyRead::Parallel, parallel, band)
        });
        let first_zero = matches!(
            first_order,
            Ok(Decided {
                sign: Sign::Zero,
                ..
            })
        );
        // An in-band second-order reading is overruled when the
        // first-order reading refuses on its own: a definite defect
        // rules the pair out, and an in-band one is the escalation
        // returned. Only a verified first order leaves the outcome
        // resting on it. With `κ_rel` decided at the sample and only its
        // drift bound between samples keeping the margin from deciding,
        // the second order is the schedule's to settle (its run kept with
        // the drift's).
        let deferred =
            !past_drift && first_zero && sampled == SampledSeparation::Decided(Sign::Positive);
        if deferred {
            sag_runs.append(second_order_run);
        } else if matches!(second_order, Some(Err(_))) && !first_zero {
            second_order_run.passed("the first order refuses on its own");
        } else {
            second_order_run.stands();
        }
        geom_core::k_stats::splice(first_order_log);
        match first_order {
            Ok(
                by @ Decided {
                    sign: Sign::Positive | Sign::Negative,
                    ..
                },
            ) => return Err(ruled(TangentRow::Parallel, by)),
            Ok(_) => {}
            // First-order tangency is must-verify-DEFINITE (C4's first
            // list): an in-band angular defect escalates.
            Err(diag) => return Err(Unsettled::InBand(TangentInBand::Read(diag))),
        }
        // (3′) The senses, at a sample read tangent. A contact's outward
        // normals must point at each other, since aligned normals on a
        // shared tangency are containment (the C1 lemma, one dimension
        // down from C3's patch clause). A tangency takes either, but one
        // along the whole locus: two tangent samples whose normals agree
        // at one and oppose at the other are a definite crossing between
        // them.
        if agree && claim == Claim::MaterialsOpposed {
            return Err(ruled(TangentRow::SensesAligned, senses));
        }
        match sides {
            None => sides = Some((agree, senses)),
            Some((first, at)) if first != agree => {
                return Err(Unsettled::Ruled(TangentRuling::SidesMixed {
                    at: [at, senses],
                }));
            }
            Some(_) => {}
        }
        // (4) The second-order margin. Definitely positive is the jet
        // certificate's own verdict; an in-band κ_rel escalates, and an
        // exact zero at an isolated neutral point is the gate's
        // rejection, minted only where the refusal quotes it.
        let Some(second_order) = second_order else {
            // The faces meet only on the locus (`SecondArm::LocusOnly`):
            // they bound no region beside it, so there is no second order
            // to read and no crescent between them, under either claim. A
            // contact, like a tangency, holds on the first-order readings
            // alone (`[ev]` PR 9384: "hold their tangency on the
            // first-order readings alone"); its senses were read opposed
            // at (3′).
            continue;
        };
        match second_order {
            // A definite κ_rel has a definite sign: the sheets leave the
            // locus one above the other, and a contact's materials must
            // be on the outer sides of that pair, not between it.
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) if claim == Claim::MaterialsOpposed => {
                let Some(sag_arm) = sag_arm else {
                    unreachable!("a definite second order was levered at a run")
                };
                let crescent = jet.material_bend(geom_brep::FaceSense::of_same_sense(sense1));
                match crescent.decide(ContactVerifyRead::Overlap, sag_arm, band) {
                    Ok(Decided {
                        sign: Sign::Negative,
                        ..
                    }) => {}
                    Ok(by) => return Err(ruled(TangentRow::Overlap, by)),
                    Err(diag) => return Err(Unsettled::InBand(TangentInBand::Read(diag))),
                }
            }
            Ok(Decided {
                sign: Sign::Positive,
                ..
            }) => {}
            // The schedule's to settle: an in-band reading stands as the
            // sag's, a decided one as none.
            Ok(_) if deferred => unsettled(None),
            Err(diag) if deferred => unsettled(Some(diag)),
            Ok(decided) => {
                return Err(Unsettled::InBand(TangentInBand::Read(
                    geom_core::k_stats::gate_rejection(
                        ContactVerifyRead::SecondOrder,
                        decided,
                        band,
                        geom_core::SizedPass::Positive,
                    ),
                )));
            }
            Err(diag) => return Err(Unsettled::InBand(diag)),
        }
    }
    // Every sample read its senses or returned, and there are samples.
    let Some((agree, _)) = sides else {
        unreachable!("a pass of {samples} samples read no senses")
    };
    match sag {
        None => Ok(agree),
        Some(reading) => Err(Unsettled::Sag(reading, agree)),
    }
}

/// **The touch at a sample**: the two surfaces' separation along their
/// shared normal, read off the witness point's residuals `r1`, `r2`.
///
/// `s = r₁ − σ·r₂`, σ the sign of the two implicit gradients'
/// alignment, which the senses' reading decided: with the outward
/// normals opposed σ is the senses' `−ε₁ε₂` (εᵢ = ±1 the face's bit),
/// and `ε₁·s = ε₁r₁ + ε₂r₂` is the sum of the witness's heights above
/// each face (a residual read along the face's outward normal):
/// positive where the surfaces stand apart, negative where each runs
/// into the other's material. The witness's position along the normal
/// cancels, so a witness between the two surfaces reads their whole gap
/// rather than each half of it.
///
/// - Zero passes; the span between samples is the caller's line.
/// - A definite sign rules the pair out ([`TangentRow::Gap`], its
///   margin signed: where the senses oppose, positive is C4's definite
///   separation and negative its definite crossing; where they agree,
///   the sign says which sheet stands over the other).
/// - In band escalates: the touch is MUST-VERIFY-DEFINITE (C4).
///
/// Returns the signed separation.
fn touching<T: Decide>(
    r1: T,
    sense1: bool,
    r2: T,
    sense2: bool,
    band: Band,
) -> Result<T, Unsettled> {
    let height = |r: T, sense: geom_brep::FaceSense| sense.signed(r);
    let separation = height(r1, geom_brep::FaceSense::of_same_sense(sense1))
        + height(r2, geom_brep::FaceSense::of_same_sense(sense2));
    match crate::validate::decide_reported(ContactVerifyRead::Gap, Margin::of(separation), band) {
        Ok(Decided {
            sign: Sign::Zero, ..
        }) => Ok(separation),
        Ok(by) => Err(ruled(TangentRow::Gap, by)),
        Err(diag) => Err(Unsettled::InBand(TangentInBand::Read(diag))),
    }
}

/// **The witness on a surface at a sample**: `r` the sample's implicit
/// residual on `side`'s surface.
///
/// - verified, `r` within ε;
/// - ruled out, `r` definitely nonzero ([`TangentRow::Off`]): a measured
///   point of the witness off the surface is a miss. The pair has already
///   been read touching there ([`touching`]), so the miss is the
///   witness's, a bad cache;
/// - escalated in band.
///
/// MUST-VERIFY-DEFINITE (C4): "the witness within ε of each surface".
/// Between samples the claim is limb 2's ([`span_witness`]).
fn on_surface_at<T: Decide>(side: PairSide, r: T, band: Band) -> Result<(), Unsettled> {
    let row = TangentRow::Off(side);
    match crate::validate::decide_reported(row.predicate(), Margin::of(r), band) {
        Ok(Decided {
            sign: Sign::Zero, ..
        }) => Ok(()),
        Ok(by) => Err(ruled(row, by)),
        Err(why) => Err(Unsettled::InBand(TangentInBand::Read(why))),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom::Surface;
    use geom_core::Tol;
    use geom_core::{Point3, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn plane(o: [f64; 3], n: [f64; 3]) -> Surface<f64> {
        Surface::Plane {
            frame: geom::Frame::new(
                Point3::from_array(o),
                Vec3::from_array(n),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
    }

    fn line(o: [f64; 3], d: [f64; 3]) -> geom::Curve3<f64> {
        geom::Curve3::line(
            Point3::from_array(o),
            geom::stated_direction(Vec3::from_array(d)),
        )
    }

    /// The certified-lane row: a cylinder resting on a plane, tangent
    /// along the contact ruling. Every must-verify condition is
    /// DEFINITE, so the contact verifies.
    #[test]
    fn cylinder_on_plane_verifies_definite_through_the_jet_loop() {
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let flat = plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let ruling = line([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        // Cylinder outward points away from its axis, so at z = 0 it
        // is −ẑ; the plane's face normal is +ẑ. Opposed.
        let read = tangent_locus_relation(&cyl, true, &flat, true, &ruling, -1.0, 1.0, band());
        assert!(matches!(read, TangentVerdict::Touch(_)), "{read:?}");
    }

    /// The independence row: a sphere and a plane through its equator.
    /// The locus lies on BOTH surfaces, so nothing is separated — but the
    /// normals there are definitely INDEPENDENT (radial versus axial),
    /// which is a transverse intersection, not a tangency.
    #[test]
    fn definite_normal_independence_rules_the_contact_out() {
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let flat = plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let equator = geom::Curve3::circle(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let read = tangent_locus_relation(
            &sphere,
            true,
            &flat,
            false,
            &equator,
            0.0,
            std::f64::consts::TAU,
            band(),
        );
        let TangentVerdict::Ruled(TangentRuling::Row {
            row: TangentRow::Independent,
            by,
        }) = read
        else {
            panic!("expected the independence row, got {read:?}");
        };
        assert_eq!(by.sign, Sign::Zero, "perpendicular normals: {by:?}");
    }

    /// **Perpendicular normals over a collapsed locus are no verdict.**
    /// The independence row's sphere and plane, read over a stretch of the
    /// equator far under the band: the normals' cosine levered by the
    /// locus's extent reads zero whatever the angle between them, so it is
    /// independence only past an extent decided positive, and the
    /// collapsed one refuses on that gate (`geom_brep::WedgeRead::AlignmentLever`).
    /// Red if a collapsed extent rules the pair definitely independent.
    #[test]
    fn perpendicular_normals_over_a_collapsed_locus_refuse() {
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let flat = plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let equator = geom::Curve3::circle(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let span = band().zero() * 1e-3;
        let read = tangent_locus_relation(&sphere, true, &flat, false, &equator, 0.0, span, band());
        let TangentVerdict::InBand(diag) = read else {
            panic!("a collapsed locus refuses, not {read:?}");
        };
        assert!(
            matches!(diag, TangentInBand::NoLength(_)),
            "the lever gate refuses: {diag:?}"
        );
        assert_eq!(
            diag.diag().predicate,
            geom_brep::WedgeRead::AlignmentLever.erased(),
            "the lever gate refuses: {diag:?}"
        );
    }

    /// **An exactly zero relative curvature escalates.** Two coincident
    /// opposite-sense planes are tangent along every line in them, and
    /// their relative curvature is EXACTLY zero everywhere, where the jet
    /// certificate is honestly indeterminate: the contact refuses typed,
    /// never silently passes.
    #[test]
    fn exact_kappa_zero_escalates() {
        let up = plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let down = plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let along = line([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        let read = tangent_locus_relation(&up, true, &down, false, &along, -1.0, 1.0, band());
        assert!(matches!(read, TangentVerdict::InBand(_)), "{read:?}");
    }

    /// Outside the certified lane there is no verdict at all — the
    /// lane is the certificate's own (C3's order-k boundary), so a cone
    /// tangency refuses typed rather than being sampled.
    #[test]
    fn outside_the_lane_refuses_typed_rather_than_sampling() {
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(
                Point3::new(0.0, 0.0, 2.0),
                Vec3::new(0.0, 0.0, -1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            geom::ConeSlope::fixture_half_angle(0.5),
        ));
        let flat = plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let along = line([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        assert!(matches!(
            tangent_locus_relation(&cone, true, &flat, true, &along, -1.0, 1.0, band()),
            TangentVerdict::NotCertifiable(Uncertified::OutsideLane)
        ));
    }

    /// The on-surface gate at a sample: within ε verifies, a definite
    /// residual rules the witness off that surface on its own sign, and an
    /// in-band one escalates on the sample's own predicate. Between
    /// samples the claim is limb 2's, which no sample reading pads.
    #[test]
    fn on_surface_at_a_sample_reads_the_sample_alone() {
        let b = band();
        let (eps, big) = (b.zero(), 2.0 * b.escalate());
        let off = TangentRow::Off(PairSide::Second);
        for (r, why) in [(0.0, "an exact sample"), (0.9 * eps, "within ε")] {
            assert!(on_surface_at(PairSide::Second, r, b).is_ok(), "{why}");
        }
        for (r, sign) in [(big, Sign::Positive), (-big, Sign::Negative)] {
            match on_surface_at(PairSide::Second, r, b) {
                Err(Unsettled::Ruled(TangentRuling::Row { row, by })) => {
                    assert_eq!(row, off, "r = {r:e}: the surface's own row");
                    assert_eq!(by.sign, sign, "r = {r:e}: the miss's sign");
                }
                other => panic!(
                    "r = {r:e}: a definite miss rules: {:?}",
                    other.err().is_some()
                ),
            }
        }
        match on_surface_at(PairSide::Second, 3.0 * eps, b) {
            Err(Unsettled::InBand(diag)) => {
                assert_eq!(
                    diag.diag().predicate,
                    off.predicate().erased(),
                    "the sample's own"
                );
            }
            other => panic!("an in-band sample escalates: {:?}", other.err().is_some()),
        }
    }

    /// **Two tubes sharing a meridian: the witness clears through limb
    /// 2, and the certificate stops at the drift gate.** Two tubes of one
    /// minor radius whose spines kiss at `(1, 0, 0)` share the meridian
    /// circle there, the G1 tube chain's junction: every point of it lies
    /// on both tori, so limb 2 against each clears on any span, and the
    /// touch with it. The circle is off both tori's axes, where the drift
    /// bound has no argument, so a span every sample of which decides is
    /// not certifiable on that ground, the first torus named, and no
    /// finer schedule is read for it. The whole circle passes through the
    /// meridian's poles, where the two tubes osculate (`κ_rel` exactly
    /// zero at a sample), and that second-order reading answers first, as
    /// an escalation.
    #[test]
    fn a_shared_meridian_clears_its_witness_and_stops_at_the_drift_gate() {
        let b = band();
        let torus = |x: f64| Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(x, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(1.0, 0.1, geom_core::Tol::witness()),
        };
        let (near, far) = (torus(0.0), torus(2.0));
        let meridian = geom::Curve3::circle(
            Point3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::Size::fixture(0.1),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let tau = core::f64::consts::TAU;
        let lane = geom_brep::NurbsLane::<f64>::certified();
        // The arc about the outer equator, a quarter radian short of each
        // pole.
        let arc = core::f64::consts::PI - 0.5;
        for s in [&near, &far] {
            let got = lane.tangent_witness(&meridian, (-0.5 * arc, 0.5 * arc), s, b);
            assert_eq!(got, Ok(()), "limb 2 clears the shared meridian");
        }
        let read = |t0: f64, t1: f64| {
            tangency_reading(&near, true, &far, true, &meridian, (t0, t1), None, b)
        };
        let span = read(-0.5 * arc, 0.5 * arc);
        assert_eq!(
            span,
            TangentVerdict::NotCertifiable(Uncertified::DriftUnargued(geom::SurfaceKind::Torus)),
            "the arc about the equator stops at the drift gate"
        );
        // The lane's other `NotCertifiable` is the contact's own refusal,
        // not the drift's: a carrier outside the lane.
        let outside = geom::Curve3::line(
            Point3::new(1.1, 0.0, 0.0),
            geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
        );
        assert!(
            matches!(
                tangency_reading(&near, true, &far, true, &outside, (0.0, 0.1), None, b),
                TangentVerdict::NotCertifiable(Uncertified::OutsideLane)
            ),
            "a line on two tori is outside the lane"
        );
        let bracket = geom_core::k_stats::Bracket::open();
        let whole = read(0.0, tau);
        let log = bracket.finish();
        match whole {
            TangentVerdict::InBand(diag) => {
                assert!(
                    log.escalations.iter().any(|e| e.source == diag.diag()),
                    "the rejection the refusal quotes is on the log: {diag:?}"
                );
                assert_eq!(
                    diag.diag().predicate,
                    ContactVerifyRead::SecondOrder.erased()
                );
            }
            other => panic!("the whole circle osculates at the poles: {other:?}"),
        }
    }

    /// **A rim the pair's pose reads tangent can still escalate along
    /// the rim**, and both answers are right. Two pipe bends joined G1
    /// along the tube circle at `(2, 0, 0)` (cores of `R = 2` and
    /// `1.5` in planes `0.7` rad apart, tubes of `0.5`), the second's
    /// tube `0.6ε` wider and moved `0.6ε` along `x`: the cores' least
    /// distance and the tube level stand within the zero band of each
    /// other, so the pose's critical gap decides the pair tangent; the
    /// first bend's rim circle stands `1.2ε` off the second torus on its
    /// outer side, which the oracle (the exact distance from the rim's
    /// points to the second torus) measures too, so no edge certified at
    /// ε runs along it and the touch escalates.
    #[test]
    fn a_rim_the_pose_reads_tangent_can_still_escalate_along_the_rim() {
        let b = band();
        let e = b.zero();
        let torus = |c: Point3<f64>, a: Vec3<f64>, big: f64, r: f64| {
            let a = a.normalize();
            Surface::Torus {
                frame: geom::Frame::new(c, a, a.orthonormal_basis().0),
                ring: geom::RingTorus::fixture(big, r, geom_core::Tol::witness()),
            }
        };
        let first = torus(Point3::origin(), Vec3::new(0.0, 0.0, 1.0), 2.0, 0.5);
        let alpha = 0.7f64;
        let inward = Vec3::new(-alpha.cos(), 0.0, alpha.sin());
        let (bend_center, bend_axis) = (
            Point3::new(2.0 + 0.6 * e, 0.0, 0.0) + inward * 1.5,
            inward.cross(Vec3::new(0.0, 1.0, 0.0)).normalize(),
        );
        let bend = torus(bend_center, bend_axis, 1.5, 0.5 + 0.6 * e);
        let rim = geom::Curve3::circle(
            Point3::new(2.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::Size::fixture(0.5),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let pose = geom_brep::TorusTorusPose::decide(&first, &bend, b).expect("two tori");
        assert!(
            matches!(pose, Ok(ref p) if matches!(p.gap(), geom_brep::TorusGap::Tangent { .. })),
            "the pose decides the pair tangent: {pose:?}"
        );
        let off = (0..360)
            .map(|k| {
                let q = rim.eval(core::f64::consts::TAU * f64::from(k) / 360.0);
                let d = q - bend_center;
                let h = d.dot(bend_axis);
                ((d - bend_axis * h).norm() - 1.5).hypot(h) - (0.5 + 0.6 * e)
            })
            .fold(0.0f64, |far, d| far.max(d.abs()));
        assert!(off > e, "the rim stands {off:e} off the second torus");
        for sense in [true, false] {
            match tangency_reading(
                &first,
                true,
                &bend,
                sense,
                &rim,
                (0.0, core::f64::consts::TAU),
                None,
                b,
            ) {
                TangentVerdict::InBand(diag) => {
                    assert_eq!(diag.diag().predicate, ContactVerifyRead::Gap.erased());
                }
                other => panic!("the touch along the rim: {other:?}"),
            }
        }
    }

    /// A unit cylinder resting on the plane `z = 0` with its axis lifted
    /// to `z = 1 + gap` (a negative gap sinks it in), read along the
    /// line at height `z = witness` under the ruling: the pair's touch
    /// and the witness's place are set apart.
    fn lifted_cylinder_on_plane(gap: f64, witness: f64) -> TangentVerdict {
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0 + gap),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let flat = plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let along = line([0.0, 0.0, witness], [1.0, 0.0, 0.0]);
        tangent_locus_relation(&cyl, true, &flat, true, &along, -1.0, 1.0, band())
    }

    /// **The touch is read on the pair, not on each half of it.** A
    /// witness halfway between two surfaces stands within each by half
    /// their gap, so two residual rows each pass where the gap is under
    /// 2ε; the separation `s = r₁ − σ·r₂` reads the whole gap.
    ///
    /// - 1.8ε apart: each residual is 0.9ε, within ε; the gap is in
    ///   band and escalates under its own name.
    /// - 15ε apart: the gap is definite, a separation (positive), and
    ///   rules the pair out. Each residual (7.5ε) is in band, so a
    ///   decider reading only the residuals escalates here.
    /// - 15ε into each other: the gap is definite and negative, a
    ///   crossing.
    #[test]
    fn a_witness_between_the_surfaces_reads_their_whole_gap() {
        let eps = band().zero();
        match lifted_cylinder_on_plane(1.8 * eps, 0.9 * eps) {
            TangentVerdict::InBand(diag) => {
                assert_eq!(
                    diag.diag().predicate,
                    ContactVerifyRead::Gap.erased(),
                    "1.8ε: {diag:?}"
                );
            }
            other => panic!("1.8ε apart escalates on the gap: {other:?}"),
        }
        for (gap, sign, what) in [
            (15.0, Sign::Positive, "separation"),
            (-15.0, Sign::Negative, "crossing"),
        ] {
            match lifted_cylinder_on_plane(gap * eps, 0.5 * gap * eps) {
                TangentVerdict::Ruled(TangentRuling::Row {
                    row: TangentRow::Gap,
                    by,
                }) => {
                    assert_eq!(by.sign, sign, "{what}: the reading's sign names it: {by:?}");
                    assert!(
                        !by.margin.is_invalid(),
                        "{what}: the measured margin: {by:?}"
                    );
                }
                other => panic!("{what} by 15ε is ruled out on the gap: {other:?}"),
            }
        }
    }

    /// **A witness off a touching pair is a bad witness, not a gap.**
    /// Displaced 11ε along the shared normal, the witness is 11ε out of
    /// the cylinder and 11ε above the plane, and the two heights cancel
    /// in the gap: the pair touches. The residual row rules it out,
    /// naming the first surface it reads.
    #[test]
    fn a_witness_off_a_touching_pair_is_a_bad_witness() {
        let eps = band().zero();
        match lifted_cylinder_on_plane(0.0, 11.0 * eps) {
            TangentVerdict::Ruled(TangentRuling::Row { row, by }) => {
                assert_eq!(row, TangentRow::Off(PairSide::First), "{by:?}");
                assert_eq!(row.predicate(), ContactVerifyRead::OffFirst);
            }
            other => panic!("a witness 11ε off is ruled out on its residual: {other:?}"),
        }
        assert!(
            matches!(lifted_cylinder_on_plane(0.0, 0.0), TangentVerdict::Touch(_)),
            "the same pair read along its ruling"
        );
    }

    /// A pin in a bore, radii `1` and `1 + δ`, axes along z, placed so
    /// the two walls cross at angle `φ` along a z-line (they touch along
    /// it at `φ = 0`). `δ` is set so the second-order
    /// sagitta reads `so_in_eps · ε`; the carrier is the crossing line.
    fn pin_in_bore(so_in_eps: f64, phi: f64) -> (Surface<f64>, Surface<f64>, geom::Curve3<f64>) {
        let b = band();
        let cyl = |c: [f64; 3], radius: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::from_array(c),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        // `κ_rel = 1 − 1/R₂` across the touch, levered at the pin's
        // unit radius: the sagitta is `κ_rel / 2`.
        let kappa = 2.0 * so_in_eps * b.zero();
        let r2 = 1.0 / (1.0 - kappa);
        // The walls meet at `(−1, 0)`: the pin's outward normal there is
        // `−x̂`, and the bore's radial is that turned by `φ`.
        let (sin, cos) = phi.sin_cos();
        (
            cyl([0.0, 0.0, 0.0], 1.0),
            cyl([-1.0 + r2 * cos, r2 * sin, 0.0], r2),
            line([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        )
    }

    /// The second-order reading is decided first and acted on last, so
    /// its escalation reaches the frame's log only when the outcome
    /// rests on it: a definite first-order defect rules the pair out with
    /// an empty escalation log, and an in-band one is the log's only
    /// escalation. Where the outcome does rest on it (the first order
    /// verified), the refusal carries the reading itself.
    #[test]
    fn an_overruled_second_order_escalation_leaves_the_log() {
        let b = band();
        let read = |phi: f64| {
            let (pin, bore, along) = pin_in_bore(3.0, phi);
            // The fixture's premise, read at the first sample: the
            // second-order sagitta in band.
            let p = along.eval(-1.0);
            let jet = tangent_jet(&pin, &bore, p, Vec3::new(0.0, 0.0, 1.0));
            let drift = tangent_span_bounds(&pin, &bore, &along, -1.0, 1.0)
                .unwrap()
                .kappa_drift;
            let so = 0.5 * (jet.kappa_rel.abs() - drift);
            assert!(
                so > b.zero() && so < b.escalate(),
                "phi = {phi:e}: the second-order sagitta {so:e} is in band"
            );
            let bracket = geom_core::k_stats::Bracket::open();
            let out = tangent_locus_relation(&pin, true, &bore, false, &along, -1.0, 1.0, b);
            let log = bracket.finish();
            let escalations: Vec<_> = log.escalations.iter().map(|e| e.source).collect();
            (out, escalations)
        };
        // A definite crossing: the parallelism defect rules it out.
        let (out, escalations) = read(1e-3);
        assert!(
            matches!(
                out,
                TangentVerdict::Ruled(TangentRuling::Row {
                    row: TangentRow::Parallel,
                    ..
                })
            ),
            "a definite defect rules the pair out: {out:?}"
        );
        assert_eq!(escalations, vec![], "a ruling leaves no escalation");
        // An in-band crossing: the parallel reading is the refusal.
        let (out, escalations) = read((3.0 * b.zero()).asin());
        let TangentVerdict::InBand(diag) = out else {
            panic!("an in-band defect escalates: {out:?}");
        };
        assert_eq!(diag.diag().predicate, ContactVerifyRead::Parallel.erased());
        assert_eq!(
            escalations,
            vec![diag.diag()],
            "the refusal is the log's escalation"
        );
        // A touch: the second-order reading is the refusal.
        let (out, escalations) = read(0.0);
        let TangentVerdict::InBand(diag) = out else {
            panic!("an in-band κ_rel escalates: {out:?}");
        };
        assert_eq!(
            diag.diag().predicate,
            ContactVerifyRead::SecondOrder.erased()
        );
        assert_eq!(
            escalations,
            vec![diag.diag()],
            "the refusal is the log's escalation"
        );
    }

    /// What a tangency's two readers answer at second and first order,
    /// each refusal with the reading it quotes.
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum JetAnswer {
        Passes,
        SecondOrder(geom_core::ErrorTextReading),
        Parallel(geom_core::ErrorTextReading),
    }

    type Pair = (Surface<f64>, Surface<f64>, geom::Curve3<f64>, (f64, f64));

    /// `pair`'s edge certificate, over the locus's extent as the table with
    /// no reach reads it.
    fn certify(
        (s1, s2, carrier, (t0, t1)): &Pair,
    ) -> Result<geom_brep::EdgeCurve<f64>, geom_brep::CertifyError> {
        use geom_brep::{EdgeCurve, EdgeCurveSpec, EdgeDescriptionSpec};
        let mut surfaces = slotmap::SlotMap::<geom_brep::SurfaceKey, _>::with_key();
        let (k1, k2) = (surfaces.insert(s1.clone()), surfaces.insert(s2.clone()));
        let spec = EdgeCurveSpec {
            description: EdgeDescriptionSpec::TangentIntersection {
                pair: geom_brep::SurfacePair::new(k1, k2),
                witness: carrier.eval(geom_core::mid_param(*t0, *t1)),
            },
            carrier: geom_brep::StatedCurve::new(carrier.clone()),
            param_start: *t0,
            param_end: *t1,
        };
        EdgeCurve::certify(
            spec,
            carrier.eval(*t0),
            carrier.eval(*t1),
            |k| {
                surfaces
                    .get(k)
                    .cloned()
                    .ok_or(geom_brep::SurfaceMiss::Stale)
            },
            geom_brep::ReachBounds::exact(geom_brep::edge_extent_sup(carrier, *t0, *t1)),
            band(),
            geom_brep::NurbsLane::certified(),
        )
    }

    /// The edge certificate's answer for `pair`.
    fn certificate_answer(pair: &Pair) -> JetAnswer {
        use geom_brep::recourse::{Classified, Refused};
        use geom_brep::{CertCheck, CertifyError};
        let refusal = match certify(pair) {
            Ok(_) => return JetAnswer::Passes,
            Err(refusal) => refusal,
        };
        match refusal {
            CertifyError::NotSecondOrderSeparated {
                verdict: Refused::Zero(Classified { margin, .. }) | Refused::Negative { margin },
                ..
            } => JetAnswer::SecondOrder(margin.diagnostic_f64_for_error_text()),
            CertifyError::Escalated {
                check: CertCheck::TangentSecondOrder,
                cause,
                ..
            } => JetAnswer::SecondOrder(cause.margin.diagnostic_f64_for_error_text()),
            CertifyError::ResidualExceeded {
                check: CertCheck::TangentParallel,
                margin,
                ..
            } => JetAnswer::Parallel(margin.diagnostic_f64_for_error_text()),
            CertifyError::Escalated {
                check: CertCheck::TangentParallel,
                cause,
                ..
            } => JetAnswer::Parallel(cause.margin.diagnostic_f64_for_error_text()),
            other => panic!("the certificate refuses on neither order: {other:?}"),
        }
    }

    /// The table's answer for `pair`, claiming nothing of the materials.
    fn table_answer((s1, s2, carrier, params): &Pair) -> JetAnswer {
        match tangency_reading(s1, true, s2, true, carrier, *params, None, band()) {
            TangentVerdict::Touch(_) => JetAnswer::Passes,
            TangentVerdict::Ruled(TangentRuling::Row {
                row: TangentRow::Parallel,
                by,
            }) => JetAnswer::Parallel(by.margin.diagnostic_f64_for_error_text()),
            TangentVerdict::InBand(TangentInBand::Read(why)) => match why.decision() {
                ContactVerifyRead::SecondOrder => {
                    JetAnswer::SecondOrder(why.erased().margin.diagnostic_f64_for_error_text())
                }
                ContactVerifyRead::Parallel => {
                    JetAnswer::Parallel(why.erased().margin.diagnostic_f64_for_error_text())
                }
                other => panic!("the table reads neither order in band: {other:?}"),
            },
            other => panic!("the table refuses on neither order: {other:?}"),
        }
    }

    /// **The table and the edge certificate read one separation and one
    /// parallelism** (`geom_brep::TangentJet`): on pairs whose second
    /// order is definite, in band and zero, each crossed at angles the
    /// parallelism reads zero, in band and past the band, the two answer
    /// on the same order and quote the same margin. `κ_rel` drifts between
    /// samples on none of them
    /// (`the_lever_is_picked_at_the_sample_and_the_drift_read_past_it`). The third row stands
    /// between the parallelism's two levers: its defect is in band at
    /// `1/|κ_rel| = 2` and zero at the folded arm, the pin's radius `1`.
    ///
    /// One case is left out, where the two act apart on one reading: with
    /// no definite second order, a defect in band at the folded arm is
    /// the table's refusal, while the certificate only names a refusal by
    /// a definite one and refuses on the second order.
    #[test]
    fn the_table_and_the_edge_certificate_read_one_separation_and_one_parallelism() {
        let eps = band().zero();
        // `κ_rel = ½` off a separation of `¼`, in units of ε.
        let apart = 0.25 / eps;
        let crossed = |so: f64, sine: f64| -> Pair {
            let (pin, bore, along) = pin_in_bore(so, sine.asin());
            (pin, bore, along, (-1.0, 1.0))
        };
        // A torus's outer equator against the cylinder round it.
        let z = |radius: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let torus = Surface::Torus {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let equator = geom::Curve3::circle(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(2.5),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let (pass, second, parallel) = ("passes", "second order", "parallel");
        for (what, pair, expected) in [
            ("apart, touching", crossed(apart, 0.0), pass),
            ("apart, a zero defect", crossed(apart, 0.2 * eps), pass),
            (
                "apart, between the levers",
                crossed(apart, 0.7 * eps),
                parallel,
            ),
            (
                "apart, a definite defect",
                crossed(apart, 1e3 * eps),
                parallel,
            ),
            (
                "apart, along a rim",
                (z(2.5), torus, equator, (0.0, 0.5)),
                pass,
            ),
            ("in band, touching", crossed(3.0, 0.0), second),
            (
                "in band, a definite defect",
                crossed(3.0, 1e3 * eps),
                parallel,
            ),
            ("osculating, touching", crossed(0.3, 0.0), second),
            (
                "osculating, a definite defect",
                crossed(0.3, 1e3 * eps),
                parallel,
            ),
        ] {
            let (table, certificate) = (table_answer(&pair), certificate_answer(&pair));
            assert_eq!(
                table, certificate,
                "{what}: the table, then the certificate"
            );
            let read = match table {
                JetAnswer::Passes => pass,
                JetAnswer::SecondOrder(_) => second,
                JetAnswer::Parallel(_) => parallel,
            };
            assert_eq!(read, expected, "{what}: {table:?}");
        }
    }

    /// **The parallelism's lever is picked at the sample, and the drift is
    /// read past it.** Two walls touching along a line that leans off
    /// their common ruling, so that `κ_rel` drifts between samples: apart
    /// at each sample, and in band less the drift on a coarse schedule.
    ///
    /// - Two like radii: the defect is zero at `1/|κ_rel|` and in band at
    ///   the folded arm, so the pair is in band on its second order alone,
    ///   on the number the certificate's tube refuses on. A table that
    ///   left the drift unread would verify it.
    /// - Radii apart, leaning further: the defect is past the band at
    ///   `1/|κ_rel|` and in band at the folded arm, so it rules the pair
    ///   out.
    #[test]
    fn the_lever_is_picked_at_the_sample_and_the_drift_read_past_it() {
        let eps = band().zero();
        let walls = |r1: f64, r2: f64, off: f64, lean: f64, half: f64| -> Pair {
            let wall = |x: f64, z: f64, radius: f64| Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(x * eps, 0.0, z * eps),
                    Vec3::new(0.0, 1.0, 0.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(radius * eps, geom_core::Tol::witness()),
            };
            let long = (lean * lean + 1.0f64).sqrt();
            let along = line([0.0, 0.0, 0.0], [lean / long, 1.0 / long, 0.0]);
            let span = (-half * eps, half * eps);
            (wall(0.0, -r1, r1), wall(off, r2, r2), along, span)
        };
        let number = |margin: geom_core::MarginDiag| {
            let geom_core::ErrorTextReading::Value(x) = margin.diagnostic_f64_for_error_text()
            else {
                panic!("an f64 margin is a value: {margin:?}");
            };
            x / eps
        };
        let read = |(s1, s2, along, params): &Pair| {
            tangency_reading(s1, true, s2, true, along, *params, None, band())
        };

        let drifting = walls(
            16.080_308_697,
            19.863_553_41,
            0.617_529_254,
            0.1,
            6.813_323_742,
        );
        let table = read(&drifting);
        let TangentVerdict::InBand(TangentInBand::Read(why)) = table else {
            panic!("the second order less its drift is in band: {table:?}");
        };
        assert_eq!(why.decision(), ContactVerifyRead::SecondOrder, "{table:?}");
        let geom_brep::CertifyError::Escalated {
            check: geom_brep::CertCheck::TangentTube,
            cause,
            ..
        } = certify(&drifting).unwrap_err()
        else {
            panic!("the certificate's tube is in band");
        };
        let (table, tube) = (number(why.erased().margin), number(cause.margin));
        assert!(
            (table - tube).abs() < 1e-6 * tube,
            "the table's {table} and the tube's {tube}, in units of ε"
        );

        let leaning = walls(
            200.959_840_463,
            74.214_445_566,
            0.738_599_766,
            0.5,
            21.244_284_55,
        );
        let table = read(&leaning);
        assert!(
            matches!(
                table,
                TangentVerdict::Ruled(TangentRuling::Row {
                    row: TangentRow::Parallel,
                    ..
                })
            ),
            "a defect past the band at the sample's own lever: {table:?}"
        );
    }

    /// The verdicts a reading leaves, its escalations' number and its answer.
    fn recorded<R>(read: impl FnOnce() -> R) -> (Vec<geom_core::k_stats::Verdict>, usize, R) {
        let bracket = geom_core::k_stats::Bracket::open();
        let out = read();
        let log = bracket.finish();
        (log.verdicts, log.escalations.len(), out)
    }

    /// The table of two walls `(s1, s2, carrier, params)` as a tangency, its
    /// second order at `arm`.
    fn table_of((s1, s2, carrier, (t0, t1)): &Pair, arm: SecondArm<f64>) -> TangentVerdict {
        tangent_table_at(
            (s1, true),
            (s2, true),
            (carrier, *t0, *t1),
            (geom_brep::edge_extent_sup(carrier, *t0, *t1), arm),
            Claim::TangencyAlone,
            band(),
        )
    }

    fn beside(length: f64) -> SecondArm<f64> {
        SecondArm::Beside(geom_core::test_support::fixture_lever(length))
    }

    /// **Two ends that record one table leave one**, which is what a run of
    /// any length between them leaves: a cylinder on its tangent plane, read
    /// at arms where it touches and at arms where its second order is in band.
    /// There one escalation stands, the far end's. Red where the near end's
    /// verdicts stay beside the far's.
    #[test]
    fn a_run_read_at_both_ends_leaves_the_table_that_each_member_leaves() {
        let pair: Pair = (
            Surface::Cylinder {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 1.0),
                    Vec3::new(0.0, 1.0, 0.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            line([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            (0.0, 1.0),
        );
        // The arm at which the sagitta is four of the band's zero.
        let in_band = (8.0 * band().zero()).sqrt();
        for (near, far, open) in [(0.3, 0.5, 0), (in_band, 1.1 * in_band, 1)] {
            let run =
                recorded(|| at_both_ends([beside(near), beside(far)], |arm| table_of(&pair, arm)));
            assert!(!run.0.is_empty());
            assert_eq!(run.1, open, "from {near} to {far}: {:?}", run.2);
            for part in [0.0, 0.4, 1.0] {
                let member = beside(near + part * (far - near));
                let member = recorded(|| table_of(&pair, member));
                assert_eq!(
                    (&member.0, member.1),
                    (&run.0, run.1),
                    "from {near} to {far}"
                );
                assert!(same_answer(&member.2, &run.2));
            }
        }
    }

    /// **Two ends that agree and record apart both stay on the record**: two
    /// walls that cross their locus at a lean, refused in band on their
    /// parallelism at both ends. Their curvature at the sample is decided zero
    /// at the short arm and is in band at the long one, so a member's run
    /// between them may record either. Red where the near end's table is dropped
    /// for its answer alone. What is open is the far end's.
    #[test]
    fn ends_that_refuse_alike_and_record_apart_both_stay_on_the_record() {
        let eps = band().zero();
        let wall = |x: f64, z: f64, radius: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(x * eps, 0.0, z * eps),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(radius * eps, geom_core::Tol::witness()),
        };
        let (lean, half) = (0.1, 6.813_323_742 * eps);
        let long = f64::hypot(lean, 1.0);
        let pair: Pair = (
            wall(0.0, -16.080_308_697, 16.080_308_697),
            wall(0.617_529_254, 19.863_553_41, 19.863_553_41),
            line([0.0, 0.0, 0.0], [lean / long, 1.0 / long, 0.0]),
            (-half, half),
        );
        let ends = [4.4, 5.0].map(|arm| beside(arm * eps));
        let [near, far] = ends.map(|arm| recorded(|| table_of(&pair, arm)));
        assert!(same_answer(&near.2, &far.2), "{:?}, {:?}", near.2, far.2);
        assert_ne!(near.0, far.0);
        let run = recorded(|| at_both_ends(ends, |arm| table_of(&pair, arm)));
        assert!(same_answer(&run.2, &far.2));
        assert_eq!(
            run.0,
            [far.0, near.0].concat(),
            "the far table, then the near"
        );
        assert_eq!(run.1, far.1, "what is open");
    }

    /// **The contact table and the wedge walk read one crescent**
    /// (`geom_brep::TangentJet::material_bend`): two opposed walls whose
    /// materials share the crescent are the walk's cusp and the table's
    /// overlap on one margin, and two whose crescent is void are its slit
    /// and a touch, whichever wall comes first. The locus is four long
    /// against walls of radius 1, so the arm is the folded one and no
    /// other.
    #[test]
    fn the_contact_table_and_the_wedge_walk_read_one_crescent() {
        let cyl = |cx: f64, radius: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(cx, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let at = |x: f64| line([x, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let bored = [(cyl(0.0, 2.0), true), (cyl(1.0, 1.0), false)];
        let kissing = [(cyl(0.0, 1.0), true), (cyl(2.0, 1.0), true)];
        for (what, [a, b], along, shared) in [
            ("a bore in a disc", bored, at(2.0), true),
            ("two discs kissing", kissing, at(1.0), false),
        ] {
            for [(s1, sense1), (s2, sense2)] in [[&a, &b], [&b, &a]] {
                let table =
                    tangent_locus_relation(s1, *sense1, s2, *sense2, &along, 0.0, 4.0, band());
                let side = |surface, sense| geom_brep::SideFace {
                    surface,
                    sense: geom_brep::FaceSense::of_same_sense(sense),
                };
                let walk = geom_brep::edge_wedge_over(
                    &geom_brep::WedgeWalk::along_edge(
                        side(s1, *sense1),
                        side(s2, *sense2),
                        &along,
                        0.0,
                        4.0,
                    ),
                    geom_brep::ReachBounds::exact(geom_brep::edge_extent_sup(&along, 0.0, 4.0)),
                    band(),
                );
                let geom_brep::WedgeVerdict::End { end, margin, .. } = walk else {
                    panic!("{what}: opposed faces part at an end: {walk:?}");
                };
                if shared {
                    assert_eq!(end, geom_brep::WedgeEnd::Cusp, "{what}");
                    let TangentVerdict::Ruled(TangentRuling::Row {
                        row: TangentRow::Overlap,
                        by,
                    }) = table
                    else {
                        panic!("{what}: a shared crescent is an overlap: {table:?}");
                    };
                    assert_eq!(by.margin, margin, "{what}: one margin");
                } else {
                    assert_eq!(end, geom_brep::WedgeEnd::Slit, "{what}");
                    assert!(
                        matches!(table, TangentVerdict::Touch(_)),
                        "{what}: {table:?}"
                    );
                }
            }
        }
    }

    /// **The glue door's tangency claims neither sense nor crescent**:
    /// three tangencies along the z-line through `(2, 0)` (or `(1, 0)`),
    /// each verified by [`tangency_reading`], and the contact table's
    /// verdict beside it where the two differ. A disc of radius 1 inside one of
    /// radius 2 has its outward normals aligned; a bore of radius 1 in a
    /// disc of radius 2 has them opposed with the crescent shared by both
    /// materials; two unit discs kissing have them opposed with the
    /// crescent void.
    #[test]
    fn the_door_reads_any_sense_and_any_crescent() {
        let b = band();
        let cyl = |cx: f64, radius: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(cx, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let (fat, small) = (cyl(0.0, 2.0), cyl(1.0, 1.0));
        let at_two = line([2.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let read = |s1, sense1, s2, sense2, along| {
            matches!(
                tangency_reading(s1, sense1, s2, sense2, along, (0.0, 1.0), None, b),
                TangentVerdict::Touch(_)
            )
        };
        assert!(
            read(&fat, true, &small, true, &at_two),
            "the nested discs: aligned"
        );
        assert!(
            matches!(
                tangent_locus_relation(&fat, true, &small, true, &at_two, 0.0, 1.0, b),
                TangentVerdict::Ruled(TangentRuling::Row {
                    row: TangentRow::SensesAligned,
                    ..
                })
            ),
            "the nested discs as a contact: ruled out on the senses"
        );
        assert!(
            read(&fat, true, &small, false, &at_two),
            "the bore in the disc: opposed, the crescent shared"
        );
        assert!(
            matches!(
                tangent_locus_relation(&fat, true, &small, false, &at_two, 0.0, 1.0, b),
                TangentVerdict::Ruled(TangentRuling::Row {
                    row: TangentRow::Overlap,
                    ..
                })
            ),
            "the bore in the disc as a contact: ruled out on the crescent"
        );
        let at_one = line([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        assert!(
            read(&cyl(0.0, 1.0), true, &cyl(2.0, 1.0), true, &at_one),
            "the kissing discs: opposed, the crescent void"
        );
        // The same reading refuses what is no tangency, so the three
        // above are its verdicts and not a door left open.
        assert!(
            matches!(
                tangency_reading(
                    &cyl(0.0, 1.0),
                    true,
                    &cyl(2.5, 1.0),
                    true,
                    &at_one,
                    (0.0, 1.0),
                    None,
                    b
                ),
                TangentVerdict::Ruled(_)
            ),
            "discs a gap apart: the line is off one of them"
        );
        assert!(
            matches!(
                tangency_reading(
                    &cyl(0.0, 1.0),
                    true,
                    &cyl(1.5, 1.0),
                    true,
                    &at_one,
                    (0.0, 1.0),
                    None,
                    b
                ),
                TangentVerdict::Ruled(_)
            ),
            "overlapping discs: the line is off one of them"
        );
    }

    /// **The Villarceau probe.** A torus (`R = 2`, `r = 0.5`, about z)
    /// and its mirror image in a bitangent plane share that plane's
    /// Villarceau circle, a rim the lane admits (two round surfaces on a
    /// circle) that is a line of curvature of neither. Along it the two
    /// outward normals are each other's mirror image, so the pair is
    /// tangent at four points only: aligned where the first torus's
    /// normal lies in the plane (`t = π/2, 3π/2`), where the mirror makes
    /// `κ_rel` exactly zero, and opposed where it is the plane's normal,
    /// returned here. Every other sample is definitely not parallel.
    fn villarceau() -> (Surface<f64>, Surface<f64>, geom::Curve3<f64>, f64) {
        let (big, small) = (2.0f64, 0.5f64);
        let tilt = (small / big).asin();
        let m = Vec3::new(-tilt.sin(), 0.0, tilt.cos());
        let mirror = |v: Vec3<f64>| v - m * (2.0 * v.dot(m));
        let torus = |axis: Vec3<f64>, u_ref: Vec3<f64>| Surface::Torus {
            frame: geom::Frame::new(Point3::origin(), axis, u_ref),
            ring: geom::RingTorus::fixture(big, small, geom_core::Tol::witness()),
        };
        let (z, x) = (Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0));
        let circle = geom::Curve3::circle(
            Point3::new(0.0, small, 0.0),
            m,
            geom_core::Size::fixture(big),
            Vec3::new(tilt.cos(), 0.0, tilt.sin()),
        );
        let first = torus(z, x);
        // The opposed point: a root of the first torus's normal's component
        // across the plane's normal, in the circle's normal plane.
        let across = |t: f64| {
            let (p, tau) = circle.ders1(t);
            geom_brep::implicit_outward_normal(&first, geom_brep::FaceSense::ALONG, p)
                .vec()
                .dot(tau.cross(m).normalize())
        };
        let (mut lo, mut hi) = (3.0, 3.6);
        assert!(across(lo) * across(hi) < 0.0, "a root in [3, 3.6]");
        for _ in 0..200 {
            let mid = 0.5 * (lo + hi);
            if across(lo) * across(mid) <= 0.0 {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        (first, torus(mirror(z), mirror(x)), circle, 0.5 * (lo + hi))
    }

    /// The probe's answer, with the parallel check ahead of the sides:
    /// started anywhere on the circle, the nine-station schedule's first
    /// sample off the four tangent points ends the pass not parallel (or
    /// an aligned point's zero `κ_rel` escalates first), so no two
    /// samples read tangent with opposite senses. Started on the opposed
    /// point, the next station reads the normals aligned but not
    /// parallel: the parallel row's, which a sides comparison read ahead
    /// of it would call mixed.
    #[test]
    fn the_villarceau_rim_reads_no_two_tangent_samples_with_opposite_senses() {
        let b = band();
        let (first, second, circle, opposed) = villarceau();
        let tau = core::f64::consts::TAU;
        let parallel = |read: &TangentVerdict| {
            matches!(
                read,
                TangentVerdict::Ruled(TangentRuling::Row {
                    row: TangentRow::Parallel,
                    ..
                })
            )
        };
        for k in 0..64 {
            let t0 = tau * f64::from(k) / 64.0;
            let read = tangency_reading(
                &first,
                true,
                &second,
                true,
                &circle,
                (t0, t0 + tau),
                None,
                b,
            );
            let neutral = matches!(read, TangentVerdict::InBand(diag)
                if diag.diag().predicate == ContactVerifyRead::SecondOrder.erased());
            assert!(parallel(&read) || neutral, "started at {t0}: {read:?}");
        }
        let p = circle.eval(opposed + tau / 8.0);
        let dot = geom_brep::implicit_outward_normal(&first, geom_brep::FaceSense::ALONG, p)
            .vec()
            .dot(geom_brep::implicit_outward_normal(&second, geom_brep::FaceSense::ALONG, p).vec());
        assert!(
            dot > 0.1,
            "the next station reads the normals aligned: {dot}"
        );
        let read = tangency_reading(
            &first,
            true,
            &second,
            true,
            &circle,
            (opposed, opposed + tau),
            None,
            b,
        );
        assert!(
            parallel(&read),
            "the aligned station is not tangent: {read:?}"
        );
    }

    /// **Mixed sides are a verdict a span can reach.** A schedule over the
    /// same rim whose step is the arc from the opposed tangent point to
    /// the aligned one at `3π/2` puts its first two stations on both:
    /// each reads tangent, and their senses disagree.
    #[test]
    fn two_tangent_samples_with_opposite_senses_are_mixed_sides() {
        let b = band();
        let (first, second, circle, opposed) = villarceau();
        let step = 1.5 * core::f64::consts::PI - opposed;
        let t1 = opposed + step * f64::from(CERT_SAMPLES - 1);
        let read = tangency_reading(&first, true, &second, true, &circle, (opposed, t1), None, b);
        let TangentVerdict::Ruled(TangentRuling::SidesMixed { at }) = read else {
            panic!("two tangent samples, opposed then aligned: {read:?}");
        };
        assert_eq!(
            at.map(|d| d.sign),
            [Sign::Negative, Sign::Positive],
            "the earlier sample's reading first: {at:?}"
        );
    }

    /// **A rim whose bend changes sign is read so, and only that one**:
    /// a cylinder of radius 1 about `z` and a torus about the line
    /// through `(3, 0, 2)` along `y`, major radius 3 and minor 1, share the
    /// rim of radius 1 at `z = 2`, where the torus's curvature across the
    /// rim passes through zero at `y = ±1`. The table refuses on its
    /// second-order row, and the stations read the bend both signs. A
    /// sphere of radius 1 on the rim's centre bends one way all round, and
    /// a reading on another row is not the bend's.
    #[test]
    fn a_rim_whose_bend_changes_sign_reads_both_signs_at_its_stations() {
        let frame = |c: [f64; 3], a: [f64; 3], u: [f64; 3]| {
            geom::Frame::new(
                Point3::from_array(c),
                Vec3::from_array(a),
                Vec3::from_array(u),
            )
        };
        let cylinder = Surface::Cylinder {
            frame: frame([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let torus = Surface::Torus {
            frame: frame([3.0, 0.0, 2.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]),
            ring: geom::RingTorus::fixture(3.0, 1.0, geom_core::Tol::witness()),
        };
        let sphere = Surface::Sphere {
            frame: frame([0.0, 0.0, 2.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let rim = geom::Curve3::circle(
            Point3::new(0.0, 0.0, 2.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let turn = std::f64::consts::TAU;
        let TangentVerdict::InBand(diag) = tangency_reading(
            &cylinder,
            false,
            &torus,
            false,
            &rim,
            (0.0, turn),
            None,
            band(),
        ) else {
            panic!("the bend's zeros keep the table from certifying the rim");
        };
        assert_eq!(
            diag.diag().predicate,
            ContactVerifyRead::SecondOrder.erased(),
            "on the second-order row"
        );
        assert!(
            bend_changes_sign(&diag, &cylinder, &torus, &rim, (0.0, turn), band()),
            "the torus bends both ways across the rim"
        );
        assert!(
            !bend_changes_sign(&diag, &cylinder, &sphere, &rim, (0.0, turn), band()),
            "the sphere bends one way all round"
        );
        let b = band();
        let mid = Margin::of(f64::midpoint(b.zero(), b.escalate()));
        let elsewhere = TangentInBand::Read(
            crate::validate::decide(ContactVerifyRead::Parallel, mid, b)
                .expect_err("a margin inside the band"),
        );
        assert!(
            !bend_changes_sign(&elsewhere, &cylinder, &torus, &rim, (0.0, turn), band()),
            "a reading on another row is not the bend's"
        );
    }

    /// **Only a definite sign of each kind is a bend that changes sign**:
    /// one decided sign beside in-band stations, and every station in band
    /// (an osculating pair), read no change, so a reading that counted an
    /// escalation as either sign turns one of them.
    #[test]
    fn an_in_band_station_is_evidence_of_no_sign() {
        use Sign::{Negative, Positive, Zero};
        let in_band = || {
            Err(Indeterminate {
                margin: geom_core::MarginDiag::value(0.5 * band().zero()),
                band: band(),
                predicate: ContactVerifyUnraisedRead::BendSign.erased(),
                terminal_sliver: false,
            })
        };
        let reads = |r: Vec<Result<Sign, Indeterminate>>| signs_both_ways(r);
        assert!(
            reads(vec![Ok(Positive), in_band(), Ok(Negative)]),
            "both signs decided"
        );
        assert!(
            !reads(vec![Ok(Positive), in_band(), Ok(Positive), in_band()]),
            "one decided sign beside in-band stations"
        );
        assert!(
            !reads(vec![Ok(Negative), in_band(), Ok(Negative), in_band()]),
            "the other decided sign beside in-band stations"
        );
        assert!(
            !reads(vec![in_band(), in_band(), in_band()]),
            "every station in band, an osculating pair"
        );
        assert!(
            !reads(vec![Ok(Positive), Ok(Zero), Ok(Positive)]),
            "a decided zero is no sign"
        );
    }
}
