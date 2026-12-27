//! **Plane × cone on the section value**: every pose read once through
//! the pair's closed form ([`crate::plane_cone_section`]) over the region
//! its reader hands, and its components listed from it.
//!
//! A plane has no bounded side and a cone none either, so the pair is
//! read over its region alone (C3), as plane × cylinder is
//! ([`super::conic_pairs`]): a loop clear of the region is not listed,
//! and a line is the span of it the region holds. The section table hands
//! the region the pair's own faces can share, as a cover
//! ([`Reach::Region`], [`super::pair_section_over`]): the closed form
//! reads its window along the cone's axis from the apex, so an apex that
//! no face of the pair reaches (a frustum's) stands that window's near end
//! off every point the reading covers, and the apex is held, a node, only
//! where the cover does not stand clear of it. A caller with a ball
//! ([`Reach::Ball`], [`super::pair_section`]) reads the ball.
//!
//! - **The axis-normal circle and the tilted ellipse** are one loop
//!   each, the whole closed curve ([`ClassCarrier::Closed`]), winding
//!   about the cone (it meets every generator once) and naming no
//!   witness: a loop is cleared on the cone's face by its winding, as a
//!   tilted ellipse on a cylinder is.
//! - **A plane through the apex cutting the cone** holds two generators
//!   crossing at the apex. Where the region holds the apex it is a node
//!   (C5, [`SectionNode`]): its normal the plane's, its tangent lines
//!   the two generators, and four arcs leave it, each a generator's ray
//!   from the apex to the region's boundary ([`ClassCarrier::Span`],
//!   its node end named). Where the region stands clear of the apex,
//!   each generator is the span of its line the region holds, a cut
//!   line and no node. The apex is the node cone pairs list where the
//!   apex lies on the partner (`cones`'s `ConeStance::Node`): the plane
//!   is its own tangent plane, and the generators are the cone's rulings
//!   in it.
//! - **A plane through the apex tangent to the cone** touches it along
//!   one generator: classification data, that generator cut by the
//!   region with no carrier ([`NoCarrier::Tangent`]), the row that
//!   decided it (`SectionPoseRead::PlaneConeApexSection`) among the section's verdicts
//!   where the region reaches the generator, and neither past it.
//! - **A plane through the apex clearing the cone** meets it at the apex
//!   alone: a point with no carrier ([`NoCarrier::ApexTouch`]), where
//!   the region holds it.
//! - **A parabola or a hyperbola** has no curve kind (C1): each branch
//!   the region holds a part of is its arc over the region
//!   ([`crate::ConicBranch::arc_over`]), an exact rational quadratic
//!   stored as a NURBS curve ([`ClassCarrier::Span`]), cut at both ends.
//!   Where that arc does not mint, the branch is listed by its vertex
//!   with no carrier ([`NoCarrier::Parabola`], [`NoCarrier::Hyperbola`]),
//!   and the carry refuses by name.
//!
//! The apex lane's rows decided `Zero` stand among the section's
//! verdicts: the apex on the plane (`SectionPoseRead::PlaneConeApex`, the cone apex's
//! coincidence, [`Coincident::ConeApex`]) wherever the section is the
//! apex lane's.

use crate::ConicArcError;
use crate::intersect::SectionPoseRead;
use geom::{Curve3, Surface};
use geom_core::k_stats::Pick;
use geom_core::{Band, Decide, MarginDiag, Point3, Real, Vec3};

use super::cylinders::{Occupant, RegionPlacement, closed_form_ball, placement, region_span};
use super::{
    ClassCarrier, Coincident, ComponentEnds, ComponentShape, Components, NoCarrier, NodeEnd,
    NodeEnds, NodeLine, PairPose, PairSection, RaySense, SectionChoice, SectionComponent,
    SectionDecision, SectionNode, ZeroVerdict, node_joined,
};
use crate::ExtentBall;
use crate::extent::Reach;
use crate::intersect::{
    OpenConic, PlaneConeRows, PlaneConeSection, SectionError, SectionPlane, plane_cone_section_read,
};

