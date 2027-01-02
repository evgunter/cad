//! **The conic × quadric root door**: the certified crossings of a
//! CIRCLE or ELLIPSE carrier with a sphere, a spheroid, a cylinder wall or a cone. It
//! reads the residual as the polynomial along the conic from its one home
//! and hands it to
//! one of the shared root cores ([`super::circle_roots`]), whose answer
//! it gives. Its one root reading of its own is a cone's carrier through
//! the apex ("Through the apex" below), which the cores cannot certify
//! and which it reads in closed form before them.
//!
//! # The residual is a polynomial of degree two along the conic
//!
//! With the conic's position `C(θ) = S + U·κ(θ) + V·σ(θ)` about the point
//! it stores ([`geom::Position`]) and either surface written as the
//! quadric `(|⊥(p − o)|² − r²)/2r` (`⊥` the identity on a sphere, the
//! projection off the axis on a wall), `⊥(C(θ) − o)` is of degree one in
//! `(κ, σ)`, so the linearized residual is EXACTLY a polynomial of degree
//! two in them, in metres (`crate::ConicForm`), each value read with the
//! bound that holds at its point. On a sphere or a wall the noise
//! meter's floor on `|F|` per metre of residual is therefore `1`, an
//! identity rather than a neighbourhood bound; a cone's `F` is in its
//! own units, and its floor is read from the geometry ("Against a cone"
//! below). There are at most four crossings per turn.
//! An in-band sign refuses as the surface's arm of
//! [`ConicQuadricRefusal`] ([`ConicQuadricRefusal::Sphere`],
//! [`ConicQuadricRefusal::Cylinder`]).
//!
//! # Two arms, by the second harmonic
//!
//! `EdgeFacePose::SecondHarmonic` decides `A₂`, the second harmonic's
//! amplitude in `F`'s units ([`geom::ConicPoly::split_second`]): metres
//! on a sphere or a wall, where `F` is the residual, and `Q/R` on a cone.
//!
//! - **The first-harmonic arm — `A₂` in the zero band**: the residual is
//!   of degree one to within its second harmonic, whose bound over the
//!   turn is charged to both extremes' noise, and the pose decides it on
//!   its exact extremes (the
//!   `curve_face_pose_*` rows), and its roots are the harmonic's own in closed
//!   form where the residual is that harmonic
//!   (`ConicQuadricRead::HarmonicShift`), else placed between the extremes (the
//!   circle root cores' module docs). The arm is
//!   REQUIRED, for two poses the ladder cannot answer truthfully: a
//!   CONSTANT residual (`F·(1 + t²)²`, which the ladder cannot read; the
//!   extremes answer on-surface or miss), and a TANGENCY, whose extreme
//!   reads in the zero band and refuses `Unsettled::Tangency` (escalating only where
//!   an end of that extreme's error interval lies in the gap), where the
//!   ladder can certify a miss
//!   (`work/germ/the-half-angle-ladder-certifies-in-band-configurations.md`).
//!   Its poses:
//!   - a circle square to a wall's axis, or within `2√(r·zero)` of
//!     square: on a circle `A₂ = (ρ·sin α)²/4r`, `α` its tilt to the
//!     axis; a COAXIAL one has a constant residual (a rim circle of the
//!     same wall, or a miss);
//!   - an ellipse whose projection off a wall's axis is a circle — the
//!     tilted section of that wall or of a coaxial one, whose residual is
//!     constant — or within the band of one;
//!   - against a sphere, an ellipse whose semi-axes are within about
//!     `4r·zero/(|a| + |b|)` of each other (`A₂ = |a² − b²|/4r`);
//!   - **a circle against a sphere, `A₂ ≡ 0`**: no decision is taken.
//!     Its first harmonic is read in its factored form
//!     (`crate::circle_sphere_harmonic`): the extremes
//!     `(D∓ − r)(D∓ + r)/2r`, `D∓` the distances from the sphere's centre
//!     to the circle's nearest and farthest points, each with a running
//!     bound on its rounding, so a shallow crossing is placed as well as
//!     its near extreme is evaluated rather than as well as the
//!     harmonics' m² terms are. Every circle
//!     whose axis passes through the sphere's centre has a constant
//!     residual, and lies ON the sphere when it is zero.
//! - **The walk — `A₂` definite, or in the band's gap** (the pose's
//!   "ladder" lane): the conic is walked on its distance from the
//!   surface ([`crate::conic_distance`]) under the `conic_quadric_sub_*`
//!   rows, `δ = ρ − r` stepped itself, its fourth derivative bounded per
//!   cell, a cell that may reach the axis or the centre decided on its
//!   value, and a root admitted on its monotone piece with no test of its
//!   steepness; its signs and bisection read the residual at the point.
//!
//! # Against a cone
//!
//! A cone's residual `ρ cos α − |h| sin α` has no harmonic form, but its
//! quadric form `Q = cos²α·ρ² − sin²α·h²` does: `ρ²` is a wall's form and
//! `h` a first harmonic, so `Q` is of degree two along a conic, and its
//! zero set is the DOUBLE cone the residual states. The door reads
//! `F = Q/R`, `R` the carrier's reach from the apex
//! ([`crate::conic_cone_form`]), by the wall's two arms under
//! the same rows and the [`ConicQuadricRefusal::Cone`] arm.
//! `F` is not the residual, and every reading takes that into account:
//!
//! - **`|F| ≤ |res|`, with the same sign** (on the near nappe
//!   `Q = res·(ρ cos α + |h| sin α)`, and that factor is at most `|q|`).
//!   So a definite sign of `F` is the residual's, a clear margin read
//!   through the ceiling `1` is a lower bound on `|res|`, and a ladder root's
//!   slack is charged its own residual reading
//!   ([`crate::conic_cone_residual`]) under
//!   `ConicQuadricRead::ConeRootSlack`. Near the apex `F′` vanishes with the
//!   gradient, and the slack with it refuses.
//! - **`|res| ≤ |F| / floor`**, the floor `min(sin α, cos α)·d/R`, `d`
//!   a lower bound on the carrier's distance from the apex. An
//!   `Roots::On` from the first-harmonic arm certifies only that `F` is
//!   in the band; it stands once its whole reach read through the floor
//!   is too (`EdgeFacePose::ConeOnSurface`), and refuses `Unsettled::Meter`
//!   otherwise; an extreme of `F` in the zero band is the residual's
//!   graze only once it reads in the zero band through the floor too
//!   (`EdgeFacePose::ConeGraze`), and is the extreme's zero reading
//!   rejected otherwise. No class is decided on `F` in its zero band
//!   alone.
//! - **Every root the arms certify, its distance from the apex** is
//!   decided (`ConicQuadricRead::ConeApex`): not definitely positive, and the
//!   door refuses [`Unsettled::AtApex`] — the arms read no slope at a
//!   point where the cone has no tangent plane. A carrier through the
//!   apex never reaches them: it is read whole first ("Through the apex"
//!   below), so this rung refuses only a carrier the apex is decided OFF
//!   whose arms still isolate a root beside it.
//!
//! The roots are the double cone's. Which of them a cone FACE holds — the
//! nappe it lies on, then its trim — is the caller's question.
//!
//! # Against a spheroid
//!
//! [`geom::ToSphere`] maps a spheroid onto the sphere of its lesser radius
//! and the conic onto one run at its own parameter, so the residual is that
//! sphere's of the image, of degree two ([`crate::conic_spheroid_form`]),
//! and the arms are a sphere's. The map draws points together, so as on a
//! cone the form is at most the distance: a definite sign is the distance's
//! and a clear margin is a lower bound on it. It may fall short by the ratio
//! of the radii, the form's floor, so a carrier read on the image is on the
//! spheroid, and an extreme of the form is a graze of it, once it reads so
//! through the floor too (`EdgeFacePose::ConeOnSurface`,
//! `EdgeFacePose::ConeGraze`). The walk is a sphere's of the image
//! ([`crate::conic_distance`]).
//!
//! # Through the apex
//!
//! A carrier THROUGH the apex is read before the door's arms, whole
//! (`through_the_apex`), and its apex root is answered, not refused. The apex
//! is always a double root of `F`, because the cone's gradient vanishes
//! there. That is why the arms cannot certify it. About it, `φ = θ − θ_a`,
//! the form is exactly `F = −2 sin²(φ/2)·G(φ) + ε₀ + ε₁ sin φ`, with
//! `G = k + R cos(φ − β)` a first harmonic and `ε₀ = F(θ_a)`,
//! `ε₁ = F′(θ_a)`. Each reading is its own row:
//!
//! - **the apex on the carrier** (`ConicQuadricRead::ConeApex`), read at the
//!   anomaly of the apex's own in-plane coordinates (`Conic::azimuth`):
//!   on a circle the carrier's nearest point to the apex's projection,
//!   on an ellipse in general not, so the distance read is at least the
//!   carrier's. Conservative both ways: a carrier read clear of the apex
//!   goes to the arms, whose apex rung refuses a root beside it, and the
//!   `δ` the spread is bounded by is that reading's, never smaller than
//!   the true distance. Not decided on it: the arms read the carrier;
//! - **the apex's spread** (`EdgeFacePose::ConicApexSpread`), a bound:
//!   on a window `|φ| ≤ Φ` about the apex, `|G| ≥ |G(0)| − RΦ` and
//!   `2 sin²(φ/2) ≥ (1 − Φ²/12)φ²/2`, so with `λ` their product the roots
//!   there lie within `(|ε₁| + √(ε₁² + 2λ|ε₀|))/λ` of `θ_a`. `Φ` is twice
//!   what `G(0)` alone gives, and a bound past it, or a `λ` not positive,
//!   refuses. The `ε`s are bounded by the geometry, `δ²/R` and
//!   `2δ·speed/R` at that point's distance `δ` from the apex, not by the
//!   rounded coefficients, whose noise the root would amplify. Past the
//!   band: [`Unsettled::AtApex`];
//! - **`G`'s roots** (`ConicQuadricRead::ConeDeflatedDepth`, `|k| − R`):
//!   definitely positive, none, so the apex's double root is the
//!   carrier's only one. In the band, a tangency. Negative: two, in
//!   closed form, each clear of the apex's spread and of each other
//!   (`ConicQuadricRead::ConeDeflatedClear`), bracketed by a definite change
//!   of the cone's residual (`ConicQuadricRead::ConeDeflatedSide`), and metered
//!   (`ConicQuadricRead::ConeRootSlack`): `|F|` at the root over a lower bound
//!   on `|F′|` across the whole bracket, `|F′(θ)|` less its bound and
//!   `w·sup|F″|` over the bracket, at the carrier's top speed: its slope
//!   read on its own bracket, which needs no subdivision.
//!
//! Outside the spread's window `F`'s roots are `G`'s: `F` has at most four
//! per turn, two of them the apex's.
//!
//! The apex's double root is answered with the others. The crossing
//! layer places it on the face's apex vertex, the carrier's incidence
//! with it, which the vertex pair reads.

