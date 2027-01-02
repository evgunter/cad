//! **A spline wall and an implicit partner: the pair classified.** The
//! partner is a surface with an implicit residual in metres, a plane, a
//! cylinder, a cone, a sphere or a torus, and the wall a NURBS surface (an
//! approximating surface read as its fit). The section is the zero set of
//! `φ = f∘S` over the wall's knot rectangle (C3's residual × chart trace
//! shape), and the pair decides its tangency and coincidence once, in its
//! classification on `φ`, before any march (C5), in three stages run in
//! this order:
//!
//! 1. **the hull**, the bound on `φ` its net gives: a net decided on one
//!    side of the partner is apart; one within the zero band of it lies
//!    on it ([`SectionError::CoincidentSurfaces`]), and one in band
//!    escalates. Then the door: a side of the rectangle collapsed to a
//!    point ([`crate::chart_singularity::spline_collapsed_row`]) not
//!    decided clear of the partner refuses, named, but for a point decided
//!    on a plane, whose section is read as whole lines of the chart
//!    ([`pole_lines`]). On the plane `φ` is
//!    linear, the net's control heights bound it, and both read at every
//!    scalar and with no march door (`SplineImplicitPose::hull`); a
//!    curved partner's `f` is not, and its hull is the Bernstein hull of
//!    the tensor composite `f∘S`, formed in certification arithmetic
//!    through the march door ([`curved`]);
//! 2. **the boundary pass**, through the march door, each side of the
//!    rectangle against the partner's form ([`crate::ssi::boundary`]'s
//!    pass, run once): a graze or a side held tangent refuses by name,
//!    and its crossings and `Side` and `Corner` regions are where the
//!    section ends;
//! 3. **the regularity sweep** ([`sweep`]): where `∇φ` is bounded off
//!    zero, past the band's exclusions, no component closes in the
//!    wall's chart outside the critical points it decides Zero. That
//!    verdict and the pass's ends are the section: no component where the
//!    pass found no end, no point was decided and the wall's four sides
//!    are decided past the band ([`sides`]: the sweep answers for the
//!    rectangle's inside, and a side within the band, which the pass
//!    reports nothing of where the section does not meet it, escalates),
//!    [`Components::Reaching`] on the sides the
//!    pass found ends on, and the touches as point components where they
//!    are all the section has; the interior-loop guard's loop-free stage
//!    is this one where the two faces, asked first, clear nothing
//!    ([`faces`]). Where a node, or a touch beside components with ends, meets
//!    arcs, the pose is read whole with the decided points handed in and
//!    listed with its arcs ([`listed`]): each node with its lines and side,
//!    each arc end at it naming its ray. A critical point whose value
//!    reads in band, not decided zero, escalates
//!    ([`SectionError::Escalated`]). Where
//!    the sweep declines otherwise, the pose is read whole on the same pass, on the
//!    1×2 trace ([`crate::ImplicitSection`]), a plane's pass carried on
//!    the pose; a whole reading with no component is held to the sides
//!    too, and to the cell the sweep declined at.
//!
//! The order is the proof's: the sweep's loop-free verdict says nothing
//! of a wall within the band of the partner everywhere, which the hull
//! decides, nor of a component touching a side without crossing it,
//! which the pass refuses as a graze.
//!
//! Read whole, the section of a plane, cylinder, cone, sphere or ring torus and
//! a NURBS wall (an approximating surface read as its fit) is
//! [`crate::ImplicitSection::all`] over the wall's whole knot rectangle:
//! every branch with its three-limb certificate, every boundary region,
//! and the accounting that they are all of them. The
//! plane is read at its pivot, its origin moved to its foot nearest the
//! wall (`SplineImplicitPose::pivot`), so its frame stands where the
//! wall is wherever its origin is stored. The foot is found in `f64`, so
//! the plane read may stand off the stored one; that shift is certified
//! and charged: the reading's band is padded by it, and the witness's
//! bracket and the boundary pass's exact empty answers (a corner or a
//! side clear of the plane by its distance's sign) read the stored
//! plane's height. Charged, the shift still moves a reading at the
//! band's edge: where the origin is stored can decide a pose there
//! (`work/sectarms/a-plane-at-the-bands-edge-reads-by-where-its-origin-is-stored.md`). Each piece of the section is a component:
//!
//! - a closed branch, which meets no side of the wall's rectangle, is a
//!   [`ComponentShape::Loop`], with its witness;
//! - an open branch, which runs between two crossings of the wall's
//!   rectangle, and a `Side` or `Corner` region, where the section runs
//!   along a side or leaves at a corner within the band, are
//!   [`ComponentShape::Open`], reaching the sides of the wall's chart
//!   they end on ([`ChartReach`]); a branch that ends anywhere else is
//!   refused, never read as reaching.
//!
//! **A branch's witness** is the wall's point `q = S(P(mid))` at the
//! middle of the branch's pcurve on the wall (an enclosure's centre),
//! and its pad a metre bound on how far `q` stands from a point of that
//! branch's own arc: a segment of the chart through `P(mid)` along `φ`'s
//! chart gradient (the plane height's, or the curved partner's residual
//! along the wall), inside the window of the branch's certified chart
//! tube that holds `P(mid)`, whose ends `φ` (the stored plane's height,
//! or the partner's form) is certified to straddle, halved about the sign change while the
//! sign stays certified ([`bracket`]). The segment holds a point of the
//! section, and inside the window limb 3 proves the section one arc,
//! the branch's; the image's length from `P(mid)` to it is bounded by
//! the chart extents and the wall's certified chart speeds over the
//! segment's own box, so the pad shrinks with the band. A branch no
//! bracket fits carries no witness.
//!
//! **A branch is carried as the reading fitted it**
//! ([`super::ClassCarrier::Fitted`]): its certified carrier, its
//! certificate, and its cells ([`cells`]): the windows of its chart
//! tube, cut to the knot rectangle, less the cells the partner's form
//! clears of the band, imaged on the wall, and refined until the
//! section's arcs read apart. A site is read on the arc in those cells,
//! and the arc's pad and reach are read off them in metres. A closed
//! branch's carrier is periodic (C11) and has no end: its certificate is
//! the base opening's, whose windows close round, and its winding about
//! the partner is read off its cells. An arc to a
//! node is carried on to it (C5's node end): its carrier runs to the
//! node's point, its tube is graded toward the node and ends in the
//! node's own box, kept whole among its cells, and the ray it names is
//! the one whose sector holds its tube's last box ([`ray_at`]). A
//! `Side` region is carried as the branch along its side: the side's
//! row of the net, certified on the chart lane with the side's own line
//! as its pcurve ([`crate::ImplicitSection::region_rows`]), limb 3
//! holding it by its side arm, and read on its cells as an open branch
//! is ([`Whole`]): a row within ε of the plane on either side of it, the
//! wall meeting the plane beside it within ε of it or nowhere. A row
//! whose certificate refuses carries that refusal
//! ([`super::CarryRefusal::SideRow`]). A `Corner` region
//! ([`super::NoCarrier::WallRegion`]) is listed with no carrier.
//!
//! A refusal maps by name: a tangency the reading reports (the march's
//! transversality, a graze of a side, a side held tangent) is a pinch
//! named by its decision, an escalation is the value's escalation, a cap
//! that ran out (the search's cells, an arc's image) is that cap
//! ([`SectionError::Spent`]), and
//! any other refusal, an accounting that did not close among them, is
//! [`SectionError::Unaccounted`], carrying its cause; but a reading with
//! decided points handed in that does not account for the components
//! beside them refuses as a pinch ([`NurbsSectionRead::CriticalUnread`]): the surfaces meet
//! within the band there.
//!
//! The reading is a march, so the arm is the march door's
//! ([`super::SsiLane::marched`], at `f64` alone).

use crate::ssi::certify::SectionLimbRead;
use geom::{NurbsSurface, Surface};
use geom_core::decision::Escalation;
use geom_core::interval::{certified_hi, certified_lo};
use geom_core::k_stats::{Magnitude, decide, decide_magnitude};
use geom_core::{Band, Decide, Interval, Margin, Point3, Real, Sign, Vec2, Vec3};

use super::cells;
use super::{
    ChartReach, ClassCarrier, ComponentEnds, ComponentShape, Components, JoinedEnds, NodeEnd,
    NodeSet, PairPose, PairSection, PairSide, SectionComponent, SectionJoint, SectionNode, SpanEnd,
    SsiLaneOf, Unjoined, node_joined,
};
use crate::ExtentBall;
use crate::intersect::SectionError;
use crate::screw_stand::{ScrewStand, screw_stand};
use crate::ssi::boundary::{BoundaryPass, ChartEnd, ChartSide};
use crate::ssi::enclose::{Box3, NurbsBoxes, Seat, UvWindow};
use crate::ssi::exhaust::UvRect;
use crate::ssi::pose::Anchor;
use crate::ssi::residual::ImplicitForm;
use crate::ssi::{
    BranchEnd, BranchTip, ChartAxis, RegionRow, SsiBoundaryContact, SsiBranch, SsiDomain, SsiTube,
};

geom_core::decisions! {
    /// How a spline wall's net stands to its partner, and what a critical
    /// point of the pair reads.
    pub enum NurbsSectionRead {
        /// The net stands off the plane.
        PlaneHull,
        /// The net stands on the plane.
        PlaneCoincident,
        /// A pole of the wall stands off the plane.
        PlanePole,
        /// A line of the chart from a pole on the plane, at a knot, stands
        /// off the plane.
        PoleLine,
        /// The wall leaves a pole on the plane at an angle to it.
        PoleClear,
        /// The partner's residual at a critical point.
        CriticalValue,
        /// A chain's end at a side of the wall stands apart from any node.
        NodeApart,
        /// The components beside a decided node or touch were all read.
        ///
        /// **The pinch a crossing section refuses as where its whole
        /// reading's accounting does not close** ([`read_crossing`]):
        /// the surfaces meet within the band at a decided node or
        /// touch, and the components beside it were not all read
        /// (`work/sectarms/a-spline-node-the-reading-cannot-account-for-reads-as-a-tangency.md`).
        CriticalUnread,
        /// Which of a node's rays an arc leaves along.
        ///
        /// Where a node's arcs are not listed, their ends at it name
        /// no ray each (C5: "Each arc end at a node names its line and
        /// the sense it leaves along").
        NodeRay,
        /// A node's point is placed.
        ///
        /// Where a node's frame is not read, its point is not placed
        /// within the band (C5: "placed … or enclosed alone in a
        /// certified box").
        NodeBox,
        /// Two arcs' ends on the two sides of a closed wall's seam stand
        /// apart.
        SeamEnds,
        /// The section bends where it crosses the seam.
        SeamBend,
        /// The section leaves the seam it crosses.
        SeamAcross,
    }
}

#[cfg(test)]
pub(super) mod carry_rows;
mod curved;
mod faces;
mod known_lines;
#[cfg(test)]
mod node_rows;
mod pole_lines;
#[cfg(test)]
mod pole_rows;
#[cfg(test)]
mod rest_rows;
#[cfg(test)]
mod rim_off_rows;
#[cfg(test)]
mod rim_rows;
#[cfg(test)]
mod seam_rows;
#[cfg(test)]
mod side_rows;
mod sides;
mod sweep;
pub use curved::CurvedPartnerRead;
pub use sweep::CellRead;

pub use faces::{FaceChart, FaceEnds, FacesDeclined, FacesRead, ImplicitFace, RingAngles};
pub(super) use faces::{read as faces_read, read_implicit as implicit_faces_read};

/// **A spline wall and an implicit partner**, in the order the section
/// was asked of.
#[derive(Clone, Debug)]
pub struct SplineImplicitPose<T: Real> {
    partner: Surface<T>,
    wall: Surface<T>,
    /// The wall's net: a NURBS wall's own, an approximating surface's
    /// fit's.
    net: geom::NurbsSurface<T>,
    partner_first: bool,
    /// The boundary pass the classification ran (stage 2), carried to
    /// the whole reading so it runs once.
    pub(super) pass: Option<std::sync::Arc<(crate::ssi::PassKey, BoundaryPass<[f64; 2]>)>>,
    /// The anchor the pose is read about (`ssi::pose`): the world's own
    /// for a pose as the section was asked of, and the pair's own point
    /// for the pose a reading runs on ([`SplineImplicitPose::posed`]).
    grid: Anchor,
    /// The lines of a screw's wall's chart that the classification decided
    /// are the whole section ([`ScrewStand::Row`], [`ScrewStand::Columns`]).
    known: Vec<KnownAt<T>>,
    /// The wall's collapsed sides whose point the door decided on the plane
    /// ([`pole_lines`]).
    poles: Vec<ChartSide>,
}

