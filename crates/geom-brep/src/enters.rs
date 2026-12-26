//! `EntersRead::Enters` — the M3 sign-chain primitive (M3-PLAN fork F3).
//!
//! Every orientation-sensitive verdict in the splitting/boolean pipeline
//! (ch. 14 rule (a), ch. 15 side codes, null-edge dispatch, seam
//! orientation) is re-derived from this ONE predicate instead of being
//! sign-copied from the book — the book's GWB is CW-from-outside, our
//! kernel is the ratified mirror, and the ch. 14/ch. 15 printed signs
//! are mutually inconsistent (synthesis §B "the sign question"), so no
//! printed sign is trusted.
//!
//! # Derivation (first principles, under OUR ratified convention)
//!
//! Ratified (M1, `topo::entity` module docs): outer loops run
//! counterclockwise viewed from outside, equivalently **every face has
//! an outward normal** — the one pointing away from the solid's
//! material, which the loop winding is tied to. That normal is
//! `chart_normal(u, v)` where `Face::sense` is `true` and its negation
//! where it is `false` (DESIGN "face orientation
//! sense", ratified M5 S10): the surface's stored chart normal is the
//! outward normal only where `Face::sense` is `true`. (TOG 1986
//! §2/§6.1 states the same interior-left convention, which is why the
//! book's rule (a) happens to be printed right for us; we still derive
//! rather than copy.)
//!
//! Take a point on a face and a direction `dir`. Decompose `dir` against
//! the outward normal `n`: the component `dot(dir, n)·n` is the part of
//! the motion leaving or entering the solid.
//!
//! - `dot(dir, n) < 0`: `dir` has a component **against** the outward
//!   normal — it moves from the face toward the side the material is on.
//!   The direction **enters material**.
//! - `dot(dir, n) > 0`: `dir` moves along the outward normal, away from
//!   material — it **exits material**.
//! - `dot(dir, n) = 0`: `dir` lies in the face's tangent plane —
//!   **tangent**, neither entering nor exiting at first order.
//!
//! So `enters_material(dir, face) := sign(dot(dir, outward_normal))`,
//! with **negative ⇒ into material**. That single sentence is the entire
//! sign convention of M3; consumers must cite it rather than introduce a
//! fresh sign choice.
//!
//! **The sense correction is carried by the type.** The
//! `outward_normal` argument is an [`OutwardNormal`], whose only
//! constructor is [`OutwardNormal::from_chart`] — it cannot be called
//! without naming the face's [`crate::FaceSense`], so a raw chart normal
//! cannot reach this predicate at all. What the mint sites still say at
//! the call site is WHERE the sense came from, not whether it was applied.
//!
//! A normal that **defines** a side convention rather than carrying
//! one — a splitting plane's, an operation input belonging to no face
//! and with no sense to fold in — is the separate [`ReferenceNormal`],
//! which [`enters_material_order2`] and [`crate::conic_bend_side`]
//! take. They are two types because
//! they are two claims: one asserts a face's material side, the other
//! declares the operation's convention, and only the first has a sense
//! to get wrong.
//!
//! # Margin honesty (D4 ¶1)
//!
//! For unit `dir` and unit `n`, `dot(dir, n)` is the sine of the
//! elevation angle of `dir` out of the face plane — an angular quantity.
//! An angle only means anything through the displacement it induces at a
//! lever arm, so the classified margin is `dot(d̂ir, n) · arm` in meters,
//! with `arm` the caller-named lever arm (the distance over which the
//! verdict is consumed — e.g. the face extent for a coplanar-sector
//! reclassification), against the run's linear band. This is the
//! `classify_dihedral` pattern.

use geom_core::NonzeroSign;
use geom_core::k_stats::Magnitude;
use geom_core::{
    Band, Decide, Decided, Indeterminate, Lever, Margin, MarginDiag, Real, Sign, Vec3,
};

geom_core::decisions! {
    /// How a direction leaves a face's material: in, out, or along it.
    pub enum EntersRead {
        /// The direction enters or leaves at first order.
        Enters,
        /// The first order's readings at the reach's two bounds
        /// disagree.
        EntersStraddle,
        /// The first order's arm is positive.
        EntersArm,
        /// A direction in the tangent plane parts at second order.
        SectorOrder2,
        /// The second order's arm is positive.
        SectorOrder2Arm,
        /// The arm a wall's bend is read over is positive.
        WallBendArm,
        /// A wall bends into its material or out of it.
        WallBend,
    }
}

/// Which rung of a reading metered over a lever arm escalated: the arm
/// gate or the reading itself. [`enters_material`],
/// [`enters_material_order2`] and [`crate::classify_dihedral`] each ask
/// two questions, and a door that wraps their escalation tells them
/// apart by this rather than by predicate name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LeverRung {
    /// Whether the lever arm is positive: a length to measure the
    /// angle over. It passes only on a definitely positive arm.
    Arm,
    /// The reading the arm meters, once the arm has passed.
    Reading,
}

/// An escalation of a reading metered over a lever arm, with the rung
/// that raised it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LeverEscalation {
    rung: LeverRung,
    diag: Indeterminate,
    /// The sign the arm gate decided and refused, where it decided one:
    /// the arm is not there, a verdict rather than an undecided margin.
    /// Only [`LeverEscalation::arm`] mints it, from the gate's own
    /// escalation, so it is `Some` on the arm's rung alone; it is kept,
    /// never recomputed, when the escalation re-quotes the reading the
    /// arm meters ([`LeverEscalation::quoting_reading`]), which quotes
    /// only a reading the gate's verdict pairs with.
    refused: Option<Sign>,
}

impl LeverEscalation {
    /// The arm gate's escalation, carrying the gate's verdict.
    pub(crate) fn arm(gate: Indeterminate) -> Self {
        Self {
            rung: LeverRung::Arm,
            diag: gate,
            refused: gate.margin.rejected_sign(),
        }
    }

    /// The metered reading's escalation: for a caller that gates the
    /// arm here ([`departure_arm`], [`parting_arm`]) and decides the
    /// reading at its own door.
    #[must_use]
    pub fn reading(diag: Indeterminate) -> Self {
        Self {
            rung: LeverRung::Reading,
            diag,
            refused: None,
        }
    }

    /// Whether [`LeverEscalation::quoting_reading`] may re-quote this
    /// escalation: the arm's rung, refused with a tolerance that decides
    /// it, an admissible one above `EPS_MIN`
    /// ([`Indeterminate::offers_tolerance`](geom_core::Indeterminate::offers_tolerance)).
    /// An exact zero or a poisoned margin is a verdict no smaller
    /// tolerance re-decides, and the reading's rung meters nothing
    /// further. A door asks this before it reads the metered quantity.
    #[must_use]
    pub fn re_quotes(&self) -> bool {
        self.rung == LeverRung::Arm && self.diag.offers_tolerance()
    }

