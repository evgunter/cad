//! **Coaxial carriers that touch along a parallel**: the pairs that can
//! ([`coaxial_tangent_kinds`]), where they would ([`coaxial_touch_sites`],
//! nothing decided), and where they do ([`coaxial_tangent`],
//! [`coaxial_tangent_circle_by`]).
//!
//! Every reading is of the pair's two profiles in the meridian half-plane
//! of the shared axis ([`Meridian`]), where a point is its distance from
//! the axis and its height along it.

// census-origin: crates/geom-brep/src/pair_section.rs (the coaxial pairs, which
// moved here)

use geom::{Curve3, Surface, SurfaceKind};
use geom_core::k_stats::decide_reported;
use geom_core::{Band, Circles2, Decide, Margin, MarginDiag, Point2, Point3, Real, Sign, Vec2};

use super::{
    CsStance, CtStance, CylinderSpherePose, CylinderTorusPose, SphereTorusPose, StStance,
    cone_torus, side_ball, torus,
};
use crate::intersect::{
    ConeSphereSection, SectionError, SectionPoseRead, cone_sphere_section_read,
    plane_torus_tangent_circle,
};

/// The pose arm a pair of kinds is read by.
#[derive(Clone, Copy)]
enum CoaxialArm {
    CylinderSphere,
    SphereTorus,
    CylinderTorus,
    TorusTorus,
    PlaneTorus,
    ConeSphere,
    ConeTorus,
}

/// The arm carriers of kinds `a` and `b` are read by, either order; `None`
/// for a pair that touches along no parallel.
fn coaxial_arm(a: SurfaceKind, b: SurfaceKind) -> Option<CoaxialArm> {
    use SurfaceKind::{Cone, Cylinder, Plane, Sphere, Torus};
    match (a, b) {
        (Cylinder, Sphere) | (Sphere, Cylinder) => Some(CoaxialArm::CylinderSphere),
        (Sphere, Torus) | (Torus, Sphere) => Some(CoaxialArm::SphereTorus),
        (Cylinder, Torus) | (Torus, Cylinder) => Some(CoaxialArm::CylinderTorus),
        (Torus, Torus) => Some(CoaxialArm::TorusTorus),
        (Plane, Torus) | (Torus, Plane) => Some(CoaxialArm::PlaneTorus),
        (Cone, Sphere) | (Sphere, Cone) => Some(CoaxialArm::ConeSphere),
        (Cone, Torus) | (Torus, Cone) => Some(CoaxialArm::ConeTorus),
        _ => None,
    }
}

/// Whether carriers of kinds `a` and `b` are a pair [`coaxial_tangent`]
/// can read a tangent circle of: every other pair is `Ok(None)` before
/// any pose is read, so a caller can leave it unasked.
#[must_use]
pub fn coaxial_tangent_kinds(a: SurfaceKind, b: SurfaceKind) -> bool {
    coaxial_arm(a, b).is_some()
}

/// **A coaxial pair's tangency, all of where its two surfaces meet**
/// ([`coaxial_tangent`], the promise).
#[derive(Clone, Debug)]
pub struct CoaxialTangent<T: Real> {
    /// The tangent circle, centred on the shared axis.
    pub circle: Curve3<T>,
    /// The margins that decided the pair coaxial and tangent, jointly.
    pub margin: MarginDiag,
    /// The radius the two carriers part at across the circle: an edge
    /// within `√(2ρ·m)` of the circle stands within `m` of the other
    /// carrier.
    pub parting: T,
}

/// **What the coaxial reading says of where two carriers are tangent along
/// a curve** ([`coaxial_tangent`]).
#[derive(Clone, Copy, Debug)]
pub enum CoaxialRead<C> {
    /// Along this circle, and they meet nowhere else.
    Along(C),
    /// Along no curve, by definite readings of the pose, so at every member
    /// of a box that decides them. They may cross, or touch at points.
    NoCurve,
    /// Along no parallel of a common axis, which a torus and a ball or a rod
    /// are decided off, and a torus and a torus or a cone are not read on.
    /// Such a pair may touch along another curve:
    /// [`touches_along_no_curve`](super::touches_along_no_curve) reads that.
    OffAxis,
    /// No reading says: the pair has no arm, it touches or meets in more
    /// than one place, or it is not decided on one axis and its kinds may
    /// touch along another curve ([`parallels_alone`]).
    Unread,
}

