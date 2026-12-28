//! **The analytic blend arms** (C8's D3 payoff): the constant-radius
//! rolling ball over analytic supports lands on analytic surfaces in
//! exactly the cases that dominate practice, and those are the cases
//! this unit ships — nothing is fitted, nothing is approximated.
//!
//! | support pair | spine | blend | trimlines |
//! |---|---|---|---|
//! | plane–plane | line | cylinder | two lines |
//! | plane–sphere (a circular rim) | circle | torus | two circles |
//! | any two of plane(⊥), cylinder, cone, sphere and torus about one axis | circle | torus | two circles |
//! | cylinder–cylinder(∥), cylinder–plane(∥) | line | cylinder | two lines |
//! | trihedral vertex (3 planes) | point | sphere | three circles |
//!
//! **Every constant-radius arm mints a TORUS or a CYLINDER, never a
//! cone.** A constant-radius rolling ball is the envelope of EQUAL
//! spheres, and the envelope of equal spheres over a line spine is a
//! cylinder and over a circle spine a torus; a cone is the envelope of
//! spheres whose radius varies LINEARLY, which is the variable-radius
//! (canal) family, not this one.
//!
//! # The one derivation, said once ([`SupportTrace`])
//!
//! Rows 2–4 are a single closed form. Whenever a support pair carries a
//! symmetry that the rolling ball inherits — a common axis of
//! revolution, or a common ruling direction — the ball's centre is
//! confined to one plane: the **SHEET**. For a coaxial pair that is the
//! meridian half-plane through the rim point ([`Meridian`]); for a pair
//! meeting along a straight ruling it is the cross-section normal to
//! that ruling ([`Ruling`]). Both supports cut the sheet in a LINE or a
//! CIRCLE, the ball centre is where the two offset traces cross
//! ([`sheet_center`]), and the spine is that centre carried round the
//! axis (a circle ⇒ torus) or along the ruling (a line ⇒ cylinder).
//!
//! So the per-pair content is only the reduction — which trace each
//! support cuts, and on which side its material lies — and the spine
//! radius `s` falls out of the crossing. The pairs, with the trace each
//! support contributes to the sheet and the resulting `s`:
//!
//! | pair | traces | spine radius `s` |
//! |---|---|---|
//! | plane(⊥)–sphere | line ⊥ axis × circle | `√((R ∓ r)² − h²)` |
//! | two of plane(⊥), cylinder, cone | two lines | crossing of the two offset lines |
//! | one of those with a sphere or a torus | line × circle | the offset line on the offset circle |
//! | two of sphere, torus | two circles | the offset circles' crossing |
//! | cylinder–cylinder(∥) | two circles | (straight spine: no `s`) |
//! | cylinder–plane(∥) | line × circle | (straight spine: no `s`) |
//!
//! A sphere's trace is centred on the axis and a torus's on its tube's
//! centre, a major radius off it; the crossing reads nothing else of
//! which it is.
//!
//! The pair is selected by the RIM CARRIER's own stored shape, not
//! guessed: a coaxial pair meets in a circle and a ruled pair in a
//! line, so the carrier says which sheet the reduction runs in.
//!
//! The **chamfer** ([`chamfer_strip`], [`chamfer_corner_patch`]) is
//! the ruled sibling of the first and third rows: the same trimline
//! structure over the same supports, with the rolling ball's tube
//! replaced by the flat strip at equal setback and its octant by the
//! plane through the three feet. It is exact for the same reason — a
//! straight edge over planes puts both trimlines on lines. Over a
//! coaxial pair ([`coaxial_chamfer`]) the feet lie on the same two
//! traces the ball's centre is read from, each at the setback from the
//! rim in a straight line, so the trimlines are circles about the axis
//! and the band is the strip carried round it: the cone through them, or
//! the plane or cylinder where they share a height or a radius.
//!
//! Every arm returns a record of numbers ([`ArmRecord`]): its band's
//! frame and sizes, its spine, and on each support the trimline's
//! numbers and the exact setback the battery consumes, so the quantity
//! predicate 2 refuses on is the quantity the entity is minted from. A
//! record holds no [`Surface`] and no [`Curve3`].
//!
//! **Predicate 3 turns a record into a [`Regulated`] arm**
//! ([`ArmRecord::regulated`], [`ArmRecord::ruled`] for a chamfer): a
//! circular spine and its tube are minted there into the token that
//! decided them ([`geom::SpineRegular::regular_as`]), which holds them
//! from then on. The one post-battery mint ([`Regulated::mint`]) states
//! the band and its trimlines from the regulated arm, on the band it was
//! decided on; a trim circle's radius reaches [`Size::new`] only there
//! ([`ArmRefusal`]). The ball's radius is the request's, minted by the
//! arm at its given role ([`Size::given`]).
//!
//! **Sense, from stored structure** (S10/S11): a blend face's chart
//! normal agrees with the material's outward normal exactly when the
//! chain is CONVEX — the rolling ball is then inside the material and
//! the blend bulges away from it, so the chart normal (radially out
//! of the tube/ball) is the outward one. On a CONCAVE chain the ball
//! rolls in the void, material sits outside the tube, and the sense
//! bit is `false`. The bit is read off the chain's stored convexity
//! verdict — never from a sampled normal.
//!
//! A general spine has no arm: [`super::BlendError::SpineUnsupported`]
//! names it, and a closed run of a fillet's edges that answers it is
//! fitted ([`super::fitted`]).

use geom::Curve3;
use geom::Surface;
use geom_brep::SurfaceSide;
use geom_core::UnitVec3;
use geom_core::{
    Band, Circles, Decide, OrthonormalizeError, Point3, Real, RigidMotion, Size, SizeRefusal, Vec3,
};

use super::battery::{ball_side, sided, signed};
use geom_brep::Convexity;

/// **Which size of a band refused**, named in its refusal.
///
/// **Not carried to the façade's curated list, by decision**
/// (`scripts/payload-rung-sweep.py`'s disposition row cites this): a
/// Rust caller matches it through `pncad::sweep`. The falsifier is a
/// Python caller that must branch on a spine against a trim; when the
/// façade carries it, delete this paragraph and the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArmSize {
    /// The circular spine's radius: the torus's major radius.
    Spine,
    /// A trim circle's radius.
    Trim,
    /// A mixed corner's torus's major radius, `r + r`.
    CornerRing,
}

impl ArmSize {
    /// The size as a refusal names it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Spine => "the spine circle's radius",
            Self::Trim => "a trim circle's radius",
            Self::CornerRing => "the corner torus's major radius",
        }
    }
}

/// **A size of a band that is not one**: which, and the mint's refusal
/// of it, the value told as computed.
#[derive(Clone, Debug, PartialEq)]
pub struct ArmRefusal {
    /// The size.
    pub size: ArmSize,
    /// Why it is not one.
    pub refusal: SizeRefusal,
}

/// `x`, a size the arm computed, through the one mint.
pub(crate) fn sized<T: Real>(x: T, size: ArmSize) -> Result<Size<T>, ArmRefusal> {
    Size::new(x).map_err(|refusal| ArmRefusal { size, refusal })
}

/// **An arm's refusal as the request's**, at the link's edge or the
/// corner's vertex ([`super::BlendError::ComputedSize`]).
pub(crate) fn refused_at(at: topo::EntityId) -> impl Fn(ArmRefusal) -> super::BlendError {
    move |ArmRefusal { size, refusal }| super::BlendError::ComputedSize { at, size, refusal }
}

/// **One link's band as numbers**: what an arm returns. The battery
/// reads it; the one post-battery mint ([`Regulated::mint`]) states the
/// band and its trimlines from it.
#[derive(Clone, Copy, Debug)]
pub struct ArmRecord<T: Real> {
    /// The band's frame and sizes.
    pub band: BandRecord<T>,
    /// The trimline on the FIRST support, and the setback (meters)
    /// from the original edge to it, measured in that support.
    pub trim_a: TrimRecord<T>,
    /// The trimline on the SECOND support, likewise.
    pub trim_b: TrimRecord<T>,
}

/// **A band's numbers**, by the surface it is minted as.
#[derive(Clone, Copy, Debug)]
pub enum BandRecord<T: Real> {
    /// The cylinder about a straight spine.
    Cylinder {
        /// Its frame: the axis is the spine.
        frame: geom::Frame<T>,
        /// The ball's radius.
        radius: Size<T>,
    },
    /// The torus about a circular spine.
    Torus {
        /// Its frame: the spine circle's centre and axis.
        frame: geom::Frame<T>,
        /// The spine circle's radius, `s`, unminted: predicate 3 decides
        /// it and its token mints it.
        spine: T,
        /// The ball's radius, `r`.
        tube: Size<T>,
    },
    /// The chamfer's flat strip, or its annulus between two feet at one
    /// height.
    Strip {
        /// Its frame.
        frame: geom::Frame<T>,
    },
    /// The chamfer's frustum.
    Frustum {
        /// Its frame: the apex and the axis.
        frame: geom::Frame<T>,
        /// Its slope, a number until the mint.
        slope: T,
    },
    /// The chamfer's cylinder between two feet at one distance from the
    /// axis.
    Drum {
        /// Its frame, on the axis.
        frame: geom::Frame<T>,
        /// The feet's distance from the axis.
        radius: geom::Radius<T>,
    },
}

/// **A band's spine**, as predicate 3 reads it: straight, or a circle
/// of radius `s`.
#[derive(Clone, Copy, Debug)]
pub enum Spine<T> {
    /// A straight spine: curvature zero.
    Straight,
    /// A circular spine of this radius, unminted: curvature `1/s`.
    Circle(T),
}

impl<T: Real> Spine<T> {
    /// The spine's curvature, 1/meters: `0` straight, `1/s` round.
    #[must_use]
    pub fn curvature(self) -> T {
        match self {
            Self::Straight => T::zero(),
            Self::Circle(s) => T::one() / s,
        }
    }
}

impl<T: Real> BandRecord<T> {
    /// The rolling ball's radius: a cylinder's or a torus's tube; `None`
    /// for a chamfer's band, which has no ball.
    #[must_use]
    pub fn ball(&self) -> Option<Size<T>> {
        match *self {
            Self::Cylinder { radius, .. } => Some(radius),
            Self::Torus { tube, .. } => Some(tube),
            Self::Strip { .. } | Self::Frustum { .. } | Self::Drum { .. } => None,
        }
    }

    /// The band's spine. A ruled band has none and reads as straight:
    /// predicate 3 does not run over a chamfer.
    #[must_use]
    pub fn spine(&self) -> Spine<T> {
        match *self {
            Self::Torus { spine, .. } => Spine::Circle(spine),
            Self::Cylinder { .. }
            | Self::Strip { .. }
            | Self::Frustum { .. }
            | Self::Drum { .. } => Spine::Straight,
        }
    }
}

/// **One support's trimline as numbers, and the setback to it.**
#[derive(Clone, Copy, Debug)]
pub struct TrimRecord<T: Real> {
    /// The trimline.
    pub curve: TrimShape<T>,
    /// The setback (meters) from the original edge to it.
    pub setback: T,
}

/// **A trimline's numbers**: a line, or a circle by its frame and radius.
#[derive(Clone, Copy, Debug)]
pub enum TrimShape<T: Real> {
    /// A line.
    Line(geom::Line<T>),
    /// A circle: its frame stands at its centre, normal to its plane.
    Circle {
        /// Its frame.
        frame: geom::Frame<T>,
        /// Its radius, unminted until the post-battery mint.
        radius: T,
    },
}

impl<T: Real> TrimShape<T> {
    /// The trimline as a line; `None` for a circle.
    #[must_use]
    pub fn as_line(&self) -> Option<geom::Line<T>> {
        match *self {
            Self::Line(line) => Some(line),
            Self::Circle { .. } => None,
        }
    }

    fn mint(self) -> Result<Curve3<T>, ArmRefusal> {
        Ok(match self {
            Self::Line(line) => Curve3::Line(line),
            Self::Circle { frame, radius } => {
                Curve3::Circle(geom::Circle::new(frame, sized(radius, ArmSize::Trim)?))
            }
        })
    }
}

/// **A corner ball's radius as its sphere holds it**: the ball's size
/// decided positive on the run's band, at the corner `at`.
///
/// # Errors
///
/// [`super::BlendError::SurgeryInvariant`] where the band does not
/// decide it positive: [`BALL_PAST_THE_BAND`].
pub(crate) fn ball_radius<T: geom_core::Decide>(
    radius: geom_core::Size<T>,
    at: topo::EntityId,
    band: geom_core::Band,
) -> Result<geom::Radius<T>, super::BlendError> {
    geom::Radius::of_size(radius, geom::RadiusMint::Convention, band).map_err(|_| {
        super::BlendError::SurgeryInvariant {
            at,
            detail: BALL_PAST_THE_BAND,
        }
    })
}

/// **The premise a frustum's mint stands on** ([`Unminted::Slope`]).
pub(crate) const FRUSTUM_DECIDED_A_CONE: &str = "a chamfer frustum's slope is none, on two feet \
     decided apart both along the axis and off it";

