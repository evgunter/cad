//! **Coaxial carriers that touch along a parallel**: the pairs that can
//! ([`coaxial_tangent_kinds`]), where they would ([`coaxial_touch_sites`],
//! nothing decided), and where they do ([`coaxial_tangent`]). Whether a pair
//! touches along any curve at all is [`tangent_curve`]'s to say.
//!
//! Every reading of a parallel is of the pair's two profiles in the meridian half-plane
//! of the shared axis ([`Meridian`]), where a point is its distance from
//! the axis and its height along it.

// census-origin: crates/geom-brep/src/pair_section.rs (the coaxial pairs, which
// moved here)

use geom::{Curve3, Surface, SurfaceKind};
use geom_core::k_stats::decide_reported;
use geom_core::{
    Band, Circles2, Decide, Margin, MarginDiag, Point2, Point3, Real, Sign, Size, Vec2,
};

use super::{
    CsStance, CtStance, CylinderSpherePose, CylinderTorusPose, SphereTorusPose, StStance,
    cone_torus, side_ball, torus,
};
use crate::intersect::{
    ConeSphereSection, SectionError, SectionPoseRead, cone_sphere_section_read,
    plane_torus_tangent_circle,
};
use crate::shared_curves::{CoaxialArm, CurveKind, SharedCurveTag, curve_kinds};

/// The arm carriers of kinds `a` and `b` are read by, either order; `None`
/// for a pair that touches along no parallel.
fn coaxial_arm(a: SurfaceKind, b: SurfaceKind) -> Option<CoaxialArm> {
    curve_kinds(a, b).iter().find_map(|kind| match *kind {
        CurveKind::Parallel(arm) => Some(arm),
        CurveKind::Ruling
        | CurveKind::EllipticRuling
        | CurveKind::Leg
        | CurveKind::Joint
        | CurveKind::ConeRuling
        | CurveKind::ConesCircle => None,
    })
}

/// Whether carriers of kinds `a` and `b` are a pair [`coaxial_tangent`]
/// can read a tangent circle of: every other pair is `Ok(None)` before
/// any pose is read, so a caller can leave it unasked.
#[must_use]
pub fn coaxial_tangent_kinds(a: SurfaceKind, b: SurfaceKind) -> bool {
    coaxial_arm(a, b).is_some()
}

/// **A coaxial pair's tangency, all of where its two surfaces meet**
/// ([`coaxial_tangent`], the promise): a curve that is
/// [`SharedCurveTag::Sided`], and built here alone.
#[derive(Clone, Debug)]
#[non_exhaustive]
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

/// **What is read of where two carriers are tangent along a curve**
/// ([`tangent_curve`], and of a common axis alone [`coaxial_tangent`]).
#[derive(Clone, Copy, Debug)]
pub enum CoaxialRead<C> {
    /// Along this circle, and they meet nowhere else.
    Along(C),
    /// Along no curve, by definite readings of the pose, so at every member
    /// of a box that decides them. They may cross, or touch at points.
    NoCurve,
    /// No reading says: the pair has no arm, it touches or meets in more
    /// than one place, or it is not on one axis and its kinds may touch along
    /// another curve ([`parallels_alone`]).
    Unread,
}

impl<C> CoaxialRead<C> {
    /// The circle, where there is one.
    pub fn along(self) -> Option<C> {
        match self {
            Self::Along(circle) => Some(circle),
            Self::NoCurve | Self::Unread => None,
        }
    }

