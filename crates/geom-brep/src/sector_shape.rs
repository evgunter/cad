//! The **sector-shape** predicates of a corner: a face's corner at a
//! vertex, between two bounding chords leaving the vertex, read about
//! the face's outward normal there. Three rungs decide it, one metering
//! arm, one wideness verdict and one subdivision direction
//! ([`sector_shape`]), and [`corner_shape`] reads a corner whose bounds
//! the face wraps a full turn round.
//!
//! # The inputs
//!
//! A corner is given as its two bounds' unit directions out of the
//! vertex, the corner's arm ([`CornerArm`], the lesser of the two
//! bounds' reaches from the vertex, at each bound), and the face's
//! [`OutwardNormal`] at the vertex. `own` is the corner's own bound, its
//! counter-clockwise-**last**, and `next` the counter-clockwise-**first**:
//! the corner's interior directions sweep from `next` counter-clockwise
//! about the normal to `own`. The rungs read the bounds as given and the
//! normal's sense as it stands; they apply no sense of their own. Every
//! rung decides through the arm's both-bounds door
//! ([`CornerArm::decide`]): once where the arm is exact, else at both its
//! bounds, a verdict only where they agree.
//!
//! # What each rung decides
//!
//! 1. **Is the corner metered at all?** The arm is positive
//!    ([`sector_arm`]); an arm whose bounds are not finite numbers is
//!    refused as such, and a non-positive arm is a degenerate corner,
//!    refused typed.
//! 2. **Is the corner convex (< 180°)?** `sin θ = (b̂ × â)·n` metered at
//!    the arm. Positive: the corner is convex and one entry reads it
//!    (`bisector` is `None`).
//! 3. **If not definitely convex, where is it subdivided?** Definite
//!    reflex ⇒ `−normalize(â + b̂)`, the bisector of the reflex span; the
//!    straight band (θ ≈ π, where `â + b̂` collapses) ⇒ `n × b̂`, 90° into
//!    the interior. θ ≈ 0 or ≈ 2π between two distinct edges is a spike,
//!    ill-conditioned, and refused rather than guessed; between the two
//!    ends of one orbit half-edge (`full_circle`, a strut vertex) it is
//!    the legitimate full-circle sector and takes the 90° direction.
//!
//! **The full turn.** Where the caller's structure says the face wraps a
//! full turn round the bounds ([`CornerBounds::SlitTip`]: two coincident
//! edges at a slit's tip, or one edge walked out and straight back at a
//! wrap edge's tip), the spike reading is that turn: [`corner_shape`]
//! returns it ([`FullTurn`]), cut at its three quarters
//! ([`TurnOrder::quarter_fractions`]). Which refusals read as the turn
//! is one rule, [`reads_slit_tip_turn`].
//!
//! **Where the rungs do not apply.** They assume the face has a tangent
//! plane at the vertex. At a cone's apex it has none: the interior is
//! the fan of rulings between the bounds at every width, not the
//! positive cone of the bounds, so rungs 2 and 3 answer nothing about
//! it. A reader of such a corner takes [`sector_arm`] and the
//! [`CornerArm`] from here and reads the window itself, and takes a
//! window of no width at [`CornerBounds::SlitTip`] bounds as the whole
//! turn by [`reads_slit_tip_turn`].
//!
//! # Why convex subdivision
//!
//! A face with a tangent plane at the vertex is planar there to first
//! order, so a corner's interior is exactly the positive cone of its two
//! bounding directions **iff its angle is < 180°**: then the bounds'
//! sides of any plane through the vertex decide every interior
//! direction's side (a positive combination of two same-side vectors
//! stays on that side), and one entry suffices. At ≥ 180° the cone
//! argument fails, the interior can cross the plane while both bounds
//! sit on one side, so the corner is split at an interior direction into
//! two corners each < 180°, which restores it. The book's
//! store-twice-with-bisector is this convex subdivision; the paper's
//! complement-and-negate at 180° (interior-vector sign past it) answers
//! point membership, not side classification, and offers no cone
//! argument.
//!
//! The subdivision direction need not be the exact bisector: any
//! interior direction with both sub-angles < 180° is valid, which is
//! what makes `n × b̂` sound throughout the straight band. So the
//! wideness verdict has **no escalation cliff**: subdividing is sound at
//! every angle (a convex corner subdivided is merely redundant), so a
//! zero or in-band reading of rung 2 takes the subdivision path. That is
//! the deliberate posture of this one predicate; rung 3's spike
//! refusal, and every side verdict a caller takes over the entries,
//! stay strict.
//!
//! # Which scalars the rungs are symmetric for
//!
//! Rung 3's reflex bisector sums `â + b̂` and its straight margin reads
//! `â · b̂`; each is the same bits with its two operands swapped at the
//! scalars below, so a caller that names its bounds in the other order
//! reads the same margins.
//!
//! - **`f64`, and the recording scalar `geom_core::k_stats::Probe`
//!   (an `f64` newtype): proven.** [`Vec3::dot`] is the fixed
//!   association `((x·x′) + (y·y′)) + (z·z′)`, so swapping the
//!   arguments commutes each product and permutes nothing in the sum;
//!   IEEE `*` and `+` are commutative on `f64` at every finite input,
//!   ±0 included. `geom_core`'s `dot_symmetry_bit_exact` proptest pins
//!   it (over `1.0e-3..1.0e3`, so 0, −0, inf and subnormals are argued
//!   rather than sampled). The one gap is NaN, whose payload
//!   propagation is not specified bitwise: the rungs take unit
//!   directions ([`UnitVec3`], squared at their construction), whose
//!   components are not NaN where the direction was built from a finite
//!   vector, and a reach that is not a finite length fails rung 0
//!   ([`SectorFault::NonFiniteChord`]); a direction squared from a NaN
//!   vector is not ruled out here.
//! - **`geom_core::Interval`: NOT proven.** It is also a [`Decide`]
//!   scalar, and its `Add`/`Mul` delegate to the enclosure backend,
//!   whose bit-level commutativity is asserted nowhere in-tree. Closing
//!   it needs a `Vec3<Interval>` analogue of `dot_symmetry_bit_exact` in
//!   `geom-core`. A divergence would be an enclosure differing in its
//!   last bit, not a verdict changing.
//!
//! # One K name per rung
//!
//! The three rungs emit `SectorRead::Arm`, `SectorRead::Reflex` and
//! `SectorRead::Straight`, **one name each, spelled here and nowhere else**:
//! a reader that wants one of these margins calls [`sector_shape`] (or
//! [`sector_arm`]). The names are private to this module, so no other
//! file can import one; a crate's own guard row reads its sources for
//! the quoted form (this crate's is `the_rungs_are_decided_in_one_place`
//! below). The ruling that pooled the per-reader names into these three,
//! and its evidence, is `docs/K-REPORT.md`'s census note (2026-08-19).

use crate::{EdgeReach, LeverBounds, OutwardNormal, SideLength};
use geom_core::k_stats::gate_rejection;
use geom_core::{
    Band, Decide, Decided, Indeterminate, Lever, Margin, Real, Sign, SizedPass, UnitVec3, Vec3,
};

geom_core::decisions! {
    /// The shape of a face's corner, rung by rung.
    pub enum SectorRead {
        /// The corner's arm is positive.
        Arm,
        /// The corner is convex.
        Reflex,
        /// A corner that reads neither convex nor reflex is straight,
        /// or a spike.
        Straight,
        /// The arm's two readings disagree.
        ArmStraddle,
        /// The convexity's two readings disagree.
        ReflexStraddle,
        /// The straightness's two readings disagree.
        StraightStraddle,
    }
}

/// What the rung named `predicate` decides, in the words a flip report
/// states; `None` for a name that is not one of the three or their
/// straddles.
pub fn rung_words(predicate: geom_core::Predicate) -> Option<&'static str> {
    Some(match geom_core::decision::Decision::of(predicate)? {
        SectorRead::Arm | SectorRead::ArmStraddle => SectorRung::Arm.subject(),
        SectorRead::Reflex | SectorRead::ReflexStraddle => "whether a corner is convex or reflex",
        SectorRead::Straight | SectorRead::StraightStraddle => {
            SectorRung::Straight { full_circle: false }.subject()
        }
    })
}

