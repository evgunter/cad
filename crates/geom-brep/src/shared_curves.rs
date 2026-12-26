//! **Which closed-form curves two walls may share, and what each is**: a
//! line or a circle that both hold, a tangency or one component of a
//! crossing.
//!
//! [`shared_curves`] lists them for a pair of any two kinds, each *placed*
//! and not read. Whether the walls hold one is asked of it at a band
//! ([`SharedCurve::read`]), so a reader that holds an edge asks first which
//! of them the edge lies on, and a curve that the pair leaves undecided
//! refuses no edge that runs elsewhere. Nothing here says which is asked
//! first: a reader that gets no answer of one goes on to the next, and one
//! undecided is an answer only where no other is read.
//!
//! [`curve_kinds`] is the one place that says which kinds of surface share
//! which. It matches every pair of kinds with no arm for the rest, so a new
//! kind of surface does not compile until its pairs are written there, those
//! that share nothing among them.
//!
//! These are the curves of a tangent pair and of a pair on one axis. A
//! section of any other pose, closed form or not, is the section readings'
//! ([`crate::pair_section()`]), and a pair that shares none of these is no
//! pair that does not meet.

use geom::{Curve3, Line, Surface, SurfaceKind};
use geom_core::{Band, Decide, Indeterminate, Lever, Point3, Real};

use crate::coaxial_cones::{ConesCircle, coaxial_cones_circle};
use crate::extent::ExtentBall;
use crate::intersect::SectionError;
use crate::locus::{TangentLocus, TangentLocusError, placed_tangent_line, tangent_locus};
use crate::pair_section::coaxial::{PlacedParallel, placed_parallels};
use crate::section_circle::{PlacedCircle, joint_section_circles, leg_circle, section_circle_at};
use crate::shared_ruling::{TouchingRuling, shared_ruling};

/// **How two walls meet along a curve that they share**, and what that says
/// of the walls away from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedCurveTag {
    /// They are tangent along it and meet nowhere else, **and each whole
    /// wall lies in one closed side of the other**. The Boolean may glue on
    /// it: its cover of a glued tangency reads the side off the pair, and
    /// not off the faces. Its doors take the two types that hold this
    /// promise and no curve of another tag: [`TangentLocus`] and
    /// [`crate::CoaxialTangent`], which this crate alone builds.
    Sided,
    /// They are tangent along it, and beside it each lies in one closed side
    /// of the other. **Farther off they may meet again**: a cone's other
    /// nappe may cross the wall that this one touches, and is not read. A
    /// reader of the whole pair asks [`crate::coaxial_tangent`].
    SidedBeside,
    /// They are tangent along it, and **nothing is said of sides**: they may
    /// cross through each other at points of the curve itself.
    Touching,
    /// They cross along it.
    Crossing,
}

/// The kinds of curve that [`curve_kinds`] tells apart, each with its own
/// reading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CurveKind {
    /// The ruling a plane and a cylinder, or two cylinders, are tangent
    /// along ([`crate::tangent_locus`]).
    Ruling,
    /// The parallel that a pair about one axis is tangent along, one to a
    /// nappe of a cone ([`crate::coaxial_tangent`]).
    Parallel(CoaxialArm),
    /// The section circle that two legs of a pipe touch along.
    Leg,
    /// The section circles where a taper, a ball or a flare meets a bend.
    Joint,
    /// The ruling that a cone and its partner are tangent along.
    ConeRuling,
    /// The circle that two cones on one axis cross in.
    ConesCircle,
}

/// The pose that a pair about one axis is read by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CoaxialArm {
    /// A cylinder and a sphere.
    CylinderSphere,
    /// A sphere and a torus.
    SphereTorus,
    /// A cylinder and a torus.
    CylinderTorus,
    /// Two tori.
    TorusTorus,
    /// A plane and a torus.
    PlaneTorus,
    /// A cone and a sphere.
    ConeSphere,
    /// A cone and a torus.
    ConeTorus,
}

