//! The confirm lane for a **point touch** (C3): two cells whose
//! interiors meet at isolated points without crossing — an edge's span
//! touching a face's carrier, a plane on a sphere or a spheroid, two
//! spheres.
//!
//! An edge against a face is read through the curve × face crossing
//! reading ([`geom_brep::curve_face::cross()`]), every pair its table has
//! built: the record is confirmed where the pose is a nondegenerate
//! touch (`Tangent`, its relative curvature definitely positive) strictly
//! inside the edge's span, and the touch point strictly inside both
//! cells. A touch that an end of the span owns by the end rule (C5) is not
//! inside it, however far along the span it lies. An edge that ends a
//! line touch is read off that line instead ([`edge_on_tangent_line`]):
//! its point is where it meets the line, and its relative curvature
//! against the face is read there. A face pair is found on the closed-form lane of the two
//! carriers, and confirmed there when three readings hold: the relative
//! curvature `κ_rel` of the two carriers across the point is definitely
//! positive (their second-order separation, levered by the curved
//! carrier's radius), the carriers coincide at it within ε, and the
//! point is strictly inside both cells. Carriers that coincide nowhere,
//! or cross, read stale. A face pair outside these lanes is not this
//! lane's ([`face_face`] answers `None`). Whether the solids cross at the
//! point is the touch analysis's reading of the faces around it, not
//! this record's.
//!
//! A spline wall on a plane has no closed form: its point is the
//! certificate's ([`WallOnPlane`]), whose reading of the bend stands for
//! `κ_rel`'s, and which says how far about the point the two stay near one
//! another; the record is confirmed where both cells hold all of that.
//!
//! The closed forms here are touch points, not the crossing sections
//! `boolean::section_cert` derives for the same carrier pairs (a
//! sample of the section circle, its touch a band fallback) nor the
//! ray roots `solid_contain` reads: neither answers the point
//! where the carriers come nearest.

use geom_core::{Band, Decide, Margin, Point3, Real, Sign, UnitVec3, Vec3};

use super::curved::{self, decided_as};
use super::{CensusUnsupportedCause, FaceContainment, PairFindings, TakesUndecided};
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};

geom_core::decisions! {
    /// Whether two curved faces touch at a point.
    pub enum PointTouchRead {
        /// The two part at second order.
        Kappa,
        /// An edge parts from the face at second order, where it meets
        /// the line its own face and that one are tangent along.
        KappaOnLine,
        /// The two are at one point.
        Gap,
        /// The point stands off the sphere's centre.
        Centre,
        /// Two spheres' radii differ.
        Radii,
    }
}

/// A face carrier these lanes read.
#[derive(Clone, Copy)]
pub(crate) enum Surface<T: Real> {
    Plane {
        origin: Point3<T>,
        normal: Vec3<T>,
    },
    Sphere {
        center: Point3<T>,
        radius: T,
        /// The sphere's curvature arm, read off the face's carrier.
        arm: geom_core::Lever<T>,
    },
    Spheroid(Spheroid<T>),
}

/// A spheroid as these lanes read it, against a plane alone.
#[derive(Clone, Copy)]
pub(crate) struct Spheroid<T: Real> {
    pub(crate) center: Point3<T>,
    axis: Vec3<T>,
    radii: geom::SpheroidRadii<T>,
    /// The curvature arm of its image sphere ([`geom::ToSphere`]).
    pub(crate) arm: geom_core::Lever<T>,
}

/// What a point-touch reading answers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Read {
    /// The two cells' interiors meet at the touch point.
    Met,
    /// They do not: apart, crossing, or the point outside a cell.
    Stale,
    /// A decision escalated or the lane refused (pushed).
    Pushed,
    /// The edge lies along the face's carrier: no point touch, and the
    /// caller's to read along the edge.
    Lies,
}

/// Where two carriers touch, on their closed-form lane.
enum Touch<T: Real> {
    At(Point3<T>),
    /// The carriers coincide nowhere, or cross.
    Apart,
}

fn surface<T: Real>(body: &Body<T>, f: FaceKey) -> Option<Surface<T>> {
    Surface::of(body.face(f)?.surface().ok()?)
}

impl<T: Real> Surface<T> {
    /// `carrier` as these lanes read it; none for any other kind.
    pub(crate) fn of(carrier: &geom::Surface<T>) -> Option<Self> {
        match *carrier {
            geom::Surface::Plane { frame, .. } => {
                let (origin, normal) = (frame.origin(), frame.axis());
                Some(Surface::Plane { origin, normal })
            }
            geom::Surface::Sphere { frame, radius, .. } => {
                let center = frame.origin();
                Some(Surface::Sphere {
                    center,
                    radius: radius.get(),
                    arm: geom_brep::uniform_curvature_arm(carrier),
                })
            }
            geom::Surface::Spheroid { frame, radii } => Some(Surface::Spheroid(Spheroid {
                center: frame.origin(),
                axis: frame.axis(),
                radii,
                arm: geom_brep::uniform_curvature_arm(&geom::ToSphere::of(frame, radii).sphere()),
            })),
            _ => None,
        }
    }
}

/// What a [`Toward`]'s ball is.
#[derive(Clone, Copy)]
enum Ball<T: Real> {
    /// A sphere of this radius.
    Sphere(T),
    /// A spheroid about this unit axis.
    Spheroid {
        axis: Vec3<T>,
        radii: geom::SpheroidRadii<T>,
    },
}

/// **A sphere or a spheroid about `c` and the point `foot` of a plane
/// nearest `c`**: the one closed form of that touch, read by the confirm
/// lane here and by the boolean's point-touch door
/// (`boolean/point_touch.rs`).
///
/// A spheroid reaches `h = √(a²·n⊥² + c²·n∥²)` from its centre along a unit
/// `n`, its support function, and touches the plane square to `n` there at
/// `c + (a²·n⊥ + c²·n∥)/h`. So `d − h` is how far it stands off the
/// plane, exactly.
#[derive(Clone, Copy)]
pub(crate) struct Toward<T: Real> {
    c: Point3<T>,
    ball: Ball<T>,
    w: Vec3<T>,
    /// The centre's distance from `foot`.
    pub(crate) d: T,
}

impl<T: Real> Toward<T> {
    pub(crate) fn of(c: Point3<T>, r: T, foot: Point3<T>) -> Self {
        Self::ball(c, Ball::Sphere(r), foot)
    }

    pub(crate) fn of_spheroid(of: &Spheroid<T>, foot: Point3<T>) -> Self {
        let &Spheroid {
            center,
            axis,
            radii,
            ..
        } = of;
        Self::ball(center, Ball::Spheroid { axis, radii }, foot)
    }

    fn ball(c: Point3<T>, ball: Ball<T>, foot: Point3<T>) -> Self {
        let w = foot - c;
        Self {
            c,
            ball,
            w,
            d: w.norm(),
        }
    }