/// **A plane and a cone, their pose decided across the region the pair
/// is read over** ([`crate::plane_cone_section`] at that region: a ball,
/// or the cover of where the pair's faces can share).
#[derive(Clone, Debug)]
pub struct PlaneConePose<T: Real> {
    plane: Surface<T>,
    cone: Surface<T>,
    plane_first: bool,
    /// The region the pose was read over.
    reach: Reach<T>,
    /// Its ball ([`Reach::ball`]).
    region: ExtentBall<T>,
    section: PlaneConeSection<T>,
    rows: PlaneConeRows,
}

impl<T: Decide> PlaneConePose<T> {
    /// **Decides the pose of `a` and `b`**, a plane and a cone in either
    /// order, across `region` ([`Reach::Ball`] or [`Reach::Region`]).
    /// `None` for any other pair.
    ///
    /// # Errors
    ///
    /// The closed form's: an aperture guard, a row in band, a carrier
    /// the constructor refuses.
    pub fn decide(
        a: &Surface<T>,
        b: &Surface<T>,
        region: Reach<T>,
        band: Band,
    ) -> Option<Result<Self, SectionError>> {
        let (plane, cone, plane_first) = match (a, b) {
            (Surface::Plane { .. }, Surface::Cone(_)) => (a, b, true),
            (Surface::Cone(_), Surface::Plane { .. }) => (b, a, false),
            _ => return None,
        };
        Some(
            plane_cone_section_read(plane, cone, &region, band).map(|(section, rows)| Self {
                plane: plane.clone(),
                cone: cone.clone(),
                plane_first,
                region: region.ball(),
                reach: region,
                section,
                rows,
            }),
        )
    }
}

impl<T: Real> PlaneConePose<T> {
    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        if self.plane_first {
            (&self.plane, &self.cone)
        } else {
            (&self.cone, &self.plane)
        }
    }

    /// **The ball of the region the pose was read across**, which holds
    /// every section point the pair's faces can use.
    pub fn region(&self) -> ExtentBall<T> {
        self.region
    }

    /// **The region the pose was read across**, as its reader handed it.
    pub fn reach(&self) -> &Reach<T> {
        &self.reach
    }

    /// **The section's closed form**, as the pose read it: every reader
    /// of the pair's closed form takes this one reading.
    pub fn section(&self) -> &PlaneConeSection<T> {
        &self.section
    }

    /// The cone's apex.
    fn apex(&self) -> Point3<T> {
        self.cone.cone().map_or_else(
            || unreachable!("a plane × cone pose holds its cone"),
            geom::Cone::apex,
        )
    }

    /// The cone's unit axis.
    fn axis(&self) -> Vec3<T> {
        self.cone.frame().map_or_else(
            || unreachable!("a plane × cone pose holds its cone"),
            |f| f.axis_unit().get(),
        )
    }

    /// The plane's unit normal, as the section reads it.
    fn normal(&self) -> Vec3<T> {
        self.plane.site().map_or_else(
            || unreachable!("a plane × cone pose holds its plane"),
            |site| site.normal(),
        )
    }

    /// `[the plane's, the cone's]` in the order the pose was asked of.
    fn ordered<X>(&self, [on_plane, on_cone]: [X; 2]) -> [X; 2] {
        if self.plane_first {
            [on_plane, on_cone]
        } else {
            [on_cone, on_plane]
        }
    }
}

/// **Whether the region the pose was read over may hold `p`**: not
/// where its ball stands clear of it ([`placement`]), nor, for a region
/// held as a cover ([`Reach::Region`]), where the cover's nearest from `p`
/// is decided past zero. A choice of listing ([`SectionChoice::Listing`]).
fn holds<T: Decide>(pose: &PlaneConePose<T>, p: Point3<T>, band: Band) -> bool {
    if placement(Occupant::point(p), pose.region, band) == RegionPlacement::Outside {
        return false;
    }
    if crate::review_mutant(3) {
        return true;
    }
    // A ball's reach, or a caller's measured one, is read by its ball alone.
    let Reach::Region(cover) = &pose.reach else {
        return true;
    };
    let near = cover.nearest_from(&geom::cover::Site::Point(p));
    SectionChoice::Listing.by_length(near, band) != Pick::Positive
}

