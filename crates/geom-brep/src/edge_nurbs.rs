//! **The residual × NURBS edge lane**: the declare-and-check
//! certification of an `Intersection` edge whose two adjacent surfaces
//! are one described NURBS patch and one analytic partner the rung-3
//! door reads by its residual in metres: a PLANE ([`plane_nurbs_limbs`]),
//! or a sphere, cylinder, cone or ring torus ([`curved_nurbs_limbs`]).
//! The NURBS × NURBS lane
//! ([`nurbs_pair_limbs`]) shares its vocabulary.
//!
//! # Declare and check
//!
//! An imported file STATES a carrier for such an edge, or a trace fitted
//! one; no closed form exists on the NURBS side to compare it against.
//! So the carrier is **evidence**: adopted as stated, then certified
//! against both surfaces, and refused typed with the measured bound when
//! it does not hold up. That is the ratified shape (Ev, PR #264) and it
//! is what this module implements — never a fit, never a widened gate.
//!
//! # What the lane proves
//!
//! Everything here is the rung-3 SSI certificate (`ssi::certify`'s
//! `certify_branch`, which [`crate::ssi`]'s `certify_rung3` opens for a
//! marched spline) applied to a **declared** carrier of any kind
//! instead of a marched one. That door already answers exactly the three
//! questions this edge class raises, so the lane supplies the one
//! ingredient a declared carrier is missing — the chart image — and
//! delegates:
//!
//! * **on-partner residual**: closed form, the analytic operand's
//!   linearized implicit residual at the fixed schedule plus its
//!   certified composite hull sup over the whole span.
//! * **on-NURBS residual**: `|C(t) − S(u*, v*)|` at a **certified foot
//!   point** ([`geom::NurbsSurface::project`], D9-fixed), and the
//!   between-samples obligation discharged by the tensor-product
//!   Bernstein composite `sup_t |S(P(t)) − C(t)|` — a whole-curve
//!   bound, not a sampled max.
//! * **transversality**: the per-sample sine of the angle between the
//!   partner's normal at the wall's foot (a plane's exact normal, a
//!   curved partner's gradient there) and the wall's normal from `ders`,
//!   reported for the caller to meter at the edge's honest lever arm,
//!   plus the uniqueness tube's own certified margin over the box chain.
//!
//! # The chart image is derived, and therefore checked
//!
//! The pcurve `P(t)` is not in the file. This lane derives it as the
//! trace and the pcurve mint do (`crate::carrier_image`): the wall's
//! foot path of the carrier, interpolated on the carrier's own knots and
//! parameter (the OQ4 identity: `P(t)` and `C(t)` are the same `t` by
//! construction), whatever the edge's other surface. It is a
//! **structure** selection in C6's `f64` lane, and stays `f64`: a
//! proposal, which the certificate enters at the caller's scalar through
//! the net entry (`geom_core::solved::admit_net`) and which certifies
//! nothing by itself. Limb 2 bounds `sup_t |S(P(t)) − C(t)|` over the whole
//! span, so an image that wanders off the true foot path inside the
//! wall's knot rectangle enlarges the bound it must pass. Limb 2 alone
//! does not hold an image to that rectangle: past the wall's rim it
//! reads the boundary cell's polynomial extension
//! (`geom_core::spline::compose::tensor`'s domain posture), and an
//! image that leaves between two nodes passes limbs 1 and 2 with the
//! carrier off the wall. Limb 3 is what refuses that carrier: its tube
//! is cut to the knot rectangle, where the arc that leaves and comes
//! back is not one arc ([`SsiError::TubeNotOneArc`]). It is the three
//! limbs together, not limb 2, that keep a wrong `P` from laundering a
//! wrong carrier.
//!
//! # Which scalars may derive this certificate
//!
//! Limbs 2 and 3 are C9 certification bounds and the foot point is a bracket
//! read, so the honest signature is
//! `T: Decide + Bounds + CertifiedEnclosure`
//! (`geom_core::Bounds`'s compound-allowlist note, M6-2), and
//! [`plane_nurbs_limbs`] carries it. That bound is the whole split: it
//! admits `f64`, the telemetry probe and the interval scalar, and it
//! does not admit `geom_core::Dual`, which may not certify (D1,
//! 2026-08-19 — it carries the value channel's bracket, and that is
//! not the right to mint a C9 certification bound). A dual does not receive a
//! refusal here; it cannot write the call. `Bounds` stays off `topo`'s
//! default signatures because the capability is a sealed value
//! ([`crate::certify::NurbsLane`], the shape [`crate::FittedLane`] has)
//! that the shared machinery takes as an argument and `topo` reads off
//! the scalar's policy, rather than a bound raised into that machinery.
//!
//! **The symbolic tier rides the same bound and needs no arm of its
//! own** (`geom_core::sym`): `Sym<T>` implements
//! [`geom_core::Bounds`], `geom_core::CertifiedEnclosure` and
//! `geom_core::Decide` exactly when its base scalar does, so
//! `Sym<T>` satisfies this signature for every certifying `T` — the
//! limbs are the base scalar's, run at `Sym<T>`. The tier changes how
//! one class of margin decides and nothing about the certificate, and
//! a bound says that without an impl to write.

use crate::carrier_image::{Proposed, WallFoot};
use crate::chart_cover::laps::NetClosure;
use crate::pcurve_cache::IsoImageRead;
use crate::pcurve_cache::Pcurve;
use crate::ssi::certify::SectionLimbRead;
use crate::{ChartAxis, ChartLine};
use geom::{Curve3, NurbsCurve2, NurbsCurve3};
use geom::{NurbsSurface, Surface};
use geom_core::decision::Escalation;
use geom_core::k_stats::{Apart, decide_apart};
use geom_core::solved::NetLift;
use geom_core::spline::{KnotVector, SpanLocate, SplineError};
use geom_core::{
    Band, Bounds, Decide, Decided, Ends, ErrorTextReading, Indeterminate, MarginDiag, Point2,
    Point3, Readable, Real, Sign, Vec3,
};

use crate::carrier_net::widest;
use crate::certify::{CERT_SAMPLES, CertCheck, certified_ends};
use crate::recourse::{Decision, ReadAt, Refused, RefusedArm};
use crate::ssi::enclose::CellGrid;
use crate::ssi::{
    ChartSpeedRefusal, OneArcRefusal, PointLever, SsiCertificate, SsiError, SsiLimb, SsiOperand,
    SsiTube,
};

geom_core::decisions! {
    /// Whether an edge's two surfaces cross at an angle along it, one of
    /// them a spline.
    pub enum NurbsTransversality {
        /// A plane and a spline, by the angle a caller measured.
        PlaneReported,
        /// A curved analytic surface and a spline, by the angle a
        /// caller measured.
        CurvedReported,
        /// A plane and a spline.
        Plane,
        /// A curved analytic surface and a spline.
        Curved,
        /// Two splines, by the angle a caller measured.
        PairReported,
        /// Two splines.
        Pair,
    }
}

/// What the plane × NURBS lane proved, in metres unless noted.
#[derive(Clone, Copy, Debug)]
pub struct PlaneNurbsLimbs<T: Real> {
    /// Limb 1: the largest on-locus residual over the schedule, over
    /// **both** operands (the sampled max — it steers, it does not
    /// certify): [`crate::ssi::SsiCertificate::on_locus_max`]'s.
    pub on_locus_max: f64,
    /// Limb 2: the certified sup-norm bound over the whole span, over
    /// both operands. This is the number that certifies.
    pub hull_sup: f64,
    /// Limb 3: the region the uniqueness tube proved — the chart tube's
    /// per-axis pad in chart units, and the ladder rung it was tried at.
    pub tube: SsiTube,
    /// Limb 3: the smallest certified transversality margin over the
    /// box chain, in meters.
    pub tube_transversality: f64,
    /// Limb 3: how many boxes the chain has.
    pub tube_boxes: u32,
    /// The smallest sampled **sine of the normal angle** over the
    /// interior schedule samples — dimensionless, already classified
    /// definitely-transverse at the edge's lever arm (D4 ¶1), exactly
    /// as the analytic `Intersection` arm classifies its dihedral.
    pub min_sin_theta: T,
}

/// The lane's typed refusal — actionable, closed, and always carrying
/// the measured number when one exists.
#[derive(Clone, Copy, Debug, PartialEq)]
// The variant roster `topo`'s sample-coverage row reads (this
// crate's `test-support` feature, test builds only).
#[cfg_attr(
    feature = "test-support",
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(PlaneNurbsRefusalKind), derive(strum::EnumIter), doc(hidden))
)]
pub enum PlaneNurbsRefusal {
    /// The foot-point projection did not converge at a foot. Never a
    /// best-effort foot.
    FootPointInconclusive {
        /// Which foot, by its index among those its reader placed: a
        /// foot of the carrier's image on the chain the image had when
        /// it stopped ([`crate::carrier_image`]; the chain grows by
        /// round, so the index is no fixed station of the carrier), the
        /// count of the certificate's samples for its own re-projection,
        /// and `0` for a single point's foot ([`chart_foot`]).
        sample: u32,
        /// `|S − P|` at the last iterate (NaN when poisoned).
        last_distance: f64,
    },
    /// The tangent planes coincide at an interior schedule sample: the
    /// `Intersection` transversality precondition fails, so the locus
    /// is not an intersection at this ε (D2's taxonomy sends a
    /// tangential contact to `TangentIntersection`).
    NotTransverse {
        /// The interior sample index.
        sample: u32,
        /// Which length levered the angle.
        lever: PointLever,
        /// The verdict on the levered angle, with its reporting margin.
        verdict: Refused,
    },
    /// The interpolation through the image's feet refused
    /// ([`PCURVE_FIT_REFUSAL`]). The parameters are the chain's own
    /// abscissae, strictly ascending, so nothing a caller sets reaches it.
    PcurveFit,
    /// The interpolated image could not be re-expressed on the
    /// carrier's own parameter domain: the domain door's refusal,
    /// carried whole. Told apart from [`PcurveFit`](Self::PcurveFit)
    /// because its recourse is the carrier's parameterization, not a
    /// defect report.
    CarrierDomain(CarrierDomainRefusal),
    /// A certificate limb exceeded ε, with its number. **The
    /// declare-and-check refusal**: limb 1 measured the carrier's foot
    /// distance from a surface; limb 2 bounds the carrier's distance from
    /// an analytic surface ([`SsiLimb::HullSup`], [`SsiLimb::HullValue`]),
    /// or reads it through the lane's own image of it on a spline one,
    /// a bound on the carrier's miss and the image's together
    /// ([`SsiLimb::HullSupChart`], [`SsiLimb::HullValueChart`]); at a
    /// break where the carrier's own foot decides Zero, the miss is the
    /// image's ([`SsiLimb::ImageMiss`]).
    Limb {
        /// Which limb refused.
        limb: SsiLimb,
        /// What the classifier saw of the limb's reading, in metres,
        /// for error reporting only
        /// ([`MarginDiag`]): it rides
        /// [`PlaneNurbsRefusal::decision`]'s sign-certain arm to the import
        /// door's words on it.
        margin: MarginDiag,
    },
    /// The uniqueness tube decided the crossing angle zero — a sliver of
    /// the operand pair along the locus at this tolerance (F6): its
    /// transversality enclosure lies wholly inside the zero band. An
    /// enclosure that does not clear the band but reaches past it proves
    /// nothing, and escalates ([`PlaneNurbsRefusal::Escalated`] on the
    /// tube).
    TubeStraddles {
        /// The verdict on the chain's transversality, levered: the
        /// enclosure's upper end. A bound the certificate read, not the
        /// geometry's own extent.
        verdict: Refused,
        /// How many boxes of the tube's chain the clearance above was
        /// certified over — the resolution the verdict was reached at.
        boxes: u32,
        /// Why the chain stopped halving; `None` for a chart chain,
        /// which is not halved ([`crate::ssi::CoverStop`]).
        stop: Option<crate::ssi::CoverStop>,
    },
    /// The uniqueness tube was a graph at some rung, but at none was its
    /// chain proved to hold one arc spanning the carrier and nothing
    /// else: the declared carrier may join two arcs of the intersection,
    /// or overrun its arc's end.
    TubeNotOneArc {
        /// How many rungs were read whole, as graphs, and not proved one
        /// arc; one not read whole is not counted ([`SsiError::TubeNotOneArc`]).
        rungs: u32,
        /// What the narrowest of them found.
        cause: OneArcRefusal,
    },
    /// The crossing angle at an interior sample escalated: the same
    /// decision as [`NotTransverse`](Self::NotTransverse), undecided, and
    /// told in certification's sentence for it.
    TransversalityEscalated {
        /// The interior sample index.
        sample: u32,
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
    /// A limb's margin escalated inside the rung-3 certificate.
    Escalated {
        /// Which limb.
        limb: SsiLimb,
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
    /// An arc rim's exact image on a chart did not certify it
    /// ([`ArcRimRefusal`]), on the plane lane's wall or either chart of
    /// the pair lane.
    ArcRim(ArcRimRefusal),
    /// The image the caller stated for an arc rim on its wall
    /// ([`plane_nurbs_incidence`]'s `stated`) was refused definitely by
    /// its own certificate. A stated image is certified as it stands or
    /// not at all: the lane derives no other image in its place, so an
    /// `Ok` never covers an image that was refused.
    StatedImage {
        /// The check of the stated image's certificate that refused,
        /// `None` where the refusal was no check's.
        iso: Option<crate::pcurve_cache::PcurveCheck>,
        /// The margin it refused by, where the certificate kept one.
        read: Option<MarginDiag>,
    },
    /// The reported transversality — the minimum sine over interior
    /// samples that each decided transverse — came out poisoned. No
    /// geometry and no tolerance reaches it, so it is a kernel defect.
    ReportedTransversalityPoisoned(Indeterminate),
    /// The spline face's chart speed along a parameter direction is
    /// zero (the face is constant along it) or has no finite bound (its
    /// net is too large), so no length in metres crosses into its
    /// parameters. A fact of the face, refused at the lane's door.
    ChartSpeed(ChartSpeedRefusal),
    /// Limb 2 has no certified net of the declared carrier over a span
    /// of its interval: the carrier-enclosure door's refusal, naming
    /// the carrier's kind and the span.
    CarrierEnclosure(crate::CarrierEnclosureRefusal),
    /// The (carrier, operand) shape is outside the lane's certified
    /// inventory, named exactly ([`SsiError::UnsupportedCertificate`]).
    Unsupported {
        /// The refused class, named.
        what: &'static str,
    },
    /// The wall's image of the carrier stopped: where on the carrier,
    /// why, and the length the reading turned on
    /// ([`crate::WallImageStop`]).
    WallImage(crate::WallImageStop),
    /// The lane was called with operands another door traces: a
    /// caller's routing mistake, ended as the SSI door ends its own
    /// ([`SsiError::WrongLane`]).
    WrongLane {
        /// What this lane takes, named.
        expected: &'static str,
    },
    /// The uniqueness tube refused structurally, carried whole.
    Tube(TubeRefusal),
    /// An SSI refusal no producer of this lane returns: the lane's own
    /// inconsistency, never a capability gap.
    OutsideVocabulary,
}

/// **Why an arc rim's exact image on a spline chart did not certify it**,
/// on either lane that reads one ([`plane_nurbs_incidence`],
/// [`nurbs_pair_limbs`]), by the one policy both follow. The exact image
/// is a lane choice (D3): one the pick shows and whose certificate
/// certifies is the answer, and every other reading (no candidate shown,
/// a certificate refused or read in band) takes the chart's fitted
/// image, recording nothing. Where that image's certificate refuses at
/// a limb with its bound after the exact image refused definitely (its
/// certificate refused, or every candidate decided off), both
/// causes are carried. That bound is an upper bound on the miss, which
/// the fitted image's bent foot path inflates on an arc, never the miss
/// itself. A fitted path that refused before bounding, or after an exact
/// image read in band, refuses as itself; so does a wall that has no
/// image of the carrier at all ([`PlaneNurbsRefusal::WallImage`]), whose
/// refusal says where and by how much.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ArcRimRefusal {
    /// The check of the exact image's certificate that refused
    /// definitely, `None` where no image was in hand (every candidate
    /// decided off the carrier at the pick's probe: a rim off the chart,
    /// or a partial one whose full-row images part from it there) or the
    /// refusal was no check's.
    pub iso: Option<crate::pcurve_cache::PcurveCheck>,
    /// The margin the exact image's certificate refused by, where it kept
    /// one: for its incidence read
    /// ([`crate::pcurve_cache::PcurveCheck::ChartIncidence`]), the
    /// carrier's distance from the wall past the band.
    pub read: Option<MarginDiag>,
    /// The fitted path's refusing limb.
    pub limb: SsiLimb,
    /// Its bound.
    pub bound: MarginDiag,
}

impl ArcRimRefusal {
    /// The decision this refusal is a refused arm of: the exact image's
    /// check where that names an incidence limb
    /// ([`crate::pcurve_cache::PcurveCheck::incidence_limb`]), with the
    /// margin its certificate refused by where it kept one, and the fitted
    /// limb with its bound otherwise.
    #[must_use]
    pub fn decision(&self) -> (CertCheck, RefusedArm<'_>) {
        match self
            .iso
            .and_then(crate::pcurve_cache::PcurveCheck::incidence_limb)
        {
            Some(exact) => (exact.check(), RefusedArm::SignCertain(self.read)),
            None => (self.limb.check(), RefusedArm::SignCertain(Some(self.bound))),
        }
    }
}

impl core::fmt::Display for ArcRimRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "an arc rim's incidence on its spline wall did not certify: {}, and the check \
             through its fitted image refused too — {}",
            exact_arc_rim_words(self.iso),
            PlaneNurbsRefusal::Limb {
                limb: self.limb,
                margin: self.bound
            }
        )
    }
}

/// What an arc rim's exact image said, in [`ArcRimRefusal`]'s words.
fn exact_arc_rim_words(iso: Option<crate::pcurve_cache::PcurveCheck>) -> &'static str {
    use crate::pcurve_cache::PcurveCheck as C;
    match iso {
        None => "no image along a boundary row of its wall holds it",
        Some(C::MapResidual) => {
            "its exact image along a boundary row of its wall misses it by more than the \
             tolerance at a sample"
        }
        Some(C::ChartIncidence) => {
            "its exact boundary-row image's certificate reads it off its wall (a sample's \
             distance from the wall's control hulls is past the tolerance)"
        }
        Some(C::Envelope | C::EnvelopeTerm(_)) => {
            "the bound on its exact boundary-row image's miss between samples exceeds the \
             tolerance"
        }
        Some(C::ParamSpan) => concat!(
            "its exact image along a boundary row of its wall does not run forward over a clear ",
            crate::certify::length_noun!()
        ),
        Some(
            C::ChartWinding
            | C::ChartClass
            | C::GeneralLane
            | C::ImageIdentity
            | C::AzimuthPeriod
            | C::TubePeriod
            | C::Sector,
        ) => "its exact boundary-row image's certificate refused it",
    }
}

/// A chart's fitted-image refusal `fitted`, after its exact image refused
/// definitely where `exact` is `Some` ([`ArcRimRefusal`]'s policy): a
/// limb's refusal carries both causes; any other stands as itself.
fn after_exact(
    fitted: PlaneNurbsRefusal,
    exact: Option<(Option<crate::pcurve_cache::PcurveCheck>, Option<MarginDiag>)>,
) -> PlaneNurbsRefusal {
    match (fitted, exact) {
        (PlaneNurbsRefusal::Limb { limb, margin }, Some((iso, read))) => {
            PlaneNurbsRefusal::ArcRim(ArcRimRefusal {
                iso,
                read,
                limb,
                bound: margin,
            })
        }
        (fitted, _) => fitted,
    }
}

/// What [`PlaneNurbsRefusal::PcurveFit`] states, and the pcurve mint's
/// refusal for the same failure of the same producer
/// ([`crate::FittedLane::general_image`]).
pub(crate) const PCURVE_FIT_REFUSAL: &str = "the chart image could not be interpolated through its foot points: on the \
     chain's strictly ascending parameters the interpolation refuses only a foot it \
     cannot take (a non-finite one) or a collocation system it cannot solve";

pub use crate::recourse::{BoundStop, CARRIER_DOMAIN_RECOURSE};

/// The chart image could not be re-expressed on the carrier's own
/// parameter domain `[lo, hi]`: the domain door
/// (`NurbsCurve2::on_domain`) refused, and its typed reason rides here.
///
/// The image lives on the carrier's parameter by construction (the OQ4
/// identity, module docs), so no image of this carrier can be expressed
/// on a domain the door refuses. An affine reparameterization of the
/// carrier moves no point of it and gives the door a domain it accepts,
/// which is why that is the recourse.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CarrierDomainRefusal {
    /// The carrier's domain start.
    pub lo: f64,
    /// The carrier's domain end.
    pub hi: f64,
    /// Which of the door's two refusals.
    pub fault: CarrierDomainFault,
}

/// The domain door's refusal of a carrier domain, in the two faults it
/// reports on a validated image: `SplineError`'s other arms are about
/// weights and counts, which the door carries over verbatim.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarrierDomainFault {
    /// The interval admits no knot vector: [`SplineError::DomainInvalid`],
    /// not a finite increasing interval of finite width (for a validated
    /// carrier, a width that overflows), or
    /// [`KnotVectorIssue::PastHalfMax`](geom_core::spline::KnotVectorIssue::PastHalfMax),
    /// an end past [`KNOT_MAGNITUDE_MAX`](geom_core::spline::KNOT_MAGNITUDE_MAX).
    Interval,
    /// [`SplineError::KnotRunsNotIncreasing`]: rounding put two of the
    /// image's breakpoints on one value on a domain too narrow for the
    /// magnitude of its ends, and the held knots refuse to merge them
    /// into one run nobody wrote.
    Merge,
}

impl CarrierDomainRefusal {
    /// The domain door's refusal on `[lo, hi]`, typed.
    ///
    /// # Panics
    ///
    /// On any other arm of [`SplineError`], which the door never returns
    /// on an `f64` image (the door's one caller): it carries the
    /// validated net and weights over verbatim, its re-expressed
    /// breakpoints are `f64` points, and `Knots::new` refuses any two
    /// that collide before a clamp clause could.
    pub(crate) fn of(lo: f64, hi: f64, e: &SplineError) -> Self {
        let fault = match e {
            // An end past half the largest finite number: no knot
            // vector admits the domain, which is the interval's fault.
            SplineError::DomainInvalid { .. }
            | SplineError::KnotVectorInvalid {
                reason: geom_core::spline::KnotVectorIssue::PastHalfMax { .. },
            } => CarrierDomainFault::Interval,
            SplineError::KnotVectorInvalid { .. }
            | SplineError::NonPositiveWeight { .. }
            | SplineError::NonFiniteWeight { .. }
            | SplineError::ControlCountMismatch { .. }
            | SplineError::WeightCountMismatch { .. }
            | SplineError::WeightSignUndecided { .. }
            | SplineError::KnotIsPoison { .. }
            | SplineError::KnotRunsUndecided { .. }
            | SplineError::CarrierKnotNotAPoint { .. } => unreachable!(
                "the domain door re-expresses a validated f64 image's knots, so it cannot \
                 refuse a weight, a count, a poison or undecided breakpoint or a clamp \
                 clause: {e:?}"
            ),
            // Two breakpoints the re-expression rounds onto one value:
            // the held knots refuse to merge them (the `f64` vector's
            // door merged them into a higher multiplicity).
            SplineError::KnotRunsNotIncreasing { .. } => CarrierDomainFault::Merge,
        };
        Self { lo, hi, fault }
    }
}

impl CarrierDomainRefusal {
    /// What was refused, without its recourse
    /// ([`CARRIER_DOMAIN_RECOURSE`]), for a holder that ends it at its
    /// door.
    pub fn payload(&self) -> impl core::fmt::Display + '_ {
        core::fmt::from_fn(|f| self.write_payload(f))
    }

    fn write_payload(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let (lo, hi) = (Readable(self.lo), Readable(self.hi));
        match self.fault {
            CarrierDomainFault::Interval => write!(
                f,
                "the carrier's parameter domain [{lo}, {hi}] is not a finite increasing interval \
                 of finite width within half the largest finite number"
            )?,
            CarrierDomainFault::Merge => write!(
                f,
                "f64 rounding collapsed two of the chart image's knots onto one value on the \
                 carrier's parameter domain [{lo}, {hi}], which is too narrow for the magnitude \
                 of its ends"
            )?,
        }
        write!(
            f,
            ", so the chart image, which lives on the carrier's own parameter, cannot be \
             expressed on it"
        )
    }
}

/// The payload alone: the ending is read at the door that reports the
/// refusal ([`PlaneNurbsRefusal::render`], whose arm carries this one).
impl core::fmt::Display for CarrierDomainRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        self.write_payload(f)
    }
}

/// **A refusal of the uniqueness tube a lane carries whole**: the SSI
/// door's own arm ([`SsiError::TubeLadderEmpty`],
/// [`SsiError::TubeProbeSilent`], [`SsiError::TubeDegenerate`]), copied
/// so the lane's refusal stays `Copy` and ends as that door ends it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TubeRefusal {
    /// [`SsiError::TubeLadderEmpty`].
    LadderEmpty {
        /// The extent the ladder scaled from, in metres.
        extent: f64,
        /// The ladder floor the tolerance sets, in metres.
        floor: f64,
    },
    /// [`SsiError::TubeProbeSilent`].
    ProbeSilent {
        /// How many rungs were offered.
        rungs: u32,
        /// How many had a transversality enclosure refused.
        refused: u32,
    },
    /// [`SsiError::TubeDegenerate`].
    Degenerate(crate::ssi::TubeDegeneracy),
}

impl TubeRefusal {
    /// The tube's refusal `e`, or `None` for any other SSI refusal.
    fn of(e: &SsiError) -> Option<Self> {
        match *e {
            SsiError::TubeLadderEmpty { extent, floor } => {
                Some(Self::LadderEmpty { extent, floor })
            }
            SsiError::TubeProbeSilent { rungs, refused } => {
                Some(Self::ProbeSilent { rungs, refused })
            }
            SsiError::TubeDegenerate(d) => Some(Self::Degenerate(d)),
            _ => None,
        }
    }

    /// The SSI door's refusal this is.
    fn ssi(self) -> SsiError {
        match self {
            Self::LadderEmpty { extent, floor } => SsiError::TubeLadderEmpty { extent, floor },
            Self::ProbeSilent { rungs, refused } => SsiError::TubeProbeSilent { rungs, refused },
            Self::Degenerate(d) => SsiError::TubeDegenerate(d),
        }
    }
}

/// The SSI door's payload, without the door's own `ssi: ` lead.
impl core::fmt::Display for TubeRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let text = self.ssi().to_string();
        f.write_str(text.strip_prefix("ssi: ").unwrap_or(&text))
    }
}

/// **What a refusal of an edge shows**, weakest first: of the refusals and
/// incidence reads of one edge, the strongest ends it
/// ([`crate::certify`]'s `Judged`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Shows {
    /// Nothing decided: an upper bound past the band, which the geometry may
    /// be under, a reading in band or straddling its edge, or a search that
    /// stopped at its caps.
    Unproved,
    /// The carrier is read in the band of a surface, neither on it nor off
    /// ([`crate::IncidenceRefusal::shown_in_band`]).
    InBand,
    /// A definite refusal other than a miss: a stated image that is not the
    /// edge, a crossing or a tube decided the wrong way, or data no lane
    /// takes.
    Refused,
    /// The carrier is off a surface: its distance from it is measured past
    /// the band, or read there.
    Off,
}

impl Shows {
    /// What an image the edge states on a wall shows where its certificate
    /// refused it definitely at `check`. A sample's distance from the image
    /// past the band is a wrong image, since the image is the edge's own
    /// datum; in a lane's limb the same reading
    /// ([`PlaneNurbsRefusal::shows`]) is through an image the kernel
    /// derived, whose miss it may be. The bound between samples decides
    /// nothing, and every other check refuses the image itself.
    pub(crate) fn of_image(check: Option<crate::pcurve_cache::PcurveCheck>) -> Self {
        match check.and_then(crate::pcurve_cache::PcurveCheck::incidence_limb) {
            Some(SsiLimb::HullValueChart) | None => Self::Refused,
            Some(_) => Self::Unproved,
        }
    }

    /// What a definite refusal at a lane's `limb` shows. The limbs on a
    /// chart read the carrier through the lane's own image of it, so their
    /// numbers are the carrier's miss and the image's together; an image
    /// the edge states is [`Self::of_image`]'s.
    fn of_limb(limb: SsiLimb) -> Self {
        match limb {
            SsiLimb::OnLocus | SsiLimb::HullValue => Self::Off,
            SsiLimb::Tube => Self::Refused,
            SsiLimb::HullSup
            | SsiLimb::HullSupChart
            | SsiLimb::HullValueChart
            | SsiLimb::ImageMiss => Self::Unproved,
        }
    }
}

impl PlaneNurbsRefusal {
    /// What the refusal shows of the edge.
    pub(crate) fn shows(&self) -> Shows {
        use crate::WallImageStop as Stop;
        match self {
            Self::Limb { limb, .. } => Shows::of_limb(*limb),
            // The fitted image's limb is what refused past the exact image.
            // Its words are of the wall, whichever surface the limb measured
            // a miss of, so a surface read off comes before it.
            Self::ArcRim(refusal) => Shows::of_limb(refusal.limb).min(Shows::Refused),
            Self::WallImage(stop) => match stop {
                Stop::OffWall {
                    every_sheet: true, ..
                }
                | Stop::AmbiguousBranch { .. } => Shows::Refused,
                Stop::OffWall {
                    every_sheet: false, ..
                }
                | Stop::Spent(_) => Shows::Unproved,
            },
            Self::StatedImage { iso, .. } => Shows::of_image(*iso),
            Self::Escalated { .. }
            | Self::FootPointInconclusive { .. }
            | Self::TubeNotOneArc { .. }
            | Self::TransversalityEscalated { .. }
            | Self::ReportedTransversalityPoisoned(_) => Shows::Unproved,
            Self::NotTransverse { .. }
            | Self::PcurveFit
            | Self::CarrierDomain(_)
            | Self::TubeStraddles { .. }
            | Self::ChartSpeed(_)
            | Self::CarrierEnclosure(_)
            | Self::Unsupported { .. }
            | Self::WrongLane { .. }
            | Self::Tube(_)
            | Self::OutsideVocabulary => Shows::Refused,
        }
    }

    /// Whether limb 3 refused, which is read only where limbs 1 and 2 hold
    /// the carrier within the band of both surfaces.
    pub(crate) fn of_tube(&self) -> bool {
        matches!(
            self,
            Self::Limb {
                limb: SsiLimb::Tube,
                ..
            } | Self::Escalated {
                limb: SsiLimb::Tube,
                ..
            } | Self::TubeStraddles { .. }
                | Self::TubeNotOneArc { .. }
        )
    }

    /// The ending this refusal's decision gives it, read at `at`
    /// ([`Self::decided`], through the one decision table's
    /// [`Decision::ending`]): a check's refused arm by its routing
    /// ([`CertCheck`]'s
    /// [`DoorCheck::recourse`](crate::recourse::DoorCheck::recourse)), a
    /// certificate limb's escalation and the one-arc proof as the SSI
    /// door ends them, a lane's capability gap "not yet", the image
    /// producer's own refusal the door's defect, and a lever on the
    /// input its own.
    ///
    /// `Display` renders the payload alone, as [`crate::CertifyError`]'s
    /// does, and the door that reports the refusal appends this, or
    /// renders both through [`Self::render`].
    ///
    /// The per-sample transversality and the uniqueness tube are the
    /// `Transversality` decision, whose band-decided arms end alike (D4
    /// ¶1 (iv)); a certificate limb's refusal, definite or escalated,
    /// ends by its limb's decision ([`SsiLimb::check`]).
    #[must_use]
    pub fn ending(&self, at: impl Into<ReadAt>) -> String {
        self.decided().ending(at.into())
    }