    /// `c → foot` with its part across a spheroid's axis scaled by `a` and
    /// its part along it by `c`, `times` over.
    fn stretched(&self, axis: Vec3<T>, radii: geom::SpheroidRadii<T>, times: i32) -> Vec3<T> {
        let up = self.w.dot(axis);
        (self.w - axis * up) * radii.equatorial_radius().powi(times)
            + axis * (up * radii.polar_radius().powi(times))
    }

    /// How far the ball reaches from its centre toward `foot`, read once
    /// `d` is decided positive.
    pub(crate) fn reach(&self) -> T {
        match self.ball {
            Ball::Sphere(r) => r,
            Ball::Spheroid { axis, radii } => self.stretched(axis, radii, 1).norm() / self.d,
        }
    }

    /// How far the carrier stands off the ball: zero where they touch,
    /// read once `d` is decided positive.
    pub(crate) fn gap(&self) -> T {
        self.d - self.reach()
    }

    /// The ball's point farthest toward `foot`, read once `d` is decided
    /// positive.
    pub(crate) fn at(&self) -> Point3<T> {
        match self.ball {
            Ball::Sphere(r) => self.c + self.w * (r / self.d),
            Ball::Spheroid { axis, radii } => {
                self.c + self.stretched(axis, radii, 2) / (self.d * self.reach())
            }
        }
    }

    /// `κ_rel` across the touch: a sphere's, and for a spheroid its image
    /// sphere's ([`geom::ToSphere`]), levered by that sphere's arm. The map
    /// takes a tangent plane to a tangent plane and draws points together,
    /// so the spheroid leaves its plane by no less than the image leaves
    /// its own.
    pub(crate) fn kappa(&self) -> T {
        T::one()
            / match self.ball {
                Ball::Sphere(r) => r,
                Ball::Spheroid { radii, .. } => radii.least(),
            }
    }

    /// **How wide the ball's cap is on the plane it touches**: `(r, lean)`,
    /// where the points of the ball under a height `m` over the plane stand
    /// within `√(2rm) + lean·m` of the touch, along the plane.
    ///
    /// The plane at the height `m` cuts a spheroid in an ellipse similar to
    /// its section through the centre, `√(2m/h − (m/h)²)` the size, whose
    /// semi-axes are `a` and `ac/h`; and the ellipses' centres run along the
    /// line from the touch to the spheroid's centre, which leans off the
    /// plane's normal by `e` over the height `h`. So `r = max(a, ac/h)²/h`,
    /// the greatest radius of curvature at the touch, and `lean = e/h`. A
    /// sphere leans none.
    pub(crate) fn cap(&self) -> (T, Option<T>) {
        match self.ball {
            Ball::Sphere(r) => (r, None),
            Ball::Spheroid { radii, .. } => {
                let (a, h) = (radii.equatorial_radius(), self.reach());
                let widest = a.max(a * radii.polar_radius() / h);
                let off = (self.at() - self.c) - self.w * (h / self.d);
                (widest.powi(2) / h, Some(off.norm() / h))
            }
        }
    }
}

/// **Two spheres outside one another**: the one closed form of that
/// touch, as [`Toward`] is a sphere's against a plane.
#[derive(Clone, Copy)]
pub(crate) struct Outside<T: Real> {
    c1: Point3<T>,
    r1: T,
    r2: T,
    u: Vec3<T>,
    /// The centres' distance.
    pub(crate) dist: T,
}

impl<T: Real> Outside<T> {
    pub(crate) fn of((c1, r1): (Point3<T>, T), (c2, r2): (Point3<T>, T)) -> Self {
        let (u, dist) = (c2 - c1).direction_and_length();
        Self {
            c1,
            r1,
            r2,
            u,
            dist,
        }
    }

    /// How far the spheres stand apart: zero where they touch.
    pub(crate) fn gap(&self) -> T {
        self.dist - (self.r1 + self.r2)
    }

    /// The first sphere's point toward the second.
    pub(crate) fn at(&self) -> Point3<T> {
        self.c1 + self.u * self.r1
    }

    /// `κ_rel` across the touch.
    pub(crate) fn kappa(&self) -> T {
        T::one() / self.r1 + T::one() / self.r2
    }
}

/// The point of the plane `(origin, normal)` nearest `center`.
pub(crate) fn plane_foot<T: Real>(
    origin: Point3<T>,
    normal: Vec3<T>,
    center: Point3<T>,
) -> Point3<T> {
    center - normal * geom::plane_offset(origin, normal, center)
}

/// **A convex spline wall and a plane it stands outside of**, touching at
/// one point: the certificate's touch
/// ([`geom_brep::wall_touch::wall_touch`]) read at `T`, by the confirm lane here
/// and by the boolean's point-touch door. That the wall comes near the
/// plane once, on the plane's outward side, and bends away from it there
/// is the certificate's; whether the two meet there is
/// [`Self::gap`]'s sign, the reader's to decide.
#[derive(Clone, Copy)]
pub(crate) struct WallOnPlane<T: Real> {
    at: Point3<T>,
    gap: T,
    arc: f64,
}

impl<T: geom_brep::ScalarLanes> WallOnPlane<T> {
    /// The touch of two faces' carriers with their senses, in either
    /// order; none for any other pair, and none where the certificate
    /// reads none.
    pub(crate) fn of(
        x: (&geom::Surface<T>, bool),
        y: (&geom::Surface<T>, bool),
        band: Band,
    ) -> Option<Self> {
        let ((wall, wall_sense), (plane, plane_sense)) = match (x.0, y.0) {
            (geom::Surface::Nurbs(_), geom::Surface::Plane { .. }) => (x, y),
            (geom::Surface::Plane { .. }, geom::Surface::Nurbs(_)) => (y, x),
            _ => return None,
        };
        let (geom::Surface::Nurbs(net), geom::Surface::Plane { frame, .. }) = (wall, plane) else {
            unreachable!("a wall and a plane were matched above")
        };
        // A plane face of sense false has its material on the stored
        // normal's side.
        let (origin, axis) = (frame.origin(), frame.axis());
        let outward = if plane_sense { axis } else { -axis };
        let (values, on) = (wall.value_view(), plane.value_view());
        let (chart, geom::Surface::Plane { frame: seen, .. }) = (values.spline_chart()?, &*on)
        else {
            unreachable!("a plane's value view is a plane")
        };
        let facing = if plane_sense {
            seen.axis()
        } else {
            -seen.axis()
        };
        let touch = T::wall_touch((chart, wall_sense), seen.origin(), facing, band)?;
        let at = geom_brep::wall_touch::wall_point(net, touch.at);
        Some(Self {
            at,
            gap: geom::plane_offset(origin, outward, at),
            arc: touch.arc,
        })
    }

    /// The wall's height over the plane where it stands lowest: zero
    /// where they touch.
    pub(crate) fn gap(&self) -> T {
        self.gap
    }

    /// The wall's lowest point.
    pub(crate) fn at(&self) -> Point3<T> {
        self.at
    }

    /// How far from the point the two stand near one another
    /// ([`geom_brep::wall_touch::WallTouch::arc`]).
    pub(crate) fn arc(&self) -> f64 {
        self.arc
    }
}