/// **The parameter span of `line`** (its `dir` unit), a generator of
/// the pose's cone, inside the region the pose was read over: its span
/// in the region's ball ([`region_span`]), narrowed, for a region held as
/// a cover ([`Reach::Region`]), to where the line stands inside the
/// cover's range along the line and along the cone's axis
/// ([`geom::cover::Cover::range_along`] from the line's origin): the
/// window along the axis is the cone's own (a generator leans `cos α` on
/// it, decided off zero by the aperture guard), and the range along the
/// line alone reaches back to the apex wherever the cover's far side
/// projects there. `None` where the line is clear of the ball, or the
/// narrowed span is decided empty.
fn span_in<T: Decide>(pose: &PlaneConePose<T>, line: geom::Line<T>, band: Band) -> Option<(T, T)> {
    let (lo, hi) = region_span(pose.region, line, band)?;
    if crate::review_mutant(4) {
        return Some((lo, hi));
    }
    // A ball's reach, or a caller's measured one, is read by its ball alone.
    let Reach::Region(cover) = &pose.reach else {
        return Some((lo, hi));
    };
    let dir = line.dir.get();
    let (c_lo, c_hi) = cover.range_along(line.origin, dir);
    let axis = pose.axis();
    let lean = dir.dot(axis);
    let (a_lo, a_hi) = cover.range_along(line.origin, axis);
    let (a0, a1) = (a_lo / lean, a_hi / lean);
    let (lo, hi) = (lo.max(c_lo).max(a0.min(a1)), hi.min(c_hi).min(a0.max(a1)));
    (SectionChoice::Listing.by_length(hi - lo, band) != Pick::Negative).then(|| (lo, hi.max(lo)))
}

/// **A line's span inside the pose's region, as a component**: its line
/// `line`, carried by `carrier` over the span ([`span_in`]), cut at both
/// ends. `None` where the line is clear of the region.
fn cut_line<T: Decide>(
    pose: &PlaneConePose<T>,
    line: &Curve3<T>,
    carrier: impl Fn(Curve3<T>, (T, T)) -> ClassCarrier<T>,
    band: Band,
) -> Option<SectionComponent<T>> {
    let &Curve3::Line(l) = line else {
        unreachable!("the plane × cone generators are lines")
    };
    span_in(pose, l, band).map(|span| {
        SectionComponent::closed_form(
            ComponentShape::Open {
                ends: ComponentEnds::cut(),
            },
            [false, false],
            Some(line.eval(geom::mid_param(span.0, span.1))),
            carrier(line.clone(), span),
        )
    })
}

/// **An open conic's branch, as a component**: its arc over the region,
/// carried whole, or its vertex with the refusal the arc's mint took.
fn open_arc<T: Decide>(
    vertex: Point3<T>,
    arc: Result<Curve3<T>, ConicArcError>,
    conic: OpenConic,
) -> SectionComponent<T> {
    let (witness, carrier) = match arc {
        Ok(curve) => {
            let Curve3::Nurbs(net) = &curve else {
                unreachable!("an open conic's arc is minted as a NURBS curve")
            };
            let span = net.knot_values().domain();
            (
                curve.eval(geom::mid_param(span.0, span.1)),
                ClassCarrier::Span { curve, span },
            )
        }
        Err(source) => (vertex, ClassCarrier::ArcRefused { conic, source }),
    };
    SectionComponent::closed_form(
        ComponentShape::Open {
            ends: ComponentEnds::cut(),
        },
        [false, false],
        Some(witness),
        carrier,
    )
}