/// **A mixed corner's torus's ring**: the tube `r`, the ball's radius,
/// and the ring half, which is that radius again: `R = r + r`, then the
/// ring decided on the run's band on the numbers it holds
/// ([`geom::RingTorus::of_halves`], the tube under the convention's tube
/// row). At `f64` the doubling is exact and the held half reads `r`
/// again, the size predicate 1 decided past the band, so a refusal is
/// that premise broken: [`RING_PAST_THE_BAND`].
///
/// # Errors
///
/// [`super::BlendError::SurgeryInvariant`] where a half is not decided
/// positive; [`super::BlendError::ComputedSize`]
/// ([`ArmSize::CornerRing`]) where `r + r` is no finite length.
pub(crate) fn corner_ring<T: geom_core::Decide>(
    tube: geom_core::Size<T>,
    at: topo::EntityId,
    band: geom_core::Band,
) -> Result<geom::RingTorus<T>, super::BlendError> {
    geom::RingTorus::of_halves(tube, tube, geom::RadiusMint::TorusTube, band).map_err(|not| {
        match not {
            geom::NotARingTorus::Unbounded(refusal) => super::BlendError::ComputedSize {
                at,
                size: ArmSize::CornerRing,
                refusal,
            },
            geom::NotARingTorus::NotARing(_) => super::BlendError::SurgeryInvariant {
                at,
                detail: RING_PAST_THE_BAND,
            },
        }
    })
}

/// **The premise a mixed corner's ring's mint stands on**: its tube and
/// its ring half are both the request's size, which predicate 1 decided
/// past the run's band before any arm was built ([`BALL_PAST_THE_BAND`]'s
/// premise).
pub(crate) const RING_PAST_THE_BAND: &str = "a corner torus's ring, whose tube and ring half are \
     the request's size the size gate decided past the band, was not decided a ring where its \
     surface is minted";

/// **The premise a corner ball's mint stands on** ([`ball_radius`]):
/// predicate 1 decides the request's size past the run's band before
/// any arm is built, so the same size read on the same band where its
/// surface comes to exist is positive. A mint that refuses contradicts that step.
pub(crate) const BALL_PAST_THE_BAND: &str = "a ball's radius, which the request's size gate \
     decided past the band, was not decided positive where its surface is minted";

/// A pair in support order: the FIRST support's first when
/// `first_is_a`, else the second's. The one home of that selection,
/// for a record's trims and a minted band's alike.
fn in_order<'a, X>(a: &'a X, b: &'a X, first_is_a: bool) -> (&'a X, &'a X) {
    if first_is_a { (a, b) } else { (b, a) }
}

impl<T: Real> ArmRecord<T> {
    /// **The trim on one support, then the other's** ([`EdgeBlend::trims`]).
    pub(crate) fn trims(&self, first_is_a: bool) -> (&TrimRecord<T>, &TrimRecord<T>) {
        in_order(&self.trim_a, &self.trim_b, first_is_a)
    }
}

/// **A band read as its numbers**, on any side of the battery: a
/// record, a regulated arm (a torus's spine and tube read off its
/// token), a minted band.
pub trait Banded<T: Real> {
    /// The band's numbers.
    fn band(&self) -> BandRecord<T>;
    /// The trim on one support, then the other's ([`EdgeBlend::trims`]).
    fn trims(&self, first_is_a: bool) -> (&TrimRecord<T>, &TrimRecord<T>);
}

impl<T: Real> Banded<T> for ArmRecord<T> {
    fn band(&self) -> BandRecord<T> {
        self.band
    }
    fn trims(&self, first_is_a: bool) -> (&TrimRecord<T>, &TrimRecord<T>) {
        in_order(&self.trim_a, &self.trim_b, first_is_a)
    }
}

impl<T: Real> Banded<T> for EdgeBlend<T> {
    fn band(&self) -> BandRecord<T> {
        self.record.band
    }
    fn trims(&self, first_is_a: bool) -> (&TrimRecord<T>, &TrimRecord<T>) {
        self.record.trims(first_is_a)
    }
}

/// **A record the post-battery mint could not state**.
#[derive(Clone, Debug, PartialEq)]
pub enum Unminted {
    /// A size the battery passed is no size: a trim circle's radius past
    /// the float range, or exactly zero.
    Size(ArmRefusal),
    /// A frustum's slope is none ([`geom::ConeSlope::new`]): its
    /// generator runs along the axis or square to it. The battery decides
    /// the feet apart both ways before it asks for a cone
    /// ([`RevolvedForm`]), so only a record no battery passed reaches the
    /// mint with one: a kernel defect ([`FRUSTUM_DECIDED_A_CONE`]).
    Slope(geom::ConeSlopeRefusal),
}

/// **A link's arm once predicate 3 has decided it**. Its band holds
/// what was decided in place of the numbers it was decided on, both
/// minted from the record's own by [`ArmRecord::regulated`]
/// ([`regular_spine`]): a torus's spine and tube as predicate 3's token
/// ([`geom::SpineRegular`]), a cylinder's ball as its radius decided
/// positive under predicate 3's row ([`geom::Radius`]). A chamfer's band
/// ([`ArmRecord::ruled`]) has no spine to decide.
///
/// The mint ([`Regulated::mint`]) takes no band and decides nothing: it
/// states the surface from what the band holds. Nothing else builds one:
///
/// ```compile_fail,E0451
/// fn crossed<T: geom_core::Real>(
///     band: sweep::blend::arms::RegularBand<T>,
///     trims: [sweep::blend::arms::TrimRecord<T>; 2],
/// ) -> sweep::blend::arms::Regulated<T> {
///     let [trim_a, trim_b] = trims;
///     sweep::blend::arms::Regulated { band, trim_a, trim_b }
/// }
/// ```
///
/// and no band reaches the mint:
///
/// ```compile_fail,E0061
/// fn elsewhere(
///     arm: sweep::blend::arms::Regulated<f64>,
///     band: geom_core::Band,
/// ) {
///     let _ = arm.mint(band);
/// }
/// ```
#[derive(Debug)]
pub struct Regulated<T: Real> {
    band: RegularBand<T>,
    trim_a: TrimRecord<T>,
    trim_b: TrimRecord<T>,
}

/// **A regulated arm's band** ([`Regulated`]).
#[derive(Debug)]
pub enum RegularBand<T: Real> {
    /// The cylinder about a straight spine.
    Cylinder {
        /// The band's frame: origin on the spine, axis along it.
        frame: geom::Frame<T>,
        /// The ball's radius, decided positive by predicate 3.
        radius: geom::Radius<T>,
    },
    /// The torus about a circular spine.
    Torus {
        /// The band's frame: origin the spine's centre, axis its normal.
        frame: geom::Frame<T>,
        /// Predicate 3's token: the spine and the tube.
        ring: geom::SpineRegular<T>,
    },
    /// The chamfer's plane strip.
    Strip {
        /// The strip's frame.
        frame: geom::Frame<T>,
    },
    /// The chamfer's frustum.
    Frustum {
        /// The cone's frame.
        frame: geom::Frame<T>,
        /// The generator's slope off the axis.
        slope: T,
    },
    /// The chamfer's cylinder.
    Drum {
        /// The cylinder's frame.
        frame: geom::Frame<T>,
        /// Its radius.
        radius: geom::Radius<T>,
    },
}

/// **Why predicate 3 did not regulate a record**
/// ([`ArmRecord::regulated_as`]).
#[derive(Debug)]
pub enum Unregulated<T> {
    /// A straight spine's ball radius escalated.
    Escalated(geom_core::Indeterminate),
    /// A straight spine's ball radius decided, and not `Positive`.
    Straight {
        /// The verdict.
        verdict: geom_core::Decided,
        /// The ball's radius.
        ball: Size<T>,
    },
    /// A circular spine the token's mint refused
    /// ([`geom::SpineRegular::regular_as`]).
    Spine {
        /// The mint's refusal.
        miss: geom::SpineMiss<T>,
        /// The ball's radius.
        ball: Size<T>,
    },
    /// A fillet's request on a band with no rolling ball (a chamfer's).
    NoBall,
    /// A chamfer's request on a rolling ball's band.
    RollingBall,
}

/// **What predicate 3 decided of a spine and its ball**
/// ([`regular_spine`]).
#[derive(Debug)]
pub(crate) enum RegularSpine<T: Real> {
    /// A straight spine: the ball's radius, decided positive.
    Straight(geom::Radius<T>),
    /// A circular spine: its token.
    Circle(geom::SpineRegular<T>),
}

/// **Predicate 3**, on `band`: a straight spine's margin `(1 − r·κ)·r`
/// at `κ = 0` is the ball's radius `r`, decided positive as the band
/// cylinder's radius ([`geom::RadiusMint::BlendCylinder`]); a circular
/// spine by the token's one mint ([`geom::SpineRegular::regular_as`])
/// under [`super::BlendDecision::SpineRegularity`]'s row.
///
/// # Errors
///
/// [`Unregulated::Escalated`] or [`Unregulated::Straight`] on a straight
/// spine, [`Unregulated::Spine`] on a circular one.
pub(crate) fn regular_spine<T: geom_core::Decide>(
    spine: Spine<T>,
    ball: Size<T>,
    band: geom_core::Band,
) -> Result<RegularSpine<T>, Unregulated<T>> {
    match spine {
        Spine::Straight => geom::Radius::of_size(ball, geom::RadiusMint::BlendCylinder, band)
            .map(RegularSpine::Straight)
            .map_err(|not| match not.verdict {
                Ok(verdict) => Unregulated::Straight { verdict, ball },
                Err(source) => Unregulated::Escalated(source),
            }),
        Spine::Circle(s) => {
            geom::SpineRegular::regular_as(super::BlendDecision::SpineRegularity, s, ball, band)
                .map(RegularSpine::Circle)
                .map_err(|miss| Unregulated::Spine { miss, ball })
        }
    }
}

impl<T: geom_core::Decide> ArmRecord<T> {
    /// **This record once predicate 3 has decided it on `band`**
    /// ([`Regulated`], [`regular_spine`]): its own spine and ball.
    ///
    /// # Errors
    ///
    /// [`regular_spine`]'s, or [`Unregulated::NoBall`] for a chamfer's
    /// band.
    pub fn regulated(self, band: geom_core::Band) -> Result<Regulated<T>, Unregulated<T>> {
        let (frame, ball) = match self.band {
            BandRecord::Torus { frame, tube, .. } => (frame, tube),
            BandRecord::Cylinder { frame, radius } => (frame, radius),
            BandRecord::Strip { .. } | BandRecord::Frustum { .. } | BandRecord::Drum { .. } => {
                return Err(Unregulated::NoBall);
            }
        };
        let regular = match regular_spine(self.band.spine(), ball, band)? {
            RegularSpine::Straight(radius) => RegularBand::Cylinder { frame, radius },
            RegularSpine::Circle(ring) => RegularBand::Torus { frame, ring },
        };
        Ok(Regulated {
            band: regular,
            trim_a: self.trim_a,
            trim_b: self.trim_b,
        })
    }

    /// **Predicate 3's step on one record of a `kind` request**: a
    /// fillet's regulated on `band` ([`Self::regulated`]), a chamfer's
    /// ruled ([`Self::ruled`]).
    ///
    /// # Errors
    ///
    /// [`Self::regulated`]'s for a fillet; [`Unregulated::RollingBall`]
    /// for a chamfer's request on a ball's band.
    pub fn regulated_as(
        self,
        kind: super::BlendKind,
        band: geom_core::Band,
    ) -> Result<Regulated<T>, Unregulated<T>> {
        match kind {
            super::BlendKind::Fillet => self.regulated(band),
            super::BlendKind::Chamfer => self.ruled().ok_or(Unregulated::RollingBall),
        }
    }
}

impl<T: Real> ArmRecord<T> {
    /// **A chamfer's record, which predicate 3 asks nothing**
    /// ([`Regulated`]): a ruled band has no spine to decide. `None` for a
    /// rolling ball's band, which only [`Self::regulated`] takes.
    #[must_use]
    pub fn ruled(self) -> Option<Regulated<T>> {
        let regular = match self.band {
            BandRecord::Strip { frame } => RegularBand::Strip { frame },
            BandRecord::Frustum { frame, slope } => RegularBand::Frustum { frame, slope },
            BandRecord::Drum { frame, radius } => RegularBand::Drum { frame, radius },
            BandRecord::Torus { .. } | BandRecord::Cylinder { .. } => return None,
        };
        Some(Regulated {
            band: regular,
            trim_a: self.trim_a,
            trim_b: self.trim_b,
        })
    }
}

impl<T: Real> Banded<T> for Regulated<T> {
    fn band(&self) -> BandRecord<T> {
        match &self.band {
            RegularBand::Cylinder { frame, radius } => BandRecord::Cylinder {
                frame: *frame,
                radius: radius.size(),
            },
            RegularBand::Torus { frame, ring } => BandRecord::Torus {
                frame: *frame,
                spine: ring.spine().get(),
                tube: ring.tube(),
            },
            RegularBand::Strip { frame } => BandRecord::Strip { frame: *frame },
            RegularBand::Frustum { frame, slope } => BandRecord::Frustum {
                frame: *frame,
                slope: *slope,
            },
            RegularBand::Drum { frame, radius } => BandRecord::Drum {
                frame: *frame,
                radius: *radius,
            },
        }
    }
    fn trims(&self, first_is_a: bool) -> (&TrimRecord<T>, &TrimRecord<T>) {
        in_order(&self.trim_a, &self.trim_b, first_is_a)
    }
}

impl<T: Real> Regulated<T> {
    /// **The one post-battery mint**: the band and its trimlines, stated
    /// from what the band holds; it decides nothing. A torus's ring is
    /// its token's ([`geom::RingTorus::of_regular_spine`]), a cylinder's
    /// radius the one predicate 3 decided.
    ///
    /// # Errors
    ///
    /// [`Unminted::Size`] for a trim circle whose radius is no size;
    /// [`Unminted::Slope`] for a frustum whose slope is none.
    pub fn mint(self) -> Result<EdgeBlend<T>, Unminted> {
        let record = ArmRecord {
            band: self.band(),
            trim_a: self.trim_a,
            trim_b: self.trim_b,
        };
        let surface = match self.band {
            RegularBand::Torus { frame, ring } => Surface::Torus {
                frame,
                ring: geom::RingTorus::of_regular_spine(ring),
            },
            RegularBand::Cylinder { frame, radius } | RegularBand::Drum { frame, radius } => {
                Surface::Cylinder { frame, radius }
            }
            RegularBand::Strip { frame } => Surface::Plane { frame },
            RegularBand::Frustum { frame, slope } => Surface::Cone(geom::Cone::at_apex(
                frame,
                geom::ConeSlope::new(slope).map_err(Unminted::Slope)?,
            )),
        };
        let trim = |t: TrimRecord<T>| t.curve.mint().map(|c| (c, t.setback));
        Ok(EdgeBlend {
            surface,
            trim_a: trim(record.trim_a).map_err(Unminted::Size)?,
            trim_b: trim(record.trim_b).map_err(Unminted::Size)?,
            record,
        })
    }
}