/// **The band a touch's point is placed on**, whose definite `In` stands
/// the point at least `near` from the face's boundary, `near` being how
/// far from it the two carriers stay near one another; none for a length
/// the band cannot hold.
pub(crate) fn clearance(near: f64, band: Band) -> Option<Band> {
    Band::new(near * (band.zero() / band.escalate()), near).ok()
}

/// `κ_rel` at a candidate touch: definitely positive, `Some(true)`, the
/// carriers part to second order about it; definitely negative,
/// `Some(false)`, they cross there. In the band, `None`, pushed: the
/// degenerate residue, which escalates (`[topology.tiers]`'s classes),
/// since a touch the sagitta cannot tell from a crossing is neither.
fn separates<T: Decide>(
    read: PointTouchRead,
    kappa: T,
    arm: geom_core::Lever<T>,
    band: Band,
    errors: &mut impl TakesUndecided,
) -> Option<bool> {
    match geom_core::k_stats::decide_nonzero(read, Margin::sagitta(kappa, arm), band) {
        Ok(sign) => Some(sign == geom_core::NonzeroSign::Positive),
        Err(cause) => {
            errors.undecided(cause.erased());
            None
        }
    }
}

/// [`separates`] read on a candidate: a touch point keeps its place where
/// the carriers part about it, and reads apart where they cross.
fn nondegenerate<T: Decide>(
    touch: Touch<T>,
    kappa: T,
    arm: geom_core::Lever<T>,
    band: Band,
    errors: &mut impl TakesUndecided,
) -> Option<Touch<T>> {
    match touch {
        Touch::At(_) if !separates(PointTouchRead::Kappa, kappa, arm, band, errors)? => {
            Some(Touch::Apart)
        }
        touch => Some(touch),
    }
}

/// The candidate point `at`, met where `gap − reach` reads zero: `gap`
/// how far one carrier's nearest feature stands from the other, `reach`
/// how far the other carrier comes toward it.
fn coincident<T: Decide>(
    gap: T,
    reach: T,
    at: Point3<T>,
    band: Band,
    errors: &mut impl TakesUndecided,
) -> Option<Touch<T>> {
    Some(
        match decided_as(PointTouchRead::Gap, Margin::of(gap - reach), band, errors)? {
            Sign::Zero => Touch::At(at),
            _ => Touch::Apart,
        },
    )
}

/// A sphere or a spheroid against a plane, `toward` it from the centre
/// and `arm` the lever of [`Toward::kappa`].
fn on_plane<T: Decide>(
    toward: Toward<T>,
    arm: geom_core::Lever<T>,
    band: Band,
    errors: &mut impl TakesUndecided,
) -> Option<Touch<T>> {
    // The touch point is on the ball toward `foot`, so a foot at
    // the centre (the carrier through it) crosses.
    if decided_as(PointTouchRead::Centre, Margin::of(toward.d), band, errors)? != Sign::Positive {
        return Some(Touch::Apart);
    }
    let touch = coincident(toward.d, toward.reach(), toward.at(), band, errors)?;
    nondegenerate(touch, toward.kappa(), arm, band, errors)
}

/// Two spheres: outside each other at `|c₂ − c₁| = r₁ + r₂`
/// (`κ_rel = 1/r₁ + 1/r₂`), or one inside the other at
/// `|c₂ − c₁| = |r₁ − r₂|` (`κ_rel = 1/r_small − 1/r_big`).
fn sphere_sphere<T: Decide>(
    (c1, r1, arm1): (Point3<T>, T, geom_core::Lever<T>),
    (c2, r2, arm2): (Point3<T>, T, geom_core::Lever<T>),
    band: Band,
    errors: &mut impl TakesUndecided,
) -> Option<Touch<T>> {
    let outside = Outside::of((c1, r1), (c2, r2));
    let (u, dist) = (outside.u, outside.dist);
    if decided_as(PointTouchRead::Centre, Margin::of(dist), band, errors)? != Sign::Positive {
        return Some(Touch::Apart);
    }
    let small = r1.min(r2);
    match decided_as(PointTouchRead::Gap, Margin::of(outside.gap()), band, errors)? {
        Sign::Zero => {
            return nondegenerate(
                Touch::At(outside.at()),
                outside.kappa(),
                arm1.min(arm2),
                band,
                errors,
            );
        }
        Sign::Positive => return Some(Touch::Apart),
        Sign::Negative => {}
    }
    let big = r1.max(r2);
    // The point is on the big sphere away from the small one's centre.
    let (cb, out) = match decided_as(PointTouchRead::Radii, Margin::of(r1 - r2), band, errors)? {
        Sign::Positive => (c1, u),
        Sign::Negative => (c2, -u),
        Sign::Zero => return Some(Touch::Apart),
    };
    let touch = coincident(dist, big - small, cb + out * big, band, errors)?;
    nondegenerate(
        touch,
        T::one() / small - T::one() / big,
        arm1.min(arm2),
        band,
        errors,
    )
}

/// **Why the curve × face reading handed back no touch and no margin**,
/// as a gate takes it. An arm the table has not built, and a spline
/// arm with no closed pose, are kinds the reading does not cover:
/// nothing was read ([`crate::contact::ContactReach::NoLane`]). A meter
/// that refused, a torus outside its convention, a method that did not
/// run to an answer, the within-band reader's kernel limit and a kernel
/// fault are a reading that ran, or was
/// handed what it could not read, and did not decide
/// ([`crate::contact::ContactReach::Unread`]); so is a refusal with no
/// window to say why.
fn unread_point_touch(
    why: Option<geom_brep::curve_face::CrossWhy>,
) -> (&'static str, crate::contact::ContactReach) {
    use crate::contact::ContactReach;
    use geom_brep::curve_face::{CrossWhy, PoseRefusal};
    match why {
        Some(CrossWhy::Pose(PoseRefusal::Unbuilt(_))) => (
            "an edge–face point touch of a pair the curve × face reading has no arm for (an \
             unbuilt pair, or a spline arm with no closed pose)",
            ContactReach::NoLane,
        ),
        Some(
            CrossWhy::Pose(
                PoseRefusal::Meter { .. }
                | PoseRefusal::Fault(_)
                | PoseRefusal::InBand { .. }
                | PoseRefusal::KernelLimit(_),
            )
            | CrossWhy::Method { .. }
            | CrossWhy::End { .. },
        )
        | None => (
            "an edge–face point touch the curve × face reading ran on and did not read: a \
             meter that refused, a torus outside its convention, a kernel limit, or a method \
             that reached no answer",
            ContactReach::Unread,
        ),
    }
}

fn refused(what: &'static str, reach: crate::contact::ContactReach) -> CensusUnsupportedCause {
    CensusUnsupportedCause::ContactLane(crate::contact::ContactRefusal::NotCertifiable {
        what,
        reach,
    })
}