/// **The kinds of closed-form curve that walls of kinds `a` and `b` may
/// share**, in either order; empty where there are none.
#[must_use]
pub const fn curve_kinds(a: SurfaceKind, b: SurfaceKind) -> &'static [CurveKind] {
    use CoaxialArm as Arm;
    use CurveKind::{ConeRuling, ConesCircle, Joint, Leg, Parallel, Ruling};
    use SurfaceKind::{Approx, Cone, Cylinder, Nurbs, Plane, Sphere, Spheroid, Spindle, Torus};
    match (a, b) {
        (Plane, Cylinder) | (Cylinder, Plane | Cylinder) => &[Ruling],
        (Plane, Cone) | (Cylinder, Cone) | (Cone, Plane | Cylinder) => &[ConeRuling],
        (Cone, Cone) => &[ConeRuling, ConesCircle],
        (Plane, Torus) | (Torus, Plane) => &[Parallel(Arm::PlaneTorus)],
        (Cylinder, Sphere) | (Sphere, Cylinder) => &[Parallel(Arm::CylinderSphere)],
        (Cone, Sphere) | (Sphere, Cone) => &[Parallel(Arm::ConeSphere)],
        (Cone, Torus) | (Torus, Cone) => &[Parallel(Arm::ConeTorus), Joint],
        (Cylinder, Torus) | (Torus, Cylinder) => &[Parallel(Arm::CylinderTorus), Leg],
        (Sphere, Torus) | (Torus, Sphere) => &[Parallel(Arm::SphereTorus), Leg, Joint],
        (Torus, Torus) => &[Parallel(Arm::TorusTorus), Leg, Joint],
        // Two planes, a plane and a sphere, and two spheres meet in curves
        // that are their section's; on the others no closed form is read.
        (Plane, Plane | Sphere) | (Sphere, Plane | Sphere) => &[],
        (
            Spheroid | Spindle | Nurbs | Approx,
            Plane | Cylinder | Cone | Sphere | Spheroid | Torus | Spindle | Nurbs | Approx,
        )
        | (Plane | Cylinder | Cone | Sphere | Torus, Spheroid | Spindle | Nurbs | Approx) => &[],
    }
}

/// **What an edge is printed on, as far as it says which curve is asked
/// for.** Two walls may share several curves of one kind, and an arc or a
/// piece alone may stand nearer to one than its neighbour does, so all of it
/// but `middle` is read off the printed carrier: every piece of one carrier
/// states the same.
#[derive(Clone, Copy, Debug)]
pub struct Beside<T: Real> {
    /// The centre of the circle printed, or a point of the plane that a
    /// curve printed as no circle lies in.
    pub center: Point3<T>,
    /// The line printed, where it is one.
    pub line: Option<Line<T>>,
    /// The edge's own middle, where a reading is levered and nothing chosen
    /// that a line printed can choose.
    pub middle: Point3<T>,
}

/// **A closed-form curve that two walls share if they share any there**
/// ([`shared_curves`]), placed and not read.
#[derive(Clone, Debug)]
pub struct SharedCurve<'a, T: Real> {
    placed: Placed<'a, T>,
    kind: CurveKind,
    /// Whether it stands where the edge is printed, because the walls alone
    /// may not say where.
    as_printed: bool,
    curve: Curve3<T>,
}

/// What a [`SharedCurve`] is read by.
#[derive(Clone, Debug)]
enum Placed<'a, T: Real> {
    Ruling(&'a Surface<T>, &'a Surface<T>, ExtentBall<T>),
    Parallel(PlacedParallel<'a, T>, Lever<T>),
    Section(PlacedCircle<T>),
    ConeRuling(TouchingRuling<T>),
    Cones(ConesCircle<T>),
}

/// Why a [`SharedCurve`] gives no answer.
#[derive(Debug)]
pub enum CurveUnread {
    /// A reading in the band.
    Undecided(Indeterminate),
    /// The pose reading's refusal, which no band answers.
    Refused(SectionError),
}

impl From<Indeterminate> for CurveUnread {
    fn from(source: Indeterminate) -> Self {
        Self::Undecided(source)
    }
}

