//! The **door** for a face's outward normal — planar or curved: where
//! this crate's PLANAR consumers fold the `sense` bit INTO a chart
//! normal, and the gate its point-dependent curved consumers pass.
//! Handing the bit onward is the other legitimate answer and is not a
//! second fold — a `geom_brep` door that mints the outward normal from
//! gradients of its own takes the bit and leaves nothing here to fold,
//! and the shared [`crate::sector_face`] walk names the constructor
//! itself for its curved arms.
//!
//! Ten doors, one flip. By key: [`face_outward_normal`] answers for
//! a PLANE, where the normal does not depend on where you stand
//! ([`face_plane`] answers it with the plane's origin beside it, and
//! [`face_carrier_desc`] with every carrier the `Rest` ladder compares,
//! a curved one carrying the bit onward),
//! [`face_outward_normal_at`] answers at a POINT, which is what a
//! curved carrier requires and what the plane arm returns unchanged,
//! [`face_outward_normal_at_foot`] answers at the FOOT of a point on
//! the face's carrier, the point on or off it, and
//! [`spline_outward_normal_at`] answers on a spline face at the CHART
//! POINT its caller placed a point at, on the value channel, as
//! [`spline_pierce_normal`] does at the build's scalar through its lane.
//! By value, for a caller that has already resolved the face and must
//! not discard a failed lookup: [`plane_outward_normal`] takes the
//! [`Face`] and its plane's chart normal, [`chart_outward_normal`]
//! takes a chart normal of any carrier and the bit, and
//! [`surface_outward_normal`] takes a carrier, a point on it and the
//! bit, for a reader that holds no face. The planar and by-value doors
//! spell the fold through [`OutwardNormal::from_chart`], the type's only
//! constructor; the two spline doors hand the bit to `geom_brep`'s chart
//! point reading, which folds it there
//! ([`geom_brep::chart_point_normal_at`]). What the guard row below
//! reads is narrower than either: this file is the only one under
//! `topo/src` that names the constructor in a file that ALSO
//! destructures a plane pattern — that conjunction, not the
//! constructor's name alone.
//!
//! **Two curved readings, and they differ.** [`face_outward_normal_at`]
//! is a GATE: it certifies `p` onto the chart (`‖∇F‖ − 1` in band, a
//! cone's elevation on its face's nappe) and folds the RAW gradient it
//! has just certified unit-magnitude. The
//! by-value curved fold is [`geom_brep::implicit_outward_normal`],
//! which normalizes and gates nothing: it reads the normal at `p`'s
//! foot on the carrier, which is the normal at `p` where `p` is on it,
//! and a caller that needs `p` on the carrier certifies it itself.
//! [`face_outward_normal_at_foot`]
//! is that fold by key, for a point no reading places on the carrier.
//! The two readings can differ in the last ulps on the same input, so
//! neither substitutes for the other: a caller that wants the gate
//! takes [`face_outward_normal_at`]; a caller that reads a side at a
//! point near the face takes the foot.
//!
//! # Why one door, and why here
//!
//! A face's outward normal is its surface's chart normal where
//! [`Face::sense`] is `true` and the negation where it is `false` —
//! the chart is the only place orientation is encoded, so on a
//! `sense: false` face the stored normal points INTO the material and
//! every consumer reading a material direction off it answers
//! backwards. One flip, in one place, is what keeps two flips from
//! drifting apart, and the bit never leaves this crate as a `±1`:
//! there is no scalar sign accessor on [`Face`], so a consumer that
//! wants an outward normal comes here, names the constructor itself
//! from outside this crate, or hands the bit to a `geom_brep` door
//! that mints one from gradients of its own. What holds that in place
//! mechanically is two rows in this file's tests, each naming what it
//! cannot see: `the_planar_sense_flip_lives_in_one_place` (no function
//! in another `topo/src` file re-forks the planar fold) and
//! `no_source_file_folds_the_bit_by_hand` (no `crates/*/src` file
//! negates a value under the bit by hand, the sanctioned scalar
//! negations named).
//!
//! Its home follows `[topo.homes]` (`crates/topo/README.md`).

use geom_brep::{CarrierDesc, OutwardNormal, PlaneDesc};
use geom_core::{Band, Decide, Indeterminate, Margin, Point3, Real, Sign, Vec3};

use crate::body::Body;
use crate::entity::{Face, FaceKey};
use crate::validate::decide;

/// A resolved planar face's OUTWARD normal from its plane's chart
/// normal — the by-value door, for a caller that has already matched
/// the face's surface as a plane and holds the [`Face`] itself.
///
/// INVARIANT: the bit comes from the face handed in — a type fact —
/// and `chart_normal` is that face's plane normal, which nothing here
/// checks: the caller's arm has just destructured it, and the
/// enforcement is the caller's. Bit-identical to
/// [`face_outward_normal`] on the same face.
pub(crate) fn plane_outward_normal<T: Real>(
    face: &Face,
    chart_normal: Vec3<T>,
) -> OutwardNormal<T> {
    OutwardNormal::from_chart(chart_normal, face.sense)
}

/// A face's OUTWARD normal from a chart normal its caller computed
/// (`du × dv` of the face's chart at a station), with the face's `sense`
/// folded in. The by-value door for a reader that holds a chart rather
/// than a face key — the injectivity check's cusp reading — so the fold
/// stays in this file whatever the carrier: on a plane the chart's
/// `du × dv` is the plane's normal, and this is [`plane_outward_normal`]'s
/// flip.
pub(crate) fn chart_outward_normal<T: Real>(
    chart_normal: Vec3<T>,
    sense: bool,
) -> OutwardNormal<T> {
    OutwardNormal::from_chart(chart_normal, sense)
}

/// The OUTWARD normal of a carrier at a point on it, from its implicit
/// gradient ([`geom_brep::implicit_gradient`]) with `sense` folded in —
/// the by-value door for a reader that holds a surface and the bit
/// rather than a face (a trace's crossing sense). On a plane the
/// gradient is the plane's normal and this is [`plane_outward_normal`]'s
/// flip. Nothing here certifies `p` onto the surface; that gate is
/// [`face_outward_normal_at`]'s.
pub(crate) fn surface_outward_normal<T: Real>(
    surface: &geom::Surface<T>,
    p: Point3<T>,
    sense: bool,
) -> OutwardNormal<T> {
    OutwardNormal::from_chart(geom_brep::implicit_gradient(surface, p), sense)
}

/// A planar face's OUTWARD normal — the chart normal with the face's
/// `sense` folded in, minted as an [`OutwardNormal`] so no consumer
/// can multiply again. The keyed door, and the one a consumer outside
/// this crate holding a body and a face key takes (a blend's planar
/// supports); the module docs list the in-crate callers.
///
/// `None` for a non-planar face (the caller falls through to its own
/// curved arms, or has none), for a face with no surface yet, and for a
/// face key that no longer resolves.
///
/// # Panics
///
/// Where the surface a resolved face names does not resolve (D2 row 4):
/// a torn surface is not a non-planar one.
pub fn face_outward_normal<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<OutwardNormal<T>> {
    let f = body.face(face)?;
    match f.surface().ok()? {
        geom::Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            Some(plane_outward_normal(f.record(), normal))
        }
        _ => None,
    }
}

/// A planar face's plane: a point on it and its unit OUTWARD normal,
/// [`face_outward_normal`]'s fold with the plane's origin beside it.
/// Consumers that compare a residual `(p − o)·n̂` with Zero, or hand
/// the normal to a ray-parity test, read it sign-blind; those that read
/// a material side off the sign (`side_code`, a containment ray's
/// `d·n̂`) are why the fold is here.
///
/// `None` for a face that is not a plane, for a face with no surface
/// yet, and for a `face` key that does not resolve: a public door hands
/// this its own caller's key.
///
/// # Panics
///
/// Where `face` resolves and its surface does not (D2 row 4): a torn
/// surface is not a non-planar one.
pub fn face_plane<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<PlaneDesc<T>> {
    let f = body.face(face)?;
    match f.surface().ok()? {
        geom::Surface::Plane { frame, .. } => {
            let (origin, normal) = (frame.origin(), frame.axis());
            Some(plane_desc_of(f.record(), origin, normal))
        }
        _ => None,
    }
}

/// [`face_plane`] by value: a planar face's plane from its plane's
/// stored origin and chart normal, with the face's `sense` folded in
/// through [`plane_outward_normal`]. For a caller that has already
/// matched the face's surface as a plane and holds the [`Face`], so
/// that it neither resolves the face again nor answers a `None` that
/// cannot happen.
pub(crate) fn plane_desc_of<T: Real>(
    face: &Face,
    origin: Point3<T>,
    chart_normal: Vec3<T>,
) -> PlaneDesc<T> {
    PlaneDesc {
        origin,
        normal: plane_outward_normal(face, chart_normal).vec(),
    }
}

/// The face's **oriented carrier description**: [`face_plane`]
/// generalized to the closed curved carriers. A plane arm is that
/// door's fold; a curved arm keeps the stored carrier and hands the
/// face's `sense` onward as `outward`, so the description states the
/// material side whatever the kind.
///
/// `None` for a carrier with no closed description here (a spindle, a
/// NURBS patch, a fitted stand-in), for a face with no surface yet, and
/// for a `face` key that does not resolve: a public door hands this its
/// own caller's key.
///
/// # Panics
///
/// Where `face` resolves and its surface does not (D2 row 4): a torn
/// surface is not a carrier outside the inventory.
pub fn face_carrier_desc<T: Decide>(body: &Body<T>, face: FaceKey) -> Option<CarrierDesc<T>> {
    let f = body.face(face)?;
    carrier_desc_on(f.record(), f.surface().ok()?)
}

/// [`face_carrier_desc`] of a face read from another operand's frame
/// ([`crate::Seat`]): the description of its surface mapped through the
/// seat's motion, which is to the bit the description a body moved by
/// that motion holds.
#[must_use]
pub fn seated_carrier_desc<T: Decide>(
    seat: crate::Seat<'_, T>,
    face: FaceKey,
) -> Option<CarrierDesc<T>> {
    let f = seat.body().face(face)?;
    carrier_desc_on(f.record(), &seat.surface(f.surface().ok()?)?)
}