/// **A minted band**: the blend surface and its per-support trimlines,
/// stated by [`Regulated::mint`] once the battery has passed.
#[derive(Clone, Debug)]
pub struct EdgeBlend<T: Real> {
    /// The blend surface itself: the fillet's cylinder or torus, or
    /// the chamfer's plane, cone or cylinder.
    pub surface: Surface<T>,
    /// The trimline on the FIRST support, and the setback (meters)
    /// from the original edge to it, measured in that support.
    pub trim_a: (Curve3<T>, T),
    /// The trimline on the SECOND support, likewise.
    pub trim_b: (Curve3<T>, T),
    /// The numbers it was minted from, which a reader of numbers reads
    /// on either side of the battery.
    pub record: ArmRecord<T>,
}

/// One support's trimline and the setback to it, as [`EdgeBlend`]
/// stores them.
pub(crate) type Trim<T> = (Curve3<T>, T);

impl<T: Real> EdgeBlend<T> {
    /// **The trim on one support, then the other's**: the FIRST
    /// support's (`trim_a`) first when `first_is_a`, else the second's.
    /// Callers name the support by FACE (`first_is_a = link.face_a ==
    /// face`), never by slot: `face_a` is whichever support carries
    /// `he_plus`, which the request does not choose. The one home of
    /// that selection.
    pub(crate) fn trims(&self, first_is_a: bool) -> (&Trim<T>, &Trim<T>) {
        in_order(&self.trim_a, &self.trim_b, first_is_a)
    }
}

/// **The rolling ball's section of a link's band through `p`**: the
/// circle of the ball's radius about the spine's point in the plane
/// through `p` normal to the spine, and that plane's unit normal. A
/// cylinder band's is its transverse circle (centre the axis foot, normal
/// the axis), a torus band's its meridian (centre the spine circle at
/// `p`'s azimuth, normal the azimuth's tangent). `None` for a band with no
/// rolling ball.
#[derive(Clone, Copy, Debug)]
pub(crate) struct BallSection<T: Real> {
    pub(crate) centre: Point3<T>,
    pub(crate) normal: geom_core::UnitVec3<T>,
    pub(crate) radius: T,
}

impl<T: Real> BallSection<T> {
    pub(crate) fn of(band: &BandRecord<T>, p: Point3<T>) -> Option<Self> {
        match *band {
            BandRecord::Cylinder { frame, radius } => {
                let (origin, axis) = (frame.origin(), frame.axis());
                Some(Self {
                    centre: origin + axis * (p - origin).dot(axis),
                    normal: frame.axis_unit(),
                    radius: radius.get(),
                })
            }
            BandRecord::Torus { frame, spine, tube } => {
                let (center, axis) = (frame.origin(), frame.axis());
                let radial = perp_unit(p - center, frame.axis_unit());
                Some(Self {
                    centre: center + radial * spine,
                    normal: geom_core::UnitVec3::along(axis.cross(radial)),
                    radius: tube.get(),
                })
            }
            BandRecord::Strip { .. } | BandRecord::Frustum { .. } | BandRecord::Drum { .. } => None,
        }
    }
}

/// **How a band about a circular rim stands at a point `p` of the rim**:
/// the rim's unit tangent there, normal to the plane through `p` and the
/// axis, and the ball's circle in that plane, `None` for a chamfer's band,
/// whose section there is a generator.
#[derive(Clone, Copy, Debug)]
pub(crate) struct RimStation<T: Real> {
    pub(crate) tangent: geom_core::UnitVec3<T>,
    pub(crate) ball: Option<BallSection<T>>,
}

impl<T: Real> RimStation<T> {
    /// `None` for a band about a straight spine. The axis is read off a trim,
    /// which every band about one has a circle for: a plane band's record
    /// is a straight strip's too.
    pub(crate) fn of(blend: &impl Banded<T>, p: Point3<T>) -> Option<Self> {
        let TrimShape::Circle { frame, .. } = &blend.trims(true).0.curve else {
            return None;
        };
        let radial = perp_unit(p - frame.origin(), frame.axis_unit());
        Some(Self {
            tangent: geom_core::UnitVec3::along(frame.axis().cross(radial)),
            ball: BallSection::of(&blend.band(), p),
        })
    }
}

/// **A chamfer band's foot through `p` on one of its trims**: a strip's
/// trimline's foot of `p`, a band of revolution's trim circle at `p`'s azimuth. At
/// a junction point both are the setback along that support's inward
/// unit, so two links' feet on one support coincide where their bands
/// share their section, the generator between the two feet.
pub(crate) fn chamfer_setback_point<T: Real>(trim: &TrimShape<T>, p: Point3<T>) -> Point3<T> {
    match *trim {
        TrimShape::Line(line) => line.foot(p),
        TrimShape::Circle { frame, radius } => {
            frame.origin() + perp_unit(p - frame.origin(), frame.axis_unit()) * radius
        }
    }
}

/// The corner ball of a uniform trihedral vertex: a sphere patch (the
/// spherical triangle bounded by the three contact circles with the
/// three incident edge cylinders), resting inside the material at a
/// convex corner and in the void at a concave one.
#[derive(Clone, Debug)]
pub struct CornerBall<T: Real> {
    /// The frame of the sphere the octant patch lies on —
    /// **measurement-only**: the carve reads [`CornerBall::center`] and
    /// mints the production chart one level up (`build`'s octant chart
    /// pick), because the iso-rectangle criterion needs the corner's
    /// incident LINKS and third support, which three normals cannot see.
    /// This chart ([`corner_chart`] over the side's own feet) exists so
    /// the arm is measurable as a value, coherent on both sides.
    pub frame: geom::Frame<T>,
    /// The ball's radius, minted: the corner sphere's radius.
    pub radius: Size<T>,
    /// The ball centre — the point at distance `r` from all three
    /// support planes, on the side the corner's convexity picks. The
    /// one field the carve consumes.
    pub center: Point3<T>,
    /// `|det(n₁, n₂, n₃)|` for the three outward support normals —
    /// **measurement-only**: predicate 6 classifies this margin
    /// BEFORE any ball exists (the C8 ordering), from the same
    /// determinant recomputed on the battery's own inputs; the field
    /// exposes the solve's conditioning to rows that measure the arm.
    pub independence: T,
}

/// The rim blend of a plane meeting a sphere along a circle — the pip
/// rims. Named separately from [`EdgeBlend`] only in the docs: it is
/// minted from [`plane_sphere_blend`]'s record like every other arm's
/// band.
pub type RimBlend<T> = EdgeBlend<T>;

/// Which analytic arm a link took — carried on the link so the report
/// and the tests can enumerate coverage without re-deriving it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlendArm {
    /// Plane–plane edge → cylinder patch, straight spine.
    PlanePlaneCylinder,
    /// Plane–sphere circular rim → torus patch, circular spine.
    ///
    /// Apart from [`Self::CoaxialTorus`], whose sheet would trace the pair
    /// too, because this pair decides less: a sphere is about every line
    /// through its centre, so it shares the plane's normal without a
    /// coaxiality to classify or to record, and the band's axis is that
    /// normal bit for bit rather than the rim circle's.
    /// `verbs_arms2_arms::the_shared_reduction_agrees_with_the_plane_sphere_arm`
    /// holds the two to one answer.
    PlaneSphereTorus,
    /// Plane–plane edge → flat strip at equal setback, no spine. The
    /// chamfer's open-chain arm ([`chamfer_strip`]).
    PlanePlaneStrip,
    /// Two surfaces of revolution about the rim's own axis (planes square
    /// to it, cylinders, cones, spheres and tori) meeting in a circle
    /// about it → torus patch, circular spine. Which kinds the two are is
    /// their traces' ([`Meridian::trace`]), not the arm's.
    CoaxialTorus,
    /// Two parallel cylinders meeting along a common ruling → cylinder
    /// patch, straight spine. The open-chain surgery carves its band
    /// between TRANSVERSE CAPS — plane faces perpendicular to the
    /// ruling, where the band ends in the cap's own section of it.
    CylinderCylinderCylinder,
    /// Cylinder and a plane containing its axis direction, meeting
    /// along a ruling → cylinder patch, straight spine. Carved between
    /// plane caps exactly as the row above.
    CylinderPlaneCylinder,
    /// The [`Self::CoaxialTorus`] pairs at equal setback → the cone
    /// through the two foot circles, or the plane or the cylinder it
    /// becomes where the feet stand at one height or one distance from
    /// the axis; no spine ([`coaxial_chamfer`]).
    CoaxialChamfer,
}

impl BlendArm {
    /// Whether this arm blends a plane–plane support pair — the pair
    /// the in-place open-chain surgery carves between trivalent
    /// corners, whichever band the request grafts onto it.
    #[must_use]
    pub fn is_plane_plane(self) -> bool {
        matches!(self, Self::PlanePlaneCylinder | Self::PlanePlaneStrip)
    }

    /// Whether this arm is a CHAMFER's: a ruled band at equal setback
    /// rather than a rolling ball's envelope.
    #[must_use]
    pub fn is_chamfer(self) -> bool {
        matches!(self, Self::PlanePlaneStrip | Self::CoaxialChamfer)
    }

    /// Whether this arm's band is a surface of revolution about its
    /// supports' common axis, meeting each support in a circle about it
    /// — the shape a closed rim's band is carved from: the fillet's
    /// torus ([`Self::is_coaxial_torus`]) or the chamfer's band.
    #[must_use]
    pub fn is_coaxial(self) -> bool {
        self.is_coaxial_torus() || self == Self::CoaxialChamfer
    }

    /// Whether the band meets its supports TANGENTIALLY along its
    /// trimlines — every rolling ball's does — or crosses them at a
    /// definite angle, as a chamfer's does.
    #[must_use]
    pub fn meets_supports_tangentially(self) -> bool {
        !self.is_chamfer()
    }

    /// Whether this arm is a RULED one — a cylinder band about a
    /// straight spine over curved supports sharing the ruling, whose
    /// open chain terminates in plane caps rather than corners.
    #[must_use]
    pub fn is_ruled(self) -> bool {
        matches!(
            self,
            Self::CylinderCylinderCylinder | Self::CylinderPlaneCylinder
        )
    }

    /// Whether this arm's blend is the TORUS about a circular spine —
    /// the shape a CLOSED rim's fillet band is built from, whatever kinds
    /// its two supports are. Every coaxial-revolution pair mints one; the
    /// ruled pairs mint a cylinder and meet along an open edge instead.
    #[must_use]
    pub fn is_coaxial_torus(self) -> bool {
        matches!(self, Self::PlaneSphereTorus | Self::CoaxialTorus)
    }

    /// The arm's name, for refusal text and report rows. The
    /// [`super::BlendError::SpineUnsupported`] payload's hand-written
    /// roster is checked against exactly these strings, so a new arm
    /// that is not advertised there fails a test rather than shipping a
    /// stale refusal.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::PlanePlaneCylinder => "plane–plane → cylinder",
            Self::PlaneSphereTorus => "plane–sphere → torus",
            Self::PlanePlaneStrip => "plane–plane → strip",
            Self::CoaxialTorus => "coaxial surfaces of revolution → torus",
            Self::CylinderCylinderCylinder => "cylinder–cylinder → cylinder",
            Self::CylinderPlaneCylinder => "cylinder–plane(∥) → cylinder",
            Self::CoaxialChamfer => "coaxial surfaces of revolution → cone, plane or cylinder",
        }
    }

    /// The support KINDS this arm takes, either support of any of them.
    ///
    /// The refusal's roster names the PAIRS ([`Self::name`]); a refused
    /// caller tests the kinds first, so the recourse sentence names
    /// these.
    /// `verbs_arms2_arms::the_spine_kind_recourse_names_a_family_for_every_arm`
    /// ties the sentence to them.
    #[must_use]
    pub fn kinds(self) -> &'static [geom::SurfaceKind] {
        use geom::SurfaceKind::{Cone, Cylinder, Plane, Sphere, Torus};
        match self {
            Self::PlanePlaneCylinder | Self::PlanePlaneStrip => &[Plane],
            Self::PlaneSphereTorus => &[Plane, Sphere],
            Self::CoaxialTorus | Self::CoaxialChamfer => &[Plane, Cylinder, Cone, Sphere, Torus],
            Self::CylinderCylinderCylinder => &[Cylinder],
            Self::CylinderPlaneCylinder => &[Cylinder, Plane],
        }
    }

    /// Every arm, for the coverage rows and the refusal-roster check.
    pub const ALL: [Self; 7] = [
        Self::PlanePlaneCylinder,
        Self::PlaneSphereTorus,
        Self::PlanePlaneStrip,
        Self::CoaxialTorus,
        Self::CylinderCylinderCylinder,
        Self::CylinderPlaneCylinder,
        Self::CoaxialChamfer,
    ];
}

/// **The decision every band's and patch's frame mint takes**,
/// [`super::BlendDecision::CarrierFrame`]'s.
pub(crate) const fn carrier_frame() -> super::BlendDecision {
    super::BlendDecision::CarrierFrame
}