    /// This refusal's text read at `at`: its payload ended by its
    /// decision's ending there ([`Self::ending`]).
    #[must_use]
    pub fn render(&self, at: impl Into<ReadAt>) -> String {
        format!("{self}. {}", self.ending(at))
    }

    /// **The decision this refusal is a refused arm of**, one per arm
    /// (D4 ¶1 (i)): the exhaustive match a new arm names its decision in
    /// before it compiles, which [`Self::ending`] and [`Self::decision`]
    /// both read.
    pub(crate) fn decided(&self) -> Decision<'_, CertCheck> {
        use crate::pcurve_cache::FittedEnding;
        use crate::recourse::Lever;
        let definite = RefusedArm::SignCertain(None);
        match self {
            Self::NotTransverse { verdict, .. } => {
                Decision::Check(CertCheck::Transversality, verdict.arm())
            }
            Self::TransversalityEscalated { cause, .. } => {
                Decision::Check(CertCheck::Transversality, RefusedArm::Undecided(cause))
            }
            Self::Limb { limb, margin, .. } => {
                Decision::Check(limb.check(), RefusedArm::SignCertain(Some(*margin)))
            }
            // The tube's margin is a lower bound on the lane's
            // transversality over the chain (`SectionLimbRead::TubeTransversality`),
            // and this refusal is its decided verdict.
            Self::TubeStraddles { verdict, .. } => {
                Decision::Check(CertCheck::TransversalityTube, verdict.arm())
            }
            Self::ArcRim(refusal) => {
                let (check, arm) = refusal.decision();
                Decision::Check(check, arm)
            }
            // The stated image's own check where that restates an
            // incidence limb; any other check of it says the image is
            // not the edge's on this chart, which is the chart's value
            // limb with no margin kept.
            Self::StatedImage { iso, read } => {
                match iso.and_then(crate::pcurve_cache::PcurveCheck::incidence_limb) {
                    Some(limb) => Decision::Check(limb.check(), RefusedArm::SignCertain(*read)),
                    None => Decision::Check(SsiLimb::HullValueChart.check(), definite),
                }
            }
            Self::ReportedTransversalityPoisoned(cause) => Decision::Check(
                CertCheck::PlaneNurbsReportedTransversality,
                RefusedArm::Undecided(cause),
            ),
            Self::ChartSpeed(r) => Decision::Check(r.check(), definite),
            Self::Escalated { limb, cause } => {
                Decision::SsiUndecided(crate::ssi::SsiDecision::Limb(*limb), cause)
            }
            Self::TubeNotOneArc { cause, .. } => Decision::OneArc(*cause),
            // A foot that would not settle, at the schedule or at limb 1,
            // is the image producer's and the SSI door's one fact, ended
            // from the SSI door's home through the pcurve door's.
            Self::FootPointInconclusive { .. } => Decision::Fitted(FittedEnding::FootUnsettled),
            Self::PcurveFit => Decision::Fitted(FittedEnding::Defect),
            Self::CarrierDomain(_) => Decision::Lever(Lever::CarrierDomain),
            // The SSI door's refusals the lane carries, ended there.
            Self::CarrierEnclosure(r) => Decision::Ssi(SsiError::CarrierEnclosure(*r)),
            Self::Unsupported { what } => Decision::Ssi(SsiError::UnsupportedCertificate { what }),
            // A carrier off its wall is limb 1's decided refusal, as
            // [`Self::Limb`] is; the other stops end as the SSI door ends
            // them.
            Self::WallImage(crate::WallImageStop::OffWall { margin, .. }) => Decision::Check(
                SsiLimb::OnLocus.check(),
                RefusedArm::SignCertain(Some(*margin)),
            ),
            Self::WallImage(stop) => Decision::Ssi(SsiError::WallImage(*stop)),
            Self::WrongLane { expected } => Decision::Ssi(SsiError::WrongLane { expected }),
            Self::Tube(t) => Decision::Ssi(t.ssi()),
            // An SSI refusal no producer of this lane returns: the lane's
            // own inconsistency, the door's defect.
            Self::OutsideVocabulary => Decision::Fitted(FittedEnding::Defect),
        }
    }

    /// The decision this refusal is a refused arm of, and which arm,
    /// where that decision is a certification check
    /// ([`crate::CertifyError::decision`]'s structure); `None` for every
    /// other decision ([`Self::decided`]), whose ending
    /// [`Self::ending`] gives.
    ///
    /// A certificate limb escalated at the SSI door is that limb's
    /// check here, for a holder naming the decision that could not be
    /// read, and the SSI door's undecided sentence in [`Self::ending`].
    #[must_use]
    pub fn decision(&self) -> Option<(CertCheck, RefusedArm<'_>)> {
        self.decided().check()
    }
}

impl crate::recourse::Ended for PlaneNurbsRefusal {
    fn ended(&self, at: ReadAt) -> String {
        self.render(at)
    }
}

impl core::fmt::Display for PlaneNurbsRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::FootPointInconclusive {
                sample,
                last_distance,
            } => write!(
                f,
                "the foot-point projection did not converge at foot {sample} of those it placed \
                 (last distance {last_distance:e} m)"
            ),
            // One decision, one sentence: certification's, which this
            // refusal lifts into ([`crate::certify::CertifyError::NotTransverse`]).
            Self::NotTransverse {
                sample,
                lever,
                verdict,
            } => core::fmt::Display::fmt(
                &crate::certify::CertifyError::NotTransverse {
                    sample: *sample,
                    lever: Some(*lever),
                    verdict: *verdict,
                },
                f,
            ),
            Self::TransversalityEscalated { sample, cause } => core::fmt::Display::fmt(
                &crate::certify::CertifyError::Escalated {
                    check: CertCheck::Transversality,
                    sample: *sample,
                    cause: *cause,
                },
                f,
            ),
            Self::PcurveFit => f.write_str(PCURVE_FIT_REFUSAL),
            Self::CarrierDomain(refusal) => write!(f, "{refusal}"),
            Self::Limb { limb, margin } => match limb {
                SsiLimb::HullSup => write!(
                    f,
                    "{} bounds the declared carrier's distance from an analytic surface by \
                     {margin:e} m, past the run tolerance — the certificate cannot show the \
                     carrier stays on that surface between the schedule's samples",
                    limb.name()
                ),
                SsiLimb::HullSupChart => write!(
                    f,
                    "{} bounds the declared carrier's distance from the spline surface, read \
                     through the certificate's own image of the carrier on it, by {margin:e} \
                     m, past the run tolerance — limb 1 found the carrier on that surface at \
                     every schedule sample, and the certificate cannot show it stays on it \
                     between them",
                    limb.name()
                ),
                SsiLimb::HullValueChart => write!(
                    f,
                    "{} reads {margin:e} m at a break, past the run tolerance: the declared \
                     carrier against the surface point the certificate's own image of it \
                     names there, which bounds the carrier's miss and is not the miss — the \
                     certificate cannot show the carrier is on that surface",
                    limb.name()
                ),
                SsiLimb::ImageMiss => write!(
                    f,
                    "{} reads {margin:e} m at a break, past the run tolerance, where the \
                     declared carrier is on the surface — the certificate's own image of the \
                     carrier misses the carrier's foot path there, and the carrier is not \
                     shown off its surfaces",
                    limb.name()
                ),
                SsiLimb::OnLocus | SsiLimb::HullValue => write!(
                    f,
                    "{} measured the declared carrier {margin:e} m from a surface, past the run \
                     tolerance — the carrier is not on both surfaces",
                    limb.name()
                ),
                // No producer writes a `Limb` of limb 3: the tube refuses
                // as `TubeStraddles` or `TubeNotOneArc`, or escalates.
                SsiLimb::Tube => write!(
                    f,
                    "{} measured {margin:e} m against the run tolerance — the certificate \
                     cannot show the carrier is its surfaces' one crossing",
                    limb.name()
                ),
            },
            Self::TubeStraddles {
                verdict,
                boxes,
                stop,
            } => write!(
                f,
                "{} lies inside the zero band over {boxes} boxes of the chain — a sliver of the \
                 surface pair along the locus at this tolerance; the bound reads {:e} m, which \
                 is what the certificate read and not the sliver's own extent{}",
                crate::certify::TUBE_CROSSING_BOUND,
                verdict.margin(),
                crate::ssi::certify::HalvedUntil(*stop)
            ),
            Self::Escalated { limb, cause } => {
                write!(f, "{} escalated: {}", limb.name(), cause.payload())
            }
            Self::ArcRim(refusal) => write!(f, "{refusal}"),
            Self::StatedImage { iso, .. } => write!(
                f,
                "the image stated for an arc rim on its spline wall did not certify: {}",
                exact_arc_rim_words(*iso)
            ),
            Self::TubeNotOneArc { cause, .. } => write!(
                f,
                "the tube was not proved to hold one arc spanning the carrier at any rung; at the \
                 narrowest, {cause}"
            ),
            Self::ReportedTransversalityPoisoned(cause) => write!(
                f,
                "every interior sample decided the two surfaces cross, yet \
                 their reported minimum crossing angle is unreadable: {}",
                cause.payload()
            ),
            Self::ChartSpeed(r) => f.write_str(r.what()),
            // The door is read only by limb 2's composite (against the
            // plane and against the wall alike), before any bound
            // exists, so the refusal names the limb and no bound.
            Self::CarrierEnclosure(r) => write!(
                f,
                "limb 2 could not enclose the declared carrier between samples: {r}"
            ),
            Self::Unsupported { what } => {
                write!(f, "outside the spline Intersection lane: {what}")
            }
            Self::WallImage(stop) => {
                write!(f, "the wall's image of the edge's carrier stopped: {stop}")
            }
            Self::WrongLane { expected } => {
                write!(
                    f,
                    "the spline Intersection lane was called on the wrong pair: it takes {expected}"
                )
            }
            Self::Tube(t) => write!(f, "{t}"),
            Self::OutsideVocabulary => f.write_str(
                "the rung-3 certificate refused for a reason outside this lane's vocabulary",
            ),
        }
    }
}

/// **The certified plane × NURBS derivation** — the whole of what a
/// scalar with certification rights can prove about this edge class.
/// A curved partner has its twin ([`curved_nurbs_limbs`]). An edge's
/// certificate runs the same parts, with its tube levered by its whole
/// net's extent and its angle by its own
/// (`LocusCertificate::of_spline_edge`).
///
/// The operand ORDER is load-bearing exactly as it is in the fitted
/// pcurve lane: the NURBS wall is operand **b**, because
/// `certify_branch` reads the chart image of `b`, and the image this
/// lane derives is the carrier's foot path on the wall.
///
/// The image is re-derived here by the one image function
/// ([`crate::carrier_image`]), which the trace's certificate reads too,
/// so on a traced carrier this lane's certificate is the SSI door's bit
/// for bit, at the scalar the trace ran at. The door that re-certifies a
/// trace's stored triple is [`crate::ssi::certify_rung3`].
///
/// # Errors
///
/// [`PlaneNurbsRefusal`], carrying the measured bound whenever one
/// exists. Every refusal here is about the GEOMETRY: a scalar that may
/// not certify does not receive one, because it cannot name this
/// function. The bound is the split, and a dual fails it on
/// [`geom_core::CertifiedEnclosure`] — it has carried
/// [`geom_core::Bounds`] since D1 (2026-08-19) and that is not the
/// right to mint a C9 certification bound:
///
/// ```compile_fail,E0277
/// use geom_core::{Band, Dual64};
/// use geom::{Curve3, NurbsSurface, Surface};
/// fn certified(
///     carrier: &Curve3<Dual64>,
///     params: (Dual64, Dual64),
///     plane: &Surface<Dual64>,
///     wall: &NurbsSurface<Dual64>,
///     extent: geom_core::Lever<Dual64>,
///     band: Band,
/// ) {
///     let _ = geom_brep::plane_nurbs_limbs(carrier, params, plane, wall, extent, band);
/// }
/// ```
///
/// The row above fails on the BOUND and not on a path or a spelling,
/// and the row below is what says so: it differs in the scalar alone,
/// every name resolving the same way.
///
/// ```
/// use geom_core::Band;
/// use geom::{Curve3, NurbsSurface, Surface};
/// fn certified(
///     carrier: &Curve3<f64>,
///     params: (f64, f64),
///     plane: &Surface<f64>,
///     wall: &NurbsSurface<f64>,
///     extent: geom_core::Lever<f64>,
///     band: Band,
/// ) {
///     let _ = geom_brep::plane_nurbs_limbs(carrier, params, plane, wall, extent, band);
/// }
/// ```
///
/// The symbolic tier is admitted by the same bound and needs no arm of
/// its own, which is the whole of what a per-scalar impl would have
/// said here:
///
/// ```
/// use geom_core::{Band, Sym};
/// use geom::{Curve3, NurbsSurface, Surface};
/// fn symbolic(
///     carrier: &Curve3<Sym<f64>>,
///     params: (Sym<f64>, Sym<f64>),
///     plane: &Surface<Sym<f64>>,
///     wall: &NurbsSurface<Sym<f64>>,
///     extent: geom_core::Lever<Sym<f64>>,
///     band: Band,
/// ) {
///     let _ = geom_brep::plane_nurbs_limbs(carrier, params, plane, wall, extent, band);
/// }
/// ```
// bounds: edge-lane — M7-8, the declare-and-check edge lane; necessity in geom-core real.rs
pub fn plane_nurbs_limbs<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    plane: &Surface<T>,
    wall: &NurbsSurface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<PlaneNurbsLimbs<T>, PlaneNurbsRefusal> {
    plane_partner(plane)?;
    residual_nurbs_limbs(carrier, params, plane, wall, extent, band)
}

/// The analytic operand of a residual × NURBS edge lane, and where the
/// lanes differ by it: which surfaces are partners, what an interior
/// sample reads of one, and the stream each decision is recorded under.
/// The image the wall's limbs are read on is the one difference read
/// elsewhere, where the images are derived ([`spline_door`]).
#[derive(Clone, Copy)]
enum Partner<'a, T: Real> {
    /// A plane, by its normal: flat, so the wall's curvature alone sets
    /// a sample's arm.
    Plane(Vec3<T>),
    /// A sphere, cylinder, cone or torus, read at the wall's foot.
    Curved(&'a Surface<T>),
}

impl<'a, T: Real> Partner<'a, T> {
    /// `s` as a lane's partner: a plane, or a sphere, cylinder, cone or
    /// ring torus, whose implicit form the chart tube reads
    /// (`ssi::certify::chart_partner_form`). A spindle or a spheroid has
    /// no arm, and a spline is a wall.
    fn of(s: &'a Surface<T>) -> Option<Self> {
        match s {
            Surface::Plane { frame, .. } => {
                let normal = frame.axis();
                Some(Self::Plane(normal))
            }
            Surface::Sphere { .. }
            | Surface::Cylinder { .. }
            | Surface::Cone(_)
            | Surface::Torus { .. } => Some(Self::Curved(s)),
            Surface::EllipticCylinder { .. }
            | Surface::Spheroid { .. }
            | Surface::Spindle { .. }
            | Surface::Nurbs(_)
            | Surface::Approx(_) => None,
        }
    }

    /// The pair's two normals at the wall's foot `jet.point`, the
    /// partner's first, and the larger principal curvature of either
    /// surface there ([`crate::ssi::point_arm`]'s `κ`): a curved
    /// partner's as the 1×2 trace reads the same pair.
    fn at_foot(self, jet: &geom::SurfaceJet<T>) -> ((Vec3<T>, Vec3<T>), T) {
        match self {
            Self::Plane(normal) => (
                (normal, jet.du.cross(jet.dv)),
                crate::shape_operator::max_principal_curvature(jet),
            ),
            Self::Curved(s) => (
                crate::ssi::system::implicit_chart_normals(s, jet),
                crate::ssi::system::implicit_chart_curvature(s, jet),
            ),
        }
    }

    /// The least sine over the interior samples as the lane reports it,
    /// refused where poisoned.
    fn reported(self, min_sin: T, band: Band) -> Result<T, Indeterminate> {
        match self {
            Self::Plane(_) => {
                geom_core::k_stats::gate_measured(NurbsTransversality::PlaneReported, min_sin, band)
            }
            Self::Curved(_) => geom_core::k_stats::gate_measured(
                NurbsTransversality::CurvedReported,
                min_sin,
                band,
            ),
        }
    }
}

impl<T: Decide> Partner<'_, T> {
    /// An interior sample's transversality, each lane's samples its own
    /// stream.
    fn decide_sample(
        self,
        margin: geom_core::Margin<T>,
        band: Band,
    ) -> Result<Decided, Indeterminate> {
        match self {
            Self::Plane(_) => {
                crate::dihedral::decide_reported(NurbsTransversality::Plane, margin, band)
                    .map_err(Escalation::erased)
            }
            Self::Curved(_) => {
                crate::dihedral::decide_reported(NurbsTransversality::Curved, margin, band)
                    .map_err(Escalation::erased)
            }
        }
    }
}

/// Whether `s` is a partner the residual × NURBS lanes read
/// ([`plane_nurbs_limbs`], [`curved_nurbs_limbs`]).
pub(crate) fn is_residual_partner<T: Real>(s: &Surface<T>) -> bool {
    Partner::of(s).is_some()
}

/// **The certified curved-partner × NURBS derivation**:
/// [`plane_nurbs_limbs`] for an `Intersection` edge between a sphere,
/// cylinder, cone or ring torus and a described NURBS wall. The same rung-3
/// door: limbs 1 and 2 read the partner's implicit residual in metres
/// and the wall's chart, and limb 3 is the chart tube read against the
/// partner's form, the theorem the residual × NURBS search certifies its
/// branch by. The wall's image of the carrier is the plane lane's
/// (`crate::carrier_image`). An interior sample's angle is between the partner's gradient at
/// the wall's foot and the wall's normal, its arm the shorter of the
/// extent and either surface's curvature radius there.
///
/// # Errors
///
/// [`PlaneNurbsRefusal`], whose vocabulary this lane shares:
/// [`PlaneNurbsRefusal::WrongLane`] for any other partner (a spindle has
/// no form the chart tube reads, and a plane has its own lane), and
/// otherwise as [`plane_nurbs_limbs`].
///
/// The bound is [`plane_nurbs_limbs`]'s, and a dual fails it the same
/// way:
///
/// ```compile_fail,E0277
/// use geom_core::{Band, Dual64};
/// use geom::{Curve3, NurbsSurface, Surface};
/// fn certified(
///     carrier: &Curve3<Dual64>,
///     params: (Dual64, Dual64),
///     partner: &Surface<Dual64>,
///     wall: &NurbsSurface<Dual64>,
///     extent: geom_core::Lever<Dual64>,
///     band: Band,
/// ) {
///     let _ = geom_brep::curved_nurbs_limbs(carrier, params, partner, wall, extent, band);
/// }
/// ```
///
/// It fails on the bound and not on a path or a spelling: the row below
/// differs in the scalar alone.
///
/// ```
/// use geom_core::Band;
/// use geom::{Curve3, NurbsSurface, Surface};
/// fn certified(
///     carrier: &Curve3<f64>,
///     params: (f64, f64),
///     partner: &Surface<f64>,
///     wall: &NurbsSurface<f64>,
///     extent: geom_core::Lever<f64>,
///     band: Band,
/// ) {
///     let _ = geom_brep::curved_nurbs_limbs(carrier, params, partner, wall, extent, band);
/// }
/// ```
// bounds: edge-lane — M7-8, the declare-and-check edge lane: the curved-partner twin at
// plane_nurbs_limbs' bound, 2026-11-12 under the M7-8 / C2 precedent, retroactive Ev review
pub fn curved_nurbs_limbs<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    partner: &Surface<T>,
    wall: &NurbsSurface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<PlaneNurbsLimbs<T>, PlaneNurbsRefusal> {
    if !matches!(Partner::of(partner), Some(Partner::Curved(_))) {
        return Err(PlaneNurbsRefusal::WrongLane {
            expected: "a sphere, cylinder, cone or torus as the analytic operand",
        });
    }
    residual_nurbs_limbs(carrier, params, partner, wall, extent, band)
}

/// **The residual × NURBS lanes' one body** ([`plane_nurbs_limbs`],
/// [`curved_nurbs_limbs`]): [`spline_edge_limbs`] of `partner` beside
/// `wall`'s chart. [`Partner`] is where the two differ.
///
/// # Errors
///
/// [`PlaneNurbsRefusal::WrongLane`] for any other partner, and
/// otherwise as its two doors.
// bounds: edge-lane — M7-8, the declare-and-check edge lane: the body the two twins share at
// plane_nurbs_limbs' bound, 2026-11-12 under the M7-8 / C2 precedent, retroactive Ev review
fn residual_nurbs_limbs<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    partner: &Surface<T>,
    wall: &NurbsSurface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<PlaneNurbsLimbs<T>, PlaneNurbsRefusal> {
    spline_edge_limbs(
        carrier,
        params,
        SplinePair::Residual { partner, wall },
        extent,
        band,
    )
}

/// **A pair with a spline side, as the spline lanes read it**: one chart
/// beside an analytic partner, or two charts.
#[derive(Clone, Copy)]
pub(crate) enum SplinePair<'a, T: Real> {
    /// A plane, sphere, cylinder, cone or torus beside a chart.
    Residual {
        /// The analytic side.
        partner: &'a Surface<T>,
        /// The spline side's chart.
        wall: &'a NurbsSurface<T>,
    },
    /// Two charts.
    Charts {
        /// The first chart.
        a: &'a NurbsSurface<T>,
        /// The second chart.
        b: &'a NurbsSurface<T>,
    },
}

impl<'a, T: Real> SplinePair<'a, T> {
    /// `pair` as the lanes read it, an analytic side first; `None` where
    /// neither side has a chart.
    pub(crate) fn of([s1, s2]: [&'a Surface<T>; 2]) -> Option<Self> {
        match (s1.spline_chart(), s2.spline_chart()) {
            (None, Some(wall)) => Some(Self::Residual { partner: s1, wall }),
            (Some(wall), None) => Some(Self::Residual { partner: s2, wall }),
            (Some(a), Some(b)) => Some(Self::Charts { a, b }),
            (None, None) => None,
        }
    }

    /// The pair's charts, in the order [`ChartImages`] lists their images.
    fn charts(self) -> impl Iterator<Item = &'a NurbsSurface<T>> {
        let (first, second) = match self {
            Self::Residual { wall, .. } => (wall, None),
            Self::Charts { a, b } => (a, Some(b)),
        };
        core::iter::once(first).chain(second)
    }
}

/// **The images a spline pair's limbs read their carrier through**: the
/// carrier's on each of the pair's charts, in the pair's order
/// ([`SplinePair::charts`]). Each is a proposal the limbs admit.
pub(crate) type ChartImages = Vec<NurbsCurve2<f64>>;

/// **An edge's limbs on a spline pair, in one call**: the images of its
/// carrier, its crossing angle over `params` ([`spline_crossing`]), and
/// C2's limbs over the span its images are on ([`spline_limbs`]), the two
/// levered by one `extent`.
// bounds: edge-lane — M7-8, the declare-and-check edge lane: the composition of its three parts, at
// plane_nurbs_limbs' bound
fn spline_edge_limbs<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    pair: SplinePair<'_, T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<PlaneNurbsLimbs<T>, PlaneNurbsRefusal> {
    let least = core::cell::Cell::new(T::zero());
    let (_, cert) = spline_door(carrier, params, pair, extent.length(), band, &|images| {
        let sine = spline_crossing((params, Run::FORWARD), pair, images, extent, band)?;
        least.set(sine);
        Ok(sine)
    })?;
    Ok(PlaneNurbsLimbs {
        on_locus_max: cert.on_locus_max,
        hull_sup: cert.hull_sup,
        tube: cert.tube,
        tube_transversality: cert.tube_transversality,
        tube_boxes: cert.tube_boxes,
        min_sin_theta: least.get(),
    })
}

/// **C2's limbs proved at a door that holds no image of the carrier**:
/// the images derived over the carrier's span
/// ([`crate::carrier_net::carrier_span`]), what the caller asks `through`
/// them, and the limbs on them, levered by `extent`. The images it proved
/// on come back with the limbs.
///
/// `through` runs before the limbs, so that an edge whose surfaces do not
/// cross where it runs refuses on its own angle and not on what the tube
/// makes of it. What the limbs decide is recorded under the `Replayable`
/// returned; what `through` decides is not in it.
///
/// # Errors
///
/// The chart speeds' refusal, an image's, `through`'s and the limbs', in
/// that order.
// bounds: edge-lane — M7-8, the declare-and-check edge lane: the images and the limbs on them, at
// plane_nurbs_limbs' bound
pub(crate) fn spline_door<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    pair: SplinePair<'_, T>,
    extent: T,
    band: Band,
    through: crate::certify::Through<'_, T>,
) -> Result<crate::certify::SplineProof, PlaneNurbsRefusal> {
    let sides = Sides::of(pair)?;
    let images = match pair {
        // An image that misses past its cap reads the partner's limbs
        // first, by the one rule.
        SplinePair::Residual { partner, wall } => {
            chart_image(carrier, params, (wall, Some(partner)), band)?.map(|image| vec![image])
        }
        // On one list of spans, which the two-chart tube pairs.
        SplinePair::Charts { a, b } => {
            crate::carrier_image::carrier_images(carrier, params, (a, b), band)
                .map_err(crate::carrier_image::ImageRefusal::into_lane)?
                .map(|(a, b)| vec![a, b])
        }
    };
    let (images, (recorded, limbs)) = images.settle(|images| {
        through(images)?;
        let (limbs, recorded) = geom_core::k_stats::run_replayable(|| {
            limbs_on(&sides, carrier, params, pair, images, extent, band)
        });
        Ok((recorded, limbs?))
    })?;
    Ok(((images, recorded), limbs))
}

/// **C2's three limbs of `carrier` on a spline pair, read through
/// `images`**, over the carrier's span: limbs 1 and 2 against both sides
/// and limb 3's chart tube, levered by `extent`. The door's proof
/// ([`spline_door`]) run on images already in hand.
///
/// # Errors
///
/// The chart speeds' refusal and the limbs'.
// bounds: edge-lane — M7-8, the declare-and-check edge lane: the limbs on images in hand, at
// plane_nurbs_limbs' bound
pub(crate) fn spline_limbs<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    pair: SplinePair<'_, T>,
    images: &ChartImages,
    extent: T,
    band: Band,
) -> Result<SsiCertificate, PlaneNurbsRefusal> {
    limbs_on(
        &Sides::of(pair)?,
        carrier,
        params,
        pair,
        images,
        extent,
        band,
    )
}

/// A spline pair's two sides as the rung-3 door takes them, each chart
/// with its speeds minted: a wall constant along an axis, or with no
/// finite speed bound along one, has no chart a length in metres can cross
/// into, and an image would only meet that as a foot point or a sine that
/// cannot be stated. Limb 3 reads each chart on its own cells and, where
/// those refuse, on its grid (`ChartedNurbs::certificate_grid`), as a
/// trace's does.
struct Sides<'a, T: geom_core::CertifiedBounds>([SsiOperand<'a, T>; 2]);

impl<'a, T: geom_core::CertifiedBounds> Sides<'a, T> {
    fn of(pair: SplinePair<'a, T>) -> Result<Self, PlaneNurbsRefusal> {
        let chart = |s| SsiOperand::nurbs(s).map_err(refusal);
        Ok(Self(match pair {
            SplinePair::Residual { partner, wall } => {
                if Partner::of(partner).is_none() {
                    return Err(PlaneNurbsRefusal::WrongLane {
                        expected: "a plane, sphere, cylinder, cone or torus as the analytic operand",
                    });
                }
                [SsiOperand::Analytic(partner), chart(wall)?]
            }
            SplinePair::Charts { a, b } => [chart(a)?, chart(b)?],
        }))
    }
}

/// [`spline_limbs`] on the sides in hand: the images enter `T` through the
/// net entry ([`geom_core::solved::admit_net`]), and the limbs are what
/// admits them.
// bounds: edge-lane — M7-8, the declare-and-check edge lane: the limbs that admit the images, at
// plane_nurbs_limbs' bound
fn limbs_on<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    Sides([side_a, side_b]): &Sides<'_, T>,
    carrier: &Curve3<T>,
    params: (T, T),
    pair: SplinePair<'_, T>,
    images: &ChartImages,
    extent: T,
    band: Band,
) -> Result<SsiCertificate, PlaneNurbsRefusal> {
    use crate::ssi::certify::{Lane, Limbs, Refused, certify_branch};
    match (pair, images.as_slice()) {
        (SplinePair::Residual { .. }, [image]) => {
            let (_, cert) = geom_core::solved::admit_net(image, enter::<T, _>, |held| {
                let lane = Lane::AtRest {
                    a: side_a,
                    b: side_b,
                    pcurve_a: None,
                    pcurve_b: Some(T::admitted(held)),
                };
                let mut at = Refused::default();
                certify_branch(carrier, params, lane, extent, band, Limbs::All, &mut at)
                    .map_err(refusal)
            })?
            .into_parts();
            Ok(cert)
        }
        (SplinePair::Charts { a, b }, [image_a, image_b]) => pair_limbs(
            (carrier, params),
            [(a, side_a, image_a), (b, side_b, image_b)],
            extent,
            band,
        ),
        _ => unreachable!("one image a chart ([`ChartImages`])"),
    }
}

/// How an edge runs along the carrier its images are of.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Run {
    /// The edge is on the carrier run back ([`Curve3::reversed`]): its
    /// parameter is the carrier's negated.
    pub(crate) back: bool,
    /// The turn the images span, where the carrier is a loop and they span
    /// a whole one: a parameter past it is read whole turns away, at the
    /// same point of the loop. `None` where the images span every
    /// parameter of the edge.
    pub(crate) turn: Option<(f64, f64)>,
}

impl Run {
    /// The edge's parameter is the carrier's, and the images span it.
    pub(crate) const FORWARD: Self = Self {
        back: false,
        turn: None,
    };

    /// Whether the edge runs the carrier back, over the negated parameter.
    pub(crate) fn runs_back(self) -> bool {
        self.back
    }

    /// Where the images hold the edge's parameter `t`.
    fn on_images(self, t: f64) -> f64 {
        let t = if self.back { -t } else { t };
        match self.turn {
            Some((lo, hi)) if t < lo || t > hi => {
                let period = hi - lo;
                (t - ((t - lo) / period).floor() * period).clamp(lo, hi)
            }
            _ => t,
        }
    }
}