impl<T: Real> SharedCurve<'_, T> {
    /// The curve, where one wall at least holds it.
    #[must_use]
    pub const fn curve(&self) -> &Curve3<T> {
        &self.curve
    }

    /// Which kind of curve it is, which says what its reading asks.
    #[must_use]
    pub const fn kind(&self) -> CurveKind {
        self.kind
    }

    /// **Whether it stands where the edge is printed**, and not where the
    /// walls alone place it: two bends that part slowly enough hold one at
    /// every place between them. Where the edge lies on a curve that the
    /// walls place, that one is taken before this, so that a joint does not
    /// follow its print from one round trip to the next.
    #[must_use]
    pub const fn as_printed(&self) -> bool {
        self.as_printed
    }

    /// **The curve where both walls hold it, and how they meet along it**;
    /// `None` where they do not hold it. It is the curve that the reading
    /// certifies, which is [`Self::curve`]'s to within what the reading
    /// leaves.
    ///
    /// # Errors
    ///
    /// A reading in the band, or a pose reading that refuses.
    pub fn read(&self, band: Band) -> Result<Option<(Curve3<T>, SharedCurveTag)>, CurveUnread>
    where
        T: Decide,
    {
        Ok(match &self.placed {
            Placed::Ruling(a, b, reach) => match tangent_locus(a, b, *reach, band) {
                Ok(TangentLocus::Line { line, .. }) => {
                    Some((Curve3::Line(line), SharedCurveTag::Sided))
                }
                // Axes read apart have no ruling to touch along.
                Err(
                    TangentLocusError::NotTangent { .. } | TangentLocusError::Unsupported { .. },
                ) => None,
                Err(TangentLocusError::Escalated(margin)) => return Err(margin.reading().into()),
            },
            Placed::Parallel(parallel, extent) => match parallel.read(*extent, band) {
                Ok(found) => found,
                Err(SectionError::Escalated(margin)) => return Err(margin.reading().into()),
                Err(refused) => return Err(CurveUnread::Refused(refused)),
            },
            Placed::Section(circle) => circle.shared(band)?,
            Placed::ConeRuling(ruling) => ruling
                .shared(band)?
                .map(|line| (Curve3::Line(line), SharedCurveTag::Touching)),
            Placed::Cones(circle) => circle
                .shared(band)?
                .map(|circle| (circle, SharedCurveTag::Crossing)),
        })
    }
}

/// **The closed-form curves that walls `a` and `b` may share**, of every
/// kind that theirs can ([`curve_kinds`]), in either order of the walls and
/// in no order of their own. `beside` is what an edge is printed on, which
/// chooses where the walls hold several of one kind that are not listed
/// each, and a kind whose place the pose does not name is left out; `reach`
/// holds the edge, and `extent` is how far its faces run, from above, for a
/// pose that builds on its Zero.
#[must_use]
pub fn shared_curves<'a, T: Decide>(
    a: &'a Surface<T>,
    b: &'a Surface<T>,
    beside: &Beside<T>,
    reach: ExtentBall<T>,
    extent: Lever<T>,
) -> Vec<SharedCurve<'a, T>> {
    let mut curves = Vec::new();
    for &kind in curve_kinds(a.kind(), b.kind()) {
        let mut push = |curve: Curve3<T>, placed, as_printed| {
            // A pose that names no place gives a curve of no number: two
            // tori about one axis span no plane, two cylinders about one no
            // side.
            let stands = (curve.eval(T::zero()) - Point3::origin()).norm();
            if !stands.is_poison() {
                curves.push(SharedCurve {
                    placed,
                    kind,
                    as_printed,
                    curve,
                });
            }
        };
        match kind {
            CurveKind::Ruling => {
                if let Some(line) = placed_tangent_line(a, b, reach) {
                    push(Curve3::Line(line), Placed::Ruling(a, b, reach), false);
                }
            }
            CurveKind::Parallel(_) => {
                for parallel in placed_parallels(a, b) {
                    if let Some(circle) = parallel.circle() {
                        push(circle, Placed::Parallel(parallel, extent), false);
                    }
                }
            }
            CurveKind::Leg => {
                let stated = section_circle_at(a, b, beside.center);
                for (circle, as_printed) in [(leg_circle(a, b), false), (stated, true)] {
                    if let Some(circle) = circle {
                        push(circle.circle().clone(), Placed::Section(circle), as_printed);
                    }
                }
            }
            CurveKind::Joint => {
                for circle in joint_section_circles(a, b) {
                    push(circle.circle().clone(), Placed::Section(circle), false);
                }
            }
            CurveKind::ConeRuling => {
                if let Some(ruling) = shared_ruling(a, b, beside, reach) {
                    let line = Curve3::Line(ruling.line());
                    push(line, Placed::ConeRuling(ruling), false);
                }
            }
            CurveKind::ConesCircle => {
                if let Some(circle) = coaxial_cones_circle(a, b, beside.center, reach) {
                    push(circle.circle().clone(), Placed::Cones(circle), false);
                }
            }
        }
    }
    curves
}