use geom_core::{Band, Decide, Margin, Rounded, Sign};

use super::circle_roots::{CircleRoots, DoorRefusal};
use super::cross::Walked;
use crate::curve_pair::MeetFault;
use crate::half_angle::half_angle_roots_past;
use crate::half_angle::{HalfAngleFrame, HalfAngleRows, RootSlack, SubdivisionFrame};
#[cfg(test)]
use crate::roots::OnCarrier;
use crate::roots::{Roots, Unsettled};
use geom_core::Indeterminate;
use geom_core::k_stats::decide;

geom_core::decisions! {
    /// What a conic's crossings of a quadric read: the pole, the half-
    /// angle ladder, its subdivision, and a cone's apex.
    pub enum ConicQuadricRead {
        /// A root on a cone is placed within the band.
        ConeRootSlack,
        /// A root on a cone stands off the apex.
        ConeApex,
        /// A conic through the apex dips past it by some depth.
        ConeDeflatedDepth,
        /// Which side of the apex the other root lies on.
        ConeDeflatedSide,
        /// The other root stands clear of the apex.
        ConeDeflatedClear,
        /// What a circle's first harmonic leaves out of its residual on a wall
        /// moves a root along the arc.
        HarmonicShift,
        /// The ladder's pole is off the surface.
        Pole,
        /// The ladder's pole is well conditioned.
        PoleConditioning,
        /// The residual's rounding is within the band.
        LadderNoise,
        /// The quartic's discriminant.
        Disc,
        /// The sign of the quartic's `p`.
        Shape,
        /// The sign of the quartic's `64s − 16p²`.
        Depth,
        /// The quartic has an odd part.
        Odd,
        /// A quadratic factor's discriminant.
        Split,
        /// The resolvent's largest root.
        SplitLead,
        /// A piece holds no root.
        SubClear,
        /// A piece is monotone.
        SubMonotone,
        /// The residual's side at a piece's end.
        SubSide,
        /// A piece is wider than the band.
        SubWidth,
    }
}