/// **A corner's arm**: the lever of a verdict on the turn between a
/// corner's two bounds out of its vertex, used over the part where both
/// run (`crates/geom-core/README.md`, "The consumed extent"): the lesser
/// of the two bounds' reaches, at each bound ([`LeverBounds::min`]),
/// exact where both are.
///
/// It is built from the corner's two bounds' reaches read at one point
/// ([`Self::of`]: an unplaced reach, or a reach placed there from another
/// point, the gap between their rays carried into every reading), or
/// from one reach both bounds run ([`Self::of_one`]). A reading at the
/// arm is the turn between two directions out of the vertex times a
/// length: between two line bounds it is how far one bound's far point
/// stands off the other's line, and a Zero says nothing parts over the
/// part where both run. Between curved bounds it is neither: the edges
/// leave their tangents, so a definite sign or a Zero there is the
/// tangents' turn at a far distance, no point's stand-off
/// (`work/lever/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`).
/// A verdict used over more (a whole face, a whole edge) reads the
/// extent it is used over, not this.
///
/// The arm is read only through its named readings
/// ([`Self::decide_levered`], [`Self::decide_parting`]), never as one
/// length:
///
/// ```compile_fail,E0616
/// let arm: geom_brep::sector_shape::CornerArm<f64> = todo!();
/// let _ = arm.bounds;
/// ```
///
/// nor through a closure handed one of its bounds:
///
/// ```compile_fail,E0624
/// use geom_brep::SectorRead;
/// let arm: geom_brep::sector_shape::CornerArm<f64> = todo!();
/// let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
/// let _ = arm.decide((SectorRead::Arm, SectorRead::ArmStraddle), |l| geom_core::Margin::levered(1.0, l), band);
/// ```
///
/// and an unplaced reach's bounds leave it only through its listed seam
/// ([`EdgeReach::outside_the_arm`]), a placed one's not at all:
///
/// ```compile_fail,E0599
/// let reach: geom_brep::EdgeReach<f64> = todo!();
/// let _ = reach.bounds();
/// ```
///
/// ```compile_fail,E0599
/// let reach: geom_brep::PlacedReach<f64> = todo!();
/// let _ = reach.outside_the_arm();
/// ```
///
/// Stable rustdoc does not check a `compile_fail` block's error code,
/// so each block above has a twin that compiles, differing only by its
/// forbidden line (the public door in its place), and so fails for
/// that line alone:
///
/// ```no_run
/// use geom_brep::SectorRead;
/// let arm: geom_brep::sector_shape::CornerArm<f64> = todo!();
/// let _ = arm.decide_levered((SectorRead::Arm, SectorRead::ArmStraddle), 1.0, geom_core::Band::new(1e-9, 1e-8).unwrap());
/// ```
///
/// ```no_run
/// use geom_brep::SectorRead;
/// let arm: geom_brep::sector_shape::CornerArm<f64> = todo!();
/// let band = geom_core::Band::new(1e-9, 1e-8).unwrap();
/// let _ = arm.decide_levered((SectorRead::Arm, SectorRead::ArmStraddle), 1.0, band);
/// ```
///
/// ```no_run
/// let reach: geom_brep::EdgeReach<f64> = todo!();
/// let _ = reach.outside_the_arm();
/// ```
///
/// ```no_run
/// let reach: geom_brep::PlacedReach<f64> = todo!();
/// let _ = reach.at();
/// ```
#[derive(Clone, Copy, Debug)]
pub struct CornerArm<T: Real> {
    bounds: LeverBounds<T>,
    /// Both reaches it was built from are finite lengths.
    finite: bool,
    /// Either reach's chord underflowed the format.
    underflowed: bool,
    /// The gap between the two reaches' rays
    /// ([`EdgeReach::placed_at`]): none where both leave the vertex.
    gap: Option<T>,
    /// How far the two rays can stand from the true ones
    /// ([`EdgeReach::drifting`]): none where both are exact.
    drift: Option<crate::RayDrift<T>>,
}

/// A reach a corner's arm is built of: an unplaced one or a placed one
/// ([`CornerArm::of`]).
pub trait ArmSide<T: Real>: Into<SideLength<T>> + Copy {}
impl<T: Real> ArmSide<T> for EdgeReach<T> {}
impl<T: Real> ArmSide<T> for crate::PlacedReach<T> {}

impl<T: Real> CornerArm<T> {
    /// **The arm of the corner between two bounds with reaches `own` and
    /// `next`**, each unplaced or placed at the corner: the lesser at each
    /// bound. Two unplaced reaches leave the corner's one point and have no
    /// gap; where one is placed, the gap between the two rays is carried.
    ///
    /// # Panics
    ///
    /// Where the two are read at different points. Every caller pairs two
    /// departures of one vertex, or places a reach at the corner's point
    /// first, so only a kernel bug reaches it (`docs/DESIGN.md`,
    /// `[failure]`: a state that can only be a kernel bug panics).
    #[must_use]
    pub fn of(own: impl ArmSide<T>, next: impl ArmSide<T>) -> Self {
        let (own, next): (SideLength<T>, SideLength<T>) = (own.into(), next.into());
        let (p, q) = (own.read_at(), next.read_at());
        assert!(
            matches!((p, q), (Some(p), Some(q)) if crate::extent::same_point(p, q)),
            "a corner's arm from two reaches read at different points: {p:?} and {q:?}"
        );
        let (a, b) = (own.bounds(), next.bounds());
        Self {
            bounds: a.min(b),
            finite: a.is_finite() && b.is_finite(),
            underflowed: own.underflowed() || next.underflowed(),
            gap: own.corner_gap(next),
            drift: own.drift_with(next),
        }
    }

    /// The arm of a corner both of whose bounds run one reach (a wedge
    /// about a line edge, both its sheets the edge's whole length).
    #[must_use]
    pub fn of_one(reach: EdgeReach<T>) -> Self {
        let side: SideLength<T> = reach.into();
        Self {
            bounds: side.bounds(),
            finite: side.bounds().is_finite(),
            underflowed: side.underflowed(),
            gap: None,
            drift: None,
        }
    }

    /// The arm stated outright, for a row with no corner to read.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn fixture(bounds: LeverBounds<T>) -> Self {
        Self {
            bounds,
            finite: bounds.is_finite(),
            underflowed: false,
            gap: None,
            drift: None,
        }
    }
}

impl<T: Decide> CornerArm<T> {
    /// **A reading at the arm, through the both-bounds door**
    /// ([`decide_at_lever`](crate::decide_at_lever)): `margin` at the arm
    /// where it is exact, else at both bounds, a verdict only where they
    /// agree, their straddle under `names.1`; where a reach was placed at
    /// the corner from another point, its gap carried
    /// ([`EdgeReach::placed_at`]), and where a bound's direction is known only
    /// within an error, that ([`EdgeReach::drifting`]). Private: a caller outside this module
    /// names the reading it takes ([`Self::decide_levered`],
    /// [`Self::decide_parting`]), so no closure outside it is handed a
    /// bound of the arm.
    fn decide<N: geom_core::Names>(
        self,
        names: (N, N),
        margin: impl Fn(Lever<T>) -> Margin<T>,
        band: Band,
    ) -> Result<Decided, N::Escalation> {
        let off = |l: Lever<T>| crate::RayDrift::past(self.drift, self.gap, l.length());
        crate::extent::decide_at_lever_astray(names, self.bounds, off, margin, band)
    }

    /// **The dimensionless `x` levered at the arm**, decided with the
    /// margin it was decided on, through the both-bounds door.
    ///
    /// # Errors
    ///
    /// As [`decide_at_lever`](crate::decide_at_lever).
    pub fn decide_levered_reading<N: geom_core::Names>(
        self,
        names: (N, N),
        x: T,
        band: Band,
    ) -> Result<Decided, N::Escalation> {
        self.decide(names, |arm| Margin::levered(x, arm), band)
    }

    /// The dimensionless `x` levered at the arm, its sign
    /// ([`Self::decide_levered_reading`]).
    ///
    /// # Errors
    ///
    /// As [`decide_at_lever`](crate::decide_at_lever).
    pub fn decide_levered<N: geom_core::Names>(
        self,
        names: (N, N),
        x: T,
        band: Band,
    ) -> Result<Sign, N::Escalation> {
        self.decide_levered_reading(names, x, band).map(|d| d.sign)
    }