/// The description of a face whose record is `record` on `surface`.
fn carrier_desc_on<T: Decide>(
    record: &crate::entity::Face,
    surface: &geom::Surface<T>,
) -> Option<CarrierDesc<T>> {
    // `sense` is the material-side bit: true means the face's outward
    // normal IS the chart normal, which for a sphere/cylinder chart
    // points away from the centre/axis. Read as a BIT, never as a
    // comparison on `T` — the scalar backends order intervals, not
    // signs (S10's exact-bit discipline).
    let outward = record.sense;
    match surface {
        geom::Surface::Plane { frame, .. } => Some(CarrierDesc::Plane(plane_desc_of(
            record,
            frame.origin(),
            frame.axis(),
        ))),
        geom::Surface::Sphere { frame, radius, .. } => Some(CarrierDesc::Sphere {
            center: frame.origin(),
            radius: radius.get(),
            outward,
        }),
        geom::Surface::Cylinder { frame, radius, .. } => Some(CarrierDesc::Cylinder {
            origin: frame.origin(),
            axis: frame.axis_unit(),
            radius: radius.get(),
            outward,
        }),
        geom::Surface::Torus { frame, ring, .. } => Some(CarrierDesc::Torus {
            center: frame.origin(),
            axis: frame.axis_unit(),
            ring: *ring,
            outward,
        }),
        geom::Surface::Cone {
            frame, half_angle, ..
        } => {
            let (apex, axis) = (frame.origin(), frame.axis_unit());
            Some(CarrierDesc::Cone {
                apex,
                axis,
                half_angle: half_angle.get(),
                outward,
            })
        }
        geom::Surface::Spindle { .. } | geom::Surface::Nurbs(_) | geom::Surface::Approx(_) => None,
    }
}

/// Why [`face_outward_normal_at`] could not answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NormalAtError {
    /// A margin landed in the band: the torus's own convention, or the
    /// one certifying `p` on the chart. Ranked by its margin.
    Escalated {
        /// Which of the three decisions escalated.
        decision: NormalDecision,
        /// Its diagnostics.
        diag: Indeterminate,
    },
    /// `p` is definitely NOT on the face's surface, so the surface has
    /// no normal there to fold a sense into. The door's contract is a
    /// point ON the face, so this is the caller's invariant, not a
    /// remainder. An abort.
    OffSurface,
    /// `p` is not definitely off a cone face's surface and stands within
    /// the band of its axis, so near the apex, where the face has no
    /// tangent plane: definite or in band, there is no normal to answer
    /// with. In band: it carries no reading to tell a point at the apex
    /// from one in band of the axis, and a tighter tolerance may part the
    /// latter from it ([`geom_core::ladder::Refusal::of_apex`]).
    AtConeApex {
        /// The band the distance off the axis was classified against.
        band: Band,
    },
    /// A spline face's chart point lies within the band of a line its
    /// chart's normal is not continuous across (an interior knot run of
    /// multiplicity at least the degree, a closed chart's seam): the face
    /// has a normal on each side, and no one of them is the normal there
    /// ([`geom_brep::chart_normal_at`]). As its reading stands
    /// ([`geom_core::ladder::Refusal::of_crease`]).
    SplineCrease {
        /// The band the distance from the line was classified against.
        band: Band,
        /// That distance, as decided: zero, or in band.
        reading: geom_brep::CreaseReading,
    },
    /// A spline face's chart point lies within the band of a point where
    /// `S_u × S_v` vanishes (a pole, coincident control rows): the face
    /// has no normal there ([`geom_brep::regular_jet`]). Ranked as
    /// [`Self::SplineCrease`] is.
    SplineIrregular {
        /// The band the distance from the point was classified against.
        band: Band,
        /// That distance, as decided: zero, or in band.
        reading: geom_brep::CreaseReading,
    },
}

/// **Which row an aborting normal refusal is** (DESIGN
/// `[failure.taxonomy]`, as [`geom_core::ladder::Refusal`]'s docs read
/// it): the error's own fact, so a caller names an abort's answer by it
/// rather than by matching a variant ([`NormalAtError::standing`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum NormalAbort {
    /// Row 4, a kernel fault: the point read off the face's surface, the
    /// door's caller's invariant broken ([`NormalAtError::OffSurface`]).
    KernelFault,
}

impl NormalAtError {
    /// **This refusal's standing, an abort's row included**: what it is
    /// to a ladder over the points it is read at
    /// ([`geom_core::ladder::Refusal`]), as each variant's docs state it;
    /// or, where it refuses the whole query, which row that abort is
    /// ([`NormalAbort`]). The one table of a normal refusal's class.
    ///
    /// # Errors
    ///
    /// [`NormalAbort::KernelFault`] for a point definitely off the face's
    /// surface.
    pub const fn standing(&self) -> Result<geom_core::ladder::Refusal, NormalAbort> {
        use geom_core::ladder::Refusal;
        match self {
            Self::Escalated { diag, .. } => Ok(Refusal::Margin(*diag)),
            Self::SplineCrease { reading, .. } | Self::SplineIrregular { reading, .. } => {
                Ok(Refusal::of_crease(*reading))
            }
            Self::AtConeApex { .. } => Ok(Refusal::of_apex()),
            Self::OffSurface => Err(NormalAbort::KernelFault),
        }
    }

    /// What this refusal is to a ladder over the points it is read at
    /// ([`Self::standing`], its abort's row dropped).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] wherever [`Self::standing`] names an
    /// abort.
    pub const fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        match self.standing() {
            Ok(standing) => Ok(standing),
            Err(_) => Err(geom_core::ladder::Aborts),
        }
    }
}

/// Why [`spline_outward_normal_at`] could not answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum SplineNormalError {
    /// The face key no longer resolves.
    StaleFace,
    /// The face's carrier is not a spline chart: the point door
    /// ([`face_outward_normal_at`]) answers for it.
    NotSpline,
    /// The face's surface is still pending: it has no locus.
    PlaceholderChart,
    /// The chart point read no normal ([`NormalAtError`]).
    At(NormalAtError),
}

/// Which decision [`face_outward_normal_at`] escalated on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NormalDecision {
    /// Whether the point lies on the face's surface, so the surface's
    /// normal can be read there.
    OnSurface,
}

/// A face's OUTWARD normal **at a point on it** — the same one door,
/// widened from a planar datum to a point-dependent one.
///
/// INVARIANT: the sense flip is still folded here and only here. On a
/// [`geom::Surface::Plane`] the answer is point-independent and
/// BIT-IDENTICAL to [`face_outward_normal`]'s, which is what lets the
/// pierce lane substitute this door for that one without moving a
/// planar result.
///
/// The curved arm is the implicit gradient
/// ([`geom_brep::implicit_gradient`]), which is unit-magnitude on the
/// surface and is therefore the chart normal there — computed from the
/// implicit form rather than from the chart, because the chart normal
/// of a cylinder/sphere is a `(u, v)` derivative cross product this
/// layer has no business re-deriving. `sense: true` means the outward
/// normal IS that chart normal, pointing away from the axis/centre
/// (the convention [`face_carrier_desc`] states).
///
/// **The gate is on the kind and on the point, in that order.**
/// `Nurbs`/`Approx` have no implicit form at all, so those kinds get
/// `Ok(None)` here: their arm reads a chart point, not a point
/// ([`spline_outward_normal_at`]). A ring torus is
/// singular only on its axis, which no point of the tube reaches
/// (`ρ ≥ R − r > 0`), so it has an arm. A point the margin below
/// certifies onto the tube is off the axis, and one ON the axis reads
/// `0/0`, which the margin escalates rather than classifies. For the kinds that DO
/// have an arm, `p` is certified onto the chart first: the gradient's
/// magnitude is 1 exactly on the surface and degenerates to `0/0` on
/// the singular locus, so `‖∇F‖ − 1` levered by
/// [`geom_brep::curvature_lever_arm`] — the local radius of curvature,
/// the chart's own length scale — is both the on-surface certificate
/// and the singularity guard, in one margin.
///
/// **The degenerate gradient is a ZERO vector, not a poison one**, and
/// the distinction matters because only one of the two is caught by a
/// comparison: on the axis of a cylinder (or at a sphere's centre) the
/// radial component is the zero vector and `w / radius` is `0`, whose
/// norm is a perfectly ordinary `0` — so the margin `0 − 1` classifies
/// definitely negative and the guard fires on a value it can read.
///
/// **The cone does not take that certificate.** Its implicit form is
/// the elevation, a distance, so `‖∇F‖ = 1` at every point off its
/// axis, on the surface or not, and `‖∇F‖ − 1` would certify any point
/// at all. The cone arm certifies `p` by the elevation itself
/// ([`geom_brep::cone_elevation`], metres, unlevered) on the face's own
/// nappe, so a point on the mirror nappe reads off the surface; and it
/// refuses at the apex, the one point ON the cone where the form really
/// is `0/0`, by the distance off the axis ([`cone_axis_clearance`]). A
/// point definitely off the surface is [`NormalAtError::OffSurface`]
/// before the apex is asked, and the apex refusal before an in-band
/// elevation escalates. The gradient it folds is unit-magnitude off the
/// axis by construction.
///
/// # Errors
///
/// [`NormalAtError`] — an in-band margin, a point definitely off the
/// surface, or a cone's apex. A
/// face with no normal to read is `Ok(Err(_))`, by why ([`NoNormalAt`]):
/// a spline, approximating or spindle sheet, or a key that no longer
/// resolves to a face on a surface.
///
/// # Panics
///
/// Where the surface a resolved face names does not resolve (D2 row 4).
pub(crate) fn face_outward_normal_or_why<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    band: Band,
) -> Result<Result<OutwardNormal<T>, NoNormalAt>, NormalAtError> {
    let Some(f) = body.face(face) else {
        return Ok(Err(NoNormalAt::Unresolved));
    };
    // A pending face has no arm at a point, as a spline chart has none:
    // a caller whose refusal names the cause reads the slot apart.
    let Ok(surface) = f.surface() else {
        return Ok(Err(NoNormalAt::Unresolved));
    };
    match surface {
        geom::Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            Ok(Ok(plane_outward_normal(f.record(), normal)))
        }
        geom::Surface::Cylinder { .. }
        | geom::Surface::Sphere { .. }
        | geom::Surface::Torus { .. } => {
            // The chart's own length scale, which turns `|∇F| − 1` (the
            // elevation over it) into metres — not a curvature bound. A
            // torus holds a ring ([`geom::RingTorus`]), whose chart is
            // regular.
            let arm = geom_brep::curvature_lever_arm(surface, p);
            let grad = geom_brep::implicit_gradient(surface, p);
            let margin = Margin::levered(grad.norm() - T::one(), arm);
            match decide("bool_pierce_normal_on_chart", margin, band) {
                Ok(Sign::Zero) => Ok(Ok(OutwardNormal::from_chart(grad, f.sense()))),
                Ok(Sign::Positive | Sign::Negative) => Err(NormalAtError::OffSurface),
                Err(diag) => Err(NormalAtError::Escalated {
                    decision: NormalDecision::OnSurface,
                    diag,
                }),
            }
        }
        geom::Surface::Cone {
            frame, half_angle, ..
        } => {
            let (apex, axis) = (frame.origin(), frame.axis_unit());
            let nappe = face_nappe_or_double(body, face, band);
            let elevation = geom_brep::cone_elevation(
                geom::Line {
                    origin: apex,
                    dir: axis,
                },
                half_angle.get(),
                nappe,
                p,
            );
            let on = decide("bool_pierce_normal_on_cone", Margin::of(elevation), band);
            if let Ok(Sign::Positive | Sign::Negative) = on {
                return Err(NormalAtError::OffSurface);
            }
            cone_axis_clearance(
                geom::Line {
                    origin: apex,
                    dir: axis,
                },
                p,
                band,
            )?;
            match on {
                Ok(_) => Ok(Ok(surface_outward_normal(surface, p, f.sense()))),
                Err(diag) => Err(NormalAtError::Escalated {
                    decision: NormalDecision::OnSurface,
                    diag,
                }),
            }
        }
        // Nurbs, Approx: no arm at a point alone. There is no implicit
        // form to differentiate, and a foot of `p` can land on another
        // sheet: a caller holding the chart point it placed `p` at takes
        // [`spline_outward_normal_at`], and one without names the kind in
        // its own refusal. A spindle sheet's arm is not written yet.
        geom::Surface::Spindle { .. } | geom::Surface::Nurbs(_) | geom::Surface::Approx(_) => {
            Ok(Err(NoNormalAt::UnreadKind(surface.kind())))
        }
    }
}