/// Whether `face` holds `p`, a touch point on its carrier, strictly
/// inside it. The touch is the closed form of a point of both carriers
/// (a plane's foot, or a sphere's point the touch's own reading decided
/// on it, [`on_plane`], [`sphere_sphere`]), on each to within the band
/// ([`super::placed`]).
fn in_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    p: Point3<T>,
    band: Band,
    errors: &mut PairFindings,
) -> Option<bool> {
    match super::placed(body, face, p, band, errors)? {
        Some(at) => Some(at == FaceContainment::In),
        None => {
            errors.unread(
                EntityId::Face(face),
                refused(
                    "a point-touch record on a face whose trim the containment door does not read",
                    super::TRIM_OUTSIDE_THE_CONTAINMENT_DOOR,
                ),
            );
            None
        }
    }
}

fn read<T: Real>(
    touch: Option<Touch<T>>,
    inside: impl FnOnce(Point3<T>, &mut PairFindings) -> Option<bool>,
    errors: &mut PairFindings,
) -> Read {
    match touch {
        None => Read::Pushed,
        Some(Touch::Apart) => Read::Stale,
        Some(Touch::At(p)) => match inside(p, errors) {
            Some(true) => Read::Met,
            Some(false) => Read::Stale,
            None => Read::Pushed,
        },
    }
}

/// **One edge–face record read as a point touch**, through the curve ×
/// face crossing reading of the edge's span against the face's carrier
/// (module docs): a nondegenerate touch strictly inside the span is the
/// candidate, checked inside both cells; apart, crossings only, or a
/// touch that an end of the span owns is stale; a span lying on the
/// carrier is the caller's to read along it ([`Read::Lies`]); one through a cone's
/// apex, and a window, refuse typed.
pub(super) fn edge_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    edge: EdgeKey,
    face: FaceKey,
    band: Band,
    errors: &mut PairFindings,
) -> Read {
    use geom_brep::curve_face::{CrossWhy, OnSpan, Pose, PoseRefusal, cross};
    use geom_brep::curve_pair::MeetKind;
    let cell = EntityId::Edge(edge);
    let span = match curved::span_of(body, edge, band) {
        Ok(span) => span,
        Err(why) => {
            why.report(errors);
            return Read::Pushed;
        }
    };
    let Some(surface) = body.face(face).and_then(|f| f.surface().ok().cloned()) else {
        errors.unread(
            EntityId::Face(face),
            refused(
                "a point-touch record on a face with no surface",
                crate::contact::ContactReach::Unread,
            ),
        );
        return Read::Pushed;
    };
    let touch = match cross(&span.span(), &surface, band) {
        Ok(found) => match found.pose {
            Pose::Tangent(_) => match found.meetings.first().map(|m| (m.on_span, &m.place)) {
                // The pose's touch is a closed form: solved. A proposal
                // here is a kernel fault, never a miss.
                Some((OnSpan::Inside, place)) => {
                    let Some((_, point)) = place.solved() else {
                        unreachable!(
                            "the census was handed a Tangent pose's touch as a searched \
                             crossing: the pose places its touch in closed form"
                        );
                    };
                    Touch::At(point)
                }
                // An end's, by its chord or by a run on the surface (C5's
                // end rule): the vertex's, or, where the run passes over
                // the face's boundary, that boundary's.
                Some((OnSpan::End(_) | OnSpan::Joined { .. }, _)) | None => Touch::Apart,
            },
            Pose::Apart | Pose::Isolated(_) => Touch::Apart,
            Pose::Lies(_) => return Read::Lies,
            Pose::Through(_) => {
                errors.unread(
                    cell,
                    refused(
                        "an edge through a cone face's apex: a point the cone has no tangent \
                         plane at, read by the apex vertex's records",
                        crate::contact::ContactReach::Unread,
                    ),
                );
                return Read::Pushed;
            }
        },
        Err(refusal) => {
            let leading = refusal.leading();
            if let Some(what) = leading.why.fault() {
                unreachable!("the curve × face reading faulted: {what}")
            }
            let cause = match leading.why {
                CrossWhy::Pose(PoseRefusal::InBand { diag, .. }) => Some(diag.reading()),
                CrossWhy::Method { fault, .. } => match fault.kind() {
                    MeetKind::Escalated(diag) | MeetKind::Touch(diag) => Some(diag),
                    MeetKind::Unread(_) | MeetKind::Fault { .. } => None,
                },
                CrossWhy::End { diag, .. } => Some(diag),
                CrossWhy::Pose(_) => None,
            };
            match cause {
                Some(cause) => errors.undecided(cause),
                None => {
                    let (what, reach) = unread_point_touch(Some(leading.why));
                    errors.unread(cell, refused(what, reach));
                }
            }
            return Read::Pushed;
        }
    };
    read(
        Some(touch),
        |p, errors| {
            super::in_both(
                |errors| {
                    curved::on_curved_interior(body, edge, p, band)
                        .map_err(|why| why.report(errors))
                        .ok()
                },
                |errors| in_face(body, face, p, band, errors),
                errors,
            )
        },
        errors,
    )
}

/// **The end vertex that owns the touch of `edge` and `face`'s carrier**
/// (C5's end rule): the end the crossing reading puts the pose's one touch
/// at, by its chord or by a run on the surface. `None` where the touch is
/// strictly inside the edge, or the two do not touch, or the reading
/// refuses. The run is read on the carrier, with no reading of the face's
/// trim: which cell of `face` holds the end is the caller's to ask.
pub(super) fn touch_end<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    edge: EdgeKey,
    face: FaceKey,
    band: Band,
) -> Option<VertexKey> {
    use geom_brep::curve_face::{Pose, cross};
    use geom_brep::curve_pair::SpanEnd;
    let span = curved::edge_span(body, edge, band)?;
    let surface = body.face(face)?.surface().ok()?;
    let found = cross(&span.span(), surface, band).ok()?;
    let Pose::Tangent(_) = found.pose else {
        return None;
    };
    let (start, stop) = crate::query::edge_ends(body, edge);
    found.meetings.first()?.on_span.end().map(|end| match end {
        SpanEnd::Start => start,
        SpanEnd::Stop => stop,
    })
}