impl<C> CoaxialRead<C> {
    /// The circle, where there is one.
    pub fn along(self) -> Option<C> {
        match self {
            Self::Along(circle) => Some(circle),
            Self::NoCurve | Self::OffAxis | Self::Unread => None,
        }
    }

    /// The reading with its circle through `f`.
    pub fn map<D>(self, f: impl FnOnce(C) -> D) -> CoaxialRead<D> {
        match self {
            Self::Along(circle) => CoaxialRead::Along(f(circle)),
            Self::NoCurve => CoaxialRead::NoCurve,
            Self::OffAxis => CoaxialRead::OffAxis,
            Self::Unread => CoaxialRead::Unread,
        }
    }
}

/// **Whether a pair of this arm is tangent along a parallel of a common
/// axis or along no curve at all**, whatever its pose.
///
/// - A sphere meets another surface with their normals alike only where its
///   centre's distance to that surface is stationary and is the radius. Off
///   the axis of a cylinder or a cone that distance is stationary at single
///   points of it, so a curve of them needs the centre on the axis.
/// - A plane tangent to a torus along a curve has the torus's normal
///   constant along it, which it is along its top and bottom circles alone.
///
/// A torus against any other curved surface may touch along a circle of its
/// tube: a ball of the tube's radius on the core circle does, and a rod that
/// leaves a bend smoothly.
const fn parallels_alone(arm: CoaxialArm) -> bool {
    match arm {
        CoaxialArm::CylinderSphere | CoaxialArm::ConeSphere | CoaxialArm::PlaneTorus => true,
        CoaxialArm::SphereTorus
        | CoaxialArm::CylinderTorus
        | CoaxialArm::TorusTorus
        | CoaxialArm::ConeTorus => false,
    }
}

/// **Where a coaxial pair would touch, were it to**: a parallel its two
/// profiles come nearest along, with nothing decided of whether they do
/// ([`coaxial_touch_sites`]).
#[derive(Clone, Copy, Debug)]
pub struct TouchSite<T: Real> {
    /// The parallel, on either wall.
    pub parallel: geom::cover::Core<T>,
    /// The radius the two carriers part at across it
    /// ([`CoaxialTangent::parting`]).
    pub parting: T,
}

/// **The parallels a pair would touch along**, read as one about its
/// axis: one, or one per nappe of a cone, or for a plane the torus's top
/// and bottom, wherever the plane stands. Where the pair all but touches,
/// it does so beside one of them, within the strip its parting gives, and
/// stands farther apart everywhere else, so a face that does not come to
/// any of them takes no part in the touch. None for a pair with no arm.
///
/// Nothing is decided: a pair far from coaxial has sites too, which then
/// say nothing, and [`coaxial_tangent`] is what answers for a pair.
#[must_use]
pub fn coaxial_touch_sites<T: Decide>(a: &Surface<T>, b: &Surface<T>) -> Vec<TouchSite<T>> {
    let Some(meridian) = Meridian::of(a, b) else {
        return Vec::new();
    };
    let parting = meridian.parting();
    let on_axis = |p| TouchSite {
        parallel: meridian.parallel(p),
        parting,
    };
    meridian.sites().into_iter().map(on_axis).collect()
}