#[cfg(test)]
mod circle_sphere_rows;
#[cfg(test)]
mod circle_wall_rows;
#[cfg(test)]
mod cone_rows;
#[cfg(test)]
mod ellipse_rows;
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod in_band_sweep;
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod shallow_sweep;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod ladder_lane_fuzz;

/// The ladder's rows.
const LADDER_ROWS: HalfAngleRows<crate::curve_face::conic_quadric::ConicQuadricRead> =
    crate::rows::CONIC_QUADRIC_LADDER;

/// The refusal of a carrier or a surface of a kind the door does not
/// read.
pub(super) const DESYNC: &str = "the conic × quadric door was handed a carrier that is not a \
     circle or an ellipse or a surface that is not a sphere, a spheroid, a cylinder or a cone";

/// **Why `conic_quadric_roots` (the door rows' reader) refused**: the surface's arm and the
/// classifying sign it read in the band's escalation gap, or a kernel
/// defect. The caller names the decision an arm's escalation is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ConicQuadricRefusal {
    /// Against a sphere.
    Sphere(Indeterminate),
    /// Against a cylinder wall.
    Cylinder(Indeterminate),
    /// Against a cone.
    Cone(Indeterminate),
    /// A carrier or a surface of a kind the door does not read, or
    /// readings that contradict: a kernel defect.
    Invariant(&'static str),
}

impl ConicQuadricRefusal {
    /// The refusal without its arm, for a reader that names no decision
    /// per arm, in any door's refusal shape.
    #[must_use]
    pub const fn door_refusal(self) -> DoorRefusal {
        match self {
            Self::Sphere(diag) | Self::Cylinder(diag) | Self::Cone(diag) => {
                DoorRefusal::Escalated(diag)
            }
            Self::Invariant(what) => DoorRefusal::Invariant(what),
        }
    }
}