/// **A band's or patch's frame about an axis already decided**: `aim`
/// its axis to rounding, taken over its length
/// ([`RigidMotion::from_aim_and_reference`]), so a caller that runs a
/// sibling along the axis reads the frame's own; its seam the part of
/// `reference` off it, decided
/// ([`RigidMotion::from_aim_and_reference`] under [`carrier_frame`]).
///
/// # Errors
///
/// [`OrthonormalizeError`] under [`geom_core::OrthoAxis::V`] where
/// `reference` lies along `aim`, or in band of it.
pub(crate) fn frame_about<T: Decide>(
    origin: Point3<T>,
    aim: UnitVec3<T>,
    reference: Vec3<T>,
    band: Band,
) -> Result<geom::Frame<T>, OrthonormalizeError> {
    RigidMotion::from_aim_and_reference(origin, aim, reference, carrier_frame(), band)
        .map(|m| geom::Frame::of_motion(&m))
}

/// **A band's or patch's frame about a raw axis**: [`frame_about`] with
/// the axis's own length decided first
/// ([`RigidMotion::from_axis_and_reference`]).
///
/// # Errors
///
/// [`OrthonormalizeError`] under [`geom_core::OrthoAxis::U`] where
/// `axis` has no decided direction, and [`frame_about`]'s.
pub(crate) fn frame_along<T: Decide>(
    origin: Point3<T>,
    axis: Vec3<T>,
    reference: Vec3<T>,
    band: Band,
) -> Result<geom::Frame<T>, OrthonormalizeError> {
    RigidMotion::from_axis_and_reference(origin, axis, reference, carrier_frame(), band)
        .map(|m| geom::Frame::of_motion(&m))
}

/// **The unit radial of a point's offset `x` about the axis `a`**: a
/// reading of where a point is about a circle's or a cone's axis, never
/// a chart's seam (those are minted, [`frame_about`]). Poison where `x`
/// lies along `a`, a point on the axis, which has no azimuth.
pub(in crate::blend) fn perp_unit<T: Real>(x: Vec3<T>, a: UnitVec3<T>) -> Vec3<T> {
    let a = a.get();
    // Named binding so the interval-square tripwire's self-multiplication
    // grep does not false-positive on `a * a.dot(x)` (a vector scaled by a
    // projection coefficient, not a scalar square).
    let along = a.dot(x);
    (x - a * along).normalize()
}

/// **The plane–plane edge blend**: the rolling ball of radius `r`
/// tangent to both planes, rolled along their common edge.
///
/// With outward normals `n_a`, `n_b` and any point `p` on the edge,
/// the ball centre solves `(c − p)·n_a = (c − p)·n_b = −r` (inside
/// the material by `r` from each support), giving the closed form
/// `c = p − r·(n_a + n_b)/(1 + n_a·n_b)` — the spine, a straight line
/// along the edge direction `tau`. The blend is the cylinder about
/// that line with radius `r`; the trimline on each support is the
/// ruling through the ball's foot on that plane, and the setback is
/// `r·√((1 − d)/(1 + d))` with `d = n_a·n_b` (equivalently
/// `r·tan(φ/2)` for the outward-normal angle φ) — derived here once
/// and consumed by predicate 2.
///
/// `convexity` picks the side through [`signed`]: on a
/// concave chain the ball rolls on the far side of both supports, which
/// is the same formula with `r` negated.
///
/// # Errors
///
/// [`frame_about`]'s, for the cylinder's seam: `n_a` along `tau`.
pub fn plane_plane_blend<T: Decide>(
    p: Point3<T>,
    tau: UnitVec3<T>,
    n_a: Vec3<T>,
    n_b: Vec3<T>,
    size: Size<T>,
    convexity: Convexity,
    band: Band,
) -> Result<ArmRecord<T>, OrthonormalizeError> {
    let radius = size.get();
    let signed = signed(convexity, radius);
    let d = n_a.dot(n_b);
    let one = T::one();
    let center = p - (n_a + n_b) * (signed / (one + d));
    let side = ball_side(convexity, geom_brep::FaceSense::ALONG);
    let (a, b) = (
        SupportTrace::Straight { normal: n_a, side },
        SupportTrace::Straight { normal: n_b, side },
    );
    let foot_a = a.contact(center, radius);
    let foot_b = b.contact(center, radius);
    let setback = radius * ((one - d) / (one + d)).sqrt();
    // The trims run along the band's own axis, the frame's `w`: the one
    // copy of the spine's direction (`tau`, kept as `frame_about` keeps
    // its aim).
    let frame = frame_about(center, tau, a.foot(center), band)?;
    let dir = frame.axis_unit();
    let trim = |origin| TrimRecord {
        curve: TrimShape::Line(geom::Line { origin, dir }),
        setback,
    };
    Ok(ArmRecord {
        band: BandRecord::Cylinder {
            frame,
            radius: size,
        },
        trim_a: trim(foot_a),
        trim_b: trim(foot_b),
    })
}

/// **The plane–sphere rim blend**: a plane with outward normal `n`
/// through `origin`, meeting a sphere of radius `sphere_r` centred at
/// `sphere_c` along a circle.
///
/// The ball centre sits at distance `r` from the plane and on the
/// OFFSET SPHERE — the locus at distance `r` from the sphere — on the
/// side of both supports the chain's stored convexity verdict picks
/// (S10/S11): the material side of each on a CONVEX chain, the void
/// side of each on a CONCAVE one, where the ball rolls in the void.
/// That is ONE fold, [`signed`] (`±r`), homed beside the chain's
/// verdict in `battery` and shared with [`plane_plane_blend`], `open::planar::corner_plan`
/// and — as the side [`ball_side`] — the shared sheet
/// reduction (`battery::curved_arm`); [`corner_ball`] alone spells its
/// NEGATIVE, the rest depth. Which side of the
/// SPHERE its material is on is the pair's own second configuration
/// and is read from the sphere face's stored sense bit, never from a
/// normal: a sphere's chart normal is the outward radial
/// (`geom::Surface::Sphere`), so `sphere_convex` (the stored `sense`)
/// says the material is INSIDE the sphere. The centre rides at `R − r`
/// where the sphere's sense AGREES with the chain's convexity (a
/// convex chain against a convex sphere — the dome; a concave chain
/// against a pocket) and at `R + r` where it does not (a convex chain
/// against a pip's dimple; a concave chain against a boss).
/// Everything else is one derivation:
///
/// - the spine is the CIRCLE of radius `s = √(offset² − h²)`,
///   `h = (c_s − o)·n + signed`, in the offset plane, and the blend is
///   the torus about it;
/// - both trimlines are circles coaxial with the spine: radius `s` on
///   the plane (at `spine_center + n·signed`, which is the plane) and
///   `R·s/offset` on the sphere;
/// - the plane's setback is `|s − a|` for the rim radius `a`, spelled
///   by the agreement bit above: where the offset is `R + r` the
///   blend widens the plane's boundary (`s > a` — a pip's blend eats
///   into the flat face rather than into the pocket; a boss's rests
///   outside its footprint), where it is `R − r` it shrinks it.
///
/// **The setback convention, stated once, HERE, because this is where
/// the two spellings diverge.** This arm spells the plane's setback by
/// case — `a − s` on the inner offset, `s − a` on the outer — which is
/// the POSITIVE displacement in every quadrant (the sign of `s − a` is
/// the agreement bit itself, so a wrong fold reads as a NEGATIVE length,
/// which predicate 2 would turn into a wider margin;
/// `review_h4_r1_probes::the_plane_sphere_fold_is_an_xnor_in_all_four_quadrants`
/// pins the value in all four); the shared sheet reduction ([`Meridian::blend`],
/// [`Ruling::blend`]) returns the unsigned Euclidean displacement of the
/// trimline from the rim, on both supports. Predicate 2 consumes them
/// identically, as `gap − setback − setback`, so the unsigned form is
/// the CONSERVATIVE one — it can only shrink the margin, never widen
/// it — and the two agree in magnitude everywhere (pinned by
/// `verbs_arms2_arms::the_shared_reduction_agrees_with_the_plane_sphere_arm`,
/// which compares `|signed|` against the unsigned and says why).
///
/// **Neither degenerate case is gated here**, and they are two
/// different cases, not one:
///
/// - `s² ≤ 0` — no spine circle exists: the offset plane misses the
///   offset sphere, or touches it at one point, so no ball of radius
///   `r` rolls along the rim touching both supports (on the dome, a
///   ball inside the sphere and on its equator's plane, from
///   `r = R/2`, where the one ball resting on both sits on the axis). `s` would be poison. The caller decides it first,
///   from [`plane_sphere_room`], and refuses typed before this arm runs.
/// - `0 < s ≤ r` — a spine circle exists but the tube swallows it: `s`
///   and `1/s` are ordinary finite numbers, and predicate 3 refuses
///   `SpineIrregular` on the FINITE curvature.
///
/// Classification at the caller: `s` and the trim radii ride the record
/// unminted to the predicates and the post-battery mint. The torus's
/// frame alone is decided here: its axis is the plane's own unit normal
/// `n`, a direction already minted (a plane's gradient is its frame's
/// axis), so only its seam is decided, the plane's own `u_ref` laid
/// square to `n`.
///
/// # Errors
///
/// [`frame_about`]'s, for the torus's frame: `plane_u_ref` along `n`.
#[allow(clippy::too_many_arguments)]
pub fn plane_sphere_blend<T: Decide>(
    origin: Point3<T>,
    normal: UnitVec3<T>,
    plane_u_ref: Vec3<T>,
    sphere_c: Point3<T>,
    sphere_r: T,
    size: Size<T>,
    sphere_convex: geom_brep::FaceSense,
    convexity: Convexity,
    band: Band,
) -> Result<ArmRecord<T>, OrthonormalizeError> {
    let radius = size.get();
    let n = normal.get();
    let PlaneSphereFold {
        signed,
        depth,
        h,
        side,
        offset,
    } = PlaneSphereFold::of(
        origin,
        n,
        sphere_c,
        sphere_r,
        radius,
        sphere_convex,
        convexity,
    );
    let s2 = (offset - h) * (offset + h);
    let s = s2.sqrt();
    let spine_center = sphere_c - n * h;
    let frame = frame_about(spine_center, normal, plane_u_ref, band)?;
    let u_ref = frame.u_ref();
    // The rim circle the blend replaces: the sphere ∩ plane locus.
    let rim2 = (sphere_r - depth) * (sphere_r + depth);
    let rim = rim2.max(T::zero()).sqrt();
    // The contact circle on the sphere: the sphere point along the
    // line from its centre to the spine, scaled to radius R.
    let scale = sphere_r / offset;
    let sphere_trim_c = sphere_c - n * (h * scale);
    let sphere_trim_r = s * scale;
    // Setback on the sphere: the EUCLIDEAN displacement of the
    // trimline from the rim. Predicate 2 compares it against face
    // extents measured the same way, so the two sides of that
    // inequality are in one metric — an arc-length setback against a
    // straight-line extent would be comparing different quantities.
    let rim_pt = sphere_c - n * depth + u_ref * rim;
    let con_pt = sphere_trim_c + u_ref * sphere_trim_r;
    Ok(ArmRecord {
        band: BandRecord::Torus {
            frame,
            spine: s,
            tube: size,
        },
        trim_a: TrimRecord {
            curve: TrimShape::Circle {
                frame: frame.with_origin(spine_center + n * signed),
                radius: s,
            },
            // The plane's setback: the POSITIVE displacement of the
            // trimline from the rim in every quadrant (`s < rim` on the
            // inner offset, `s > rim` on the outer — function docs),
            // spelled by the bit rather than as `|s − rim|` so a wrong
            // fold reads as a negative length instead of hiding.
            setback: sided(side, rim - s),
        },
        trim_b: TrimRecord {
            curve: TrimShape::Circle {
                frame: frame.with_origin(sphere_trim_c),
                radius: sphere_trim_r,
            },
            setback: (con_pt - rim_pt).norm(),
        },
    })
}

/// The plane–sphere pair's one fold, read by [`plane_sphere_blend`] and
/// [`plane_sphere_room`] alike.
struct PlaneSphereFold<T: Real> {
    /// The ball's signed depth into the plane's material
    /// ([`signed`]).
    signed: T,
    /// The sphere centre's height over the plane along `n`.
    depth: T,
    /// The sphere centre's height over the OFFSET plane the ball
    /// centre rides.
    h: T,
    /// The ball's side of the sphere.
    side: SurfaceSide,
    /// The signed radius of the offset sphere the ball centre rides.
    offset: T,
}

impl<T: Real> PlaneSphereFold<T> {
    fn of(
        origin: Point3<T>,
        n: Vec3<T>,
        sphere_c: Point3<T>,
        sphere_r: T,
        radius: T,
        sphere_convex: geom_brep::FaceSense,
        convexity: Convexity,
    ) -> Self {
        // The one fold (`battery::signed`): the ball is `r` INTO the
        // plane's material on a convex chain and `r` out of it on a
        // concave one.
        let signed = signed(convexity, radius);
        let depth = (sphere_c - origin).dot(n);
        // The same fold read against the sphere's stored sense: the ball
        // rests on the sphere's MATERIAL side — inside it — exactly when
        // that sense agrees with the chain's convexity.
        let side = ball_side(convexity, sphere_convex);
        Self {
            signed,
            depth,
            h: depth + signed,
            side,
            // The offset sphere the ball centre rides, selected
            // STRUCTURALLY.
            offset: sphere_r - sided(side, radius),
        }
    }
}