/// **The circle a coaxial pair is tangent along and meets nowhere else**,
/// where the pair's own pose reading decides the two surfaces coaxial and
/// tangent along one parallel: a cylinder and a sphere of one radius (the
/// sphere's equator); a torus and a sphere, a cylinder, a cone or another
/// torus whose coaxial tube, wall or reach row reads `Zero` (the contact
/// parallel in the meridian half-plane); a cone and a sphere on its axis
/// whose reach reads `Zero`; and a plane normal to a torus's axis touching
/// its tube ([`crate::plane_torus_section`]'s tangent circle, read at
/// `extent`, its axis rows structural here: an in-band tilt escalates).
///
/// **The promise**, held within the readings' miss: the two surfaces, each
/// whole, meet on the circle and nowhere else, and each lies in one closed
/// side of the other. Of a pair that touches exactly it is exact: coaxial
/// surfaces of revolution meet where their meridian profiles do, and two
/// circles, or a circle and a line, tangent in the meridian half-plane
/// meet there once. The rows that read `Zero` leave a pair the band's zero
/// or less from that one, so the circle lies on one of the walls and
/// within the miss of the other, and past the strip that the parting
/// radius gives, `√(2ρ·m)` for a miss `m`, each stands clear on its one
/// side.
///
/// A cone's profile is two rays from its apex, one per nappe, and the
/// circle is given only where the nappe it is not on is decided clear. A
/// torus that touches one nappe and meets the other is
/// [`CoaxialRead::Unread`] here, as is a sphere so small beside a cone so
/// flat that it touches both; the circle such a torus does touch along is
/// [`coaxial_tangent_circle_by`]'s.
///
/// Where it is no such pose, [`CoaxialRead`] says whether that is an answer
/// for every curve. A pair of kinds with no arm is `Unread`. Of the pairs of
/// analytic kinds not named above, none is tangent along a parallel: two planes,
/// cylinders, cones or spheres, a plane and a cylinder, a cylinder and a
/// cone, and a plane against a cone or a sphere on one axis meet
/// transversely, at a point, or not at all. A spindle's sheet is on no
/// section lane ([`crate::intersect::route`]).
///
/// # Errors
///
/// The pose readings' refusals ([`SectionError`]).
pub fn coaxial_tangent<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<CoaxialRead<CoaxialTangent<T>>, SectionError> {
    let CoaxialTouches {
        mut circles,
        meet_elsewhere,
        axes,
    } = coaxial_touches(a, b, Nappes::Both, extent, band)?;
    if circles.is_empty() {
        let alone = coaxial_arm(a.kind(), b.kind()).is_some_and(parallels_alone);
        return Ok(match axes {
            Axes::One => CoaxialRead::NoCurve,
            _ if alone => CoaxialRead::NoCurve,
            Axes::Nowhere => CoaxialRead::NoCurve,
            Axes::Apart => CoaxialRead::OffAxis,
            Axes::Unsaid => CoaxialRead::Unread,
        });
    }
    if meet_elsewhere || circles.len() > 1 {
        return Ok(CoaxialRead::Unread);
    }
    let parting = Meridian::of(a, b).map(|m| m.parting());
    let along = circles.pop().zip(parting);
    Ok(
        along.map_or(CoaxialRead::Unread, |((circle, margin), parting)| {
            CoaxialRead::Along(CoaxialTangent {
                circle,
                margin,
                parting,
            })
        }),
    )
}

/// **The circle by `by` that a coaxial pair is tangent along**:
/// [`coaxial_tangent`]'s one, or, of a torus and a cone, the one on the
/// nappe whose site ([`coaxial_touch_sites`]) stands nearest `by`, the
/// other nappe left unread. So a torus that touches one nappe has its
/// circle there however it stands to the other. The circle is a curve the
/// two surfaces touch along, and claims nothing of where else they meet or
/// of which side either lies on: an edge can be described on it, and no
/// cover can rest on it.
///
/// # Errors
///
/// As [`coaxial_tangent`], the readings of the nappe not asked about left
/// out.
pub fn coaxial_tangent_circle_by(
    a: &Surface<f64>,
    b: &Surface<f64>,
    by: Point3<f64>,
    extent: geom_core::Lever<f64>,
    band: Band,
) -> Result<Option<Curve3<f64>>, SectionError> {
    let nearer = Meridian::of(a, b).is_none_or(|meridian| {
        let p = meridian.of_point(by);
        let mut off = meridian.sites().into_iter().map(|site| site.distance(p));
        off.next() <= off.next().or(Some(f64::INFINITY))
    });
    let touches = coaxial_touches(a, b, Nappes::One { opens: nearer }, extent, band)?;
    Ok(touches.circles.into_iter().next().map(|(circle, _)| circle))
}

/// Which of a cone's nappes a reading takes; every other pair reads as
/// one.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Nappes {
    /// Both.
    Both,
    /// One: the nappe that opens along the cone's axis, or its mirror's.
    One {
        /// Whether it opens along the axis.
        opens: bool,
    },
}