/// **The certified crossings of the `carrier` circle or ellipse with
/// `surface`**, a sphere, a cylinder wall or a cone, reported within `π`
/// of the midpoint of `[t0, t1]`, in the root doors' shape: the door
/// rows' reading, a test reader since the sweep reads [`super::cross()`]:
/// the pose ([`super::pose()`]), then the method
/// ([`conic_quadric_method`]), mapped back. `Lies` is
/// [`CircleRoots::On`], `Apart` [`CircleRoots::Miss`], a graze (its
/// curvature in band too) [`Unsettled::Tangency`], a carrier through a
/// cone's apex the apex's double root with the deflated form's roots, an
/// apex in band [`Unsettled::AtApex`], and a pose meter that refused
/// [`Unsettled::Meter`].
///
/// # Errors
///
/// [`ConicQuadricRefusal::Invariant`] for a carrier or a surface of
/// another kind; the surface's arm for an escalation of the pose or of
/// the method.
#[cfg(test)]
pub fn conic_quadric_roots<T: crate::ScalarLanes>(
    carrier: &geom::Curve3<T>,
    t0: T,
    t1: T,
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Result<CircleRoots<T>, Unsettled>, ConicQuadricRefusal> {
    use super::pose::{Pose, PoseRefusal, PoseRung};
    let arm: fn(Indeterminate) -> ConicQuadricRefusal = match surface {
        geom::Surface::Sphere { .. } => ConicQuadricRefusal::Sphere,
        geom::Surface::Cylinder { .. } => ConicQuadricRefusal::Cylinder,
        geom::Surface::Cone(_) => ConicQuadricRefusal::Cone,
        _ => return Err(ConicQuadricRefusal::Invariant(DESYNC)),
    };
    if carrier.conic().is_none() {
        return Err(ConicQuadricRefusal::Invariant(DESYNC));
    }
    let span = crate::curve_pair::Span::new(carrier, (t0, t1));
    let pose = match super::pose::pose(&span, surface, band).map_err(|u| u.why) {
        Ok(pose) => pose,
        Err(refusal) if let Some(why) = refusal.unsettled() => return Ok(Err(why)),
        // The apex, or its spread, in band is refused typed, never
        // escalated: the arms read no slope at a point with no tangent
        // plane.
        Err(
            PoseRefusal::InBand {
                rung: PoseRung::Apex | PoseRung::ApexSpread,
                ..
            }
            | PoseRefusal::Meter {
                rung: PoseRung::ApexSpread,
                ..
            },
        ) => return Ok(Err(Unsettled::AtApex)),
        Err(PoseRefusal::InBand { diag, .. }) => return Err(arm(diag.reading())),
        Err(PoseRefusal::Meter { row, .. }) => return Ok(Err(Unsettled::Meter { row })),
        Err(PoseRefusal::Fault(what)) => return Err(ConicQuadricRefusal::Invariant(what)),
        // The reader's kernel limit: nothing decides whether the span
        // lies on the surface.
        Err(PoseRefusal::KernelLimit(_)) => return Ok(Err(Unsettled::KernelLimit)),
        Err(PoseRefusal::Unbuilt(_)) => {
            return Err(ConicQuadricRefusal::Invariant(DESYNC));
        }
    };
    let refused = |refusal: DoorRefusal| match refusal {
        DoorRefusal::Escalated(diag) => arm(diag),
        DoorRefusal::Invariant(what) => ConicQuadricRefusal::Invariant(what),
    };
    let shaped = |walked: Result<super::cross::Walked<T>, &'static str>| {
        walked
            .map_err(DoorRefusal::Invariant)
            .and_then(|walked| super::circle_roots::door_shape(&span, &walked, band))
            .map_err(refused)
    };
    Ok(match pose {
        Pose::Lies(_) => Ok(CircleRoots::On(OnCarrier)),
        Pose::Apart => Ok(CircleRoots::Miss),
        Pose::Tangent(_) => Err(Unsettled::Tangency),
        Pose::Through(apex) => {
            shaped(through_the_apex(&span, surface, apex, band))?.map(|found| {
                let mut all = vec![apex.at, apex.at];
                if let CircleRoots::Certified(found) = found {
                    all.extend_from_slice(found.roots());
                }
                // The apex's double root and the deflated form's at most
                // two: four, inside the eight a `CircleRoots` holds.
                CircleRoots::of(&all).unwrap_or_else(|| unreachable!("at most four roots"))
            })
        }
        Pose::Isolated(form) => shaped(conic_quadric_method(&span, surface, form.0, band))?,
    })
}

/// **The conic × quadric door's method**: the roots of an isolated
/// conic from what its pose computed. On the first-harmonic lane in closed
/// form ([`super::circle_roots::closed_roots`]) where the residual is that
/// harmonic ([`is_its_harmonic`]), and placed between its two extremes
/// ([`super::circle_roots::roots_between_extremes`]) elsewhere; on the ladder lane,
/// on a sphere or a wall, the walk on the conic's distance read past its
/// refusals ([`crate::conic_distance`]),
/// and on a cone its own ladder. On a cone every root's
/// distance from the apex is decided after ([`off_the_apex`]): a root at
/// the apex refuses the whole span.
///
/// # Errors
///
/// A kernel fault's readings: a form of another arm, a carrier or a
/// surface of another kind, a walk's fault.
pub(super) fn conic_quadric_method<T: Decide>(
    span: &crate::curve_pair::Span<'_, T>,
    surface: &geom::Surface<T>,
    form: super::pose::Formed<T>,
    band: Band,
) -> Result<Walked<T>, &'static str> {
    use super::pose::Formed;
    let carrier = span.carrier();
    let (t0, t1) = span.params();
    let conic = carrier.conic().ok_or(DESYNC)?;
    let walked = match form {
        Formed::FirstHarmonic(h) if is_its_harmonic((carrier, surface), &h, band) => {
            Walked::closed(super::circle_roots::closed_roots(&h, (t0, t1)).to_vec())
        }
        Formed::FirstHarmonic(h) => super::circle_roots::roots_between_extremes(
            &|theta| crate::implicit_residual(surface, conic.point_at(theta)),
            &h,
            (t0, t1),
            conic.speed_hi(),
            ConicQuadricRead::SubSide,
            band,
        )?,
        Formed::Ladder => match *surface {
            geom::Surface::Cone(cone) => {
                let (apex, axis) = (cone.apex(), cone.axis_unit());
                cone_ladder(&conic, (apex, axis, cone.slope()), (t0, t1), surface, band)?
            }
            _ => {
                let surface_of = crate::conic_distance::Surface::of(surface).ok_or(DESYNC)?;
                Walked::of_walk(
                    (t0, t1),
                    crate::conic_distance::walk(
                        &conic,
                        surface_of,
                        &|theta| crate::implicit_residual(surface, conic.point_at(theta)),
                        (t0, t1),
                        (2, LADDER_ROWS.verify()),
                        band,
                    ),
                )?
            }
        },
        _ => return Err("the conic × quadric method was handed a form of another arm"),
    };
    Ok(match *surface {
        geom::Surface::Cone(cone) => {
            let roots = CircleRoots::of(&walked.roots)
                .ok_or("a conic read more roots against a cone than its degree allows")?;
            let clear = geom_core::k_stats::step(
                "each root is read clear of the apex, the turn's off the span among them, \
                 and a root handed on says so",
                || off_the_apex(&conic, cone.apex(), roots, band),
                Result::is_ok,
            );
            match clear {
                Ok(_) => walked,
                Err(why) => Walked::whole((t0, t1), MeetFault::Unsettled(why)),
            }
        }
        _ => walked,
    })
}