/// **An edge's crossing angle over its own extent**, read on `images` of
/// a carrier the edge is a piece of: at each interior station of the
/// [`PXN_FIT_SAMPLES`] schedule over the edge's `params`, the sine of the
/// angle between the pair's normals at the images' feet, levered at the
/// lesser of `extent` (the edge's own) and the surfaces' curvature radius
/// there, decided definitely transverse. The least sine, gated.
///
/// An end is shared with the neighbouring edges, where a vanishing angle
/// is a vertex fact and not this edge's: the analytic `Intersection`
/// arm's own convention. The feet are read, and nothing here places the
/// carrier on its surfaces: the limbs do ([`spline_limbs`]).
///
/// # Errors
///
/// [`PlaneNurbsRefusal::NotTransverse`] at a station decided otherwise,
/// [`PlaneNurbsRefusal::TransversalityEscalated`] at one in band, and
/// [`PlaneNurbsRefusal::ReportedTransversalityPoisoned`].
// bounds: edge-lane — M7-8, the declare-and-check edge lane: the edge's angle at its images' feet,
// at plane_nurbs_limbs' bound
pub(crate) fn spline_crossing<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    (params, run): ((T, T), Run),
    pair: SplinePair<'_, T>,
    images: &ChartImages,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<T, PlaneNurbsRefusal> {
    let feet: Vec<_> = pair
        .charts()
        .zip(images)
        .map(|(wall, image)| schedule_feet((params, run), (wall, image), band))
        .collect();
    let mut min_sin = T::from_f64(f64::MAX);
    for i in 1..PXN_FIT_SAMPLES - 1 {
        let at = |side: usize| feet[side][i as usize];
        let jet = |wall: &NurbsSurface<T>, foot: Point2<f64>| wall.ders_at(foot.x, foot.y);
        let sin_theta = match pair {
            SplinePair::Residual { partner, wall } => {
                let Some(read) = Partner::of(partner) else {
                    unreachable!("a lane's sides have a partner the lane reads ([`Sides::of`])");
                };
                foot_transversality(read, (wall, at(0)), extent, i, band)?
            }
            SplinePair::Charts { a, b } => {
                feet_transversality(jet(a, at(0)), jet(b, at(1)), extent, i, band)
                    .map_err(FeetRefusal::lane)?
            }
        };
        // `Real::min` PROPAGATES poison (unlike `f64::min`, which
        // returns the non-NaN operand), so a poisoned sine cannot
        // be dropped out of this fold — it reaches the guard below.
        min_sin = min_sin.min(sin_theta);
    }
    // FAIL LOUD on a poisoned aggregate. A NaN sine cannot reach here
    // today — the per-sample `decide` above escalates on its levered
    // margin first — but the reported transversality must not depend on
    // that shield holding across future edits to the gate. A poison
    // that ever survives the fold refuses TYPED, carrying the
    // `Invalid` diagnostic, instead of riding out as a reported number
    // no caller can tell from a measurement.
    match pair {
        SplinePair::Residual { partner, .. } => match Partner::of(partner) {
            Some(read) => read.reported(min_sin, band),
            None => unreachable!("the samples above read the partner"),
        },
        SplinePair::Charts { .. } => {
            geom_core::k_stats::gate_measured(NurbsTransversality::PairReported, min_sin, band)
        }
    }
    .map_err(PlaneNurbsRefusal::ReportedTransversalityPoisoned)
}

/// **A partner and a wall definitely transverse at sample `i`'s foot**:
/// the sine of the angle between the partner's normal and the wall's at
/// `foot`, levered over the larger curvature at an edge of `extent`,
/// decided. The sine where it is definite.
// bounds: edge-lane — M7-8, the declare-and-check edge lane: one sample's angle, its refusal's lever
// read at its low end, at plane_nurbs_limbs' bound
fn foot_transversality<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    read: Partner<'_, T>,
    (wall, foot): (&NurbsSurface<T>, Point2<f64>),
    extent: geom_core::Lever<T>,
    i: u32,
    band: Band,
) -> Result<T, PlaneNurbsRefusal> {
    let jet = wall.ders_at(foot.x, foot.y);
    let ((partner_normal, wall_normal), kappa) = read.at_foot(&jet);
    let sin_theta = normal_angle_sine(partner_normal, wall_normal);
    let (arm, reach) = crate::ssi::point_arm(kappa, extent);
    let margin = geom_core::Margin::levered(sin_theta, arm);
    match read.decide_sample(margin, band) {
        Ok(decided) => match Refused::of(decided, band) {
            Some(verdict) => Err(PlaneNurbsRefusal::NotTransverse {
                sample: i,
                lever: PointLever::of(reach.ends().map_or(f64::NAN, Ends::lo)),
                verdict,
            }),
            None => Ok(sin_theta),
        },
        Err(cause) => Err(PlaneNurbsRefusal::TransversalityEscalated { sample: i, cause }),
    }
}

/// The plane × NURBS lanes' partner: a plane.
fn plane_partner<T: Real>(plane: &Surface<T>) -> Result<(), PlaneNurbsRefusal> {
    match plane {
        Surface::Plane { .. } => Ok(()),
        _ => Err(PlaneNurbsRefusal::WrongLane {
            expected: "a plane as the analytic operand",
        }),
    }
}

impl geom_core::solved::net_certificate_roster::Listed for PlaneNurbsIncidence {}

/// A row image's limbs 1 and 2 ([`crate::PcurveCertificate::limbs`]) at
/// their upper ends, limb 1's NaN where it does not certify.
fn limb_ends<T: geom_core::CertifiedEnclosure>(c: &crate::PcurveCertificate<T>) -> (f64, f64) {
    let (on_locus, hull) = c.limbs();
    (certified_ends(on_locus).1, hull)
}

/// What [`plane_nurbs_incidence`] certified: limbs 1 and 2 over both
/// operands, as [`PlaneNurbsLimbs`] reports them.
#[derive(Clone, Copy, Debug)]
pub struct PlaneNurbsIncidence {
    /// Limb 1: the largest on-locus residual over the schedule, over
    /// both operands (the sampled max: it steers, it does not certify),
    /// a circle's exact image read at its residual's upper end.
    pub on_locus_max: f64,
    /// Limb 2: the certified sup-norm distance over the whole span, over
    /// both operands. This is the number that certifies.
    pub hull_sup: f64,
}

/// The arc-rim images a circle carrier may have on `chart`: each of its
/// two boundary rows, in each `u` direction, as [`Pcurve::IsoArc`] from
/// the carrier's `t0` through `span`, its sub-arcs one per chart span
/// pair. The CLOSED-FORM step of [`pick_arc_rim`]: each image is the
/// edge's whole interval onto the chart's whole `u` domain, which is
/// what a rim the kernel built is. [`arc_rim_measured`] is the step for
/// a rim that covers part of the row.
///
/// The chart's sub-arcs are read off its interior `u` knot COUNT, two
/// per sub-arc joint (a rational-quadratic circle's double knots), not
/// off their multiplicities: a chart of another structure gets
/// candidates whose sub-arcs disagree with its row's, which the
/// arc-rim certificate's own knot check refuses. Empty only where the
/// breaks will not form a knot vector, which ascending breaks strictly
/// inside `(0, 1)` always do; an empty list holds nothing, and reads as
/// no candidate.
#[must_use]
pub fn arc_rim_candidates<T: SpanLocate>(
    chart: &NurbsSurface<T>,
    t0: T,
    span: T,
) -> Vec<Pcurve<T>> {
    arc_rim_images(chart, |_, _| Some((t0, span)))
}

/// **The arc-rim images whose arc the row itself measures**: for each
/// boundary row and `u` direction, the WHOLE row's image, its arc read
/// off the row and the carrier circle rather than off the edge's
/// interval. The image is the row's map `t ↦ u` over the row's own arc
/// `[at0, at0 + angle]`, so an edge covering part of the row (a child
/// of a split rim, either half or any sub-interval) evaluates on its
/// own span inside that arc, and a whole rim's arc is its interval.
///
/// - `angle` is the turn the row's interior weight states for its `m`
///   sub-arcs (`arc_rim_turn`, the inverse of the certificate's
///   `w = cos(h/2)`); a row whose weight is not decided below 1 (a
///   polynomial row) states no turn and offers no image;
/// - `at0` is the carrier's angle at the image's start corner (the
///   row's first control point, or its last for the image against `u`),
///   an [`Azimuth`](crate::pcurve_cache::Azimuth) read in the carrier's
///   frame and moved by whole turns onto the branch nearest the middle
///   of the arcs that could hold the edge, `t0 + (span − angle)/2`,
///   the turns decided ([`Period::decide`](crate::pcurve_cache::Period::decide)).
///   The arcs that hold `[t0, t0 + span]` are less than a period wide,
///   so the branch named is one of them where any is, and the marks the
///   decision reads, half a period from that middle, are never near a
///   holding arc. A gap the decision cannot name offers no image.
///
/// A SELECTION, checked: the arc-rim certificate re-derives the
/// circle's form from `at0` and `angle` against the row's control net
/// and decides that the edge's span lies in the arc. Empty for a carrier
/// that is not a circle.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub fn arc_rim_measured<T: Decide>(
    carrier: &Curve3<T>,
    chart: &NurbsSurface<T>,
    (t0, span): (T, T),
    band: Band,
) -> Vec<Pcurve<T>> {
    // A circle carrier, read in its own period.
    let (Curve3::Circle(circle), Some(turn)) = (carrier, carrier.period()) else {
        return Vec::new();
    };
    let frame = circle.frame();
    let (center, axis, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
    let vref = axis.cross(u_ref);
    let spans = arc_rim_spans(chart);
    arc_rim_images(chart, |end, forward| {
        let row = crate::nurbs_iso::boundary_iso_v(chart, end).ok()?;
        let angle = crate::pcurve_cache::arc_rim_turn(&row, spans, band)?;
        let corner = if forward {
            row.control().first()
        } else {
            row.control().last()
        };
        let d = *corner? - center;
        let read = crate::pcurve_cache::Azimuth::of(d.dot(vref), d.dot(u_ref)).principal(band);
        let middle = t0 + (span - angle) * T::from_f64(0.5);
        let k = turn
            .decide(
                IsoImageRead::ArcBranch,
                middle - read,
                geom_core::Margin::of,
                band,
            )
            .ok()?;
        Some((read + turn.times(k), angle))
    })
}

/// The chart's sub-arc count: one per pair of interior `u` knots, plus
/// one ([`arc_rim_candidates`]' note).
fn arc_rim_spans<T: Real>(chart: &NurbsSurface<T>) -> usize {
    let ku = chart.knots_u_f64_interim();
    let (d0, d1) = ku.domain();
    ku.knots().iter().filter(|k| **k > d0 && **k < d1).count() / 2 + 1
}

/// The four arc-rim images, `v₀` first and with the chart's `u` first
/// in each row, each over the arc `arc(end, forward)` names: the row
/// at `v₁` where `end`, running with `u` where `forward`. An arc that
/// is `None` offers no image.
fn arc_rim_images<T: SpanLocate>(
    chart: &NurbsSurface<T>,
    arc: impl Fn(bool, bool) -> Option<(T, T)>,
) -> Vec<Pcurve<T>> {
    let Some(breaks) = uniform_breaks(arc_rim_spans(chart)) else {
        return Vec::new();
    };
    let ((cu0, cu1), (cv0, cv1)) = (
        chart.knot_values_u().domain(),
        chart.knot_values_v().domain(),
    );
    [(false, cv0), (true, cv1)]
        .into_iter()
        .flat_map(|(end, v)| {
            let ends = row_end_weights(chart, end);
            [(true, cu0, cu1 - cu0), (false, cu1, cu0 - cu1)].map(|(forward, p0x, sign)| {
                arc(end, forward).map(|(t0, angle)| Pcurve::IsoArc {
                    line: crate::ChartLine::row(v),
                    g0: p0x,
                    gd: sign,
                    t0,
                    angle,
                    breaks: breaks.clone(),
                    ends: if forward {
                        ends.as_slice().into()
                    } else {
                        ends.iter().rev().copied().collect()
                    },
                })
            })
        })
        .flatten()
        .collect()
}

/// **A boundary row's end weights**, along the chart's `u`, where they
/// are not one value ([`Pcurve::IsoArc`]'s `ends`). Empty for a row at
/// one end weight, and for a row the chart cannot give.
fn row_end_weights<T: SpanLocate>(chart: &NurbsSurface<T>, end: bool) -> Vec<T> {
    let Ok(row) = crate::nurbs_iso::boundary_iso_v(chart, end) else {
        return Vec::new();
    };
    let ends = crate::pcurve_cache::joint_weights(&row);
    if crate::pcurve_cache::one_value(&ends) {
        Vec::new()
    } else {
        ends
    }
}

/// **The `k`-th of `m` uniform breakpoints on `[0, 1]`**, the share
/// `k` of `m`: where a circle's sub-arcs join.
///
/// One value for every reader of a joint, because the mesher's crease
/// line is only exact if they agree to the bit:
/// `sweep::skin::segment_curve` enters its joint knots from it
/// ([`geom_core::Real::share`]), and the arc rim's sub-arc locator
/// ([`Pcurve::IsoArc`]'s `breaks`) and the mesher's chord schedule read
/// its `f64` ([`Share::get`](geom_core::Share::get)). A chord schedule
/// of `q·m` points then lands on each joint exactly, since
/// `(q·k)/(q·m)` and `k/m` are the same real, rounded once.
#[must_use]
pub fn sub_arc_joint(k: usize, m: usize) -> geom_core::Share {
    geom_core::Share::of(k, m)
}

/// **Joint `k` of an arc of `m` sub-arcs as its part of the sweep**,
/// `k/m` formed at `T`: the fraction whose angle is `k·Δ` exactly,
/// `Δ = θ/m` the sub-arc's sweep the tangent-intersection points are
/// built from. The one form of it: the skin's joint control point
/// (`sweep::skin::segment_curve`) and the loft's cut at a joint
/// (`sweep::loft`) are the arc's point at this fraction, so they are
/// one point at every scalar. The knot the joint sits at is structure
/// and is [`sub_arc_joint`]'s share, a different thing: the rounded
/// `f64` the knot vector holds.
#[must_use]
pub fn sub_arc_joint_part<T: Real>(k: usize, m: usize) -> T {
    T::integer(k) / T::integer(m)
}

/// **Where an arc of `m` uniform sub-arcs is at its fraction `u ∈ [0, 1]`**
/// of the whole: `(k, s)`, the sub-arc `k` and its own fraction `s`,
/// located on the [`Pcurve::IsoArc`] sub-arc breaks ([`uniform_breaks`])
/// as the arc rim's map locates them. A joint [`sub_arc_joint`]`(k, m)`
/// reads `(k, 0)` exactly, and `u = 1` reads `(m − 1, 1)`. `None` for
/// `m = 0` or a `u` off `[0, 1]`.
#[must_use]
#[allow(clippy::cast_precision_loss)]
pub fn sub_arc_at(u: f64, m: usize) -> Option<(usize, f64)> {
    if m == 0 || !(0.0..=1.0).contains(&u) {
        return None;
    }
    let breaks = uniform_breaks(m)?;
    let k = u
        .locate_spans(&breaks)?
        .first
        .index()
        .saturating_sub(breaks.degree())
        .min(m - 1);
    let s = if u == sub_arc_joint(k, m).get() {
        0.0
    } else if u == 1.0 {
        1.0
    } else {
        u * m as f64 - k as f64
    };
    Some((k, s))
}

/// `tan(Δ/4)` for a rational-quadratic sub-arc of sweep `Δ`, through
/// the scalar's own `sin_cos` alone: the one constant of
/// [`sub_arc_fraction_at_angle`] and [`sub_arc_angle_at_fraction`].
#[must_use]
pub fn sub_arc_tan_quarter<T: Real>(delta: T) -> T {
    let (s, c) = (delta * T::from_f64(0.25)).sin_cos();
    s / c
}

/// **The rational-quadratic sub-arc's one identity** between its own
/// parameter `s ∈ [0, 1]` and the angle `φ` from its middle, for a
/// sub-arc of sweep `Δ` (`tan_q = tan(Δ/4)`, [`sub_arc_tan_quarter`]):
/// `tan(φ/2) = (2s − 1)·tan(Δ/4)`. This direction, `s` at `φ`, uses
/// the scalar's `sin_cos` alone; [`sub_arc_angle_at_fraction`] is the
/// other.
#[must_use]
pub fn sub_arc_fraction_at_angle<T: Real>(phi: T, tan_q: T) -> T {
    let (s_h, c_h) = (phi * T::from_f64(0.5)).sin_cos();
    T::from_f64(0.5) + (s_h / c_h) / (T::from_f64(2.0) * tan_q)
}

/// [`sub_arc_fraction_at_angle`]'s identity the other way: the angle
/// from the sub-arc's middle at its parameter `s`,
/// `2·atan((2s − 1)·tan(Δ/4))`.
#[must_use]
pub fn sub_arc_angle_at_fraction<T: Real>(s: T, tan_q: T) -> T {
    T::from_f64(2.0) * ((T::from_f64(2.0) * s - T::one()) * tan_q).atan()
}

/// The uniform clamped degree-1 knot vector on `[0, 1]` with `spans ≥ 1`
/// spans: an [`Pcurve::IsoArc`]'s sub-arc locator (pure `f64`
/// structure, which keeps the variant `T`-generic). `None` only where
/// [`KnotVector::clamped`] refuses, which its ascending breaks never
/// give it.
fn uniform_breaks(spans: usize) -> Option<KnotVector> {
    let mut knots = vec![0.0, 0.0];
    for k in 1..spans {
        knots.push(sub_arc_joint(k, spans).get());
    }
    knots.extend([1.0, 1.0]);
    KnotVector::clamped(knots, 1).ok()
}

/// **The arc rim's image, picked**: the first of [`arc_rim_candidates`],
/// then of [`arc_rim_measured`], that holds the carrier at the interior
/// probe ([`probe_pick`]). The ONE selection among them, the pcurve
/// mint's (`topo::pcurves`) and the incidence lane's
/// ([`plane_nurbs_incidence`]) alike. The same schedule as the mint's
/// boundary-iso one: the closed form a built rim has, then the map the
/// geometry measures, for a rim that covers part of its row.
///
/// **The row and the `u` direction are one pick.** A rim the kernel
/// built runs with the chart's increasing `u`; one it imported need not
/// (#327: a promoted rim circle's `axis` comes from the file's own
/// winding, and a cylinder wall's two rims routinely wind oppositely).
/// A rim against `u` starts at the `u₁` corner, so neither the start
/// nor a fixed corner can name its row, and on a FULL-PERIOD rim the
/// two `u` boundaries are one 3-D point. So the four images are judged
/// together by the probe, whose point a quarter of the arc in is where
/// the directions are a half-period apart. A SELECTION, checked: the arc-rim certification
/// follows.
///
/// `Ok(None)` where `wall` has no spline chart, or no candidate holds
/// at the probe.
///
/// # Errors
///
/// The first in-band candidate's [`Indeterminate`] where none holds, the
/// closed-form step's ahead of the measured step's: an undecided pick
/// is not a definite miss. An in-band closed-form candidate does not
/// stop the measured step, whose shown image is the answer. A lane
/// choice reads the error as "not shown" and takes its general lane;
/// a loft's section rim is such a choice (D3), and ends an undecided
/// pick as it ends a definite miss, in its degree-1 lever.
pub fn pick_arc_rim<T: Decide>(
    carrier: &Curve3<T>,
    (t0, span): (T, T),
    wall: &Surface<T>,
    band: Band,
) -> Result<Option<Pcurve<T>>, Indeterminate> {
    let Some(chart) = wall.spline_chart() else {
        return Ok(None);
    };
    let pick = |candidates| {
        probe_pick(
            IsoImageRead::ArcRowDirection,
            carrier,
            (t0, span),
            wall,
            band,
            candidates,
        )
    };
    let closed = pick(arc_rim_candidates(chart, t0, span));
    if let Ok(Some(image)) = closed {
        return Ok(Some(image));
    }
    match (
        closed,
        pick(arc_rim_measured(carrier, chart, (t0, span), band)),
    ) {
        (_, Ok(Some(image))) => Ok(Some(image)),
        (Err(cause), _) | (Ok(_), Err(cause)) => Err(cause),
        (Ok(_), Ok(None)) => Ok(None),
    }
}

/// **The probe**: the first candidate chart image that holds the carrier
/// at both ends of the edge's span and a quarter of it in, metered in
/// METRES against the chart at the image's own points, the largest of
/// the three misses deciding (D4 ¶1). The pcurve mint's iso arms and
/// [`pick_arc_rim`] alike: one judge for every closed-form and measured
/// candidate.
///
/// **Why three points.** The ends alone cannot separate the candidates:
/// on a whole rim every closed-form image passes through the chart's
/// corners, and on a full-period one the two `u` directions share both
/// ends; a quarter span in is where the rows and directions part. The
/// quarter point alone cannot either: a closed-form image maps the edge's
/// interval onto the chart's whole domain, and for each sub-span there is
/// a start at which that wrong map crosses the carrier exactly a quarter
/// in. The ends rule that out: a closed-form image puts its ends on
/// domain ends, so it holds an edge's ends only where they ARE domain
/// ends, the whole-domain edge it is the image of. Among images on one
/// locus whose moving map is affine in the parameter (every iso line),
/// two ends fix the map. A SELECTION, checked: the full certification
/// follows every derivation.
///
/// Escalations are DEFERRED per candidate, so an indeterminate one does
/// not rob the rest of their turn; the first is answered only when no
/// candidate holds.
pub fn probe_pick<T: Decide>(
    what: impl geom_core::Names,
    carrier: &Curve3<T>,
    (t0, span): (T, T),
    surface: &Surface<T>,
    band: Band,
    candidates: impl IntoIterator<Item = Pcurve<T>>,
) -> Result<Option<Pcurve<T>>, Indeterminate> {
    first_within(
        what,
        candidates,
        band,
        probe_miss(carrier, (t0, span), surface),
    )
}

/// [`probe_pick`]'s reading of a candidate: the largest of its three
/// misses.
pub(crate) fn probe_miss<T: Decide>(
    carrier: &Curve3<T>,
    (t0, span): (T, T),
    surface: &Surface<T>,
) -> impl Fn(&Pcurve<T>) -> geom_core::Margin<T> {
    let at = [t0, t0 + span * T::from_f64(0.25), t0 + span].map(|t| (t, carrier.eval(t)));
    move |cand| {
        let miss = |&(t, point): &(T, Point3<T>)| {
            let uv = cand.eval(t);
            point.distance(surface.eval(uv.x, uv.y))
        };
        let [start, quarter, end] = at.each_ref().map(miss);
        geom_core::Margin::of(quarter.max(start).max(end))
    }
}

/// **An iso line that measured chart feet place**: a proposal, as a
/// fitted image is, its feet the `f64` the inversion found
/// ([`crate::FittedLane::chart_foot`]) until its row's certificate admits
/// it ([`crate::FittedLaneOf::admit_line`]). What the description or the
/// chart states of it is in `T`.
#[derive(Clone, Copy, Debug)]
pub enum MeasuredLine<T> {
    /// The column at the start's foot, under a stated moving map.
    Column {
        /// The start's foot.
        foot: Point2<f64>,
        /// The moving coordinate at the parameter zero.
        at0: T,
        /// The moving coordinate's rate.
        rate: T,
    },
    /// A line whose moving map the two ends' feet measure.
    Through {
        /// The start's foot and the end's.
        feet: [Point2<f64>; 2],
        /// The coordinate the line holds.
        axis: ChartAxis,
        /// The value it is held at: a boundary of the chart, or `None`
        /// for the start's foot's own.
        held: Option<T>,
    },
}

impl<T: Real> MeasuredLine<T> {
    /// The iso image over the edge's interval `params`, the feet through
    /// the net entry's `lift`.
    pub(crate) fn entered(
        &self,
        params: (T, T),
        lift: &geom_core::solved::NetLift<'_, T>,
    ) -> Pcurve<T> {
        match *self {
            Self::Column { foot, at0, rate } => Pcurve::IsoLine {
                line: ChartLine::column(lift.enter(foot.x)),
                at0,
                rate,
            },
            Self::Through { feet, axis, held } => {
                let [from, to] = feet.map(|foot| match axis {
                    ChartAxis::U => (foot.x, foot.y),
                    ChartAxis::V => (foot.y, foot.x),
                });
                let map = (lift.enter(from.1), lift.enter(to.1));
                let at = held.unwrap_or_else(|| lift.enter(from.0));
                match axis {
                    ChartAxis::U => Pcurve::iso_column(at, map, params),
                    ChartAxis::V => Pcurve::iso_row(at, map, params),
                }
            }
        }
    }
}

/// **The first candidate whose margin decides Zero**, in order: the
/// ladder ([`geom_core::ladder::climb`], [`Answering::First`]: which
/// candidate answers is the answer) whose answer is a margin decided
/// within. A candidate whose margin is in band does not stop the search,
/// and refuses only where no candidate decides Zero; where a later one
/// does, the in-band one's escalation stays live, since it may truly be
/// within and the answer. `Ok(None)` where every margin is decided off.
///
/// [`Answering::First`]: geom_core::ladder::Answering::First
///
/// # Errors
///
/// The ladder's ranked [`Indeterminate`] (an unreadable margin, else the
/// first in band), where none decides Zero.
pub fn first_within<N: geom_core::decision::Names, C, T: Decide>(
    name: N,
    candidates: impl IntoIterator<Item = C>,
    band: Band,
    margin: impl Fn(&C) -> geom_core::Margin<T>,
) -> Result<Option<C>, Indeterminate> {
    use geom_core::ladder::{Answering, Climb, Rung, climb};
    match climb(Answering::First, candidates, |cand| {
        let m = margin(&cand);
        Rung::decide(name, m, band, |d| (d.sign == Sign::Zero).then_some(cand))
    }) {
        Climb::Answered { answer, .. } => Ok(Some(answer)),
        Climb::Passed => Ok(None),
        Climb::Undecided(cause) => Err(cause),
    }
}

/// **Incidence alone on a plane × NURBS pair**: [`plane_nurbs_limbs`]'
/// limbs 1 and 2 and nothing about how the two surfaces meet — no
/// normal-angle sweep and no uniqueness tube. It is `OnPair`'s
/// certificate on that pair, which states the carrier lies on both
/// surfaces and leaves the meeting to tier 3.
///
/// The plane side is limbs 1 and 2 against its implicit form. The wall
/// side is metered against the wall's spline chart (`wall` is a
/// described NURBS wall, or an `Approx` one whose chart is its FIT):
///
/// - **A circle carrier** — an arc rim — first through its exact
///   [`Pcurve::IsoArc`] image's certificate ([`PcurveCache::certify`](crate::pcurve_cache::PcurveCache::certify),
///   `MapResidualIsoHull`): limb 1 its sampled residual, limb 2 its
///   envelope. The image is `stated` where the caller holds one (the
///   pcurve the mint already stored for this rim), certified as it
///   stands; otherwise it is [`pick_arc_rim`]'s, the mint's own pick.
///   The certificate compares the wall's whole boundary row with the
///   circle in the row's own spline space, over the image's arc, which
///   it decides holds the edge's span; a rim covering part of the row
///   takes the row over the arc the row measures
///   ([`arc_rim_measured`]). Its one limit is **an `f64` read**: the
///   row's weight pattern is read on the `f64` value channel.
///
///   A stated image its certificate refuses definitely refuses the edge
///   ([`PlaneNurbsRefusal::StatedImage`]): `Ok` certifies the image the
///   caller stated, never another in its place. Where a picked image
///   does not certify, or a stated one reads in band,
///   [`ArcRimRefusal`]'s policy decides: the carrier reads the image
///   derived below, a sound certificate of its own.
/// - **Any other carrier**: the carrier's fitted chart image
///   ([`chart_image`], the full lane's) and limbs 1 and 2 over it.
///
/// Incidence on an `Approx` wall's description is this bound plus the
/// fit's own recorded distance from it, which the surface carries
/// ([`geom::ApproxSurface`]); nothing here adds the two
/// (`work/tang/an-approx-walls-edge-residual-is-recorded-against-its-fit.md`).
///
/// # Errors
///
/// [`PlaneNurbsRefusal`]: the analytic side not a plane, a non-spline
/// wall, a foot that will not converge, an image that will
/// not fit, and either limb's refusal with its measured bound;
/// [`PlaneNurbsRefusal::ArcRim`] for a circle carrier whose exact image
/// refused definitely and whose fitted path refused at a limb.
// bounds: edge-lane — M7-8, the declare-and-check edge lane: its incidence alone for OnPair, at the
// same bound
pub fn plane_nurbs_incidence<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    plane: &Surface<T>,
    wall: &Surface<T>,
    stated: Option<&Pcurve<T>>,
    band: Band,
) -> Result<PlaneNurbsIncidence, PlaneNurbsRefusal> {
    use crate::ssi::certify::IncidenceOperand;
    let Some(chart) = wall.spline_chart() else {
        return Err(PlaneNurbsRefusal::WrongLane {
            expected: "a spline chart as the wall",
        });
    };
    plane_partner(plane)?;
    let exact = match carrier {
        Curve3::Circle(..) => Some(exact_arc_rim(carrier, params, wall, stated, band)),
        _ => None,
    };
    if let Some(ExactRim::Certified(cache)) = &exact {
        let (own_locus, envelope) = limb_ends(cache.certificate());
        let (on_locus, hull) = crate::ssi::certify::incidence_limbs(
            carrier,
            params,
            &[IncidenceOperand::Analytic(plane)],
            band,
            &mut crate::ssi::certify::Refused::default(),
        )
        .map_err(refusal)?;
        return Ok(PlaneNurbsIncidence {
            on_locus_max: widest(on_locus, own_locus),
            hull_sup: widest(hull, envelope),
        });
    }
    // A stated image is certified as it stands or not at all: one its
    // certificate refused definitely is not replaced by an image derived
    // here, or `Ok` would cover an image that was refused.
    if let (Some(_), Some(ExactRim::Refused(iso, read))) = (stated, &exact) {
        return Err(PlaneNurbsRefusal::StatedImage {
            iso: *iso,
            read: *read,
        });
    }
    // The carrier's fitted chart image alone: the wall's grid and chart
    // speeds are the tube's, which incidence does not ask.
    let limbs = |pcurve: &NurbsCurve2<f64>| {
        geom_core::solved::admit_net(pcurve, enter::<T, _>, |held| {
            let pcurve = T::admitted(held);
            #[cfg(test)]
            if crate::pcurve_cache::mutants::net_entry_unchecked() {
                return Ok(PlaneNurbsIncidence {
                    on_locus_max: 0.0,
                    hull_sup: 0.0,
                });
            }
            crate::ssi::certify::incidence_limbs(
                carrier,
                params,
                &[
                    IncidenceOperand::Analytic(plane),
                    IncidenceOperand::Chart(chart, NetClosure::of(chart, band), pcurve),
                ],
                band,
                &mut crate::ssi::certify::Refused::default(),
            )
            .map(|(on_locus_max, hull_sup)| PlaneNurbsIncidence {
                on_locus_max,
                hull_sup,
            })
            .map_err(refusal)
        })
        .map(|admitted| *admitted.bound())
    };
    let fitted = chart_image(carrier, params, (chart, Some(plane)), band)
        .and_then(|proposed| proposed.settle(limbs))
        .map(|(_, incidence)| incidence);
    fitted.map_err(|e| after_exact(e, exact.as_ref().and_then(ExactRim::refused)))
}

/// **What an arc rim's exact image read** ([`exact_arc_rim`]): the lane
/// choice between it and the chart's fitted image (D3,
/// [`ArcRimRefusal`]'s policy). `C` is what a certified image carries.
enum ExactRim<C> {
    /// The pick showed an image and its certificate certified.
    Certified(C),
    /// Decided against the exact image: its certificate's refusing check
    /// (`None` where the refusal was no check's), or `None` where every
    /// candidate decided off the carrier at the pick's probe.
    Refused(Option<crate::pcurve_cache::PcurveCheck>, Option<MarginDiag>),
    /// The pick or the certificate read in band. It takes the fitted
    /// image as `Refused` does, and the fitted image's refusal stands as
    /// itself.
    InBand,
}

impl<C> ExactRim<C> {
    /// The refusing check [`after_exact`] carries, for a definite refusal
    /// alone.
    fn refused(&self) -> Option<(Option<crate::pcurve_cache::PcurveCheck>, Option<MarginDiag>)> {
        match self {
            Self::Refused(iso, read) => Some((*iso, *read)),
            Self::Certified(_) | Self::InBand => None,
        }
    }
}

