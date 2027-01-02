//! **Two spline walls: the pair read whole.** The section of two NURBS
//! walls (an approximating surface read as its fit) is C3's whole
//! reading, [`crate::ssi::Section::read_all`], over the product of the
//! two knot rectangles: every branch with its certificate, every region
//! of the rows and corners the caller handed in as known, and the
//! accounting that they are all of them. No pose is decided before it:
//! the pair's tangency is its certificate's (C2), the march's
//! transversality and the boundary pass's.
//!
//! Each piece of the section is a component:
//!
//! - a closed branch is a [`ComponentShape::Loop`], with its witness;
//! - an open branch, which runs between two crossings of the
//!   rectangles, a `Side` region (a handed-in row) and a `Corner` region
//!   (a handed-in corner where the section leaves the domain) are
//!   [`ComponentShape::Open`], reaching the sides of each chart they end
//!   on ([`ChartReach`]); a branch that ends anywhere else is refused,
//!   never read as reaching.
//!
//! **A branch's witness** is the first wall's point at a root of the
//! section the Krawczyk test isolates on a slice through the branch's
//! fitted middle, inside the limb-3 tube box that holds it, and its pad
//! the enclosure's reach ([`crate::ssi::pair::branch_witness`]): limb 3
//! proves the section in the box one arc, the branch's, so the root is a
//! point of the branch. A branch no slice isolates a root of carries no
//! witness. No branch here is asked again on shorter spans, for a witness
//! or for cells that refuse it, as a marched one is (`ssi::refine`): *not
//! yet*, `work/sect/what-the-fitted-spans-left.md`.
//!
//! **A branch is carried as the reading fitted it**, as a spline wall's
//! against an implicit partner is ([`super::ClassCarrier::Fitted`]): on its
//! certificate, its cells read on both walls ([`TwoWalls`]) and held apart
//! from the section's other branches' ([`apart`]). A region carries none
//! ([`super::NoCarrier::RowRegion`]).
//!
//! A refusal maps by name, as the plane × spline lane's does
//! (`pair_section::whole_reading_refused`, the one classification): a
//! tangency the reading reports ([`crate::ssi::SsiError::tangency`]: the
//! march's transversality, a tangency along a handed-in row, an
//! unresolved face of the boundary pass where the section touches or
//! runs along a side, or through a corner, that nothing handed in covers)
//! is a pinch named by its decision; an escalation is the value's
//! escalation; a cap that ran out is that cap ([`SectionError::Spent`]);
//! and any other refusal, the pass's incapacity
//! ([`crate::ssi::PairBoundaryCause`]) and an accounting that did not
//! close among them, is [`SectionError::Unaccounted`], carrying its
//! cause. A row the caller hands in that is no row on a side of each
//! chart is refused the same way, naming why
//! ([`crate::ssi::PairRowRefusal`]).

use geom::{NurbsSurface, Surface};
use geom_core::{Band, Decide, Real};

use super::cells::{Enclosure, Listed, TwoWalls, apart};
use super::{
    ChartReach, ClassCarrier, ComponentEnds, ComponentShape, Components, PairPose, PairSection,
    SectionComponent, SsiLaneOf,
};
use crate::ExtentBall;
use crate::PcurveCache;
use crate::intersect::SectionError;
use crate::ssi::pose::Anchor;
use crate::ssi::{
    AdmittedPair, BoundaryChart, BranchEnd, PairCorner, PairRegion, PairRow, PairStand,
};

#[cfg(test)]
pub(super) mod carry_rows;
#[cfg(test)]
mod turned_rows;

/// **A row the caller hands in as known**: each wall's image of one
/// curve over one parameter span, certified on that wall against that
/// curve, the first wall's then the second's, in the order the pose is
/// asked of ([`crate::ssi::PairRow`], which admits only a row on a side of
/// each chart).
#[derive(Clone, Debug)]
pub struct KnownRow<T: Real> {
    /// The first wall's image, then the second's.
    pub images: [PcurveCache<T>; 2],
}

/// **What a caller hands a spline pair's reading as known**: the rows and
/// the corners the two walls share, and the corners of one that stand on a
/// side of the other, each in the order the pose is asked of. The
/// interior-loop guard builds it from the faces' edges.
#[derive(Clone, Debug)]
pub struct KnownPair<T: Real> {
    /// The shared rows.
    pub rows: Vec<KnownRow<T>>,
    /// The shared corners, a vertex of each face at each.
    pub corners: Vec<PairCorner>,
    /// The corners at one point of both walls where the faces have no
    /// vertex, which a cut took: one the reading cannot read is as one not
    /// handed in.
    pub cut_corners: Vec<PairCorner>,
    /// The corners of one wall that stand on a side of the other.
    pub stands: Vec<PairStand<T>>,
}