/// **`BlendDecision::BallRoom`'s margin on the plane–sphere arm**, in METERS:
/// the offset sphere's SIGNED radius less the offset plane's distance
/// from its centre, `(R ∓ r) − |h|` in [`plane_sphere_blend`]'s terms —
/// the line × circle margin [`offset_room`] reads in a sheet, here in
/// the meridian. It is positive exactly where `s² = offset² − h² > 0`
/// with the offset on the ball's side, so where the spine circle
/// exists. The radius is signed, not taken in magnitude: past `r = R`
/// with the ball inside the sphere, `R − r` is a ball holding the
/// sphere, not resting on it, and the margin keeps falling with the
/// overshoot rather than reading that tangency. With the ball outside
/// the sphere the offset is `R + r`, positive at every radius.
///
/// On the dome (a ball inside a sphere of radius `R`, on the plane
/// through its centre) it is `R − 2r` at every radius: the largest ball
/// a hemisphere holds has `r = R/2`. On a plane at distance `d` from
/// the centre it is `R − r − |d ± r|`, so a cap holds more room than the
/// hemisphere on one side and less on the other.
#[must_use]
pub fn plane_sphere_room<T: Real>(
    origin: Point3<T>,
    n: Vec3<T>,
    sphere_c: Point3<T>,
    sphere_r: T,
    radius: T,
    sphere_convex: geom_brep::FaceSense,
    convexity: Convexity,
) -> T {
    let fold = PlaneSphereFold::of(
        origin,
        n,
        sphere_c,
        sphere_r,
        radius,
        sphere_convex,
        convexity,
    );
    fold.offset - fold.h.abs()
}

// ------------------------------------------------------------------
// The shared sheet reduction: one derivation for every curved-support
// constant-radius arm.
// ------------------------------------------------------------------

/// One support reduced to its **trace in the blend sheet** — the plane
/// the pair's own symmetry confines the rolling ball's centre to (the
/// module docs' one derivation).
///
/// Both traces and the rim point lie in that sheet, so the centre
/// problem is two-dimensional and closed-form: a line and a circle are
/// the only traces an analytic surface of revolution cuts in its own
/// meridian, and the same two are all a cylinder or a plane cuts in a
/// cross-section normal to a ruling.
///
/// **`side` is the ball's side of the support as the support's chart
/// sees it, and it is the only place one enters an arm.** It is
/// [`SurfaceSide::Inner`] when the ball's centre lies on the side the
/// support's chart normal points AWAY from — the support's material side
/// on a `sense: true` face — and [`SurfaceSide::Outer`] when it lies on
/// the side the chart normal points into; [`ball_side`] is
/// where it is read, from stored structure and never from a sampled
/// normal (S10/S11). It selects the `R ∓ r` fold: every consumer spells
/// it as [`sided`], a conditional negation of the radius or of the
/// foot direction, so it is a side here and never a `±1`.
#[derive(Clone, Copy, Debug)]
pub enum SupportTrace<T: Real> {
    /// A STRAIGHT trace: the line through the rim point whose unit
    /// normal in the sheet is the support's own chart normal there. A
    /// plane ⊥ the axis, a coaxial cylinder and a coaxial cone all cut
    /// their meridian in one, as does a plane containing a ruling in the
    /// cross-section normal to it.
    ///
    /// The line is anchored at the RIM, not at the support's stored
    /// origin — every such support passes through the rim by
    /// construction, and anchoring there keeps the reduction free of the
    /// support's own axis anchor (a cylinder's `origin`, a cone's
    /// `apex`), which carries placement round-off the rim does not.
    Straight {
        /// The support's unit chart normal at the rim, which lies in the
        /// sheet.
        normal: Vec3<T>,
        /// The ball's side of the support (type docs).
        side: SurfaceSide,
    },
    /// A ROUND trace: the circle the support cuts in the sheet — a
    /// sphere centred on the axis or a torus about it in its meridian, a
    /// cylinder about the ruling in the cross-section.
    Round {
        /// The trace circle's centre, in the sheet.
        center: Point3<T>,
        /// Its radius (a torus's its tube's): the support's witness's ([`geom::Radius`]), decided
        /// positive where the support was minted.
        radius: T,
        /// The ball's side of the support (type docs).
        side: SurfaceSide,
    },
}

impl<T: Real> SupportTrace<T> {
    /// Where the ball at `center` touches this support: back off the
    /// centre by `radius` along the trace's own outward direction.
    fn contact(self, center: Point3<T>, radius: T) -> Point3<T> {
        match self {
            Self::Straight { .. } => center + self.foot(center) * radius,
            Self::Round {
                center: c,
                radius: rr,
                side,
            } => c + (center - c) * (rr / (rr - sided(side, radius))),
        }
    }

    /// **The chamfer's foot on this support**: the point of the trace at
    /// straight-line distance `setback` from its own point `p`, on the
    /// side the unit tangent `inward` leaves `p` by.
    #[must_use]
    pub fn setback_foot(self, p: Point3<T>, inward: Vec3<T>, setback: T) -> Point3<T> {
        p + self.toward_foot(p, inward, setback) * setback
    }

    /// The unit direction from `p` to the foot at `setback`. On a circle
    /// of radius `R` the foot is the end of a chord of length `d`, which
    /// drops `d²/2R` toward the centre and runs `d√(1 − (d/2R)²)` along
    /// the tangent; it exists while `d ≤ 2R`, which the caller decides
    /// ([`setback_room`]).
    fn toward_foot(self, p: Point3<T>, inward: Vec3<T>, setback: T) -> Vec3<T> {
        match self {
            Self::Straight { .. } => inward,
            Self::Round { center, radius, .. } => {
                let (run, drop) = chord_turn(setback, radius);
                inward * run - (p - center).normalize() * drop
            }
        }
    }

    /// What the generator between the feet at `setback` clears this trace
    /// by, as a share of the setback ([`setback_room`]): `other` is the
    /// unit direction from `p` to the other trace's foot.
    ///
    /// - With the band outside a circle, `other`'s foot over the tangent
    ///   at this one's.
    /// - Otherwise `other`'s foot over the line from `p` through this
    ///   one's.
    fn clears(self, p: Point3<T>, inward: Vec3<T>, setback: T, other: Vec3<T>) -> T {
        match self {
            Self::Straight { normal, side } => -sided(side, normal).dot(other),
            Self::Round {
                center,
                radius,
                side: SurfaceSide::Outer,
            } => {
                let foot = self.toward_foot(p, inward, setback);
                ((p - center).normalize() + foot * (setback / radius)).dot(other - foot)
            }
            Self::Round {
                center,
                radius,
                side: SurfaceSide::Inner,
            } => {
                let (run, drop) = chord_turn(setback, radius);
                ((center - p).normalize() * run - inward * drop).dot(other)
            }
        }
    }

    /// The unit direction from the ball at `center` to its
    /// [`Self::contact`], read off the trace. The contact's offset
    /// from `center` is the radius against coordinates of the body's
    /// size, so a direction read back off the two points keeps only
    /// the digits the radius leaves.
    fn foot(self, center: Point3<T>) -> Vec3<T> {
        match self {
            Self::Straight { normal, side } => sided(side, normal),
            Self::Round {
                center: c, side, ..
            } => sided(side, (center - c).normalize()),
        }
    }
}

/// **Which of the two crossings of the offset traces is the edge's
/// ball** ([`sheet_center`]).
#[derive(Clone, Copy, Debug)]
pub enum Branch<T: Real> {
    /// The crossing that returns the rim as `radius → 0`: every edge
    /// whose supports meet at a definite angle.
    Rim,
    /// A knife edge (a cusp or slit): the crossing on the side of the
    /// rim this unit points to, the in-face direction both supports
    /// leave the edge by ([`inward_unit`] of the `he_plus` face). Read
    /// off the traversal, never off a sampled crossing.
    Knife(Vec3<T>),
}

/// **The room the offset traces leave the ball**, in METERS: whether
/// the `radius`-offsets of two traces in the link's sheet cross, where
/// the ball's centre lies. It is one margin for both branches —
/// `BlendDecision::BallRoom` reads it at a rim and `BlendDecision::KnifeRoom` at a
/// knife — positive exactly where they cross in two points, so where
/// [`sheet_center`] has a centre to return on either branch.
///
/// Each offset circle's radius is SIGNED, `R ∓ r` by the ball's side
/// ([`sided`]): past `r = R` with the ball inside a circle the offset is
/// negative, a ball holding the support rather than resting on it, and
/// the margin falls with the overshoot instead of reading that circle's
/// magnitude.
///
/// - **circle × circle**: [`Circles::secant`] of the two offsets, which
///   is positive only where both are. Two cylinders kissing externally
///   (the valley between two touching tubes) always cross; two
///   internally tangent ones (a lune) cross while `r < R_big − R_small`,
///   the room their crescent opens to; two convex spheres' offsets
///   about centres `d` apart cross while `2(R − r) > d` (the lentil).
/// - **line × circle**: the offset circle's signed radius less the
///   offset line's distance from its centre.
/// - **line × line**: `None`. The two offsets are two lines, and whether
///   they cross is the branch's, not a margin's: at a rim the traces
///   cross at the angle predicate 5 decided definite, and so do their
///   offsets at every radius; at a knife the traces are one line and
///   their offsets parallel, so the supports never open (no valid body
///   carries the pair).
#[must_use]
pub fn offset_room<T: Real>(
    rim: Point3<T>,
    a: SupportTrace<T>,
    b: SupportTrace<T>,
    radius: T,
) -> Option<T> {
    use SupportTrace::{Round, Straight};
    let offset = |rr: T, side| rr - sided(side, radius);
    match (a, b) {
        (Straight { .. }, Straight { .. }) => None,
        (
            Straight { normal, side },
            Round {
                center,
                radius: rr,
                side: sr,
            },
        )
        | (
            Round {
                center,
                radius: rr,
                side: sr,
            },
            Straight { normal, side },
        ) => {
            let line = rim - normal * sided(side, radius);
            Some(offset(rr, sr) - (center - line).dot(normal).abs())
        }
        (
            Round {
                center: c_a,
                radius: r_a,
                side: s_a,
            },
            Round {
                center: c_b,
                radius: r_b,
                side: s_b,
            },
        ) => Some(Circles::new(c_a.distance(c_b), offset(r_a, s_a), offset(r_b, s_b)).secant()),
    }
}