/// A line of a chart that a pair is known to meet in.
#[derive(Clone, Copy, Debug)]
struct KnownAt<T> {
    /// The parameter that it holds, and where.
    at: (crate::ssi::ChartAxis, T),
    /// The end of the chart that it is, where it is one.
    end: Option<crate::ssi::ChartEnd>,
    /// A column's sine across the partner
    /// ([`crate::screw_stand::ScrewColumn::across`]); none for a row, whose
    /// certificate reads it off the net.
    across: Option<f64>,
}

impl<T: Real> SplineImplicitPose<T> {
    /// The pose of `a` and `b`, one a plane, a cylinder, a cone, a sphere
    /// or a torus and the other a NURBS or an approximating surface; `None`
    /// for any other pair.
    #[must_use]
    pub fn of(a: &Surface<T>, b: &Surface<T>) -> Option<Self> {
        let implicit = |s: &Surface<T>| ImplicitForm::kind(s.kind()).is_some();
        let (partner, wall, partner_first) = if implicit(a) {
            (a, b, true)
        } else if implicit(b) {
            (b, a, false)
        } else {
            return None;
        };
        Some(Self {
            partner: partner.clone(),
            wall: wall.clone(),
            net: wall.spline_chart()?.clone(),
            partner_first,
            pass: None,
            known: Vec::new(),
            poles: Vec::new(),
            grid: Anchor::WORLD,
        })
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        if self.partner_first {
            (&self.partner, &self.wall)
        } else {
            (&self.wall, &self.partner)
        }
    }

    /// The spline wall.
    pub fn wall(&self) -> &Surface<T> {
        &self.wall
    }

    /// The implicit partner.
    pub fn partner(&self) -> &Surface<T> {
        &self.partner
    }

    /// Whether a pole of the wall was decided on the plane.
    pub(super) fn through_a_pole(&self) -> bool {
        !self.poles.is_empty()
    }

    /// Whether the partner is a plane, whose `φ` is linear.
    pub fn is_plane(&self) -> bool {
        matches!(self.partner, Surface::Plane { .. })
    }

    /// The wall's net: a NURBS wall's own, an approximating surface's
    /// fit's.
    pub fn net(&self) -> &geom::NurbsSurface<T> {
        &self.net
    }

    /// The wall's side of the pair, in the order the pose was asked of.
    pub(super) fn wall_side(&self) -> PairSide {
        if self.partner_first {
            PairSide::Second
        } else {
            PairSide::First
        }
    }

    /// `[on the partner, on the wall]` in the order the pose was asked
    /// of.
    pub(super) fn order<V>(&self, on_partner: V, on_wall: V) -> [V; 2] {
        if self.partner_first {
            [on_partner, on_wall]
        } else {
            [on_wall, on_partner]
        }
    }

    /// **A ball holding the whole section**: the wall lies in its net's
    /// convex hull (its weights are positive), so in the ball about the
    /// net's control points: about the middle of their box, reaching the
    /// farthest.
    pub fn ball(&self) -> ExtentBall<T> {
        ExtentBall::of_covered(geom::cover::Cover::net(self.net.control().to_vec()).as_ref())
    }
}

impl<T: Real> SplineImplicitPose<T> {
    /// The pose of a pair the arm serves.
    ///
    /// # Errors
    ///
    /// [`SectionError::WrongLane`] for any other pair.
    fn served(a: &Surface<T>, b: &Surface<T>) -> Result<Self, SectionError> {
        Self::of(a, b).ok_or(SectionError::WrongLane {
            expected: concat!(
                crate::ssi::implicit_partners!(),
                " and a NURBS or approximating surface"
            ),
        })
    }

    /// The pair's section with these components, nothing decided Zero.
    fn section(self, components: Components<T>) -> PairSection<T> {
        self.section_deciding(components, Vec::new())
    }

    /// The pair's section with these components and these `Zero`
    /// verdicts.
    fn section_deciding(
        self,
        components: Components<T>,
        decided: Vec<super::ZeroVerdict>,
    ) -> PairSection<T> {
        self.section_listing(components, decided, Vec::new(), Vec::new(), Vec::new())
    }

    /// The pair's section with these components, `Zero` verdicts, nodes
    /// and node-joined sets.
    fn section_listing(
        self,
        components: Components<T>,
        decided: Vec<super::ZeroVerdict>,
        nodes: Vec<SectionNode<T>>,
        node_sets: Vec<NodeSet>,
        joints: Vec<SectionJoint<T>>,
    ) -> PairSection<T> {
        let lever = self.ball().lever();
        PairSection {
            pose: PairPose::SplineImplicit(Box::new(self)),
            decided,
            components,
            nodes,
            node_sets,
            joints,
            lever,
        }
    }
}

/// What stage 1 decides of a pose it does not refuse.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hull {
    /// The net lies strictly on one side of the partner.
    Apart,
    /// The net reaches past the band of the partner.
    Cuts,
}

/// **Stage 1's one rule, from its readings**: every reading of the net
/// decided of one sign is apart; otherwise `coincidence`, the net's
/// largest distance read against the band, decides it coincident (a
/// coincidence its consumer keeps, D10), cutting, or in band.
///
/// # Errors
///
/// [`SectionError::CoincidentSurfaces`] and [`SectionError::Escalated`].
fn hull_verdict(
    sides: &[Option<Sign>],
    coincidence: impl FnOnce() -> Result<Magnitude, geom_core::Indeterminate>,
) -> Result<Hull, SectionError> {
    let all = |s| !sides.is_empty() && sides.iter().all(|&t| t == Some(s));
    if all(Sign::Positive) || all(Sign::Negative) {
        return Ok(Hull::Apart);
    }
    match coincidence() {
        Ok(Magnitude::Zero) => Err(SectionError::CoincidentSurfaces),
        Ok(Magnitude::Positive) => Ok(Hull::Cuts),
        Err(diag) => Err(SectionError::undecided_on(diag)),
    }
}

/// **The door's collapsed sides, against any partner**: a side of the
/// wall's rectangle collapsed to a point
/// ([`crate::chart_singularity::spline_collapsed_row`]) is a pole, and
/// one whose row is not decided clear of the partner, every point of it
/// on one side by `clear`, is refused before any sweep, named.
///
/// # Errors
///
/// [`SectionError::Unaccounted`], naming the side.
fn door_on<T: Decide>(
    net: &NurbsSurface<T>,
    partner: &str,
    clear: impl Fn(Point3<T>) -> Option<Sign>,
) -> Result<(), SectionError> {
    let control = net.control();
    for side in crate::ssi::boundary::SIDES {
        let Some(row) = crate::chart_singularity::spline_collapsed_row(net, side) else {
            continue;
        };
        let signs: Vec<_> = row
            .iter()
            .filter_map(|&i| control.get(i))
            .map(|&p| clear(p))
            .collect();
        let one = |s| !signs.is_empty() && signs.iter().all(|&t| t == Some(s));
        if !(one(Sign::Positive) || one(Sign::Negative)) {
            return Err(SectionError::Unaccounted {
                cause: format!("{side} collapses to a point not decided clear of the {partner}"),
            });
        }
    }
    Ok(())
}

impl<T: Decide> SplineImplicitPose<T> {
    /// **Stage 1, the hull**: the wall lies in its net's convex hull (its
    /// weights are positive), so the control points' heights over the
    /// plane bound the wall's. A net whose every height is decided of one
    /// sign meets the plane nowhere; one whose largest height is decided
    /// within the zero band lies on it. The heights are formed in the
    /// scalar's own arithmetic, as every pose decision is.
    ///
    /// # Errors
    ///
    /// [`SectionError::DegenerateOperand`] for a net whose height is
    /// poison, at every scalar and with or without a march door;
    /// [`SectionError::CoincidentSurfaces`] for a net within the zero
    /// band of the plane everywhere, a coincidence its consumer keeps
    /// (D10); and [`SectionError::Escalated`] where its largest height
    /// is in the band.
    fn hull(&self, band: Band) -> Result<Hull, SectionError> {
        let heights: Vec<T> = self.net.control().iter().map(|&c| self.height(c)).collect();
        if heights.iter().any(|h| h.is_poison()) {
            return Err(SectionError::DegenerateOperand {
                what: "the spline wall's net has a control point whose height over the plane \
                       is poison",
            });
        }
        let sides: Vec<_> = heights
            .iter()
            .map(|&h| decide(NurbsSectionRead::PlaneHull, Margin::of(h), band).ok())
            .collect();
        hull_verdict(&sides, || {
            let reach = heights.iter().fold(T::zero(), |m, &h| m.max(h.abs()));
            decide_magnitude(NurbsSectionRead::PlaneCoincident, Margin::of(reach), band)
                .map_err(Escalation::erased)
        })
    }

    /// **The door's collapsed sides**: a side of the wall's rectangle
    /// collapsed to a point ([`crate::chart_singularity::collapsed_sides`])
    /// is a pole, whose one height over the plane is decided. Those on the
    /// plane are handed back, and read as poles ([`pole_lines`]).
    ///
    /// # Errors
    ///
    /// [`SectionError::Unaccounted`], naming a side whose height is in band.
    fn door(&self, band: Band) -> Result<Vec<ChartSide>, SectionError> {
        let mut on = Vec::new();
        for (side, pole) in crate::chart_singularity::collapsed_sides(&self.net) {
            match decide(
                NurbsSectionRead::PlanePole,
                Margin::of(self.height(pole)),
                band,
            ) {
                Ok(Sign::Zero) => on.push(side),
                Ok(Sign::Positive | Sign::Negative) => {}
                Err(_) => {
                    return Err(SectionError::Unaccounted {
                        cause: format!(
                            "{side} collapses to a point not decided clear of the plane"
                        ),
                    });
                }
            }
        }
        Ok(on)
    }

    /// The height of `p` over the plane, in metres, read about the
    /// stored origin in the scalar's own arithmetic: the hull and door
    /// read at every scalar, and the pivot's lift is an `f64` reading's
    /// alone (its rounding uncharged far out:
    /// `work/sectarms/a-wall-row-in-an-oblique-plane-reads-empty-by-where-the-planes-origin-is-stored.md`).
    fn height(&self, p: Point3<T>) -> T {
        let frame = self.plane();
        (p - frame.origin()).dot(frame.axis().normalize())
    }

    /// The partner's frame, on a pose whose partner is a plane.
    fn plane(&self) -> &geom::Frame<T> {
        let Surface::Plane { frame } = &self.partner else {
            unreachable!("the pose holds a plane")
        };
        frame
    }
}

impl SplineImplicitPose<f64> {
    /// **The pose read about a point of its own** (`ssi::pose`): the
    /// wall's net and the partner re-posed exactly about the anchor of
    /// the net and the partner's frame origin, the pass carried; `None`
    /// where that anchor is the world's own, and the pose is read as it
    /// stands. Every reading of a classification runs on it, and its
    /// section is written back (`PairSection::written_back`).
    fn posed(&self) -> Option<Self> {
        let anchor = Anchor::of_net(&[&self.net], self.partner.frame().map(|f| f.origin()));
        if anchor.is_world() {
            return None;
        }
        let net = anchor.wall(&self.net);
        Some(Self {
            partner: anchor.partner(&self.partner),
            wall: Surface::Nurbs(std::sync::Arc::new(net.clone())),
            net,
            partner_first: self.partner_first,
            pass: self.pass.clone(),
            known: self.known.clone(),
            poles: self.poles.clone(),
            grid: anchor,
        })
    }