impl<T: Real> Default for KnownPair<T> {
    fn default() -> Self {
        Self {
            rows: Vec::new(),
            corners: Vec::new(),
            cut_corners: Vec::new(),
            stands: Vec::new(),
        }
    }
}

/// **Two spline walls**, in the order the section was asked of, with the
/// rows and corners the caller handed in as known.
#[derive(Clone, Debug)]
pub struct SplinePairPose<T: Real> {
    a: Surface<T>,
    b: Surface<T>,
    nets: [NurbsSurface<T>; 2],
    known: KnownPair<T>,
}

impl<T: Real> SplinePairPose<T> {
    /// The pose of `a` and `b`, each a NURBS or an approximating
    /// surface; `None` for any other pair.
    #[must_use]
    pub fn of(a: &Surface<T>, b: &Surface<T>) -> Option<Self> {
        Some(Self {
            nets: [a.spline_chart()?.clone(), b.spline_chart()?.clone()],
            a: a.clone(),
            b: b.clone(),
            known: KnownPair::default(),
        })
    }

    /// The pose with `known` handed in ([`crate::ssi::Section::of_known`]).
    #[must_use]
    pub fn with_known(mut self, known: KnownPair<T>) -> Self {
        self.known = known;
        self
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        (&self.a, &self.b)
    }

    /// The two nets, in the order the pose was asked of.
    pub fn nets(&self) -> &[NurbsSurface<T>; 2] {
        &self.nets
    }

    /// **A ball holding the whole section**: each wall lies in its net's
    /// convex hull (its weights are positive), so the section in the ball
    /// about the first net's control points.
    pub fn ball(&self) -> ExtentBall<T> {
        ExtentBall::of_covered(geom::cover::Cover::net(self.nets[0].control().to_vec()).as_ref())
    }

    /// The pair's section with these components, nothing decided Zero.
    fn section(self, components: Components<T>) -> PairSection<T> {
        let lever = self.ball().lever();
        PairSection {
            pose: PairPose::SplinePair(Box::new(self)),
            decided: Vec::new(),
            components,
            nodes: Vec::new(),
            node_sets: Vec::new(),
            joints: Vec::new(),
            lever,
        }
    }
}

/// **The pair's classification**: the march door's arm, with the rows
/// and corners handed in.
///
/// # Errors
///
/// [`SectionError::WrongLane`] for a pair that is not two spline walls,
/// [`SectionError::NoMarch`] with no `lane`, and the whole reading's
/// refusal, mapped (module docs).
pub(super) fn classified<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    known: KnownPair<T>,
    lane: Option<impl SsiLaneOf<T>>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let pose = SplinePairPose::of(a, b)
        .ok_or(SectionError::WrongLane {
            expected: "two NURBS or approximating surfaces",
        })?
        .with_known(known);
    let lane = lane.ok_or(SectionError::NoMarch { scalar: T::NAME })?;
    lane.spline_pair(pose, band)
}

/// **The section read whole** (module docs).
///
/// # Errors
///
/// The whole reading's refusal, mapped, and [`SectionError::Unaccounted`]
/// for a branch that ends off both rectangles.
pub(super) fn section(
    pose: SplinePairPose<f64>,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    // The pair read about a point of its own (`ssi::pose`), and its
    // section written back to the pose it was asked of.
    let grid = Anchor::of_net(&[&pose.nets[0], &pose.nets[1]], None);
    if grid.is_world() {
        return section_read(pose, grid, band);
    }
    let [na, nb] = pose.nets.clone().map(|n| grid.wall(&n));
    let posed = SplinePairPose {
        a: Surface::Nurbs(std::sync::Arc::new(na.clone())),
        b: Surface::Nurbs(std::sync::Arc::new(nb.clone())),
        nets: [na, nb],
        known: pose.known.clone(),
    };
    // As a search's certificate holds the pair: each operand's net.
    let pair = pose
        .nets
        .clone()
        .map(|n| Surface::Nurbs(std::sync::Arc::new(n)));
    section_read(posed, grid, band)?.written_back(
        PairPose::SplinePair(Box::new(pose)),
        &[pair],
        grid,
    )
}