/// **The plane × cone arm over its decided pose** (module docs).
///
/// # Errors
///
/// [`super::cones::turned`]'s, at an apex the region holds. Every other pose
/// the closed form classified lists its components.
pub(super) fn plane_cone<T: Decide>(
    pose: PlaneConePose<T>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let region = pose.region;
    let apex = pose.apex();
    let held = |p: Point3<T>| holds(&pose, p, band);
    let mut decided: Vec<ZeroVerdict> = Vec::new();
    if let Some(margin) = pose.rows.apex {
        decided.push(ZeroVerdict {
            decision: SectionDecision::Coincidence(Coincident::ConeApex),
            margin,
        });
    }
    let mut nodes = Vec::new();
    let components: Vec<SectionComponent<T>> = match &pose.section {
        PlaneConeSection::TiltedEllipse(c) | PlaneConeSection::AxisNormalCircle(c) => {
            (placement(Occupant::ball(closed_form_ball(c)), region, band)
                != RegionPlacement::Outside)
                .then(|| {
                    SectionComponent::closed_form(
                        ComponentShape::Loop,
                        pose.ordered([false, true]),
                        None,
                        ClassCarrier::Closed(c.clone()),
                    )
                })
                .into_iter()
                .collect()
        }
        PlaneConeSection::ApexLinePair { l1, l2 } if held(apex) => {
            let (node, rays) = apex_node(&pose, [l1, l2], band)?;
            nodes.push(node);
            rays
        }
        PlaneConeSection::ApexLinePair { l1, l2 } => [l1, l2]
            .into_iter()
            .filter_map(|l| {
                cut_line(
                    &pose,
                    l,
                    |curve, span| ClassCarrier::Span { curve, span },
                    band,
                )
            })
            .collect(),
        PlaneConeSection::ApexTangentLine(l) => cut_line(
            &pose,
            l,
            |_, _| ClassCarrier::Unminted(NoCarrier::Tangent),
            band,
        )
        .into_iter()
        .collect(),
        PlaneConeSection::ApexPoint(at) => held(*at)
            .then(|| {
                SectionComponent::closed_form(
                    ComponentShape::Point,
                    [false, false],
                    Some(*at),
                    ClassCarrier::Unminted(NoCarrier::ApexTouch),
                )
            })
            .into_iter()
            .collect(),
        PlaneConeSection::OpenConic(section) => section
            .arcs_over(region, band)
            .into_iter()
            .map(|(vertex, arc)| open_arc(vertex, arc, section.conic()))
            .collect(),
    };
    // The row decides `Zero` on the tangent generator alone, its one
    // component where the region reaches it.
    decided.extend(super::where_reached(
        pose.rows.tangent.map(tangency),
        !components.is_empty(),
    ));
    let node_sets = node_joined(&components, nodes.len(), [false, false]);
    Ok(PairSection {
        lever: pose.reach.lever_from(apex),
        pose: PairPose::PlaneCone(pose),
        decided,
        components: Components::Counted(components),
        nodes,
        node_sets,
    })
}

/// The tangency `SectionPoseRead::PlaneConeApexSection` decided `Zero`.
fn tangency(margin: MarginDiag) -> ZeroVerdict {
    ZeroVerdict {
        decision: SectionDecision::Tangency(SectionPoseRead::PlaneConeApexSection.erased()),
        margin,
    }
}

