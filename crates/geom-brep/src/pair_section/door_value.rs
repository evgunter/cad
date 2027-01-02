//! **The cone pairs the value reads elsewhere, listed on the value
//! through their door** ([`ClosedDoor::on_the_value`]): a sphere centred
//! on a cone's axis, a torus sharing it, and two cones of one aperture on
//! parallel axes. [`super::pair_section`] decides each pose and answers
//! its door ([`super::SectionRead::Elsewhere`]); a reader that carries
//! the pair's components (the Boolean's section table) asks the door for
//! them here, so the pose is decided once, where the value decided it,
//! and read by the closed form the door names.
//!
//! - **A sphere on a cone's axis** ([`ClosedDoor::ConeSphereCoaxial`],
//!   [`crate::cone_sphere_section`]) and **a torus sharing it**
//!   ([`ClosedDoor::ConeTorusCoaxial`], [`crate::cone_torus_section`])
//!   meet the double cone in circles about the common axis, each one
//!   loop, the whole circle ([`ClassCarrier::Closed`]), winding about the
//!   cone (it meets every generator once) and, for a torus, about the
//!   torus too, as a coaxial cylinder's parallels do. The closed form
//!   reads its rows at the bounded side's ball levered from the apex,
//!   which holds every circle, whatever the region. A crossing circle is
//!   listed whatever the region. A tangent circle is classification data
//!   ([`ClassCarrier::Tangent`]), and it is listed, and the reach row that
//!   decided it stands among the section's verdicts, only where the
//!   region is not decided clear of the circle's own ball
//!   ([`super::locus_listed`]), each circle with its own row: one past
//!   the region lies past every face the operation holds. A partner
//!   through the apex (a root station at it, decided `Zero`) is an apex
//!   touch, the cone's form definite on the partner's tangent plane there
//!   (a sphere centred on the axis is square to it at the apex): a point
//!   with no carrier ([`NoCarrier::ApexTouch`]), its station's margin the
//!   apex coincidence, named by that row
//!   ([`Coincident::SphereThroughApex`],
//!   `SectionPoseRead::ConeSphereStation`;
//!   [`Coincident::TorusThroughApex`],
//!   `SectionPoseRead::ConeTorusStation`), listed whatever the region.
//! - **Two cones of one aperture on parallel axes**
//!   ([`ClosedDoor::ConeConeParallel`]) meet in one plane's conic on
//!   either ([`super::cones::parallel_plane`]: the plane computed, its
//!   rounding charged), read on the first cone over the region as plane
//!   × cone is ([`crate::plane_cone_section`], [`super::plane_cone`]): an
//!   ellipse or an axis-normal circle is one loop winding about both
//!   cones, listed where the region reaches it; a parabola or a
//!   hyperbola has no carrier ([`NoCarrier::Parabola`],
//!   [`NoCarrier::Hyperbola`]), its branches listed by their vertices, so
//!   the carry refuses by name. Where the plane holds both apexes the
//!   cones share the ruling through them, which no component describes:
//!   refused ([`SectionError::Pinched`], `ConeDecision::ParallelApexGap`), as is a
//!   conic the plane × cone reading types otherwise than the charged
//!   discriminant (`ConeDecision::ParallelConicType`).
//!
//! No coincidence of the coaxial or parallel pose is listed among the
//! verdicts: the door's own pose rows are not the section's, and the
//! Boolean records none for these pairs.

use geom::{Curve3, Surface};
use geom_core::{Band, Decide, Point3, Real, Sign};

use super::cylinders::closed_form_ball;
use super::{
    ClassCarrier, ClosedDoor, Coincident, ComponentEnds, ComponentShape, Components, NoCarrier,
    PairPose, PairSection, PairSide, SectionComponent, SectionDecision, ZeroVerdict, side_ball,
};
use crate::ExtentBall;
use crate::extent::Reach;
use crate::intersect::{
    BOTH_NAPPES, CoaxialConeRows, ConeSphereSection, OpenConic, PlaneConeSection, SectionError,
    SectionPoseRead, cone_sphere_section_read, cone_torus_section_read, plane_cone_section_read,
};

/// **What a pair the value reads elsewhere was listed from**: the
/// closed form its door reads.
#[derive(Clone, Debug)]
pub enum DoorForm<T: Real> {
    /// Circles about the common axis of a cone and a sphere or a torus.
    Circles,
    /// One plane's conic on the first cone of two of one aperture on
    /// parallel axes, as the plane × cone reading read it.
    PlaneConic(PlaneConeSection<T>),
}

/// **A cone pair the value reads elsewhere, listed through its door**
/// ([`ClosedDoor::on_the_value`]).
#[derive(Clone, Debug)]
pub struct DoorPose<T: Real> {
    door: ClosedDoor,
    first: Surface<T>,
    second: Surface<T>,
    ball: ExtentBall<T>,
    form: DoorForm<T>,
}