    /// The same escalation quoting `diag`, the reading the arm meters,
    /// for the margin its refusal offers: the rung and the gate's verdict
    /// are kept, so an undecided arm stays undecided whatever the reading
    /// reads. It is returned unchanged where it does not
    /// [re-quote](LeverEscalation::re_quotes), and where the gate decided
    /// a verdict that `diag`'s rejection is not: the reading is no longer
    /// than the arm only up to the in-band excess of a unit vector's
    /// length, so at the band's edge it can read in band where the arm
    /// read zero, and the arm's own margin, whose tolerance decides
    /// that reading too, keeps the verdict and its margin paired.
    #[must_use]
    pub fn quoting_reading(self, diag: Indeterminate) -> Self {
        let pairs = self
            .refused
            .is_none_or(|sign| diag.margin.rejected_sign() == Some(sign));
        if self.re_quotes() && pairs {
            Self { diag, ..self }
        } else {
            self
        }
    }

    /// The rung that could not decide.
    #[must_use]
    pub const fn rung(self) -> LeverRung {
        self.rung
    }

    /// Its diagnostics.
    #[must_use]
    pub const fn diag(self) -> Indeterminate {
        self.diag
    }

    /// The arm's verdict where the gate decided it not there, quoting the
    /// escalation's margin: a decision of its own, not an undecided
    /// margin. `None` for an arm the gate could not decide, and for the
    /// reading's rung, which no verdict is minted on.
    #[must_use]
    pub fn collapsed_arm(&self) -> Option<crate::recourse::Refused> {
        collapsed_arm(self.refused, self.diag)
    }

    /// The sign the arm gate decided and refused, where it decided one.
    pub(crate) const fn refused(self) -> Option<Sign> {
        self.refused
    }
}

/// The arm's verdict where its gate decided and refused `refused`,
/// quoting `diag`'s margin: the one reading of a collapsed arm, for
/// [`LeverEscalation`] and [`crate::WedgeEscalation`] both.
pub(crate) fn collapsed_arm(
    refused: Option<Sign>,
    diag: Indeterminate,
) -> Option<crate::recourse::Refused> {
    crate::recourse::Refused::of(
        geom_core::Decided {
            sign: refused?,
            margin: diag.margin,
            predicate: diag.predicate.unwrap_or(geom_core::UNNAMED_PREDICATE),
        },
        diag.band,
    )
}

/// The verdict of [`enters_material`]: where `dir` goes relative to the
/// face's material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntersMaterial {
    /// `dot(dir, outward_normal)` definitely negative: `dir` moves into
    /// the solid's material.
    Enters,
    /// Definitely positive: `dir` moves away from material.
    Exits,
    /// Coincident with zero: `dir` lies in the face's tangent plane.
    Tangent,
}

/// A face's **outward normal** at a point: the unit vector pointing
/// away from the solid's material (module docs for the derivation and
/// for what the sign then means).
///
/// INVARIANT: the wrapped vector is the chart normal, negated exactly
/// where `Face::sense` is `false` (DESIGN "face orientation sense",
/// M5 S10). The type has no general constructor — no `new`, no
/// `From<Vec3>`, no public field — so the only way to obtain one is
/// [`OutwardNormal::from_chart`], which cannot be written without
/// naming the face's sense bit. A chart normal read off a
/// `sense == false` face and handed on unflipped — the silent
/// inversion this type exists to prevent — does not typecheck.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct OutwardNormal<T: Real>(Vec3<T>);

impl<T: Real> OutwardNormal<T> {
    /// Mints a face's outward normal from the surface's chart normal at
    /// a point and the face's sense (`Face::sense`:
    /// [`crate::FaceSense::ALONG`] where the chart normal already points
    /// out of the material, [`crate::FaceSense::AGAINST`] where the face
    /// reverses its surface).
    ///
    /// The ONLY constructor: naming the sense is the whole obligation,
    /// so it is a parameter rather than a caller's remembered multiply.
    /// It takes a [`crate::FaceSense`], not a `T` sign, because S10's
    /// flip is selected by orientation and is never a numeric decision
    /// (the scalar backends order intervals, not signs). A `T` parameter
    /// would admit `1.0` on a reversed face, or a dot product, or an
    /// `Interval` that is not ±1 at all; the sense admits exactly two
    /// words at the call site.
    #[must_use]
    pub fn from_chart(chart_normal: Vec3<T>, sense: crate::FaceSense) -> Self {
        Self(sense.signed(chart_normal))
    }

    /// The outward normal as a plain vector, for the sites that consume
    /// it as geometry rather than as a material claim.
    ///
    /// **Unwrapping does not make a site sign-blind.** Some consumers
    /// genuinely are — a cross product naming a LINE, a norm, a
    /// coplanarity magnitude — but the sector algebra downstream
    /// (convex/reflex verdicts, directed bisectors) reads the sign and
    /// is sound for a different reason: it pairs this normal with the
    /// STORED orbit/loop traversal, which `revert` reverses in the same
    /// breath as the sense bit, so the two flips cancel and a second
    /// `sense` factor would re-break what this type fixes. A caller
    /// reaching for `vec()` owes one of those two arguments; the type
    /// stops carrying it from here on.
    ///
    /// Extraction is safe in the direction the guard runs: it cannot be
    /// used to mint one.
    #[must_use]
    pub fn vec(self) -> Vec3<T> {
        self.0
    }
}

/// A **reference normal**: a normal that DEFINES an Above/Below
/// convention rather than carrying one. An operation input — a
/// splitting plane's normal — belongs to no face, has no
/// `Face::sense` to fold in, and flipping it redefines the operation
/// instead of contradicting a solid's material.
///
/// INVARIANT: there is no conversion from this type to an
/// [`OutwardNormal`], and that asymmetry is the point —
/// [`enters_material`]'s face slot stays closed to a vector that was
/// never given a sense. The widening the other way
/// ([`ReferenceNormal::of_face_outward`]) is sound and one-way: a
/// face's outward normal is a valid reference side, with the sense
/// already folded in by the [`OutwardNormal`] constructor.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct ReferenceNormal<T: Real>(Vec3<T>);

impl<T: Real> ReferenceNormal<T> {
    /// The normal of a **splitting plane** — the operation input that
    /// defines which side is Above. Named for what it is, so a caller
    /// holding a FACE's normal cannot reach for it by accident.
    #[must_use]
    pub fn of_split_plane(normal: Vec3<T>) -> Self {
        Self(normal)
    }