    /// The pairs a certificate of a search on `posed`, this pose read about
    /// its anchor, may name, as they stand in the world: the partner as this
    /// pose states it, or a plane at the pivot it is read at
    /// ([`Self::pivot`]) where its proof could not name the stated one
    /// ([`crate::locus_certificate::LocusCertificate::naming`]); and the wall's net.
    fn searched_pairs(&self, posed: &Self) -> Vec<[Surface<f64>; 2]> {
        let net = Surface::Nurbs(std::sync::Arc::new(self.net.clone()));
        let at_the_pivot = match &self.partner {
            Surface::Plane { frame } => {
                let foot = posed.pivot().foot();
                Some(Surface::Plane {
                    frame: frame.with_origin(foot + posed.grid.offset()),
                })
            }
            _ => None,
        };
        core::iter::once(self.partner.clone())
            .chain(at_the_pivot)
            .map(|partner| [partner, net.clone()])
            .collect()
    }

    /// The anchor the pose is read about.
    pub(super) fn grid(&self) -> Anchor {
        self.grid
    }

    /// **The plane read at its pivot** (module docs): the same
    /// carrier, its origin moved to the foot on it of the wall's ball's
    /// centre (as an angular datum is read at its pivot, `section_cert`'s
    /// lever and pivot), and the foot's certified height over the stored
    /// plane. A plane pose's alone: the classification reads it only
    /// where the partner is a plane.
    fn pivot(&self) -> Pivot {
        let carrier_frame = *self.plane();
        let Some(foot) = self.partner.foot(self.ball().center()) else {
            unreachable!("a plane's foot is in closed form")
        };
        // The lift is read at whatever point the plane is read at, so the
        // foot is put on the world's grid before it is.
        let foot = self.grid.snapped(foot).unwrap_or(foot);
        Pivot {
            // The plane's own frame placed at the foot, its axes kept.
            plane: Surface::Plane {
                frame: carrier_frame.with_origin(foot),
            },
            lift: crate::ssi::residual::stored_height(&carrier_frame, foot),
        }
    }

    /// **The reading's domain**: the cube of the net's ball. The 1×2
    /// trace marches on the wall's rectangle, which bounds it, against a
    /// plane as against a curved partner, so no window bounds a march and
    /// the domain carries only what the reading reads, the feature extent
    /// and the accounting floor. The feature extent is the net ball's
    /// diameter ([`super::domain_about`]).
    #[must_use]
    pub fn domain(&self) -> SsiDomain {
        let ball = self.ball();
        super::domain_about(ball.center(), ball.radius(), ball.radius() * 2.0)
    }
}

/// **The plane read at its pivot** (`SplineImplicitPose::pivot`).
struct Pivot {
    /// The plane, its origin at the foot.
    plane: Surface<f64>,
    /// The foot's certified height over the stored plane, along its unit
    /// normal: the stored plane's `φ` less the read plane's, the one
    /// quantity the pass's exact empty answers and the witness's bracket
    /// read the stored plane through ([`ImplicitForm::lifted`]).
    lift: Interval,
}

impl Pivot {
    /// The point the plane is read at.
    fn foot(&self) -> Point3<f64> {
        let Some(frame) = self.plane.frame() else {
            unreachable!("a pivot reads a plane")
        };
        frame.origin()
    }

    /// **The section read at the pivot**, at the padded band
    /// ([`Pivot::band`]), its form lifted onto the stored plane
    /// ([`crate::ImplicitSection::lifted`]).
    ///
    /// # Errors
    ///
    /// [`Pivot::band`]'s, and the reading's, mapped.
    fn reading<'a>(
        &'a self,
        pose: &'a SplineImplicitPose<f64>,
        band: Band,
    ) -> Result<(crate::ImplicitSection<'a>, Band), SectionError> {
        let read_band = self.band(band)?;
        let reading = crate::ImplicitSection::of(&self.plane, pose.net(), pose.domain(), read_band)
            .map_err(super::whole_reading_refused)?
            .on_grid(pose.grid);
        Ok((reading.lifted(self.lift), read_band))
    }

    /// How far the plane read may stand off the stored one, in metres:
    /// every distance to the plane moves by at most this, so the
    /// reading's band is padded by it.
    fn shift(&self) -> f64 {
        certified_hi(self.lift.abs())
    }

    /// The reading's band: `band` padded by the shift.
    ///
    /// # Errors
    ///
    /// [`SectionError::Unaccounted`] where the shift pads no band.
    fn band(&self, band: Band) -> Result<Band, SectionError> {
        band.padded(self.shift())
            .map_err(|e| SectionError::Unaccounted {
                cause: format!(
                    "the plane read at its pivot stands {:e} m off the stored one, which pads \
                     no band: {e}",
                    self.shift()
                ),
            })
    }
}

/// **The partner a branch's witness is bracketed against**: the surface
/// read, whose linearized residual selects the bracket's direction and
/// step, and its form, the stored surface's certified sign deciding it
/// ([`ImplicitForm::plus_lift`]).
#[derive(Clone, Copy)]
pub(super) struct Bracketed<'a> {
    pub(super) surface: &'a Surface<f64>,
    pub(super) form: &'a ImplicitForm,
}

impl Bracketed<'_> {
    /// The certified sign of the stored surface's `φ` over `s`, an
    /// enclosure of a point: `Some(true)` on the positive side.
    fn sign(self, s: Box3) -> Option<bool> {
        let form = self.form;
        crate::ssi::section::sign(form.plus_lift(form.value(form.framed(s))))
    }

    /// At the wall's point `p`: the stored surface's `φ` in metres there,
    /// bounded above, and the gradient whose chart image the bracket
    /// steps along.
    fn at(self, p: Point3<f64>) -> (f64, Vec3<f64>) {
        (
            crate::implicit_residual(self.surface, p).abs() + certified_hi(self.form.lift().abs()),
            crate::implicit_gradient(self.surface, p),
        )
    }
}

/// **A branch's witness and how far it may stand from its arc**: the
/// wall's point `q = S(P(mid))` at the middle of the branch's pcurve on
/// the wall, bracketed on the section within the tube window of the
/// branch's certificate that holds `P(mid)` ([`bracket`]). `None` where
/// the certificate is not a chart tube, the branch carries no wall
/// pcurve, or no bracket fits its window: a component with no witness.
fn witness(
    b: &SsiBranch,
    (net, grid): (&NurbsSurface<f64>, Anchor),
    partner: Bracketed<'_>,
) -> Option<(Point3<f64>, f64)> {
    let (at, window) = witness_window(b)?;
    bracket((net, grid), partner, at, window)
}

/// The point [`witness`] brackets from, `P(mid)`, and the window of the
/// branch's certified chart tube, laid as the certificate records, that
/// holds it.
pub(super) fn witness_window(b: &SsiBranch) -> Option<((f64, f64), UvRect)> {
    let (
        SsiTube::Chart {
            pad_u,
            pad_v,
            nodes,
            layout,
            ..
        },
        Some(pcurve),
    ) = (b.certificate().tube, b.pcurve_b.as_ref())
    else {
        return None;
    };
    let mid = geom::mid_param(b.params().0, b.params().1);
    // A node's box is no window of the arc's own: limb 3 holds the arc
    // one there by the node's reading alone.
    let window = crate::ssi::certify::chart_tube(pcurve, (pad_u, pad_v), nodes, layout)?
        .into_iter()
        .find(|w| !w.node && w.ends.0 <= mid && mid <= w.ends.1)?;
    let at = pcurve.eval(mid);
    Some(((at.x, at.y), window.rect))
}

/// The most doublings [`bracket`] takes. It is not what ends a search:
/// each doubling's ends are checked inside the window and the wall's
/// rectangle first, and a segment that leaves either is no bracket, so
/// the doublings stop once the segment outgrows the window. This
/// only bounds the loop should a step stay finite and inside forever.
// work-bound: unspendable — the segment leaves the window first
const BRACKET_DOUBLINGS: u32 = 64;

/// The most halvings [`bracket`] takes to close in on the zero: an
/// `f64` parameter has no more bits to halve.
// work-bound: cap — the witness's pad is wider than more would leave it, and the section's certificate refuses a witness that it cannot place
const BRACKET_HALVINGS: u32 = 64;

/// The least first step of [`bracket`]'s doubling, as a power of two of
/// the window's narrower side: where `φ` reads zero (the wall's point on
/// the partner) its own step is none, and from this one the doublings
/// reach the window's width inside [`BRACKET_DOUBLINGS`].
// work-bound: unspendable — no loop: the exponent of a first step
const BRACKET_SEED: i32 = -32;
const _: () = assert!(BRACKET_SEED.unsigned_abs() < BRACKET_DOUBLINGS);

/// **The wall's point at `at`, bracketed on the section inside `window`**:
/// `q`, an enclosure's centre of `S(at)` put on the world's grid about
/// `grid` ([`Box3::centre_and_reach_on`]), and a metre bound on its
/// distance from a point of the section on the wall, or `None`.
///
/// The segment through `at` along the plane height's chart gradient
/// is doubled from the height's own step (at least [`BRACKET_SEED`] of
/// the window) until the stored plane's
/// height ([`Bracketed::sign`]) is certified negative at one end and positive
/// at the other (the wall's certified box at a point), then halved
/// about the sign change for as long as the height's sign at the middle
/// is certified: a zero of the height, a point of the section, lies
/// between the ends kept. Its distance from `S(at)` is at most the image
/// of the chart segment from `at` to it, bounded by that segment's
/// chart extents times the wall's certified chart speeds over the box
/// spanning `at` and the ends kept; `q` stands within its enclosure's
/// half-widths of `S(at)`, which the bound adds. The segment must lie in
/// `window`, a window of the branch's certified chart tube, where limb
/// 3 proves the section one arc: so the zero is the branch's. A segment
/// that leaves the window or the wall's rectangle, or a gradient that
/// is not a direction, is no bracket.
fn bracket(
    (net, grid): (&NurbsSurface<f64>, Anchor),
    partner: Bracketed<'_>,
    at: (f64, f64),
    window: UvRect,
) -> Option<(Point3<f64>, f64)> {
    let jet = net.ders(at.0, at.1);
    let (phi, m) = partner.at(jet.point);
    let (gu, gv) = (m.dot(jet.du), m.dot(jet.dv));
    let (d, g) = Vec2::new(gu, gv).checked_direction().ok()?;
    let (du, dv) = (d.x, d.y);
    let point = |t: f64| (at.0 + du * t, at.1 + dv * t);
    let narrower = (window.u.1 - window.u.0).min(window.v.1 - window.v.0);
    let base = (phi / g).max(narrower * 2f64.powi(BRACKET_SEED));
    let (u_domain, v_domain) = (net.knot_values_u().domain(), net.knot_values_v().domain());
    let inside = |(u, v): (f64, f64)| {
        window.holds((u, v))
            && u_domain.0 <= u
            && u <= u_domain.1
            && v_domain.0 <= v
            && v <= v_domain.1
    };
    let boxes = NurbsBoxes::new(net);
    let at_box = |(u, v): (f64, f64)| UvWindow::new(u, u, v, v).map(|w| boxes.rect_box(w));
    // The height's certified sign at `t`: `Some(true)` above the plane,
    // `Some(false)` below, `None` undecided.
    let sign = |t: f64| partner.sign(at_box(point(t))?);
    let mut step = base;
    let (mut low, mut high) = (0.0, 0.0);
    for _ in 0..=BRACKET_DOUBLINGS {
        step *= 2.0;
        if !(inside(point(-step)) && inside(point(step))) {
            return None;
        }
        if sign(-step) == Some(false) && sign(step) == Some(true) {
            (low, high) = (-step, step);
            break;
        }
    }
    if low == high {
        return None;
    }
    for _ in 0..BRACKET_HALVINGS {
        let middle = geom::mid_param(low, high);
        if middle <= low || middle >= high {
            break;
        }
        match sign(middle) {
            Some(false) => low = middle,
            Some(true) => high = middle,
            None => break,
        }
    }
    let (near, far) = (point(low.min(0.0)), point(high.max(0.0)));
    let span = UvWindow::new(
        near.0.min(far.0),
        near.0.max(far.0),
        near.1.min(far.1),
        near.1.max(far.1),
    )?;
    let reach = (-low).max(high).max(0.0)
        * (du.abs() * boxes.speed_sup(span, true) + dv.abs() * boxes.speed_sup(span, false));
    let (q, half) = at_box(at)?.centre_and_reach_on(grid)?;
    let pad = (reach + half).next_up();
    pad.is_finite().then_some((q, pad))
}

