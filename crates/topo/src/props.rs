//! Mass properties over the **exact** B-rep (M2 PR 7): volume and
//! surface area assembled from `geom-brep`'s closed-form per-face
//! contributions ([`geom_brep::props`] — divergence-theorem flux split
//! against per-surface anchors; Mäntylä §13.3 generalized off the
//! polyhedral case) — at two granularities over ONE per-face walk:
//! whole-body ([`mass_properties`]) and per-shell
//! ([`classify_shells`], which also decides each shell's outer/void
//! role from its volume's sign).
//!
//! This is the exact-geometry counterpart of the mesh oracle
//! (`mesh::validate::signed_volume`): no tessellation and no sampling.
//! A face with a closed form contributes that form over the stored
//! analytic data, scalar-generic over [`Decide`] so the same formulas
//! instantiate at `f64` (a value) and at the certified interval scalar
//! (an enclosure that **is** the certified bound, Q1); a curved-CUT or
//! described-spline face has no closed form and contributes
//! `geom-brep`'s certified QUADRATURE enclosure instead (M5 PR 11),
//! which is bounded and typed rather than sampled and is why the pads
//! below exist.
//! The coned-polyhedron fan over boundary vertices (Mäntylä's
//! `svolume`) is deliberately absent: on curved faces its magnitude is
//! wrong (it measures the cone over the boundary, not the face — the
//! M2 PR 5 review's finding); the divergence formulation here is exact
//! for the whole M2 face inventory.
//!
//! Layering: `geom-brep` owns the key-free per-face math; this module
//! walks the body's arenas (face → loops → half-edge cycles), flattens
//! each loop into [`geom_brep::LoopEdge`]s, and sums. The tier-3
//! validator's two check-7 derivations consume that walk without any
//! new inter-crate dependency: every check-7 door decides through
//! [`role_walk_set`], the measurement door's sign walk ([`measure_to`]),
//! stopped at the round the validator's own decision is complete, and
//! hands back the [`SignCertificate`] a caller continues to the number.
//!
//! The file is also the per-scalar POLICY home: [`AtRestPolicy`], which
//! says for each scalar which at-rest gates it runs and which injected
//! doors it holds, beside the values of some of those doors
//! ([`QuadLane`], [`ShellDoor`], [`DraftDoor`], [`ReleaseDoor`]).

use core::fmt;

use geom::Surface;
use geom_brep::props::quad::{
    CellRounds, CellsRun, FaceArea, HeldFace, LaneEnd, LaneRun, LaneStop, RoundWindow,
};
use geom_brep::props::{
    CarrierId, FaceContribution, LoopEdge, PropsError, curved_face_holding, planar_face,
};
use geom_brep::recourse::{Classified, RefusedArm, RefusedSide, SizedDecision, SizedPass};
use geom_core::interval::{self, Interval, certified_hi, certified_lo};
use geom_core::k_stats::Detached;
use geom_core::{
    Band, BandError, Bounds, Decide, Decided, Ends, Indeterminate, Margin, MarginDiag, Point3,
    Real, Sign, Tol, WorkAllowance,
};
use quantity::Length;
use slotmap::Key;

use crate::ContactRecords;
use crate::body::Body;
use crate::draft::{Draft, DraftError, Drafted};
use crate::entity::{FaceKey, HalfEdgeKey, LoopBoundary, ShellKey, SolidKey, VertexKey};
use crate::live::{AreaLoops, AreaMiss, CycleLoop, FaceView};
use crate::shell::{Opening, ShellError, Shelled};
use crate::validate::ValidationError;

/// A volume and the surface area beside it: of a walk's closed-form faces,
/// at the scalar, or of its quadrature faces, as enclosures.
#[derive(Clone, Copy, Debug)]
pub struct Mass<T> {
    /// The signed volume by the divergence theorem (m³).
    pub volume: T,
    /// The surface area, a sum of unsigned face areas (m²).
    pub surface_area: T,
}

/// Exact-B-rep integral properties of a body: the sum of its solids' own
/// (DESIGN `[topology.amounts]`), so material or a wall that two solids
/// share counts in both. The measure of the merged material is the union's.
///
/// **A volume is a sum beside an enclosure.** A face with a closed form
/// contributes it, evaluated at the scalar, to [`Self::closed`], which
/// keeps its tangent and its expression; a face without one contributes a
/// certified quadrature enclosure to [`Self::quadrature`]. A bound never
/// becomes a `T` (`crates/geom-core/README.md`, DL5.2), so the two meet
/// only in a decision ([`Round::certify`], a claim's) or in a report: the
/// four `f64` fields, and [`Self::enclosure`].
///
/// **No quadrature means every face took a closed form**, not that the value
/// is exact. The value carries
/// its closed forms' rounding and its sum's, which no pad states: a few
/// ulps of the faces' flux terms where each face is read about its own
/// geometry, and more where a face's closed form is levered by a carrier
/// stored far from it
/// (`work/nearpoint/a-planar-face-sums-its-area-about-a-far-carrier-origin`),
/// however small the body.
///
/// **The rule for a reader:** at a scalar that rounds, a decision on a
/// closed sum re-derives it (`certify_role`: the body's interval
/// re-derivation), or decides on an enclosure of it. At a scalar whose
/// sums are enclosures the value is itself an enclosure, and is read as
/// one ([`Round::certify`]).
#[derive(Clone, Copy, Debug)]
pub struct MassProperties<T: Real> {
    /// The closed-form faces' sum, at the scalar. With no quadrature face
    /// it is the whole volume and area: positive for a correctly oriented
    /// (outward-normal) closed body; a definitely negative volume is
    /// orientation corruption (the tier-3 +V invariant).
    pub closed: Mass<T>,
    /// The quadrature faces' certified enclosures summed; `None` where
    /// every face took a closed form. Always `None` at a dual, which has no
    /// quadrature lane ([`AtRestPolicy::quad_lane`]): a spheroid's face is
    /// in [`Self::closed`] there, by its edges' own rule, and any other that
    /// needs one refuses, so no volume leaves it out.
    pub quadrature: Option<Mass<Interval>>,
    /// The signed volume as a number to report (m³): each face's value,
    /// or its enclosure's midpoint, summed in the walk's order. `NaN`
    /// where an enclosure is refused.
    pub volume: f64,
    /// The total surface area as a number to report (m²), as `volume`.
    pub surface_area: f64,
    /// Half-width of the quadrature's volume bracket about `volume` (m³):
    /// the summed half-widths of the certified quadrature enclosures;
    /// `0.0` when every face took a closed form, which states nothing of
    /// the value's rounding (the type's docs), nor of a closed sum's own
    /// width at a scalar whose sums are enclosures.
    pub volume_pad: f64,
    /// Half-width of the quadrature's area bracket (m²), as `volume_pad`.
    pub area_pad: f64,
}

impl<T: AtRestPolicy> MassProperties<T> {
    /// The volume's bracket: the closed sum's own reading and the
    /// quadrature's enclosure, added outward. What a reader wanting two
    /// ends asks: [`Self::volume`] with its pad leaves out the closed
    /// sum's own width.
    #[must_use]
    pub fn volume_bracket(&self) -> Interval {
        beside(
            T::reported(self.closed.volume),
            self.quadrature.map(|q| q.volume),
        )
    }

    /// The area's bracket, as [`Self::volume_bracket`].
    #[must_use]
    pub fn area_bracket(&self) -> Interval {
        beside(
            T::reported(self.closed.surface_area),
            self.quadrature.map(|q| q.surface_area),
        )
    }

    /// This certificate's volume BRACKET, and the surface area beside it
    /// ([`VolumeEnclosure`]), for a report. What the ends are worth depends
    /// on the scalar's sums.
    ///
    /// - **At a scalar whose sums are enclosures** (`Interval`,
    ///   `Sym<Interval>`), the fold (`fold_runs`) is interval arithmetic:
    ///   the ends are a certified enclosure of the faces' sum.
    /// - **At a scalar that rounds** (`f64`), the closed sum is the faces'
    ///   flux terms summed round to nearest, so off by up to
    ///   `≈ (n − 1)·u·Σ_f |flux_f| / 3` over `n` faces. That scales with
    ///   the terms, not with `|volume|`: a body at distance `D` from the
    ///   origin has `Σ_f |flux_f| ≈ D·A`, so its fold error is
    ///   `≈ n·u·D·A/3` however small its volume: it outgrows a volume
    ///   `V`, and can turn its sign, at `D ≈ 3·V / (n·u·A)`. The
    ///   enclosure covers the quadrature, not the fold, so **no certified
    ///   sign reads these ends there**: check 7 reads the round re-derived
    ///   in interval arithmetic about a corner of the body (`rederive`),
    ///   whose terms are the body's own size wherever it sits.
    /// - **At a dual**, whose lane holds no values, the ends are the
    ///   closed sum's base value; no sign reads them
    ///   ([`roles_at_base`]).
    #[must_use]
    pub fn enclosure(&self) -> VolumeEnclosure {
        VolumeEnclosure {
            volume: self.volume_bracket().ends(),
            surface_area: self.surface_area,
        }
    }
}

/// A closed sum's bracket and the quadrature's enclosure beside it, added.
/// With no quadrature it is the sum's own, unrounded.
fn beside(closed: Interval, quadrature: Option<Interval>) -> Interval {
    quadrature.map_or(closed, |q| closed + q)
}

/// **A volume BRACKET, and the surface area beside it** — what a
/// certified quadrature is entitled to say of a volume, as a report.
///
/// There is no one volume here, deliberately (D9 row 0): a quadrature
/// stopped early has an enclosure and no number, and a type that
/// offered one would be offering an arbitrary point of it. A decision
/// reads [`MassProperties::closed`] beside [`MassProperties::quadrature`],
/// and never these ends.
#[derive(Clone, Copy, Debug)]
pub struct VolumeEnclosure {
    /// The volume's ends (m³), or `None` where its enclosure is refused:
    /// the refusal is in an interval's decoration, and a refused
    /// interval's two ends are ordinary numbers.
    pub volume: Option<Ends>,
    /// The surface area as a number to report
    /// ([`MassProperties::surface_area`]).
    pub surface_area: f64,
}

/// The two states flattening one loop into [`LoopEdge`]s can reach —
/// [`loop_edges`]' own error, absorbed into [`MassPropsError`] by
/// `From` on this crate's path and matched exactly by `cover`'s
/// torn-loop reader.
#[derive(Clone, Debug, PartialEq)]
pub enum LoopEdgesError {
    /// A key the flattening reads past the loop's proven walk fails to
    /// resolve (an edge's curve, a half-edge's mate) — corruption the
    /// structural validators own the diagnosis of; this is the
    /// fail-loud surface.
    Corrupt {
        /// What failed to resolve (static description).
        what: &'static str,
    },
    /// An edge has no carrier (by type, [`crate::NoCarrier`]): the
    /// body is mid-surgery.
    NoCarrierEdge {
        /// The scaffolding edge.
        edge: crate::entity::EdgeKey,
    },
}

impl From<LoopEdgesError> for MassPropsError {
    fn from(e: LoopEdgesError) -> Self {
        match e {
            LoopEdgesError::Corrupt { what } => MassPropsError::Corrupt { what },
            LoopEdgesError::NoCarrierEdge { edge } => MassPropsError::NoCarrierEdge { edge },
        }
    }
}

/// Typed failure of [`mass_properties`] (closed enum, D4 ¶3).
#[derive(Clone, Debug, PartialEq)]
// The variant roster the sample-coverage row reads (test builds only).
#[cfg_attr(
    test,
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(MassPropsErrorKind), vis(pub(crate)), derive(strum::EnumIter))
)]
pub enum MassPropsError {
    /// The run's tolerance cannot form a band.
    Band {
        /// The band construction failure.
        error: BandError,
    },
    /// A face's closed form failed: boundary outside the M2
    /// iso-rectangle inventory, a definite consistency failure, or an
    /// escalated classification.
    Face {
        /// The offending face.
        face: FaceKey,
        /// The per-face failure.
        source: PropsError,
    },
    /// A spindle's sheet carries interior rings, and no volume lane reads
    /// a ring there. Every other curved chart's lanes read every loop: a
    /// cone's, a cylinder's, a sphere's and a torus's closed forms and
    /// quadrature (`geom_brep::props::curved_face_loops`,
    /// `geom_brep::props::quad::rotational_cut_face_rounds`), and a spline
    /// face's trimmed lane
    /// (`geom_brep::props::quad::trimmed_patch_face_rounds`). A boolean
    /// pierce leaves a ring in the wall it pierces.
    RingOnCurvedFace {
        /// The offending face.
        face: FaceKey,
    },
    /// A loop is empty or a referenced key fails to resolve —
    /// tier-1/tier-2 scaffolding or corruption; the structural
    /// validators own the diagnosis, this is the fail-loud surface.
    Corrupt {
        /// What failed to resolve (static description).
        what: &'static str,
    },
    /// A face's outer loop is one point, or a loop of it is not drawn
    /// yet: the face has no outline, so no region to measure ([`crate::NoOutline`]).
    NoOutline(crate::NoOutline),
    /// The body's copy at its base scalar, which a dual reads a volume's
    /// sign on, is refused ([`roles_at_base`]): at a dual no
    /// copy is no role.
    BaseUncopied {
        /// Why the base refused the copy.
        source: Box<crate::copy_out::CopyOutError>,
    },
    /// An edge has no carrier (by type — see
    /// `crate::null`): the body is mid-surgery, and mass properties are
    /// defined on at-rest bodies only (tier 2 refuses null entities).
    NoCarrierEdge {
        /// The scaffolding edge.
        edge: crate::entity::EdgeKey,
    },
    /// A face has no surface yet ([`crate::SurfaceMiss::Pending`]): the
    /// body is mid-construction, and mass properties are defined on
    /// at-rest bodies only (tier 3 refuses a pending face).
    PendingFace {
        /// The pending face.
        face: FaceKey,
    },
    /// The caller's [`Settle::Resolution`] is finer than ε: the model
    /// defines its measures only to ε of boundary displacement, so no
    /// finer resolution is offered.
    ResolutionFinerThanEps {
        /// The resolution asked for (m).
        resolution: f64,
        /// The run's ε (m).
        eps: f64,
    },
    /// The caller's [`Budget`] is not finite or is less than one reading:
    /// the reading is the budget's unit, and a measurement reads its
    /// surface before it refines anything.
    Budget {
        /// The multiple of the reading asked for.
        readings: f64,
    },
    /// The caller's [`Settle::Contains`] has its least volume above its
    /// greatest: the claim names no volume, so there is nothing to decide.
    EmptyContains,
    /// The caller's [`Settle::AtMost`] or [`Settle::AtLeast`] states a
    /// tolerance that is not certainly zero or more: how far past its
    /// bound a volume may be is no less than no way past it.
    NegativeTolerance {
        /// The tolerance stated, as its sign was read.
        tolerance: MarginDiag,
    },
    /// A deciding predicate's margin was poisoned: no enclosure decides
    /// it.
    Poisoned {
        /// The poisoned decision.
        cause: Indeterminate,
    },
    /// **The model does not determine the answer** (`[tolerance.measure]`):
    /// of the bodies that a move of this one's boundary points by less than
    /// ε would make, the claim holds of some and fails of others, and no
    /// narrower enclosure of this one's volume would change that. What
    /// would is a coarser claim, a finer ε or another part.
    Undetermined {
        /// The volume's outward bracket `(lo, hi)` (m³) where the walk
        /// stopped.
        volume: (f64, f64),
        /// The most that a move of the boundary's points by less than ε
        /// changes the volume by (m³), from above.
        change: f64,
        /// What the claim would hold at: its least tolerance, or its
        /// narrowest range.
        holds_at: HoldsAt,
        /// An ε (m) that decides the claim as it is stated, whichever way,
        /// where one a run admits is known to: the volume then lies off the
        /// claim's bound by more than a move of that size changes.
        eps: Option<f64>,
    },
    /// **A deciding predicate still undecided where the question can
    /// refine no further** (`[tolerance.measure]`: the one quadrature
    /// refusal): its budget ran out, or refinement stopped paying on
    /// every face, and the enclosure still straddles the predicate's
    /// threshold. A [`Settle::Resolution`] left unmet is no refusal; it
    /// is the bracket, with its stop.
    Undecided {
        /// The volume's outward bracket `(lo, hi)` (m³) where the walk
        /// stopped: the true volume lies between them. It is
        /// `SignCertificate::outward_volume`, the one check 7's
        /// unresolved sign reports too — the faces' interval
        /// re-derivation, falling back to the walk's own enclosure stepped
        /// outward where no lane re-derives it.
        volume: (f64, f64),
        /// Why the question could refine no further: [`Stop::Wall`] or
        /// [`Stop::Floor`].
        stop: Stop,
    },
}

impl MassPropsError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Band { error } => {
                write!(f, "the volume and surface area cannot be computed: {error}")
            }
            Self::Face { source, .. } => write!(
                f,
                "a face's share of the volume and surface area cannot be computed: {}",
                // reads-at: at_rest — a face's share of mass properties is read at rest at every
                // run door
                geom_brep::recourse::read_at(source, geom_brep::recourse::at_rest(at))
            ),
            Self::RingOnCurvedFace { .. } => write!(
                f,
                "the kernel cannot yet measure the volume of a face with a hole on a torus \
                 that crosses itself. Recourse: move the cut so it crosses the face's edge rather than \
                 closing inside it"
            ),
            Self::Corrupt { what } => write!(
                f,
                "the body's structure is incomplete ({what}){}",
                geom_brep::recourse::defect_after(
                    // reads-at: at_rest — a stored body is at rest at every run door
                    geom_brep::recourse::at_rest(at)
                )
            ),
            Self::BaseUncopied { source } => {
                use crate::copy_out::CopyOutError as E;
                use geom_brep::recourse::{at_rest, read_at};
                let head = "a dual reads a volume's sign at its base scalar, on the body copied \
                            out, and the base refused the copy";
                match &**source {
                    E::Edge { error, .. } => {
                        write!(f, "{head}: an edge: {}", read_at(error, at_rest(at)))
                    }
                    E::Row { error, .. } => {
                        write!(f, "{head}: a chart row: {}", read_at(error, at_rest(at)))
                    }
                    E::Approx { error, .. } => write!(
                        f,
                        "{head}: an approximating surface: {}",
                        read_at(error, at_rest(at))
                    ),
                    E::Screw { error, .. } => write!(f, "{head}: a screw's wall: {error}"),
                    E::ApproxUnfitted { of, .. } => write!(
                        f,
                        "{head}: {}. {}",
                        match of {
                            geom::DescribedKind::Offset =>
                                "an approximating surface the base fits no offset of",
                            geom::DescribedKind::Screw =>
                                "a screw's wall, which the base does not certify",
                            geom::DescribedKind::Blend =>
                                "a blend's surface, which the base does not certify",
                        },
                        geom_core::NOT_YET_ENDING
                    ),
                    E::Band(error) => write!(f, "{head}: {error}"),
                    E::OrphanCurve { .. } => write!(
                        f,
                        "{head}: a curve no edge names{}",
                        geom_brep::recourse::defect_after(
                            // reads-at: at_rest — a stored body is at rest at every run door
                            geom_brep::recourse::at_rest(at)
                        )
                    ),
                    E::RowCarrier { error, .. } => write!(
                        f,
                        "{head}: a chart row's edge holds no carrier: {}",
                        read_at(error, at_rest(at))
                    ),
                    E::RowOnPendingFace { .. } => write!(
                        f,
                        "{head}: a chart row on a face that has no surface yet. {}",
                        crate::pcurves::PENDING_SURFACE_RECOURSE
                    ),
                }
            }
            Self::NoOutline(_) => write!(
                f,
                "a face's outline is a single point or not drawn yet, so the face \
                 bounds no region to measure{}",
                geom_brep::recourse::defect_after(
                    // reads-at: at_rest — a stored body is at rest at every run door
                    geom_brep::recourse::at_rest(at)
                )
            ),
            Self::NoCarrierEdge { .. } => write!(
                f,
                "an edge is a placeholder a construction leaves while it is under way, which a \
                 body at rest never carries{}",
                geom_brep::recourse::defect_after(
                    // reads-at: at_rest — a stored body is at rest at every run door
                    geom_brep::recourse::at_rest(at)
                )
            ),
            Self::PendingFace { face } => write!(
                f,
                "face {face} has no surface yet, which a body at rest never carries. {}",
                crate::pcurves::PENDING_SURFACE_RECOURSE
            ),
            Self::ResolutionFinerThanEps { resolution, eps } => write!(
                f,
                "a measurement was asked for to {resolution:e} m, finer than the model's \
                 tolerance of {eps:e} m, which is the most it defines a measure to. Recourse: \
                 ask for a resolution of at least the tolerance"
            ),
            Self::Budget { readings } => write!(
                f,
                "a measurement was given a budget of {readings} readings of its surface, and \
                 it reads its surface once before it refines anything. Recourse: give a \
                 budget of at least one reading"
            ),
            Self::EmptyContains => write!(
                f,
                "a measurement was asked whether the volume lies between a least and a \
                 greatest value, and the least is above the greatest, so no volume could. \
                 Recourse: give the least value first"
            ),
            Self::NegativeTolerance { tolerance } => write!(
                f,
                "a claim on a volume was given a tolerance of {tolerance:e} m³, which is not \
                 certainly zero or more. Recourse: give a tolerance of zero or more"
            ),
            Self::Undetermined {
                volume: (lo, hi),
                change,
                holds_at,
                eps,
            } => {
                write!(
                    f,
                    "whether the claim on the volume holds is not determined by the model: the \
                     volume lies in [{lo:e}, {hi:e}] m³, and moving the boundary's points by \
                     less than the model's tolerance could change it by {} m³. {}",
                    rounded_up(*change),
                    undetermined_recourse(*holds_at, *eps),
                )
            }
            Self::Poisoned { cause } => {
                write!(
                    f,
                    "the measurement's question could not be decided: {cause}"
                )
            }
            Self::Undecided {
                volume: (lo, hi),
                stop,
            } => {
                let at = match stop {
                    Stop::Wall => "its budget ran out",
                    _ => "refinement stopped paying",
                };
                write!(
                    f,
                    "the measurement's question is still undecided where it can refine no \
                     further ({at}); the volume lies in [{lo:e}, {hi:e}] m³. {}",
                    geom_core::NOT_YET_ENDING
                )
            }
        }
    }
}

geom_brep::ended_by_write!(MassPropsError);

/// `x` to three significant figures, rounded up: a number offered where
/// every value not below it works.
fn rounded_up(x: f64) -> String {
    three_figures(x, |told| told >= x)
}

/// `x` to three significant figures, rounded down.
fn rounded_down(x: f64) -> String {
    three_figures(x, |told| told <= x)
}

/// `x` at three significant figures, on the side of it that `sided` asks
/// for: the nearest such number, or the next one along.
fn three_figures(x: f64, sided: impl Fn(f64) -> bool) -> String {
    let told = |x: f64| -> (String, f64) {
        let text = format!("{x:.2e}");
        let read = text.parse().unwrap_or(x);
        (text, read)
    };
    let (nearest, read) = told(x);
    if sided(read) || !x.is_finite() {
        return nearest;
    }
    // Half a last figure to either side rounds to the neighbour there.
    [
        x * (1.0 + 5e-3),
        x * (1.0 - 5e-3),
        x * (1.0 + 1e-2),
        x * (1.0 - 1e-2),
    ]
    .into_iter()
    .map(told)
    .find(|&(_, read)| sided(read))
    .map_or_else(|| format!("{x:e}"), |(text, _)| text)
}

/// **What an undetermined claim's caller can change**
/// ([`MassPropsError::Undetermined`], `[tolerance.recourse]`): the part or
/// the bound, always; the claim's own room, at the least it would hold
/// with; and the run's ε, where a smaller one a run admits decides the
/// claim as it stands.
pub(crate) fn undetermined_recourse(holds_at: HoldsAt, eps: Option<f64>) -> String {
    let room = match holds_at {
        HoldsAt::Tolerance(tolerance) => {
            format!(
                "give the claim a tolerance of at least {} m³",
                rounded_up(tolerance)
            )
        }
        HoldsAt::Range { lo, hi } => format!(
            "widen its range to [{}, {}] m³",
            rounded_down(lo),
            rounded_up(hi)
        ),
    };
    let finer = eps.map_or_else(String::new, |eps| {
        let eps =
            geom_core::Told::at_most(&eps, geom_core::told::Dimension::Length).of_the_tolerance();
        format!(
            ", or, to tell them apart this closely, tighten the tolerance to at most {}",
            geom_core::Tell::told_in(&eps, geom_core::Notation::CANONICAL)
        )
    });
    format!("Recourse: set the part and the bound farther apart, or {room}{finer}")
}

impl std::error::Error for MassPropsError {}

/// Volume and surface area of `body` over the exact B-rep (module
/// docs). Faces are visited in face-arena order; the accumulation
/// order is fixed (D9).
///
/// # Errors
///
/// [`MassPropsError`] — a misconfigured band, an out-of-inventory
/// face, a ring on a curved face no closed form reads, or unresolvable
/// structure.
///
/// **Not every valid body computes**, and the sentence that used to
/// stand here (*"bodies that pass the structural tiers and were built
/// by M2's public operations always compute"*) is falsified by #649's
/// own fixture: `merge_coplanar_faces` is a public operation that
/// moves no geometry and conserves χ, and running it on a body whose
/// cylindrical walls are authored as rectangular sub-faces produces a
/// structurally valid body carrying a plus-shaped iso domain, which
/// the closed forms refuse (`geom_brep::RimRead::Level`, S58). A refusal here is
/// D2-addendum row 2 for that arm — valid input, lane not built — not
/// a claim about the body's integrity. See
/// [`ValidationError::VolumeUncomputable`](crate::ValidationError)'s
/// per-source breakdown.
///
/// **The certified measurement door.** Its quadrature is
/// [`QuadLane::certified`], handed to the walk by name, so the bound is
/// the quadrature's own and a scalar that may not certify cannot form
/// the call — there is no arm and no refusal, the call cannot be
/// written. [`mass_properties_structural`] is the same walk holding no
/// lane, and is the door such a scalar measures through:
///
/// ```
/// use geom_core::{Dual64, Tol};
/// use topo::{AtRestPolicy, mass_properties_structural};
/// fn measure(b: &<Dual64 as AtRestPolicy>::Finished, tol: Tol) {
///     let _ = mass_properties_structural(b, tol);
/// }
/// ```
///
/// ```compile_fail,E0277
/// use geom_core::{Dual64, Tol};
/// use topo::{AtRestPolicy, Question, mass_properties};
/// fn measure(b: &<Dual64 as AtRestPolicy>::Finished, tol: Tol, question: Question<Dual64>) {
///     let _ = mass_properties(b, tol, question);
/// }
/// ```
///
/// The two rows differ in the door and its predicate, and every path
/// either names resolves, so the second fails on the bound alone —
/// `E0277`, `CertifiedEnclosure` not implemented for `Dual<f64>`.
///
/// **It measures a finished body** (the scalar's
/// [`crate::AtRestPolicy::Finished`], Ev's decision on PR 4822): at a
/// certifying scalar one tier 3 has passed, so the lanes read loops that bound
/// one region, shells wound as their roles say and structure that
/// resolves. A test whose subject is the walk on a body tier 3 refuses
/// measures through `topo::test_support::measure_unvalidated`, and says
/// why.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
pub fn mass_properties<F: crate::FinishedBody>(
    body: &F,
    tol: Tol,
    question: Question<F::Scalar>,
) -> Result<MassMeasurement<F::Scalar>, MassPropsError>
where
    F::Scalar: CertifiedPolicy + geom_core::CertifiedBounds,
{
    measure_body(body, tol, question)
}

pub(crate) use raw_door::{
    classify_body, classify_body_of, classify_body_structural, measure_body,
    measure_body_structural,
};

/// The doors' walks over any body, finished or not: each typed door
/// ([`mass_properties`], [`mass_properties_structural`],
/// [`classify_shells`], [`classify_shells_structural`],
/// [`classify_shells_of`]) is one of these over a finished body. The
/// module is private, so its items leave the crate only through
/// `topo::test_support`'s re-exports (the raw doors), and carry this
/// seam's bounds there unrestated; each is
/// `pub` for those re-exports, so without test-support it is reachable
/// only inside the crate (the `allow(unreachable_pub)` on each).
pub(crate) mod raw_door {
    use super::*;

    /// [`mass_properties`]' walk over any body, finished or not: the
    /// raw door (`topo::test_support::measure_unvalidated`) a test
    /// measures a body tier 3 refuses through.
    ///
    /// # Errors
    ///
    /// As [`mass_properties`].
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
    #[cfg_attr(not(any(test, feature = "test-support")), allow(unreachable_pub))]
    pub fn measure_body<T: CertifiedPolicy + geom_core::CertifiedBounds>(
        body: &Body<T>,
        tol: Tol,
        question: Question<T>,
    ) -> Result<MassMeasurement<T>, MassPropsError> {
        let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
        let deciding = !matches!(question.settle, Settle::Resolution(_));
        let faces = crate::query::all_faces(body);
        let (stop, certificate) = measure_to(body, &faces, band, tol, question)?;
        certificate.answer(deciding, stop)
    }

    /// **What `question` spends on `body`**: the work of reading its
    /// surface once, and the work of refining past that reading
    /// (`topo::test_support::question_work`), in
    /// `geom_brep::props::quad::KERNEL_QUESTION_WORK`'s unit.
    ///
    /// # Errors
    ///
    /// As [`mass_properties`].
    #[cfg(any(test, feature = "test-support"))]
    pub fn question_work(
        body: &Body<f64>,
        tol: Tol,
        question: Question<f64>,
    ) -> Result<(usize, usize), MassPropsError> {
        let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
        let faces = crate::query::all_faces(body);
        let (_, certificate) = measure_to(body, &faces, band, tol, question)?;
        let reading = certificate.reading();
        Ok((reading, certificate.spend.spent - reading))
    }

    /// **`questions` asked in turn of one certificate of `body`**
    /// (`topo::test_support::asked_in_turn`): the last one's stop, the
    /// enclosure it leaves, and the work that refining took in all.
    ///
    /// # Errors
    ///
    /// As [`mass_properties`], of any of them.
    ///
    /// # Panics
    ///
    /// On no question.
    #[cfg(any(test, feature = "test-support"))]
    pub fn asked_in_turn(
        body: &Body<f64>,
        tol: Tol,
        questions: &[Question<f64>],
    ) -> Result<(Stop, MassProperties<f64>, usize), MassPropsError> {
        let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
        let faces = crate::query::all_faces(body);
        let Some((first, later)) = questions.split_first() else {
            unreachable!("its caller asks a question")
        };
        let (mut stop, mut certificate) = measure_to(body, &faces, band, tol, *first)?;
        let mut refined = certificate.spend.spent - certificate.reading();
        for question in later {
            certificate.ask(question.budget)?;
            stop = certificate.settle_to(question.settle)?;
            refined += certificate.spend.spent;
        }
        Ok((stop, certificate.props(), refined))
    }

    /// [`mass_properties_structural`]'s closed-form walk over any body
    /// (`topo::test_support::measure_unvalidated_structural`).
    ///
    /// # Errors
    ///
    /// As [`mass_properties_structural`].
    #[cfg_attr(not(any(test, feature = "test-support")), allow(unreachable_pub))]
    pub fn measure_body_structural<T: AtRestPolicy>(
        body: &Body<T>,
        tol: Tol,
    ) -> Result<MassProperties<T>, MassPropsError> {
        let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
        mass_properties_closed_form(body, band, tol)
    }

    /// [`classify_shells`] over any body, finished or not
    /// (`topo::test_support::classify_unvalidated`).
    ///
    /// # Errors
    ///
    /// As [`classify_shells`].
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
    #[cfg_attr(not(any(test, feature = "test-support")), allow(unreachable_pub))]
    pub fn classify_body<T: CertifiedPolicy + geom_core::CertifiedBounds>(
        body: &Body<T>,
        tol: Tol,
    ) -> Result<Vec<ShellClassification<T>>, ShellClassifyError> {
        let every: Vec<ShellKey> = body.shells.iter().map(|(k, _)| k).collect();
        classify_body_of(body, &every, tol)
    }

    /// [`classify_shells_of`] over any body, finished or not
    /// (`topo::test_support::classify_unvalidated_of`).
    ///
    /// # Errors
    ///
    /// As [`classify_shells_of`].
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
    #[cfg_attr(not(any(test, feature = "test-support")), allow(unreachable_pub))]
    pub fn classify_body_of<T: CertifiedPolicy + geom_core::CertifiedBounds>(
        body: &Body<T>,
        shells: &[ShellKey],
        tol: Tol,
    ) -> Result<Vec<ShellClassification<T>>, ShellClassifyError> {
        classify_shells_through(body, shells, tol, Some(QuadLane::certified()))
    }

    /// [`classify_shells_structural`] over any body, finished or not
    /// (`topo::test_support::classify_unvalidated_structural`).
    ///
    /// # Errors
    ///
    /// As [`classify_shells_structural`].
    #[cfg_attr(not(any(test, feature = "test-support")), allow(unreachable_pub))]
    pub fn classify_body_structural<T: AtRestPolicy>(
        body: &Body<T>,
        tol: Tol,
    ) -> Result<Vec<ShellClassification<T>>, ShellClassifyError> {
        let every: Vec<ShellKey> = body.shells.iter().map(|(k, _)| k).collect();
        classify_shells_through(body, &every, tol, None)
    }
}

/// [`mass_properties`] holding NO quadrature lane — the closed-form
/// walk, at the certified door's own signature and at plain
/// `T: Decide`: no bracket is read anywhere on this path, so no bracket
/// term is spelled. It IS `mass_properties_closed_form` with the band
/// built inside from `tol`, the one public door onto that walk. Every closed-form face
/// computes exactly as it does through the certified door, and a face
/// that needs the certified quadrature refuses typed rather than
/// passing unbounded, so on a closed-form body this door answers the
/// same volume and the same sign with pads of `0`. It is the door a
/// [`geom_core::Dual`] measures through, and it instantiates none of
/// the quadrature machinery.
///
/// # Errors
///
/// As [`mass_properties`], plus the closed form's typed refusal on
/// every face the quadrature lane would have enclosed.
pub fn mass_properties_structural<F: crate::FinishedBody>(
    body: &F,
    tol: Tol,
) -> Result<MassProperties<F::Scalar>, MassPropsError> {
    measure_body_structural(body, tol)
}

/// **A resolution the model defines**: `len` meters, refused typed where
/// it is finer than ε, the most the model defines a measure to.
fn resolution_len(len: Length, tol: Tol) -> Result<f64, MassPropsError> {
    let len = len.meters();
    if len >= tol.eps() {
        Ok(len)
    } else {
        Err(MassPropsError::ResolutionFinerThanEps {
            resolution: len,
            eps: tol.eps(),
        })
    }
}

/// **The measured surface's width as a whole**: the mean boundary
/// displacement of the summed enclosure, the faces' flux widths summed
/// over three times their summed area (`[tolerance.measure]`: a
/// resolution is read over the measured surface as a whole, so a face
/// cut into tiles meets it exactly where the whole face does).
fn whole_width_len<T: AtRestPolicy>(runs: &[FaceRun<T>]) -> Result<f64, PropsError> {
    let (flux, area) = whole_width(runs);
    geom_brep::props::quad::mean_boundary_displacement(flux, area)
}

/// The measured surface's summed flux width, about zero, and its area.
fn whole_width<T: AtRestPolicy>(runs: &[FaceRun<T>]) -> (Interval, Interval) {
    let whole = fold_runs(runs);
    let flux = certified_hi(
        Interval::from_bounds(whole.volume_pad, whole.volume_pad) * Interval::from_bounds(3.0, 3.0),
    );
    (Interval::from_bounds(-flux, flux), whole.area_bracket())
}

/// **A resolution's stop over the faces as they stand**: [`Stop::Met`]
/// where the measured surface as a whole meets `len`
/// ([`whole_width_len`]); else, where the question can refine no
/// further, the first face in the runs' order that a later round refused
/// outright, or whose kept enclosure has no width to meter
/// ([`FaceRun::width_len`]), is the refusal, and otherwise why the walk
/// stopped ([`SignCertificate::ran_out`]). `None` while it can refine.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
fn resolution_stop<T: AtRestPolicy + geom_core::Bounds>(
    certificate: &SignCertificate<'_, T>,
    len: f64,
    exhausted: bool,
) -> Option<Result<Stop, MassPropsError>> {
    if whole_width_len(&certificate.runs).is_ok_and(|width| width <= len) {
        return Some(Ok(Stop::Met));
    }
    if !exhausted {
        return None;
    }
    if let Some(refusal) = certificate.held_refusal() {
        return Some(Err(refusal));
    }
    if let Some((face, Err(source))) = certificate
        .runs
        .iter()
        .map(|run| (run.face, run.width_len()))
        .find(|(_, width)| width.is_err())
    {
        return Some(Err(MassPropsError::Face { face, source }));
    }
    Some(Ok(certificate.ran_out()))
}

/// How far apart an enclosure's ends stand: a weight that ranks work, and no
/// bound.
fn across(read: Interval) -> f64 {
    certified_hi(read) - certified_lo(read)
}

/// **What a resolution of `len` waits on** at the faces as they stand;
/// `None` where they meet it ([`whole_width_len`]).
///
/// The length is the flux's width over three times the least area, so either
/// can keep it unmet, and of the area only the least end. Where it would be
/// unmet at the area that the faces' own middles make ([`FaceRun::may_rise`])
/// the flux has to narrow whatever is done to the area, and it alone is
/// refined. Else they are weighed by what each takes off the length: a unit of
/// flux width its own share, and a unit that the least area rises by, what that
/// does. The greatest end is worth nothing to it. Where no
/// area is shown positive no width of flux meets it, and the area is all it
/// waits on. A flux or an area with no bound yet is weighed against nothing:
/// the length has none either until every one of them is read to a bound.
fn resolution_waits<T: AtRestPolicy>(runs: &[FaceRun<T>], len: f64) -> Option<Waits> {
    let (flux, area) = whole_width(runs);
    if !(across(flux).is_finite() && across(area).is_finite()) {
        return Some(Waits {
            flux: 1.0,
            least: 1.0,
            most: 1.0,
            flux_first: false,
            of: None,
        });
    }
    let meets = |area| {
        geom_brep::props::quad::mean_boundary_displacement(flux, area).is_ok_and(|w| w <= len)
    };
    if meets(area) {
        return None;
    }
    let least = certified_lo(area);
    if least <= 0.0 {
        return Some(Waits {
            flux: 0.0,
            least: 1.0,
            most: 0.0,
            flux_first: false,
            of: None,
        });
    }
    let rises = runs.iter().map(FaceRun::may_rise).sum::<f64>();
    // from_f64: concrete — a guess at the area, as its point
    let guess = Interval::from_f64((least + rises).min(certified_hi(area)));
    Some(Waits {
        flux: 1.0,
        least: across(flux) / least,
        most: 0.0,
        flux_first: !meets(guess),
        of: None,
    })
}

/// **A resolution's walk**: what the measured surface's length waits on
/// ([`resolution_waits`]) refined widest first ([`walk_set`]) until the
/// surface as a whole meets `len`, or the question can refine no further
/// ([`resolution_stop`]); and where it is met, each rectangle face's extent
/// asked, as a whole-face caller asks it of the round it accepts, its area
/// refined where that is what leaves the extent undecided. A sign walk asks
/// no extent.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
fn resolution_walk<T: AtRestPolicy + geom_core::Bounds>(
    certificate: &mut SignCertificate<'_, T>,
    len: f64,
) -> Result<Stop, MassPropsError> {
    let _ = walk_set(&mut [&mut *certificate], |rounds| {
        match resolution_waits(rounds[0].runs, len) {
            None => Ask::Decided(()),
            Some(waits) => Ask::Refine(vec![waits]),
        }
    });
    let Some(stop) = resolution_stop(certificate, len, true) else {
        unreachable!("an exhausted resolution reads a stop")
    };
    if matches!(stop, Ok(Stop::Met)) {
        let mut undecided = Ok(());
        let _ = walk_set(&mut [&mut *certificate], |rounds| {
            for run in rounds[0].runs {
                let Err(source) = run.extent(rounds[0].band) else {
                    continue;
                };
                let narrows = matches!(
                    &source,
                    PropsError::Escalated { cause, .. }
                        if geom_brep::props::quad::refinable(cause)
                );
                undecided = Err(MassPropsError::Face {
                    face: run.face,
                    source,
                });
                return if narrows {
                    Ask::Refine(vec![Waits {
                        flux: 0.0,
                        least: 1.0,
                        most: 1.0,
                        flux_first: false,
                        of: Some(run.face),
                    }])
                } else {
                    Ask::Decided(())
                };
            }
            undecided = Ok(());
            Ask::Decided(())
        });
        undecided?;
    }
    stop
}

/// **The hook, one home**: the lane the caller holds, entered over
/// exactly the read the walk asks for ([`FaceRead`]) with the walk's
/// resolution, so a walk may stop between rounds and resume later — and
/// `Ok(None)`, the closed form, when the caller holds none.
///
/// With [`QuadLane::certified`] this is the certified quadrature; with
/// `None` every face is the closed form's, finished at round 0, and a
/// face that needed the quadrature refuses typed there ([`face_flux`]'s
/// `None` arm) — so a walk through this hook refuses exactly where any
/// other walk over the same lane does.
#[allow(clippy::type_complexity)]
fn round_hook<T: AtRestPolicy>(
    quad: Option<T::QuadLane>,
) -> impl for<'r> Fn(
    &Body<T>,
    &Surface<T>,
    geom_brep::FaceSense,
    &[FlatLoop<T>],
    Band,
    Tol,
    FaceRead<'r, T>,
    Point3<T>,
    Option<f64>,
) -> Result<Option<LaneReading>, PropsError>
+ Sync
+ Copy {
    move |body,
          surface,
          sense,
          loops,
          band,
          tol,
          read: FaceRead<'_, T>,
          about: Point3<T>,
          resolution| {
        let Some(lane) = quad else {
            return Ok(None);
        };
        let about = Point3::new(lane.lift(about.x), lane.lift(about.y), lane.lift(about.z));
        let whole = |window, held| {
            lane.cut_face_rounds(
                body,
                surface,
                sense,
                loops,
                band,
                tol,
                window,
                held,
                Some(about),
                resolution,
            )
            .map(|run| Some(LaneReading::Whole(run)))
        };
        let cells = |rounds| {
            lane.cut_face_cells(body, surface, sense, loops, band, tol, rounds, Some(about))
        };
        match read {
            FaceRead::Window(window) => whole(window, None),
            FaceRead::Resume(window, held) => whole(window, Some(held.clone())),
            FaceRead::First => match cells(CellRounds::Every(0))? {
                Some(read) => Ok(Some(LaneReading::Cells(read))),
                None => whole(RoundWindow::first_enclosure(), None),
            },
            FaceRead::Entered(face) => lane
                .entered_face_rounds(
                    face,
                    sense,
                    band,
                    RoundWindow::first_enclosure(),
                    about,
                    resolution,
                )
                .map(|run| Some(LaneReading::Whole(run))),
            FaceRead::Area(held, picks) => lane
                .cut_face_area(body, surface, loops, band, (held, picks), Some(about))
                .map(|area| Some(LaneReading::Area(area))),
            FaceRead::Cells(rounds) => match cells(CellRounds::Each(rounds))? {
                Some(read) => Ok(Some(LaneReading::Cells(read))),
                None => unreachable!("a face its lane read per cell reads per cell again"),
            },
        }
    }
}

/// **The measurement door** (`[tolerance.measure]`): `faces` measured
/// through the scalar's own lane until the question's predicate resolves over their
/// enclosure, until refinement stops paying on every face it could
/// refine, or until its budget runs out. It reads every face once,
/// whatever that costs ([`Budget`]), then refines
/// widest first across the faces ([`walk_set`]), and answers the
/// narrowest enclosure each face reached, why the measurement stopped,
/// and the certificate the walk holds.
///
/// - [`Settle::Resolution`] is read over the measured surface as a whole
///   ([`whole_width_len`]): [`Stop::Met`] where it meets the length,
///   otherwise [`Stop::Wall`] where the budget ran out and
///   [`Stop::Floor`] where no face could refine.
/// - A deciding predicate is over the whole too
///   ([`SignCertificate::settle_on`]).
///
/// # Errors
///
/// [`MassPropsError`] where a face has no enclosure at all, a
/// predicate's margin is poisoned, a resolution is finer than ε, which
/// the model defines no measure to, a claim is one no volume could answer
/// ([`Claim::checked`]) or one the model does not determine
/// ([`MassPropsError::Undetermined`]), or the budget is under one reading.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
pub(crate) fn measure_to<'b, T: AtRestPolicy + geom_core::Bounds>(
    body: &'b Body<T>,
    faces: &[FaceKey],
    band: Band,
    tol: Tol,
    question: Question<T>,
) -> Result<(Stop, SignCertificate<'b, T>), MassPropsError> {
    if let Settle::Resolution(len) = question.settle {
        resolution_len(len, tol)?;
    }
    // A claim no volume could answer is refused before one is read.
    if let Some(claim) = Claim::of(question.settle) {
        claim.checked()?;
    }
    let mut certificate = SignCertificate::first_read(
        body,
        faces,
        band,
        tol,
        T::quad_lane(),
        FaceWalk::Mapped,
        question.budget,
    )?;
    let stop = certificate.settle_to(question.settle)?;
    Ok((stop, certificate))
}

/// **What a move of the boundary's points by less than ε changes the
/// volume of a walk's faces by** (`geom_brep::boundary_move`):
/// `ε·A + rest`, the area read at a round and the rest once, off the
/// faces and edges as they are stored. Read over the faces walked, whose
/// boundary is the measured solid's.
#[derive(Clone, Copy, Debug)]
struct BoundaryChange {
    eps: f64,
    /// Every edge's, and what each face adds past `ε·A`.
    rest: f64,
}

impl BoundaryChange {
    /// The bound at a round that measured the area as `area`, from above:
    /// at the area's upper end, and at its lower end, which no later round
    /// goes under. `None` for an area that is not certified, whose ends
    /// bound nothing.
    fn at(self, area: Interval) -> Option<(f64, f64)> {
        // from_f64: concrete — an f64 bound, as its point
        let at = Interval::from_f64;
        let of = |area: f64| certified_hi(at(self.eps) * at(area) + at(self.rest));
        area.is_certified()
            .then(|| (of(certified_hi(area)), of(certified_lo(area).max(0.0))))
    }
}

/// **[`BoundaryChange`] over `runs`** for a move of less than `within`,
/// the run's ε or a finer one that a claim is offered,
/// every number of the stored
/// geometry read through `lane` as its bracket: each edge once, however
/// many of the faces it bounds, and each face's own.
///
/// # Errors
///
/// The refusal of a face whose kind no bound is read for, or whose closed
/// form does not hold at the interval scalar ([`rederive`]).
fn boundary_change<T: geom_core::Certifies>(
    body: &Body<T>,
    band: Band,
    within: Length,
    lane: QuadLane<T>,
    runs: &[FaceRun<T>],
) -> Result<BoundaryChange, MassPropsError> {
    use geom_brep::boundary_move::{edge_change, face_excess};
    let eps = within.meters();
    let mut rest = 0.0f64;
    let mut edges = std::collections::BTreeSet::new();
    for run in runs {
        let refused = |source| MassPropsError::Face {
            face: run.face,
            source,
        };
        let face = body.proven_face(run.face);
        let surface = face.expect_described();
        let loops = flat_loops(face)?;
        let lifted: Vec<Vec<LoopEdge<Interval>>> = loops
            .iter()
            .map(|(edges, _)| edges.iter().map(|e| lane.lift_edge(e)).collect())
            .collect();
        for (at, (_, halves)) in lifted.iter().zip(&loops) {
            for (e, half) in at.iter().zip(halves) {
                if edges.insert(
                    crate::live::proven(&body.half_edges, *half, crate::entity::EntityId::HalfEdge)
                        .edge,
                ) {
                    rest = interval::add_up(rest, edge_change(e, eps).map_err(refused)?);
                }
            }
        }
        // A plane adds nothing past its area.
        if matches!(surface, Surface::Plane { .. }) {
            continue;
        }
        let area = match run.contribution.enclosure() {
            Some((_, area)) => area,
            None => lifted_closed_form(body, band, lane, run)?.0.1,
        };
        let excess = face_excess(&lane.lift_surface(surface), &lifted, area, eps);
        rest = interval::add_up(rest, excess.map_err(refused)?);
    }
    Ok(BoundaryChange { eps, rest })
}

/// The share of the change that a bracket may be wide by when an
/// undetermined claim is told what it would hold at ([`claim_walk`]): the
/// number told is over the least by no more than it. A means, that sets
/// how close the number is and how far a walk goes on for it.
const TOLD_WITHIN: f64 = 1.0 / 8.0;

/// **A claim read at one round** ([`claim_walk`]).
#[derive(Debug)]
struct ClaimRound {
    step: settle::Step,
    /// What it was read off, and what a refusal is told off.
    read: ClaimReading<Interval>,
    /// The area that the reading's change was read at.
    area: Interval,
}

impl ClaimRound {
    /// How far what a refusal is told may stand over the least.
    fn width(&self) -> f64 {
        // from_f64: concrete — an f64 bound, as its point
        let at = Interval::from_f64;
        let (lo, hi) = self.read.volume();
        let change = at(self.read.change) - at(self.read.least_change);
        certified_hi((at(hi) - at(lo)) + change)
    }

    /// Narrow enough to tell a refusal off ([`TOLD_WITHIN`]).
    fn tells(&self) -> bool {
        self.width() <= TOLD_WITHIN * self.read.change
    }

    /// The round as it would read at the least area its enclosure holds,
    /// asked off the log: it steers the walk and settles nothing.
    #[expect(
        clippy::disallowed_methods,
        reason = "reader door, dropped (ledger row F63): whether a narrower area could decide a claim, which settles no claim"
    )]
    fn at_least_area(&self, claim: Claim<Interval>) -> Self {
        let read = ClaimReading {
            change: self.read.least_change,
            ..self.read
        };
        Self {
            step: geom_core::k_stats::unlogged("F63", || claim.step(read)),
            read,
            area: self.area,
        }
    }

    /// **What the claim waits on.** What it is read on is a sum: the volume's
    /// own width and ε times the area's, at both of its ends (the greatest
    /// settles it, and the least shows that nothing will). So each is worth what
    /// it adds to that sum: a third of the flux's width, and ε times the area's.
    /// Once it is known `undetermined`, the number that a refusal tells is as
    /// wide as the same sum, whichever part makes it so.
    ///
    /// While it is to be settled the flux comes first where the claim would be
    /// open at the least area too: then no area settles it.
    fn waits(&self, claim: Claim<Interval>, undetermined: bool, eps: f64) -> Waits {
        let settles = matches!(self.at_least_area(claim).step, settle::Step::Settled(_));
        Waits {
            flux: 1.0 / 3.0,
            least: eps,
            most: eps,
            flux_first: !undetermined && !settles,
            of: None,
        }
    }
}

/// **The narrowest round read since no narrower one could decide the
/// claim**, that round among them: what its refusal is told off, whatever
/// a later round meets. `None` while one could.
#[derive(Debug, Default)]
struct Told(Option<ClaimRound>);

impl Told {
    /// Takes the walk's next round: the walk's answer where the round has
    /// one, and `None` where it has not. A round that refuses is no answer
    /// once the claim is undetermined.
    fn take(
        &mut self,
        read: Result<Option<ClaimRound>, MassPropsError>,
    ) -> Option<Result<Stop, MassPropsError>> {
        let refused = |refusal| self.0.is_none().then_some(Err(refusal));
        let read = match read {
            Ok(read) => read?,
            Err(refusal) => return refused(refusal),
        };
        match read.step {
            settle::Step::Settled(holds) => {
                return Some(Ok(Stop::Settled(SettleVerdict::Holds(holds))));
            }
            settle::Step::Poisoned(cause) => {
                return refused(MassPropsError::Poisoned { cause });
            }
            settle::Step::Open(open) => {
                let narrower = match &self.0 {
                    Some(held) => read.width() < held.width(),
                    None => !open.could(),
                };
                if narrower {
                    self.0 = Some(read);
                }
            }
        }
        None
    }

    /// Whether `read`, off sums that round, is worth deriving again.
    fn looks_at(&self, read: &ClaimRound) -> bool {
        match read.step {
            settle::Step::Open(_) if self.0.is_some() => read.tells(),
            settle::Step::Open(open) => !open.could(),
            _ => true,
        }
    }
}

/// **[`SignCertificate::settle_on`]'s walk for a claim on the volume**
/// ([`Settle::AtMost`], [`Settle::AtLeast`], [`Settle::Contains`]): the
/// question's faces refined widest first ([`walk_set`]), until the claim
/// ([`Claim::step`]) is decided, until no narrower enclosure could decide
/// it, or until the question can refine no further.
///
/// **A claim that no narrower enclosure could decide is undetermined from
/// that round on**, and what it would hold at is read off the bracket. So
/// the walk goes on refining, for that number alone, until the bracket is
/// narrow beside the change ([`TOLD_WITHIN`]), and tells it off the
/// narrowest bracket it reached: that one where the budget ends first, or
/// nothing is left to refine. A later round that decides the claim after
/// all, by rounding, is a proof, and it stands.
///
/// **A claim is read as the scalar reads a volume's sign**
/// ([`volume_sign`]). Where the scalar's sums are enclosures, the walk's
/// own sum is read at the scalar. Where they round, the walk's sum says
/// when to look, and what it says is confirmed, or not, on the round
/// re-derived in interval arithmetic ([`rederive`], through the scalar's
/// own lane), the claim's own numbers read as their points; a reading the
/// re-derivation does not confirm refines on, and where nothing is left to
/// refine the re-derivation is read once more, since it may decide what
/// the rounded sum did not. At a dual, whose lane holds no values, the
/// claim is its base's ([`AtRestPolicy::at_base`]).
///
/// # Errors
///
/// [`MassPropsError::Undetermined`] where no narrower enclosure could
/// decide the claim, and otherwise where the re-derivation refuses a face,
/// a margin is poisoned, a face has no [`BoundaryChange`], or the walk
/// runs out undecided on a face a later round refused outright.
fn claim_walk<T: AtRestPolicy>(
    certificate: &mut SignCertificate<'_, T>,
    claim: Claim<T>,
) -> Result<Stop, MassPropsError> {
    let (band, tol) = (certificate.band, certificate.tol);
    let Some(lane) = T::quad_lane() else {
        let faces: Vec<FaceKey> = certificate.runs.iter().map(|run| run.face).collect();
        let asked = ClaimAsked {
            faces: &faces,
            band,
            claim,
        };
        let Some(read) = T::at_base(crate::lane_seal::Token(()), certificate.body, tol, asked)
        else {
            unreachable!("a scalar with no quadrature lane reads a claim at its base")
        };
        return read.map_err(|source| MassPropsError::BaseUncopied {
            source: Box::new(source),
        })?;
    };
    let change = lane.boundary_change(
        certificate.body,
        band,
        Length::from_meters(tol.eps()),
        &certificate.runs,
    )?;
    let certified = claim.read_by(|x| lane.lift(x));
    // A round's reading; `None` where its area is not certified.
    let own = |round: &Round<'_, '_, T>| {
        let props = round.props();
        let area = props.area_bracket();
        let (change, least_change) = change.at(area)?;
        let past = past_the_closed_sum(props.quadrature.map(|q| q.volume));
        let read = ClaimReading {
            lo: ClaimEnd::new(props.closed.volume, past.0),
            hi: ClaimEnd::new(props.closed.volume, past.1),
            change,
            least_change,
        };
        Some(ClaimRound {
            step: claim.step(read),
            read: read.read_by(|x| lane.lift(x)),
            area,
        })
    };
    let rederived = |round: &Round<'_, '_, T>| {
        let Rederived { volume, area, .. } =
            lane.rederive(round.body, round.band, round.tol, round.runs, true)?;
        Ok(change
            .at(area)
            .filter(|_| volume.is_certified())
            .map(|(change, least_change)| {
                let read = ClaimReading {
                    // from_f64: concrete — an f64 bound, as its point
                    lo: ClaimEnd::new(Interval::from_f64(certified_lo(volume)), 0.0),
                    // from_f64: concrete — an f64 bound, as its point
                    hi: ClaimEnd::new(Interval::from_f64(certified_hi(volume)), 0.0),
                    change,
                    least_change,
                };
                ClaimRound {
                    step: certified.step(read),
                    read,
                    area,
                }
            }))
    };
    let rounds_here = matches!(volume_sign::<T>(), VolumeSignRead::Rederived(_));
    let mut told = Told::default();
    let walked = walk_set(&mut [&mut *certificate], |rounds| {
        let read = match own(&rounds[0]) {
            Some(read) if rounds_here => {
                if !told.looks_at(&read) {
                    let undetermined = told.0.is_some();
                    return Ask::Refine(vec![read.waits(certified, undetermined, tol.eps())]);
                }
                rederived(&rounds[0])
            }
            read => Ok(read),
        };
        // What it waits on where it settles nothing: to be settled, or told.
        let waits = [false, true].map(|undetermined| match &read {
            Ok(Some(read)) => read.waits(certified, undetermined, tol.eps()),
            _ => Waits::FLUX,
        });
        match told.take(read) {
            Some(answer) => Ask::Decided(Some(answer)),
            None if told.0.as_ref().is_some_and(ClaimRound::tells) => Ask::Decided(None),
            None => Ask::Refine(vec![waits[usize::from(told.0.is_some())]]),
        }
    });
    let refusal = match walked {
        Walked::Decided(Some(answer)) => return answer,
        Walked::Decided(None) => None,
        Walked::Exhausted { refused } => {
            if rounds_here
                && let Some(answer) = told.take(rederived(&Round {
                    body: certificate.body,
                    band,
                    tol,
                    runs: &certificate.runs,
                }))
            {
                return answer;
            }
            refused.into_iter().next()
        }
    };
    match (told.0, refusal) {
        (Some(told), _) => Err(undetermined(certified, &told, tol.eps(), band, |eps| {
            let finer = lane.boundary_change(
                certificate.body,
                band,
                Length::from_meters(eps),
                &certificate.runs,
            );
            finer.ok()?.at(told.area).map(|(change, _)| change)
        })),
        (None, Some((_, refusal))) => Err(refusal),
        (None, None) => Ok(certificate.ran_out()),
    }
}

/// How many ε [`undetermined`] reads.
// work-bound: cap — the refusal names no ε that decides the claim
const EPS_READS: usize = 2;

/// **The refusal of a claim no narrower enclosure could decide**, told off
/// the round `at`: what it would hold at ([`Claim::holds_at`]), and an ε
/// that decides it as it stands, where one is found. The volume has to be
/// clear of the claim's bound ([`Claim::clearance`]) by more than a move
/// of that ε changes it, which `change_at` reads off the same body.
///
/// The first ε read is the run's own, scaled by the clearance over the
/// change. That is nearly it, the change being nearly linear in ε; a
/// second is scaled again by what the first was short, and there is no
/// third.
fn undetermined(
    claim: Claim<Interval>,
    at: &ClaimRound,
    eps: f64,
    band: Band,
    change_at: impl Fn(f64) -> Option<f64>,
) -> MassPropsError {
    let volume = at.read.volume();
    let finer = claim.clearance(volume).and_then(|clear| {
        // from_f64: concrete — an f64 bound, as its point
        let point = Interval::from_f64;
        let (mut finer, mut change) = (eps, at.read.change);
        for _ in 0..EPS_READS {
            finer = certified_lo(point(finer) * point(clear) / point(change));
            if !(finer < eps && finer > geom_core::tolerance::eps_min(band.k())) {
                return None;
            }
            change = change_at(finer)?;
            if change < clear {
                return Some(finer);
            }
        }
        None
    });
    MassPropsError::Undetermined {
        volume,
        change: at.read.change,
        holds_at: claim.holds_at(at.read),
        eps: finer,
    }
}

/// **A claim on the volume read at the base of a dual**
/// ([`AtRestPolicy::at_base`]): the copy's `faces` read from round 0 under
/// the kernel's budget, and the claim walked over them as the base walks
/// one, its numbers at their base values. A dual's own walk reads closed
/// forms alone, so its base has nothing the budget could run out on. Where
/// the base refuses the copy, so is the claim
/// ([`MassPropsError::BaseUncopied`]).
struct ClaimAsked<'a, T: Real> {
    faces: &'a [FaceKey],
    band: Band,
    claim: Claim<T>,
}

impl<T: AtRestPolicy> crate::lane_seal::AskedAtBase<T> for ClaimAsked<'_, T> {
    type Answer = Result<Stop, MassPropsError>;

    fn ask(self, base: &Body<T::Value>, tol: Tol) -> Self::Answer
    where
        T::Value: AtRestPolicy,
    {
        let mut certificate = SignCertificate::first_read(
            base,
            self.faces,
            self.band,
            tol,
            <T::Value as AtRestPolicy>::quad_lane(),
            FaceWalk::Mapped,
            Budget::KERNEL,
        )?;
        claim_walk(&mut certificate, self.claim.read_by(T::without_tangent))
    }
}

/// **What a set walk's question answers at a round** ([`walk_set`]).
pub(crate) enum Ask<V> {
    /// The set's question is decided: the walk returns this.
    Decided(V),
    /// Undecided: refine each member as its own answer waits, one per member
    /// in the set's order. A member that waits on nothing stands where it is
    /// (its own question is decided).
    Refine(Vec<Waits>),
}

/// **What a question's answer still waits on**: what a unit of width taken
/// off the flux is worth to it, and what either end of the area moving by one
/// is, in one measure. The ends are apart because an answer may wait on one
/// alone: a resolution is metered at the least area. The walk refines what is worth the most for its work, whichever it is
/// ([`widest_first`]), so no question pays for a narrower area than its
/// answer needs.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Waits {
    flux: f64,
    /// The area's lower end, by what it rises.
    least: f64,
    /// Its upper end, by what it comes down.
    most: f64,
    /// The flux has to narrow whatever is done to the area: the area is
    /// refined only where no flux is left that can be.
    flux_first: bool,
    /// The one face it waits on, where that is one.
    of: Option<FaceKey>,
}

impl Waits {
    /// Decided: nothing.
    pub(crate) const NOTHING: Self = Self {
        flux: 0.0,
        least: 0.0,
        most: 0.0,
        flux_first: false,
        of: None,
    };
    /// The flux alone, as a volume's sign does.
    pub(crate) const FLUX: Self = Self {
        flux: 1.0,
        least: 0.0,
        most: 0.0,
        flux_first: false,
        of: None,
    };

    /// What moving an area's ends is worth. An end that waits on nothing is
    /// worth nothing however far it moves.
    fn of_area(self, moves: geom_brep::props::quad::EndsMove) -> f64 {
        let worth = |weight: f64, by: f64| if weight > 0.0 { weight * by } else { 0.0 };
        worth(self.least, moves.least) + worth(self.most, moves.most)
    }
}

/// **How a set walk ended** ([`walk_set`]).
#[derive(Debug)]
pub(crate) enum Walked<V> {
    /// The question decided.
    Decided(V),
    /// No member it asked to refine has a face its lane can refine.
    /// `refused` is each such member's first face, in its own order, that
    /// a later round refused outright and that stands at the enclosure it
    /// held: what the walk could not take further. Empty where every face
    /// ran to its own stop.
    Exhausted {
        /// `(member, refusal)`, in member order.
        refused: Vec<(usize, MassPropsError)>,
    },
}

/// **One walk over a set of certificates, each one question**: each
/// step, `settle` reads every member's enclosure as it stands
/// ([`Round`], one per member in the set's order) and answers whether the
/// set's question is decided ([`Ask`]). If not, each member whose answer
/// waits on anything refines its widest-first batch ([`widest_first`]) within its own
/// budget, each face of the batch taken its next round alone
/// ([`RoundWindow::at`]) and keeping the narrower of its two enclosures
/// ([`FaceRun::advance`]); and the walk asks again. A member whose next
/// batch does not fit its budget, or that has no face its lane can
/// refine, stands where it is.
///
/// **A face a later round refuses outright** stands at the enclosure it
/// held, which is sound, and refines no further ([`FaceStop::Refused`]);
/// every other face of the batch still advances, and the walk asks again
/// on what it holds. The refusal surfaces only where the walk then runs
/// out undecided ([`Walked::Exhausted`]), the decision being one it
/// could not make without that face.
///
/// A step is taken member by member in the set's order, each member's
/// batch one indexed map in its faces' own order ([`decide_each`]), so
/// the recordings splice in that order.
pub(crate) fn walk_set<'b, T: AtRestPolicy, V>(
    members: &mut [&mut SignCertificate<'b, T>],
    mut settle: impl FnMut(&[Round<'_, 'b, T>]) -> Ask<V>,
) -> Walked<V> {
    loop {
        let waits = {
            let rounds: Vec<Round<'_, 'b, T>> = members
                .iter()
                .map(|m| Round {
                    body: m.body,
                    band: m.band,
                    tol: m.tol,
                    runs: &m.runs,
                })
                .collect();
            match settle(&rounds) {
                Ask::Decided(verdict) => return Walked::Decided(verdict),
                Ask::Refine(waits) => waits,
            }
        };
        assert_eq!(
            waits.len(),
            members.len(),
            "a set walk's question says what each member waits on"
        );
        let mut moved = false;
        for (member, &waits) in members.iter_mut().zip(&waits) {
            if waits == Waits::NOTHING {
                continue;
            }
            member.waits = waits;
            let hook = round_hook(member.quad);
            let (body, band, tol) = (member.body, member.band, member.tol);
            moved |= refine_batch(
                &mut member.runs,
                &mut member.spend,
                waits,
                |_, run, read| {
                    // Each face about what its first reading read it about.
                    face_flux_read(body, run.face, band, &hook, tol, read, run.about, None)
                },
            );
        }
        if !moved {
            let refused = members
                .iter()
                .enumerate()
                .filter(|&(m, _)| waits[m] != Waits::NOTHING)
                .filter_map(|(m, member)| member.held_refusal().map(|refusal| (m, refusal)))
                .collect();
            return Walked::Exhausted { refused };
        }
    }
}

/// **One step of one question's walk** ([`walk_set`]): its widest-first
/// batch ([`widest_first`], [`batch_reads`]), each face of it read by
/// `read` (its slot, its run and its read; one indexed map in the faces' own order, [`decide_each`]),
/// charged to `spend` as it ran ([`BatchRead::charge`]) and kept narrower
/// ([`FaceRun::advance`]). `false` where no batch fits.
fn refine_batch<T: Real>(
    runs: &mut [FaceRun<T>],
    spend: &mut Spend,
    waits: Waits,
    read: impl Fn(usize, &FaceRun<T>, FaceRead<'_, T>) -> Result<FaceRun<T>, MassPropsError>
    + Send
    + Sync,
) -> bool {
    let (units, slack) = widest_first(runs, *spend, waits);
    if units.is_empty() {
        return false;
    }
    let reads = batch_reads(runs, &units, slack);
    let held = &*runs;
    let decided = decide_each(&reads, |(slot, batch)| {
        geom_brep::props::quad::work_spent_by(|| {
            read(*slot, &held[*slot], batch.read(&held[*slot]))
        })
    });
    for ((slot, batch), (run, ran)) in reads.iter().zip(decided) {
        let spent = match &run {
            Ok(run) => run.spent(),
            Err(_) => batch.charge(&runs[*slot], waits, ran),
        };
        spend.spent = spend.spent.saturating_add(spent);
        runs[*slot].advance(run);
    }
    true
}

/// **A rectangle face as [`walk_cell_faces`] reads it**: its knot-span
/// cells at the rounds asked.
#[cfg(any(test, feature = "test-support"))]
pub type CellReader<'a> = dyn Fn(CellRounds<'_>) -> Result<CellsRun, PropsError> + Sync + 'a;

/// **Where [`walk_cell_faces`] stopped**: whether the surface met the
/// resolution, what the question spent, and the surface's flux and area
/// enclosures summed.
#[cfg(any(test, feature = "test-support"))]
#[derive(Clone, Copy, Debug)]
pub struct CellWalk {
    /// The surface as a whole met the resolution ([`whole_width_len`]).
    pub met: bool,
    /// What the question spent, its reading included.
    pub spent: usize,
    /// The faces' kept flux enclosures summed.
    pub flux: Interval,
    /// The faces' area enclosures summed.
    pub area: Interval,
}

/// **The resolution walk over faces given as their rectangle lanes'
/// cell readers** (each `faces[i]` reads its knot-span cells at the
/// rounds asked, [`geom_brep::props::quad::nurbs_patch_face_cells`]),
/// read about the origin, to a resolution of `len` within `budget` past
/// the reading: the reading, then [`refine_batch`] until the surface as a whole meets
/// `len` or no batch fits. The walk [`resolution_walk`] runs, on faces a
/// finished body cannot hold (a multi-span C⁰ face).
///
/// A later read that refuses stands its face at the cells it held, as
/// in any walk ([`FaceStop::Refused`]).
///
/// # Errors
///
/// A reader's refusal of the reading.
#[cfg(any(test, feature = "test-support"))]
pub fn walk_cell_faces(
    faces: &[&CellReader<'_>],
    len: f64,
    budget: usize,
) -> Result<CellWalk, PropsError> {
    let run_of = |read: CellsRun| {
        let cells = FaceCells::of(read);
        FaceRun::<f64> {
            face: FaceKey::null(),
            contribution: cells.contribution(None),
            state: FaceState::Cells(Box::new(cells)),
            about: ReadAbout::Shell(Point3::origin()),
        }
    };
    let mut runs: Vec<FaceRun<f64>> = faces
        .iter()
        .map(|face| face(CellRounds::Every(0)).map(run_of))
        .collect::<Result<_, _>>()?;
    let reading = runs.iter().map(FaceRun::reading).sum();
    let mut spend = Spend::opened(Budget::work(budget), reading, reading)
        .unwrap_or_else(|k| unreachable!("a fixed budget is no multiple of a reading: {k}"));
    let met = loop {
        if whole_width_len(&runs).is_ok_and(|width| width <= len) {
            break true;
        }
        // A reader reads cells alone, so the areas stand at their reading.
        let refined = refine_batch(&mut runs, &mut spend, Waits::FLUX, |slot, run, read| {
            let FaceRead::Cells(rounds) = read else {
                unreachable!("a face read per cell reads per cell again")
            };
            faces[slot](CellRounds::Each(rounds))
                .map(run_of)
                .map_err(|source| MassPropsError::Face {
                    face: run.face,
                    source,
                })
        });
        if !refined {
            break false;
        }
    };
    let (flux, area) = runs
        .iter()
        .filter_map(|run| run.contribution.enclosure())
        .fold(
            (Interval::zero(), Interval::zero()),
            |(flux, area), (f, a)| (flux + f, area + a),
        );
    Ok(CellWalk {
        met,
        spent: spend.spent,
        flux,
        area,
    })
}

/// **What one question may spend, and has spent**, in the walk's unit
/// (`geom_brep::props::quad::KERNEL_QUESTION_WORK`'s).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Spend {
    /// What the question may spend, its reading included where it reads
    /// the surface itself.
    budget: usize,
    /// What it has spent, that reading included.
    spent: usize,
}

impl Spend {
    /// **A question that has read the surface itself**, its unit `reading` and
    /// the work that the reading took `spent`, under `budget`
    /// ([`Budget::with_reading`]), or the multiple the door refuses.
    ///
    /// The reading takes more than its unit where a ring took rounds to be
    /// decided. No budget refuses those, so they are allowed as they are spent,
    /// and what is left to refine with does not depend on them.
    fn opened(budget: Budget, reading: usize, spent: usize) -> Result<Self, f64> {
        let past_the_unit = spent.saturating_sub(reading);
        Ok(Self {
            budget: budget.with_reading(reading)?.saturating_add(past_the_unit),
            spent,
        })
    }

    /// What is left of the budget.
    fn left(self) -> usize {
        self.budget.saturating_sub(self.spent)
    }
}

/// **One thing a walk can refine** ([`FaceRun::units`]).
#[derive(Clone, Copy, Debug)]
struct Unit {
    /// The face's slot in the walk's runs.
    slot: usize,
    part: Part,
    /// The round it is refined to; none of a block's.
    round: usize,
    /// What it buys the question ([`Waits`]), and its work.
    gain: f64,
    cost: usize,
}

/// What of its face a [`Unit`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    /// The face's next round, where its lane reads it whole.
    Whole,
    /// One knot-span cell's next round.
    Cell(usize),
    /// One block of the area the face holds ([`FaceArea`]).
    Block(usize),
}

impl Unit {
    /// What it buys for its work ([`geom_brep::props::quad::yield_rank`]).
    fn yield_per_work(&self) -> f64 {
        geom_brep::props::quad::yield_rank(self.gain, self.cost)
    }
}

/// **A question's next batch, widest first** (`[tolerance.measure]`):
/// the units it refines ([`Unit`]) and the work the batch leaves of the
/// question's budget.
///
/// Every unit the walk can refine — a face its lane reads whole, a
/// knot-span cell of a face on the rectangle lane, or a block of a spline
/// face's area — is ranked by what it buys the question's answer for its
/// work ([`Unit::yield_per_work`]), most first, and the batch runs down the
/// ranks as [`geom_brep::props::quad::batch_end`] says: whole ranks, down to a
/// fixed share of the best and never past the question's budget. So no
/// question fills a batch with an area, or with a round, that it does not
/// need. Empty where nothing can refine or the best rank does not fit.
///
/// **The batch is read off the faces as they stand and what is waited on**,
/// and not off which question left them so or what that cost. So a question
/// asked in parts is walked as it is asked whole, wherever its parts wait on
/// what the whole does. Where they do not, the two may refine in another order
/// and stop at other rounds, each sound: a gate that walks each solid alone,
/// beside a resolution over them all, and a question that weighs an area
/// another did not ([`Waits`]).
fn widest_first<T: Real>(runs: &[FaceRun<T>], spend: Spend, waits: Waits) -> (Vec<Unit>, usize) {
    if waits.flux_first {
        let flux = Waits {
            flux_first: false,
            least: 0.0,
            most: 0.0,
            ..waits
        };
        let (units, slack) = widest_first(runs, spend, flux);
        if !units.is_empty() {
            return (units, slack);
        }
    }
    let mut open: Vec<Unit> = runs
        .iter()
        .enumerate()
        .flat_map(|(slot, run)| run.units(slot, waits))
        .collect();
    open.sort_by(|a, b| b.yield_per_work().total_cmp(&a.yield_per_work()));
    let ranked: Vec<(f64, usize)> = open
        .iter()
        .map(|unit| (unit.yield_per_work(), unit.cost))
        .collect();
    let left = spend.left();
    let (end, taken) = geom_brep::props::quad::batch_end(&ranked, left);
    open.truncate(end);
    open.sort_unstable_by_key(|unit| (unit.slot, unit.part));
    (open, left - taken)
}

/// **A batch's reads** (`(slot, read)`), one of a face's flux and one of its
/// area at most: a face its lane reads whole is read at its unit's round, its
/// window spending its round's cost and an equal share of what the batch left
/// (a ringed lane refines past the round asked while a ring stays undecided,
/// [`RoundWindow`]); a face read per cell is read at the rounds of its
/// cells in the batch, each other cell standing; and an area at its blocks in
/// the batch.
///
/// The share is `slack` over the batch's whole-face windows, a function
/// of the batch's contents alone, so the batch's windows together never
/// pass `slack` past the units' own cost: a batch admits at most what the
/// question has left ([`widest_first`]), whatever its faces' order.
fn batch_reads<T: Real>(
    runs: &[FaceRun<T>],
    units: &[Unit],
    slack: usize,
) -> Vec<(usize, BatchRead)> {
    let windows = units.iter().filter(|unit| unit.part == Part::Whole).count();
    let share = slack / windows.max(1);
    let mut reads: Vec<(usize, BatchRead)> = Vec::new();
    for unit in units {
        let last = reads.last_mut().filter(|(slot, _)| *slot == unit.slot);
        match (unit.part, last) {
            (Part::Whole, _) => reads.push((
                unit.slot,
                BatchRead::Window(
                    RoundWindow::at(unit.round).within(unit.cost.saturating_add(share)),
                ),
            )),
            (Part::Cell(cell), Some((_, BatchRead::Cells(rounds)))) => {
                rounds[cell] = Some(unit.round);
            }
            (Part::Cell(cell), _) => {
                let FaceState::Cells(cells) = &runs[unit.slot].state else {
                    unreachable!("a cell's face is read per cell")
                };
                let mut rounds = vec![None; cells.cells.len()];
                rounds[cell] = Some(unit.round);
                reads.push((unit.slot, BatchRead::Cells(rounds)));
            }
            (Part::Block(block), Some((_, BatchRead::Area(picks)))) => picks.push(block),
            (Part::Block(block), _) => reads.push((unit.slot, BatchRead::Area(vec![block]))),
        }
    }
    reads
}

/// One face's read in a batch ([`batch_reads`]).
#[derive(Clone, Debug)]
enum BatchRead {
    /// The face read whole, over this window.
    Window(RoundWindow),
    /// The face's cells at these rounds.
    Cells(Vec<Option<usize>>),
    /// These blocks of the face's area read finer.
    Area(Vec<usize>),
}

impl BatchRead {
    /// The read as the lane is asked it of `run`, handed what the face holds.
    fn read<'r, T: Real>(&'r self, run: &'r FaceRun<T>) -> FaceRead<'r, T> {
        match self {
            Self::Window(window) => match run.held() {
                None => FaceRead::Window(*window),
                Some(held) => FaceRead::Resume(*window, held),
            },
            Self::Cells(rounds) => FaceRead::Cells(rounds),
            Self::Area(picks) => match run.area() {
                Some(area) => FaceRead::Area(area, picks),
                None => unreachable!("a block's face holds its area"),
            },
        }
    }

    /// What a read that refused outright is charged: the rounds a window
    /// ran (`ran`, [`geom_brep::props::quad::work_spent_by`]), or the
    /// parts' work the batch admitted.
    fn charge<T: Real>(&self, run: &FaceRun<T>, waits: Waits, ran: usize) -> usize {
        let admitted = |part| match (self, part) {
            (Self::Cells(rounds), Part::Cell(cell)) => rounds[cell].is_some(),
            (Self::Area(picks), Part::Block(block)) => picks.contains(&block),
            _ => false,
        };
        match self {
            Self::Window(..) => ran,
            Self::Cells(_) | Self::Area(_) => (run.units(0, waits).iter())
                .filter(|unit| admitted(unit.part))
                .fold(0usize, |sum, unit| sum.saturating_add(unit.cost)),
        }
    }
}

/// **How a walk's faces are decided**: [`decide_faces`]' map, or on the
/// caller's thread ([`decide_faces_serially`], whose docs say when).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaceWalk {
    /// The face map.
    Mapped,
    /// The caller's thread, in the caller's order.
    Serial,
}

/// **A volume certificate at SIGN level** — the enclosure a tier-3
/// gate decided its +V invariant on, and the faces' rounds as the walk
/// left them.
///
/// The level is the TYPE (D9 row 0): there is no volume number to
/// read here, because a quadrature stopped at the round its caller's
/// certification was complete has not computed one. A caller that
/// wants the number asks for it under its own predicate —
/// [`Self::measure`] — and pays only the rounds that were not already
/// run.
///
/// **Its faces stand where the deciding walk left them, which is not
/// where the number would.** The walk refines widest first while the
/// decision is open ([`walk_set`]), so a face or cell can stand past
/// where [`crate::mass_properties`] would have stopped it. Its
/// continuation keeps those narrower enclosures and refines on from
/// them.
///
/// # The refusal rule, stated once
///
/// **A reading of this certificate refuses as the door does**, and the
/// two must agree. A face refused outright (a degenerate lever, an
/// unsupported chart, a poisoned bracket) at its first reading leaves no enclosure
/// and no certificate; one refused at a later round stands at the
/// enclosure it held ([`FaceStop::Refused`]), and a reading that needs it
/// refuses, the first such face in arena order. A face whose lane stopped
/// short of a resolution still has a sound enclosure: it is read as data,
/// and the measurement's [`Stop`] says the resolution went unmet. Every
/// site below points here rather than restating it.
///
/// # The lane rides with it
///
/// A certificate is continued through the lane it was derived through
/// — [`QuadLane::certified`] from a certified door, `None` from a
/// `_structural` one — so [`Self::measure`] reads the same
/// quadrature the check read, at whatever scalar the door was called
/// at. A certificate derived with no lane has no round left open (every
/// face is closed-form, finished at round 0), so its continuation is
/// the fold of what it already holds. The lane measures; a sign read off
/// the certificate is certified through the scalar's own lane either way
/// ([`Round::certify`]).
pub struct SignCertificate<'b, T: AtRestPolicy> {
    body: &'b Body<T>,
    band: Band,
    tol: Tol,
    quad: Option<T::QuadLane>,
    runs: Vec<FaceRun<T>>,
    /// What the question the certificate is walked under may spend, and
    /// has spent ([`Self::ask`]).
    spend: Spend,
    /// What that question's answer waited on when the walk last asked.
    waits: Waits,
}

impl<'b, T: AtRestPolicy> SignCertificate<'b, T> {
    /// `faces` read first, in the caller's order: the reading of a
    /// question that may spend `budget`, its faces decided as `walk`
    /// says. The reading runs whatever it costs: the budget is a multiple
    /// of it, or the kernel's own constant past it ([`Budget`]). The
    /// faces' seam regions are read here,
    /// once.
    ///
    /// # Errors
    ///
    /// [`MassPropsError`] where a face has no enclosure, or
    /// [`MassPropsError::Budget`] before anything is read, where the
    /// budget is under one reading.
    pub(crate) fn first_read(
        body: &'b Body<T>,
        faces: &[FaceKey],
        band: Band,
        tol: Tol,
        quad: Option<T::QuadLane>,
        walk: FaceWalk,
        budget: Budget,
    ) -> Result<Self, MassPropsError> {
        let entered = EnteredFaces::none(body);
        Self::first_read_over(&entered, faces, band, tol, quad, walk, budget)
    }

    /// [`Self::first_read`] of the body whose faces `entered` holds,
    /// each of those read over its entries.
    ///
    /// # Errors
    ///
    /// As [`Self::first_read`].
    pub(crate) fn first_read_over(
        entered: &EnteredFaces<'b, T>,
        faces: &[FaceKey],
        band: Band,
        tol: Tol,
        quad: Option<T::QuadLane>,
        walk: FaceWalk,
        budget: Budget,
    ) -> Result<Self, MassPropsError> {
        let body = entered.body;
        budget
            .of_reading(0)
            .map_err(|readings| MassPropsError::Budget { readings })?;
        let hook = round_hook(quad);
        let refs = References::of(body, faces.iter().copied(), band, quad, Some(entered));
        let run = |&face_key: &FaceKey| {
            face_flux(
                body,
                face_key,
                band,
                &hook,
                tol,
                entered
                    .faces
                    .get(face_key)
                    .map_or(FaceRead::First, FaceRead::Entered),
                &refs,
                None,
            )
        };
        let runs = match walk {
            FaceWalk::Mapped => decide_faces(faces, run),
            FaceWalk::Serial => decide_faces_serially(faces, run),
        }?;
        let mut certificate = Self::of_runs(body, band, tol, quad, runs);
        // The rounds that a ring took to be decided with it.
        let spent =
            (certificate.runs.iter()).fold(0usize, |sum, run| sum.saturating_add(run.spent()));
        certificate.spend = Spend::opened(budget, certificate.reading(), spent)
            .map_err(|readings| MassPropsError::Budget { readings })?;
        Ok(certificate)
    }

    /// The certificate holding `runs`, under no question yet.
    fn of_runs(
        body: &'b Body<T>,
        band: Band,
        tol: Tol,
        quad: Option<T::QuadLane>,
        runs: Vec<FaceRun<T>>,
    ) -> Self {
        Self {
            body,
            band,
            tol,
            quad,
            runs,
            spend: Spend::default(),
            waits: Waits::FLUX,
        }
    }

    /// **The work of reading the certificate's surface once**: every
    /// quadrature face's round 0, the unit a caller's budget is a
    /// multiple of.
    fn reading(&self) -> usize {
        self.runs
            .iter()
            .fold(0usize, |sum, run| sum.saturating_add(run.reading()))
    }

    /// **A new question on the faces as they stand**, which may spend
    /// `budget` from here: the rounds already run cost it nothing.
    ///
    /// # Errors
    ///
    /// [`MassPropsError::Budget`] where the budget is under one reading.
    fn ask(&mut self, budget: Budget) -> Result<(), MassPropsError> {
        let budget = budget
            .of_reading(self.reading())
            .map_err(|readings| MassPropsError::Budget { readings })?;
        self.spend = Spend { budget, spent: 0 };
        Ok(())
    }

    /// The first face, in the runs' order, that a later round refused
    /// outright and that stands at the enclosure it held
    /// ([`FaceStop::Refused`]).
    fn held_refusal(&self) -> Option<MassPropsError> {
        self.runs.iter().find_map(|run| run.refused().cloned())
    }

    /// The properties as they stand, as properties whose `volume_pad`
    /// and `area_pad` are its half-widths.
    pub(crate) fn props(&self) -> MassProperties<T> {
        fold_runs(&self.runs)
    }

    /// Why a walk over this certificate stopped refining: [`Stop::Wall`]
    /// where something the answer waits on could still be refined, which only
    /// the budget stops ([`widest_first`]), else [`Stop::Floor`].
    fn ran_out(&self) -> Stop {
        if (self.runs.iter()).any(|run| !run.units(0, self.waits).is_empty()) {
            Stop::Wall
        } else {
            Stop::Floor
        }
    }

    /// **A deciding predicate over this certificate's faces**, walked on
    /// from where they stand: refined widest first within the question's
    /// budget ([`walk_set`]), until the predicate settles
    /// ([`Stop::Settled`]), or no narrower enclosure could settle it, or
    /// the question can refine no further ([`Stop::Wall`] where its budget
    /// ran out, [`Stop::Floor`] where no face or cell could refine).
    /// [`Settle::Sign`] is [`role_walk_set`]'s, certified through the
    /// scalar's own lane, and stops at [`Stop::Band`] where no narrower
    /// enclosure helps; a claim on the volume is [`claim_walk`]'s, and
    /// refuses there.
    ///
    /// # Errors
    ///
    /// [`MassPropsError`] where a predicate's margin is poisoned, a face
    /// the decision needs refused, or the model does not determine a claim
    /// ([`MassPropsError::Undetermined`]).
    ///
    /// # Panics
    ///
    /// On [`Settle::Resolution`], which decides nothing and is no walk's
    /// question: its callers size the faces instead.
    pub(crate) fn settle_on(&mut self, settle: Settle<T>) -> Result<Stop, MassPropsError> {
        match settle {
            Settle::Resolution(len) => {
                unreachable!("a resolution of {len:?} sizes faces; it is no walk's question")
            }
            Settle::Sign { name } => {
                let Some(role) = role_walk_set(&mut [&mut *self], name).pop() else {
                    unreachable!("a role walk over one member reads one role")
                };
                match role {
                    Ok(role) => Ok(Stop::Settled(SettleVerdict::Sign(role))),
                    Err(RoleWalkRefusal::Refused(refusal)) => Err(refusal),
                    Err(RoleWalkRefusal::Poisoned(last)) => {
                        let Some(cause) = last.escalation() else {
                            unreachable!("a poisoned reading holds an escalation")
                        };
                        Err(MassPropsError::Poisoned { cause })
                    }
                    Err(RoleWalkRefusal::Unread { in_band: true, .. }) => Ok(Stop::Band),
                    Err(RoleWalkRefusal::Unread { .. }) => Ok(self.ran_out()),
                }
            }
            Settle::AtMost { .. } | Settle::AtLeast { .. } | Settle::Contains { .. } => {
                let Some(claim) = Claim::of(settle) else {
                    unreachable!("each of these is a claim on the volume")
                };
                claim_walk(self, claim)
            }
        }
    }
}

/// **What a volume's sign is read off at a scalar** ([`volume_sign`]).
pub(crate) enum VolumeSignRead<L> {
    /// The role walk's own sum, through the scalar's own sign read: at a
    /// scalar whose sums are enclosures (`Interval`, `Sym<Interval>`).
    /// Every decision on the walk's path decided or refused, so the sum
    /// is interval arithmetic along branches every member of the box
    /// takes. Its value channel brackets each coordinate as the
    /// re-derivation does, and is not reliably tighter; what keeps a
    /// parameter the faces share is the expression the symbolic tier
    /// reads through the read door, which only the walk's own sum has.
    OwnSum,
    /// The walk's round re-derived in interval arithmetic ([`rederive`])
    /// through the scalar's own lane, held here: at a scalar that rounds
    /// (`f64`, `Sym<f64>`, a probe), whose sums round with no pad to say
    /// so, and whose stored body the re-derivation lifts exactly.
    Rederived(L),
    /// At the scalar's base ([`roles_at_base`]): a dual,
    /// whose lane holds no values.
    AtBase,
}

/// **What a volume's sign is read off at scalar `T`**, read off the
/// scalar's own facts, so no scalar can state one and be another: a
/// scalar with no quadrature lane is a dual
/// ([`AtRestPolicy::quad_lane`]: `None` is a dual's only answer), whose
/// roles are its base's; otherwise its sums are enclosures or round
/// ([`sums_enclose`]).
pub(crate) fn volume_sign<T: AtRestPolicy>() -> VolumeSignRead<T::QuadLane> {
    let Some(lane) = T::quad_lane() else {
        return VolumeSignRead::AtBase;
    };
    if sums_enclose::<T>() {
        VolumeSignRead::OwnSum
    } else {
        VolumeSignRead::Rederived(lane)
    }
}

/// **Whether scalar `T`'s own sums are enclosures**
/// ([`geom_core::Witness::Exact`]), so that a certified reading is the
/// walk's own. Where they round, it is taken again in interval arithmetic
/// over the stored geometry.
fn sums_enclose<T: Real>() -> bool {
    T::WITNESS == geom_core::Witness::Exact
}

/// **A walk's runs re-derived where the scalar reads its volume so**
/// ([`VolumeSignRead::Rederived`], [`rederive`]); `None` at a scalar whose
/// sums are enclosures, whose own sums are what a decision reads, and at
/// a dual.
fn rederived_round<T: AtRestPolicy>(
    body: &Body<T>,
    band: Band,
    tol: Tol,
    runs: &[FaceRun<T>],
) -> Option<Result<Rederived, MassPropsError>> {
    match volume_sign::<T>() {
        VolumeSignRead::Rederived(lane) => Some(lane.rederive(body, band, tol, runs, true)),
        VolumeSignRead::OwnSum | VolumeSignRead::AtBase => None,
    }
}

/// **A certified read's role**, or why it has none: decided, poisoned,
/// open (the enclosure's width is the body's, or the box's), or
/// unresolved by `limit`, a limit of how the volume was measured.
fn certified_of(read: RoleRead, limit: Option<SignLimit>) -> Certified {
    match (read, limit) {
        (RoleRead::Decided(role), _) => Certified::Role(role),
        (RoleRead::Unread(unread), _) if unread.poisoned() => Certified::Poisoned(unread),
        (RoleRead::Unread(unread), None) => Certified::Open(unread),
        (RoleRead::Unread(unread), Some(limit)) => Certified::Unresolved(unread, limit),
    }
}

/// **One round of a sign walk, as its `settle` reads it**: the walk's
/// own sums, and, at a scalar that rounds, the same round re-derived in
/// interval arithmetic.
///
/// What certifies the round's sign is the scalar's
/// ([`volume_sign`]). Where the scalar's sums are
/// enclosures, the walk's sums ([`MassProperties::reading`]) are the
/// certified value and [`Self::certify`] reads its sign off them.
/// Where they round (at `f64` a closed-form face's flux and the fold
/// round with no pad to say so), [`Self::certify`] reads the role off the
/// re-derivation, which encloses the divergence sum of the stored
/// geometry about a corner of the body ([`rederive`], [`certify_role`]).
pub(crate) struct Round<'r, 'b, T: AtRestPolicy> {
    body: &'b Body<T>,
    band: Band,
    tol: Tol,
    runs: &'r [FaceRun<T>],
}

impl<T: AtRestPolicy> Round<'_, '_, T> {
    /// The walk's own sums at this round.
    pub(crate) fn props(&self) -> MassProperties<T> {
        fold_runs(self.runs)
    }

    /// The walk's own sum as check 7 reads its sign where the scalar's
    /// sums are enclosures ([`VolumeSignRead::OwnSum`]), and the limit a
    /// straddle of it is unresolved by.
    ///
    /// A quadrature's enclosure is a limit of the measurement; a sum with
    /// none is the certified value, whose width is the body's or the
    /// box's.
    fn own_sum(&self) -> (SignReading<T>, Option<SignLimit>) {
        let props = self.props();
        let limit = props.quadrature.map(|_| SignLimit::Quadrature);
        (props.reading(), limit)
    }

    /// The role this round certifies under `name`, by the scalar's
    /// ([`volume_sign`]): where its sums are enclosures, the sign of its
    /// own sum ([`read_sign`]); where they round, off the round's
    /// interval re-derivation through the scalar's own lane
    /// ([`certify_role`]). A record names the check it certifies, not the
    /// read, so a witness that rounds and its leaf over a box record one
    /// check under one name.
    ///
    /// # Panics
    ///
    /// At a dual, whose roles [`role_walk_set`] reads at the base before
    /// it walks any round.
    pub(crate) fn certify(&self, name: geom_core::Predicate) -> Certified {
        match volume_sign::<T>() {
            VolumeSignRead::OwnSum => {
                let (volume, limit) = self.own_sum();
                certified_of(read_sign(volume, name), limit)
            }
            VolumeSignRead::Rederived(lane) => certify_role(
                |tight| {
                    lane.rederive(self.body, self.band, self.tol, self.runs, tight)
                        .map(|r| (SignReading::Exact(r.volume), r.limit()))
                },
                name,
            ),
            VolumeSignRead::AtBase => {
                unreachable!("a dual's role is its base's read (role_walk_set)")
            }
        }
    }
}

/// **A volume as a role read takes it.**
#[derive(Clone, Copy, Debug)]
pub(crate) enum SignReading<U: Real> {
    /// One value: a sum with no quadrature beside it, or an interval,
    /// whose own width the decision already reads.
    Exact(U),
    /// A closed sum beside the quadrature's enclosure.
    Beside(U, Interval),
}

impl<T: Real> MassProperties<T> {
    /// This sum as a role read takes it. One value is not an exact one:
    /// its rounding is its reader's to enclose ([`certify_role`]).
    pub(crate) fn reading(&self) -> SignReading<T> {
        match self.quadrature {
            None => SignReading::Exact(self.closed.volume),
            Some(q) => SignReading::Beside(self.closed.volume, q.volume),
        }
    }
}

/// **How far a volume lies past its closed sum**, `(lo, hi)`: the
/// quadrature's ends, zero with none, and `NaN` for a refused enclosure,
/// so a margin carrying one is poisoned.
fn past_the_closed_sum(quadrature: Option<Interval>) -> (f64, f64) {
    quadrature.map_or((0.0, 0.0), |q| {
        q.ends().map_or((f64::NAN, f64::NAN), Ends::pair)
    })
}

/// A role read that decided no role: the one decision, zero or
/// escalated.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RoleUnread(Result<Classified, Indeterminate>);

impl RoleUnread {
    /// The escalation the read hit.
    pub(crate) fn escalation(&self) -> Option<Indeterminate> {
        self.0.err()
    }

    /// Whether the margin was poisoned (a NaN): no enclosure decides it.
    pub(crate) fn poisoned(&self) -> bool {
        self.escalation()
            .is_some_and(|cause| cause.margin.is_invalid())
    }

    /// Whether this read is a zero volume, a verdict: the volume and both
    /// ends of any quadrature beside it read zero. A bracket with an end
    /// off zero and no role is a volume left unmeasured, and escalates.
    pub(crate) fn reads_zero(&self) -> bool {
        self.0.is_ok()
    }

    /// `shell`'s refusal for this read.
    pub(crate) fn refusal(self, shell: ShellKey) -> ShellClassifyError {
        match self.0 {
            Ok(verdict) => ShellClassifyError::ZeroVolume { shell, verdict },
            Err(source) => ShellClassifyError::Escalated { shell, source },
        }
    }
}

/// **The bandless sign read** (D10): `reading`'s sign alone
/// ([`Margin::sign_of`] against [`Band::enclosure_sign`]), in **one
/// decision**. A quadrature beside the closed sum is read at both its ends
/// ([`Margin::less_between`]), so a sign is the one that both ends give:
/// where they give none, one escalation over the bracket. It is never
/// final, since a tighter bracket may decide it, and over a box it says
/// that a narrower one may
/// ([`MarginDiag::over_a_box`](geom_core::MarginDiag::over_a_box)). No length is held against a tolerance: a certified
/// enclosure on one side of zero is that role however thin the body. The
/// margin it records is the volume's own.
pub(crate) fn read_sign<U: Decide>(
    reading: SignReading<U>,
    name: geom_core::Predicate,
) -> RoleRead {
    let name = geom_core::Handed(name);
    let band = Band::enclosure_sign();
    let decided = match reading {
        SignReading::Exact(volume) => {
            crate::validate::decide_reported(name, Margin::sign_of(volume), band)
        }
        SignReading::Beside(closed, quadrature) => {
            // The volume is the closed sum less what lies past it, negated.
            let (lo, hi) = past_the_closed_sum(Some(quadrature));
            let volume = Margin::sign_of(closed).less_between(-hi, -lo);
            crate::validate::decide_reported(name, volume, band)
        }
    };
    match decided {
        Ok(Decided {
            sign,
            margin,
            predicate,
        }) => match sign {
            Sign::Positive => RoleRead::Decided(ShellRole::Outer),
            Sign::Negative => RoleRead::Decided(ShellRole::Void),
            Sign::Zero => RoleRead::Unread(RoleUnread(Ok(Classified {
                margin,
                band,
                predicate,
            }))),
        },
        Err(source) => RoleRead::Unread(RoleUnread(Err(source))),
    }
}

/// What [`read_sign`] read.
#[derive(Clone, Copy, Debug)]
pub(crate) enum RoleRead {
    /// The sign decided the role.
    Decided(ShellRole),
    /// It did not.
    Unread(RoleUnread),
}

/// What a certified role read concluded.
#[derive(Clone, Debug)]
pub(crate) enum Certified {
    /// The role, decided on the certified enclosure.
    Role(ShellRole),
    /// No role: the certified enclosure holds zero, taken about the body
    /// with every face in closed form, so its width is the body's own
    /// rounding — the kernel's or the file's, since a body whose pairs
    /// are definite holds a volume clear of that rounding.
    Open(RoleUnread),
    /// No role, and the read's width is a limit of how it was measured,
    /// not the body's ([`SignLimit`]): the sign is unresolved.
    Unresolved(RoleUnread, SignLimit),
    /// The interval re-derivation refused a face.
    Refused(MassPropsError),
    /// No role: the margin was poisoned ([`RoleUnread::poisoned`]),
    /// which no enclosure decides.
    Poisoned(RoleUnread),
}

/// **Why a volume's sign is unresolved where the body is not at fault**:
/// a limit of how the volume was measured, which no change to the part
/// is known to move.
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph as its home). A Rust
/// caller can already name and match it — `pncad` re-exports `topo`
/// whole — and the Python door says which refusal it rides in
/// (`sign_unresolved`, `volume_sign_unresolved`) and carries its
/// sentence, which names the limit. Publishing it owes the CUR3 property
/// row `carried_refusal_payloads_are_matchable_through_the_prelude` and a
/// Python word per arm, both the façade crate's to write.
///
/// **The falsifier is a Python caller who must tell a world-origin
/// width from a quadrature's** without reading the sentence. When the
/// façade carries the reading, delete this paragraph and the disposition
/// row with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SignLimit {
    /// A face that could not be read about its shell's own point kept
    /// the width of its read about the world origin, so the enclosure's
    /// width may be the body's distance from the origin.
    WorldOrigin,
    /// A curved face's quadrature enclosure was still open at the last
    /// round its schedule runs.
    Quadrature,
}

impl SignLimit {
    /// What left the sign unresolved, in words, after "the sign of … volume
    /// cannot be read: ".
    #[must_use]
    pub fn words(self) -> &'static str {
        match self {
            Self::WorldOrigin => {
                "its enclosure holds zero, and a face that could not be measured about the \
                 body itself keeps the width it was measured with far from the world origin"
            }
            Self::Quadrature => {
                "its enclosure still holds zero at the last round a curved face's \
                 quadrature runs"
            }
        }
    }

    /// The sentence of a solid whose volume's sign is not read, ended in
    /// `ending`: [`Self::ending`], or a door's own where it has more that
    /// helps.
    pub(crate) fn unread_volume(
        self,
        f: &mut core::fmt::Formatter<'_>,
        volume: Option<(f64, f64)>,
        ending: &str,
    ) -> core::fmt::Result {
        write!(
            f,
            "the sign of a solid's volume cannot be read: {}",
            self.words()
        )?;
        if let Some((lo, hi)) = volume {
            write!(f, "; the volume lies in [{lo:e}, {hi:e}] m³")?;
        }
        write!(f, ". {ending}")
    }

    /// The refusal's ending: a capability limit, never a defect.
    #[must_use]
    pub fn ending(self) -> &'static str {
        match self {
            Self::WorldOrigin => "Recourse: model the part nearer the origin",
            Self::Quadrature => geom_core::NOT_YET_ENDING,
        }
    }

    /// [`Self::ending`] as an [`geom_brep::recourse::End`]: every limit of
    /// how the volume is measured stands as a limit no tolerance moves,
    /// beside its words.
    #[must_use]
    pub fn end(self) -> geom_brep::recourse::End<'static> {
        geom_brep::recourse::End::Text(self.ending().into(), Ok(geom_core::ladder::Refusal::Limit))
    }
}

/// **A role, certified, at a scalar that rounds**: read off `interval`,
/// the walk's faces re-derived in interval arithmetic through the
/// scalar's own lane. A scalar whose sums are enclosures reads its own
/// sum's sign, and a dual its base's; neither comes here
/// ([`Round::certify`]).
///
/// **The sign alone decides** (D10: the volume's sign is certified by its
/// enclosure alone, never held against the band): every read is
/// [`read_sign`]'s, so an enclosure wholly on one side of zero is that
/// role however thin the body.
///
/// The re-derivation encloses the divergence sum about a vertex of the
/// body ([`rederive`] says which value, and which faces it reads off the
/// stored geometry and which off the quadrature). One that holds zero is
/// [`Certified::Open`] where every face was taken about the body in
/// closed form, its width the body's own rounding, and
/// [`Certified::Unresolved`] where a face kept its world-origin width or
/// a quadrature face its last round's ([`SignLimit`]).
///
/// `interval(tight)` is read in two stages, so a decision costs one read
/// of each face wherever one suffices. Untight (`false`), a quadrature
/// face is the walk's own enclosure less `c · A⃗`, no new quadrature; a
/// role it decides stands, the enclosure being sound. Only where it
/// leaves the sign open at a world-origin width is `interval(true)` read,
/// which measures those faces again about the vertex.
pub(crate) fn certify_role(
    interval: impl Fn(bool) -> IntervalRead,
    name: geom_core::Predicate,
) -> Certified {
    let read = |tight| match interval(tight) {
        Err(source) => Certified::Refused(source),
        Ok((exact, limit)) => certified_of(read_sign(exact, name), limit),
    };
    match read(false) {
        Certified::Unresolved(_, SignLimit::WorldOrigin) => read(true),
        certified => certified,
    }
}

/// An interval re-derivation as a role read takes it: its volume, and
/// what an enclosure of it holding zero is a limit of ([`Rederived`]).
pub(crate) type IntervalRead = Result<(SignReading<Interval>, Option<SignLimit>), MassPropsError>;

/// The interval signature of a closed form read about a centre
/// ([`QuadLane`]'s `closed_form`).
type ClosedFormAt<T> = fn(
    &Surface<T>,
    &[Vec<LoopEdge<T>>],
    &[Point3<T>],
    geom_brep::FaceSense,
    Band,
    Point3<Interval>,
    Option<((Interval, Interval), Point3<Interval>)>,
) -> Result<(FaceContribution<Interval>, bool), PropsError>;

/// **A closed-form face's flux about `from`, its shell's reference**, as
/// [`rederive_faces`] reads it, and whether it was read there
/// (recentred). The closed form read again about `from` decides its
/// inventory again there, at the interval's rounding about that point,
/// and may read it in band where the walk decided it: the face is then
/// read about the world origin, where a refusal the face itself earns
/// refuses, and carried to `from` by its vector area, at the world-origin
/// width. A closed-form face is bounded by no spiric, so its loops'
/// vector area has a closed form.
fn closed_form_or_carried<T: Decide>(
    closed_form: impl Fn(
        &Surface<T>,
        &[Vec<LoopEdge<T>>],
        &[Point3<T>],
        geom_brep::FaceSense,
        Band,
        Point3<Interval>,
        Option<((Interval, Interval), Point3<Interval>)>,
    ) -> Result<(FaceContribution<Interval>, bool), PropsError>,
    surface: &Surface<T>,
    loops: &[Vec<LoopEdge<T>>],
    held: &[Point3<T>],
    sense: geom_brep::FaceSense,
    band: Band,
    from: Point3<Interval>,
) -> Result<(FaceContribution<Interval>, bool), PropsError> {
    if let Ok(read) = closed_form(surface, loops, held, sense, band, from, None) {
        return Ok(read);
    }
    let (origin, _) = closed_form(surface, loops, held, sense, band, Point3::origin(), None)?;
    let (carried, _) = closed_form(
        surface,
        loops,
        held,
        sense,
        band,
        from,
        Some(((origin.flux, origin.area), Point3::origin())),
    )?;
    Ok((carried, false))
}

/// **A walk's runs re-derived in interval arithmetic**, each face about
/// the vertex `c` the walk read it about ([`corner_of`]: its shell's, or
/// its carried quadrature region's, whose first face takes the region's
/// carry), `(volume, surface area)`,
/// whether every face was taken about its `c`, and whether a face was
/// read off its quadrature ([`Rederived`]).
///
/// **Only at a scalar that rounds** ([`VolumeSignRead::Rederived`]): its
/// lift ([`QuadLane::lift`]) embeds one stored body exactly, so the
/// re-derivation reads the exact value of that body's geometry, which the
/// walk's own sums round. Over a box the same lift brackets each
/// coordinate and drops the expression the faces share, so a scalar
/// whose sums are enclosures reads its walk's own sum instead
/// ([`Round::certify`]) and never asks this.
///
/// **What the volume encloses**:
/// - **a shell of planes bounded by lines** ([`shell_polygons`]): the
///   exact volume its faces' closure rings bound read through their
///   records, summed with no rounding ([`quad_lane::exact_record_volume`]),
///   as an interval a few ulps wide; where a point is not exact, each face's
///   own reading in interval arithmetic
///   ([`quad_lane::polygon_face_about`]), which encloses the same value;
/// - **otherwise** the divergence sum about `c` of the faces as stored:
///   each closed-form face's flux about `c` from its surface and loops
///   lifted exactly and moved by `−c` (a plane's record is read as stored:
///   [`geom_brep::props::planar_face_about`]), and each quadrature face measured
///   again about `c`, at the round the walk reached
///   (`quad_lane::cut_face_rounds`: a cylinder's position term taken as
///   `(origin − c)·A⃗`, a patch's control net carried by `−c`). A loop
///   closes only to the rounding of its carriers' ends, and a fan reads
///   that gap at the face's length times its lever
///   (`work/nearpoint/a-fan-over-carrier-ends-reads-an-ulp-gap-at-the-faces-length-times-its-lever.md`).
///
/// Taken about a point of its shell, no face's width is scaled by the
/// body's distance from the world origin. A quadrature face whose lane
/// refuses about `c` keeps the enclosure the walk measured, which is
/// about `c` already; a closed-form face read again at the interval
/// scalar that refuses about `c` (its inventory read again there in
/// band, which only a scalar that rounds or a plane reaches) is read
/// about the world origin and carried to `c` by its vector area,
/// unrecentred. A walk with no
/// faces is the zero sum, unrecentred.
///
/// # Errors
///
/// The property layer's refusal of a face whose closed form does not
/// hold at the interval scalar — the face's geometry read with no
/// rounding to hide behind, which can leave a classification open that
/// a walk's scalar that rounds decided.
fn rederive<T: geom_core::Certifies>(
    body: &Body<T>,
    band: Band,
    tol: Tol,
    lane: QuadLane<T>,
    runs: &[FaceRun<T>],
    tight: bool,
) -> Result<Rederived, MassPropsError> {
    if runs.is_empty() {
        return Ok(Rederived {
            volume: Interval::zero(),
            area: Interval::zero(),
            recentred: false,
            quadrature: false,
        });
    }
    if let Some(polygons) = shell_polygons(body, lane, runs)? {
        return rederive_polygons(lane, &polygons, runs);
    }
    rederive_faces(body, band, tol, lane, runs, tight)
}

/// [`rederive`] face by face, each about the point `c` the walk read it
/// about ([`corner_of`]), which every run's enclosure is about already,
/// and each carried region's first face with its carry ([`References`]).
fn rederive_faces<T: geom_core::Certifies>(
    body: &Body<T>,
    band: Band,
    tol: Tol,
    lane: QuadLane<T>,
    runs: &[FaceRun<T>],
    tight: bool,
) -> Result<Rederived, MassPropsError> {
    let (mut flux, mut area) = (Interval::zero(), Interval::zero());
    let mut recentred = true;
    let mut quadrature = false;
    for run in runs {
        let face = body.proven_face(run.face);
        let surface = face.expect_described();
        #[cfg(any(test, feature = "test-support"))]
        read_points::note(
            body,
            run.face,
            matches!(run.about, ReadAbout::Region { .. }),
        );
        // A carried region's first face takes its carry on every read
        // below but the walk's own enclosure, which holds it already.
        let carry = run.about.carry().unwrap_or_else(Interval::zero);
        let (f, a) = match run.contribution.enclosure() {
            Some(enclosure) => {
                // The quadrature again, about `from`, at the round the
                // walk reached; failing that, the walk's own enclosure,
                // which is about `from` already.
                let flat = flat_loops(face)?;
                let untight = || PropsError::QuadratureUnsupported {
                    what: "the untight read keeps the walk's enclosure",
                };
                let about = Some(corner_of(lane, run));
                let sense = face.record().sense;
                let rerun = match &run.state {
                    _ if !tight => Err(untight()),
                    FaceState::Quad {
                        taken,
                        area_taken,
                        held,
                        ..
                    } => {
                        let at = |round| {
                            lane.cut_face_rounds(
                                body,
                                surface,
                                sense,
                                &flat,
                                band,
                                tol,
                                RoundWindow::at(round),
                                held.as_deref().cloned(),
                                about,
                                None,
                            )
                        };
                        at(*taken).and_then(|run| {
                            let area = if taken == area_taken {
                                run.bounds.area
                            } else {
                                at(*area_taken)?.bounds.area
                            };
                            Ok((run.bounds.flux, area))
                        })
                    }
                    // Each cell again at the round its kept enclosure was
                    // read at.
                    FaceState::Cells(cells) => {
                        let rounds: Vec<Option<usize>> = cells
                            .cells
                            .iter()
                            .map(|cell| cell.map(|cell| cell.kept.round))
                            .collect();
                        lane.cut_face_cells(
                            body,
                            surface,
                            sense,
                            &flat,
                            band,
                            tol,
                            CellRounds::Each(&rounds),
                            about,
                        )
                        .and_then(|read| {
                            let read = read.ok_or_else(untight)?;
                            // The area as the walk read it, or afresh off a
                            // face that has moved since.
                            let area = match &cells.area {
                                Some(area) if area.is_current() => area.enclosure(),
                                Some(area) => lane
                                    .cut_face_area(body, surface, &flat, band, (area, &[]), about)?
                                    .enclosure(),
                                None => return Err(untight()),
                            };
                            let flux = read
                                .cells
                                .iter()
                                .flatten()
                                .fold(read.rest, |f, c| f + c.flux);
                            Ok((flux, area))
                        })
                    }
                    FaceState::Closed | FaceState::Area(_) => {
                        unreachable!(
                            "a face holding a quadrature enclosure is in a quadrature state"
                        )
                    }
                };
                quadrature = true;
                match rerun {
                    Ok((flux, area)) => (flux + carry, area),
                    Err(_) => enclosure,
                }
            }
            None => {
                let (read, moved) = lifted_closed_form(body, band, lane, run)?;
                recentred &= moved;
                read
            }
        };
        flux = flux + f;
        area = area + a;
    }
    Ok(Rederived {
        volume: flux / Interval::from_f64(3.0),
        area,
        recentred,
        quadrature,
    })
}

/// **A closed-form face's flux and area read again at the interval
/// scalar** about the point its run was read about, with its region's
/// carry ([`closed_form_or_carried`]), and whether it was read there.
///
/// It is read off the log, for every caller: ledger row F48
/// (`docs/predicate-dimension-audit.md`) says why, and what its
/// decisions still steer.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped (ledger row F48): a closed-form face asked a second time at the interval scalar for check 7, its premises already on the log"
)]
fn lifted_closed_form<T: geom_core::Certifies>(
    body: &Body<T>,
    band: Band,
    lane: QuadLane<T>,
    run: &FaceRun<T>,
) -> Result<((Interval, Interval), bool), MassPropsError> {
    geom_core::k_stats::unlogged("F48", || {
        let face = body.proven_face(run.face);
        let (c, moved) = closed_form_or_carried(
            |surface, loops, points, same_sense, band, about, cap| {
                (lane.closed_form)(surface, loops, points, same_sense, band, about, cap)
            },
            face.expect_described(),
            &face_loops(face)?,
            &face_tips(face)?,
            face.sense(),
            band,
            corner_of(lane, run),
        )
        .map_err(|source| MassPropsError::Face {
            face: run.face,
            source,
        })?;
        let carry = run.about.carry().unwrap_or_else(Interval::zero);
        Ok(((c.flux + carry, c.area), moved))
    })
}

/// A face's loops as the polygons of their closure, in traversal order,
/// the outer loop first ([`vertex_rings`]).
type Rings = Vec<Vec<Point3<Interval>>>;

/// A plane face read as its polygon: its [`Rings`], the points its anchor
/// is taken over ([`geom_brep::props::anchor_points`]), and its plane
/// record's stored origin and normal, lifted.
type PlanePolygon = (
    Rings,
    Vec<Point3<Interval>>,
    Point3<Interval>,
    geom_core::Vec3<Interval>,
);

/// **A shell read as the polygons of its loops' closure**: every run's
/// face as its closure rings ([`vertex_rings`]), the same closure every
/// face's reading takes (`[geom-brep.face-anchored.closed]`), with the
/// points its anchor is taken over and its record's origin and normal,
/// lifted through `lane`; or `None` where any face is not a plane bounded
/// by lines, whose terms then have no exact sum.
///
/// The volume read off these polygons is each face read through its
/// record with its strip, summed without rounding
/// ([`quad_lane::exact_record_volume`]).
fn shell_polygons<T: geom_core::Certifies>(
    body: &Body<T>,
    lane: QuadLane<T>,
    runs: &[FaceRun<T>],
) -> Result<Option<Vec<PlanePolygon>>, MassPropsError> {
    let lift = |v: geom_core::Vec3<T>| {
        geom_core::Vec3::new(lane.lift(v.x), lane.lift(v.y), lane.lift(v.z))
    };
    let mut polygons = Vec::with_capacity(runs.len());
    for run in runs {
        let face = body.proven_face(run.face);
        let surface = face.expect_described();
        let loops = flat_loops(face)?;
        let anchor = lifted_anchor_points(&loops, lane);
        match (vertex_rings(surface, &loops, lane)?, surface) {
            (
                Some(rings),
                &Surface::Plane {
                    frame: plane_frame, ..
                },
            ) => {
                let origin = plane_frame.origin();
                let origin = Point3::new(
                    lane.lift(origin.x),
                    lane.lift(origin.y),
                    lane.lift(origin.z),
                );
                polygons.push((rings, anchor, origin, lift(plane_frame.axis())))
            }
            _ => return Ok(None),
        }
    }
    Ok(Some(polygons))
}

/// A face's loops' anchor points ([`geom_brep::props::anchor_points`]),
/// the points every reading of the face takes its anchor over, lifted
/// through `lane`.
pub(crate) fn lifted_anchor_points<T: geom_core::Certifies>(
    loops: &[FlatLoop<T>],
    lane: QuadLane<T>,
) -> Vec<Point3<Interval>> {
    loops
        .iter()
        .flat_map(|(edges, _)| geom_brep::props::anchor_points(edges))
        .map(|p| Point3::new(lane.lift(p.x), lane.lift(p.y), lane.lift(p.z)))
        .collect()
}

/// [`rederive`] over [`shell_polygons`]: the exact volume the faces'
/// closure rings bound read through their records
/// ([`quad_lane::exact_record_volume`]) wherever every point is exact;
/// otherwise each face's flux about its shell's `c` ([`corner_of`],
/// [`quad_lane::polygon_face_about`]). The area is the faces' own,
/// either way.
fn rederive_polygons<T: geom_core::Certifies>(
    lane: QuadLane<T>,
    polygons: &[PlanePolygon],
    runs: &[FaceRun<T>],
) -> Result<Rederived, MassPropsError> {
    let (mut flux, mut area) = (Interval::zero(), Interval::zero());
    for ((rings, anchor, origin, normal), run) in polygons.iter().zip(runs) {
        let centre = corner_of(lane, run);
        let c = quad_lane::polygon_face_about(rings, anchor, *origin, *normal, centre).map_err(
            |source| MassPropsError::Face {
                face: run.face,
                source,
            },
        )?;
        flux = flux + c.flux;
        area = area + c.area;
    }
    Ok(Rederived {
        volume: quad_lane::exact_record_volume(polygons)
            .unwrap_or_else(|| flux / Interval::from_f64(3.0)),
        area,
        recentred: true,
        quadrature: false,
    })
}

/// A planar face bounded by lines, as its loops' closure polygons
/// (`[geom-brep.face-anchored.closed]`): each edge's vertex point, then
/// its carrier's traversal ends, in traversal order, a point that is the
/// one before it ([`geom_core::Real::same_number`]) kept once, lifted
/// through `lane`; `None` for any other face. Its polygons are the
/// segments and carriers the fan route sums, so the two routes read one
/// boundary.
fn vertex_rings<T: geom_core::Certifies>(
    surface: &Surface<T>,
    loops: &[FlatLoop<T>],
    lane: QuadLane<T>,
) -> Result<Option<Rings>, MassPropsError> {
    let lines = loops
        .iter()
        .flat_map(|(edges, _)| edges)
        .all(|e| !e.carrier.is_curved());
    if !matches!(surface, Surface::Plane { .. }) || !lines {
        return Ok(None);
    }
    let lift = |p: Point3<T>| Point3::new(lane.lift(p.x), lane.lift(p.y), lane.lift(p.z));
    let same = |a: Point3<T>, b: Point3<T>| {
        [(a.x, b.x), (a.y, b.y), (a.z, b.z)]
            .into_iter()
            .all(|(a, b)| a.same_number(b))
    };
    loops
        .iter()
        .map(|(edges, _)| {
            let mut ring: Vec<Point3<T>> = Vec::with_capacity(3 * edges.len());
            for e in edges {
                // The closure path's first three points: the start
                // vertex, then the carrier's traversal ends; its end
                // vertex is the next edge's start.
                let [vertex, c_start, c_end, _] =
                    e.closure_path().ok_or(MassPropsError::Corrupt {
                        what: "a loop's edges state no vertex points",
                    })?;
                for p in [vertex, c_start, c_end] {
                    if ring.last().is_none_or(|&q| !same(p, q)) {
                        ring.push(p);
                    }
                }
            }
            while ring.len() > 1
                && ring
                    .first()
                    .zip(ring.last())
                    .is_some_and(|(&a, &b)| same(a, b))
            {
                ring.pop();
            }
            Ok(ring.into_iter().map(lift).collect())
        })
        .collect::<Result<_, _>>()
        .map(Some)
}

/// A walk's runs re-derived in interval arithmetic ([`rederive`]).
#[derive(Clone, Copy, Debug)]
struct Rederived {
    /// The volume, about the centre it was taken at.
    volume: Interval,
    /// The surface area.
    area: Interval,
    /// Whether every face was taken about the body's own centre, so the
    /// width is the body's own rounding: `false` where a quadrature face
    /// whose lane refused about the centre (or a face whose geometry has
    /// no translated twin) kept the world-origin width
    /// ([`quad_lane::closed_form`]).
    recentred: bool,
    /// Whether a face was read off its quadrature's last round rather
    /// than in closed form.
    quadrature: bool,
}

impl Rederived {
    /// What an enclosure holding zero is a limit of, if not the body's
    /// own rounding: a world-origin width first, then a quadrature's.
    fn limit(&self) -> Option<SignLimit> {
        if !self.recentred {
            Some(SignLimit::WorldOrigin)
        } else if self.quadrature {
            Some(SignLimit::Quadrature)
        } else {
            None
        }
    }
}

/// **The reference point the re-derivation takes the flux about**: the
/// face's shell's ([`shell_reference`]), or its carried quadrature
/// region's ([`References`]), a vertex of the body, lifted
/// through `lane` (a point interval at `f64`). A point of the body lies
/// within the body's extent along each face's normal of that face's
/// plane: a needle's or a slab's thickness for its long faces. A plane's
/// flux is its distance times its area ([`quad_lane::polygon_face_about`]),
/// so this keeps each long face's term the size of its own share of the
/// volume. And its coordinates are the body's own, so moving a face's
/// geometry by it rounds no more than the body's coordinates do: a
/// closed form's decision at the band's edge reads as it reads about the
/// body's own points.
///
/// The least corner of the loop points, which this was, lies off a body
/// turned off the axes by up to its length: on a needle 2e-11 across
/// turned at ε 1e-12, its long faces' terms read ~6e-12 each with ~2e-16
/// of width, cancelling in pairs to a volume of 4e-22 inside an
/// enclosure that held zero. The mean of the points lies on the body but
/// between its coordinates, and moving a disc's wall by it read its
/// height, exactly `Kε`, across the band's edge.
///
/// Any fixed point is a sound centre for a closed surface; this is the
/// same point for one stored body every time (D9), and two bodies
/// storing one boundary in different orders take different vertices. A
/// plane's flux about it is its record's with its strip
/// (`[geom-brep.face-anchored.strip]`), whose vector area is its stored
/// boundary's, so over a closed shell the centre moves the sum by rounding
/// alone; on the fan route the loops' gaps at their carrier ends add their
/// own (`work/nearpoint/a-fan-over-carrier-ends-reads-an-ulp-gap-at-the-faces-length-times-its-lever.md`).
fn corner_of<T: geom_core::Certifies>(lane: QuadLane<T>, run: &FaceRun<T>) -> Point3<Interval> {
    let c = run.about.point();
    Point3::new(lane.lift(c.x), lane.lift(c.y), lane.lift(c.z))
}

impl<T: AtRestPolicy> fmt::Debug for SignCertificate<'_, T> {
    /// The certificate, not the body it reads: the bracket and the rounds
    /// its faces can still run. Both patterns tie the render to the
    /// fields: one added to either type is an E0027 here.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            // What the certificate reads and was derived against, not
            // what it holds.
            body: _,
            band: _,
            tol: _,
            quad: _,
            spend: _,
            waits: _,
            runs,
        } = self;
        let VolumeEnclosure {
            volume,
            surface_area,
        } = self.enclosure();
        write!(
            f,
            "SignCertificate: volume in {:?}, surface area {surface_area:?}, \
             rounds still open {:?}",
            volume.map(Ends::pair),
            // The rounds that REMAIN: `None` is a finished walk, which is
            // what a certificate stopped at round 0 looks like too.
            runs.iter().filter_map(FaceRun::open_at).max(),
        )
    }
}

impl<'b, T: AtRestPolicy> SignCertificate<'b, T> {
    /// **The body's certificate, assembled from its parts'** — the
    /// runs of certificates taken over disjoint face sets, re-ordered
    /// into FACE-ARENA order.
    ///
    /// Arena order is the vocabulary every claim on this type is stated
    /// in: [`SignCertificate`]'s refusal rule names the first refusing
    /// face in it, and [`Self::measure`]'s bit-identity with
    /// [`mass_properties`] is identity of the same terms summed in it.
    /// So the parts are re-ordered rather than concatenated, and a
    /// single part covering the whole arena — which is what a body
    /// holding one solid hands here — comes back unchanged, run for
    /// run and round for round.
    ///
    /// `body`, `band`, `tol` and `quad` are what every part was derived
    /// against and what the assembled certificate continues with. The
    /// parts of one check are one door's walks, so they agree, and that
    /// is asserted below rather than assumed: a part read at another
    /// band, of another body or through another lane would sum terms
    /// that are not one enclosure. The lane is compared by PRESENCE —
    /// the only thing a caller chooses, since [`QuadLane::certified`] is
    /// the one value it can hold; its pointer is `wiring_rows`' to pin,
    /// and function-pointer equality is not a reliable identity to
    /// panic on (a function may have several addresses).
    ///
    /// # Panics
    ///
    /// When the parts do not cover the face arena exactly once — and
    /// all three ways of failing that are separate reads, because two
    /// of them cancel in any one of the others. A face handed in twice
    /// raises the count handed in above the count placed; a face no
    /// solid of `body` owns is left over; and a face NO part named is
    /// neither, so the count of placed runs is read against the arena's
    /// own length, which is the only thing a subset walk disagrees
    /// with. Every caller partitions the arena by an ownership relation
    /// tier 1 has already validated, so a gap is a bug in the
    /// composition above rather than a body state (D9's bug-state
    /// half).
    pub(crate) fn assembled(
        body: &'b Body<T>,
        band: Band,
        tol: Tol,
        quad: Option<T::QuadLane>,
        parts: Vec<Self>,
    ) -> Self {
        let mut by_face: slotmap::SecondaryMap<FaceKey, FaceRun<T>> = slotmap::SecondaryMap::new();
        let mut handed = 0usize;
        for part in parts {
            assert!(
                core::ptr::eq(part.body, body),
                "a sign certificate assembled from a part derived against another body"
            );
            assert_one_reading::<T>((part.band, part.tol, part.quad), (band, tol, quad));
            for run in part.runs {
                handed += 1;
                by_face.insert(run.face, run);
            }
        }
        let runs: Vec<FaceRun<T>> = body
            .faces
            .iter()
            .filter_map(|(face_key, _)| by_face.remove(face_key))
            .collect();
        assert!(
            handed == runs.len() && by_face.is_empty() && runs.len() == body.faces.len(),
            "a sign certificate assembled from parts that do not partition the face arena: \
             {handed} runs handed in, {} of them in the arena of {}, {} left over",
            runs.len(),
            body.faces.len(),
            by_face.len(),
        );
        Self::of_runs(body, band, tol, quad, runs)
    }

    /// The volume bracket and its lever, at the round the walk stopped
    /// on — as sound as the lane it was derived through: a CERTIFIED
    /// bracket from [`QuadLane::certified`] at a certifying scalar, and
    /// the closed form's value with pads of `0` from a `_structural`
    /// door, which at a point scalar such as `f64` is a computed value
    /// and not a certified enclosure.
    #[must_use]
    pub fn enclosure(&self) -> VolumeEnclosure {
        fold_runs(&self.runs).enclosure()
    }

    /// The volume as the faces stand, re-derived in interval arithmetic
    /// through the scalar's own lane ([`rederive`]), whatever lane the
    /// faces were measured through, at a scalar that rounds: the bracket
    /// a refusal reports, whose ends are directed outward where the
    /// walk's own sums there are not. `None` at a scalar whose sums are
    /// enclosures (its walk's own enclosure is the bracket,
    /// [`Self::outward_volume`]), at a dual, whose lane holds no values,
    /// and where the re-derivation refuses.
    pub(crate) fn interval_volume(&self) -> Option<(f64, f64)> {
        rederived_round(self.body, self.band, self.tol, &self.runs)
            .and_then(Result::ok)
            .and_then(|r| r.volume.ends())
            .map(Ends::pair)
    }

    /// The certificate's parts without its borrow of the body, for the
    /// finished body to keep beside the body it certified.
    pub(crate) fn into_parts(self) -> KeptSign<T> {
        let Self {
            body: _,
            band,
            tol,
            quad,
            runs,
            spend: _,
            waits: _,
        } = self;
        KeptSign {
            band,
            tol,
            quad,
            runs,
        }
    }
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: SignCertificate::measure, whose
// refusal REPORTS the enclosure's ends and never branches on them
impl<T: AtRestPolicy + geom_core::Bounds> SignCertificate<'_, T> {
    /// The faces walked on under `settle` from where they stand: refined
    /// widest first until the measured surface meets a resolution, or a
    /// deciding predicate settles, or the question can refine no further,
    /// answering why the walk stopped.
    fn settle_to(&mut self, settle: Settle<T>) -> Result<Stop, MassPropsError> {
        match settle {
            Settle::Resolution(len) => {
                let len = resolution_len(len, self.tol)?;
                resolution_walk(self, len)
            }
            settle => self.settle_on(settle),
        }
    }

    /// **The measurement, continued from here** — the door
    /// ([`crate::mass_properties`]) under `question`, over the faces as the
    /// certificate holds them, reusing every round already taken.
    ///
    /// It is a new question: its budget is a multiple of the certificate's
    /// reading, and the rounds already run cost it nothing, so
    /// `Budget::readings(1)` here buys a reading's worth of refinement past
    /// where the faces stand, where the door reading the surface fresh
    /// spends it on the reading. It refines
    /// widest first from where the faces stand, so a face the walk that
    /// made the certificate refined past what the question needs keeps
    /// its narrower enclosure, and a face it left short is refined if the
    /// question's predicate needs it. A deciding predicate is certified
    /// through the certificate's lane ([`Self::settle_on`]).
    ///
    /// **Its refusal is the door's too** — [`SignCertificate`]'s refusal
    /// rule: each batch is resumed by an indexed parallel map into one
    /// slot per face in arena order (D9's addendum idiom 1, through
    /// [`geom_core::k_stats::map_detached`], each resumption under a
    /// K-funnel frame of its own) and the walk over those slots is
    /// sequential in that order (idiom 2), so the verdict log, the
    /// escalation log and the `probe` sample population are the serial
    /// continuation's at any thread count.
    ///
    /// **What the continuation costs against one measurement.** The
    /// piece evaluations compose exactly, but each entry into a face's
    /// lane re-derives that face's round-independent SETUP — the
    /// derivative grids, the block hulls — because a `RoundWindow` enters
    /// the lane at its front door. Removing it is `work/perf/`'s
    /// `quadrature-setup-is-re-derived-per-round-window`, which carries
    /// the measurements.
    ///
    /// # Errors
    ///
    /// [`MassPropsError`], as [`crate::mass_properties`]: a deciding
    /// predicate still undecided where the question can refine no further
    /// is [`MassPropsError::Undecided`], and a claim the model does not
    /// determine [`MassPropsError::Undetermined`].
    pub fn measure(mut self, question: Question<T>) -> Result<MassMeasurement<T>, MassPropsError> {
        let deciding = !matches!(question.settle, Settle::Resolution(_));
        if let Some(claim) = Claim::of(question.settle) {
            claim.checked()?;
        }
        self.ask(question.budget)?;
        let stop = self.settle_to(question.settle)?;
        self.answer(deciding, stop)
    }

    /// **The walk's answer where it stopped at `stop`**: a deciding
    /// predicate run out at [`Stop::Wall`] or [`Stop::Floor`] is the
    /// refusal, [`MassPropsError::Undecided`] carrying
    /// [`Self::outward_volume`] and the stop (`[tolerance.measure]`);
    /// anything else is the measurement. A resolution decides nothing,
    /// so its unmet stop is the bracket and passes.
    ///
    /// # Errors
    ///
    /// [`MassPropsError::Undecided`], as above.
    pub(crate) fn answer(
        &self,
        deciding: bool,
        stop: Stop,
    ) -> Result<MassMeasurement<T>, MassPropsError> {
        match stop {
            Stop::Wall | Stop::Floor if deciding => Err(MassPropsError::Undecided {
                volume: self.outward_volume(),
                stop,
            }),
            _ => Ok(MassMeasurement {
                enclosure: self.props(),
                stop,
            }),
        }
    }

    /// **The volume's one outward bracket**, `(lo, hi)` (m³), the one a
    /// refusal reports — [`MassPropsError::Undecided`]'s `volume` and
    /// check 7's [`crate::ValidationError::VolumeSignUnresolved`] read
    /// it alike. At a scalar that rounds it is the faces' interval
    /// re-derivation ([`Self::interval_volume`]), whose ends are directed
    /// outward. At a scalar whose sums are enclosures, at a dual, whose
    /// lane holds no values, and where the re-derivation refuses, it is
    /// the walk's own enclosure, `volume ∓ pad` with each end stepped one
    /// ulp outward. Either way the volume lies between the ends: the
    /// walk's enclosure is as sound as the lane the walk ran on, and no
    /// tighter.
    pub(crate) fn outward_volume(&self) -> (f64, f64) {
        self.interval_volume().unwrap_or_else(|| {
            let volume = self.props().volume_bracket();
            (
                certified_lo(volume).next_down(),
                certified_hi(volume).next_up(),
            )
        })
    }
}

/// **Two certificates' runs sum to one enclosure**: they were taken at one
/// band and tolerance, and both through a lane or both through none. The
/// lane is compared by presence ([`SignCertificate::assembled`] says why).
///
/// # Panics
///
/// Where they were not.
#[track_caller]
fn assert_one_reading<T: AtRestPolicy>(
    a: (Band, Tol, Option<T::QuadLane>),
    b: (Band, Tol, Option<T::QuadLane>),
) {
    assert!(
        a.0 == b.0 && a.1 == b.1 && a.2.is_some() == b.2.is_some(),
        "sign certificates put together that were taken at another band, tolerance or lane"
    );
}

/// **Check 7's certificate without its borrow of the body**: what a
/// finished body ([`crate::AtRestBody`]) keeps of its finish, beside the
/// one body it was derived over, so a reader measures through the rounds
/// the gate already ran ([`crate::AtRestBody::measure`]).
#[derive(Clone)]
pub(crate) struct KeptSign<T: AtRestPolicy> {
    band: Band,
    tol: Tol,
    quad: Option<T::QuadLane>,
    runs: Vec<FaceRun<T>>,
}

impl<T: AtRestPolicy> KeptSign<T> {
    /// **This certificate over the body's image under an isometry**
    /// `map`: every run's reference point moved with the body, and every
    /// flux, area and carry kept. Each face's flux `∫(p − c)·n` about a
    /// reference `c` that moves with the body is the image's, and so is
    /// the volume; a reflection negates it and the mirror's reversal
    /// restores it, so a mirrored body's runs are kept too.
    ///
    /// **What a lane held of a face to read it on is dropped**
    /// ([`FaceRun::reread`]): the image's points are stored rounded anew, and
    /// a later round reads those.
    pub(crate) fn moved(&self, map: &geom_core::Affine3<T>) -> Self {
        let move_about = |about: ReadAbout<T>| match about {
            ReadAbout::Shell(point) => ReadAbout::Shell(map.transform_point(point)),
            ReadAbout::Region { point, carry } => ReadAbout::Region {
                point: map.transform_point(point),
                carry,
            },
        };
        Self {
            band: self.band,
            tol: self.tol,
            quad: self.quad,
            runs: self
                .runs
                .iter()
                .map(|run| FaceRun {
                    about: move_about(run.about),
                    ..run.clone().reread()
                })
                .collect(),
        }
    }

    /// **This certificate in the keys of the graft its body was grafted
    /// into** with `keys` ([`crate::Assembled::graft_finished`]): each run
    /// re-keyed to the face the graft minted for its face, so
    /// [`SignCertificate::assembled`] reads the arrivals' runs
    /// ([`Self::join`]) over the aggregate and checks they partition its
    /// face arena.
    ///
    /// # Panics
    ///
    /// Where `keys` has no image of a run's face: the graft maps every
    /// face of its source, so that is a kernel bug.
    pub(crate) fn grafted(&self, keys: &crate::GraftKeys) -> Self {
        Self {
            runs: self
                .runs
                .iter()
                .map(|run| FaceRun {
                    face: keys.face(run.face).unwrap_or_else(|| {
                        unreachable!(
                            "the graft that minted these keys maps every face of its source, \
                             {:?} among them",
                            run.face
                        )
                    }),
                    ..run.clone()
                })
                .collect(),
            band: self.band,
            tol: self.tol,
            quad: self.quad,
        }
    }

    /// **`arrival`'s runs after these**: two arrivals of one graft, both
    /// in its keys ([`Self::grafted`]).
    ///
    /// # Panics
    ///
    /// Where the two were taken at another band or tolerance, or one of
    /// them through no lane: every arrival was finished by one scalar's
    /// gate at the run's one tolerance, so that is a kernel bug.
    pub(crate) fn join(&mut self, arrival: Self) {
        assert_one_reading::<T>(
            (self.band, self.tol, self.quad),
            (arrival.band, arrival.tol, arrival.quad),
        );
        self.runs.extend(arrival.runs);
    }

    /// Each run's reference point, in run order: where the face's flux is
    /// read about, which moves with the body ([`Self::moved`]).
    #[cfg(any(test, feature = "test-support"))]
    pub(crate) fn reference_points(&self) -> Vec<Point3<T>> {
        self.runs.iter().map(|run| run.about.point()).collect()
    }

    /// **This certificate over `body`**, the one body it was derived
    /// over, its rounds as the gate left them.
    pub(crate) fn of<'b>(&self, body: &'b Body<T>) -> SignCertificate<'b, T> {
        let Self {
            band,
            tol,
            quad,
            runs,
        } = self;
        SignCertificate::of_runs(body, *band, *tol, *quad, runs.clone())
    }
}

/// The closed-form-only walk against a caller-held band: plain
/// `T: Decide`, no quadrature lane and no bracket read —
/// [`mass_properties_structural`] is this door with the band built
/// inside, the public spelling of the same walk. On a conic-trimmed
/// face the closed form refuses typed (fail-loud). The at-rest
/// measurement door is [`mass_properties`], which carries the certified
/// lane.
///
/// # Errors
///
/// [`MassPropsError`], as [`mass_properties_structural`].
pub(crate) fn mass_properties_closed_form<T: AtRestPolicy>(
    body: &Body<T>,
    band: Band,
    tol: Tol,
) -> Result<MassProperties<T>, MassPropsError> {
    let faces = crate::query::all_faces(body);
    mass_properties_closed_form_of(body, &faces, band, tol)
}

/// [`mass_properties_closed_form`] over exactly `faces` — the enclosure
/// those faces bound, summed in the order given. The whole-body door
/// is this one handed the face arena in arena order, so its answer is
/// bit-for-bit the same (`face_list_door_tests` pins it).
pub(crate) fn mass_properties_closed_form_of<T: AtRestPolicy>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
    tol: Tol,
) -> Result<MassProperties<T>, MassPropsError> {
    // No lane refines: every face is its closed form, at round 0.
    let hook = round_hook(None);
    let refs = References::of(body, faces.iter().copied(), band, None, None);
    let runs = decide_faces(faces, |&face_key| {
        face_flux(
            body,
            face_key,
            band,
            &hook,
            tol,
            FaceRead::Window(RoundWindow::at(0)),
            &refs,
            None,
        )
    })?;
    Ok(fold_runs(&runs))
}

/// The per-face certified-quadrature hook: `Ok(None)` = no lane / not
/// attempted (the closed form then answers, refusing typed on trimmed
/// faces), `Ok(Some(reading))` = the lane's answer to the read it was
/// handed ([`FaceRead`]), each round of a window asked the resolution it
/// was handed.
type QuadHook<'h, T> = dyn for<'r> Fn(
        &Body<T>,
        &Surface<T>,
        geom_brep::FaceSense,
        &[FlatLoop<T>],
        Band,
        Tol,
        FaceRead<'r, T>,
        Point3<T>,
        Option<f64>,
    ) -> Result<Option<LaneReading>, PropsError>
    // `Sync` because the walks below hand this hook to an indexed
    // parallel map over faces: every face calls the same hook, so the
    // hook is shared across workers. Both shipped hooks are
    // non-capturing (a `fn` item and a closure over nothing), so the
    // bound costs their call sites nothing.
    + Sync
    + 'h;

/// **What a walk asks of a quadrature face's lane.**
#[derive(Clone, Copy, Debug)]
enum FaceRead<'r, T: Real> {
    /// The rounds of a window, the face read whole.
    Window(RoundWindow),
    /// The rounds of a window on a face that its lane holds something of
    /// from an earlier read ([`HeldFace`]), the face read whole.
    Resume(RoundWindow, &'r HeldFace),
    /// A walk's first reading: every knot-span cell at round 0 where the
    /// face is on the rectangle lane ([`QuadLaneOf::cut_face_cells`]), else
    /// the face whole at the first round that encloses it
    /// ([`RoundWindow::first_enclosure`]).
    First,
    /// A walk's first reading of a face check 6 entered to read its side:
    /// the same, whole, over those entries.
    Entered(&'r EnteredFace<T>),
    /// The rectangle lane's cells at the rounds asked, one slot per cell.
    Cells(&'r [Option<usize>]),
    /// The blocks named of the area a spline face holds, read finer.
    Area(&'r FaceArea, &'r [usize]),
}

/// **A face as check 6 entered it to read its side**
/// (`quad_lane::material_sign`): its edge terms and their entries, and
/// what its chart term is read from. Its flux and area are read from it
/// on either side and about any point (`quad_lane::entered_face_rounds`).
#[derive(Clone, Debug)]
pub(crate) struct EnteredFace<T: Real> {
    entered: geom_brep::props::quad::EnteredFaceQ,
    area: ChartArea<T>,
}

/// **What the chart term `o·A⃗` is read from** (`geom_brep::props::quad::ChartTermQ`):
/// the chart's origin, the direction the surface could store it elsewhere
/// along, and the closed-form edges' vector area about the face's corner,
/// enclosed.
#[derive(Clone, Copy, Debug)]
struct ChartArea<T: Real> {
    origin: Point3<T>,
    /// A cylinder's axis; `None` where the origin is part of the surface.
    slides: Option<geom_core::Vec3<T>>,
    va: geom_core::Vec3<Interval>,
}

/// A face's side as the lane reads it, and the face as it was entered to
/// read it, where every edge of it was (`quad_lane::material_sign`).
type SideRead<T> = (
    Result<geom_brep::props::MaterialSign, PropsError>,
    Option<EnteredFace<T>>,
);

/// A seam region's cover census by its members' areas, and the members that
/// were entered to read it (`quad_lane::region_cover`).
type RegionCover<T> =
    Result<(geom_brep::props::SeamCover, Vec<(FaceKey, EnteredFace<T>)>), PropsError>;

/// **What check 6 read of `body` that check 7 takes up**: the faces it
/// entered, whose first reading in check 7 is over those entries
/// ([`SignCertificate::first_read_over`]), and the seam regions that it
/// counted by areas. It borrows the body, so no edit comes between the
/// two checks.
pub(crate) struct EnteredFaces<'b, T: Decide> {
    body: &'b Body<T>,
    faces: slotmap::SecondaryMap<FaceKey, EnteredFace<T>>,
    /// The members of each region whose cover census was read by areas, which
    /// check 7 does not read again. It saves that reading and decides
    /// nothing: a census that refused is not among them, so check 7 reads it
    /// again and refuses the solid by it ([`seam_refusals`]).
    counted: std::collections::BTreeSet<FaceKey>,
}

impl<'b, T: Decide> EnteredFaces<'b, T> {
    /// None entered yet.
    pub(crate) fn none(body: &'b Body<T>) -> Self {
        Self {
            body,
            faces: slotmap::SecondaryMap::new(),
            counted: std::collections::BTreeSet::new(),
        }
    }

    /// What `region`'s census counted and entered, kept.
    pub(crate) fn keep(&mut self, region: &mut ReadRegion<T>) {
        let by_area = match &mut region.read {
            RegionRead::Torus { cover, entered }
            | RegionRead::Sphere {
                loops: None,
                cover,
                entered,
                ..
            } => Some((cover, entered)),
            RegionRead::Sphere { .. } | RegionRead::Corrupt(_) | RegionRead::Unread => None,
        };
        if let Some((cover, entered)) = by_area {
            if matches!(cover, Some(Ok(_))) {
                self.counted.extend(&region.members);
            }
            for (face, entered) in core::mem::take(entered) {
                self.faces.insert(face, entered);
            }
        }
    }

    /// The body they are faces of.
    pub(crate) fn body(&self) -> &'b Body<T> {
        self.body
    }

    /// The side of `face` that `read` gives off this body
    /// ([`QuadLaneOf::material_sign`]), the face kept as it was entered.
    ///
    /// # Errors
    ///
    /// The reading's own.
    pub(crate) fn side(
        &mut self,
        face: FaceKey,
        read: impl FnOnce(&'b Body<T>) -> SideRead<T>,
    ) -> Result<geom_brep::props::MaterialSign, PropsError> {
        let (side, entered) = read(self.body);
        if let Some(entered) = entered {
            self.faces.insert(face, entered);
        }
        side
    }
}

/// **A lane's answer to a [`FaceRead`]**.
#[derive(Clone, Debug)]
enum LaneReading {
    /// The face read whole.
    Whole(LaneRun),
    /// The face read per knot-span cell.
    Cells(CellsRun),
    /// The face's area alone.
    Area(FaceArea),
}

/// **One face's decision, taken on a worker** — what `face_flux`
/// answered, and everything the K-funnel recorded while it answered.
///
/// The recording rides WITH the answer because the funnel is
/// thread-local: a face decided on a rayon worker records into that
/// worker's frame and sink, and only a value handed back to the fold
/// can reach the caller's (`geom_core::k_stats::detached`). The serial
/// arm of [`decide_faces`] never builds one — its decisions land in the
/// caller's own frame and sink, because they are taken there.
type FaceDecision<T> = (Result<FaceRun<T>, MassPropsError>, Detached);

/// **The face walk, in one spelling and two dispatches.** `run` decides
/// one face; the answer is the faces in arena order, or the first
/// refusal in arena order.
///
/// *Thread-portable* (the shipped case): **D9 addendum idiom 1** — one
/// slot per item in the caller's order, results written positionally
/// and never combined arithmetically, so the schedule cannot reach the
/// bits — then [`splice_in_arena_order`], which is idiom 2's
/// sequential half for the recordings as [`fold_runs`] is for the
/// fluxes.
///
/// *Not portable* ([`geom_core::sym::decisions_are_thread_portable`]): this IS the
/// serial walk. Faces are decided on the caller's thread in arena
/// order and the walk stops at the first refusal, exactly as it did
/// before any of this — no detached frame (the decisions are already
/// landing in the caller's frame and sink) and no face after the
/// refusing one decided. That matters beyond cost: a decision under a
/// session also writes the session's receipt and the shape report in
/// place, and a face decided past the point the serial walk stopped
/// would inflate both with no way to take it back.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: each face's run is spliced whole, in arena order"
)]
fn decide_faces<I: Sync, T: Decide>(
    items: &[I],
    run: impl Fn(&I) -> Result<FaceRun<T>, MassPropsError> + Send + Sync,
) -> Result<Vec<FaceRun<T>>, MassPropsError> {
    if geom_core::sym::decisions_are_thread_portable() {
        splice_in_arena_order(geom_core::k_stats::map_detached(items, run))
    } else {
        decide_faces_serially(items, run)
    }
}

/// **The serial face walk, one home**: items decided on the CALLER's
/// thread in the caller's order, stopping at the first refusal — no
/// detached frame, because the decisions are already landing in the
/// caller's frame and sink, and no item after the refusing one
/// decided.
///
/// Two callers, for two unrelated reasons, and both need this exact
/// behaviour rather than merely "a loop":
///
/// - [`decide_faces`]'s non-portable arm, where a decision also writes
///   the installed symbolic session's receipt and the shape report IN
///   PLACE ([`geom_core::sym::decisions_are_thread_portable`]), so an item decided
///   past the point this walk stops inflates both with no way to take
///   it back;
/// - [`classify_shells_of`], where mapping is simply the wrong trade:
///   every shell the census meets is below the per-face map's
///   break-even (`work/perf/`'s
///   `parallel-map-costs-a-fixed-price-on-a-cheap-body` carries the
///   numbers — a shell of the corpus heat sink has six planar faces,
///   and the map made that document's census about three times slower
///   at four threads while gaining on no body in the corpus, because
///   no corpus shell is many-faced on the quadrature lane). The grain
///   that could repay the price there is the loop over SHELLS, not the
///   loop over a shell's faces, and it measures at about break-even on
///   the same document — so the face grain is settled, and that one is
///   the census's own question.
fn decide_faces_serially<I, T: Decide>(
    items: &[I],
    run: impl Fn(&I) -> Result<FaceRun<T>, MassPropsError>,
) -> Result<Vec<FaceRun<T>>, MassPropsError> {
    items.iter().map(run).collect()
}

/// **Every item decided, each with its own answer** — a walk's later
/// round ([`walk_set`]), where a face refused outright stands at the
/// enclosure it held and every other face still advances. Every item is
/// decided in both arms, its recording spliced in arena order, so the
/// round records the same at every thread count; under a symbolic
/// session the items are decided on the caller's thread, for
/// [`decide_faces_serially`]'s reason.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: each item's run is spliced whole, in order"
)]
fn decide_each<I: Sync, R: Send>(items: &[I], run: impl Fn(&I) -> R + Send + Sync) -> Vec<R> {
    if geom_core::sym::decisions_are_thread_portable() {
        geom_core::k_stats::map_detached(items, run)
            .into_iter()
            .map(|(run, recording)| {
                geom_core::k_stats::splice(recording);
                run
            })
            .collect()
    } else {
        items.iter().map(run).collect()
    }
}

/// **The parallel arm's sequential half, and where the escalation path
/// lives.** Splices each face's recording into the caller's frame and
/// sink in ARENA ORDER and answers the runs, stopping at the first face
/// whose lane refused outright.
///
/// The serial walk stops AT that face: faces before it have recorded,
/// the refusing face has recorded whatever it decided before refusing,
/// and faces after it are never visited. The map has already decided
/// every face, so this makes the logs say the same thing: every
/// recording up to and including the refusing face is spliced, in
/// order, and every recording after it is dropped on the floor with the
/// run it came with.
///
/// **What the failure path costs**: the fluxes of the faces after the
/// refusing one, computed and thrown away. That is a real wall-clock
/// cost and it is paid at every width, this arm's one and four alike —
/// it is the latency of a REFUSAL, never of an answer, and a body that
/// answers never reaches it.
fn splice_in_arena_order<T: Decide>(
    decided: Vec<FaceDecision<T>>,
) -> Result<Vec<FaceRun<T>>, MassPropsError> {
    let mut runs = Vec::with_capacity(decided.len());
    for (run, recording) in decided {
        geom_core::k_stats::splice(recording);
        runs.push(run?);
    }
    Ok(runs)
}

/// **The escalation path, read directly**: the fold splices every
/// recording up to and including the refusing face and drops every one
/// after it, in arena order.
///
/// The end-to-end rows live in `sweep`'s
/// `mass_props_are_thread_count_invariant` — a real body, the public
/// doors, 1 and 4 threads against the serial walk. This one pins the rule those rows depend
/// on at the site that carries it, with the refusal placed where no
/// fixture body puts it: at a chosen slot, with a recording on every
/// slot before and after, so a fold that spliced one face too few or
/// one too many reds here.
#[cfg(test)]
mod face_walk_composition_tests {
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;
    use geom_core::k_stats::{Bracket, detached};

    fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band builds")
    }

    /// A detached run that records exactly one verdict, under `name`.
    fn one_verdict_as<N: geom_core::decision::Names>(name: N) -> Detached {
        detached(|| {
            let _ = crate::validate::decide(name, Margin::of(1.0f64), band());
        })
        .1
    }

    /// A face run that contributes nothing and refuses nothing — the
    /// fold's business here is the recording and the stop, not the sum.
    fn silent_run() -> FaceRun<f64> {
        FaceRun {
            face: FaceKey::null(),
            contribution: FaceFlux::Closed(FaceContribution {
                flux: 0.0,
                area: 0.0,
            }),
            state: FaceState::Closed,
            about: ReadAbout::Shell(Point3::origin()),
        }
    }

    /// The slots, with a hard refusal at `refuse_at` when one is asked
    /// for; every slot carries a recording naming itself.
    fn slots_as(names: &[WalkSlot], refuse_at: Option<usize>) -> Vec<FaceDecision<f64>> {
        names
            .iter()
            .enumerate()
            .map(|(i, &name)| {
                let recording = one_verdict_as(name);
                let run = if refuse_at == Some(i) {
                    Err(MassPropsError::Corrupt {
                        what: "the injected refusal",
                    })
                } else {
                    Ok(silent_run())
                };
                (run, recording)
            })
            .collect()
    }

    geom_core::decisions! {
        /// What each slot of a walk's fold decides under.
        enum WalkSlot {
            /// The first slot's.
            First,
            /// The second's.
            Second,
            /// The third's.
            Third,
            /// The fourth's.
            Fourth,
        }
    }

    /// A face's round `round` with flux enclosure `[-w/2, w/2] + 10`
    /// and a unit-ish area, its lane's stop `stop`.
    fn round_run(round: usize, w: f64, stop: LaneStop) -> FaceRun<f64> {
        let flux = Interval::from_bounds(10.0 - 0.5 * w, 10.0 + 0.5 * w);
        let area = Interval::from_bounds(3.0, 3.0);
        FaceRun {
            face: FaceKey::null(),
            contribution: FaceFlux::Quadrature { flux, area },
            state: FaceState::Quad {
                taken: round,
                area_taken: round,
                ran: round,
                stop: FaceStop::Lane(stop),
                work: FaceWork {
                    reading: 1,
                    spent: 1,
                    next_cost: 4,
                    removable: w,
                    area_removable: 0.0,
                },
                held: None,
            },
            about: ReadAbout::Shell(Point3::origin()),
        }
    }

    /// The mean boundary displacement of [`round_run`]'s width `w`.
    fn len_of(w: f64) -> f64 {
        geom_brep::props::quad::mean_boundary_displacement(
            Interval::from_bounds(10.0 - 0.5 * w, 10.0 + 0.5 * w),
            Interval::from_bounds(3.0, 3.0),
        )
        .expect("a lever")
    }

    fn width(run: &FaceRun<f64>) -> f64 {
        use geom_core::interval::certification::Certification;
        run.contribution
            .enclosure()
            .expect("a quadrature face")
            .0
            .width()
    }

    fn taken(run: &FaceRun<f64>) -> usize {
        match run.state {
            FaceState::Quad { taken, .. } => taken,
            _ => panic!("a face read whole"),
        }
    }

    /// **A face walked one round at a time ends where the whole-schedule
    /// call does**: the lane answers its narrowest round, so the walk
    /// keeps the narrowest enclosure it has held, including when a later
    /// round is wider. Rounds of widths 4, 1, 3 and 2 end on the round of
    /// width 1, with the last round's place to resume.
    #[test]
    fn a_face_walked_round_by_round_keeps_its_narrowest_enclosure() {
        let mut run = round_run(0, 4.0, LaneStop::Refinable);
        for (round, w) in [(1, 1.0), (2, 3.0), (3, 2.0)] {
            run.advance(Ok(round_run(round, w, LaneStop::Refinable)));
        }
        assert!(
            (width(&run) - 1.0).abs() < 1e-12,
            "the walk dropped its narrowest round: width {}",
            width(&run)
        );
        assert_eq!(taken(&run), 1, "the kept round is named");
        assert_eq!(
            run.next_round(),
            Some(4),
            "where it goes next follows the last round"
        );
    }

    /// **A face stopped at its floor keeps its held width**: a wider round
    /// that floors keeps the narrower held enclosure, short of the resolution however close that width is
    /// to it, and refines no further.
    #[test]
    fn a_floor_stop_keeps_the_held_width() {
        for over in [2.0, 1.0 + 1e-6] {
            let mut run = round_run(4, over, LaneStop::Refinable);
            run.advance(Ok(round_run(5, 2.0 * over, LaneStop::Floor)));
            assert_eq!(
                run.width_len(),
                Ok(len_of(over)),
                "{over}× the resolution: the width is the held round's"
            );
            assert!(!run.meets(len_of(1.0)), "{over}×: short of the resolution");
            assert_eq!(taken(&run), 4);
            assert_eq!(run.next_round(), None, "{over}×: and refines no further");
        }
    }

    /// **A round that met the resolution keeps its number** when the
    /// next, wider round stops short: the face refuses nothing, and
    /// refines no further. A narrower round replaces a wider held one.
    #[test]
    fn a_met_round_keeps_its_number_past_a_round_that_stops_short() {
        let len = len_of(1.5);
        let mut run = round_run(3, 1.0, LaneStop::Refinable);
        run.advance(Ok(round_run(4, 2.0, LaneStop::Floor)));
        assert!(run.meets(len), "the met round's number stands");
        assert_eq!(run.next_round(), None, "and the face refines no further");
        assert_eq!(taken(&run), 3);
        let mut run = round_run(3, 2.0, LaneStop::Refinable);
        run.advance(Ok(round_run(4, 1.0, LaneStop::Refinable)));
        assert_eq!((taken(&run), run.next_round()), (4, Some(5)));
    }

    #[test]
    fn every_recording_splices_in_arena_order_when_no_face_refuses() {
        let decided = slots_as(WalkSlot::ALL, None);
        let bracket = Bracket::open();
        let runs = splice_in_arena_order(decided).expect("no face refused");
        let log = bracket.finish();
        assert_eq!(runs.len(), WalkSlot::ALL.len());
        assert_eq!(
            log.verdicts.iter().map(|v| v.predicate).collect::<Vec<_>>(),
            WalkSlot::ALL.iter().map(|s| s.erased()).collect::<Vec<_>>(),
            "the fold did not splice the slots in arena order"
        );
    }

    /// **The serial arm stops where the serial walk stopped.** Under an
    /// installed symbolic session `decide_faces` decides on the caller's
    /// thread, and it must not decide a face past the first refusal: a
    /// decision writes the session's receipt and the shape report IN
    /// PLACE, where no splice can take it back, so a face the serial
    /// walk never reached would inflate both.
    #[test]
    fn the_serial_arm_decides_no_face_past_the_first_refusal() {
        use core::sync::atomic::{AtomicUsize, Ordering};
        let seen = AtomicUsize::new(0);
        let items: Vec<usize> = (0..5).collect();
        let (out, _counts) = geom_core::sym::with_session(
            geom_core::sym::SymBudget {
                max_terms: 8,
                max_degree: 2,
            },
            || {
                decide_faces(&items, |&i| {
                    seen.fetch_add(1, Ordering::Relaxed);
                    if i == 2 {
                        Err(MassPropsError::Corrupt {
                            what: "the injected refusal",
                        })
                    } else {
                        Ok::<FaceRun<f64>, MassPropsError>(silent_run())
                    }
                })
            },
        );
        assert!(out.is_err(), "slot 2 refused and the walk answered Ok");
        assert_eq!(
            seen.load(Ordering::Relaxed),
            3,
            "the serial arm decided a face past the first refusal — the \
             session's receipt and the shape report cannot be un-written"
        );
    }

    /// The other arm's price, stated as a row rather than only in prose:
    /// with no session installed the map decides EVERY face and the fold
    /// then drops what it cannot use. That is the disclosed failure-path
    /// cost, and it is a property of a refusing body at every width.
    #[test]
    fn the_parallel_arm_decides_every_face_and_then_drops_the_rest() {
        use core::sync::atomic::{AtomicUsize, Ordering};
        let seen = AtomicUsize::new(0);
        let items: Vec<usize> = (0..5).collect();
        let out = decide_faces(&items, |&i| {
            seen.fetch_add(1, Ordering::Relaxed);
            if i == 2 {
                Err(MassPropsError::Corrupt {
                    what: "the injected refusal",
                })
            } else {
                Ok::<FaceRun<f64>, MassPropsError>(silent_run())
            }
        });
        assert!(out.is_err(), "slot 2 refused and the walk answered Ok");
        assert_eq!(seen.load(Ordering::Relaxed), 5);
    }

    #[test]
    fn the_refusing_faces_recording_splices_and_every_later_one_is_dropped() {
        let decided = slots_as(WalkSlot::ALL, Some(2));
        let bracket = Bracket::open();
        let err = match splice_in_arena_order(decided) {
            Err(err) => err,
            Ok(_) => panic!("slot 2 refused and the fold answered Ok"),
        };
        let log = bracket.finish();
        assert!(
            matches!(err, MassPropsError::Corrupt { what } if what == "the injected refusal"),
            "the fold reported another face's refusal: {err_at}",
            err_at = err.render(geom_brep::recourse::Reading::AtRest)
        );
        assert_eq!(
            log.verdicts.iter().map(|v| v.predicate).collect::<Vec<_>>(),
            WalkSlot::ALL[..3]
                .iter()
                .map(|s| s.erased())
                .collect::<Vec<_>>(),
            "the log is not the serial walk's: it stops at the first refusing face, \
             which had already decided what it decided before it refused"
        );
    }
}

#[cfg(test)]
mod vertex_ring_rows {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;
    use geom_core::sym::{ParamSymbol, SymBudget, with_session};
    use geom_core::{Sym, UnitVec3};

    /// **A ring keeps a point computed another way, and reads the face
    /// no less soundly for it**: a unit square at `z = 2` slid along `x`
    /// over a box, its first vertex stored as its carrier's start, and as
    /// the same real computed another way with the same ends. The second
    /// is a copy of neither carrier end that meets it, so its ring holds
    /// two more points, the walk's way into the vertex and out of it. Each
    /// of those segments runs between two enclosures of one point, so its
    /// term encloses zero, and both rings hold every member's area, 1, and
    /// its flux about the origin, 2.
    #[test]
    fn a_ring_with_a_point_computed_twice_still_holds_every_member() {
        type S = Sym<Interval>;
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let (points, _) = with_session(budget, || {
            let (o, i) = (S::zero(), S::one());
            let x = Sym::param_over(
                ParamSymbol::new(0x7e_c5),
                Interval::from_bounds(1.0, 2.0),
                1.0,
                2.0,
            );
            let at = |x: S, y: S| Point3::new(x, y, S::from_f64(2.0));
            let corners = [at(x, o), at(x + i, o), at(x + i, i), at(x, i)];
            let (dx, dy) = (UnitVec3::exact_x(), UnitVec3::exact_y());
            let edge = |k: u32, dir: UnitVec3<S>| {
                let from = corners[k as usize];
                LoopEdge::hand_built(geom::Curve3::line(from, dir), o, i, true, k, (k + 1) % 4)
            };
            let square = [edge(0, dx), edge(1, dy), edge(2, -dx), edge(3, -dy)];
            let surface = Surface::Plane {
                frame: geom::Frame::new(
                    corners[0],
                    geom_core::Vec3::unit_z(),
                    geom_core::Vec3::unit_x(),
                ),
            };
            let lane = QuadLane::certified();
            let origin = Point3::new(Interval::zero(), Interval::zero(), Interval::from_f64(2.0));
            let normal = geom_core::Vec3::new(Interval::zero(), Interval::zero(), Interval::one());
            [x, (x + x) - x].map(|first| {
                let mut stored = corners.to_vec();
                stored[0] = at(first, o);
                let edges = geom_brep::props::state_vertex_points(square.to_vec(), stored).unwrap();
                let loops = [(edges, Vec::new())];
                let rings = vertex_rings(&surface, &loops, lane).unwrap().unwrap();
                let anchor = lifted_anchor_points(&loops, lane);
                let face = quad_lane::polygon_face_about(
                    &rings,
                    &anchor,
                    origin,
                    normal,
                    Point3::origin(),
                )
                .unwrap();
                for (read, member) in [(face.area, 1.0), (face.flux, 2.0)] {
                    let ends = read.ends().unwrap();
                    assert!(
                        ends.lo() <= member && member <= ends.hi(),
                        "{read:?} misses {member}"
                    );
                }
                rings[0].len()
            })
        });
        assert_eq!(points, [4, 6]);
    }
}

#[cfg(test)]
mod fold_pad_rows {
    #![allow(clippy::float_cmp)]

    use super::*;

    fn run_with(pad: f64) -> FaceRun<f64> {
        let about_zero = Interval::from_bounds(-pad, pad);
        FaceRun {
            face: FaceKey::null(),
            contribution: FaceFlux::Quadrature {
                flux: about_zero,
                area: about_zero,
            },
            state: FaceState::Closed,
            about: ReadAbout::Shell(Point3::origin()),
        }
    }

    /// **The whole's pads are no less than the faces'**: `1` and a
    /// quarter of its ulp sum to `1` rounded to nearest, which would
    /// report a half-width below the faces' summed; summed rounding up
    /// it is `1`'s successor, and the volume pad is that sum's third
    /// rounded up. A body of closed-form faces has pads of exactly `0`.
    #[test]
    fn the_folded_pads_round_up_and_zero_stays_exact() {
        let quarter = f64::EPSILON / 4.0;
        let props = fold_runs(&[run_with(1.0), run_with(quarter)]);
        assert_eq!(props.area_pad, 1.0f64.next_up());
        assert_eq!(props.volume_pad, interval::div_up(1.0f64.next_up(), 3.0));
        assert!(3.0 * props.volume_pad >= props.area_pad);
        let props = fold_runs(&[run_with(0.0), run_with(0.0)]);
        assert_eq!((props.area_pad, props.volume_pad), (0.0, 0.0));
    }
}

#[cfg(test)]
mod fold_order_rows {
    use super::*;

    /// Every order of six signed terms whose volume is small against
    /// them (a body `10⁵` m out), each summed as the fold sums them and
    /// divided by 3.
    fn volumes(terms: &[f64]) -> Vec<f64> {
        fn perms(rest: &mut Vec<f64>, at: usize, out: &mut Vec<f64>) {
            if at == rest.len() {
                out.push(rest.iter().fold(0.0, |s, &t| s + t) / 3.0);
                return;
            }
            for i in at..rest.len() {
                rest.swap(at, i);
                perms(rest, at + 1, out);
                rest.swap(at, i);
            }
        }
        let mut out = Vec::new();
        perms(&mut terms.to_vec(), 0, &mut out);
        out
    }

    /// **Two fold orders round apart by the terms, not the volume**: over
    /// every order of these terms the volumes spread by `≈ 6.4e-12`,
    /// thousands of the volume's ulps (an ulp count of `faces − 1` is the
    /// wrong shape for signed terms), and within [`fold_order_bound`].
    #[test]
    fn two_fold_orders_round_apart_within_the_terms_bound() {
        let terms = [
            18528.182125433123,
            -73915.44078297145,
            83188.96234619622,
            -5189.292690574687,
            16170.416870011173,
            -38781.41946879917,
        ];
        let v = volumes(&terms);
        let (lo, hi) = v
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), &x| {
                (l.min(x), h.max(x))
            });
        let face_terms: Vec<FaceTerm> = terms.iter().map(|&t| (FaceKey::null(), t, 0.0)).collect();
        let (bound, pad) = fold_order_bound(&face_terms);
        assert!(lo > 0.0, "a positive volume: {lo}");
        assert!(
            hi - lo > 5.0 * (lo.next_up() - lo),
            "the orders spread past faces − 1 ulps: {}",
            hi - lo
        );
        assert!(hi - lo <= bound, "spread {} within {bound}", hi - lo);
        assert_eq!(pad, 0.0, "no pads, no pad gap");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod cylinder_record_tests {
    use super::*;
    use geom_core::Vec3;

    /// **A tilted cylinder's face reads its axis origin as stored, however
    /// far off**, about a point of the face, at `f64`: half the wall of a
    /// 0.2 m rod 1 m long, its record's origin beside it and again `2^17` m
    /// (131 km) up or down the same axis. A power of two times a stored
    /// direction is exact, and the near origin is a short dyadic, so the
    /// three records are one line, bit for bit, and any difference between
    /// their readings is the reading's own. An origin slid back to the
    /// face lands off its axis by the rounding of the 131 km, about `1e-11`.
    #[test]
    fn a_tilted_cylinder_reads_its_stored_origin_a_hundred_kilometres_off() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let o = Point3::new(0.5, -0.25, 0.125);
        let (r, height) = (0.2, 1.0);
        for (tilt, across) in [
            (
                Vec3::new(0.0, -0.5, 0.75f64.sqrt()),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            (Vec3::new(1.0, 2.0, 3.0), Vec3::new(3.0, 0.0, -1.0)),
        ] {
            let frame = geom::Frame::new(o, tilt.normalize(), across.normalize());
            let (k, x) = (frame.axis(), frame.u_ref());
            let y = k.cross(x);
            let rim = |v: f64, forward: bool, tags: (u32, u32)| {
                LoopEdge::hand_built(
                    geom::Curve3::circle(o + k * v, k, geom_core::Size::fixture(r), x),
                    0.0,
                    core::f64::consts::PI,
                    forward,
                    tags.0,
                    tags.1,
                )
            };
            let ruling = |side: f64, forward: bool, tags: (u32, u32)| {
                LoopEdge::hand_built(
                    geom::Curve3::line(o + x * (side * r), geom::stated_direction(k)),
                    0.0,
                    height,
                    forward,
                    tags.0,
                    tags.1,
                )
            };
            let loops = [vec![
                rim(0.0, true, (0, 1)),
                ruling(-1.0, true, (1, 2)),
                rim(height, false, (2, 3)),
                ruling(1.0, false, (3, 0)),
            ]];
            let read = |far: f64| {
                let origin = o + k * far;
                assert!(
                    (origin + k * -far).equals_exactly(o),
                    "the far origin is on the axis exactly"
                );
                let surface = Surface::Cylinder {
                    frame: frame.with_origin(origin),
                    radius: geom::Radius::fixture(r, tol),
                };
                let about = o + y * r;
                closed_form_about(
                    &surface,
                    &loops,
                    &[],
                    geom_brep::FaceSense::ALONG,
                    band,
                    about,
                )
                .unwrap_or_else(|e| panic!("the rod's half wall, {far:e} off: {e:?}"))
            };
            let near = read(0.0);
            for far in [131_072.0, -131_072.0] {
                let got = read(far);
                for (name, g, w) in [("flux", got.flux, near.flux), ("area", got.area, near.area)] {
                    assert!(
                        (g - w).abs() <= 1e-15 * near.area,
                        "axis {k:?}, origin {far:e} up it: the {name} {g:e} against {w:e}"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod region_carry_tests {
    #![allow(clippy::expect_used)]
    use geom_core::test_support::RawEnds as _;

    use super::*;
    use geom_core::interval::certification::Certification as _;

    fn iv(p: Point3<f64>) -> Point3<Interval> {
        Point3::new(
            Interval::from_f64(p.x),
            Interval::from_f64(p.y),
            Interval::from_f64(p.z),
        )
    }

    /// The unit square in `z = 0`, counter-clockwise seen from `+z`, or
    /// clockwise: its vector area is `±ẑ`.
    fn square(counter: bool) -> Vec<LoopEdge<Interval>> {
        let p = |x: f64, y: f64| Point3::new(x, y, 0.0);
        let corners = [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
        (0..4u32)
            .map(|i| {
                let (a, b) = (corners[i as usize], corners[((i + 1) % 4) as usize]);
                LoopEdge::hand_built(
                    geom::Curve3::line(
                        iv(a),
                        geom_core::UnitVec3::along(
                            iv(Point3::origin() + (b - a)) - Point3::origin(),
                        ),
                    ),
                    Interval::from_f64(0.0),
                    Interval::from_f64(1.0),
                    counter,
                    i,
                    (i + 1) % 4,
                )
            })
            .collect()
    }

    /// **The carry is `(c_g − c)·A⃗(∂g)`, with its sign**: a region bounded
    /// by the unit square, read about a corner of it and carried to a point
    /// 5 below, carries `5`; the same square traversed the other way, the
    /// boundary of the region on its other side, carries `−5`. Each is
    /// exact but for rounding.
    #[test]
    fn a_squares_carry_is_its_lever_along_its_vector_area_with_its_sign() {
        let c_g = iv(Point3::new(0.0, 0.0, 0.0));
        let c = iv(Point3::new(0.3, -0.2, -5.0));
        for (counter, truth) in [(true, 5.0), (false, -5.0)] {
            let carry = carry_of(&square(counter), c_g, c).expect("a square's carry reads");
            assert!(
                carry.lo() <= truth && truth <= carry.hi() && carry.width() < 1e-14,
                "counter-clockwise {counter}: {carry:?} must hold {truth}"
            );
        }
    }

    /// **A boundary whose vector area does not read has no carry**: a
    /// spiric arc on it leaves [`carry_of`] with none, so
    /// [`region_carries`] reads the region about the shell's point. No
    /// measuring body reaches that arm: an edge of `∂g` lies on a face that
    /// does not take the quadrature, and the one such face bounded by a
    /// carrier [`loop_vector_area`] refuses is a cone with a spiric or
    /// rational rim, whose own closed form refuses it first. So this row
    /// is the arm's only reader.
    #[test]
    fn carry_of_refuses_a_boundary_whose_vector_area_does_not_read() {
        let mut edges = square(true);
        edges.push(LoopEdge::hand_built(
            geom::Curve3::Spiric {
                frame: geom::Frame::new(
                    iv(Point3::origin()),
                    iv(Point3::new(0.0, 0.0, 1.0)) - Point3::origin(),
                    iv(Point3::new(1.0, 0.0, 0.0)) - Point3::origin(),
                ),
                ring: geom::RingTorus::fixture(
                    Interval::from_f64(2.0),
                    Interval::from_f64(1.0),
                    geom_core::Tol::witness(),
                ),
                offset: Interval::from_f64(0.5),
            },
            Interval::from_f64(-0.5),
            Interval::from_f64(0.5),
            true,
            4,
            5,
        ));
        assert!(
            carry_of(
                &edges,
                iv(Point3::origin()),
                iv(Point3::new(0.0, 0.0, -5.0))
            )
            .is_none(),
            "a spiric on the boundary leaves the region uncarried"
        );
    }

    /// **A region is far only at 16 times its own extent**: the unit
    /// square's edges read as a curved face's, about its corner, whose
    /// greatest distance from it is `√2`, are far from a point 1.01 × 16√2
    /// below its centre and not from one 0.99 × 16√2 below it. (The reach
    /// is spelled 16 here, not read off [`CARRY_REACH`], so the row says
    /// what it is: two tori 900 m apart on one bar read about 53, every
    /// multi-region shell of the sweep and step-import suites under 8.)
    /// Read as a plane's, about its corner, the corner lies on the plane, so
    /// the lever about it is nothing and a point one unit below is already
    /// far. About a point half a unit above the plane, the plane's extent is
    /// that half unit, squared: a point 10 below is far (`10² ≥ 16²·½²`)
    /// and one 7 below is not (`7² < 16²·½²`). A lever left unsquared
    /// would read the first as near too (`10 < 16²·½`).
    #[test]
    fn a_region_is_far_only_past_its_reach() {
        assert_eq!(CARRY_REACH, 16.0, "the reach this row argues for");
        let c_g = iv(Point3::origin());
        let reach = 16.0 * 2.0_f64.sqrt();
        let face = |plane: Option<geom_core::Vec3<Interval>>| -> Vec<_> {
            square(true).into_iter().map(|e| (e, plane)).collect()
        };
        let curved = face(None);
        let plane = face(Some(iv(Point3::new(0.0, 0.0, 1.0)) - Point3::origin()));
        for (edges, off, far) in [
            (&curved, 1.01 * reach, true),
            (&curved, 0.99 * reach, false),
            (&curved, 1.0, false),
            (&plane, 1.0, true),
        ] {
            assert_eq!(
                far_from(edges, c_g, iv(Point3::new(0.5, 0.5, -off))),
                far,
                "a point {off} below the square, as a plane: {}",
                edges[0].1.is_some()
            );
        }
        let above = iv(Point3::new(0.0, 0.0, 0.5));
        for (off, far) in [(10.0, true), (7.0, false)] {
            assert_eq!(
                far_from(&plane, above, iv(Point3::new(0.5, 0.5, -off))),
                far,
                "a point {off} below the plane, about one half a unit above it"
            );
        }
    }
}

/// **The refusal rule, at the site that carries it.** [`SignCertificate`]
/// says a face refused outright outranks one left short of the number,
/// wherever each stands, and [`SignCertificate::measure`]'s
/// sequential half is where that survives a parallel resumption. The
/// rows below put the two kinds in the order that would let a walk
/// stopping at the first short face answer the wrong one: an EARLIER
/// face its lane stopped short, and a LATER face whose resumption
/// refuses OUTRIGHT. The certificate is built by hand, so the refusing
/// face can be one no body would hand the walk.
#[cfg(test)]
mod batch_share_tests {
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;

    /// A whole-face unit at slot `slot`, its next round costing `cost`.
    fn window(slot: usize, cost: usize) -> Unit {
        Unit {
            slot,
            part: Part::Whole,
            round: 1,
            gain: 1.0,
            cost,
        }
    }

    /// **Several ringed faces in one batch admit at most what the
    /// question has left**, whatever their order: every whole-face
    /// window may refine past its round (a ringed lane's undecided ring,
    /// [`RoundWindow`]), so the batch's windows together may spend their
    /// rounds and the batch's slack, once. Each window's budget is its
    /// round and an equal share of the slack, so permuting the faces
    /// moves no budget.
    #[test]
    fn several_ringed_faces_in_one_batch_admit_at_most_the_budget_left() {
        let costs = [864usize, 864, 216, 54, 3456];
        for windows in 1..=costs.len() {
            for slack in [0usize, 1, 7, 864, 16_777_216] {
                let units: Vec<Unit> = (0..windows).map(|s| window(s, costs[s])).collect();
                let budgets = |units: &[Unit]| -> Vec<(usize, usize)> {
                    let mut by_slot: Vec<(usize, usize)> = batch_reads::<f64>(&[], units, slack)
                        .into_iter()
                        .map(|(slot, read)| match read {
                            BatchRead::Window(w) => (slot, w.budget),
                            BatchRead::Cells(_) | BatchRead::Area(_) => {
                                panic!("a whole-face unit reads whole")
                            }
                        })
                        .collect();
                    by_slot.sort_unstable();
                    by_slot
                };
                let admitted = budgets(&units);
                let rounds: usize = units.iter().map(|u| u.cost).sum();
                let total: usize = admitted.iter().map(|(_, b)| b).sum();
                assert!(
                    total <= rounds + slack,
                    "{windows} windows, slack {slack}: admitted {total} past rounds {rounds} \
                     and slack {slack}"
                );
                for (slot, budget) in &admitted {
                    assert!(
                        *budget >= costs[*slot],
                        "{windows} windows, slack {slack}: slot {slot} admits its own round"
                    );
                }
                let mut reversed = units.clone();
                reversed.reverse();
                assert_eq!(
                    budgets(&reversed),
                    admitted,
                    "{windows} windows, slack {slack}: the faces' order moves no budget"
                );
            }
        }
    }
}

#[cfg(test)]
mod continuation_refusal_order_tests {
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;
    use geom_core::Point3;

    /// A quadrature face's run, its kept enclosure a mean boundary
    /// displacement of `1 m` (far short of any resolution), its lane's
    /// stop `stop` after round 0.
    fn run_of(face: FaceKey, stop: LaneStop) -> FaceRun<f64> {
        FaceRun {
            face,
            contribution: FaceFlux::Quadrature {
                flux: Interval::from_bounds(-1.5, 1.5),
                area: Interval::from_bounds(1.0, 1.0),
            },
            state: FaceState::Quad {
                taken: 0,
                area_taken: 0,
                ran: 0,
                stop: FaceStop::Lane(stop),
                work: FaceWork {
                    reading: 1,
                    spent: 1,
                    next_cost: 4,
                    removable: 1.5,
                    area_removable: 0.0,
                },
                held: None,
            },
            about: ReadAbout::Shell(Point3::origin()),
        }
    }

    /// A certificate over `runs` of `body`.
    /// A certificate over `runs` of `body`, under a question that may
    /// spend the kernel's constant.
    fn certificate(body: &Body<f64>, runs: Vec<FaceRun<f64>>) -> SignCertificate<'_, f64> {
        let band = Band::linear(Tol::witness()).expect("the witness band builds");
        let mut certificate = SignCertificate::of_runs(
            body,
            band,
            Tol::witness(),
            Some(QuadLane::certified()),
            runs,
        );
        certificate
            .ask(Budget::KERNEL)
            .expect("the kernel's constant is a budget");
        certificate
    }

    /// The continuation's refusal at an explicit pool width, over a
    /// certificate whose slot 0 is a face its lane stopped short of the
    /// resolution, and whose slot 1 is OPEN at a face whose resumption
    /// cannot answer at all (a skeletal `mvfs` face: no loop to flatten,
    /// so `face_flux` refuses outright).
    fn refusal_at(threads: usize) -> MassPropsError {
        let mut body = Body::<f64>::new();
        let skeletal = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .expect("the skeletal body builds")
            .face;
        let early = FaceKey::null();
        rayon::ThreadPoolBuilder::new()
            .num_threads(threads)
            .build()
            .expect("the pool builds")
            .install(|| {
                certificate(
                    &body,
                    vec![
                        run_of(early, LaneStop::Floor),
                        run_of(skeletal, LaneStop::Refinable),
                    ],
                )
                .measure(crate::test_support::pinned_resolution(Tol::witness()))
            })
            .expect_err("the skeletal face refuses when resumed")
    }

    /// **A refused window is charged exactly the rounds it ran**
    /// ([`BatchRead::charge`]): a rational quarter cylinder, its lane's
    /// round asked by the walk's window and its caller refusing after the
    /// round ran, is charged that round's work — what the same window
    /// spends where the caller does not refuse, and more than nothing.
    #[test]
    fn a_refused_window_is_charged_the_rounds_it_ran() {
        use geom_brep::props::quad::{PatchNet, nurbs_patch_face_rounds};
        use geom_core::spline::KnotVector;
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).expect("ku");
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).expect("kv");
        let p = |x: f64, y: f64, z: f64| [x, y, z].map(Interval::from_f64);
        let control = vec![
            p(1.0, 0.0, 0.0),
            p(1.0, 0.0, 1.0),
            p(1.0, 1.0, 0.0),
            p(1.0, 1.0, 1.0),
            p(0.0, 1.0, 0.0),
            p(0.0, 1.0, 1.0),
        ];
        let w = core::f64::consts::FRAC_1_SQRT_2;
        let weights = [1.0, 1.0, w, w, 1.0, 1.0];
        let net = PatchNet::new(&ku, &kv, &control, &weights).expect("the net");
        let band = Band::linear(Tol::witness()).expect("the band");
        let lane = |window: RoundWindow, refuse: bool| {
            nurbs_patch_face_rounds::<f64>(
                &net,
                (0.0, 1.0, 0.0, 1.0),
                4.0,
                0.0,
                band,
                window,
                &mut |_, _| {
                    if refuse {
                        Err(PropsError::Unimplemented)
                    } else {
                        Ok(false)
                    }
                },
            )
        };
        let mut body = Body::<f64>::new();
        let face = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .expect("a face key")
            .face;
        let mut runs = vec![run_of(face, LaneStop::Refinable)];
        let mut spend = Spend {
            budget: 1 << 30,
            spent: 0,
        };
        let asked = std::sync::Mutex::new(None);
        let refined = refine_batch(&mut runs, &mut spend, Waits::FLUX, |_, run, read| {
            let FaceRead::Window(window) = read else {
                panic!("a whole face reads over a window")
            };
            assert!(
                asked.lock().expect("unpoisoned").replace(window).is_none(),
                "one read"
            );
            match lane(window, true) {
                Ok(answered) => panic!("the caller refuses every round: {answered:?}"),
                Err(source) => Err(MassPropsError::Face {
                    face: run.face,
                    source,
                }),
            }
        });
        assert!(refined, "the face's next round fits");
        assert!(
            runs[0].refused().is_some(),
            "the caller's refusal stops the face"
        );
        let window = asked
            .into_inner()
            .expect("unpoisoned")
            .expect("the walk read the face");
        let ran = lane(window, false)
            .expect("unrefused, the window answers")
            .spent;
        assert!(ran > 0, "the window ran a round");
        assert_eq!(
            spend.spent, ran,
            "a refused window is charged the rounds it ran, not its budget and not nothing"
        );
    }

    /// **A face a later round refuses outright stands at the enclosure it
    /// held, and the walk decides on it** (the set walk's rule, as
    /// `PastTarget::refine` had it): the skeletal face holds a round-0
    /// enclosure and refuses when resumed at round 1. A question the held
    /// enclosure answers is decided there, the refusal never surfacing; a
    /// question it cannot answer runs out naming the refusal; and the
    /// measurement keeps the held bracket beside it.
    #[test]
    fn a_later_rounds_outright_refusal_keeps_the_held_enclosure() {
        let mut body = Body::<f64>::new();
        let skeletal = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .expect("the skeletal body builds")
            .face;
        let held = run_of(skeletal, LaneStop::Refinable);
        let width = |c: &SignCertificate<'_, f64>| {
            let ends = c.props().enclosure().volume.expect("a certified volume");
            ends.hi() - ends.lo()
        };

        let mut decided = certificate(&body, vec![held.clone()]);
        let before = width(&decided);
        let mut asked = 0;
        let walked = walk_set(&mut [&mut decided], |rounds| {
            asked += 1;
            if asked == 1 {
                Ask::Refine(vec![Waits::FLUX])
            } else {
                Ask::Decided(rounds[0].props().enclosure())
            }
        });
        let Walked::Decided(at) = walked else {
            panic!("the held enclosure answers the second ask: {walked:?}")
        };
        assert_eq!(
            asked, 2,
            "asked at round 0, and again on what the face held"
        );
        assert_eq!(
            at.volume.map(|ends| ends.hi() - ends.lo()),
            Some(before),
            "the face keeps the enclosure it held"
        );
        assert!(
            decided.runs[0].refused().is_some() && decided.runs[0].next_round().is_none(),
            "the face stands on its refusal and refines no further"
        );
        assert_eq!(
            decided.spend.spent, 0,
            "a refusal before any round ran is charged nothing, not its window's budget"
        );

        let mut open = certificate(&body, vec![held.clone()]);
        let walked = walk_set(&mut [&mut open], |_| Ask::<()>::Refine(vec![Waits::FLUX]));
        let Walked::Exhausted { refused } = walked else {
            panic!("a question nothing answers runs out: {walked:?}")
        };
        assert_eq!(refused.len(), 1, "the one member names its face's refusal");
        assert_eq!(Some(&refused[0].1), open.runs[0].refused());

        let refusal = certificate(&body, vec![held])
            .measure(crate::test_support::pinned_resolution(Tol::witness()))
            .expect_err("the skeletal face has no number");
        assert_eq!(
            Some(&refusal),
            open.runs[0].refused(),
            "the refusal is the face's own, outright"
        );
    }

    /// **A face left short of the resolution is no refusal; one refused
    /// outright is**, wherever it stands: the short face's enclosure is
    /// sound and its sum is kept, while the refused face has none.
    #[test]
    fn a_later_outright_refusal_is_the_refusal_not_an_earlier_face_short_of_the_resolution() {
        let err = refusal_at(1);
        assert!(
            !matches!(err, MassPropsError::Face { face, .. } if face == FaceKey::null()),
            "the continuation refused on the face short of the resolution: {err_at}",
            err_at = err.render(geom_brep::recourse::Reading::AtRest)
        );
    }

    /// **A face short of the resolution is not resumed where it cannot
    /// be**: at its floor it has no round to run, and with a budget its
    /// next round does not fit, it has no work to run one with. Either
    /// way the measurement answers its bracket, stopped where it stood.
    /// The face is skeletal, so a resumption would refuse outright.
    #[test]
    fn a_face_that_cannot_refine_answers_its_bracket_without_resuming() {
        let mut body = Body::<f64>::new();
        let skeletal = body
            .mvfs(Point3::new(0.0, 0.0, 0.0), geom_brep::FaceSense::ALONG)
            .expect("the skeletal body builds")
            .face;
        let resolution = Settle::Resolution(Length::from_meters(crate::test_support::pinned_len(
            Tol::witness(),
        )));
        for (stop, budget, want) in [
            (LaneStop::Floor, Budget::KERNEL, Stop::Floor),
            (LaneStop::Refinable, Budget::work(0), Stop::Wall),
        ] {
            let measured = certificate(&body, vec![run_of(skeletal, stop)])
                .measure(resolution.within(budget))
                .unwrap_or_else(|err| {
                    panic!(
                        "{stop:?}: the continuation resumed a face that could not refine: \
                         {err_at}",
                        err_at = err.render(geom_brep::recourse::Reading::AtRest)
                    )
                });
            assert_eq!(measured.stop, want, "{stop:?}: the bracket, where it stood");
        }
    }

    #[test]
    fn the_reported_refusal_is_the_same_at_four_threads() {
        assert_eq!(
            format!(
                "{}",
                refusal_at(4).render(geom_brep::recourse::Reading::AtRest)
            ),
            format!(
                "{}",
                refusal_at(1).render(geom_brep::recourse::Reading::AtRest)
            ),
            "the refusal the continuation names moved with the pool width"
        );
    }
}

/// **The measurement door's predicates on a body whose every face is
/// closed-form**: the unit cube, volume 1, whose enclosure is one value
/// at round 0, so each predicate answers there and the rows read what
/// it decided.
#[cfg(test)]
mod measure_door_rows {
    #![allow(clippy::expect_used, clippy::panic)]

    use super::*;

    fn unit_cube() -> Body<f64> {
        crate::test_support_fixtures::quad_prism(
            &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            1.0,
            Tol::witness(),
        )
    }

    fn at_most<T: Real>(bound: T, tolerance: T) -> Settle<T> {
        Settle::AtMost {
            bound,
            tolerance,
            name: geom_core::test_support::StandIn::Reading.erased(),
        }
    }

    fn at_least<T: Real>(bound: T, tolerance: T) -> Settle<T> {
        Settle::AtLeast {
            bound,
            tolerance,
            name: geom_core::test_support::StandIn::Reading.erased(),
        }
    }

    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: `measure_to`'s own bound, in its rows
    fn asked<T: AtRestPolicy + geom_core::Bounds>(
        body: &Body<T>,
        faces: &[FaceKey],
        settle: Settle<T>,
    ) -> Result<Stop, MassPropsError> {
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band builds");
        let question = settle.within(crate::test_support::pinned_budget());
        measure_to(body, faces, band, tol, question).map(|(stop, _)| stop)
    }

    fn stop(body: &Body<f64>, settle: Settle<f64>) -> Stop {
        asked(body, &crate::query::all_faces(body), settle).expect("the cube measures")
    }

    #[test]
    fn each_predicate_reads_the_cube_as_its_closed_form_says() {
        let cube = unit_cube();
        // ε itself: the finest resolution offered, which a closed form
        // meets.
        let len = Length::from_meters(Tol::witness().eps());
        assert_eq!(
            stop(&cube, Settle::Resolution(len)),
            Stop::Met,
            "resolution"
        );
        assert_eq!(
            stop(
                &cube,
                Settle::Sign {
                    name: crate::validate::PLUS_V_SIGN
                }
            ),
            Stop::Settled(SettleVerdict::Sign(ShellRole::Outer)),
            "sign"
        );
        assert_eq!(
            stop(&cube, at_most(2.0, 0.0)),
            Stop::Settled(SettleVerdict::Holds(true)),
            "V ≤ 2"
        );
        assert_eq!(
            stop(&cube, at_least(2.0, 0.0)),
            Stop::Settled(SettleVerdict::Holds(false)),
            "V ≥ 2"
        );
        assert_eq!(
            stop(
                &cube,
                Settle::Contains {
                    lo: 0.5,
                    hi: 1.5,
                    name: geom_core::test_support::StandIn::Reading.erased()
                }
            ),
            Stop::Settled(SettleVerdict::Holds(true)),
            "0.5 ≤ V ≤ 1.5"
        );
    }

    /// The [`MassPropsError::Undetermined`] an ask answers with: the
    /// change and what the claim would hold at.
    fn undetermined(
        what: &str,
        answer: &Result<Stop, MassPropsError>,
    ) -> (f64, HoldsAt, Option<f64>) {
        match *answer {
            Err(MassPropsError::Undetermined {
                change,
                holds_at,
                eps,
                ..
            }) => (change, holds_at, eps),
            _ => panic!("{what}: the model does not determine it: {answer:?}"),
        }
    }

    const HOLDS: Result<Stop, MassPropsError> = Ok(Stop::Settled(SettleVerdict::Holds(true)));
    const FAILS: Result<Stop, MassPropsError> = Ok(Stop::Settled(SettleVerdict::Holds(false)));

    /// **A claim at the volume itself is undetermined, and holds at the
    /// tolerance it is told**: a move of the unit cube's faces by less
    /// than ε changes its volume by six faces of ε and a little round its
    /// edges, so the claim says so, and typed back with that it holds.
    ///
    /// Red where a claim is held against a band as a mean thickness, where
    /// the change is left out, and where the tolerance told is short.
    #[test]
    fn a_claim_at_the_volume_itself_is_told_what_it_would_hold_at() {
        // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: `measure_to`'s own bound, in its rows
        fn row<T: AtRestPolicy + geom_core::Bounds>() {
            let c = T::from_f64;
            let cube = crate::test_support_fixtures::brick::<T>(
                (0.0, 1.0),
                (0.0, 1.0),
                (0.0, 1.0),
                Tol::witness(),
            );
            let faces = crate::query::all_faces(&cube);
            let eps = Tol::witness().eps();
            let ask = |settle| asked(&cube, &faces, settle);
            for claim in [at_most::<T>, at_least::<T>] {
                let (change, holds_at, finer) =
                    undetermined("V against V", &ask(claim(c(1.0), T::zero())));
                assert!(
                    change >= 6.0 * eps && change <= 6.0 * eps * (1.0 + 10.0 * eps),
                    "{change:e} is six faces' and their edges'"
                );
                let HoldsAt::Tolerance(least) = holds_at else {
                    panic!("a relation is told a tolerance")
                };
                assert!((change..=change * 1.001).contains(&least), "{least:e}");
                assert_eq!(finer, None, "no ε decides a volume at its own bound");
                assert_eq!(ask(claim(c(1.0), c(least))), HOLDS, "at what it was told");
                undetermined("short of it", &ask(claim(c(1.0), c(0.99 * least))));
            }
            // Half of the change from its bound, the claim is told the ε
            // that decides it too: half the run's, and the little more that
            // the edges' share leaves, being less than halved. At the least
            // ε no run is admitted at half, and none is told.
            let (_, _, finer) =
                undetermined("near V", &ask(at_most(c(1.0 + 3.0 * eps), T::zero())));
            if eps > test_utils::least_eps() {
                let finer = finer.expect("a finer ε decides it");
                assert!((0.499..0.501).contains(&(finer / eps)), "{finer:e}");
            } else {
                assert_eq!(finer, None, "no run is admitted at half of ε");
            }
        }
        row::<f64>();
        row::<Interval>();
        // A dual's claim is its base's.
        row::<geom_core::Dual64>();
    }

    /// **An ε is offered where the change at it clears the bound, and only
    /// there**: a claim clear of its bound by a quarter of the change is
    /// offered a quarter of ε where the change is linear in it, less where
    /// the first read falls short, and none where the second does too, or
    /// where the change has no bound there. None is offered under the least
    /// ε that a run may have.
    ///
    /// Red where the ε scaled off the run's is offered unread.
    #[test]
    fn an_eps_is_offered_only_where_the_change_at_it_clears() {
        let claim = super::Claim::of(at_most(1.0, 0.0)).expect("a claim");
        let eps = Tol::witness().eps();
        let band = Band::linear(Tol::witness()).expect("a band");
        let change = 8.0 * eps;
        let end = super::ClaimEnd::new(Interval::from_f64(1.0 + 2.0 * eps), 0.0);
        let read = super::ClaimRound {
            step: super::settle::Step::Settled(false),
            read: super::ClaimReading {
                lo: end,
                hi: end,
                change,
                least_change: change,
            },
            area: Interval::from_f64(8.0),
        };
        let offered = |change_at: &dyn Fn(f64) -> Option<f64>| {
            let claim = claim.read_by(Interval::from_f64);
            match super::undetermined(claim, &read, eps, band, change_at) {
                MassPropsError::Undetermined { eps: finer, .. } => finer.map(|e| e / eps),
                other => panic!("{other:?}"),
            }
        };
        let linear = offered(&|e| Some(7.99 * e));
        // A tenth over linear below ε, whatever ε is.
        let short = offered(&|e| Some(8.79 * e));
        if eps > test_utils::least_eps() {
            let linear = linear.expect("linear");
            assert!((0.24..0.26).contains(&linear), "{linear}");
            let short = short.expect("the second read clears");
            assert!((0.22..0.24).contains(&short), "{short}");
        } else {
            assert_eq!((linear, short), (None, None), "no run is admitted there");
        }
        assert_eq!(offered(&|_| Some(change)), None, "it never shrinks");
        assert_eq!(offered(&|_| None), None, "no bound there");
    }

    /// **The area a move sweeps is read at its upper end**, and the least
    /// a later round could read at its lower one; an area that is not
    /// certified bounds nothing.
    ///
    /// Red where either is read at the other's end.
    #[test]
    fn a_moves_change_is_read_at_both_ends_of_the_area() {
        let change = super::BoundaryChange {
            eps: 0.5,
            rest: 1.0,
        };
        let near = |read: f64, of: f64| read >= of && read <= of * (1.0 + 1e-12);
        let (at, least) = change
            .at(Interval::from_bounds(2.0, 4.0))
            .expect("certified");
        assert!(near(at, 3.0) && near(least, 2.0), "{at} and {least}");
        assert_eq!(change.at(Interval::from_f64(f64::NAN)), None);
    }

    /// **A plate held to a volume, within a tolerance and with none**: a
    /// plate 100 × 100 × 10 mm against its own 100 cm³ (all in the run's
    /// ε, whose default makes the tolerance 0.1 cm³ and the two
    /// oversizes 1 µm and 20 µm). As drawn it is held to its limit exactly
    /// only within the 0.024 mm³ its faces are known to.
    ///
    /// Red where the tolerance is not read, and where the enclosure is not
    /// widened by what a move of the faces changes.
    #[test]
    fn a_plate_is_held_to_its_volume_within_the_tolerance_claimed() {
        // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: `measure_to`'s own bound, in its rows
        fn row<T: AtRestPolicy + geom_core::Bounds>() {
            let tol = Tol::witness();
            let eps = tol.eps();
            let c = T::from_f64;
            let (limit, within) = (c(1e-4), c(100.0 * eps));
            for (what, thick, loose, exact) in [
                ("9 mm", 0.009, HOLDS, Some(HOLDS)),
                ("as drawn", 0.01, HOLDS, None),
                ("1 µm over", 0.01 + 1e3 * eps, HOLDS, Some(FAILS)),
                ("20 µm over", 0.01 + 2e4 * eps, FAILS, Some(FAILS)),
            ] {
                let plate = crate::test_support_fixtures::brick::<T>(
                    (0.0, 0.1),
                    (0.0, 0.1),
                    (0.0, thick),
                    tol,
                );
                let faces = crate::query::all_faces(&plate);
                let ask = |tolerance| asked(&plate, &faces, at_most(limit, tolerance));
                assert_eq!(ask(within), loose, "{what}, within a tolerance");
                let answer = ask(T::zero());
                if let Some(exact) = exact {
                    assert_eq!(answer, exact, "{what}, exactly");
                    continue;
                }
                // `ε·A` is 0.024 m²·ε: 0.024 mm³ at the default.
                let (_, holds_at, _) = undetermined(what, &answer);
                let HoldsAt::Tolerance(least) = holds_at else {
                    panic!("a relation is told a tolerance")
                };
                let faces_alone = 0.024 * eps;
                assert!(
                    least > faces_alone && least < 1.001 * faces_alone + 1e-18,
                    "{what}: {least:e} against {faces_alone:e}"
                );
            }
        }
        row::<f64>();
        row::<Interval>();
    }

    /// **A sheet thinner than a move is still held to what it may come
    /// to**: a metre-square sheet 11ε thick is known to 2 m²·ε and a
    /// little, whatever its own volume is.
    #[test]
    fn a_thin_sheet_is_known_to_its_two_faces() {
        let tol = Tol::witness();
        let eps = tol.eps();
        let sheet = crate::test_support_fixtures::brick::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 11.0 * eps),
            tol,
        );
        let faces = crate::query::all_faces(&sheet);
        let ask = |tolerance| asked(&sheet, &faces, at_most(11.0 * eps, tolerance));
        assert_eq!(ask(2.001 * eps), HOLDS, "within its two faces");
        undetermined("within less", &ask(1.999 * eps));
        assert_eq!(
            asked(&sheet, &faces, at_most(8.0 * eps, 0.0)),
            FAILS,
            "past its limit by more than a move changes"
        );
    }

    /// **A body with no faces has a volume of zero, and a claim on it is
    /// answered**: nothing moves, so it is known exactly. Red where the
    /// comparison divides by the area.
    #[test]
    fn an_empty_body_is_held_to_its_zero_volume() {
        // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: `measure_to`'s own bound, in its rows
        fn row<T: AtRestPolicy + geom_core::Bounds>() {
            let empty = Body::<T>::new();
            let zero = T::zero();
            assert_eq!(asked(&empty, &[], at_most(zero, zero)), HOLDS, "≤ 0");
            assert_eq!(asked(&empty, &[], at_least(zero, zero)), HOLDS, "≥ 0");
            assert_eq!(
                asked(&empty, &[], at_least(T::from_f64(1e-30), zero)),
                FAILS,
                "≥ 1e-30"
            );
        }
        row::<f64>();
        row::<Interval>();
        row::<geom_core::Dual64>();
    }

    /// **A negative tolerance is refused, and zero is not**, before any
    /// volume is read, and at any size: no band stands between them.
    #[test]
    fn a_negative_tolerance_is_refused() {
        let cube = unit_cube();
        let faces = crate::query::all_faces(&cube);
        for claim in [at_most::<f64>, at_least] {
            for tolerance in [-1.0, -1e-300] {
                let refused = asked(&cube, &faces, claim(2.0, tolerance));
                assert!(
                    matches!(refused, Err(MassPropsError::NegativeTolerance { .. })),
                    "{tolerance:e}: {refused:?}"
                );
            }
            let poisoned = asked(&cube, &faces, claim(2.0, f64::NAN));
            assert!(
                matches!(poisoned, Err(MassPropsError::Poisoned { .. })),
                "a tolerance that is no number: {poisoned:?}"
            );
        }
        assert_eq!(asked(&cube, &faces, at_most(2.0, 0.0)), HOLDS);
    }

    /// **No multiple of ε times the area bounds what a move changes, and a
    /// claim is not held as though one did.** Two tetrahedra: a hair a few
    /// ε across, whose volume a move changes by 2.645·ε·A, and the regular
    /// one 10ε wide, by 1.246·ε·A. The at-rest gate keeps the second, and
    /// refuses the first, whose faces a move could turn over, so both are
    /// asked with no gate. The factor `1 + 2/K + 4/(3K²)`, 1.213, bounds neither, and a claim within that
    /// many ε·A is undetermined on both.
    ///
    /// Red where an edge adds nothing to the change, and where the gate
    /// keeps the hair or refuses the other.
    #[test]
    fn a_hair_is_not_held_within_a_multiple_of_its_area() {
        let tol = Tol::witness();
        let (eps, k) = (tol.eps(), tol.k());
        let (width, third) = (k * eps, core::f64::consts::PI / 3.0);
        // A regular tetrahedron stands √(2/3) of its edge tall, and its
        // least width, between opposite edges, is 1/√2 of it.
        let edge = width * 2.0f64.sqrt();
        let (ring, tall) = (edge / 3.0f64.sqrt(), edge * (2.0f64 / 3.0).sqrt());
        let round = [0.0, 1.0, 2.0].map(|i| {
            let (s, c) = Real::sin_cos(2.0 * third * i);
            [ring * c, ring * s, -tall]
        });
        // How far the volume does change, over ε·A.
        for (what, base, changes, kept) in [
            (
                "the hair",
                [
                    [
                        -1.415_426_043_702_229_7,
                        0.822_326_276_293_255_4,
                        -2_376.920_498_520_087_7,
                    ],
                    [
                        -1.268_187_158_447_329_7,
                        -0.507_411_687_462_427,
                        463.773_212_127_434_5,
                    ],
                    [
                        -0.661_703_124_032_549,
                        0.496_910_230_747_216_24,
                        2_148.324_493_519_963,
                    ],
                ]
                .map(|corner| corner.map(|x| x * eps)),
                2.645,
                false,
            ),
            ("the regular one", round, 1.246, true),
        ] {
            use crate::test_support_meeting as fixture;
            let body: Body<f64> = fixture::posed_pyramid_ungated(
                &fixture::about_the_apex(&base),
                fixture::MEET,
                &fixture::Pose::turn("as drawn", [0.0, 0.0, 1.0], 0.0, [0.0; 3]),
                tol,
            );
            let faces = crate::query::all_faces(&body);
            let props =
                crate::props::measure_body_structural(&body, tol).expect("planar faces measure");
            let (volume, ea) = (props.volume, eps * props.surface_area);
            let candidate = 1.0 + 2.0 / k + 4.0 / (3.0 * k * k);
            assert!(candidate < changes, "{what}: the factor is short of it");
            let ask = |tolerance| asked(&body, &faces, at_most(volume, tolerance));
            let (change, ..) = undetermined(what, &ask(candidate * ea));
            println!(
                "{what}: a move changes {changes}, and the bound is {}",
                change / ea
            );
            assert!(change >= changes * 0.999 * ea, "{what}: {}", change / ea);
            assert_eq!(ask(1.001 * change), HOLDS, "{what}: within the bound");
            let findings = crate::validate::validate_geometric(&body, tol).err();
            let unread =
                |e: &ValidationError| matches!(e, ValidationError::LoopTurnUndecided { .. });
            let turned = findings.iter().flatten().any(unread);
            assert_eq!(turned, !kept, "{what}: {findings:?}");
            let gated = <f64 as AtRestPolicy>::finish(crate::Built::of(body), tol);
            assert_eq!(gated.is_ok(), kept, "{what}: {:?}", gated.err());
        }
    }

    /// **A containment whose least volume is above its greatest names no
    /// volume**: the door refuses it, typed, before reading any volume
    /// against it, however little apart the two are, and on a body with
    /// no area too.
    #[test]
    fn a_containment_with_its_ends_reversed_is_refused() {
        let tol = Tol::witness();
        let cube = unit_cube();
        let band = Band::linear(tol).expect("the witness band builds");
        let faces = crate::query::all_faces(&cube);
        let settle = Settle::Contains {
            lo: 1.5,
            hi: 0.5,
            name: geom_core::test_support::StandIn::Reading.erased(),
        };
        let question = settle.within(crate::test_support::pinned_budget());
        let refusal = measure_to(&cube, &faces, band, tol, question)
            .expect_err("an empty containment is refused");
        assert_eq!(refusal, MassPropsError::EmptyContains);
        let settle = |lo, hi| Settle::Contains {
            lo,
            hi,
            name: geom_core::test_support::StandIn::Reading.erased(),
        };
        assert_eq!(
            asked(&cube, &faces, settle(1.0 + 1e-15, 1.0)),
            Err(MassPropsError::EmptyContains),
            "by a few units in the last place"
        );
        assert_eq!(
            asked(&Body::new(), &[], settle(1e-30, 0.0)),
            Err(MassPropsError::EmptyContains),
            "on a body with no area"
        );
        assert_eq!(
            asked(&Body::new(), &[], settle(0.0, 0.0)),
            HOLDS,
            "a range of one volume is a range"
        );
    }

    /// **No resolution finer than ε is offered**: the door refuses it,
    /// typed, naming both lengths.
    #[test]
    fn a_resolution_finer_than_eps_is_refused() {
        let tol = Tol::witness();
        let cube = unit_cube();
        let fine = 0.5 * tol.eps();
        let band = Band::linear(tol).expect("the witness band builds");
        let faces = crate::query::all_faces(&cube);
        let settle = Settle::Resolution(Length::from_meters(fine));
        let question = settle.within(crate::test_support::pinned_budget());
        let refusal = measure_to(&cube, &faces, band, tol, question)
            .expect_err("a resolution finer than ε is refused");
        assert_eq!(
            refusal,
            MassPropsError::ResolutionFinerThanEps {
                resolution: fine,
                eps: tol.eps()
            }
        );
    }
}

/// One face's flux term about the point the walk reads it about (its
/// shell's reference, [`shell_reference`], or its carried quadrature
/// region's, whose first face's term holds the region's carry:
/// [`References`]) and its half-width, keyed by the face.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub type FaceTerm = (FaceKey, f64, f64);

/// **How far two fold orders of one body's face terms may round apart**:
/// `(volume, volume_pad)` bounds on `|V₁ − V₂|` and `|P₁ − P₂|` for two
/// bodies whose faces carry these terms, stored in different orders
/// (D9: storage is part of the input, so the bits may differ; the gap
/// may not exceed this). An `n`-term sum rounded to nearest in any
/// order is within `E = γₙ₋₁·Σ|tᵢ|` of the exact one (`γₖ = k·u/(1 − k·u)`,
/// `u = 2⁻⁵³`), and its third rounds once more, by at most
/// `u·(Σ|tᵢ| + E)/3`, so the volumes differ by at most twice their
/// distance from the exact third. The pads are non-negative and summed
/// rounding up, so each order's sum is within `γₙ₋₁·Σpᵢ` above the exact
/// one, and its third is rounded up once more. The bound scales with the
/// terms, not the volume: a body far from the origin has terms far larger
/// than its volume. Read with a margin of `1%` for this arithmetic's own
/// rounding.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[must_use]
pub fn fold_order_bound(terms: &[FaceTerm]) -> (f64, f64) {
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let u = f64::EPSILON / 2.0;
    #[allow(clippy::cast_precision_loss)]
    let k = terms.len().saturating_sub(1) as f64;
    let gamma = k * u / (1.0 - k * u);
    let (abs, pads) = terms.iter().fold((0.0, 0.0), |(a, p), &(_, flux, pad)| {
        (a + flux.abs(), p + pad)
    });
    let e = gamma * abs;
    let volume = 2.0 * (e + u * (abs + e)) / 3.0;
    let pad = (gamma * pads + 2.0 * u * pads * (1.0 + gamma)) / 3.0;
    (1.01 * volume, 1.01 * pad)
}

/// [`mass_properties`] together with every face's own flux term and
/// its half-width, in the order the fold sums them (face-arena order).
/// Test vocabulary: the same walk and the same fold as
/// [`mass_properties`], so the properties are its bits, and the terms
/// are what a caller compares face by face where two bodies store
/// their faces in different orders (the fold's sum depends on the
/// order; each face's term depends only on the point it is about, its
/// shell's reference ([`shell_reference`]) or its carried region's
/// ([`References`]), so two such bodies compare face by face where each
/// shell's first quadrature face, and each region's, starts at one vertex
/// of both). A carried region's first face's term holds the region's
/// whole carry to the shell's reference, as the fold sums it.
///
/// # Errors
///
/// As [`mass_properties`].
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn mass_properties_with_face_terms(
    body: &Body<f64>,
    tol: Tol,
    question: Question<f64>,
) -> Result<(MassMeasurement<f64>, Vec<FaceTerm>), MassPropsError> {
    measured_by_face(body, tol, question, |run| {
        let told = run.terms().told();
        (run.face, told.flux, told.flux_pad)
    })
}

/// [`mass_properties`] with each face's area and its half-width, keyed by the
/// face as a [`FaceTerm`] is.
///
/// # Errors
///
/// As [`mass_properties`].
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn mass_properties_with_face_areas(
    body: &Body<f64>,
    tol: Tol,
    question: Question<f64>,
) -> Result<(MassMeasurement<f64>, Vec<FaceTerm>), MassPropsError> {
    measured_by_face(body, tol, question, |run| {
        let told = run.terms().told();
        (run.face, told.area, told.area_pad)
    })
}

/// [`mass_properties`] and what `read` takes of each face's run.
#[cfg(any(test, feature = "test-support"))]
fn measured_by_face(
    body: &Body<f64>,
    tol: Tol,
    question: Question<f64>,
    read: impl Fn(&FaceRun<f64>) -> FaceTerm,
) -> Result<(MassMeasurement<f64>, Vec<FaceTerm>), MassPropsError> {
    let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
    let faces = crate::query::all_faces(body);
    let (stop, certificate) = measure_to(body, &faces, band, tol, question)?;
    let props = MassMeasurement {
        enclosure: certificate.props(),
        stop,
    };
    let terms = certificate.runs.iter().map(read).collect();
    Ok((props, terms))
}

/// [`mass_properties`], with the width (mean boundary displacement over
/// the measured surface, m) a [`Settle::Resolution`] left unmet: `None`
/// where it met it, or under a deciding predicate. Test vocabulary: the
/// rows that pin how far short of a resolution a measurement stopped.
///
/// # Errors
///
/// As [`mass_properties`].
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn measure_with_unmet_width(
    body: &crate::AtRestBody<f64>,
    tol: Tol,
    question: Question<f64>,
) -> Result<(MassMeasurement<f64>, Option<f64>), MassPropsError> {
    let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
    let faces = crate::query::all_faces(body);
    let (stop, certificate) = measure_to(body, &faces, band, tol, question)?;
    let unmet = match (question.settle, stop) {
        (Settle::Resolution(_), Stop::Wall | Stop::Floor) => {
            // No length where no area is shown positive.
            whole_width_len(&certificate.runs)
                .ok()
                .filter(|len| len.is_finite())
        }
        _ => None,
    };
    Ok((
        MassMeasurement {
            enclosure: certificate.props(),
            stop,
        },
        unmet,
    ))
}

/// Every face's own flux term and its area, in face-arena order,
/// each read about its shell's reference, or its carried quadrature
/// region's ([`References`]), by its own lane ([`face_flux`])
/// WITHOUT the door's seam-region reads ([`seam_refusals`]): what each
/// face's arm measures of a body the door refuses as a whole, such as a
/// sphere seam region whose members' bits disagree. A carried region's
/// first face's term holds the region's whole carry to the shell's
/// reference. Test vocabulary: the rows that pin how one face's arm reads
/// its own bit, each face run to `resolution`
/// (m) or its own stop.
///
/// # Errors
///
/// A face's own refusal, as [`mass_properties`] reports it, or a
/// resolution finer than ε.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn face_flux_terms(
    body: &Body<f64>,
    tol: Tol,
    resolution: f64,
) -> Result<Vec<(FaceKey, f64, f64)>, MassPropsError> {
    let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
    let faces = crate::query::all_faces(body);
    let hook = round_hook(Some(QuadLane::certified()));
    let refs = References::points(
        body,
        faces.iter().copied(),
        band,
        Some(QuadLane::certified()),
    );
    let len = resolution_len(Length::from_meters(resolution), tol)?;
    faces
        .iter()
        .map(|&face| {
            let run = face_flux(
                body,
                face,
                band,
                &hook,
                tol,
                FaceRead::Window(RoundWindow::schedule(
                    geom_brep::props::quad::KERNEL_QUESTION_WORK,
                )),
                &refs,
                Some(len),
            )?;
            let told = run.terms().told();
            Ok((face, told.flux, told.area))
        })
        .collect()
}

/// [`mass_properties`]' reporting walk with every face read about its
/// shell's reference and no region carried ([`References`]): the one
/// point per shell the walk read before regions. Test vocabulary: the
/// rows that weigh a region's carry against that reading, each face run
/// to `resolution` (m) or its own stop.
///
/// # Errors
///
/// As [`mass_properties`], or a resolution finer than ε.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn mass_properties_one_point(
    body: &Body<f64>,
    tol: Tol,
    resolution: f64,
) -> Result<MassProperties<f64>, MassPropsError> {
    let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
    let faces = crate::query::all_faces(body);
    let hook = round_hook(Some(QuadLane::certified()));
    let refs = References::of(body, faces.iter().copied(), band, None, None);
    let len = resolution_len(Length::from_meters(resolution), tol)?;
    let runs = decide_faces(&faces, |&face| {
        face_flux(
            body,
            face,
            band,
            &hook,
            tol,
            FaceRead::Window(RoundWindow::schedule(
                geom_brep::props::quad::KERNEL_QUESTION_WORK,
            )),
            &refs,
            Some(len),
        )
    })?;
    Ok(fold_runs(&runs))
}

/// **Every walk a door enters, on `body`**, each through the certified
/// lane over the whole face arena, one [`DoorRead`] each, under `settle`:
/// the reporting walk ([`mass_properties`]'s), the target walk
/// ([`measure_to`]) and its continuation ([`SignCertificate::measure`]),
/// a sign walk settled at round 0 ([`walk_set`]) and its continuation,
/// which refines from where round 0 left the faces, the sign walk refined
/// until it can refine no further and its interval re-derivation ([`rederive`]), and each
/// shell's role walk ([`shell_volume_role`]). Test vocabulary: the
/// rows that pin every door to one point per region.
///
/// # Errors
///
/// A walk's refusal, as [`mass_properties`] reports it.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn every_door(
    body: &Body<f64>,
    tol: Tol,
    settle: Question<f64>,
) -> Result<Vec<DoorRead>, MassPropsError> {
    let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
    let faces = crate::query::all_faces(body);
    let lane = Some(QuadLane::certified());
    let span = |p: &MassProperties<f64>| {
        let e = p.enclosure();
        e.volume.map(Ends::pair)
    };
    let mut out = Vec::new();
    let mut door = |door, read: &mut dyn FnMut() -> Result<DoorOutcome, MassPropsError>| {
        let (outcome, reads) = read_points::recorded(body, read);
        out.push(DoorRead {
            door,
            outcome: outcome?,
            reads,
        });
        Ok::<(), MassPropsError>(())
    };
    door("the reporting walk", &mut || {
        Ok(DoorOutcome::Span(span(
            &measure_to(body, &faces, band, tol, settle)?.1.props(),
        )))
    })?;
    let mut certificate = None;
    door("the target walk", &mut || {
        let (_, walked) = measure_to(body, &faces, band, tol, settle)?;
        certificate = Some(walked);
        Ok(DoorOutcome::Span(None))
    })?;
    door("the target walk's continuation", &mut || {
        let walked = certificate.take().ok_or(MassPropsError::Corrupt {
            what: "the target walk ran",
        })?;
        Ok(DoorOutcome::Span(span(&walked.measure(settle)?.enclosure)))
    })?;
    door("a sign walk settled at round 0", &mut || {
        let mut walked = SignCertificate::first_read(
            body,
            &faces,
            band,
            tol,
            lane,
            FaceWalk::Mapped,
            Budget::KERNEL,
        )?;
        let _ = walk_set(&mut [&mut walked], |_| Ask::Decided(()));
        certificate = Some(walked);
        Ok(DoorOutcome::Span(None))
    })?;
    door("its continuation to the target", &mut || {
        let walked = certificate.take().ok_or(MassPropsError::Corrupt {
            what: "the sign walk ran",
        })?;
        Ok(DoorOutcome::Span(span(&walked.measure(settle)?.enclosure)))
    })?;
    let mut past = None;
    door("the sign walk refined past the target", &mut || {
        let mut walked = SignCertificate::first_read(
            body,
            &faces,
            band,
            tol,
            lane,
            FaceWalk::Mapped,
            Budget::KERNEL,
        )?;
        let _ = walk_set(&mut [&mut walked], |_| Ask::<()>::Refine(vec![Waits::FLUX]));
        let props = walked.props();
        past = Some(walked);
        Ok(DoorOutcome::Span(span(&props)))
    })?;
    door("its interval re-derivation", &mut || {
        let walked = past.as_ref().ok_or(MassPropsError::Corrupt {
            what: "the sign walk ran",
        })?;
        let interval = rederive(body, band, tol, QuadLane::certified(), &walked.runs, true)?.volume;
        Ok(DoorOutcome::Span(Some((
            geom_core::test_support::RawEnds::lo(interval),
            geom_core::test_support::RawEnds::hi(interval),
        ))))
    })?;
    for (shell, _) in body.shells.iter() {
        door("a shell's role walk", &mut || {
            Ok(DoorOutcome::Role(shell_volume_role(
                body, shell, band, tol, lane,
            )))
        })?;
    }
    Ok(out)
}

/// One curved closed-form face read two ways ([`closed_form_reads`]),
/// each a `(flux, area)` pair of `(lo, hi)` enclosures about the face's
/// reference. Test vocabulary.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[derive(Debug)]
pub struct ClosedFormRead {
    /// The face.
    pub face: FaceKey,
    /// The walk's own sums as intervals, at a scalar whose sums are
    /// enclosures ([`VolumeSignRead::OwnSum`]); `None` at a scalar that
    /// rounds.
    pub walked: Option<[(f64, f64); 2]>,
    /// The closed form run again at the interval scalar over the face's
    /// geometry lifted ([`lifted_closed_form`]), or its refusal.
    pub lifted: Result<[(f64, f64); 2], MassPropsError>,
}

/// **Every curved closed-form face of `body` read two ways**, off a role
/// walk's round 0: the walk's own sums lifted as they stand (at a scalar
/// whose sums are enclosures, where check 7 reads them), and the closed
/// form run again over the lifted geometry (what the re-derivation reads
/// at a scalar that rounds). Planes and quadrature faces are left out.
/// Test vocabulary: the rows that hold the two readings against each
/// other.
///
/// # Errors
///
/// The walk's refusal of a face.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn closed_form_reads<T: CertifiedPolicy + geom_core::CertifiedBounds>(
    body: &Body<T>,
    tol: Tol,
) -> Result<Vec<ClosedFormRead>, MassPropsError> {
    use geom_core::test_support::RawEnds as _;
    let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
    let faces = crate::query::all_faces(body);
    let lane = QuadLane::certified();
    let walked = SignCertificate::first_read(
        body,
        &faces,
        band,
        tol,
        Some(lane),
        FaceWalk::Mapped,
        Budget::KERNEL,
    )?;
    let ends =
        |(flux, area): (Interval, Interval)| [(flux.lo(), flux.hi()), (area.lo(), area.hi())];
    let mut reads = Vec::new();
    for run in &walked.runs {
        let surface = body.proven_face(run.face).expect_described();
        let FaceFlux::Closed(closed) = &run.contribution else {
            continue;
        };
        if matches!(surface, Surface::Plane { .. }) {
            continue;
        }
        reads.push(ClosedFormRead {
            face: run.face,
            walked: matches!(volume_sign::<T>(), VolumeSignRead::OwnSum).then(|| {
                ends((
                    lane.lift(closed.flux) + run.about.carry().unwrap_or_else(Interval::zero),
                    lane.lift(closed.area),
                ))
            }),
            lifted: lifted_closed_form(body, band, lane, run).map(|(read, _)| ends(read)),
        });
    }
    Ok(reads)
}

/// **Check 7's volume reading of `body`, finished or not**: the role walk
/// over every face through the certified lane under check 7's name, as
/// the at-rest gate makes it, and the volume's bracket it leaves
/// (`(lo, hi)`): at a scalar that rounds, the interval re-derivation; at
/// one whose sums are enclosures, the walk's own enclosure stepped
/// outward ([`SignCertificate::outward_volume`]). The role is `None`
/// where the walk ends with the sign unread. Test vocabulary: the rows
/// that read the volume of a body no door finishes.
///
/// # Errors
///
/// The walk's refusal of a face at round 0, and at a scalar that rounds
/// the re-derivation's refusal.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn volume_role_reading<T: CertifiedPolicy + geom_core::CertifiedBounds>(
    body: &Body<T>,
    tol: Tol,
) -> Result<(Option<ShellRole>, (f64, f64)), MassPropsError> {
    let (role, certificate) = check_seven_walk(body, tol)?;
    let volume = match rederived_round(body, certificate.band, tol, &certificate.runs) {
        Some(rederived) => {
            let volume = rederived?.volume;
            (
                geom_core::test_support::RawEnds::lo(volume),
                geom_core::test_support::RawEnds::hi(volume),
            )
        }
        None => certificate.outward_volume(),
    };
    Ok((role, volume))
}

/// **The value check 7 reads `body`'s sign off over a box, at its
/// ends**: the role, and the ends ([`Bounds::ends`]) of the role walk's
/// own sum (`Round::own_sum`, the value `Round::certify` reads), where
/// [`volume_role_reading`] answers the certificate's outward volume. At
/// the symbolic box scalar; `None` where the sum does not certify.
/// Test vocabulary: the rows that hold the certified reading against a
/// box's members.
///
/// # Errors
///
/// As [`volume_role_reading`].
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[allow(clippy::type_complexity)]
pub fn volume_role_door_reading(
    body: &Body<geom_core::Sym<Interval>>,
    tol: Tol,
) -> Result<(Option<ShellRole>, Option<(f64, f64)>), MassPropsError> {
    let (role, certificate) = check_seven_walk(body, tol)?;
    let round = Round {
        body,
        band: certificate.band,
        tol,
        runs: &certificate.runs,
    };
    let props = round.props();
    let past = past_the_closed_sum(props.quadrature.map(|q| q.volume));
    Ok((
        role,
        props.closed.volume.ends().map(|closed| {
            let (lo, hi) = closed.pair();
            (
                -interval::add_up(-lo, -past.0),
                interval::add_up(hi, past.1),
            )
        }),
    ))
}

/// Check 7's role walk over `body`, finished or not, through the
/// scalar's own lane: the role, `None` where the sign is unread, and the
/// certificate it leaves.
#[cfg(any(test, feature = "test-support"))]
#[allow(clippy::type_complexity)]
fn check_seven_walk<T: AtRestPolicy>(
    body: &Body<T>,
    tol: Tol,
) -> Result<(Option<ShellRole>, SignCertificate<'_, T>), MassPropsError> {
    let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
    let faces = crate::query::all_faces(body);
    let (role, certificate) = role_walk(
        body,
        &faces,
        band,
        tol,
        T::quad_lane(),
        crate::validate::PLUS_V_SIGN,
    )?;
    let role = match role {
        Ok(role) => Some(role),
        Err(RoleWalkRefusal::Refused(source)) => return Err(source),
        Err(RoleWalkRefusal::Poisoned(_) | RoleWalkRefusal::Unread { .. }) => None,
    };
    Ok((role, certificate))
}

/// One door [`every_door`] entered: its name, what it answered, and every
/// face read it made ([`read_points::recorded`]). Test vocabulary.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[derive(Debug)]
pub struct DoorRead {
    /// The door.
    pub door: &'static str,
    /// What it answered.
    pub outcome: DoorOutcome,
    /// Each face it read and whether it read it about its carried
    /// region's point, in the order it read them.
    pub reads: Vec<(FaceKey, bool)>,
}

/// What a door [`every_door`] entered answered. Test vocabulary.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[derive(Debug)]
pub enum DoorOutcome {
    /// A volume enclosure `(lo, hi)`, or `None` for a walk read only by
    /// the door after it.
    Span(Option<(f64, f64)>),
    /// A shell's role.
    Role(Result<ShellRole, ShellClassifyError>),
}

/// Every shell's quadrature regions ([`quadrature_regions`]), in arena
/// order, with each carried region's point and carry
/// ([`References`]; `None` for one that is not carried), read through the scalar's own
/// certified lane ([`AtRestPolicy::quad_lane`]; none carried at a scalar
/// with none). A region read in pieces ([`carried_in_pieces`]) is listed
/// as its pieces, their one carry on the first. Test vocabulary.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[must_use]
#[allow(clippy::type_complexity)]
pub fn region_carries_of<T: AtRestPolicy>(
    body: &Body<T>,
    band: Band,
) -> Vec<(ShellKey, Vec<(Vec<FaceKey>, Option<(Point3<T>, Interval)>)>)> {
    let held: std::collections::BTreeSet<FaceKey> =
        crate::query::all_faces(body).into_iter().collect();
    body.shells
        .iter()
        .map(|(shell, _)| {
            let quadrature = quadrature_regions(body, shell);
            let c = reference_of(body, shell, &quadrature);
            let carried = T::quad_lane().map_or_else(Vec::new, |lane| {
                lane.region_carries(body, c, quadrature.clone(), &held, band)
            });
            let regions = quadrature
                .into_iter()
                .flat_map(|faces| {
                    let held: Vec<_> = carried
                        .iter()
                        .filter(|r| faces.contains(&r.faces[0]))
                        .map(|r| (r.faces.clone(), Some((r.point, r.carry))))
                        .collect();
                    if held.is_empty() {
                        vec![(faces, None)]
                    } else {
                        held
                    }
                })
                .collect();
            (shell, regions)
        })
        .collect()
}

/// One face's reading as [`mass_properties`] takes it: its flux term
/// about its shell's reference ([`shell_reference`]), or its carried
/// region's ([`References`]), and its area, each with its half-width, and
/// the first round a quadrature face meets the reporting target at
/// (`None` for a closed-form face, or where no round of the schedule meets
/// it). A carried region's first face's term holds the region's whole
/// carry to the shell's reference, as the walk folds it. Test vocabulary:
/// a row that pins one face of a body another face of which refuses.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[derive(Clone, Copy, Debug)]
pub struct FaceReading {
    /// The flux term about the point the face is read about, with its
    /// region's carry where it is a carried region's first face.
    pub flux: f64,
    /// Its half-width.
    pub flux_pad: f64,
    /// The face's area.
    pub area: f64,
    /// Its half-width.
    pub area_pad: f64,
    /// The first round meeting the resolution.
    pub met_at: Option<usize>,
}

/// [`FaceReading`] of `face`, read alone.
///
/// # Errors
///
/// The face's own refusal, as [`mass_properties`] reports it.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn face_reading(
    body: &Body<f64>,
    face: FaceKey,
    tol: Tol,
    resolution: f64,
) -> Result<FaceReading, MassPropsError> {
    face_reading_with(body, face, tol, Some(QuadLane::certified()), resolution)
}

/// [`face_reading`] through the structural door's closed forms alone
/// ([`mass_properties_structural`]).
///
/// # Errors
///
/// The face's own refusal, as [`mass_properties_structural`] reports it.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn face_reading_structural(
    body: &Body<f64>,
    face: FaceKey,
    tol: Tol,
    resolution: f64,
) -> Result<FaceReading, MassPropsError> {
    face_reading_with(body, face, tol, None, resolution)
}

/// The most rounds [`face_reading_with`] reads.
#[cfg(any(test, feature = "test-support"))]
// work-bound: unspendable — a lane's own schedule ends first, and the reading asserts that it did
const ROUNDS_READ: usize = 64;

/// Round `at` alone, or a face's first reading as a walk takes it.
#[cfg(any(test, feature = "test-support"))]
const fn round_or_first(at: usize) -> RoundWindow {
    if at == 0 {
        RoundWindow::first_enclosure()
    } else {
        RoundWindow::at(at)
    }
}

#[cfg(any(test, feature = "test-support"))]
fn face_reading_with(
    body: &Body<f64>,
    face: FaceKey,
    tol: Tol,
    lane: Option<QuadLane<f64>>,
    resolution: f64,
) -> Result<FaceReading, MassPropsError> {
    let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
    let faces = crate::query::all_faces(body);
    let hook = round_hook(lane);
    let refs = References::of(body, faces.iter().copied(), band, lane, None);
    let len = resolution_len(Length::from_meters(resolution), tol)?;
    let read = |window| {
        face_flux(
            body,
            face,
            band,
            &hook,
            tol,
            FaceRead::Window(window),
            &refs,
            Some(len),
        )
    };
    let run = read(RoundWindow::schedule(
        geom_brep::props::quad::KERNEL_QUESTION_WORK,
    ))?;
    let mut met_at = None;
    if run.contribution.enclosure().is_some() {
        // Each lane's schedule ends long before this bound; a lane that
        // did not would read here as a bound reached, not a round met.
        let mut ended = false;
        let mut round = Some(0);
        for _ in 0..ROUNDS_READ {
            let Some(at) = round else {
                ended = true;
                break;
            };
            let run = read(round_or_first(at))?;
            if run.meets(len) {
                met_at = run.ran();
                ended = true;
                break;
            }
            round = run.next_round();
        }
        assert!(ended, "a face's schedule ran past {ROUNDS_READ} rounds");
    }
    let c = run.terms().told();
    Ok(FaceReading {
        flux: c.flux,
        flux_pad: c.flux_pad,
        area: c.area,
        area_pad: c.area_pad,
        met_at,
    })
}

/// Every shell of `body` with the point its faces are read about
/// ([`shell_reference`]), in arena order. Test vocabulary.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
#[must_use]
pub fn shell_references(body: &Body<f64>) -> Vec<(ShellKey, Point3<f64>)> {
    body.shells
        .iter()
        .map(|(key, _)| (key, shell_reference(body, key)))
        .collect()
}

/// Every quadrature face of `body` with the first round its lane meets
/// `resolution` (m) at, each read alone at that round about the
/// point [`mass_properties`] reads it about ([`References`]):
/// `(face, its surface's kind, round)`, `None` where no round of the
/// schedule meets it. Test vocabulary: two poses of one body compare their faces'
/// rounds, which say whether a face's width depends on where it sits.
///
/// # Errors
///
/// As [`mass_properties`], for a face refused outright, or a resolution
/// finer than ε.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub fn quadrature_rounds(
    body: &Body<f64>,
    tol: Tol,
    resolution: f64,
) -> Result<Vec<(FaceKey, geom::SurfaceKind, Option<usize>)>, MassPropsError> {
    let band = Band::linear(tol).map_err(|error| MassPropsError::Band { error })?;
    let faces = crate::query::all_faces(body);
    let hook = round_hook(Some(QuadLane::certified()));
    let refs = References::of(
        body,
        faces.iter().copied(),
        band,
        Some(QuadLane::certified()),
        None,
    );
    let len = resolution_len(Length::from_meters(resolution), tol)?;
    let mut rounds = Vec::new();
    for &face in &faces {
        let (mut met, mut quadrature) = (None, false);
        let mut round = Some(0);
        while let Some(at) = round {
            let run = face_flux(
                body,
                face,
                band,
                &hook,
                tol,
                FaceRead::Window(round_or_first(at)),
                &refs,
                Some(len),
            )?;
            quadrature = run.contribution.enclosure().is_some();
            if quadrature && run.meets(len) {
                met = run.ran();
                break;
            }
            round = run.next_round();
        }
        if quadrature {
            rounds.push((face, body.proven_face(face).expect_described().kind(), met));
        }
    }
    Ok(rounds)
}

/// The face walk's sum.
///
/// **The order is the RUNS' order**, and the sum accumulates in it
/// (D9's idiom 2): this fold never re-orders, so whichever walk built
/// the slice decides the vocabulary — face-arena order for the
/// whole-body walks and the continuation, the shell's own face list
/// for [`classify_shells_of`]. The enclosure exists whenever every
/// face produced bounds at all, which a face whose lane stopped short
/// of a resolution still does.
///
/// The closed forms sum at the scalar and the enclosures as intervals.
/// The numbers to report sum beside them, each face's value or midpoint
/// in the same order.
fn fold_runs<T: AtRestPolicy>(runs: &[FaceRun<T>]) -> MassProperties<T> {
    let (mut flux, mut area) = (T::zero(), T::zero());
    let mut quadrature: Option<(Interval, Interval)> = None;
    let (mut mid_flux, mut mid_area) = (0.0f64, 0.0f64);
    let (mut flux_pad, mut area_pad) = (0.0f64, 0.0f64);
    for run in runs {
        let terms = run.terms();
        if let Some(c) = terms.closed {
            flux = flux + c.flux;
            area = area + c.area;
        }
        if let Some((f, a)) = terms.quadrature {
            quadrature = Some(quadrature.map_or((f, a), |(flux, area)| (flux + f, area + a)));
        }
        let told = terms.told();
        mid_flux += told.flux;
        mid_area += told.area;
        // The pads are half-widths, summed and divided rounding up so
        // the whole's is no less than the faces' (`0.0` stays exact).
        flux_pad = interval::add_up(flux_pad, told.flux_pad);
        area_pad = interval::add_up(area_pad, told.area_pad);
    }
    MassProperties {
        closed: Mass {
            volume: flux / T::from_f64(3.0),
            surface_area: area,
        },
        quadrature: quadrature.map(|(flux, area)| Mass {
            volume: flux / Interval::from_f64(3.0),
            surface_area: area,
        }),
        volume: mid_flux / 3.0,
        surface_area: mid_area,
        volume_pad: interval::div_up(flux_pad, 3.0),
        area_pad,
    }
}

/// **What one face adds to a walk's sums** ([`fold_runs`]): its closed
/// form, or its quadrature's `(flux, area)` enclosures, which hold its
/// region's carry. A closed-form face that a region's carry falls to adds
/// both.
struct FaceTerms<T: Real> {
    closed: Option<FaceContribution<T>>,
    quadrature: Option<(Interval, Interval)>,
}

/// One face's terms as numbers to report: each value or midpoint, and
/// its half-width.
struct ToldTerms {
    flux: f64,
    area: f64,
    flux_pad: f64,
    area_pad: f64,
}

impl<T: AtRestPolicy> FaceTerms<T> {
    fn told(&self) -> ToldTerms {
        let mid = |closed: fn(&FaceContribution<T>) -> T, q: Option<Interval>| {
            // A closed form's own width, at a scalar whose sums are
            // enclosures, is `MassProperties::closed`'s to say.
            let own = self
                .closed
                .as_ref()
                .map(|c| quad_lane::mid_pad(T::reported(closed(c))).0);
            match (own, q.map(quad_lane::mid_pad)) {
                (Some(own), Some((mid, pad))) => (own + mid, pad),
                (Some(own), None) => (own, 0.0),
                (None, Some(told)) => told,
                (None, None) => (0.0, 0.0),
            }
        };
        let (flux, flux_pad) = mid(|c| c.flux, self.quadrature.map(|q| q.0));
        let (area, area_pad) = mid(|c| c.area, self.quadrature.map(|q| q.1));
        ToldTerms {
            flux,
            area,
            flux_pad,
            area_pad,
        }
    }
}

/// One face's divergence-theorem contribution: the unit shared by the
/// whole-body walk ([`mass_properties`]) and the per-shell walk
/// ([`classify_shells`]) — one flux implementation, restricted by choosing
/// which faces to visit, never re-derived.
#[derive(Clone)]
enum FaceFlux<T: Real> {
    /// A closed form at the scalar, without its region's carry
    /// ([`ReadAbout::carry`]), which is a bound.
    Closed(FaceContribution<T>),
    /// The quadrature's enclosures as the lane returned them, with the
    /// region's carry in the flux.
    Quadrature { flux: Interval, area: Interval },
}

impl<T: Real> FaceFlux<T> {
    /// The quadrature's `(flux, area)`; `None` for a closed-form face,
    /// whose enclosure [`rederive`] reads.
    fn enclosure(&self) -> Option<(Interval, Interval)> {
        match self {
            Self::Closed(_) => None,
            Self::Quadrature { flux, area } => Some((*flux, *area)),
        }
    }
}

/// One face's contribution and where its refinement stands — the unit
/// a walk that may be RESUMED carries, one per face in the walk's own
/// order ([`fold_runs`] says which walk uses which).
#[derive(Clone)]
struct FaceRun<T: Real> {
    /// The face this run is of.
    face: FaceKey,
    /// Its contribution: its narrowest enclosure, at the round
    /// [`Self::state`] names.
    contribution: FaceFlux<T>,
    /// Where its refinement stands.
    state: FaceState,
    /// What the face was read about ([`References`]): a continuation
    /// reads it about the same point, with the same carry, and so does an
    /// interval re-derivation.
    about: ReadAbout<T>,
}

/// **Where a face's refinement stands**: one state, minted by
/// [`face_flux_about`] from the lane's answer and moved by
/// [`FaceRun::advance`] alone.
#[derive(Clone, Debug)]
enum FaceState {
    /// A closed-form face: no rounds.
    Closed,
    /// A quadrature face.
    Quad {
        /// The round its kept enclosure was taken at — the round
        /// [`rederive`] reads again.
        taken: usize,
        /// The round its kept area was taken at, where the rounds read it.
        area_taken: usize,
        /// The last round its lane ran.
        ran: usize,
        /// Why the face would stop after `ran`.
        stop: FaceStop,
        /// What the walk spends on it, and what refining it buys.
        work: FaceWork,
        /// What its lane holds of the face across reads
        /// ([`LaneRun::held`]), handed back to every later read of it while
        /// its stored numbers stand ([`FaceRun::reread`]).
        held: Option<Box<HeldFace>>,
    },
    /// A face on the rectangle lane, refined per knot-span cell.
    Cells(Box<FaceCells>),
    /// A read of a face's area alone, which [`FaceRun::advance`] merges into
    /// the run that holds the face's flux.
    Area(Box<FaceArea>),
}

/// **A rectangle face's knot-span cells as a walk refines them**
/// ([`geom_brep::props::quad::CellsRun`]): each cell's narrowest read and
/// its last, and what the face adds whole. The face's flux is its
/// cells' kept enclosures summed with its rest.
#[derive(Clone, Debug)]
struct FaceCells {
    /// One slot per cell; `None` only in a partial read, before
    /// [`FaceRun::advance`] merges it into the cells it holds.
    cells: Vec<Option<CellState>>,
    /// The flux the face adds once.
    rest: Interval,
    /// The face's area; `None` in a partial read, which
    /// [`FaceRun::advance`] merges into a face that holds it.
    area: Option<FaceArea>,
    /// The face's boundary length (m), over which its extent gate
    /// meters the area ([`FaceRun::extent`]).
    perimeter: f64,
    /// The work of every cell's round 0 and of the area's first reading: the
    /// face's share of the reading.
    reading: usize,
    /// A later read that refused outright: the face stands at the cells
    /// it held ([`FaceStop::Refused`]'s rule).
    refused: Option<MassPropsError>,
}

/// One cell of a [`FaceCells`]: its narrowest read, and its last.
#[derive(Clone, Copy, Debug)]
struct CellState {
    kept: geom_brep::props::quad::CellRead,
    last: geom_brep::props::quad::CellRead,
}

impl FaceCells {
    /// The cells `run` read, as a face holds them.
    fn of(run: CellsRun) -> Self {
        let reading = run
            .cells
            .iter()
            .flatten()
            .fold(run.area.as_ref().map_or(0, FaceArea::spent), |sum, cell| {
                sum.saturating_add(cell.spent)
            });
        Self {
            cells: run
                .cells
                .into_iter()
                .map(|cell| {
                    cell.map(|read| CellState {
                        kept: read,
                        last: read,
                    })
                })
                .collect(),
            rest: run.rest,
            area: run.area,
            perimeter: run.perimeter,
            reading,
            refused: None,
        }
    }

    /// The face's flux and area enclosures as its cells stand: a partial
    /// read's area is no area, until it is merged.
    fn enclosure(&self) -> (Interval, Interval) {
        let flux = self
            .cells
            .iter()
            .flatten()
            .fold(self.rest, |flux, cell| flux + cell.kept.flux);
        let area = self.area.as_ref().map(FaceArea::enclosure);
        (flux, area.unwrap_or_else(Interval::zero))
    }

    /// The face's contribution as its cells stand, `carry` added to its
    /// flux.
    fn contribution<T: Real>(&self, carry: Option<Interval>) -> FaceFlux<T> {
        let (flux, area) = self.enclosure();
        let flux = flux + carry.unwrap_or_else(Interval::zero);
        FaceFlux::Quadrature { flux, area }
    }

    /// `read`'s cells merged in: each cell read takes its last read, and
    /// keeps the narrower of its two enclosures.
    fn merge(&mut self, read: Self) {
        for (held, new) in self.cells.iter_mut().zip(read.cells) {
            let (Some(held), Some(new)) = (held, new) else {
                continue;
            };
            held.last = new.last;
            if geom_brep::props::quad::narrower(new.last.flux, held.kept.flux) {
                held.kept = new.last;
            }
        }
    }

    /// Every cell a walk can refine: `(cell, its next round, its work)`.
    fn open(&self) -> impl Iterator<Item = (usize, usize, Step)> + '_ {
        self.cells
            .iter()
            .enumerate()
            .filter(|_| self.refused.is_none())
            .filter_map(|(c, cell)| {
                let cell = cell.as_ref()?;
                (!cell.last.at_floor()).then_some((
                    c,
                    cell.last.round + 1,
                    Step {
                        removes: cell.last.removable,
                        cost: cell.last.next_cost,
                    },
                ))
            })
    }
}

/// **What a quadrature face costs a walk** ([`walk_set`]): the walk's
/// unit, `geom_brep::props::quad::KERNEL_QUESTION_WORK`'s.
#[derive(Clone, Copy, Debug, PartialEq)]
struct FaceWork {
    /// The work of its round 0 and of entering it: its share of reading the
    /// surface once.
    reading: usize,
    /// The work its lane's last call spent.
    spent: usize,
    /// The work of the round after `ran`.
    next_cost: usize,
    /// The parts of the last round's flux width and of its area's that the
    /// next round removes: what it buys.
    removable: f64,
    area_removable: f64,
}

/// One finer read of a part of a face: the width it takes off, of the flux
/// or of the area, and its work.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Step {
    removes: f64,
    cost: usize,
}

/// **Why a quadrature face would stop after its last round.**
#[derive(Clone, Debug, PartialEq)]
enum FaceStop {
    /// The lane's own stop: [`LaneStop::Refinable`] where a later round
    /// can narrow, or [`LaneStop::Floor`]. Whether that round fits is the
    /// walk's budget's question, so a lane's [`LaneStop::Wall`] is read as
    /// refinable.
    Lane(LaneStop),
    /// A later round refused outright. The face stands at the enclosure
    /// it held, which is sound, and refines no further; the refusal
    /// surfaces only where a reading cannot be made without the face
    /// ([`walk_set`], [`SignCertificate::measure`]).
    Refused(MassPropsError),
}

impl<T: Real> FaceRun<T> {
    /// **The one transition**: this face's next window, `run`, in place —
    /// keeping the narrower flux and the narrower area, always, as the
    /// lane keeps its flux within one call ([`geom_brep::props::quad::narrower`]),
    /// so a face walked one round at a time ends where a whole-schedule
    /// call does.
    ///
    /// Where the face goes next (the round its lane ran and its stop) is
    /// the new window's: it is the round the lane just ran, and a
    /// resumption follows it. The answer (the contribution, and the
    /// round it was taken at) is the kept enclosure's.
    ///
    /// A round refused outright leaves the face at the enclosure it held,
    /// stopped on the refusal ([`FaceStop::Refused`]).
    fn advance(&mut self, next: Result<Self, MassPropsError>) {
        let run = match next {
            Ok(run) => run,
            Err(refusal) => {
                match &mut self.state {
                    FaceState::Quad { stop, .. } => *stop = FaceStop::Refused(refusal),
                    FaceState::Cells(cells) => cells.refused = Some(refusal),
                    FaceState::Closed | FaceState::Area(_) => {}
                }
                return;
            }
        };
        if let FaceState::Area(read) = run.state {
            if let FaceFlux::Quadrature { area, .. } = &mut self.contribution {
                *area = read.enclosure();
            }
            match &mut self.state {
                FaceState::Cells(cells) => cells.area = Some(*read),
                FaceState::Quad {
                    held: Some(held), ..
                } => held.area = *read,
                _ => unreachable!("an area is read on for a face that holds one"),
            }
            return;
        }
        if let FaceState::Cells(held) = &mut self.state {
            let FaceState::Cells(read) = run.state else {
                unreachable!("a face read per cell reads per cell again")
            };
            held.merge(*read);
            self.contribution = held.contribution(self.about.carry());
            return;
        }
        // The area a face holds is no round's.
        let was = core::mem::replace(self, run);
        let (
            FaceState::Quad {
                taken,
                area_taken,
                work,
                held,
                ..
            },
            FaceState::Quad {
                taken: was_taken,
                area_taken: was_area_taken,
                work: was_work,
                ..
            },
        ) = (&mut self.state, &was.state)
        else {
            return;
        };
        work.reading = was_work.reading;
        let (
            FaceFlux::Quadrature { flux, area },
            FaceFlux::Quadrature {
                flux: was_flux,
                area: was_area,
            },
        ) = (&mut self.contribution, was.contribution)
        else {
            return;
        };
        if geom_brep::props::quad::narrower(was_flux, *flux) {
            *flux = was_flux;
            *taken = *was_taken;
        }
        if held.is_none() && geom_brep::props::quad::narrower(was_area, *area) {
            *area = was_area;
            *area_taken = *was_area_taken;
        }
    }

    /// **The run of a face whose stored numbers changed under it**: what was
    /// held of the face is marked so, and the next read reads it off the face
    /// as it stands, and says that it does.
    fn reread(mut self) -> Self {
        match &mut self.state {
            FaceState::Quad { held, work, .. } => {
                if let Some(face) = held.take() {
                    work.next_cost = work.next_cost.saturating_add(face.entry);
                    *held = Some(Box::new(face.moved()));
                }
            }
            FaceState::Cells(cells) => cells.area = cells.area.take().map(FaceArea::moved),
            FaceState::Closed | FaceState::Area(_) => {}
        }
        self
    }

    /// What the face's lane holds of it across reads, if it holds anything.
    fn held(&self) -> Option<&HeldFace> {
        match &self.state {
            FaceState::Quad { held, .. } => held.as_deref(),
            FaceState::Cells(_) | FaceState::Closed | FaceState::Area(_) => None,
        }
    }

    /// The area the face holds apart from its flux's rounds, on every spline
    /// lane; `None` for a face whose rounds read its area with its flux, and
    /// for a closed form.
    fn area(&self) -> Option<&FaceArea> {
        match &self.state {
            FaceState::Quad { held, .. } => held.as_ref().map(|held| &held.area),
            FaceState::Cells(cells) => cells.area.as_ref(),
            FaceState::Closed | FaceState::Area(_) => None,
        }
    }

    /// **The face's extent gate where a resolution is met**
    /// (`geom_brep::QuadRead::FaceExtent`, [`geom_brep::props::quad::cell_face_extent`]):
    /// a rectangle face's area as it stands, metered over its
    /// boundary. A one-cell lane's face asks it of a round it accepts,
    /// which no walk does (`work/quad/no-walk-asks-the-face-extent-gate.md`).
    fn extent(&self, band: Band) -> Result<(), PropsError>
    where
        T: Decide,
    {
        match &self.state {
            FaceState::Cells(cells) => cells.area.as_ref().map_or(Ok(()), |area| {
                geom_brep::props::quad::cell_face_extent::<T>(
                    area.enclosure(),
                    cells.perimeter,
                    band,
                )
            }),
            _ => Ok(()),
        }
    }

    /// The work of the face's round 0, with what entering it costs: its share of
    /// reading the surface once.
    fn reading(&self) -> usize {
        match &self.state {
            FaceState::Quad { work, .. } => work.reading,
            FaceState::Cells(cells) => cells.reading,
            FaceState::Closed | FaceState::Area(_) => 0,
        }
    }

    /// The work the read that minted this run spent: a window's rounds,
    /// the cells a per-cell read read with the area beside them, or an area's
    /// blocks.
    fn spent(&self) -> usize {
        match &self.state {
            FaceState::Quad { work, .. } => work.spent,
            FaceState::Cells(cells) => cells.cells.iter().flatten().fold(
                cells.area.as_ref().map_or(0, FaceArea::spent),
                |sum, cell| sum.saturating_add(cell.last.spent),
            ),
            FaceState::Area(area) => area.spent(),
            FaceState::Closed => 0,
        }
    }

    /// **Everything of this face that a question's answer waits on and a walk
    /// can refine** ([`Unit`]): of the flux, its next round where its lane
    /// reads it whole, or each of its knot-span cells that can refine; and of
    /// the area, each of its blocks that can, or the same next round where the
    /// round reads the area with the flux.
    fn units(&self, slot: usize, waits: Waits) -> Vec<Unit> {
        if self.refused().is_some() || waits.of.is_some_and(|face| face != self.face) {
            return Vec::new();
        }
        let mut units = Vec::new();
        let mut open = |part, round, gain: f64, cost| {
            if gain.is_nan() || gain > 0.0 {
                units.push(Unit {
                    slot,
                    part,
                    round,
                    gain,
                    cost,
                });
            }
        };
        match &self.state {
            FaceState::Quad {
                work, held, ran, ..
            } => {
                // A round that reads the area with the flux can be worth it for
                // the area alone, the flux at its floor.
                // What the round takes off a reading with no bound has none
                // either, however its terms were summed.
                let removes = |removes: f64, read: Interval| {
                    if !across(read).is_finite() {
                        f64::INFINITY
                    } else if geom_brep::props::quad::at_floor(removes, across(read)) {
                        0.0
                    } else {
                        removes
                    }
                };
                let (of_flux, of_area) = match self.contribution.enclosure() {
                    Some((flux, area)) => (
                        if waits.flux > 0.0 {
                            waits.flux * removes(work.removable, flux)
                        } else {
                            0.0
                        },
                        if held.is_none() {
                            // Such a round does not say which end it moves.
                            let width = removes(work.area_removable, area);
                            waits.of_area(geom_brep::props::quad::EndsMove::shared(width, 0.5))
                        } else {
                            0.0
                        },
                    ),
                    None => (0.0, 0.0),
                };
                if let Some(round) = self.next_round() {
                    let gain = of_flux + of_area;
                    open(Part::Whole, round, gain, work.next_cost);
                } else if of_area > 0.0 {
                    open(Part::Whole, ran + 1, of_area, work.next_cost);
                }
            }
            FaceState::Cells(cells) => {
                for (cell, round, step) in cells.open() {
                    let gain = waits.flux * step.removes;
                    open(Part::Cell(cell), round, gain, step.cost);
                }
            }
            FaceState::Closed | FaceState::Area(_) => {}
        }
        for (block, moves, cost) in self.area().into_iter().flat_map(FaceArea::open) {
            open(Part::Block(block), 0, waits.of_area(moves), cost);
        }
        units
    }

    /// How far this face's least area may rise yet, about
    /// ([`FaceArea::may_rise`]); of an area read with the flux, half its width.
    fn may_rise(&self) -> f64 {
        match (self.area(), self.contribution.enclosure()) {
            (Some(area), _) => area.may_rise(),
            (None, Some((_, area))) => 0.5 * across(area),
            (None, None) => 0.0,
        }
    }

    /// The refusal a later round of this face met, where one stopped it.
    fn refused(&self) -> Option<&MassPropsError> {
        match &self.state {
            FaceState::Quad {
                stop: FaceStop::Refused(refusal),
                ..
            } => Some(refusal),
            FaceState::Cells(cells) => cells.refused.as_ref(),
            _ => None,
        }
    }

    /// The last round run, where the face's lane can refine past it.
    fn open_at(&self) -> Option<usize> {
        match self.state {
            FaceState::Quad {
                ran,
                stop: FaceStop::Lane(LaneStop::Refinable),
                ..
            } => Some(ran),
            _ => None,
        }
    }

    /// The last round run; `None` for a closed form and a face read per cell.
    #[cfg(any(test, feature = "test-support"))]
    fn ran(&self) -> Option<usize> {
        match self.state {
            FaceState::Quad { ran, .. } => Some(ran),
            FaceState::Closed | FaceState::Cells(_) | FaceState::Area(_) => None,
        }
    }

    /// The round a deciding walk takes this face to next: the one after
    /// [`Self::open_at`].
    fn next_round(&self) -> Option<usize> {
        self.open_at().map(|ran| ran + 1)
    }

    /// The kept enclosure's mean boundary displacement
    /// ([`geom_brep::props::quad::mean_boundary_displacement`]); `0` for
    /// a closed-form face, which carries no width.
    fn width_len(&self) -> Result<f64, PropsError> {
        match self.contribution.enclosure() {
            Some((flux, area)) => geom_brep::props::quad::mean_boundary_displacement(flux, area),
            None => Ok(0.0),
        }
    }

    /// Whether this face's kept enclosure meets a resolution of `len` on
    /// its own.
    #[cfg(any(test, feature = "test-support"))]
    fn meets(&self, len: f64) -> bool {
        self.width_len().is_ok_and(|width| width <= len)
    }
}

/// One loop flattened ([`loop_edges`]): its edges and the half-edges
/// walked, in traversal order.
pub(crate) type FlatLoop<T> = (Vec<LoopEdge<T>>, Vec<HalfEdgeKey>);

/// A face's loops as every integrator reads them: each cycle's chart
/// image ([`chart_image_edges`]) with its half-edges, the outer first,
/// then the rings, those that bound area
/// ([`geom_brep::chart_image::bounds_area`]). Empty where none does.
fn flat_loops<T: Decide>(face: FaceView<'_, T>) -> Result<Vec<FlatLoop<T>>, MassPropsError> {
    let mut loops = Vec::new();
    for (lp, _) in area_of(face)?.cycles() {
        let image = chart_image_edges(lp.cycle_loop())?;
        if geom_brep::chart_image::bounds_area(&image.0) {
            loops.push(image);
        }
    }
    Ok(loops)
}

/// A face's loops flattened ([`flat_loops`]), their edges alone.
fn face_loops<T: Decide>(face: FaceView<'_, T>) -> Result<Vec<Vec<LoopEdge<T>>>, MassPropsError> {
    Ok(edges_of(&flat_loops(face)?))
}

/// Flattened loops' edges alone.
fn edges_of<T: Decide>(loops: &[FlatLoop<T>]) -> Vec<Vec<LoopEdge<T>>> {
    loops.iter().map(|(edges, _)| edges.clone()).collect()
}

/// **A face's closed form**, at whatever scalar its geometry is read
/// at, over every loop: a plane, a cylinder, a torus, a cone, and a
/// sphere or a spheroid (which also read their sense). The face walk runs it
/// at the walk's scalar, and at a scalar that rounds [`QuadLane`]'s
/// `closed_form` runs it again at the interval scalar over the same
/// geometry lifted ([`rederive`]).
fn closed_form_of<U: Decide>(
    surface: &Surface<U>,
    loops: &[Vec<LoopEdge<U>>],
    held: &[Point3<U>],
    sense: geom_brep::FaceSense,
    band: Band,
) -> Result<FaceContribution<U>, PropsError> {
    match *surface {
        // A plane with no loop that bounds area takes the empty rule's
        // dispatch below, which refuses it.
        Surface::Plane { frame } if !loops.is_empty() => {
            planar_face(frame.origin(), frame.axis(), loops)
        }
        _ => {
            let loops: Vec<&[LoopEdge<U>]> = loops.iter().map(Vec::as_slice).collect();
            curved_face_holding(surface, &loops, held, sense, band)
        }
    }
}

/// [`closed_form_of`] about `about`: read there with the record as
/// stored, where the kind's closed form reads about any point
/// ([`geom_brep::props::curved_face_about`]); else the face's surface and loops
/// carried by `−about`, so its flux is read about that point and its
/// width is the face's own size's, wherever the body sits. A kind with
/// no analytic datum to move refuses ([`quad_lane::translated_surface`];
/// a spline face takes the quadrature, never this).
fn closed_form_about<U: Decide>(
    surface: &Surface<U>,
    loops: &[Vec<LoopEdge<U>>],
    held: &[Point3<U>],
    sense: geom_brep::FaceSense,
    band: Band,
    about: Point3<U>,
) -> Result<FaceContribution<U>, PropsError> {
    let unmoved = || PropsError::QuadratureUnsupported {
        what: "a closed-form face whose carrier has no datum to carry to its shell's reference",
    };
    if let Surface::Plane { frame } = *surface
        && !loops.is_empty()
    {
        return geom_brep::props::planar_face_about(frame.origin(), frame.axis(), loops, about);
    }
    let slices: Vec<&[LoopEdge<U>]> = loops.iter().map(Vec::as_slice).collect();
    if let Some(read) =
        geom_brep::props::curved_face_about(surface, &slices, held, sense, band, about)
    {
        return read;
    }
    carried_closed_form(surface, loops, held, sense, band, about).ok_or_else(unmoved)?
}

/// **A closed-form face carried by `−about` and read there**, for a kind
/// that is not read about a point as stored (a plane's own way, or
/// [`geom_brep::props::curved_face_about`]), at the walk's scalar ([`closed_form_about`]) and at
/// the interval scalar ([`quad_lane::closed_form`]) alike. A sphere's
/// anchor offset is read from its record as stored, before the carry, as
/// a plane's is: the offset does not move with the point, and the carried
/// centre rounds at its own distance from it, a radius off. `None` for a
/// kind with no analytic datum to move ([`quad_lane::moved_by`]).
fn carried_closed_form<U: Decide>(
    surface: &Surface<U>,
    loops: &[Vec<LoopEdge<U>>],
    held: &[Point3<U>],
    sense: geom_brep::FaceSense,
    band: Band,
    about: Point3<U>,
) -> Option<Result<FaceContribution<U>, PropsError>> {
    let (moved, moved_loops) = quad_lane::moved_by(surface, loops, about)?;
    let held: Vec<Point3<U>> = held
        .iter()
        .map(|&p| quad_lane::moved_point(p, about))
        .collect();
    if let Surface::Sphere { frame, radius } = surface
        && let Some(anchor) = geom_brep::props::loops_anchor(loops)
    {
        let offset = geom_brep::props::sphere_offset(&anchor, frame.origin(), radius.get());
        let loops: Vec<&[LoopEdge<U>]> = moved_loops.iter().map(Vec::as_slice).collect();
        return Some(geom_brep::props::sphere_face_at_offset(
            &moved, &loops, &held, offset, sense, band,
        ));
    }
    Some(closed_form_of(&moved, &moved_loops, &held, sense, band))
}

/// **The vertex a shell or region is read about**, on the face `face`:
/// of its outer loop's first half-edge's two ends, the one whose stored
/// point comes first by its coordinates in turn, x, then y, then z
/// ([`geom_brep::props::first_by_coordinates`]); where an enclosure leaves that order open,
/// the end the half-edge's edge starts at, where its carrier runs from
/// (`start(he_plus)`); a lone outer loop's vertex where the loop has no
/// edge. A stored vertex, so the levers about it are the body's own size
/// and moving geometry by it rounds no more than the body's coordinates
/// do. A pick that is never open keeps an interval body's reference one
/// point, where a select would widen it to both. It depends on neither
/// end's order nor on any key: `revert`, which keeps every loop's
/// `first` and every edge's curve, swaps that half-edge's ends and swaps
/// `he_plus` with `he_minus`, so neither rule moves; it reads a body and
/// its reverse about one vertex, and their volumes negate bit for bit
/// where each face's term does. A body written out and read back keeps
/// its loops, its curves and its points but not its keys, and is read
/// about the same vertex.
fn face_reference<T: Decide>(body: &Body<T>, face: FaceKey) -> Point3<T> {
    use crate::entity::EntityId;
    let (outer, l) = body.proven_face(face).outer();
    match l.boundary {
        LoopBoundary::Empty { vertex } => {
            body.linked_vertex_point(vertex, EntityId::Loop(outer), "boundary")
        }
        LoopBoundary::Cycle { first } => {
            let half = crate::live::linked(
                &body.half_edges,
                first,
                EntityId::HalfEdge,
                EntityId::Loop(outer),
                "boundary",
            );
            let start = body.linked_vertex_point(half.start, EntityId::HalfEdge(first), "start");
            let end = body.proven_half_edge_end(first);
            let end = body.linked_vertex_point(end, EntityId::HalfEdge(half.next), "start");
            match geom_brep::props::first_by_coordinates(start, end) {
                Some(true) => start,
                Some(false) => end,
                None => {
                    let edge = body.linked_edge(half.edge, EntityId::HalfEdge(first), "edge");
                    if crate::live::claimed(first, half.edge, edge.record()).plus {
                        start
                    } else {
                        end
                    }
                }
            }
        }
    }
}

/// **Whether a face of a shell takes the quadrature**, as the shell's
/// reference and its regions read it: its loops flattened, where they
/// flatten and its surface and carriers take the quadrature
/// ([`takes_quadrature`]). A face whose loops do not flatten is not one
/// the walk reads by quadrature: its own read refuses, typed, in its turn.
fn quadrature_loops<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<Vec<FlatLoop<T>>> {
    let face = body.proven_face(face);
    let surface = face.surface().ok()?;
    let loops = flat_loops(face).ok()?;
    let carriers = loops
        .iter()
        .flat_map(|(edges, _)| edges)
        .map(|e| &e.carrier);
    takes_quadrature(surface, carriers).then_some(loops)
}

/// **A shell's quadrature regions**: its faces that take the quadrature
/// ([`quadrature_loops`]), grouped by sharing an edge whose vector area
/// [`loop_vector_area`](geom_brep::props::loop_vector_area) does not read
/// ([`vector_area_reads`](geom_brep::props::vector_area_reads): a spiric,
/// a rational spline, or a polynomial one past degree 5), each region in
/// the shell's stored order and the regions in the order their first
/// faces are stored ([`References`] says why the join stops at the other
/// edges). The partition itself is the stored order's no more than the
/// body's edges are; only which face of a region is first is.
fn quadrature_regions<T: Decide>(body: &Body<T>, shell: ShellKey) -> Vec<Vec<FaceKey>> {
    use crate::entity::EntityId;
    let shell = crate::live::proven(&body.shells, shell, EntityId::Shell);
    let quadrature: Vec<(FaceKey, Vec<FlatLoop<T>>)> = shell
        .faces
        .iter()
        .filter_map(|&key| quadrature_loops(body, key).map(|loops| (key, loops)))
        .collect();
    joined_faces(body, &quadrature, |carrier| {
        !geom_brep::props::vector_area_reads(carrier)
    })
}

/// `faces`, each with its flattened loops, grouped by sharing an edge
/// whose carrier `joins`: each group in the order `faces` has, and the
/// groups in the order of their first faces.
fn joined_faces<T: Decide>(
    body: &Body<T>,
    faces: &[(FaceKey, Vec<FlatLoop<T>>)],
    joins: impl Fn(&geom::Curve3<T>) -> bool,
) -> Vec<Vec<FaceKey>> {
    let index: std::collections::BTreeMap<FaceKey, usize> = faces
        .iter()
        .enumerate()
        .map(|(i, (key, _))| (*key, i))
        .collect();
    // Over the faces' indices in stored order: a class is rooted at its
    // least index, so each group's first face is its root.
    let mut roots = crate::union_find::Roots::new();
    for (i, (_, loops)) in faces.iter().enumerate() {
        let edges = loops.iter().flat_map(|(edges, hes)| edges.iter().zip(hes));
        for (e, &he) in edges {
            if !joins(&e.carrier) {
                continue;
            }
            if let Some(&j) = body
                .mate(he)
                .and_then(|m| body.face_of_half_edge(m))
                .and_then(|mate| index.get(&mate))
            {
                roots.join(i, j);
            }
        }
    }
    let mut groups: std::collections::BTreeMap<usize, Vec<FaceKey>> =
        std::collections::BTreeMap::new();
    for (i, (face, _)) in faces.iter().enumerate() {
        groups.entry(roots.find(i)).or_default().push(*face);
    }
    groups.into_values().collect()
}

/// **The point a shell's faces are read about** — its reference, and its
/// first quadrature region's point:
/// the reference vertex ([`face_reference`]) of the shell's first face, in
/// its stored order, that takes the quadrature ([`quadrature_loops`]), or
/// of its first face where none does (the world origin for a shell of no
/// face, which sums nothing). A shell's sum does not depend on the point;
/// each quadrature face's width does, by its lever from it, and only a
/// quadrature face carries one at the walk's scalar. The point is a stored
/// vertex, so moving geometry by it rounds no more than the body's own
/// coordinates do. Which quadrature face is first is the stored order's
/// choice, and the lever is unbounded by it: a shell whose quadrature
/// faces lie a kilometre apart reads pads up to 90× apart across
/// rotations of its face list at 1e-6
/// (`a-shells-pad-still-depends-on-which-quadrature-face-it-stores-first`, closed by PR 5699).
/// A region after the first, far from it, is read about a point of its own
/// and carried here ([`References`]).
#[cfg_attr(not(any(test, feature = "test-support")), expect(dead_code))]
fn shell_reference<T: Decide>(body: &Body<T>, shell: ShellKey) -> Point3<T> {
    reference_of(body, shell, &quadrature_regions(body, shell))
}

/// [`shell_reference`], over the shell's quadrature regions read already.
fn reference_of<T: Decide>(body: &Body<T>, shell: ShellKey, regions: &[Vec<FaceKey>]) -> Point3<T> {
    use crate::entity::EntityId;
    let first = regions.first().map(|region| region[0]).or_else(|| {
        let shell = crate::live::proven(&body.shells, shell, EntityId::Shell);
        shell.faces.first().copied()
    });
    first.map_or_else(Point3::origin, |face| face_reference(body, face))
}

/// **The points a door call reads its faces about**, found once per door
/// call: each shell's reference ([`shell_reference`]), and for each of
/// its carried quadrature regions ([`region_carries`]) the region's own
/// point and its carry ([`RegionCarry`]). With them, what each sphere
/// seam region the faces reach says of its members ([`seam_refusals`]).
/// A walk finds them once, and each face's run keeps the point it was
/// read about and its carry ([`ReadAbout`]), so a continuation of the
/// walk and an interval re-derivation of it read each face as the walk
/// did without finding them again.
///
/// # One point per far quadrature region, and its carry
///
/// A quadrature face's width scales with its lever from the point it is
/// read about, and one point per shell is far from a region of the shell
/// that lies far from the shell's first quadrature face
/// (`a-shells-pad-still-depends-on-which-quadrature-face-it-stores-first`, closed by PR 5699:
/// two tori 900 m apart on one bar read pads 90× apart across rotations of
/// the stored face list at 1e-6). So a region `g` may be read about a
/// point of its own, `c_g` ([`region_point`]), and its sum carried to the
/// shell's point `c`. For each face,
/// `∫(p − c)·n dA = ∫(p − c_g)·n dA + (c_g − c)·A⃗_f`, with `A⃗_f = ∫n dA`
/// its outward vector area, so the region's faces sum about `c` to their
/// sum about `c_g` plus `(c_g − c)·Σ_f A⃗_f`.
///
/// That sum is not read off the faces, whose own vector areas are as wide
/// as their quadratures. By Stokes, `A⃗_f = ½∮_{∂f} p × dp`, read along
/// the face's loops as the walk stores them, and an edge between two
/// faces of the region is traversed once by each, in opposite senses, and
/// cancels, so `Σ_f A⃗_f = A⃗(∂g)`: the vector area of the region's
/// boundary, the half-edges of its faces whose mate lies on a face outside
/// it ([`region_edges`]). The carry is `(c_g − c)·A⃗(∂g)`, read by
/// [`loop_vector_area`](geom_brep::props::loop_vector_area) in interval
/// arithmetic over the lifted boundary ([`carry_of`]), and folded into
/// the region's first face's enclosure ([`FaceRun::carried`]).
///
/// # What a region is
///
/// Two quadrature faces are one region only where they share an edge
/// whose vector area
/// [`loop_vector_area`](geom_brep::props::loop_vector_area) does not read
/// ([`vector_area_reads`](geom_brep::props::vector_area_reads), the one
/// spelling of its refusals: a spiric, a rational spline, or a polynomial
/// one past the degree 5 its Gauss inventory covers;
/// [`quadrature_regions`]). Across any other edge (a line, a conic arc, a
/// polynomial spline it covers) each side is its own region, and the edge
/// lies on both boundaries, traversed once each way, so the two carries
/// read it and the sum is the region's whole. So every edge between two
/// regions reads, and a region is no wider than its curved faces and the
/// rims that hold them together. (An edge to a closed-form face that does
/// not read leaves its region uncarried: [`carry_of`] refuses, below.) Joined across every shared edge, a long plane taking the
/// quadrature (a bar's top face cut by a torus) joined everything it
/// touched across its straight edges into one region spanning the bar:
/// a torus on that face and a torus at the bar's far end read pads 456×
/// apart across rotations at 1e-6, and a torus midway, joining both
/// ends, 83×
/// (`a-shells-pad-still-depends-on-face-order-where-one-quadrature-region-spans-the-lever`, closed by PR 5801).
///
/// **Its point** is the reference vertex of a curved face of it ([`region_point`]),
/// not of a plane: a curved face's width is levered by its distance from
/// the point, and the long top face's own start may lie a bar's length
/// from the torus it carries. Measured, that choice is what matters: read
/// about its first face's start, the tori on a bar's top face read pads
/// more than 1.1× apart across rotations
/// (`a_shell_joined_along_a_long_face_reads_alike_whichever_face_it_stores_first`
/// goes red), and about a curved face's, within 1.008× at each ε. Which
/// curved face is not: its last one's start reads every row's pads
/// within their pins too. The first, in the shell's stored order, is taken
/// so that the point is a function of that order alone.
///
/// **The first region is read about `c`** unless it is cut (below), the
/// start of its first face, which may be a long plane's. That rests on measurement, not on an
/// argument: read about its own point and carried, the first region pads
/// the same as about `c` to six digits across every rotation of a torus on
/// a bar's top face, one midway on it, and one astride the bar's end edge
/// (whose rims lie on two planes, the end cap's and the top face's), at
/// each ε.
///
/// # Cut where an edge states its plane
///
/// A spiric's vector area does not read, but the plane it lies in is
/// stated, and its area about any point of that plane is along the plane's
/// normal: `β·n`, `β` unread. Two faces that meet along it traverse it in
/// opposite senses, so read about `c_g` and `c_h` they leave
/// `β·(c_g − c_h)·n` unread between them, and that is nothing where both
/// points lie in the plane. So a region is cut along its spirics into
/// **pieces**, the faces an edge with no stated plane still joins, and
/// each piece is read about a point on every plane it is cut along: its
/// own ([`piece_point`]) moved onto them ([`point_on_planes`]). The
/// pieces' carries sum to
/// `Σ_g (c_g − c)·A⃗(∂g)`, each spiric read as its chord's triangle about
/// each side's point, and what is left of it, the points' distance along
/// the normal (at most ε) times an area no greater than half its length
/// squared, enclosed
/// ([`planar_edge_area`](geom_brep::props::planar_edge_area)).
///
/// Uncut, a wall that touches two planes joined everything both planes
/// touch: a torus astride a bar's end edge has one wall face that meets
/// the end cap and the long top face each along a spiric, so the home
/// torus in the cap and a torus 895 m down the top face were one region,
/// the first, and read pads 186× apart across rotations. (Before
/// coincident faces of one wall merged, the same wall was two faces, one
/// to a plane, meeting along a circle.)
///
/// A region is cut only where it is long and the carry is narrow
/// ([`carried_in_pieces`]). It is long where two of its curved pieces lie
/// [`CARRY_REACH`] times as far apart as any piece reaches from its own
/// point, which is the region's own: neither the shell's point nor the
/// order of its faces enters. The carry is narrow where its width is at
/// most ε times the pieces' areas, so that a measurement can still meet any
/// resolution it may be asked for. A carry's lever is the region's length,
/// so each edge is read about its own start and only its chord meets the
/// lever ([`edge_vector_area`](geom_brep::props::edge_vector_area)). A
/// region that lies together, or whose carry is wide, is read as one.
///
/// # Only where it narrows
///
/// The carry is not free: its interval rounds at `|c_g − c|·|A⃗(∂g)|`,
/// and the region's faces read about `c_g` round at their own extent
/// from it. Where the region lies near `c` those are the widths the faces
/// had about `c`, and the carry only adds to them: carried ungated, four
/// step-import shells read pads up to 5.2× wider than before regions. So
/// a region is carried only where its least lever from `c` is at least
/// [`CARRY_REACH`] times its greatest from `c_g` ([`far_from`]), over the
/// samples of its faces' edges: a curved face's sample levered by its
/// distance, a plane's by the point's distance off the plane, and the
/// least lever read over the curved faces where the region has any. Two
/// tori 900 apart on one bar read about 53. Every door reads the same
/// [`References`], so all of them carry the same regions.
///
/// A region is read about `c`, uncarried, where it is not cut and is the
/// first or not that far, where the door does not hold every face of it or
/// holds no quadrature lane (a carry stands for the whole region, and only
/// a lane encloses it), where its boundary does not resolve, and where
/// its boundary's vector area does not read or its carry does not certify
/// (a cone's spiric or rational rim, which its own closed form refuses
/// too).
struct References<T: Decide> {
    shells: std::collections::BTreeMap<ShellKey, Point3<T>>,
    regions: std::collections::BTreeMap<FaceKey, Point3<T>>,
    carries: std::collections::BTreeMap<FaceKey, Interval>,
    seams: std::collections::BTreeMap<FaceKey, MassPropsError>,
}

/// How far a quadrature region must lie from its shell's point, in its
/// own extent, to be carried ([`References`]).
///
/// It decides how much work a width costs, and never whether the bracket
/// holds. A carry adds a width of its own, so a region has to lie some way
/// off before one pays, and 16 is where that is known to hold. A smaller
/// reach saves work on some bodies, and which one is right is open
/// (`work/quad/a-region-under-sixteen-extents-off-is-read-at-eight-times-the-work.md`).
const CARRY_REACH: f64 = 16.0;

/// One carried quadrature region of a shell: its faces, its point `c_g`,
/// and its carry `(c_g − c)·A⃗(∂g)` to the shell's point `c`
/// ([`References`]). A piece of a region read in pieces is one too, and
/// the pieces' carries are one sum, on the first
/// ([`carried_in_pieces`]).
struct RegionCarry<T: Decide> {
    faces: Vec<FaceKey>,
    point: Point3<T>,
    carry: Interval,
}

impl<T: AtRestPolicy> References<T> {
    /// The references of the shells `faces` lie on, the carried regions
    /// among them through `lane`, and the seam regions they reach, read
    /// in `band` but for those that check 6 counted by areas (`before`), a
    /// torus's or a sphere's.
    fn of(
        body: &Body<T>,
        faces: impl IntoIterator<Item = FaceKey>,
        band: Band,
        lane: Option<T::QuadLane>,
        before: Option<&EnteredFaces<'_, T>>,
    ) -> Self {
        let faces: Vec<FaceKey> = faces.into_iter().collect();
        Self {
            seams: seam_refusals(body, &faces, band, lane, before),
            ..Self::points(body, faces.iter().copied(), band, lane)
        }
    }

    /// The references alone, with no seam region read.
    fn points(
        body: &Body<T>,
        faces: impl IntoIterator<Item = FaceKey>,
        band: Band,
        lane: Option<T::QuadLane>,
    ) -> Self {
        let held: std::collections::BTreeSet<FaceKey> = faces.into_iter().collect();
        let mut shells = std::collections::BTreeMap::new();
        let mut regions = std::collections::BTreeMap::new();
        let mut carries = std::collections::BTreeMap::new();
        for &key in &held {
            // A face that does not resolve is one the caller never reads:
            // reading it is what refuses it, at [`References::at`].
            let Some(shell) = body.get_face(key).map(|face| face.shell) else {
                continue;
            };
            if shells.contains_key(&shell) {
                continue;
            }
            let quadrature = quadrature_regions(body, shell);
            let c = reference_of(body, shell, &quadrature);
            shells.insert(shell, c);
            let Some(lane) = lane else { continue };
            for region in lane.region_carries(body, c, quadrature, &held, band) {
                carries.insert(region.faces[0], region.carry);
                for face in region.faces {
                    regions.insert(face, region.point);
                }
            }
        }
        Self {
            shells,
            regions,
            carries,
            seams: std::collections::BTreeMap::new(),
        }
    }

    /// What `face` is read about: its carried region's point, with the
    /// region's carry on its first face, else its shell's reference. A
    /// face whose shell the door did not hold is a door that read a face
    /// it did not hand [`References::of`], refused as corrupt; a face its
    /// seam region refuses is refused here, before any lane reads it.
    fn at(&self, body: &Body<T>, face: FaceKey) -> Result<ReadAbout<T>, MassPropsError> {
        if let Some(refusal) = self.seams.get(&face) {
            return Err(refusal.clone());
        }
        if let Some(&point) = self.regions.get(&face) {
            return Ok(ReadAbout::Region {
                point,
                carry: self.carries.get(&face).copied(),
            });
        }
        self.shells
            .get(&body.proven_face(face).record().shell)
            .map(|&point| ReadAbout::Shell(point))
            .ok_or(MassPropsError::Corrupt {
                what: "a walk read a face of a shell it holds no reference for",
            })
    }
}

/// **The point a face's run was read about** ([`References`]), kept on
/// the run so a continuation and a re-derivation read the face about it
/// again.
#[derive(Clone, Copy, Debug)]
enum ReadAbout<T: Real> {
    /// Its shell's reference.
    Shell(Point3<T>),
    /// Its carried quadrature region's point, and on the region's first
    /// face the region's carry to its shell's reference.
    Region {
        point: Point3<T>,
        carry: Option<Interval>,
    },
}

impl<T: Real> ReadAbout<T> {
    /// The point.
    fn point(self) -> Point3<T> {
        match self {
            Self::Shell(point) | Self::Region { point, .. } => point,
        }
    }

    /// The carry the face takes, as its carried region's first face.
    fn carry(self) -> Option<Interval> {
        match self {
            Self::Shell(_) => None,
            Self::Region { carry, .. } => carry,
        }
    }
}

/// The carried regions among a shell's quadrature regions `quadrature`
/// ([`References`]), read through `lane`: of each region whose every face
/// is `held`, its pieces where it is long ([`carried_in_pieces`]), else the
/// region whole where it is not the first and lies far from the shell's
/// point `c` ([`carried_whole`]).
fn region_carries<T: geom_core::Certifies>(
    body: &Body<T>,
    c: Point3<T>,
    quadrature: Vec<Vec<FaceKey>>,
    held: &std::collections::BTreeSet<FaceKey>,
    band: Band,
    lane: QuadLane<T>,
) -> Vec<RegionCarry<T>> {
    let mut out = Vec::new();
    for (i, faces) in quadrature.into_iter().enumerate() {
        if !faces.iter().all(|f| held.contains(f)) {
            continue;
        }
        match carried_in_pieces(body, c, &faces, band, lane) {
            Some(pieces) => out.extend(pieces),
            None if i > 0 => out.extend(carried_whole(body, c, &faces, lane)),
            None => {}
        }
    }
    out
}

/// A region carried whole: its point ([`region_point`]) and its carry to
/// `c`, where it lies far from `c` ([`far_from`]) and its boundary's
/// vector area reads ([`carry_of`]).
fn carried_whole<T: geom_core::Certifies>(
    body: &Body<T>,
    c: Point3<T>,
    faces: &[FaceKey],
    lane: QuadLane<T>,
) -> Option<RegionCarry<T>> {
    let (boundary, every) = region_edges(body, faces)?;
    let point = region_point(body, faces);
    let (about, to) = (lift_point(lane, point), lift_point(lane, c));
    if !far_from(&lift_samples(lane, &every), about, to) {
        return None;
    }
    let boundary: Vec<LoopEdge<Interval>> =
        boundary.iter().map(|(e, _)| lane.lift_edge(e)).collect();
    Some(RegionCarry {
        faces: faces.to_vec(),
        point,
        carry: carry_of(&boundary, about, to)?,
    })
}

/// A stored point lifted to the interval holding it.
fn lift_point<T: geom_core::Certifies>(lane: QuadLane<T>, p: Point3<T>) -> Point3<Interval> {
    Point3::new(lane.lift(p.x), lane.lift(p.y), lane.lift(p.z))
}

/// A region's edges, each with its plane face's normal ([`region_edges`]),
/// lifted.
fn lift_samples<T: geom_core::Certifies>(
    lane: QuadLane<T>,
    every: &[(LoopEdge<T>, Option<geom_core::Vec3<T>>)],
) -> Vec<(LoopEdge<Interval>, Option<geom_core::Vec3<Interval>>)> {
    every
        .iter()
        .map(|(e, plane)| (lane.lift_edge(e), plane.map(|n| n.map(|x| lane.lift(x)))))
        .collect()
}

/// **A piece of a region cut along its plane edges** ([`References`], "Cut
/// where an edge states its plane"): its faces, its point, and what its
/// term of the region's carry is read from.
struct Piece<T: Decide> {
    faces: Vec<FaceKey>,
    /// Its point: [`piece_point`] of its faces, moved onto the plane of
    /// each edge it is cut along ([`point_on_planes`]).
    point: Point3<T>,
    /// The point, lifted.
    about: Point3<Interval>,
    /// The greatest squared lever of its faces' samples from its point
    /// ([`Levers::extent`]).
    extent: f64,
    /// Whether a face of it is curved.
    curved: bool,
    /// Its boundary, lifted, each edge with the face across it.
    boundary: Vec<(LoopEdge<Interval>, FaceKey)>,
}

impl<T: geom_core::Certifies> Piece<T> {
    /// The piece of `faces`; `None` where its edges or a sample of them do
    /// not read.
    fn of(body: &Body<T>, faces: Vec<FaceKey>, lane: QuadLane<T>) -> Option<Self> {
        let (boundary, every) = region_edges(body, &faces)?;
        let planes: Vec<_> = boundary
            .iter()
            .filter_map(|(e, _)| geom_brep::props::stated_plane(&e.carrier))
            .collect();
        let point = point_on_planes(piece_point(body, &faces), &planes, lane);
        let about = lift_point(lane, point);
        let levers = levers(&lift_samples(lane, &every), about, about)?;
        Some(Self {
            faces,
            point,
            about,
            extent: levers.extent,
            curved: levers.curved,
            boundary: boundary
                .iter()
                .map(|(e, mate)| (lane.lift_edge(e), *mate))
                .collect(),
        })
    }

    /// `A⃗(∂g)` about its point, less each plane edge's bulge, which
    /// [`unread_between`] reads off both its sides: a plane edge's chord,
    /// and every other edge whole. `None` where an edge does not read and
    /// states no plane.
    fn vector_area(&self) -> Option<geom_core::Vec3<Interval>> {
        use geom_brep::props::{edge_vector_area, planar_edge_area, vector_area_reads};
        self.boundary
            .iter()
            .try_fold(geom_core::Vec3::zero(), |sum, (e, _)| {
                Some(
                    sum + if vector_area_reads(&e.carrier) {
                        edge_vector_area(e, self.about).ok()?
                    } else {
                        planar_edge_area(e, self.about)?.chord
                    },
                )
            })
    }
}

/// Where a piece's point starts from: a curved face's reference vertex,
/// as a region's does ([`region_point`]), or, for a piece of planes, the
/// foot on the first's plane of the corner its own sums are read from
/// ([`geom_brep::props::loops_anchor`]'s lever point,
/// `[geom-brep.face-anchored.strip]`). A plane's flux is that foot's offset
/// from the point dotted with its vector area, whose every component has a
/// width once the plane is turned off the axes. So a long plane read about
/// another point of its own pays the way between them times that width.
fn piece_point<T: Decide>(body: &Body<T>, faces: &[FaceKey]) -> Point3<T> {
    let plane = |&f: &FaceKey| matches!(body.proven_face(f).surface(), Ok(Surface::Plane { .. }));
    let foot = || {
        let face = body.proven_face(faces[0]);
        let Ok(Surface::Plane { frame, .. }) = face.surface() else {
            return None;
        };
        let loops = flat_loops(face).ok()?;
        let loops: Vec<_> = loops.into_iter().map(|(edges, _)| edges).collect();
        let corner = geom_brep::props::loops_anchor(&loops)?.lever;
        Some(frame.foot(corner))
    };
    (faces.iter().all(plane))
        .then(foot)
        .flatten()
        .unwrap_or_else(|| region_point(body, faces))
}

/// What the plane edges between `pieces` leave unread of their carries'
/// sum: over each such edge, its bulge times its two pieces' distance
/// along its plane's normal. `None` where two pieces do not agree within ε
/// there, or an edge that does not read leaves the region.
fn unread_between<T: geom_core::Certifies>(pieces: &[Piece<T>], band: Band) -> Option<Interval> {
    let mut sum = Interval::zero();
    for (i, piece) in pieces.iter().enumerate() {
        for (e, mate) in &piece.boundary {
            if geom_brep::props::vector_area_reads(&e.carrier) {
                continue;
            }
            let j = pieces.iter().position(|other| other.faces.contains(mate))?;
            // Each such edge is met from both its sides, and what is left
            // of the two is one term.
            if j <= i {
                continue;
            }
            let planar = geom_brep::props::planar_edge_area(e, piece.about)?;
            let apart = (piece.about - pieces[j].about).dot(planar.normal);
            // A poisoned reading compares false and is refused with the
            // rest.
            let agree = certified_hi(apart.abs()) <= band.zero();
            if !agree {
                return None;
            }
            sum = sum + planar.bulge * apart;
        }
    }
    Some(sum)
}

/// **A region cut along its plane edges**, each piece read about a point
/// of its own ([`References`], "Cut where an edge states its plane"):
/// `None`, so that the region is read as one, where
///
/// - it has one piece;
/// - an edge that does not read leaves the region;
/// - two pieces' points do not stand within ε of each other along the
///   normal of an edge between them, as they do not where a piece has no
///   point on every plane it is cut along ([`point_on_planes`]);
/// - no two of its curved pieces' points stand [`CARRY_REACH`] times as far
///   apart as the greatest lever any piece has from its own point: whether
///   it does is the region's own, wherever the shell's point falls and
///   whichever face is stored first;
/// - or the carry is wider than ε times the pieces' areas. That is the one
///   question here that reads the shell's point `c`, since the carry is the
///   way to it. A measurement's resolution is never finer than ε, and it
///   promises no less than half that over the whole surface, so such a carry
///   leaves room to meet any; one wider is a width that no refinement of the
///   faces narrows.
///
/// The pieces' carries are one sum, which is on the first piece; the
/// others' are zero.
fn carried_in_pieces<T: geom_core::Certifies>(
    body: &Body<T>,
    c: Point3<T>,
    faces: &[FaceKey],
    band: Band,
    lane: QuadLane<T>,
) -> Option<Vec<RegionCarry<T>>> {
    use geom_brep::props::{stated_plane, vector_area_reads};
    let loops: Vec<(FaceKey, Vec<FlatLoop<T>>)> = faces
        .iter()
        .map(|&face| quadrature_loops(body, face).map(|loops| (face, loops)))
        .collect::<Option<_>>()?;
    let pieces = joined_faces(body, &loops, |carrier| {
        !vector_area_reads(carrier) && stated_plane(carrier).is_none()
    });
    if pieces.len() < 2 {
        return None;
    }
    let pieces: Vec<Piece<T>> = pieces
        .into_iter()
        .map(|faces| Piece::of(body, faces, lane))
        .collect::<Option<_>>()?;
    let extent = pieces.iter().map(|p| p.extent).fold(0.0, f64::max);
    let curved: Vec<Point3<Interval>> = pieces
        .iter()
        .filter(|p| p.curved)
        .map(|p| p.about)
        .collect();
    let reach = CARRY_REACH * CARRY_REACH * extent;
    let long = curved.iter().enumerate().any(|(i, p)| {
        curved[i + 1..]
            .iter()
            .any(|q| certified_lo(p.distance_squared(*q)) >= reach)
    });
    if !long {
        return None;
    }
    let to = lift_point(lane, c);
    let mut sum = unread_between(&pieces, band)?;
    let mut area = 0.0;
    for piece in &pieces {
        let own = piece.vector_area()?;
        area += certified_lo(own.norm());
        sum = sum + (piece.about - to).dot(own);
    }
    let narrow = sum.is_certified() && certified_hi(sum) - certified_lo(sum) <= band.zero() * area;
    if !narrow {
        return None;
    }
    let carries = core::iter::once(sum).chain(core::iter::repeat(Interval::zero()));
    Some(
        pieces
            .into_iter()
            .zip(carries)
            .map(|(piece, carry)| RegionCarry {
                faces: piece.faces,
                point: piece.point,
                carry,
            })
            .collect(),
    )
}

/// The least squared sine at which a plane counts as crossing those
/// before it, for [`point_on_planes`] to move a point along it: a sixteenth, a point
/// on both planes of a sharper wedge lying past sixteen times as far off.
const CROSSING: f64 = 1.0 / 256.0;

/// **The point of `planes` nearest `p`, plane by plane**: `p` moved onto
/// each in turn, along the part of its normal square to those before it,
/// so it stays on them. A plane that crosses those before it by no more
/// than [`CROSSING`] moves nothing, whether it is one of them again or no
/// point near lies on them all: which of the two is the caller's to read.
fn point_on_planes<T: geom_core::Certifies>(
    mut p: Point3<T>,
    planes: &[geom_brep::props::StatedPlane<T>],
    lane: QuadLane<T>,
) -> Point3<T> {
    let mut crossed: Vec<(geom_core::Vec3<T>, T)> = Vec::new();
    for plane in planes {
        let along = crossed
            .iter()
            .fold(plane.normal, |v, &(d, square)| v - d * (v.dot(d) / square));
        let square = along.norm_squared();
        // A poisoned square is not a crossing.
        let crosses = certified_lo(lane.lift(square)) > CROSSING;
        if crosses {
            p = p + along * ((plane.point - p).dot(plane.normal) / square);
            crossed.push((along, square));
        }
    }
    p
}

/// **The point a region is read about** ([`References`]): the reference
/// vertex ([`face_reference`]) of its first face, in the shell's stored
/// order, that is not a plane, or of its first face where every face is one. A curved
/// face's width is levered by its distance from the point, a plane's only
/// by the point's distance off its plane.
fn region_point<T: Decide>(body: &Body<T>, faces: &[FaceKey]) -> Point3<T> {
    let curved = faces
        .iter()
        .copied()
        .find(|&f| !matches!(body.proven_face(f).surface(), Ok(Surface::Plane { .. })));
    face_reference(body, curved.unwrap_or(faces[0]))
}

/// **Whether a region lies far enough from its shell's point `c` to be
/// carried** ([`References`]): over its faces' edges `every`, each read
/// at its two ends and its middle parameter, the least squared lever from
/// `c` at least [`CARRY_REACH`]² times the greatest from `c_g`, each read
/// at the end of its interval that makes it hardest to meet. A sample is
/// levered by its distance from the point, or, on a plane face (its unit
/// normal beside it), by the point's distance off the plane along it:
/// that is all a plane's width scales with. The least lever is read over
/// the samples of the region's curved faces where it has any, every plane
/// dropped, not only one through `c`. The gate decides width, not
/// soundness: a carried region's enclosure is as sound as an uncarried
/// one's, so dropping samples (which can only raise the least lever, and
/// carry more) risks only a wider pad. The planes are dropped because a
/// region's planes are held to it by its curved faces' rims, so the curved
/// faces are what reading about `c_g` narrows. Measured over sweep and
/// step-import at each ε, every reading these rules move traces to the
/// partition or the point, none to the drop.
fn far_from(
    every: &[(LoopEdge<Interval>, Option<geom_core::Vec3<Interval>>)],
    c_g: Point3<Interval>,
    c: Point3<Interval>,
) -> bool {
    levers(every, c_g, c)
        .is_some_and(|levers| levers.least >= CARRY_REACH * CARRY_REACH * levers.extent)
}

/// The squared levers a region's samples have ([`far_from`]), each read at
/// the end of its interval that makes a region hardest to carry.
struct Levers {
    /// The least from the shell's point, over its curved faces' samples
    /// where it has any, else over its planes'.
    least: f64,
    /// The greatest from its own point, over every sample.
    extent: f64,
    /// Whether any face of it is curved.
    curved: bool,
}

/// The levers of the edges `every` from a region's point `c_g` and its
/// shell's `c`; `None` where a sample does not read.
fn levers(
    every: &[(LoopEdge<Interval>, Option<geom_core::Vec3<Interval>>)],
    c_g: Point3<Interval>,
    c: Point3<Interval>,
) -> Option<Levers> {
    let lever =
        |p: Point3<Interval>, x: Point3<Interval>, plane: Option<geom_core::Vec3<Interval>>| {
            plane.map_or_else(|| p.distance_squared(x), |n| (p - x).dot(n).powi(2))
        };
    let mut out = Levers {
        least: f64::INFINITY,
        extent: 0.0,
        curved: every.iter().any(|(_, plane)| plane.is_none()),
    };
    for (e, plane) in every {
        let mid = geom::mid_param(e.t0, e.t1);
        for t in [e.t0, mid, e.t1] {
            let p = e.carrier.eval(t);
            let (to_c, to_g) = (
                certified_lo(lever(p, c, *plane)),
                certified_hi(lever(p, c_g, *plane)),
            );
            if to_c.is_nan() || to_g.is_nan() {
                return None;
            }
            if plane.is_none() || !out.curved {
                out.least = out.least.min(to_c);
            }
            out.extent = out.extent.max(to_g);
        }
    }
    Some(out)
}

/// **A region's carry** `(c_g − c)·A⃗(∂g)` over its lifted boundary
/// `edges`, its vector area read about `c_g` ([`References`]); `None`
/// where the boundary's vector area does not read or the carry does not
/// certify, so the region is read about `c`.
fn carry_of(
    edges: &[LoopEdge<Interval>],
    c_g: Point3<Interval>,
    c: Point3<Interval>,
) -> Option<Interval> {
    let va = edges
        .iter()
        .try_fold(geom_core::Vec3::zero(), |sum, e| {
            geom_brep::props::edge_vector_area(e, c_g).map(|own| sum + own)
        })
        .ok()?;
    let carry = (c_g - c).dot(va);
    carry.is_certified().then_some(carry)
}

/// A region's edges: its boundary `∂g`, the loop edges of its faces whose
/// half-edge's mate lies on a face outside it, each in its own face's
/// traversal sense and with that other face ([`References`]), and every loop edge of its faces,
/// each with its face's unit normal where the face is a plane
/// ([`far_from`]). `None` where a face's loops do not flatten or a mate
/// does not resolve.
#[allow(clippy::type_complexity)]
fn region_edges<T: Decide>(
    body: &Body<T>,
    faces: &[FaceKey],
) -> Option<(
    Vec<(LoopEdge<T>, FaceKey)>,
    Vec<(LoopEdge<T>, Option<geom_core::Vec3<T>>)>,
)> {
    let (mut boundary, mut every) = (Vec::new(), Vec::new());
    for &key in faces {
        let face = body.proven_face(key);
        let surface = face.surface().ok()?;
        let plane = match *surface {
            Surface::Plane { frame, .. } => {
                let normal = frame.axis();
                Some(normal)
            }
            _ => None,
        };
        for (edges, hes) in flat_loops(face).ok()? {
            for (e, he) in edges.into_iter().zip(hes) {
                let mate_face = body.mate(he).and_then(|m| body.face_of_half_edge(m))?;
                if !faces.contains(&mate_face) {
                    boundary.push((e.clone(), mate_face));
                }
                every.push((e, plane));
            }
        }
    }
    Some((boundary, every))
}

/// **A sphere's or a torus's seam region, read once** for tier 3's check
/// 6 and the measurement door alike: its members, and what is read of it.
pub(crate) struct ReadRegion<T: Real> {
    pub(crate) members: Vec<FaceKey>,
    pub(crate) read: RegionRead<T>,
}

/// What is read of a seam region, by the kind of its surface.
pub(crate) enum RegionRead<T: Real> {
    /// The walk could not follow the body's structure ([`seam_region`]'s
    /// `Err`), and names what failed: the region is its start face alone.
    Corrupt(&'static str),
    /// Some edge does not flatten ([`seam_region`]'s `None`): the region is
    /// its start face alone.
    Unread,
    Sphere {
        /// Each member's bit, and its run of the members' loops.
        claims: Vec<(bool, core::ops::Range<usize>)>,
        /// The loops that the pole read and the circles' census take;
        /// `None` for a pinched region or one whose loops do not parse.
        loops: Option<geom_brep::props::SeamLoops<T>>,
        /// The census of a region of two faces or more: by its circles
        /// (`geom_brep::props::sphere_region_cover`) where its loops parse,
        /// else by its members' areas, and `None` there where a torus's is. A
        /// region of one face is not read: its boundary is the face's own
        /// loops, so its census is zero by construction.
        cover: Option<Result<geom_brep::props::SeamCover, PropsError>>,
        /// As [`RegionRead::Torus`]'s.
        entered: Vec<(FaceKey, EnteredFace<T>)>,
        /// The side the pole read gives, read at most once
        /// ([`ReadRegion::side`]).
        side: Option<Option<geom_brep::props::MaterialSign>>,
    },
    /// A torus has no pole, so its region has no side to read.
    Torus {
        /// The census (`geom_brep::props::quad::region_cover_by_area`). `None`
        /// where the scalar certifies nothing, and so has no lane to take it
        /// through, and where check 6 counted the region before
        /// ([`EnteredFaces`]).
        cover: Option<Result<geom_brep::props::SeamCover, PropsError>>,
        /// The members that the census entered, as it entered them.
        entered: Vec<(FaceKey, EnteredFace<T>)>,
    },
}

impl<T: Decide> ReadRegion<T> {
    /// The side the pole read gives the region
    /// (`geom_brep::props::sphere_region_material_sign`), read once; `None`
    /// where it is unread or refuses.
    pub(crate) fn side(&mut self, band: Band) -> Option<geom_brep::props::MaterialSign> {
        let RegionRead::Sphere { loops, side, .. } = &mut self.read else {
            return None;
        };
        let loops = loops.as_ref();
        *side.get_or_insert_with(|| {
            loops.and_then(|loops| geom_brep::props::sphere_region_material_sign(loops, band).ok())
        })
    }

    /// The region's cover census, where one was read.
    pub(crate) fn census(&self) -> Option<&Result<geom_brep::props::SeamCover, PropsError>> {
        match &self.read {
            RegionRead::Sphere { cover, .. } | RegionRead::Torus { cover, .. } => cover.as_ref(),
            RegionRead::Corrupt(_) | RegionRead::Unread => None,
        }
    }
}

/// **Every seam region of a sphere or a torus that `faces` reach**, each
/// read once ([`ReadRegion`]), whatever its members' own boundaries encode: the
/// census reads no pole, so a region whose every member reads its own
/// side is read as one whose members encode none. A census by areas
/// ([`cover_by_area`]) is taken through `lane`; `before` is what check 6 read
/// of this body, and a region that it counted so is not read again.
pub(crate) fn read_seam_regions<T: AtRestPolicy>(
    body: &Body<T>,
    faces: impl IntoIterator<Item = FaceKey>,
    band: Band,
    lane: Option<T::QuadLane>,
    before: Option<&EnteredFaces<'_, T>>,
) -> Vec<ReadRegion<T>> {
    let mut regions: Vec<ReadRegion<T>> = Vec::new();
    for key in faces {
        let Ok(surface) = body.proven_face(key).surface() else {
            continue;
        };
        if !(surface.closes_over_poles() || matches!(surface, Surface::Torus { .. }))
            || regions.iter().any(|r| r.members.contains(&key))
        {
            continue;
        }
        let alone = |read| ReadRegion {
            members: vec![key],
            read,
        };
        regions.push(match seam_region(body, key) {
            Err(what) => alone(RegionRead::Corrupt(what)),
            Ok(None) => alone(RegionRead::Unread),
            Ok(Some(region)) if matches!(surface, Surface::Torus { .. }) => {
                let (cover, entered) = cover_by_area(body, surface, &region, band, lane, before);
                ReadRegion {
                    members: region.members,
                    read: RegionRead::Torus { cover, entered },
                }
            }
            Ok(Some(region)) => {
                let loops = (!region.pinched)
                    .then(|| {
                        let boundary: Vec<&[_]> =
                            region.boundary.iter().map(Vec::as_slice).collect();
                        let loops: Vec<&[_]> = region.loops.iter().map(Vec::as_slice).collect();
                        geom_brep::props::seam_loops(surface, &boundary, &loops, band).ok()
                    })
                    .flatten();
                let (cover, entered) = match &loops {
                    _ if region.members.len() < 2 => (None, Vec::new()),
                    Some(loops) => {
                        let cover =
                            geom_brep::props::sphere_region_cover(loops, &region.claims, band);
                        (Some(cover), Vec::new())
                    }
                    None => cover_by_area(body, surface, &region, band, lane, before),
                };
                ReadRegion {
                    members: region.members,
                    read: RegionRead::Sphere {
                        claims: region.claims,
                        loops,
                        cover,
                        entered,
                        side: None,
                    },
                }
            }
        });
    }
    regions
}

/// A region's census by areas ([`RegionRead`]), and the members entered for
/// it: its members' bits alone where they settle it
/// (`geom_brep::props::quad::region_cover_by_count`), else their areas, by the
/// closed form or as `lane` enters them (`quad_lane::region_cover`). Its rim is
/// asked whether it closes ([`rim_closes`]) on a sphere as on a torus: nothing
/// in the count or in that question turns on which of the two it is.
#[allow(clippy::type_complexity)]
fn cover_by_area<T: AtRestPolicy>(
    body: &Body<T>,
    surface: &Surface<T>,
    region: &SeamRegion<T>,
    band: Band,
    lane: Option<T::QuadLane>,
    before: Option<&EnteredFaces<'_, T>>,
) -> (
    Option<Result<geom_brep::props::SeamCover, PropsError>>,
    Vec<(FaceKey, EnteredFace<T>)>,
) {
    let senses: Vec<bool> = region.claims.iter().map(|&(sense, _)| sense).collect();
    let bounded = !region.boundary.is_empty();
    if let Some(cover) = geom_brep::props::quad::region_cover_by_count(&senses, bounded) {
        return (Some(Ok(cover)), Vec::new());
    }
    let counted = |f: &FaceKey| before.is_some_and(|b| b.counted.contains(f));
    if region.members.iter().all(counted) {
        return (None, Vec::new());
    }
    let members: Vec<(FaceKey, bool)> = region.members.iter().copied().zip(senses).collect();
    let closes = || rim_closes(body, &region.rim, band);
    match lane.map(|lane| lane.region_cover(body, surface, &members, &closes, band)) {
        None => (None, Vec::new()),
        Some(Ok((cover, entered))) => (Some(Ok(cover)), entered),
        Some(Err(refusal)) => (Some(Err(refusal)), Vec::new()),
    }
}

/// **Whether a region's `rim` runs back along itself**, `rim` the half-edges
/// that lead off its members ([`SeamRegion::rim`]): each of their edges lies,
/// over its whole length and within the band, along others that the members run
/// the other way, and along none that they run its own way. Then nothing lies
/// between the rim's sides, and the region is a whole surface. `false` too where
/// a pair of the rim's edges, or how far one runs along the rest, is not decided.
fn rim_closes<T: geom::StoresFoot>(body: &Body<T>, rim: &[HalfEdgeKey], band: Band) -> bool {
    use crate::census::{MeetingAsked, edge_span, meet_unlogged, runs_along_whole};
    use crate::{entity::EntityId, live::proven};
    use geom_brep::curve_pair::{AsOne, Sense};
    let read = |&he: &HalfEdgeKey| {
        let edge = proven(&body.half_edges, he, EntityId::HalfEdge).edge;
        let forward = proven(&body.edges, edge, EntityId::Edge).he_plus == he;
        edge_span(body, edge, band).map(|span| (edge, forward, span))
    };
    let Some(rim) = rim.iter().map(read).collect::<Option<Vec<_>>>() else {
        return false;
    };
    // The edges that run back along each.
    let mut back = vec![Vec::new(); rim.len()];
    for (i, (edge, forward, own)) in rim.iter().enumerate() {
        for (k, (other, runs, theirs)) in rim.iter().enumerate().skip(i + 1) {
            let (a, b) = own.joined_with(theirs, band);
            match meet_unlogged(&a, &b, MeetingAsked::Whether, band) {
                Ok(met) if !met.shares_a_run() => {}
                // What they meet at beside the run is no part of how they lie
                // along each other, which is all that is asked.
                Ok(met)
                    if matches!(met.as_one(), AsOne::One { sense, .. }
                        if (forward == runs) == (sense == Sense::Opposite)) =>
                {
                    back[i].push(*other);
                    back[k].push(*edge);
                }
                Ok(_) | Err(_) => return false,
            }
        }
    }
    rim.iter()
        .zip(&back)
        .all(|((edge, ..), back)| !back.is_empty() && runs_along_whole(body, *edge, back, band))
}

/// What a seam region's `census` refuses of its members, `None` where it is
/// claimed once. A census that refuses is refused by the same: a region that
/// nobody counted is refused, whatever its members read.
fn census_refusal(census: &Result<geom_brep::props::SeamCover, PropsError>) -> Option<PropsError> {
    use geom_brep::props::SeamCover;
    match census {
        Ok(SeamCover::Once) => None,
        Ok(SeamCover::Over { times }) => Some(PropsError::SeamRegionOvercovered { times: *times }),
        Ok(SeamCover::Unresolved) => Some(PropsError::SeamRegionCoverUnresolved),
        Ok(SeamCover::MixedSense) => Some(PropsError::SeamRegionSensesDisagree),
        Err(refusal) => Some(refusal.clone()),
    }
}

/// **What the seam regions `faces` reach say of their members at the
/// door**, as tier 3's check 6 reads them ([`read_seam_regions`]), by
/// member, each member's own finding named over the region's:
///
/// 1. a member whose own boundary encodes a side its bit contradicts is
///    left to the flux arm, which refuses it by its own variant
///    ([`PropsError::SenseContradicted`], or [`PropsError::SenseInverted`]
///    for a ringed one), so a ringed member's flip needs nothing here;
/// 2. a member whose own boundary encodes no side, and whose bit
///    contradicts the region's pole read, refuses
///    [`PropsError::SenseContradicted`], the refusal an encoded face's own
///    contradicted bit earns in the flux arm;
/// 3. an over-cover refuses every other member, whatever its own boundary
///    encodes ([`PropsError::SeamRegionOvercovered`]), as does a census in
///    the band ([`PropsError::SeamRegionCoverUnresolved`]);
/// 4. members whose bits disagree are the lamina tier 3's check 4 names
///    (`ValidationError::LaminaWedge`), which the door does not run. Where
///    the pole read encodes the region's side, the members it contradicts
///    are refused by (1) and (2), and no member whose bit agrees is named.
///    Where it encodes none, each member whose own boundary encodes no
///    side refuses [`PropsError::SeamRegionSensesDisagree`].
///
/// A region with no boundary (its members close the sphere) is the case
/// where (4) cannot tell the flipped member from the others: nothing on
/// it encodes a side (`sphere_region_material_sign`'s `Unencoded`), and
/// flipping either set of members would make a ball of it. Each member
/// whose own boundary reads and encodes no side refuses
/// [`PropsError::SeamRegionSensesDisagree`], so the door names the first
/// of them in arena order, as it names any body's first refusing face.
/// The member named is one face of the lamina check 4 names, not
/// necessarily the one whose bit is wrong.
///
/// The match reads a member's own boundary first, in every region: a
/// member whose own read encodes a side its bit contradicts is the flux
/// arm's (1), whatever the census says, and then (2). Every other member
/// is refused what the census refuses ([`census_refusal`]), also one whose
/// own read fails and one whose own side its bit agrees with: an over-cover
/// or a census in the band (3), and a census that refuses, by its own
/// refusal, since nobody counted the region.
///
/// Only bits that disagree (4) are named of fewer. A member whose own
/// read fails (its loops do not flatten, or their side does not decide) is
/// not one that "encodes no side", and what its own flux arm reads of it
/// stands; but where the region's loops are not read by their circles, a
/// member's own read fails for an edge that is no circle, which the flux arm
/// measures, so it is named too.
///
/// A region whose structure the walk cannot follow refuses its start face
/// [`MassPropsError::Corrupt`], typed, where tier 1 would refuse the body.
///
/// A torus's region has only its census to say anything of its members: what
/// it refuses is refused of every member, and (1), (2) and (4)'s pole read
/// have no counterpart on it.
///
/// The precedence rests on the member's own read and the region's pole
/// read agreeing wherever both encode a side: both read the same loops'
/// traversal against the same chart, so a member's bit that agrees with
/// one agrees with the other on a body whose seam traversals agree, which
/// check 4 owns.
fn seam_refusals<T: AtRestPolicy>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
    lane: Option<T::QuadLane>,
    before: Option<&EnteredFaces<'_, T>>,
) -> std::collections::BTreeMap<FaceKey, MassPropsError> {
    use geom_brep::props::MaterialSign;
    let own = |member: FaceKey| {
        let rec = body.proven_face(member);
        let surface = rec.surface().ok()?;
        let held = face_tips(rec).ok()?;
        face_loops(rec).ok().and_then(|loops| {
            let loops: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
            geom_brep::props::boundary_material_sign_holding(surface, &loops, &held, band).ok()
        })
    };
    let mut seams = std::collections::BTreeMap::new();
    for mut region in read_seam_regions(body, faces.iter().copied(), band, lane, before) {
        let side = region.side(band);
        let census = region.census().and_then(census_refusal);
        let mut refuse = |face, source| seams.insert(face, MassPropsError::Face { face, source });
        match &region.read {
            RegionRead::Corrupt(what) => {
                for &face in &region.members {
                    seams.insert(face, MassPropsError::Corrupt { what });
                }
            }
            RegionRead::Unread => {}
            RegionRead::Torus { .. } => {
                if let Some(source) = census {
                    for &face in &region.members {
                        refuse(face, source.clone());
                    }
                }
            }
            RegionRead::Sphere { claims, loops, .. } => {
                for (&member, &(sense, _)) in region.members.iter().zip(claims) {
                    // Whether a read side contradicts this member's bit.
                    let against = |side: MaterialSign| match side {
                        MaterialSign::Encoded(s) => (s == Sign::Positive) != sense,
                        MaterialSign::Unencoded => false,
                    };
                    let refusal = match (own(member), side, &census) {
                        (Some(own), _, _) if against(own) => None,
                        (Some(MaterialSign::Unencoded), Some(side), _) if against(side) => {
                            Some(PropsError::SenseContradicted)
                        }
                        (own, side, Some(PropsError::SeamRegionSensesDisagree)) => {
                            let unsaid = match own {
                                Some(own) => own == MaterialSign::Unencoded,
                                None => loops.is_none(),
                            };
                            let named = unsaid && !matches!(side, Some(MaterialSign::Encoded(_)));
                            named.then_some(PropsError::SeamRegionSensesDisagree)
                        }
                        (_, _, census) => census.clone(),
                    };
                    if let Some(source) = refusal {
                        refuse(member, source);
                    }
                }
            }
        }
    }
    seams
}

/// **A face's seam region**: the faces on its surface entity it reaches
/// across shared edges, every loop of each as its chart image
/// ([`image_of_cycle`]), and the region's boundary, the members'
/// half-edges whose mates lie outside it, chained into cycles
/// ([`seam_region`]).
pub(crate) struct SeamRegion<T: Real> {
    pub(crate) members: Vec<FaceKey>,
    /// The members' loops that bound area
    /// ([`geom_brep::chart_image::bounds_area`]).
    pub(crate) loops: Vec<Vec<geom_brep::props::LoopEdge<T>>>,
    /// Each member's sense bit and the run of `loops` that is its own,
    /// in `members` order.
    pub(crate) claims: Vec<(bool, core::ops::Range<usize>)>,
    pub(crate) boundary: Vec<Vec<geom_brep::props::LoopEdge<T>>>,
    /// The half-edges that `boundary` chains, in no order of its.
    pub(crate) rim: Vec<HalfEdgeKey>,
    /// Some boundary cycle passes through one vertex twice: the region
    /// touches itself there, and its boundary is no set of simple loops
    /// the side readers take. A face whose own loop passes a vertex twice
    /// is one. No second face pinches a region today: one that met it at
    /// the vertex alone would lie on a second sphere entity coincident with
    /// the first, which `mef` refuses (`RechartUnvouched`) and STEP import
    /// merges into one entity
    /// (`work/measuredoor/a-pinched-seam-region-has-no-witness.md`).
    pub(crate) pinched: bool,
}

/// [`SeamRegion`] of `start`. `Ok(None)` where the flattening refuses
/// (a scaffold edge at rest), which leaves the region unread as a face's
/// refused derivation does. A body whose structure the walk cannot
/// follow (a key that does not resolve, a vertex whose half-edges form
/// no finite rotation, a boundary half-edge with no one successor) is
/// `Err`, naming what failed: tier 1 refuses such a body, and a door that
/// runs no tier 1 refuses it typed by that cause
/// ([`MassPropsError::Corrupt`]).
pub(crate) fn seam_region<T: Decide>(
    body: &Body<T>,
    start: FaceKey,
) -> Result<Option<SeamRegion<T>>, &'static str> {
    let unresolved = "a seam region walked a key that does not resolve";
    let face = |f: FaceKey| body.faces.get(f).ok_or(unresolved);
    let half_edge = |h: HalfEdgeKey| body.half_edges.get(h).ok_or(unresolved);
    let across = |h: HalfEdgeKey| {
        body.mate(h)
            .and_then(|m| body.face_of_half_edge(m))
            .ok_or(unresolved)
    };
    let carrier = face(start)?.surface;
    let mut members = vec![start];
    let mut loops = Vec::new();
    let mut claims = Vec::new();
    let mut half_edges = Vec::new();
    let mut i = 0;
    while let Some(&f) = members.get(i) {
        let view = body.face(f).ok_or(unresolved)?;
        let first = loops.len();
        // A face with no outline leaves the region unread; a point ring
        // bounds no area and holds no edge a seam crosses.
        let area = match view.area_loops_unchecked() {
            Ok(area) => area,
            Err(AreaMiss::NoOutline(_)) => return Ok(None),
            Err(AreaMiss::Torn(_)) => {
                return Err("a seam region walked a loop that does not walk");
            }
        };
        for (lp, _) in area.cycles() {
            let hes = lp.cycle_loop().cycle();
            let Ok((image, _)) = image_of_cycle(body, &hes) else {
                return Ok(None);
            };
            for &h in &hes {
                let other = across(h)?;
                if face(other)?.surface == carrier && !members.contains(&other) {
                    members.push(other);
                }
            }
            if geom_brep::chart_image::bounds_area(&image) {
                loops.push(image);
            }
            half_edges.extend(hes);
        }
        claims.push((view.sense().same_sense(), first..loops.len()));
        i += 1;
    }
    let mut inside_of = Vec::with_capacity(half_edges.len());
    for &h in &half_edges {
        inside_of.push((h, members.contains(&across(h)?)));
    }
    let inside =
        |h: HalfEdgeKey| -> Result<bool, &'static str> { Ok(members.contains(&across(h)?)) };
    let rim: Vec<HalfEdgeKey> = inside_of
        .iter()
        .filter(|(_, interior)| !interior)
        .map(|&(h, _)| h)
        .collect();
    let mut boundary = Vec::new();
    let mut pinched = false;
    for cycle in crate::surface_boundary::boundary_cycles(
        body,
        rim.clone(),
        half_edges.len(),
        inside,
        |_, _| {},
    )? {
        let mut starts = Vec::with_capacity(cycle.len());
        for &h in &cycle {
            starts.push(half_edge(h)?.start);
        }
        pinched |= starts
            .iter()
            .enumerate()
            .any(|(i, v)| starts[..i].contains(v));
        let Ok(run) = run_edges(body, &cycle) else {
            return Ok(None);
        };
        boundary.push(run);
    }
    Ok(Some(SeamRegion {
        members,
        loops,
        claims,
        boundary,
        rim,
        pinched,
    }))
}

/// **Whether a face's flux is read by the certified quadrature** rather
/// than a closed form: a plane bounded by a spiric or a rational spline
/// rim on any loop (the boundary's vector area its closed form reads is
/// an elliptic integral, or a rational one: [`curved_rim`]), a cone
/// bounded by any trim its closed form does not read (that form reads
/// lines and conics alone; the cap lane reads the rest through
/// `geom_brep::props::require_cone_cap`'s gates, every spline's vector
/// area enclosed), an elliptic cylinder likewise, whose closed form reads
/// its rulings and every plane section of it, any other curved face
/// trimmed by an ellipse, a spiric or a spline ([`trims`]), and a described
/// spline face whatever bounds it. A spheroid's is not by its carriers'
/// kinds, since its meridians are ellipses that its closed form reads:
/// [`face_flux_about`] asks its edges' places besides
/// ([`geom_brep::props::reads_by_quadrature`]), and [`shell_reference`]
/// reads it about its shell's vertex by either method. Never a runtime
/// fallback: this is structural, on the surface and carrier kinds, and a
/// spheroid's edges' places are decided before either is run.
fn takes_quadrature<'a, T: Decide + 'a>(
    surface: &Surface<T>,
    carriers: impl Iterator<Item = &'a geom::Curve3<T>> + Clone,
) -> bool {
    let carriers = || carriers.clone();
    match surface {
        Surface::Plane { .. } => carriers().any(curved_rim),
        // Their closed forms read every line and conic.
        Surface::Cone(_) | Surface::EllipticCylinder { .. } => {
            carriers().any(|c| trims(c) && c.conic().is_none())
        }
        Surface::Spheroid { .. } => false,
        _ => surface.spline_chart().is_some() || carriers().any(trims),
    }
}

/// Whether a carrier takes a plane off its closed form: a spiric, or a
/// spline rim with varying weights, whose vector-area term is a rational
/// integrand no fixed rule integrates exactly
/// ([`geom_brep::props::rational_rim`]).
fn curved_rim<T: Decide>(carrier: &geom::Curve3<T>) -> bool {
    match carrier {
        geom::Curve3::Spiric { .. } => true,
        geom::Curve3::Nurbs(c) => geom_brep::props::is_rational(c),
        // A periodic spline is polynomial.
        geom::Curve3::Line(_)
        | geom::Curve3::Circle(..)
        | geom::Curve3::Ellipse(..)
        | geom::Curve3::Periodic(_) => false,
    }
}

/// Whether a carrier trims a curved face off its closed form: an ellipse,
/// a spiric or a spline, where a line or a circle keeps it.
fn trims<T: Decide>(carrier: &geom::Curve3<T>) -> bool {
    match carrier {
        geom::Curve3::Line(_) | geom::Curve3::Circle(..) => false,
        geom::Curve3::Ellipse(..)
        | geom::Curve3::Spiric { .. }
        | geom::Curve3::Nurbs(_)
        | geom::Curve3::Periodic(_) => true,
    }
}

/// **Which point each face read was taken about**, as a test reads it:
/// [`face_flux`] and [`rederive_faces`] note every face they read, the body
/// they read it on, and whether they read it about its carried region's
/// point ([`References`]),
/// while a [`read_points::recorded`] call is open; the recording keeps the
/// reads of the body it names, so it sees its own door's reads and no
/// other test's. Test vocabulary: the rows that pin every door to one
/// point per region.
#[cfg(any(test, feature = "test-support"))]
pub mod read_points {
    use crate::entity::FaceKey;
    use std::sync::Mutex;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static OPEN: AtomicUsize = AtomicUsize::new(0);
    static READS: Mutex<Vec<(usize, FaceKey, bool)>> = Mutex::new(Vec::new());
    static GATE: Mutex<()> = Mutex::new(());

    pub(super) fn note<T: geom_core::Real>(body: &crate::Body<T>, face: FaceKey, regional: bool) {
        if OPEN.load(Ordering::Acquire) > 0 {
            READS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push((core::ptr::from_ref(body).addr(), face, regional));
        }
    }

    /// `door` run with every face read it made of `body`: the face and
    /// whether it was read about its carried region's point, in the order
    /// the reads were noted.
    pub fn recorded<T: geom_core::Real, R>(
        body: &crate::Body<T>,
        door: impl FnOnce() -> R,
    ) -> (R, Vec<(FaceKey, bool)>) {
        let _gate = GATE
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        READS
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .clear();
        OPEN.fetch_add(1, Ordering::AcqRel);
        let out = door();
        OPEN.fetch_sub(1, Ordering::AcqRel);
        let at = core::ptr::from_ref(body).addr();
        let reads = core::mem::take(
            &mut *READS
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        )
        .into_iter()
        .filter(|&(on, _, _)| on == at)
        .map(|(_, face, regional)| (face, regional))
        .collect();
        (out, reads)
    }
}

/// The per-face body of the flux walk (module docs), about the point
/// `refs` holds for the face (its shell's reference, or its carried
/// quadrature region's), with the region's carry on the region's first
/// face ([`References`]).
#[allow(clippy::too_many_arguments)]
fn face_flux<T: AtRestPolicy>(
    body: &Body<T>,
    face_key: FaceKey,
    band: Band,
    quad: &QuadHook<'_, T>,
    tol: Tol,
    read: FaceRead<'_, T>,
    refs: &References<T>,
    resolution: Option<f64>,
) -> Result<FaceRun<T>, MassPropsError> {
    face_flux_read(
        body,
        face_key,
        band,
        quad,
        tol,
        read,
        refs.at(body, face_key)?,
        resolution,
    )
}

/// [`face_flux`] about what `about` says the face is read about: a
/// walk's first read, through [`References::at`], and a continuation's,
/// through the run it continues ([`FaceRun::about`]).
#[allow(clippy::too_many_arguments)]
fn face_flux_read<T: Decide>(
    body: &Body<T>,
    face_key: FaceKey,
    band: Band,
    quad: &QuadHook<'_, T>,
    tol: Tol,
    read: FaceRead<'_, T>,
    about: ReadAbout<T>,
    resolution: Option<f64>,
) -> Result<FaceRun<T>, MassPropsError> {
    let mut run = face_flux_about(
        body,
        face_key,
        band,
        quad,
        tol,
        read,
        about.point(),
        resolution,
    )?;
    run.about = about;
    #[cfg(any(test, feature = "test-support"))]
    read_points::note(body, face_key, matches!(about, ReadAbout::Region { .. }));
    Ok(match about.carry() {
        Some(carry) => run.carried(carry),
        None => run,
    })
}

/// [`face_flux`] about `about`: resolve the surface, flatten the loops,
/// dispatch closed form vs certified quadrature over the round window
/// asked for, each round asked `resolution` (the lane's own question,
/// `quad_lane::cut_face_rounds`). Every refusal that leaves the face
/// with NO enclosure is a typed [`MassPropsError`]; a lane that stopped
/// short of the resolution leaves one, and the returned [`FaceRun`]'s
/// state says where it stopped.
#[allow(clippy::too_many_arguments)]
fn face_flux_about<T: Decide>(
    body: &Body<T>,
    face_key: FaceKey,
    band: Band,
    quad: &QuadHook<'_, T>,
    tol: Tol,
    read: FaceRead<'_, T>,
    about: Point3<T>,
    resolution: Option<f64>,
) -> Result<FaceRun<T>, MassPropsError> {
    let face = body.proven_face(face_key);
    let wrap = |source| MassPropsError::Face {
        face: face_key,
        source,
    };
    // Every run is minted here, so a run past this read is on a
    // described face.
    let surface = face
        .surface()
        .map_err(|_| MassPropsError::PendingFace { face: face_key })?;
    let mut state = FaceState::Closed;
    let loops = flat_loops(face)?;
    let held = face_tips(face)?;
    let plane_loops = match surface {
        Surface::Plane { .. } => Some(edges_of(&loops)),
        _ => None,
    };
    let contribution = match plane_loops {
        // No loop bounds area: the empty rule's one dispatch reads the
        // face whole, or refuses it on a surface that is not closed or
        // has no closed form (`geom_brep::props::whole_surface`).
        _ if loops.is_empty() => FaceFlux::Closed(
            geom_brep::props::curved_face_loops(surface, &[], face.sense(), band).map_err(wrap)?,
        ),
        Some(loops) if !takes_quadrature(surface, loops.iter().flatten().map(|e| &e.carrier)) => {
            FaceFlux::Closed(
                closed_form_about(surface, &loops, &held, face.sense(), band, about)
                    .map_err(wrap)?,
            )
        }
        _ => {
            // Which lanes read a ring: the cone's closed form (every
            // loop's vector area, whatever trims it), the elliptic
            // cylinder's (a Green form over every loop), the cylinder's, the
            // sphere's and the torus's closed forms and quadrature alike
            // (each a Green form, or Gauss–Bonnet, summed over every
            // loop), the spiric lane every loop of a spiric-bounded
            // plane cap, and the trimmed lane every loop of a spline
            // face. A spindle's sheet has none that does.
            let reads_rings = match surface {
                // A plane reaches this arm only bounded by a spiric or a
                // rational spline rim, and the plane cap reads every loop
                // of its face.
                Surface::Cone(_)
                | Surface::Cylinder { .. }
                | Surface::EllipticCylinder { .. }
                | Surface::Plane { .. }
                | Surface::Sphere { .. }
                // A spheroid's closed form and its quadrature both sum over
                // its loops.
                | Surface::Spheroid { .. }
                | Surface::Torus { .. }
                | Surface::Nurbs(_)
                | Surface::Approx(_) => true,
                Surface::Spindle { .. } => false,
            };
            if loops.len() > 1 && !reads_rings {
                return Err(MassPropsError::RingOnCurvedFace { face: face_key });
            }
            // The S10 sense bit enters the quadrature lane on the sphere
            // and the torus alone: a cylinder's or a plane's Green form is
            // winding-derived end to end (the signed UV area IS s_f·|Ω|
            // through the stored loop traversal), while a loop on a closed
            // chart bounds a face on each side and the rotational lane
            // reads the bit to say which (`quad_lane::cut_face_lane`),
            // with no cross-check against the boundary. An approximating face
            // takes it as its fit's flux, the geometry the face carries.
            let quad_out = if takes_quadrature(
                surface,
                loops
                    .iter()
                    .flat_map(|(edges, _)| edges)
                    .map(|e| &e.carrier),
            ) || geom_brep::props::reads_by_quadrature(
                surface,
                loops.iter().flat_map(|(edges, _)| edges),
                band,
            ) {
                quad(
                    body,
                    surface,
                    face.sense(),
                    &loops,
                    band,
                    tol,
                    read,
                    about,
                    resolution,
                )
                .map_err(wrap)?
            } else {
                None
            };
            match quad_out {
                Some(LaneReading::Area(area)) => {
                    let read = FaceFlux::Quadrature {
                        flux: Interval::zero(),
                        area: area.enclosure(),
                    };
                    state = FaceState::Area(Box::new(area));
                    read
                }
                Some(LaneReading::Cells(run)) => {
                    let cells = FaceCells::of(run);
                    let read = cells.contribution(None);
                    state = FaceState::Cells(Box::new(cells));
                    read
                }
                Some(LaneReading::Whole(LaneRun {
                    bounds,
                    round,
                    rounds,
                    end,
                    spent,
                    first_cost,
                    next_cost,
                    removable,
                    area_removable,
                    held,
                })) => {
                    state = FaceState::Quad {
                        taken: round,
                        area_taken: round,
                        ran: rounds.saturating_sub(1),
                        stop: FaceStop::Lane(match end {
                            LaneEnd::Accepted(LaneStop::Floor) | LaneEnd::Floor => LaneStop::Floor,
                            LaneEnd::Accepted(_) | LaneEnd::Window | LaneEnd::Wall => {
                                LaneStop::Refinable
                            }
                        }),
                        work: FaceWork {
                            reading: first_cost,
                            spent,
                            next_cost,
                            removable,
                            area_removable,
                        },
                        held: held.map(Box::new),
                    };
                    FaceFlux::Quadrature {
                        flux: bounds.flux,
                        area: bounds.area,
                    }
                }
                // Either an iso boundary (the closed forms — the
                // face's S10 sense entering at `curved_face`'s one
                // sanctioned site, the rimless sphere band) or a
                // walk holding no [`QuadLane`] (a `_structural` door,
                // which is how a dual measures) — whose honest outcome
                // on a trimmed face is the closed form's typed refusal.
                None => {
                    let loops: Vec<Vec<LoopEdge<T>>> =
                        loops.into_iter().map(|(edges, _)| edges).collect();
                    FaceFlux::Closed(
                        closed_form_about(surface, &loops, &held, face.sense(), band, about)
                            .map_err(wrap)?,
                    )
                }
            }
        }
    };
    Ok(FaceRun {
        face: face_key,
        contribution,
        state,
        about: ReadAbout::Shell(about),
    })
}

impl<T: Real> FaceRun<T> {
    /// This run with its region's carry ([`References`]) in its
    /// quadrature's flux. A closed form's stays beside it
    /// ([`Self::terms`]).
    fn carried(mut self, carry: Interval) -> Self {
        if let FaceFlux::Quadrature { flux, .. } = &mut self.contribution {
            *flux = *flux + carry;
        }
        self
    }

    /// What this run adds to its walk's sums.
    fn terms(&self) -> FaceTerms<T> {
        match &self.contribution {
            FaceFlux::Closed(c) => FaceTerms {
                closed: Some(FaceContribution {
                    flux: c.flux,
                    area: c.area,
                }),
                // Never today: a region's faces all take the quadrature
                // ([`quadrature_regions`]), and only a lane carries one.
                quadrature: self.about.carry().map(|carry| (carry, Interval::zero())),
            },
            FaceFlux::Quadrature { flux, area } => FaceTerms {
                closed: None,
                quadrature: Some((*flux, *area)),
            },
        }
    }
}

/// Flatten one loop's half-edge cycle into [`LoopEdge`]s (traversal
/// order; vertex tags are loop-local first-seen indices; each edge's
/// carrier identity is the root of its split lineage, minted from this
/// body's own keys and comparable only within this flattening),
/// alongside the half-edge keys walked (the PR 11 quadrature lane
/// reads stored pcurve caches through them).
///
/// Public for the readers across the crate boundary that hand a loop to
/// `geom_brep::props`' doors, which are other crates' rows and `sweep`'s
/// test support: no production caller outside this crate remains
/// (`work/tesslane/the-iso-rectangle-doors-and-the-walks-classifiers-lost-their-only-caller.md`).
/// Its error type is its own
/// ([`LoopEdgesError`]) so that a consumer across the crate boundary
/// matches exactly the states a flatten can reach, and an arm added
/// here is a compile error there rather than an `unreachable!`. The
/// loop's own walk is proven by the [`CycleLoop`] it is handed, so a
/// torn loop is that handle's refusal ([`crate::NoCycle::Torn`]), never
/// this one's.
///
/// # Errors
///
/// [`LoopEdgesError::Corrupt`] where an edge's curve or a half-edge's
/// mate does not resolve; [`LoopEdgesError::NoCarrierEdge`] for a
/// null scaffolding edge.
#[allow(clippy::type_complexity)]
pub fn loop_edges<T: Decide>(
    lp: CycleLoop<'_, T>,
) -> Result<(Vec<LoopEdge<T>>, Vec<crate::entity::HalfEdgeKey>), LoopEdgesError> {
    let cycle = lp.cycle();
    Ok((run_edges(lp.body(), &cycle)?, cycle))
}

/// **A loop's chart image, flattened**: [`loop_edges`] over the loop's
/// cycle with its spurs taken out ([`crate::surface_boundary::chart_image`]),
/// its seams kept. The view every integrator and chart reader takes; empty
/// where the loop is all spurs. It is [`image_with_tips`] without the tips,
/// which a reader of the face's side must not drop.
///
/// # Errors
///
/// As [`loop_edges`].
#[allow(clippy::type_complexity)]
pub fn chart_image_edges<T: Decide>(
    lp: CycleLoop<'_, T>,
) -> Result<(Vec<LoopEdge<T>>, Vec<crate::entity::HalfEdgeKey>), LoopEdgesError> {
    let (_, cycle) = loop_edges(lp)?;
    image_of_cycle(lp.body(), &cycle)
}

/// [`chart_image_edges`] of a loop's cycle the caller has walked.
///
/// # Errors
///
/// As [`loop_edges`].
pub(crate) fn image_of_cycle<T: Decide>(
    body: &Body<T>,
    cycle: &[crate::entity::HalfEdgeKey],
) -> Result<FlatLoop<T>, LoopEdgesError> {
    Ok(image_with_tips(body, cycle)?.0)
}

/// [`image_of_cycle`] with the stored point of every tip the chart image
/// drops ([`crate::surface_boundary::tips`]), the datum of the face's
/// side ([`geom_brep::props::boundary_material_sign_holding`]). A reader
/// of the face's side reads the image with them, never without. Each
/// edge after which the image dropped one spur carries the `v` the
/// face's stored lift reaches at that spur's tip
/// ([`geom_brep::props::LiftedEnd::tip`]), read off the same detection
/// ([`crate::surface_boundary::spurs`]). Where the image dropped more
/// than one tip after an edge, or the lift names none at its one, the
/// edge carries no lift: the copy of the apex there is unread, and a
/// reader that needs it refuses.
///
/// # Errors
///
/// As [`loop_edges`].
pub(crate) fn image_with_tips<T: Decide>(
    body: &Body<T>,
    cycle: &[crate::entity::HalfEdgeKey],
) -> Result<(FlatLoop<T>, Vec<Point3<T>>), LoopEdgesError> {
    let unresolved = LoopEdgesError::Corrupt {
        what: "half-edge mate does not resolve",
    };
    let image = crate::surface_boundary::chart_image(body, cycle).ok_or(unresolved.clone())?;
    let spurs = crate::surface_boundary::spurs(body, cycle).ok_or(unresolved)?;
    let tips = tip_points(body, &image.tips)?;
    let exits = lifted_exits(body, cycle)?;
    let n = cycle.len();
    let mut at = Vec::with_capacity(image.half_edges.len());
    for he in &image.half_edges {
        at.push(
            cycle
                .iter()
                .position(|h| h == he)
                .ok_or(LoopEdgesError::Corrupt {
                    what: "a chart image's half-edge is not in its loop's cycle",
                })?,
        );
    }
    let mut edges = edges_with_exits(body, &image.half_edges, at.iter().map(|&i| exits[i]))?;
    for (edge, &at) in edges.iter_mut().zip(&at) {
        if edge.lifted.is_none() {
            continue;
        }
        let mut dropped = (1..n)
            .map(|k| (at + k) % n)
            .take_while(|&k| !image.half_edges.contains(&cycle[k]))
            .filter(|k| spurs.contains(k));
        let tip = match (dropped.next(), dropped.next()) {
            (None, _) => Some(None),
            (Some(k), None) => exits[k].map(Some),
            (Some(_), Some(_)) => None,
        };
        match tip {
            Some(tip) => {
                if let Some(lifted) = edge.lifted.as_mut() {
                    lifted.tip = tip;
                }
            }
            None => edge.lifted = None,
        }
    }
    Ok(((edges, image.half_edges), tips))
}

/// **Where each of `halves`' images leaves, in its face's stored lift**
/// ([`crate::pcurves::lifted_images`]): the second chart coordinate `v`
/// at its traversal end, on a spindle sheet's face, the one kind whose
/// readers take it ([`geom_brep::props::LiftedEnd`]). `None` on any other
/// face, and for a half whose loop has no lift to read. `halves` may run
/// over several loops; each is read in its own loop's lift.
///
/// # Errors
///
/// [`LoopEdgesError::Corrupt`] where a sheet loop's walk does not close
/// on the half-edges that claim it: the raw door reads bodies tier 1 has
/// not vouched for ([`run_edges`]), and the lift's read panics there.
fn lifted_exits<T: Decide>(
    body: &Body<T>,
    halves: &[HalfEdgeKey],
) -> Result<Vec<Option<T>>, LoopEdgesError> {
    let on_sheet = |he: HalfEdgeKey| {
        body.face_of_half_edge(he)
            .and_then(|f| body.face(f))
            .is_some_and(|f| matches!(f.surface(), Ok(Surface::Spindle { .. })))
    };
    let mut exits = vec![None; halves.len()];
    let mut loops: Vec<crate::entity::LoopKey> = Vec::new();
    for &he in halves {
        if let Some(h) = body.half_edges.get(he)
            && on_sheet(he)
            && !loops.contains(&h.parent_loop)
        {
            loops.push(h.parent_loop);
        }
    }
    for r#loop in loops {
        // The lift walks the loop from its first half-edge, and its
        // read's one panic left is a walk that does not close
        // ([`crate::pcurves::Lift::read`]): the loop and its face
        // resolve, as the half that named it reached its sheet.
        let closes = body.loops.get(r#loop).is_some_and(|l| match l.boundary {
            crate::entity::LoopBoundary::Cycle { first } => {
                body.loop_cycle_of(first, r#loop).is_some()
            }
            crate::entity::LoopBoundary::Empty { .. } => true,
        });
        if !closes {
            return Err(LoopEdgesError::Corrupt {
                what: "a sheet loop's walk does not close on the half-edges that claim it",
            });
        }
        let (at, members): (Vec<usize>, Vec<HalfEdgeKey>) = halves
            .iter()
            .enumerate()
            .filter(|&(_, &he)| body.half_edges.get(he).map(|h| h.parent_loop) == Some(r#loop))
            .map(|(i, &he)| (i, he))
            .unzip();
        for (i, (he, image)) in at.into_iter().zip(
            members
                .iter()
                .zip(crate::pcurves::lifted_images(body, &members)),
        ) {
            let (Some(row), Some(image), Some(edge)) = (
                body.pcurve(*he),
                image,
                body.half_edges
                    .get(*he)
                    .and_then(|h| body.edges.get(h.edge)),
            ) else {
                continue;
            };
            let Some(claim) = edge.claim(*he) else {
                continue;
            };
            let (t0, t1) = row.params();
            exits[i] = Some(image.eval(if claim.plus { t1 } else { t0 }).y);
        }
    }
    Ok(exits)
}

/// The stored points of the tips of every loop of `face`
/// ([`crate::surface_boundary::tips`]), each cycle's as
/// [`image_with_tips`] reads them, and each point ring's point: the
/// points the face holds that its chart image drops.
///
/// # Errors
///
/// As [`loop_edges`], and [`MassPropsError::NoOutline`] for a face with
/// no outline ([`FaceView::area_loops`]).
pub(crate) fn face_tips<T: Decide>(
    face: FaceView<'_, T>,
) -> Result<Vec<Point3<T>>, MassPropsError> {
    let body = face.body();
    let area = area_of(face)?;
    let mut held = Vec::new();
    for (lp, _) in area.cycles() {
        let tips = crate::surface_boundary::tips(body, &lp.cycle_loop().cycle()).ok_or(
            LoopEdgesError::Corrupt {
                what: "half-edge mate does not resolve",
            },
        )?;
        held.extend(tip_points(body, &tips)?);
    }
    held.extend(area.point_rings().iter().map(|ring| ring.point));
    Ok(held)
}

/// The region `face` bounds ([`FaceView::area_loops`]), read as the raw
/// door reads a body no validator has certified
/// ([`FaceView::area_loops_unchecked`]): a face with no outline refused
/// [`MassPropsError::NoOutline`], and a loop that does not resolve or
/// walk refused [`MassPropsError::Corrupt`] rather than met as a broken
/// link.
fn area_of<T: Real>(face: FaceView<'_, T>) -> Result<AreaLoops<'_, T>, MassPropsError> {
    face.area_loops_unchecked().map_err(|miss| match miss {
        AreaMiss::NoOutline(no) => MassPropsError::NoOutline(no),
        AreaMiss::Torn(_) => MassPropsError::Corrupt {
            what: "a face's loop does not resolve or does not walk",
        },
    })
}

/// The stored point of each vertex of `tips`.
fn tip_points<T: Real>(
    body: &Body<T>,
    tips: &[VertexKey],
) -> Result<Vec<Point3<T>>, LoopEdgesError> {
    tips.iter()
        .map(|&v| body.points.get(body.vertices.get(v)?.point).copied())
        .collect::<Option<Vec<_>>>()
        .ok_or(LoopEdgesError::Corrupt {
            what: "tip vertex or point key does not resolve",
        })
}

/// [`loop_edges`]' flattening over any closed run of half-edges, in
/// the order given: a loop's cycle, or a chain of half-edges from
/// several faces that closes on itself.
///
/// The raw mass-properties door reads it over a body tier 1 has not
/// vouched for, so every record the run names, an edge's curve
/// included, is read raw, and one that does not resolve is
/// [`LoopEdgesError::Corrupt`].
pub(crate) fn run_edges<T: Decide>(
    body: &Body<T>,
    cycle: &[crate::entity::HalfEdgeKey],
) -> Result<Vec<LoopEdge<T>>, LoopEdgesError> {
    edges_with_exits(body, cycle, lifted_exits(body, cycle)?)
}

/// [`run_edges`] with each half-edge's lifted exit read
/// ([`lifted_exits`]), in `cycle`'s order.
fn edges_with_exits<T: Decide>(
    body: &Body<T>,
    cycle: &[crate::entity::HalfEdgeKey],
    exits: impl IntoIterator<Item = Option<T>>,
) -> Result<Vec<LoopEdge<T>>, LoopEdgesError> {
    let corrupt = |what| LoopEdgesError::Corrupt { what };
    let mut tags: Vec<VertexKey> = Vec::new();
    let mut tag_of = |v: VertexKey| -> u32 {
        if let Some(i) = tags.iter().position(|&t| t == v) {
            i as u32
        } else {
            tags.push(v);
            (tags.len() - 1) as u32
        }
    };
    let mut edges = Vec::with_capacity(cycle.len());
    for (&he_key, exit) in cycle.iter().zip(exits) {
        let Some(he) = body.half_edges.get(he_key) else {
            return Err(corrupt("half-edge key does not resolve"));
        };
        let Some(edge) = body.edges.get(he.edge) else {
            return Err(corrupt("edge key does not resolve"));
        };
        let Some(entry) = body.curves.get(edge.curve) else {
            return Err(corrupt("curve key does not resolve"));
        };
        let Some(curve) = entry.certified() else {
            return Err(LoopEdgesError::NoCarrierEdge { edge: he.edge });
        };
        let Some(end) = body.half_edge_end(he_key) else {
            return Err(corrupt("half-edge next does not resolve"));
        };
        let Some(claim) = edge.claim(he_key) else {
            return Err(corrupt("edge does not claim the half-edge that names it"));
        };
        let (t0, t1) = curve.params();
        edges.push(LoopEdge {
            carrier: curve.carrier().clone(),
            // A lineage that cycles is a corrupt record; the flattening
            // then stamps NO identity, so no two such edges are ever
            // folded into one — the fold declines rather than trusting
            // a record it cannot read, and a split meridian on such a
            // body refuses at the far rim as it did before any fold.
            carrier_id: body
                .split_root(he.edge, |_| false)
                .ok()
                .map(|root| CarrierId::minted(root.data().as_ffi())),
            t0,
            t1,
            forward: claim.plus,
            start: tag_of(he.start),
            end: tag_of(end),
            vertices: None,
            lifted: exit.map(|exit| geom_brep::props::LiftedEnd { exit, tip: None }),
        });
    }
    let points = tags
        .iter()
        .map(|&v| {
            body.vertices
                .get(v)
                .and_then(|vertex| body.points.get(vertex.point))
                .copied()
        })
        .collect::<Option<Vec<_>>>()
        .ok_or(corrupt("vertex or point key does not resolve"))?;
    geom_brep::props::state_vertex_points(edges, points)
        .map_err(|_| corrupt("a loop's vertex tag names no vertex"))
}

/// The derived outer/void designation of one shell. The shell list
/// stores no such designation ([`crate::entity::Solid`]'s documented
/// invariant): the role IS the side at infinity of the shell's faces
/// ([`shell_role`]) — a boundary that bounds material from outside
/// leaves infinity outside its material, and a cavity wall leaves it
/// inside. Its signed volume has the same sign: positive for the one,
/// negative for the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellRole {
    /// Infinity outside the material: the shell is the outer boundary
    /// of one connected component of material.
    Outer,
    /// Infinity inside the material: the shell bounds an internal
    /// cavity.
    Void,
}

impl ShellRole {
    /// **The role as its word**: its variant's name in snake case, the
    /// one spelling every surface that names a role reads (Python's
    /// `MassMeasurement.verdict` for a sign).
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Outer => "outer",
            Self::Void => "void",
        }
    }
}

/// One shell's decided role, and the enclosure its read reached.
#[derive(Clone, Copy, Debug)]
pub struct ShellClassification<T: Real> {
    /// The classified shell.
    pub shell: ShellKey,
    /// The solid owning it ([`crate::entity::Shell::solid`]).
    pub solid: SolidKey,
    /// The shell's SIGNED volume and its area, as the role's read left
    /// their enclosures: the divergence theorem over exactly this shell's
    /// faces (on a body of closed-form faces the shells' volumes sum to
    /// the body's), each quadrature face at its sign walk's round where
    /// the role was read off the volume, and at round 0 otherwise. Sound
    /// and possibly wide: a caller that wants a shell's number measures
    /// it.
    pub enclosure: MassProperties<T>,
    /// The decided role. A solid's only shell is `Outer` by arity, not
    /// by a reading of its orientation: on an unvalidated body it is
    /// `Outer` beside a negative volume where that shell is wound
    /// inside out, which the at-rest gate (check 7) refuses and this
    /// door does not check.
    pub role: ShellRole,
}

/// Typed refusal of [`classify_shells`] (closed enum, D4 ¶3). Never a
/// silent skip: a shell this door cannot classify refuses with the
/// shell named, exactly as tier 3's check 7 refuses a body whose flux
/// the props inventory cannot compute.
#[derive(Clone, Debug, PartialEq)]
pub enum ShellClassifyError {
    /// The run's tolerance cannot form a band.
    Band {
        /// The band construction failure.
        error: BandError,
    },
    /// A face of this shell refused in the flux inventory — the
    /// [`MassPropsError`] posture inherited unaltered (rational walls,
    /// out-of-inventory boundaries, corrupt structure).
    Props {
        /// The shell whose face refused.
        shell: ShellKey,
        /// The per-face/per-body failure.
        source: MassPropsError,
    },
    /// The sign read escalated on the shell's certified volume: its
    /// enclosure, taken about the body in closed form, holds zero (the
    /// sign is read off it alone, D10), or could not be read. F6: an
    /// undecided orientation is never guessed to a side.
    Escalated {
        /// The unclassifiable shell.
        shell: ShellKey,
        /// The named escalation from the funnel.
        source: Indeterminate,
    },
    /// The shell's certified volume read as zero.
    ZeroVolume {
        /// The unclassifiable shell.
        shell: ShellKey,
        /// The zero verdict, with its reporting margin.
        verdict: Classified,
    },
    /// The sign of the shell's volume is unresolved by a limit of how it
    /// was measured, not by the body ([`SignLimit`]): a capability limit.
    SignUnresolved {
        /// The unclassifiable shell.
        shell: ShellKey,
        /// What left the sign unresolved.
        limit: SignLimit,
    },
    /// A ray aimed at one of the shell's faces from beyond it met two of
    /// its faces in band of each other along it, and no other aimed ray
    /// read the shell's side: the pair is in band at this tolerance.
    RayInBand {
        /// The unclassifiable shell.
        shell: ShellKey,
        /// The ray's pair: the face it was aimed at, the two faces it
        /// met, and their gap along it.
        pair: Box<crate::AimedPair>,
    },
    /// No aimed ray read the shell's side, one was set aside at a mark in
    /// band (a corner, a wedge or an unordered crossing,
    /// `SetAsideWhy::mark`), and the volume then refused too: `volume` is
    /// that refusal, and `corner` the first such ray. Neither is a pair, so this refusal is the
    /// volume's, naming where the rays went.
    Corner {
        /// The unclassifiable shell.
        shell: ShellKey,
        /// The first ray set aside at a corner or a wedge.
        corner: Box<crate::side_reader::SetAside>,
        /// The volume's refusal.
        volume: Box<ShellClassifyError>,
    },
    /// An aimed ray's walk refused on a face of the shell that does not
    /// walk: a broken body.
    Ray {
        /// The unclassifiable shell.
        shell: ShellKey,
        /// The walk's refusal.
        source: crate::solid_contain::PointInSolidError,
    },
}

/// The side read off a ray aimed at one of a shell's or a solid's faces
/// (`SideAtInfinityRead::Order`): its margin is the gap along the ray
/// between the two faces it met first, a magnitude, and it passes on a
/// definite gap. One decision and one lever, at rest and at a boolean's
/// door alike (`BooleanDecision::ShellRole`).
pub const AIMED_PAIR: SizedDecision = SizedDecision {
    lever: geom_core::move_lever!("so the two faces the aimed ray met are clearly apart"),
    size: "gap",
    passes: SizedPass::Positive,
    side: RefusedSide::Lever,
    no_size: None,
};

/// **A volume's enclosure, in words**: the volume itself, in cubic
/// metres — its enclosure's two ends, the one value read, or that it
/// could not be read — through the reading's own `Display`. The volume's
/// sign is read off it alone ([`read_sign`]), so the volume is what the
/// refusal has to say, and no band is quoted against it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct EnclosureWords(pub(crate) geom_core::MarginDiag);

impl fmt::Display for EnclosureWords {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0.kind() {
            geom_core::MarginKind::Enclosure => write!(f, "its volume lies in {:e} m³", self.0),
            geom_core::MarginKind::Value => write!(f, "its volume reads {:e} m³", self.0),
            geom_core::MarginKind::Invalid => {
                f.write_str("its volume could not be read (NaN or a refused enclosure)")
            }
        }
    }
}

/// What a [`ShellClassifyError`] found, without the shell's key, a
/// stage label or an ending: the one text its payload `Display` and a
/// document-level finding both write.
#[derive(Clone, Copy, Debug)]
pub struct ShellClassifyPayload<'a>(&'a ShellClassifyError);

impl fmt::Display for ShellClassifyPayload<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            ShellClassifyError::Band { error } => write!(f, "{error}"),
            ShellClassifyError::Props { source, .. } => write!(f, "{source}"),
            ShellClassifyError::Escalated { source, .. } => write!(
                f,
                "the sign of a shell's volume cannot be read: {}",
                EnclosureWords(source.margin)
            ),
            ShellClassifyError::ZeroVolume { verdict, .. } => write!(
                f,
                "a shell's certified volume reads zero: {}",
                EnclosureWords(verdict.margin)
            ),
            ShellClassifyError::SignUnresolved { limit, .. } => write!(
                f,
                "the sign of a shell's volume cannot be read: {}",
                limit.words()
            ),
            // The pair's own question: which side the shell's material
            // lies on is what it decides.
            ShellClassifyError::RayInBand { pair, .. } => {
                write!(f, "{}", crate::side_reader::PairPayload(pair))
            }
            ShellClassifyError::Corner { corner, volume, .. } => write!(
                f,
                "{}; and no aimed ray read its side: {}",
                volume.payload(),
                crate::side_reader::UnreadRays {
                    aimed: 1,
                    set_aside: core::slice::from_ref(corner),
                }
            ),
            ShellClassifyError::Ray { source, .. } => write!(f, "{source}"),
        }
    }
}

/// A shell role's volume refusal as the side reader's last attempt
/// ends ([`crate::side_reader::side_at_infinity`]): a margin in band is
/// a reading a narrower box may decide, an enclosure that straddles
/// zero one that may settle, and every other refusal reads nothing.
impl crate::ray_walk::AttemptRefusal for ShellClassifyError {
    fn ending(&self) -> geom_core::k_stats::AttemptEnd {
        use geom_core::k_stats::AttemptEnd;
        match self.arm() {
            Some(RefusedArm::Undecided(source)) => AttemptEnd::Undecided(*source),
            Some(RefusedArm::Straddle) => AttemptEnd::Unsettled,
            _ => AttemptEnd::Unread,
        }
    }
}

impl ShellClassifyError {
    /// The copy's refusal, where this role was refused because the base
    /// refused the body's copy (a dual's role, [`roles_at_base`]),
    /// the rays' corner beside it or not.
    pub(crate) fn base_uncopied(&self) -> Option<&crate::copy_out::CopyOutError> {
        match self {
            Self::Props {
                source: MassPropsError::BaseUncopied { source },
                ..
            } => Some(source),
            Self::Corner { volume, .. } => volume.base_uncopied(),
            _ => None,
        }
    }
}

impl ShellClassifyError {
    /// The refusal's data, with no key, label or ending.
    #[must_use]
    pub fn payload(&self) -> ShellClassifyPayload<'_> {
        ShellClassifyPayload(self)
    }

    /// The refused arm of the shell-role reading this refusal is; `None`
    /// where the refusal is not that reading's. A flux refusal ends in its
    /// own payload's recourse, and a band failure is the run's
    /// configuration.
    ///
    /// A pair's gap is band-decided, its arm the gap. The volume's sign is
    /// read off its certified enclosure alone (D10), so an enclosure
    /// holding zero and a volume read as zero are each the kernel's,
    /// which no tolerance reads otherwise ([`Self::recourse`]).
    #[must_use]
    pub fn arm(&self) -> Option<RefusedArm<'_>> {
        match self {
            Self::Escalated { source, .. } => Some(RefusedArm::Undecided(source)),
            Self::RayInBand { pair, .. } => Some(RefusedArm::Undecided(&pair.gap)),
            Self::Corner { volume, .. } => volume.arm(),
            Self::ZeroVolume { verdict, .. } => Some(RefusedArm::Zero(*verdict)),
            Self::Props { .. }
            | Self::Band { .. }
            | Self::Ray { .. }
            | Self::SignUnresolved { .. } => None,
        }
    }

    /// The shell-role reading's one ending for this refusal (D4 ¶1 (i))
    /// read `at`: the ray's ([`AIMED_PAIR`]) for a pair in band; for the
    /// volume, whose sign is certified by its enclosure alone, the
    /// kernel's defect ending, a corner's included (a corner is no pair);
    /// `None` where the refusal is not that reading's.
    #[must_use]
    pub fn recourse(&self, at: impl Into<geom_brep::recourse::ReadAt>) -> Option<String> {
        self.end().map(|end| end.render(at))
    }

    /// [`Self::recourse`]'s [`geom_brep::recourse::End`], which a reader
    /// stands the refusal by too: an escalated or zero volume ends in the
    /// kernel's limit at rest ([`geom_brep::recourse::Unsized::Defect`] on
    /// an undecided arm), and stands so.
    #[must_use]
    pub fn end(&self) -> Option<geom_brep::recourse::End<'_>> {
        if let Self::SignUnresolved { limit, .. } = self {
            return Some(limit.end());
        }
        let arm = self.arm()?;
        Some(match self {
            Self::RayInBand { .. } => geom_brep::recourse::End::Sized(AIMED_PAIR, arm),
            Self::Corner { volume, .. } => volume.end()?,
            Self::Escalated { .. }
            | Self::ZeroVolume { .. }
            | Self::Props { .. }
            | Self::Band { .. }
            | Self::Ray { .. }
            | Self::SignUnresolved { .. } => {
                geom_brep::recourse::End::Unsized(geom_brep::recourse::Unsized::Defect, arm)
            }
        })
    }
}

impl ShellClassifyError {
    fn write(
        &self,
        f: &mut core::fmt::Formatter<'_>,
        at: Option<geom_brep::recourse::ReadAt>,
    ) -> core::fmt::Result {
        match self {
            Self::Band { .. } => write!(f, "the shells cannot be classified: {}", self.payload()),
            Self::Escalated { .. }
            | Self::ZeroVolume { .. }
            | Self::SignUnresolved { .. }
            | Self::RayInBand { .. }
            | Self::Corner { .. } => write!(f, "{}", self.payload()),
            // A nested refusal ends where it is read.
            Self::Ray { source, .. } => {
                return write!(f, "{}", geom_brep::recourse::read_at(source, at));
            }
            Self::Props { source, .. } => {
                return write!(f, "{}", geom_brep::recourse::read_at(source, at));
            }
        }?;
        match at.and_then(|at| self.recourse(at)) {
            Some(ending) => write!(f, ". {ending}"),
            None => Ok(()),
        }
    }
}

geom_brep::ended_by_write!(ShellClassifyError);

impl std::error::Error for ShellClassifyError {}

/// Per-shell signed volume and outer/void role for every shell of
/// `body`, in shell-arena slot order (deterministic per D9).
///
/// Each shell's volume and area sum the same per-face contributions the
/// whole-body [`mass_properties`] sums, restricted to that shell's face
/// list — never a second flux implementation (engineering convention 2) —
/// at the rounds its role's read reached ([`ShellClassification`]): no
/// face is refined for a number.
/// The role is the one reader's ([`shell_role`]): a solid's only shell is
/// `Outer` by ARITY — its role, not its orientation, which this door does
/// not read: a lone shell wound inside out on a body that has not passed
/// the at-rest gate classifies `Outer` beside a negative volume, and it
/// is check 7 that refuses it. Any other shell's role is the side at
/// infinity of its faces, read off rays aimed at them and off its
/// volume's certified sign only where no face offers an aim that reads.
/// A role no reading decides refuses typed, never a guess.
///
/// # Errors
///
/// [`ShellClassifyError`] — the first shell that cannot be classified
/// refuses the call: an inherited flux refusal, an aimed ray's pair in
/// band, or, where no aim read, a volume whose certified enclosure holds
/// zero. (A component count over
/// a partial classification would be a guess; the caller gets the
/// refusal instead.)
///
/// It classifies a finished body (`&AtRestBody`, Ev's decision on PR
/// 4822), as [`mass_properties`] measures one;
/// `topo::test_support::classify_unvalidated` is the raw door.
///
/// **A role is one of the kernel's own questions** (`[tolerance.measure]`):
/// a sign it reads is walked within the kernel's fixed constant
/// (`geom_brep::props::quad::KERNEL_QUESTION_WORK`), as the validity gate
/// walks check 7's, not within a budget the caller states.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
pub fn classify_shells<F: crate::FinishedBody>(
    body: &F,
    tol: Tol,
) -> Result<Vec<ShellClassification<F::Scalar>>, ShellClassifyError>
where
    F::Scalar: CertifiedPolicy + geom_core::CertifiedBounds,
{
    classify_body(body, tol)
}

/// [`classify_shells`] holding NO quadrature lane — the same
/// classification at any deciding scalar with a bracket, each shell's
/// flux summed through the closed form alone
/// ([`mass_properties_structural`]'s walk, per shell). A shell with a
/// face that needs the certified quadrature refuses typed
/// ([`ShellClassifyError::Props`]). Where a shell's role falls back to
/// its volume, its sign is certified through the scalar's own interval
/// re-derivation, as [`classify_shells`]' is, so on a body the closed
/// form computes the two doors read the same roles.
///
/// # Errors
///
/// [`ShellClassifyError`] — [`classify_shells`]'s, plus the closed
/// form's typed refusal on every face the quadrature lane would have
/// enclosed.
pub fn classify_shells_structural<F: crate::FinishedBody>(
    body: &F,
    tol: Tol,
) -> Result<Vec<ShellClassification<F::Scalar>>, ShellClassifyError> {
    classify_body_structural(body, tol)
}

/// [`classify_shells`] restricted to `shells` — the same classification,
/// made of exactly the shells named and no others, in shell-arena slot
/// order.
///
/// **A shell's role is a property of that shell alone** (and of how
/// many shells its solid holds): the side at infinity its own faces
/// leave. So a caller asking about one solid's shells is asking a
/// question that does not involve any other solid's, and it should not
/// pay another solid's refusal for it — a classification that escalates
/// on a neighbour would otherwise refuse a body this caller can answer
/// for.
/// [`classify_shells`] is this door over every shell of the body.
///
/// A shell the body does not hold is skipped rather than refused: the
/// list is a restriction, and a caller naming a stale key gets fewer
/// rows, which its own arity check reads.
///
/// # Errors
///
/// [`ShellClassifyError`] — [`classify_shells`]'s, raised by the first
/// NAMED shell that cannot be classified.
///
/// A kernel question, as [`classify_shells`] is: its signs are walked
/// within the kernel's fixed constant.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
pub fn classify_shells_of<F: crate::FinishedBody>(
    body: &F,
    shells: &[ShellKey],
    tol: Tol,
) -> Result<Vec<ShellClassification<F::Scalar>>, ShellClassifyError>
where
    F::Scalar: CertifiedPolicy + geom_core::CertifiedBounds,
{
    classify_body_of(body, shells, tol)
}

/// The per-shell classification through `quad` — the shared body of
/// [`classify_shells_of`] and [`classify_shells_structural`]: each named
/// shell's role read by the one reader of it ([`shell_role`]), and the
/// enclosure that read reached — its volume walk's, where the role was
/// read off the volume, and otherwise every face's round 0. No face is
/// refined for a number.
pub(crate) fn classify_shells_through<T: AtRestPolicy>(
    body: &Body<T>,
    shells: &[ShellKey],
    tol: Tol,
    quad: Option<T::QuadLane>,
) -> Result<Vec<ShellClassification<T>>, ShellClassifyError> {
    let band = Band::linear(tol).map_err(|error| ShellClassifyError::Band { error })?;
    let mut out = Vec::new();
    for (shell_key, shell) in body.shells.iter() {
        if !shells.contains(&shell_key) {
            continue;
        }
        let props = |source| ShellClassifyError::Props {
            shell: shell_key,
            source,
        };
        // Serial, for [`decide_faces_serially`]'s reason.
        let mut certificate = SignCertificate::first_read(
            body,
            &shell.faces,
            band,
            tol,
            quad,
            FaceWalk::Serial,
            Budget::KERNEL,
        )
        .map_err(props)?;
        let role = shell_role_reading(body, shell_key, band, || {
            shell_volume_role_of(shell_key, &mut certificate)
        })?;
        out.push(ShellClassification {
            shell: shell_key,
            solid: shell.solid,
            enclosure: certificate.props(),
            role,
        });
    }
    Ok(out)
}

/// **A shell's role** — whether `shell` bounds material (`Outer`) or a
/// cavity (`Void`): the side at infinity its faces leave (D10, Booleans).
/// The one reader of it: tier 3's check 10, the result sort
/// ([`crate::stands::ShellRead`]), the census's void screen, `shell`'s
/// cavity read and the shell classification read it, and check 7 reads a
/// solid's orientation off the same reader.
///
/// A solid's only shell is its outer shell by arity, and is read no
/// further. Any other shell is read off rays aimed at its faces from
/// beyond it ([`crate::side_reader::side_at_infinity`]), and
/// off the sign of its volume, walked through `quad`
/// ([`shell_volume_role`]), only where no face of it offers an aim that
/// reads.
///
/// A shell the body does not hold reads no face, and refuses as a
/// volume of zero.
///
/// # Errors
///
/// The shell's typed refusal: an aimed ray read in band
/// ([`ShellClassifyError::RayInBand`], naming its pair) or walked into a
/// broken face ([`ShellClassifyError::Ray`]); or, where no aim read,
/// the volume walk's [`ShellClassifyError::Props`] or the role its last
/// round left undecided (escalated, zero or straddling).
pub(crate) fn shell_role<T: AtRestPolicy>(
    body: &Body<T>,
    shell: ShellKey,
    band: Band,
    tol: Tol,
    quad: Option<T::QuadLane>,
) -> Result<ShellRole, ShellClassifyError> {
    shell_role_reading(body, shell, band, || {
        shell_volume_role(body, shell, band, tol, quad)
    })
}

/// [`shell_role`], its volume read by `volume` where no aim reads.
fn shell_role_reading<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    shell: ShellKey,
    band: Band,
    volume: impl FnOnce() -> Result<ShellRole, ShellClassifyError>,
) -> Result<ShellRole, ShellClassifyError> {
    use crate::side_reader::{SideUnread, side_at_infinity};
    use crate::solid_contain::SolidFaces;
    use crate::stands::Strict;
    let record = body.get_shell(shell);
    if record
        .and_then(|s| body.get_solid(s.solid))
        .is_some_and(|solid| solid.shells.len() == 1)
    {
        return Ok(ShellRole::Outer);
    }
    let volume = || volume().map(Strict::from);
    match side_at_infinity(&SolidFaces::of_shell(body, shell), band, volume) {
        Ok(Ok(Strict::In)) => Ok(ShellRole::Void),
        Ok(Ok(Strict::Out)) => Ok(ShellRole::Outer),
        Ok(Err(SideUnread::InBand(pair))) => Err(ShellClassifyError::RayInBand {
            shell,
            pair: Box::new(pair),
        }),
        Ok(Err(SideUnread::Fallback {
            volume, set_aside, ..
        })) => Err(
            match set_aside.into_iter().find(|s| s.why.mark().is_some()) {
                Some(corner) => ShellClassifyError::Corner {
                    shell,
                    corner: Box::new(corner),
                    volume: Box::new(volume),
                },
                None => volume,
            },
        ),
        Err(source) => Err(ShellClassifyError::Ray { shell, source }),
    }
}

/// **A shell's role off the sign of its volume** — [`shell_role`]'s
/// fallback, where no face of the shell offers an aim that reads: the
/// role walk ([`role_walk`]) over its own faces, measured through `quad`
/// and certified through the scalar's own lane, logged under check 7's
/// name.
///
/// # Errors
///
/// The walk's or the re-derivation's [`ShellClassifyError::Props`], or
/// the role the last round left undecided (escalated, zero or
/// straddling).
pub(crate) fn shell_volume_role<T: AtRestPolicy>(
    body: &Body<T>,
    shell: ShellKey,
    band: Band,
    tol: Tol,
    quad: Option<T::QuadLane>,
) -> Result<ShellRole, ShellClassifyError> {
    let faces = body.get_shell(shell).map_or(&[][..], |s| &s.faces[..]);
    if let Some(role) = role_at_base(body, faces, band, tol, crate::validate::PLUS_V_SIGN) {
        return shell_role_of_walk(shell, role);
    }
    let mut certificate = SignCertificate::first_read(
        body,
        faces,
        band,
        tol,
        quad,
        FaceWalk::Mapped,
        Budget::KERNEL,
    )
    .map_err(|source| ShellClassifyError::Props { shell, source })?;
    shell_volume_role_of(shell, &mut certificate)
}

/// [`shell_volume_role`] on the shell's faces as `certificate` holds
/// them, walked on from there.
fn shell_volume_role_of<T: AtRestPolicy>(
    shell: ShellKey,
    certificate: &mut SignCertificate<'_, T>,
) -> Result<ShellRole, ShellClassifyError> {
    let Some(role) = role_walk_set(&mut [certificate], crate::validate::PLUS_V_SIGN).pop() else {
        unreachable!("a role walk over one member reads one role")
    };
    shell_role_of_walk(shell, role)
}

/// A role walk's answer for `shell`, as a shell's role or its refusal.
fn shell_role_of_walk(
    shell: ShellKey,
    role: Result<ShellRole, RoleWalkRefusal>,
) -> Result<ShellRole, ShellClassifyError> {
    let props = |source| ShellClassifyError::Props { shell, source };
    match role {
        Ok(role) => Ok(role),
        Err(RoleWalkRefusal::Refused(source)) => Err(props(source)),
        Err(RoleWalkRefusal::Poisoned(last)) => Err(last.refusal(shell)),
        Err(RoleWalkRefusal::Unread {
            limit: Some(limit), ..
        }) => Err(ShellClassifyError::SignUnresolved { shell, limit }),
        Err(RoleWalkRefusal::Unread { last, .. }) => Err(last.refusal(shell)),
    }
}

/// Why a role read decided no role.
#[derive(Clone, Debug)]
pub(crate) enum RoleWalkRefusal {
    /// The interval re-derivation refused a face, or the walk ran out
    /// undecided on a face a later round refused outright
    /// ([`Walked::Exhausted`]).
    Refused(MassPropsError),
    /// The margin was poisoned at the last reading
    /// ([`Certified::Poisoned`]): no enclosure decides it.
    Poisoned(Box<RoleUnread>),
    /// The sign is undecided at the last reading.
    Unread {
        /// The last round's read.
        last: Box<RoleUnread>,
        /// What left that round's sign unresolved, where it is a limit of
        /// the measurement ([`Certified::Unresolved`]); `None` where the
        /// enclosure holds zero at the body's own rounding
        /// ([`Certified::Open`]).
        limit: Option<SignLimit>,
        /// Whether the walk stopped because the reading lies wholly in the
        /// sign's band (it reads zero, [`RoleUnread::reads_zero`]),
        /// where no narrower enclosure decides it, rather than because
        /// no face could refine.
        in_band: bool,
    },
}

/// **The certified sign of a closed surface's volume, as a role: the
/// one home of that reading** — [`Settle::Sign`]'s walk over `faces`,
/// measured through `measure` and certified round by round through the
/// scalar's own lane ([`Round::certify`], under `name`), whatever
/// `measure` is, stopping at the first round
/// that certifies a role or refuses, or once no face can refine. `Outer`
/// is a positive volume, `Void` a negative one ([`certify_role`]).
///
/// Its callers read the same fact, and differ in what they hand it and
/// what they keep of its answer, never in how a reading becomes a role:
/// - a shell's role ([`shell_volume_role`]): the shell's faces, measured
///   through the door's lane (none at a structural door), under check
///   7's name; it keeps the role, or the last round's refusal;
/// - check 7 (`validate`'s `plus_v_by_sign`): every solid's faces, one
///   member each of one walk ([`role_walk_set`]), the same measure and
///   name, and also the certificate the walk leaves, the
///   open/unresolved split ([`RoleWalkRefusal::Unread`]'s `limit`, which
///   tells `VolumeSignUnresolved` from an undecided orientation) and the
///   walk's refusal of a face it needed (`VolumeUncomputable`);
/// - point containment's side at infinity (`solid_contain`'s
///   `at_infinity_side`): the selection's faces, measured in closed form
///   only (at a dual, at its base through its lane), under its own name
///   (`SolidPointRead::AtInfinityEnclosure`), so its refusals read apart.
///
/// What the certificate it hands back claims, beside the role:
///
/// - at a certifying scalar (`f64`, the probe, `Interval`, `Sym` over
///   one), the walk the role was read off, whose rounds' interval
///   re-derivations ([`Round::certify`]) the role's sign was certified
///   from;
/// - at a dual, its own round 0 at the dual and nothing more: the role
///   was read at the base on the body copied out
///   ([`roles_at_base`]), whose certificate is not kept, so
///   its enclosure is no evidence for the role. Check 7 at a dual (the
///   public `_structural` doors) assembles these round-0 parts into the
///   body certificate it hands on, and reads an unresolved sign's bracket
///   off them beside the base's refusal: there the two read as one
///   finding (`work/dualfinish/check-7-at-a-dual-hands-on-its-own-round-zero-beside-roles-read-at-the-base.md`).
///
/// # Errors
///
/// [`MassPropsError`] where a face's first reading has no enclosure. A face
/// refused at a later round is the role's [`RoleWalkRefusal::Refused`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn role_walk<'b, T: AtRestPolicy>(
    body: &'b Body<T>,
    faces: &[FaceKey],
    band: Band,
    tol: Tol,
    measure: Option<T::QuadLane>,
    name: geom_core::Predicate,
) -> Result<(Result<ShellRole, RoleWalkRefusal>, SignCertificate<'b, T>), MassPropsError> {
    let mut certificate = SignCertificate::first_read(
        body,
        faces,
        band,
        tol,
        measure,
        FaceWalk::Mapped,
        Budget::KERNEL,
    )?;
    let Some(role) = role_walk_set(&mut [&mut certificate], name).pop() else {
        unreachable!("a role walk over one member reads one role")
    };
    Ok((role, certificate))
}

/// **[`role_walk`] over a set**: each member's role read off its own
/// enclosure, every member one walk ([`walk_set`]) that refines a member
/// only while its sign straddles zero, so each member stops at the round
/// it would stop at walked alone.
///
/// The sign is read through its funnel band, [`Band::enclosure_sign`]
/// ([`read_sign`]): a member settles where its enclosure lies on one side
/// of zero, refines while it straddles, and stops at once where it
/// reads zero, wholly in the band ([`RoleWalkRefusal::Unread`]'s
/// `in_band`). A poisoned margin stops it too, typed
/// ([`RoleWalkRefusal::Poisoned`]), as does the interval re-derivation's
/// refusal. A member the walk runs out on with a face a later round
/// refused outright reads that refusal ([`RoleWalkRefusal::Refused`]).
///
/// At a dual no member is walked: each role is its base's
/// ([`roles_at_base`]).
pub(crate) fn role_walk_set<'b, T: AtRestPolicy>(
    members: &mut [&mut SignCertificate<'b, T>],
    name: geom_core::Predicate,
) -> Vec<Result<ShellRole, RoleWalkRefusal>> {
    if let Some(read) = members_at_base(members, name) {
        return read;
    }
    let n = members.len();
    let mut read: Vec<Option<Result<ShellRole, RoleWalkRefusal>>> = (0..n).map(|_| None).collect();
    let mut last: Vec<Option<(RoleUnread, Option<SignLimit>)>> = vec![None; n];
    let walked = walk_set(members, |rounds| {
        for (m, round) in rounds.iter().enumerate() {
            if read[m].is_some() {
                continue;
            }
            match round.certify(name) {
                Certified::Role(role) => read[m] = Some(Ok(role)),
                Certified::Refused(source) => read[m] = Some(Err(RoleWalkRefusal::Refused(source))),
                Certified::Poisoned(unread) => {
                    read[m] = Some(Err(RoleWalkRefusal::Poisoned(Box::new(unread))));
                }
                Certified::Open(unread) => last[m] = Some((unread, None)),
                Certified::Unresolved(unread, limit) => last[m] = Some((unread, Some(limit))),
            }
            if let (None, Some((unread, limit))) = (&read[m], &last[m])
                && unread.reads_zero()
            {
                read[m] = Some(Err(RoleWalkRefusal::Unread {
                    last: Box::new(*unread),
                    limit: *limit,
                    in_band: true,
                }));
            }
        }
        if read.iter().all(Option::is_some) {
            Ask::Decided(())
        } else {
            let waits = |read: &Option<_>| match read {
                None => Waits::FLUX,
                Some(_) => Waits::NOTHING,
            };
            Ask::Refine(read.iter().map(waits).collect())
        }
    });
    let held: Vec<Option<MassPropsError>> = match walked {
        Walked::Decided(()) => vec![None; n],
        Walked::Exhausted { refused } => {
            let mut held = vec![None; n];
            for (m, refusal) in refused {
                held[m] = Some(refusal);
            }
            held
        }
    };
    read.into_iter()
        .zip(last)
        .zip(held)
        .map(|((read, last), held)| {
            read.unwrap_or_else(|| match (held, last) {
                (Some(source), _) => Err(RoleWalkRefusal::Refused(source)),
                (None, Some((unread, limit))) => Err(RoleWalkRefusal::Unread {
                    last: Box::new(unread),
                    limit,
                    in_band: false,
                }),
                (None, None) => unreachable!("a sign walk reads every member it asks"),
            })
        })
        .collect()
}

/// **The roles of `selections` of `body` read at its scalar's base**, one
/// per selection in their order: `None` at a scalar that reads its own,
/// which is one with a quadrature lane ([`AtRestPolicy::quad_lane`]). At a
/// dual, whose lane holds no values, a role is its base's read and never
/// its own ([`AtRestPolicy::at_base`]), a selection resting on certifying
/// arithmetic at the value scalar (geom-core README, DL5.3). A shell's
/// volume ([`shell_volume_role`]) and point containment's side at infinity
/// ask it before any round is read at the dual, and a walk of certificates
/// already read ([`role_walk_set`]: check 7, a shell classification, a
/// certificate's continuation) asks it with their faces.
///
/// Each selection's faces are read on the copy from round 0 through the
/// base's quadrature lane under the kernel's budget, and walked as one set,
/// so each role or refusal is the base's and nothing of the base's
/// certificates is kept. Where the base refuses the copy, every selection
/// refuses with the copy's reason ([`MassPropsError::BaseUncopied`]): at a
/// dual no copy is no role.
///
/// Every selection reads the whole body's copy, so each role read at a
/// dual re-certifies every edge and chart row of its body for one sign;
/// nothing memoises the copy across a Boolean's selections. The switch
/// (`work/boxfinish/a-replay-finish-admits-a-body-the-builds-own-finish-refuses.md`)
/// removes that: one copy per finish, read by the base's own passes.
///
/// A base refusal of the walk reaches a dual's role through the reader
/// (a curved face whose half-edges carry no pcurve cache, which the base's
/// quadrature refuses), but no body built through a door is known to
/// reach it: `f64` signs every needle, tiny cube and incoherently
/// oriented needle tried, a body it cannot sign (a pending or NaN surface)
/// does not copy out, and a tilted split of a drum, which would leave a
/// quadrature face, refuses at both scalars.
pub(crate) fn roles_at_base<T: AtRestPolicy>(
    body: &Body<T>,
    selections: &[&[FaceKey]],
    band: Band,
    tol: Tol,
    name: geom_core::Predicate,
) -> Option<Vec<Result<ShellRole, RoleWalkRefusal>>> {
    let asked = RolesAsked {
        selections,
        band,
        name,
    };
    let read = T::at_base(crate::lane_seal::Token(()), body, tol, asked)?;
    Some(read.unwrap_or_else(|source| {
        selections
            .iter()
            .map(|_| {
                Err(RoleWalkRefusal::Refused(MassPropsError::BaseUncopied {
                    source: Box::new(source.clone()),
                }))
            })
            .collect()
    }))
}

/// [`roles_at_base`]'s question of the copy.
struct RolesAsked<'a> {
    selections: &'a [&'a [FaceKey]],
    band: Band,
    name: geom_core::Predicate,
}

impl<T: AtRestPolicy> crate::lane_seal::AskedAtBase<T> for RolesAsked<'_> {
    type Answer = Vec<Result<ShellRole, RoleWalkRefusal>>;

    fn ask(self, base: &Body<T::Value>, tol: Tol) -> Self::Answer
    where
        T::Value: AtRestPolicy,
    {
        let mut rebuilt: Vec<Result<SignCertificate<'_, T::Value>, MassPropsError>> = self
            .selections
            .iter()
            .map(|faces| {
                SignCertificate::first_read(
                    base,
                    faces,
                    self.band,
                    tol,
                    <T::Value as AtRestPolicy>::quad_lane(),
                    FaceWalk::Mapped,
                    Budget::KERNEL,
                )
            })
            .collect();
        let walked = {
            let mut walking: Vec<&mut SignCertificate<'_, T::Value>> =
                rebuilt.iter_mut().filter_map(|r| r.as_mut().ok()).collect();
            role_walk_set(&mut walking, self.name)
        };
        let mut walked = walked.into_iter();
        rebuilt
            .into_iter()
            .map(|member| match member {
                Ok(_) => {
                    let Some(role) = walked.next() else {
                        unreachable!("a sign walk reads every member it is handed")
                    };
                    role
                }
                Err(source) => Err(RoleWalkRefusal::Refused(source)),
            })
            .collect()
    }
}

/// [`roles_at_base`] of certificates already read: their
/// one body and their faces. `None` where their scalar reads its own.
/// Members on two bodies refuse [`MassPropsError::Corrupt`], every one,
/// before any copy or walk: the base reads one body's copy, and another
/// body's face keys need not name faces of it.
fn members_at_base<T: AtRestPolicy>(
    members: &[&mut SignCertificate<'_, T>],
    name: geom_core::Predicate,
) -> Option<Vec<Result<ShellRole, RoleWalkRefusal>>> {
    if !matches!(volume_sign::<T>(), VolumeSignRead::AtBase) {
        return None;
    }
    let first = members.first()?;
    if members.iter().any(|m| !core::ptr::eq(m.body, first.body)) {
        return Some(
            members
                .iter()
                .map(|_| {
                    Err(RoleWalkRefusal::Refused(MassPropsError::Corrupt {
                        what: "a role walk's members on two bodies",
                    }))
                })
                .collect(),
        );
    }
    let faces: Vec<Vec<FaceKey>> = members
        .iter()
        .map(|m| m.runs.iter().map(|run| run.face).collect())
        .collect();
    let selections: Vec<&[FaceKey]> = faces.iter().map(Vec::as_slice).collect();
    roles_at_base(first.body, &selections, first.band, first.tol, name)
}

/// **The role of `faces`, read before any round of it at `body`'s
/// scalar** where that scalar reads its roles at its base
/// ([`roles_at_base`]), so a face the scalar's own round 0
/// refuses does not stand between a dual and its base's read. `None`
/// where the scalar reads its own.
pub(crate) fn role_at_base<T: AtRestPolicy>(
    body: &Body<T>,
    faces: &[FaceKey],
    band: Band,
    tol: Tol,
    name: geom_core::Predicate,
) -> Option<Result<ShellRole, RoleWalkRefusal>> {
    let mut read = roles_at_base(body, &[faces], band, tol, name)?;
    let (Some(role), true) = (read.pop(), read.is_empty()) else {
        unreachable!("the base reads one role per selection it is handed")
    };
    Some(role)
}

// SHELL-TOLERANCE-CHAIN BEGIN — the sentinel
// `tests/shell_tolerance_chain.rs` reads. Between here and the END
// sentinel is the kernel's last stretch of the shell's offset chain:
// the quadrature door the shell verbs' one flux read passes the run's
// witness through. No signature in this region may take an `f64`
// epsilon; the quadrature lane's own ε reads elsewhere in this file are
// a different chain and are deliberately outside the region.

/// **The certified quadrature, as an injected door** — the one value
/// that says a scalar may certify a body at rest.
///
/// Certification is the certifying scalars' business and derivative
/// transport is the dual's, and that split lives in the TYPES. The
/// quadrature machinery (`quad_lane`) is bounded `Decide + Bounds +
/// CertifiedEnclosure` and instantiates only for scalars with
/// certification rights — `f64`, the telemetry probe, the interval
/// scalar, and `Sym` over any of those; a [`geom_core::Dual`] carries a
/// bracket (D1) and still may not certify (DL1), which is the missing
/// [`geom_core::CertifiedEnclosure`] impl and nothing else. That roster
/// is not left to this sentence:
/// `topo/tests/certified_enclosure_impl_census.rs` counts the impls in
/// the tree against `wiring_rows`' instantiations and reds on a
/// certifying scalar that has no row here. This type
/// carries that fact to the passes that run at both kinds of scalar:
/// its one constructor is [`QuadLane::certified`], at
/// `Certifies + CertifiedBounds`, so holding a value IS the statement that
/// the scalar it is parameterised by can certify. A pass holding `None`
/// runs the closed form alone — it instantiates no quadrature code, and
/// a face that needed the quadrature refuses typed. Nothing dispatches
/// on the scalar at run time and there is no blanket impl: the certified
/// door keeps its name and its quadrature for every certifying caller,
/// and a `_structural` twin carries the `None` by name.
///
/// **The symbolic tier over a certifying scalar** (`geom_core::sym`)
/// holds the BASE scalar's lane, run at `Sym<T>` itself: the tier
/// changes exactly one thing — how a margin whose expression is
/// identically zero decides — and it changes it inside the scalar, so
/// the quadrature runs here unaltered. Wrapping a certifying base must
/// not silently demote a certifying lane to a refusing one, or the
/// driver's leaf replay would stop validating the bodies it certifies;
/// `Sym<T>: CertifiedBounds` whenever `T` is, so the constructor is
/// there for it.
///
/// A scalar that does not certify has no such type: the lane is
/// declared over [`geom_core::Certifies`], so a function that names it
/// carries the bound, and a pass that runs at every scalar holds
/// [`AtRestPolicy::QuadLane`] instead, which has no values at a dual.
///
/// ```compile_fail,E0277
/// use geom_core::Dual64;
/// use topo::QuadLane;
/// let _ = QuadLane::<Dual64>::certified();
/// ```
///
/// ```compile_fail,E0277
/// use geom_core::Dual64;
/// use topo::QuadLane;
/// fn names_it(_lane: Option<QuadLane<Dual64>>) {}
/// ```
///
/// ```
/// use geom_core::{Dual64, NoLane};
/// use topo::AtRestPolicy;
/// let held: Option<NoLane> = <Dual64 as AtRestPolicy>::quad_lane();
/// let _ = held;
/// ```
///
/// Stable rustdoc verifies only that a `compile_fail` block fails to
/// build (`geom_core::spline::hull`'s rule), so the code beside each
/// fence is a statement and not a check.
#[derive(Clone, Copy)]
#[allow(clippy::type_complexity)]
pub struct QuadLane<T: geom_core::Certifies> {
    /// The certified flux/area enclosures of one curved-cut face, over
    /// the round window it is handed, its flux about the world origin
    /// (`None`) or about a centre — `quad_lane::cut_face_rounds`, and
    /// nothing else can be written here (`wiring_rows` pins the
    /// pointer).
    cut_face_rounds: fn(
        &Body<T>,
        &Surface<T>,
        geom_brep::FaceSense,
        &[FlatLoop<T>],
        Band,
        Tol,
        RoundWindow,
        Option<HeldFace>,
        Option<Point3<Interval>>,
        Option<f64>,
    ) -> Result<LaneRun, PropsError>,
    /// The same face's knot-span cells at the rounds it is handed, where
    /// it is on the rectangle lane — `quad_lane::cut_face_cells`.
    cut_face_cells: fn(
        &Body<T>,
        &Surface<T>,
        geom_brep::FaceSense,
        &[FlatLoop<T>],
        Band,
        Tol,
        CellRounds<'_>,
        Option<Point3<Interval>>,
    ) -> Result<Option<CellsRun>, PropsError>,
    /// The same face's area read finer, where its lane holds it in blocks —
    /// `quad_lane::cut_face_area` (`wiring_rows` pins the pointer).
    cut_face_area: fn(
        &Body<T>,
        &Surface<T>,
        &[FlatLoop<T>],
        Band,
        (&FaceArea, &[usize]),
        Option<Point3<Interval>>,
    ) -> Result<FaceArea, PropsError>,
    /// One closed-form face's flux about a centre and its area,
    /// re-derived in interval arithmetic over its stored geometry —
    /// `quad_lane::closed_form` (`wiring_rows` pins the pointer). The
    /// closed forms run at the walk's scalar, where an `f64` sum rounds
    /// with no pad to say so; this is the enclosure a decision about a
    /// rounding-scale sign reads instead at a scalar that rounds
    /// ([`rederive`]), of every closed-form face.
    closed_form: ClosedFormAt<T>,
    /// A value of the walk's scalar as the interval holding it —
    /// `Interval::from_certified` (`wiring_rows` pins the pointer).
    lift: fn(T) -> Interval,
    /// A loop edge at the walk's scalar read as each number's bracket, by
    /// one read of the whole record
    /// ([`geom_core::scalar_map::Reads::read_brackets`]), a spiric's ring
    /// read with it — `quad_lane::certified_edge` (`wiring_rows` pins the
    /// pointer).
    lift_edge: fn(&LoopEdge<T>) -> LoopEdge<Interval>,
    /// A surface at the walk's scalar read the same way —
    /// `quad_lane::certified_surface` (`wiring_rows` pins the pointer).
    lift_surface: fn(&Surface<T>) -> Surface<Interval>,
    /// A traversed carrier and its span read the same way, by one read of
    /// the pair — `quad_lane::certified_traversed` (`wiring_rows` pins the
    /// pointer).
    lift_traversed: fn(&geom::Curve3<T>, (T, T)) -> (geom::Curve3<Interval>, (Interval, Interval)),
    /// The side a cylinder or sphere face's loops encode where no
    /// closed form reads them, and the face as it was entered to read it
    /// — `quad_lane::material_sign` (`wiring_rows` pins the pointer).
    material_sign: fn(&Body<T>, &Surface<T>, &[FlatLoop<T>], &[Point3<T>], Band) -> SideRead<T>,
    /// The cover census of a seam region by its members' areas, and those that
    /// were entered to read it — `quad_lane::region_cover` (`wiring_rows`
    /// pins the pointer).
    region_cover:
        fn(&Body<T>, &Surface<T>, &[(FaceKey, bool)], &dyn Fn() -> bool, Band) -> RegionCover<T>,
    /// The certified flux/area enclosures of a face `material_sign`
    /// entered, about a centre — `quad_lane::entered_face_rounds`
    /// (`wiring_rows` pins the pointer).
    entered_face_rounds: fn(
        &EnteredFace<T>,
        geom_brep::FaceSense,
        Band,
        RoundWindow,
        Point3<Interval>,
        Option<f64>,
    ) -> Result<LaneRun, PropsError>,
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: QuadLane::certified, the
// certification right the lane value stands for
impl<T: geom_core::Certifies + geom_core::CertifiedBounds> QuadLane<T> {
    /// The certified quadrature — the whole inventory of this door, and
    /// the only constructor there is. Its body is
    /// `quad_lane::cut_face_rounds`, entered by the number walk over
    /// the whole schedule and by [`walk_set`] one round window at a
    /// time, so [`mass_properties`] at a certifying scalar and the
    /// certified validator are one quadrature entered at two levels
    /// rather than two quadratures.
    #[must_use]
    pub const fn certified() -> Self {
        Self {
            cut_face_rounds: quad_lane::cut_face_rounds::<T>,
            cut_face_cells: quad_lane::cut_face_cells::<T>,
            cut_face_area: quad_lane::cut_face_area::<T>,
            closed_form: quad_lane::closed_form::<T>,
            lift: Interval::from_certified::<T>,
            lift_edge: quad_lane::certified_edge::<T>,
            lift_surface: quad_lane::certified_surface::<T>,
            lift_traversed: quad_lane::certified_traversed::<T>,
            material_sign: quad_lane::material_sign::<T>,
            region_cover: quad_lane::region_cover::<T>,
            entered_face_rounds: quad_lane::entered_face_rounds::<T>,
        }
    }
}

impl<T: geom_core::Certifies> QuadLane<T> {
    /// A value of the walk's scalar as the interval holding it.
    pub(crate) fn lift(self, x: T) -> Interval {
        (self.lift)(x)
    }

    /// A loop edge of the walk's scalar as the interval edge holding it.
    pub(crate) fn lift_edge(self, e: &LoopEdge<T>) -> LoopEdge<Interval> {
        (self.lift_edge)(e)
    }

    /// A surface of the walk's scalar as the interval surface holding it.
    pub(crate) fn lift_surface(self, surface: &Surface<T>) -> Surface<Interval> {
        (self.lift_surface)(surface)
    }

    /// A traversed carrier and its span of the walk's scalar as the
    /// interval pair holding them.
    pub(crate) fn lift_traversed(
        self,
        carrier: &geom::Curve3<T>,
        span: (T, T),
    ) -> (geom::Curve3<Interval>, (Interval, Interval)) {
        (self.lift_traversed)(carrier, span)
    }
}

/// **A [`QuadLane`] as a pass that runs at every scalar holds it**: the
/// lane at a scalar that certifies, [`geom_core::NoLane`] (no values)
/// at one that does not (`geom-core` README, DL5.3). Sealed: those two
/// are its only implementors ([`ShellDoorOf`] and [`crate::RegionLaneOf`]
/// carry the seal's pin; this trait's entries name types no other crate
/// can spell, so no doctest can write its methods out).
///
/// Each method is the entry to a routine declared over
/// [`geom_core::Certifies`], which takes the lane itself: what runs
/// with a lane in hand is not a function at a dual.
#[allow(clippy::too_many_arguments, private_interfaces)]
pub trait QuadLaneOf<T: Decide>: crate::lane_seal::Sealed + Copy + Send + Sync {
    /// The lane's certified enclosures of one curved-cut face
    /// (`quad_lane::cut_face_rounds`).
    fn cut_face_rounds(
        self,
        body: &Body<T>,
        surface: &Surface<T>,
        same_sense: geom_brep::FaceSense,
        loops: &[FlatLoop<T>],
        band: Band,
        tol: Tol,
        window: RoundWindow,
        held: Option<HeldFace>,
        about: Option<Point3<Interval>>,
        height: Option<f64>,
    ) -> Result<LaneRun, PropsError>;

    /// The same face's knot-span cells at `rounds`, where it is on the
    /// rectangle lane (`quad_lane::cut_face_cells`); `None` for a face its
    /// lane reads whole.
    fn cut_face_cells(
        self,
        body: &Body<T>,
        surface: &Surface<T>,
        same_sense: geom_brep::FaceSense,
        loops: &[FlatLoop<T>],
        band: Band,
        tol: Tol,
        rounds: CellRounds<'_>,
        about: Option<Point3<Interval>>,
    ) -> Result<Option<CellsRun>, PropsError>;

    /// The same face's area read finer (`quad_lane::cut_face_area`).
    fn cut_face_area(
        self,
        body: &Body<T>,
        surface: &Surface<T>,
        loops: &[FlatLoop<T>],
        band: Band,
        held: (&FaceArea, &[usize]),
        about: Option<Point3<Interval>>,
    ) -> Result<FaceArea, PropsError>;

    /// [`rederive`].
    fn rederive(
        self,
        body: &Body<T>,
        band: Band,
        tol: Tol,
        runs: &[FaceRun<T>],
        tight: bool,
    ) -> Result<Rederived, MassPropsError>;

    /// [`boundary_change`].
    fn boundary_change(
        self,
        body: &Body<T>,
        band: Band,
        within: Length,
        runs: &[FaceRun<T>],
    ) -> Result<BoundaryChange, MassPropsError>;

    /// [`region_carries`].
    fn region_carries(
        self,
        body: &Body<T>,
        c: Point3<T>,
        quadrature: Vec<Vec<FaceKey>>,
        held: &std::collections::BTreeSet<FaceKey>,
        band: Band,
    ) -> Vec<RegionCarry<T>>;

    /// A value of the walk's scalar as the interval holding it
    /// (`Interval::from_certified`).
    fn lift(self, x: T) -> Interval;
    /// The side a cylinder or sphere face's loops encode where no closed
    /// form reads them, and the face as it was entered to read it
    /// (`quad_lane::material_sign`).
    fn material_sign(
        self,
        body: &Body<T>,
        surface: &Surface<T>,
        loops: &[FlatLoop<T>],
        held: &[Point3<T>],
        band: Band,
    ) -> SideRead<T>;
    /// The cover census of a seam region by the areas of `members`, each a
    /// face and its sense bit (`quad_lane::region_cover`).
    fn region_cover(
        self,
        body: &Body<T>,
        surface: &Surface<T>,
        members: &[(FaceKey, bool)],
        rim_closes: &dyn Fn() -> bool,
        band: Band,
    ) -> RegionCover<T>;
    /// [`Self::cut_face_rounds`] of a face [`Self::material_sign`]
    /// entered (`quad_lane::entered_face_rounds`).
    fn entered_face_rounds(
        self,
        face: &EnteredFace<T>,
        same_sense: geom_brep::FaceSense,
        band: Band,
        window: RoundWindow,
        about: Point3<Interval>,
        height: Option<f64>,
    ) -> Result<LaneRun, PropsError>;
    /// `crate::loop_winding::turn::EnclosedSum::of`.
    fn enclosed_sum(
        self,
        sides: &[crate::loop_winding::turn::Side<'_, T>],
        normal: geom_core::Vec3<T>,
    ) -> Result<crate::loop_winding::turn::EnclosedSum, crate::loop_winding::Unwound>;
}

#[allow(clippy::too_many_arguments, private_interfaces)]
impl<T: geom_core::Certifies> QuadLaneOf<T> for QuadLane<T> {
    fn cut_face_rounds(
        self,
        body: &Body<T>,
        surface: &Surface<T>,
        same_sense: geom_brep::FaceSense,
        loops: &[FlatLoop<T>],
        band: Band,
        tol: Tol,
        window: RoundWindow,
        held: Option<HeldFace>,
        about: Option<Point3<Interval>>,
        height: Option<f64>,
    ) -> Result<LaneRun, PropsError> {
        (self.cut_face_rounds)(
            body, surface, same_sense, loops, band, tol, window, held, about, height,
        )
    }

    fn cut_face_cells(
        self,
        body: &Body<T>,
        surface: &Surface<T>,
        same_sense: geom_brep::FaceSense,
        loops: &[FlatLoop<T>],
        band: Band,
        tol: Tol,
        rounds: CellRounds<'_>,
        about: Option<Point3<Interval>>,
    ) -> Result<Option<CellsRun>, PropsError> {
        (self.cut_face_cells)(body, surface, same_sense, loops, band, tol, rounds, about)
    }

    fn cut_face_area(
        self,
        body: &Body<T>,
        surface: &Surface<T>,
        loops: &[FlatLoop<T>],
        band: Band,
        held: (&FaceArea, &[usize]),
        about: Option<Point3<Interval>>,
    ) -> Result<FaceArea, PropsError> {
        (self.cut_face_area)(body, surface, loops, band, held, about)
    }

    fn rederive(
        self,
        body: &Body<T>,
        band: Band,
        tol: Tol,
        runs: &[FaceRun<T>],
        tight: bool,
    ) -> Result<Rederived, MassPropsError> {
        rederive(body, band, tol, self, runs, tight)
    }

    fn boundary_change(
        self,
        body: &Body<T>,
        band: Band,
        within: Length,
        runs: &[FaceRun<T>],
    ) -> Result<BoundaryChange, MassPropsError> {
        boundary_change(body, band, within, self, runs)
    }

    fn region_carries(
        self,
        body: &Body<T>,
        c: Point3<T>,
        quadrature: Vec<Vec<FaceKey>>,
        held: &std::collections::BTreeSet<FaceKey>,
        band: Band,
    ) -> Vec<RegionCarry<T>> {
        region_carries(body, c, quadrature, held, band, self)
    }

    fn lift(self, x: T) -> Interval {
        QuadLane::lift(self, x)
    }
    fn material_sign(
        self,
        body: &Body<T>,
        surface: &Surface<T>,
        loops: &[FlatLoop<T>],
        held: &[Point3<T>],
        band: Band,
    ) -> SideRead<T> {
        (self.material_sign)(body, surface, loops, held, band)
    }
    fn region_cover(
        self,
        body: &Body<T>,
        surface: &Surface<T>,
        members: &[(FaceKey, bool)],
        rim_closes: &dyn Fn() -> bool,
        band: Band,
    ) -> RegionCover<T> {
        (self.region_cover)(body, surface, members, rim_closes, band)
    }
    fn entered_face_rounds(
        self,
        face: &EnteredFace<T>,
        same_sense: geom_brep::FaceSense,
        band: Band,
        window: RoundWindow,
        about: Point3<Interval>,
        height: Option<f64>,
    ) -> Result<LaneRun, PropsError> {
        (self.entered_face_rounds)(face, same_sense, band, window, about, height)
    }
    fn enclosed_sum(
        self,
        sides: &[crate::loop_winding::turn::Side<'_, T>],
        normal: geom_core::Vec3<T>,
    ) -> Result<crate::loop_winding::turn::EnclosedSum, crate::loop_winding::Unwound> {
        crate::loop_winding::turn::EnclosedSum::of(self, sides, normal)
    }
}

#[allow(clippy::too_many_arguments, private_interfaces)]
impl<T: Decide> QuadLaneOf<T> for geom_core::NoLane {
    fn cut_face_rounds(
        self,
        _body: &Body<T>,
        _surface: &Surface<T>,
        _same_sense: geom_brep::FaceSense,
        _loops: &[FlatLoop<T>],
        _band: Band,
        _tol: Tol,
        _window: RoundWindow,
        _held: Option<HeldFace>,
        _about: Option<Point3<Interval>>,
        _height: Option<f64>,
    ) -> Result<LaneRun, PropsError> {
        match self {}
    }

    fn cut_face_cells(
        self,
        _body: &Body<T>,
        _surface: &Surface<T>,
        _same_sense: geom_brep::FaceSense,
        _loops: &[FlatLoop<T>],
        _band: Band,
        _tol: Tol,
        _rounds: CellRounds<'_>,
        _about: Option<Point3<Interval>>,
    ) -> Result<Option<CellsRun>, PropsError> {
        match self {}
    }

    fn cut_face_area(
        self,
        _body: &Body<T>,
        _surface: &Surface<T>,
        _loops: &[FlatLoop<T>],
        _band: Band,
        _held: (&FaceArea, &[usize]),
        _about: Option<Point3<Interval>>,
    ) -> Result<FaceArea, PropsError> {
        match self {}
    }

    fn rederive(
        self,
        _body: &Body<T>,
        _band: Band,
        _tol: Tol,
        _runs: &[FaceRun<T>],
        _tight: bool,
    ) -> Result<Rederived, MassPropsError> {
        match self {}
    }

    fn boundary_change(
        self,
        _body: &Body<T>,
        _band: Band,
        _within: Length,
        _runs: &[FaceRun<T>],
    ) -> Result<BoundaryChange, MassPropsError> {
        match self {}
    }

    fn region_carries(
        self,
        _body: &Body<T>,
        _c: Point3<T>,
        _quadrature: Vec<Vec<FaceKey>>,
        _held: &std::collections::BTreeSet<FaceKey>,
        _band: Band,
    ) -> Vec<RegionCarry<T>> {
        match self {}
    }

    fn lift(self, _x: T) -> Interval {
        match self {}
    }
    fn material_sign(
        self,
        _body: &Body<T>,
        _surface: &Surface<T>,
        _loops: &[FlatLoop<T>],
        _held: &[Point3<T>],
        _band: Band,
    ) -> SideRead<T> {
        match self {}
    }
    fn region_cover(
        self,
        _body: &Body<T>,
        _surface: &Surface<T>,
        _members: &[(FaceKey, bool)],
        _rim_closes: &dyn Fn() -> bool,
        _band: Band,
    ) -> RegionCover<T> {
        match self {}
    }
    fn entered_face_rounds(
        self,
        _face: &EnteredFace<T>,
        _same_sense: geom_brep::FaceSense,
        _band: Band,
        _window: RoundWindow,
        _about: Point3<Interval>,
        _height: Option<f64>,
    ) -> Result<LaneRun, PropsError> {
        match self {}
    }
    fn enclosed_sum(
        self,
        _sides: &[crate::loop_winding::turn::Side<'_, T>],
        _normal: geom_core::Vec3<T>,
    ) -> Result<crate::loop_winding::turn::EnclosedSum, crate::loop_winding::Unwound> {
        match self {}
    }
}

/// **The shell's op door**, as a value the passes take rather than a
/// trait a scalar implements.
///
/// [`crate::shell_open`] validates what it built — its last act is the
/// certified at-rest validator, whose `+V` invariant is a certified
/// claim — so the call is formed only at a scalar with certification
/// rights. Holding one of these IS that statement about the scalar it
/// is parameterised by, and the one constructor
/// ([`ShellDoor::certified`]) is the only way to make one.
///
/// The shape is [`QuadLane`]'s, for [`QuadLane`]'s reason: the door is
/// injected, so the layers above it — the verb seat and the document
/// lowering — stay generic over every evaluation scalar and refuse
/// typed where the seam answers [`None`]. The seam that answers it is
/// [`AtRestPolicy::shell_door`], the per-scalar policy home.
///
/// A scalar that does not certify has no such type ([`QuadLane`]'s
/// paragraph), and holds [`AtRestPolicy::ShellDoor`] with no values:
///
/// ```compile_fail,E0277
/// use geom_core::Dual64;
/// use topo::ShellDoor;
/// let _ = ShellDoor::<Dual64>::certified();
/// ```
#[allow(clippy::type_complexity)]
pub struct ShellDoor<T: geom_core::Certifies + AtRestPolicy> {
    /// [`ShellDoor::open`]'s body — `crate::shell_open`, and nothing
    /// else can be written here (`wiring_rows` pins the pointer).
    open: fn(
        &T::Finished,
        T,
        Option<&Opening>,
        Tol,
        WorkAllowance,
    ) -> Result<Shelled<T>, ShellError<T>>,
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: ShellDoor's constructor,
// QuadLane::certified's header for the same reason; reads no bracket
impl<T: CertifiedPolicy + geom_core::CertifiedBounds> ShellDoor<T> {
    /// The certified hollowing door — the whole inventory of this
    /// door, and the only constructor there is. Its body is
    /// [`crate::shell_open`]'s, so the sealed hollow ([`crate::shell()`],
    /// no opening) is reached through the same door.
    #[must_use]
    pub const fn certified() -> Self {
        Self {
            open: crate::shell::shell_open_at::<T>,
        }
    }
}

impl<T: geom_core::Certifies + AtRestPolicy> Clone for ShellDoor<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: geom_core::Certifies + AtRestPolicy> Copy for ShellDoor<T> {}

/// **A [`ShellDoor`] as a pass that runs at every scalar holds it**: the
/// door at a scalar that certifies, [`geom_core::NoLane`] (no values)
/// at one that does not (`geom-core` README, DL5.3). Sealed: the lane and
/// `NoLane` are its only implementors, so a pass that holds one holds
/// the value of the lane's one constructor or nothing. In the block
/// below every method is written out, so the seal is what refuses it:
///
/// ```compile_fail,E0277
/// use geom_core::{Tol, WorkAllowance};
/// use topo::{AtRestBody, Opening, ShellError, Shelled};
/// #[derive(Clone, Copy)]
/// struct Mine;
/// impl topo::ShellDoorOf<f64> for Mine {
///     fn open(
///         self,
///         _body: &AtRestBody<f64>,
///         _thickness: f64,
///         _opening: Option<&Opening>,
///         _tol: Tol,
///         _allowance: WorkAllowance,
///     ) -> Result<Shelled<f64>, ShellError<f64>> {
///         unimplemented!()
///     }
/// }
/// ```
pub trait ShellDoorOf<T: AtRestPolicy>: crate::lane_seal::Sealed + Copy + Send + Sync {
    /// [`ShellDoor::open`].
    ///
    /// # Errors
    ///
    /// The door's own.
    fn open(
        self,
        body: &T::Finished,
        thickness: T,
        opening: Option<&Opening>,
        tol: Tol,
        allowance: WorkAllowance,
    ) -> Result<Shelled<T>, ShellError<T>>;
}

impl<T: geom_core::Certifies + AtRestPolicy> ShellDoorOf<T> for ShellDoor<T> {
    fn open(
        self,
        body: &T::Finished,
        thickness: T,
        opening: Option<&Opening>,
        tol: Tol,
        allowance: WorkAllowance,
    ) -> Result<Shelled<T>, ShellError<T>> {
        (self.open)(body, thickness, opening, tol, allowance)
    }
}

impl<T: AtRestPolicy> ShellDoorOf<T> for geom_core::NoLane {
    fn open(
        self,
        _body: &T::Finished,
        _thickness: T,
        _opening: Option<&Opening>,
        _tol: Tol,
        _allowance: WorkAllowance,
    ) -> Result<Shelled<T>, ShellError<T>> {
        match self {}
    }
}

// SHELL-TOLERANCE-CHAIN END.

/// **The draft's op door**, as a value: [`ShellDoor`]'s shape for its
/// reason. [`crate::draft_faces`] finishes what it built and asks the
/// certified clearance verdict, so the call is formed only at a scalar
/// with certification rights, and [`DraftDoor::certified`] is the only
/// way to hold it. The seam that answers it is
/// [`AtRestPolicy::draft_door`].
///
/// ```compile_fail,E0277
/// use geom_core::Dual64;
/// use topo::DraftDoor;
/// let _ = DraftDoor::<Dual64>::certified();
/// ```
#[allow(clippy::type_complexity)]
pub struct DraftDoor<T: geom_core::Certifies + AtRestPolicy> {
    /// [`DraftDoorOf::draft`]'s body: `crate::draft_faces`, and nothing
    /// else can be written here (`wiring_rows` pins the pointer).
    draft: fn(&T::Finished, &[FaceKey], Draft<T>, Tol) -> Result<Drafted<T>, DraftError<T>>,
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: DraftDoor's constructor,
// QuadLane::certified's header for the same reason; reads no bracket
impl<T: CertifiedPolicy + geom_core::CertifiedBounds> DraftDoor<T> {
    /// The certified draft door, the only constructor there is. Its body
    /// is [`crate::draft_faces`].
    #[must_use]
    pub const fn certified() -> Self {
        Self {
            draft: crate::draft::draft_faces_at::<T>,
        }
    }
}

impl<T: geom_core::Certifies + AtRestPolicy> Clone for DraftDoor<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: geom_core::Certifies + AtRestPolicy> Copy for DraftDoor<T> {}

/// **A [`DraftDoor`] as a pass that runs at every scalar holds it**: the
/// door at a scalar that certifies, [`geom_core::NoLane`] (no values) at
/// one that does not. Sealed, as [`ShellDoorOf`] is.
pub trait DraftDoorOf<T: AtRestPolicy>: crate::lane_seal::Sealed + Copy + Send + Sync {
    /// [`crate::draft_faces`].
    ///
    /// # Errors
    ///
    /// The door's own.
    fn draft(
        self,
        body: &T::Finished,
        walls: &[FaceKey],
        spec: Draft<T>,
        tol: Tol,
    ) -> Result<Drafted<T>, DraftError<T>>;
}

impl<T: geom_core::Certifies + AtRestPolicy> DraftDoorOf<T> for DraftDoor<T> {
    fn draft(
        self,
        body: &T::Finished,
        walls: &[FaceKey],
        spec: Draft<T>,
        tol: Tol,
    ) -> Result<Drafted<T>, DraftError<T>> {
        (self.draft)(body, walls, spec, tol)
    }
}

impl<T: AtRestPolicy> DraftDoorOf<T> for geom_core::NoLane {
    fn draft(
        self,
        _body: &T::Finished,
        _walls: &[FaceKey],
        _spec: Draft<T>,
        _tol: Tol,
    ) -> Result<Drafted<T>, DraftError<T>> {
        match self {}
    }
}

/// **The release question's door**, as a value: [`ShellDoor`]'s shape.
/// [`crate::releases_along`] is asked at the certified lanes' bound, so the
/// call is formed only at a scalar with certification rights, and
/// [`ReleaseDoor::certified`] is the only way to hold it. The seam that
/// answers it is [`AtRestPolicy::release_door`].
///
/// ```compile_fail,E0277
/// use geom_core::Dual64;
/// use topo::ReleaseDoor;
/// let _ = ReleaseDoor::<Dual64>::certified();
/// ```
pub struct ReleaseDoor<T: geom_core::Certifies + AtRestPolicy> {
    /// [`ReleaseDoorOf::releases_along`]'s body: `crate::releases_along`,
    /// and nothing else can be written here (`wiring_rows` pins the
    /// pointer).
    release: fn(&T::Finished, geom_core::UnitVec3<T>, Band, Tol) -> crate::Release<T>,
}

// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing: ReleaseDoor's constructor,
// QuadLane::certified's header for the same reason; reads no bracket
impl<T: CertifiedPolicy + geom_core::CertifiedBounds> ReleaseDoor<T> {
    /// The certified release door, the only constructor there is. Its body
    /// is [`crate::releases_along`].
    #[must_use]
    pub const fn certified() -> Self {
        Self {
            release: crate::releases_along::<T::Finished>,
        }
    }
}

impl<T: geom_core::Certifies + AtRestPolicy> Clone for ReleaseDoor<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: geom_core::Certifies + AtRestPolicy> Copy for ReleaseDoor<T> {}

/// **A [`ReleaseDoor`] as a pass that runs at every scalar holds it**: the
/// door at a scalar that certifies, [`geom_core::NoLane`] (no values) at
/// one that does not. Sealed, as [`ShellDoorOf`] is.
pub trait ReleaseDoorOf<T: AtRestPolicy>: crate::lane_seal::Sealed + Copy + Send + Sync {
    /// [`crate::releases_along`].
    fn releases_along(
        self,
        body: &T::Finished,
        pull: geom_core::UnitVec3<T>,
        band: Band,
        tol: Tol,
    ) -> crate::Release<T>;
}

impl<T: geom_core::Certifies + AtRestPolicy> ReleaseDoorOf<T> for ReleaseDoor<T> {
    fn releases_along(
        self,
        body: &T::Finished,
        pull: geom_core::UnitVec3<T>,
        band: Band,
        tol: Tol,
    ) -> crate::Release<T> {
        (self.release)(body, pull, band, tol)
    }
}

impl<T: AtRestPolicy> ReleaseDoorOf<T> for geom_core::NoLane {
    fn releases_along(
        self,
        _body: &T::Finished,
        _pull: geom_core::UnitVec3<T>,
        _band: Band,
        _tol: Tol,
    ) -> crate::Release<T> {
        match self {}
    }
}

/// **The doors' WIRING** — the rows that say which free function
/// [`QuadLane::certified`], [`ShellDoor::certified`],
/// [`DraftDoor::certified`] and [`ReleaseDoor::certified`] hold, rather than
/// what they answered.
///
/// Why a wiring row compares pointers rather than outputs:
/// `certified_enclosure_impl_census`'s module doc.
///
/// Each door has one helper, instantiated once per certifying scalar.
/// `certified_enclosure_impl_census` counts those instantiations
/// against the `CertifiedEnclosure` impls in the tree, both directions,
/// and counts the tree's door values against its roster of helpers.
#[cfg(test)]
mod wiring_rows {
    use super::{AtRestPolicy, DraftDoor, QuadLane, ReleaseDoor, ShellDoor, quad_lane};

    /// `Ok(())` when the quadrature door holds
    /// `quad_lane::cut_face_rounds`, `quad_lane::cut_face_area`,
    /// `quad_lane::closed_form`,
    /// `quad_lane::material_sign`, `quad_lane::region_cover` and
    /// `quad_lane::entered_face_rounds`;
    /// otherwise the name of the field that moved.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
    fn holds_the_certified_quadrature<T: geom_core::Certifies + geom_core::CertifiedBounds>()
    -> Result<(), &'static str> {
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().cut_face_rounds,
            quad_lane::cut_face_rounds::<T> as fn(_, _, _, _, _, _, _, _, _, _) -> _,
        ) {
            return Err("cut_face_rounds is not `quad_lane::cut_face_rounds`");
        }
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().cut_face_cells,
            quad_lane::cut_face_cells::<T> as fn(_, _, _, _, _, _, _, _) -> _,
        ) {
            return Err("cut_face_cells is not `quad_lane::cut_face_cells`");
        }
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().cut_face_area,
            quad_lane::cut_face_area::<T> as fn(_, _, _, _, _, _) -> _,
        ) {
            return Err("cut_face_area is not `quad_lane::cut_face_area`");
        }
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().closed_form,
            quad_lane::closed_form::<T> as fn(_, _, _, _, _, _, _) -> _,
        ) {
            return Err("closed_form is not `quad_lane::closed_form`");
        }
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().lift,
            geom_core::interval::Interval::from_certified::<T> as fn(_) -> _,
        ) {
            return Err("lift is not `Interval::from_certified`");
        }
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().lift_edge,
            quad_lane::certified_edge::<T> as fn(_) -> _,
        ) {
            return Err("lift_edge is not `quad_lane::certified_edge`");
        }
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().lift_surface,
            quad_lane::certified_surface::<T> as fn(_) -> _,
        ) {
            return Err("lift_surface is not `quad_lane::certified_surface`");
        }
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().lift_traversed,
            quad_lane::certified_traversed::<T> as fn(_, _) -> _,
        ) {
            return Err("lift_traversed is not `quad_lane::certified_traversed`");
        }
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().material_sign,
            quad_lane::material_sign::<T> as fn(_, _, _, _, _) -> _,
        ) {
            return Err("material_sign is not `quad_lane::material_sign`");
        }
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().region_cover,
            quad_lane::region_cover::<T> as fn(_, _, _, _, _) -> _,
        ) {
            return Err("region_cover is not `quad_lane::region_cover`");
        }
        if !std::ptr::fn_addr_eq(
            QuadLane::<T>::certified().entered_face_rounds,
            quad_lane::entered_face_rounds::<T> as fn(_, _, _, _, _, _) -> _,
        ) {
            return Err("entered_face_rounds is not `quad_lane::entered_face_rounds`");
        }
        Ok(())
    }

    /// `Ok(())` when the shell door holds `shell_open`; otherwise the
    /// name of the field that moved.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
    fn holds_the_certified_shell_door<
        T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
    >() -> Result<(), &'static str> {
        if !std::ptr::fn_addr_eq(
            ShellDoor::<T>::certified().open,
            crate::shell::shell_open_at::<T> as fn(_, _, _, _, _) -> _,
        ) {
            return Err("open is not `shell_open`");
        }
        Ok(())
    }

    /// `Ok(())` when the draft door holds `draft_faces`; otherwise the
    /// name of the field that moved.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
    fn holds_the_certified_draft_door<
        T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
    >() -> Result<(), &'static str> {
        if !std::ptr::fn_addr_eq(
            DraftDoor::<T>::certified().draft,
            crate::draft::draft_faces_at::<T> as fn(_, _, _, _) -> _,
        ) {
            return Err("draft is not `draft_faces`");
        }
        Ok(())
    }

    /// `Ok(())` when the release door holds `releases_along`; otherwise the
    /// name of the field that moved.
    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
    fn holds_the_certified_release_door<
        T: crate::props::CertifiedPolicy + geom_core::CertifiedBounds,
    >() -> Result<(), &'static str> {
        if !std::ptr::fn_addr_eq(
            ReleaseDoor::<T>::certified().release,
            crate::releases_along::<T::Finished> as fn(_, _, _, _) -> _,
        ) {
            return Err("release is not `releases_along`");
        }
        Ok(())
    }

    /// Each certifying scalar's region lane is the certified doors
    /// ([`crate::RegionLane::certified`]); a dual's is absent
    /// (`dual_gate_is_absent_not_a_verdict`).
    #[test]
    fn every_certifying_scalar_is_wired_to_the_certified_region_lane() {
        assert!(
            <f64 as AtRestPolicy>::region_lane().is_some_and(|l| l.is_certified()),
            "f64"
        );
        assert!(
            <geom_core::Sym<f64> as AtRestPolicy>::region_lane().is_some_and(|l| l.is_certified()),
            "Sym<f64>"
        );
        assert!(
            <geom_core::interval::Interval as AtRestPolicy>::region_lane()
                .is_some_and(|l| l.is_certified()),
            "Interval"
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_certified_region_lane() {
        assert!(
            <geom_core::Probe as AtRestPolicy>::region_lane().is_some_and(|l| l.is_certified()),
            "Probe"
        );
    }

    #[test]
    fn f64_is_wired_to_the_certified_quadrature() {
        assert_eq!(
            holds_the_certified_quadrature::<f64>(),
            Ok(()),
            "`QuadLane::<f64>::certified()` holds something other than `quad_lane::cut_face_rounds`"
        );
    }

    /// The symbolic tier holds the base scalar's lane: the same
    /// pointer, instantiated at `Sym<f64>`.
    #[test]
    fn sym_over_f64_is_wired_to_the_certified_quadrature() {
        assert_eq!(
            holds_the_certified_quadrature::<geom_core::Sym<f64>>(),
            Ok(()),
            "`QuadLane::<Sym<f64>>::certified()` holds something other than `quad_lane::cut_face_rounds`"
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_certified_quadrature() {
        assert_eq!(
            holds_the_certified_quadrature::<geom_core::Probe>(),
            Ok(()),
            "`QuadLane::<Probe>::certified()` holds something other than `quad_lane::cut_face_rounds`"
        );
    }

    #[test]
    fn interval_is_wired_to_the_certified_quadrature() {
        assert_eq!(
            holds_the_certified_quadrature::<geom_core::interval::Interval>(),
            Ok(()),
            "`QuadLane::<Interval>::certified()` holds something other than `quad_lane::cut_face_rounds`"
        );
    }

    #[test]
    fn f64_is_wired_to_the_certified_shell_door() {
        assert_eq!(
            holds_the_certified_shell_door::<f64>(),
            Ok(()),
            "`ShellDoor::<f64>::certified()` holds something other than `shell_open`"
        );
    }

    /// The symbolic tier holds the base scalar's door: the same
    /// pointer, instantiated at `Sym<f64>`.
    #[test]
    fn sym_over_f64_is_wired_to_the_certified_shell_door() {
        assert_eq!(
            holds_the_certified_shell_door::<geom_core::Sym<f64>>(),
            Ok(()),
            "`ShellDoor::<Sym<f64>>::certified()` holds something other than `shell_open`"
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_certified_shell_door() {
        assert_eq!(
            holds_the_certified_shell_door::<geom_core::Probe>(),
            Ok(()),
            "`ShellDoor::<Probe>::certified()` holds something other than `shell_open`"
        );
    }

    #[test]
    fn interval_is_wired_to_the_certified_shell_door() {
        assert_eq!(
            holds_the_certified_shell_door::<geom_core::interval::Interval>(),
            Ok(()),
            "`ShellDoor::<Interval>::certified()` holds something other than `shell_open`"
        );
    }

    #[test]
    fn f64_is_wired_to_the_certified_draft_door() {
        assert_eq!(holds_the_certified_draft_door::<f64>(), Ok(()));
    }

    #[test]
    fn sym_over_f64_is_wired_to_the_certified_draft_door() {
        assert_eq!(
            holds_the_certified_draft_door::<geom_core::Sym<f64>>(),
            Ok(())
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_certified_draft_door() {
        assert_eq!(holds_the_certified_draft_door::<geom_core::Probe>(), Ok(()));
    }

    #[test]
    fn interval_is_wired_to_the_certified_draft_door() {
        assert_eq!(
            holds_the_certified_draft_door::<geom_core::interval::Interval>(),
            Ok(())
        );
    }

    #[test]
    fn f64_is_wired_to_the_certified_release_door() {
        assert_eq!(holds_the_certified_release_door::<f64>(), Ok(()));
    }

    #[test]
    fn sym_over_f64_is_wired_to_the_certified_release_door() {
        assert_eq!(
            holds_the_certified_release_door::<geom_core::Sym<f64>>(),
            Ok(())
        );
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_is_wired_to_the_certified_release_door() {
        assert_eq!(
            holds_the_certified_release_door::<geom_core::Probe>(),
            Ok(())
        );
    }

    #[test]
    fn interval_is_wired_to_the_certified_release_door() {
        assert_eq!(
            holds_the_certified_release_door::<geom_core::interval::Interval>(),
            Ok(())
        );
    }
}

/// The **scalar policy for the certified at-rest gates**
/// (`docs/DUAL-DESIGN.md` DL3): whether an evaluation-service
/// consumer of [`crate::validate_geometric`] /
/// [`crate::validate_pseudomanifold`] runs them at this scalar.
///
/// Certified validation is an act of certification — its tier-3
/// battery re-derives surface certificates
/// ([`geom_brep::OffsetFitLane::recertify`]), encloses volume flux
/// through the quadrature lane, and certifies the contact census —
/// so it belongs to the scalars with certification rights (`f64`,
/// the telemetry probe, the interval scalar, and the symbolic tier
/// over any of them), whose impls here
/// delegate to the validation doors verbatim. A
/// [`Dual`](geom_core::Dual) certifies nothing (DL1) and no body at a
/// dual is finished: its finish copies the body's base values out as a
/// body at the base scalar and runs the base scalar's own gates on that
/// copy, and its finished type is the pair ([`crate::OverBase`]), the
/// base's finished body beside the dual body it was copied from. Every
/// verdict a reader takes is the base's.
///
/// This is a compile-time, per-scalar policy — never a runtime flag,
/// and never a swallowed per-face error. The validation
/// doors themselves keep their meaning at every scalar their own
/// bounds admit; this trait only decides which scalars'
/// evaluation-service gates consult them.
///
/// The trait also carries the INJECTED DOORS whose presence is a
/// per-scalar fact, for the same reason it carries the gates: it is
/// the per-scalar policy home. [`AtRestPolicy::offset_fit_lane`] is
/// the offset fit's, [`AtRestPolicy::screw_lane`] is a screw wall's
/// certificate's, [`AtRestPolicy::fitted_lane`] is the fitted
/// pcurve derivations', [`AtRestPolicy::spline_foot`] is the spline
/// re-anchor's, [`AtRestPolicy::section_lane`] and
/// [`AtRestPolicy::ssi_lane`] are the two marches', [`AtRestPolicy::shell_door`]
/// is the hollowing verb's, [`AtRestPolicy::draft_door`] the draft's,
/// [`AtRestPolicy::release_door`] the release question's,
/// [`AtRestPolicy::quad_lane`] the
/// quadrature's, [`AtRestPolicy::region_lane`] the chart-region
/// doors', and [`AtRestPolicy::clearance_lane`] the clearance engine's;
/// each answers `None` for its own reason — a derivation written at
/// some scalars, certification rights (DL1), or a value only an
/// enclosure can hold — and the doc on each method says which. The edge door is not one of them: it is
/// one door at every scalar ([`geom_brep::EdgeCurve::attach`]), whose
/// checks the scalar runs or not through its certify bridge, and the
/// scalar names what its edges carry ([`geom_core::Real::Carries`]).
/// What a reader gets from the
/// one trait is every per-scalar answer the at-rest machinery needs,
/// in one place, rather than a lane trait apiece; the scalar's name,
/// which the refusals those `None`s produce carry, is not one of them
/// but the scalar's own ([`geom_core::Real::NAME`]).
///
/// [`geom_core::Bounds`] deliberately does not ride along: a name that
/// hands out a bracket door is a bound the `Bounds` scope rule's gate
/// cannot read at its use sites, so every door that reads a bracket
/// spells `Bounds` where the reader can see it.
///
/// The lanes geom-brep reads off the scalar ride along as a supertrait
/// ([`geom_brep::ScalarLanes`]): the within-band reader the pose's `Lies`
/// comes from, at the scalar's value channel. So does the storing door
/// ([`geom_brep::curve_face::StoresCrossing`]): how the scalar stores a
/// searched crossing it splits at.
pub trait AtRestPolicy:
    Decide + geom_brep::ScalarLanes + geom_brep::curve_face::StoresCrossing
{
    /// What this scalar holds [`AtRestPolicy::offset_fit_lane`]'s lane as: the
    /// lane where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type OffsetFitLane: geom_brep::OffsetFitLaneOf<Self>;

    /// **This scalar's offset-fit door, or `None` where the fit is not
    /// derived here** — the ONE seam the `Some` comes from, read by
    /// check 1's tier-3 battery, the offset mint
    /// ([`crate::replace_face_offset`]) and the transform's surface
    /// map ([`crate::transform_rigid`]).
    ///
    /// `None` is a statement about the DERIVATION and never about
    /// which values may arrive: an `ApproxSurface<T>` is representable
    /// at every scalar, so a face carrying one does reach those passes
    /// at a scalar with no door, and each refuses typed rather than
    /// passing. That makes it a different fact from
    /// [`AtRestPolicy::Finished`] below, which is about certification
    /// rights (DL1).
    ///
    /// It is a per-scalar seam and not a lane trait of its own
    /// (H5's ratified ruling 3, PR 2701, which keeps this trait
    /// as the per-scalar policy that cut leaves standing): the door
    /// itself is a value the passes take as a parameter, and this is
    /// the one place each scalar's answer is written. The same holds
    /// of every door beside it: many doors, one policy. No door is a
    /// trait a scalar implements; each door's value is held through a
    /// sealed `…Of` trait whose implementors are the door and
    /// [`geom_core::NoLane`], except the anchor's place
    /// ([`AtRestPolicy::anchor_place`]), whose type is well-formed at
    /// every scalar and is held as itself: only its constructor is
    /// bounded, so at a dual it has no value.
    fn offset_fit_lane() -> Option<Self::OffsetFitLane>;

    /// **This scalar's door that certifies a screw's wall**
    /// ([`geom_brep::ScrewLane`]), or `None` at a dual, which certifies
    /// nothing (DL1): read by check 1 and by a copy-out's earning.
    fn screw_lane() -> Option<geom_brep::ScrewLane<Self>>;

    /// What this scalar holds [`AtRestPolicy::fitted_lane`]'s lane as: the
    /// lane where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type FittedLane: geom_brep::FittedLaneOf<Self>;

    /// **This scalar's fitted-pcurve door** (a dual's holder has no
    /// values, so `None` is the only answer its type has) — the ONE seam the `Some` comes from, read by every
    /// consumer: the pcurve mint ([`crate::mint_pcurves`]: its general
    /// image, fitted and admitted by the lane's one call, its chart-foot
    /// rim arms and its stated images' door)
    /// and the row carry ([`geom_brep::PcurveCache::restated`]). The
    /// tier-3 pcurve pass ([`crate::pcurves::validate_pcurves`]) reads
    /// it for the rows it derives on a face that is missing some
    /// (`derive_face`), and no longer for a stored row: that
    /// re-certification is a certify half naming the door itself
    /// ([`geom_brep::RowAtRest`]).
    ///
    /// `None` is certification rights (DL1), the same fact as
    /// [`AtRestPolicy::shell_door`]'s: a fitted (rung-3) pcurve's
    /// between-samples obligation is a C2 certificate reached through
    /// certification arithmetic, exactly as the quadrature's flux
    /// enclosures are, and [`geom_brep::FittedLane`]'s one constructor
    /// is bounded on [`geom_core::CertifiedBounds`]. A consumer holding
    /// `None` refuses typed with
    /// [`geom_brep::PcurveCertifyError::FittedLaneUnsupported`] — or,
    /// at the mint's rim arms, keeps the refusal the arm already had,
    /// since no foot is measured.
    fn fitted_lane() -> Option<Self::FittedLane>;

    /// What this scalar holds [`AtRestPolicy::spline_foot`]'s lane as: the
    /// lane where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type SplineFoot: geom_brep::SplineFootOf<Self>;

    /// **This scalar's spline foot, or `None` where it is not derived
    /// here** — the offset door's re-anchor of a spline-carried edge
    /// ([`crate::replace_face_offset`], through
    /// [`geom_brep::SplineFoot::carrier_foot`]). Newton's foot is written
    /// at the certified-bracket scalars
    /// ([`geom::NurbsCurve3::project_from_seed`]'s bound), so an offset
    /// whose edge needs it refuses at any other scalar by name
    /// ([`crate::ReplaceFaceError::NurbsLaneUnsupported`]).
    fn spline_foot() -> Option<Self::SplineFoot>;

    /// **An analytic span's meetings with a spline chart at this
    /// scalar, or `None` where it is not derived here** — the boolean's
    /// spline-face lane ([`geom_brep::NurbsLane::chart_meetings`], the
    /// curve × face table's spline-face arm), read at the certifying
    /// scalars, and `None` at a dual, where the lane refuses the class by name.
    /// With `off`, for the one face it reads
    /// ([`geom_brep::NurbsLane::chart_meetings_on`]).
    fn spline_chart_meetings(
        carrier: &geom::Curve3<Self>,
        params: (Self, Self),
        chart: &geom::NurbsSurface<Self>,
        band: geom_core::Band,
        off: Option<geom_brep::curve_face::spline_face::OffTheFace<'_>>,
    ) -> Option<
        Result<
            Vec<geom_brep::curve_face::spline_face::ChartMeeting<Self>>,
            geom_brep::curve_face::spline_face::SplineFaceRefusal,
        >,
    >;

    /// **This scalar's certification lane, or `None` where it does not
    /// certify**: what the boolean's seam reading reads a spline chart's
    /// certified arm through, the lower end of the bracket it levers a
    /// spline face's normal over ([`geom_brep::classify_seam`],
    /// [`geom_brep::NurbsLane::chart_arm`]). The bound is read from
    /// certified curvature bounds, at the certifying scalars alone; a
    /// dual answers `None`, and the seam reads smooth or escalates,
    /// never transverse
    /// (`work/scalar/a-dual-seam-reads-no-spline-arm-where-its-base-reads-one.md`).
    /// A pierced spline face's lever and a charge's are read on the
    /// value channel instead ([`geom_brep::ValueLanes::chart_arm`]),
    /// where a dual reads its base's.
    fn nurbs_lane() -> Option<Self::NurbsLane>;

    /// What this scalar holds [`AtRestPolicy::nurbs_lane`]'s lane as: the
    /// lane where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type NurbsLane: geom_brep::NurbsLaneOf<Self>;

    /// What this scalar holds [`AtRestPolicy::section_lane`]'s lane as: the
    /// lane where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type SectionLane: crate::offset_derive::SectionLaneOf<Self>;

    /// **This scalar's section lane, or `None` where it is not
    /// derived here** — the offset door's plane × spline-wall
    /// section and the plane's root along a spline edge
    /// ([`crate::offset_derive::SectionLane`]). Its march is written at
    /// `f64` alone, so that arm answers `Some`; an offset whose edge or
    /// corner needs it refuses at any other scalar by name
    /// ([`crate::ReplaceFaceError::NurbsLaneUnsupported`]).
    fn section_lane() -> Option<Self::SectionLane>;

    /// What this scalar holds [`AtRestPolicy::ssi_lane`]'s lane as: the
    /// lane where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type SsiLane: geom_brep::SsiLaneOf<Self>;

    /// **This scalar's general-rung march door, or `None` where it is not
    /// derived here** — the boolean's section table carries a section on
    /// the general rung through it ([`geom_brep::PairSection::carry`]).
    /// The ℝ³ march is written at `f64` alone, so that arm answers
    /// `Some`; a join whose germs ride such a section refuses at any
    /// other scalar by name ([`geom_brep::CarryRefusal::NoLane`]).
    fn ssi_lane() -> Option<Self::SsiLane>;

    /// What this scalar holds [`AtRestPolicy::shell_door`]'s door as: the
    /// door where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type ShellDoor: ShellDoorOf<Self>;

    /// **This scalar's shell door** (a dual's holder has no values, so
    /// `None` is the only answer its type has) — the ONE seam the `Some` comes from, read by the verb
    /// seat's `verbs::Shell::run_shell` and, above it, the document
    /// layer's shell lowering.
    ///
    /// `None` is an answer and never a fallback: [`ShellDoor`]'s body
    /// is [`crate::shell_open`], whose last act is the certified
    /// at-rest validator, so a scalar without certification rights
    /// cannot hold one and the lowering refuses TYPED rather than
    /// building an unvalidated hollow. That makes it the same fact as
    /// [`AtRestPolicy::Finished`] below — certification rights (DL1) —
    /// and a different one from
    /// [`AtRestPolicy::offset_fit_lane`] above, which is about where a
    /// derivation is written.
    fn shell_door() -> Option<Self::ShellDoor>;

    /// What this scalar holds [`AtRestPolicy::draft_door`]'s door as: the
    /// door where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type DraftDoor: DraftDoorOf<Self>;

    /// **This scalar's draft door**, `Some` exactly where
    /// [`AtRestPolicy::shell_door`] is and for its reason: a draft
    /// finishes what it built with a certified claim.
    fn draft_door() -> Option<Self::DraftDoor>;

    /// What this scalar holds [`AtRestPolicy::release_door`]'s door as: the
    /// door where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type ReleaseDoor: ReleaseDoorOf<Self>;

    /// **This scalar's door to whether a body releases**, `Some` exactly
    /// where the scalar certifies: the question is asked at the certified
    /// lanes' bound.
    fn release_door() -> Option<Self::ReleaseDoor>;

    /// What this scalar holds [`AtRestPolicy::quad_lane`]'s lane as: the
    /// lane where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type QuadLane: QuadLaneOf<Self>;

    /// **This scalar's quadrature lane, and the certifying read of
    /// every role at it.** A scalar that certifies answers `Some`
    /// ([`QuadLane::certified`]), and that `Some` is what every volume
    /// sign read at the scalar is certified through, whatever lane its
    /// door measured with ([`Round::certify`]): no door hands one in. A
    /// dual's holder has no values, so `None` is the only answer its type
    /// has, and its roles are read at its base
    /// ([`roles_at_base`]). As a measuring lane a door may
    /// pass it or `None` (closed forms only); certification rights, as
    /// [`AtRestPolicy::shell_door`].
    fn quad_lane() -> Option<Self::QuadLane>;

    /// **`x` as a report reads it**: the interval holding it, and at a
    /// dual the one holding its base value. No volume's sign is decided on
    /// it. A claim's allowance is: it charges what a move changes, read off
    /// the area's bracket ([`MassProperties::area_bracket`]).
    #[doc(hidden)]
    fn reported(x: Self) -> Interval {
        let Some(lane) = Self::quad_lane() else {
            unreachable!("a scalar with no quadrature lane is a dual, which reads its base")
        };
        lane.lift(x)
    }

    /// **Which way a loop turns, read at this scalar's base**, on the
    /// values it holds: `None` at a scalar with a quadrature lane
    /// ([`Self::quad_lane`]), which reads its own. A dual has no
    /// certified enclosure of an edge's area, and a turn is one bit, which
    /// carries no tangent. Sealed by its token, so the loop's reader
    /// (`crate::loop_winding`) is its one caller.
    #[doc(hidden)]
    fn turn_at_base(
        _: crate::lane_seal::Token,
        _loop: crate::lane_seal::BaseLoop<'_, Self>,
        _band: Band,
    ) -> Option<crate::lane_seal::BaseTurn> {
        None
    }

    /// **A question of `body` asked at this scalar's base**, by the base's
    /// own code and lanes: `None` at a scalar that certifies, which asks
    /// its own. At a dual, whose lanes hold no values, `body` is copied out
    /// ([`crate::copy_out::copied_out`]) and the copy asked, so what a dual
    /// finds of its body is its base's finding, made nowhere else; the
    /// copy's refusal is the caller's to answer. Sealed by its token, and
    /// the questions by their trait: a volume's sign
    /// (`props::roles_at_base`), a claim on one (`props::claim_walk`), and
    /// whether two faces rest on each other (`census::joined_rest`).
    #[doc(hidden)]
    fn at_base<Q: crate::lane_seal::AskedAtBase<Self>>(
        _: crate::lane_seal::Token,
        _body: &Body<Self>,
        _tol: Tol,
        _asked: Q,
    ) -> Option<Result<Q::Answer, crate::copy_out::CopyOutError>> {
        None
    }

    /// What this scalar holds [`AtRestPolicy::region_lane`]'s lane as: the
    /// lane where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type RegionLane: crate::RegionLaneOf<Self>;

    /// **This scalar's chart-region doors, or `None` where they may not
    /// certify** — what an op that confirms a record outside the
    /// census's own doors reads a face–face pair through
    /// ([`crate::census`]'s record confirm, run by the boolean's carry),
    /// as `validate_pseudomanifold` hands the census at a certifying
    /// scalar. `None` leaves a face–face pair unread.
    fn region_lane() -> Option<Self::RegionLane>;

    /// What this scalar holds [`AtRestPolicy::clearance_lane`]'s lane as: the
    /// lane where the scalar certifies, [`geom_core::NoLane`] at a dual.
    type ClearanceLane: crate::ClearanceLaneOf<Self>;

    /// **This scalar's clearance measure, or `None` where it does not
    /// answer** — the ONE seam the `Some` comes from, read by a
    /// clearance assertion's evaluation and the engine's dials door.
    /// The yes/no embedding verdict is the other door, bounded on
    /// certification rights rather than answered per scalar
    /// ([`crate::clearance::embedded`]).
    ///
    /// A clearance is a verdict over a box, decided from enclosures, so
    /// the door answers at the enclosure scalars and wherever the
    /// symbolic tier wraps one. `None` at a dual is certification rights
    /// (DL1), as [`AtRestPolicy::shell_door`]'s is. `None` at `f64`, at
    /// the recording scalar and at `Sym<f64>` is not a right but a shape:
    /// a point build evaluates one parameter point, where a search finds
    /// a near pair, not a verdict over the box, and a clearance there
    /// reads its third state naming the certifying lane.
    fn clearance_lane() -> Option<Self::ClearanceLane>;

    /// **This scalar's door to the anchor's place, or `None` where no
    /// place is read** ([`geom_brep::surface_anchored_at`]): the door at
    /// the enclosure scalar and wherever the symbolic tier wraps a
    /// scalar, where a face's anchor is read at a place of itself.
    /// `None` at `f64` and the recording scalar, whose value is a point,
    /// and at a dual, which carries a tangent and has no value of the
    /// door's type: there the anchor is the value itself, read whole, so
    /// at `Dual<Interval>` the slid datum carries the anchor's whole width
    /// levered along the orbit. No production site asks for it
    /// (`work/leafrecord/the-anchors-place-door-has-no-reader-since-a-cylinder-face-reads-its-stored-origin.md`);
    /// the `Bounds` ledger's `anchor_place` entry and `clippy.toml`'s
    /// `disallowed-methods` hold any use to the slide.
    fn anchor_place() -> Option<geom_brep::AnchorPlace<Self>>;

    /// **This scalar's finished body** (`[topology.tiers]`): what
    /// [`AtRestPolicy::finish`] constructs and every door that returns a
    /// body returns. [`crate::AtRestBody`] at the scalars with
    /// certification rights; at a dual the pair ([`crate::OverBase`]):
    /// the base scalar's finished body beside the dual body it was copied
    /// out of (DUAL-DESIGN DL3).
    type Finished: crate::FinishedBody<Scalar = Self>;

    /// **The one place a body's verdict is derived**: its pcurve rows
    /// completed ([`crate::Completed`]), then [`AtRestPolicy::finish_completed`].
    /// A finished body moved by an isometry stays finished
    /// ([`crate::FinishedBody::moved`]).
    ///
    /// # Errors
    ///
    /// [`crate::NotFinished`]: every finding, none folded into another;
    /// completion's refusal as [`ValidationError::Pcurve`].
    fn finish(built: crate::Built<Self>, tol: Tol) -> Result<Self::Finished, crate::NotFinished> {
        let (body, records) = built.into_parts();
        let mut completed = crate::finish::complete(body, tol)?;
        let refused = completed.take_refused();
        crate::finish::with_refusals(Self::finish_completed(completed, records, tol), refused)
    }

    /// **The verdict of a completed body**: tier 3, whose first act is
    /// tiers 1 and 2, with the verdict kept beside the body, at a
    /// certifying scalar; at a dual the base scalar's own finish of the
    /// body copied out ([`crate::OverBase`]). Reached only through
    /// [`AtRestPolicy::finish`] and [`AtRestPolicy::leaf`], whose
    /// completion is the one constructor of its argument.
    ///
    /// # Errors
    ///
    /// [`crate::NotFinished`]: every finding, none folded into another.
    fn finish_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        tol: Tol,
    ) -> Result<Self::Finished, crate::NotFinished>;

    /// **The gate of a door that reads what it made** (`[topology.tiers]`,
    /// "An op answers only for what it made"): [`AtRestPolicy::finish`],
    /// then the cells the door made read once against the solids that
    /// descend from the operand's other solids. Each touch is recorded on
    /// the body, and each pair left unread is handed back
    /// ([`crate::MadeRead`]). Nothing that read finds refuses. An operand
    /// or a result of one solid reads nothing.
    ///
    /// An overlap of two solids that the operand held is the operand's, and
    /// nothing is said of it. One that material the door added makes is new:
    /// the door states what that material reaches
    /// ([`crate::AddedMaterial`]), and it is handed back as stated.
    ///
    /// # Errors
    ///
    /// As [`AtRestPolicy::finish`].
    fn finish_made(
        built: crate::Built<Self>,
        made: &crate::Made,
        tol: Tol,
    ) -> Result<crate::FinishedMade<Self>, crate::NotFinished> {
        let (body, records) = built.into_parts();
        let mut completed = crate::finish::complete(body, tol)?;
        let refused = completed.take_refused();
        crate::finish::with_refusals(
            Self::finish_made_completed(completed, records, made, tol),
            refused,
        )
    }

    /// **The verdict of a completed body whose door reads what it made**
    /// ([`AtRestPolicy::finish_made`], its completion run); at a dual the
    /// base's, over the body copied out.
    ///
    /// # Errors
    ///
    /// As [`AtRestPolicy::finish_made`], completion's aside.
    fn finish_made_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        made: &crate::Made,
        tol: Tol,
    ) -> Result<crate::FinishedMade<Self>, crate::NotFinished>;

    /// **A `⊔`'s gate** (`[assertions]`, "the census is each `⊔`'s
    /// door"): tier 3 over the graft, carried from the arrivals where
    /// every one came finished ([`crate::Assembled::carries_its_arrivals`])
    /// and derived otherwise, then the census as the deciding operation,
    /// recording each touch between two arrivals on the finished body and
    /// handing back what it reports besides. Nothing the census finds
    /// refuses. At a dual, the base's gate over the graft copied out.
    ///
    /// # Errors
    ///
    /// [`crate::NotFinished`]: tier 3's findings.
    /// The graft's rows are completed first, as [`AtRestPolicy::finish`]
    /// completes a body's, then [`AtRestPolicy::finish_assembled_completed`].
    fn finish_assembled(
        assembled: crate::Assembled<Self>,
        tol: Tol,
    ) -> Result<crate::Censused<Self>, crate::NotFinished> {
        let (assembled, refused) = assembled.completed(tol)?;
        crate::finish::with_refusals(Self::finish_assembled_completed(assembled, tol), refused)
    }

    /// **The verdict of a `⊔`'s graft whose rows are complete**
    /// ([`AtRestPolicy::finish_assembled`], its completion run).
    ///
    /// # Errors
    ///
    /// As [`AtRestPolicy::finish_assembled`], completion's aside.
    fn finish_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        tol: Tol,
    ) -> Result<crate::Censused<Self>, crate::NotFinished>;

    /// **This scalar's leaf** ([`crate::LeafBody`]): what a sweep door
    /// (extrude, revolve, loft, sweep) returns, and what an evaluator
    /// holds between doors. [`Self::Finished`] at `f64` and `Probe`;
    /// [`crate::Replay`], tier 2 alone, at the box scalars
    /// (`Interval`, `Sym`); at a dual the base's leaf beside the dual
    /// body ([`crate::OverBase`]). See [`AtRestPolicy::leaf`].
    type Leaf: crate::LeafBody<Scalar = Self>;

    /// **Whether [`AtRestPolicy::take`] finishes a leaf**, and so logs the
    /// session box where it takes one: `true` at the box scalars
    /// (`Interval`, `Sym`), whose leaf is tier 2 alone (a sweep's leaf
    /// finished at each take, a `⊔`'s gate run once per value and its
    /// record relogged at each take, [`crate::Replay`]); `false` at `f64`
    /// and `Probe`, whose taker relogs the leaf's held finish; the base
    /// scalar's at a dual, whose taker is the base's. A move's session-box ask
    /// ([`crate::Replay::moved_by`]) is held off the moving node's verdict
    /// log only where the taker logs the box of the same image, so both
    /// lanes log it once; elsewhere the move logs it itself.
    const TAKE_FINISHES: bool;

    /// **THE SWITCH: a sweep door's own finish** (Ev on PR 6371,
    /// 2026-11-02: "keep aiming for this final state, but … keep it
    /// selectively disabled for now so it doesn't break everything").
    ///
    /// The final state is every door finishing its own result
    /// ([`AtRestPolicy::finish`]). The doors behind the switch end in
    /// this leaf instead: the sweep doors (extrude, revolve, loft, sweep,
    /// the tube) and, in the evaluator, the `⊔` graft (whose gate, where it
    /// runs, carries its arrivals' verdicts where they all came finished,
    /// [`crate::Assembled::carries_its_arrivals`]). A move of a leaf
    /// is a leaf of the same kind ([`crate::LeafBody::moved`]): at `f64`
    /// and `Probe` the image is finished again as a plain body, held off
    /// the log, and that re-finish goes with this switch. For a sweep's
    /// leaf its record is what the box lane's taker decides of the same
    /// body. For a `⊔`'s leaf it is not: the plain finish runs no census,
    /// where the box lane's taker runs the `⊔`'s gate, so a moved `⊔`
    /// leaf's two lanes log different vectors at its taker
    /// (`work/boxfinish/a-moved-gather-leaf-is-finished-again-at-f64-without-its-census-so-the-lanes-part-at-its-taker.md`). A twisted or mirrored
    /// Boolean result is a finished value and stays finished, with no
    /// finish. At the box
    /// scalars the leaf is tier 2 alone ([`crate::Replay`]): it does not
    /// run tier 3, and the consumer that takes a finished body has it run
    /// there, at the one taker door ([`crate::take`]; a `⊔`'s gate once per
    /// value, its record relogged at each take): a Boolean's, a
    /// split's, a shell's and a blend's operand, the product's
    /// aggregate, an at-rest check, the STEP writer. That is the one
    /// exception to "doors take finished bodies; none re-gates". Every
    /// other door keeps the full finish.
    ///
    /// At `f64` and `Probe` the leaf is the finished body, finished here
    /// with the finish's decisions held off this node's verdict log and
    /// kept on the body, and the taker door relogs them where it takes
    /// the body (`docs/predicate-dimension-audit.md` F34). So both lanes
    /// log tier 3 at the taker, once, and the `f64` witness's verdict
    /// vector is the box leaf's. At a dual it is the base's leaf of the
    /// body copied out.
    ///
    /// It retires when the box scalars' tier 3 reads what the box
    /// studies build: the rows
    /// `work/boxfinish/the-side-reader-cannot-read-a-solids-orientation-over-a-box.md`,
    /// `work/boxfinish/tier-3-at-every-box-replay-leaf-multiplies-the-decisions.md`
    /// and
    /// `work/boxfinish/check-7s-quadrature-refuses-interval-nurbs-walls-with-inexact-pcurve-ends.md`.
    /// Deleting it (`work/boxfinish/delete-the-box-scalar-sweep-leaf-switch.md`
    /// lists everything that goes) is `Leaf`, `leaf` and `take` going,
    /// every `T::Leaf` read as `T::Finished` and every `T::leaf` as
    /// `T::finish`.
    ///
    /// # Errors
    ///
    /// [`crate::NotFinished`]: the finish's findings, or tier 2's at
    /// the box scalars; completion's refusal as [`ValidationError::Pcurve`].
    fn leaf(built: crate::Built<Self>, tol: Tol) -> Result<Self::Leaf, crate::NotFinished> {
        let (body, records) = built.into_parts();
        let mut completed = crate::finish::complete(body, tol)?;
        let refused = completed.take_refused();
        crate::finish::with_refusals(Self::leaf_completed(completed, records, tol), refused)
    }

    /// **The leaf of a completed body** ([`AtRestPolicy::leaf`], its
    /// completion run).
    ///
    /// # Errors
    ///
    /// As [`AtRestPolicy::leaf`], completion's aside.
    fn leaf_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        tol: Tol,
    ) -> Result<Self::Leaf, crate::NotFinished>;

    /// **A `⊔` graft's leaf** ([`AtRestPolicy::leaf`] of
    /// [`AtRestPolicy::finish_assembled`]): its finished body and what
    /// its census decided where the switch finishes it; at the box
    /// scalars a replay holding the arrivals for the taker's census,
    /// and no rows or findings.
    ///
    /// # Errors
    ///
    /// As [`AtRestPolicy::leaf`].
    fn leaf_assembled(
        assembled: crate::Assembled<Self>,
        tol: Tol,
    ) -> Result<crate::CensusedLeaf<Self>, crate::NotFinished> {
        let (assembled, refused) = assembled.completed(tol)?;
        crate::finish::with_refusals(Self::leaf_assembled_completed(assembled, tol), refused)
    }

    /// **The leaf of a `⊔`'s graft whose rows are complete**
    /// ([`AtRestPolicy::leaf_assembled`], its completion run).
    ///
    /// # Errors
    ///
    /// As [`AtRestPolicy::leaf_assembled`], completion's aside.
    fn leaf_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        tol: Tol,
    ) -> Result<crate::CensusedLeaf<Self>, crate::NotFinished>;

    /// **`leaf` as the finished body it is**, where the switch finishes
    /// a leaf where it is built (`f64`, `Probe`); `None` at the box
    /// scalars, whose leaf is tier 2 alone, and at a dual, whose leaf and
    /// finished body are two pairs.
    fn leaf_as_finished(leaf: &Self::Leaf) -> Option<&Self::Finished>;

    /// **The one taker door** ([`crate::take`]): `leaf` as the finished
    /// body a door that takes finished bodies takes. At `f64` and `Probe`
    /// the same `Arc`, its held finish record relogged
    /// ([`AtRestPolicy::leaf`]); at a dual the base's taker on the base's
    /// leaf, beside the same dual body; at the box
    /// scalars a sweep's leaf finished here and logged, and a `⊔`'s leaf
    /// through its gate's one run per value, that run's record relogged
    /// here at every take ([`crate::Replay`]).
    ///
    /// # Errors
    ///
    /// [`crate::NotFinished`]: the finish's findings, where the taker
    /// finishes.
    fn take(
        leaf: &std::sync::Arc<Self::Leaf>,
        tol: Tol,
    ) -> Result<std::sync::Arc<Self::Finished>, crate::NotFinished>;

    /// **The node that made `leaf` has closed with `record`**: where `leaf`
    /// is a `⊔`'s replay at a box scalar, its gate, which runs where it is
    /// first read, reads that record and no reader's ([`crate::Replay`]).
    /// Nothing for a leaf that another node made, or any other leaf, whose
    /// door ran its gate.
    fn leaf_door_closed(_leaf: &Self::Leaf, _record: &std::sync::Arc<geom_core::sym::NodeRecord>) {}

    /// **What a `⊔`'s gate decided over `leaf`**, where `leaf` is a
    /// `⊔`'s replay at a box scalar: the gate's one run
    /// ([`crate::Replay`]'s), read, for a reader of the `⊔`'s census
    /// verdict. Each taker enters that run's decisions, on its log and in
    /// its symbolic record ([`AtRestPolicy::take`]); a census verdict is no
    /// taker, and enters none. `None`
    /// for any other leaf, and at a scalar whose leaf is the finished
    /// body ([`AtRestPolicy::leaf_as_finished`]).
    fn leaf_census(
        _leaf: &std::sync::Arc<Self::Leaf>,
        _tol: Tol,
    ) -> Option<Result<crate::LeafCensus<Self>, crate::NotFinished>> {
        None
    }

    /// **The tier-3′ census over a finished body and its contact
    /// records**: [`crate::AtRestBody::validate_pseudomanifold`]'s
    /// findings, which pays the census alone, at the scalars with
    /// certification rights; at a dual the base's, over the base body
    /// beside the dual one.
    fn census_at_rest(
        body: &Self::Finished,
        contacts: &ContactRecords,
        tol: Tol,
    ) -> Vec<ValidationError>;

    /// The flush pairs between the groups `group` partitions a body at
    /// rest into ([`crate::census::flush_at_rest`]), through this
    /// scalar's region doors, at the scalars that run the at-rest gate;
    /// at a dual the base's, on the body copied out, or the copy's
    /// refusal as its finding.
    fn flush_at_rest(
        body: &Body<Self>,
        group: &dyn Fn(crate::SolidKey) -> Option<u32>,
        band: Band,
        tol: Tol,
    ) -> crate::FlushAtRest;
}

/// **A scalar whose policy holds the quadrature and region lanes
/// themselves**: every scalar that certifies. A certified door names
/// those two lanes by their constructors and hands them to passes and
/// certificates that hold [`AtRestPolicy::QuadLane`] and
/// [`AtRestPolicy::RegionLane`]; this bound says the two spellings are
/// one type. It equates two of the doors, the two a certified door
/// constructs; the others are read from the policy wherever they
/// are held.
pub trait CertifiedPolicy:
    geom_core::Certifies + AtRestPolicy<QuadLane = QuadLane<Self>, RegionLane = crate::RegionLane<Self>>
{
}

impl<T> CertifiedPolicy for T where
    T: geom_core::Certifies
        + AtRestPolicy<QuadLane = QuadLane<T>, RegionLane = crate::RegionLane<T>>
{
}

/// **The certifying scalars' finish and census** (`f64`, `Probe`,
/// `Interval`, `Sym`): tier 3 kept beside the body, a `⊔`'s gate, the
/// census alone and the flush pairs, through the scalar's own region
/// door. Each of those arms' methods is one call here.
mod certifying {
    use super::{Band, Body, CertifiedPolicy, Tol, ValidationError};
    use crate::AtRestBody;

    /// [`super::AtRestPolicy::finish_completed`].
    // bounds: at-rest — 2026-09-02, the certified at-rest validator: reads no bracket, and carries
    // the bound to call the validator's door
    pub(super) fn finish<T>(
        built: crate::Built<T>,
        tol: Tol,
    ) -> Result<AtRestBody<T>, crate::NotFinished>
    where
        T: CertifiedPolicy<Finished = AtRestBody<T>> + geom_core::CertifiedBounds,
    {
        AtRestBody::validate(built, tol).map_err(crate::NotFinished::new)
    }

    /// [`super::AtRestPolicy::finish_made_completed`].
    // bounds: at-rest — 2026-09-02, the certified at-rest validator: reads no bracket, and carries
    // the bound to call the validator's door
    pub(super) fn finish_made<T>(
        built: crate::Built<T>,
        made: &crate::Made,
        tol: Tol,
    ) -> Result<crate::FinishedMade<T>, crate::NotFinished>
    where
        T: CertifiedPolicy<Finished = AtRestBody<T>> + geom_core::CertifiedBounds,
    {
        AtRestBody::validate_made(built, made, tol).map_err(crate::NotFinished::new)
    }

    /// [`super::AtRestPolicy::finish_assembled_completed`].
    // bounds: at-rest — 2026-09-02, the certified at-rest validator: reads no bracket, and carries
    // the bound to call the validator's door
    pub(super) fn finish_assembled<T>(
        assembled: crate::CompletedAssembled<T>,
        tol: Tol,
    ) -> Result<crate::Censused<T>, crate::NotFinished>
    where
        T: CertifiedPolicy<Finished = AtRestBody<T>> + geom_core::CertifiedBounds,
    {
        AtRestBody::validate_assembled(assembled.into_assembled(), tol)
            .map_err(crate::NotFinished::new)
    }

    /// [`super::AtRestPolicy::census_at_rest`].
    // bounds: at-rest — 2026-09-02, the certified at-rest validator: reads no bracket, and carries
    // the bound to call the validator's door
    pub(super) fn census<T>(
        body: &AtRestBody<T>,
        contacts: &crate::ContactRecords,
        tol: Tol,
    ) -> Vec<ValidationError>
    where
        T: CertifiedPolicy + geom_core::CertifiedBounds,
    {
        body.validate_pseudomanifold(contacts, tol)
            .err()
            .unwrap_or_default()
    }

    /// [`super::AtRestPolicy::flush_at_rest`].
    // bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: reads no bracket, and carries the
    // bound to call the census's BVH pre-filter
    pub(super) fn flush<T: super::AtRestPolicy + geom_core::Bounds>(
        body: &Body<T>,
        group: &dyn Fn(crate::SolidKey) -> Option<u32>,
        band: Band,
    ) -> crate::FlushAtRest {
        crate::census::flush_at_rest(body, group, band, T::region_lane())
    }
}

impl AtRestPolicy for f64 {
    type OffsetFitLane = geom_brep::OffsetFitLane<Self>;

    /// The fit IS written here: `geom_brep::offset_fit` is an `f64`
    /// module throughout, so this is the one arm that answers `Some`.
    fn offset_fit_lane() -> Option<Self::OffsetFitLane> {
        Some(geom_brep::OffsetFitLane::fit())
    }

    fn screw_lane() -> Option<geom_brep::ScrewLane<Self>> {
        Some(geom_brep::ScrewLane::certified())
    }

    type FittedLane = geom_brep::FittedLane<Self>;

    /// The decide-with-escalation lane certifies, so it derives fitted
    /// pcurves.
    fn fitted_lane() -> Option<Self::FittedLane> {
        Some(geom_brep::FittedLane::certified())
    }

    type SplineFoot = geom_brep::SplineFoot<Self>;

    fn spline_foot() -> Option<Self::SplineFoot> {
        Some(geom_brep::SplineFoot::certified())
    }

    fn spline_chart_meetings(
        carrier: &geom::Curve3<Self>,
        params: (Self, Self),
        chart: &geom::NurbsSurface<Self>,
        band: geom_core::Band,
        off: Option<geom_brep::curve_face::spline_face::OffTheFace<'_>>,
    ) -> Option<
        Result<
            Vec<geom_brep::curve_face::spline_face::ChartMeeting<Self>>,
            geom_brep::curve_face::spline_face::SplineFaceRefusal,
        >,
    > {
        Some(geom_brep::NurbsLane::certified().chart_meetings_on(carrier, params, chart, band, off))
    }

    type NurbsLane = geom_brep::NurbsLane<Self>;

    fn nurbs_lane() -> Option<Self::NurbsLane> {
        Some(geom_brep::NurbsLane::certified())
    }

    type SectionLane = crate::offset_derive::SectionLane<Self>;

    /// The march is written here.
    fn section_lane() -> Option<Self::SectionLane> {
        Some(crate::offset_derive::SectionLane::f64())
    }

    type SsiLane = geom_brep::SsiLane<Self>;

    /// The march is written here.
    fn ssi_lane() -> Option<Self::SsiLane> {
        Some(geom_brep::SsiLane::marched())
    }

    type ShellDoor = ShellDoor<Self>;

    /// The decide-with-escalation lane certifies, so it runs the door.
    fn shell_door() -> Option<Self::ShellDoor> {
        Some(ShellDoor::certified())
    }

    type DraftDoor = DraftDoor<Self>;

    fn draft_door() -> Option<Self::DraftDoor> {
        Some(DraftDoor::certified())
    }

    type ReleaseDoor = ReleaseDoor<Self>;

    fn release_door() -> Option<Self::ReleaseDoor> {
        Some(ReleaseDoor::certified())
    }

    type QuadLane = QuadLane<Self>;

    fn quad_lane() -> Option<Self::QuadLane> {
        Some(QuadLane::certified())
    }

    type RegionLane = crate::RegionLane<Self>;

    fn region_lane() -> Option<Self::RegionLane> {
        Some(crate::RegionLane::certified())
    }

    type ClearanceLane = crate::ClearanceLane<Self>;

    fn clearance_lane() -> Option<Self::ClearanceLane> {
        None
    }

    /// No place is read: a point build's value is its point.
    fn anchor_place() -> Option<geom_brep::AnchorPlace<Self>> {
        None
    }

    type Finished = crate::AtRestBody<Self>;

    fn finish_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        tol: Tol,
    ) -> Result<Self::Finished, crate::NotFinished> {
        certifying::finish(crate::Built::completed(body, records), tol)
    }

    fn finish_made_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        made: &crate::Made,
        tol: Tol,
    ) -> Result<crate::FinishedMade<Self>, crate::NotFinished> {
        certifying::finish_made(crate::Built::completed(body, records), made, tol)
    }

    fn finish_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        tol: Tol,
    ) -> Result<crate::Censused<Self>, crate::NotFinished> {
        certifying::finish_assembled(assembled, tol)
    }
    type Leaf = crate::AtRestBody<Self>;
    const TAKE_FINISHES: bool = false;

    /// The switch's held arm ([`crate::finish::held_leaf`]).
    fn leaf_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        tol: Tol,
    ) -> Result<Self::Leaf, crate::NotFinished> {
        crate::finish::held_leaf::completed(|| Self::finish_completed(body, records, tol))
    }

    fn leaf_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        tol: Tol,
    ) -> Result<crate::CensusedLeaf<Self>, crate::NotFinished> {
        crate::finish::held_leaf::assembled(assembled, tol)
    }

    fn leaf_as_finished(leaf: &Self::Leaf) -> Option<&Self::Finished> {
        Some(leaf)
    }

    fn take(
        leaf: &std::sync::Arc<Self::Leaf>,
        _tol: Tol,
    ) -> Result<std::sync::Arc<Self::Finished>, crate::NotFinished> {
        crate::finish::held_leaf::take(leaf)
    }

    fn census_at_rest(
        body: &Self::Finished,
        contacts: &ContactRecords,
        tol: Tol,
    ) -> Vec<ValidationError> {
        certifying::census(body, contacts, tol)
    }

    fn flush_at_rest(
        body: &Body<Self>,
        group: &dyn Fn(crate::SolidKey) -> Option<u32>,
        band: Band,
        _tol: Tol,
    ) -> crate::FlushAtRest {
        certifying::flush(body, group, band)
    }
}

#[cfg(feature = "probe")]
impl AtRestPolicy for geom_core::Probe {
    type OffsetFitLane = geom_brep::OffsetFitLane<Self>;

    /// The fit is derived at `f64` only. The recording scalar is `f64`
    /// with a sink attached, and that is still not the type
    /// `geom_brep::offset_fit` is written in.
    fn offset_fit_lane() -> Option<Self::OffsetFitLane> {
        None
    }

    fn screw_lane() -> Option<geom_brep::ScrewLane<Self>> {
        Some(geom_brep::ScrewLane::certified())
    }

    type FittedLane = geom_brep::FittedLane<Self>;

    /// Certification rights, not the scalar a derivation is written
    /// in, decide this door: the recording scalar's arithmetic is
    /// `f64`'s, observed, and it holds `geom_core::CertifiedBounds`, so
    /// it derives fitted pcurves through the same generic bodies —
    /// where the offset fit above, written at `f64` alone, stays out.
    fn fitted_lane() -> Option<Self::FittedLane> {
        Some(geom_brep::FittedLane::certified())
    }

    type SplineFoot = geom_brep::SplineFoot<Self>;

    fn spline_foot() -> Option<Self::SplineFoot> {
        Some(geom_brep::SplineFoot::certified())
    }

    fn spline_chart_meetings(
        carrier: &geom::Curve3<Self>,
        params: (Self, Self),
        chart: &geom::NurbsSurface<Self>,
        band: geom_core::Band,
        off: Option<geom_brep::curve_face::spline_face::OffTheFace<'_>>,
    ) -> Option<
        Result<
            Vec<geom_brep::curve_face::spline_face::ChartMeeting<Self>>,
            geom_brep::curve_face::spline_face::SplineFaceRefusal,
        >,
    > {
        Some(geom_brep::NurbsLane::certified().chart_meetings_on(carrier, params, chart, band, off))
    }

    type NurbsLane = geom_brep::NurbsLane<Self>;

    fn nurbs_lane() -> Option<Self::NurbsLane> {
        Some(geom_brep::NurbsLane::certified())
    }

    type SectionLane = crate::offset_derive::SectionLane<Self>;

    /// The march is written at `f64` alone.
    fn section_lane() -> Option<Self::SectionLane> {
        None
    }

    type SsiLane = geom_brep::SsiLane<Self>;

    /// The march is written at `f64` alone, as the section lane's
    /// above.
    fn ssi_lane() -> Option<Self::SsiLane> {
        None
    }

    type ShellDoor = ShellDoor<Self>;

    /// The recording scalar is `f64` with a sink attached, so it
    /// carries exactly what `f64` carries — here, the door.
    fn shell_door() -> Option<Self::ShellDoor> {
        Some(ShellDoor::certified())
    }

    type DraftDoor = DraftDoor<Self>;

    fn draft_door() -> Option<Self::DraftDoor> {
        Some(DraftDoor::certified())
    }

    type ReleaseDoor = ReleaseDoor<Self>;

    fn release_door() -> Option<Self::ReleaseDoor> {
        Some(ReleaseDoor::certified())
    }

    type QuadLane = QuadLane<Self>;

    fn quad_lane() -> Option<Self::QuadLane> {
        Some(QuadLane::certified())
    }

    type RegionLane = crate::RegionLane<Self>;

    fn region_lane() -> Option<Self::RegionLane> {
        Some(crate::RegionLane::certified())
    }

    type ClearanceLane = crate::ClearanceLane<Self>;

    fn clearance_lane() -> Option<Self::ClearanceLane> {
        None
    }

    /// No place is read: the recording scalar's value is its point.
    fn anchor_place() -> Option<geom_brep::AnchorPlace<Self>> {
        None
    }

    type Finished = crate::AtRestBody<Self>;

    fn finish_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        tol: Tol,
    ) -> Result<Self::Finished, crate::NotFinished> {
        certifying::finish(crate::Built::completed(body, records), tol)
    }

    fn finish_made_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        made: &crate::Made,
        tol: Tol,
    ) -> Result<crate::FinishedMade<Self>, crate::NotFinished> {
        certifying::finish_made(crate::Built::completed(body, records), made, tol)
    }

    fn finish_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        tol: Tol,
    ) -> Result<crate::Censused<Self>, crate::NotFinished> {
        certifying::finish_assembled(assembled, tol)
    }
    type Leaf = crate::AtRestBody<Self>;
    const TAKE_FINISHES: bool = false;

    /// The switch's held arm ([`crate::finish::held_leaf`]).
    fn leaf_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        tol: Tol,
    ) -> Result<Self::Leaf, crate::NotFinished> {
        crate::finish::held_leaf::completed(|| Self::finish_completed(body, records, tol))
    }

    fn leaf_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        tol: Tol,
    ) -> Result<crate::CensusedLeaf<Self>, crate::NotFinished> {
        crate::finish::held_leaf::assembled(assembled, tol)
    }

    fn leaf_as_finished(leaf: &Self::Leaf) -> Option<&Self::Finished> {
        Some(leaf)
    }

    fn take(
        leaf: &std::sync::Arc<Self::Leaf>,
        _tol: Tol,
    ) -> Result<std::sync::Arc<Self::Finished>, crate::NotFinished> {
        crate::finish::held_leaf::take(leaf)
    }

    fn census_at_rest(
        body: &Self::Finished,
        contacts: &ContactRecords,
        tol: Tol,
    ) -> Vec<ValidationError> {
        certifying::census(body, contacts, tol)
    }

    fn flush_at_rest(
        body: &Body<Self>,
        group: &dyn Fn(crate::SolidKey) -> Option<u32>,
        band: Band,
        _tol: Tol,
    ) -> crate::FlushAtRest {
        certifying::flush(body, group, band)
    }
}

impl AtRestPolicy for geom_core::interval::Interval {
    type OffsetFitLane = geom_brep::OffsetFitLane<Self>;

    /// The fit is derived at `f64` only — a fact about the scalar the
    /// derivation was written in, not about this scalar's
    /// certification rights, which it has in full.
    fn offset_fit_lane() -> Option<Self::OffsetFitLane> {
        None
    }

    fn screw_lane() -> Option<geom_brep::ScrewLane<Self>> {
        Some(geom_brep::ScrewLane::certified())
    }

    type FittedLane = geom_brep::FittedLane<Self>;

    /// The certified interval scalar derives fitted pcurves: its
    /// brackets are what the C2 certificate's hull bound is made of.
    fn fitted_lane() -> Option<Self::FittedLane> {
        Some(geom_brep::FittedLane::certified())
    }

    type SplineFoot = geom_brep::SplineFoot<Self>;

    fn spline_foot() -> Option<Self::SplineFoot> {
        Some(geom_brep::SplineFoot::certified())
    }

    fn spline_chart_meetings(
        carrier: &geom::Curve3<Self>,
        params: (Self, Self),
        chart: &geom::NurbsSurface<Self>,
        band: geom_core::Band,
        off: Option<geom_brep::curve_face::spline_face::OffTheFace<'_>>,
    ) -> Option<
        Result<
            Vec<geom_brep::curve_face::spline_face::ChartMeeting<Self>>,
            geom_brep::curve_face::spline_face::SplineFaceRefusal,
        >,
    > {
        Some(geom_brep::NurbsLane::certified().chart_meetings_on(carrier, params, chart, band, off))
    }

    type NurbsLane = geom_brep::NurbsLane<Self>;

    fn nurbs_lane() -> Option<Self::NurbsLane> {
        Some(geom_brep::NurbsLane::certified())
    }

    type SectionLane = crate::offset_derive::SectionLane<Self>;

    /// The march is written at `f64` alone.
    fn section_lane() -> Option<Self::SectionLane> {
        None
    }

    type SsiLane = geom_brep::SsiLane<Self>;

    /// The march is written at `f64` alone.
    fn ssi_lane() -> Option<Self::SsiLane> {
        None
    }

    type ShellDoor = ShellDoor<Self>;

    /// The certified interval scalar runs the door: its brackets are
    /// what the validator's certified claim is made of.
    fn shell_door() -> Option<Self::ShellDoor> {
        Some(ShellDoor::certified())
    }

    type DraftDoor = DraftDoor<Self>;

    fn draft_door() -> Option<Self::DraftDoor> {
        Some(DraftDoor::certified())
    }

    type ReleaseDoor = ReleaseDoor<Self>;

    fn release_door() -> Option<Self::ReleaseDoor> {
        Some(ReleaseDoor::certified())
    }

    type QuadLane = QuadLane<Self>;

    fn quad_lane() -> Option<Self::QuadLane> {
        Some(QuadLane::certified())
    }

    type RegionLane = crate::RegionLane<Self>;

    fn region_lane() -> Option<Self::RegionLane> {
        Some(crate::RegionLane::certified())
    }

    type ClearanceLane = crate::ClearanceLane<Self>;

    fn clearance_lane() -> Option<Self::ClearanceLane> {
        Some(crate::ClearanceLane::certified())
    }

    /// The door: an enclosure's anchor is read at a place of itself.
    #[expect(
        clippy::disallowed_methods,
        reason = "anchor_place: the door is spent only by the slide, whose carrier is the stored carrier's set at every place of the anchor"
    )]
    fn anchor_place() -> Option<geom_brep::AnchorPlace<Self>> {
        Some(geom_brep::AnchorPlace::new())
    }

    type Finished = crate::AtRestBody<Self>;

    fn finish_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        tol: Tol,
    ) -> Result<Self::Finished, crate::NotFinished> {
        certifying::finish(crate::Built::completed(body, records), tol)
    }

    fn finish_made_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        made: &crate::Made,
        tol: Tol,
    ) -> Result<crate::FinishedMade<Self>, crate::NotFinished> {
        certifying::finish_made(crate::Built::completed(body, records), made, tol)
    }

    fn finish_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        tol: Tol,
    ) -> Result<crate::Censused<Self>, crate::NotFinished> {
        certifying::finish_assembled(assembled, tol)
    }
    /// The switch's box-scalar arm ([`AtRestPolicy::leaf`]).
    type Leaf = crate::Replay<Self>;
    const TAKE_FINISHES: bool = true;

    fn leaf_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        _tol: Tol,
    ) -> Result<Self::Leaf, crate::NotFinished> {
        crate::Replay::of(crate::Built::completed(body, records))
    }

    fn leaf_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        _tol: Tol,
    ) -> Result<crate::CensusedLeaf<Self>, crate::NotFinished> {
        crate::finish::box_leaf::assembled(assembled)
    }

    fn leaf_as_finished(_leaf: &Self::Leaf) -> Option<&Self::Finished> {
        None
    }

    fn take(
        leaf: &std::sync::Arc<Self::Leaf>,
        tol: Tol,
    ) -> Result<std::sync::Arc<Self::Finished>, crate::NotFinished> {
        crate::finish::box_leaf::take(leaf, tol)
    }

    fn leaf_door_closed(leaf: &Self::Leaf, record: &std::sync::Arc<geom_core::sym::NodeRecord>) {
        crate::finish::box_leaf::door_closed(leaf, record);
    }

    fn leaf_census(
        leaf: &std::sync::Arc<Self::Leaf>,
        tol: Tol,
    ) -> Option<Result<crate::LeafCensus<Self>, crate::NotFinished>> {
        crate::finish::box_leaf::census(leaf, tol)
    }

    fn census_at_rest(
        body: &Self::Finished,
        contacts: &ContactRecords,
        tol: Tol,
    ) -> Vec<ValidationError> {
        certifying::census(body, contacts, tol)
    }

    fn flush_at_rest(
        body: &Body<Self>,
        group: &dyn Fn(crate::SolidKey) -> Option<u32>,
        band: Band,
        _tol: Tol,
    ) -> crate::FlushAtRest {
        certifying::flush(body, group, band)
    }
}

/// **The symbolic tier over a certifying scalar**: every door is the
/// base scalar's, run at `Sym<T>`. The tier changes how an
/// identically-zero margin decides and nothing else, so wrapping a
/// scalar neither adds a derivation nor demotes a certifying door to an
/// absent one (the driver's leaf replay would otherwise stop hollowing
/// the bodies it certifies). A leaf the driver certifies is validated at
/// rest exactly as it was before the tier existed.
// bounds: quadrature — M5 PR 11, the certified-quadrature plumbing (SYMCLEAR): the symbolic arm
// answers where its base scalar's does; asks the base's policy and reads no bracket
impl<T> AtRestPolicy for geom_core::Sym<T>
where
    geom_core::Sym<T>: Decide<Value = geom_core::Sym<T>> + geom_core::Bounds,
    T: geom_core::Certifies + geom_core::CertifiedBounds,
    T: AtRestPolicy,
{
    type OffsetFitLane = geom_brep::OffsetFitLane<Self>;

    /// The fit is derived at `f64` only.
    fn offset_fit_lane() -> Option<Self::OffsetFitLane> {
        None
    }

    fn screw_lane() -> Option<geom_brep::ScrewLane<Self>> {
        Some(geom_brep::ScrewLane::certified())
    }

    type FittedLane = geom_brep::FittedLane<Self>;

    fn fitted_lane() -> Option<Self::FittedLane> {
        Some(geom_brep::FittedLane::certified())
    }

    type SplineFoot = geom_brep::SplineFoot<Self>;

    fn spline_foot() -> Option<Self::SplineFoot> {
        Some(geom_brep::SplineFoot::certified())
    }

    fn spline_chart_meetings(
        carrier: &geom::Curve3<Self>,
        params: (Self, Self),
        chart: &geom::NurbsSurface<Self>,
        band: geom_core::Band,
        off: Option<geom_brep::curve_face::spline_face::OffTheFace<'_>>,
    ) -> Option<
        Result<
            Vec<geom_brep::curve_face::spline_face::ChartMeeting<Self>>,
            geom_brep::curve_face::spline_face::SplineFaceRefusal,
        >,
    > {
        Some(geom_brep::NurbsLane::certified().chart_meetings_on(carrier, params, chart, band, off))
    }

    type NurbsLane = geom_brep::NurbsLane<Self>;

    fn nurbs_lane() -> Option<Self::NurbsLane> {
        Some(geom_brep::NurbsLane::certified())
    }

    type SectionLane = crate::offset_derive::SectionLane<Self>;

    /// The march is written at `f64` alone.
    fn section_lane() -> Option<Self::SectionLane> {
        None
    }

    type SsiLane = geom_brep::SsiLane<Self>;

    /// The march is written at `f64` alone.
    fn ssi_lane() -> Option<Self::SsiLane> {
        None
    }

    type ShellDoor = ShellDoor<Self>;

    fn shell_door() -> Option<Self::ShellDoor> {
        Some(ShellDoor::certified())
    }

    type DraftDoor = DraftDoor<Self>;

    fn draft_door() -> Option<Self::DraftDoor> {
        Some(DraftDoor::certified())
    }

    type ReleaseDoor = ReleaseDoor<Self>;

    fn release_door() -> Option<Self::ReleaseDoor> {
        Some(ReleaseDoor::certified())
    }

    type QuadLane = QuadLane<Self>;

    fn quad_lane() -> Option<Self::QuadLane> {
        Some(QuadLane::certified())
    }

    type RegionLane = crate::RegionLane<Self>;

    fn region_lane() -> Option<Self::RegionLane> {
        Some(crate::RegionLane::certified())
    }

    type ClearanceLane = crate::ClearanceLane<Self>;

    /// Exactly where the base scalar's engine answers.
    fn clearance_lane() -> Option<Self::ClearanceLane> {
        T::clearance_lane().map(|_| crate::ClearanceLane::certified())
    }

    /// The door, reading the value channel's bracket.
    #[expect(
        clippy::disallowed_methods,
        reason = "anchor_place: the door is spent only by the slide, whose carrier is the stored carrier's set at every place of the anchor"
    )]
    fn anchor_place() -> Option<geom_brep::AnchorPlace<Self>> {
        Some(geom_brep::AnchorPlace::new())
    }

    type Finished = crate::AtRestBody<Self>;

    fn finish_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        tol: Tol,
    ) -> Result<Self::Finished, crate::NotFinished> {
        certifying::finish(crate::Built::completed(body, records), tol)
    }

    fn finish_made_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        made: &crate::Made,
        tol: Tol,
    ) -> Result<crate::FinishedMade<Self>, crate::NotFinished> {
        certifying::finish_made(crate::Built::completed(body, records), made, tol)
    }

    fn finish_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        tol: Tol,
    ) -> Result<crate::Censused<Self>, crate::NotFinished> {
        certifying::finish_assembled(assembled, tol)
    }
    /// The switch's box-scalar arm ([`AtRestPolicy::leaf`]).
    type Leaf = crate::Replay<Self>;
    const TAKE_FINISHES: bool = true;

    fn leaf_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        _tol: Tol,
    ) -> Result<Self::Leaf, crate::NotFinished> {
        crate::Replay::of(crate::Built::completed(body, records))
    }

    fn leaf_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        _tol: Tol,
    ) -> Result<crate::CensusedLeaf<Self>, crate::NotFinished> {
        crate::finish::box_leaf::assembled(assembled)
    }

    fn leaf_as_finished(_leaf: &Self::Leaf) -> Option<&Self::Finished> {
        None
    }

    fn take(
        leaf: &std::sync::Arc<Self::Leaf>,
        tol: Tol,
    ) -> Result<std::sync::Arc<Self::Finished>, crate::NotFinished> {
        crate::finish::box_leaf::take(leaf, tol)
    }

    fn leaf_door_closed(leaf: &Self::Leaf, record: &std::sync::Arc<geom_core::sym::NodeRecord>) {
        crate::finish::box_leaf::door_closed(leaf, record);
    }

    fn leaf_census(
        leaf: &std::sync::Arc<Self::Leaf>,
        tol: Tol,
    ) -> Option<Result<crate::LeafCensus<Self>, crate::NotFinished>> {
        crate::finish::box_leaf::census(leaf, tol)
    }

    fn census_at_rest(
        body: &Self::Finished,
        contacts: &ContactRecords,
        tol: Tol,
    ) -> Vec<ValidationError> {
        certifying::census(body, contacts, tol)
    }

    fn flush_at_rest(
        body: &Body<Self>,
        group: &dyn Fn(crate::SolidKey) -> Option<u32>,
        band: Band,
        _tol: Tol,
    ) -> crate::FlushAtRest {
        certifying::flush(body, group, band)
    }
}

/// The dual arm: no certifying door is named, so nothing certifies at
/// the dual (DL1). Every finish, leaf and take copies the body's base
/// values out and runs the base scalar's own ([`crate::OverBase`]).
impl<T: AtRestPolicy, D> AtRestPolicy for geom_core::Dual<T, D>
where
    geom_core::Dual<T, D>: Decide<Value = T>
        + geom_core::TangentTransport
        + geom_brep::ScalarLanes
        + geom_brep::curve_face::StoresCrossing,
{
    type OffsetFitLane = geom_core::NoLane;

    /// The fit is derived at `f64` only — the same reason every other
    /// arm here gives, and a separate fact from the gates below, which
    /// are absent because a dual does not certify.
    fn offset_fit_lane() -> Option<Self::OffsetFitLane> {
        None
    }

    fn screw_lane() -> Option<geom_brep::ScrewLane<Self>> {
        None
    }

    type FittedLane = geom_core::NoLane;

    /// **A dual does not certify** (DL1), and a fitted pcurve's
    /// certificate — like the image and chart feet it is certified
    /// over — is certification arithmetic, so no `Dual` can hold the
    /// door ([`geom_brep::FittedLane::certified`]'s bound). No fitted
    /// or `General` cache is built at a dual: the mint derives no
    /// general image and measures no chart foot here, and a `General`
    /// image a construction STATES in the face's own chart reaches the
    /// fitted lane's checks, which refuse typed at check 4 — after
    /// checks 1–3, which read no door and so answer as at every other
    /// scalar.
    fn fitted_lane() -> Option<Self::FittedLane> {
        None
    }

    type SplineFoot = geom_core::NoLane;

    /// Newton's foot is written at the certified-bracket scalars, which
    /// a dual is not.
    fn spline_foot() -> Option<Self::SplineFoot> {
        None
    }

    /// The arm reads certified enclosures, which a dual does not hold.
    fn spline_chart_meetings(
        _carrier: &geom::Curve3<Self>,
        _params: (Self, Self),
        _chart: &geom::NurbsSurface<Self>,
        _band: geom_core::Band,
        _off: Option<geom_brep::curve_face::spline_face::OffTheFace<'_>>,
    ) -> Option<
        Result<
            Vec<geom_brep::curve_face::spline_face::ChartMeeting<Self>>,
            geom_brep::curve_face::spline_face::SplineFaceRefusal,
        >,
    > {
        None
    }

    /// A dual does not certify (DL1), so it has no lane.
    type NurbsLane = geom_core::NoLane;

    fn nurbs_lane() -> Option<Self::NurbsLane> {
        None
    }

    type SectionLane = geom_core::NoLane;

    /// The march is written at `f64` alone.
    fn section_lane() -> Option<Self::SectionLane> {
        None
    }

    type SsiLane = geom_core::NoLane;

    /// The march is written at `f64` alone.
    fn ssi_lane() -> Option<Self::SsiLane> {
        None
    }

    type ShellDoor = geom_core::NoLane;

    /// **A dual does not certify** (the DL3 ruling, unmoved), and the
    /// shell door's last act is a certified validation of what it
    /// built, so no `Dual` can hold one: a document evaluated for
    /// sensitivities meets a typed refusal at its shell node rather
    /// than an unvalidated hollow.
    fn shell_door() -> Option<Self::ShellDoor> {
        None
    }

    type DraftDoor = geom_core::NoLane;

    /// `None` for [`Self::shell_door`]'s reason.
    fn draft_door() -> Option<Self::DraftDoor> {
        None
    }

    type ReleaseDoor = geom_core::NoLane;

    /// `None`: a dual does not certify.
    fn release_door() -> Option<Self::ReleaseDoor> {
        None
    }

    type QuadLane = geom_core::NoLane;

    fn quad_lane() -> Option<Self::QuadLane> {
        None
    }

    fn reported(x: Self) -> Interval {
        T::reported(x.value)
    }

    fn turn_at_base(
        _: crate::lane_seal::Token,
        of: crate::lane_seal::BaseLoop<'_, Self>,
        band: Band,
    ) -> Option<crate::lane_seal::BaseTurn> {
        Some(crate::lane_seal::BaseTurn(Body::<T>::winding_of_values(
            of, band,
        )))
    }

    fn at_base<Q: crate::lane_seal::AskedAtBase<Self>>(
        _: crate::lane_seal::Token,
        body: &Body<Self>,
        tol: Tol,
        asked: Q,
    ) -> Option<Result<Q::Answer, crate::copy_out::CopyOutError>> {
        Some(crate::copy_out::copied_out(body, tol).map(|base| asked.ask(&base, tol)))
    }

    type RegionLane = geom_core::NoLane;

    fn region_lane() -> Option<Self::RegionLane> {
        None
    }

    type ClearanceLane = geom_core::NoLane;

    fn clearance_lane() -> Option<Self::ClearanceLane> {
        None
    }

    /// No place is read: a dual carries its tangent, and the door has
    /// no value at a scalar that carries one.
    fn anchor_place() -> Option<geom_brep::AnchorPlace<Self>> {
        None
    }

    /// The base's finished body over the dual body's copy
    /// ([`crate::OverBase`]): no body at a dual is finished.
    type Finished = crate::OverBase<Self, T::Finished>;

    /// The completed dual body copied out to the base scalar and
    /// finished there by the base's own finish.
    fn finish_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        tol: Tol,
    ) -> Result<Self::Finished, crate::NotFinished> {
        crate::over_base::finish_completed(body, records, tol)
    }

    /// The completed dual body copied out and gated by the base's own
    /// gate, whose keys the copy keeps.
    fn finish_made_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        made: &crate::Made,
        tol: Tol,
    ) -> Result<crate::FinishedMade<Self>, crate::NotFinished> {
        crate::over_base::finish_made_completed(body, records, made, tol)
    }

    /// The graft copied out and censused by the base's own gate; the
    /// arrivals' verdicts are derived there.
    fn finish_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        tol: Tol,
    ) -> Result<crate::Censused<Self>, crate::NotFinished> {
        crate::over_base::finish_assembled_completed(assembled, tol)
    }

    /// The base's leaf over the dual body's copy.
    type Leaf = crate::OverBase<Self, T::Leaf>;
    const TAKE_FINISHES: bool = T::TAKE_FINISHES;

    fn leaf_completed(
        body: crate::Completed<Self>,
        records: crate::ContactRecords,
        tol: Tol,
    ) -> Result<Self::Leaf, crate::NotFinished> {
        crate::over_base::leaf_completed(body, records, tol)
    }

    fn leaf_assembled_completed(
        assembled: crate::CompletedAssembled<Self>,
        tol: Tol,
    ) -> Result<crate::CensusedLeaf<Self>, crate::NotFinished> {
        crate::over_base::leaf_assembled_completed(assembled, tol)
    }

    fn leaf_as_finished(_leaf: &Self::Leaf) -> Option<&Self::Finished> {
        None
    }

    /// The base's taker, on the base's leaf.
    fn take(
        leaf: &std::sync::Arc<Self::Leaf>,
        tol: Tol,
    ) -> Result<std::sync::Arc<Self::Finished>, crate::NotFinished> {
        crate::over_base::take(leaf, tol)
    }

    fn leaf_door_closed(leaf: &Self::Leaf, record: &std::sync::Arc<geom_core::sym::NodeRecord>) {
        crate::over_base::leaf_door_closed(leaf, record);
    }

    fn leaf_census(
        leaf: &std::sync::Arc<Self::Leaf>,
        tol: Tol,
    ) -> Option<Result<crate::LeafCensus<Self>, crate::NotFinished>> {
        crate::over_base::leaf_census(leaf, tol)
    }

    fn census_at_rest(
        body: &Self::Finished,
        contacts: &ContactRecords,
        tol: Tol,
    ) -> Vec<ValidationError> {
        T::census_at_rest(body.base(), contacts, tol)
    }

    /// The base's, on the body copied out.
    fn flush_at_rest(
        body: &Body<Self>,
        group: &dyn Fn(crate::SolidKey) -> Option<u32>,
        band: Band,
        tol: Tol,
    ) -> crate::FlushAtRest {
        match crate::over_base::copied(body, tol) {
            Ok(base) => T::flush_at_rest(&base, group, band, tol),
            Err(refused) => crate::FlushAtRest {
                findings: refused.into_findings(),
                ..crate::FlushAtRest::default()
            },
        }
    }
}

#[cfg(test)]
pub(crate) mod role_unread_rows {
    #![allow(clippy::expect_used, clippy::panic)]
    //! A role read that decided nothing is a zero volume only where the
    //! volume, and both ends of a quadrature beside it, read zero. A
    //! bracket with an end off zero and no role is one escalation over it.

    use super::{Certified, RoleRead, RoleUnread, SignReading, certify_role, read_sign};
    use geom_core::{Band, Interval, Tol};

    /// The witness band the rows read at.
    pub(crate) fn band() -> Band {
        Band::linear(Tol::witness()).expect("the witness band builds")
    }

    /// What a row's role is read off.
    #[derive(Clone, Copy, Debug)]
    pub(crate) enum Off {
        /// A sum, as [`read_sign`] reads it.
        Sum(SignReading<f64>),
        /// An interval re-derivation about the body, as [`certify_role`]
        /// reads it.
        Certificate(f64, f64),
    }

    /// `off` read as a role: a read that decides none.
    pub(crate) fn unread(off: Off) -> RoleUnread {
        let name = geom_core::test_support::StandIn::Reading.erased();
        match off {
            Off::Sum(sum) => match read_sign(sum, name) {
                RoleRead::Unread(unread) => unread,
                RoleRead::Decided(role) => panic!("{off:?} read {role:?}"),
            },
            Off::Certificate(lo, hi) => match certify_role(|_| certificate(lo, hi), name) {
                Certified::Open(unread) => unread,
                other => panic!("{off:?} read {other:?}"),
            },
        }
    }

    /// `[lo, hi]` as a re-derivation about the body answers it.
    fn certificate(lo: f64, hi: f64) -> super::IntervalRead {
        Ok((SignReading::Exact(Interval::from_bounds(lo, hi)), None))
    }

    /// A quadrature's `[lo, hi]` beside no closed sum.
    fn bracket(lo: f64, hi: f64) -> SignReading<f64> {
        SignReading::Beside(0.0, Interval::from_bounds(lo, hi))
    }

    /// An interval wholly inside the band's sliver range.
    fn sliver() -> (f64, f64) {
        let (z, e) = (band().zero(), band().escalate());
        let mid = 0.5 * (z + e);
        (0.1f64.mul_add(-(e - z), mid), 0.1f64.mul_add(e - z, mid))
    }

    /// What a row's read is.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Read {
        /// A zero volume.
        Zero,
        /// The certificate holds zero across it: its enclosure is the
        /// reading's escalation, which the refusal reports.
        HoldsZero,
    }

    /// One row: its name, what it is read off, and what the read is.
    pub(crate) type Row = (&'static str, Off, Read);

    /// The rows. A certificate is read by its enclosure alone
    /// ([`certify_role`]), so it reads zero only where the enclosure is
    /// zero at both ends; one that holds zero across it, however
    /// narrowly, is no zero volume but that enclosure's escalation.
    pub(crate) fn rows() -> Vec<Row> {
        vec![
            (
                "an exact zero",
                Off::Sum(SignReading::Exact(0.0)),
                Read::Zero,
            ),
            (
                "a bracket reaching across zero, no band to hold it",
                Off::Sum(bracket(-1e-15, 1e-15)),
                Read::HoldsZero,
            ),
            (
                "a bracket straddling zero",
                Off::Sum(bracket(-1.0, 1.0)),
                Read::HoldsZero,
            ),
            (
                "a bracket from zero up",
                Off::Sum(bracket(0.0, 1.0)),
                Read::HoldsZero,
            ),
            (
                "a bracket from below up to zero",
                Off::Sum(bracket(-1.0, 0.0)),
                Read::HoldsZero,
            ),
            (
                "a certificate of zero",
                Off::Certificate(0.0, 0.0),
                Read::Zero,
            ),
            (
                "a certificate holding zero across it, narrowly",
                Off::Certificate(-1e-15, 1e-15),
                Read::HoldsZero,
            ),
            (
                "a certificate straddling zero",
                Off::Certificate(-1.0, 1.0),
                Read::HoldsZero,
            ),
        ]
    }

    #[test]
    fn a_read_is_a_zero_volume_only_where_its_deciding_ends_both_read_zero() {
        for (what, off, read) in rows() {
            let unread = unread(off);
            assert_eq!(unread.reads_zero(), read == Read::Zero, "{what}: zero");
            assert_eq!(
                unread.escalation().is_some(),
                read == Read::HoldsZero,
                "{what}: the enclosure's escalation"
            );
            let refusal = unread.refusal(super::ShellKey::default());
            assert!(
                match read {
                    Read::Zero => matches!(refusal, super::ShellClassifyError::ZeroVolume { .. }),
                    Read::HoldsZero => matches!(
                        refusal,
                        super::ShellClassifyError::Escalated { source, .. }
                            if !source.margin.is_invalid()
                    ),
                },
                "{what}: {refusal:?}"
            );
        }
    }

    /// **A certificate holding zero is its limit's**, and one holding zero
    /// at a world-origin width is read again tight, which decides where it
    /// can; a quadrature's is not read twice.
    #[test]
    fn a_certificate_holding_zero_is_its_limits_and_a_world_origin_width_is_read_tight() {
        use super::{ShellRole, SignLimit};
        let read = |untight: SignLimit, tight: (f64, f64, SignLimit)| {
            let asked = core::cell::Cell::new(0);
            let certified = certify_role(
                |is_tight| {
                    asked.set(asked.get() + 1);
                    let (lo, hi, limit) = if is_tight {
                        tight
                    } else {
                        (-1.0, 1.0, untight)
                    };
                    certificate(lo, hi).map(|(volume, _)| (volume, Some(limit)))
                },
                geom_core::test_support::StandIn::Reading.erased(),
            );
            (certified, asked.get())
        };
        let decides = (1.0, 2.0, SignLimit::WorldOrigin);
        let open = (-1.0, 1.0, SignLimit::WorldOrigin);
        assert!(
            matches!(
                read(SignLimit::WorldOrigin, decides),
                (Certified::Role(ShellRole::Outer), 2)
            ),
            "a world-origin width, decided tight"
        );
        assert!(
            matches!(
                read(SignLimit::WorldOrigin, open),
                (Certified::Unresolved(_, SignLimit::WorldOrigin), 2)
            ),
            "a world-origin width, open tight"
        );
        assert!(
            matches!(
                read(SignLimit::Quadrature, decides),
                (Certified::Unresolved(_, SignLimit::Quadrature), 1)
            ),
            "a quadrature's width"
        );
    }

    /// **An untight refusal is carried, not asked again, and a NaN
    /// enclosure is poisoned under every limit**, never open or
    /// unresolved. Red with the refusal asked again tight, and with a
    /// poisoned read taken as open.
    #[test]
    fn a_certifying_read_carries_its_refusal_and_poisons_a_nan() {
        use super::{MassPropsError, SignLimit};
        let asked = core::cell::Cell::new(0);
        let refused = certify_role(
            |_| {
                asked.set(asked.get() + 1);
                Err(MassPropsError::Corrupt { what: "planted" })
            },
            geom_core::test_support::StandIn::Reading.erased(),
        );
        assert!(
            matches!(
                refused,
                Certified::Refused(MassPropsError::Corrupt { what: "planted" })
            ),
            "{refused:?}"
        );
        assert_eq!(asked.get(), 1, "the refusal is not asked again");
        for limit in [
            None,
            Some(SignLimit::WorldOrigin),
            Some(SignLimit::Quadrature),
        ] {
            let nan = Interval::from_bounds(f64::NAN, f64::NAN);
            let read = certify_role(
                |_| Ok((SignReading::Exact(nan), limit)),
                geom_core::test_support::StandIn::Reading.erased(),
            );
            assert!(
                matches!(read, Certified::Poisoned(_)),
                "{limit:?}: {read:?}"
            );
        }
    }

    /// **A closed sum beside a quadrature is one decision over both its
    /// ends**: a sign that both give is the role, one that they do not is
    /// one escalation spanning the bracket, never final, and a refused
    /// quadrature poisons it. One record is left whichever it is. The
    /// escalation is over a box at an enclosure alone: a point scalar's
    /// bracket has no box to split. Red with one end's sign taken alone.
    #[test]
    fn a_sum_beside_a_quadrature_is_decided_once_over_both_its_ends() {
        use super::ShellRole;
        let name = geom_core::test_support::StandIn::Reading.erased();
        let read = |closed: f64, lo: f64, hi: f64| {
            let (read, log) = geom_core::k_stats::detached(|| {
                read_sign(
                    SignReading::Beside(closed, Interval::from_bounds(lo, hi)),
                    name,
                )
            });
            let recorded = log.recorded();
            assert_eq!(
                recorded.verdicts.len() + recorded.escalations.len(),
                1,
                "{closed} + [{lo}, {hi}]: one record"
            );
            read
        };
        for (closed, lo, hi, role) in [
            (3.0, -2.0, -1.0, ShellRole::Outer),
            (-3.0, 1.0, 2.0, ShellRole::Void),
            (0.0, 1e-30, 2e-30, ShellRole::Outer),
        ] {
            assert!(
                matches!(read(closed, lo, hi), RoleRead::Decided(got) if got == role),
                "{closed} + [{lo}, {hi}] is {role:?}"
            );
        }
        let RoleRead::Unread(open) = read(1.5, -2.0, -1.0) else {
            panic!("ends either side of zero decide nothing");
        };
        let cause = open.escalation().expect("an escalation");
        assert!(
            !cause.terminal_sliver,
            "a tighter bracket may decide it: {cause:?}"
        );
        assert!(!cause.margin.over_a_box(), "no box to split: {cause:?}");
        let straddle = geom_core::MarginDiag::enclosure(-0.5, 0.5);
        assert_eq!(cause.margin.to_string(), straddle.to_string());
        let (boxed, _) = geom_core::k_stats::detached(|| {
            read_sign(
                SignReading::Beside(
                    Interval::from_bounds(1.5, 1.5),
                    Interval::from_bounds(-2.0, -1.0),
                ),
                name,
            )
        });
        let RoleRead::Unread(boxed) = boxed else {
            panic!("nor do they over a box");
        };
        assert_eq!(boxed.escalation().expect("an escalation").margin, straddle);
        let RoleRead::Unread(refused) = read(1.0, f64::NAN, f64::NAN) else {
            panic!("a refused quadrature decides nothing");
        };
        assert!(refused.poisoned(), "{refused:?}");
    }

    /// A certificate wholly on one side of zero is that role, however
    /// thin: the band never holds it.
    #[test]
    fn a_certificate_inside_the_sliver_range_decides_its_role() {
        let (lo, hi) = sliver();
        assert!(matches!(
            certify_role(
                |_| certificate(lo, hi),
                geom_core::test_support::StandIn::Reading.erased()
            ),
            Certified::Role(super::ShellRole::Outer)
        ));
    }
}

#[cfg(test)]
mod at_rest_policy_tests {
    #![allow(clippy::expect_used)]
    //! The certifying policy arms ARE the validation doors — pinned on
    //! a REFUSING subject, because the passing direction is pinned all
    //! day by every green corpus gather while an arm gutted into a
    //! grant stays invisible to it. Each certifying (scalar, method)
    //! pair is asserted equal to its door on a body the door refuses,
    //! so a finish that grants without validating cannot survive these
    //! rows. The tier-3′ census over a finished body is pinned the same
    //! way, on a subject tier 3 passes and the census refuses.
    //! The shell door is the one arm that is not a gate on that
    //! subject: it is a VALUE, so what these rows pin is the arm's
    //! answer — `ShellDoor::certified()` at a certifying scalar, `None`
    //! at a dual — and which function that value holds is
    //! `wiring_rows`' pin, per scalar, beside the quadrature door's.

    use super::AtRestPolicy;
    use crate::AtRestBody;
    use crate::ContactRecords;
    use crate::body::Body;
    use crate::test_support_fixtures::identity_map;
    use geom_core::{Decide, Point3, Tol};

    /// The `mvfs` seed body: its face surface is pending, which a body
    /// at rest may not carry (`Body::mvfs` docs) — the cheapest
    /// scalar-generic refusing subject.
    fn refusing_body<T: Decide>() -> Body<T> {
        let mut b = Body::new();
        b.mvfs(
            Point3::new(T::zero(), T::zero(), T::zero()),
            geom_brep::FaceSense::ALONG,
        )
        .expect("mvfs has no preconditions");
        b
    }

    // bounds: quadrature — M5 PR 11, the certified-quadrature plumbing
    fn certifying_arms_are_the_doors<
        T: super::CertifiedPolicy
            + AtRestPolicy<
                Finished = AtRestBody<T>,
                ShellDoor = super::ShellDoor<T>,
                DraftDoor = super::DraftDoor<T>,
                ReleaseDoor = super::ReleaseDoor<T>,
            > + geom_core::CertifiedBounds,
    >() {
        let tol = Tol::witness();
        let b = refusing_body::<T>();
        let door = crate::validate::validate_geometric(&b, tol);
        assert!(door.is_err(), "the seed body must refuse validation");
        assert_eq!(
            T::finish(crate::Built::of(b), tol)
                .map(|_| ())
                .map_err(crate::NotFinished::into_findings),
            door,
            "finish must refuse as validate_geometric, finding for finding, at a certifying \
             scalar"
        );
        // Over a finished body the census is the tier-3′ pass alone, and
        // the subject must be one the census refuses and tier 3 does not —
        // two unit cubes overlapping by half — or a census skipped with
        // the battery would pass here unseen.
        let contacts = ContactRecords::default();
        let mut overlap = crate::test_support_fixtures::mapped_cube(identity_map::<T>, tol);
        crate::test_support_fixtures::cube_into(
            &mut overlap,
            |x, y, z| identity_map::<T>(x + 0.5, y + 0.5, z + 0.5),
            tol,
        );
        let door = crate::validate::validate_pseudomanifold(&overlap, &contacts, tol)
            .expect_err("the overlapping pair must refuse the census door");
        let finished =
            T::finish(crate::Built::of(overlap), tol).expect("tier 3 alone passes the pair");
        assert_eq!(
            T::census_at_rest(&finished, &contacts, tol),
            door,
            "census_at_rest over a finished body must refuse as validate_pseudomanifold, \
             finding for finding"
        );
        // The arm's `Some` is the door's one constructor and not a
        // value spelled beside it: the `impl AtRestPolicy for …` arms
        // live in the parent module, which owns the private field, so a
        // `ShellDoor { open: … }` literal in an arm would hold whatever
        // it names and `wiring_rows`, which pins `certified()`, would
        // not see it.
        let door = T::shell_door().expect("a certifying scalar holds the shell door");
        assert!(
            std::ptr::fn_addr_eq(door.open, super::ShellDoor::<T>::certified().open),
            "the certifying arm hands out something other than `ShellDoor::certified()`"
        );
        let door = T::draft_door().expect("a certifying scalar holds the draft door");
        assert!(
            std::ptr::fn_addr_eq(door.draft, super::DraftDoor::<T>::certified().draft),
            "the certifying arm hands out something other than `DraftDoor::certified()`"
        );
        let door = T::release_door().expect("a certifying scalar holds the release door");
        assert!(
            std::ptr::fn_addr_eq(door.release, super::ReleaseDoor::<T>::certified().release),
            "the certifying arm hands out something other than `ReleaseDoor::certified()`"
        );
        // The fitted door's fields are private to `geom_brep`, so the
        // arm cannot spell a literal: its `Some` is
        // `FittedLane::certified()` or nothing, and which functions that
        // holds is `geom_brep`'s own wiring pin.
        assert!(
            T::fitted_lane().is_some(),
            "a certifying scalar holds the fitted-pcurve door"
        );
        // The spline foot likewise: `SplineFoot::certified()` or nothing.
        assert!(
            T::spline_foot().is_some(),
            "a certifying scalar holds the spline foot"
        );
        // Every role at the scalar is certified through this lane and no
        // door hands one in (`Round::certify`), so an arm answering `None`
        // would be read as a dual's, with no base to read at.
        let lane = T::quad_lane().expect("a certifying scalar holds its quadrature lane");
        let certified = super::QuadLane::<T>::certified();
        assert!(
            std::ptr::fn_addr_eq(lane.closed_form, certified.closed_form)
                && std::ptr::fn_addr_eq(lane.cut_face_rounds, certified.cut_face_rounds),
            "the certifying arm hands out something other than `QuadLane::certified()`"
        );
    }

    #[test]
    fn f64_gates_run_the_doors() {
        certifying_arms_are_the_doors::<f64>();
    }

    /// The symbolic tier over a certifying base, the arm
    /// `QuadLane`'s and `RegionLane`'s wiring rows already carry and
    /// this roster did not: `Sym<f64>` certifies, so it runs the
    /// gates and holds the shell door, and a tier that silently
    /// stopped handing the door out would otherwise red nothing here.
    #[test]
    fn sym_over_f64_gates_run_the_doors() {
        certifying_arms_are_the_doors::<geom_core::Sym<f64>>();
    }

    #[cfg(feature = "probe")]
    #[test]
    fn probe_gates_run_the_doors() {
        certifying_arms_are_the_doors::<geom_core::Probe>();
    }

    #[test]
    fn interval_gates_run_the_doors() {
        certifying_arms_are_the_doors::<geom_core::interval::Interval>();
    }

    /// The dual arm: its finish is the base's over the body copied out,
    /// and its census the base's over that base body. Both are pinned on
    /// subjects the base refuses: the seed body (refused before any copy,
    /// as the base's own finish refuses it) and the overlapping pair (whose
    /// census refuses at the base and so at the dual).
    ///
    /// `validate_geometric` cannot be CALLED at a dual — the composed
    /// entry carries the certified half's bound — but the `_structural`
    /// twin can, and still refuses.
    #[test]
    fn dual_finish_is_the_bases_over_its_copy() {
        type D = geom_core::Dual64;
        let tol = Tol::witness();
        let b = refusing_body::<D>();
        assert!(
            crate::validate::validate_geometric_structural(&b, tol).is_err(),
            "the `_structural` twin still runs, and still refuses, at a dual"
        );
        let refused = <D as AtRestPolicy>::finish(crate::Built::of(b), tol)
            .expect_err("the seed body's empty loop refuses at the dual's finish");
        let base = <f64 as AtRestPolicy>::finish(crate::Built::of(refusing_body::<f64>()), tol)
            .expect_err("and at the base's");
        assert_eq!(
            refused, base,
            "a dual's finish refuses as the base's, finding for finding"
        );
        let mut overlap = crate::test_support_fixtures::mapped_cube(identity_map::<D>, tol);
        crate::test_support_fixtures::cube_into(
            &mut overlap,
            |x, y, z| identity_map::<D>(x + 0.5, y + 0.5, z + 0.5),
            tol,
        );
        let pair = <D as AtRestPolicy>::finish(crate::Built::of(overlap), tol)
            .expect("tier 3 alone passes the pair at the base");
        let contacts = ContactRecords::default();
        let door = crate::validate::validate_pseudomanifold(pair.base(), &contacts, tol)
            .expect_err("the overlapping pair must refuse the census door at the base");
        assert_eq!(
            <D as AtRestPolicy>::census_at_rest(&pair, &contacts, tol),
            door,
            "a dual's census is the base's over its base body"
        );
        // The shell door's absence is the same fact one step earlier:
        // the call is never formed at all, so there is no refusal to
        // read and nothing validated the caller could mistake for one.
        assert!(
            <geom_core::Dual64 as AtRestPolicy>::shell_door().is_none(),
            "a dual may not certify, so it holds no shell door"
        );
        assert!(
            <geom_core::Dual64 as AtRestPolicy>::draft_door().is_none(),
            "a dual may not certify, so it holds no draft door"
        );
        assert!(
            <geom_core::Dual64 as AtRestPolicy>::release_door().is_none(),
            "a dual may not certify, so it holds no release door"
        );
        assert!(
            <geom_core::Dual64 as AtRestPolicy>::region_lane().is_none(),
            "a dual may not certify, so it holds no region lane"
        );
    }
}

/// The PR 11 certified-quadrature lane's body-side plumbing: stored
/// pcurve caches → ring-bracketed [`geom_brep::props::quad::TrimEdgeQ`]s (C4's first hot
/// consumer). Key-free math stays in `geom_brep::props::quad`; this
/// module owns everything that needs half-edges and vertex points.
mod quad_lane;
#[cfg(test)]
mod ranking_rows;
#[cfg(test)]
mod rim_rows;
pub(crate) mod settle;
#[cfg(test)]
mod sum_beside_rows;
#[cfg(test)]
mod tube_about_rows;
pub use settle::{Budget, HoldsAt, MassMeasurement, Question, Settle, SettleVerdict, Stop, Unmet};
use settle::{Claim, ClaimEnd, ClaimReading};

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod recourse_tests {
    use super::*;
    use geom_brep::props::PropsError;

    /// **The recourse claim for the carrier tier 3 renders whole.**
    /// `ValidationError::VolumeUncomputable { source }` contributes no
    /// prose of its own, so whatever this enum fails to say is simply
    /// absent from the message a user reads. Three arms said nothing
    /// past the condition (`RingOnCurvedFace`, `Corrupt`,
    /// `NoCarrierEdge`); the other two delegate, and this row is
    /// **transitive over them** — `Band` passes only while
    /// `geom_core::BandError` names a recourse and `Face` only while
    /// `geom_brep::PropsError` does, which is the assumption the
    /// wrapper makes, here made to fail loudly instead of silently.
    ///
    /// **A floor, not a proof** (the terms `topo`'s
    /// `every_chart_region_arm_names_a_recourse` states): a vocabulary
    /// check cannot tell a recourse from a sentence containing a verb.
    /// Payloads below carry no verb of their own.
    #[test]
    fn every_mass_props_error_arm_names_a_recourse() {
        const RECOURSE_VERBS: &[&str] = &[
            "lower", "raise", "name", "classify", "state", "declare", "move", "loosen", "simplify",
            "report", "re-cut", "re-mint", "repair", "finish", "revert", "read",
        ];
        let arms = [
            MassPropsError::Band {
                error: BandError::Empty {
                    zero: 1e-8,
                    escalate: 1e-9,
                },
            },
            MassPropsError::Face {
                face: FaceKey::default(),
                source: PropsError::NappeSpanning,
            },
            MassPropsError::RingOnCurvedFace {
                face: FaceKey::default(),
            },
            MassPropsError::Corrupt {
                what: "a loop of the face",
            },
            MassPropsError::NoCarrierEdge {
                edge: crate::entity::EdgeKey::default(),
            },
        ];
        assert_eq!(arms.len(), 5, "an arm was added without a row here");
        for arm in &arms {
            let msg = arm.render(geom_brep::recourse::Reading::AtRest);
            let lower = msg.to_lowercase();
            // Where there is no way through, the sentence says so.
            assert!(
                RECOURSE_VERBS.iter().any(|v| lower.contains(v))
                    || lower.contains("there is no way through"),
                "no recourse in: {msg}"
            );
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod face_list_door_tests {
    use super::*;
    use geom_core::Tol;

    /// The closed-form corpus this module's pins are taken over: the
    /// in-crate geometric prisms, alone and grafted into two-solid
    /// arenas (the census's subject), all planar so the closed form
    /// answers at every scalar.
    fn corpus() -> Vec<(&'static str, Body<f64>)> {
        use crate::test_support_fixtures::quad_prism;
        let tol = Tol::witness();
        let unit = quad_prism(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], 1.0, tol);
        let skew = quad_prism(&[(0.0, 0.0), (2.0, 0.3), (1.7, 1.9), (-0.4, 1.2)], 0.7, tol);
        let tall = quad_prism(&[(3.0, 3.0), (3.5, 3.0), (3.5, 3.5), (3.0, 3.5)], 4.0, tol);
        let mut pair = unit.clone();
        crate::instance::graft_disjoint(&mut pair, &tall).unwrap();
        let mut trio = skew.clone();
        crate::instance::graft_disjoint(&mut trio, &tall).unwrap();
        crate::instance::graft_disjoint(&mut trio, &unit).unwrap();
        vec![
            ("unit", unit),
            ("skew", skew),
            ("tall", tall),
            ("pair", pair),
            ("trio", trio),
        ]
    }

    /// A cylinder wall patch about an axis turned off every coordinate
    /// axis, its record alone on its key: the corpus's curved face.
    fn tilted_wall() -> (Body<f64>, FaceKey) {
        use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_keyed};
        let tol = Tol::witness();
        let mut frame = CylFrame::tilted(0.8, 0.4);
        frame.origin = Point3::new(0.3, -0.7, 1.1);
        let mut body = Body::new();
        let (face, _) =
            cyl_wall_sheet_keyed(&mut body, frame, CylKey::Bare, (0.2, 1.9), (0.1, 1.4), tol);
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        (body, face)
    }

    /// The walk's runs over every face of `body`, read through the
    /// scalar's own lane (none at a dual) as the role walk reads them.
    fn walked_runs<T: AtRestPolicy>(body: &Body<T>, tol: Tol) -> Vec<FaceRun<T>> {
        let band = Band::linear(tol).unwrap();
        let faces = crate::query::all_faces(body);
        let lane = T::quad_lane();
        let hook = round_hook(lane);
        let refs = References::of(body, faces.iter().copied(), band, lane, None);
        decide_faces_serially(&faces, |&f| {
            face_flux(
                body,
                f,
                band,
                &hook,
                tol,
                FaceRead::Window(RoundWindow::schedule(
                    geom_brep::props::quad::KERNEL_QUESTION_WORK,
                )),
                &refs,
                Some(crate::test_support::pinned_len(tol)),
            )
        })
        .unwrap()
    }

    /// How far the walk may miss the exact reading of a body a few metres
    /// across, in m³: these rows' oracle. The widest miss is `1.2e-14`.
    const WALK_ROUNDING: f64 = 1e-13;

    /// How far `volume` lies outside `exact`, in m³: NaN where the walk
    /// read NaN, which is inside no bound.
    fn miss_of(volume: f64, exact: Interval) -> f64 {
        use geom_core::test_support::RawEnds as _;
        let (above, below) = (volume - exact.lo(), exact.hi() - volume);
        // `f64::max` drops a NaN.
        if above.is_nan() || below.is_nan() {
            return f64::NAN;
        }
        above.max(below).max(0.0)
    }

    /// Every plane record of `body` slid `slide` along its own `u_ref`.
    fn slide_plane_records<T: AtRestPolicy>(body: &mut Body<T>, slide: f64) {
        for (_, slot) in body.surfaces.iter_mut() {
            if let Some(Surface::Plane { frame, .. }) = slot.plain_mut_for_tests() {
                *frame = frame.translated(frame.u_ref() * T::from_f64(slide));
            }
        }
    }

    /// **A plane record's origin slid far along its plane moves the walk
    /// by no more than rounding at the brick's own size**: a brick turned
    /// off the axes, every plane record's origin slid `1e3` to `1e12` along
    /// its own plane, read by the walk at `f64` and at a dual, against the
    /// exact reading of the same stored records
    /// ([`quad_lane::exact_record_volume`]). The miss stays inside
    /// [`WALK_ROUNDING`] because each record's offset is read from the
    /// record as stored, before the face is carried to its shell's
    /// reference: carried first, the origin rounds at its own distance,
    /// `1e8` along its plane misses by `1.8e-10` and `1e12` by `1.4e-6`. A
    /// dual's value channel is the `f64` computation bit for bit.
    #[test]
    fn a_plane_records_origin_slid_far_along_its_plane_moves_the_walk_by_rounding_alone() {
        let tol = Tol::witness();

        use geom_core::test_support::RawEnds as _;
        let lane = QuadLane::<f64>::certified();
        for slide in [1e3, 1e6, 1e8, 1e10, 1e12] {
            let mut body = crate::test_support_fixtures::turned_brick::<f64>(
                [0.7, 0.4, 0.9],
                [0.3, -0.2, 0.5],
                tol,
            );
            slide_plane_records(&mut body, slide);
            let runs = walked_runs(&body, tol);
            let volume = fold_runs(&runs).volume;
            let polygons = shell_polygons(&body, lane, &runs).unwrap().unwrap();
            let exact = quad_lane::exact_record_volume(&polygons).unwrap();
            let miss = miss_of(volume, exact);
            assert!(
                miss <= WALK_ROUNDING,
                "slide {slide:e}: the walk reads {volume} against the exact [{}, {}], a miss of \
                 {miss:e}",
                exact.lo(),
                exact.hi()
            );

            type D = geom_core::Dual64;
            let mut dual = crate::test_support_fixtures::turned_brick::<D>(
                [0.7, 0.4, 0.9],
                [0.3, -0.2, 0.5],
                tol,
            );
            slide_plane_records(&mut dual, slide);
            let runs = walked_runs(&dual, tol);
            let dual_volume = fold_runs(&runs).closed.volume.value;
            assert_eq!(
                dual_volume.to_bits(),
                volume.to_bits(),
                "slide {slide:e}: the dual walk reads the f64 walk's volume"
            );
        }
    }

    /// **A reading of a face takes no datum its record's kind forgets**
    /// (`[tolerance.epsilon]`): sliding every plane record's origin far
    /// along its plane, and every cylinder record's far along its axis,
    /// changes no closed-form volume beyond rounding. Each plane record
    /// is first turned `1e-9` about a vertex of its face, so its loops
    /// stand off it as a face moved onto a record in band of its own
    /// does, and the record term `(a − o)·N` is not zero. A cylinder's
    /// term reads its datum on the axis at the lever its rounding is taken
    /// at: unanchored, the slide rounds the term at its length squared.
    /// The plane-only bodies are also slid `1e4` to `1e12` and read by
    /// the walk against the exact reading of the records they then hold,
    /// inside [`WALK_ROUNDING`]: a slide that far moves each stored origin
    /// off its plane by its own rounding, so only an exact reading of the
    /// stored records can say what the walk should read. Of them `skew`
    /// and `trio` can feel an origin carried before it is read; `unit`,
    /// `tall` and `pair`, whose planes lie along the axes, cannot.
    #[test]
    fn sliding_every_record_along_its_symmetry_moves_no_reading() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let lean = 1e-9;
        let slide = 1e4;
        let (wall, _) = tilted_wall();
        let mut bodies = corpus();
        bodies.push(("tilted wall", wall));
        for (name, mut body) in bodies {
            let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
            for &f in &faces {
                let at = face_reference(&body, f);
                let k = body.proven_face(f).record().surface;
                let Some(Surface::Plane {
                    frame: carrier_frame,
                }) = body.surface_mut(k)
                else {
                    continue;
                };
                let (normal, u_ref) = (carrier_frame.axis(), carrier_frame.u_ref());
                // Turned about `u_ref` through a corner.
                let v = normal.cross(u_ref);
                let turned = (normal + v * lean).normalize();
                *carrier_frame = geom::Frame::new(at, turned, u_ref);
            }
            let read = |body: &Body<f64>| {
                let faces: Vec<FaceKey> = body
                    .faces()
                    .filter(|&(_, face)| {
                        matches!(
                            body.get_surface(face.surface).ok(),
                            Some(Surface::Plane { .. } | Surface::Cylinder { .. })
                        )
                    })
                    .map(|(k, _)| k)
                    .collect();
                mass_properties_closed_form_of(body, &faces, band, tol)
                    .unwrap()
                    .volume
            };
            let before = read(&body);
            // The plane-only bodies, also slid far, against the exact
            // reading of the records they then hold: a reading that took
            // the origin after carrying the face to its shell's reference
            // would round it at its own distance.
            if name != "tilted wall" {
                for far in [1e4, 1e8, 1e12] {
                    let mut slid = body.clone();
                    slide_plane_records(&mut slid, far);
                    let runs = walked_runs(&slid, tol);
                    let volume = fold_runs(&runs).volume;
                    let lane = QuadLane::<f64>::certified();
                    let polygons = shell_polygons(&slid, lane, &runs).unwrap().unwrap();
                    let exact = quad_lane::exact_record_volume(&polygons).unwrap();
                    let miss = miss_of(volume, exact);
                    assert!(
                        miss <= WALK_ROUNDING,
                        "{name}: every record slid {far:e} along its plane reads {volume}, a miss \
                         of {miss:e}"
                    );
                }
            }
            for (_, slot) in body.surfaces.iter_mut() {
                match slot.plain_mut_for_tests() {
                    Some(Surface::Plane { frame, .. }) => {
                        *frame = frame.translated(frame.u_ref() * slide)
                    }
                    Some(Surface::Cylinder { frame, .. }) => {
                        *frame = frame.translated(frame.axis() * slide)
                    }
                    _ => {}
                }
            }
            let after = read(&body);
            assert!(
                (after - before).abs() <= 1e-12,
                "{name}: sliding every record {slide} along its symmetry moved the volume from \
                 {before} to {after}"
            );
        }
    }

    /// The whole-body closed-form door's bits on the corpus, each plane
    /// face's term its record's with its strip
    /// (`geom_brep::props::planar_face_about`). The door is the face-list door
    /// handed the arena, bit for bit; the pins are the bits a face's
    /// reading gives today, so a change to that reading moves them.
    const PINNED: [(&str, u64, u64); 5] = [
        ("unit", 0x3ff0_0000_0000_0000, 0x4018_0000_0000_0000),
        ("skew", 0x4001_0d4f_df3b_6459, 0x4026_2907_4669_5750),
        ("tall", 0x3ff0_0000_0000_0000, 0x4021_0000_0000_0000),
        ("pair", 0x4000_0000_0000_0000, 0x402d_0000_0000_0000),
        ("trio", 0x4010_86a7_ef9d_b22d, 0x4039_9483_a334_aba8),
    ];

    #[test]
    fn the_whole_body_door_is_bitwise_the_face_list_door_over_the_arena() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        for ((name, body), (pin_name, volume, area)) in corpus().into_iter().zip(PINNED) {
            assert_eq!(name, pin_name);
            let whole = mass_properties_closed_form(&body, band, tol).unwrap();
            assert_eq!(whole.volume.to_bits(), volume, "{name}: volume moved");
            assert_eq!(whole.surface_area.to_bits(), area, "{name}: area moved");
            let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
            let listed = mass_properties_closed_form_of(&body, &faces, band, tol).unwrap();
            assert_eq!(listed.volume.to_bits(), whole.volume.to_bits(), "{name}");
            assert_eq!(
                listed.surface_area.to_bits(),
                whole.surface_area.to_bits(),
                "{name}"
            );
        }
    }

    /// **The body certificate assembled from PER-SOLID parts is
    /// bitwise the whole-body read** — check 7 certifies one solid at a
    /// time and [`SignCertificate::assembled`] re-orders those parts
    /// into arena order, so the continuation has to land on
    /// [`crate::mass_properties`]'s own bits in every reported number. The
    /// corpus's `pair` and `trio` are the two- and three-solid
    /// subjects, where the re-ordering does work; the single-solid rows
    /// are the same claim where the part IS the arena.
    #[test]
    fn the_assembled_per_solid_certificate_is_bitwise_the_whole_body_read() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let bodies = corpus();
        assert_eq!(
            bodies
                .iter()
                .filter(|(_, b)| b.solids().count() > 1)
                .count(),
            2,
            "the claim is about several solids; the corpus must carry some"
        );
        for (name, body) in bodies {
            let parts: Vec<SignCertificate<'_, f64>> = body
                .solids()
                .map(|(solid, _)| {
                    let faces = body
                        .faces_of_solid(solid)
                        .expect("a solid the body yielded");
                    let mut part = SignCertificate::first_read(
                        &body,
                        &faces,
                        band,
                        tol,
                        Some(QuadLane::certified()),
                        FaceWalk::Mapped,
                        Budget::KERNEL,
                    )
                    .unwrap();
                    let positive = matches!(
                        walk_set(&mut [&mut part], |r: &[Round<'_, '_, f64>]| {
                            let positive = match r[0].props().reading() {
                                SignReading::Exact(volume) => volume > 0.0,
                                SignReading::Beside(closed, q) => closed + certified_lo(q) > 0.0,
                            };
                            if positive {
                                Ask::Decided(())
                            } else {
                                Ask::Refine(vec![Waits::FLUX])
                            }
                        },),
                        Walked::Decided(())
                    );
                    assert!(positive, "{name}: {solid:?} encloses positive volume");
                    part
                })
                .collect();
            let assembled =
                SignCertificate::assembled(&body, band, tol, Some(QuadLane::certified()), parts)
                    .measure(crate::test_support::pinned_resolution(tol))
                    .unwrap()
                    .met()
                    .expect("the pinned resolution is met");
            // Raw door: the measured body is a body still carrying construction scaffolding, which tier 3 refuses (ScaffoldAtRest).
            let whole = crate::test_support::measure_unvalidated(
                &body,
                tol,
                crate::test_support::pinned_resolution(tol),
            )
            .unwrap();
            assert_eq!(
                (
                    assembled.volume.to_bits(),
                    assembled.surface_area.to_bits(),
                    assembled.volume_pad.to_bits(),
                    assembled.area_pad.to_bits()
                ),
                (
                    whole.enclosure.volume.to_bits(),
                    whole.enclosure.surface_area.to_bits(),
                    whole.enclosure.volume_pad.to_bits(),
                    whole.enclosure.area_pad.to_bits()
                ),
                "{name}: the assembled certificate is not the whole-body read"
            );
        }
    }

    /// One solid's faces enclose that solid's volume, whichever other
    /// solids share the arena: the per-solid read the point-in-solid
    /// door's at-infinity fold depends on.
    #[test]
    fn a_solid_s_faces_enclose_that_solid_s_volume_in_a_shared_arena() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let bodies = corpus();
        let (_, pair) = &bodies[3];
        for (solid, _) in pair.solids() {
            let faces = pair
                .faces_of_solid(solid)
                .expect("a solid the body yielded");
            assert_eq!(faces.len(), 6);
            let one = mass_properties_closed_form_of(pair, &faces, band, tol).unwrap();
            // Both prisms of the pair are unit cubes.
            assert_eq!(one.volume.to_bits(), 0x3ff0_0000_0000_0000, "{solid:?}");
        }
    }
}

#[cfg(test)]
mod closed_sum_rows {
    use super::*;
    use crate::revalue_pin::{Revalued, S, revalued};

    /// **One quadrature face leaves the closed forms' sum its
    /// expression**: at `Sym<f64>`, a body with a closed-form face whose
    /// flux the parameter moves and a quadrature face beside it sums to a
    /// closed volume and area that are functions of the parameter, with no
    /// unknown in them, and the enclosure stands beside.
    #[test]
    fn a_quadrature_face_leaves_the_closed_sum_its_expression() {
        let found = revalued([1.0, 1.0 + 1.0e-3], |p, x| {
            let at = |contribution| FaceRun::<S> {
                face: FaceKey::null(),
                contribution,
                state: FaceState::Closed,
                about: ReadAbout::Shell(Point3::origin()),
            };
            let measured = Interval::from_f64(p);
            let props = fold_runs(&[
                at(FaceFlux::Closed(FaceContribution {
                    flux: x * x * x,
                    area: x * x,
                })),
                at(FaceFlux::Quadrature {
                    flux: measured * measured,
                    area: measured,
                }),
            ]);
            assert!(props.quadrature.is_some(), "the enclosure stands beside");
            vec![props.closed.volume, props.closed.surface_area]
        });
        assert_eq!(
            found,
            Revalued {
                kept: 2,
                opaque: 0,
                laundered: 0,
            }
        );
    }
}

#[cfg(test)]
mod exact_enclosure_rows {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
    //! The re-derivation's volume encloses the exact volume of the body's
    //! faces read through their records (review R2's oracle on PR 5119's
    //! second delta, `review-probes/pr5119-r2-delta2/enc_oracle.py`, read
    //! through each record by `[geom-brep.face-anchored.plane]`): every
    //! point of a line-bounded plane shell and of its records an `f64`,
    //! the volume a rational, summed here with no rounding at all over big
    //! integers and compared with the interval's ends exactly.

    use super::*;
    use geom_core::Tol;
    use geom_core::exact::Dyadic;
    use geom_core::test_support::RawEnds as _;

    use geom_core::test_support::exact as d;

    /// A face's closure rings, and its record's origin and normal.
    pub(super) type Face = (Vec<Vec<[f64; 3]>>, [f64; 3], [f64; 3]);

    /// **Six times the exact volume a face spans from `c`**, read through
    /// its record: its plane inside the feet of its rings and the strip that
    /// joins them (`[geom-brep.face-anchored.strip]`), as a fraction
    /// `(numerator, denominator)`, the denominator positive.
    ///
    /// Built from solids, not from the lane's sums: a ring point `r` has the
    /// foot `f = r − ((r − o)·N)N/(N·N)`, the plane's part of each ring is the
    /// fan of its feet from the first, and the strip over the segment
    /// `r → s` is the planar trapezoid `r, s, f_s, f_r`, cut in two
    /// triangles. Each triangle's tetrahedron from `c` is a determinant.
    pub(super) fn six_spanned((rings, origin, normal): &Face, c: [f64; 3]) -> (Dyadic, Dyadic) {
        use geom_core::exact::{det3, dot, scale, sub};
        let (c, n) = (c.map(d), normal.map(d));
        let (o, nn) = (sub(&origin.map(d), &c), dot(&n, &n));
        // The determinants of three, one and two scaled feet: the plane's
        // fans, and the strips' two triangles.
        let (mut plane, mut one, mut two) = (d(0.0), d(0.0), d(0.0));
        for ring in rings {
            // Each point from `c`, and `nn` times its foot from `c`.
            let points: Vec<([Dyadic; 3], [Dyadic; 3])> = ring
                .iter()
                .map(|p| {
                    let r = sub(&p.map(d), &c);
                    let h = dot(&sub(&r, &o), &n);
                    let foot = sub(&scale(&r, &nn), &scale(&n, &h));
                    (r, foot)
                })
                .collect();
            for (i, (r, f_r)) in points.iter().enumerate() {
                let (s, f_s) = &points[(i + 1) % points.len()];
                plane = plane.plus(&det3(&points[0].1, f_r, f_s));
                // The first triangle holds one scaled foot, the second two.
                one = one.plus(&det3(r, s, f_s));
                two = two.plus(&det3(r, f_s, f_r));
            }
        }
        let squared = nn.times(&nn);
        let num = plane.plus(&one.times(&squared)).plus(&two.times(&nn));
        (num, squared.times(&nn))
    }

    /// Six times the exact volume the faces bound read through their
    /// records, as [`six_spanned`] states each face's part.
    fn six_volume(faces: &[Face]) -> (Dyadic, Dyadic) {
        faces.iter().fold((d(0.0), d(1.0)), |sum, face| {
            let (num, den) = six_spanned(face, [0.0; 3]);
            (
                sum.0.times(&den).plus(&num.times(&sum.1)),
                sum.1.times(&den),
            )
        })
    }

    /// A plane face as the oracle reads it, straight from the stored
    /// boundary and none of the lane's own readers: each loop's closure
    /// polygon, every edge's start vertex's stored point and then its
    /// carrier evaluated at its traversal ends, a point equal to the one
    /// before it kept once; and its record's origin and normal.
    fn raw_face(body: &Body<f64>, key: FaceKey) -> Face {
        let face = body.proven_face(key);
        let &Surface::Plane { frame, .. } = face.surface().unwrap() else {
            panic!("a planar face");
        };
        let xyz = |p: Point3<f64>| [p.x, p.y, p.z];
        let mut rings = Vec::new();
        for (edges, hes) in flat_loops(face).unwrap() {
            let mut ring = Vec::<[f64; 3]>::new();
            for (e, &he) in edges.iter().zip(&hes) {
                let vertex = xyz(body.half_edge_start_point(he).unwrap());
                let (from, to) = if e.forward {
                    (e.t0, e.t1)
                } else {
                    (e.t1, e.t0)
                };
                for p in [vertex, xyz(e.carrier.eval(from)), xyz(e.carrier.eval(to))] {
                    if ring.last() != Some(&p) {
                        ring.push(p);
                    }
                }
            }
            while ring.len() > 1 && ring.first() == ring.last() {
                ring.pop();
            }
            rings.push(ring);
        }
        let (o, n) = (frame.origin(), frame.axis());
        (rings, xyz(o), [n.x, n.y, n.z])
    }

    /// The role walk's runs over every face of `body` at `f64`.
    fn walked(body: &Body<f64>, band: Band, tol: Tol) -> Vec<FaceRun<f64>> {
        let lane = QuadLane::<f64>::certified();
        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
        let hook = round_hook(Some(lane));
        let refs = References::of(body, faces.iter().copied(), band, Some(lane), None);
        decide_faces_serially(&faces, |&f| {
            face_flux(
                body,
                f,
                band,
                &hook,
                tol,
                FaceRead::Window(RoundWindow::schedule(
                    geom_brep::props::quad::KERNEL_QUESTION_WORK,
                )),
                &refs,
                Some(crate::test_support::pinned_len(tol)),
            )
        })
        .unwrap()
    }

    /// **The re-derivation reads every face through its record, with its
    /// strip, closed through its carriers**, held against
    /// an oracle that reads the stored boundary itself ([`raw_face`]): a
    /// skew prism whose every vertex point is moved a few `2⁻¹²` off its
    /// edges' carriers, so each face's carrier ends stand off its
    /// vertices, and whose every plane record is turned `2⁻⁶` about its
    /// `u_ref` through its origin, so each face's loops lean off its
    /// record. Each of these readings moves the exact volume past the
    /// enclosure: dropping the record's height, dropping the strip, or
    /// reading a face's polygon through its vertices alone.
    #[test]
    fn the_enclosure_holds_a_prism_whose_vertices_stand_off_its_carriers() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let lane = QuadLane::<f64>::certified();
        let mut body = crate::test_support_fixtures::quad_prism(
            &[(0.0, 0.0), (2.0, 0.3), (1.7, 1.9), (-0.4, 1.2)],
            0.7,
            tol,
        );
        let step = 2f64.powi(-12);
        for (i, (_, p)) in body.points.iter_mut().enumerate() {
            #[allow(clippy::cast_precision_loss)]
            let k = (i % 5) as f64 - 2.0;
            *p = Point3::new(p.x + k * step, p.y - 0.5 * k * step, p.z + 0.25 * k * step);
        }
        let lean = 2f64.powi(-6);
        for (_, slot) in body.surfaces.iter_mut() {
            if let Some(Surface::Plane { frame, .. }) = slot.plain_mut_for_tests() {
                let (normal, u_ref) = (frame.axis(), frame.u_ref());
                let turned = (normal + normal.cross(u_ref) * lean).normalize();
                *frame = geom::Frame::new(frame.origin(), turned, u_ref);
            }
        }
        let runs = walked(&body, band, tol);
        let got = rederive(&body, band, tol, lane, &runs, true).unwrap();
        let polygons: Vec<Face> = runs.iter().map(|run| raw_face(&body, run.face)).collect();
        let (exact, den) = six_volume(&polygons);
        let (lo, hi) = (got.volume.lo(), got.volume.hi());
        let six = d(6.0);
        assert!(
            d(lo).times(&six).times(&den).le(&exact) && exact.le(&d(hi).times(&six).times(&den)),
            "[{lo:e}, {hi:e}] holds the exact volume read off the stored boundary"
        );
        assert!(hi - lo < 1e-12, "a narrow enclosure: [{lo:e}, {hi:e}]");
    }

    fn rot(axis: [f64; 3], ang: f64) -> [[f64; 3]; 3] {
        let n = (axis[0] * axis[0] + axis[1] * axis[1] + axis[2] * axis[2]).sqrt();
        let (x, y, z) = (axis[0] / n, axis[1] / n, axis[2] / n);
        let (s, c) = ang.sin_cos();
        let k = 1.0 - c;
        [
            [c + x * x * k, x * y * k - z * s, x * z * k + y * s],
            [y * x * k + z * s, c + y * y * k, y * z * k - x * s],
            [z * x * k - y * s, z * y * k + x * s, c + z * z * k],
        ]
    }

    /// A needle `1 × w × w` turned by `r` and centred at `c`.
    fn needle(w: f64, r: [[f64; 3]; 3], c: [f64; 3], tol: Tol) -> Body<f64> {
        crate::test_support_fixtures::mapped_cube::<f64>(
            move |x, y, z| {
                let p = [x, (y - 0.5) * w, (z - 0.5) * w];
                Point3::new(
                    c[0] + r[0][0] * p[0] + r[0][1] * p[1] + r[0][2] * p[2],
                    c[1] + r[1][0] * p[0] + r[1][1] * p[1] + r[1][2] * p[2],
                    c[2] + r[2][0] * p[0] + r[2][1] * p[1] + r[2][2] * p[2],
                )
            },
            tol,
        )
    }

    /// **The enclosure holds the exact volume the faces bound read
    /// through their records, and decides its sign**, on turned needles `10.5ε` and `30ε` across in
    /// four poses, at the origin, at `(37, −21, 13)` and at
    /// `(734.5, −587.25, 933)`, either way out: every one of the 48
    /// readings is taken at ε 1e-9 and 1e-6, and 12 at the least ε, where the
    /// fixture cannot build most needles that thin planar. The far centre stands inside the session box,
    /// which refuses an edge past it at its certification; it stood at
    /// `(1234.5, −987.25, 3333)` before, whose needles that refusal left
    /// unbuilt.
    #[test]
    fn the_enclosure_holds_the_exact_volume_read_through_the_records() {
        let tol = Tol::witness();
        let Ok(band) = Band::linear(tol) else {
            return;
        };
        let lane = QuadLane::<f64>::certified();
        let e = tol.eps();
        let poses: [([f64; 3], f64); 4] = [
            ([0.0, 0.0, 1.0], 0.0),
            ([1.0, 2.0, 3.0], 1.1),
            ([0.3, -0.7, 0.2], 2.4),
            ([1.0, 1.0, 1.0], 0.955_316_618_124_509_3),
        ];
        let centres = [
            [0.0, 0.0, 0.0],
            [37.0, -21.0, 13.0],
            [734.5, -587.25, 933.0],
        ];
        let mut read = 0;
        for m in [10.5, 30.0] {
            for (axis, ang) in poses {
                for c in centres {
                    let Ok(built) =
                        std::panic::catch_unwind(|| needle(m * e, rot(axis, ang), c, tol))
                    else {
                        continue;
                    };
                    for inverted in [false, true] {
                        let body = if inverted {
                            built.revert().expect("the needle reverts")
                        } else {
                            built.clone()
                        };
                        let faces: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
                        let hook = round_hook(Some(lane));
                        let refs = References::of(
                            &body,
                            faces.iter().copied(),
                            band,
                            Some(QuadLane::certified()),
                            None,
                        );
                        let runs = decide_faces_serially(&faces, |&f| {
                            face_flux(
                                &body,
                                f,
                                band,
                                &hook,
                                tol,
                                FaceRead::Window(RoundWindow::schedule(
                                    geom_brep::props::quad::KERNEL_QUESTION_WORK,
                                )),
                                &refs,
                                Some(crate::test_support::pinned_len(tol)),
                            )
                        })
                        .unwrap();
                        let got = rederive(&body, band, tol, lane, &runs, true).unwrap();
                        let polygons: Vec<Face> =
                            runs.iter().map(|run| raw_face(&body, run.face)).collect();
                        let (exact, den) = six_volume(&polygons);
                        let what =
                            format!("needle {m}ε, axis {axis:?}, at {c:?}, inverted {inverted}");
                        let (lo, hi) = (got.volume.lo(), got.volume.hi());
                        let six = d(6.0);
                        assert!(
                            d(lo).times(&six).times(&den).le(&exact)
                                && exact.le(&d(hi).times(&six).times(&den)),
                            "{what}: [{lo:e}, {hi:e}] holds the exact volume"
                        );
                        assert!(
                            if inverted { hi < 0.0 } else { lo > 0.0 },
                            "{what}: [{lo:e}, {hi:e}] decides the sign"
                        );
                        read += 1;
                    }
                }
            }
        }
        // At the least ε a needle `10.5ε` across is not planar once its
        // corners round, at most poses and centres (`NotPlanar`, the
        // fixture's own refusal, which the box does not reach): 12 of the
        // 48 readings are taken there, measured (as at 1e-12). At the
        // coarser rows every one of the 48 is.
        let owed = if e <= test_utils::least_eps() { 12 } else { 48 };
        assert!(
            read >= owed,
            "{read} of 48 readings taken, {owed} owed at ε {e:e}"
        );
    }
}

/// **A shell's reference moves no volume in the reals**
/// ([`shell_reference`]): a closed surface's flux sum does not depend on
/// the point it is about, so a closed-form body's volume about its
/// shells' first vertices is its volume about the world origin, to the
/// rounding of the sum.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod shell_reference_rows {
    use super::*;

    /// `body`'s volume, every face read about `about` (`None`: its
    /// shell's reference).
    fn volume_about(body: &Body<f64>, about: Option<Point3<f64>>, tol: Tol) -> f64 {
        let band = Band::linear(tol).unwrap();
        let faces = crate::query::all_faces(body);
        let hook = round_hook(Some(QuadLane::<f64>::certified()));
        let refs = References::of(
            body,
            faces.iter().copied(),
            band,
            Some(QuadLane::certified()),
            None,
        );
        let runs = decide_faces_serially(&faces, |&f| {
            let about = about.map_or_else(|| refs.at(body, f).map(ReadAbout::point), Ok)?;
            face_flux_about(
                body,
                f,
                band,
                &hook,
                tol,
                FaceRead::Window(RoundWindow::schedule(
                    geom_brep::props::quad::KERNEL_QUESTION_WORK,
                )),
                about,
                Some(crate::test_support::pinned_len(tol)),
            )
        })
        .unwrap();
        assert!(
            runs.iter().all(|r| r.contribution.enclosure().is_none()),
            "every face of the row's bodies has a closed form"
        );
        fold_runs(&runs).volume
    }

    /// Closed-form bodies: every face of each reads a closed form.
    fn closed_form_corpus(tol: Tol) -> Vec<(&'static str, Body<f64>)> {
        let notch = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 1.0), (0.0, 2.0)];
        let disc = {
            let p = crate::test_support::prism::<f64>(&notch, 1.0, tol);
            let mut body = p.body;
            let outer = body.get_face(p.top_face).unwrap().outer;
            let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
                panic!("the top's outer loop is a cycle");
            };
            crate::test_support::plant_disc_face(
                &mut body,
                first,
                Point3::new(1.0, 0.6, 1.0),
                0.4,
                tol,
            );
            body
        };
        vec![
            (
                "unit brick",
                crate::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
            ),
            (
                "brick off the axes",
                crate::test_support::brick::<f64>((0.3, 1.7), (-0.9, 0.1), (0.2, 2.9), tol),
            ),
            (
                "notch prism",
                crate::test_support::prism::<f64>(&notch, 1.0, tol).body,
            ),
            ("notch prism with a disc", disc),
            (
                "holed block",
                crate::test_support::holed_block::<f64>(4.0, &[1.0, 3.0], tol),
            ),
        ]
    }

    #[test]
    fn a_closed_form_bodys_volume_is_its_volume_about_the_world_origin() {
        let tol = Tol::witness();
        let bodies = closed_form_corpus(tol);
        for (name, body) in &bodies {
            let (new, old) = (
                volume_about(body, None, tol),
                volume_about(body, Some(Point3::origin()), tol),
            );
            assert!(
                (new - old).abs() <= 4.0 * f64::EPSILON * old.abs(),
                "{name}: about the reference {new:e}, about the origin {old:e}"
            );
        }
    }

    /// Of the face `face`'s outer loop's first half-edge's two ends, the
    /// one whose stored point comes first by x, then y, then z, read off
    /// the stored points here (a lone outer loop's vertex where the loop
    /// has no edge); at `f64` that order is never open.
    fn reference_vertex_of(body: &Body<f64>, face: FaceKey) -> Point3<f64> {
        let point = |v| body.vertex_points().find(|&(k, _)| k == v).unwrap().1;
        match body
            .get_loop(body.get_face(face).unwrap().outer)
            .unwrap()
            .boundary
        {
            LoopBoundary::Empty { vertex } => point(vertex),
            LoopBoundary::Cycle { first } => {
                let p = point(body.get_half_edge(first).unwrap().start);
                let q = point(body.half_edge_end(first).unwrap());
                if (p.x, p.y, p.z) < (q.x, q.y, q.z) {
                    p
                } else {
                    q
                }
            }
        }
    }

    /// **The order a shell's reference vertex is picked by is the exact
    /// order at `f64`, and open where an enclosure is** ([`geom_brep::props::first_by_coordinates`]):
    /// at `f64` it answers for every pair, alike whichever point is
    /// passed first; at the interval scalar two ends whose x enclosures
    /// overlap leave it open, so the pick falls to the edge's own start
    /// and stays one point, rather than a select widening it to both.
    #[test]
    fn the_reference_vertexs_order_is_exact_at_f64_and_open_where_enclosures_overlap() {
        let p = Point3::new(1.0, 2.0, 3.0);
        // (q, whether p comes first, whether q comes first)
        for (q, p_first, q_first) in [
            (Point3::new(1.0 + f64::EPSILON, 0.0, 0.0), true, false),
            (Point3::new(1.0, 2.0 + 4.0 * f64::EPSILON, 0.0), true, false),
            (Point3::new(1.0, 2.0, 3.0 - 4.0 * f64::EPSILON), false, true),
            (p, false, false),
        ] {
            assert_eq!(
                geom_brep::props::first_by_coordinates(p, q),
                Some(p_first),
                "{q:?}"
            );
            assert_eq!(
                geom_brep::props::first_by_coordinates(q, p),
                Some(q_first),
                "{q:?}"
            );
        }
        let wide = Interval::from_bounds;
        let at = |x| Interval::from_bounds(x, x);
        let p = Point3::new(wide(0.0, 1.0), at(0.0), at(0.0));
        let q = Point3::new(wide(0.5, 2.0), at(-1.0), at(0.0));
        assert_eq!(geom_brep::props::first_by_coordinates(p, q), None);
        let q = Point3::new(wide(1.5, 2.0), at(-1.0), at(0.0));
        assert_eq!(geom_brep::props::first_by_coordinates(p, q), Some(true));
    }

    /// **A shell with no quadrature face is read about its first face's
    /// reference vertex** ([`face_reference`]), whichever end of its outer
    /// loop's first half-edge comes first by its coordinates: the reference is that
    /// point, and the volume and area read the same bits as a walk about
    /// it.
    #[test]
    fn a_shell_of_no_quadrature_face_reads_about_its_first_faces_reference_vertex() {
        let tol = Tol::witness();
        for (name, body) in &closed_form_corpus(tol) {
            for (key, shell) in body.shells() {
                let want = reference_vertex_of(body, shell.faces[0]);
                let got = shell_reference(body, key);
                assert_eq!(
                    [got.x, got.y, got.z].map(f64::to_bits),
                    [want.x, want.y, want.z].map(f64::to_bits),
                    "{name}: the reference is the first face's reference vertex"
                );
            }
            let first_start = |f: FaceKey| {
                let shell = body.get_face(f).unwrap().shell;
                reference_vertex_of(body, body.get_shell(shell).unwrap().faces[0])
            };
            let band = Band::linear(tol).unwrap();
            let faces = crate::query::all_faces(body);
            let hook = round_hook(Some(QuadLane::<f64>::certified()));
            let runs = decide_faces_serially(&faces, |&f| {
                face_flux_about(
                    body,
                    f,
                    band,
                    &hook,
                    tol,
                    FaceRead::Window(RoundWindow::schedule(
                        geom_brep::props::quad::KERNEL_QUESTION_WORK,
                    )),
                    first_start(f),
                    Some(crate::test_support::pinned_len(tol)),
                )
            })
            .unwrap();
            let about_first = fold_runs(&runs);
            let walked = match crate::AtRestBody::validate(crate::Built::of(body.clone()), tol) {
                Ok(finished) => {
                    mass_properties(&finished, tol, crate::test_support::pinned_resolution(tol))
                }
                Err(errors) => {
                    let errors = crate::test_support::but_mergeable_at(
                        Err(errors),
                        &crate::test_support::glued_edges(body, geom_core::Tol::witness()),
                    );
                    assert!(
                        errors.iter().all(|e| matches!(
                            e,
                            ValidationError::ScaffoldAtRest { .. }
                                | ValidationError::LoopRoleInverted { .. }
                        )),
                        "{name}: tier 3 refuses the body for more than its scaffolding and \
                         its planted faces: {errors:?}"
                    );
                    // Raw door: a body still carrying construction scaffolding or a loop flipped against its role, which tier 3 refuses (ScaffoldAtRest, LoopRoleInverted), as the assert above admits.
                    crate::test_support::measure_unvalidated(
                        body,
                        tol,
                        crate::test_support::pinned_resolution(tol),
                    )
                }
            }
            .unwrap();
            assert_eq!(
                (
                    walked.enclosure.volume.to_bits(),
                    walked.enclosure.surface_area.to_bits()
                ),
                (
                    about_first.volume.to_bits(),
                    about_first.surface_area.to_bits()
                ),
                "{name}: the walk reads the bits it reads about the first face's reference vertex"
            );
        }
    }

    static REFUSED: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

    /// `quad_lane::closed_form`, refusing an up-facing plane read about
    /// any point but the world origin, as a closed form refuses where its
    /// inventory reads in band about the shell's reference.
    fn refusing_up_planes(
        surface: &Surface<f64>,
        loops: &[Vec<LoopEdge<f64>>],
        held: &[Point3<f64>],
        sense: geom_brep::FaceSense,
        band: Band,
        centre: Point3<Interval>,
        measured: Option<((Interval, Interval), Point3<Interval>)>,
    ) -> Result<(FaceContribution<Interval>, bool), PropsError> {
        use geom_core::test_support::RawEnds as _;
        let up = matches!(surface, Surface::Plane { frame, .. } if frame.axis().z > 0.5);
        let off = [centre.x, centre.y, centre.z]
            .iter()
            .any(|x| x.lo() != 0.0 || x.hi() != 0.0);
        if up && off && measured.is_none() {
            REFUSED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
            return Err(PropsError::QuadratureUnsupported {
                what: "the row's planted refusal about the shell's reference",
            });
        }
        quad_lane::closed_form(surface, loops, held, sense, band, centre, measured)
    }

    /// **A moved body's faces are read again off the points it stores**: a
    /// barrel with a window in its wall, every side of which the lane reads
    /// once and holds, read at home, its certificate moved a million metres
    /// off with the body ([`KeptSign::moved`]) and read again there
    /// ([`rederive_faces`]). It meets what the moved body's own walk reads,
    /// and is not the reading of what the lane held at home, whose points a
    /// million metres' rounding has left; and the next round says that it
    /// reads them. Red where the certificate moves with what was held.
    #[test]
    fn a_moved_bodys_faces_are_read_again_off_the_points_it_stores() {
        use crate::test_support::{barrel, barrel_solid_windowed};
        use geom_core::test_support::RawEnds as _;
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let lane = QuadLane::<f64>::certified();
        // The barrel raised to degree 3 along its generators, past the exact
        // rule's window, so that they are read along themselves.
        let wall = barrel(1.0, 0.0).elevate_degree_v(1).unwrap();
        let body = barrel_solid_windowed(
            &wall,
            geom_brep::ChartAxis::V,
            (0.3, 0.95),
            ((1.1, 1.2), (0.3, 0.7)),
            tol,
        );
        let walked = |body: &Body<f64>| -> Vec<FaceRun<f64>> {
            let hook = round_hook(Some(lane));
            let faces = crate::query::all_faces(body);
            let refs = References::of(body, faces.iter().copied(), band, Some(lane), None);
            decide_faces_serially(&faces, |&f| {
                face_flux(
                    body,
                    f,
                    band,
                    &hook,
                    tol,
                    FaceRead::Window(RoundWindow::at(0)),
                    &refs,
                    Some(crate::test_support::pinned_len(tol)),
                )
            })
            .unwrap()
        };
        let motion =
            geom_core::RigidMotion::translation(geom_core::Vec3::new(1.1e6, -0.37e6, 0.71e6))
                .unwrap();
        let there = crate::transform_rigid(&body, &motion).unwrap();
        let runs = walked(&body);
        let current = |run: &&FaceRun<f64>| run.held().is_some_and(|held| held.area.is_current());
        let held = |runs: &[FaceRun<f64>]| runs.iter().filter(current).count();
        assert!(held(&runs) >= 2, "fixture: the wall's faces hold something");
        let kept = KeptSign {
            band,
            tol,
            quad: Some(lane),
            runs: runs.clone(),
        }
        .moved(&crate::Isometry::Proper(motion).to_affine());
        assert_eq!(held(&kept.runs), 0);
        let read = |runs: &[FaceRun<f64>]| {
            rederive_faces(&there, band, tol, lane, runs, true)
                .unwrap()
                .volume
        };
        let meet = |a: Interval, b: Interval| a.lo() <= b.hi() && b.lo() <= a.hi();
        let (own, moved) = (read(&walked(&there)), read(&kept.runs));
        assert!(meet(own, moved), "{moved:?} misses the body's own {own:?}");
        // The same, each face handed what was held at home.
        let stale: Vec<FaceRun<f64>> = kept
            .runs
            .iter()
            .zip(&runs)
            .map(|(there, home)| FaceRun {
                state: home.state.clone(),
                ..there.clone()
            })
            .collect();
        let stale = read(&stale);
        assert!(
            stale.lo() != moved.lo() && stale.hi() != moved.hi(),
            "fixture: what was held at home is of other points: {stale:?}, {moved:?}"
        );
        for (there, home) in kept.runs.iter().zip(&runs) {
            let (
                FaceState::Quad { work, .. },
                FaceState::Quad {
                    work: was,
                    held: Some(face),
                    ..
                },
            ) = (&there.state, &home.state)
            else {
                continue;
            };
            assert_eq!(work.next_cost, was.next_cost + face.entry);
            assert!(face.entry > 0);
        }
    }

    /// **A closed-form face that refuses about its shell's reference is
    /// carried there from the world origin** ([`closed_form_or_carried`],
    /// `rederive_faces`' closed-form read). The
    /// notch prism with a disc in its top, moved off the origin so its
    /// reference is too, keeps its faces off the polygon route; a lane
    /// whose closed form refuses its two up-facing planes about the
    /// reference reads those two about the origin and carries them by
    /// their vector area `(0, 0, A)`, `c·A⃗` with `c` on the top, 3 m up.
    /// Summed without the carry the volume reads `c_z·A/3 = 6 m³` over:
    /// 12 m³ for the prism's 6, measured.
    #[test]
    fn a_closed_form_face_refusing_about_its_reference_is_carried_from_the_origin() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let notch = [(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 1.0), (0.0, 2.0)];
        let p = crate::test_support::prism::<f64>(&notch, 1.0, tol);
        let mut body = p.body;
        let outer = body.get_face(p.top_face).unwrap().outer;
        let LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
            panic!("the top's outer loop is a cycle");
        };
        crate::test_support::plant_disc_face(
            &mut body,
            first,
            Point3::new(1.0, 0.6, 1.0),
            0.4,
            tol,
        );
        let body = crate::transform_rigid(
            &body,
            &geom_core::RigidMotion::translation(geom_core::Vec3::new(5.0, -3.0, 2.0)).unwrap(),
        )
        .unwrap();
        let faces = crate::query::all_faces(&body);
        let lane = QuadLane::<f64>::certified();
        let hook = round_hook(Some(lane));
        let refs = References::of(
            &body,
            faces.iter().copied(),
            band,
            Some(QuadLane::certified()),
            None,
        );
        let runs = decide_faces_serially(&faces, |&f| {
            face_flux(
                &body,
                f,
                band,
                &hook,
                tol,
                FaceRead::Window(RoundWindow::schedule(
                    geom_brep::props::quad::KERNEL_QUESTION_WORK,
                )),
                &refs,
                Some(crate::test_support::pinned_len(tol)),
            )
        })
        .unwrap();
        assert!(
            shell_polygons(&body, lane, &runs).unwrap().is_none(),
            "the disc keeps every face off the polygon route"
        );
        REFUSED.store(0, core::sync::atomic::Ordering::Relaxed);
        let mut flux = Interval::zero();
        let mut carried = 0;
        for run in &runs {
            let face = body.proven_face(run.face);
            let surface = face.surface().unwrap();
            let loops = face_loops(face).unwrap();
            let from = corner_of(lane, run);
            let (c, moved) = closed_form_or_carried(
                refusing_up_planes,
                surface,
                &loops,
                &face_tips(face).unwrap(),
                face.sense(),
                band,
                from,
            )
            .unwrap();
            carried += usize::from(!moved);
            flux = flux + c.flux;
        }
        assert_eq!(
            REFUSED.load(core::sync::atomic::Ordering::Relaxed),
            2,
            "the top and the disc refuse about the reference"
        );
        assert_eq!(carried, 2, "two faces were carried from the origin");

        use geom_core::test_support::RawEnds as _;
        let volume = flux / Interval::from_f64(3.0);
        assert!(
            volume.lo() <= 6.0 && 6.0 <= volume.hi(),
            "the carried sum encloses the prism's 6 m³: {volume:?}"
        );
    }
}

#[cfg(test)]
mod review_7437_probe {
    #![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]
    use geom_core::Tol;

    /// A body with one edge's curve removed, read through the raw
    /// mass-properties door, refuses `Corrupt`, typed: the door reads a
    /// body tier 1 has not vouched for (`run_edges`).
    #[test]
    fn raw_door_on_a_removed_curve() {
        let tol = Tol::witness();
        let mut body = crate::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
        let curve = body.edges.iter().next().unwrap().1.curve;
        body.curves.remove(curve).expect("the curve was there");
        let got = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            // Raw door: the subject is a body whose edge names a removed curve, which tier 1 refuses, and the door's typed refusal of it.
            crate::test_support::measure_unvalidated(
                &body,
                tol,
                crate::test_support::pinned_resolution(tol),
            )
            .map(|_| ())
            .map_err(|e| format!("{e:?}"))
        }));
        let Ok(refusal) = got else {
            panic!("the raw door panicked on a removed curve")
        };
        let refusal = refusal.expect_err("a body naming a removed curve measures nothing");
        assert!(
            refusal.contains("Corrupt") && refusal.contains("curve key does not resolve"),
            "the raw door refuses a removed curve Corrupt: {refusal}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod lifted_pass_rows {
    use super::*;

    /// The role walk's runs over the seamless drum at `f64`, and the lane
    /// they were read through.
    fn drum_runs(tol: Tol) -> (Body<f64>, Band, QuadLane<f64>, Vec<FaceRun<f64>>) {
        let band = Band::linear(tol).unwrap();
        let body = crate::test_support_fixtures::seamless_drum::<f64>(0.8125, 1.0, tol);
        let faces = crate::query::all_faces(&body);
        let lane = QuadLane::<f64>::certified();
        let hook = round_hook(Some(lane));
        let refs = References::of(&body, faces.iter().copied(), band, Some(lane), None);
        let runs = decide_faces_serially(&faces, |&f| {
            face_flux(
                &body,
                f,
                band,
                &hook,
                tol,
                FaceRead::Window(RoundWindow::schedule(
                    geom_brep::props::quad::KERNEL_QUESTION_WORK,
                )),
                &refs,
                Some(crate::test_support::pinned_len(tol)),
            )
        })
        .unwrap();
        (body, band, lane, runs)
    }

    /// **The re-derivation states nothing on the log at a scalar that
    /// rounds** (ledger row F48): the drum's wall is read again at the
    /// interval scalar and none of its premises is recorded. That the
    /// read is taken at all is the next row's.
    ///
    /// Red where the lifted pass runs on the log (`unlogged` taken out
    /// of `lifted_closed_form`): the wall's premises are recorded,
    /// `geom_brep::FaceRead::CircleAxisClass` first.
    #[test]
    fn the_lifted_pass_records_nothing_on_the_log() {
        let tol = Tol::witness();
        let (body, band, lane, runs) = drum_runs(tol);
        let (read, log) =
            geom_core::k_stats::detached(|| rederive(&body, band, tol, lane, &runs, true));
        let recorded = log.recorded();
        assert!(
            recorded.verdicts.is_empty() && recorded.escalations.is_empty(),
            "the re-derivation recorded {:?}",
            recorded.verdicts
        );
        read.unwrap();
    }

    /// `quad_lane::closed_form`, refusing every curved face by a payload
    /// of its own.
    fn refusing_curved_faces(
        surface: &Surface<f64>,
        loops: &[Vec<LoopEdge<f64>>],
        held: &[Point3<f64>],
        sense: geom_brep::FaceSense,
        band: Band,
        centre: Point3<Interval>,
        measured: Option<((Interval, Interval), Point3<Interval>)>,
    ) -> Result<(FaceContribution<Interval>, bool), PropsError> {
        if !matches!(surface, Surface::Plane { .. }) {
            return Err(PropsError::OffSurface {
                what: "the row's planted refusal of the lifted pass",
            });
        }
        quad_lane::closed_form(surface, loops, held, sense, band, centre, measured)
    }

    /// **The lifted pass is run on a curved face, and a refusal inside
    /// it refuses the face by its own payload**: a lane whose closed
    /// form refuses the drum's wall refuses the re-derivation at that
    /// face, with the refusal it was handed.
    ///
    /// Red where the re-derivation answers a refused lifted pass some
    /// other way (the walk's sums in its place): it reads a volume.
    #[test]
    fn a_refusal_in_the_lifted_pass_refuses_the_face_by_its_payload() {
        let tol = Tol::witness();
        let (body, band, lane, runs) = drum_runs(tol);
        let lane = QuadLane {
            closed_form: refusing_curved_faces,
            ..lane
        };
        let wall = runs
            .iter()
            .find(|run| {
                !matches!(
                    body.proven_face(run.face).expect_described(),
                    Surface::Plane { .. }
                )
            })
            .unwrap()
            .face;
        match rederive(&body, band, tol, lane, &runs, true) {
            Err(MassPropsError::Face {
                face,
                source: PropsError::OffSurface { what },
            }) => {
                assert_eq!(face, wall, "the refused face is the wall");
                assert_eq!(what, "the row's planted refusal of the lifted pass");
            }
            other => panic!("the re-derivation did not refuse the wall by its payload: {other:?}"),
        }
    }
}

#[cfg(test)]
mod own_sum_limit_rows {
    #![allow(clippy::panic)]

    use super::*;

    /// One face run at the interval scalar, a unit area: closed form with
    /// flux `flux`, or a quadrature face's enclosure of it.
    fn run(flux: Interval, quadrature: bool) -> FaceRun<Interval> {
        let area = Interval::from_bounds(1.0, 1.0);
        FaceRun {
            face: FaceKey::null(),
            contribution: if quadrature {
                FaceFlux::Quadrature { flux, area }
            } else {
                FaceFlux::Closed(FaceContribution { flux, area })
            },
            state: FaceState::Closed,
            about: ReadAbout::Shell(Point3::new(
                Interval::from_bounds(0.0, 0.0),
                Interval::from_bounds(0.0, 0.0),
                Interval::from_bounds(0.0, 0.0),
            )),
        }
    }

    fn certified(runs: &[FaceRun<Interval>]) -> Certified {
        let body = Body::<Interval>::new();
        let round = Round {
            body: &body,
            band: Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("{e:?}")),
            tol: Tol::witness(),
            runs,
        };
        round.certify(crate::validate::PLUS_V_SIGN)
    }

    /// **At an enclosing scalar a straddle the quadrature leaves is
    /// unresolved at its limit, and a closed sum's is the body's own**
    /// ([failure.taxonomy]): check 7 reads the walk's own sum there
    /// ([`VolumeSignRead::OwnSum`]), and a sum with a quadrature beside
    /// it that straddles zero answers `Unresolved(_, Quadrature)`, which
    /// refuses as `VolumeSignUnresolved`; a closed sum that straddles
    /// answers `Open`. Red where the own-sum read maps every straddle to
    /// `Open`.
    #[test]
    fn an_interval_walks_quadrature_straddle_reads_its_quadrature_limit() {
        assert!(matches!(volume_sign::<Interval>(), VolumeSignRead::OwnSum));
        match certified(&[run(Interval::from_bounds(-1.0, 1.0), true)]) {
            Certified::Unresolved(_, SignLimit::Quadrature) => {}
            other => panic!("a quadrature straddle read {other:?}"),
        }
        match certified(&[run(Interval::from_bounds(-1.0, 1.0), false)]) {
            Certified::Open(_) => {}
            other => panic!("a closed straddle read {other:?}"),
        }
    }
}