impl<T: Real> DoorPose<T> {
    /// The door the value named.
    pub fn door(&self) -> &ClosedDoor {
        &self.door
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        (&self.first, &self.second)
    }

    /// **A ball holding every section point the components describe**:
    /// the sphere's or the torus's own, or the region the parallel
    /// cones' conic was read over.
    pub fn ball(&self) -> ExtentBall<T> {
        self.ball
    }

    /// The closed form the components were listed from.
    pub fn form(&self) -> &DoorForm<T> {
        &self.form
    }
}

impl ClosedDoor {
    /// **The section of `a` and `b` on the value, listed from this door's
    /// closed form** (module docs), `a` and `b` in the order the value was
    /// asked of: `None` for a door that lists no components (two planes,
    /// and a pair no reading classifies), which stay read elsewhere.
    /// `region` is the operation's: the parallel cones' conic is read over
    /// it; the coaxial doors read their rows at their bounded side's
    /// ball, and `region` only to list a tangent circle where it is not
    /// decided clear of it (module docs).
    ///
    /// # Errors
    ///
    /// The closed form's refusals; [`SectionError::NoRegion`] for the
    /// parallel cones asked with no region; [`SectionError::Pinched`]
    /// where the parallel cones share a ruling, or the conic's two
    /// readings disagree on its type.
    pub fn on_the_value<T: Decide>(
        &self,
        a: &Surface<T>,
        b: &Surface<T>,
        region: Option<ExtentBall<T>>,
        band: Band,
    ) -> Option<Result<PairSection<T>, SectionError>> {
        match *self {
            Self::ConeSphereCoaxial { cone } => {
                Some(coaxial(self, (a, b), cone, Partner::Sphere, region, band))
            }
            Self::ConeTorusCoaxial { cone } => {
                Some(coaxial(self, (a, b), cone, Partner::Torus, region, band))
            }
            Self::ConeConeParallel => Some(
                region
                    .ok_or(SectionError::NoRegion {
                        pair: "two cones of one aperture on parallel axes",
                    })
                    .and_then(|region| parallel(self, (a, b), region, band)),
            ),
            Self::PlanePlane | Self::Unclassified { .. } => None,
        }
    }
}

/// The bounded side of a coaxial door.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Partner {
    Sphere,
    Torus,
}

/// **A sphere or a torus on a cone's axis, on the value** (module docs).
fn coaxial<T: Decide>(
    door: &ClosedDoor,
    (a, b): (&Surface<T>, &Surface<T>),
    cone_side: PairSide,
    partner: Partner,
    region: Option<ExtentBall<T>>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let (cone, other) = (cone_side.of([a, b]), cone_side.other().of([a, b]));
    let apex = cone.cone().map_or_else(
        || unreachable!("a coaxial door reads its cone"),
        geom::Cone::apex,
    );
    let ball = side_ball(other);
    let lever = ball.lever_from(apex);
    // `[the cone's, the partner's]` in the order the pair was asked of.
    let order = |[on_cone, on_partner]: [bool; 2]| match cone_side {
        PairSide::First => [on_cone, on_partner],
        PairSide::Second => [on_partner, on_cone],
    };
    let winds = order([true, partner == Partner::Torus]);
    let ring = |carrier| SectionComponent::closed_form(ComponentShape::Loop, winds, None, carrier);
    let (crossing, tangent, rows, row): (Vec<Curve3<T>>, Vec<Curve3<T>>, CoaxialConeRows, _) =
        match partner {
            Partner::Sphere => {
                let (section, rows) = cone_sphere_section_read(cone, other, lever, band)?;
                let (crossing, tangent) = match section {
                    ConeSphereSection::CoaxialCircles(circles) => (circles, Vec::new()),
                    ConeSphereSection::TangentCircle(circle) => (Vec::new(), vec![circle]),
                    ConeSphereSection::Empty => (Vec::new(), Vec::new()),
                };
                (
                    crossing,
                    tangent,
                    rows,
                    SectionPoseRead::ConeSphereReach.erased(),
                )
            }
            Partner::Torus => {
                let (section, rows) =
                    cone_torus_section_read(cone, other, &BOTH_NAPPES, lever, band)?;
                (
                    section.crossing,
                    section.tangent,
                    rows,
                    SectionPoseRead::ConeTorusReach.erased(),
                )
            }
        };
    // Each tangent circle beside the row that decided it, one per circle
    // in the same order (`CoaxialConeRows::tangent`): a circle the region
    // is decided clear of is not listed, and its tangency goes with it.
    // The rows stay read at the side's ball.
    debug_assert_eq!(
        tangent.len(),
        rows.tangent.len(),
        "the closed form decides one reach row per tangent circle"
    );
    let (tangent, mut decided): (Vec<_>, Vec<ZeroVerdict>) = tangent
        .into_iter()
        .zip(rows.tangent.iter().map(|&margin| ZeroVerdict {
            decision: SectionDecision::Tangency(row),
            margin,
        }))
        .filter(|(c, _)| super::locus_listed(region, closed_form_ball(c), band))
        .unzip();
    let mut components: Vec<SectionComponent<T>> = crossing
        .into_iter()
        .map(|c| ring(ClassCarrier::Closed(c)))
        .chain(tangent.into_iter().map(|c| ring(ClassCarrier::Tangent(c))))
        .collect();
    if let Some(margin) = rows.apex {
        decided.push(ZeroVerdict {
            // Named by the row it was decided on, the closed form's root
            // station at the apex.
            decision: SectionDecision::Coincidence(match partner {
                Partner::Sphere => Coincident::SphereThroughApex,
                Partner::Torus => Coincident::TorusThroughApex,
            }),
            margin,
        });
        components.push(SectionComponent::closed_form(
            ComponentShape::Point,
            [false, false],
            Some(apex),
            ClassCarrier::Unminted(NoCarrier::ApexTouch),
        ));
    }
    Ok(PairSection {
        lever: crate::uniform_curvature_arm(other),
        pose: PairPose::Door(DoorPose {
            door: door.clone(),
            first: a.clone(),
            second: b.clone(),
            ball,
            form: DoorForm::Circles,
        }),
        decided,
        components: Components::Counted(components),
        nodes: Vec::new(),
        node_sets: Vec::new(),
        joints: Vec::new(),
    })
}