    /// **How far two curves leaving along one ray part at the arm, one
    /// order down**: the sagitta of their bend difference `bend` along
    /// `u` ([`crate::parting`]), its sign.
    ///
    /// # Errors
    ///
    /// As [`decide_at_lever`](crate::decide_at_lever).
    pub fn decide_parting<N: geom_core::Names>(
        self,
        names: (N, N),
        (bend, u): (Vec3<T>, Vec3<T>),
        band: Band,
    ) -> Result<Sign, N::Escalation> {
        self.decide(names, |l| crate::parting(bend, u, l), band)
            .map(|d| d.sign)
    }
}

/// Which rung of [`sector_shape`] refused: the refusal's words and what
/// the rung passes on. Rung 2 (convexity) never refuses, since an
/// undecided reading of it falls through to rung 3.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    any(test, feature = "test-support"),
    derive(strum::EnumDiscriminants),
    strum_discriminants(name(SectorRungKind), derive(strum::EnumIter), doc(hidden))
)]
pub enum SectorRung {
    /// Rung 1: the corner's arm is a positive length.
    Arm,
    /// Rung 3: the corner is straight, not a spike.
    Straight {
        /// The two bounds are one orbit half-edge (a strut vertex),
        /// where a reading of θ ≈ 0 or ≈ 2π is legitimate too.
        full_circle: bool,
    },
}

impl SectorRung {
    /// What the rung decides, as a clause with no colon or dash of its
    /// own.
    #[must_use]
    pub const fn subject(self) -> &'static str {
        match self {
            Self::Arm => "whether a corner's edges are long enough to measure its angle over",
            Self::Straight { .. } => "whether a corner is straight or folds back on itself",
        }
    }
}

/// Why [`sector_shape`] refused.
///
/// Two causes, kept apart because their recourses are different
/// sentences: a bound whose reach is not a NUMBER is not a coincidence
/// at any tolerance and no tolerance lever reaches it, while everything
/// the rungs themselves refuse is a band question carrying a classifier
/// payload.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SectorFault {
    /// A bound's reach is not a finite number at one of its bounds: its
    /// edge's far end overflows the format (past ~1e154), or a
    /// coordinate is not a number. Carries nothing: which bound it was
    /// is not a distinction a caller can act on, and the recourse is the
    /// same either way.
    NonFiniteChord,
    /// A bound's chord from the vertex underflowed out of the format: a
    /// nonzero vector whose plain norm reads zero. Distinct from a short
    /// arm's refusal on purpose: no tolerance lever reaches it, since its
    /// length is zero at every band.
    UnderflowedChord,
    /// A rung refused or escalated.
    Rung {
        /// Which rung.
        rung: SectorRung,
        /// The rung's diagnostics, named by the rung.
        diag: Indeterminate,
    },
}

/// What the sector-shape rungs decided about one corner.
#[derive(Clone, Copy, Debug)]
pub struct SectorShape<T: Real> {
    /// Unit direction of the sector's own bound (CCW-last).
    pub unit_own: UnitVec3<T>,
    /// Unit direction of the next bound (CCW-first).
    pub unit_next: UnitVec3<T>,
    /// `None` when the corner is definitely convex (one entry
    /// suffices); otherwise the interior direction the sector is
    /// convexly subdivided at.
    pub bisector: Option<UnitVec3<T>>,
}

/// Climbs the three rungs for one sector (module docs).
///
/// `own` and `next` are the bounds' unit directions out of the vertex,
/// and `arm` the corner's arm, built from their two reaches
/// ([`CornerArm::of`]). Every rung decides through the arm's both-bounds
/// door, so a rung whose two readings disagree refuses as their
/// straddle. `normal` is the face's [`OutwardNormal`] at the base
/// vertex, its sense already folded in; the bounds are in the orbit
/// order that sense describes, so the rungs apply no sense of their own
/// (a second factor would read every convex corner as reflex).
/// `full_circle` says the two bounds are the SAME orbit half-edge (a
/// strut vertex), which is what makes a θ ≈ 0 / ≈ 2π reading
/// legitimate rather than a spike.
///
/// **Rung 0: are the arm's bounds NUMBERS?** Asked before rung 1,
/// because an overflowed reach (`∞`) is maximally definite to the
/// funnel, and a non-finite arm would pass rung 1 with no length behind
/// it. A reach read through the chord's prescale
/// ([`EdgeReach::of_chord`]) keeps a chord whose squares underflow, so
/// that end of the format is no rung-0 question: such a chord is a
/// short arm, which rung 1 refuses as one.
///
/// **Point-scalar gate.** At `T = Interval` rung 0 does not bite:
/// `Interval::is_poison` is `is_nai() || is_empty()`, and an overflowed
/// enclosure answers finite. No live caller instantiates this body at
/// `Interval` past a finite reach; see `geom_core::is_finite_length`.
///
/// # Errors
///
/// [`SectorFault::NonFiniteChord`] when a bound of the arm is not a
/// finite number; otherwise [`SectorFault::Rung`] named by the rung that
/// produced it: the funnel's escalation, the straddle of its two
/// readings, or, for a definite verdict the rung does not admit
/// (non-positive arm; a spike between distinct edges), the gate's
/// rejection carrying the decided margin, on the frame's log.
pub fn sector_shape<T: Decide>(
    (own, next): (UnitVec3<T>, UnitVec3<T>),
    arm: CornerArm<T>,
    normal: OutwardNormal<T>,
    full_circle: bool,
    band: Band,
) -> Result<SectorShape<T>, SectorFault> {
    sector_arm(arm, band)?;
    let (a, b) = (own.get(), next.get());
    // Wideness: sin θ = (b̂ × â)·n metered at the arm. Positive ⇒
    // convex; negative ⇒ reflex; zero-band ⇒ disambiguate by cosine
    // (for unit bounds sin and cos cannot both vanish, so the second
    // margin is definite whenever the first is not).
    let n = normal.vec();
    let reflex = arm.decide_levered(
        (SectorRead::Reflex, SectorRead::ReflexStraddle),
        b.cross(a).dot(n),
        band,
    );
    let bisector = match reflex {
        Ok(Sign::Positive) => None,
        // Definite reflex, θ ∈ (π, 2π): symmetric in the two bounds at
        // the scalars the module docs name. The collapse â + b̂ → 0
        // happens only at θ → π, which lands in the Zero band below.
        Ok(Sign::Negative) => Some(UnitVec3::squared(-(a + b))),
        Ok(Sign::Zero) | Err(_) => {
            let rung = SectorRung::Straight { full_circle };
            let straight = arm
                .decide(
                    (SectorRead::Straight, SectorRead::StraightStraddle),
                    |l| Margin::levered(a.dot(b), l),
                    band,
                )
                .map_err(refused(rung))?;
            // A one-edge orbit admits every definite reading: θ ≈ π, or
            // θ ≈ 0 / ≈ 2π, the legitimate full-circle sector. Between
            // two distinct edges only θ ≈ π (a negative `cos θ`) is a
            // corner; a spike has no interior direction to guess.
            if !full_circle && straight.sign != Sign::Negative {
                return Err(refused(rung)(gate_rejection(
                    SectorRead::Straight,
                    straight,
                    band,
                    SizedPass::Negative,
                )));
            }
            // 90° into the interior, valid throughout the band.
            Some(UnitVec3::squared(n.cross(b)))
        }
    };
    Ok(SectorShape {
        unit_own: own,
        unit_next: next,
        bisector,
    })
}

/// Rungs 0 and 1 of [`sector_shape`]: the arm's bounds are numbers, and
/// the arm is positive at both.
///
/// # Errors
///
/// As [`sector_shape`]'s first two rungs.
pub fn sector_arm<T: Decide>(arm: CornerArm<T>, band: Band) -> Result<(), SectorFault> {
    if !arm.finite {
        return Err(SectorFault::NonFiniteChord);
    }
    if arm.underflowed {
        return Err(SectorFault::UnderflowedChord);
    }
    // A length, which no direction's error moves.
    let decided = CornerArm { drift: None, ..arm }
        .decide(
            (SectorRead::Arm, SectorRead::ArmStraddle),
            |l| Margin::levered(T::one(), l),
            band,
        )
        .map_err(refused(SectorRung::Arm))?;
    if decided.sign == Sign::Positive {
        Ok(())
    } else {
        Err(refused(SectorRung::Arm)(gate_rejection(
            SectorRead::Arm,
            decided,
            band,
            SizedPass::Positive,
        )))
    }
}