/// **The pair's classification before any lane is read**: against a
/// plane, stage 1, the hull, and the door's collapsed sides, at every
/// scalar; past them, and for a curved partner from the hull on, the
/// march door's arm ([`section`]).
///
/// # Errors
///
/// [`SectionError::WrongLane`] for a pair that is not an implicit
/// surface and a spline; the plane's hull's and door's;
/// [`SectionError::NoMarch`] for a pose they do not decide, asked with no
/// `lane`; and [`section`]'s.
pub(super) fn classified<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    lane: Option<impl SsiLaneOf<T>>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let mut pose = SplineImplicitPose::served(a, b)?;
    // A screw's wall is read off its flat section, where that decides it.
    match screw_stand(&pose.wall, &pose.partner, band) {
        None => {}
        Some(Err(diag)) => return Err(SectionError::undecided_on(diag)),
        Some(Ok(ScrewStand::Clear)) => {
            return Ok(pose.section(Components::Counted(Vec::new())));
        }
        Some(Ok(ScrewStand::Row { v, end })) => {
            pose.known = vec![KnownAt {
                at: (crate::ssi::ChartAxis::V, v),
                end,
                across: None,
            }];
            let lane = lane.ok_or(SectionError::NoMarch { scalar: T::NAME })?;
            return lane.spline(pose, band);
        }
        Some(Ok(ScrewStand::Columns(columns))) => {
            pose.known = (columns.iter())
                .map(|column| KnownAt {
                    at: (crate::ssi::ChartAxis::U, column.u),
                    end: column.end,
                    across: Some(column.across),
                })
                .collect();
            let lane = lane.ok_or(SectionError::NoMarch { scalar: T::NAME })?;
            return lane.spline(pose, band);
        }
        Some(Ok(ScrewStand::Along | ScrewStand::Crosses | ScrewStand::Untold)) => {
            geom::surfaces::screw::screw_took_general_route(&pose.wall, "the section of a pair");
        }
    }
    if pose.is_plane() {
        if pose.hull(band)? == Hull::Apart {
            return Ok(pose.section(Components::Counted(Vec::new())));
        }
        pose.poles = pose.door(band)?;
    }
    let lane = lane.ok_or(SectionError::NoMarch { scalar: T::NAME })?;
    lane.spline(pose, band)
}

/// **The pair's classification, the march door's arm**: for a curved
/// partner, stages 1 to 3 ([`curved`]); for a plane past its door, stage
/// 2, the boundary pass ([`crate::ImplicitSection`]'s, run once), whose
/// grazes and side tangencies refuse by name, then stage 3, the
/// regularity sweep ([`sweep`]). Its loop-free verdict and the pass's ends
/// are the section: no component where the pass found no end and the
/// wall's sides are past the band ([`sides::past_the_band`]), else
/// [`Components::Reaching`] on the sides the pass's crossings and
/// regions lie on, the pass carried on the pose. A critical point in
/// band escalates; where the sweep declines otherwise, the plane's
/// reading lists the section whole on the same pass.
///
/// # Errors
///
/// The pass's refusal and the whole reading's, mapped (module docs);
/// [`SectionError::Escalated`] at a critical point in band, and, where the
/// section would have no component, at a point of a side or a cell the
/// sweep declined at within the band ([`never_empty_in_band`]); the
/// sides' reading's refusal there, its cell budget spent
/// ([`crate::ssi::SsiError::CellBudget`]) or a stretch that does not
/// certify, mapped; and [`curved::section`]'s.
pub(super) fn section(
    pose: SplineImplicitPose<f64>,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    // Nothing is searched, so there is nothing to read about an anchor.
    if !pose.known.is_empty() {
        return known_lines::section(pose, band);
    }
    if !pose.poles.is_empty() {
        return pole_lines::section(pose, band);
    }
    match pose.posed() {
        Some(posed) => {
            let (grid, pairs) = (posed.grid, pose.searched_pairs(&posed));
            section_read(posed, band)?.written_back(
                PairPose::SplineImplicit(Box::new(pose)),
                &pairs,
                grid,
            )
        }
        None => section_read(pose, band),
    }
}

/// [`section`] on the pose as it is read: about its anchor, or the
/// world's own.
fn section_read(
    mut pose: SplineImplicitPose<f64>,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    if !pose.is_plane() {
        return curved::section(pose, band);
    }
    let pivot = pose.pivot();
    let (reading, read_band) = pivot.reading(&pose, band)?;
    let (reach, pass) = {
        let pass = reading.pass().map_err(super::whole_reading_refused)?;
        let reach = pass
            .crossings
            .iter()
            .map(|c| ChartReach::side(c.at.side))
            .chain(pass.contacts.iter().map(contact_reach))
            .fold(ChartReach::default(), ChartReach::or);
        (
            reach,
            std::sync::Arc::new((reading.pass_key(), pass.clone())),
        )
    };
    let form = reading.form().clone();
    let decided = match sweep::sweep(
        reading.boxes(),
        &form,
        reading.account_floor(),
        read_band,
        pose.ball().certified_diameter(),
    ) {
        sweep::Sweep::Declined(sweep::Declined::InBand(_, why)) => {
            return Err(SectionError::undecided_on(why));
        }
        // The reading whole halves the chart until each cell is off the plane
        // by its box, which a wall bulged just clear of it spends the search's
        // cells on. Its height is one function, and a few dozen cells say it.
        sweep::Sweep::Declined(_) if stands_clear(&pose, band) => {
            drop(reading);
            return Ok(pose.section(Components::Counted(Vec::new())));
        }
        sweep::Sweep::Declined(declined) => {
            let out = Whole::read(reading, |r| {
                r.read_all().map_err(super::whole_reading_refused)
            })
            .inspect_err(|_| declined.rests())?;
            never_empty_in_band(&out, declined, (pose.net(), &form), read_band)?;
            let partner = Bracketed {
                surface: &pivot.plane,
                form: &form,
            };
            return listed(&pose, partner, out, None, band);
        }
        sweep::Sweep::Enclosing { decided } => {
            let (out, listing) = read_listing(reading, pose.grid, &decided)?;
            let partner = Bracketed {
                surface: &pivot.plane,
                form: &form,
            };
            return listed(&pose, partner, out, Some(&listing.of(&decided)), band);
        }
        sweep::Sweep::LoopFree(decided) => decided,
    };
    if crosses(&decided, reach) {
        let (out, listing) = read_listing(reading, pose.grid, &decided)?;
        let partner = Bracketed {
            surface: &pivot.plane,
            form: &form,
        };
        return listed(&pose, partner, out, Some(&listing.of(&decided)), band);
    }
    if decided.is_empty() && !reach.any() {
        sides::past_the_band(reading.boxes(), &form, read_band)?;
    }
    let witnesses = witnesses(reading.boxes(), pose.grid, &decided);
    drop(reading);
    pose.pass = Some(pass);
    Ok(loop_free(pose, reach, &decided, &witnesses))
}

/// Whether the pose's wall is certified clear of its plane all over, past the
/// band ([`crate::wall_touch::stands_clear`]).
fn stands_clear(pose: &SplineImplicitPose<f64>, band: Band) -> bool {
    use geom_core::scalar_map::Reads;
    let read = || {
        let frame = pose.partner.frame().filter(|_| pose.is_plane())?;
        Some((
            pose.net().read_brackets_whole()?,
            frame.origin().read_brackets_whole()?,
            frame.axis().read_brackets_whole()?,
        ))
    };
    read().is_some_and(|(wall, origin, axis)| {
        crate::wall_touch::stands_clear(&wall, origin, axis, band)
    })
}

/// **A crossing section read whole with its decided points handed in**
/// ([`read_crossing`]), beside each point's witness, for [`listed`] to
/// list with them: the sweep's enclosing verdict, or a loop-free one
/// whose points cross the section's other components ([`crosses`]).
///
/// # Errors
///
/// [`read_crossing`]'s.
pub(super) fn read_listing<'a>(
    reading: crate::ImplicitSection<'a>,
    grid: Anchor,
    decided: &[sweep::Critical],
) -> Result<(Whole<'a>, Witnesses), SectionError> {
    let witnesses = Witnesses(witnesses(reading.boxes(), grid, decided));
    let whole = Whole::read(reading, |r| read_crossing(r, decided))?;
    Ok((whole, witnesses))
}

/// The decided points' witnesses a crossing reading kept
/// ([`read_listing`]).
pub(super) struct Witnesses(Vec<Option<(Point3<f64>, f64)>>);

impl Witnesses {
    /// The listing of `decided`, these its witnesses.
    pub(super) fn of<'d>(&'d self, decided: &'d [sweep::Critical]) -> Listing<'d> {
        Listing {
            decided,
            witnesses: &self.0,
        }
    }
}

/// Whether the decided points cross the section's other components: a
/// node, whose arcs end at it, or a touch beside components with ends.
/// Such a section is read whole with the points handed in
/// ([`read_crossing`], [`listed`]), every arc listed.
pub(super) fn crosses(decided: &[sweep::Critical], reach: ChartReach) -> bool {
    decided.iter().any(|c| c.kind == sweep::Kind::Node) || (!decided.is_empty() && reach.any())
}

/// **The section read whole with the decided points handed in** (C5):
/// each node's box a march ends on entering, and carries its arc on to
/// the node's point from, and every point's box a region seeding skips
/// and accounting reads.
///
/// # Errors
///
/// [`SectionError::Pinched`]: [`NurbsSectionRead::CriticalUnread`] where the reading's
/// accounting does not close, `SectionLimbRead::TubeTransversality` where an arc's tube
/// enclosure is decided a sliver or left undecided across the band
/// ([`crate::ssi::SsiError::tube_enclosure_undecided`]); any other
/// refusal of the reading mapped, its cause
/// carried ([`super::whole_reading_refused`]).
pub(super) fn read_crossing(
    reading: &mut crate::ImplicitSection<'_>,
    decided: &[sweep::Critical],
) -> Result<crate::ssi::SsiOutcome, SectionError> {
    let nodes: Vec<(UvRect, (f64, f64))> = decided
        .iter()
        .filter(|c| c.kind == sweep::Kind::Node)
        .map(|c| (c.region, c.at))
        .collect();
    let claimed: Vec<UvRect> = decided.iter().map(|c| c.region).collect();
    reading.hand_criticals(&nodes, &claimed);
    reading.read_all().map_err(crossing_refused)
}

/// **A point of the wall within the band never lets the certified empty
/// stand** (`crates/geom-brep/README.md`: anything in band escalates), on
/// the path where the sweep `declined` and the wall was read `whole`
/// against `form`. A whole reading with no branch and no region is the
/// empty, which stands only where the sweep's floor cell does not read
/// within the band and the wall's sides are past it
/// ([`sides::past_the_band`]). With either, nothing is asked.
///
/// # Errors
///
/// [`SectionError::Escalated`] with the floor cell's escalation, where its
/// `φ` in metres reads within the band (decided Zero, or in band); and
/// [`sides::past_the_band`]'s.
fn never_empty_in_band(
    whole: &Whole<'_>,
    declined: sweep::Declined,
    (net, form): (&geom::NurbsSurface<f64>, &ImplicitForm),
    band: Band,
) -> Result<(), SectionError> {
    if !(whole.out.branches.is_empty() && whole.regions.is_empty()) {
        return Ok(());
    }
    if let sweep::Declined::Floor(_, Some((why, _))) = declined {
        declined.rests();
        return Err(SectionError::undecided_on(why));
    }
    sides::past_the_band(&NurbsBoxes::new(net), form, band)
}