/// The circles a coaxial pair touches along on the nappes read, each with
/// the margins that decided the pair coaxial and tangent there, jointly.
pub(super) struct CoaxialTouches<T: Real> {
    pub(super) circles: Vec<(Curve3<T>, MarginDiag)>,
    /// The two surfaces meet off those circles as well, on the nappes
    /// read.
    pub(super) meet_elsewhere: bool,
    /// Whether the two are on one axis.
    pub(super) axes: Axes,
}

/// Whether a pair stands on one axis.
#[derive(Clone, Copy, Debug)]
pub(super) enum Axes {
    /// Decided on one, so that the two touch along parallels and no other
    /// curve.
    One,
    /// Not on one: decided so for a ball or a rod and a torus, and otherwise
    /// where a tilt may be undecided as well.
    Apart,
    /// By the pair's critical gap tangent nowhere, however its axes stand.
    Nowhere,
    /// Not said: a tilt undecided, or an arm that does not tell.
    Unsaid,
}

impl Axes {
    /// One where `on_axis`, and otherwise not said.
    pub(super) const fn one(on_axis: bool) -> Self {
        if on_axis { Self::One } else { Self::Unsaid }
    }

    /// Of a ball or a rod and a torus not read on one, by their critical gap;
    /// `off`: they are decided off one.
    const fn by_gap<T: Real>(gap: torus::TorusGap<T>, off: bool) -> Self {
        match gap {
            torus::TorusGap::Transverse => Self::Nowhere,
            torus::TorusGap::Tangent { .. } if off => Self::Apart,
            torus::TorusGap::Tangent { .. } => Self::Unsaid,
        }
    }
}

impl<T: Real> CoaxialTouches<T> {
    /// None, of a pair not decided on one axis.
    pub(super) fn off_axis() -> Self {
        Self::alone(None, Axes::Unsaid)
    }

    /// None, of a pair read, and not on one axis ([`Axes::Apart`]).
    pub(super) fn of_no_axis() -> Self {
        Self::alone(None, Axes::Apart)
    }

    /// The one circle, which is all of where the two meet.
    fn alone(circle: Option<(Curve3<T>, MarginDiag)>, axes: Axes) -> Self {
        Self {
            circles: circle.into_iter().collect(),
            meet_elsewhere: false,
            axes,
        }
    }
}

fn coaxial_touches<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    nappes: Nappes,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<CoaxialTouches<T>, SectionError> {
    // The pair with the side of kind `first` first.
    let from = |first| if a.kind() == first { (a, b) } else { (b, a) };
    let (one, axes) = match coaxial_arm(a.kind(), b.kind()) {
        Some(CoaxialArm::CylinderSphere) => match CylinderSpherePose::decide(a, b, band) {
            Some(pose) => {
                let p = pose?;
                let axes = Axes::one(matches!(p.stance(), CsStance::Coaxial { .. }));
                (p.tangent_circle().zip(p.tangent_margin()), axes)
            }
            None => (None, Axes::Unsaid),
        },
        Some(CoaxialArm::SphereTorus) => match SphereTorusPose::decide(a, b, band) {
            Some(pose) => {
                let p = pose?;
                let axes = match p.stance() {
                    StStance::Coaxial { .. } => Axes::One,
                    StStance::Apart => Axes::by_gap(p.gap(), true),
                };
                (p.tangent_parallel()?.zip(p.tangent_margin()), axes)
            }
            None => (None, Axes::Unsaid),
        },
        Some(CoaxialArm::CylinderTorus) => match CylinderTorusPose::decide(a, b, band) {
            Some(pose) => {
                let p = pose?;
                let on_axis = matches!(p.stance(), CtStance::Coaxial { .. });
                let axes = if on_axis {
                    Axes::One
                } else {
                    Axes::by_gap(p.gap(), p.off_axis())
                };
                (p.tangent_parallel().zip(p.tangent_margin()), axes)
            }
            None => (None, Axes::Unsaid),
        },
        Some(CoaxialArm::TorusTorus) => torus::coaxial_tori_tangent(a, b, band)?,
        Some(CoaxialArm::PlaneTorus) => {
            let (plane, torus) = from(SurfaceKind::Plane);
            let circle = plane_torus_tangent_circle(plane, torus, extent, band)?;
            let axes = Axes::one(circle.is_some());
            (circle, axes)
        }
        Some(arm @ (CoaxialArm::ConeSphere | CoaxialArm::ConeTorus)) => {
            let (cone, other) = from(SurfaceKind::Cone);
            let read = match arm {
                CoaxialArm::ConeTorus => cone_torus::coaxial_touches(cone, other, nappes, band),
                _ => cone_sphere_touches(cone, other, nappes, band),
            };
            return match read {
                // Off the cone's axis: a section with no closed form, and no
                // circle to touch along.
                Err(SectionError::RoutesToGeneralRung { .. }) => Ok(CoaxialTouches::off_axis()),
                read => read,
            };
        }
        None => (None, Axes::Unsaid),
    };
    Ok(CoaxialTouches::alone(one, axes))
}