    /// The reading with its circle through `f`.
    pub fn map<D>(self, f: impl FnOnce(C) -> D) -> CoaxialRead<D> {
        match self {
            Self::Along(circle) => CoaxialRead::Along(f(circle)),
            Self::NoCurve => CoaxialRead::NoCurve,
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
/// and bottom, wherever the plane stands. **A pair that all but touches**
/// does so beside one of them, within the strip its parting gives, and
/// stands farther apart everywhere else, so a face that does not come to
/// any of them takes no part in the touch. That holds of no other pair: two
/// walls well past touching cross as far from a site as they are past it.
/// None for a pair with no arm.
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
/// one of [`shared_curves`](crate::shared_curves())'s.
///
/// Where it is no such pose, [`CoaxialRead`] says whether that is an answer
/// for every curve, as far as a common axis goes: two tori, or a cone and a
/// torus, on two axes are `Unread` here, and [`tangent_curve`] asks further.
/// A pair of kinds with no arm is `Unread`. Of the pairs of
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
    coaxial_read(a, b, extent, band).map(|(read, _)| read)
}

/// **Whether two carriers touch along a curve, and along which**: the one
/// question, whatever answers it. In turn:
///
/// 1. a ball or a rod beside a torus, by its radius and its place, which
///    costs no reading of their gap
///    ([`torus::shown_off_every_tube_circle`]);
/// 2. the parallels of a common axis ([`coaxial_tangent`]);
/// 3. two tori, or a cone and a torus, on two axes, by the pair's critical
///    gap ([`torus::tangent_nowhere`]). One that closes, or is not decided,
///    leaves the pair [`CoaxialRead::Unread`].
///
/// **What it leaves on the record.** That a torus and another curved carrier
/// touch along no curve has one proof by each of the three, and a box may take
/// another of them than its members do: a tilt of the axes that the box leaves
/// open is no matter to a gap that is clear however they stand. So the record
/// holds that answer alone. Any other answer, and a refusal, leaves what it read.
///
/// # Errors
///
/// As [`coaxial_tangent`]. A gap left undecided is no refusal: the pair is
/// `Unread`, and the escalation is on the record.
pub fn tangent_curve<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<CoaxialRead<CoaxialTangent<T>>, SectionError> {
    if torus::shown_off_every_tube_circle(a, b, band) {
        return Ok(CoaxialRead::NoCurve);
    }
    let many_proofs = coaxial_arm(a.kind(), b.kind()).is_some_and(|arm| !parallels_alone(arm));
    let alone = |read: &Result<_, _>| many_proofs && matches!(read, Ok(CoaxialRead::NoCurve));
    let read = geom_core::k_stats::step(
        "the carriers touch along no curve by a proof that holds however their axes stand",
        || {
            let (read, axes) = coaxial_read(a, b, extent, band)?;
            let nowhere =
                matches!(axes, Axes::Two) && matches!(torus::tangent_nowhere(a, b, band), Ok(true));
            Ok(if nowhere { CoaxialRead::NoCurve } else { read })
        },
        alone,
    );
    if alone(&read) {
        geom_core::k_stats::answered(torus::TorusPairRead::NoCurve, Sign::Positive);
    }
    read
}

/// [`coaxial_tangent`], and how the pair's axes stand.
fn coaxial_read<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    extent: geom_core::Lever<T>,
    band: Band,
) -> Result<(CoaxialRead<CoaxialTangent<T>>, Axes), SectionError> {
    let CoaxialTouches {
        mut circles,
        meet_elsewhere,
        axes,
    } = coaxial_touches(a, b, Nappes::Both, extent, band)?;
    if circles.is_empty() {
        let alone = coaxial_arm(a.kind(), b.kind()).is_some_and(parallels_alone);
        let none = alone || matches!(axes, Axes::One | Axes::Nowhere);
        let read = if none {
            CoaxialRead::NoCurve
        } else {
            CoaxialRead::Unread
        };
        return Ok((read, axes));
    }
    if meet_elsewhere || circles.len() > 1 {
        return Ok((CoaxialRead::Unread, axes));
    }
    let parting = Meridian::of(a, b).map(|m| m.parting());
    let along = circles.pop().zip(parting);
    let read = along.map_or(CoaxialRead::Unread, |((circle, margin), parting)| {
        CoaxialRead::Along(CoaxialTangent {
            circle,
            margin,
            parting,
        })
    });
    Ok((read, axes))
}

/// **A parallel that a coaxial pair is tangent along if it is along any
/// there**, placed and not read: one, or one to each nappe of a cone.
#[derive(Clone, Debug)]
pub(crate) struct PlacedParallel<'a, T: Real> {
    walls: (&'a Surface<T>, &'a Surface<T>),
    nappes: Nappes,
    parallel: geom::cover::Core<T>,
    /// The frame of the wall whose axis the parallel is about.
    frame: geom::Frame<T>,
}

impl<T: Real> PlacedParallel<'_, T> {
    /// The parallel as a circle; `None` where it has no radius.
    pub(crate) fn circle(&self) -> Option<Curve3<T>> {
        Some(Curve3::Circle(geom::Circle::new(
            self.frame.with_origin(self.parallel.axis.origin),
            Size::new(self.parallel.radius).ok()?,
        )))
    }

    /// The circle that the pair is tangent along there, as
    /// [`coaxial_tangent`] gives it, or, of a cone, with its other nappe
    /// left unread: a torus that touches one nappe has its circle there
    /// however it stands to the other, and that circle says nothing of
    /// where else the two meet.
    ///
    /// # Errors
    ///
    /// As [`coaxial_tangent`], the readings of a nappe not asked about left
    /// out.
    pub(crate) fn read(
        &self,
        extent: geom_core::Lever<T>,
        band: Band,
    ) -> Result<Option<(Curve3<T>, SharedCurveTag)>, SectionError>
    where
        T: Decide,
    {
        let (a, b) = self.walls;
        if self.nappes == Nappes::Both {
            let tangent = coaxial_tangent(a, b, extent, band)?;
            return Ok(tangent
                .along()
                .map(|tangent| (tangent.circle, SharedCurveTag::Sided)));
        }
        let touches = coaxial_touches(a, b, self.nappes, extent, band)?;
        let one = touches.circles.into_iter().next();
        Ok(one.map(|(circle, _)| (circle, SharedCurveTag::SidedBeside)))
    }
}