/// **What a crossing section's whole reading refuses as**
/// ([`read_crossing`]): [`NurbsSectionRead::CriticalUnread`] where its accounting does not
/// close, `SectionLimbRead::TubeTransversality` where an arc's tube enclosure is decided a
/// sliver or left undecided across the band, and every other refusal,
/// an in-band clearance's escalation among them, mapped with its cause
/// carried ([`super::whole_reading_refused`]).
fn crossing_refused(e: crate::ssi::SsiError) -> SectionError {
    match e {
        // The surfaces meet within the band at a decided point beside
        // components the reading's accounting could not close on: the
        // pair is near tangent there, and reads so, as the
        // classification's pinch did before the points were listed.
        crate::ssi::SsiError::CellBudget { .. }
        | crate::ssi::SsiError::ExhaustivenessInconclusive(_) => SectionError::Pinched {
            predicate: NurbsSectionRead::CriticalUnread.erased(),
        },
        // An arc's tube enclosure beside a decided point is decided a
        // sliver, or left undecided across the band: the decided point
        // is where the surfaces meet within the band (a node whose
        // lines nearly meet), and the pinch is named by the tube's
        // decision. An in-band clearance's escalation keeps its cause.
        e if matches!(e, crate::ssi::SsiError::TubeStraddles { .. })
            || e.tube_enclosure_undecided() =>
        {
            SectionError::Pinched {
                predicate: SectionLimbRead::TubeTransversality.erased(),
            }
        }
        other => super::whole_reading_refused(other),
    }
}

/// The decided points a whole reading was handed, beside its outcome
/// ([`listed`]): the points in the sweep's order, and each one's witness.
pub(super) struct Listing<'d> {
    /// The points decided Zero.
    pub decided: &'d [sweep::Critical],
    /// Each point's witness ([`witnesses`]).
    pub witnesses: &'d [Option<(Point3<f64>, f64)>],
}

/// Each decided critical point's witness, the wall's point at its box's
/// enclosure's centre put on the world's grid about `grid`, and that
/// enclosure's reach from it, its pad ([`Box3::centre_and_reach_on`]).
pub(super) fn witnesses(
    boxes: &crate::ssi::enclose::NurbsBoxes<'_, f64>,
    grid: Anchor,
    decided: &[sweep::Critical],
) -> Vec<Option<(Point3<f64>, f64)>> {
    decided
        .iter()
        .map(|c| {
            c.cell
                .window()
                .and_then(|w| boxes.rect_box(w).centre_and_reach_on(grid))
        })
        .collect()
}

/// **The section a loop-free sweep's verdict is** (module docs), the
/// pass's ends `reach` and the critical points `decided` Zero:
///
/// - none decided: no component where the pass found no end, else
///   [`Components::Reaching`] on the sides it found them on;
/// - only touches and no end: each touch a point component, its witness
///   the wall's point at its box and its pad that box's reach, each a
///   tangency decided Zero, the reading the interior-loop guard's touch
///   arm takes.
///
/// A node, or touches beside components with ends, crosses the section
/// ([`crosses`]): the caller reads it whole with the points handed in
/// and lists every arc ([`read_listing`]), so it never reaches here.
pub(super) fn loop_free(
    pose: SplineImplicitPose<f64>,
    reach: ChartReach,
    decided: &[sweep::Critical],
    witnesses: &[Option<(Point3<f64>, f64)>],
) -> PairSection<f64> {
    if decided.is_empty() {
        let Some(reached) = super::Reached::new(pose.order(ChartReach::default(), reach)) else {
            return pose.section(Components::Counted(Vec::new()));
        };
        return pose.section(Components::Reaching(reached));
    }
    debug_assert!(
        !crosses(decided, reach),
        "a section its decided points cross is read whole, not here"
    );
    let mut components = Vec::with_capacity(decided.len());
    let mut verdicts = Vec::with_capacity(decided.len());
    for (c, &witness) in decided.iter().zip(witnesses) {
        components.push(SectionComponent {
            shape: ComponentShape::Point,
            winds: [false, false],
            witness: witness.map(|(q, _)| q),
            pad: witness.map_or(0.0, |(_, pad)| pad),
            carrier: ClassCarrier::Unminted(super::NoCarrier::Touch),
            cut_ends: None,
        });
        verdicts.push(super::ZeroVerdict {
            decision: super::SectionDecision::Tangency(NurbsSectionRead::CriticalValue.erased()),
            margin: c.margin,
        });
    }
    pose.section_deciding(Components::Counted(components), verdicts)
}

/// **The section read whole** (module docs): C3's reading, every
/// component listed, on the boundary pass the classification ran where
/// it carried one.
///
/// # Errors
///
/// The whole reading's refusal, mapped (module docs), and
/// [`SectionError::Unaccounted`] for a branch that ends off the wall's
/// rectangle, which the chart lanes' readings never march; a curved
/// partner's is [`curved::whole`]'s.
pub(super) fn whole(
    pose: &SplineImplicitPose<f64>,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    match pose.posed() {
        Some(posed) => whole_read(&posed, band)?.written_back(
            PairPose::SplineImplicit(Box::new(pose.clone())),
            &pose.searched_pairs(&posed),
            posed.grid,
        ),
        None => whole_read(pose, band),
    }
}

/// [`whole`] on the pose as it is read: about its anchor, or the
/// world's own.
fn whole_read(
    pose: &SplineImplicitPose<f64>,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    if !pose.is_plane() {
        return curved::whole(pose, band);
    }
    let pivot = pose.pivot();
    let (reading, _) = pivot.reading(pose, band)?;
    let reading = match &pose.pass {
        Some(carried) => reading
            .with_pass((&carried.0, BoundaryPass::clone(&carried.1)))
            .map_err(super::whole_reading_refused)?,
        None => reading,
    };
    let form = reading.form().clone();
    let out = Whole::read(reading, |r| {
        r.read_all().map_err(super::whole_reading_refused)
    })?;
    listed(
        pose,
        Bracketed {
            surface: &pivot.plane,
            form: &form,
        },
        out,
        None,
        band,
    )
}

/// The sides a boundary region reaches.
fn contact_reach(region: &SsiBoundaryContact) -> ChartReach {
    match *region {
        SsiBoundaryContact::Side { side, .. } => ChartReach::side(side),
        SsiBoundaryContact::Corner { corner, .. } => ChartReach::corner(corner),
    }
}

/// **The whole reading's outcome, each boundary region beside its row**
/// ([`listed`]'s input): the branches the reading certified, and each
/// region its boundary pass reported with its row
/// ([`crate::ImplicitSection::region_rows`]), read off the one pass the
/// outcome was.
///
/// The reading is kept, for a reader of its branches to ask them finer
/// ([`Self::finer`]).
pub(super) struct Whole<'a> {
    /// The reading.
    reading: crate::ImplicitSection<'a>,
    /// The outcome, its regions moved to `regions`.
    out: crate::ssi::SsiOutcome,
    /// Each region with its row, in the pass's order.
    regions: Vec<RegionRow>,
}

impl<'a> Whole<'a> {
    /// `reading`'s regions with their rows, then its outcome, read by
    /// `all`.
    ///
    /// # Errors
    ///
    /// The pass's refusal, mapped ([`super::whole_reading_refused`]);
    /// `all`'s; [`SectionError::Unaccounted`] where the outcome's
    /// regions are not the ones the rows were read off.
    pub(super) fn read(
        mut reading: crate::ImplicitSection<'a>,
        all: impl FnOnce(
            &mut crate::ImplicitSection<'a>,
        ) -> Result<crate::ssi::SsiOutcome, SectionError>,
    ) -> Result<Self, SectionError> {
        let regions = reading
            .region_rows()
            .map_err(super::whole_reading_refused)?;
        let mut out = all(&mut reading)?;
        let boundary = std::mem::take(&mut out.boundary);
        if !boundary.iter().eq(regions.iter().map(|r| &r.region)) {
            return Err(SectionError::Unaccounted {
                cause: "the boundary regions' rows were read off another pass than the \
                        outcome's"
                    .to_owned(),
            });
        }
        Ok(Self {
            reading,
            out,
            regions,
        })
    }

    /// The branches `which` names read again on shorter spans
    /// ([`crate::ImplicitSection::finer`]); whether any was. Not where the
    /// section on them is refused: that is no fault of the section as it
    /// stands, which was proved whole and is still read.
    fn finer(&mut self, which: impl Fn(usize) -> bool) -> bool {
        match self.reading.finer(which) {
            Ok(Some(out)) => {
                self.out = out;
                true
            }
            Ok(None) | Err(_) => false,
        }
    }
}

/// **The whole reading's outcome as the section's components** (module
/// docs), with the decided points it was handed, if any ([`Listing`]):
///
/// - each node listed (C5): its point, the wall's normal, its two lines
///   and the side of each other the surfaces lie on in sector 0, read off
///   the Hessian that decided it; refused ([`NurbsSectionRead::NodeBox`]) where its point
///   is not placed within the band;
/// - each arc end at a node named by the ray it leaves along: the ray
///   whose sector holds its tube's last box before the node's, checked
///   against its end tangent ([`ray_at`]); a node whose rays are not each
///   claimed by exactly one end refuses ([`NurbsSectionRead::NodeRay`]);
/// - each touch a point component with its witness;
/// - each point a tangency decided Zero, and the arcs sharing nodes one
///   node-joined set ([`NodeSet`]).
///
/// - each branch carried as the reading fitted it, on its cells
///   ([`cells`]), an arc to a node carried on to it;
/// - each carried proof names the plane as `pose` states it, where it can
///   ([`crate::locus_certificate::LocusCertificate::naming`]);
/// - each `Side` region's certified row an open arc along its side,
///   carried as a branch is ([`Whole`]); a region whose row
///   refused carries that refusal ([`super::CarryRefusal::SideRow`]),
///   and a `Corner` region no carrier.
///
/// # Errors
///
/// [`SectionError::Unaccounted`] for a branch that ends off the wall's
/// rectangle; [`SectionError::Pinched`] as above, and [`SectionError::Escalated`]
/// for a ray read in the band.
///
/// A branch a reading here refuses is read again on shorter spans, and the
/// refusal stands once it has none left to halve (`ssi::refine`), or once
/// the section on them is refused: the components that read stay listed.
fn listed(
    pose: &SplineImplicitPose<f64>,
    partner: Bracketed<'_>,
    mut whole: Whole<'_>,
    listing: Option<&Listing<'_>>,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    let nodes = placed_nodes(pose, listing, band)?;
    loop {
        let read = listed_once(pose, partner, &whole, (listing, &nodes), band);
        let refused = |k: usize| match &read {
            // A node's ray is named by its arc's last box.
            Err(e) => matches!(e, SectionError::Pinched { .. } | SectionError::Escalated(_)),
            Ok(section) => {
                let Components::Counted(listed) = section.components() else {
                    return false;
                };
                matches!(&listed[k].carrier, ClassCarrier::Fitted(c)
                    if matches!(&**c, Err(e) if e.spans_may_answer()))
            }
        };
        if !((0..whole.out.branches.len()).any(refused) && whole.finer(refused)) {
            return read;
        }
    }
}

/// The section's nodes, one a decided node of `listing`, each placed on
/// the world's grid about the pose's anchor before its width is read
/// (`ssi::pose`, the write-back rule).
///
/// # Errors
///
/// [`SectionError::Pinched`] ([`NurbsSectionRead::NodeBox`]) for one not
/// placed within the band.
fn placed_nodes(
    pose: &SplineImplicitPose<f64>,
    listing: Option<&Listing<'_>>,
    band: Band,
) -> Result<Vec<SectionNode<f64>>, SectionError> {
    let frames: Vec<sweep::NodeFrame> = listing
        .map_or(&[][..], |l| l.decided)
        .iter()
        .filter_map(|c| c.node)
        .map(|f| f.on_grid(pose.grid))
        .collect::<Option<_>>()
        .ok_or(SectionError::Pinched {
            predicate: NurbsSectionRead::NodeBox.erased(),
        })?;
    if frames
        .iter()
        .any(|f| f.width.is_nan() || f.width > band.zero())
    {
        return Err(SectionError::Pinched {
            predicate: NurbsSectionRead::NodeBox.erased(),
        });
    }
    Ok(frames
        .iter()
        .map(|f| SectionNode {
            point: f.point,
            normal: f.normal,
            lines: f.lines,
            above: Some(if f.wall_above {
                pose.wall_side()
            } else {
                pose.wall_side().other()
            }),
        })
        .collect())
}