/// **The circle a sphere on a cone's axis touches it along**, and, of both
/// nappes, whether the sphere comes to the one it does not touch. The
/// nearest point of that nappe is the apex, the sphere's centre being
/// behind it, so the sphere meets it where it reaches the apex. The cone's
/// aperture is levered from the apex over the sphere's own ball.
///
/// # Errors
///
/// [`cone_sphere_section_read`]'s, and the other nappe's reach in band.
fn cone_sphere_touches<T: Decide>(
    cone: &Surface<T>,
    sphere: &Surface<T>,
    nappes: Nappes,
    band: Band,
) -> Result<CoaxialTouches<T>, SectionError> {
    let round = match *sphere {
        Surface::Sphere { frame, radius } => Some((frame.origin(), radius.get())),
        _ => None,
    };
    let (Some(axis), Some((center, radius))) = (cone.axis_line(), round) else {
        return Ok(CoaxialTouches::off_axis());
    };
    let below = side_ball(sphere).twice_lever_from(axis.origin);
    let (section, rows) = cone_sphere_section_read(cone, sphere, below, band)?;
    let ConeSphereSection::TangentCircle(circle) = section else {
        return Ok(CoaxialTouches::alone(None, Axes::One));
    };
    let meet_elsewhere = nappes == Nappes::Both && {
        let to_apex = center.distance(axis.origin);
        let reached = decide_reported(
            SectionPoseRead::ConeSphereReach,
            Margin::of(radius - to_apex),
            band,
        )
        .map_err(SectionError::undecided)?;
        reached.sign != Sign::Negative
    };
    let margin = rows.tangent.iter().fold(rows.coaxial, |m, &t| m.jointly(t));
    Ok(CoaxialTouches {
        circles: vec![(circle, margin)],
        meet_elsewhere,
        axes: Axes::One,
    })
}

/// A profile in the meridian half-plane that is a line, or a cone's two
/// rays.
#[derive(Clone, Copy)]
enum Straight<T: Real> {
    /// A cylinder's: along the axis, this far from it.
    Wall(T),
    /// A plane's: across the axis, where the plane is square to it. Its
    /// height is not kept, a plane that is not square having none.
    Level,
    /// A cone's: from the apex at a height, up and down, each leaning off
    /// the axis by the half angle of this sine and cosine.
    Rays { apex: T, sin: T, cos: T },
}

/// The two profiles of a pair with an arm: every such pair has one whose
/// profile is a circle.
enum Profiles<T: Real> {
    /// Two circles, by centre and radius.
    Circles([(Point2<T>, T); 2]),
    /// A circle and a straight profile.
    Straight((Point2<T>, T), Straight<T>),
}

/// **A coaxial pair in the meridian half-plane of its axis**: the torus's,
/// or a cylinder's or a cone's where neither side is a torus.
struct Meridian<T: Real> {
    axis: geom::Line<T>,
    profiles: Profiles<T>,
}