/// **The rolling ball's centre in the sheet** — the crossing of the two
/// OFFSET traces, in closed form, for each of the three trace pairings.
///
/// `rim` is the point of the original edge the sheet passes through and
/// `sheet_normal` the sheet's unit normal. Each closed form is written
/// so it **selects the branch that returns the rim as `radius → 0`**,
/// which is the structural answer to "which of the two circles the
/// offsets meet in is MY edge" — the same question the plane–sphere
/// arm answers by the meridian's `ρ ≥ 0` and never has to ask.
///
/// The material sides enter as `σ = +1` where a trace's `side` is
/// `Inner` and `−1` where it is `Outer`, spelled below as [`sided`].
///
/// - **line × line**: `δ = −r[(σ_a − σ_b d)n̂_a + (σ_b − σ_a d)n̂_b]/(1 − d²)`
///   for `d = n̂_a·n̂_b` — [`plane_plane_blend`]'s own centre formula with
///   the two material sides folded in, and poison exactly where the two
///   traces are parallel (`d = ±1`), which is a tangential pair.
/// - **line × circle**: along the line's own direction `t̂`, the offset
///   parameter solves `λ² + 2λb + D = 0` with `b = R(t̂·û)` and
///   `D = 2Rr(σ_circle − σ_line(n̂·û))` for the circle's outward unit `û`
///   at the rim. The rim branch is `λ = b(√(1 − D/b²) − 1)`, written
///   that way so the `√` carries `b`'s own sign and no comparison
///   appears; `b = 0` is the tangential pair and poisons.
/// - **circle × circle**: the two offset circles' crossing, the radical
///   foot and half-chord's square `h²` read from [`Circles`] (each from
///   the pair's clearances, so neither cancels at offsets orders of
///   magnitude apart), with the transverse half-chord carried by
///   `μ·√(h²/μ²)` for `μ` the rim's own transverse coordinate — again
///   the rim branch, branch-free, poisoned at a tangential pair.
///
/// **The crossing it selects is the one the edge is carried to as the
/// radius grows from zero.** An offset line and an offset circle, or two
/// offset circles, cross twice, on either side of the foot of the
/// circle's centre on the line, or of the line of centres. The rim's
/// crossing moves continuously with the radius, so it can only change
/// sides where the two crossings meet, which is [`offset_room`] reading
/// zero. That margin is concave in the radius (each offset is linear in
/// it, and a distance to a moving line or centre is convex) and positive
/// at zero, where the supports cross at the rim; so where it is positive
/// at the asked radius it was positive at every smaller one, the
/// crossings never met, and the ball is on the rim's own side.
///
/// Total arithmetic in, classification at the caller: nothing is gated
/// here, exactly as [`plane_sphere_blend`] gates nothing. Offset traces
/// that do not cross have no centre, which the caller decides first from
/// [`offset_room`] (`BlendDecision::BallRoom` at a rim, `BlendDecision::KnifeRoom`
/// at a knife), so no root here is taken of a negative number on a pair
/// those doors pass.
///
/// **At a knife edge the rim branch is undefined, and `branch` names
/// the ball's side instead** ([`Branch::Knife`]). There the two traces
/// touch at the rim, so the rim lies on the circles' line of centres
/// (`μ = 0`) or the line runs along the circle (`b = 0`): the rim
/// selector reads an exact zero, and the sign of rounding noise would
/// pick the crossing. The knife's ball rests in the crescent the
/// supports open into, on the side both faces leave the edge by, so
/// the knife branch keeps the crossing on that side of the rim. A
/// line × line pair has no knife crossing at all (parallel offsets),
/// which the caller refuses before any centre is read ([`offset_room`]).
#[must_use]
pub fn sheet_center<T: Real>(
    rim: Point3<T>,
    sheet_normal: Vec3<T>,
    a: SupportTrace<T>,
    b: SupportTrace<T>,
    radius: T,
    branch: Branch<T>,
) -> Point3<T> {
    use SupportTrace::{Round, Straight};
    let one = T::one();
    match (a, b) {
        (
            Straight {
                normal: n_a,
                side: s_a,
            },
            Straight {
                normal: n_b,
                side: s_b,
            },
        ) => {
            let d = n_a.dot(n_b);
            rim - (n_a * (sided(s_a, one) - sided(s_b, d))
                + n_b * (sided(s_b, one) - sided(s_a, d)))
                * (radius / (one - d.powi(2)))
        }
        (
            Straight { normal, side },
            Round {
                center,
                radius: rr,
                side: sr,
            },
        )
        | (
            Round {
                center,
                radius: rr,
                side: sr,
            },
            Straight { normal, side },
        ) => {
            // The circle's outward unit at the rim, and the line's own
            // direction in the sheet (orientation-free: `lambda` flips
            // with `t`, so `t * lambda` does not).
            let u = (rim - center) / rr;
            let t = sheet_normal.cross(normal);
            let b_coef = rr * t.dot(u);
            let d_coef = (rr + rr) * radius * (sided(sr, one) - sided(side, normal.dot(u)));
            let lambda = match branch {
                Branch::Rim => b_coef * ((one - d_coef / b_coef.powi(2)).sqrt() - one),
                // `λ = −b ± √(b² − D)`, the root on the side `toward`
                // points along the line: a sign pick by `t̂·toward`,
                // which is ±1 at a knife and never near zero there (the
                // line runs along the circle at the rim, so `t̂` is the
                // common tangent, and `toward` is that tangent's unit,
                // both in the sheet), so no rounding chooses it.
                Branch::Knife(toward) => {
                    // copysign-mint: asked — the knife-edge rim's root side, the line-and-circle
                    // pair's −b ± √(b² − D), signed by the common tangent toward, ±1 at a knife and
                    // never near zero there
                    (b_coef.powi(2) - d_coef).sqrt().copysign(t.dot(toward)) - b_coef
                }
            };
            rim + t * lambda - normal * sided(side, radius)
        }
        (
            Round {
                center: c_a,
                radius: r_a,
                side: s_a,
            },
            Round {
                center: c_b,
                radius: r_b,
                side: s_b,
            },
        ) => {
            // An offset circle is the circle at the offset's magnitude.
            let off_a = (r_a - sided(s_a, radius)).abs();
            let off_b = (r_b - sided(s_b, radius)).abs();
            let offsets = Circles::new(c_a.distance(c_b), off_a, off_b).at(c_a, c_b);
            let across = sheet_normal.cross(offsets.direction());
            let h2 = offsets.pair().half_chord_squared();
            let y = match branch {
                // The rim's own transverse coordinate `μ` carries the
                // half-chord's sign, branch-free.
                Branch::Rim => {
                    let mu = (rim - c_a).dot(across);
                    mu * (h2 / mu.powi(2)).sqrt()
                }
                // At a knife the rim lies ON the line of centres, so `μ`
                // is an exact zero; the side is a sign pick by
                // `toward·across` instead, which is ±1 there and never
                // near zero (`toward` is the common tangent's unit, ⊥ the
                // line of centres in the sheet, and so is `across`).
                // copysign-mint: asked — the knife-edge rim's two circles' half-chord, signed by
                // the common tangent toward, ±1 at a knife and never near zero there
                Branch::Knife(toward) => h2.sqrt().copysign(toward.dot(across)),
            };
            offsets.chord_ends(across, y)[0]
        }
    }
}

/// **The meridian half-plane of a coaxial pair** at one rim point: the
/// sheet in which a pair of surfaces of revolution about one axis
/// reduces to two plane curves.
///
/// The axis is the RIM CIRCLE's own stored frame — a coaxial pair meets
/// in a circle about the common axis, so the edge the caller asked to
/// blend already carries the axis, and nothing is fitted or guessed.
///
/// It holds the sheet's frame, minted once ([`Meridian::new`]): origin
/// the axis point, `w` the axis, `u` the radial at the rim. Every arm
/// read in the sheet places that frame rather than re-reading the
/// radial.
#[derive(Clone, Copy, Debug)]
pub struct Meridian<T: Real> {
    frame: RigidMotion<T>,
    rim: Point3<T>,
}

impl<T: Decide> Meridian<T> {
    /// **The sheet through `rim` about `axis`**: its radial the part of
    /// `rim − axis.origin` off the axis, its length decided under
    /// `BlendDecision::CarrierFrame` ([`carrier_frame`]).
    ///
    /// # Errors
    ///
    /// [`OrthonormalizeError`] under [`geom_core::OrthoAxis::V`] where
    /// the rim lies on the axis, or in band of it.
    pub fn new(
        axis: geom::Line<T>,
        rim: Point3<T>,
        band: Band,
    ) -> Result<Self, OrthonormalizeError> {
        let frame = RigidMotion::from_aim_and_reference(
            axis.origin,
            axis.dir,
            rim - axis.origin,
            carrier_frame(),
            band,
        )?;
        Ok(Self { frame, rim })
    }
}

impl<T: Real> Meridian<T> {
    /// The common axis, through the rim circle's centre, its `dir` the
    /// rim circle's unit axis.
    #[must_use]
    pub fn axis(&self) -> geom::Line<T> {
        geom::Line {
            origin: self.frame.origin(),
            dir: self.frame.w(),
        }
    }

    /// The rim point the sheet passes through.
    #[must_use]
    pub fn rim(&self) -> Point3<T> {
        self.rim
    }

    /// The sheet's radial unit at the rim.
    #[must_use]
    pub fn radial(&self) -> Vec3<T> {
        self.frame.linear().c0
    }

    /// The sheet's frame placed at `origin`: a surface of revolution
    /// about the axis, seamed in the sheet.
    fn placed(&self, origin: Point3<T>) -> RigidMotion<T> {
        self.frame.with_origin(origin)
    }

    /// The unit normal of the sheet (the meridian half-plane's own).
    #[must_use]
    pub fn sheet_normal(&self) -> Vec3<T> {
        self.axis().dir.get().cross(self.radial())
    }

    /// The rim's radius — the **named lever arm** every angular
    /// departure from coaxiality is metered through, so the coaxiality
    /// margin is a length in the same metres as every other one.
    #[must_use]
    pub fn lever(&self) -> T {
        (self.rim - self.axis().origin).dot(self.radial())
    }

    /// Reduce one support to its meridian trace, with the **departure
    /// from coaxiality** it contributes (meters, at [`Self::lever`]).
    ///
    /// `None` for a surface kind this family does not cover, a spindle
    /// sheet among them; the caller refuses the kind.
    ///
    /// The departure is what makes the coaxiality hypothesis checkable
    /// rather than assumed: a plane and a cone contribute their axis
    /// misalignment `|n̂ × k̂|` at the lever arm, a sphere the distance of
    /// its centre from the axis, a torus both, its misalignment at its own
    /// major radius. So a plane THROUGH a torus's axis, which also meets
    /// it in a circle, reads a departure of twice that radius from the
    /// circle's axis. A definite non-zero departure means the
    /// pair is not a coaxial one, so its spine is neither line nor
    /// circle — the canal family, refused.
    #[must_use]
    pub fn trace(&self, s: &Surface<T>, side: SurfaceSide) -> Option<(SupportTrace<T>, T)> {
        let radial = self.radial();
        let lever = self.lever();
        match *s {
            // A plane ⊥ the axis: its chart normal IS the meridian
            // trace's normal, and it must be the axis itself.
            Surface::Plane { frame, .. } => {
                let normal = frame.axis();
                Some((
                    SupportTrace::Straight { normal, side },
                    normal.cross(self.axis().dir.get()).norm() * lever,
                ))
            }
            // A coaxial cylinder: the meridian trace is the line through
            // the rim with the radially outward normal. The stored
            // radius never enters — the rim's own radius IS it.
            Surface::Cylinder { frame, .. } => {
                let axis = frame.axis();
                Some((
                    SupportTrace::Straight {
                        normal: radial,
                        side,
                    },
                    axis.cross(self.axis().dir.get()).norm() * lever,
                ))
            }
            // A coaxial cone: the generator through the rim, whose chart
            // normal is `radial·cos α − k̂·(ω sin α)` for the NAPPE sign
            // ω — which nappe the rim sits on, read off the apex by sign
            // alone (a sign the apex's own placement round-off cannot
            // move).
            Surface::Cone(cone) => {
                let (apex, axis) = (cone.apex(), cone.axis());
                let (sin_a, cos_a) = cone.slope().sin_cos();
                let nappe =
                    // copysign-mint: asked — the cone nappe the rim sits on, read off the apex by
                    // sign alone
                    ((self.rim - apex).dot(axis) * axis.dot(self.axis().dir.get())).unit_sign();
                Some((
                    SupportTrace::Straight {
                        normal: radial * cos_a - self.axis().dir.get() * (nappe * sin_a),
                        side,
                    },
                    axis.cross(self.axis().dir.get()).norm() * lever,
                ))
            }
            // A sphere centred on the axis: its meridian trace is the
            // great circle of the same radius, centred at the axis point
            // level with the sphere's centre. The departure is the
            // centre's own distance off the axis.
            Surface::Sphere { frame, radius, .. } => {
                let center = frame.origin();
                let level = self.axis().foot(center);
                Some((
                    SupportTrace::Round {
                        center: level,
                        radius: radius.get(),
                        side,
                    },
                    (center - level).norm(),
                ))
            }
            // A torus about the axis: its meridian trace in the rim's
            // half-plane is its tube's circle, a major radius off the
            // axis.
            Surface::Torus { frame, ring } => {
                let level = self.axis().foot(frame.origin());
                let major = ring.major_radius();
                let tilt = frame.axis().cross(self.axis().dir.get()).norm();
                Some((
                    SupportTrace::Round {
                        center: level + radial * major,
                        radius: ring.minor_radius(),
                        side,
                    },
                    (frame.origin() - level).norm() + tilt * major,
                ))
            }
            _ => None,
        }
    }

    /// **The coaxial arm**: the torus about the circular spine, with
    /// both trimlines as circles coaxial with it.
    ///
    /// The spine is the circle the ball centre sweeps about the axis: of
    /// radius `|s|`, where `s` is the centre's radial coordinate in the
    /// sheet. A centre that has crossed the axis (`s < 0`) sweeps the same
    /// circle as one at `|s|` on the rim's side, so the band surface is
    /// the torus of major radius `|s|` with its seam turned to the
    /// centre's side (`u_ref` along the centre's own radial): the point set the signed form would trace, in the
    /// ring convention's terms, its chart point `(u, π − v)` the signed
    /// form's `(u, v)`. The trimlines are their circles the same way, of
    /// radius the contact's distance from the axis with the seam turned to
    /// its side, which is the signed form's own parametrisation.
    /// `|s|` forgets which side of the axis the centre is on, which a
    /// self-intersecting torus needs (the sign picks its lemon from its
    /// apple), so a spindle mint, should one come, reads the signed `s`
    /// and never this. The spine's curvature is `1/|s|`, so a spine the
    /// tube swallows, on either side of the axis, reaches predicate 3 as
    /// a finite curvature past `1/r`, and a spine of radius zero as an
    /// infinite one. `|s|` and the trim radii ride the record unminted. A
    /// spine that does not exist at all never reaches this arm: the
    /// caller refuses it from [`offset_room`] first, as it does
    /// [`plane_sphere_blend`]'s.
    pub fn blend(
        &self,
        a: SupportTrace<T>,
        b: SupportTrace<T>,
        size: Size<T>,
        branch: Branch<T>,
    ) -> ArmRecord<T> {
        let radius = size.get();
        let radial = self.radial();
        let center = sheet_center(self.rim, self.sheet_normal(), a, b, radius, branch);
        let level = |q: Point3<T>| self.axis().foot(q);
        let s = (center - self.axis().origin).dot(radial);
        // The setback is the EUCLIDEAN displacement of the trimline from
        // the rim, the metric predicate 2 measures face extents in.
        // Each trimline is the sheet's frame at its level, half turned
        // where its contact has crossed the axis, of radius the contact's
        // distance from it.
        let trim = |t: SupportTrace<T>| {
            let q = t.contact(center, radius);
            let x = (q - self.axis().origin).dot(radial);
            let at = self.placed(level(q));
            let seamed = RigidMotion::select_le_zero(T::zero() - x, at, at.half_turned());
            TrimRecord {
                curve: TrimShape::Circle {
                    frame: geom::Frame::of_motion(&seamed),
                    radius: x.abs(),
                },
                setback: (q - self.rim).norm(),
            }
        };
        let spine = s.abs();
        // The seam turned to the centre's side: the sheet's frame, half
        // turned about the axis where the centre has crossed it.
        let at = self.placed(level(center));
        let frame = RigidMotion::select_le_zero(T::zero() - s, at, at.half_turned());
        ArmRecord {
            band: BandRecord::Torus {
                frame: geom::Frame::of_motion(&frame),
                spine,
                tube: size,
            },
            trim_a: trim(a),
            trim_b: trim(b),
        }
    }
}

/// **The cross-section of a ruled pair** at one point of the common
/// ruling: the sheet in which two supports that are translational along
/// one direction reduce to two plane curves.
///
/// The ruling is the EDGE's own stored direction — a pair meeting along
/// a straight line carries it on the carrier, so nothing is fitted.
#[derive(Clone, Copy, Debug)]
pub struct Ruling<T: Real> {
    /// The unit ruling direction (the rim line's own).
    pub tau: UnitVec3<T>,
    /// The rim point the cross-section passes through.
    pub rim: Point3<T>,
    /// The link's own extent — the named lever arm the departure from
    /// the shared-ruling hypothesis is metered through.
    pub lever: T,
}