/// **An arc rim's exact image on a chart, and its certificate**: `stated`
/// as it stands where the caller holds one, otherwise
/// [`pick_arc_rim`]'s. The one home of that reading for every lane
/// that meters a circle carrier against a spline chart
/// ([`plane_nurbs_incidence`], [`nurbs_pair_limbs`]).
fn exact_arc_rim<T: Decide>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    wall: &Surface<T>,
    stated: Option<&Pcurve<T>>,
    band: Band,
) -> ExactRim<crate::pcurve_cache::PcurveCache<T>> {
    use crate::pcurve_cache::{PcurveCache, PcurveCertifyError as E};
    let image = match stated {
        Some(image) => image.clone(),
        None => match pick_arc_rim(carrier, (t0, t1 - t0), wall, band) {
            Ok(Some(image)) => image,
            Ok(None) => return ExactRim::Refused(None, None),
            Err(_) => return ExactRim::InBand,
        },
    };
    match PcurveCache::certify(image, t0, t1, carrier, wall, band) {
        Ok(cache) => ExactRim::Certified(cache),
        Err(E::Escalated { .. } | E::FittedEscalated { .. }) => ExactRim::InBand,
        // The carrier's incidence read in band (or at a pose) is no
        // definite refusal of the exact image, by the one policy.
        Err(read) if crate::IncidenceRead::of(&read).is_some_and(|read| !read.is_definite()) => {
            ExactRim::InBand
        }
        Err(refused) => ExactRim::Refused(refused.refused_check(), refused.refused_margin()),
    }
}

/// **The certified NURBS × NURBS derivation** — [`plane_nurbs_limbs`]
/// for an edge between two spline charts, a described wall or a fit on
/// either side: the carrier's chart image on EACH chart
/// (`carrier_image::carrier_images`, the two on one list of spans), the
/// normal angle between the two charts at each
/// interior sample's feet decided definitely transverse, and C2's
/// certificate against both, its limb 3 the two-chart tube
/// ([`crate::ssi::SsiTube::TwoChart`]).
///
/// The images are re-derived here, as the plane lane's is, so the
/// limb-2 bound is this lane's own and need not reproduce the section's
/// certificate bit for bit.
///
/// **A circle carrier** — a rim — reads limbs 1 and 2 on each chart
/// through that chart's exact [`Pcurve::IsoArc`] image where one
/// certifies ([`exact_arc_rim`], [`plane_nurbs_incidence`]'s reading,
/// the image picked from the chart's own boundary rows by
/// [`pick_arc_rim`]): its certificate's sampled residual and envelope.
/// Where it does not certify, [`ArcRimRefusal`]'s policy decides, as on
/// the plane lane: the chart reads its fitted image's limbs. Every reading of
/// limbs 1 and 2 bounds the carrier's distance from the chart from
/// above, so an exact image's certified bound and a fitted image's
/// refusal never disagree on which side of the band the carrier lies:
/// the fitted refusal says only that its image cannot show it, and the
/// certified bound is the one used. Limb 3's tube is built about the
/// image each chart's limb 2 read: on an exact chart, the polyline
/// through the exact image at the fitted image's knots
/// ([`exact_chart_image`]), whose windows hold the exact image.
///
/// **What the bound is about.** The two fitted images enter `T` together
/// through the net entry ([`geom_core::solved::admit_net`]), and the
/// limbs the lane returns are what admitted them. On a chart whose exact
/// image certifies, limbs 1 and 2 are the exact image's certificate and
/// the fitted net is read only for its knots, so those limbs bound the
/// carrier's distance from the chart, not the fitted net's. A tube built
/// about an exact chart's polyline refuses along its boundary row
/// (`work/splice/a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary.md`);
/// where it would prove one arc, the lane refuses by name
/// ([`PlaneNurbsRefusal::Unsupported`]) rather than return a bound about
/// an image it did not admit.
///
/// # Errors
///
/// [`PlaneNurbsRefusal`], whose vocabulary this lane shares: a foot that
/// will not converge, an image that will not fit, a sample whose two
/// charts are not definitely transverse, and a limb's refusal with its
/// measured bound ([`PlaneNurbsRefusal::ArcRim`] after an exact image
/// refused definitely).
// bounds: edge-lane — M7-8, the declare-and-check edge lane: its NURBS x NURBS twin, at the same
// bound
pub fn nurbs_pair_limbs<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    a: &NurbsSurface<T>,
    b: &NurbsSurface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<PlaneNurbsLimbs<T>, PlaneNurbsRefusal> {
    spline_edge_limbs(carrier, params, SplinePair::Charts { a, b }, extent, band)
}

/// The two-chart limbs ([`nurbs_pair_limbs`]'s docs) on each chart's
/// side and fitted image, admitted together.
// bounds: edge-lane — M7-8, the declare-and-check edge lane: the two charts' limbs, at
// nurbs_pair_limbs' bound
fn pair_limbs<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    (carrier, params): (&Curve3<T>, (T, T)),
    [(a, op_a, image_a), (b, op_b, image_b)]: [(&NurbsSurface<T>, &SsiOperand<'_, T>, &NurbsCurve2<f64>);
        2],
    extent: T,
    band: Band,
) -> Result<SsiCertificate, PlaneNurbsRefusal> {
    // The two fitted images, admitted together by the limbs below.
    let pair = (image_a.clone(), image_b.clone());
    let enter_pair = |(image_a, image_b): &(NurbsCurve2<f64>, NurbsCurve2<f64>),
                      lift: &NetLift<'_, T>| {
        #[cfg(test)]
        if crate::pcurve_cache::mutants::pair_enters_one_image() {
            return Ok((entered(image_a, lift), entered(image_a, lift)));
        }
        Ok((entered(image_a, lift), entered(image_b, lift)))
    };
    let (_, limbs) = geom_core::solved::admit_net(&pair, enter_pair, |held| {
        let (pcurve_a, pcurve_b) = T::admitted(held);
        let (exact_a, exact_b) = (
            exact_chart_image(carrier, params, (a, pcurve_a), band)?,
            exact_chart_image(carrier, params, (b, pcurve_b), band)?,
        );
        // Neither chart's image is exact: the three limbs in one call, the
        // one a search certifies its branch by, so that a search's proof run
        // again here records what the search recorded
        // (`crate::locus_certificate`).
        if let (None, None) = (&exact_a, &exact_b) {
            return crate::ssi::certify::certify_branch(
                carrier,
                params,
                crate::ssi::certify::Lane::AtRest {
                    a: op_a,
                    b: op_b,
                    pcurve_a: Some(pcurve_a),
                    pcurve_b: Some(pcurve_b),
                },
                extent,
                band,
                crate::ssi::certify::Limbs::All,
                &mut crate::ssi::certify::Refused::default(),
            )
            .map_err(refusal);
        }
        // Limbs 1 and 2 on each chart: an exact image's certificate where
        // one certified, read as a shared row's certificate reads it, the
        // fitted image's limbs otherwise.
        let (mut on_locus_max, mut hull_sup) = (0.0_f64, 0.0_f64);
        for (chart, fitted, exact) in [(a, pcurve_a, &exact_a), (b, pcurve_b, &exact_b)] {
            let (on_locus, hull) = match exact {
                Some(ExactRim::Certified((cache, _))) => limb_ends(cache.certificate()),
                _ => crate::ssi::certify::incidence_limbs(
                    carrier,
                    params,
                    &[crate::ssi::certify::IncidenceOperand::Chart(
                        chart,
                        NetClosure::of(chart, band),
                        fitted,
                    )],
                    band,
                    &mut crate::ssi::certify::Refused::default(),
                )
                .map_err(|e| after_exact(refusal(e), exact.as_ref().and_then(ExactRim::refused)))?,
            };
            on_locus_max = widest(on_locus_max, on_locus);
            hull_sup = widest(hull_sup, hull);
        }
        // Limb 3 alone, its tube about the image each chart's limb 2 read.
        // In this witness lane the choice is unguardable: the exact image's
        // polyline and the fitted feet agree to the foot's precision, and no
        // witness through an exact chart reaches `Ok`, since a carrier on a
        // chart's boundary row refuses here
        // (`work/splice/a-two-chart-tube-cannot-prove-one-arc-along-a-chart-boundary.md`).
        // A rim on both walls' boundary rows is a shared row, certified
        // without this tube.
        fn tube_image<'a, C, T: Real>(
            exact: &'a Option<ExactRim<(C, NurbsCurve2<T>)>>,
            fitted: &'a NurbsCurve2<T>,
        ) -> &'a NurbsCurve2<T> {
            match exact {
                Some(ExactRim::Certified((_, polyline))) => polyline,
                _ => fitted,
            }
        }
        let cert = crate::ssi::certify::certify_branch(
            carrier,
            params,
            crate::ssi::certify::Lane::AtRest {
                a: op_a,
                b: op_b,
                pcurve_a: Some(tube_image(&exact_a, pcurve_a)),
                pcurve_b: Some(tube_image(&exact_b, pcurve_b)),
            },
            extent,
            band,
            crate::ssi::certify::Limbs::Tube,
            &mut crate::ssi::certify::Refused::default(),
        )
        .map_err(refusal)?;
        // Unreached by any carrier today: an exact image is a chart's
        // boundary row, and limb 3's tube about it refuses `AlongSide`
        // above. Its row is at this function's level (`net_entry_rows`).
        tube_about_admitted([&exact_a, &exact_b])?;
        Ok(SsiCertificate {
            on_locus_max,
            hull_sup,
            ..cert
        })
    })?
    .into_parts();
    Ok(limbs)
}

/// A spline pair's crossing angle refused at a sample, or its reported
/// minimum poisoned: [`PlaneNurbsRefusal`]'s three transversality arms,
/// holding the lever's reach as the scalar it was read at.
pub(crate) enum FeetRefusal<T> {
    /// [`PlaneNurbsRefusal::NotTransverse`].
    NotTransverse {
        sample: u32,
        reach: T,
        verdict: Refused,
    },
    /// [`PlaneNurbsRefusal::TransversalityEscalated`].
    Escalated { sample: u32, cause: Indeterminate },
    /// [`PlaneNurbsRefusal::ReportedTransversalityPoisoned`].
    Poisoned(Indeterminate),
}

// sole-bounds: payload — `lane` folds a spline pair's transversality refusal into the lane's: the
// lever's reach is read at its low end into the refusal's `PointLever` and stops there; the verdict
// it travels with was decided before
impl<T: Bounds> FeetRefusal<T> {
    /// The lane's refusal, its lever named by the reach's bracket.
    pub(crate) fn lane(self) -> PlaneNurbsRefusal {
        match self {
            FeetRefusal::NotTransverse {
                sample,
                reach,
                verdict,
            } => PlaneNurbsRefusal::NotTransverse {
                sample,
                lever: PointLever::of(reach.ends().map_or(f64::NAN, Ends::lo)),
                verdict,
            },
            FeetRefusal::Escalated { sample, cause } => {
                PlaneNurbsRefusal::TransversalityEscalated { sample, cause }
            }
            FeetRefusal::Poisoned(cause) => {
                PlaneNurbsRefusal::ReportedTransversalityPoisoned(cause)
            }
        }
    }
}

/// **Two spline charts definitely transverse at sample `i`'s feet**:
/// the sine of the angle between their normals at the jets `ja` and `jb`, levered over the larger principal curvature at an
/// edge of `extent`, decided. The sine where it is definite.
fn feet_transversality<T: Decide>(
    ja: geom::SurfaceJet<T>,
    jb: geom::SurfaceJet<T>,
    extent: geom_core::Lever<T>,
    i: u32,
    band: Band,
) -> Result<T, FeetRefusal<T>> {
    let sin_theta = normal_angle_sine(ja.du.cross(ja.dv), jb.du.cross(jb.dv));
    let kappa = crate::shape_operator::max_principal_curvature(&ja)
        .max(crate::shape_operator::max_principal_curvature(&jb));
    let (arm, reach) = crate::ssi::point_arm(kappa, extent);
    let margin = geom_core::Margin::levered(sin_theta, arm);
    match crate::dihedral::decide_reported(NurbsTransversality::Pair, margin, band) {
        Ok(decided) => match Refused::of(decided, band) {
            Some(verdict) => Err(FeetRefusal::NotTransverse {
                sample: i,
                reach,
                verdict,
            }),
            None => Ok(sin_theta),
        },
        Err(cause) => Err(FeetRefusal::Escalated {
            sample: i,
            cause: cause.erased(),
        }),
    }
}

/// **A shared row's two walls, definitely transverse along it**: the
/// reading [`spline_crossing`] makes at its interior stations, here at
/// the certification schedule's interior samples and at each wall's own
/// row image (`image_a` on `a`, `image_b` on `b`), the feet the row
/// states rather than ones a projection found, each wall read as the one
/// that holds `carrier` exactly ([`crate::contact::EdgeOnRow`]). The
/// smallest sine, gated as that lane gates its own.
pub(crate) fn row_transversality<T: Decide>(
    carrier: &Curve3<T>,
    params: (T, T),
    (a, image_a): (&NurbsSurface<T>, &Pcurve<T>),
    (b, image_b): (&NurbsSurface<T>, &Pcurve<T>),
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<T, FeetRefusal<T>> {
    let (t0, t1) = params;
    let held = |wall: &NurbsSurface<T>, image: &Pcurve<T>, t: T| {
        let foot = image.eval(t);
        // An image may run on past a closed wall's seam; the wall there is its
        // copy a period back, and not the last span's extension.
        let (u, v) = crate::chart_cover::named_in_domain(wall, (foot.x, foot.y), band);
        let jet = wall.ders(u, v);
        crate::contact::EdgeOnRow::at(image, carrier, t).map_or(jet, |row| row.held(&jet))
    };
    let mut min_sin = T::from_f64(f64::MAX);
    for i in 1..crate::certify::CERT_SAMPLES - 1 {
        let t = crate::certify::sample_param(t0, t1, i);
        let (ja, jb) = (held(a, image_a, t), held(b, image_b, t));
        let sin_theta = feet_transversality(ja, jb, extent, i, band)?;
        min_sin = min_sin.min(sin_theta);
    }
    geom_core::k_stats::gate_measured(NurbsTransversality::PairReported, min_sin, band)
        .map_err(FeetRefusal::Poisoned)
}

/// **A circle carrier's exact image on a spline chart** ([`exact_arc_rim`],
/// the chart taken as its wall): [`ExactRim::Certified`] with the
/// polyline limb 3's tube is built about where it certifies, and its
/// other readings as they stand ([`ArcRimRefusal`]'s policy sends the
/// chart to its fitted image). `None` for any other carrier.
///
/// The polyline runs through the image's points at the fitted image's
/// breaks, `Q(tₖ) = E(tₖ)`, each read at `T`. The image is the segment
/// `p₀ → p₀ + p_d` traversed monotonically ([`Pcurve::chart_box`]), so
/// over a knot span it lies in the hull of its two ends: inside every
/// window holding that span, which is what the tube padded about `Q`
/// proves over.
/// The polyline shares the fitted image's breaks, so the two charts'
/// windows pair span for span.
///
/// The image lies on the chart's own knot rectangle: the pick reads its
/// candidates off the rectangle's boundary rows, and the certificate
/// decides that the edge's span lies in the image's arc. A rim across a
/// closed chart's seam lies on no single arc of a row, so it has no
/// exact image here and reads its fitted one.
///
/// The chart is cloned into a [`Surface`] for the pick and the
/// certificate, which read a surface; the lane holds the chart alone.
///
/// # Errors
///
/// [`PlaneNurbsRefusal::Unsupported`] where the fitted image's breaks
/// form no polyline.
#[allow(clippy::type_complexity)]
fn exact_chart_image<T: Decide>(
    carrier: &Curve3<T>,
    params: (T, T),
    (chart, fitted): (&NurbsSurface<T>, &NurbsCurve2<T>),
    band: Band,
) -> Result<
    Option<ExactRim<(crate::pcurve_cache::PcurveCache<T>, NurbsCurve2<T>)>>,
    PlaneNurbsRefusal,
> {
    if !matches!(carrier, Curve3::Circle(..)) {
        return Ok(None);
    }
    let wall = Surface::Nurbs(std::sync::Arc::new(chart.clone()));
    let cache = match exact_arc_rim(carrier, params, &wall, None, band) {
        ExactRim::Certified(cache) => cache,
        ExactRim::Refused(iso, read) => return Ok(Some(ExactRim::Refused(iso, read))),
        ExactRim::InBand => return Ok(Some(ExactRim::InBand)),
    };
    let unsupported = || PlaneNurbsRefusal::Unsupported {
        what: EXACT_TUBE_NEEDS_A_POLYLINE,
    };
    let breaks: Vec<T> = fitted.knot_values().breakpoints().collect();
    let last = breaks.len().saturating_sub(1);
    let runs = breaks
        .iter()
        .enumerate()
        .map(|(i, t)| {
            let m = if i == 0 || i == last { 2 } else { 1 };
            core::num::NonZeroUsize::new(m).map(|m| (*t, m))
        })
        .collect::<Option<Vec<_>>>()
        .ok_or_else(unsupported)?;
    let knots = geom_core::spline::Knots::new(runs, 1).map_err(|_| unsupported())?;
    let control = breaks
        .iter()
        .map(|t| cache.pcurve().eval(*t))
        .collect::<Vec<_>>();
    let weights = vec![T::one(); control.len()];
    let polyline = NurbsCurve2::new(knots, control, weights).map_err(|_| unsupported())?;
    Ok(Some(ExactRim::Certified((cache, polyline))))
}

/// **A pair's proved tube bounds the nets the lane admitted**: refused by
/// name ([`EXACT_TUBE_PROVED`]) where either chart's exact image
/// certified, since the tube was then built about that image's polyline
/// and would bound it, not the fitted net.
fn tube_about_admitted<C>(exact: [&Option<ExactRim<C>>; 2]) -> Result<(), PlaneNurbsRefusal> {
    #[cfg(test)]
    if crate::pcurve_cache::mutants::exact_tube_unrefused() {
        return Ok(());
    }
    if exact
        .into_iter()
        .any(|exact| matches!(exact, Some(ExactRim::Certified(_))))
    {
        return Err(PlaneNurbsRefusal::Unsupported {
            what: EXACT_TUBE_PROVED,
        });
    }
    Ok(())
}

/// [`nurbs_pair_limbs`]'s refusal where limb 3's tube proved one arc
/// about an exact chart's polyline: the lane's bound would be about an
/// image it did not admit.
const EXACT_TUBE_PROVED: &str = "the pair's tube proved one arc about an exact chart image's \
     polyline, so its limbs would bound that image and not the fitted images the lane admitted; \
     no rim on a chart's boundary row has reached this, and the lane does not answer it";

/// [`exact_chart_image`]'s refusal where the fitted image's breaks form
/// no polyline.
const EXACT_TUBE_NEEDS_A_POLYLINE: &str = "the tube about an exact arc-rim image is the polyline \
     through it at the fitted image's breaks, which do not form a knot vector";

/// Whether `surface` is an analytic operand: one with an implicit form
/// and a chart frame, which the analytic rung-3 certificate reads
/// ([`analytic_rung3`]). A spline operand's pair is the plane × NURBS
/// lane's ([`plane_nurbs_limbs`]).
#[must_use]
pub fn is_analytic<T: Real>(surface: &Surface<T>) -> bool {
    !matches!(surface, Surface::Nurbs(_) | Surface::Approx(_))
}

/// **How far a carrier lies from each of its two surfaces** over the whole
/// edge, as limb 2 read it against each operand ([`crate::BandReading`]), in
/// the operands' order.
pub type CarrierOff = [crate::OffBy; 2];

/// **The between-samples certificate of a rung-3 carrier between two
/// ANALYTIC surfaces** — C2's limbs, the edge certificate's own (C2:
/// "the proof is the same at every door, a search's and an edge's at
/// rest"), stated here for every analytic operand whatever faces store
/// pcurve rows:
///
/// - **limbs 1 and 2, per operand**: the within-band reader over the
///   edge's interval `params` ([`crate::within_band`]): its closed
///   forms, its measured miss at fixed points (limb 1), and its
///   enclosure ([`crate::pcurve_cache::limb2_offset_sup`]: the operand's
///   canonical implicit form composed along the carrier, converted to
///   metres per part, the parts halved under limb 2's budget, decided
///   zero against the band, or, where the halving stops on a break whose
///   certified distance lies past the band, that measured miss decided
///   first, [`Rung3Limb::HullValue`]);
/// - **limb 3**, owed unless the pair's section states, for the pose,
///   the crossing angle's floor over the carrier's stretch and the
///   clearance of the tube that floor buys from the rest of the two
///   surfaces' ε-overlap ([`crate::intersect::tube_bounds`]): over a
///   chain of boxes around the carrier the enclosure of
///   `(∇f₁ × ∇f₂)·e` excludes zero, so the solution set in the chain is
///   one arc and it spans the carrier over `params`. An operand outside
///   the tube's enclosure roster (`ssi::enclose::has_implicit_enclosure`:
///   a kind without an arm) refuses here, by name, before any box is probed.
///
/// Both read the carrier cut to `params` (its bracket's outer ends, so
/// the piece covers the interval at every scalar): the net past the
/// edge's ends is not the edge's (C4), and a split edge keeps its
/// parent's carrier.
///
/// What it returns decides nothing more: each operand's bound, as limb 2
/// left it ([`CarrierOff`]).
///
/// # Errors
///
/// [`AnalyticRung3Refusal`]: a limb's measured refusal or escalation,
/// the tube's verdict, an operand whose distance bound has no
/// certificate, an operand the tube has no enclosure of, a spline operand, or an interval the carrier cannot be
/// cut to.
// bounds: edge-lane — M7-8, the declare-and-check edge lane: the rung-3 tube body at M6-2, handing
// the carrier to ssi::certify::certify_branch; its bound is its callee's
pub fn analytic_rung3<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &NurbsCurve3<T>,
    params: (T, T),
    s1: &Surface<T>,
    s2: &Surface<T>,
    band: Band,
) -> Result<CarrierOff, AnalyticRung3Refusal> {
    let (piece, off) = rung3_incidence(carrier, params, s1, s2, band)?;
    // The tube is owed unless the pair's section states, for this pose,
    // the crossing angle's floor and the tube's clearance (C2).
    if crate::intersect::tube_bounds(carrier, params, s1, s2, band).is_ok() {
        return Ok(off);
    }
    rung3_tube(piece, s1, s2, band).map(|_| off)
}

/// **The radius of the uniqueness tube of a printed edge between two
/// analytic surfaces**, metres: all of [`analytic_rung3`]'s claim at
/// `band`, its tube always searched for, and how wide the tube proved is.
/// Every point of the two surfaces' section within the radius of
/// `carrier` over `params` lies on one arc, which runs beside the carrier
/// from end to end.
///
/// It answers a number and mints no certificate: an edge of this kernel
/// is certified by [`crate::LocusCertificate`], at the run's own band.
///
/// # Errors
///
/// [`analytic_rung3`]'s; and
/// [`AnalyticRung3Refusal::Unsupported`] where the edge ends at a node of
/// the section, about which the tube is narrower than its radius.
// bounds: edge-lane — M7-8, the declare-and-check edge lane: analytic_rung3's body and its bound
pub fn analytic_tube_radius<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &NurbsCurve3<T>,
    params: (T, T),
    s1: &Surface<T>,
    s2: &Surface<T>,
    band: Band,
) -> Result<f64, AnalyticRung3Refusal> {
    let (piece, _) = rung3_incidence(carrier, params, s1, s2, band)?;
    rung3_tube(piece, s1, s2, band)?
        .tube
        .radius()
        .ok_or(AnalyticRung3Refusal::Unsupported {
            what: "a tube narrowed at a node of the section has no one radius",
        })
}

/// **Whether a point of two analytic surfaces' section is proved within
/// `reach` of `p`**, metres: a solution on the boundary of a cube about `p`
/// inside that ball, by the reader that limb 3 reads its boxes with. Two
/// curves whose tubes ([`analytic_tube_radius`]) both hold the ball run
/// beside one piece of the section, the one through that point.
///
/// `false` proves nothing: no solution there, or none isolated.
// bounds: edge-lane — M7-8, limb 3's own box reader and its bound
pub fn section_point_within<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    p: Point3<T>,
    reach: f64,
    s1: &Surface<T>,
    s2: &Surface<T>,
) -> bool {
    use crate::ssi::enclose::{Box3, has_implicit_enclosure};
    let at = Box3::point_of(p);
    // A cube of half-width `reach/2` about a box no wider than `reach/16`
    // stands within `√3·(1/2 + 1/16)·reach` of its every point.
    let small = reach > 0.0 && at.width() <= reach / 16.0;
    if !small || [s1, s2].iter().any(|s| !has_implicit_enclosure(s.kind())) {
        return false;
    }
    crate::ssi::one_arc::face_roots(s1, s2, at.pad(0.5 * reach))
        .is_some_and(|found| !found.is_empty())
}

/// **[`analytic_rung3`]'s limbs 1 and 2**: `carrier` over `params` within
/// `band` of each operand. Answers the carrier cut to `params`, which its
/// limb 3 reads ([`rung3_tube`]), and how far it lies from each.
// bounds: edge-lane — M7-8, analytic_rung3's body and its bound
fn rung3_incidence<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &NurbsCurve3<T>,
    params: (T, T),
    s1: &Surface<T>,
    s2: &Surface<T>,
    band: Band,
) -> Result<(NurbsCurve3<T>, CarrierOff), AnalyticRung3Refusal> {
    if !(is_analytic(s1) && is_analytic(s2)) {
        return Err(AnalyticRung3Refusal::Unsupported {
            what: "the analytic rung-3 certificate reads two analytic operands",
        });
    }
    let (lo, hi) = crate::carrier_net::outer_ends(params);
    let piece = edge_piece(carrier, lo, hi)?;
    let curve = Curve3::Nurbs(std::sync::Arc::new(carrier.clone()));
    let limb = |operand: &Surface<T>| {
        crate::within_band::as_limb(
            operand.kind(),
            crate::within_band::edge_operand(&curve, params, operand, band),
        )
    };
    let off = [limb(s1)?, limb(s2)?];
    Ok((piece, off))
}

/// **[`analytic_rung3`]'s limb 3, its tube searched for** around `piece`,
/// the carrier cut to its edge.
// bounds: edge-lane — M7-8, analytic_rung3's body and its bound
fn rung3_tube<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    piece: NurbsCurve3<T>,
    s1: &Surface<T>,
    s2: &Surface<T>,
    band: Band,
) -> Result<crate::ssi::certify::SsiCertificate, AnalyticRung3Refusal> {
    if let Some(operand) = [s1, s2]
        .into_iter()
        .find(|s| !crate::ssi::enclose::has_implicit_enclosure(s.kind()))
    {
        return Err(AnalyticRung3Refusal::NoTubeEnclosure {
            operand: operand.kind(),
        });
    }
    let (p0, p1) = piece.knot_values().domain();
    let carrier = Curve3::Nurbs(std::sync::Arc::new(piece));
    crate::ssi::certify::certify_branch(
        &carrier,
        (p0, p1),
        crate::ssi::certify::Lane::AtRest {
            a: &SsiOperand::Analytic(s1),
            b: &SsiOperand::Analytic(s2),
            pcurve_a: None,
            pcurve_b: None,
        },
        // The tube's extent, from the object being certified, as limb 3
        // reads it everywhere: from below, since its transversality is
        // the definite verdict it acts on.
        crate::edge_extent_inf(&carrier, p0, p1).length(),
        band,
        crate::ssi::certify::Limbs::Tube,
        &mut crate::ssi::certify::Refused::default(),
    )
    .map_err(AnalyticRung3Refusal::of_tube)
}

/// **C2's limbs of an `Intersection` carrier of any kind between two
/// ANALYTIC surfaces**, over the edge's interval `params`: limb 2 against
/// each operand for every carrier, and the uniqueness tube for a spline
/// one ([`analytic_rung3`], which is this door for a `Curve3::Nurbs`).
///
/// Each operand is read by the within-band reader
/// ([`crate::within_band`]), as [`analytic_rung3`] reads it; a line,
/// circle, ellipse or spiric's enclosure is of its certified enclosing
/// net ([`crate::pcurve_cache::limb2_offset_sup`]).
///
/// # Errors
///
/// [`analytic_rung3`]'s for a spline; for any other kind, a limb's
/// measured refusal or escalation, an operand whose distance bound has
/// no certificate, a carrier with no certified enclosing net over a span
/// of the interval ([`AnalyticRung3Refusal::CarrierEnclosure`]), or a
/// spline operand.
// bounds: limbs — C2 2026-10-24 (PR 5652), the analytic limbs for every carrier kind, at
// analytic_rung3's bound; necessity in geom-core real.rs
pub fn analytic_edge_limbs<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    s1: &Surface<T>,
    s2: &Surface<T>,
    band: Band,
) -> Result<CarrierOff, AnalyticRung3Refusal> {
    if let Curve3::Nurbs(net) = carrier {
        return analytic_rung3(net, params, s1, s2, band);
    }
    if !(is_analytic(s1) && is_analytic(s2)) {
        return Err(AnalyticRung3Refusal::Unsupported {
            what: "the analytic edge certificate reads two analytic operands",
        });
    }
    let limb = |operand: &Surface<T>| {
        crate::within_band::as_limb(
            operand.kind(),
            crate::within_band::edge_operand(carrier, params, operand, band),
        )
    };
    let off = [limb(s1)?, limb(s2)?];
    Ok(off)
}

/// **C2's limb 2 of a `TangentIntersection` carrier against one
/// operand** (C7: the witness within ε of each surface between
/// samples), read by the within-band reader ([`crate::within_band`]) as
/// [`analytic_edge_limbs`] reads it. It answers the claim alone: where
/// limb 2's rounds stopped is no reading of the carrier's distance (they
/// stop at the first round that clears), so no bound is handed on.
///
/// # Errors
///
/// The reader's, in [`analytic_edge_limbs`]' vocabulary, or a spline
/// operand.
// bounds: limbs — 2026-11-29 under the C2 precedent (C7: the tangent witness reads limb 2),
// retroactive Ev review: the tangent witness limb 2, at the analytic limbs' bound
pub(crate) fn tangent_witness_limb<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    operand: &Surface<T>,
    band: Band,
) -> Result<(), AnalyticRung3Refusal> {
    if !is_analytic(operand) {
        return Err(AnalyticRung3Refusal::Unsupported {
            what: "the tangent witness's limb 2 reads an analytic operand",
        });
    }
    crate::within_band::as_limb(
        operand.kind(),
        crate::within_band::edge_operand(carrier, params, operand, band),
    )
    .map(|_| ())
}

/// **The touch of a `TangentIntersection` carrier between samples**
/// (C7): a certified enclosure over `params` of the pair's signed
/// separation `s = c₁·d₁ + c₂·d₂`, `dᵢ` the carrier's signed distance from
/// operand `i` and `cᵢ` its side (`true` for `+1`), read on one partition
/// both operands share ([`crate::pcurve_cache::touch_enclosure`]). Its
/// caller decides it at ε.
///
/// At an enclosure scalar the margin is the enclosure's two ends and carries,
/// as its symbolic identity, the carrier's residual against both
/// operands with its parameter free ([`free_residual`],
/// [`geom_core::Margin::between_with_identity`]): at `Sym` a carrier that lies on both surfaces
/// for every member of the box decides `Zero` there, as limb 2 decides
/// each distance, where the enclosure reads each operand's data through
/// its bracket alone. Beside it stands a second bound of `|s|`, the sum of
/// the two distances in closed form where the carrier has them
/// ([`TouchMargin::Scalar`]). At a point scalar the enclosure is the margin.
///
/// # Errors
///
/// [`AnalyticRung3Refusal::NoOffsetBound`] (or an escalation, or the
/// carrier's enclosure) naming the operand whose signed distance has no
/// certified enclosure; a spline operand.
// bounds: limbs — 2026-11-29 under the C2 precedent (C7: the tangent witness reads limb 2),
// retroactive Ev review: the tangent touch, at the analytic limbs' bound
pub(crate) fn tangent_touch_limb<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    carrier: &Curve3<T>,
    params: (T, T),
    operands: [(&Surface<T>, bool); 2],
    band: Band,
) -> Result<TouchMargin<T>, AnalyticRung3Refusal> {
    if !operands.iter().all(|(s, _)| is_analytic(s)) {
        return Err(AnalyticRung3Refusal::Unsupported {
            what: "the tangent touch reads two analytic operands",
        });
    }
    let touch = match elliptic_touch(carrier, params, operands) {
        Some(touch) => Ok(touch),
        None => crate::pcurve_cache::touch_enclosure(carrier, params, operands, band),
    };
    let touch =
        touch.map_err(|(at, e)| AnalyticRung3Refusal::of_offset(operands[at].0.kind(), e))?;
    Ok(match T::WITNESS {
        geom_core::Witness::Exact => {
            let surfaces = [operands[0].0, operands[1].0];
            let (lo, hi) = touch.ends().map_or((f64::NAN, f64::NAN), Ends::pair);
            TouchMargin::Scalar {
                enclosure: geom_core::Margin::between_with_identity(lo, hi, |free| {
                    free_residual(carrier, params, &surfaces, free)
                }),
                sum: NoFartherThan::of(carrier, surfaces),
            }
        }
        geom_core::Witness::Inexact => TouchMargin::Enclosure(touch),
    })
}