/// The parallels [`shared_curves`](crate::shared_curves()) lists for a pair
/// with an arm: its touch sites, and for a plane the one on the side of the
/// torus that it stands on.
pub(crate) fn placed_parallels<'a, T: Decide>(
    a: &'a Surface<T>,
    b: &'a Surface<T>,
) -> Vec<PlacedParallel<'a, T>> {
    let Some(meridian) = Meridian::of(a, b) else {
        return Vec::new();
    };
    let placed = |p, nappes| PlacedParallel {
        walls: (a, b),
        nappes,
        parallel: meridian.parallel(p),
        frame: meridian.frame,
    };
    match meridian.profiles {
        Profiles::Straight((c, r), Straight::Level { height }) => {
            let side = (height - c.y).select_le_zero(-r, r);
            vec![placed(Point2::new(c.x, c.y + side), Nappes::Both)]
        }
        Profiles::Straight(_, Straight::Rays { .. }) => meridian
            .sites()
            .into_iter()
            .zip([true, false])
            .map(|(site, opens)| placed(site, Nappes::One { opens }))
            .collect(),
        Profiles::Circles(_) | Profiles::Straight(_, Straight::Wall(_)) => meridian
            .sites()
            .into_iter()
            .map(|site| placed(site, Nappes::Both))
            .collect(),
    }
}

/// Which of a cone's nappes a reading takes; every other pair reads as
/// one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Nappes {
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
    /// What is read of the pair's axes.
    pub(super) axes: Axes,
}

/// What a coaxial reading says of a pair's axes.
#[derive(Clone, Copy, Debug)]
pub(super) enum Axes {
    /// Decided on one, so that the two touch along parallels and no other
    /// curve.
    One,
    /// Two tori, or a cone and a torus, not decided on one: a tilt may be
    /// undecided.
    Two,
    /// Not on one, and by the pair's critical gap tangent nowhere, however
    /// they stand ([`torus::TorusGap::Transverse`]).
    Nowhere,
    /// Nothing that says of every curve.
    Unsaid,
}

impl Axes {
    /// One where `on_axis`, and otherwise not said.
    const fn one(on_axis: bool) -> Self {
        if on_axis { Self::One } else { Self::Unsaid }
    }

    /// Of a ball or a rod and a torus, by the critical gap their pose
    /// decides.
    const fn by_gap<T: Real>(on_axis: bool, gap: torus::TorusGap<T>) -> Self {
        match (on_axis, gap) {
            (true, _) => Self::One,
            (false, torus::TorusGap::Transverse) => Self::Nowhere,
            (false, torus::TorusGap::Tangent { .. }) => Self::Unsaid,
        }
    }
}

impl<T: Real> CoaxialTouches<T> {
    /// None, and nothing said of the pair's axes ([`Axes::Unsaid`]).
    pub(super) fn unsaid() -> Self {
        Self::alone(None, Axes::Unsaid)
    }

    /// None, of a pair on two axes ([`Axes::Two`]).
    pub(super) fn on_two_axes() -> Self {
        Self::alone(None, Axes::Two)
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
                let on_axis = matches!(p.stance(), CsStance::Coaxial { .. });
                (
                    p.tangent_circle().zip(p.tangent_margin()),
                    Axes::one(on_axis),
                )
            }
            None => (None, Axes::Unsaid),
        },
        Some(CoaxialArm::SphereTorus) => match SphereTorusPose::decide(a, b, band) {
            Some(pose) => {
                let p = pose?;
                let on_axis = matches!(p.stance(), StStance::Coaxial { .. });
                let axes = Axes::by_gap(on_axis, p.gap());
                (p.tangent_parallel()?.zip(p.tangent_margin()), axes)
            }
            None => (None, Axes::Unsaid),
        },
        Some(CoaxialArm::CylinderTorus) => match CylinderTorusPose::decide(a, b, band) {
            Some(pose) => {
                let p = pose?;
                let on_axis = matches!(p.stance(), CtStance::Coaxial { .. });
                let axes = Axes::by_gap(on_axis, p.gap());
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
                Err(SectionError::RoutesToGeneralRung { .. }) => Ok(CoaxialTouches::unsaid()),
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
        return Ok(CoaxialTouches::unsaid());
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
    /// A plane's: across the axis, where the plane is square to it, and
    /// `height` its origin's, which is the plane's own only there.
    Level { height: T },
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
    /// The frame of the wall whose axis it is.
    frame: geom::Frame<T>,
    profiles: Profiles<T>,
}

impl<T: Decide> Meridian<T> {
    /// The pair's meridian, either order; `None` for a pair with no arm.
    fn of(a: &Surface<T>, b: &Surface<T>) -> Option<Self> {
        coaxial_arm(a.kind(), b.kind())?;
        let of_kind = |kinds: &[SurfaceKind]| {
            let side = [a, b].into_iter().find(|s| kinds.contains(&s.kind()))?;
            side.axis_line().zip(side.frame())
        };
        let (axis, frame) = of_kind(&[SurfaceKind::Torus])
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
            Surface::Plane { frame } => Some(Straight::Level {
                height: height(frame.origin()),
            }),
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
        Some(Self {
            axis,
            frame,
            profiles,
        })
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
            Profiles::Straight((c, r), Straight::Level { .. }) => {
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