/// [`listed`] of the branches as they stand, with the section's `nodes`.
fn listed_once(
    pose: &SplineImplicitPose<f64>,
    partner: Bracketed<'_>,
    Whole { out, regions, .. }: &Whole<'_>,
    (listing, nodes): (Option<&Listing<'_>>, &[SectionNode<f64>]),
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    let (decided, witnesses) = listing.map_or((&[][..], &[][..]), |l| (l.decided, l.witnesses));
    let side = |tip: BranchTip| match tip {
        BranchTip::Rim(at) => ChartReach::side(at.side),
        BranchTip::Node(_) | BranchTip::Cut => ChartReach::default(),
    };
    let open = |on_wall: ChartReach| ComponentShape::Open {
        ends: ComponentEnds {
            rims: pose.order(ChartReach::default(), on_wall),
            ..ComponentEnds::default()
        },
    };
    // Each node's arc ends: the component, whether it is the start, and
    // the ray it leaves the node along, the one whose sector holds its
    // tube's last box, checked against its end tangent ([`ray_at`]).
    let mut at_node: Vec<Vec<(usize, bool, usize)>> = vec![Vec::new(); nodes.len()];
    // Each branch with its shape and the nodes its ends stand at, its
    // carrier minted once the listing has named its rays.
    let mut read: Vec<Branched> = Vec::with_capacity(out.branches.len());
    let extent = pose.ball().certified_diameter();
    for b in &out.branches {
        let (shape, minted) = match b.end {
            BranchEnd::Closed => (ComponentShape::Loop, Ok([None, None])),
            BranchEnd::Rim { from, to } => (
                open(ChartReach::side(from.side).or(ChartReach::side(to.side))),
                Ok([None, None]),
            ),
            BranchEnd::Node { from, to } => {
                let mut ends = [None, None];
                for (e, tip) in [from, to].into_iter().enumerate() {
                    let BranchTip::Node(n) = tip else {
                        continue;
                    };
                    let (node, list) =
                        nodes
                            .get(n)
                            .zip(at_node.get_mut(n))
                            .ok_or(SectionError::Pinched {
                                predicate: NurbsSectionRead::NodeRay.erased(),
                            })?;
                    let ray = ray_at(b, pose.net(), (e, node), extent, band)?;
                    list.push((read.len(), e == 0, ray));
                    ends[e] = Some(n);
                }
                (open(side(from).or(side(to))), Ok(ends))
            }
            BranchEnd::Cut => {
                return Err(SectionError::Unaccounted {
                    cause: "a branch of the spline × implicit reading ended off the wall's \
                            rectangle, where no side of the wall's chart holds it"
                        .to_owned(),
                });
            }
        };
        read.push((b.clone(), shape, minted));
    }
    let marched = read.len();
    let mut unread = Vec::new();
    for (RegionRow { row, .. }, reach) in on_the_wall(regions, pose.net(), band) {
        match row {
            Some(Ok(b)) => read.push((b.clone(), open(reach), Ok([None, None]))),
            Some(Err(e)) => unread.push((
                reach,
                ClassCarrier::Fitted(Box::new(Err(super::CarryError::Refused(
                    super::CarryRefusal::SideRow(e.clone()),
                )))),
            )),
            None => unread.push((reach, ClassCarrier::Unminted(super::NoCarrier::WallRegion))),
        }
    }
    for (n, ends) in at_node.iter().enumerate() {
        let mut claimed = [false; 4];
        for &(k, start, ray) in ends {
            if claimed[ray] {
                return Err(SectionError::Pinched {
                    predicate: NurbsSectionRead::NodeRay.erased(),
                });
            }
            claimed[ray] = true;
            let (line, sense) = SectionNode::<f64>::RAYS[ray];
            let end = Some(NodeEnd {
                node: n,
                line,
                sense,
            });
            if let ComponentShape::Open { ends } = &mut read[k].1 {
                if start {
                    ends.nodes.start = end;
                } else {
                    ends.nodes.end = end;
                }
            }
        }
        if claimed != [true; 4] {
            return Err(SectionError::Pinched {
                predicate: NurbsSectionRead::NodeRay.erased(),
            });
        }
    }
    let joints = joints(pose, read.split_at(marched), band);
    // Each arc's cells, the section's arcs held apart on them, then each
    // arc carried on the cells it was held apart by.
    let mut arcs: Vec<cells::Listed<cells::OneWall<'_>>> = read
        .iter()
        .map(|(b, _, minted)| match minted {
            Ok(ends) => cells::Listed::arc(cells::Enclosure::first_on(
                b,
                (pose.net(), pose.grid),
                partner,
                *ends,
                band,
            )),
            Err(why) => cells::Listed::Bare(*why),
        })
        .collect();
    let meeting: Vec<cells::Joint> = joints
        .iter()
        .filter_map(|joint| cells::Joint::of(joint, band))
        .collect();
    let meets = cells::apart_but_at(&mut arcs, &meeting, band);
    let mut components = Vec::with_capacity(read.len() + unread.len());
    for (((b, shape, _), arc), meet) in read.iter().zip(arcs).zip(meets) {
        let witness = witness(b, (pose.net(), pose.grid), partner);
        let carrier = arc.carrier(meet, |cells| cells.carried(b, *shape, pose.partner_first));
        let winds = match &carrier {
            ClassCarrier::Fitted(carried) => carried
                .as_ref()
                .as_ref()
                .map_or([false, false], |c| c.winds),
            _ => [false, false],
        };
        components.push(SectionComponent {
            shape: *shape,
            winds,
            witness: witness.map(|(q, _)| q),
            pad: witness.map_or(0.0, |(_, pad)| pad),
            carrier,
            cut_ends: None,
        });
    }
    components.extend(unread.into_iter().map(|(reach, carrier)| SectionComponent {
        shape: open(reach),
        winds: [false, false],
        witness: None,
        pad: 0.0,
        carrier,
        cut_ends: None,
    }));
    for (c, &witness) in decided.iter().zip(witnesses) {
        if c.kind == sweep::Kind::Touch {
            components.push(SectionComponent {
                shape: ComponentShape::Point,
                winds: [false, false],
                witness: witness.map(|(q, _)| q),
                pad: witness.map_or(0.0, |(_, pad)| pad),
                carrier: ClassCarrier::Unminted(super::NoCarrier::Touch),
                cut_ends: None,
            });
        }
    }
    let verdicts = decided
        .iter()
        .map(|c| super::ZeroVerdict {
            decision: super::SectionDecision::Tangency(NurbsSectionRead::CriticalValue.erased()),
            margin: c.margin,
        })
        .collect();
    let node_sets = node_joined(&components, nodes.len(), [false, false]);
    let stated = pose.partner.clone();
    Ok(pose
        .clone()
        .section_listing(
            Components::Counted(components),
            verdicts,
            nodes.to_vec(),
            node_sets,
            joints,
        )
        .naming(&stated, band))
}

/// **The section's points on the seams of a closed wall**
/// ([`SectionJoint`]), of the branches `read` as they are listed: each
/// arc end on a side of a channel the wall closes in, and the one end
/// that stands at it on the opposite side. The two are one point where
/// their distance is decided zero and each is so of no other end
/// ([`partners`]); their
/// directions are one where the turn between them, levered at the
/// section's scale, is decided zero, and leave the seam where their turn
/// off it is decided positive.
///
/// `read` is the marched arcs, then the lines along a side of the chart. A
/// marched arc's end names the side it is on. A line's end names the side
/// it lies along, whose whole length it is, so it stands on the side of the
/// other channel at that end.
fn joints(
    pose: &SplineImplicitPose<f64>,
    (marched, lines): (&[Branched], &[Branched]),
    band: Band,
) -> Vec<SectionJoint<f64>> {
    let net = pose.net();
    let lever = pose.ball().lever();
    let mut tips: Vec<(ChartSide, SeamEnd)> = Vec::new();
    for (k, (b, ..)) in marched.iter().chain(lines).enumerate() {
        let (from, to) = match b.end {
            BranchEnd::Rim { from, to } => (BranchTip::Rim(from), BranchTip::Rim(to)),
            BranchEnd::Node { from, to } => (from, to),
            BranchEnd::Closed | BranchEnd::Cut => continue,
        };
        let (t0, t1) = b.params();
        for (tip, end, t, sense) in [
            (from, SpanEnd::Start, t0, 1.0),
            (to, SpanEnd::End, t1, -1.0),
        ] {
            let BranchTip::Rim(at) = tip else {
                continue;
            };
            let (side, along) = if k < marched.len() {
                (at.side, at.t)
            } else {
                let (fixed, (lo, hi)) = match at.side.fixed {
                    ChartAxis::U => (ChartAxis::V, net.knot_values_u().domain()),
                    ChartAxis::V => (ChartAxis::U, net.knot_values_v().domain()),
                };
                let across = ChartSide {
                    fixed,
                    end: match end {
                        SpanEnd::Start => ChartEnd::Low,
                        SpanEnd::End => ChartEnd::High,
                    },
                };
                let along = match at.side.end {
                    ChartEnd::Low => lo,
                    ChartEnd::High => hi,
                };
                (across, along)
            };
            let (point, tangent) = b.carrier().ders1(t);
            let end = SeamEnd {
                at: (k, end),
                point,
                leaves: (tangent * sense).normalize(),
                along,
            };
            tips.push((side, end));
        }
    }
    if tips.is_empty() {
        return Vec::new();
    }
    // Whether the wall closes is asked only where an arc ends on a side.
    let closed = crate::curve_face::spline_face::ClosedIn::of(net, band);
    let on = |fixed, end| {
        let side = ChartSide { fixed, end };
        tips.iter()
            .filter(move |(s, _)| *s == side)
            .map(|&(_, e)| e)
            .collect::<Vec<_>>()
    };
    let mut out = Vec::new();
    for channel in [ChartAxis::U, ChartAxis::V] {
        if !closed.holds(channel) {
            continue;
        }
        let (low, high) = (on(channel, ChartEnd::Low), on(channel, ChartEnd::High));
        let at = |ends: &[SeamEnd]| ends.iter().map(|e| e.point).collect::<Vec<_>>();
        let partner = partners(&at(&low), &at(&high), band);
        for (l, &partner) in low.iter().zip(&partner) {
            out.push(SectionJoint {
                point: l.point,
                joined: partner.and_then(|j| joined(pose, channel, (l, &high[j]), lever, band)),
            });
        }
        for (j, h) in high.iter().enumerate() {
            if !partner.contains(&Ok(j)) {
                out.push(SectionJoint {
                    point: h.point,
                    joined: Err(Unjoined::Partner),
                });
            }
        }
    }
    out
}

/// **The one point of `high` that each of `low` is**, where there is one:
/// decided one point with it, and every other pairing of either decided
/// apart. A third arc that comes in at the seam leaves none, and so does a
/// gap in the band.
fn partners(
    low: &[geom_core::Point3<f64>],
    high: &[geom_core::Point3<f64>],
    band: Band,
) -> Vec<Result<usize, Unjoined>> {
    let one = |l: usize, h: usize| {
        let gap = Margin::norm3(low[l] - high[h]);
        let sign = decide(NurbsSectionRead::SeamEnds, gap, band).map_err(|_| Unjoined::Partner)?;
        Ok(sign == Sign::Zero)
    };
    let sole = |reads: Vec<Result<bool, Unjoined>>| {
        let reads = reads.into_iter().collect::<Result<Vec<_>, _>>()?;
        let mut near = (0..reads.len()).filter(|&i| reads[i]);
        let first = near.next().ok_or(Unjoined::Partner)?;
        near.next().map_or(Ok(first), |_| Err(Unjoined::Partner))
    };
    (0..low.len())
        .map(|l| {
            let h = sole((0..high.len()).map(|h| one(l, h)).collect())?;
            sole((0..low.len()).map(|l| one(l, h)).collect()).map(|_| h)
        })
        .collect()
}

/// An arc's end on a side of the wall's chart ([`joints`]).
#[derive(Clone, Copy)]
struct SeamEnd {
    /// The listed component and which end of it.
    at: (usize, SpanEnd),
    point: geom_core::Point3<f64>,
    /// The unit direction the arc's fitted carrier leaves the end in,
    /// read for its sense alone: it carries the fit's error.
    leaves: Vec3<f64>,
    /// Where along the side the end stands.
    along: f64,
}

/// The ends `low` and `high` joined, which are one point on the seam of
/// the wall's closed `channel` ([`joints`]).
///
/// The section's direction on either side is read off the surfaces, the
/// cross of the partner's normal and the wall's on that side of its chart,
/// so a bend is the wall's own and not the two fits' disagreement.
fn joined(
    pose: &SplineImplicitPose<f64>,
    channel: ChartAxis,
    (low, high): (&SeamEnd, &SeamEnd),
    lever: geom_core::Lever<f64>,
    band: Band,
) -> Result<JoinedEnds<f64>, Unjoined> {
    let net = pose.net();
    let ((u0, u1), (v0, v1)) = (net.knot_values_u().domain(), net.knot_values_v().domain());
    let jets = match channel {
        ChartAxis::U => [net.ders(u0, low.along), net.ders(u1, high.along)],
        ChartAxis::V => [net.ders(low.along, v0), net.ders(high.along, v1)],
    };
    // The direction the section leaves the seam in on each side, away from
    // it: a normal that does not read leaves a margin that decides nothing.
    let [low_leaves, high_leaves] = [(low, jets[0]), (high, jets[1])].map(|(end, jet)| {
        let partner = crate::implicit_gradient(pose.partner(), end.point);
        let line = partner.cross(jet.du.cross(jet.dv)).normalize();
        if line.dot(end.leaves) < 0.0 {
            -line
        } else {
            line
        }
    });
    let turn = Margin::levered((low_leaves + high_leaves).norm(), lever);
    let bends = decide(NurbsSectionRead::SeamBend, turn, band).map_err(|_| Unjoined::Bend)?;
    if bends != Sign::Zero {
        return Err(Unjoined::Bend);
    }
    let seam = match channel {
        ChartAxis::U => jets[0].dv,
        ChartAxis::V => jets[0].du,
    };
    let off = Margin::levered(low_leaves.cross(seam.normalize()).norm(), lever);
    let across = decide(NurbsSectionRead::SeamAcross, off, band).map_err(|_| Unjoined::Along)?;
    if across != Sign::Positive {
        return Err(Unjoined::Along);
    }
    Ok(JoinedEnds {
        ends: [low.at, high.at],
        dir: low_leaves,
    })
}

/// **The boundary regions as lines of the wall**, each with the sides it
/// lies along. A closed wall has one seam and its chart two sides there,
/// so a section along the seam is a region along each: one line, listed
/// once, reaching both, and the other channel's two sides, where it ends: a
/// `Side` region lies along the whole of its side. The line is the low
/// side's row, or the high side's where that alone is certified. An open
/// wall's two sides are two lines.
fn on_the_wall<'r>(
    regions: &'r [RegionRow],
    net: &NurbsSurface<f64>,
    band: Band,
) -> Vec<(&'r RegionRow, ChartReach)> {
    let along = |axis, end| ChartSide { fixed: axis, end };
    let has = |side| {
        regions
            .iter()
            .any(|r| matches!(r.region, SsiBoundaryContact::Side { side: s, .. } if s == side))
    };
    let seams: Vec<ChartAxis> = [ChartAxis::U, ChartAxis::V]
        .into_iter()
        .filter(|&axis| has(along(axis, ChartEnd::Low)) && has(along(axis, ChartEnd::High)))
        .collect();
    // Whether the wall closes is asked only where a region lies on both.
    let closed =
        (!seams.is_empty()).then(|| crate::curve_face::spline_face::ClosedIn::of(net, band));
    let one = |axis| closed.is_some_and(|c| c.holds(axis)) && seams.contains(&axis);
    let certified = |side| {
        regions.iter().any(|r| {
            matches!(r.region, SsiBoundaryContact::Side { side: s, .. } if s == side)
                && matches!(r.row, Some(Ok(_)))
        })
    };
    let listed_off = [ChartAxis::U, ChartAxis::V].map(|axis| {
        let high = certified(along(axis, ChartEnd::High));
        if high && !certified(along(axis, ChartEnd::Low)) {
            ChartEnd::High
        } else {
            ChartEnd::Low
        }
    });
    regions
        .iter()
        .filter_map(|r| {
            let reach = contact_reach(&r.region);
            let SsiBoundaryContact::Side { side, .. } = r.region else {
                return Some((r, reach));
            };
            if !one(side.fixed) {
                return Some((r, reach));
            }
            let (across, off) = match side.fixed {
                ChartAxis::U => (ChartAxis::V, listed_off[0]),
                ChartAxis::V => (ChartAxis::U, listed_off[1]),
            };
            let reach = [
                along(side.fixed, ChartEnd::Low),
                along(side.fixed, ChartEnd::High),
                along(across, ChartEnd::Low),
                along(across, ChartEnd::High),
            ]
            .into_iter()
            .fold(reach, |reach, s| reach.or(ChartReach::side(s)));
            (side.end == off).then_some((r, reach))
        })
        .collect()
}