/// [`face_outward_normal_or_why`] with the reason it reads no normal
/// dropped: `Ok(None)` for a key that no longer resolves, a face with
/// no surface yet, and a face whose kind has no arm at a point.
///
/// # Errors
///
/// As [`face_outward_normal_or_why`].
///
/// # Panics
///
/// As [`face_outward_normal_or_why`].
pub(crate) fn face_outward_normal_at<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    band: Band,
) -> Result<Option<OutwardNormal<T>>, NormalAtError> {
    face_outward_normal_or_why(body, face, p, band).map(Result::ok)
}

/// **Why [`face_outward_normal_or_why`] reads no normal**: the one home
/// of the kinds with no arm at a point, so a caller tells a limit apart
/// from a defect by this, not by re-deriving the kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NoNormalAt {
    /// The face is on a spline, approximating or spindle sheet, of this
    /// kind, whose normal has no arm at a point alone. A limit.
    UnreadKind(geom::SurfaceKind),
    /// The key resolves to no face, or the face has no surface yet.
    Unresolved,
}

/// **The outward normal of a face's carrier at the foot of `p`**: at
/// the point of the carrier nearest `p`, for a point on the carrier or
/// off it. On a cylinder, a cone, a sphere and a torus the level sets of
/// the implicit form are the carrier's parallel offsets, so the gradient's
/// direction at `p` is the carrier's normal at `p`'s foot exactly
/// ([`geom_brep::implicit_outward_normal`]), wherever that foot is one
/// point. Nothing about `p` is certified, so it reads the side of a
/// face at a point the caller places near it by a reading of its own
/// (an edge read as lying on the face's surface, or within the band of
/// it, [`crate::boolean`]'s parting). A plane answers as
/// [`plane_outward_normal`].
///
/// The foot is one point only off the carrier's degenerate locus, so a
/// point within the band of it refuses, decided on the band as the
/// cone's axis is ([`cone_axis_clearance`]): a cylinder's axis, a
/// sphere's centre, a cone's axis, and the plane through a cone's apex
/// square to its axis, where the two nappes are equally near; a torus's
/// axis and its core circle (`foot_off_locus`).
///
/// # Errors
///
/// [`FootNormalError::NoFoot`] within the band of the locus;
/// [`FootNormalError::Unread`] for a carrier this door reads no foot on
/// (a spline, an approximating surface). A face key that no
/// longer resolves is `Ok(None)`.
pub(crate) fn face_outward_normal_at_foot<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    band: Band,
) -> Result<Option<OutwardNormal<T>>, FootNormalError> {
    let Some(f) = body.face(face) else {
        return Ok(None);
    };
    let clear = |margin: Margin<T>| match decide("foot_off_locus", margin, band) {
        Ok(Sign::Positive | Sign::Negative) => Ok(()),
        Ok(Sign::Zero) | Err(_) => Err(FootNormalError::NoFoot { band }),
    };
    let surface = f
        .surface()
        .map_err(|crate::Pending| FootNormalError::Pending)?;
    match *surface {
        geom::Surface::Plane { frame, .. } => {
            let normal = frame.axis();
            return Ok(Some(plane_outward_normal(f.record(), normal)));
        }
        geom::Surface::Cylinder { frame, .. } => {
            let (origin, axis) = (frame.origin(), frame.axis_unit());
            clear(Margin::norm3(geom::Line { origin, dir: axis }.offset(p)))?;
        }
        geom::Surface::Sphere { frame, .. } => {
            let center = frame.origin();
            clear(Margin::norm3(p - center))?
        }
        geom::Surface::Cone { frame, .. } => {
            let (apex, axis) = (frame.origin(), frame.axis_unit());
            cone_axis_clearance(
                geom::Line {
                    origin: apex,
                    dir: axis,
                },
                p,
                band,
            )
            .map_err(|_| FootNormalError::NoFoot { band })?;
            clear(Margin::of((p - apex).dot(axis.get())))?;
        }
        geom::Surface::Torus { frame, ring, .. } => {
            let major_radius = ring.major_radius();
            let (center, axis) = (frame.origin(), frame.axis_unit());
            let radial = geom::Line {
                origin: center,
                dir: axis,
            }
            .offset(p);
            clear(Margin::norm3(radial))?;
            let core = center + radial * (major_radius / radial.norm());
            clear(Margin::norm3(p - core))?;
        }
        geom::Surface::Spindle { .. } | geom::Surface::Nurbs(_) | geom::Surface::Approx(_) => {
            return Err(FootNormalError::Unread);
        }
    }
    Ok(Some(geom_brep::implicit_outward_normal(
        surface,
        f.sense(),
        p,
    )))
}

/// Why [`face_outward_normal_at_foot`] could not answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum FootNormalError {
    /// `p` stands within the band of the carrier's degenerate locus,
    /// where its foot is not one point.
    NoFoot {
        /// The band the distance from the locus was classified against.
        band: Band,
    },
    /// The carrier is one this door reads no foot on.
    Unread,
    /// The face has no surface yet ([`crate::SurfaceMiss::Pending`]).
    Pending,
}

/// A spline face's OUTWARD normal **at the chart point `uv` a point
/// `p` was placed at** — the spline arm of [`face_outward_normal_at`],
/// which a curved reader holding a point alone cannot take: a spline
/// face has no implicit form, and a projection foot of `p` can land on
/// another sheet of the carrier. `uv` is the caller's, the chart point
/// it certified `p` at on the face's own sheet (a curve's meeting with
/// the chart, or the placement read's in-trim foot). Whether `p` has a
/// second foot on another in-trim sheet within the band is that
/// placement's claim, not this door's.
///
/// **`uv` is a place, so the normal is the value channel's**
/// (`geom-core`'s README, DL5.2's place row and DL5.3): the chart is
/// read on its value view and the normal comes back at `T::Value`,
/// which a reader decides a side by and cannot enter as a `T`. A reader
/// that builds on the normal at the build's own scalar holds that
/// scalar's lane ([`spline_pierce_normal`]).
///
/// An `Approx` face's chart is its fit ([`geom::Surface::spline_chart`]),
/// so this door would read the fit; the boolean admits no `Approx`
/// operand (`boolean::reduce::boolean_arm_exists`), so no pierce reaches
/// it with one.
///
/// The chart point is read by [`geom_brep::chart_point_normal_at`], the
/// one reading of a chart point at a place, over the carrier's farthest
/// reach from `p`, its control net's: regular, then `S(uv)` decided onto
/// `p`, then the normal where it is continuous. The bit is handed to
/// it, and it folds the bit through [`OutwardNormal::from_chart`].
///
/// # Errors
///
/// [`SplineNormalError::StaleFace`], [`SplineNormalError::NotSpline`]
/// and [`SplineNormalError::PlaceholderChart`] for a face this door has
/// no chart point to read on; otherwise [`SplineNormalError::At`]:
/// [`NormalAtError::OffSurface`] or an [`NormalDecision::OnSurface`]
/// escalation where `S(uv)` is not decided onto `p`, and
/// [`NormalAtError::SplineIrregular`] and [`NormalAtError::SplineCrease`]
/// where the chart has no one normal at `uv`.
///
/// # Panics
///
/// Where the surface a resolved face names does not resolve (D2 row 4).
pub(crate) fn spline_outward_normal_at<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    uv: (f64, f64),
    p: Point3<T>,
    band: Band,
) -> Result<OutwardNormal<T::Value>, SplineNormalError> {
    let (surface, sense) = charted(body, face)?;
    let values = surface.value_view();
    let chart = values.spline_chart().ok_or(SplineNormalError::NotSpline)?;
    let p = p.map(Real::without_tangent);
    placed_normal(chart, p, band, |reach| {
        geom_brep::chart_point_normal_at(chart, sense, uv, p, reach, PIERCE_NORMAL_ON_SPLINE, band)
    })
}

/// Why [`spline_pierce_normal`] could not answer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum PierceNormalRefusal {
    /// The build's scalar holds no NURBS lane, so it reads no normal at
    /// a place: a tangent-transport scalar.
    NoLane,
    /// The lane read none ([`SplineNormalError`]).
    Read(SplineNormalError),
}