/// **The touch along a line where an operand is an elliptic cylinder**:
/// each operand's range of signed distances over the whole span
/// (`crate::elliptic_wall`), signed and summed. The
/// partner is a plane, or a cylinder of either kind; `None` for any other
/// pair or carrier.
fn elliptic_touch<T: geom_core::CertifiedBounds>(
    carrier: &Curve3<T>,
    params: (T, T),
    operands: [(&Surface<T>, bool); 2],
) -> Option<geom_core::Interval> {
    use geom_core::Interval;
    if !operands
        .iter()
        .any(|(s, _)| crate::elliptic_wall::elliptic_section(s).is_some())
    {
        return None;
    }
    let line = carrier.as_line()?;
    let cross = Interval::from_certified;
    let vector = |v: Vec3<T>| Vec3::new(cross(v.x), cross(v.y), cross(v.z));
    let point = |p: Point3<T>| Point3::new(cross(p.x), cross(p.y), cross(p.z));
    let span = (cross(params.0), cross(params.1));
    let along = (point(line.origin), vector(line.dir.get()));
    let mut sum = Interval::zero();
    for (surface, side) in operands {
        let (lo, hi) = if surface.kind() == geom::SurfaceKind::Plane {
            let frame = surface.frame()?;
            let (o, n) = (point(frame.origin()), vector(frame.axis()));
            let [a, b] = [span.0, span.1].map(|t| (along.0 + along.1 * t - o).dot(n));
            (a, b)
        } else {
            crate::elliptic_wall::Wall::of_surface(surface, cross)?.line_range(along, span)
        };
        let range = lo.enclosure_hull(hi);
        sum = if side { sum + range } else { sum - range };
    }
    sum.is_certified().then_some(sum)
}

/// **The touch's margin** ([`tangent_touch_limb`]), in the scalar that
/// can carry it: a point scalar holds no enclosure, so there the margin
/// is the certified enclosure itself.
#[derive(Debug, Clone, Copy)]
pub enum TouchMargin<T> {
    /// A point scalar's: the certified enclosure, decided as itself.
    Enclosure(geom_core::Interval),
    /// An enclosure scalar's: two bounds of the one separation.
    Scalar {
        /// The enclosure's two ends, carrying at `Sym` an identity about the
        /// operands (the carrier on both of them, its parameter free,
        /// [`free_residual`]), which the tier may decide `Zero` where the
        /// ends do not.
        enclosure: geom_core::Margin<T, geom_core::TwoEnds>,
        /// The two distances' closed sum, `None` where one of them has none.
        sum: Option<NoFartherThan<T>>,
    },
}

/// **`|d₁| + |d₂|`, each a bound on how far any point of the carrier stands
/// from its operand**, at every member of a box (`circle_distance::upper`).
/// `|c₁d₁ + c₂d₂|` is no more, so within the band it proves the touch. It
/// refutes nothing: a carrier off both surfaces to one side has a sum and no
/// separation. So it hands out no number, and is read here alone.
#[derive(Debug, Clone, Copy)]
pub struct NoFartherThan<T>(T);

impl<T: Decide> NoFartherThan<T> {
    /// The sum for `carrier` between two `surfaces`.
    fn of(carrier: &Curve3<T>, surfaces: [&Surface<T>; 2]) -> Option<Self> {
        let [first, second] = surfaces.map(|s| crate::circle_distance::upper(carrier, s));
        Some(Self(first? + second?))
    }

    /// The touch, where the sum shows it.
    fn proves<D: geom_core::decision::Decision>(
        self,
        name: D,
        band: Band,
    ) -> geom_core::ladder::Rung<Decided, Escalation<D>> {
        use geom_core::ladder::Rung;
        let touches = |read: Decided| (read.sign == Sign::Zero).then_some(read);
        // In band whatever left it open: a sum that is no number must not
        // speak for the enclosure.
        let read = geom_core::k_stats::decide_reported(name, geom_core::Margin::of(self.0), band);
        Rung::of_option(read.map(touches), Rung::InBand)
    }
}

/// The touch's answer to the reader door: the sign of the separation, with
/// the margin it was read on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Separation(Sign);

impl geom_core::k_stats::Answer for Separation {
    fn says(self) -> geom_core::k_stats::Says {
        self.0.says()
    }

    fn carries(self) -> bool {
        true
    }
}

impl<T: Decide> TouchMargin<T> {
    /// The touch decided at `band` under `name`, through the recorder
    /// funnel, whichever arm holds it.
    ///
    /// At an enclosure scalar it is **one question that either bound may
    /// answer**, and the record holds its answer alone: which bound gave it
    /// can differ between a box and its members. The enclosure answers with
    /// what it decides, and the sum that the two touch
    /// ([`NoFartherThan`]). **A pair that truly parts past `ε` still
    /// refuses**: its sum is no less than its separation, at every member.
    ///
    /// # Errors
    ///
    /// The enclosure's [`geom_core::Indeterminate`], where neither answers,
    /// and final only where the sum's is too.
    pub fn decide<D: geom_core::decision::Decision>(
        self,
        name: D,
        band: Band,
    ) -> Result<Decided, Escalation<D>> {
        use geom_core::k_stats::{Answered, AttemptEnd, ask_of_several, decide_reported};
        use geom_core::ladder::{Answering, Climb, Rung, climb};
        let (enclosure, sum) = match self {
            Self::Enclosure(i) => return decide_reported(name, geom_core::Margin::of(i), band),
            Self::Scalar { enclosure, sum } => (enclosure, sum),
        };
        let by_enclosure = || {
            let read = decide_reported(name, enclosure, band);
            Rung::of_option(read.map(Some), Rung::InBand)
        };
        let by_sum = || sum.map_or(Rung::Passes, |sum| sum.proves(name, band));
        let bounds: [&dyn Fn() -> Rung<Decided, Escalation<D>>; 2] = [&by_enclosure, &by_sum];
        let answered = ask_of_several(
            name,
            // any-climb: pin — a_rim_of_a_boxed_radius_touches_by_its_two_distances
            || match climb(Answering::Any, bounds, |bound| bound()) {
                Climb::Answered { answer, .. } => {
                    Ok(Answered::with(Separation(answer.sign), answer.margin))
                }
                Climb::Undecided(open) => Err(open),
                Climb::Passed => unreachable!("the enclosure answers or is left open"),
            },
            |open| AttemptEnd::Undecided(open.erased()),
            Escalation::a_split_may_decide,
        )?;
        let (Separation(sign), Some(margin)) = (answered.answer, answered.value) else {
            unreachable!("a separation carries its margin")
        };
        Ok(Decided {
            sign,
            margin,
            predicate: name.erased(),
        })
    }
}

/// Limb 2 against `operand`, decided on what the composite read of the
/// carrier's distance from it.
///
/// **At an enclosure scalar** ([`geom_core::Witness::Exact`]) the
/// reading is the enclosure `[floor, upper]` of that distance — `floor`
/// the certified value at the break the rounds stopped on, `0` where
/// they stopped on the bound — decided as one margin
/// ([`limb2_enclosure_as`]): `upper` within the band passes, a floor past
/// it is the measured miss ([`AnalyticRung3Refusal::Limb`]), and
/// anything else is undecided at this input: a bare upper bound refuses
/// [`AnalyticRung3Refusal::Stalled`], claiming no cause and no
/// terminality, and a floor inside the band escalates on the measured
/// value ([`AnalyticRung3Refusal::Escalated`] on
/// [`Rung3Limb::HullValue`], the classifier's terminal bit kept). At a
/// parameter-family scalar the margin carries the free-parameter
/// residual of the carrier against the operand as its symbolic identity
/// ([`free_residual`]), so a carrier that lies on the operand for every
/// member of the box decides `Zero` there in one leaf.
///
/// **At a point scalar** the reading is an upper bound: a measured miss
/// at a break first ([`Rung3Limb::HullValue`]), then the bound, which
/// clears the band or is the kernel's approximation limit
/// ([`AnalyticRung3Refusal::KernelLimit`]) and never a miss.
pub(crate) fn limb2<T: Decide>(
    carrier: &Curve3<T>,
    params: (T, T),
    operand: &Surface<T>,
    read: Result<crate::pcurve_cache::projected::OffsetRead, crate::PcurveCertifyError>,
    band: Band,
) -> Result<MarginDiag, AnalyticRung3Refusal> {
    use crate::pcurve_cache::projected::Offset;
    let kind = operand.kind();
    let refused = |e| AnalyticRung3Refusal::of_offset(kind, e);
    let read = read.map_err(refused)?;
    let (floor, upper) = (read.floor(), read.upper());
    match (T::WITNESS, read.offset) {
        (geom_core::Witness::Exact, Offset::Bound(..) | Offset::Miss { bound: Ok(_), .. }) => {
            limb2_enclosure_as(kind, floor, upper, band, |free| {
                free_residual(carrier, params, &[operand], free)
            })
        }
        (_, Offset::Bound(bound, stop)) => upper_bound::<T>(kind, bound, read.size, stop, band),
        // The rounds stopped on a break whose floor lies past the band's
        // zero (`Hull::past`), so it shows a miss or lies in the band, and
        // the upper bound is never reached.
        (_, Offset::Miss { floor, .. }) => measured_miss::<T>(kind, floor, band).and_then(|()| {
            unreachable!("a break's floor past the band's zero never leaves the miss unshown")
        }),
    }
}

/// **Limb 2 at an enclosure scalar** ([`limb2`]): the carrier's
/// distance from the operand enclosed by `[floor, upper]` in the
/// scalar's own backend (C9) and decided as one margin, its symbolic
/// identity the residual `identity` builds over a free parameter
/// ([`Decide::free_identity`]). The classifier's verdict is the limb's:
/// within the band it passes; a floor past the band is a measured miss
/// ([`AnalyticRung3Refusal::Limb`]); anything else is undecided at this
/// input. A bare upper bound (`floor` 0) refuses
/// [`AnalyticRung3Refusal::Stalled`] with the classifier's diagnostic,
/// whose terminal bit is false (the enclosure reaches down to zero), and
/// claims no cause: over a parameter box a smaller box is the remedy
/// (E6), and the drive bisects it on the escalation the funnel logged. A
/// floor inside the band escalates on the measured value
/// ([`AnalyticRung3Refusal::Escalated`] on [`Rung3Limb::HullValue`]),
/// the classifier's terminal bit kept: a distance measured in the
/// sliver is one no subdivision decides.
fn limb2_enclosure_as<T: Decide>(
    operand: geom::SurfaceKind,
    floor: f64,
    upper: f64,
    band: Band,
    identity: impl FnOnce(&dyn Fn(T) -> T) -> T,
) -> Result<MarginDiag, AnalyticRung3Refusal> {
    let (predicate, limb) = if floor > 0.0 {
        (SectionLimbRead::HullValue, Rung3Limb::HullValue)
    } else {
        (SectionLimbRead::HullSup, Rung3Limb::HullSup)
    };
    let distance = geom_core::Margin::between_with_identity(floor, upper, identity);
    match crate::dihedral::decide_reported(predicate, distance, band) {
        Ok(Decided {
            sign: Sign::Zero,
            margin,
            ..
        }) => Ok(margin),
        Ok(Decided { margin, .. }) => Err(AnalyticRung3Refusal::Limb { operand, margin }),
        Err(cause) if floor > 0.0 => Err(AnalyticRung3Refusal::Escalated {
            operand: Some(operand),
            limb,
            cause: cause.erased(),
        }),
        Err(cause) => Err(AnalyticRung3Refusal::Stalled {
            operand,
            cause: cause.erased(),
        }),
    }
}

/// **Limb 2's and the touch's symbolic identity** ([`limb2_enclosure_as`],
/// [`tangent_touch_limb`]): the residual of the carrier's own description
/// against each of `operands`, with the carrier's parameter free (`free`
/// mints it). Each operand is read as the composite reads it, through the
/// rotation its frame holds, so each residual is of the surface the
/// margin bounds the distance from; its
/// implicit form ([`crate::implicit::implicit_residual`]) vanishes
/// exactly on that surface.
///
/// A closed form is one description over its whole interval, so it is
/// read once. A spline is a polynomial per knot span, so it is read per
/// span — every span of the carrier, which claims no less than the
/// edge's interval needs — the free parameter minted at each span's
/// middle so the span's own polynomial is the one read. One residual is
/// returned as itself; several (spans, operands, or both) are joined as
/// a sum of squares, which is the zero form only where each of them is,
/// provided every term is real at every member. Each term is built from
/// the carrier's and the operands' data, and a root of a radicand
/// negative at some member has no certified bracket. The identity rides
/// only a margin whose number is the reading's own output (E12, the
/// value side), and that reading refuses such data before it yields
/// one: the net both readers read the carrier through, in the operand's
/// frame (`pcurve_cache::Limb2Net`), refuses an uncertified datum, and
/// the touch refuses a part whose signed distance does not certify
/// ([`crate::pcurve_cache::touch_enclosure`]). A radius is decided
/// positive where it is minted.
///
/// Zero means the carrier lies on every operand at every parameter, for
/// every member of the box: limb 2's distance is zero there, and so is
/// the touch's separation `c₁·d₁ + c₂·d₂`. The converse need not hold
/// for the touch (a carrier off both surfaces by one signed amount has
/// `s = 0` and a nonzero form), and there the number decides.
fn free_residual<T: Decide>(
    carrier: &Curve3<T>,
    params: (T, T),
    operands: &[&Surface<T>],
    free: &dyn Fn(T) -> T,
) -> T {
    let at = |t: T| {
        let p = carrier.eval(free(t));
        operands
            .iter()
            .map(|operand| crate::implicit::implicit_residual(operand, p))
            .collect::<Vec<T>>()
    };
    let residuals: Vec<T> = match carrier {
        Curve3::Nurbs(net) => {
            let breaks: Vec<T> = net.knot_values().breakpoints().collect();
            let mids: Vec<T> = breaks
                .windows(2)
                .map(|w| (w[0] + w[1]) / (T::one() + T::one()))
                .collect();
            if mids.is_empty() {
                at(params.0)
            } else {
                mids.into_iter().flat_map(at).collect()
            }
        }
        _ => at(params.0),
    };
    match residuals.as_slice() {
        [one] => *one,
        all => all.iter().fold(T::zero(), |sum, &r| sum + r.powi(2)),
    }
}

/// **Whether an edge's image on its face's chart lies on another surface, as
/// an identity**: `on`'s implicit residual of `chart(image(t))`, `t` free, is
/// zero as an expression. `image` is the face's row of the edge as it is
/// stored, on the carrier's own parameter, and `at` a parameter of the edge.
///
/// `true` says that the image is on `on` at every parameter, so over the
/// edge's whole span, at every member of the box, and by nothing: no distance
/// is left to count. `false` says only that it was not proved. No scalar but
/// the symbolic one carries an identity, so at every other it is `false`, and
/// a reader measures there.
///
/// A row that is no closed form ([`Pcurve::Harmonic`]) is one description per
/// piece of its span and is not asked, nor is a spline surface, which has no
/// implicit form.
///
/// **The data is certified by the margin's number** (`free_residual`'s rule).
/// The image was read at its stations where its row was made, and the surfaces
/// here are certified by the residual's own value at `at`, which is built from
/// every number the identity is: where one of them has no real value at some
/// member, or a radius may be nothing, it has no bound and nothing is proved.
/// It is added to how far the image may stand off with nothing measured, so
/// it never decides.
///
/// It is asked off the record (ledger row F111): a scalar that cannot prove
/// it asks nothing, and the two records would part.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: off the log under ledger row F111. No scalar but the symbolic one can prove the identity, so a logged question would part a box's record from its members'"
)]
pub fn image_is_on<T: Decide + geom_core::Bounds>(
    image: &crate::Pcurve<T>,
    chart: &Surface<T>,
    on: &Surface<T>,
    at: T,
    band: Band,
) -> bool {
    if !matches!(image, crate::Pcurve::Harmonic { .. }) || !(is_analytic(chart) && is_analytic(on))
    {
        return false;
    }
    let residual = |free: &dyn Fn(T) -> T| {
        let p = image.eval(free(at));
        crate::implicit::implicit_residual(on, chart.eval(p.x, p.y))
    };
    // How far the image may stand from the surface, with nothing measured: both
    // are in the session box, whose diagonal is under four of its half-widths.
    // The value there is what certifies the data.
    let certified = geom_core::interval::certified_hi(residual(&|t| t).abs());
    let apart = 4.0 * geom_core::tolerance::SESSION_BOX_EXTENT + certified;
    let asked = || {
        let margin = geom_core::Margin::between_with_identity(0.0, apart, residual);
        geom_core::k_stats::decide_keeping_proof(crate::WithinBandRead::ImageOn, margin, band)
            .ok()
            .filter(|read| read.proven())
    };
    geom_core::k_stats::unlogged("F111", || {
        geom_core::k_stats::search_step(crate::WithinBandRead::ImageOn, asked)
    })
    .is_some()
}

/// **A line's end not decided against a plane**, its enclosure holding zero
/// and reaching past the band ([`crate::within_band`]'s reading of the
/// pair): an upper bound, which says nothing about the input. At an
/// enclosure scalar it is undecided at this input
/// ([`AnalyticRung3Refusal::Stalled`]), and a smaller box is the remedy. At
/// a point scalar it is the kernel's limit, by the end's own width, and
/// there is nothing to halve. `cause` tells the end's distance, `height` its
/// signed height, and `extent` the span's length.
pub(crate) fn end_undecided<T: Decide>(
    operand: geom::SurfaceKind,
    cause: Indeterminate,
    height: MarginDiag,
    extent: f64,
) -> AnalyticRung3Refusal {
    match T::WITNESS {
        geom_core::Witness::Exact => AnalyticRung3Refusal::Stalled { operand, cause },
        geom_core::Witness::Inexact => {
            let (lo, hi) = match height.diagnostic_f64_for_error_text() {
                ErrorTextReading::Value(at) => (at, at),
                ErrorTextReading::Enclosure { lo, hi } => (lo, hi),
                ErrorTextReading::Invalid => (f64::NAN, f64::NAN),
            };
            AnalyticRung3Refusal::KernelLimit {
                operand,
                bound: hi.max(-lo),
                margin: cause.margin,
                stop: BoundStop::End,
                width: hi - lo,
                extent,
            }
        }
    }
}

/// Limb 2's measured miss at a break: a certified floor on the
/// carrier's distance from the operand, asked whether it shows a miss. One
/// that shows none and lies past ε leaves nothing for the upper bound to
/// show, and refuses on the measured value.
fn measured_miss<T: Decide>(
    operand: geom::SurfaceKind,
    floor: f64,
    band: Band,
) -> Result<(), AnalyticRung3Refusal> {
    let floor = geom_core::DistanceFloor::<T, _>::bound(floor);
    let cause = match decide_apart(SectionLimbRead::HullValue, floor, band) {
        Ok(Apart::Shown(margin)) => return Err(AnalyticRung3Refusal::Limb { operand, margin }),
        Ok(Apart::NotShown(short)) => short.escalate_past_zero(),
        Err(cause) => Some(cause.erased()),
    };
    cause.map_or(Ok(()), |cause| {
        Err(AnalyticRung3Refusal::Escalated {
            operand: Some(operand),
            limb: Rung3Limb::HullValue,
            cause,
        })
    })
}

/// Limb 2's upper bound over the edge's interval: it clears the band, or
/// it is the kernel's approximation limit at this tolerance — an upper
/// bound shows no miss, so it is neither a definite refusal nor an
/// ambiguity of the input. The limit names the stop that ended the
/// rounds (`stop`).
fn upper_bound<T: Decide>(
    operand: geom::SurfaceKind,
    bound: f64,
    size: crate::pcurve_cache::projected::NetSize,
    stop: BoundStop,
    band: Band,
) -> Result<MarginDiag, AnalyticRung3Refusal> {
    crate::dihedral::decide_reported(
        SectionLimbRead::HullSup,
        geom_core::Margin::<T>::at_most(bound),
        band,
    )
    .map(|zero| zero.margin)
    .map_err(|cause| AnalyticRung3Refusal::KernelLimit {
        operand,
        bound,
        margin: cause.source().margin,
        stop,
        width: size.width,
        extent: size.extent,
    })
}

/// The piece of the carrier the tube reads: the carrier over `[lo, hi]`
/// — the edge's interval from its lower end's infimum to its upper
/// end's supremum — clamped to the knot domain (a poison end reads as
/// the domain's, the wider piece).
///
/// **What holds at each scalar.** A carrier whose weights are all one
/// value `c` is polynomial, and so is its piece: the piece's weights are
/// `c` exactly, and its controls — the blossoms of each knot span's
/// stretch, joined at full multiplicity — are formed with ratios in the
/// scalar ([`crate::pcurve_cache::projected::piece_controls`]), so at an
/// enclosure scalar each encloses the true piece's control. A carrier
/// with unequal weights has no piece whose weights are the carrier's
/// own at an enclosure scalar (a refinement there is held only as
/// homogeneous enclosures, C6), so the tube reads the whole carrier: sound,
/// since the chain around the piece is a stretch of the whole carrier's
/// chain, and conservative, since geometry past the edge's ends can
/// refuse it (`work/pcert/the-tube-reads-a-rational-carriers-whole-net.md`).
pub(crate) fn edge_piece<T: SpanLocate>(
    carrier: &NurbsCurve3<T>,
    lo: f64,
    hi: f64,
) -> Result<NurbsCurve3<T>, AnalyticRung3Refusal> {
    let refuse = |what| AnalyticRung3Refusal::Unsupported { what };
    let (d0, d1) = carrier.domain();
    let (a, b) = (lo.max(d0), hi.min(d1));
    if a.partial_cmp(&b) != Some(core::cmp::Ordering::Less) {
        return Err(refuse(
            "the edge's interval is empty on the carrier's domain",
        ));
    }
    if (a <= d0 && b >= d1) || carrier.constant_weight().is_none() {
        return Ok(carrier.clone());
    }
    let kv = carrier.knots_f64_interim();
    let p = kv.degree();
    let malformed = || refuse("the carrier's piece over the edge's interval is malformed");
    let stretches = geom_core::spline::ParamRange::new(a, b)
        .and_then(|range| crate::pcurve_cache::projected::span_stretches(kv, range))
        .ok_or_else(malformed)?;
    let mut knots = vec![a; p + 1];
    let mut control: Vec<Point3<T>> = Vec::new();
    for (i, stretch) in stretches.iter().enumerate() {
        let segment = crate::pcurve_cache::projected::piece_controls(carrier, *stretch);
        // Neighbouring segments share their joining control; each
        // segment's own encloses it, and the earlier one is kept.
        let skip = usize::from(i > 0);
        control.extend(
            segment
                .iter()
                .skip(skip)
                .map(|(v, _)| Point3::origin() + *v),
        );
        let last = i + 1 == stretches.len();
        knots.extend(std::iter::repeat_n(
            stretch.end(),
            if last { p + 1 } else { p },
        ));
    }
    let n = control.len();
    // The piece's interior breaks are the carrier's breakpoints and keep
    // their held values; its ends are the edge's parameters, entered as
    // the constants they are.
    KnotVector::clamped(knots, p)
        .ok()
        .and_then(|kv| {
            // from_f64: owed(an-edges-parameter-ends-enter-a-carrier-piece-as-constants) — an edge
            //   end: edge_piece: a piece end that is no carrier breakpoint is the f64 end of the
            //   edge's parameter enclosure, a computed value entered as a constant (breakpoints
            //   keep their held values)
            let held = carrier.knot_values().restructure(kv, T::from_f64);
            NurbsCurve3::new(held, control, vec![carrier.held_weights()[0]; n]).ok()
        })
        .ok_or_else(malformed)
}

/// The limbs the analytic rung-3 certificate decides, so the ones its
/// refusals can name: limb 2 on the bound of the carrier's distance and on
/// its value at a point, and limb 3, which it asks the SSI certificate
/// for alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rung3Limb {
    /// Limb 2: the carrier's certified distance bound from an operand.
    HullSup,
    /// Limb 2 at a point of the carrier, a break of its composite or a
    /// line's end against a plane: the carrier's distance from an operand
    /// there, measured off zero.
    HullValue,
    /// Limb 3: the uniqueness tube.
    Tube,
}

impl Rung3Limb {
    /// The limb's name. Limb 2's say what was read and not how, which is
    /// the composite's bound for most carriers and a line's end against a
    /// plane; the SSI limb of the same number reads a composite alone
    /// ([`SsiLimb::name`]).
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::HullSup => "limb 2 (the carrier's distance, bounded over the edge)",
            Self::HullValue => "limb 2 (the carrier's distance, measured at a point of it)",
            Self::Tube => SsiLimb::Tube.name(),
        }
    }

    /// The certification check a refusal of this limb is a refused arm
    /// of: limb 2 here is the carrier's certified distance bound from an
    /// analytic operand, not the plane × NURBS lane's, and its value at
    /// a point is that distance itself, measured.
    #[must_use]
    pub fn check(self) -> CertCheck {
        match self {
            Self::HullSup => CertCheck::AnalyticHull,
            Self::HullValue => CertCheck::AnalyticBreakResidual,
            Self::Tube => SsiLimb::Tube.check(),
        }
    }
}

/// [`analytic_rung3`]'s typed refusal — the analytic pair's own
/// vocabulary, closed, and carrying the measured number where one
/// exists.
#[derive(Clone, Copy, Debug, PartialEq)]
// The variant roster `topo`'s sample-coverage row reads (this
// crate's `test-support` feature, test builds only).
#[cfg_attr(
    feature = "test-support",
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(AnalyticRung3RefusalKind), derive(strum::EnumIter), doc(hidden))
)]
pub enum AnalyticRung3Refusal {
    /// Limb 2's measured miss: the carrier's certified distance from
    /// the operand at a point of it lies past the band
    /// ([`Rung3Limb::HullValue`]), so the carrier is off that surface
    /// there. The one definite refusal limb 2 makes.
    Limb {
        /// The operand the reading is from.
        operand: geom::SurfaceKind,
        /// What the classifier saw of the reading, in metres, for error
        /// reporting only ([`MarginDiag`]): it rides
        /// [`AnalyticRung3Refusal::decision`]'s sign-certain arm to the
        /// import door's words on the limb's check.
        margin: MarginDiag,
    },
    /// **The kernel's approximation limit** ([tolerance.recourse]):
    /// limb 2's upper bound on the carrier's distance from the operand
    /// ends past the band's zero with no measured miss past it. An upper
    /// bound shows no miss, so this says nothing of the input; it says
    /// the certificate cannot get under the tolerance here. Its story
    /// names what the bound stopped at ([`BoundStop`]) and claims no
    /// cause ([`AnalyticRung3Refusal::ending`]).
    KernelLimit {
        /// The operand the bound is from.
        operand: geom::SurfaceKind,
        /// The bound's upper end, in metres.
        bound: f64,
        /// The bound as the classifier saw it.
        margin: MarginDiag,
        /// What the bound stopped at.
        stop: BoundStop,
        /// How wide the enclosure is that the bound was read from, in
        /// metres: the carrier's own in the operand's frame
        /// ([`crate::carrier_net::CarrierNet::width`]), or the height of a
        /// line's end over a plane.
        width: f64,
        /// The extent the bound was read over, in metres: the diagonal of
        /// the carrier's net's control box, or the length of a line's span.
        extent: f64,
    },
    /// **Limb 2 undecided at this input** — at an enclosure scalar, the
    /// enclosure `[0, upper]` of the carrier's distance from the operand
    /// neither clears the band nor shows a measured miss: the composite's
    /// ([`limb2_enclosure_as`]), or a line's end's against a plane
    /// ([`crate::within_band`]). It claims no cause and no terminality: over
    /// a parameter box a smaller box is the remedy and the drive bisects
    /// it (E6), its escalation on the node's log. A floor measured inside
    /// the band is not this: it escalates on the measured value
    /// ([`Self::Escalated`] on [`Rung3Limb::HullValue`]).
    Stalled {
        /// The operand the bound is from.
        operand: geom::SurfaceKind,
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
    /// A limb's margin escalated.
    Escalated {
        /// The operand whose distance escalated; `None` for the tube.
        operand: Option<geom::SurfaceKind>,
        /// Which limb.
        limb: Rung3Limb,
        /// The classifier's diagnostic.
        cause: Indeterminate,
    },
    /// No certified distance bound exists for the carrier against this
    /// operand: the composite or its metre conversion refused (on a
    /// cone, a part reaching the other nappe, or a window whose chart
    /// sheet the composite cannot place).
    NoOffsetBound {
        /// The operand.
        operand: geom::SurfaceKind,
        /// Why, in a clause.
        why: &'static str,
    },
    /// The carrier has no certified enclosing net over a span of the
    /// edge's interval (a spiric whose root's argument reaches zero
    /// there, or a carrier whose data are not finite), so limb 2 has no
    /// composite to bound ([`PlaneNurbsRefusal::CarrierEnclosure`] reads
    /// the same fact).
    CarrierEnclosure(crate::CarrierEnclosureRefusal),
    /// **The operand's stored frame read past the rounding's reach**: the
    /// carrier's lever from the point the surface stores, the farthest its
    /// cover stands from it, is not decided within the `reach` inside which
    /// the stored frame's own rounding fits the band
    /// ([`crate::curve_face::pose::within_reach`]). There a reading of the
    /// carrier on or off the surface reads the frame's rounding, not the
    /// stored numbers, so none is taken.
    PastReach {
        /// The operand whose frame is read.
        operand: geom::SurfaceKind,
        /// The reach, metres.
        reach: f64,
    },
    /// The uniqueness tube has no enclosure of this operand's implicit
    /// gradient, so no box of any rung certifies, whatever the carrier's
    /// accuracy: raised once limb 2 holds against both operands and the
    /// pair's section states no bounds for the pose
    /// ([`crate::intersect::tube_bounds`]).
    NoTubeEnclosure {
        /// The operand.
        operand: geom::SurfaceKind,
    },
    /// The uniqueness tube decided the crossing angle zero — a sliver of
    /// the pair along the carrier at this tolerance: its transversality
    /// enclosure lies wholly inside the zero band
    /// ([`PlaneNurbsRefusal::TubeStraddles`] reads the same verdict).
    TubeStraddles {
        /// The verdict on the transversality, levered: the enclosure's
        /// upper end.
        verdict: Refused,
        /// How many boxes of the chain it was certified over.
        boxes: u32,
        /// Why the narrowest rung's cover stopped halving short of a
        /// graph ([`crate::ssi::CoverStop`]).
        stop: Option<crate::ssi::CoverStop>,
    },
    /// The tube was a graph at some rung, but at none was its chain
    /// proved to hold one arc spanning the carrier and nothing else.
    TubeNotOneArc {
        /// How many rungs were read whole, as graphs, and not proved one
        /// arc; one not read whole is not counted ([`SsiError::TubeNotOneArc`]).
        rungs: u32,
        /// What the narrowest of them found.
        cause: OneArcRefusal,
    },
    /// The pair is outside this certificate's inventory, named.
    Unsupported {
        /// The refused class.
        what: &'static str,
    },
    /// The uniqueness tube refused structurally, carried whole.
    Tube(TubeRefusal),
    /// An SSI refusal the tube-only certificate never returns: the
    /// certificate's own inconsistency, never a capability gap.
    OutsideVocabulary,
}

impl AnalyticRung3Refusal {
    /// **Whether the tube escalated on a transversality enclosure it
    /// could not decide** ([`crate::ssi::certify::tube_enclosure_undecided`]):
    /// no bound was proved, so the tube could not read the arc, which no
    /// tolerance in the band answers.
    #[must_use]
    pub fn tube_straddled(&self) -> bool {
        matches!(
            self,
            Self::Escalated {
                limb: Rung3Limb::Tube,
                cause,
                ..
            } if crate::ssi::certify::tube_enclosure_undecided(cause)
        )
    }