impl<T: Real> Ruling<T> {
    /// Reduce one support to its cross-section trace, with the
    /// **departure from the shared-ruling hypothesis** it contributes
    /// (meters, at [`Self::lever`]).
    ///
    /// `None` for a surface kind this family does not cover.
    #[must_use]
    pub fn trace(&self, s: &Surface<T>, side: SurfaceSide) -> Option<(SupportTrace<T>, T)> {
        match *s {
            // A plane containing the ruling: its chart normal is already
            // ⊥ the ruling, so it is the cross-section line's normal.
            Surface::Plane { frame, .. } => {
                let normal = frame.axis();
                Some((
                    SupportTrace::Straight { normal, side },
                    normal.dot(self.tau.get()).abs() * self.lever,
                ))
            }
            // A cylinder about the ruling: the cross-section circle,
            // centred where the cylinder's axis crosses this sheet.
            Surface::Cylinder { frame, radius, .. } => {
                let axis = frame.axis();
                let on_axis = s.axis_line()?.foot(self.rim);
                Some((
                    SupportTrace::Round {
                        center: geom::Line {
                            origin: self.rim,
                            dir: self.tau,
                        }
                        .square_foot(on_axis),
                        radius: radius.get(),
                        side,
                    },
                    axis.cross(self.tau.get()).norm() * self.lever,
                ))
            }
            _ => None,
        }
    }

    /// **The ruled arm**: the cylinder of radius `r` about the straight
    /// spine, with both trimlines as lines along the ruling.
    ///
    /// Its spine is straight — a straight spine never folds, so
    /// predicate 3 saturates exactly as it does on [`plane_plane_blend`].
    /// Offsets that do not cross never reach this arm: the caller
    /// refuses them from [`offset_room`] first.
    ///
    /// # Errors
    ///
    /// [`frame_about`]'s, for the cylinder's seam: the ball's foot on `a`
    /// along the ruling.
    pub fn blend(
        &self,
        a: SupportTrace<T>,
        b: SupportTrace<T>,
        size: Size<T>,
        branch: Branch<T>,
        band: Band,
    ) -> Result<ArmRecord<T>, OrthonormalizeError>
    where
        T: Decide,
    {
        let radius = size.get();
        let center = sheet_center(self.rim, self.tau.get(), a, b, radius, branch);
        // The trims run along the band's own axis, the frame's `w` (the
        // ruling's `tau`, kept as `frame_about` keeps its aim).
        let frame = frame_about(center, self.tau, a.foot(center), band)?;
        let dir = frame.axis_unit();
        let trim = |q: Point3<T>| TrimRecord {
            curve: TrimShape::Line(geom::Line { origin: q, dir }),
            setback: (q - self.rim).norm(),
        };
        Ok(ArmRecord {
            band: BandRecord::Cylinder {
                frame,
                radius: size,
            },
            trim_a: trim(a.contact(center, radius)),
            trim_b: trim(b.contact(center, radius)),
        })
    }
}

/// **The chart of a corner patch**, from the unit directions
/// `[f_x, f_y, f_c]` from the ball centre to the patch's three feet,
/// minted at `center` ([`frame_along`]): the pole is `±f_c`, the seam
/// meridian runs through `f_x`, and `f_y` lies at `u ∈ (0, π)`.
///
/// **Neither pole lies inside the patch off a vertex.** Each boundary
/// circle is a great circle (an edge cylinder of radius `r` whose axis
/// passes through the centre touches the sphere along the great circle
/// normal to that axis), and the one through feet `i` and `j` is the
/// arc of directions `⊥ n_i × n_j`; so the patch is the spherical
/// triangle of nonnegative combinations of the `f_i`. One pole is `f_c`,
/// a vertex. The other, `−f_c`, is not in it: `−f_c = Σ λ_i f_i` with
/// `λ ≥ 0` gives `(1 + λ_c) f_c + λ_x f_x + λ_y f_y = 0`, which the
/// independence of the three normals (predicate 6's margin) forbids.
/// The same independence keeps the patch inside an open hemisphere
/// (the one about the dual direction `w` with `w·f_i = 1`), so no
/// patch is large enough to hold an antipodal pair and none is refused.
///
/// **The sign is folded, not branched**: `axis = f_c·sign(f_c·(f_x × f_y))`,
/// spelled as the positive multiple `f_c·turn` of `f_c`, its length the
/// turn. That length and the seam's (`f_x` off the pole) are each
/// decided levered at the corner's `arm`
/// ([`super::battery::corner_arm`], the ball's radius), so the pole's
/// margin is `|det|·r`, the one `BlendDecision::CornerIndependence` decides,
/// and the arm stays out of the directions minted
/// ([`UnitVec3::levered`]). It makes `(axis × u_ref)·f_y > 0`, so
/// the patch spans `u ∈ [0, θ]` with `θ < π`, bounded by the meridians
/// through `f_x` and `f_y` and the arc `f_x f_y`, which is the equator
/// exactly when `f_x, f_y ⊥ f_c` (the iso-rectangle `build`'s octant
/// pick scores for).
///
/// # Errors
///
/// [`OrthonormalizeError`] under [`geom_core::OrthoAxis::U`] where the
/// feet are dependent, under [`geom_core::OrthoAxis::V`] where `f_x`
/// lies along the pole, each levered at `arm`; an arm the band does not
/// decide positive refuses under `U`.
pub fn corner_chart<T: Decide>(
    center: Point3<T>,
    feet: [Vec3<T>; 3],
    arm: geom_core::Lever<T>,
    band: Band,
) -> Result<geom::Frame<T>, OrthonormalizeError> {
    let decided = |v: Vec3<T>, axis: geom_core::OrthoAxis| {
        UnitVec3::levered(v, carrier_frame(), band, arm).map_err(|e| OrthonormalizeError {
            axis,
            error: match e {
                geom_core::LeveredUnitError::Direction(error) => error,
                geom_core::LeveredUnitError::Arm(Some(source)) => {
                    geom_core::UnitVec3Error::Escalated(source)
                }
                geom_core::LeveredUnitError::Arm(None) => geom_core::UnitVec3Error::Degenerate,
            },
        })
    };
    let [f_x, f_y, f_c] = feet;
    let pole = decided(f_c * f_c.dot(f_x.cross(f_y)), geom_core::OrthoAxis::U)?;
    let k = pole.get();
    decided(f_x - k * f_x.dot(k), geom_core::OrthoAxis::V)?;
    // Both lengths are decided; the frame is the pole kept and the seam
    // squared to it, the same arithmetic the decided door mints by.
    Ok(geom::Frame::of_motion(&RigidMotion::squared_about_stated(
        center, pole, f_x,
    )))
}

/// **The corner ball** of a uniform trihedral vertex: the sphere of
/// radius `r` tangent to all three support planes — from inside the
/// material at a convex corner, from inside the VOID at a concave one.
///
/// The centre solves `(c − p_i)·n_i = ∓r` for the three outward
/// normals (`−r` convex, `+r` concave: the outward normals point into
/// the void, and the concave rest is on that side); the solution is
/// `c = p₁ + N⁻¹·(…)`, solved for the offset from the first vertex so
/// its rounding is of the corner's own size rather than its distance
/// from the origin, and written here as the Cramer expansion so
/// `|det(n₁, n₂, n₃)|` — the independence margin predicate 6
/// classifies — falls out of the same computation, side-blind.
///
/// The patch is bounded by three CIRCLES, one per incident edge
/// cylinder: the ball centre lies ON each cylinder's axis (the axis
/// is the locus at distance `r` from two of the planes, and the
/// centre is at distance `r` from all three), and both have radius
/// `r`, so sphere and cylinder are tangent along a full circle. That
/// is the configuration the jet certificate's circle arm certifies,
/// and its `κ_rel` is `1/r` — the sphere curves transverse to the
/// contact circle where the cylinder is flat along its ruling. All of
/// it holds on either side: only which side of each plane the tangency
/// circles sit on follows the sign.
///
/// **The stored chart is [`corner_chart`]'s**, over the side's own
/// foot directions `±n_i` (`+` convex, `−` concave) in argument order,
/// so its pole is the third foot or that foot's antipode and the
/// patch holds no chart singularity off its vertices.
///
/// # Errors
///
/// [`corner_chart`]'s.
pub fn corner_ball<T: Decide>(
    verts: [Point3<T>; 3],
    normals: [Vec3<T>; 3],
    size: Size<T>,
    convexity: Convexity,
    band: Band,
) -> Result<CornerBall<T>, OrthonormalizeError> {
    let radius = size.get();
    let [n1, n2, n3] = normals;
    // The rest DEPTH: the NEGATIVE of the one fold, `battery::signed`,
    // which every consumer spells as a FOOT displacement
    // (`corner_plan`'s `toward`, `plane_plane_blend`'s `signed`) — a foot
    // displaces opposite the depth by definition of tangency. The one
    // place the fold must stay a negation; `corner_plan` cites it.
    let signed = -signed(convexity, radius);
    // Right-hand sides: (c − p₁)·n_i = (p_i − p₁)·n_i + signed.
    let anchor = verts[0];
    let rhs = [
        signed,
        (verts[1] - anchor).dot(n2) + signed,
        (verts[2] - anchor).dot(n3) + signed,
    ];
    let det = n1.dot(n2.cross(n3));
    // Cramer: c − p₁ = (rhs₁·(n₂×n₃) + rhs₂·(n₃×n₁) + rhs₃·(n₁×n₂)) / det.
    let num = n2.cross(n3) * rhs[0] + n3.cross(n1) * rhs[1] + n1.cross(n2) * rhs[2];
    let c = anchor + num / det;
    // The feet lie along `n_i` from a convex rest and along `−n_i` from
    // a concave one — the same fold as the centre's.
    let foot = |n: Vec3<T>| sided(ball_side(convexity, geom_brep::FaceSense::ALONG), n);
    Ok(CornerBall {
        frame: corner_chart(
            c,
            [foot(n1), foot(n2), foot(n3)],
            super::battery::corner_arm(radius),
            band,
        )?,
        radius: size,
        center: c,
        independence: det.abs(),
    })
}

// ------------------------------------------------------------------
// The chamfer's arm: the flat strip, and the flat corner patch.
// ------------------------------------------------------------------

/// A support's **inward in-plane unit** at one of its boundary edges:
/// the unit ⊥ the edge, in the support plane, pointing into the face.
///
/// It is read off the TRAVERSAL, never off a convexity verdict. Under
/// the kernel's counterclockwise-outer-loop convention
/// (`topo::entity`) a face's interior lies to the LEFT of each of its
/// half-edges seen from outside the shell, and "left of `τ̂` seen from
/// outside" is the rotation of `τ̂` by a quarter turn about the
/// OUTWARD normal — `n × τ̂`. `τ̂` is the half-edge's own direction, so
/// the second support of an edge (which carries `he_minus`, running
/// against the stored carrier) takes `−τ̂`.
///
/// This is what makes the chamfer's geometry convexity-free: on a
/// concave edge the two supports lie on the other sides of the edge
/// and their half-edges run the other way round, so the same
/// expression still points into the face. Convexity enters the
/// chamfer at its ADMISSION doors and nowhere in this file.
#[must_use]
pub fn inward_unit<T: Real>(n: Vec3<T>, tau: Vec3<T>) -> Vec3<T> {
    n.cross(tau).normalize()
}

/// **A chamfer's two feet** at the edge point `p`: one setback
/// `distance` along each support's inward unit ([`inward_unit`]), the
/// FIRST support's `n_a × τ̂` and the second's `−(n_b × τ̂)`, for `τ̂` the
/// `he_plus` traversal direction and `n_a`, `n_b` the supports' outward
/// normals. Two planes' feet, which [`chamfer_strip`] runs its trimlines
/// through; a curved trace's bend off the tangent
/// ([`coaxial_chamfer_feet`]).
#[must_use]
pub fn chamfer_feet<T: Real>(
    p: Point3<T>,
    tau: Vec3<T>,
    n_a: Vec3<T>,
    n_b: Vec3<T>,
    distance: T,
) -> (Point3<T>, Point3<T>) {
    (
        p + inward_unit(n_a, tau) * distance,
        p - inward_unit(n_b, tau) * distance,
    )
}

/// **The plane–plane chamfer strip**: the flat band that replaces a
/// straight edge at equal setback `distance` along both supports.
///
/// With `p` a point of the edge, `tau` the `he_plus` traversal
/// direction and `n_a`/`n_b` the two supports' OUTWARD normals, the
/// two trimlines are `p + m·distance + τ̂ s` for the supports' own
/// inward units `m_a = n_a × τ̂` and `m_b = −(n_b × τ̂)`
/// ([`inward_unit`]) — lines parallel to the edge, so the strip is an
/// exact [`Surface::Plane`] and nothing is fitted.
///
/// **Its chart normal is `n_a + n_b`, and that is a derivation, not a
/// convention.** The strip's normal is
/// `(foot_b − foot_a) × τ̂ = −[(n_a + n_b) × τ̂] × τ̂ = n_a + n_b`
/// (both normals are ⊥ `τ̂`). A positive combination of two OUTWARD
/// normals is outward, so the strip face mints with sense `true` — on
/// a concave edge as much as on a convex one, which is why the
/// chamfer never reads [`super::battery::blend_sense`]. For a
/// symmetric setback the strip plane is the supports' bisector plane,
/// which is the same statement.
///
/// # Errors
///
/// [`frame_along`]'s, for the strip's frame: `n_a + n_b` with no
/// direction (supports back to back), or `tau` along it.
pub fn chamfer_strip<T: Decide>(
    p: Point3<T>,
    tau: UnitVec3<T>,
    n_a: Vec3<T>,
    n_b: Vec3<T>,
    distance: T,
    band: Band,
) -> Result<ArmRecord<T>, OrthonormalizeError> {
    let (foot_a, foot_b) = chamfer_feet(p, tau.get(), n_a, n_b, distance);
    let trim = |origin| TrimRecord {
        curve: TrimShape::Line(geom::Line { origin, dir: tau }),
        setback: distance,
    };
    Ok(ArmRecord {
        band: BandRecord::Strip {
            frame: frame_along(foot_a, n_a + n_b, tau.get(), band)?,
        },
        trim_a: trim(foot_a),
        trim_b: trim(foot_b),
    })
}