/// **[`spline_outward_normal_at`] at the build's own scalar, read by
/// the build's lane**: the normal a pierce of a spline face builds its
/// germs on. `lane` is the holder the pass asked its scalar for
/// (`AtRestPolicy::nurbs_lane`), and the lane it holds is the one
/// reader of the chart point `uv`
/// ([`geom_brep::NurbsLaneOf::chart_point_normal`]): no caller supplies
/// a reader. A scalar that holds a lane certifies, so it carries no
/// tangent ([`geom_core::Certifies`]), and the normal read at a place
/// claims none; a dual's holder is empty, so a dual build holds no such
/// normal, and is refused before the face is read.
///
/// **An interim**
/// (`work/scalar/a-dual-pierces-a-spline-face-on-the-value-channel.md`):
/// the normal's readers decide and never read its tangent, so it
/// belongs on the value channel as [`spline_outward_normal_at`]'s is;
/// this door and the lane's method go when they are retyped.
///
/// # Errors
///
/// [`PierceNormalRefusal::NoLane`] for a scalar with no lane, before
/// anything else; otherwise [`spline_outward_normal_at`]'s.
///
/// # Panics
///
/// As [`spline_outward_normal_at`].
pub(crate) fn spline_pierce_normal<T: Decide>(
    lane: Option<impl geom_brep::NurbsLaneOf<T>>,
    body: &Body<T>,
    face: FaceKey,
    uv: (f64, f64),
    p: Point3<T>,
    band: Band,
) -> Result<OutwardNormal<T>, PierceNormalRefusal> {
    let lane = lane.ok_or(PierceNormalRefusal::NoLane)?;
    let read = || {
        let (surface, sense) = charted(body, face)?;
        let chart = surface.spline_chart().ok_or(SplineNormalError::NotSpline)?;
        placed_normal(chart, p, band, |reach| {
            geom_brep::NurbsLaneOf::chart_point_normal(
                lane,
                chart,
                sense,
                uv,
                p,
                reach,
                PIERCE_NORMAL_ON_SPLINE,
                band,
            )
        })
    };
    read().map_err(PierceNormalRefusal::Read)
}

/// The site a spline face's chart point is decided onto its point by.
const PIERCE_NORMAL_ON_SPLINE: &str = "bool_pierce_normal_on_spline";

/// `face`'s surface and sense, for the two spline doors.
fn charted<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
) -> Result<(&geom::Surface<T>, bool), SplineNormalError> {
    let f = body.face(face).ok_or(SplineNormalError::StaleFace)?;
    let surface = f
        .surface()
        .map_err(|_| SplineNormalError::PlaceholderChart)?;
    Ok((surface, f.sense()))
}

/// The normal `read` reads of `chart` at a chart point of `p`, over the
/// chart's farthest reach from `p`, with its refusal as this door's.
fn placed_normal<S: Decide>(
    chart: &geom::NurbsSurface<S>,
    p: Point3<S>,
    band: Band,
    read: impl FnOnce(
        geom_core::Lever<S>,
    )
        -> Result<(OutwardNormal<S>, geom_core::Lever<S>), geom_brep::ChartPointRefusal>,
) -> Result<OutwardNormal<S>, SplineNormalError> {
    use geom_brep::ChartPointRefusal;
    let net = geom::cover::Cover::net(chart.control().to_vec());
    let reach = geom_brep::ExtentBall::of_cover_from(net.as_ref(), p).lever();
    read(reach).map(|(normal, _)| normal).map_err(|refusal| {
        SplineNormalError::At(match refusal {
            ChartPointRefusal::Irregular(reading) => {
                NormalAtError::SplineIrregular { band, reading }
            }
            ChartPointRefusal::Apart(_) => NormalAtError::OffSurface,
            ChartPointRefusal::Undecided(diag) => NormalAtError::Escalated {
                decision: NormalDecision::OnSurface,
                diag,
            },
            ChartPointRefusal::Crease(reading) => NormalAtError::SplineCrease { band, reading },
        })
    })
}

/// The nappe a cone face's points are certified on: the face's own
/// ([`crate::offset_nappe::face_nappe`]) where its corners decide it,
/// and the double cone where they reach the apex's height, as a full
/// cone's do. A corner whose station lands in the band stands at that
/// height too, so it takes the double cone rather than escalating: the
/// face may reach its apex, and which nappe a point is on is then the
/// trim's question, as the crossing layer's far-nappe reading leaves
/// it. On the double cone a point on the mirror nappe reads on the
/// carrier.
fn face_nappe_or_double<T: Decide>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Option<geom_brep::Nappe> {
    use crate::offset_nappe::NappeRefusal;
    match crate::offset_nappe::face_nappe_reading(body, face, band) {
        Ok(nappe) => Some(nappe),
        Err(NappeRefusal::Straddles { .. } | NappeRefusal::Escalated(_)) => None,
        Err(NappeRefusal::Stale) => {
            unreachable!(
                "{face:?} is a cone face this door resolved, so its nappe reading resolves it"
            )
        }
    }
}

/// Where a point of a cone face stands against the cone's axis
/// ([`cone_point`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConePoint {
    /// Definitely off the axis: the face has a tangent plane there.
    OffAxis,
    /// Within the band of the axis, but definitely not at the apex: the
    /// gradient reads, ill-conditioned (on a needle cone this reaches
    /// `band / sin α` along a generator).
    NearAxis,
    /// At the apex, to the band: the face has no tangent plane there.
    Apex,
}

/// **Where `p` stands against a cone's axis**: its distance off the axis
/// (`cone_off_axis`, metres), and where that is not definitely positive,
/// its distance from the apex (`cone_at_apex`, metres). The one test of
/// a point of a cone face for the crate's readers of a normal there
/// ([`cone_axis_clearance`], which refuses both of the last two, and
/// [`crate::sector_face::resolve`], which reads the apex as its rulings
/// and only the apex). The implicit gradient is `0/0` on the axis, and
/// the apex is the axis point ON the surface.
///
/// # Errors
///
/// The escalation of either reading.
pub(crate) fn cone_point<T: Decide>(
    axis: geom::Line<T>,
    p: Point3<T>,
    band: Band,
) -> Result<ConePoint, geom_core::Indeterminate> {
    let geom::Line {
        origin: apex,
        dir: axis,
    } = axis;
    let radial = geom::Line {
        origin: apex,
        dir: axis,
    }
    .offset(p);
    // An off-axis reading in the band reads on: the apex test below
    // decides whether the point is the apex or only near the axis.
    if let Ok(Sign::Positive) = decide("cone_off_axis", Margin::norm3(radial), band) {
        return Ok(ConePoint::OffAxis);
    }
    Ok(
        match decide("cone_at_apex", Margin::norm3(p - apex), band)? {
            Sign::Positive | Sign::Negative => ConePoint::NearAxis,
            Sign::Zero => ConePoint::Apex,
        },
    )
}