    fn of_offset(operand: geom::SurfaceKind, e: crate::PcurveCertifyError) -> Self {
        match e {
            crate::PcurveCertifyError::Escalated { cause, .. } => Self::Escalated {
                operand: Some(operand),
                limb: Rung3Limb::HullSup,
                cause,
            },
            crate::PcurveCertifyError::CarrierEnclosure(refusal) => Self::CarrierEnclosure(refusal),
            crate::PcurveCertifyError::SectorRefused { channel, .. } => Self::NoOffsetBound {
                operand,
                why: channel.describe(),
            },
            // Every other refusal of the composite or its window: listed
            // whole, so a refusal the reader gains is placed here by name.
            crate::PcurveCertifyError::UnsupportedChart { .. }
            | crate::PcurveCertifyError::ImageMismatch { .. }
            | crate::PcurveCertifyError::Incidence(_)
            | crate::PcurveCertifyError::NoGeneralLane { .. }
            | crate::PcurveCertifyError::FittedGradeAtClosedFormDoor { .. }
            | crate::PcurveCertifyError::FittedLaneUnsupported { .. }
            | crate::PcurveCertifyError::IsoUnsupported { .. }
            | crate::PcurveCertifyError::ChartRow { .. }
            | crate::PcurveCertifyError::FittedLimb { .. }
            | crate::PcurveCertifyError::WallImage(_)
            | crate::PcurveCertifyError::FittedCertificate { .. }
            | crate::PcurveCertifyError::CarrierDomain(_)
            | crate::PcurveCertifyError::FittedEscalated { .. }
            | crate::PcurveCertifyError::IntervalNotForward
            | crate::PcurveCertifyError::ChartWindingUnsupported
            | crate::PcurveCertifyError::ChannelKindMismatch { .. }
            | crate::PcurveCertifyError::WindingMismatch { .. }
            | crate::PcurveCertifyError::AzimuthPeriodExceeded
            | crate::PcurveCertifyError::PlacementTurnsExceeded
            | crate::PcurveCertifyError::TubePeriodExceeded
            | crate::PcurveCertifyError::ResidualExceeded { .. }
            | crate::PcurveCertifyError::MissLocated { .. }
            | crate::PcurveCertifyError::Band(_) => Self::NoOffsetBound {
                operand,
                why: "the operand's canonical implicit form composed along the carrier has no \
                      certified bound",
            },
        }
    }

    fn of_tube(e: SsiError) -> Self {
        match e {
            SsiError::TubeStraddles {
                verdict,
                boxes,
                stop,
            } => Self::TubeStraddles {
                verdict,
                boxes,
                stop,
            },
            SsiError::TubeNotOneArc { rungs, cause } => Self::TubeNotOneArc { rungs, cause },
            SsiError::CertificateEscalated {
                limb: SsiLimb::Tube,
                cause,
            } => Self::Escalated {
                operand: None,
                limb: Rung3Limb::Tube,
                cause,
            },
            // `Limbs::Tube` asks no operand for limbs 1 and 2, so the
            // only escalation `certify_branch` can return here is limb
            // 3's own (`tube_transversality`).
            SsiError::CertificateEscalated { limb, .. } => unreachable!(
                "the tube-only certificate escalated on limb {}, which Limbs::Tube never asks",
                limb.name()
            ),
            SsiError::UnsupportedCertificate { what } => Self::Unsupported { what },
            // The tube's structural refusals, ended as the SSI door ends
            // them; any other arm is one this certificate never returns.
            e => TubeRefusal::of(&e).map_or(Self::OutsideVocabulary, Self::Tube),
        }
    }

    /// The ending this refusal's decision gives it, read at `at`
    /// ([`Self::decided`], [`PlaneNurbsRefusal::ending`]'s structure).
    ///
    /// `Display` renders the payload alone, and the door that reports
    /// the refusal appends this, or renders both through
    /// [`Self::render`].
    #[must_use]
    pub fn ending(&self, at: impl Into<ReadAt>) -> String {
        self.decided().ending(at.into())
    }

    /// This refusal's text read at `at`: its payload ended by its
    /// decision's ending there ([`Self::ending`]).
    #[must_use]
    pub fn render(&self, at: impl Into<ReadAt>) -> String {
        format!("{self}. {}", self.ending(at))
    }

    /// **The decision this refusal is a refused arm of**, one per arm
    /// (D4 ¶1 (i)): the exhaustive match a new arm names its decision in
    /// before it compiles, which [`Self::ending`] and [`Self::decision`]
    /// both read.
    pub(crate) fn decided(&self) -> Decision<'_, CertCheck> {
        match self {
            Self::Limb { margin, .. } => Decision::Check(
                Rung3Limb::HullValue.check(),
                RefusedArm::SignCertain(Some(*margin)),
            ),
            Self::Escalated { limb, cause, .. } => {
                Decision::Check(limb.check(), RefusedArm::Undecided(cause))
            }
            Self::Stalled { cause, .. } => {
                Decision::Check(Rung3Limb::HullSup.check(), RefusedArm::Undecided(cause))
            }
            Self::TubeStraddles { verdict, .. } => {
                Decision::Check(CertCheck::TransversalityTube, verdict.arm())
            }
            // The one-arc proof is the SSI door's own decision.
            Self::TubeNotOneArc { cause, .. } => Decision::OneArc(*cause),
            // The kernel's limit is no decision's refused arm about the
            // input: its own story, read off its data.
            Self::KernelLimit { stop, .. } => Decision::KernelLimit(*stop),
            // The SSI door's refusals the certificate carries, ended there.
            Self::CarrierEnclosure(r) => Decision::Ssi(SsiError::CarrierEnclosure(*r)),
            Self::Unsupported { what } => Decision::Ssi(SsiError::UnsupportedCertificate { what }),
            Self::Tube(t) => Decision::Ssi(t.ssi()),
            Self::OutsideVocabulary => Decision::Fitted(crate::pcurve_cache::FittedEnding::Defect),
            // Capability gaps with no other door's twin: a composite of
            // the operand no bound covers, and a pose the tube has no
            // gradient enclosure for. Whether the `PcurveCertifyError` the
            // offset bound flattens should keep its own decision is
            // `wrappers-that-flatten-a-pcurve-certify-error-end-it-by-their-own-decision`.
            Self::NoOffsetBound { .. } | Self::NoTubeEnclosure { .. } => Decision::NotYet,
            // The kernel's limit at this tolerance: the stored frame's own
            // rounding, which a nearer placement removes.
            Self::PastReach { .. } => Decision::Lever(crate::recourse::Lever::PastReach),
        }
    }

    /// The decision this refusal is a refused arm of, and which arm,
    /// where that decision is a certification check; `None` for every
    /// other decision ([`Self::decided`]).
    #[must_use]
    pub fn decision(&self) -> Option<(CertCheck, RefusedArm<'_>)> {
        self.decided().check()
    }
}

impl crate::recourse::Ended for AnalyticRung3Refusal {
    fn ended(&self, at: ReadAt) -> String {
        self.render(at)
    }
}

/// The payload alone: the ending is read at the door that reports the
/// refusal ([`AnalyticRung3Refusal::render`]).
impl core::fmt::Display for AnalyticRung3Refusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Limb { operand, margin } => write!(
                f,
                "{} puts the carrier at least {margin:e} m from the {}, past the run \
                 tolerance — the carrier leaves that surface there",
                Rung3Limb::HullValue.name(),
                operand.name()
            ),
            Self::KernelLimit {
                operand,
                bound,
                width,
                extent,
                ..
            } => write!(
                f,
                "{} is at most {bound:e} m from the {} over {extent:e} m of the carrier, which \
                 does not clear the run tolerance; the enclosure it was read from is {width:e} m \
                 wide, and an upper bound shows no miss, so the certificate cannot show the \
                 carrier stays on that surface at this tolerance",
                Rung3Limb::HullSup.name(),
                operand.name()
            ),
            Self::Stalled { operand, cause } => write!(
                f,
                "{} against the {} is undecided over this input: {}",
                Rung3Limb::HullSup.name(),
                operand.name(),
                cause.payload()
            ),
            Self::Escalated {
                operand,
                limb,
                cause,
            } => {
                write!(f, "{}", limb.name())?;
                if let Some(kind) = operand {
                    write!(f, " against the {}", kind.name())?;
                }
                write!(f, " escalated: {}", cause.payload())
            }
            Self::CarrierEnclosure(r) => write!(
                f,
                "limb 2 could not enclose the carrier between samples: {r}"
            ),
            Self::NoOffsetBound { operand, why } => write!(
                f,
                "the carrier's distance from the {} has no certified bound: {why}",
                operand.name()
            ),
            Self::PastReach { operand, reach } => write!(
                f,
                "the carrier's lever from the point the {} stores is not decided within the \
                 {reach:e} m inside which that surface's stored frame rounds within the run \
                 tolerance, so whether the carrier lies on that surface is not read",
                operand.name()
            ),
            Self::NoTubeEnclosure { operand } => write!(
                f,
                "the carrier lies within the tolerance of both surfaces, but the uniqueness tube \
                 has no enclosure of the {}'s gradient, so it cannot prove the carrier is their \
                 one crossing",
                operand.name()
            ),
            Self::TubeStraddles {
                verdict,
                boxes,
                stop,
            } => write!(
                f,
                "{} lies inside the zero band over {boxes} boxes of the chain — a near-tangency \
                 of the two surfaces along the carrier at this tolerance; the bound reads {:e} \
                 m, which is what the certificate read{}",
                crate::certify::TUBE_CROSSING_BOUND,
                verdict.margin(),
                crate::ssi::certify::HalvedUntil(*stop)
            ),
            Self::TubeNotOneArc { cause, .. } => write!(
                f,
                "the tube was not proved to hold one arc spanning the carrier at any rung; at the \
                 narrowest, {cause}"
            ),
            Self::Unsupported { what } => {
                write!(f, "outside the analytic rung-3 certificate: {what}")
            }
            Self::Tube(t) => write!(f, "{t}"),
            Self::OutsideVocabulary => f.write_str(
                "the uniqueness tube refused for a reason outside this certificate's vocabulary",
            ),
        }
    }
}

/// **The chart image of a declared carrier on a NURBS wall**, in this
/// lane's vocabulary: [`crate::carrier_image::carrier_image`], the one
/// image of a carrier on a wall, which the trace's certificate and the
/// pcurve mint read too.
///
/// `partner` is the analytic surface the carrier is read beside, where
/// there is one: an image that misses then reads the partner's limbs first
/// ([`crate::ssi::certify::partner_before_image_miss`]).
///
/// The image is `f64`: a proposal, which its consumer enters at `T`
/// through the net entry ([`geom_core::solved::admit_net`]) and bounds
/// `sup_t |S(P(t)) − C(t)|` over the whole span there (module docs).
///
/// # Errors
///
/// [`PlaneNurbsRefusal::CarrierDomain`] when the carrier's domain is not
/// an interval the door accepts;
/// [`PlaneNurbsRefusal::FootPointInconclusive`] where the foot path
/// could not be followed (never a best-effort foot), naming the chain's
/// foot; [`PlaneNurbsRefusal::PcurveFit`] when the interpolation
/// refuses; [`PlaneNurbsRefusal::Limb`] with [`SsiLimb::ImageMiss`]
/// where the image still missed the foot path and could be refined no
/// further, carrying the miss; [`PlaneNurbsRefusal::WallImage`] where the
/// image stopped ([`crate::WallImageStop`]): the carrier off the wall past
/// the band, or several sheets of the wall within the band of it, each
/// with the carrier's parameter and the length it turned on, or the
/// image's rounds or knots run out. Beside a `partner`, what the partner's
/// limbs refuse of the carrier stands before a miss or a carrier off the
/// wall.
// bounds: edge-lane — M7-8, the declare-and-check edge lane; necessity in geom-core real.rs
pub(crate) fn chart_image<T>(
    carrier: &Curve3<T>,
    params: (T, T),
    (wall, partner): (&NurbsSurface<T>, Option<&Surface<T>>),
    band: Band,
) -> Result<Proposed<NurbsCurve2<f64>>, PlaneNurbsRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    use crate::carrier_image::ImageRefusal;
    crate::carrier_image::carrier_image(carrier, params, wall, band).map_err(|e| {
        match (e, partner) {
            // Beside an analytic partner, an image that misses (refined as
            // far as it goes, out of work, or off the wall) stands behind
            // what the partner's limbs refuse of the carrier alone, by the
            // one rule.
            (
                e @ (ImageRefusal::Miss(_) | ImageRefusal::Spent(_) | ImageRefusal::OffWall { .. }),
                Some(partner),
            ) => refusal(crate::ssi::certify::partner_before_image_miss(
                e.into_lane(),
                carrier,
                params,
                partner,
                band,
                &mut crate::ssi::certify::Refused::default(),
            )),
            (e, _) => e.into_lane(),
        }
    })
}

/// An image's chart points at the [`PXN_FIT_SAMPLES`] schedule over the
/// edge's own `params`, each placed on the image as `run` says, the
/// ends read where the edge holds them, each named in the wall's knot
/// domain where the image runs past a seam ([`crate::chart_cover::laps`]).
// bounds: edge-lane — M7-8, the declare-and-check edge lane: the image's chart points at the fixed
// schedule, at chart_image's bound; reads each held station's middle and decides nothing
fn schedule_feet<T: Decide + Bounds + geom_core::CertifiedEnclosure>(
    (params, run): ((T, T), Run),
    (wall, image): (&NurbsSurface<T>, &NurbsCurve2<f64>),
    band: Band,
) -> Vec<Point2<f64>> {
    let domain = crate::carrier_net::outer_ends(params);
    let at = |x: T| run.on_images(x.middle().unwrap_or(f64::NAN));
    let feet = (0..PXN_FIT_SAMPLES).map(|i| {
        image.eval(at(crate::certify::held_station(
            domain,
            params,
            i,
            PXN_FIT_SAMPLES,
        )))
    });
    crate::chart_cover::laps::named(wall, feet.collect(), band)
}

/// The image's refusal, in this lane's vocabulary
/// ([`crate::carrier_image::ImageRefusal::into_lane`]).
impl crate::carrier_image::ImageLane for PlaneNurbsRefusal {
    fn carrier_domain(refusal: CarrierDomainRefusal) -> Self {
        Self::CarrierDomain(refusal)
    }
    // The lane names a foot by its index; the parameter is the trace's
    // and the mint's word for the same foot.
    fn foot(_t: f64, node: u32, last_distance: f64) -> Self {
        Self::FootPointInconclusive {
            sample: node,
            last_distance,
        }
    }
    fn stop(stop: crate::WallImageStop) -> Self {
        Self::WallImage(stop)
    }
    fn unread(read: SsiError) -> Self {
        refusal(read)
    }
    fn fit() -> Self {
        Self::PcurveFit
    }
    fn miss(read: SsiError) -> Self {
        refusal(read)
    }
}

/// **The chart feet of ONE point** on a NURBS wall, in the wall's own
/// chart coordinates: every chart point of the wall within the band of
/// the point, by the all-answers inversion
/// (`geom::NurbsSurface::invert_within`, the door the wall's image of a
/// carrier is entered through, [`crate::carrier_image`]). A point on a
/// seam the wall closes across has two; a point within the band of two
/// sheets of a folded wall has one on each; a point the wall does not
/// hold within the band has none.
///
/// Its consumer is the pcurve mint's rim arms, which need to know WHERE
/// on the chart an edge's endpoint lands rather than assuming it lands
/// on a knot-domain end: those arms know the SHAPE of their image (a
/// chart row or column) and are only missing its position, so each foot
/// is a candidate they offer to the iso certification.
///
/// Certifies nothing by itself, exactly as [`chart_image`] does not,
/// so it reads the wall's and the point's `f64` middles: the feet are
/// `f64` evidence whatever `T` is, and the candidates they place are
/// judged at `T` by the caller's own check. Read at `T` itself, each of
/// the inversion's Newton runs is certification arithmetic, which at a
/// symbolic scalar mints a node per operation for the session (a boxed
/// loft spent its evaluation and gigabytes here).
///
/// # Errors
///
/// [`PlaneNurbsRefusal::FootPointInconclusive`] where the inversion
/// leaves a cell unsettled or is refused (never a best-effort foot).
// bounds: edge-lane — M7-8, the declare-and-check edge lane; necessity in geom-core real.rs
pub(crate) fn chart_foot<T>(
    point: Point3<T>,
    wall: &NurbsSurface<T>,
    band: Band,
) -> Result<Vec<Point2<f64>>, PlaneNurbsRefusal>
where
    T: Decide + Bounds + geom_core::CertifiedEnclosure,
{
    let unsettled = PlaneNurbsRefusal::FootPointInconclusive {
        sample: 0,
        last_distance: f64::NAN,
    };
    let mid = |x: T| x.middle().unwrap_or(f64::NAN);
    let (wall, point) = (
        geom_core::scalar_map::Reads::bracket_middles(wall),
        Point3::new(mid(point.x), mid(point.y), mid(point.z)),
    );
    let reads = crate::carrier_image::wall_foot(band, WallFoot::Chart);
    let Ok(found) = wall.invert_within(point, band.escalate(), reads) else {
        return Err(unsettled);
    };
    if !found.unsettled.is_empty() {
        return Err(unsettled);
    }
    Ok(found
        .feet
        .iter()
        .map(|foot| Point2::new(foot.u, foot.v))
        .collect())
}

/// How many knot spans per direction the tube reads the wall's cells
/// at ([`wall_grid`]). A **structure** choice (never a decision), the
/// surface-side twin of `ssi::certify`'s `SSI_CERT_SPANS` for the
/// carrier.
// work-bound: unspendable — every cell is read, and how wide the tube reads the wall turns on how many
pub const PXN_WALL_SPANS: usize = 16;

/// The grid points [`wall_grid`] inserts along one of the wall's
/// directions: the domain's [`PXN_WALL_SPANS`]ths
/// (`domain_grid_points`), none for a direction already holding
/// `PXN_WALL_SPANS + degree` control points.
fn wall_breaks(kv: &KnotVector) -> Vec<f64> {
    if kv.control_count() >= PXN_WALL_SPANS + kv.degree() {
        return Vec::new();
    }
    geom_core::spline::algebra::domain_grid_points(kv, PXN_WALL_SPANS)
}

/// The cells the tube reads the wall at: its net refined to about
/// [`PXN_WALL_SPANS`] spans per direction, in certification arithmetic
/// ([`CellGrid`]).
///
/// The tube's chart readings (the minted chart speeds its pads divide
/// the rung by, the transversality margin, the one-arc boxes) are hulls
/// over span cells, and a wall with few spans reads them loose: on a
/// rational wall whose weights run over decades, the whole-domain speed
/// sup over its own cells reads up to a thousand times its sampled
/// speed, and over sixteenths under sixteen times it
/// (`tests/review_4553_pxn_probes.rs`). Knot insertion is exact in ℝ,
/// so the grid describes the same wall; refined in the ring, it
/// encloses that wall's refined net rather than a rounded neighbour's
/// (C6).
///
/// `None`, and the wall's own cells, when neither direction takes a
/// point or the refinement refuses: a coarser enclosure can only make
/// the certificate harder to pass, never unsound. Limb 2's hull and the
/// evaluations read the wall itself.
pub(crate) fn wall_grid<T: geom_core::CertifiedBounds>(wall: &NurbsSurface<T>) -> Option<CellGrid> {
    let (bu, bv) = (
        wall_breaks(wall.knots_u_f64_interim()),
        wall_breaks(wall.knots_v_f64_interim()),
    );
    if bu.is_empty() && bv.is_empty() {
        return None;
    }
    CellGrid::refined(wall, &bu, &bv)
}

/// The D9-fixed schedule the edge lanes' transversality sweep reads the
/// image at ([`chart_image`]'s hook).
///
/// A **superset** of the certificate's [`CERT_SAMPLES`] schedule
/// (`CERT_SAMPLES − 1` divides `PXN_FIT_SAMPLES − 1`), so the sweep sees
/// every certificate sample and more.
// work-bound: unspendable — every sample is read, and what a dip between them can hide turns on how many
pub const PXN_FIT_SAMPLES: u32 = 33;

/// `|n̂ × m̂|` — the sine of the angle between the plane's exact unit
/// normal and the wall's normal `S_u × S_v`.
///
/// Poison propagates: a degenerate chart (`S_u ∥ S_v`) yields a
/// zero-norm cross product and a NaN sine, which loses every
/// comparison and refuses downstream rather than reading as
/// "transverse".
fn normal_angle_sine<T: Real>(plane_normal: Vec3<T>, wall_normal: Vec3<T>) -> T {
    let m = wall_normal.norm();
    let n = plane_normal.norm();
    plane_normal.cross(wall_normal).norm() / (n * m)
}

/// **The fitted chart image built at `T`**, the builder its admitting
/// certificate hands [`geom_core::solved::admit_net`]: the image's knots
/// and control net through the entry's lift (they are a fit to measured
/// feet, so at `Sym` each is its own unknown, never a constant). A weight
/// of one is the constant one, as a polynomial net's all are by its form;
/// any other is the fit's number as its control points are. The lift is a
/// [`NetLift`], which only the entry constructs, so the image is built at
/// `T` nowhere else. The image is already on the carrier's own parameter
/// domain ([`chart_image`]). Its end knots are the carrier's `f64` domain
/// ends and enter with
/// the rest of the knots as unknowns: sound, but not the carrier's held
/// ends, so an identity between the image's end and the carrier's does not
/// discharge
/// (`work/inlane/an-edges-parameter-ends-enter-a-carrier-piece-as-constants.md`).
///
/// # Panics
///
/// Never on a net [`NurbsCurve2::new`] validated. Only
/// [`geom_core::solved::admit_net`] builds a [`NetLift`], and its lift is
/// `from_computed` at a certifying scalar, which keeps every value a
/// point; the counts and the knot structure are carried, and the unit
/// weights are positive points. So the curve door's every refusal is a
/// defect here, raised as one.
pub(crate) fn entered<T: SpanLocate>(
    image: &NurbsCurve2<f64>,
    lift: &NetLift<'_, T>,
) -> NurbsCurve2<T> {
    let computed = |x: f64| lift.enter(x);
    let weight = |w: f64| if w == 1.0 { T::one() } else { computed(w) };
    NurbsCurve2::new(
        lift.knots(image.knot_values()),
        image.control().iter().map(|p| p.map(computed)).collect(),
        image.weights().iter().map(|w| weight(*w)).collect(),
    )
    .unwrap_or_else(|e| unreachable!("a validated net's lift is a validated net: {e:?}"))
}

/// [`entered`] as [`geom_core::solved::admit_net`]'s builder, refusing in
/// any `E`: it refuses nothing.
fn enter<T: SpanLocate, E>(
    image: &NurbsCurve2<f64>,
    lift: &NetLift<'_, T>,
) -> Result<NurbsCurve2<T>, E> {
    Ok(entered(image, lift))
}