/// [`sector_shape`] for the wedge square to an edge: the sector CCW
/// about the edge's own direction `axis` from `next` to `own`, both
/// square to it. The orientation is the edge's (its plus half runs
/// along `axis`), not a face's, so there is no sense bit to fold:
/// `axis` is the sector plane's normal as it stands.
///
/// # Errors
///
/// As [`sector_shape`].
pub fn edge_wedge_shape<T: Decide>(
    (own, next): (UnitVec3<T>, UnitVec3<T>),
    arm: CornerArm<T>,
    axis: Vec3<T>,
    band: Band,
) -> Result<SectorShape<T>, SectorFault> {
    sector_shape(
        (own, next),
        arm,
        OutwardNormal::from_chart(axis, crate::FaceSense::ALONG),
        false,
        band,
    )
}

/// A rung's escalation, as the fault naming that rung. The escalation
/// is the funnel's (an in-band margin, a straddle, or a definite verdict
/// the rung's gate does not admit), so it is on the frame's log already.
fn refused<D: geom_core::Decision>(
    rung: SectorRung,
) -> impl FnOnce(geom_core::Escalation<D>) -> SectorFault {
    move |raised| SectorFault::Rung {
        rung,
        diag: raised.erased(),
    }
}

/// What the caller's structure says about a corner's two bounds, which
/// [`corner_shape`] reads a θ ≈ 0 / ≈ 2π reading by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CornerBounds {
    /// Two distinct edges that do not coincide: such a reading is a
    /// spike.
    Distinct,
    /// One orbit half-edge, a strut vertex ([`sector_shape`]'s
    /// `full_circle`).
    OneEdge,
    /// Bounds the face wraps a full turn round: two coincident edges at
    /// a slit's tip, or one edge walked out and straight back at a wrap
    /// edge's tip.
    SlitTip,
}

/// What [`corner_shape`] read: the rungs' answer, or a full turn.
#[derive(Clone, Copy, Debug)]
pub enum CornerShape<T: Real> {
    /// The rungs decided the corner ([`sector_shape`]).
    Sector(SectorShape<T>),
    /// The face's full turn round bounds read [`CornerBounds::SlitTip`].
    FullTurn(FullTurn<T>),
}

/// A face's full turn round [`CornerBounds::SlitTip`] bounds, from the
/// next bound counter-clockwise (about the face's outward normal) round
/// to the corner's own, the two along one ray.
#[derive(Clone, Copy, Debug)]
pub struct FullTurn<T: Real> {
    /// Unit direction of the next bound, the turn's start.
    pub unit_next: UnitVec3<T>,
    /// Unit direction of the corner's own bound, its end.
    pub unit_own: UnitVec3<T>,
    /// `unit_next` turned a quarter about the outward normal.
    quarter: Vec3<T>,
}

/// The order a reader takes a whole turn's quarters in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TurnOrder {
    /// Counter-clockwise from the next chord: the sector bounds' order.
    FromNext,
    /// From the corner's own chord round to the next: the orbit's order.
    FromOwn,
}

impl TurnOrder {
    /// **The quarter cuts of a whole turn, as fractions of it from the
    /// next bound**, listed in this order: a quarter, a half and three
    /// quarters from [`TurnOrder::FromNext`], the reverse from
    /// [`TurnOrder::FromOwn`]. Every whole turn is cut here, a tangent
    /// plane's ([`FullTurn::quarters`]) and a caller's own (a cone apex's
    /// window, cut in azimuth).
    #[must_use]
    pub const fn quarter_fractions(self) -> [f64; 3] {
        match self {
            Self::FromNext => [0.25, 0.5, 0.75],
            Self::FromOwn => [0.75, 0.5, 0.25],
        }
    }
}

impl<T: Real> FullTurn<T> {
    /// The three directions that cut the turn into convex quarters:
    /// `unit_next` turned [`TurnOrder::quarter_fractions`] of the turn,
    /// listed in `order`.
    pub fn quarters(&self, order: TurnOrder) -> [Vec3<T>; 3] {
        let (q, back) = (self.quarter, -self.unit_next.get());
        match order {
            TurnOrder::FromNext => [q, back, -q],
            TurnOrder::FromOwn => [-q, back, q],
        }
    }
}

/// [`sector_shape`], with a reading that the bounds leave along one ray
/// read by `bounds`: for [`CornerBounds::SlitTip`] the face's full turn,
/// otherwise a spike as the rungs refuse it.
///
/// # Errors
///
/// As [`sector_shape`], but for the full turn round
/// [`CornerBounds::SlitTip`] bounds.
pub fn corner_shape<T: Decide>(
    (own, next): (UnitVec3<T>, UnitVec3<T>),
    arm: CornerArm<T>,
    normal: OutwardNormal<T>,
    bounds: CornerBounds,
    band: Band,
) -> Result<CornerShape<T>, SectorFault> {
    match sector_shape(
        (own, next),
        arm,
        normal,
        bounds == CornerBounds::OneEdge,
        band,
    ) {
        Ok(shape) => Ok(CornerShape::Sector(shape)),
        Err(fault) if reads_slit_tip_turn(bounds, &fault, Sign::Positive) => {
            Ok(CornerShape::FullTurn(FullTurn {
                unit_next: next,
                unit_own: own,
                quarter: normal.vec().cross(next.get()),
            }))
        }
        Err(fault) => Err(fault),
    }
}