/// [`cone_point`] as the pierce door reads it: a point with no
/// tangent plane, definitely or in band, has no normal to answer with
/// ([`NormalAtError::AtConeApex`]).
pub(crate) fn cone_axis_clearance<T: Decide>(
    axis: geom::Line<T>,
    p: Point3<T>,
    band: Band,
) -> Result<(), NormalAtError> {
    match cone_point(axis, p, band) {
        Ok(ConePoint::OffAxis) => Ok(()),
        Ok(ConePoint::NearAxis | ConePoint::Apex) | Err(_) => {
            Err(NormalAtError::AtConeApex { band })
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::{NormalAtError, face_outward_normal, face_outward_normal_at};
    use crate::euler::FaceSurface;

    /// **An abort's row is the error's own fact**, stated for every
    /// variant: a new variant fails to compile here until it is sorted,
    /// and one whose standing moves reds before a caller names its answer
    /// by it ([`NormalAtError::standing`]). The point off the surface is a
    /// kernel fault; every other variant keeps its query.
    #[test]
    fn each_normal_refusal_states_its_abort_row() {
        use super::{NormalAbort, NormalDecision};
        let diag = geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(5e-9),
            band: band(),
            predicate: Some("t"),
            terminal_sliver: false,
        };
        let samples = [
            NormalAtError::Escalated {
                decision: NormalDecision::OnSurface,
                diag,
            },
            NormalAtError::OffSurface,
            NormalAtError::AtConeApex { band: band() },
            NormalAtError::SplineCrease {
                band: band(),
                reading: Err(diag),
            },
            NormalAtError::SplineIrregular {
                band: band(),
                reading: Ok(geom_core::MarginDiag::value(0.0)),
            },
        ];
        for why in samples {
            let row = match why {
                NormalAtError::OffSurface => Some(NormalAbort::KernelFault),
                NormalAtError::Escalated { .. }
                | NormalAtError::AtConeApex { .. }
                | NormalAtError::SplineCrease { .. }
                | NormalAtError::SplineIrregular { .. } => None,
            };
            assert_eq!(why.standing().err(), row, "{why:?}");
            assert_eq!(
                why.refusal().is_err(),
                row.is_some(),
                "{why:?}: refusal agrees"
            );
        }
    }

    /// **A point near a cone's apex, or in band of a spline's crease, is
    /// a reading in band; a crease decided zero is a limit**
    /// ([`NormalAtError::refusal`]): kept together, the limit outranks
    /// the in-band apex read before it.
    #[test]
    fn an_apex_and_a_crease_in_band_rank_below_a_decided_crease() {
        use geom_core::ladder::{Evidence, Refusal};
        let in_band = geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(5e-9),
            band: band(),
            predicate: Some("t"),
            terminal_sliver: false,
        };
        let apex = NormalAtError::AtConeApex { band: band() };
        let crease_in_band = NormalAtError::SplineCrease {
            band: band(),
            reading: Err(in_band),
        };
        let crease = NormalAtError::SplineCrease {
            band: band(),
            reading: Ok(geom_core::MarginDiag::value(0.0)),
        };
        assert_eq!(apex.refusal(), Ok(Refusal::InBand), "an apex is in band");
        assert_eq!(
            crease_in_band.refusal(),
            Ok(Refusal::Margin(in_band)),
            "a crease in band is ranked by its margin"
        );
        assert_eq!(
            crease.refusal(),
            Ok(Refusal::Limit),
            "a crease decided zero is a limit"
        );
        let mut kept = Evidence::default();
        kept.keep_or_abort(apex.refusal(), apex)
            .expect("an apex is kept");
        kept.keep_or_abort(crease.refusal(), crease)
            .expect("a crease is kept");
        assert!(
            matches!(
                kept.refusal(),
                Some(NormalAtError::SplineCrease { reading: Ok(_), .. })
            ),
            "the decided crease, a limit, outranks the apex read before it"
        );
    }

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A one-face skeletal body whose face carries `surface`.
    fn face_on(surface: geom::Surface<f64>) -> (crate::body::Body<f64>, crate::entity::FaceKey) {
        let st = crate::fixtures::mvfs_state();
        let mut body = st.body;
        body.set_face_surface(
            st.face,
            FaceSurface::New {
                surface,
                sense: true,
            },
        )
        .unwrap();
        (body, st.face)
    }

    /// **The bit-identity row for the widened door.** On a plane the
    /// point-dependent arm must return the SAME vector the
    /// point-independent one does, for both senses — that equality is
    /// the whole argument that substituting the new door into the
    /// pierce lane cannot move a planar result.
    #[test]
    fn on_a_plane_the_two_doors_agree_bit_for_bit() {
        let normal = Vec3::new(0.0, 0.0, 1.0);
        let (mut body, face) = face_on(geom::Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 3.0), normal, Vec3::new(1.0, 0.0, 0.0)),
        });
        for sense in [true, false] {
            body.set_face_sense(face, sense).unwrap();
            let flat = face_outward_normal(&body, face).unwrap();
            // The flip itself, on the planar door: the chart normal
            // where the bit is set, its negation where it is not.
            let expected = if sense { normal } else { -normal };
            assert!(
                flat.vec().same_bits(expected),
                "sense {sense}: the planar door answered {:?}, not {expected:?}",
                flat.vec()
            );
            // Deliberately far off the plane: the planar arm must not
            // have grown a dependence on the point.
            for p in [Point3::new(0.0, 0.0, 3.0), Point3::new(7.0, -2.0, -11.0)] {
                let at = face_outward_normal_at(&body, face, p, band())
                    .unwrap()
                    .unwrap();
                assert!(
                    at.vec().equals_exactly(flat.vec()),
                    "sense {sense} at {p:?}: {:?} vs {:?}",
                    at.vec(),
                    flat.vec()
                );
            }
        }
    }

    /// The curved arm: on a wall the outward normal is RADIAL at the
    /// point, and a reversed face points into the material — the same
    /// sense convention the planar arm has, now varying with `p`.
    #[test]
    fn on_a_wall_the_normal_is_radial_at_the_point() {
        let (mut body, face) = face_on(geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        });
        for (p, radial) in [
            (Point3::new(2.0, 0.0, 5.0), Vec3::new(1.0, 0.0, 0.0)),
            (Point3::new(0.0, -2.0, -1.0), Vec3::new(0.0, -1.0, 0.0)),
        ] {
            body.set_face_sense(face, true).unwrap();
            let out = face_outward_normal_at(&body, face, p, band())
                .unwrap()
                .unwrap();
            assert!(
                out.vec().equals_exactly(radial),
                "outward at {p:?}: {:?}",
                out.vec()
            );
            body.set_face_sense(face, false).unwrap();
            let inward = face_outward_normal_at(&body, face, p, band())
                .unwrap()
                .unwrap();
            assert!(
                inward.vec().equals_exactly(-radial),
                "reversed at {p:?}: {:?}",
                inward.vec()
            );
        }
    }

    /// The two halves of the gate, in one row each: a kind with no
    /// implicit normal to fold answers `None` (the caller mints the
    /// typed refusal naming it), and a point definitely off the chart
    /// is the caller's broken invariant rather than a remainder.
    #[test]
    fn the_gate_separates_a_missing_arm_from_a_point_off_the_chart() {
        let (body, face) = crate::fixtures::approx_faced_body::<f64>();
        assert!(
            matches!(
                face_outward_normal_at(&body, face, Point3::new(1.0, 0.0, 2.0), band()),
                Ok(None)
            ),
            "an `Approx` face has no arm here"
        );
        let (body, face) = face_on(geom::Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, 1.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            radius: geom::Radius::fixture(2.0, geom_core::Tol::witness()),
        });
        assert!(matches!(
            face_outward_normal_at(&body, face, Point3::new(5.0, 0.0, 0.0), band()),
            Err(NormalAtError::OffSurface)
        ));
        // The axis is where the gradient is 0/0, and the same margin
        // catches it: poison is never read.
        assert!(matches!(
            face_outward_normal_at(&body, face, Point3::new(0.0, 0.0, 1.0), band()),
            Err(NormalAtError::OffSurface)
        ));
    }

    /// The frustum wall `z ∈ [0.5, 1]` of the half-angle-`ALPHA` cone
    /// about `z`, apex at the origin, carried by that cone's
    /// `axis_sign` copy: `+1` puts the face on the opening nappe, `−1`
    /// on the mirror nappe of the same double cone.
    const ALPHA: f64 = 0.5;

    fn frustum_wall(axis_sign: f64) -> (crate::body::Body<f64>, crate::entity::FaceKey) {
        let (mut body, face) = crate::boxes::tests::cone_wall(ALPHA, 0.0, 1.0, 0.5, 1.0);
        let cone = geom::Surface::Cone {
            frame: geom::Frame::new(
                Point3::origin(),
                Vec3::new(0.0, 0.0, axis_sign),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            half_angle: geom::HalfAngle::fixture(ALPHA),
        };
        body.lifting_rechart_refusals_for_tests(|body| {
            body.set_face_surfaces_describing(
                vec![crate::construction::Rechart::new(cone, face, true)],
                &[],
                Tol::witness(),
            )
        })
        .unwrap();
        (body, face)
    }

    /// The wall point at azimuth `u` and height `z`, and the cone's
    /// chart normal there, `ŵ cos α − ẑ sin α`, which both carriers'
    /// charts agree on.
    fn on_wall(u: f64, z: f64) -> (Point3<f64>, Vec3<f64>) {
        let w = Vec3::new(u.cos(), u.sin(), 0.0);
        let rho = z * ALPHA.tan();
        (
            Point3::new(rho * u.cos(), rho * u.sin(), z),
            w * ALPHA.cos() - Vec3::new(0.0, 0.0, ALPHA.sin()),
        )
    }

    /// **A cone face's normal is the implicit gradient, folded once.**
    /// On both nappes' carriers of one wall, and for both senses, the
    /// door's normal is the chart normal `ŵ cos α ∓ â sin α` (the sign
    /// the point's nappe gives), negated on a reversed face.
    #[test]
    fn on_a_cone_wall_the_normal_is_the_chart_normal_on_either_nappe() {
        for axis_sign in [1.0, -1.0] {
            let (mut body, face) = frustum_wall(axis_sign);
            for (u, z) in [(0.2, 0.6), (0.9, 0.95)] {
                let (p, chart) = on_wall(u, z);
                for sense in [true, false] {
                    body.set_face_sense(face, sense).unwrap();
                    let got = face_outward_normal_at(&body, face, p, band())
                        .unwrap()
                        .unwrap()
                        .vec();
                    let want = if sense { chart } else { -chart };
                    assert!(
                        (got - want).norm() < 1e-14,
                        "axis {axis_sign}, sense {sense}, at ({u}, {z}): {got:?}, want {want:?}"
                    );
                }
            }
        }
    }

    /// **The cone's certificate is its elevation, on the face's own
    /// nappe, and the apex is refused.** Each row names the reading that
    /// would make it false:
    ///
    /// - a point definitely off the wall reads `OffSurface`. Certifying
    ///   by `‖∇F‖ − 1`, the cylinder's certificate, reads it on: the
    ///   cone's `F` is a distance, so that margin is zero at every point
    ///   off the axis;
    /// - a point on the double cone's OTHER nappe reads `OffSurface`. The
    ///   double cone's elevation reads it on;
    /// - the apex, and a point within the band of it along the wall,
    ///   refuse at the apex, never with a poisoned normal;
    /// - a point in the band off the wall escalates `OnSurface`.
    #[test]
    fn a_cone_point_is_certified_on_its_nappe_and_refused_at_the_apex() {
        let b = band();
        let mid = 0.5 * (b.zero() + b.escalate());
        let (body, face) = frustum_wall(1.0);
        let (p, chart) = on_wall(0.4, 0.7);
        for off in [10.0 * b.escalate(), -10.0 * b.escalate(), 0.1] {
            assert!(
                matches!(
                    face_outward_normal_at(&body, face, p + chart * off, b),
                    Err(NormalAtError::OffSurface)
                ),
                "{off} off the wall"
            );
        }
        let (mirror, _) = on_wall(0.4, -0.7);
        assert!(
            matches!(
                face_outward_normal_at(&body, face, mirror, b),
                Err(NormalAtError::OffSurface)
            ),
            "a point on the mirror nappe"
        );
        // Off the surface is decided before the apex: a point on the axis
        // far up it, or within the band of it, is off the face, not at
        // its apex.
        for q in [
            Point3::new(0.0, 0.0, 0.8),
            Point3::new(0.5 * b.zero(), 0.0, 0.8),
            Point3::new(mid, 0.0, 0.8),
        ] {
            assert!(
                matches!(
                    face_outward_normal_at(&body, face, q, b),
                    Err(NormalAtError::OffSurface)
                ),
                "{q:?}, up the axis"
            );
        }
        let (generator, _) = on_wall(0.4, 1.0);
        let along = (generator - Point3::origin()).normalize();
        for (label, q) in [
            ("the apex", Point3::origin()),
            (
                "half a zero up the wall",
                Point3::origin() + along * (0.5 * b.zero()),
            ),
            ("in band up the wall", Point3::origin() + along * mid),
        ] {
            assert!(
                matches!(
                    face_outward_normal_at(&body, face, q, b),
                    Err(NormalAtError::AtConeApex { band }) if band == b
                ),
                "{label}"
            );
        }
        assert!(
            matches!(
                face_outward_normal_at(&body, face, p + chart * mid, b),
                Err(NormalAtError::Escalated {
                    decision: super::NormalDecision::OnSurface,
                    ..
                })
            ),
            "in band off the wall"
        );
    }

    /// **A cone face whose corners reach its apex is certified on the
    /// double cone**, its trim placing a point on the far nappe: the
    /// corners decide no nappe, and naming one would refuse a point the
    /// face may hold. A one-vertex face whose corner is the apex
    /// answers a normal on either nappe, each the chart normal there,
    /// where the face's own nappe (here none) would refuse one of them.
    #[test]
    fn a_cone_face_reaching_its_apex_is_certified_on_the_double_cone() {
        let corner = crate::fixtures::mvfs_state()
            .body
            .vertex_points()
            .next()
            .map(|(_, p)| p)
            .unwrap();
        let (body, face) = face_on(geom::Surface::Cone {
            frame: geom::Frame::new(corner, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
            half_angle: geom::HalfAngle::fixture(ALPHA),
        });
        for z in [0.7, -0.7] {
            let (p, chart) = on_wall(0.4, z);
            let p = p + (corner - Point3::origin());
            let got = face_outward_normal_at(&body, face, p, band());
            // Below the apex `on_wall`'s radial points back through the
            // axis, so the chart normal there is its negation.
            let want = chart * z.signum();
            assert!(
                matches!(&got, Ok(Some(n)) if (n.vec() - want).norm() < 1e-14),
                "z = {z}: {got:?}, want {want:?}"
            );
        }
    }

    /// **The anti-re-fork row for the planar sense flip.** The plane
    /// arm of this walk goes through [`crate::face_normal`], the one
    /// door, and no function under `topo/src` outside that file may both
    /// destructure a plane surface pattern for its normal and mint an
    /// [`OutwardNormal`] from a chart — which is what a second flip
    /// looks like textually. The unit is the function, not the file: a
    /// file that folds a general gradient through the door in one
    /// function and matches a plane in another holds one flip, not two.
    /// The row reads each file's CODE view
    /// (comments and literals blanked), so it sees mints and not
    /// mentions: a doc comment may name the constructor, which is what
    /// the door's design asks of its callers. (The pattern is spelled
    /// ONLY in the check itself, and in code: writing it in this
    /// comment once made the guard's home its own first
    /// counter-example.)
    ///
    /// **What it cannot match** — five shapes, said plainly:
    ///
    /// 1. **A flip written without `from_chart`** — a chart normal
    ///    negated under `if !face.sense` by hand and reaching a
    ///    material verdict. This row does not see those;
    ///    `no_source_file_folds_the_bit_by_hand` below is the row that
    ///    does, tree-wide, with its own blind spots.
    /// 2. **A flip in another crate.** The walk is scoped to
    ///    `topo/src`; the sibling row walks `crates/*/src`.
    /// 3. **A caller that takes the door's answer and negates it.**
    ///    [`OutwardNormal`] is a wrapper, not a capability: `.vec()` is
    ///    public and a consumer can multiply what comes back.
    /// 4. **A file that reads the plane normal through a helper** —
    ///    `face_plane`'s normal — and flips that. No plane-surface
    ///    pattern appears, so the textual pair never matches.
    /// 5. **A mint inside a `macro_rules!` body or assembled from a
    ///    string literal.** The code view blanks literals and does not
    ///    expand macros.
    /// 6. **A plane matched in one function and minted in a helper it
    ///    calls.** Neither function holds both halves.
    /// 7. **A plane match and mint outside any `fn`** — a `static` or
    ///    `const` initializer, which no `fn` item holds.
    #[test]
    fn the_planar_sense_flip_lives_in_one_place() {
        let home = crate::source_walk::src_root().join("face_normal.rs");
        let files = crate::source_walk::crate_sources();
        assert!(
            files.contains(&home),
            "the walk did not find face_normal.rs"
        );
        for path in &files {
            if path == &home {
                continue;
            }
            let text = std::fs::read_to_string(path).expect("a readable source file");
            let code = test_utils::source::code_only(&text);
            let fns = test_utils::source::fn_items(&code)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            for (name, body) in fns {
                let body = &code[body];
                assert!(
                    !(body.contains("Surface::Plane {") && body.contains("from_chart")),
                    "{} `fn {name}` mints an OutwardNormal from a plane's chart normal — \
                     the planar sense flip has been re-forked out of face_normal.rs, which \
                     must hold the only one. Call `face_outward_normal` instead.",
                    path.display()
                );
            }
        }
        let here = test_utils::source::code_only(
            &std::fs::read_to_string(&home).expect("the home module is readable"),
        );
        assert!(
            here.contains("Surface::Plane {") && here.contains("from_chart"),
            "the door no longer mints the flip, so this row guards nothing"
        );
    }

    /// The hand folds of a face's bit in one source file's CODE view:
    /// for every `if … <ident containing "sense"> … { A } else { -A }`
    /// (and the reversed `{ -A } else { A }`), the negated `A`; and the
    /// same under `interior_is_left`, the bit read through
    /// [`geom_brep::PolygonOrientation`], whose own `to_interior` and
    /// `interior_is_on` are the folded forms. The
    /// view has comments and string literals blanked and its whitespace
    /// collapsed, so a comment cannot hit and a rustfmt line break
    /// cannot hide an arm.
    fn hand_folds_of_sense(code: &str) -> Vec<String> {
        let view = code.split_whitespace().collect::<Vec<_>>().join(" ");
        let is_ident = |c: char| c.is_alphanumeric() || c == '_';
        let mut out = Vec::new();
        let mut from = 0;
        while let Some(at) = view[from..].find("} else {") {
            let close = from + at;
            from = close + "} else {".len();
            let Some(open) = view[..close].rfind('{') else {
                continue;
            };
            let a = view[open + 1..close].trim();
            let Some(end) = view[from..].find('}') else {
                continue;
            };
            let b = view[from..from + end].trim();
            if a.is_empty() || b.is_empty() || a.contains(';') || b.contains(';') {
                continue;
            }
            let negation = b == format!("-{a}") || a == format!("-{b}");
            if !negation {
                continue;
            }
            // The condition: from the nearest `if` back to the arm.
            let Some(if_at) = view[..open].rfind("if ") else {
                continue;
            };
            let cond = &view[if_at + 3..open];
            let conditioned_on_sense = cond
                .split(|c: char| !is_ident(c))
                .any(|word| word.contains("sense") || word == "interior_is_left");
            if conditioned_on_sense {
                out.push(a.trim_start_matches('-').to_string());
            }
        }
        out
    }

    /// **The tree-wide absence pin for the class D6 names**: a value
    /// negated by hand under a face's `sense` bit — a chart normal, an
    /// axis, a `±1` — in any file under `crates/*/src`. The type
    /// system retires the literal `sense_sign` accessor; it cannot see
    /// `if f.sense { *normal } else { -*normal }`, and `Face::sense`
    /// is `pub`, so this row is what covers the shape the compiler
    /// does not. Its expected hit set is the SANCTIONED scalar
    /// negations — the spelling D6 §0 prescribes for a genuinely
    /// signed scalar, which is textually the same shape — each named
    /// with what it negates, so a new hit is either a vector fold that
    /// belongs at a door or a scalar that is added here in the open
    /// with its reason. Each entry admits one fold of its key, so a
    /// second fold of a sanctioned name reds; an entry whose fold has
    /// gone is not a red: the claim is that no fold stands unnamed.
    ///
    /// Exempt: the constructor's own home (`geom-brep/src/enters.rs`),
    /// and every `#[cfg(test)]` or `#[cfg(any(test, …))]` item (a
    /// `test-support` feature beside `test`), whose rows and helpers spell a flip
    /// by hand on purpose and reach no material verdict a user sees.
    /// This file's doors are read like any other file's, so a fold in
    /// one of them is a hit.
    ///
    /// **What it cannot match**: a bit renamed at a boundary before it
    /// is folded (`side`, `inside`, `reversed` — the blend arms' `sided`
    /// is keyed on `side`); a fold spelled as a `copysign`, a multiply
    /// by a `±1` local minted elsewhere, a `match` on the bool, or an
    /// arm whose expression contains a `;` or a brace; a side compared
    /// with `interior_is_left` and not folded under an `if`; a fold in
    /// `crates/*/tests`, `demos/`, `tools/` or `benches/`, which the
    /// walk does not enter; a fold in a test module mounted from its own
    /// file (`#[cfg(test)] mod rows;`), which is read as production; a
    /// macro body. The walk is over the source
    /// tree at test time, so a crate outside `crates/` is not seen.
    #[test]
    fn no_source_file_folds_the_bit_by_hand() {
        let root = test_utils::source::repo_root(env!("CARGO_MANIFEST_DIR"));
        let exempt = ["crates/geom-brep/src/enters.rs"];
        // Each a genuinely signed SCALAR, negated at its point of use
        // as D6 spells it: a jet
        // curvature measured along the plus face's outward normal, the
        // sphere's radial flux term `R·Area` and a closed surface's
        // whole flux, a witness's implicit residual read as its height
        // above the face, an offset distance into the material.
        let sanctioned: Vec<(String, String)> = [
            ("crates/geom-brep/src/dihedral.rs", "kappa_rel"),
            // A closed surface's whole flux, three times the volume it
            // encloses, for a face whose chart image is empty.
            ("crates/geom-brep/src/props/curved.rs", "enclosed"),
            ("crates/geom-brep/src/props/curved.rs", "radial"),
            ("crates/topo/src/boolean/contact_verify.rs", "r"),
            ("crates/topo/src/shell.rs", "thickness"),
            // The loop rule's start: a test sheet's loop is walked from
            // the mirrored chart coordinate at sense `false`
            // (`chord_join::island_rows`), a chart coordinate, no normal.
            ("crates/topo/src/chord_join/island_rows.rs", "at"),
        ]
        .into_iter()
        .map(|(f, a)| (f.to_string(), a.to_string()))
        .collect();
        let mut hits = Vec::new();
        let mut walked = 0usize;
        for entry in std::fs::read_dir(root.join("crates")).expect("crates/ is readable") {
            let src = entry.expect("a readable entry").path().join("src");
            if !src.is_dir() {
                continue;
            }
            for path in test_utils::source::rust_sources(&src) {
                let rel = path
                    .strip_prefix(&root)
                    .expect("under the repository root")
                    .to_string_lossy()
                    .replace('\\', "/");
                if exempt.contains(&rel.as_str()) {
                    continue;
                }
                walked += 1;
                let text = std::fs::read_to_string(&path).expect("a readable source file");
                let mut code = test_utils::source::code_only(&text);
                // Blanked in place: the extents nest, so their offsets
                // must survive one another.
                for extent in test_utils::source::cfg_test_extents(&code) {
                    let blank = " ".repeat(extent.len());
                    code.replace_range(extent, &blank);
                }
                for negated in hand_folds_of_sense(&code) {
                    hits.push((rel.clone(), negated));
                }
            }
        }
        assert!(
            walked > 100,
            "the walk saw {walked} files — it is not reading crates/*/src"
        );
        // Each entry is a ceiling on its key's count: a second fold of a
        // sanctioned scalar in the same file is a new fold, and reds.
        let tally = |rows: &[(String, String)]| {
            let mut out = std::collections::BTreeMap::new();
            for row in rows {
                *out.entry(row.clone()).or_insert(0usize) += 1;
            }
            out
        };
        let admitted = tally(&sanctioned);
        let unnamed: Vec<_> = tally(&hits)
            .into_iter()
            .filter(|(key, n)| *n > admitted.get(key).copied().unwrap_or(0))
            .collect();
        assert!(
            unnamed.is_empty(),
            "hand folds under a face's sense bit that are not sanctioned scalars: \
             {unnamed:#?}\nA NORMAL folds through `OutwardNormal::from_chart` or a \
             `face_normal` door, and a genuinely signed scalar joins the list with what \
             it negates."
        );
    }

    /// The scanner's own reach, pinned so the row above cannot go
    /// green by matching nothing: the two shapes it exists for, in
    /// both orders and across a line break, and the two it must not
    /// read — a negation keyed on something other than the bit, and a
    /// pair that is not a negation.
    #[test]
    fn the_hand_fold_scanner_sees_both_shapes_and_nothing_else() {
        let seen = hand_folds_of_sense(
            "let n = if f.sense { *normal } else { -*normal };\n\
             let s = if sense_plus {\n    T::one()\n} else {\n    -T::one()\n};\n\
             let r = if !data.sense { -axis } else { axis };\n\
             let k = if inside { rim - s } else { -(rim - s) };\n\
             let m = if pose.sense { a } else { b };",
        );
        assert_eq!(seen, vec!["*normal", "T::one()", "axis"]);
    }

    /// **The torus arm is the tube's own normal, and it refuses on the
    /// axis.** At a point a general minor angle round the tube the
    /// outward normal is the offset from the point's foot on the core
    /// circle, over `r` — not the radial from the axis (a cylinder's
    /// answer) and not the offset from the centre (a sphere's), both of
    /// which this pose tells apart. Flipped by the sense bit like every
    /// other arm. A point ON the axis is the torus's one singular locus;
    /// no tube point is there, and the door must refuse rather than
    /// hand the pierce lane a direction of nothing.
    #[test]
    fn the_torus_arm_is_the_tube_normal_and_refuses_on_the_axis() {
        let (big_r, r, v) = (0.8, 0.5, 2.3_f64);
        let (mut body, face) = face_on(geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
        });
        let (sv, cv) = v.sin_cos();
        let p = Point3::new(big_r + r * cv, r * sv, 0.0);
        let tube = Vec3::new(cv, sv, 0.0);
        for sense in [true, false] {
            body.set_face_sense(face, sense).unwrap();
            let n = face_outward_normal_at(&body, face, p, band())
                .unwrap()
                .expect("the torus has an arm")
                .vec();
            let want = geom_brep::OutwardNormal::from_chart(tube, sense).vec();
            assert!(
                (n - want).norm() < 1e-12,
                "sense {sense}: {n:?} is not the tube normal {want:?}"
            );
        }
        assert!(
            face_outward_normal_at(&body, face, Point3::new(0.0, 0.2, 0.0), band()).is_err(),
            "a point on the torus axis has no normal and must refuse"
        );
    }

    /// **The on-chart certificate is metered at the tube radius, on a
    /// fat ring too.** A point just past the escalation width off a fat
    /// ring's tube (`R = 0.8`, `r = 0.5`) is definitely off the surface;
    /// levering its reading by the ring's tighter inner bend would shrink
    /// it by `(R − r)/r` into the band.
    #[test]
    fn a_fat_ring_meters_at_the_tube() {
        let torus = |big_r: f64, r: f64| geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(big_r, r, geom_core::Tol::witness()),
        };
        let (body, face) = face_on(torus(0.8, 0.5));
        // Off the tube by one and a half escalation widths: definite at
        // the tube's scale, in-band at the inner bend's (`0.3/0.5` of it).
        let delta = 1.5 * band().escalate();
        let off = Point3::new(0.8 - 0.5 - delta, 0.0, 0.0);
        assert!(matches!(
            face_outward_normal_at(&body, face, off, band()),
            Err(NormalAtError::OffSurface)
        ));
    }

    /// **A stale face reads `None`; a torn surface past a face that
    /// resolves panics**, at both doors, where it read as a face with no
    /// planar carrier.
    #[test]
    fn a_stale_face_reads_none_and_a_torn_surface_panics() {
        use crate::live::OPERATORS_KEEP_LINKS;
        use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};
        let mut body = crate::test_support_fixtures::geometric_cube::<f64>(Tol::witness()).body;
        let face = body.faces().next().map(|(k, _)| k).unwrap();
        let p = *body
            .get_point(
                body.get_vertex(body.vertices().next().unwrap().0)
                    .unwrap()
                    .point,
            )
            .unwrap();
        assert!(face_outward_normal(&body, face).is_some(), "a plane");
        let mut stale = body.clone();
        stale.faces.remove(face);
        assert!(face_outward_normal(&stale, face).is_none(), "a stale face");
        assert!(
            matches!(face_outward_normal_at(&stale, face, p, band()), Ok(None)),
            "a stale face"
        );
        let surface = body.get_face(face).unwrap().surface;
        body.surfaces.remove(surface);
        let named = format!(
            "{}'s surface names {}",
            crate::entity::EntityId::Face(face),
            crate::entity::GeomRef::Surface(surface)
        );
        let premise = [named.as_str(), ROW_FOUR, OPERATORS_KEEP_LINKS];
        assert_torn_op_panics("face_outward_normal", &mut body, &premise, |b| {
            face_outward_normal(b, face).is_some()
        });
        assert_torn_op_panics("face_outward_normal_at", &mut body, &premise, |b| {
            face_outward_normal_at(b, face, p, band()).map(|n| n.is_some())
        });
    }

    /// The quadratic bump `z = 1 + 0.4·u(1 − u)` over the unit square,
    /// `x = u`, `y = v`, on `ku` at degree `pu` with control columns at
    /// `xs` (heights `zs`): its chart normal at `u` is `(−z′(u), 0, 1)`
    /// normalized, `z′(u) = 0.4(1 − 2u)`.
    fn bump(ku: Vec<f64>, pu: usize, xs: &[f64], zs: &[f64]) -> geom::Surface<f64> {
        use geom_core::spline::KnotVector;
        let ku = KnotVector::clamped(ku, pu).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control: Vec<_> = xs
            .iter()
            .zip(zs)
            .flat_map(|(&x, &z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
            .collect();
        let n = control.len();
        geom::Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(ku, kv, control, vec![1.0; n]).unwrap(),
        ))
    }

    fn smooth_bump() -> geom::Surface<f64> {
        bump(
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            2,
            &[0.0, 0.5, 1.0],
            &[1.0, 1.2, 1.0],
        )
    }

    /// **A spline face's outward normal is its chart's at the placed
    /// chart point, in the face's sense.** At `(¼, ½)` on the bump the
    /// chart normal leans `(−0.2, 0, 1)`, not the `+z` of its corners'
    /// plane; the `false` face reads its negation. A point the chart point
    /// does not carry, `0.1` above it, is refused off the surface.
    #[test]
    fn a_spline_face_reads_its_chart_normal_at_the_placed_point_in_either_sense() {
        let (mut body, face) = face_on(smooth_bump());
        let uv = (0.25, 0.5);
        let p = Point3::new(0.25, 0.5, 1.0 + 0.4 * 0.25 * 0.75);
        let lean = Vec3::new(-0.2, 0.0, 1.0).normalize();
        for sense in [true, false] {
            body.set_face_sense(face, sense).unwrap();
            let n = super::spline_outward_normal_at(&body, face, uv, p, band())
                .expect("a spline face reads at its chart point")
                .vec();
            let want = if sense { lean } else { -lean };
            assert!(
                (n - want).norm() < 1e-12,
                "sense {sense}: {n:?}, want {want:?}"
            );
        }
        let off = p + Vec3::new(0.0, 0.0, 0.1);
        assert!(
            matches!(
                super::spline_outward_normal_at(&body, face, uv, off, band()),
                Err(super::SplineNormalError::At(NormalAtError::OffSurface))
            ),
            "a point off the chart point is refused"
        );
        assert!(
            matches!(face_outward_normal_at(&body, face, p, band()), Ok(None)),
            "the point door has no spline arm: it reads a chart point"
        );
    }

    /// **A reverted body's spline face reads its outward normal
    /// negated.** `Body::revert` leaves a spline face's chart as it is
    /// and flips the face's `sense`, so the reading at the same chart
    /// point is the original's negation: a door that read the chart's
    /// normal without the face's bit would read the two alike.
    #[test]
    fn a_reverted_spline_face_reads_its_outward_normal_negated() {
        let (body, face) = face_on(smooth_bump());
        let reverted = body.revert().unwrap();
        assert!(
            !reverted.get_face(face).unwrap().sense,
            "the reverted face is the sense-false one"
        );
        let uv = (0.25, 0.5);
        let p = Point3::new(0.25, 0.5, 1.0 + 0.4 * 0.25 * 0.75);
        let lean = Vec3::new(-0.2, 0.0, 1.0).normalize();
        for (b, want, what) in [(&body, lean, "as built"), (&reverted, -lean, "reverted")] {
            let n = super::spline_outward_normal_at(b, face, uv, p, band())
                .unwrap_or_else(|e| panic!("{what}: {e:?}"))
                .vec();
            assert!((n - want).norm() < 1e-12, "{what}: {n:?}, want {want:?}");
        }
    }

    /// **No caller hands the pierce door a reader**: what reads the
    /// chart point in [`super::spline_pierce_normal`] is the lane its
    /// holder holds, so its signature takes the holder
    /// (`Option<impl geom_brep::NurbsLaneOf<T>>`) and no callback, and
    /// the helper that does take one (`placed_normal`) has no
    /// visibility and is named in this file alone. A door that took the
    /// reading as a closure compiled at a dual with a chart point
    /// entered by `from_computed` (PR 8165's review, hosted run
    /// 47309529600). The door is crate-private, so a `compile_fail`
    /// doctest cannot name it and would fail for that reason alone
    /// (`E0603`); this row reads the signature. Its control is the
    /// reviewed signature itself, which the same reading reds on.
    #[test]
    fn no_caller_hands_the_pierce_door_a_reader() {
        // The signature of `fn name` in `code`, its parameter list.
        fn signature<'a>(code: &'a str, name: &str) -> &'a str {
            let at = code
                .find(&format!("fn {name}<"))
                .unwrap_or_else(|| panic!("no fn {name}"));
            let rest = &code[at..];
            &rest[..rest.find(" {\n").expect("a body")]
        }
        let takes_a_reader = |sig: &str| sig.contains("impl Fn") || sig.contains("dyn Fn");
        let own = test_utils::source::code_only(include_str!("face_normal.rs"));
        let sig = signature(&own, "spline_pierce_normal");
        assert!(
            sig.contains("lane: Option<impl geom_brep::NurbsLaneOf<T>>"),
            "the door takes the lane's holder: {sig}"
        );
        assert!(!takes_a_reader(sig), "the door takes a reader: {sig}");
        let reviewed = "fn spline_pierce_normal<T: Decide>(\n    body: &Body<T>,\n    \
                        read: impl FnOnce(&geom::NurbsSurface<T>, bool) -> u8,\n) -> u8 {\n";
        assert!(
            takes_a_reader(signature(reviewed, "spline_pierce_normal")),
            "the control: the reviewed signature is read as taking a reader"
        );
        let helper: Vec<&str> = own
            .lines()
            .filter(|l| l.contains("fn placed_normal"))
            .collect();
        assert_eq!(
            helper,
            ["fn placed_normal<S: Decide>("],
            "the helper that takes a reader has no visibility"
        );
        let home = crate::source_walk::src_root().join("face_normal.rs");
        let elsewhere: Vec<std::path::PathBuf> = crate::source_walk::crate_sources()
            .into_iter()
            .filter(|path| {
                path != &home
                    && test_utils::source::code_only(&std::fs::read_to_string(path).unwrap())
                        .split(|c: char| !(c.is_alphanumeric() || c == '_'))
                        .any(|word| word == "placed_normal")
            })
            .collect();
        assert!(
            elsewhere.is_empty(),
            "placed_normal is named in {elsewhere:?}"
        );
    }

    /// **At a dual a spline face's placed normal is the `f64` build's,
    /// bit for bit, and its refusals are the `f64` build's.** The dual
    /// body's chart, its vertex and the point each carry the tangent
    /// `1e3·(0.37 − x)·(0.9 + x)` on every number `x`; the door reads the
    /// chart's value view, so what comes back is bound as a `Vec3<f64>`.
    /// The point is read on the chart, off it and in the band's gap, in
    /// either sense. Red where a reading takes a number with its tangent
    /// folded in (it then moves by hundreds), or the value view is not
    /// the base build's bits. The lane's door at `f64` reads the same
    /// normal at the build's scalar.
    #[test]
    fn at_a_dual_a_placed_spline_normal_is_the_f64_builds() {
        use geom_core::{Dual64, lift::Stated};
        let seeded = |x: f64| Dual64::new(x, 1e3 * (0.37 - x) * (0.9 + x));
        let uv = (0.25, 0.5);
        let p = Point3::new(0.25, 0.5, 1.0 + 0.4 * 0.25 * 0.75);
        let (mut body, face) = face_on(smooth_bump());
        let mut dual = crate::body::Body::<Dual64>::new();
        let dual_face = dual.mvfs(Point3::origin().map(seeded), true).unwrap().face;
        dual.set_face_surface(
            dual_face,
            FaceSurface::New {
                surface: smooth_bump().map_scalar(Stated(seeded)),
                sense: true,
            },
        )
        .unwrap();
        let gap = (band().zero() * band().escalate()).sqrt();
        let mut read = std::collections::BTreeSet::new();
        for sense in [true, false] {
            body.set_face_sense(face, sense).unwrap();
            dual.set_face_sense(dual_face, sense).unwrap();
            for lift in [0.0, gap, 0.1] {
                let q = p + Vec3::new(0.0, 0.0, lift);
                let at_f64 =
                    super::spline_outward_normal_at(&body, face, uv, q, band()).map(|n| n.vec());
                let at_dual: Result<Vec3<f64>, _> =
                    super::spline_outward_normal_at(&dual, dual_face, uv, q.map(seeded), band())
                        .map(|n| n.vec());
                let bits = |n: Vec3<f64>| [n.x, n.y, n.z].map(f64::to_bits);
                assert_eq!(
                    format!("{:?}", at_f64.map(bits)),
                    format!("{:?}", at_dual.map(bits)),
                    "sense {sense}, lift {lift}"
                );
                read.insert(match at_f64 {
                    Ok(_) => "a normal",
                    Err(super::SplineNormalError::At(NormalAtError::Escalated { .. })) => "in band",
                    Err(_) => "refused",
                });
                let lane = <f64 as crate::props::AtRestPolicy>::nurbs_lane().unwrap();
                let through_the_lane =
                    super::spline_pierce_normal(Some(lane), &body, face, uv, q, band())
                        .map(|n| n.vec())
                        .map_err(|e| match e {
                            super::PierceNormalRefusal::Read(e) => e,
                            super::PierceNormalRefusal::NoLane => panic!("a lane was handed"),
                        });
                assert_eq!(
                    super::spline_pierce_normal(
                        None::<geom_brep::NurbsLane<f64>>,
                        &body,
                        face,
                        uv,
                        q,
                        band()
                    )
                    .map(|n| n.vec()),
                    Err(super::PierceNormalRefusal::NoLane),
                    "an empty holder reads nothing"
                );
                assert_eq!(
                    format!("{:?}", through_the_lane.map(bits)),
                    format!("{:?}", at_f64.map(bits)),
                    "sense {sense}, lift {lift}: the lane's door"
                );
            }
        }
        assert_eq!(
            read.into_iter().collect::<Vec<_>>(),
            ["a normal", "in band", "refused"],
            "the lifts read every way"
        );
    }

    /// **A chart point on a crease refuses by name, and one beside it
    /// reads.** The bump with a double knot at `u = ½` at degree 2 is C⁰
    /// there (`crease_runs`): each side has its own normal. The smooth
    /// bump's simple knot at `½` is no crease. (`crease_runs` reads the
    /// knots, not the geometry; this fold is a real one, a ridge.)
    #[test]
    fn a_spline_chart_point_on_a_crease_refuses_by_name() {
        let creased = bump(
            vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
            2,
            &[0.0, 0.25, 0.5, 0.75, 1.0],
            &[1.0, 1.1, 1.2, 1.1, 1.0],
        );
        let smooth = bump(
            vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0],
            2,
            &[0.0, 0.25, 0.75, 1.0],
            &[1.0, 1.1, 1.1, 1.0],
        );
        for (surface, crease) in [(creased, true), (smooth, false)] {
            let chart = surface.spline_chart().unwrap().clone();
            let (body, face) = face_on(surface);
            for u in [0.5, 0.4] {
                let p = chart.eval(u, 0.5);
                let got = super::spline_outward_normal_at(&body, face, (u, 0.5), p, band());
                if crease && u == 0.5 {
                    assert!(
                        matches!(
                            got,
                            Err(super::SplineNormalError::At(NormalAtError::SplineCrease {
                                reading: Ok(_),
                                ..
                            }))
                        ),
                        "on the crease: {got:?}"
                    );
                } else {
                    assert!(got.is_ok(), "crease {crease}, u {u}: {got:?}");
                }
            }
        }
    }

    /// **A chart point where `S_u × S_v` vanishes refuses by name.** The
    /// bilinear chart through `(0, 0), (0, 1), (1, 0), (½, ½)` at `z = 1`
    /// has Jacobian `1 − (u + v)/2`, zero at the corner `(1, 1)` alone:
    /// the face has no normal there, though it is a plane, and reads `+z`
    /// at its middle.
    #[test]
    fn a_spline_chart_point_at_a_degenerate_normal_refuses_by_name() {
        use geom_core::spline::KnotVector;
        let lin = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let chart = geom::NurbsSurface::new(
            lin(),
            lin(),
            vec![
                Point3::new(0.0, 0.0, 1.0),
                Point3::new(0.0, 1.0, 1.0),
                Point3::new(1.0, 0.0, 1.0),
                Point3::new(0.5, 0.5, 1.0),
            ],
            vec![1.0; 4],
        )
        .unwrap();
        let (body, face) = face_on(geom::Surface::Nurbs(std::sync::Arc::new(chart.clone())));
        let at = |uv: (f64, f64)| {
            super::spline_outward_normal_at(&body, face, uv, chart.eval(uv.0, uv.1), band())
        };
        let corner = at((1.0, 1.0));
        assert!(
            matches!(
                corner,
                Err(super::SplineNormalError::At(
                    NormalAtError::SplineIrregular { reading: Ok(_), .. }
                ))
            ),
            "at the degenerate corner: {corner:?}"
        );
        let n = at((0.25, 0.25)).unwrap().vec();
        assert!((n - Vec3::new(0.0, 0.0, 1.0)).norm() < 1e-12, "{n:?}");
    }

    /// **The spline door names each face it has no chart point to read
    /// on**: a key that no longer resolves, a carrier that is not a spline
    /// chart, a face with no surface yet.
    #[test]
    fn the_spline_door_names_a_stale_a_non_spline_and_a_pending_face() {
        use super::SplineNormalError;
        let p = Point3::new(0.0, 0.0, 1.0);
        let read = |body: &crate::body::Body<f64>, face| {
            super::spline_outward_normal_at(body, face, (0.5, 0.5), p, band())
        };
        let (plane, face) = face_on(geom::Surface::Plane {
            frame: geom::Frame::new(p, Vec3::new(0.0, 0.0, 1.0), Vec3::new(1.0, 0.0, 0.0)),
        });
        assert!(matches!(
            read(&plane, face),
            Err(SplineNormalError::NotSpline)
        ));
        let st = crate::fixtures::mvfs_state();
        let got = read(&st.body, st.face);
        assert!(
            matches!(got, Err(SplineNormalError::PlaceholderChart)),
            "{got:?}"
        );
        let (mut stale, face) = face_on(smooth_bump());
        stale.faces.remove(face);
        assert!(matches!(
            read(&stale, face),
            Err(SplineNormalError::StaleFace)
        ));
    }
}