    /// The side of a **germ** in a plane (a splitting plane, or a
    /// face's tangent plane a section leaves a vertex in): `dir`, in the
    /// plane whose normal is `normal`, turned a quarter counterclockwise
    /// about it (`n̂ × d̂`), so Above is the side the plane's
    /// counterclockwise turn leaves the germ to. Defined by the plane's
    /// normal, as an order about it is.
    #[must_use]
    pub fn of_germ(normal: Vec3<T>, dir: Vec3<T>) -> Self {
        Self(normal.normalize().cross(dir.normalize()))
    }

    /// A **face's outward normal** as the reference side: Above is
    /// outside the face's material, Below is inside it. The sound
    /// widening (the sense bit was folded in when the
    /// [`OutwardNormal`] was minted); the reverse conversion stays
    /// unwritten (type docs).
    #[must_use]
    pub fn of_face_outward(normal: OutwardNormal<T>) -> Self {
        Self(normal.vec())
    }

    /// The reference normal as a plain vector, for the predicates' own
    /// dot products. Extraction cannot mint an [`OutwardNormal`].
    #[must_use]
    pub fn vec(self) -> Vec3<T> {
        self.0
    }
}

/// **`EntersRead::Enters`** — classifies `dir` against a face's material
/// (module docs for the derivation; this is M3's F3 sign-chain
/// primitive). `outward_normal` is the face's outward normal, unit and
/// [typed][`OutwardNormal`] — the sense bit is inside its
/// constructor, not in this caller's memory; `dir` need not be unit (it is normalized
/// here); `arm` is the caller-named lever arm in meters metering the
/// angular margin; `band` is the run's linear band.
///
/// # Errors
///
/// [`LeverEscalation`]:
/// - [`LeverRung::Arm`], predicate `geom_brep::EntersRead::EntersArm` — the lever
///   arm failed to classify definitely positive (collapsed, in-band, or
///   poisoned): no angular verdict can be metered here
///   (escalate-never-guess).
/// - [`LeverRung::Reading`], predicate `geom_brep::EntersRead::Enters` — the
///   metered margin landed in the sliver band or was poisoned (e.g. a
///   zero `dir`).
pub fn enters_material<T: Decide>(
    dir: Vec3<T>,
    outward_normal: OutwardNormal<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<EntersMaterial, LeverEscalation> {
    enters_material_reported(dir, outward_normal, arm, band).map(|(verdict, _)| verdict)
}

/// [`enters_material`]'s rows at a wedge's reach
/// ([`crate::decide_at_reach`]): entering, exiting and tangent are three
/// actions.
pub const ENTERS_MATERIAL_ROWS: crate::ReachRows<EntersRead, crate::EverySign> = crate::ReachRows {
    name: EntersRead::Enters,
    straddle: EntersRead::EntersStraddle,
    acts: crate::EverySign,
};

/// **[`enters_material`] levered at a wedge's reach**: the arm gated at
/// the bound from below (`geom_brep::EntersRead::EntersArm`, a gate that passes only
/// a definite sign), and the rise decided through the door, whose
/// `Tangent` is acted on ([`crate::decide_at_reach`]).
///
/// # Errors
///
/// As [`enters_material`], and the door's straddle or missing bound from
/// above.
pub fn enters_material_at_reach<T: Decide>(
    dir: Vec3<T>,
    outward_normal: OutwardNormal<T>,
    reach: crate::ReachBounds<'_, T>,
    band: Band,
) -> Result<EntersMaterial, LeverEscalation> {
    crate::gate_at_reach(reach, |arm| departure_arm(arm, band))?;
    let rise = dir.normalize().dot(outward_normal.vec());
    let Decided { sign, .. } = crate::decide_at_reach(
        ENTERS_MATERIAL_ROWS,
        crate::Levered::first(rise),
        reach,
        band,
    )
    .map_err(|e| LeverEscalation::reading(e.erased()))?;
    Ok(match sign {
        Sign::Negative => EntersMaterial::Enters,
        Sign::Positive => EntersMaterial::Exits,
        Sign::Zero => EntersMaterial::Tangent,
    })
}

/// [`enters_material`], keeping the reporting margin the verdict was
/// decided on: for a `Tangent` a later refusal quotes.
///
/// # Errors
///
/// As [`enters_material`].
pub fn enters_material_reported<T: Decide>(
    dir: Vec3<T>,
    outward_normal: OutwardNormal<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<(EntersMaterial, MarginDiag), LeverEscalation> {
    departure_side_reported(
        dir,
        ReferenceNormal::of_face_outward(outward_normal),
        arm,
        band,
    )
}

/// [`enters_material_reported`] against any reference side: `dir`'s
/// first-order departure from the plane whose normal is
/// `reference_normal`, levered at `arm`, against the normal
/// `Enters`, along it `Exits`, a decided zero `Tangent`. The one
/// first-order reading of a bound's side, of a face's material or of a
/// splitting plane's sides alike.
///
/// # Errors
///
/// As [`enters_material`].
pub fn departure_side_reported<T: Decide>(
    dir: Vec3<T>,
    reference_normal: ReferenceNormal<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<(EntersMaterial, MarginDiag), LeverEscalation> {
    let margin = sense_margin(dir, reference_normal.vec(), arm, band)?;
    let Decided { sign, margin, .. } =
        crate::dihedral::decide_reported(EntersRead::Enters, margin, band)
            .map_err(|e| LeverEscalation::reading(e.erased()))?;
    Ok((
        match sign {
            Sign::Negative => EntersMaterial::Enters,
            Sign::Positive => EntersMaterial::Exits,
            Sign::Zero => EntersMaterial::Tangent,
        },
        margin,
    ))
}

/// How a face's outward normal stands against the line of a direction,
/// read over an arm by [`normal_alignment`].
#[derive(Clone, Copy, Debug)]
pub enum NormalAlignment<T: Real> {
    /// Definitely not parallel: the sine between them, metered at the arm,
    /// decided past the band. Carries that reading.
    Oblique(MarginDiag),
    /// Parallel: the sine, metered at the arm, decided zero.
    Parallel(ParallelNormal<T>),
}

/// **A face's outward normal decided parallel to the line of `dir`**,
/// over an arm at a band ([`normal_alignment`], its only mint): the proof the
/// sense read takes ([`ParallelNormal::sense`]), carrying the direction,
/// the arm and the band it was decided against and the margin it was
/// decided on.
#[derive(Clone, Copy, Debug)]
pub struct ParallelNormal<T: Real> {
    dir: Vec3<T>,
    outward_normal: OutwardNormal<T>,
    arm: Lever<T>,
    band: Band,
    margin: MarginDiag,
}

/// The verdict of [`ParallelNormal::sense`]: [`EntersMaterial`] for a
/// direction parallel to the face's normal, which is never `Tangent`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParallelSense {
    /// `dir` points against the outward normal, into the material.
    Enters,
    /// `dir` points along the outward normal, away from the material.
    Exits,
}

/// **`normal_alignment`** — whether `outward_normal` is parallel to the line of
/// `dir`: the magnitude `‖n × dir‖` levered at `arm` (the sine metered
/// there, D4 ¶1's parallelism arm), decided under the caller's `name`.
/// `dir` is unit and `arm` is a length its caller decided positive.
///
/// # Errors
///
/// The funnel's [`Indeterminate`] for an in-band or poisoned margin.
pub fn normal_alignment<N: geom_core::decision::Names, T: Decide>(
    name: N,
    dir: Vec3<T>,
    outward_normal: OutwardNormal<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<NormalAlignment<T>, N::Escalation> {
    let sine = Margin::levered(outward_normal.vec().cross(dir).norm(), arm);
    Ok(
        match crate::dihedral::decide_magnitude_reported(name, sine, band)? {
            (Magnitude::Positive, margin) => NormalAlignment::Oblique(margin),
            (Magnitude::Zero, margin) => NormalAlignment::Parallel(ParallelNormal {
                dir,
                outward_normal,
                arm,
                band,
                margin,
            }),
        },
    )
}

impl<T: Decide> ParallelNormal<T> {
    /// The sine margin the parallel verdict was decided on.
    #[must_use]
    pub fn margin(&self) -> MarginDiag {
        self.margin
    }

    /// The band the parallel verdict was decided against.
    #[must_use]
    pub fn band(&self) -> Band {
        self.band
    }

    /// **Which way along the line the material lies**: [`enters_material`]
    /// of `dir` against the face, read on the same arm and band. A parallel
    /// `dir` is never tangent, so the sign is read through the nonzero gate
    /// and the verdict has no `Tangent`; a margin decided zero is an arm too
    /// short to read the sense at this ε, and the gate's rejection carries
    /// it. The passing verdict comes with the margin it was decided on.
    ///
    /// # Errors
    ///
    /// As [`enters_material`]: [`LeverRung::Arm`], predicate
    /// `geom_brep::EntersRead::EntersArm`, or [`LeverRung::Reading`], predicate
    /// `geom_brep::EntersRead::Enters`, which also carries the gate's rejection.
    pub fn sense(self) -> Result<(ParallelSense, MarginDiag), LeverEscalation> {
        let margin = sense_margin(self.dir, self.outward_normal.vec(), self.arm, self.band)?;
        let (sign, read) =
            crate::dihedral::decide_nonzero_reported(EntersRead::Enters, margin, self.band)
                .map_err(|e| LeverEscalation::reading(e.erased()))?;
        Ok((
            match sign {
                NonzeroSign::Negative => ParallelSense::Enters,
                NonzeroSign::Positive => ParallelSense::Exits,
            },
            read,
        ))
    }
}

/// **The F3 sense margin**, the core [`enters_material`] and
/// [`ParallelNormal::sense`] share: `dir`'s unit component along the
/// outward normal, levered at `arm` once the arm is decided positive
/// (`geom_brep::EntersRead::EntersArm`).
fn sense_margin<T: Decide>(
    dir: Vec3<T>,
    normal: Vec3<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<Margin<T>, LeverEscalation> {
    departure_arm(arm, band)?;
    Ok(rise(dir, normal, arm))
}

/// **The first-order reading's arm gate** (`geom_brep::EntersRead::EntersArm`): the
/// arm a [`rise`] is levered at, decided definitely positive.
///
/// # Errors
///
/// [`LeverRung::Arm`] where the arm is collapsed, in band or poisoned.
pub fn departure_arm<T: Decide>(arm: Lever<T>, band: Band) -> Result<(), LeverEscalation> {
    crate::dihedral::decide_positive(EntersRead::EntersArm, Margin::of(arm.length()), band)
        .map_err(|e| LeverEscalation::arm(e.erased()))
}

/// **A direction's first-order rise off a plane**: `d̂·n̂·arm`, the
/// direction `dir` levered at `arm` against the plane's unit normal
/// `normal`, in metres.
#[must_use]
pub fn rise<T: Real>(dir: Vec3<T>, normal: Vec3<T>, arm: Lever<T>) -> Margin<T> {
    Margin::levered(dir.normalize().dot(normal), arm)
}

/// **`enters_material_order2`** — the second-order descent of the
/// sector trilean (C7/C12.2, M5 PR 9): where first-order data ties
/// (a departure direction exactly IN the reference plane — the
/// [`EntersMaterial::Tangent`] graze), classification descends one
/// order and asks which side the departure **curves** to.
///
/// Inputs are the departing curve's jet at the tie point: `deriv2`
/// the second derivative (raw carrier parameter), `speed_sq` =
/// `‖deriv‖²` (normalizing the parameterization out — the margin is
/// per arc length squared), `reference_normal` the reference side's
/// unit normal as a [`ReferenceNormal`] (a caller holding a FACE's
/// normal mints an [`OutwardNormal`] and converts, so the sense is
/// applied there), `arm` the caller-named lever arm in meters. The
/// margin is the **displacement the curvature difference induces at
/// the lever arm** (D4 ¶1, lever arm 1/κ discipline):
/// `½ · (deriv2·n̂ / speed_sq) · arm²` — the curvature COMPARISON of
/// the tied sectors (against a plane the partner curvature is zero,
/// so the difference is the departure's own normal curvature).
///
/// Same side convention as [`enters_material`]: curving along `+n̂`
/// ⇒ `Exits`, along `−n̂` ⇒ `Enters`, and an exactly-zero
/// second-order margin stays [`EntersMaterial::Tangent`] — the
/// caller keeps its typed refusal (never guess); an in-band margin
/// escalates (F6 — an osculating pair is a sliver at this ε).
///
/// The `tangent_*` predicate family: the K funnel's second genuinely
/// ill-conditioned crop, telemetry from birth (the PR 14 K-snapshot
/// reads these names).
///
/// # Errors
///
/// [`LeverEscalation`]: [`LeverRung::Arm`], predicate
/// `geom_brep::EntersRead::SectorOrder2Arm` (the collapsed-arm gate, the
/// dihedral.rs idiom), or [`LeverRung::Reading`], predicate
/// `geom_brep::EntersRead::SectorOrder2` (in-band or poisoned margin).
pub fn enters_material_order2<T: Decide>(
    deriv2: Vec3<T>,
    speed_sq: T,
    reference_normal: ReferenceNormal<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<EntersMaterial, LeverEscalation> {
    // The parting against a plane (`κ_b = 0`), normalized for speed after
    // the dot product, as an interval reading keeps it narrowest.
    decide_order2(
        Margin::sagitta(deriv2.dot(reference_normal.vec()) / speed_sq, arm),
        arm,
        band,
    )
}

/// **How far one curve stands past another it leaves tangent to, one
/// order down**: two curves leave a point along one tangent, bending
/// with curvature vectors `κ` and `κ_b` (per arc length squared, normal
/// to the tangent), and at arc length `l` along it the first stands
/// `(κ − κ_b)·û·l²/2` past the second toward the unit `u` (square to the
/// tangent). `bend` is the difference `κ − κ_b`, formed by the caller
/// before the dot product: where both bends share a factor (a germ's
/// `n̂ × t̂`, a reference normal), the caller differences the scalars
/// first, so an interval reading of that factor does not widen the
/// margin twice. Positive where the curve with `κ` stands past the one
/// with `κ_b` toward `u`. Its sign does not depend on `l`, which sets
/// only the size the margin is decided at: the lever is the caller's,
/// the shorter of the two curves' reaches where both are edges.
///
/// The one reading of a second-order parting between two sheets or
/// curves tangent at a point or along a line: a curve against a plane
/// (`κ_b` zero, [`enters_material_order2`]), two germs tied along one
/// tangent ([`tied_germ_turn`]), two carriers' normal sections along a
/// shared tangent, and the boolean's in-plane bound-against-bound and
/// wall-against-floor readings, each deciding the margin under its own
/// predicate.
#[must_use]
pub fn parting<T: Real>(bend: Vec3<T>, u: Vec3<T>, l: geom_core::Lever<T>) -> Margin<T> {
    Margin::sagitta(bend.dot(u), l)
}

/// **[`parting`]'s side against a reference normal**, decided: where
/// the bend difference `bend = κ − κ_b` carries the first curve past
/// the second along the reference normal it `Exits`, against it
/// `Enters`, and an exactly-zero parting is `Tangent` (the caller's
/// tie: never guess). The arm is gated first
/// (`geom_brep::EntersRead::SectorOrder2Arm`), the parting decided under
/// `geom_brep::EntersRead::SectorOrder2`.
///
/// # Errors
///
/// As [`enters_material_order2`].
pub fn parting_side<T: Decide>(
    bend: Vec3<T>,
    reference_normal: ReferenceNormal<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<EntersMaterial, LeverEscalation> {
    decide_order2(parting(bend, reference_normal.vec(), arm), arm, band)
}

/// The second-order verdict's two gates: the arm
/// (`geom_brep::EntersRead::SectorOrder2Arm`), then the margin
/// (`geom_brep::EntersRead::SectorOrder2`).
fn decide_order2<T: Decide>(
    margin: Margin<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<EntersMaterial, LeverEscalation> {
    parting_arm(arm.length(), band)?;
    Ok(
        match crate::dihedral::decide(EntersRead::SectorOrder2, margin, band)
            .map_err(|e| LeverEscalation::reading(e.erased()))?
        {
            Sign::Negative => EntersMaterial::Enters,
            Sign::Positive => EntersMaterial::Exits,
            Sign::Zero => EntersMaterial::Tangent,
        },
    )
}

/// **The second-order reading's arm gate**
/// (`geom_brep::EntersRead::SectorOrder2Arm`): the arm a [`parting`] is read at,
/// decided definitely positive.
///
/// # Errors
///
/// [`LeverRung::Arm`] where the arm is collapsed, in band or poisoned.
pub fn parting_arm<T: Decide>(arm: T, band: Band) -> Result<(), LeverEscalation> {
    crate::dihedral::decide_positive(EntersRead::SectorOrder2Arm, Margin::of(arm), band)
        .map_err(|e| LeverEscalation::arm(e.erased()))
}

/// Why [`tied_germ_turn`] gave no order.
#[derive(Clone, Copy, Debug)]
pub enum TiedGermsError {
    /// A germ's bend did not read: its section's surface is singular at
    /// the point (a cone's apex), has no implicit form, or meets the
    /// plane tangentially there.
    Singular,
    /// The arm or the second-order reading escalated.
    Lever(LeverEscalation),
}

/// **Two germs tied along one tangent, ordered one order down**: two
/// germs leave a point along the unit `t` in the plane whose unit
/// normal is `normal`, and `bends` say how fast each one's section
/// leaves `t` toward `normal × t` at unit speed
/// ([`crate::implicit_graph_acceleration`] in a plane,
/// [`crate::implicit_section_acceleration`] in a curved face's tangent
/// plane). Positive where germ 1 curves counterclockwise of germ 0 about
/// `normal`, Negative where clockwise, and Zero where they curve alike:
/// the caller's tie. The reading is [`parting_side`]'s, the
/// displacement the bends' difference makes at `arm`.
///
/// # Errors
///
/// [`TiedGermsError::Singular`] where a bend is poison or unbounded;
/// [`TiedGermsError::Lever`] where [`enters_material_order2`] escalates.
pub fn tied_germ_turn<T: Decide>(
    normal: Vec3<T>,
    t: Vec3<T>,
    bends: [T; 2],
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<Sign, TiedGermsError> {
    let bend = bends[1] - bends[0];
    if !bend.is_bounded() {
        return Err(TiedGermsError::Singular);
    }
    match parting_side(
        normal.cross(t) * bend,
        ReferenceNormal::of_germ(normal, t),
        arm,
        band,
    ) {
        Ok(EntersMaterial::Exits) => Ok(Sign::Positive),
        Ok(EntersMaterial::Enters) => Ok(Sign::Negative),
        Ok(EntersMaterial::Tangent) => Ok(Sign::Zero),
        Err(escalation) => Err(TiedGermsError::Lever(escalation)),
    }
}

/// The verdict of [`bends_into_material`]: which way a wall curves off
/// its tangent plane, relative to the wall's own material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WallBend {
    /// The wall curves toward its material side (a convex wall: a
    /// cylinder or a cone seen from outside, a ball). Near the point,
    /// the material lies wholly on the material side of the tangent
    /// plane.
    IntoMaterial,
    /// The wall curves away from its material (a concave wall: a round
    /// hole's or a conical socket's wall). The material wraps round the
    /// curve onto both sides of the tangent plane.
    OutOfMaterial,
    /// The wall's curvature sum is exactly zero: it osculates its
    /// tangent plane, and the second order cannot say.
    Flat,
}

/// Why [`bends_into_material`] gave no verdict.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum WallBendError {
    /// The surface's principal curvatures can disagree in sign (a
    /// torus's inner half is a saddle), so their sum certifies no side.
    Indefinite(geom::SurfaceKind),
    /// The surface's curvature has no reading yet, so no bend is read of
    /// it: a spheroid's.
    Unread(geom::SurfaceKind),
    /// The arm or the metered reading escalated.
    Lever(LeverEscalation),
}

/// **`bends_into_material`** — the wall's **material convexity** at `p`:
/// whether the surface curves off its tangent plane toward the side its
/// material is on, a second-order fact the first-order
/// [`enters_material`] cannot see (the tangent plane is the same for a
/// cylinder and for a round hole of the same radius; only the bend
/// relative to the material tells them apart).
///
/// The datum is the sum of the principal curvatures, read branch-free
/// from the implicit Hessian as the restricted trace
/// `tr H − n̂ᵀHn̂` over `|∇F|` — the trace
/// [`crate::implicit_max_normal_curvature`] reads too. A positive Hessian form bends the surface
/// toward `−∇F` (differentiate `F(c(t)) = 0` twice along a surface
/// curve: `∇F·c'' = −c'ᵀHc'`), so the sum is folded by `∇̂F · n_out`
/// (±1: which way the face's outward normal runs against the implicit
/// gradient) to read positive exactly when the wall bends into its
/// material. That makes the verdict chart-free: neither the surface's
/// parameterization nor a cone's nappe enters it.
///
/// The sum is a certificate only where the principal curvatures cannot
/// disagree in sign, so the kinds are matched rather than assumed:
/// - `Plane`: no curvature, [`WallBend::Flat`].
/// - `Cylinder`, `EllipticCylinder`, `Cone`: developable — the curvature along the ruling
///   is structurally zero, so the sum IS the one bend.
/// - `Sphere`: umbilic, both curvatures equal.
/// - `Torus`, `Spindle`, `Nurbs`, `Approx`: [`WallBendError::Indefinite`].
/// - `Spheroid`: both curvatures turn inward, and neither is read yet,
///   [`WallBendError::Unread`].
///
/// The margin is the displacement half the sum induces at `arm`
/// (`Margin::sagitta` of the mean curvature, D4 ¶1): the mean is never
/// more than the larger principal curvature, so the margin errs toward
/// escalation, never toward a verdict. An exactly-zero margin is
/// [`WallBend::Flat`] (the caller refuses; never guess); an in-band one
/// escalates.
///
/// # Errors
///
/// [`WallBendError::Indefinite`] for a kind whose curvature sum
/// certifies nothing; [`WallBendError::Unread`] for one whose curvature
/// is not read yet; [`WallBendError::Lever`] with predicate
/// `geom_brep::EntersRead::WallBendArm` (the collapsed-arm gate) or
/// `geom_brep::EntersRead::WallBend` (in-band or poisoned margin, e.g. on a cone's
/// axis).
pub fn bends_into_material<T: Decide>(
    surface: &geom::Surface<T>,
    p: geom_core::Point3<T>,
    outward_normal: OutwardNormal<T>,
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<WallBend, WallBendError> {
    match surface.kind() {
        geom::SurfaceKind::Plane => return Ok(WallBend::Flat),
        geom::SurfaceKind::Cylinder
        | geom::SurfaceKind::EllipticCylinder
        | geom::SurfaceKind::Cone
        | geom::SurfaceKind::Sphere => {}
        kind @ (geom::SurfaceKind::Torus
        | geom::SurfaceKind::Spindle
        | geom::SurfaceKind::Nurbs
        | geom::SurfaceKind::Approx) => {
            return Err(WallBendError::Indefinite(kind));
        }
        kind @ geom::SurfaceKind::Spheroid => {
            return Err(WallBendError::Unread(kind));
        }
    }
    crate::dihedral::decide_positive(EntersRead::WallBendArm, Margin::of(arm.length()), band)
        .map_err(|d| WallBendError::Lever(LeverEscalation::arm(d.erased())))?;
    let g = crate::implicit_gradient(surface, p);
    let (g_hat, g_norm) = g.direction_and_length();
    let trace = crate::implicit::implicit_restricted_trace(surface, p, g_hat);
    let fold = g_hat.dot(outward_normal.vec());
    let mean_into = trace / g_norm * fold / T::from_f64(2.0);
    let margin = Margin::sagitta(mean_into, arm);
    Ok(
        match crate::dihedral::decide(EntersRead::WallBend, margin, band)
            .map_err(|d| WallBendError::Lever(LeverEscalation::reading(d.erased())))?
        {
            Sign::Positive => WallBend::IntoMaterial,
            Sign::Negative => WallBend::OutOfMaterial,
            Sign::Zero => WallBend::Flat,
        },
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    use geom_core::test_support::fixture_lever;

    /// **A spheroid's wall is refused as unread**, on either side of it,
    /// and not as flat, as bending or as a kind that bends both ways.
    #[test]
    fn a_spheroids_wall_bend_is_unread() {
        let tol = Tol::witness();
        let s: geom::Surface<f64> = geom::Surface::Spheroid {
            frame: geom::Frame::new(
                geom_core::Point3::origin(),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
            radii: geom::SpheroidRadii::fixture(2.0, 1.0, tol),
        };
        let p = s.eval(0.3, 0.4);
        for sense in [crate::FaceSense::ALONG, crate::FaceSense::AGAINST] {
            let outward = crate::implicit::implicit_outward_normal(&s, sense, p);
            let got = bends_into_material(
                &s,
                p,
                outward,
                geom_core::Lever::session_box(),
                Band::linear(tol).unwrap(),
            );
            assert!(
                matches!(got, Err(WallBendError::Unread(geom::SurfaceKind::Spheroid))),
                "{got:?}"
            );
        }
    }

    /// Mirror check (F3): on a face whose outward normal is −z (a
    /// solid's bottom face — material above the face), the upward
    /// direction +z must classify as ENTERING material and −z as
    /// exiting. Any global sign flip in the primitive flips both.
    #[test]
    fn mirror_check_bottom_face() {
        // Bottom face, material above: chart normal +z on a
        // `sense == false` face — the bit is what makes it outward.
        let n_out = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::AGAINST);
        let up = Vec3::new(0.0, 0.0, 1.0);
        let e = enters_material(up, n_out, fixture_lever(1.0), band()).unwrap();
        assert_eq!(e, EntersMaterial::Enters);
        let e = enters_material(-up, n_out, fixture_lever(1.0), band()).unwrap();
        assert_eq!(e, EntersMaterial::Exits);
    }

    /// An in-plane direction is tangent; an oblique one classifies by
    /// its normal component's sign, metered by the arm.
    #[test]
    fn tangent_and_oblique() {
        let n_out = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        let t =
            enters_material(Vec3::new(1.0, 2.0, 0.0), n_out, fixture_lever(3.0), band()).unwrap();
        assert_eq!(t, EntersMaterial::Tangent);
        let o =
            enters_material(Vec3::new(1.0, 0.0, -1.0), n_out, fixture_lever(3.0), band()).unwrap();
        assert_eq!(o, EntersMaterial::Enters);
    }

    /// A collapsed lever arm escalates (never a silent verdict) and
    /// names the arm gate.
    #[test]
    fn collapsed_arm_escalates() {
        let n_out = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        let err = enters_material(n_out.vec(), n_out, fixture_lever(0.0), band()).unwrap_err();
        assert_eq!(
            (err.rung, err.diag.predicate),
            (LeverRung::Arm, Some(EntersRead::EntersArm.erased()))
        );
    }

    /// **The one re-quote door** quotes the reading an arm meters only
    /// on the arm's rung, refused with a tolerance that decides it, and
    /// for a decided arm only a reading whose rejection is the gate's own
    /// verdict, every margin minted by the gate's funnel. Rows: an exact
    /// zero, a poisoned arm and the reading's rung are returned
    /// unchanged; a zero-band arm quotes a zero-band reading and keeps its
    /// verdict; an in-band arm quotes an in-band or a zero-band reading
    /// and stays undecided; and at the band's edge a
    /// zero arm metering a reading a normal's in-band excess carries into
    /// the band (`|n| = 1 + 1e-9`) keeps its own margin, so the verdict
    /// never quotes an untagged one.
    #[test]
    fn only_a_reading_the_gates_verdict_pairs_with_is_re_quoted() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let gate = |m: f64| {
            crate::dihedral::decide_positive(EntersRead::EntersArm, Margin::of(m), band)
                .unwrap_err()
        };
        let read = |m: f64| {
            crate::dihedral::decide_positive(
                geom_core::test_support::StandIn::Reading,
                Margin::of(m),
                band,
            )
            .map_err(geom_core::Escalation::erased)
            .unwrap_err()
        };
        let unit = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        let unchanged = [
            (
                "exact zero",
                enters_material(unit.vec(), unit, fixture_lever(0.0), band).unwrap_err(),
            ),
            (
                "poisoned arm",
                enters_material(unit.vec(), unit, fixture_lever(f64::NAN), band).unwrap_err(),
            ),
            ("reading's rung", LeverEscalation::reading(read(5e-9))),
            (
                "zero arm, in-band reading",
                LeverEscalation::arm(gate(1e-9).erased()),
            ),
        ];
        for (row, escalation) in unchanged {
            assert_eq!(
                escalation.quoting_reading(read(1e-9 * (1.0 + 1e-9))),
                escalation,
                "{row}: {escalation:?}"
            );
        }
        let (zero, in_band) = (
            LeverEscalation::arm(gate(5e-10).erased()),
            LeverEscalation::arm(gate(5e-9).erased()),
        );
        assert!(
            zero.collapsed_arm().is_some() && in_band.collapsed_arm().is_none(),
            "{zero:?} {in_band:?}"
        );
        for (row, escalation, reading) in [
            ("zero arm, zero-band reading", zero, read(4e-10)),
            ("in-band arm, in-band reading", in_band, read(4e-9)),
            ("in-band arm, zero-band reading", in_band, read(4e-10)),
        ] {
            let quoted = escalation.quoting_reading(reading);
            assert_eq!(
                (quoted.rung(), quoted.diag(), quoted.refused),
                (LeverRung::Arm, reading, escalation.refused),
                "{row}: {escalation:?}"
            );
        }
    }

    /// `dir`'s length is never read, only its direction, so a finite
    /// `dir` classifies the same at every magnitude, and a `dir` whose
    /// length is not a number escalates rather than collapsing to a
    /// definite `Tangent`.
    #[test]
    fn dir_classifies_by_direction_at_every_finite_magnitude() {
        let n_out = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        for k in [1e-310, 1e-170, 1.0, 1e160, 1e200, 1e307] {
            for (dz, want) in [
                (-1e-3, EntersMaterial::Enters),
                (1e-3, EntersMaterial::Exits),
                (0.0, EntersMaterial::Tangent),
            ] {
                let dir = Vec3::new(k, 0.0, dz * k);
                assert_eq!(
                    enters_material(dir, n_out, fixture_lever(1.0), band()).ok(),
                    Some(want),
                    "dir {dir:?} classifies by its direction"
                );
            }
        }
        let err = enters_material(
            Vec3::new(f64::INFINITY, 0.0, -1.0),
            n_out,
            fixture_lever(1.0),
            band(),
        )
        .unwrap_err();
        assert_eq!(
            (err.rung, err.diag.predicate),
            (LeverRung::Reading, Some(EntersRead::Enters.erased())),
            "an infinite dir escalates"
        );
    }

    /// A poisoned direction (zero vector normalizes to NaN) escalates
    /// through the margin, never classifies.
    #[test]
    fn zero_dir_escalates() {
        let n_out = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        let err = enters_material(Vec3::zero(), n_out, fixture_lever(1.0), band()).unwrap_err();
        assert_eq!(
            (err.rung, err.diag.predicate),
            (LeverRung::Reading, Some(EntersRead::Enters.erased()))
        );
    }

    /// `bends_into_material` on every kind it reads, both ways round:
    /// a wall whose outward normal runs with the implicit gradient
    /// (a cylinder, a cone on either nappe, a ball, seen from outside)
    /// bends into its material, and the same wall with the material
    /// across it (a hole, a socket, a cavity) bends out of it. A plane
    /// is flat; a torus is refused rather than read.
    #[test]
    fn wall_bend_reads_the_material_side() {
        use geom::Surface;
        use geom_core::Point3;
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let o = Point3::origin();
        let half = 0.5f64.atan();
        let walls: [(&str, Surface<f64>, Point3<f64>); 5] = [
            (
                "cylinder",
                Surface::Cylinder {
                    frame: geom::Frame::new(o, z, x),
                    radius: geom::Radius::fixture(0.5, geom_core::Tol::witness()),
                },
                Point3::new(0.0, 0.5, 0.3),
            ),
            (
                "cone, the apex below",
                Surface::Cone {
                    frame: geom::Frame::new(o, z, x),
                    slope: geom::ConeSlope::fixture(0.5f64),
                },
                Point3::new(0.0, 0.5, 1.0),
            ),
            (
                "cone, the mirror nappe",
                Surface::Cone {
                    frame: geom::Frame::new(o, z, x),
                    slope: geom::ConeSlope::fixture_half_angle(half),
                },
                Point3::new(0.5, 0.0, -1.0),
            ),
            (
                "sphere",
                Surface::Sphere {
                    frame: geom::Frame::new(o, z, x),
                    radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
                },
                Point3::new(0.0, 2.0, 0.0),
            ),
            (
                "plane",
                Surface::Plane {
                    frame: geom::Frame::new(o, z, x),
                },
                Point3::new(0.3, 0.2, 0.0),
            ),
        ];
        for (label, surface, p) in &walls {
            let (surface, p) = (surface, *p);
            let g = crate::implicit_gradient(surface, p).normalize();
            for (sense, want) in [
                (true, WallBend::IntoMaterial),
                (false, WallBend::OutOfMaterial),
            ] {
                let want = if *label == "plane" {
                    WallBend::Flat
                } else {
                    want
                };
                let n_out = OutwardNormal::from_chart(g, crate::FaceSense::of_same_sense(sense));
                let got = bends_into_material(
                    surface,
                    p,
                    n_out,
                    geom_core::test_support::fixture_lever(1.0),
                    band(),
                );
                assert_eq!(got, Ok(want), "{label}, sense {sense}");
            }
        }
        let torus = Surface::Torus {
            frame: geom::Frame::new(o, z, x),
            ring: geom::RingTorus::fixture(2.0, 0.5, geom_core::Tol::witness()),
        };
        let p = Point3::new(2.5, 0.0, 0.0);
        let n_out = OutwardNormal::from_chart(x, crate::FaceSense::ALONG);
        assert_eq!(
            bends_into_material(
                &torus,
                p,
                n_out,
                geom_core::test_support::fixture_lever(1.0),
                band()
            ),
            Err(WallBendError::Indefinite(geom::SurfaceKind::Torus))
        );
        let (_, cylinder, p) = &walls[0];
        let err = bends_into_material(
            cylinder,
            *p,
            n_out,
            geom_core::test_support::fixture_lever(0.0),
            band(),
        )
        .unwrap_err();
        let WallBendError::Lever(e) = err else {
            panic!("a collapsed arm is a lever escalation: {err:?}");
        };
        assert_eq!(
            (e.rung, e.diag.predicate),
            (LeverRung::Arm, Some(EntersRead::WallBendArm.erased()))
        );
    }

    /// The same read at `T = Interval`: a cylinder seen from outside
    /// and as a hole, and a cone on its mirror nappe, decide as at
    /// `f64`, their enclosures clear of the band.
    #[test]
    fn wall_bend_reads_the_material_side_at_interval() {
        use geom::Surface;
        use geom_core::{Interval, Point3};
        let i = Interval::from_f64;
        let v = |x, y, z| Vec3::new(i(x), i(y), i(z));
        let (x, z) = (v(1.0, 0.0, 0.0), v(0.0, 0.0, 1.0));
        let o = Point3::new(i(0.0), i(0.0), i(0.0));
        let walls = [
            (
                "cylinder",
                Surface::Cylinder {
                    frame: geom::Frame::new(o, z, x),
                    radius: geom::Radius::fixture(i(0.5), geom_core::Tol::witness()),
                },
                Point3::new(i(0.0), i(0.5), i(0.3)),
            ),
            (
                "cone, the mirror nappe",
                Surface::Cone {
                    frame: geom::Frame::new(o, z, x),
                    slope: geom::ConeSlope::fixture(i(0.5)),
                },
                Point3::new(i(0.5), i(0.0), i(-1.0)),
            ),
        ];
        for (label, surface, p) in &walls {
            let g = crate::implicit_gradient(surface, *p).normalize();
            for (sense, want) in [
                (true, WallBend::IntoMaterial),
                (false, WallBend::OutOfMaterial),
            ] {
                let n_out = OutwardNormal::from_chart(g, crate::FaceSense::of_same_sense(sense));
                let got = bends_into_material(
                    surface,
                    *p,
                    n_out,
                    geom_core::test_support::fixture_lever(i(1.0)),
                    band(),
                );
                assert_eq!(got, Ok(want), "{label}, sense {sense}");
            }
        }
    }

    /// **A normal decided parallel reads its sense with no `Tangent`.**
    /// The proof carries the band and the zero sine it was decided on;
    /// its sense follows the face's sense bit, with the margin it read;
    /// a normal clear of the line is oblique, with its sine; and an arm
    /// too short to read the sense (both the sine and the cosine at 45°
    /// in a zero band of 1.1 over an arm of 1.4) is the nonzero gate's
    /// rejection, keeping the margin.
    #[test]
    fn a_normal_decided_parallel_reads_its_sense_through_the_nonzero_gate() {
        let up = Vec3::new(0.0, 0.0, 1.0);
        for band in [
            band(),
            Band::new(1e-12, 1e-11).unwrap(),
            Band::new(1e-3, 2e-3).unwrap(),
        ] {
            for (bit, want, cos) in [
                (true, ParallelSense::Exits, 1.0),
                (false, ParallelSense::Enters, -1.0),
            ] {
                let n = OutwardNormal::from_chart(up, crate::FaceSense::of_same_sense(bit));
                let NormalAlignment::Parallel(p) = normal_alignment(
                    geom_core::test_support::StandIn::Reading,
                    up,
                    n,
                    fixture_lever(2.0),
                    band,
                )
                .unwrap() else {
                    panic!("{band:?}, {bit}: parallel");
                };
                assert_eq!(p.band(), band);
                assert_eq!(p.margin(), MarginDiag::value(0.0));
                assert_eq!(p.sense().unwrap(), (want, MarginDiag::value(2.0 * cos)));
            }
            let x = OutwardNormal::from_chart(Vec3::new(1.0, 0.0, 0.0), crate::FaceSense::ALONG);
            assert!(matches!(
                normal_alignment(geom_core::test_support::StandIn::Reading, up, x, fixture_lever(2.0), band).unwrap(),
                NormalAlignment::Oblique(m) if m == MarginDiag::value(2.0)
            ));
        }
        let short = Band::new(1.1, 1.3).unwrap();
        let s = 0.5f64.sqrt();
        let dir = Vec3::new(s, s, 0.0);
        let x = OutwardNormal::from_chart(Vec3::new(1.0, 0.0, 0.0), crate::FaceSense::ALONG);
        let NormalAlignment::Parallel(p) = normal_alignment(
            geom_core::test_support::StandIn::Reading,
            dir,
            x,
            fixture_lever(1.4),
            short,
        )
        .unwrap() else {
            panic!("the sine 0.99 reads zero");
        };
        let diag = p.sense().unwrap_err().diag();
        assert_eq!(diag.predicate, Some(EntersRead::Enters.erased()));
        assert_eq!(diag.margin.rejected_sign(), Some(Sign::Zero));
    }
}