/// **The apex's node and the four rays that leave it** (module docs), the
/// region holding the apex: the node's tangent lines the two generators
/// `lines` (the second turned counterclockwise from the first about the
/// plane's normal by less than a half turn), and each generator's two
/// rays from the apex out to the region's boundary, each ending at the
/// node by the ray it leaves along. A ray the region holds no length of
/// (the apex on its boundary, within the band) is not listed; one that some
/// member of a box may hold is.
///
/// # Errors
///
/// [`super::cones::turned`]'s.
fn apex_node<T: Decide>(
    pose: &PlaneConePose<T>,
    lines: [&Curve3<T>; 2],
    band: Band,
) -> Result<(SectionNode<T>, Vec<SectionComponent<T>>), SectionError> {
    let apex = pose.apex();
    let normal = pose.normal();
    let line = |c: &Curve3<T>| match *c {
        Curve3::Line(l) => l,
        _ => unreachable!("the plane × cone generators are lines"),
    };
    let ls = [line(lines[0]), line(lines[1])];
    let raw = [ls[0].dir.get(), ls[1].dir.get()];
    let (flip, second) = super::cones::turned(raw, normal)?;
    let node = SectionNode {
        point: apex,
        normal,
        lines: [raw[0], second],
        above: None,
    };
    let mut rays = Vec::new();
    for (k, l) in ls.into_iter().enumerate() {
        let Some((lo, hi)) = span_in(pose, l, band) else {
            continue;
        };
        let line_of = if k == 0 {
            NodeLine::First
        } else {
            NodeLine::Second
        };
        // The ray along `+raw[k]` reads `Along` its node line, but where
        // the second line was turned to `−raw[1]`.
        let reversed = k == 1 && flip;
        let end = |along: bool| NodeEnd {
            node: 0,
            line: line_of,
            sense: if along != reversed {
                RaySense::Along
            } else {
                RaySense::Against
            },
        };
        let curve = Curve3::Line(l);
        let ray = |span: (T, T), nodes: NodeEnds| SectionComponent {
            cut_ends: None,
            ..SectionComponent::closed_form(
                ComponentShape::Open {
                    ends: ComponentEnds {
                        cut: true,
                        nodes,
                        ..ComponentEnds::default()
                    },
                },
                [false, false],
                Some(curve.eval(geom::mid_param(span.0, span.1))),
                ClassCarrier::Span {
                    curve: curve.clone(),
                    span,
                },
            )
        };
        // A ray is left out where every member holds no more than the band's
        // escalation of it, and listed where one may hold more.
        let held = |x: T| SectionChoice::GeneratorSpan.held_past(x, band);
        // The rays part at the apex's own parameter: the generator's line
        // is held at the region.
        let at = l.param(apex);
        if held(hi - at) {
            rays.push(ray(
                (at, hi),
                NodeEnds {
                    start: Some(end(true)),
                    end: None,
                },
            ));
        }
        if held(at - lo) {
            rays.push(ray(
                (lo, at),
                NodeEnds {
                    start: None,
                    end: Some(end(false)),
                },
            ));
        }
    }
    Ok((node, rays))
}

/// **What a box over the region lists of an apex's rays** (ledger row F72).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod apex_ray_rows {
    use geom::Surface;
    use geom_core::{Band, Interval, Point3, Tol, Vec3};

    use super::super::Components;
    use super::{PlaneConePose, plane_cone};
    use crate::ExtentBall;
    use crate::extent::Reach;

    /// How many spans the section of a plane along a cone's axis has over a
    /// ball of `radius` centred three up the axis from the apex.
    fn listed<T: geom_core::Decide>(radius: T) -> usize {
        let band = Band::linear(Tol::witness()).unwrap();
        let at = |z: f64| Point3::new(0.0, 0.0, z).map(T::from_f64);
        let along = |v: Vec3<f64>| v.map(T::from_f64);
        let plane = Surface::Plane {
            frame: geom::Frame::new(at(0.0), along(Vec3::unit_x()), along(Vec3::unit_y())),
        };
        let cone = Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(at(0.0), along(Vec3::unit_z()), along(Vec3::unit_x())),
            geom::ConeSlope::fixture_half_angle(T::from_f64(0.4)),
        ));
        let region = ExtentBall::fixture(at(3.0), radius);
        let pose = PlaneConePose::decide(&plane, &cone, Reach::Ball(region), band)
            .unwrap()
            .unwrap();
        match plane_cone(pose, band).unwrap().components() {
            Components::Counted(listed) => listed.len(),
            other => panic!("a closed form counts its components: {other:?}"),
        }
    }

    /// The two rays past the apex are in the region at a radius over three
    /// and out of it at one under. A box over both lists them, as its
    /// members past three do. Red where a ray whose length in the region is
    /// not told is left out: the box then lists two, and says that nothing
    /// lies past the apex.
    #[test]
    fn a_box_lists_the_rays_that_some_member_holds() {
        assert_eq!(listed(3.1_f64), 4, "a member that holds both ways");
        assert_eq!(
            listed(2.9_f64),
            2,
            "a member that holds neither past the apex"
        );
        assert_eq!(listed(Interval::from_bounds(2.9, 3.1)), 4, "the box");
        assert_eq!(
            listed(Interval::from_bounds(2.8, 2.9)),
            2,
            "a box clear of it"
        );
    }
}