/// **Whether a conic's residual is its first harmonic**, so that the harmonic's
/// roots are the residual's (`super::circle_roots`' module docs): on a circle
/// against a sphere by kind, and on a circle against a wall where what the harmonic
/// leaves out is shown to move a root within the band's zero along the arc, so that
/// every reader of the crossing finds it in the one place. Not shown, the root is
/// searched for. Where the members of a box part on it, the box is left open.
///
/// An ellipse is always searched: one held at its arc has a far centre, about which
/// a closed root loses the digits that its placement keeps. So is any conic against
/// a cone, whose form is not its residual.
fn is_its_harmonic<T: Decide>(
    (carrier, surface): (&geom::Curve3<T>, &geom::Surface<T>),
    h: &super::circle_roots::FirstHarmonic<T>,
    band: Band,
) -> bool {
    match (carrier, surface) {
        (geom::Curve3::Circle(..), geom::Surface::Sphere { .. }) => true,
        (geom::Curve3::Circle(circle), geom::Surface::Cylinder { .. }) => {
            let shift = super::circle_roots::root_shift(h, circle.radius());
            geom_core::k_stats::one_sided(
                ConicQuadricRead::HarmonicShift,
                Margin::of(shift),
                band,
                "a root not shown to be the harmonic's is searched for on the residual",
            )
            .answers(geom_core::SizedPass::NonPositive)
            .is_some()
        }
        _ => false,
    }
}

/// A conic against a sphere or a wall, read for the pose: its form along
/// it.
pub(super) struct QuadricLadder<T: Decide> {
    pub(super) h: crate::ConicForm<T>,
}

/// [`QuadricLadder`] for `conic` against `surface` over `[t0, t1]`, or
/// `None` when `surface` is no sphere, spheroid or cylinder.
pub(super) fn quadric_ladder<T: Decide>(
    conic: &dyn geom::Conic<T>,
    surface: &geom::Surface<T>,
) -> Option<QuadricLadder<T>> {
    let h = match *surface {
        geom::Surface::Sphere { frame, radius, .. } => {
            crate::conic_sphere_form(conic, frame.origin(), radius.get())
        }
        geom::Surface::Cylinder { frame, radius, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis_unit());
            crate::conic_cylinder_form(conic, geom::Line { origin, dir: axis }, radius.get())
        }
        geom::Surface::Spheroid { frame, radii } => {
            crate::conic_spheroid_form(conic, (frame.origin(), frame.axis_unit()), radii)
        }
        _ => return None,
    };
    Some(QuadricLadder { h })
}

/// The ladder's frame for a conic: `F`'s ceiling on `|F|` per metre of
/// residual is `1` on every kind ([`crate::ConicForm::floor`]),
/// its floor the door's `floor`.
fn ladder_frame<T: Decide>(
    conic: &dyn geom::Conic<T>,
    (t0, t1): (T, T),
    noise: T,
    floor: T,
) -> HalfAngleFrame<'static, T> {
    HalfAngleFrame {
        walk: SubdivisionFrame {
            t0,
            t1,
            speed_hi: conic.speed_hi(),
            f_per_metre: floor,
            f_per_metre_hi: T::one(),
            residual_reach: None,
        },
        jet: None,
        speed_lo: conic.speed_lo(),
        lever: T::from_f64(2.0) * conic.speed_lo(),
        noise,
    }
}

/// The cone's quadric form `F = Q/R` along `conic` (module docs,
/// "Against a cone").
pub(super) fn cone_form<T: Decide>(
    conic: &dyn geom::Conic<T>,
    (apex, axis, slope): (
        geom_core::Point3<T>,
        geom_core::UnitVec3<T>,
        geom::ConeSlope<T>,
    ),
) -> crate::ConicForm<T> {
    crate::conic_cone_form(
        conic,
        geom::Line {
            origin: apex,
            dir: axis,
        },
        slope,
    )
}

