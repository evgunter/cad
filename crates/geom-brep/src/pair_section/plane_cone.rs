//! **Plane × cone on the section value**: every pose read once through
//! the pair's closed form ([`crate::plane_cone_section`], over the
//! operation's region, [`Reach::Ball`]) and its components listed from
//! it.
//!
//! A plane has no bounded side and a cone none either, so the pair is
//! read over the operation's region alone (C3), as plane × cylinder is
//! ([`super::conic_pairs`]): a loop clear of the region is not listed,
//! and a line is the span of it the region holds.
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
use geom_core::{Band, Decide, Decided, MarginDiag, Point3, Real, Sign, Vec3};

use super::cylinders::{Occupant, RegionPlacement, closed_form_ball, placement, region_span};
use super::{
    ClassCarrier, Coincident, ComponentEnds, ComponentShape, Components, NoCarrier, NodeEnd,
    NodeEnds, NodeLine, PairPose, PairSection, RaySense, SectionComponent, SectionDecision,
    SectionNode, ZeroVerdict, node_joined,
};
use crate::ExtentBall;
use crate::extent::Reach;
use crate::intersect::{
    OpenConic, PlaneConeRows, PlaneConeSection, SectionError, SectionPlane, plane_cone_section_read,
};

/// **A plane and a cone, their pose decided across the operation's
/// region** ([`crate::plane_cone_section`] at [`Reach::Ball`]).
#[derive(Clone, Debug)]
pub struct PlaneConePose<T: Real> {
    plane: Surface<T>,
    cone: Surface<T>,
    plane_first: bool,
    region: ExtentBall<T>,
    section: PlaneConeSection<T>,
    rows: PlaneConeRows,
}

impl<T: Decide> PlaneConePose<T> {
    /// **Decides the pose of `a` and `b`**, a plane and a cone in either
    /// order, across `region`. `None` for any other pair.
    ///
    /// # Errors
    ///
    /// The closed form's: an aperture guard, a row in band, a carrier
    /// the constructor refuses.
    pub fn decide(
        a: &Surface<T>,
        b: &Surface<T>,
        region: ExtentBall<T>,
        band: Band,
    ) -> Option<Result<Self, SectionError>> {
        let (plane, cone, plane_first) = match (a, b) {
            (Surface::Plane { .. }, Surface::Cone { .. }) => (a, b, true),
            (Surface::Cone { .. }, Surface::Plane { .. }) => (b, a, false),
            _ => return None,
        };
        Some(
            plane_cone_section_read(plane, cone, &Reach::Ball(region), band).map(
                |(section, rows)| Self {
                    plane: plane.clone(),
                    cone: cone.clone(),
                    plane_first,
                    region,
                    section,
                    rows,
                },
            ),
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

    /// **The region the pose was read across**, which holds every
    /// section point the operation can use.
    pub fn region(&self) -> ExtentBall<T> {
        self.region
    }

    /// **The section's closed form**, as the pose read it: every reader
    /// of the pair's closed form takes this one reading.
    pub fn section(&self) -> &PlaneConeSection<T> {
        &self.section
    }

    /// The cone's apex.
    fn apex(&self) -> Point3<T> {
        self.cone.frame().map_or_else(
            || unreachable!("a plane × cone pose holds its cone"),
            |f| f.origin(),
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

/// **A line's span inside `region`, as a component**: its line `line`,
/// carried by `carrier` over the span, cut at both ends. `None` where
/// the line is clear of the region.
fn cut_line<T: Decide>(
    line: &Curve3<T>,
    region: ExtentBall<T>,
    carrier: impl Fn(Curve3<T>, (T, T)) -> ClassCarrier<T>,
    band: Band,
) -> Option<SectionComponent<T>> {
    let &Curve3::Line(l) = line else {
        unreachable!("the plane × cone generators are lines")
    };
    region_span(region, l, band).map(|span| {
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

/// Whether `x` reads definitely positive at the band: a choice of
/// listing, each side sound.
fn positive<T: Decide>(x: T, band: Band) -> bool {
    matches!(
        // NO-DECISION: which spans of a generator to list, each sound.
        x.sign_within(band),
        Ok(Decided {
            sign: Sign::Positive,
            ..
        })
    )
}

/// **The plane × cone arm over its decided pose** (module docs).
///
/// # Errors
///
/// None today: every pose the closed form classified lists its
/// components.
pub(super) fn plane_cone<T: Decide>(
    pose: PlaneConePose<T>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let region = pose.region;
    let apex = pose.apex();
    let held =
        |p: Point3<T>| placement(Occupant::point(p), region, band) != RegionPlacement::Outside;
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
            let (node, rays) = apex_node(&pose, [l1, l2], band);
            nodes.push(node);
            rays
        }
        PlaneConeSection::ApexLinePair { l1, l2 } => [l1, l2]
            .into_iter()
            .filter_map(|l| {
                cut_line(
                    l,
                    region,
                    |curve, span| ClassCarrier::Span { curve, span },
                    band,
                )
            })
            .collect(),
        PlaneConeSection::ApexTangentLine(l) => cut_line(
            l,
            region,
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
        lever: region.lever_from(apex),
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
/// (the apex on its boundary, within the band) is not listed.
fn apex_node<T: Decide>(
    pose: &PlaneConePose<T>,
    lines: [&Curve3<T>; 2],
    band: Band,
) -> (SectionNode<T>, Vec<SectionComponent<T>>) {
    let region = pose.region;
    let apex = pose.apex();
    let normal = pose.normal();
    let geom::Surface::Cone {
        frame, half_angle, ..
    } = pose.cone
    else {
        unreachable!("a plane × cone pose holds its cone")
    };
    let line = |c: &Curve3<T>| match *c {
        Curve3::Line(l) => l,
        _ => unreachable!("the plane × cone generators are lines"),
    };
    let ls = [line(lines[0]), line(lines[1])];
    let raw = [ls[0].dir.get(), ls[1].dir.get()];
    let (flip, second) = super::cones::turned(raw, normal, band);
    // Sector 0, from `+lines[0]` to `+lines[1]`, holds their sum; the cone
    // lies on the normal's side there where the sum runs inside its solid
    // (`SectionNode::above`, read as a cone pair's apex node is).
    let axis = frame.axis().normalize();
    let w = raw[0] + second;
    let cos = half_angle.get().cos();
    let inside = axis.dot(w).powi(2) - cos.powi(2) * w.norm_squared();
    let cone_side = pose.ordered([super::PairSide::First, super::PairSide::Second])[1];
    // NO-DECISION: a label for the sectors, as the cone pairs' apex node reads it.
    let above = super::cones::above_where(inside.sign_within(band), cone_side);
    let node = SectionNode {
        point: apex,
        normal,
        lines: [raw[0], second],
        above,
    };
    let mut rays = Vec::new();
    for (k, l) in ls.into_iter().enumerate() {
        let Some((lo, hi)) = region_span(region, l, band) else {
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
        // The rays part at the apex's own parameter: the generator's line
        // is held at the region.
        let at = l.param(apex);
        if positive(hi - at, band) {
            rays.push(ray(
                (at, hi),
                NodeEnds {
                    start: Some(end(true)),
                    end: None,
                },
            ));
        }
        if positive(at - lo, band) {
            rays.push(ray(
                (lo, at),
                NodeEnds {
                    start: None,
                    end: Some(end(false)),
                },
            ));
        }
    }
    (node, rays)
}