/// **One edge–face record read off a tangency decision** (C7): `wall`, a
/// face `edge` bounds, and `face` are tangent along a line, so their
/// carriers meet on that line alone, each in one closed side of the other,
/// and `edge` meets `face`'s carrier exactly where it meets the line. The
/// line is the one the two carriers derive on this body
/// ([`crate::tangent_line::at_rest`]), and the edge's meetings with
/// it are the crossing layer's reading
/// ([`crate::tangent_line::span_on_locus`]).
///
/// Met where a meeting strictly inside the edge is strictly inside `face`,
/// and the edge leaves `face`'s carrier there with a relative curvature
/// clear of zero ([`leaves`]), in band otherwise. Stale where `face`'s
/// trim leaves out every such meeting, and where the edge meets the line
/// at its ends alone: the touch there is its end vertex's. The line is
/// read where the two faces share no stretch of it too: two pieces of a
/// cut touch may not, and the trim answers for them.
///
/// **Over a box the face is asked of every place a member's own meeting can
/// be** ([`geom_brep::curve_pair::own_meeting`]), and not of the one point
/// the reader found: nothing here decides `face`'s boundary clear of the
/// line, and where the boundary crosses the line among those places some
/// members meet inside `face` and others past it. The reading is then in
/// band. No other pass says so: the edge meets that boundary, and the two
/// faces' record answers for it.
///
/// `None` where this reading says nothing: the two derive no tangent
/// line, or the edge does not meet it, runs along it, or does not read
/// against it. An edge that passes the line within the
/// band's strip about it is among these, and is not met here.
pub(super) fn edge_on_tangent_line<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    edge: EdgeKey,
    (wall, face): (FaceKey, FaceKey),
    band: Band,
    errors: &mut PairFindings,
) -> Option<Read> {
    use crate::tangent_line::{LocusMeetings, span_on_locus, window};
    use geom_brep::curve_pair::{Span, own_meeting};
    let line = crate::tangent_line::at_rest(body, [wall, face], band)?;
    let surface = body.face(face)?.surface().ok()?;
    let span = curved::edge_span(body, edge, band)?;
    let reach = window(&line, body, body.proven_edge(edge));
    let met = span_on_locus(&span.span(), (&line, reach), band).unwrap_or_else(|fault| {
        super::census_fault(
            format_args!("{edge:?} against the line {wall:?} and {face:?} are tangent along"),
            fault.what,
        )
    });
    let LocusMeetings::Points { inside, ends } = met else {
        return None;
    };
    let mut unread = errors.again();
    let spans = (&span.span(), &Span::new(&line, reach?));
    let reads: Vec<_> = inside
        .into_iter()
        .map(|(_, m)| {
            let at = match own_meeting(spans, &m, band) {
                Ok(at) => at,
                Err(open) => {
                    unread.undecided(open);
                    return None;
                }
            };
            match in_face(body, face, at.1, band, &mut unread) {
                Some(true) => leaves(&span, at, surface, band, &mut unread),
                read => read,
            }
        })
        .collect();
    if reads.is_empty() {
        return (!ends.is_empty()).then_some(Read::Stale);
    }
    if reads.contains(&Some(true)) {
        return Some(Read::Met);
    }
    if reads.contains(&None) {
        errors.extend(unread);
        return Some(Read::Pushed);
    }
    Some(Read::Stale)
}

/// Whether the edge of `span` leaves `surface` about its meeting at `t`,
/// `p`: its `κ_rel` against it ([`geom_brep::curve_touch_kappa`]) clear of
/// zero, levered by the edge's own extent from below, no longer than
/// either's radius of curvature there. The edge lies in the closed side
/// of `surface` that its own face's carrier does, so only the size is
/// read. In the band, `None`, pushed: an edge that runs along the line at
/// the meeting, or crosses it so nearly along it that it never leaves the
/// band.
fn leaves<T: geom_brep::ScalarLanes>(
    span: &curved::EdgeSpan<T>,
    (t, p): (T, Point3<T>),
    surface: &geom::Surface<T>,
    band: Band,
    errors: &mut impl TakesUndecided,
) -> Option<bool> {
    let carrier = span.carrier();
    let (t0, t1) = span.span().params();
    let extent = geom_brep::edge_extent_inf(carrier, t0, t1);
    let arm = geom_brep::within_carrier_bend(extent, carrier, t)
        .min(geom_brep::curvature_lever_arm(surface, p));
    let kappa = geom_brep::curve_touch_kappa(surface, carrier, t).abs();
    separates(PointTouchRead::KappaOnLine, kappa, arm, band, errors)
}

/// **A curved edge lying on a face's carrier, read in the carrier for a
/// gap**: the edge is connected and lies on the surface the face is a
/// region of, so where it is apart from every edge of the face's boundary
/// it lies wholly inside the face or wholly outside it, and one point of
/// it placed `Out` puts it outside: the record is stale, and a placement
/// that escalates refuses. Anywhere else
/// the edge may lie in the face, a curve touch, which is certified by the
/// jet schedule along the edge (`[topology.tiers]`), and the census has
/// no such lane along a curved edge: nothing is read of the touch
/// ([`crate::contact::ContactReach::NoLane`]).
pub(super) fn lies_in_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    edge: EdgeKey,
    face: FaceKey,
    band: Band,
    errors: &mut PairFindings,
) -> Read {
    use crate::separating::{Item, apart, face_axes, world_axes};
    let mut axes = face_axes([(body, face)], band);
    axes.extend(world_axes());
    let boundary: Vec<EdgeKey> = body
        .proven_face(face)
        .boundary()
        .filter_map(|member| match member {
            crate::live::BoundaryMember::Edge { edge, .. } => Some(edge.key()),
            crate::live::BoundaryMember::Isolated { .. } => None,
        })
        .collect();
    let clear = boundary.iter().all(|&bound| {
        apart(
            (body, Item::Edge(edge)),
            (body, Item::Edge(bound)),
            &axes,
            crate::boxes::sweep_pad(band),
            band,
        )
    });
    if clear {
        let he = crate::live::proven(&body.edges, edge, EntityId::Edge).he_plus;
        let p = crate::cover::edge_end_point(body, edge, he, "he_plus");
        match super::placed(body, face, p, band, errors) {
            Some(Some(FaceContainment::Out)) => return Read::Stale,
            // The placement escalated or refused, and pushed why: read and
            // left undecided, which refuses.
            None => return Read::Pushed,
            Some(_) => {}
        }
    }
    errors.unread(
        EntityId::Edge(edge),
        refused(
            "a curved edge lying on a face's carrier, not read outside the face: the census \
             builds no curve-touch lane along a curved edge's carrier",
            crate::contact::ContactReach::NoLane,
        ),
    );
    Read::Pushed
}

/// A record of a curved `edge` in `face`, read as the confirm reads one
/// ([`edge_face`], then [`lies_in_face`]) for a row outside the census:
/// whether it read stale, and what the reading pushed.
#[cfg(test)]
pub(crate) fn edge_face_reads_stale<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    edge: EdgeKey,
    face: FaceKey,
    band: Band,
) -> (bool, Vec<crate::validate::ValidationError>) {
    let mut errors = PairFindings::of(EntityId::Edge(edge), EntityId::Face(face));
    let read = match edge_face(body, edge, face, band, &mut errors) {
        Read::Lies => lies_in_face(body, edge, face, band, &mut errors),
        read => read,
    };
    (read == Read::Stale, errors.into_iter().collect())
}

/// The faces' [`WallOnPlane`]; none for any other pair.
pub(super) fn wall_on_plane<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    a: FaceKey,
    b: FaceKey,
    band: Band,
) -> Option<WallOnPlane<T>> {
    let (x, y) = (body.face(a)?, body.face(b)?);
    WallOnPlane::of(
        (x.surface().ok()?, x.sense().same_sense()),
        (y.surface().ok()?, y.sense().same_sense()),
        band,
    )
}