/// The rounding of a cone's form `F = Q/R` as the door evaluates it, in
/// `F`'s units, at any angle ([`geom::ConicPoly::noise`]).
pub(super) fn cone_noise<T: Decide>(h: &crate::ConicForm<T>) -> T {
    h.f.noise()
}

/// The ladder against a CONE (module docs, "Against a cone"): the
/// wall's ladder on `F = Q/R`, every root's slack metered on the cone's
/// residual.
fn cone_ladder<T: Decide>(
    conic: &dyn geom::Conic<T>,
    (apex, axis, slope): (
        geom_core::Point3<T>,
        geom_core::UnitVec3<T>,
        geom::ConeSlope<T>,
    ),
    (t0, t1): (T, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Walked<T>, &'static str> {
    let h = cone_form(conic, (apex, axis, slope));
    let noise = cone_noise(&h);
    let placed = |theta: T| {
        crate::conic_cone_residual(
            conic,
            geom::Line {
                origin: apex,
                dir: axis,
            },
            slope,
            theta,
        )
    };
    Walked::of_walk(
        (t0, t1),
        half_angle_roots_past(
            &h.f,
            |theta| crate::implicit_residual(surface, conic.point_at(theta)),
            ladder_frame(conic, (t0, t1), noise, h.floor),
            &LADDER_ROWS,
            &RootSlack {
                row: ConicQuadricRead::ConeRootSlack,
                residual: &placed,
                f_per_metre_hi: T::one(),
            },
            band,
        ),
    )
}

/// The deflated form about the apex's anomaly `θ_a` (module docs,
/// "Through the apex"): `G = k + R cos(φ − β)`, as `(k, R, (R cos β,
/// R sin β), G(0))`. Read off the form's half-angle coefficients about
/// `θ_a` ([`geom::ConicPoly::half_angle_about`]): with `F`'s double root
/// there, `F·(1 + t²)² = −2t²·((k + R cos β) + 2R sin β·t + (k − R cos β)·t²)`.
/// Last, a bound on the distance of `|k| − R` from the exact form's, read
/// off the coefficients' own bounds ([`geom::ConicPoly::half_angle_rounded`]).
fn deflated<T: Decide>(h: &crate::ConicForm<T>, theta_a: T) -> (T, T, (T, T), T, T) {
    let a = h.f.half_angle_rounded(theta_a);
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let zero = Rounded::exact(T::zero());
    let k = (zero - (a[2] + a[4])).div_exact(T::from_f64(4.0));
    let (rc, rs) = (
        (a[4] - a[2]).div_exact(T::from_f64(4.0)),
        (zero - a[3]).div_exact(T::from_f64(4.0)),
    );
    let r = rc.hypot(rs);
    (
        k.value,
        r.value,
        (rc.value, rs.value),
        k.value + rc.value,
        k.error + r.error,
    )
}

/// **The apex's spread** (module docs, "Through the apex"), in radians
/// of the carrier's parameter about `θ_a`: the bound
/// ([`apex_spread_bound`]) the pose decides on. The `ε`s are read off the
/// geometry, `δ²/per` and `2δ·speed/per` at the point's distance `δ`
/// from the apex, its own rounding carried, not off the rounded
/// coefficients, whose noise a square root would amplify past any band.
pub(super) fn apex_spread<T: Decide>(
    conic: &dyn geom::Conic<T>,
    (apex, _, _): (
        geom_core::Point3<T>,
        geom_core::UnitVec3<T>,
        geom::ConeSlope<T>,
    ),
    h: &crate::ConicForm<T>,
    theta_a: T,
) -> T {
    let two = T::from_f64(2.0);
    let off_apex = conic.point_at(theta_a) - apex;
    // The point is formed at the carrier's reach from the apex, `per`.
    // bare-rounding: re-pose — a hand charge of rounding, owed a re-posing.
    let delta = off_apex.norm() + geom_core::running::direction_rounding(h.per);
    let (e0, e1) = (
        delta.powi(2) / h.per,
        two * delta * conic.speed_hi() / h.per,
    );
    let (_, r, _, g0, _) = deflated(h, theta_a);
    apex_spread_bound((e0, e1), g0.abs(), r)
}

/// **A conic through the cone's apex, read whole** (module docs,
/// "Through the apex"): the method of a [`super::pose::Pose::Through`],
/// the deflated form's roots, each certified. The apex's own double root
/// is the pose's datum, not among them. It reads the whole turn, not the
/// caller's arc: a refusal stands even where the arc holds neither the
/// apex nor the root it could not read.
///
/// # Errors
///
/// A surface that is not a cone, or a carrier that is not a conic: a
/// kernel fault.
pub(super) fn through_the_apex<T: Decide>(
    span: &crate::curve_pair::Span<'_, T>,
    surface: &geom::Surface<T>,
    apex: super::pose::Singular<T>,
    band: Band,
) -> Result<Walked<T>, &'static str> {
    let geom::Surface::Cone(cone) = *surface else {
        return Err("a singular point of a surface that is not a cone");
    };
    let conic = span.carrier().conic().ok_or(DESYNC)?;
    Ok(
        match deflated_roots(
            &conic,
            (cone.axis_unit(), cone.slope()),
            span.params(),
            apex,
            band,
        ) {
            Ok(found) => Walked::closed(match found {
                Roots::Certified(found) => found.roots().to_vec(),
                Roots::Miss | Roots::On(_) => Vec::new(),
            }),
            Err(why) => Walked::whole(span.params(), MeetFault::Unsettled(why)),
        },
    )
}