/// **Two cones of one aperture on parallel axes, on the value** (module
/// docs): their common plane's conic on `a`, read over `region`.
fn parallel<T: Decide>(
    door: &ClosedDoor,
    (a, b): (&Surface<T>, &Surface<T>),
    region: ExtentBall<T>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let plane = super::cones::parallel_plane(a, b, region, band)?;
    if plane.apex_gap.sign == Sign::Zero {
        return Err(SectionError::Pinched {
            predicate: super::ConeDecision::ParallelApexGap.erased(),
        });
    }
    let (section, _) = plane_cone_section_read(&plane.site, a, &Reach::Ball(region), band)?;
    let apex = |s: &Surface<T>| {
        s.cone().map_or_else(
            || unreachable!("two cones read their apexes"),
            geom::Cone::apex,
        )
    };
    let lever = region.lever_from(apex(a)).max(region.lever_from(apex(b)));
    let open = |why| {
        move |vertex: Point3<T>| {
            SectionComponent::closed_form(
                ComponentShape::Open {
                    ends: ComponentEnds::cut(),
                },
                [false, false],
                Some(vertex),
                ClassCarrier::Unminted(why),
            )
        }
    };
    let mistyped = || SectionError::Pinched {
        predicate: super::ConeDecision::ParallelConicType.erased(),
    };
    let components: Vec<SectionComponent<T>> = match (&section, plane.conic.sign) {
        (
            PlaneConeSection::TiltedEllipse(c) | PlaneConeSection::AxisNormalCircle(c),
            Sign::Negative,
        ) => super::locus_listed(Some(region), closed_form_ball(c), band)
            .then(|| {
                SectionComponent::closed_form(
                    ComponentShape::Loop,
                    [true, true],
                    None,
                    ClassCarrier::Closed(c.clone()),
                )
            })
            .into_iter()
            .collect(),
        (PlaneConeSection::OpenConic(conic), Sign::Zero | Sign::Positive) => {
            let why = match conic.conic() {
                OpenConic::Parabola => NoCarrier::Parabola,
                OpenConic::Hyperbola => NoCarrier::Hyperbola,
            };
            conic.vertices().into_iter().map(open(why)).collect()
        }
        // The plane stands off both apexes across its rounding, so the
        // reading takes no apex lane; and a conic the charged
        // discriminant types otherwise is one the rounding could flip.
        (
            PlaneConeSection::TiltedEllipse(_)
            | PlaneConeSection::AxisNormalCircle(_)
            | PlaneConeSection::OpenConic(_),
            _,
        )
        | (
            PlaneConeSection::ApexLinePair { .. }
            | PlaneConeSection::ApexTangentLine(_)
            | PlaneConeSection::ApexPoint(_),
            _,
        ) => return Err(mistyped()),
    };
    Ok(PairSection {
        lever,
        pose: PairPose::Door(DoorPose {
            door: door.clone(),
            first: a.clone(),
            second: b.clone(),
            ball: region,
            form: DoorForm::PlaneConic(section),
        }),
        decided: Vec::new(),
        components: Components::Counted(components),
        nodes: Vec::new(),
        node_sets: Vec::new(),
        joints: Vec::new(),
    })
}