/// [`section`] on the pose as it is read, about `grid`.
fn section_read(
    pose: SplinePairPose<f64>,
    grid: Anchor,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    let ball = pose.ball();
    let other = SplinePairPose {
        nets: [pose.nets[1].clone(), pose.nets[0].clone()],
        a: pose.b.clone(),
        b: pose.a.clone(),
        known: KnownPair::default(),
    }
    .ball();
    let reach = ball.center().distance(other.center()) + ball.radius() + other.radius();
    let domain = super::domain_about(ball.center(), reach, 2.0 * reach);
    let [na, nb] = &pose.nets;
    // A row the caller hands in that is not a row on a side of each
    // chart is the caller's defect, refused naming it.
    let mut rows = pose
        .known
        .rows
        .iter()
        .map(|r| {
            let [ia, ib] = &r.images;
            PairRow::new((na, ia), (nb, ib)).map_err(|e| SectionError::Unaccounted {
                cause: e.to_string(),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    // In the order they lie, not the order the caller found them in.
    rows.sort_by(PairRow::order);
    let mut corners = pose.known.corners.clone();
    corners.sort();
    let mut cut_corners = pose.known.cut_corners.clone();
    cut_corners.sort();
    let mut stands = pose.known.stands.clone();
    stands.sort_by(PairStand::order);
    let known = AdmittedPair {
        rows,
        corners,
        cut_corners,
        stands,
    };
    let reading = crate::ssi::Section::of_known(na, nb, domain, band, known)
        .map_err(super::whole_reading_refused)?
        .on_grid(grid)
        .read_all()
        .map_err(super::whole_reading_refused)?;
    listed(pose, grid, reading, band)
}

/// **The whole reading as the section's components** (module docs).
///
/// # Errors
///
/// [`SectionError::Unaccounted`] for a branch that ends off both
/// rectangles.
fn listed(
    pose: SplinePairPose<f64>,
    grid: Anchor,
    reading: crate::ssi::PairReading,
    band: Band,
) -> Result<PairSection<f64>, SectionError> {
    let open = |rims: [ChartReach; 2]| ComponentShape::Open {
        ends: ComponentEnds {
            rims,
            ..ComponentEnds::default()
        },
    };
    let on = |p: crate::ssi::BoundaryPoint| {
        let side = ChartReach::side(p.side);
        match p.chart {
            BoundaryChart::First => [side, ChartReach::default()],
            BoundaryChart::Second => [ChartReach::default(), side],
        }
    };
    let out = reading.outcome;
    let mut components = Vec::with_capacity(out.branches.len() + reading.regions.len());
    let mut arcs: Vec<Listed<TwoWalls<'_>>> = out
        .branches
        .iter()
        .map(|b| {
            let nets = (&pose.nets[0], &pose.nets[1]);
            Listed::arc(Enclosure::first_two(b, nets, grid, band))
        })
        .collect();
    let meets = apart(&mut arcs, band);
    for ((b, arc), meet) in out.branches.iter().zip(arcs).zip(meets) {
        let shape = match b.end {
            BranchEnd::Closed => ComponentShape::Loop,
            BranchEnd::Rim { from, to } => {
                let [fa, fb] = on(from);
                let [ta, tb] = on(to);
                open([fa.or(ta), fb.or(tb)])
            }
            BranchEnd::Ring { .. } => {
                return Err(SectionError::Unaccounted {
                    cause: "a branch of the spline pair's reading was closed round a wall, which \
                            the pair's reading does not do"
                        .to_owned(),
                });
            }
            BranchEnd::Node { .. } => {
                return Err(SectionError::Unaccounted {
                    cause: "a branch of the spline pair's reading ended at a node, which the \
                            pair's reading hands no march"
                        .to_owned(),
                });
            }
            BranchEnd::Cut => {
                return Err(SectionError::Unaccounted {
                    cause: "a branch of the spline pair's reading ended off both rectangles, \
                            where no side of either chart holds it"
                        .to_owned(),
                });
            }
        };
        let witness = crate::ssi::pair::branch_witness((&pose.nets[0], &pose.nets[1]), b, grid);
        components.push(SectionComponent {
            shape,
            winds: [false, false],
            witness: witness.map(|(q, _)| q),
            pad: witness.map_or(0.0, |(_, pad)| pad),
            carrier: arc.carrier(meet, |cells| cells.carried(b, shape)),
            cut_ends: None,
        });
    }
    components.extend(reading.regions.iter().map(|region| {
        let rims = match *region {
            PairRegion::Side { sides } => sides.map(ChartReach::side),
            PairRegion::Corner { corners } => corners.map(ChartReach::corner),
            PairRegion::Stand(stand) => {
                let (corner, side) = (
                    ChartReach::corner(stand.corner),
                    ChartReach::side(stand.side),
                );
                match stand.of {
                    BoundaryChart::First => [corner, side],
                    BoundaryChart::Second => [side, corner],
                }
            }
        };
        SectionComponent {
            shape: open(rims),
            winds: [false, false],
            witness: None,
            pad: 0.0,
            carrier: ClassCarrier::Unminted(super::NoCarrier::RowRegion),
            cut_ends: None,
        }
    }));
    Ok(pose.section(Components::Counted(components)))
}