/// [`through_the_apex`]'s reading of the deflated form's roots on
/// `conic` against the cone `(axis, slope)` about `apex`.
fn deflated_roots<T: Decide>(
    conic: &dyn geom::Conic<T>,
    (axis, slope): (geom_core::UnitVec3<T>, geom::ConeSlope<T>),
    (t0, t1): (T, T),
    apex: super::pose::Singular<T>,
    band: Band,
) -> Result<CircleRoots<T>, Unsettled> {
    let h = cone_form(conic, (apex.point, axis, slope));
    let two = T::from_f64(2.0);
    let mid = geom::mid_param(t0, t1);
    let near_mid = |theta: T| geom::conic_period().near(theta, mid);
    let theta_a = apex.at;
    let (k, r, (rc, rs), _, rounding) = deflated(&h, theta_a);
    // atan2: harmonic — a harmonic's phase, read once
    let beta = rs.atan2(rc);
    // `G`'s own roots: none where `|k| − R` is definite, two where it is
    // definitely negative, a tangency between.
    let depth = k.abs() - r;
    match decide(
        ConicQuadricRead::ConeDeflatedDepth,
        Margin::of(depth - rounding),
        band,
    ) {
        Ok(Sign::Positive) => return Ok(CircleRoots::Miss),
        Ok(Sign::Negative) => {}
        Ok(Sign::Zero) | Err(_) => return Err(Unsettled::Tangency),
    }
    let spin = (T::zero() - k / r).max(-T::one()).min(T::one()).acos();
    // Each root is bracketed by a definite change of the cone's residual
    // over `±w` about it (`w` sixty-four escalation bands of arc), the one
    // root of `F` there by the deflation's count, and metered: the true
    // root lies in the bracket, where `|F′|` is at least its value at the
    // root, less its bound read there, and `w` times `F″`'s bound over the
    // bracket ([`geom::ConicPoly::derivative_over`]), so it lies within
    // `(|F| + its bound)/that` of the root,
    // at the carrier's top speed an arc that must be definitely in the
    // band (`ConicQuadricRead::ConeRootSlack`, the arms' quantity with a
    // whole-bracket slope bound in place of their window's). A shallow
    // crossing reads neither, and refuses as the tangency it is near.
    let width = T::from_f64(64.0) * band.escalate_width().at::<T>() / conic.speed_lo();
    let residual = |theta: T| {
        crate::conic_cone_residual(
            conic,
            geom::Line {
                origin: apex.point,
                dir: axis,
            },
            slope,
            theta,
        )
    };
    let f = |theta: T| h.f.jet_at(theta)[0];
    let slope = |theta: T| h.f.jet_at(theta)[1];
    let mut found = [theta_a; 2];
    for (slot, phi) in [beta + spin, beta - spin].into_iter().enumerate() {
        let theta = near_mid(theta_a + phi);
        let off = geom::separation(theta, theta_a) - width - apex.spread;
        match decide(
            ConicQuadricRead::ConeDeflatedClear,
            Margin::of(off * conic.speed_lo()),
            band,
        ) {
            Ok(Sign::Positive) => {}
            Ok(Sign::Zero | Sign::Negative) | Err(_) => return Err(Unsettled::AtApex),
        }
        match (
            side_past_rounding(residual(theta - width), band),
            side_past_rounding(residual(theta + width), band),
        ) {
            (Some(a), Some(b)) if a != b => {}
            _ => return Err(Unsettled::Tangency),
        }
        let bend = h.f.derivative_over(2, (theta - width, theta + width));
        let slack = cone_root_slack(f(theta), slope(theta), width * bend, conic.speed_hi());
        match decide(ConicQuadricRead::ConeRootSlack, Margin::of(slack), band) {
            Ok(Sign::Zero) => found[slot] = theta,
            Ok(Sign::Positive | Sign::Negative) | Err(_) => {
                return Err(Unsettled::Meter {
                    row: ConicQuadricRead::ConeRootSlack.erased(),
                });
            }
        }
    }
    let apart = geom::separation(found[0], found[1]) - two * width;
    match decide(
        ConicQuadricRead::ConeDeflatedClear,
        Margin::of(apart * conic.speed_lo()),
        band,
    ) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Zero | Sign::Negative) | Err(_) => return Err(Unsettled::Tangency),
    }
    Ok(Roots::<T, 2>::all(found).widen())
}

/// The side a residual reads past its own rounding
/// (`bool_conic_cone_deflated_side`), `None` where its rounding or the
/// band holds it.
fn side_past_rounding<T: Decide>(res: Rounded<T>, band: Band) -> Option<Sign> {
    match decide(
        ConicQuadricRead::ConeDeflatedSide,
        Margin::of(res.toward_zero()),
        band,
    ) {
        Ok(sign @ (Sign::Positive | Sign::Negative)) => Some(sign),
        _ => None,
    }
}