/// A listed branch's carrier to mint: the nodes its ends stand at, or
/// why it has none ([`listed`]).
type Minted = Result<[Option<usize>; 2], super::NoCarrier>;

/// A branch as it is listed: its shape and its carrier to mint.
type Branched = (SsiBranch, ComponentShape, Minted);

/// **The ray an arc end leaves its node along** (C5), by index in
/// [`SectionNode::RAYS`]: the ray whose sector holds the last box of the
/// arc's tube before the node's box, each point of the box's image
/// nearer that ray's direction from the node than any other ray's (its
/// lead over each certified positive, as an enclosure over the box);
/// and the carrier's end tangent, leaving the node, must name the same
/// ray, its lead over the next decided levered by the feature extent (a
/// difference of cosines, read as a sine is). `end` is the branch's
/// start (0) or its end (1), at `node`.
///
/// # Errors
///
/// [`SectionError::Pinched`] ([`NurbsSectionRead::NodeRay`]) where no sector holds the
/// last box, or the end tangent names another ray;
/// [`SectionError::Escalated`] where the tangent's lead reads in the band;
/// [`SectionError::Unaccounted`] where the arc's tube does not end in the
/// node's box, or holds no box of its own before it.
fn ray_at(
    b: &SsiBranch,
    net: &NurbsSurface<f64>,
    (end, node): (usize, &SectionNode<f64>),
    extent: geom_core::Lever<Interval>,
    band: Band,
) -> Result<usize, SectionError> {
    let pinched = || SectionError::Pinched {
        predicate: NurbsSectionRead::NodeRay.erased(),
    };
    let last = before_node(b, end)?;
    // A sector is the points on one side of each of two lines, the
    // sum's and the difference's of two neighbouring rays, which are
    // square: the box is taken in the frame of the two, where each is a
    // coordinate, so the reading turns with the pair.
    let [r, s, ..] = node.rays();
    let seat = Seat::along(node.point, r + s, r - s);
    let image = UvWindow::new(last.u.0, last.u.1, last.v.0, last.v.1)
        .map(|r| NurbsBoxes::written_in(net, seat).rect_box(r))
        .ok_or_else(pinched)?;
    let along = |d: Vec3<f64>| {
        let [x, y, z] = seat.turn(&[d.x, d.y, d.z].map(Interval::from_certified));
        image.x * x + image.y * y + image.z * z
    };
    // The end tangent, leaving the node.
    let (t, sense) = if end == 0 {
        (b.params().0, 1.0)
    } else {
        (b.params().1, -1.0)
    };
    let tangent = b.carrier().ders1(t).1 * sense;
    named_ray(along, tangent, node, extent, band)
}

/// The window of an arc's certified chart tube, laid as the certificate
/// records, next to the node's box at its `end` ([`ray_at`]).
///
/// # Errors
///
/// [`SectionError::Unaccounted`] where the arc's tube does not end in
/// the node's box, or holds no box of its own before it.
pub(super) fn before_node(b: &SsiBranch, end: usize) -> Result<UvRect, SectionError> {
    let unread = |cause: &str| SectionError::Unaccounted {
        cause: cause.to_owned(),
    };
    let (
        SsiTube::Chart {
            pad_u,
            pad_v,
            nodes,
            layout,
            ..
        },
        Some(pcurve),
    ) = (b.certificate().tube, b.pcurve_b.as_ref())
    else {
        return Err(unread(
            "an arc to a node holds no chart tube on the wall's pcurve",
        ));
    };
    let windows = crate::ssi::certify::chart_tube(pcurve, (pad_u, pad_v), nodes, layout)
        .ok_or_else(|| unread("an arc to a node's chart tube does not read"))?;
    // The window at the end, and the one before it, toward the arc.
    let (at, before) = match end {
        0 => (Some(0), Some(1)),
        _ => (windows.len().checked_sub(1), windows.len().checked_sub(2)),
    };
    let (Some(w), Some(last)) = (
        at.and_then(|k| windows.get(k)),
        before.and_then(|k| windows.get(k)),
    ) else {
        return Err(unread("an arc to a node's chart tube holds one window"));
    };
    if !w.node {
        return Err(unread(
            "an arc to a node's chart tube does not end in the node's box",
        ));
    }
    if last.node {
        return Err(unread(
            "an arc between two nodes holds no window of its own between their boxes",
        ));
    }
    Ok(last.rect)
}

/// **The ray an arc end names at its node** (C5), by index in
/// [`SectionNode::RAYS`], from `along`, an enclosure of `(p − node)·d` for a
/// direction `d` over the last box of the arc's tube before the node's
/// ([`along_box`] of a world box), and `tangent`, the carrier's end tangent
/// leaving the node ([`ray_at`]'s rule, on any lane's tube).
///
/// # Errors
///
/// As [`ray_at`], but for an unread tube.
pub(super) fn named_ray(
    along: impl Fn(Vec3<f64>) -> Interval,
    tangent: Vec3<f64>,
    node: &SectionNode<f64>,
    extent: geom_core::Lever<Interval>,
    band: Band,
) -> Result<usize, SectionError> {
    let pinched = || SectionError::Pinched {
        predicate: NurbsSectionRead::NodeRay.erased(),
    };
    let rays = node.rays();
    let lead = |i: usize, j: usize| along(rays[i] - rays[j]);
    let sector = (0..4)
        .find(|&i| {
            (0..4)
                .filter(|&j| j != i)
                .all(|j| certified_lo(lead(i, j)) > 0.0)
        })
        .ok_or_else(pinched)?;
    let dots = rays.map(|r| tangent.dot(r) / tangent.norm());
    let best = SectionNode::<f64>::nearest_ray(dots);
    let next = SectionNode::<f64>::nearest_ray(core::array::from_fn(|i| {
        if i == best {
            f64::NEG_INFINITY
        } else {
            dots[i]
        }
    }));
    let d = geom_core::k_stats::decide_reported(
        NurbsSectionRead::NodeRay,
        Margin::levered(Interval::from_certified(dots[best] - dots[next]), extent),
        band,
    )
    .map_err(SectionError::undecided)?;
    match d.sign {
        Sign::Positive if best == sector => Ok(sector),
        Sign::Positive | Sign::Negative => Err(pinched()),
        Sign::Zero => Err(SectionError::undecided_on(
            geom_core::k_stats::gate_rejection(
                NurbsSectionRead::NodeRay,
                d,
                band,
                geom_core::SizedPass::NonZero,
            )
            .erased(),
        )),
    }
}