impl<T: Decide> Meridian<T> {
    /// The pair's meridian, either order; `None` for a pair with no arm.
    fn of(a: &Surface<T>, b: &Surface<T>) -> Option<Self> {
        coaxial_arm(a.kind(), b.kind())?;
        let of_kind = |kinds: &[SurfaceKind]| {
            let side = [a, b].into_iter().find(|s| kinds.contains(&s.kind()));
            side.and_then(Surface::axis_line)
        };
        let axis = of_kind(&[SurfaceKind::Torus])
            .or_else(|| of_kind(&[SurfaceKind::Cylinder, SurfaceKind::Cone]))?;
        let height = |p: Point3<T>| (p - axis.origin).dot(axis.dir.get());
        let round = |s: &Surface<T>| match s {
            Surface::Sphere { frame, radius } => {
                Some((Point2::new(T::zero(), height(frame.origin())), radius.get()))
            }
            Surface::Torus { frame, ring } => Some((
                Point2::new(ring.major_radius(), height(frame.origin())),
                ring.minor_radius(),
            )),
            _ => None,
        };
        let straight = |s: &Surface<T>| match s {
            Surface::Cylinder { radius, .. } => Some(Straight::Wall(radius.get())),
            Surface::Plane { .. } => Some(Straight::Level),
            Surface::Cone { frame, slope } => {
                let (sin, cos) = slope.sin_cos();
                // The ray that opens along the cone's own axis, which may
                // run against the pair's.
                let cos = axis.dir.get().dot(frame.axis()).select_le_zero(-cos, cos);
                Some(Straight::Rays {
                    apex: height(frame.origin()),
                    sin,
                    cos,
                })
            }
            _ => None,
        };
        let profiles = match (round(a), round(b)) {
            (Some(a), Some(b)) => Profiles::Circles([a, b]),
            (Some(circle), None) => Profiles::Straight(circle, straight(b)?),
            (None, Some(circle)) => Profiles::Straight(circle, straight(a)?),
            (None, None) => return None,
        };
        Some(Self { axis, profiles })
    }

    /// The points the two profiles come nearest at, on a wall: two circles'
    /// contact, a circle's centre's foot on a cylinder's line, the circle's
    /// top and bottom for a plane, and the centre's feet on a cone's two
    /// rays, the ray that opens along the cone's axis first. A foot behind
    /// the apex is the apex, the ray's nearest point.
    fn sites(&self) -> Vec<Point2<T>> {
        match self.profiles {
            Profiles::Circles([a, b]) => vec![Circles2::new(a, b).contact()],
            Profiles::Straight((c, _), Straight::Wall(rho)) => vec![Point2::new(rho, c.y)],
            Profiles::Straight((c, r), Straight::Level) => {
                vec![Point2::new(c.x, c.y + r), Point2::new(c.x, c.y - r)]
            }
            Profiles::Straight((c, _), Straight::Rays { apex, sin, cos }) => [cos, -cos]
                .into_iter()
                .map(|cos| {
                    let along = (c.x * sin + (c.y - apex) * cos).max(T::zero());
                    Point2::new(along * sin, apex + along * cos)
                })
                .collect(),
        }
    }

    /// The parallel a point of the half-plane sweeps.
    fn parallel(&self, p: Point2<T>) -> geom::cover::Core<T> {
        geom::cover::Core {
            axis: geom::Line {
                origin: self.axis.origin + self.axis.dir.get() * p.y,
                dir: self.axis.dir,
            },
            radius: p.x,
        }
    }

    /// `p`'s place in the half-plane.
    fn of_point(&self, p: Point3<T>) -> Point2<T> {
        Point2::new(
            self.axis.distance(p),
            (p - self.axis.origin).dot(self.axis.dir.get()),
        )
    }

    /// **The radius the two carriers part at across their tangent
    /// circle**: the relative curvature radius in the half-plane. Against a
    /// straight profile it is the circle's radius. For circles of radii
    /// `r₁`, `r₂` it is `r₁r₂ / (r₁ + r₂)` where they touch from outside
    /// and `r₁r₂ / |r₁ − r₂|` where one holds the other, told apart by which
    /// of the two sums their centres stand nearer. Two carriers part from
    /// the circle by `s² / (2ρ)` at a distance `s` across it, so an edge
    /// within the strip `√(2ρ·m)` of the circle stands within `m` of the
    /// other carrier.
    fn parting(&self) -> T {
        match self.profiles {
            Profiles::Straight((_, r), _) => r.abs(),
            Profiles::Circles([(c1, r1), (c2, r2)]) => {
                let (r1, r2) = (r1.abs(), r2.abs());
                let apart = Vec2::new(c2.x - c1.x, c2.y - c1.y).norm();
                // Halfway between `|r₁ − r₂|` and `r₁ + r₂` is the larger.
                let sum = (apart - r1.max(r2)).select_le_zero((r1 - r2).abs(), r1 + r2);
                r1 * r2 / sum
            }
        }
    }
}