/// Whether `face` holds `p`, a touch point, and the arc about it, `arc`
/// long, that the two carriers stay near one another over. A face that
/// holds the point and ends inside the arc is refused: there the touch is
/// not one point of the face to this record.
fn holds_arc<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: FaceKey,
    (p, arc): (Point3<T>, f64),
    band: Band,
    errors: &mut PairFindings,
) -> Option<bool> {
    if !in_face(body, face, p, band, errors)? {
        return Some(false);
    }
    let wide = clearance(arc, band);
    let whole = wide.and_then(|wide| super::placed(body, face, p, wide, &mut errors.again()));
    if whole == Some(Some(FaceContainment::In)) {
        return Some(true);
    }
    errors.unread(
        EntityId::Face(face),
        refused(
            "a point-touch record whose face ends inside the arc the two carriers stay near one \
             another over",
            crate::contact::ContactReach::Unread,
        ),
    );
    None
}

/// One face–face record read as a point touch, where its two carriers
/// are a sphere or a spheroid and a plane, two spheres, or a spline wall and a plane it
/// stands on at one point ([`WallOnPlane`]); `None` for other carriers.
pub(super) fn face_face<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    a: FaceKey,
    b: FaceKey,
    band: Band,
    errors: &mut PairFindings,
) -> Option<Read> {
    use Surface::{Plane, Sphere, Spheroid};
    if let Some(wall) = wall_on_plane(body, a, b, band) {
        let touch = coincident(wall.gap(), T::zero(), wall.at(), band, errors);
        return Some(read(
            touch,
            |p, errors| {
                super::in_both(
                    |errors| holds_arc(body, a, (p, wall.arc()), band, errors),
                    |errors| holds_arc(body, b, (p, wall.arc()), band, errors),
                    errors,
                )
            },
            errors,
        ));
    }
    let touch = match surface(body, a).zip(surface(body, b))? {
        (
            Plane { origin, normal },
            Sphere {
                center,
                radius,
                arm,
            },
        )
        | (
            Sphere {
                center,
                radius,
                arm,
            },
            Plane { origin, normal },
        ) => {
            let foot = plane_foot(origin, normal, center);
            on_plane(Toward::of(center, radius, foot), arm, band, errors)
        }
        (Plane { origin, normal }, Spheroid(ball)) | (Spheroid(ball), Plane { origin, normal }) => {
            let foot = plane_foot(origin, normal, ball.center);
            on_plane(Toward::of_spheroid(&ball, foot), ball.arm, band, errors)
        }
        (
            Sphere {
                center: c1,
                radius: r1,
                arm: arm1,
            },
            Sphere {
                center: c2,
                radius: r2,
                arm: arm2,
            },
        ) => sphere_sphere((c1, r1, arm1), (c2, r2, arm2), band, errors),
        (Plane { .. }, Plane { .. })
        | (Spheroid(_), Sphere { .. } | Spheroid(_))
        | (Sphere { .. }, Spheroid(_)) => return None,
    };
    Some(read(
        touch,
        |p, errors| {
            super::in_both(
                |errors| in_face(body, a, p, band, errors),
                |errors| in_face(body, b, p, band, errors),
                errors,
            )
        },
        errors,
    ))
}

/// **Two cylinders on skew axes**: the one closed form of their touch,
/// as [`Toward`] is a sphere's against a plane. Their normals are
/// parallel only along the axes' common perpendicular, so they touch
/// there or nowhere: standing `r₁ + r₂` apart, each outside the other
/// at the point `r₁` along it from the first axis, `κ_rel` at least
/// `sin²φ / (r₁ + r₂)` for the angle `φ` between the axes. Nearer, the
/// walls cross, an internal tangency at `|r₁ − r₂|` included (the
/// thinner leaves the thicker along its own axis beside the point);
/// farther, they stand apart.
#[derive(Clone, Copy)]
pub(crate) struct Skew<T: Real> {
    o1: Point3<T>,
    a1: UnitVec3<T>,
    r: (T, T),
    /// `sin φ`.
    sin: T,
    /// The unit common perpendicular, either way.
    n: Vec3<T>,
    /// The second axis's offset from the first along `n`.
    along: T,
    /// The axes' distance.
    pub(crate) dist: T,
    w: Vec3<T>,
    a2: UnitVec3<T>,
}

impl<T: Real> Skew<T> {
    /// Axes `oᵢ + s·aᵢ`, `aᵢ` unit, radii `rᵢ`.
    pub(crate) fn of(
        (o1, a1, r1): (Point3<T>, UnitVec3<T>, T),
        (o2, a2, r2): (Point3<T>, UnitVec3<T>, T),
    ) -> Self {
        let w = o2 - o1;
        let (n, sin) = a1.cross(a2).direction_and_length();
        let along = w.dot(n);
        Self {
            o1,
            a1,
            r: (r1, r2),
            sin,
            n,
            along,
            dist: along.abs(),
            w,
            a2,
        }
    }

    /// How far the walls stand apart along the perpendicular: zero where
    /// they touch.
    pub(crate) fn gap(&self) -> T {
        self.dist - (self.r.0 + self.r.1)
    }

    /// The first wall's point on the perpendicular toward the second,
    /// read once `sin²φ` is decided positive and the gap Zero, which puts
    /// the axes' distance within the band of `r₁ + r₂`, positive.
    pub(crate) fn at(&self) -> Point3<T> {
        let s = self.w.dot(self.a2.get().cross(self.n)) / self.sin;
        self.o1 + self.a1.get() * s + self.n * (self.r.0 * self.along / self.dist)
    }

    /// The least `κ_rel` across the touch.
    pub(crate) fn kappa(&self) -> T {
        self.sin.powi(2) / (self.r.0 + self.r.1)
    }
}

/// What a face–face record on two skew walls reads
/// ([`skew_cylinders`]).
pub(super) enum SkewRead {
    /// The point touch, read as the other point lanes read theirs.
    Point(Read),
    /// The walls stand definitely apart or definitely cross along the
    /// axes' common perpendicular: the carriers touch nowhere.
    NotTangent(crate::contact::ContactVerdict),
}