/// The cosine and the sine of the angle a chord of length `d` turns off
/// the tangent at its end, in a circle of the given radius.
fn chord_turn<T: Real>(d: T, radius: T) -> (T, T) {
    let sine = d / (T::from_f64(2.0) * radius);
    ((T::one() - sine.powi(2)).max(T::zero()).sqrt(), sine)
}

/// A coaxial support as a chamfer reads it: its trace, and the unit
/// tangent its face leaves the rim by in the sheet ([`inward_unit`]).
pub type LeavingTrace<T> = (SupportTrace<T>, Vec3<T>);

/// **The feet of a chamfer between two coaxial supports** that meet at
/// the rim point `p`: the point of each trace at straight-line distance
/// `setback` from it, on the side its face leaves by
/// ([`SupportTrace::setback_foot`]).
#[must_use]
pub fn coaxial_chamfer_feet<T: Real>(
    p: Point3<T>,
    supports: [LeavingTrace<T>; 2],
    setback: T,
) -> [Point3<T>; 2] {
    supports.map(|(trace, inward)| trace.setback_foot(p, inward, setback))
}

/// **The room two coaxial supports leave a chamfer's band**, in METERS:
/// the least of
///
/// - `2R − d` on each circular trace, past which no point of the circle
///   stands `d` from the rim, and
/// - what the generator between the two feet clears each trace by
///   ([`SupportTrace::clears`]), at `d` and at every smaller setback.
///
/// **Positive, the growth has not stopped**: at this setback and every
/// smaller one the generator meets neither trace between the rim and its
/// foot, so the band is the one the edge grows into. In polar form about
/// the rim point, let `θ ∈ [0, π]` be the angle between the traces'
/// tangents on the band's side, and `ψ = asin(d/2R)` the angle a circle's
/// foot has turned off its tangent (`0` on a line): toward the other
/// trace where the band is inside the circle (`σ = 1`), away from it
/// where outside (`σ = −1`). Both feet stand `d` from the rim, so they
/// subtend `Δ = θ − σ_a·ψ_a − σ_b·ψ_b`, and the generator lies in the
/// wedge exactly where `0 < Δ < π` and, for a trace the band is outside
/// of, `Δ + 2ψ < π`:
///
/// - Outside a circle the generator leaves its foot off the circle
///   exactly where it rises over the tangent there, by
///   `2d·sin(Δ/2)·cos(Δ/2 + ψ)`, and a chord that does not leaves
///   through the stretch between the rim and the foot.
/// - A line or a circle the band is inside of asks `d·sin Δ`, the other
///   foot's height over the chord from the rim to this one's. The
///   generator may leave such a circle, at `(π + Δ)/2 > π/2 ≥ ψ` about
///   the rim: behind the edge, where the circle goes on and the support
///   does not.
///
/// `Δ` moves one way with `d`: a sum of the `ψ` grows, and `ψ_a − ψ_b`
/// has the derivative `1/√(4R_a² − d²) − 1/√(4R_b² − d²)`, of one sign.
/// So `0 < Δ < π` is not regained once lost. `Δ + 2ψ_b` is
/// `θ − σ_a·ψ_a + 3ψ_b`, which grows too unless the band is inside `a`.
/// There it grows while `2d² < 9R_a² − R_b²` and falls after, so it is
/// greatest at the lesser of `d` and that setback, and the clearance is
/// read there as well.
#[must_use]
pub fn setback_room<T: Real>(p: Point3<T>, [a, b]: [LeavingTrace<T>; 2], setback: T) -> T {
    trace_room(p, a, b, setback).min(trace_room(p, b, a, setback))
}

/// One trace's share of [`setback_room`], against the `other`'s foot.
fn trace_room<T: Real>(
    p: Point3<T>,
    (this, inward): LeavingTrace<T>,
    (other, leaving): LeavingTrace<T>,
    setback: T,
) -> T {
    let two = T::from_f64(2.0);
    let clear = |d: T| this.clears(p, inward, d, other.toward_foot(p, leaving, d)) * setback;
    let room = match this {
        SupportTrace::Straight { .. } => return clear(setback),
        SupportTrace::Round { radius, .. } => clear(setback).min(two * radius - setback),
    };
    match (this, other) {
        (
            SupportTrace::Round {
                radius,
                side: SurfaceSide::Outer,
                ..
            },
            SupportTrace::Round {
                radius: hollow,
                side: SurfaceSide::Inner,
                ..
            },
        ) => {
            let turn = (hollow.powi(2) * T::from_f64(9.0) - radius.powi(2)) / two;
            room.min(clear(turn.max(T::zero()).sqrt().min(setback)))
        }
        _ => room,
    }
}

/// **Which surface of revolution runs through a chamfer's two foot
/// circles**, decided on the generator between the feet before the band
/// is stated ([`super::BlendDecision::ChamferForm`]).
#[derive(Clone, Copy, Debug)]
pub enum RevolvedForm<T: Real> {
    /// The feet stand apart both along the axis and off it.
    Cone,
    /// The feet stand at one height: the annulus between them.
    Plane,
    /// The feet stand at one distance from the axis, this one.
    Cylinder(geom::Radius<T>),
}

/// **The coaxial chamfer**: the band that replaces the rim two surfaces
/// of revolution about one axis meet in, through the circles its two
/// `feet` ([`coaxial_chamfer_feet`]) run in about that axis.
///
/// Both feet lie in the meridian sheet, so the band's generator is the
/// segment between them. A cone's apex is where that segment's line
/// meets the axis, its slope the generator's run off the axis over its
/// rise along it, and its axis is signed so the feet lie on the `v > 0`
/// nappe. A plane's or
/// a cylinder's frame is the sheet's own, on the axis midway between the
/// feet. Exact, nothing fitted; which of the three it is is the
/// caller's, decided.
///
/// Each trim circle's radius is its foot's distance from the axis, riding
/// the record unminted to the post-battery mint ([`Regulated::mint`]);
/// the caller decides it definitely positive before it asks for the band
/// (`battery::chamfer_arm`).
///
/// The band's chart normal is not its outward one in general: the caller
/// derives the sense from [`chamfer_rim_side`].
#[must_use]
pub fn coaxial_chamfer<T: Real>(
    sheet: &Meridian<T>,
    [foot_a, foot_b]: [Point3<T>; 2],
    setback: T,
    form: RevolvedForm<T>,
) -> ArmRecord<T> {
    let radial = sheet.radial();
    let axis = sheet.axis();
    let k = axis.dir;
    let rho = |q: Point3<T>| (q - axis.origin).dot(radial);
    // Each trimline is the sheet's frame at the foot's level, of radius
    // the foot's radial coordinate.
    let trim = |q: Point3<T>| TrimRecord {
        curve: TrimShape::Circle {
            frame: geom::Frame::of_motion(&sheet.placed(axis.foot(q))),
            radius: rho(q),
        },
        setback,
    };
    let midway = || geom::Frame::of_motion(&sheet.placed(axis.foot(foot_a.mid(foot_b))));
    let band = match form {
        RevolvedForm::Plane => BandRecord::Strip { frame: midway() },
        RevolvedForm::Cylinder(radius) => BandRecord::Drum {
            frame: midway(),
            radius,
        },
        RevolvedForm::Cone => {
            let g = foot_b - foot_a;
            let (g_r, g_z) = (g.dot(radial), g.dot(k.get()));
            let apex = foot_a - g * (rho(foot_a) / g_r);
            // The sheet's frame at the apex, run back where the feet lie
            // below it along the axis, so they lie on the `v > 0` nappe.
            let at = sheet.placed(apex);
            let below = T::zero() - (foot_a - apex).dot(k.get());
            let frame = RigidMotion::select_le_zero(below, at, at.reversed());
            BandRecord::Frustum {
                frame: geom::Frame::of_motion(&frame),
                slope: g_r.abs() / g_z.abs(),
            }
        }
    };
    ArmRecord {
        band,
        trim_a: trim(foot_a),
        trim_b: trim(foot_b),
    }
}

/// **Which side of its generator a coaxial chamfer's rim lies on**, read
/// along the band's chart normal: that normal at the generator's midpoint
/// in `rim`'s own meridian, dotted with the run from there to `rim`. The
/// generator lies in the wedge the two supports make at the rim
/// ([`setback_room`]), with the material between it and the rim on a
/// convex rim, which the band cuts off, and beyond it on a concave one,
/// which the band fills. So the outward normal points at the rim exactly
/// where the rim is convex: the chart normal is outward exactly when this
/// reading's sign agrees with the convexity, and the caller folds the two
/// into the band's sense bit. `None` for trims that are not circles.
#[must_use]
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub fn chamfer_rim_side<T: Real>(blend: &EdgeBlend<T>, rim: Point3<T>) -> Option<T> {
    let (a, b) = (blend.trim_a.0.as_circle()?, blend.trim_b.0.as_circle()?);
    let radial = perp_unit(rim - a.frame().origin(), a.frame().axis_unit());
    let fa = a.frame().origin() + radial * a.radius();
    let fb = b.frame().origin() + radial * b.radius();
    let mid = fa.mid(fb);
    let normal =
        geom_brep::implicit_outward_normal(&blend.surface, geom_brep::FaceSense::ALONG, mid);
    Some(normal.vec().dot(rim - mid))
}

/// Where two coplanar lines of one support face meet, in that face's
/// plane of normal `n` — the chamfer's FOOT at a corner, which is the
/// point where the two incident strips' trimlines on this support
/// cross.
///
/// Closed form, for the lines `a = o₁ + d₁·s` and `b = o₂ + d₂·t`:
/// `s = ((o₂ − o₁) × d₂)·n / ((d₁ × d₂)·n)`, exact and total. Two parallel trimlines (a "corner" whose two edges are
/// collinear) drive the denominator to zero and poison the foot, which
/// is the honest answer — there is no crossing there.
#[must_use]
pub fn line_meet<T: Real>(a: geom::Line<T>, b: geom::Line<T>, n: Vec3<T>) -> Point3<T> {
    let s = (b.origin - a.origin).cross(b.dir.get()).dot(n) / a.dir.get().cross(b.dir.get()).dot(n);
    a.origin + a.dir.get() * s
}

/// **The chamfer's corner patch**: the plane through the three feet at
/// a trivalent corner — the sphere octant's flat analog.
///
/// Each strip meets the patch along the segment between the two feet
/// on that strip's own supports, and both of those feet lie on that
/// strip's trimlines, which the strip plane contains — so the patch
/// closes the corner exactly, with no fitting and no tolerance.
///
/// **The chart normal is outward, derived.** The patch plane's normal
/// is `g = (f₁ − f₀) × (f₂ − f₀)` up to sign, and the sign is fixed by
/// folding `g` against `outward`, a direction on the patch's outward
/// side: at a uniform corner the supports' outward normal SUM
/// `n₀ + n₁ + n₂`, since the patch is the face that truncates (convex)
/// or fills (concave) the corner and in both cases its outward normal
/// lies on that sum's positive side; at a mixed corner the sum of the
/// shared face's normal and the odd strip's. Folding it in as a
/// positive multiple, `n̂·(n̂·outward)`, keeps the derivation
/// branch-free, and its length is a cosine the frame mint decides, so a
/// patch plane orthogonal to `outward` refuses rather than picking a
/// side. The face therefore mints with sense `true`, like the strips,
/// and this module has no convexity parameter to leave half-derived.
///
/// **`n̂` is decided on lengths, whatever the setback**: the first two
/// feet's distance, then the third foot's height off the line through
/// them, each a length the band reads as such; `n̂` is the cross of
/// their two units. The patch's normal never passes through `g`, an
/// area, which a small setback would shrink below the band as a
/// length, nor through `g/(g·g)`, which coincident or collinear feet
/// would leave without a finite value.
///
/// # Errors
///
/// [`OrthonormalizeError`] under [`geom_core::OrthoAxis::U`] where two
/// feet coincide, the three lie on one line, or the patch plane is
/// square to `outward`; [`frame_along`]'s under
/// [`geom_core::OrthoAxis::V`] otherwise.
pub fn chamfer_corner_patch<T: Decide>(
    feet: [Point3<T>; 3],
    outward: Vec3<T>,
    band: Band,
) -> Result<Surface<T>, OrthonormalizeError> {
    let length = |v: Vec3<T>| {
        UnitVec3::new(v, carrier_frame(), band).map_err(|error| OrthonormalizeError {
            axis: geom_core::OrthoAxis::U,
            error,
        })
    };
    let (e1, e2) = (feet[1] - feet[0], feet[2] - feet[0]);
    let u = length(e1)?.get();
    let v = length(e2 - u * u.dot(e2))?.get();
    let n = u.cross(v);
    let fold = n * n.dot(outward);
    Ok(Surface::Plane {
        frame: frame_along(feet[0], fold, feet[1] - feet[0], band)?,
    })
}