/// **A deflated root's slack**, in metres at the carrier's top speed
/// `speed`: how far from a root where `F` reads `f` the true root can
/// lie, `|F|` at most `f`'s magnitude and `|F′|` at least the room of its
/// reading `slope` less `drift`, its most change across the bracket.
/// Past every bound where that least slope is not positive.
fn cone_root_slack<T: Decide>(f: Rounded<T>, slope: Rounded<T>, drift: T, speed: T) -> T {
    let least = slope.room() - drift;
    least.select_le_zero(T::from_f64(f64::INFINITY), speed * f.magnitude() / least)
}

/// **The apex's spread** (module docs, "Through the apex"), in radians
/// of the carrier's parameter: how far from the apex's own parameter a
/// root of `F` can lie, given `|ε₀|`, `|ε₁|` bounded by the geometry,
/// `|G(0)|` and `G`'s amplitude `R`. On the window `|φ| ≤ Φ`,
/// `|G| ≥ |G(0)| − RΦ` (`|G′| ≤ R`) and `2 sin²(φ/2) ≥ (1 − Φ²/12)·φ²/2`,
/// so a root there has `λφ²/2 ≤ ε₀ + ε₁|φ|`, `λ` their product, and lies
/// within `(ε₁ + √(ε₁² + 2λε₀))/λ`. The window is twice what `G(0)` alone
/// gives. Each factor of `λ` must be positive on its own (two negative
/// factors make a positive product that bounds nothing), and the bound
/// must lie inside the window: otherwise it holds nothing and reads
/// infinite, which refuses. Outside the window `F`'s roots are `G`'s,
/// bracketed by the caller: `F` has at most four per turn, two of them
/// the apex's.
fn apex_spread_bound<T: Decide>((e0, e1): (T, T), g0: T, r: T) -> T {
    let two = T::from_f64(2.0);
    // Past every bound: a reading no bound holds refuses.
    let unbounded = T::from_f64(f64::INFINITY);
    let at_zero = (e1 + (e1.powi(2) + two * g0 * e0).sqrt()) / g0;
    let window = two * at_zero;
    let least_g = g0 - r * window;
    let least_sine = T::one() - window.powi(2) / T::from_f64(12.0);
    let lambda = least_g.max(T::zero()) * least_sine.max(T::zero());
    let bound = (e1 + (e1.powi(2) + two * lambda * e0).sqrt()) / lambda;
    let within = (bound - window).select_le_zero(bound, unbounded);
    least_g.select_le_zero(unbounded, least_sine.select_le_zero(unbounded, within))
}

/// The apex rung (module docs, "Against a cone"): `roots` stand only if
/// every certified root is definitely off the apex, and refuse
/// [`Unsettled::AtApex`] otherwise.
///
/// Through the door it is a second line: a root the subdivision isolates
/// within the escalation band of the apex is refused first by the slack
/// meter, whose lever there is `F`'s slope, at most `2|q|` per unit of
/// speed over `R` — so the rung decides only a root that meter let
/// through, and its row hands it one directly.
fn off_the_apex<T: Decide>(
    conic: &dyn geom::Conic<T>,
    apex: geom_core::Point3<T>,
    roots: CircleRoots<T>,
    band: Band,
) -> Result<CircleRoots<T>, Unsettled> {
    let CircleRoots::Certified(found) = roots else {
        return Ok(roots);
    };
    for &theta in found.roots() {
        match decide(
            ConicQuadricRead::ConeApex,
            Margin::norm3(conic.point_at(theta) - apex),
            band,
        ) {
            Ok(Sign::Positive) => {}
            Ok(Sign::Zero | Sign::Negative) | Err(_) => return Err(Unsettled::AtApex),
        }
    }
    Ok(roots)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// **A desynced caller is a kernel defect, loudly.** The door is
    /// dispatched on a circle or an ellipse against a sphere, a wall or a
    /// cone;
    /// anything else reaching it is the caller's broken invariant, never
    /// an answer.
    #[test]
    fn a_wrong_kind_is_a_desync() {
        let (o, z, x) = (
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let line = geom::Curve3::Line(geom::Line {
            origin: o,
            dir: geom_core::UnitVec3::along(x),
        });
        let circle = geom::Curve3::circle(o, z, geom_core::Size::fixture(1.0), x);
        let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(o, z, x),
            geom_core::Size::fixture(1.0),
            geom_core::Size::fixture(0.5),
        ));
        let sphere = geom::Surface::Sphere {
            frame: geom::Frame::new(o, z, x),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let wall = geom::Surface::Cylinder {
            frame: geom::Frame::new(o, z, x),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(o, z, x),
        };
        let torus = geom::Surface::Torus {
            frame: geom::Frame::new(o, z, x),
            ring: geom::RingTorus::fixture(1.0, 0.25, geom_core::Tol::witness()),
        };
        for (carrier, surface) in [
            (&line, &sphere),
            (&line, &wall),
            (&circle, &plane),
            (&ellipse, &plane),
            (&circle, &torus),
            (&ellipse, &torus),
        ] {
            let got = conic_quadric_roots(carrier, 0.0, 1.0, surface, band());
            assert!(
                matches!(got, Err(ConicQuadricRefusal::Invariant(_))),
                "{carrier:?} against {surface:?} refuses as a kernel invariant, got {got:?}"
            );
        }
    }
}