/// [`named_ray`]'s reading over the world box `image`, about `node`.
pub(super) fn along_box(image: Box3, node: Point3<f64>) -> impl Fn(Vec3<f64>) -> Interval {
    let off = |c: Interval, p: f64| c - Interval::from_certified(p);
    let q = [
        off(image.x, node.x),
        off(image.y, node.y),
        off(image.z, node.z),
    ];
    let along = |c: Interval, x: f64| c * Interval::from_certified(x);
    move |d| along(q[0], d.x) + along(q[1], d.y) + along(q[2], d.z)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use geom::NurbsSurface;
    use geom_core::spline::KnotVector;
    use geom_core::{Point3, Vec3};

    use geom_core::Interval;

    use super::{Bracketed, bracket};
    use crate::ssi::exhaust::UvRect;
    use crate::ssi::pose::Anchor;
    use crate::ssi::residual::ImplicitForm;

    /// **A crossing section pinches on the tube's failure to read an arc,
    /// and on nothing else of the tube's** ([`super::crossing_refused`]):
    /// a sliver and an enclosure left undecided across the band
    /// (`SectionLimbRead::TubeTransversalityStraddle`,
    /// `SectionLimbRead::TubeTransversalityStraddleEnd`) refuse as `SectionLimbRead::TubeTransversality`'s pinch,
    /// while an in-band clearance's escalation keeps its cause. Red under
    /// a fold of every tube escalation into the pinch, which every
    /// `pair_section` row leaves green.
    #[test]
    #[allow(clippy::unwrap_used)]
    fn only_the_tubes_failure_to_read_an_arc_pinches_a_crossing() {
        use super::crossing_refused;
        use crate::intersect::SectionError;
        use crate::recourse::Refused;
        use crate::ssi::{SsiError, SsiLimb};
        use geom_core::{Band, Indeterminate, MarginDiag};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let cause = |predicate| Indeterminate {
            margin: MarginDiag::value(5e-9),
            band,
            predicate,
            terminal_sliver: false,
        };
        let escalated = |predicate| SsiError::CertificateEscalated {
            limb: SsiLimb::Tube,
            cause: cause(predicate),
        };
        let pinched = SectionError::Pinched {
            predicate: crate::ssi::certify::SectionLimbRead::TubeTransversality.erased(),
        };
        let sliver = SsiError::TubeStraddles {
            verdict: Refused::of(
                geom_core::Decided {
                    sign: geom_core::Sign::Zero,
                    margin: MarginDiag::value(5e-10),
                    predicate: geom_core::test_support::StandIn::Reading.erased(),
                },
                band,
            )
            .unwrap(),
            boxes: 4,
            stop: None,
        };
        assert_eq!(crossing_refused(sliver), pinched);
        for predicate in [
            crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddle.erased(),
            crate::ssi::certify::SectionLimbRead::TubeTransversalityStraddleEnd.erased(),
        ] {
            assert_eq!(
                crossing_refused(escalated(predicate)),
                pinched,
                "{predicate}"
            );
        }
        let in_band = crate::ssi::certify::SectionLimbRead::TubeTransversality.erased();
        assert_eq!(
            crossing_refused(escalated(in_band)),
            SectionError::undecided_on(cause(in_band))
        );
    }

    /// **The pivot's lift reads its stored plane on the polar factor**
    /// (decision 1, PR 7131), the carrier the `Interval` lift reads: on
    /// 4,096 tilted planes placed out to 10 km, a foot a near-graze
    /// `≤ 1e-12` off each 10 to 20 km out along its seam, the lift holds
    /// the foot's double-double height over the polar plane
    /// ([`crate::ssi::residual::polar_truth`]). Red under the stored
    /// origin and normal lifted as points and divided by the normal's
    /// norm (the old `pivot`; first at draw 456), and under them read raw
    /// (draw 36).
    #[test]
    fn a_pivots_lift_reads_its_stored_plane_on_the_polar_factor() {
        use crate::ssi::residual::polar_truth::{height, holds, poses};
        for (n, (frame, foot)) in poses(4096, 1e4).into_iter().enumerate() {
            let lift = crate::ssi::residual::stored_height(&frame, foot);
            assert!(
                holds(lift, height(&frame, foot)),
                "draw {n}: {lift:?} misses the polar truth"
            );
        }
    }

    /// The plane read through `origin` with `normal`, lifted by `lift`
    /// onto the stored plane.
    type Read = (geom::Surface<f64>, ImplicitForm);

    /// The plane through `origin` with `normal`, stored where it is read.
    fn plane(at: (Point3<f64>, Vec3<f64>)) -> Read {
        lifted(at, 0.0)
    }

    /// The plane through `origin` with `normal`, `lift` its height over
    /// the stored plane.
    fn lifted((origin, normal): (Point3<f64>, Vec3<f64>), lift: f64) -> Read {
        let surface = geom::Surface::Plane {
            frame: geom::Frame::new(origin, normal, Vec3::new(1.0, 0.0, 0.0)),
        };
        let form = ImplicitForm::of(&surface)
            .unwrap()
            .lifted(Interval::from_certified(lift));
        (surface, form)
    }

    /// The bracket's partner for a read plane.
    fn on(read: &Read) -> Bracketed<'_> {
        Bracketed {
            surface: &read.0,
            form: &read.1,
        }
    }

    /// The ramp `z = x/2` over `u ∈ [0, 1]`, `y = v ∈ [0, 1]`: its `u`
    /// row runs `x` 0, 0.25, 0.5 over the first knot span and leaps to
    /// `x = 100` over the second, so the net's chart speed is some four
    /// hundred times the first span's.
    fn stretched_ramp() -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [0.0, 0.25, 0.5, 100.0]
            .iter()
            .flat_map(|&x| [Point3::new(x, 0.0, 0.5 * x), Point3::new(x, 1.0, 0.5 * x)])
            .collect();
        NurbsSurface::new(ku, kv, control, vec![1.0; 8]).unwrap()
    }

    /// The whole chart.
    fn everywhere() -> UvRect {
        UvRect {
            u: (0.0, 1.0),
            v: (0.0, 1.0),
        }
    }

    /// The plane `dz` below the ramp's point at `(0.25, ½)`.
    fn below(dz: f64) -> (Point3<f64>, Vec3<f64>) {
        let q = stretched_ramp().eval(0.25, 0.5);
        (Point3::new(0.0, 0.0, q.z - dz), Vec3::new(0.0, 0.0, 1.0))
    }

    /// **The bracket's reach is the segment's, read over its own box,
    /// and closed in on the zero.** The plane `10⁻⁶` below the wall's
    /// point meets the ramp `2·10⁻⁶` back in `x`, `√1.25·2·10⁻⁶` from it
    /// along the wall: the pad bounds that distance and stays within a
    /// quarter over it. Red against the chart speed read over the whole
    /// net (some four hundred times the first span's), against the pad
    /// halved, and against the reach dropped.
    #[test]
    fn the_brackets_reach_is_the_segments_over_its_own_box() {
        let dz = 1e-6;
        let (q, pad) = bracket(
            (&stretched_ramp(), Anchor::WORLD),
            on(&plane(below(dz))),
            (0.25, 0.5),
            everywhere(),
        )
        .expect("the plane crosses the wall beside the point");
        let off = 2.0 * dz * 1.25_f64.sqrt();
        assert!(
            q.distance(stretched_ramp().eval(0.25, 0.5)) <= 1e-15,
            "the witness is the wall's point: {q:?}"
        );
        assert!(
            off <= pad && pad <= 1.25 * off,
            "the pad {pad:e} against the distance {off:e}"
        );
    }

    /// The ramp `z = x/2` with `x = u²` over `u ∈ [0, 1]`, `y = v`: its
    /// chart speed in `u` grows with `u`.
    fn quickening_ramp() -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [0.0, 0.0, 1.0]
            .iter()
            .flat_map(|&x| [Point3::new(x, 0.0, 0.5 * x), Point3::new(x, 1.0, 0.5 * x)])
            .collect();
        NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap()
    }

    /// **The bracket reads the wall's speed over its segment, not at its
    /// point.** On the quickening ramp the wall's point at `u = 0.3`
    /// (`x = 0.09`) and the plane `z = 0.08` (`x = 0.16`, `u = 0.4`):
    /// the section stands `0.07·√1.25` along the wall, and the chart
    /// speed at the point, `0.6·√1.25`, carries the `0.1` of chart to
    /// only `0.06·√1.25`. Red against the speeds read at the point.
    #[test]
    fn the_brackets_speed_is_the_segments_not_the_points() {
        let at = Point3::new(0.0, 0.0, 0.08);
        let (_, pad) = bracket(
            (&quickening_ramp(), Anchor::WORLD),
            on(&plane((at, Vec3::new(0.0, 0.0, 1.0)))),
            (0.3, 0.5),
            everywhere(),
        )
        .expect("the plane crosses the wall beside the point");
        let off = 0.07 * 1.25_f64.sqrt();
        assert!(
            off <= pad && pad <= 1.25 * off,
            "the pad {pad:e} against the distance {off:e}"
        );
    }

    /// **The stored plane's height is read through the lift.** The same
    /// cut as the quickening ramp's, read from a foot `0.01` below the
    /// plane, its lift `−0.01`: the pad is the stored plane's. Red
    /// against the lift dropped (the foot's plane, at `x = 0.14`, is
    /// nearer).
    #[test]
    fn the_bracket_reads_the_stored_plane_through_its_lift() {
        let foot = lifted(
            (Point3::new(0.0, 0.0, 0.07), Vec3::new(0.0, 0.0, 1.0)),
            -0.01,
        );
        let (_, pad) = bracket(
            (&quickening_ramp(), Anchor::WORLD),
            on(&foot),
            (0.3, 0.5),
            everywhere(),
        )
        .expect("the plane crosses the wall beside the point");
        let off = 0.07 * 1.25_f64.sqrt();
        assert!(
            off <= pad && pad <= 1.25 * off,
            "the pad {pad:e} against the distance {off:e}"
        );
    }

    /// **A bracket that leaves its tube window is none.** The same cut,
    /// its window a hair round the point: the segment the bracket needs
    /// leaves it, where the tube proves nothing of the section, so no
    /// witness is had. Red against the window's containment dropped.
    #[test]
    fn a_bracket_that_leaves_its_window_is_none() {
        let hair = UvRect {
            u: (0.25 - 1e-9, 0.25 + 1e-9),
            v: (0.5 - 1e-9, 0.5 + 1e-9),
        };
        assert!(
            bracket(
                (&stretched_ramp(), Anchor::WORLD),
                on(&plane(below(1e-6))),
                (0.25, 0.5),
                hair
            )
            .is_none()
        );
    }

    /// The ramp `z = x/2`, `x = 2u − 1`, `y = v − ½` over `[0, 1]²`: its
    /// point at the chart's middle is the origin.
    fn centred_ramp() -> NurbsSurface<f64> {
        let k = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [-1.0, 1.0]
            .iter()
            .flat_map(|&x| [Point3::new(x, -0.5, 0.5 * x), Point3::new(x, 0.5, 0.5 * x)])
            .collect();
        NurbsSurface::new(k.clone(), k, control, vec![1.0; 4]).unwrap()
    }

    /// **A wall point on the partner, at the origin, is bracketed.** The
    /// plane `z = 0` through the centred ramp's middle point, which is the
    /// origin: `φ` there is zero, so the height's own first step is none,
    /// and the doubling starts from the window's seed. The bracket closes
    /// in on the point itself. Red against a seed read off `φ` alone, or
    /// off the point's distance from the plane's origin (both zero here).
    #[test]
    fn a_wall_point_on_the_partner_at_the_origin_is_bracketed() {
        let through = (Point3::origin(), Vec3::new(0.0, 0.0, 1.0));
        let (q, pad) = bracket(
            (&centred_ramp(), Anchor::WORLD),
            on(&plane(through)),
            (0.5, 0.5),
            everywhere(),
        )
        .expect("the plane crosses the wall at the point");
        assert!(
            q.distance(Point3::origin()) <= 1e-15,
            "the witness is the wall's point: {q:?}"
        );
        assert!(pad < 1e-6, "the bracket closes in on the point: {pad:e}");
    }

    /// The dome `z = −(x − ½)² − (y − ½)²` over `[0, 1]²`, its top `z = 0`
    /// at the centre.
    fn dome() -> NurbsSurface<f64> {
        let k = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let g = [-0.25, 0.25, -0.25];
        let control = (0..9)
            .map(|n| {
                let (i, j) = (n / 3, n % 3);
                #[allow(clippy::cast_precision_loss)]
                Point3::new(0.5 * i as f64, 0.5 * j as f64, g[i] + g[j])
            })
            .collect();
        NurbsSurface::new(k.clone(), k, control, vec![1.0; 9]).unwrap()
    }

    /// **A height that never changes sign is no bracket.** A plane just
    /// above the dome's top meets it nowhere: from a point beside the top
    /// the segment doubles inside the chart with its ends below the plane
    /// at every step, until it leaves the chart. Red against the sign
    /// check dropped (the first segment is taken).
    #[test]
    fn a_height_of_one_sign_is_no_bracket() {
        let above = (Point3::new(0.5, 0.5, 1e-3), Vec3::new(0.0, 0.0, 1.0));
        assert!(
            bracket(
                (&dome(), Anchor::WORLD),
                on(&plane(above)),
                (0.45, 0.5),
                everywhere()
            )
            .is_none()
        );
    }
}