/// **Whether a refused corner is a whole turn**: `bounds` is
/// [`CornerBounds::SlitTip`], and `fault` is the straight rung's
/// rejection of the reading `along`, which says the corner's bounds
/// leave along one ray. `along` is `Positive` for a tangent plane's
/// `cos θ = +1` ([`corner_shape`]) and `Zero` for a reading whose
/// window between the bounds has no width (a cone apex's chord, a
/// caller's own). Between distinct edges the same rejection is a spike,
/// and it stays refused.
#[must_use]
pub fn reads_slit_tip_turn(bounds: CornerBounds, fault: &SectorFault, along: Sign) -> bool {
    bounds == CornerBounds::SlitTip
        && matches!(
            fault,
            SectorFault::Rung {
                rung: SectorRung::Straight { .. },
                diag,
            } if diag.margin.rejected_sign() == Some(along)
        )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::test_support::StandIn;
    use geom_core::{ErrorTextReading, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **What a bound's direction is known within is charged at the arm**, to
    /// a sign and to a Zero alike, each of its three parts as it grows with
    /// the length: a turn past the escalation, and one within the zero, are
    /// undecided once the drift at the arm could move them out, and the
    /// lesser of the two bounds' reaches is where it is read.
    #[test]
    fn a_bounds_drift_is_charged_at_the_arm() {
        use geom_core::Point3;
        let b = band();
        let (short, long) = (0.5, 3.0);
        let name = (SectorRead::Reflex, SectorRead::ReflexStraddle);
        let far = |l: f64| Point3::new(l, 0.0, 0.0);
        let read = |x: f64, drift: Option<crate::RayDrift<f64>>| {
            let own = EdgeReach::of_chord(Point3::origin(), far(long)).drifting(drift);
            let next = EdgeReach::of_chord(Point3::origin(), far(short));
            [CornerArm::of(own, next), CornerArm::of(next, own)]
                .map(|arm| arm.decide_levered(name, x / short, b).ok())
        };
        let (past, within) = (1.5 * b.escalate(), 0.5 * b.zero());
        for (x, sign, charge) in [
            (past, Sign::Positive, b.escalate()),
            (-past, Sign::Negative, b.escalate()),
            (within, Sign::Zero, b.zero()),
        ] {
            assert_eq!(read(x, None), [Some(sign); 2], "{x:e}, exact");
            for (part, turn, fixed, area) in [
                ("turn", 1.0 / short, 0.0, 0.0),
                ("fixed", 0.0, 1.0, 0.0),
                ("area", 0.0, 0.0, short),
            ] {
                let drift = |by: f64| {
                    Some(crate::RayDrift {
                        turn: turn * by,
                        fixed: fixed * by,
                        area: area * by,
                    })
                };
                let (less, more) = (drift(0.4 * charge), drift(0.6 * charge));
                assert_eq!(read(x, less), [Some(sign); 2], "{x:e}, {part}");
                assert_eq!(read(x, more), [None; 2], "{x:e}, {part}");
            }
        }
    }

    /// **The arm at the interval scalar reads each chord's prescaled
    /// length** ([`EdgeReach::of_chord`]): `[0.1, 1]` is a positive arm;
    /// `[1e-300, 1]` spans more magnitude than the prescale holds, so its
    /// length's enclosure loses its upper end, `[1e-300, ∞]`, which is no
    /// finite length: rung 0 refuses it.
    #[test]
    fn the_arm_of_an_interval_chord_is_its_prescaled_length() {
        use geom_core::{Interval, Point3};
        let iv = Interval::from_bounds;
        let o = Point3::new(iv(0.0, 0.0), iv(0.0, 0.0), iv(0.0, 0.0));
        let reach = |lo: f64, hi: f64| EdgeReach::of_chord(o, Point3::new(iv(lo, hi), o.y, o.z));
        let unit = reach(1.0, 1.0);
        assert!(
            sector_arm(CornerArm::of(reach(0.1, 1.0), unit), band()).is_ok(),
            "[0.1, 1] is a positive arm"
        );
        assert_eq!(
            sector_arm(CornerArm::of(reach(1e-300, 1.0), unit), band()),
            Err(SectorFault::NonFiniteChord),
            "[1e-300, 1] has no finite length"
        );
    }

    /// A rung refusal as `(rung, predicate, the margin's reading, the
    /// sign its gate rejected)`, so a row compares against the payload
    /// rather than against the code under test; `None` for any other
    /// fault.
    fn gate_refusal(
        fault: Option<SectorFault>,
    ) -> Option<(
        SectorRung,
        Option<geom_core::Predicate>,
        ErrorTextReading,
        Option<Sign>,
    )> {
        match fault? {
            SectorFault::Rung { rung, diag } => Some((
                rung,
                diag.predicate,
                diag.margin.diagnostic_f64_for_error_text(),
                diag.margin.rejected_sign(),
            )),
            _ => None,
        }
    }

    fn assert_dir(got: Vec3<f64>, want: Vec3<f64>) {
        assert!(
            (got.x - want.x).abs() < 1e-15
                && (got.y - want.y).abs() < 1e-15
                && (got.z - want.z).abs() < 1e-15,
            "direction {got:?} is not {want:?}"
        );
    }

    /// A line bound's unit direction and reach, from the vertex at the
    /// origin out along the chord `v`.
    fn chorded(v: Vec3<f64>) -> (UnitVec3<f64>, EdgeReach<f64>) {
        let o = geom_core::Point3::origin();
        (UnitVec3::chord(v).0, EdgeReach::of_chord(o, o + v))
    }

    /// The corner between two line bounds along the chords `own` and
    /// `next`, its arm the lesser of their lengths.
    fn corner(own: Vec3<f64>, next: Vec3<f64>) -> ((UnitVec3<f64>, UnitVec3<f64>), CornerArm<f64>) {
        let ((a, ra), (b, rb)) = (chorded(own), chorded(next));
        ((a, b), CornerArm::of(ra, rb))
    }

    fn shape(
        own: Vec3<f64>,
        next: Vec3<f64>,
        full_circle: bool,
    ) -> Result<SectorShape<f64>, SectorFault> {
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        let (dirs, arm) = corner(own, next);
        sector_shape(dirs, arm, n, full_circle, band())
    }

    /// **A chord whose length underflowed refuses at rung zero**, named
    /// apart from a short arm: a line edge from the vertex `1e-200` long,
    /// its reach read by the one mint off its cover, has a plain norm that
    /// flushes to zero at every band, so its corner is
    /// [`SectorFault::UnderflowedChord`]; a chord `1e-12` long is the arm
    /// rung's.
    #[test]
    fn a_chord_whose_length_underflowed_refuses_at_rung_zero() {
        let o = geom_core::Point3::origin();
        let mint = |far: Vec3<f64>| {
            let (dir, _) = UnitVec3::chord(far);
            let carrier = geom::Curve3::line(o, dir);
            let span = (
                0.0,
                geom_core::Vec3::new(far.x, far.y, far.z).norm_witness(),
            );
            let cover = geom::cover::Cover::net(vec![o, o + far]);
            (dir, EdgeReach::of_edge(&carrier, span, o, cover.as_ref()))
        };
        let tiny = 1e-200;
        assert_eq!(Vec3::new(0.0, tiny, 0.0).norm(), 0.0);
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        for full_circle in [false, true] {
            let ((a, ra), (b, rb)) = (
                mint(Vec3::new(0.0, tiny, 0.0)),
                mint(Vec3::new(3.0, 0.0, 0.0)),
            );
            assert_eq!(
                sector_shape((a, b), CornerArm::of(ra, rb), n, full_circle, band()).err(),
                Some(SectorFault::UnderflowedChord),
                "full_circle={full_circle}"
            );
        }
        let ((a, ra), (b, rb)) = (
            mint(Vec3::new(0.0, 1e-12, 0.0)),
            mint(Vec3::new(3.0, 0.0, 0.0)),
        );
        assert!(matches!(
            sector_shape((a, b), CornerArm::of(ra, rb), n, false, band()),
            Err(SectorFault::Rung {
                rung: SectorRung::Arm,
                ..
            })
        ));
    }

    /// A right-angle corner (θ = 90°, `sin θ` = +1) is convex: no
    /// subdivision, arm = the shorter bounding chord.
    #[test]
    fn convex_corner_needs_no_subdivision() {
        // own = +y (CCW-last), next = +x (CCW-first): the sector sweeps
        // +x → +y CCW around +z, so (b̂ × â)·n = (x̂ × ŷ)·ẑ = +1.
        let s = shape(Vec3::new(0.0, 3.0, 0.0), Vec3::new(2.0, 0.0, 0.0), false).unwrap();
        assert!(s.bisector.is_none());
        assert_dir(s.unit_own.get(), Vec3::new(0.0, 1.0, 0.0));
        assert_dir(s.unit_next.get(), Vec3::new(1.0, 0.0, 0.0));
    }
    /// A definitely reflex corner (θ = 270°) subdivides at
    /// `−normalize(â + b̂)`, which points INTO the reflex span.
    #[test]
    fn reflex_corner_subdivides_at_the_reflex_bisector() {
        // own = +x, next = +y: (ŷ × x̂)·ẑ = −1 ⇒ reflex.
        let s = shape(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0), false).unwrap();
        let b = s.bisector.expect("a reflex corner subdivides").get();
        assert!(b.same_bits(-(Vec3::new(1.0, 1.0, 0.0).normalize())));
        // The sector sweeps +y → +x the LONG way; the bisector is
        // strictly interior to it, i.e. on the far side from (+1, +1).
        assert!(b.dot(Vec3::new(-1.0, -1.0, 0.0)) > 0.0);
    }
    /// A straight corner (θ = 180°, where `â + b̂` collapses) falls to
    /// the cosine rung and subdivides 90° into the interior.
    #[test]
    fn straight_corner_subdivides_ninety_degrees_in() {
        let s = shape(Vec3::new(1.0, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0), false).unwrap();
        // n × b̂ = ẑ × (−x̂) = −ŷ.
        assert_dir(
            s.bisector.expect("a straight corner subdivides").get(),
            Vec3::new(0.0, -1.0, 0.0),
        );
    }
    /// A spike between two DISTINCT edges (θ ≈ 0) refuses, named by the
    /// cosine rung — it is ill-conditioned, not a full circle.
    #[test]
    fn spike_between_distinct_edges_refuses_named() {
        let e = shape(Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), false)
            .expect_err("a spike has no valid interior direction");
        let SectorFault::Rung { diag: e, .. } = e else {
            panic!("a spike is a rung refusal, not a chord-length one: {e:?}");
        };
        assert_eq!(e.predicate, Some(SectorRead::Straight.erased()));
        assert_eq!(
            (
                e.margin.diagnostic_f64_for_error_text(),
                e.margin.rejected_sign()
            ),
            (ErrorTextReading::Value(1.0), Some(Sign::Positive)),
            "the decided cos θ · arm"
        );
        assert_eq!(e.band, band());
    }
    /// **A chord whose squares underflow is a short arm, not a fault.**
    /// Components below ~1e-162 square to zero, but the reach is read
    /// through the chord's prescale ([`EdgeReach::of_chord`]), so the
    /// arm is the chord's true length, and rung 1 refuses it as short,
    /// quoting that length; a chord whose squares overflow (1e200) is a
    /// long arm and climbs the rungs.
    #[test]
    fn a_chord_out_of_the_squares_range_keeps_its_length() {
        let tiny = 1e-200;
        assert_eq!(Vec3::new(0.0, tiny, 0.0).norm(), 0.0, "the premise");
        for full_circle in [false, true] {
            assert_eq!(
                gate_refusal(
                    shape(
                        Vec3::new(0.0, 3.0, 0.0),
                        Vec3::new(tiny, 0.0, 0.0),
                        full_circle
                    )
                    .err()
                ),
                Some((
                    SectorRung::Arm,
                    Some(SectorRead::Arm.erased()),
                    ErrorTextReading::Value(tiny),
                    Some(Sign::Zero)
                )),
                "full_circle={full_circle}"
            );
        }
        assert!(
            shape(
                Vec3::new(0.0, 1e200, 0.0),
                Vec3::new(1e200, 0.0, 0.0),
                false
            )
            .is_ok()
        );
    }

    /// **Rung 0: a bound whose reach is not a NUMBER.** An infinite or
    /// poisoned coordinate gives an arm with no length behind it, which
    /// rung 1 would read as maximally definite: refused first, whichever
    /// bound, with `full_circle` set or clear.
    #[test]
    fn a_reach_with_no_finite_length_refuses_at_rung_zero() {
        for full_circle in [false, true] {
            for (own, next) in [
                (Vec3::new(f64::INFINITY, 0.0, 0.0), Vec3::new(0.0, 3.0, 0.0)),
                (Vec3::new(0.0, 3.0, 0.0), Vec3::new(f64::INFINITY, 0.0, 0.0)),
                (Vec3::new(f64::NAN, 0.0, 0.0), Vec3::new(0.0, 3.0, 0.0)),
            ] {
                assert_eq!(
                    shape(own, next, full_circle).err(),
                    Some(SectorFault::NonFiniteChord),
                    "{own:?} / {next:?} / full_circle={full_circle}"
                );
            }
        }
        assert!(shape(Vec3::new(0.0, 3.0, 0.0), Vec3::new(2.0, 0.0, 0.0), false).is_ok());
    }

    /// **A corner's arm is the lesser of its two bounds' reaches**, at
    /// each bound: a corner turning `π − t` between a bound reaching 10
    /// and one reaching 0.1, `t·10` past the band and `t·0.1` inside its
    /// zero, is straight over the part where both run, so it is
    /// subdivided; at the greater reach it would read convex.
    #[test]
    fn a_corners_arm_is_the_lesser_of_its_reaches() {
        let t = 5e-9_f64;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        let turned = core::f64::consts::PI - t;
        let (dirs, arm) = corner(
            Vec3::new(10.0 * turned.cos(), 10.0 * turned.sin(), 0.0),
            Vec3::new(0.1, 0.0, 0.0),
        );
        let shape = sector_shape(dirs, arm, n, false, band).unwrap();
        assert!(
            shape.bisector.is_some(),
            "straight at the shorter reach, so subdivided: {shape:?}"
        );
    }

    /// **An arm known from both sides decides only where both agree.** A
    /// corner whose arm lies between 1 and 10 reads `sin θ = 5e-10` within
    /// the band at 1 and past it at 10: neither is the verdict, and the
    /// straight rung, which `cos θ ≈ −1` decides at both, subdivides. Its
    /// arm reading the bound from above alone would call it convex.
    #[test]
    fn an_arm_known_from_both_sides_decides_where_both_agree() {
        let band = Band::new(1e-9, 2e-9).unwrap();
        let t = 5e-10_f64;
        let arm = CornerArm::fixture(LeverBounds::Between {
            below: geom_core::test_support::fixture_lever(1.0),
            above: geom_core::test_support::fixture_lever(10.0),
        });
        let dirs = (
            UnitVec3::squared(Vec3::new(
                (core::f64::consts::PI - t).cos(),
                (core::f64::consts::PI - t).sin(),
                0.0,
            )),
            UnitVec3::squared(Vec3::new(1.0, 0.0, 0.0)),
        );
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        let shape = sector_shape(dirs, arm, n, false, band).unwrap();
        assert!(
            shape.bisector.is_some(),
            "a straddle is no convex verdict: {shape:?}"
        );
        assert_eq!(
            arm.decide_levered((SectorRead::Reflex, SectorRead::ReflexStraddle), t, band)
                .expect_err("Zero at 1, Positive at 10")
                .decision(),
            SectorRead::ReflexStraddle
        );
    }

    /// **A corner is two directions out of one point**: an arm from two
    /// reaches read from different points fails loud, the caller's
    /// defect, however close the points.
    #[test]
    #[should_panic(expected = "read at different points")]
    fn an_arm_from_two_points_fails_loud() {
        let o = geom_core::Point3::origin();
        let p = geom_core::Point3::new(0.0, 0.0, 1e-15);
        let _ = CornerArm::of(
            EdgeReach::of_chord(o, o + Vec3::new(1.0, 0.0, 0.0)),
            EdgeReach::of_chord(p, p + Vec3::new(0.0, 1.0, 0.0)),
        );
    }

    /// **A reach read from another point** widens by the distance between
    /// the two, either way, and is read from the new point: 2 from the
    /// origin is between 1.5 and 2.5 from a point 0.5 off it.
    #[test]
    fn a_reach_read_from_another_point_widens_by_their_distance() {
        let o = geom_core::Point3::origin();
        let at = geom_core::Point3::new(0.0, 0.5, 0.0);
        let r = EdgeReach::of_chord(o, o + Vec3::new(2.0, 0.0, 0.0)).placed_at(at);
        let bounds = SideLength::from(r).bounds();
        let (b, a) = (bounds.below().length(), bounds.above().length());
        assert!(
            (b - 1.5).abs() < 1e-12 && (a - 2.5).abs() < 1e-12,
            "{b}, {a}"
        );
        let _ = CornerArm::of(r, EdgeReach::of_chord(at, at + Vec3::new(0.0, 1.0, 0.0)));
    }

    /// **A placed reach is decided at both bounds whatever its two points
    /// read**: placed at the point it was read from, and over a box at a
    /// point that encloses it, a reading logs the same decisions. Red
    /// where a reach at its own point keeps its exact lever, which only a
    /// point scalar can read.
    #[test]
    fn a_placed_reach_logs_alike_over_a_box() {
        use geom_core::{Interval, k_stats::Bracket};
        fn read<T: geom_core::Decide>(from: T, at: T) -> Vec<String> {
            let on = |x: T| geom_core::Point3::new(x, T::zero(), T::zero());
            let ray = |d: Vec3<T>| {
                SideLength::from(EdgeReach::of_chord(on(from), on(from) + d).placed_at(on(at)))
            };
            let (a, b) = (
                ray(Vec3::new(T::one(), T::zero(), T::zero())),
                ray(Vec3::new(T::zero(), T::one(), T::zero())),
            );
            let band = Band::new(1e-9, 1e-8).unwrap();
            let bracket = Bracket::open();
            let got = b.decide_levered(a, (StandIn::Reading, StandIn::Another), T::one(), band);
            assert_eq!(got, Ok(Sign::Positive));
            let log = bracket.finish().verdicts;
            log.iter().map(|v| format!("{v:?}")).collect()
        }
        let boxed = |w: f64| Interval::from_bounds(2.0 - w, 2.0 + w);
        assert_eq!(read(2.0, 2.0), read(boxed(1e-12), boxed(2e-12)));
    }

    /// **A corner logs alike at `f64`, `Interval` and `Sym<Interval>`
    /// where its two rays' points differ only in how they were computed**:
    /// `x` and `(x + x) − x` are one double at `f64` and two enclosures
    /// over a box. Read as two sides and as a corner's arm, at each sign,
    /// as a check. Red where the gap's reading sets how many decisions are
    /// logged.
    #[test]
    fn a_corner_of_two_computed_points_logs_alike_over_a_box() {
        use geom_core::sym::{ParamSymbol, SymBudget, with_session};
        use geom_core::{Interval, Sym, k_stats::Bracket};
        fn read<T: geom_core::Decide>(x: T) -> (bool, Vec<String>) {
            let on = |x: T| geom_core::Point3::new(x, T::zero(), T::zero());
            let (p, q) = (on(x), on((x + x) - x));
            let ray = |from: geom_core::Point3<T>, d: Vec3<T>| {
                EdgeReach::of_chord(from, from + d).placed_at(p)
            };
            let (a, b) = (
                ray(p, Vec3::new(T::one(), T::zero(), T::zero())),
                ray(q, Vec3::new(T::zero(), T::one(), T::zero())),
            );
            let band = Band::new(1e-9, 1e-8).unwrap();
            let names = (StandIn::Reading, StandIn::Another);
            let bracket = Bracket::open();
            for (sine, sign) in [
                (T::one(), Sign::Positive),
                (-T::one(), Sign::Negative),
                (T::zero(), Sign::Zero),
            ] {
                geom_core::k_stats::checking(|| {
                    let sides = SideLength::from(b).decide_levered(a.into(), names, sine, band);
                    assert_eq!(sides, Ok(sign), "two sides");
                    let arm = CornerArm::of(a, b).decide_levered(names, sine, band);
                    assert_eq!(arm, Ok(sign), "an arm");
                });
            }
            let log = bracket.finish();
            assert!(log.escalations.is_empty(), "each question is answered");
            assert!(
                log.verdicts
                    .iter()
                    .all(|v| v.role == geom_core::k_stats::Role::Check),
                "recorded in the caller's role"
            );
            let log = log.verdicts.iter().map(|v| format!("{v:?}")).collect();
            (crate::extent::same_point(p, q), log)
        }
        let (lo, hi) = (2.0 - 1e-12, 2.0 + 1e-12);
        let boxed = Interval::from_bounds(lo, hi);
        let (one, at_f64) = read(2.0);
        let (one_boxed, at_interval) = read(boxed);
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let ((one_sym, at_sym), _) = with_session(budget, || {
            read(Sym::param_over(ParamSymbol::new(0xb7), boxed, lo, hi))
        });
        assert!(
            one && !one_boxed && !one_sym,
            "the two points read as one at `f64` alone: {one}, {one_boxed}, {one_sym}"
        );
        // Two questions, each at both bounds of a placed reach: a definite
        // sign is two entries there, a Zero one.
        assert_eq!(at_f64.len(), 2 * 2 * (2 + 2 + 1));
        assert_eq!(at_f64, at_interval);
        assert_eq!(at_f64, at_sym);
    }

    /// **A corner whose two bounds disagree refuses, whichever way it
    /// turns**: between placed reaches of 1 and of 100 a sine of `±5e-10`
    /// stands within the band at one length and past it at the other, a
    /// straddle under the straddle name and no panic on a negative side.
    #[test]
    fn a_placed_corner_straddling_its_bounds_refuses_on_either_side() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let names = (StandIn::Reading, StandIn::Another);
        let o = geom_core::Point3::origin();
        let side = EdgeReach::fixture_at(
            crate::LeverBounds::Between {
                below: geom_core::test_support::fixture_lever(1.0),
                above: geom_core::test_support::fixture_lever(100.0),
            },
            o,
        )
        .placed_at(o);
        for sine in [5e-10, -5e-10] {
            let got = CornerArm::of(side, side).decide_levered(names, sine, band);
            assert_eq!(got.unwrap_err().decision(), StandIn::Another, "{sine:e}");
        }
    }

    /// **Each reading of a gapped corner is one K sample under its row**: a
    /// definite sign is the far row's and the floor's at each bound of the
    /// placed reach, a Zero the far row's alone.
    #[cfg(feature = "probe")]
    #[test]
    fn a_gapped_corner_leaves_a_sample_per_reading() {
        use geom_core::{Probe, k_stats};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (reading, another) = (StandIn::Reading.erased(), StandIn::Another.erased());
        let zero = Probe::from_f64(0.0);
        let o = geom_core::Point3::new(zero, zero, zero);
        let x = Vec3::new(Probe::from_f64(1.0), zero, zero);
        let side = EdgeReach::of_chord(o, o + x).placed_at(o);
        for (sine, want) in [
            (1.0, vec![reading, another, reading, another]),
            (0.0, vec![reading, reading]),
        ] {
            k_stats::start_recording();
            let _ = CornerArm::of(side, side).decide_levered(
                (StandIn::Reading, StandIn::Another),
                Probe::from_f64(sine),
                band,
            );
            let got: Vec<_> = k_stats::take_samples()
                .iter()
                .map(|s| s.predicate)
                .collect();
            assert_eq!(got, want, "{sine}");
        }
    }

    /// **A corner's own two sides carry no gap over a box as wide as a
    /// coordinate**: they leave one point by construction, so a short
    /// corner's arm is read past the band at `Interval`, where the
    /// distance of its wide vertex from itself would swallow it. Red where
    /// the two sides of one corner carry that distance.
    #[test]
    fn a_corners_own_sides_carry_no_gap_over_a_wide_box() {
        use geom_core::Interval;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let zero = Interval::from_f64(0.0);
        let p = geom_core::Point3::new(Interval::from_bounds(1.999, 2.001), zero, zero);
        let bounds = crate::LeverBounds::Exact(geom_core::test_support::fixture_lever(
            Interval::from_f64(1e-4),
        ));
        let side = EdgeReach::fixture_at(bounds, p);
        assert_eq!(sector_arm(CornerArm::of(side, side), band), Ok(()));
    }

    /// **Two enclosures that read equal are not one point**: two rays out
    /// of points each known only to within `±5e-9` carry the `1e-8` the
    /// two may stand apart, so a reading of `1.25e-8`, past a band
    /// escalating at `1e-8`, stands in band.
    #[test]
    fn two_points_read_as_one_enclosure_carry_their_gap() {
        use geom_core::Interval;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let names = (StandIn::Reading, StandIn::Another);
        let zero = Interval::from_f64(0.0);
        let p = geom_core::Point3::new(Interval::from_bounds(-5e-9, 5e-9), zero, zero);
        let ray = |y: f64| {
            let to = p + Vec3::new(zero, Interval::from_f64(y), zero);
            SideLength::from(EdgeReach::of_chord(p, to))
        };
        let x = Interval::from_f64(1.25e-8);
        let got = ray(1.0).decide_levered(ray(-1.0), names, x, band);
        assert!(got.is_err(), "the points may stand apart: {got:?}");
    }

    /// **Two rays out of one point, placed together, carry a gap of zero
    /// between them; two out of two points carry the distance between those
    /// points.** Two halves of one edge, both minted at its foot `f` and
    /// placed at `q`, `2e-9` off: their mutual turn, exactly zero, reads
    /// Zero at the arm, as unplaced. Two reaches minted `2e-9` either side
    /// of `q` and placed there: the gap between their rays is `4e-9`, the
    /// sum, so a reading `1.25e-8` past a band escalating at `1e-8` stands
    /// in band (it would stand past it by the greater gap alone).
    #[test]
    fn a_pair_carries_the_gap_between_its_rays() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let names = (StandIn::Reading, StandIn::Another);
        let f = geom_core::Point3::origin();
        let q = geom_core::Point3::new(0.0, 2e-9, 0.0);
        let half = |d: Vec3<f64>| EdgeReach::of_chord(f, f + d).placed_at(q);
        let halves = CornerArm::of(
            half(Vec3::new(1.0, 0.0, 0.0)),
            half(Vec3::new(-1.0, 0.0, 0.0)),
        );
        assert_eq!(halves.decide_levered(names, 0.0, band), Ok(Sign::Zero));
        let g = 2e-9;
        let at = |y: f64| {
            let m = geom_core::Point3::new(0.0, y, 0.0);
            EdgeReach::of_chord(m, m + Vec3::new(1.0, 0.0, 0.0)).placed_at(f)
        };
        let apart = CornerArm::of(at(g), at(-g));
        assert!(
            apart.decide_levered(names, 1.25e-8, band).is_err(),
            "in band by the summed gap"
        );
        let (a, b) = (SideLength::from(at(g)), SideLength::from(at(-g)));
        assert!(
            a.decide_levered(b, names, 1.25e-8, band).is_err(),
            "a side alike"
        );
        assert_eq!(
            SideLength::from(half(Vec3::new(1.0, 0.0, 0.0))).decide_levered(
                SideLength::from(half(Vec3::new(-1.0, 0.0, 0.0))),
                names,
                0.0,
                band
            ),
            Ok(Sign::Zero),
            "two halves of one foot, a side alike"
        );
    }

    /// **A lens thinner than the band reads definitely convex, a row at
    /// today's outcome, which is false**, on the merge base alike (the
    /// review's probe of the departure unit;
    /// `work/lever/a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray.md`).
    /// Two circle arcs of radius 1000 from `V` to `W`, chord
    /// `L ≈ 1.265e-3`, bulging apart by `h = 0.2e-9` each: every point of
    /// each within `2h` of the other, an in-band sliver, but the tangents'
    /// turn `sin 2α` levered at the arm (each arc's reach, its chord) is
    /// `≈ 1.6e-9`, past the escalation, so the corner reads definitely
    /// convex. A definite sign between two curved bounds is the tangents'
    /// turn at a far distance, which is no point's stand-off.
    #[test]
    fn a_lens_thinner_than_the_band_reads_definitely_convex() {
        use geom::Curve3;
        use geom_core::Point3;
        let (r, h) = (1000.0_f64, 0.2e-9_f64);
        let chord = (8.0 * r * h).sqrt();
        let v = Point3::new(0.0, 0.0, 0.0);
        let w = Point3::new(chord, 0.0, 0.0);
        let arc = |s: f64| {
            let c = Point3::new(chord / 2.0, s * (h - r), 0.0);
            let axis = Vec3::new(0.0, 0.0, -s);
            let half = (chord / 2.0 / r).asin();
            let carrier = Curve3::circle(c, axis, geom_core::Size::fixture(r), (v - c).normalize());
            let end = carrier.eval(2.0 * half);
            assert!((end - w).norm() < 1e-12, "the arc ends at W: {end:?}");
            let reach = EdgeReach::of_chord(v, w);
            (UnitVec3::squared(axis.cross(v - c)), reach, carrier, half)
        };
        let ((a, ra, ca, ha), (b, rb, _, _)) = (arc(1.0), arc(-1.0));
        let cb_centre = Point3::new(chord / 2.0, -(h - r), 0.0);
        let gap = (0..=200)
            .map(|k| {
                let p = ca.eval(2.0 * ha * f64::from(k) / 200.0);
                ((p - cb_centre).norm() - r).abs()
            })
            .fold(0.0_f64, f64::max);
        assert!(
            gap < 0.5e-9,
            "every point of A within the band of B: {gap:e}"
        );
        let band = Band::new(1e-9, 1.5e-9).unwrap();
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        let shape = sector_shape((a, b), CornerArm::of(ra, rb), n, false, band);
        assert!(
            matches!(shape, Ok(SectorShape { bisector: None, .. })),
            "today: definitely convex: {shape:?}"
        );
    }

    /// **A reach placed at another point carries the gap into the arm's
    /// decision**: a side of `2e-9` at an arm of 1, past the band
    /// `(1e-9, 1.5e-9)`, reads Positive from the reach's own point, and in
    /// band from a point `1e-9` off it (`2e-9 − 1e-9` is not past the
    /// escalation); `3e-9` stands past it by more than the gap.
    #[test]
    fn an_arm_placed_from_another_point_decides_past_its_gap() {
        let band = Band::new(1e-9, 1.5e-9).unwrap();
        let o = geom_core::Point3::origin();
        let a = geom_core::Point3::new(0.0, 1e-9, 0.0);
        let bound = EdgeReach::of_chord(o, o + Vec3::new(1.0, 0.0, 0.0));
        let at_o = CornerArm::of(bound, bound);
        let side = EdgeReach::of_chord(a, a + Vec3::new(1.0, 0.0, 0.0)).placed_at(o);
        let off = CornerArm::of(bound, side);
        let names = (StandIn::Reading, StandIn::Another);
        assert_eq!(at_o.decide_levered(names, 2e-9, band), Ok(Sign::Positive));
        assert!(off.decide_levered(names, 2e-9, band).is_err(), "in band");
        assert_eq!(off.decide_levered(names, 3e-9, band), Ok(Sign::Positive));
    }

    /// The SAME reading on a one-edge orbit is the legitimate strut
    /// full-circle sector and subdivides instead of refusing — the row
    /// that separates the two, so the spike row above cannot be passing
    /// for the wrong reason.
    #[test]
    fn strut_full_circle_subdivides() {
        let s = shape(Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), true).unwrap();
        assert_dir(
            s.bisector.expect("a strut vertex subdivides").get(),
            Vec3::new(0.0, 1.0, 0.0),
        );
    }
    /// A collapsed bounding chord fails the arm rung, named.
    #[test]
    fn degenerate_arm_refuses_named() {
        let e = shape(Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 0.0), false)
            .expect_err("a collapsed chord cannot meter the corner");
        // Literal pins, for the reason spelled out on the spike row.
        let SectorFault::Rung { diag: e, .. } = e else {
            panic!("a collapsed chord has a finite length: {e:?}");
        };
        assert_eq!(e.predicate, Some(SectorRead::Arm.erased()));
        assert_eq!(
            (
                e.margin.diagnostic_f64_for_error_text(),
                e.margin.rejected_sign()
            ),
            (ErrorTextReading::Value(0.0), Some(Sign::Zero)),
            "the decided arm"
        );
        assert_eq!(e.band, band());
    }
    #[test]
    fn a_gate_refusal_is_the_funnels_escalation() {
        for (own, next, rung) in [
            (
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 0.0, 0.0),
                SectorRead::Arm.erased(),
            ),
            (
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                SectorRead::Straight.erased(),
            ),
        ] {
            let bracket = geom_core::k_stats::Bracket::open();
            let got = shape(own, next, false);
            let recorded = bracket.finish();
            let Err(SectorFault::Rung { diag, .. }) = got else {
                panic!("{rung}: a gate refusal, not {got:?}");
            };
            assert_eq!(diag.predicate, Some(rung), "{rung}: named by its rung");
            let logged: Vec<Indeterminate> =
                recorded.escalations.iter().map(|e| e.source).collect();
            assert_eq!(
                logged,
                vec![diag],
                "{rung}: the refusal is the logged escalation"
            );
        }
    }

    /// At bounds along one ray, the full turn at a slit's tip and a
    /// spike between distinct edges: the turn starts at `next`, its
    /// quarters run counter-clockwise about the normal from it, and the
    /// two orders list the same three cuts reversed.
    #[test]
    fn bounds_along_one_ray_are_a_full_turn_only_at_a_slit_tip() {
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), crate::FaceSense::ALONG);
        let (dirs, arm) = corner(Vec3::new(2.0, 0.0, 0.0), Vec3::new(2.0, 0.0, 0.0));
        let read = |bounds| corner_shape(dirs, arm, n, bounds, band());
        assert!(
            matches!(
                read(CornerBounds::Distinct),
                Err(SectorFault::Rung {
                    rung: SectorRung::Straight { full_circle: false },
                    ..
                })
            ),
            "between distinct edges the reading is a spike, refused"
        );
        let Ok(CornerShape::FullTurn(turn)) = read(CornerBounds::SlitTip) else {
            panic!("at a slit's tip the reading is the full turn");
        };
        let from_next = turn.quarters(TurnOrder::FromNext);
        for (got, want) in from_next.iter().zip([
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(-1.0, 0.0, 0.0),
            Vec3::new(0.0, -1.0, 0.0),
        ]) {
            assert_dir(*got, want);
        }
        let mut from_own = turn.quarters(TurnOrder::FromOwn);
        from_own.reverse();
        assert!(
            from_own
                .iter()
                .zip(&from_next)
                .all(|(&a, &b)| a.same_bits(b)),
            "the orbit order lists the same quarters reversed"
        );
        let mut fractions = TurnOrder::FromOwn.quarter_fractions();
        fractions.reverse();
        assert_eq!(fractions, TurnOrder::FromNext.quarter_fractions());
    }

    /// **The anti-re-fork row, for this crate's sources.** The code of
    /// this module names the three rungs' variants, and no other file's
    /// under `geom-brep/src` does. A crate that reads these rungs guards
    /// its own sources the same way (`topo::sector_shape`'s row).
    #[test]
    fn the_rungs_are_decided_in_one_place() {
        let src = test_utils::source::crate_dir(env!("CARGO_MANIFEST_DIR")).join("src");
        let home = src.join("sector_shape.rs");
        let files = test_utils::source::rust_sources(&src);
        assert!(
            files.contains(&home),
            "the walk found {} file(s) but not the home module",
            files.len()
        );
        let rungs = ["Arm", "Reflex", "Straight"].map(|rung| format!("SectorRead::{rung}"));
        for path in &files {
            let raw = std::fs::read_to_string(path).expect("a readable source file");
            // Only a file whose text holds a rung's name is lexed.
            if path != &home
                && !rungs
                    .iter()
                    .any(|name| test_utils::source::holds(&raw, name))
            {
                continue;
            }
            let code = test_utils::source::code_only(&raw);
            for name in &rungs {
                assert_eq!(
                    test_utils::source::holds(&code, name),
                    path == &home,
                    "{}: `{name}` is named by the code of `sector_shape`, where the rungs \
                     are decided, and by no other file's",
                    path.display()
                );
            }
        }
    }
}