/// The SSI refusal, in this lane's vocabulary.
fn refusal(e: SsiError) -> PlaneNurbsRefusal {
    match e {
        SsiError::CertificateLimb { limb, margin } => PlaneNurbsRefusal::Limb { limb, margin },
        SsiError::TubeStraddles {
            verdict,
            boxes,
            stop,
        } => PlaneNurbsRefusal::TubeStraddles {
            verdict,
            boxes,
            stop,
        },
        SsiError::CertificateEscalated { limb, cause } => {
            PlaneNurbsRefusal::Escalated { limb, cause }
        }
        SsiError::TubeNotOneArc { rungs, cause } => {
            PlaneNurbsRefusal::TubeNotOneArc { rungs, cause }
        }
        SsiError::FootPointInconclusive { t, last_distance } => {
            // The limb re-projects warm-started from the image; a
            // divergence there is the same class as the image's own,
            // reported under the count of the certificate's samples.
            let _ = t;
            PlaneNurbsRefusal::FootPointInconclusive {
                sample: CERT_SAMPLES,
                last_distance,
            }
        }
        SsiError::UnsupportedCertificate { what } => PlaneNurbsRefusal::Unsupported { what },
        SsiError::WallImage(stop) => PlaneNurbsRefusal::WallImage(stop),
        SsiError::ChartSpeed(r) => PlaneNurbsRefusal::ChartSpeed(r),
        SsiError::CarrierEnclosure(r) => PlaneNurbsRefusal::CarrierEnclosure(r),
        SsiError::CarrierDomain(r) => PlaneNurbsRefusal::CarrierDomain(r),
        // The tube's structural refusals, ended as the SSI door ends them;
        // any other arm is one no producer of this lane returns.
        e => TubeRefusal::of(&e).map_or(
            PlaneNurbsRefusal::OutsideVocabulary,
            PlaneNurbsRefusal::Tube,
        ),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::FileCoincidence;
    use geom_core::scalar_map::Included as _;
    use geom_core::spline::KnotVector;
    use geom_core::test_support::RawEnds as _;

    use crate::exact_q::Q;
    use crate::recourse::Reading;

    use super::*;

    /// **A shared row past two closed walls' seam reads each wall's copy
    /// a period back**: a row of a square ring that starts and ends at the
    /// seam, one wall rising straight and one leaning out. The least sine is
    /// the one read with each station taken home by hand, over a span past the
    /// seam, one a whole turn on, and one across it. The last span's extension
    /// read there gives another sine.
    #[test]
    fn a_shared_row_past_the_seam_reads_the_walls_in_the_domain() {
        use geom::NurbsCurve3;
        let ring = [
            (1.0, 0.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
            (1.0, -1.0),
            (1.0, 0.0),
        ];
        let kv =
            || KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.0], 2).unwrap();
        let wall = |lean: f64| {
            let control = ring
                .iter()
                .flat_map(|&(x, y)| {
                    let out = 1.0 + lean;
                    [Point3::new(x, y, 0.0), Point3::new(x * out, y * out, 1.0)]
                })
                .collect();
            let rise = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            NurbsSurface::new(kv(), rise, control, vec![1.0; 12]).unwrap()
        };
        let (straight, leaning) = (wall(0.0), wall(0.4));
        // The row's carrier, walked round twice.
        let twice = vec![
            0.0, 0.0, 0.0, 0.25, 0.5, 0.75, 1.0, 1.0, 1.25, 1.5, 1.75, 2.0, 2.0, 2.0,
        ];
        let round = ring.iter().chain(&ring[1..]);
        let round = round.map(|&(x, y)| Point3::new(x, y, 0.0)).collect();
        let row = Curve3::Nurbs(std::sync::Arc::new(
            NurbsCurve3::new(KnotVector::clamped(twice, 2).unwrap(), round, vec![1.0; 11]).unwrap(),
        ));
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        for (lo, hi) in [(0.6, 0.9), (1.6, 1.9), (0.8, 1.3)] {
            let image = Pcurve::iso_row(0.0, (lo, hi), (lo, hi));
            let got = row_transversality(
                &row,
                (lo, hi),
                (&straight, &image),
                (&leaning, &image),
                geom_core::test_support::fixture_lever(1.0),
                band,
            )
            .unwrap_or_else(|_| panic!("({lo}, {hi}) reads no sine"));
            let want = (1..crate::certify::CERT_SAMPLES - 1)
                .map(|i| {
                    let t = crate::certify::sample_param(lo, hi, i);
                    let home = if t > 1.0 { t - 1.0 } else { t };
                    let [a, b] = [&straight, &leaning].map(|w| {
                        let jet = w.ders(home, 0.0);
                        jet.du.cross(jet.dv).normalize()
                    });
                    a.cross(b).norm()
                })
                .fold(f64::MAX, f64::min);
            assert!((got - want).abs() < 1e-12, "({lo}, {hi}): {got} for {want}");
        }
    }

    /// **The sub-arc locator reads every joint exactly.** For `m` from 1
    /// to 12 uniform sub-arcs: each joint `k/m` ([`sub_arc_joint`]) reads
    /// `(k, 0)`, `u = 0` reads `(0, 0)` and `u = 1` reads `(m − 1, 1)`;
    /// an interior `u` reads the sub-arc whose breaks bracket it, at
    /// `s = u·m − k` in `[0, 1)`; and `m = 0` or a `u` off `[0, 1]` reads
    /// nothing.
    #[test]
    #[allow(clippy::cast_precision_loss)]
    fn the_sub_arc_locator_reads_every_joint_exactly() {
        for m in 1..=12 {
            assert_eq!(sub_arc_at(0.0, m), Some((0, 0.0)), "m = {m}: u = 0");
            assert_eq!(sub_arc_at(1.0, m), Some((m - 1, 1.0)), "m = {m}: u = 1");
            for k in 1..m {
                assert_eq!(
                    sub_arc_at(sub_arc_joint(k, m).get(), m),
                    Some((k, 0.0)),
                    "m = {m}: joint {k}"
                );
            }
            for i in 1..200 {
                let u = f64::from(i) / 200.0;
                let (k, s) = sub_arc_at(u, m).unwrap();
                assert!(
                    k < m && sub_arc_joint(k, m).get() <= u && u < sub_arc_joint(k + 1, m).get(),
                    "m = {m}, u = {u}: sub-arc {k}"
                );
                if u != sub_arc_joint(k, m).get() {
                    assert_eq!(s, u * m as f64 - k as f64, "m = {m}, u = {u}");
                }
                assert!((0.0..1.0).contains(&s), "m = {m}, u = {u}: s = {s}");
            }
            assert_eq!(sub_arc_at(-1e-300, m), None, "m = {m}: below 0");
            assert_eq!(sub_arc_at(1.0_f64.next_up(), m), None, "m = {m}: past 1");
            assert_eq!(sub_arc_at(f64::NAN, m), None, "m = {m}: NaN");
        }
        assert_eq!(sub_arc_at(0.5, 0), None, "no sub-arcs");
    }

    /// **A refused bound stalls limb 2.** At an enclosure scalar the
    /// reading's upper end is decided as `[floor, upper]`: a bound at
    /// zero passes, and a bound that is no number, which certification
    /// arithmetic hands on where it refused, stalls.
    #[test]
    fn a_refused_offset_bound_stalls_limb_two() {
        use geom_core::Interval;
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let decide = |b: f64| {
            limb2_enclosure_as::<Interval>(geom::SurfaceKind::Plane, 0.0, b, band, |_| {
                Interval::from_bounds(0.0, 0.0)
            })
        };
        assert!(decide(0.0).is_ok(), "a certified zero passes");
        let refused = decide(f64::NAN);
        assert!(
            matches!(refused, Err(AnalyticRung3Refusal::Stalled { .. })),
            "a refused zero stalls: {refused:?}"
        );
    }

    /// **A measured floor clear of zero, under an identity that
    /// discharges, passes limb 2** at `Sym<Interval>`: the margin's
    /// number is the bound `[floor, upper]`, not its expression's value,
    /// so the tier's zero is returned beside an enclosure that excludes
    /// 0 and the check on a proven zero (`sym::discharge_checked`) leaves it out
    /// (`Decide::free_identity`). Red if that check stops reading what the
    /// margin's number is (it panics here).
    #[test]
    fn a_floor_clear_of_zero_under_a_discharging_identity_passes_limb_two() {
        use geom_core::{Interval, Sym, SymBudget, SymRules};
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (out, counts) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
            limb2_enclosure_as::<Sym<Interval>>(
                geom::SurfaceKind::Plane,
                1.0e-12,
                3.0e-12,
                band,
                |free| {
                    let t = free(Sym::from_f64(0.5));
                    t - t
                },
            )
        });
        assert!(out.is_ok(), "the identity passes limb 2: {out:?}");
        assert_eq!(counts.symbolic, 1, "the tier proved it: {counts:?}");
    }

    /// The run's linear band.
    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).expect("the run's band")
    }

    /// A cylinder of radius ½ about `z`, and the image on it of its circle at
    /// height `z`.
    fn rim_on_its_wall<T: Decide>(z: T) -> (Surface<T>, crate::Pcurve<T>) {
        let (x, up) = (Vec3::unit_x(), Vec3::unit_z());
        let wall = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), up, x),
            radius: geom::Radius::fixture_at(0.5, geom_core::Tol::witness()),
        };
        let at = Point3::new(T::zero(), T::zero(), z);
        let half = geom_core::Size::fixture(T::from_f64(0.5));
        let rim = Curve3::circle(at, up, half, x);
        let row = crate::chart_pcurve(&rim, &wall, band()).expect("a rim's image");
        (wall, row)
    }

    /// The plane at height `z`.
    fn level<T: Decide>(z: T) -> Surface<T> {
        let at = Point3::new(T::zero(), T::zero(), z);
        Surface::Plane {
            frame: geom::Frame::new(at, Vec3::unit_z(), Vec3::unit_x()),
        }
    }

    /// **An image is on a surface where every member's is, and by nothing**
    /// ([`image_is_on`]): a wall's rim at a height that moves with the box,
    /// against the plane that moves with it, is proved. The plane stood off by
    /// half of ε, by 3 ε, by 30 ε or by one part in 2⁶⁰ is not, whichever
    /// side of the band the distance is on, nor is the plane that stays while
    /// the rim moves, though one member's rim is on it. Nor is a plane that
    /// it touches at the parameter asked, as the parameter is free. Nor is a
    /// height that is a root or a quotient that some member has not, though the
    /// form cancels. No other scalar proves any, and the asking leaves nothing on the record.
    #[test]
    fn an_image_is_proved_on_a_surface_only_where_it_is_on_it_at_every_member() {
        use geom_core::sym::{ParamSymbol, SymRules, with_session_rules};
        use geom_core::{Interval, Sym, SymBudget};
        fn asked<T: Decide + geom_core::Bounds>(z: T, plane: T) -> bool {
            let (wall, row) = rim_on_its_wall(z);
            image_is_on(&row, &wall, &level(plane), T::from_f64(0.25), band())
        }
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let (_, counts) = with_session_rules(budget, SymRules::shipped(), || {
            type S = Sym<Interval>;
            let name = ParamSymbol::new(test_utils::symbol_id("s"));
            let s = S::param_over(name, Interval::from_bounds(-1e-3, 1e-3), -1e-3, 1e-3);
            let z = S::from_f64(0.75) + s;
            assert!(asked(z, z));
            let eps = band().zero();
            for off in [0.5 * eps, 3.0 * eps, 30.0 * eps, 2f64.powi(-60)] {
                assert!(!asked(z, z + S::from_f64(off)), "{off:e} off");
            }
            assert!(!asked(z, S::from_f64(0.75)), "the plane that stays");
            let rooted = S::from_f64(0.75) + s.sqrt().powi(2);
            assert!(!asked(z, rooted), "a plane that some member has not");
            // Each form cancels, and neither height is a real number at every
            // member. No such row can be minted, so it is written here.
            for (what, height) in [("a root", s.sqrt()), ("a pole", S::one() / s)] {
                let (wall, _) = rim_on_its_wall(z);
                let o = S::zero();
                let (c, a, b, l) = (height, o, o, o);
                let (u, v) = (
                    crate::Channel::Angle {
                        phase: o,
                        winding: 1,
                    },
                    crate::Channel::Free { c, a, b, l },
                );
                let row = crate::Pcurve::Harmonic { u, v };
                let at = S::from_f64(0.25);
                let told = image_is_on(&row, &wall, &level(height), at, band());
                assert!(!told, "{what}");
            }
            // The rim touches this plane at the parameter asked, and there alone.
            let (wall, row) = rim_on_its_wall(z);
            let touched = Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(S::from_f64(0.5), S::zero(), z),
                    Vec3::unit_x(),
                    Vec3::unit_y(),
                ),
            };
            assert!(!image_is_on(&row, &wall, &touched, S::zero(), band()));
        });
        assert!(counts.symbolic > 0, "{counts:?}");
        assert!(!asked(0.75_f64, 0.75));
        let at = Interval::from_bounds(0.75, 0.75);
        assert!(!asked(at, at));
        let left = bracket.finish();
        let name = crate::WithinBandRead::ImageOn.erased();
        assert!(left.verdicts.iter().all(|v| v.predicate != name));
        assert!(left.escalations.iter().all(|e| e.predicate() != name));
    }

    /// **A touch whose data holds a root of no real value refuses before
    /// its identity is read** ([`free_residual`]'s sum of squares): `p`
    /// over `[−1, 1]`, the planes `y = 0` and `z = 0` against a line
    /// along `x` that is `√p` above the one and `√−p` above the other,
    /// once with the roots in the line's origin and once in the planes'.
    /// The residuals are each a root, neither the zero form, and their
    /// squares sum to `p − p`, the zero form under the tier's `√X² = X`,
    /// while neither root is real across the box: the identity alone,
    /// on a margin `[−2, 2]`, decides `Zero` (the hazard is real). The
    /// touch must not. Two barriers stand before the identity (the net's
    /// refusal of an uncertified datum, the per-part check on each signed
    /// distance) and the margin is formed only from the reading's
    /// output, so this row is red where the touch attaches its identity
    /// to a margin its reading did not certify.
    #[test]
    fn a_touch_over_roots_of_no_real_value_refuses_before_its_identity() {
        use geom::{Curve3, Surface};
        use geom_core::{Interval, ParamSymbol, Point3, Sym, SymBudget, SymRules, Vec3};
        type S = Sym<Interval>;
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        for roots_in_the_line in [true, false] {
            let (read, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
                let k = S::from_f64;
                let p = Sym::param_over(
                    ParamSymbol::new(0xd7),
                    Interval::from_bounds(-1.0, 1.0),
                    -1.0,
                    1.0,
                );
                let (up, across) = (p.sqrt(), (-p).sqrt());
                let (at_line, at_planes) = if roots_in_the_line {
                    ((up, across), (k(0.0), k(0.0)))
                } else {
                    ((k(0.0), k(0.0)), (-up, -across))
                };
                let plane = |o: Point3<S>, n: Vec3<S>| Surface::Plane {
                    frame: geom::Frame::new(o, n, Vec3::new(k(1.0), k(0.0), k(0.0))),
                };
                let y0 = plane(
                    Point3::new(k(0.0), at_planes.0, k(0.0)),
                    Vec3::new(k(0.0), k(1.0), k(0.0)),
                );
                let z0 = plane(
                    Point3::new(k(0.0), k(0.0), at_planes.1),
                    Vec3::new(k(0.0), k(0.0), k(1.0)),
                );
                let line = Curve3::Line(geom::Line {
                    origin: Point3::new(k(0.0), at_line.0, at_line.1),
                    dir: geom_core::UnitVec3::exact_x(),
                });
                let bare = geom_core::Margin::between_with_identity(-2.0, 2.0, |free| {
                    free_residual(&line, (k(0.0), k(1.0)), &[&y0, &z0], free)
                });
                let bare = crate::dihedral::decide_reported(
                    geom_core::test_support::StandIn::Reading,
                    bare,
                    band,
                )
                .map(|d| d.sign);
                assert!(
                    matches!(bare, Ok(Sign::Zero)),
                    "the identity alone decides Zero over the roots: {bare:?}"
                );
                tangent_touch_limb(&line, (k(0.0), k(1.0)), [(&y0, true), (&z0, true)], band).map(
                    |touch| match touch {
                        TouchMargin::Scalar {
                            enclosure: margin, ..
                        } => crate::dihedral::decide_reported(
                            geom_core::test_support::StandIn::Reading,
                            margin,
                            band,
                        )
                        .map(|d| d.sign),
                        TouchMargin::Enclosure(_) => {
                            panic!("an enclosure scalar's touch is its own margin")
                        }
                    },
                )
            });
            assert!(
                !matches!(read, Ok(Ok(Sign::Zero))),
                "roots in the {}: the touch decided Zero over roots of no real value",
                if roots_in_the_line { "line" } else { "planes" }
            );
        }
    }

    /// **What a refused touch tells its caller is what its record says**
    /// ([`TouchMargin::decide`]): an enclosure wholly inside the band is final
    /// alone, and beside a sum that a narrower box may decide it is not. A
    /// sum inside the band is final too, and one that is no number is not,
    /// since a narrower box may be free of the poison. The margin quoted is
    /// the enclosure's. Red where the caller is handed the enclosure's own
    /// bit, or the sum is asked first.
    #[test]
    fn a_refused_touch_is_as_final_to_its_caller_as_on_its_record() {
        use geom_core::{Interval, Margin};
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        for (lo, hi, sum, is_final) in [
            (2e-9, 3e-9, None, true),
            (2e-9, 3e-9, Some((4e-9, 5e-9)), true),
            (2e-9, 3e-9, Some((0.0, 1.0)), false),
            (2e-9, 3e-9, Some((f64::NAN, f64::NAN)), false),
            (0.0, 1.0, Some((2e-9, 3e-9)), false),
        ] {
            let at = format!("[{lo:e}, {hi:e}] beside {sum:?}");
            let name = geom_core::test_support::StandIn::Reading;
            let enclosure =
                Margin::between_with_identity(lo, hi, |_| Interval::from_bounds(1.0, 1.0));
            let alone = crate::dihedral::decide_reported(name, enclosure, band);
            let alone = alone.expect_err(&at).erased();
            let touch = TouchMargin::<Interval>::Scalar {
                enclosure,
                sum: sum.map(|(lo, hi)| NoFartherThan(Interval::from_bounds(lo, hi))),
            };
            let frame = geom_core::k_stats::Bracket::open();
            let told = touch.decide(name, band);
            let recorded = frame.finish();
            let told = told.expect_err(&at).erased();
            let [on_record] = recorded.escalations.as_slice() else {
                panic!("{at}: {recorded:?}")
            };
            let want = if is_final {
                alone
            } else {
                alone.a_split_may_decide()
            };
            assert_eq!(told, want, "{at}");
            // The record says besides whether every bound left open was in band.
            let (told, held) = (told.beside_unsettled(), on_record.source);
            assert_eq!(held.beside_unsettled(), told, "{at}");
            assert_eq!(held.terminal_sliver, is_final, "{at}");
        }
    }

    /// **An identity is told apart from two ends that are zero**
    /// ([`geom_core::Margin::between_with_identity`]): the identity's `Zero` is
    /// proved and stands over ends that decide nothing, and ends that are
    /// zero prove none where the identity is no zero.
    #[test]
    fn an_identity_is_told_apart_from_a_bare_zero_of_the_ends() {
        use geom_core::{Interval, Sym, SymBudget, SymRules};
        type S = Sym<Interval>;
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let (told, _) = geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
            let x = S::from_f64(0.3);
            let decide = |(lo, hi): (f64, f64), identity: S| {
                crate::dihedral::decide_reported(
                    geom_core::test_support::StandIn::Reading,
                    geom_core::Margin::between_with_identity(lo, hi, |_| identity),
                    band,
                )
                .ok()
                .map(|d| (d.sign, d.margin.marked_proven()))
            };
            [
                decide((-1.0, 1.0), x - x),
                decide((-1.0, 1.0), x),
                decide((0.0, 0.0), x),
            ]
        });
        assert_eq!(
            told,
            [Some((Sign::Zero, true)), None, Some((Sign::Zero, false))]
        );
    }

    /// **A silent tube is carried whole and ends as the SSI door ends
    /// it**: one whose rungs had a transversality enclosure refused is a
    /// pair the tube cannot yet enclose, and one that built no chain at
    /// all is the kernel's own box chain failing, never the generic
    /// out-of-vocabulary refusal. Red where the certificate flattens the
    /// tube's refusal into a prose `Unsupported` again, whose "not yet"
    /// would answer the second.
    #[test]
    fn a_silent_tube_ends_as_the_ssi_door_ends_it() {
        use crate::recourse::Reading;
        use crate::ssi::SsiError;
        for (rungs, refused) in [(20, 20), (20, 3), (20, 0)] {
            let ssi = SsiError::TubeProbeSilent { rungs, refused };
            let lane = AnalyticRung3Refusal::of_tube(ssi.clone());
            assert_eq!(
                lane,
                AnalyticRung3Refusal::Tube(TubeRefusal::ProbeSilent { rungs, refused }),
                "{rungs}/{refused}"
            );
            for at in [Reading::Build, Reading::AtRest] {
                assert_eq!(
                    lane.ending(at),
                    ssi.ending(at),
                    "{rungs}/{refused} at {at:?}"
                );
            }
            let words = lane.to_string();
            assert!(
                words.contains(&format!("{refused} had a transversality enclosure refused")),
                "{words}"
            );
        }
        assert_eq!(
            AnalyticRung3Refusal::of_tube(SsiError::TubeProbeSilent {
                rungs: 20,
                refused: 0
            })
            .ending(Reading::AtRest),
            crate::recourse::defect_ending(Reading::AtRest),
            "a chain the kernel could not build is its own defect"
        );
    }

    /// A unit-domain image with the structure a lift must carry
    /// verbatim: degree 2, a double interior knot, non-unit weights.
    fn image() -> NurbsCurve2<f64> {
        let knots =
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.25, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let control = vec![
            Point2::new(0.0, 0.0),
            Point2::new(0.3, 1.1),
            Point2::new(1.2, 0.9),
            Point2::new(1.7, -0.4),
            Point2::new(2.5, 0.2),
            Point2::new(3.0, 1.0),
        ];
        let weights = vec![1.0, 0.7, 1.3, 2.0, 0.9, 1.0];
        NurbsCurve2::new(knots, control, weights).unwrap()
    }

    /// **Limb 3's at-rest refusal is held to the concision standard**,
    /// every cause at every reading: its payload then its ending, at most
    /// 75 words, with one recourse that never speaks of a search. Red
    /// under a lever that names the searched region at rest, and under
    /// the payload and ending growing past the budget.
    #[test]
    fn the_tube_not_one_arc_refusal_renders_within_the_standard() {
        use crate::ssi::OneArcRefusal;
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let undecided = geom_core::k_stats::decide_positive(
            SectionLimbRead::TubeOneArc,
            geom_core::Margin::of(f64::NAN),
            band,
        )
        .unwrap_err();
        for cause in [
            OneArcRefusal::Count { solutions: 0 },
            OneArcRefusal::Count { solutions: 4 },
            OneArcRefusal::Unlinked,
            OneArcRefusal::Short,
            OneArcRefusal::JoinsArms,
            OneArcRefusal::Undecided(undecided.erased()),
            OneArcRefusal::EndUndecided {
                end: 0,
                cause: undecided.erased(),
            },
            OneArcRefusal::AlongSide { chart: 1 },
            OneArcRefusal::EndOnSides { sides: 4 },
            OneArcRefusal::NodeUnclaimed {
                end: 1,
                half: 5.06e-5,
                node: crate::ssi::CubeNode::Apex,
            },
            OneArcRefusal::NodeUnclaimed {
                end: 0,
                half: 5.06e-5,
                node: crate::ssi::CubeNode::Crossing,
            },
            OneArcRefusal::NodeUnclaimed {
                end: 0,
                half: 5.06e-5,
                node: crate::ssi::CubeNode::CrossingUnread,
            },
        ] {
            let refusal = PlaneNurbsRefusal::TubeNotOneArc { rungs: 20, cause };
            for reading in [Reading::Build, Reading::AtRest] {
                let ending = refusal.ending(reading);
                let rendered = format!("{refusal} {ending}");
                let words = rendered.split_whitespace().count();
                assert!(words <= 75, "{words} words: {rendered}");
                assert_eq!(rendered.matches("Recourse").count(), 1, "{rendered}");
                assert!(!rendered.contains("searched region"), "{rendered}");
            }
        }
    }

    /// **Limb 3's at-rest refusal reads the file's ε_in at the import
    /// door** (D4 ¶1): an undecided one-arc clearance at or below ε_in is
    /// not offered a tolerance alone, and one past it is offered the
    /// at-rest value. Red where the door's `ending` reads the one-arc
    /// decision at rest, which offers "tighten below 5e-10 m" for a
    /// 5e-9 m clearance within the file's 1e-6 m.
    #[test]
    fn the_tube_not_one_arc_refusal_reads_eps_in_at_the_import_door() {
        use crate::ssi::OneArcRefusal;
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let refusal = |m| PlaneNurbsRefusal::TubeNotOneArc {
            rungs: 20,
            cause: OneArcRefusal::Undecided(Indeterminate {
                margin: geom_core::MarginDiag::value(m),
                band,
                predicate: SectionLimbRead::TubeOneArc.erased(),
                terminal_sliver: false,
            }),
        };
        let file = |eps_in| FileCoincidence::new(eps_in);
        let within = refusal(5e-9).ending(file(1e-6));
        assert!(
            within.starts_with(
                "This clearance is within the file's declared coincidence distance ε_in = 1e-6 \
                 m, so the file cannot tell it from zero. Recourse: store the edge's curve"
            ) && within.ends_with(
                ", or, if this clearance is intended, re-export the file with its uncertainty \
                 declared below 5e-9 m and tighten the tolerance below 5e-10 m"
            ),
            "{within}"
        );
        let past = refusal(5e-9);
        assert_eq!(
            past.ending(file(1e-9)),
            past.ending(Reading::AtRest),
            "a clearance past ε_in reads as at rest"
        );
    }

    /// The carrier interval the rows use: `0.3 + (0.9 − 0.3)` is an
    /// ulp above `0.9`, so a computed end would miss it.
    const CARRIER: (f64, f64) = (0.3, 0.9);

    /// `image` as [`chart_image`] leaves it, on the carrier's domain at
    /// `f64`, then entered at `T` through the net entry with a test's
    /// certificate (`TestCertificate`) in place of the check: these rows
    /// are about the lift, not a certificate.
    fn on_carrier<T: geom_core::Certifies + SpanLocate>(
        image: &NurbsCurve2<f64>,
        t0: f64,
        t1: f64,
    ) -> Result<NurbsCurve2<T>, SplineError> {
        let image = image.on_domain(t0, t1)?;
        let stated = |_: &T::Admits<NurbsCurve2<T>>| {
            Ok(geom_core::test_support::TestCertificate::bounding(0.0))
        };
        geom_core::solved::admit_net::<T, _, _, _, _>(&image, enter, stated)
            .map(|a| T::admitted(&a.into_parts().0).clone())
    }

    /// The fit's computed values enter as unknowns at `Sym`: every
    /// coordinate of the fitted image's control net. A constant would
    /// re-value to its own bits.
    #[test]
    fn the_fit_enters_its_net_as_computed_values() {
        use geom_core::sym::revalue::revalue;
        use geom_core::sym::with_session;
        use geom_core::{Sym, SymBudget};
        type S = Sym<f64>;
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let none = |_| None;
        let (net, _) = with_session(budget, || {
            let (t0, t1) = CARRIER;
            let lifted = on_carrier::<S>(&image(), t0, t1).unwrap();
            lifted
                .control()
                .iter()
                .flat_map(|p| [revalue(p.x.node(), &none), revalue(p.y.node(), &none)])
                .collect::<Vec<_>>()
        });
        assert!(
            net.iter().all(Option::is_none),
            "the fitted net's coordinates are unknowns: {net:?}"
        );
    }

    /// The rescale is the rescale and the lift is the lift, at `f64`:
    /// the carrier-domain image's domain is `(t0, t1)` bit for bit,
    /// its knots are the domain door's and its net and weights the
    /// source's verbatim, it is the SOURCE reparametrized — equal to
    /// the source at the pulled-back parameter, bit for bit at the
    /// ends and to the evaluator's rounding between them — and the
    /// only refusal is the knot door's, named as the domain's.
    #[test]
    fn the_image_on_the_carrier_at_f64_pins_the_domain_carries_the_structure_and_reparametrizes() {
        let image = image();
        let (t0, t1) = CARRIER;
        let lifted = on_carrier::<f64>(&image, t0, t1).unwrap();
        let (lo, hi) = lifted.domain();
        assert_eq!((lo.to_bits(), hi.to_bits()), (t0.to_bits(), t1.to_bits()));
        assert_eq!(
            lifted.knots_f64_interim(),
            &image.knots_f64_interim().on_domain(t0, t1).unwrap()
        );
        let net = |c: &[Point2<f64>]| {
            c.iter()
                .map(|p| (p.x.to_bits(), p.y.to_bits()))
                .collect::<Vec<_>>()
        };
        assert_eq!(net(lifted.control()), net(image.control()));
        assert_eq!(lifted.weights(), image.weights());

        // The ends, bit for bit: exact end multiplicity makes every de
        // Boor weight 0 or 1 there on BOTH sides, so the two
        // evaluations run the same arithmetic over the same net — which
        // is exactly what a domain an ulp off `t1` would break.
        let bits = |p: Point2<f64>| (p.x.to_bits(), p.y.to_bits());
        assert_eq!(bits(lifted.eval(t0)), bits(image.eval(0.0)));
        assert_eq!(bits(lifted.eval(t1)), bits(image.eval(1.0)));
        // Between them, at the dyadic samples whose pull-back
        // `(t − t0)/(t1 − t0)` is exact, so both sides evaluate the same
        // mathematical parameter and only the evaluator's rounding
        // (the mapped knots' included) separates them.
        let mut compared = 0_u32;
        for i in 1..16_u32 {
            let s = f64::from(i) / 16.0;
            let t = t0 + (t1 - t0) * s;
            if (t - t0) / (t1 - t0) != s {
                continue;
            }
            compared += 1;
            let (p, q) = (lifted.eval(t), image.eval(s));
            assert!(
                (p.x - q.x).abs() < 1e-14 && (p.y - q.y).abs() < 1e-14,
                "s = {s}: {p:?} vs {q:?}"
            );
        }
        assert_eq!(
            compared, 5,
            "the exact pull-backs among the 15 interior samples"
        );

        assert!(matches!(
            on_carrier::<f64>(&image, t0, t0),
            Err(SplineError::DomainInvalid { .. })
        ));
    }

    mod interval {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;

        use super::*;

        /// The sampled parameters of the carrier interval, ends
        /// included (the last an ulp past `t1`, which both sides
        /// evaluate as the closed last span).
        fn samples() -> impl Iterator<Item = f64> {
            let (t0, t1) = CARRIER;
            (0..=16_u32).map(move |i| t0 + (t1 - t0) * (f64::from(i) / 16.0))
        }

        /// The interval half of the lift row: the lifted enclosure
        /// brackets the `f64` domain-door curve at every sample, and
        /// tightly — the lift adds no width (every control bracket is
        /// a point), so what remains is the evaluator's own rounding.
        #[test]
        fn the_image_on_the_carrier_at_interval_brackets_the_f64_curve() {
            let image = image();
            let (t0, t1) = CARRIER;
            let lifted = on_carrier::<Interval>(&image, t0, t1).unwrap();
            let want = image.on_domain(t0, t1).unwrap();
            assert_eq!(lifted.knots_f64_interim(), want.knots_f64_interim());
            for t in samples() {
                let p = lifted.eval(Interval::from_f64(t));
                let q = want.eval(t);
                for (name, enclosure, source) in [("x", p.x, q.x), ("y", p.y, q.y)] {
                    assert!(
                        enclosure.lo() <= source && source <= enclosure.hi(),
                        "t = {t}: lifted {name} = [{}, {}] must contain {source}",
                        enclosure.lo(),
                        enclosure.hi()
                    );
                    assert!(
                        enclosure.hi() - enclosure.lo() < 1e-12,
                        "t = {t}: {name} too wide"
                    );
                }
            }
        }
    }

    /// A degree-2 knot vector on `[0, 1]` with the given interior knots.
    fn deg2(interior: &[f64]) -> KnotVector {
        let mut knots = vec![0.0, 0.0, 0.0];
        knots.extend_from_slice(interior);
        knots.extend([1.0, 1.0, 1.0]);
        KnotVector::clamped(knots, 2).unwrap()
    }

    fn grid_wall(ku: KnotVector, kv: KnotVector) -> NurbsSurface<f64> {
        let (nu, nv) = (ku.control_count(), kv.control_count());
        #[allow(clippy::cast_precision_loss)]
        let control = (0..nu * nv)
            .map(|i| Point3::new((i / nv) as f64, (i % nv) as f64, 0.0))
            .collect();
        NurbsSurface::new(ku, kv, control, vec![1.0; nu * nv]).unwrap()
    }

    /// Odd 64ths: none on the sixteenths grid.
    fn odd64(n: i32) -> Vec<f64> {
        (0..n).map(|j| f64::from(2 * j + 1) / 64.0).collect()
    }

    /// `wall_grid` inserts each direction's DOMAIN sixteenths, a grid
    /// point skipped up to and including `GRID_CLEARANCE` of the
    /// spacing (`2⁻¹²`) from a knot (`0.5`, and `1/16` beside a knot
    /// exactly `2⁻¹²` above it; a knot one ulp further than that above
    /// `3/8` leaves `3/8` standing), and leaves a direction with
    /// `PXN_WALL_SPANS + degree` control points alone while one with a
    /// control point fewer takes the grid. A wall neither direction of
    /// which takes a point reads its own cells.
    #[test]
    fn wall_grid_skips_a_grid_point_up_to_the_clearance_per_direction_with_its_cut_off() {
        let c = geom_core::spline::algebra::grid_clearance(0.0, 1.0, PXN_WALL_SPANS);
        let near = 0.0625 + c;
        let clear = (0.375 + c).next_up();
        let at = deg2(&odd64(15));
        assert_eq!(at.control_count(), PXN_WALL_SPANS + 2);
        let out = wall_grid(&grid_wall(deg2(&[near, clear, 0.5]), at.clone())).unwrap();
        assert_eq!(
            out.knots_u().knots(),
            [
                0.0, 0.0, 0.0, near, 0.125, 0.1875, 0.25, 0.3125, 0.375, clear, 0.4375, 0.5,
                0.5625, 0.625, 0.6875, 0.75, 0.8125, 0.875, 0.9375, 1.0, 1.0, 1.0
            ]
        );
        assert_eq!(out.knots_v().knots(), at.knots());
        let below = deg2(&odd64(14));
        assert_eq!(below.control_count(), 17);
        let out = wall_grid(&grid_wall(deg2(&[0.5]), below)).unwrap();
        assert_eq!(out.knots_v().control_count(), 17 + 15);
        assert!(wall_grid(&grid_wall(at.clone(), at)).is_none());
    }

    /// `wall_grid`'s net has no cliff at any distance of a stated knot
    /// from a grid point: a degree-1 ruled wall bent at every offset of
    /// [`crate::grid_offsets::knot_offsets`] from the first point of the
    /// [`PXN_WALL_SPANS`] grid keeps every span's `u` difference
    /// quotient, as an enclosure, within `1e-9` of the slope of the leg
    /// it lies on. That quotient is the derivative net each cell of the
    /// tube's chart readings is built from. It is read directly because
    /// `NurbsBoxes::speed_sup` takes the largest cell and so hides a
    /// hairline whose rounding happened to land low. A grid point
    /// inserted at a gap `g` beside the bend divides the inserted
    /// point's width by `g`.
    #[test]
    fn the_wall_grid_derivative_net_has_no_cliff_at_any_knot_offset() {
        let (_, offsets) = crate::grid_offsets::knot_offsets(PXN_WALL_SPANS, 1);
        let rows: Vec<(String, f64)> = offsets
            .into_iter()
            .map(|(label, k)| {
                let ku = KnotVector::clamped(vec![0.0, 0.0, k, 1.0, 1.0], 1).unwrap();
                let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
                let control = [0.0, 0.9, 1.0]
                    .into_iter()
                    .flat_map(|x| [Point3::new(x, 0.0, 0.0), Point3::new(x, 1.0, 0.0)])
                    .collect();
                let wall = NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap();
                let fine = wall_grid(&wall).unwrap();
                let (knots, nv) = (fine.knots_u().knots(), fine.knots_v().control_count());
                let x: Vec<geom_core::Interval> =
                    fine.points().iter().step_by(nv).map(|p| p[0]).collect();
                // Degree 1: control `i` sits at knot `i + 1`.
                let worst = (0..x.len() - 1)
                    .map(|i| {
                        let (a, b) = (knots[i + 1], knots[i + 2]);
                        let slope = if b <= k { 0.9 / k } else { 0.1 / (1.0 - k) };
                        let q = (x[i + 1] - x[i])
                            / (geom_core::Interval::from_certified(b)
                                - geom_core::Interval::from_certified(a));
                        (q.hi() - slope).abs().max((q.lo() - slope).abs())
                    })
                    .fold(0.0, |a: f64, e| if e.is_nan() || e > a { e } else { a });
                (label, worst)
            })
            .collect();
        let table: String = rows
            .iter()
            .map(|(label, worst)| format!("\n  {label:>26}: slope error {worst:.4e}"))
            .collect();
        for (label, worst) in &rows {
            assert!(
                *worst < 1e-9,
                "knot {label}: a span left its leg's slope{table}"
            );
        }
    }

    /// **The wall grid encloses the exact refined net** of the described
    /// wall. A rational wall on non-dyadic knots, controls and weights,
    /// refined to the grid: every grid weight contains the exact refined
    /// weight, and every grid point the exact quotient of the refined
    /// homogeneous channels, both by Boehm's insertion in exact
    /// rationals (`crate::exact_q`). A net refined at `f64` and lifted
    /// into the ring holds thin rounded values, which miss the exact
    /// ones wherever an insertion rounds: the row's contrast arm builds
    /// that net (`refine_knots_u/v` at `f64`) and requires it to miss.
    #[test]
    fn the_wall_grid_encloses_the_exact_refined_net() {
        use crate::exact_q::{refine_u, transposed};
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.3, 0.7, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let section = [(0.1, 0.2), (0.9, 1.3), (1.7, -0.6), (2.3, 0.7), (3.1, 0.1)];
        let row_w = [1.0, 0.3, 2.7, 0.6, 1.1];
        let mut control = Vec::new();
        let mut weights = Vec::new();
        for (i, &(x, y)) in section.iter().enumerate() {
            for (z, s) in [(0.0, 1.0), (1.3, 0.7)] {
                control.push(Point3::new(x, y, z));
                weights.push(row_w[i] * s);
            }
        }
        let wall =
            NurbsSurface::new(ku.clone(), kv.clone(), control.clone(), weights.clone()).unwrap();
        let grid = wall_grid(&wall).expect("both directions take the grid");
        // The exact homogeneous channels `(w·x, w·y, w·z, w)`, row-major,
        // refined along `u`, then along `v` through the transpose.
        let net: Vec<[Q; 4]> = control
            .iter()
            .zip(&weights)
            .map(|(p, &w)| {
                let w = Q::of(w);
                let [x, y, z] = [p.x, p.y, p.z].map(|c| w.mul(&Q::of(c)));
                [x, y, z, w]
            })
            .collect();
        let new = |old: &KnotVector, fine: &KnotVector| -> Vec<f64> {
            let mut out = fine.knots().to_vec();
            for k in old.knots() {
                out.remove(out.iter().position(|x| x == k).unwrap());
            }
            out
        };
        let (bu, bv) = (new(&ku, grid.knots_u()), new(&kv, grid.knots_v()));
        let (nu, nv) = (ku.control_count(), kv.control_count());
        let (net, knots_u) = refine_u(&net, (nu, nv), (ku.knots(), 2), &bu);
        let (nu, net) = (nu + bu.len(), transposed(&net, (nu + bu.len(), nv)));
        let (net, knots_v) = refine_u(&net, (nv, nu), (kv.knots(), 1), &bv);
        let net = transposed(&net, (nv + bv.len(), nu));
        assert_eq!(knots_u, grid.knots_u().knots());
        assert_eq!(knots_v, grid.knots_v().knots());
        assert_eq!(net.len(), grid.points().len());
        let misses = |pts: &[[geom_core::Interval; 3]], wts: &[geom_core::Interval]| {
            let mut missed = Vec::new();
            for (k, ((h, p), w)) in net.iter().zip(pts).zip(wts).enumerate() {
                if !h[3].within(w.lo(), w.hi()) {
                    missed.push(format!("weight {k}"));
                }
                for c in 0..3 {
                    if !h[c].div(&h[3]).within(p[c].lo(), p[c].hi()) {
                        missed.push(format!("point {k}.{c}"));
                    }
                }
            }
            missed
        };
        let missed = misses(&grid.points(), &grid.weights());
        assert!(
            missed.is_empty(),
            "the grid missed the exact net at {missed:?}"
        );
        // Contrast: the same refinement at `f64`, lifted thin.
        let lifted = wall
            .refine_knots_u(&bu)
            .unwrap()
            .refine_knots_v(&bv)
            .unwrap();
        let thin = |x: f64| geom_core::Interval::from_certified(x);
        let pts: Vec<_> = lifted
            .control()
            .iter()
            .map(|p| [p.x, p.y, p.z].map(thin))
            .collect();
        let wts: Vec<_> = lifted.weights().iter().map(|&w| thin(w)).collect();
        assert!(
            !misses(&pts, &wts).is_empty(),
            "the f64-refined net must miss the exact one somewhere, or this row cannot tell \
             the two apart"
        );
    }

    /// The exact controls of a polynomial B-spline's restriction to
    /// `[a, b]` inside one knot span: the blossoms `B(a^{p−m}, b^m)` by
    /// de Boor's recursion in exact rationals.
    fn exact_piece(knots: &[f64], p: usize, ctl: &[[f64; 3]], a: f64, b: f64) -> Vec<[Q; 3]> {
        let mid = 0.5 * (a + b);
        let j = (p..knots.len() - p - 1)
            .rfind(|&j| knots[j] <= mid)
            .unwrap();
        (0..=p)
            .map(|m| {
                let mut d: Vec<[Q; 3]> = (0..=p).map(|i| ctl[j - p + i].map(Q::of)).collect();
                for r in 1..=p {
                    let u = Q::of(if r <= p - m { a } else { b });
                    for i in (r..=p).rev() {
                        let lo = Q::of(knots[j - p + i]);
                        let hi = Q::of(knots[j + 1 + i - r]);
                        let alpha = u.sub(&lo).div(&hi.sub(&lo));
                        let beta = Q::of(1.0).sub(&alpha);
                        let prev = d[i - 1].clone();
                        d[i] = [0, 1, 2].map(|k| prev[k].mul(&beta).add(&d[i][k].mul(&alpha)));
                    }
                }
                d[p].clone()
            })
            .collect()
    }

    /// **The tube's piece encloses the true piece at the enclosure
    /// scalar** (`edge_piece`). A polynomial carrier with non-dyadic knots,
    /// controls and a non-unit constant weight, cut to a non-dyadic
    /// interval: at `Interval` every control of the piece contains the
    /// exact rational control of the true restriction, and the piece's
    /// weights are the carrier's weight exactly.
    #[test]
    fn the_tubes_piece_encloses_the_exact_restriction_at_interval() {
        use geom_core::Interval;
        use geom_core::test_support::RawEnds as _;
        let p = 2;
        let knots = vec![0.0, 0.0, 0.0, 0.3, 0.7, 1.0, 1.0, 1.0];
        let ctl = [
            [0.1, 0.2, 0.3],
            [1.1, 0.7, -0.3],
            [1.9, -0.6, 0.4],
            [2.7, 0.3, 1.3],
            [3.1, 1.7, 0.1],
        ];
        let w = 1.3;
        let carrier = NurbsCurve3::new(
            KnotVector::clamped(knots.clone(), p).unwrap(),
            ctl.iter().map(|c| Point3::new(c[0], c[1], c[2])).collect(),
            vec![w; ctl.len()],
        )
        .unwrap()
        .included::<geom_core::Interval>();
        let (a, b) = (0.1, 0.55);
        let piece = edge_piece(&carrier, a, b).unwrap();
        assert_eq!(piece.domain(), (a, b));
        assert!(
            piece
                .point_weights()
                .unwrap()
                .iter()
                .all(|&x| x.to_bits() == w.to_bits())
        );
        let exact: Vec<[Q; 3]> = exact_piece(&knots, p, &ctl, a, 0.3)
            .into_iter()
            .chain(exact_piece(&knots, p, &ctl, 0.3, b).into_iter().skip(1))
            .collect();
        let encloses = |c: &[Point3<Interval>]| {
            c.len() == exact.len()
                && c.iter().zip(&exact).all(|(got, want)| {
                    [got.x, got.y, got.z]
                        .iter()
                        .zip(want)
                        .all(|(g, q)| q.within(g.lo(), g.hi()))
                })
        };
        assert!(encloses(piece.control()), "{:?}", piece.control());
    }

    /// **A line against a plane is decided on its measured end value**
    /// ([`crate::within_band`]): a line on one plane whose far end strays `d`
    /// from a second plane certifies at `d = 0`, escalates on the
    /// measured value with `d` inside the ambiguity band
    /// ([`AnalyticRung3Refusal::Escalated`] on [`Rung3Limb::HullValue`]),
    /// and is a measured miss ([`AnalyticRung3Refusal::Limb`]) with `d`
    /// just past `Kε`. Red under a rule that reads the bound as the
    /// kernel's limit or the stall where an end is measured, or that
    /// decides on a ratio of the bound over the net's width.
    #[test]
    fn a_line_against_a_plane_is_decided_on_its_measured_end_value() {
        use geom::{Curve3, Surface};
        use geom_core::Interval;
        use geom_core::{Point3, Vec3};
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let lift = Interval::from_f64;
        let floor = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
        .fixture_at(geom_core::lift::Stated(&lift));
        let wall = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
        .fixture_at(geom_core::lift::Stated(&lift));
        let edge = |d: f64| {
            let line = Curve3::line(
                Point3::new(0.0, 0.0, 0.0),
                geom::stated_direction(Vec3::new(1.0, d, 0.0)),
            )
            .fixture_at(geom_core::lift::Stated(lift));
            analytic_edge_limbs(&line, (lift(0.0), lift(1.0)), &floor, &wall, band).map(|_| ())
        };
        assert_eq!(edge(0.0), Ok(()));
        assert!(
            matches!(
                edge(5e-9),
                Err(AnalyticRung3Refusal::Escalated {
                    operand: Some(geom::SurfaceKind::Plane),
                    limb: Rung3Limb::HullValue,
                    ..
                })
            ),
            "{:?}",
            edge(5e-9)
        );
        assert!(
            matches!(
                edge(1.0001e-8),
                Err(AnalyticRung3Refusal::Limb {
                    operand: geom::SurfaceKind::Plane,
                    ..
                })
            ),
            "{:?}",
            edge(1.0001e-8)
        );
    }

    /// **A line just past ε off its plane does not pass at `f64`**
    /// (the dual review's MAJOR on the line-against-a-plane rule). The
    /// plane through `(300.25, −700.5, 0)` with normal `(0.6, 0.8, 0)`,
    /// and a line in it, at both ends, `1.0736e-12` m off it in exact
    /// rational arithmetic on the stored `f64`s — past ε = 1e-12. Read
    /// in round-to-nearest `f64`, `(p − o)·n/|n|` at those ends comes to
    /// `9.663e-13`, inside the band, so an ends rule read at the scalar
    /// passed the edge; read through the data's certified brackets it
    /// cannot. The composite does not clear either (its bound encloses
    /// the true distance), so the ends rule is what decides. Red under an
    /// ends rule read in the scalar's own arithmetic at `f64`.
    #[test]
    fn a_line_just_past_epsilon_off_its_plane_does_not_pass_at_f64() {
        use geom::{Curve3, Surface};
        use geom_core::{Point3, Vec3};
        let band = geom_core::Band::new(1e-12, 1e-11).unwrap();
        let tilted = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(300.25, -700.5, 0.0),
                Vec3::new(0.6, 0.8, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ),
        };
        let floor = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        // The segment `(−8, 6, 0)` long from the stated start: on its
        // unit direction, `10` m.
        let line = Curve3::line(
            Point3::new(-402.5061327433079, -173.4329004425178, 0.0),
            geom::stated_direction(Vec3::new(-0.8, 0.6, 0.0)),
        );
        // The f64 reading the old rule took sits inside the band.
        for t in [0.0, 10.0] {
            let p = line.eval(t);
            let Surface::Plane { frame, .. } = tilted else {
                unreachable!()
            };
            let (origin, normal) = (frame.origin(), frame.axis());
            let read = (p - origin).dot(normal).abs() / normal.norm();
            assert!(
                read <= band.zero(),
                "the f64 reading at t = {t} is {read:e}"
            );
        }
        let at_f64 = analytic_edge_limbs(&line, (0.0, 10.0), &tilted, &floor, band);
        assert!(at_f64.is_err(), "f64: {at_f64:?}");
        let lift = geom_core::Interval::from_f64;
        let at_iv = analytic_edge_limbs(
            &line.fixture_at(geom_core::lift::Stated(lift)),
            (lift(0.0), lift(10.0)),
            &tilted.fixture_at(geom_core::lift::Stated(&lift)),
            &floor.fixture_at(geom_core::lift::Stated(&lift)),
            band,
        );
        assert!(at_iv.is_err(), "Interval: {at_iv:?}");
    }

    /// **An end whose enclosure's floor is just above ε escalates, and is
    /// never the kernel's limit** ([`crate::within_band`]; the band-edge class of
    /// `near_tangent_pierce_poses`' `EDGE_ON_FACES`). A unit line along
    /// `x` leaving the plane `y = 0` at its origin, `y₀ = ε + 2e-16` off
    /// it at its far end: that end's distance is `y₀` exactly in
    /// certification arithmetic, inside the ambiguity band `(ε, Kε]`,
    /// while the composite shows no floor past the zero band and its
    /// bound (`1.0000002e-9`) does not clear — the shape that read as
    /// the kernel's limit, with a net width of zero. The input is ambiguous at this
    /// tolerance, so limb 2 escalates on the measured value
    /// ([`Rung3Limb::HullValue`]) at `f64` and at `Interval`. Red under a
    /// rule that lets the composite's stall stand beside ends that
    /// measure past the zero band.
    #[test]
    fn an_end_measured_a_few_ulps_past_epsilon_escalates_and_is_never_the_limit() {
        use geom::{Curve3, Surface};
        use geom_core::{Point3, Vec3};
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let y0 = 1e-9 + 2e-16;
        assert!(y0 > band.zero());
        let wall = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let floor = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        };
        let line = Curve3::line(
            Point3::new(0.0, 0.0, 0.0),
            geom::stated_direction(Vec3::new(1.0, y0, 0.0)),
        );
        let escalates = |got: &Result<CarrierOff, AnalyticRung3Refusal>| {
            matches!(
                got,
                Err(AnalyticRung3Refusal::Escalated {
                    operand: Some(geom::SurfaceKind::Plane),
                    limb: Rung3Limb::HullValue,
                    ..
                })
            )
        };
        let at_f64 = analytic_edge_limbs(&line, (0.0, 1.0), &wall, &floor, band);
        assert!(escalates(&at_f64), "f64: {at_f64:?}");
        let lift = geom_core::Interval::from_f64;
        let at_iv = analytic_edge_limbs(
            &line.fixture_at(geom_core::lift::Stated(lift)),
            (lift(0.0), lift(1.0)),
            &wall.fixture_at(geom_core::lift::Stated(&lift)),
            &floor.fixture_at(geom_core::lift::Stated(&lift)),
            band,
        );
        assert!(escalates(&at_iv), "Interval: {at_iv:?}");
    }

    /// **An end whose enclosure reaches zero is only an upper bound, and
    /// the stall stands** ([`crate::within_band`]). A unit line along `x` whose
    /// height off the plane `y = 0` is held only to `[−2ε, 2ε]`: each
    /// end's distance encloses `[0, 2ε]`, which cannot exclude the line
    /// lying on the plane, so past the band it says nothing about the
    /// input and adds nothing to the composite's stall: limb 2 is
    /// undecided at this input ([`AnalyticRung3Refusal::Stalled`]), not
    /// the measured escalation. Red under an ends rule that escalates on
    /// an enclosure reaching zero.
    #[test]
    fn an_end_enclosure_reaching_zero_past_epsilon_reads_the_stall() {
        use geom::{Curve3, Surface};
        use geom_core::{Interval, Point3, Vec3};
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let lift = Interval::from_f64;
        let wall = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
        .fixture_at(geom_core::lift::Stated(&lift));
        let floor = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
        }
        .fixture_at(geom_core::lift::Stated(&lift));
        let line = Curve3::line(
            Point3::new(lift(0.0), Interval::from_bounds(-2e-9, 2e-9), lift(0.0)),
            geom_core::UnitVec3::exact_x(),
        );
        let got = analytic_edge_limbs(&line, (lift(0.0), lift(1.0)), &wall, &floor, band);
        assert!(
            matches!(
                got,
                Err(AnalyticRung3Refusal::Stalled {
                    operand: geom::SurfaceKind::Plane,
                    ..
                })
            ),
            "{got:?}"
        );
    }

    /// **Limb 2 over a parameter box, on its identity** (C2; fork row
    /// 204). Each row reads [`analytic_edge_limbs`] at `Sym<Interval>`
    /// over the box `a ∈ [0.5, 1.5]`, the parameter bracketed in the
    /// session as a drive mints it, and returns the limb's result with
    /// its decisions (limb 2's, `SectionLimbRead::HullSup` and
    /// `SectionLimbRead::HullValue`, and a line's ends',
    /// `WithinBandRead::LineEnd`) as the recorder saw them.
    fn over_the_box(
        edge: impl FnOnce(SymI) -> Result<(), AnalyticRung3Refusal>,
    ) -> (
        Result<(), AnalyticRung3Refusal>,
        Vec<geom_core::sym::revalue::Decision>,
    ) {
        let asked = [
            SectionLimbRead::HullSup.erased(),
            SectionLimbRead::HullValue.erased(),
            crate::WithinBandRead::LineEnd.erased(),
        ];
        decided_over_the_box(geom_core::sym::SymRules::shipped(), &asked, edge)
    }

    /// [`over_the_box`] under `rules`, with the decisions on `asked`.
    fn decided_over_the_box(
        rules: geom_core::sym::SymRules,
        asked: &[geom_core::decision::Predicate],
        edge: impl FnOnce(SymI) -> Result<(), AnalyticRung3Refusal>,
    ) -> (
        Result<(), AnalyticRung3Refusal>,
        Vec<geom_core::sym::revalue::Decision>,
    ) {
        use geom_core::sym::revalue::record;
        use geom_core::sym::with_session_rules;
        use geom_core::{Interval, ParamSymbol, Sym, SymBudget};
        let budget = SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let ((result, decisions), _) = with_session_rules(budget, rules, || {
            let a = Sym::param_over(
                ParamSymbol::new(1),
                Interval::from_bounds(0.5, 1.5),
                0.5,
                1.5,
            );
            record(|| edge(a))
        });
        let decided = decisions
            .into_iter()
            .filter(|d| asked.contains(&d.predicate))
            .collect();
        (result, decided)
    }

    type SymI = geom_core::Sym<geom_core::Interval>;

    fn lit(x: f64) -> SymI {
        <SymI as geom_core::Real>::from_f64(x)
    }

    fn point(x: f64, y: f64, z: SymI) -> geom_core::Point3<SymI> {
        geom_core::Point3::new(lit(x), lit(y), z)
    }

    fn direction(x: f64, y: f64, z: f64) -> geom_core::Vec3<SymI> {
        geom_core::Vec3::new(lit(x), lit(y), lit(z))
    }

    /// The wall `y = 0`, the second operand of every row: each carrier
    /// lies on it.
    fn wall() -> geom::Surface<SymI> {
        geom::Surface::Plane {
            frame: geom::Frame::new(
                point(0.0, 0.0, lit(0.0)),
                direction(0.0, 1.0, 0.0),
                direction(1.0, 0.0, 0.0),
            ),
        }
    }

    /// **A line derived from the parameter, on a plane derived from the
    /// same parameter, certifies the whole macroscopic box in one leaf**:
    /// the carrier and the floor both sit at height `a` for `a` over a
    /// metre, and the composite, reading each over the box, puts the
    /// line about a metre off its floor — the enclosure does not clear,
    /// so the numeric channel cannot decide it. The height of each end
    /// over the floor, `a − a`, is the zero form, so both ends decide
    /// `Zero` against each operand, the symbolic tier's, and nothing
    /// else is asked. Red where the ends are lifted out of the scalar
    /// before deciding.
    #[test]
    fn a_parameter_derived_line_on_its_plane_certifies_the_box_in_one_leaf() {
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let (result, limb2) = over_the_box(|a| {
            let floor = geom::Surface::Plane {
                frame: geom::Frame::new(
                    point(0.0, 0.0, a),
                    direction(0.0, 0.0, 1.0),
                    direction(1.0, 0.0, 0.0),
                ),
            };
            let line = geom::Curve3::line(
                point(0.0, 0.0, a),
                geom_core::UnitVec3::along(direction(1.0, 0.0, 0.0)),
            );
            analytic_edge_limbs(&line, (lit(0.0), lit(1.0)), &floor, &wall(), band).map(|_| ())
        });
        assert_eq!(result, Ok(()));
        assert_eq!(
            limb2
                .iter()
                .map(|d| (d.predicate, d.sign, d.proven))
                .collect::<Vec<_>>(),
            vec![
                (
                    crate::WithinBandRead::LineEnd.erased(),
                    Some(Sign::Zero),
                    true
                );
                4
            ],
            "one decision per end and operand, each a theorem"
        );
    }

    /// The same over a curved carrier, where no end rule applies: a
    /// circle of radius `a` about the axis of a cylinder of radius `a`
    /// certifies the box, by one of two readings. The closed form ahead
    /// of limb 2 asks for the residual's constant, `a` in two spellings
    /// one less the other, under a bound on the frame's rounding, so no
    /// identity is asked of it. The read door finds it zero over the whole
    /// box ([`crate::WithinBandRead::Constant`], a measured zero). With the door
    /// shut it is left undecided, and limb 2 answers on the residual
    /// `(ρ² − a²)/2a`, which is `a²(cos² t + sin² t) − a²` over `2a` — the
    /// zero form, a theorem.
    #[test]
    fn a_parameter_derived_circle_on_its_cylinder_certifies_the_box_in_one_leaf() {
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let edge = |a: SymI| {
            let wall = geom::Surface::Cylinder {
                frame: geom::Frame::new(
                    point(0.0, 0.0, lit(0.0)),
                    direction(0.0, 0.0, 1.0),
                    direction(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(a, geom_core::Tol::witness()),
            };
            let floor = geom::Surface::Plane {
                frame: geom::Frame::new(
                    point(0.0, 0.0, lit(0.0)),
                    direction(0.0, 0.0, 1.0),
                    direction(1.0, 0.0, 0.0),
                ),
            };
            let rim = geom::Curve3::circle(
                point(0.0, 0.0, lit(0.0)),
                direction(0.0, 0.0, 1.0),
                geom_core::Size::fixture(a),
                direction(1.0, 0.0, 0.0),
            );
            analytic_edge_limbs(&rim, (lit(0.0), lit(1.0)), &wall, &floor, band).map(|_| ())
        };
        let limb2 = SectionLimbRead::HullSup.erased();
        let constant = crate::WithinBandRead::Constant.erased();
        for read_door in [false, true] {
            let rules = geom_core::sym::SymRules {
                read_door,
                ..geom_core::sym::SymRules::shipped()
            };
            let (result, decided) = decided_over_the_box(rules, &[limb2, constant], edge);
            assert_eq!(result, Ok(()), "the door open: {read_door}");
            let theorem = decided.iter().any(|d| d.predicate == limb2 && d.proven);
            let measured = decided
                .iter()
                .any(|d| d.predicate == constant && d.sign == Some(Sign::Zero) && !d.proven);
            assert_eq!(
                (theorem, measured),
                (!read_door, read_door),
                "the door open: {read_door}: {decided:?}"
            );
        }
    }

    /// **The control: a coincidence at the nominal is not an identity.**
    /// The line sits at height `a` and its floor at height `1`, so the
    /// two meet only at the box's nominal `a = 1`. The residual is
    /// `a − 1`, not the zero form, so nothing is proved; the enclosure
    /// over the box does not clear, and the ends, measured over the box,
    /// enclose `[0, 0.5]` — reaching zero, only an upper bound — so they
    /// add nothing and limb 2 is undecided over the box
    /// ([`AnalyticRung3Refusal::Stalled`]), the classifier's terminal bit
    /// false — a smaller box is the remedy — and claims no kernel limit.
    #[test]
    fn a_coincidence_at_the_nominal_only_does_not_certify_the_box() {
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let (result, limb2) = over_the_box(|a| {
            let floor = geom::Surface::Plane {
                frame: geom::Frame::new(
                    point(0.0, 0.0, lit(1.0)),
                    direction(0.0, 0.0, 1.0),
                    direction(1.0, 0.0, 0.0),
                ),
            };
            let line = geom::Curve3::line(
                point(0.0, 0.0, a),
                geom_core::UnitVec3::along(direction(1.0, 0.0, 0.0)),
            );
            analytic_edge_limbs(&line, (lit(0.0), lit(1.0)), &floor, &wall(), band).map(|_| ())
        });
        let Err(AnalyticRung3Refusal::Stalled {
            operand: geom::SurfaceKind::Plane,
            cause,
        }) = &result
        else {
            panic!("a coincidence at the nominal is undecided over the box: {result:?}");
        };
        assert!(!cause.terminal_sliver, "{cause:?}");
        assert!(
            limb2.iter().all(|d| !d.proven),
            "nothing is proved: {limb2:?}"
        );
    }

    /// **A line two planes cut is shown in both over a box, and the box
    /// records what `f64` does.** A face through three points of full
    /// mantissas, cut by a plane the box slides: the line runs along the two
    /// normals' cross from where the cut meets the face's first edge. Its
    /// height over either plane is as wide as the box in numbers, and at a
    /// free parameter it freezes as an expression; at each end it is the zero
    /// form ([`crate::within_band`]'s first stage). Red with a line left to
    /// the enclosure.
    #[test]
    fn a_line_two_planes_cut_is_shown_in_both_over_a_box() {
        // One body at both scalars, and no bound of its own to name them by.
        macro_rules! certified {
            ($scalar:ty, $a:expr) => {{
                let at = |[x, y, z]: [f64; 3]| {
                    geom_core::Point3::new(x, y, z).map(<$scalar as geom_core::Real>::from_f64)
                };
                let corners = [
                    [
                        0.123_456_789_012_345_67,
                        0.765_432_109_876_543_2,
                        0.314_159_265_358_979_3,
                    ],
                    [
                        0.271_828_182_845_904_5,
                        0.577_215_664_901_532_9,
                        1.693_147_180_559_945_3,
                    ],
                    [
                        1.442_249_570_307_408,
                        0.932_050_807_568_877_2,
                        0.236_067_977_499_789_7,
                    ],
                ]
                .map(at);
                let sides = [corners[1] - corners[0], corners[2] - corners[0]];
                let face = geom_core::UnitVec3::along(sides[0].cross(sides[1]));
                let lean = at([
                    0.324_717_957_244_746,
                    0.259_921_049_894_873_2,
                    0.902_585_092_994_045_7,
                ]);
                let cut = geom_core::UnitVec3::along(lean - geom_core::Point3::origin());
                let through = corners[0] + geom_core::Vec3::unit_z() * $a;
                let [near, far] = [0, 1].map(|i| (corners[i] - through).dot(cut.get()));
                let start = corners[0] + sides[0] * (near / (near - far));
                let along = geom_core::UnitVec3::along(face.get().cross(cut.get()));
                let planes =
                    [(corners[0], face), (through, cut)].map(|(o, n)| geom::Surface::Plane {
                        frame: geom::Frame::new(o, n.get(), along.get()),
                    });
                let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
                let log = geom_core::k_stats::Bracket::open();
                let run = (
                    <$scalar as geom_core::Real>::zero(),
                    <$scalar as geom_core::Real>::from_f64(2.0),
                );
                let line = geom::Curve3::line(start, along);
                let result =
                    analytic_edge_limbs(&line, run, &planes[0], &planes[1], band).map(|_| ());
                let log = log.finish();
                assert_eq!(log.escalations.is_empty(), result.is_ok());
                let log = log.verdicts.iter().map(|v| (v.predicate, v.sign));
                (result, log.collect())
            }};
        }
        let mut boxed = None;
        let (result, _) = over_the_box(|a| {
            let (result, log): (_, Vec<_>) = certified!(SymI, a);
            boxed = Some(log);
            result
        });
        assert_eq!(result, Ok(()));
        let point: (_, Vec<_>) = certified!(f64, 1.0);
        assert_eq!(
            point,
            (
                Ok(()),
                vec![(crate::WithinBandRead::Within.erased(), Sign::Zero); 2]
            )
        );
        assert_eq!(boxed, Some(point.1), "one record");
    }

    /// **Both ends of a line are asked.** The line crosses the plane at its
    /// origin at every member of the box, where its height is wide only as
    /// numbers, and leaves it by `1e-10` a metre: over 9 m it lies in the
    /// plane, and at 11 m it is `1.1e-9` off at every member, in the band's
    /// gap, whichever end that is. Red with either end left out, or with
    /// the gap asked of the wide number ([`crate::within_band`]).
    #[test]
    fn a_line_leaving_its_plane_slowly_is_read_at_both_ends() {
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let along = |slope: f64, (from, to): (f64, f64)| {
            let (result, _) = over_the_box(|a| {
                let plane = geom::Surface::Plane {
                    frame: geom::Frame::new(
                        point(0.0, 0.0, lit(0.0)),
                        direction(0.6, -0.8, 0.0),
                        direction(0.0, 0.0, 1.0),
                    ),
                };
                let start = geom_core::Point3::new(lit(0.8) * a, lit(0.6) * a, lit(0.0));
                let dir = direction(0.8 + 0.6 * slope, 0.6 - 0.8 * slope, 0.0);
                let line = geom::Curve3::line(start, geom_core::UnitVec3::along(dir));
                analytic_edge_limbs(&line, (lit(from), lit(to)), &plane, &plane, band).map(|_| ())
            });
            result
        };
        assert_eq!(along(0.0, (0.0, 50.0)), Ok(()));
        assert_eq!(along(1e-10, (0.0, 9.0)), Ok(()));
        for run in [(0.0, 11.0), (-11.0, 0.0)] {
            let far = along(1e-10, run);
            let Err(AnalyticRung3Refusal::Escalated {
                limb: Rung3Limb::HullValue,
                cause,
                ..
            }) = far
            else {
                panic!("{far:?}");
            };
            assert!(cause.terminal_sliver, "{cause:?}");
        }
    }

    /// **The stall, where nothing is measured** (C2's enclosure arm): a
    /// unit circle at height `a` against the floor at height `1`, which
    /// it meets only at the box's nominal. No ends rule reads a circle,
    /// and the composite's floor over the box reaches zero, so nothing
    /// measured lies outside the zero band: limb 2 is undecided over the
    /// box ([`AnalyticRung3Refusal::Stalled`]), the classifier's terminal
    /// bit false, and claims no kernel limit.
    #[test]
    fn a_circle_meeting_its_plane_at_the_nominal_only_stalls_over_the_box() {
        let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
        let (result, limb2) = over_the_box(|a| {
            let floor = geom::Surface::Plane {
                frame: geom::Frame::new(
                    point(0.0, 0.0, lit(1.0)),
                    direction(0.0, 0.0, 1.0),
                    direction(1.0, 0.0, 0.0),
                ),
            };
            let rim = geom::Curve3::circle(
                point(0.0, 0.0, a),
                direction(0.0, 0.0, 1.0),
                geom_core::Size::fixture(lit(1.0)),
                direction(1.0, 0.0, 0.0),
            );
            analytic_edge_limbs(&rim, (lit(0.0), lit(1.0)), &floor, &wall(), band).map(|_| ())
        });
        let Err(AnalyticRung3Refusal::Stalled {
            operand: geom::SurfaceKind::Plane,
            cause,
        }) = &result
        else {
            panic!("a circle meeting its plane at the nominal stalls over the box: {result:?}");
        };
        assert!(!cause.terminal_sliver, "{cause:?}");
        assert!(
            limb2.iter().all(|d| !d.proven),
            "nothing is proved: {limb2:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod net_entry_rows;

/// **A stated arc rim read in band of its wall is no definite refusal**
/// (`exact_arc_rim`): the row's certificate refuses the rim, and the
/// carrier's incidence read ends that refusal in band
/// (`IncidenceRead::Undecided`), which the lane takes as `InBand`. So a
/// fitted path that then refuses definitely refuses as itself, never as an
/// `ArcRimRefusal` whose words read the rim off its wall.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod in_band_rim_rows {
    use super::{ExactRim, PlaneNurbsRefusal, after_exact, exact_arc_rim, pick_arc_rim};
    use crate::pcurve_cache::spline_door_rows::{band, in_band, ring};
    use crate::ssi::SsiLimb;
    use geom::Curve3;
    use geom_core::{MarginDiag, Point3, Vec3};

    /// The circle about the ring's axis at `z = 0`, radius `r`, over the
    /// wall's turn: on its `v = 0` row at `r = 1`.
    fn rim(r: f64) -> Curve3<f64> {
        Curve3::circle(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            geom_core::Size::fixture(r),
            Vec3::new(1.0, 0.0, 0.0),
        )
    }

    #[test]
    fn a_stated_rim_in_band_of_its_wall_is_in_band() {
        let (wall, turn) = (ring::<f64>(), 1.2);
        let image = pick_arc_rim(&rim(1.0), (0.0, turn), &wall, band())
            .expect("the pick decides")
            .expect("the row holds the rim on the wall");
        let near = rim(1.0 + in_band());
        let exact = exact_arc_rim(&near, (0.0, turn), &wall, Some(&image), band());
        assert!(
            matches!(exact, ExactRim::InBand),
            "the rim in band of its wall reads in band"
        );
        let fitted = PlaneNurbsRefusal::Limb {
            limb: SsiLimb::HullSupChart,
            margin: MarginDiag::value(4.6e-4),
        };
        let got = after_exact(fitted, exact.refused());
        assert!(
            matches!(
                got,
                PlaneNurbsRefusal::Limb {
                    limb: SsiLimb::HullSupChart,
                    ..
                }
            ),
            "a definite fitted refusal after an in-band read stands as itself: {got:?}"
        );
        assert!(
            !got.to_string().contains("off its wall"),
            "nothing reads the rim off its wall: {got}"
        );
    }
}