/// **A face–face record on two cylinders whose axes are definitely not
/// parallel** ([`geom_brep::Crossed::Skew`]), read on [`Skew`]'s closed
/// form. `κ_rel` is read first: it needs no point, and where it is in
/// the band the closed form has no conditioned point to read, and the
/// reading escalates. Then the gap: apart or crossing contradicts the
/// record; a touch is placed in both faces.
pub(super) fn skew_cylinders<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    a: FaceKey,
    b: FaceKey,
    band: Band,
    errors: &mut PairFindings,
) -> SkewRead {
    let cylinder = |f: FaceKey| match body.face(f).and_then(|face| face.surface().ok()) {
        Some(carrier @ &geom::Surface::Cylinder { frame, radius, .. }) => Some((
            (frame.origin(), frame.axis_unit(), radius.get()),
            geom_brep::uniform_curvature_arm(carrier),
        )),
        _ => None,
    };
    let (Some((first, arm1)), Some((second, arm2))) = (cylinder(a), cylinder(b)) else {
        unreachable!("census: a skew pair is read only on two cylinders")
    };
    let skew = Skew::of(first, second);
    match separates(
        PointTouchRead::Kappa,
        skew.kappa(),
        arm1.min(arm2),
        band,
        errors,
    ) {
        Some(true) => {}
        None => return SkewRead::Point(Read::Pushed),
        Some(false) => unreachable!("census: sin²φ is never definitely negative"),
    }
    let gap = match geom_core::k_stats::decide_reported(
        PointTouchRead::Gap,
        Margin::of(skew.gap()),
        band,
    ) {
        Ok(gap) => gap,
        Err(cause) => {
            errors.undecided(cause.erased());
            return SkewRead::Point(Read::Pushed);
        }
    };
    if gap.sign != Sign::Zero {
        return SkewRead::NotTangent(crate::contact::ContactVerdict::NotTangent {
            apart: gap.sign == Sign::Positive,
            by: gap,
        });
    }
    SkewRead::Point(read(
        Some(Touch::At(skew.at())),
        |p, errors| {
            super::in_both(
                |errors| in_face(body, a, p, band, errors),
                |errors| in_face(body, b, p, band, errors),
                errors,
            )
        },
        errors,
    ))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom_core::Vec3;

    use super::*;

    /// How far the touch point the curve × face pose reads stands off
    /// the exact one: the unit circle about the origin, its axis `3e-11`
    /// rad off the plane's normal (both off every coordinate axis) and
    /// stored times `facing`, against the plane its nearest point lies
    /// on, at ε = 1e-12 (K = 10). The exact touch direction is that of
    /// these stored vectors, rounded.
    fn touch_off(facing: f64) -> f64 {
        use geom_brep::curve_face::Pose;
        let n = Vec3::new(0.347_008_881_792_054_3, -0.937_861_842_681_227_9, 0.0);
        let a = Vec3::new(
            0.347_008_881_788_918_5,
            -0.937_861_842_682_388_1,
            -2.981_308_812_513_786_4e-11,
        ) * facing;
        let exact = Vec3::new(
            0.104_527_924_895_754_38,
            0.038_675_332_179_441_47,
            0.993_769_657_213_278_7,
        );
        let sin = 2.999_999_839_876_325_4e-11;
        let c = Point3::origin();
        let band = Band::new(1e-12, 1e-11).unwrap();
        let circle =
            geom::Curve3::circle(c, a, geom_core::Size::fixture(1.0), a.orthonormal_basis().0);
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(c - n * sin, n, n.orthonormal_basis().0),
        };
        let span = geom_brep::curve_pair::Span::new(&circle, (0.0, core::f64::consts::TAU));
        let at = match geom_brep::curve_face::pose(&span, &plane, band) {
            Ok(Pose::Tangent(touch)) => touch.point,
            other => panic!("no touch read: {other:?}"),
        };
        ((c - at) - exact).norm()
    }

    /// **A circle `3e-11` rad off parallel to a plane is touched where it
    /// touches** ([`touch_off`]), to a few ulps. Formed from `a × n` as
    /// it stands it was off by 1.8e-6, and the touch point that far
    /// along the circle.
    #[test]
    fn a_circle_nearly_parallel_to_a_plane_is_touched_where_it_touches() {
        let off = touch_off(1.0);
        assert!(
            off <= 1e-15,
            "the touch point stands {off:e} off the circle's"
        );
    }

    /// **A circle facing away from the plane is touched where it
    /// touches**: the same circle with its axis stored reversed
    /// (`a·n < 0`, the `n + a` arm), read to the same few ulps.
    #[test]
    fn a_circle_facing_away_from_a_plane_is_touched_where_it_touches() {
        let off = touch_off(-1.0);
        assert!(
            off <= 1e-15,
            "the touch point stands {off:e} off the circle's"
        );
    }

    /// **A ball's point toward a plane is its farthest that way, and what
    /// stands under a height over the plane is inside the cap stated**, for
    /// spheroids from a hundredth to a hundred and a sphere, by the ball's
    /// own points. The cap is no wider than twice what is needed.
    ///
    /// Mutants: either radius for the other in the support; the cap's
    /// section `a·c/h` or its lean dropped.
    #[test]
    fn a_ball_toward_a_plane_reaches_its_farthest_and_holds_its_cap() {
        let c = Point3::new(0.3, -0.2, 0.1);
        let axis = Vec3::new(0.6, 0.0, 0.8);
        let (u, v) = (Vec3::new(0.8, 0.0, -0.6), Vec3::new(0.0, 1.0, 0.0));
        for (a, p) in [
            (1.0, 1.5),
            (1.5, 1.0),
            (1.0, 100.0),
            (100.0, 1.0),
            (2.0, 2.0),
        ] {
            let radii = geom::SpheroidRadii::fixture(a, p, geom_core::Tol::witness());
            for lat in [
                0.0_f64,
                0.02,
                0.4,
                0.8,
                1.2,
                1.55,
                core::f64::consts::FRAC_PI_2,
            ] {
                let n = u * lat.cos() + axis * lat.sin();
                let foot = c + n * (3.0 * a.max(p));
                let ball = if a == p {
                    Toward::of(c, a, foot)
                } else {
                    let frame = geom::Frame::new(c, axis, u);
                    let Some(Surface::Spheroid(of)) =
                        Surface::of(&geom::Surface::Spheroid { frame, radii })
                    else {
                        panic!("a spheroid is on the lane")
                    };
                    Toward::of_spheroid(&of, foot)
                };
                let (h, at) = (ball.reach(), ball.at());
                let most = a.max(p);
                assert!(
                    (n.dot(at - c) - h).abs() < 1e-12 * most,
                    "({a}, {p}) at {lat}"
                );
                assert!((ball.gap() - (3.0 * most - h)).abs() < 1e-12 * most);
                let (r, lean) = ball.cap();
                // About the touch on the unit ball the spheroid is a
                // stretch of, a circle of points at each height.
                let stretched = |q: Vec3<f64>| {
                    u * (a * q.dot(u)) + v * (a * q.dot(v)) + axis * (p * q.dot(axis))
                };
                let on = {
                    let d = at - c;
                    Vec3::new(d.dot(u) / a, d.dot(v) / a, d.dot(axis) / p)
                };
                let on = u * on.x + v * on.y + axis * on.z;
                assert!((on.norm() - 1.0).abs() < 1e-12, "({a}, {p}) at {lat}");
                for share in [1e-6, 1e-3, 0.1] {
                    let m = share * h;
                    let (up, wide) = (1.0 - share, (2.0 * share - share * share).sqrt());
                    let bound = (2.0 * r * m).sqrt() + lean.unwrap_or(0.0) * m;
                    let mut widest = 0.0_f64;
                    for k in 0..64 {
                        let (s, t) = (f64::from(k) * core::f64::consts::TAU / 64.0).sin_cos();
                        let q = on * up + (v * s + on.cross(v) * t) * wide;
                        let d = c + stretched(q) - at;
                        assert!((n.dot(d) + m).abs() < 1e-11 * most, "({a}, {p}) at {lat}");
                        widest = widest.max((d + n * m).norm());
                    }
                    assert!(
                        widest <= bound * (1.0 + 1e-9) && bound <= 2.0 * widest,
                        "({a}, {p}) at {lat}: {widest} against {bound}"
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod reach_tests {
    use super::unread_point_touch;
    use crate::contact::ContactReach;
    use geom_brep::curve_face::{CrossWhy, PoseRefusal};

    /// The bundled refusal, split: a pair the reading has no arm for is
    /// no lane's; a meter that refused, a fault, or no window at all is
    /// a reading that did not decide.
    #[test]
    fn a_point_touch_with_no_arm_is_no_lane_and_a_meter_that_refused_is_unread() {
        let reach = |why| unread_point_touch(why).1;
        assert_eq!(
            reach(Some(CrossWhy::Pose(PoseRefusal::Unbuilt(
                geom_brep::curve_face::pose::CONIC_OR_SPLINE_ON_A_SPLINE_FACE
            )))),
            ContactReach::NoLane
        );
        assert_eq!(
            reach(Some(CrossWhy::Pose(PoseRefusal::Fault("a fault")))),
            ContactReach::Unread
        );
        assert_eq!(reach(None), ContactReach::Unread);
    }

    /// A trim the containment door does not read is a kind outside its
    /// lanes at each of the four sites that raise it.
    #[test]
    fn a_trim_outside_the_containment_door_is_no_lane() {
        assert_eq!(
            super::super::TRIM_OUTSIDE_THE_CONTAINMENT_DOOR,
            ContactReach::NoLane
        );
    }
}

/// **An edge that crosses a tangent line beside the end of the face it
/// touches** ([`edge_on_tangent_line`]).
#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod line_rows {
    use geom_core::{Affine3, Interval, Tol, Vec3};

    use super::*;
    use crate::Body;
    use crate::props::AtRestPolicy;
    use crate::test_support_fixtures::{
        CylFrame, CylKey, cyl_wall_sheet, cyl_wall_sheet_tilted, set_sheet_sense,
    };

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// What the reading says, and all that it leaves on the record: what a
    /// certificate compares between a box and its members.
    #[derive(Debug, PartialEq)]
    struct Left {
        read: Option<Read>,
        verdicts: Vec<(
            geom_core::Predicate,
            geom_core::Sign,
            geom_core::k_stats::Role,
        )>,
        open: bool,
    }

    /// What the reading says of the steep rim of a unit wall, `slope` metres
    /// of height a radian, against a wall of radius 2 round it that ends at
    /// the height `top`, and whether it left anything open. The two are
    /// tangent along the ruling at azimuth `0.4 + p`, which the rim crosses
    /// at the height `slope·p`.
    fn read<T: AtRestPolicy>(p: T, slope: f64, top: f64) -> Left {
        let tol = Tol::witness();
        let (mid, half) = (0.6_f64, 0.3_f64);
        let tilt = slope / 0.2_f64.sin();
        // The rim passes height zero at azimuth 0.4.
        let low = -tilt * (0.2_f64.cos() - half.cos());
        let mut body = Body::<T>::new();
        let (inner, _) = cyl_wall_sheet_tilted(
            &mut body,
            CylFrame::canonical(1.0),
            CylKey::OnSeed,
            (mid - half, mid + half),
            (low, 0.3 * slope),
            tilt,
            tol,
        );
        crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
        set_sheet_sense(&mut body, inner, geom_brep::FaceSense::ALONG, tol);
        let rim = |body: &Body<T>, e: EdgeKey| {
            let curve = body.proven_edge(e).certified().unwrap();
            matches!(curve.carrier(), geom::Curve3::Ellipse(_))
        };
        let edge = body.edges().map(|(e, _)| e).find(|&e| rim(&body, e));
        let mut round = Body::<T>::new();
        let frame = CylFrame::canonical(2.0);
        let outer = cyl_wall_sheet(&mut round, frame, (0.1, 0.8), (-50.0, top), tol);
        set_sheet_sense(&mut round, outer, geom_brep::FaceSense::AGAINST, tol);
        let at = T::from_f64(0.4) + p;
        let by = Affine3::translation(Vec3::new(-at.cos(), -at.sin(), T::zero()));
        let by = geom_core::test_support::rigid(&by, tol);
        let round = crate::transform_rigid(&round, &by).unwrap();
        let keys = crate::graft_disjoint_all_keyed(&mut body, &round).unwrap();
        let outer = keys.face(outer).unwrap();
        let edge = edge.unwrap();
        let mut errors = PairFindings::of(EntityId::Edge(edge), EntityId::Face(outer));
        let bracket = geom_core::k_stats::Bracket::open();
        let read = edge_on_tangent_line(&body, edge, (inner, outer), band(), &mut errors);
        let record = bracket.finish();
        Left {
            read,
            verdicts: (record.verdicts.iter())
                .map(|v| (v.predicate, v.sign, v.role))
                .collect(),
            open: !record.escalations.is_empty(),
        }
    }

    /// **A box that places the crossing in the face, or out of it, holds no
    /// member that places it otherwise.** As the ruling turns the crossing
    /// slides along it, by up to twelve escalations, and the face ends at a
    /// height among those places, beside them, or well past them, where the
    /// box answers. Red where the face is asked of the one point the reader
    /// found: a member then answers otherwise in sixteen of these boxes.
    ///
    /// At 1e-9 alone. At the least tolerance the steep rim is past what the
    /// band can store, and at 1e-6 the box well past the places is left open.
    #[test]
    fn a_box_answers_for_every_place_an_edge_crosses_the_line() {
        if Tol::witness().eps() != 1e-9 {
            test_utils::vacuity::stood_down(
                "eps is not 1e-9",
                "that a box answers for every place an edge crosses a tangent line at",
            );
            return;
        }
        let e = band().escalate();
        for (half, reach) in [(1e-10, 3.0), (3e-11, 6.0), (1e-10, 12.0)] {
            let slope = reach * e / half;
            for at in [
                -20.0, -1.5, -1.0, -0.5, -0.25, 0.0, 0.25, 0.5, 1.0, 1.5, 20.0,
            ] {
                let top = at * reach * e;
                let over = read(Interval::from_bounds(-half, half), slope, top);
                let closed = !over.open && over.read != Some(Read::Pushed);
                let pose = format!("±{half:e}, ±{reach} escalations, the end at {at}");
                if at.abs() > 1.5 {
                    let inside = if at > 0.0 { Read::Met } else { Read::Stale };
                    assert!(closed && over.read == Some(inside), "{pose}: {over:?}");
                }
                if !closed {
                    continue;
                }
                for m in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                    let member = read::<f64>(m * half, slope, top);
                    assert_eq!(member, over, "{pose}, the member at {m}");
                }
            }
        }
    }
}
