//! **NURBS × NURBS: one complete section, read at a seed or whole.**
//!
//! The section of two NURBS charts is the full solution set of
//! `S₁(u₁, v₁) = S₂(u₂, v₂)` over the product of the two knot
//! rectangles, traced in ℝ⁴ on the state `(u₁, v₁, u₂, v₂)` by the same
//! marcher, fit and C2 certificate the plane × NURBS lane uses, its
//! limb 3 the two-chart tube ([`super::four`]). [`Section::of`] returns
//! a handle that runs the boundary pass once, at the first reading that
//! needs its crossings, so a seed refused before any trace (off both
//! charts, or where they are tangent) costs no pass. Its two readings are
//! one contract:
//!
//! - [`Section::branch_at`] answers the branch through a seed: a seed
//!   that settles into a tube already certified is that branch; any
//!   other is traced to the crossings it reaches, fitted, refined and
//!   certified, and the answer is the branch whose certified tube holds
//!   the settled seed. What is proved is that the answer is the branch
//!   through the point Newton settled on, not that this is the branch
//!   nearest the seed.
//! - [`Section::all`] answers every branch: each open branch between
//!   crossings, each closed loop from the subdivision's seeds, and the
//!   accounting that every cell of the product is excluded, lies in a
//!   tube, or lies in the regions of the rows and corners handed in.
//!   Exhaustiveness is `all`'s obligation.
//!
//! # The boundary pass
//!
//! A side of either rectangle is a face of the product: one coordinate
//! held, three equations in three unknowns. The pass walks all eight
//! faces ([`super::four::face_roots`]) and keeps each solution the
//! Krawczyk test isolates, settled onto both surfaces with its face's
//! coordinate held: those are the crossings, the only ends an open
//! branch has. A face the walk cannot resolve — the section touching or
//! running along a side, or through a corner, of either rectangle —
//! refuses ([`SsiError::PairBoundaryUnresolved`]), unless the caller
//! handed it in as known:
//!
//! - **A shared row** ([`PairRow`]), a row on a side of both rectangles
//!   with its two certified images, is a [`PairRegion::Side`]. Its
//!   cover is the chain of boxes [`super::four::row_cover`] reads along
//!   it, each at least [`COVER_FLOOR_CELLS`] accounting-floor cells wide
//!   across it, each read one of two ways:
//!   - *the walls cross*: the crossing reading is zero-free across the
//!     first chart's coordinate along the row, so each slice of the box at
//!     that coordinate holds at most one solution;
//!   - *the walls are apart*, so every solution in the box is on the row
//!     to ε ([`super::apart`]).
//!
//!   A closed loop wholly in the cover passes twice through each slice it
//!   reaches, so it lies in boxes read apart alone, and is on the row to
//!   ε. One partly in it runs on outside, where the walk or the
//!   accounting meets it. The boxes are contact cells in the accounting,
//!   and the pass walks no piece they hold. Where one wall's side stops
//!   along the other's, a cell past the row's end is read as a shared
//!   corner is, by the walls being apart.
//! - **A shared corner** ([`PairCorner`]), a corner of both rectangles,
//!   is read over a cell as deep along each coordinate (the widest of
//!   the same rungs that reads it). The section's
//!   direction there, the generalized cross product of the Jacobian,
//!   must have every component one-signed over the cell, so every arc
//!   in it is monotone in each coordinate. Where those signs point the
//!   section into the domain along every coordinate, or out along every
//!   one, a branch starts at the corner, a crossing the trace starts
//!   from. Otherwise the corner is a [`PairRegion::Corner`], whose cell is
//!   a contact cell. What the cell's reading proves is that no arc closes
//!   in it: each is monotone in every coordinate. An arc may cross the
//!   cell from one inner face to another without touching the domain's
//!   boundary; it is then part of a component that runs on outside the
//!   cell, which the trace and the accounting meet there. A component
//!   lying wholly in the cell has both ends on the domain's boundary, and
//!   the region stands for those. Where the walls run on smoothly
//!   through the corner no such signs are read, and the cell is read by
//!   the walls being apart: every solution in it is the corner to ε, no
//!   branch starts there, and the corner is a region.
//! - **A cut corner** ([`AdmittedPair::cut_corners`]): a corner of both
//!   rectangles that a cut took from a face, so that no vertex stands
//!   there. It is read as a shared corner is, and one that does not read
//!   leaves its pieces to the walk. Its cell, as a shared corner's, is of
//!   the product of the two charts, and answers for its own states alone:
//!   where one point is two corners of a chart, as on a closed wall's seam
//!   or a collapsed side, each is a cell of its own.
//! - **A corner that stands on a side** ([`PairStand`]): a corner of one
//!   rectangle at a point inside a side of the other's, as where a boss
//!   stands on part of a wall's edge. The walls leave the corner's two
//!   sides and the side it stands on one way each, and the side runs on
//!   both ways, so it is two cells, one each way along the side, each read
//!   as a shared corner's by the walls being apart. Where both read, every
//!   solution in them is the corner to ε, and it is a
//!   [`PairRegion::Stand`]; otherwise its pieces are left to the walk.
//! - **A crossing of two sides** ([`PairMeet`]): a point inside a side of
//!   each rectangle, as where the rims of two lofts on one sketch plane cross.
//!   Its cell runs from both sides inward and both ways along each, at the
//!   widest rung that reads and no farther than half way to another side, so
//!   that no solution on that side is set aside with it. The section's
//!   direction is asked for a sign across the two sides alone: along them it
//!   may turn, as where a wall's seam crosses the other's rim. Where it
//!   runs into the domain across both, or out across both, one solution in
//!   the cell at most lies on either side (`four::end_on_sides`), and a branch
//!   starts there. Which side the solution is on is not asked, since the two
//!   places may stand ε apart either way: it is settled on both, and the one
//!   that lies in the domain is the crossing. Where the section runs in across
//!   one and out across the other it cuts the point off to ε, or misses it,
//!   and the walls are read apart over four cells, one for each way along the
//!   two sides: a [`PairRegion::Meet`]. Otherwise its pieces are left to the
//!   walk, which finds two sides that cross apart from one another each by
//!   itself, and refuses what it cannot resolve.
//!
//! A row the caller does not hand in, or a cover or corner the reading
//! does not certify, refuses as an unresolved face does.
//!
//! The selection's one unproven step, Newton's convergence to the
//! component nearest the seed, is `super::handle`'s.

use std::cell::OnceCell;

use geom::{NurbsSurface, Surface};
use geom_core::k_stats::proved;
use geom_core::{Band, Margin, Point3, SupSpeed};

use super::boundary::{
    BoundaryChart, BoundaryPoint, BoundaryRead, ChartCorner, ChartEnd, ChartSide, Crossing,
};
use super::certify::SsiTube;
use super::enclose::Box3;
use super::ends::Ends;
use super::exhaust::{self, FloorKind, PairCell, SweepFloor};
use super::four::{
    Box4, COVER_ROW_DEPTH, PAIR_BOUNDARY_PIECES, PairBoxes, RowCrossing, Unsigned, covered,
    direction_over, face_roots_outside, row_cover,
};
use super::handle::{Banked, foot, passed};
use super::march::{MarchContext, MarchTol, Settle, SettleStop};
use super::system::{Chart, LocalSystem, ParametricPairR4};
use super::{
    ChartAxis, ChartedNurbs, PairBoundaryCause, SSI_MAX_STEPS, SsiBranch, SsiDomain, SsiError,
    SsiOutcome, finite_net,
};
use crate::{Pcurve, PcurveCache};
use geom_core::linalg::svd::Svd;

/// What the section is read over: the two charts and the march, fixed
/// by [`Section::of`].
struct PairLane<'a> {
    a: ChartedNurbs<'a, f64>,
    b: ChartedNurbs<'a, f64>,
    sys: ParametricPairR4<'a>,
    ctx: MarchContext<4>,
    domain: SsiDomain,
    band: Band,
    /// The pair's boxes, with the frames that they keep.
    boxes: PairBoxes<'a, f64>,
}

/// **The section of two NURBS charts** (module docs): the boundary pass
/// run once, and every branch certified so far.
pub struct Section<'a> {
    lane: PairLane<'a>,
    /// The boundary pass, once a reading has run it.
    pass: OnceCell<Pass>,
    banked: Banked<Box4>,
    /// What was handed in as known.
    known: AdmittedPair,
}

/// What the boundary pass decided: the crossings, the regions of the
/// handed-in rows and corners, and the boxes those regions hold.
#[derive(Clone, Debug, Default)]
struct Pass {
    crossings: Vec<Crossing>,
    regions: Vec<PairRegion>,
    cells: Vec<Box4>,
}

/// How many accounting-floor cells wide a row's cover and a corner's cell
/// are at the least, along each coordinate they reach into the domain
/// (module docs). The accounting excludes a floor cell by its box
/// ([`super::enclose::NurbsBoxes::rect_box`]), whose slack is at most a
/// few cells' width beside a
/// solution, so a cell beside the row that it cannot exclude lies within
/// a few cells of the row; four holds those with one to spare. A
/// structure choice (D9), not a bound the reading needs: a narrower
/// cover only leaves the accounting more cells to refuse.
pub(crate) const COVER_FLOOR_CELLS: f64 = 4.0;

/// The widest a cover or a corner cell is first tried at, as a share of
/// each coordinate's domain: wide enough that the boundary walk drops
/// its pieces near the row within a few cuts, and still a share small
/// enough that a transverse pair's crossing reading is zero-free over
/// it. A structure choice (D9); a rung the reading cannot certify is
/// given up and the next, half as wide, is tried.
const COVER_TOP_SHARE: f64 = 1.0 / 8.0;

/// **A row of both charts, handed in as a known solution**: each
/// chart's image of one curve over one parameter span, each a row on a
/// side of its chart's rectangle (`description::domain_side`). Each
/// image is certified on its own wall against that curve, so the two
/// walls stand apart along the row by at most the two certificates'
/// envelopes together; the reading certifies the section beside it.
#[derive(Clone, Debug)]
pub struct PairRow {
    images: [Pcurve<f64>; 2],
    span: (f64, f64),
    /// The most the two images stand apart by, in metres.
    gap: f64,
    /// The side each image runs along, as `description::domain_side`
    /// decided it.
    sides: [ChartSide; 2],
}

/// Why [`PairRow::new`] admits no row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PairRowRefusal {
    /// That chart's image is not a row on a side of its rectangle.
    NotOnASide(BoundaryChart),
    /// The two images are not certified over one ordered, finite span.
    Span,
}

impl core::fmt::Display for PairRowRefusal {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotOnASide(chart) => write!(
                f,
                "a row handed to the spline pair's reading is not a row on a side of the \
                 {chart} chart's rectangle"
            ),
            Self::Span => write!(
                f,
                "a row handed to the spline pair's reading is not certified on both walls over one \
                 ordered, finite span"
            ),
        }
    }
}

impl PairRow {
    /// The row with `image_a` on `a` and `image_b` on `b`, each certified
    /// there against the curve they share.
    ///
    /// # Errors
    ///
    /// [`PairRowRefusal`], naming what it is not.
    pub fn new(
        (a, image_a): (&NurbsSurface<f64>, &PcurveCache<f64>),
        (b, image_b): (&NurbsSurface<f64>, &PcurveCache<f64>),
    ) -> Result<Self, PairRowRefusal> {
        let side = |chart, image: &PcurveCache<f64>, which| {
            crate::description::domain_side(chart, image.pcurve())
                .ok_or(PairRowRefusal::NotOnASide(which))
        };
        let sides = [
            side(a, image_a, BoundaryChart::First)?,
            side(b, image_b, BoundaryChart::Second)?,
        ];
        let span = image_a.params();
        if !(span.0.is_finite()
            && span.1.is_finite()
            && span.0 < span.1
            && span == image_b.params())
        {
            return Err(PairRowRefusal::Span);
        }
        let off = |image: &PcurveCache<f64>| {
            let (sampled, between) = image.certificate().limbs();
            sampled.max(between)
        };
        Ok(Self {
            images: [image_a.pcurve().clone(), image_b.pcurve().clone()],
            span,
            gap: off(image_a) + off(image_b),
            sides,
        })
    }

    /// **Where one row lies before another**: by its side of chart `a`,
    /// then of chart `b`, then the stretch of chart `a`'s side it runs
    /// along, its low end first. Two rows it ties are one stretch.
    pub(crate) fn order(&self, other: &Self) -> core::cmp::Ordering {
        let stretch = |row: &Self| {
            let [(along, _), _] = row.axes();
            let at = |t| {
                let q = row.images[0].eval(t);
                if along == 0 { q.x } else { q.y }
            };
            let (p, q) = (at(row.span.0), at(row.span.1));
            (p.min(q), p.max(q))
        };
        let ((p0, p1), (q0, q1)) = (stretch(self), stretch(other));
        self.sides
            .cmp(&other.sides)
            .then(p0.total_cmp(&q0))
            .then(p1.total_cmp(&q1))
    }

    /// Each image's coordinate along the row and coordinate held, as
    /// state indices, chart `a`'s then `b`'s.
    fn axes(&self) -> [(usize, usize); 2] {
        core::array::from_fn(|i| {
            let held = match self.sides[i].fixed {
                ChartAxis::U => 0,
                ChartAxis::V => 1,
            };
            (2 * i + (1 - held), 2 * i + held)
        })
    }
}

/// **A corner of both charts, handed in as a known solution**: chart
/// `a`'s corner, then chart `b`'s, at which the two walls meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct PairCorner(pub [ChartCorner; 2]);

/// **A corner of one chart that stands on a side of the other's**, handed
/// in as a known solution: where a vertex the caller has at that corner
/// lies inside an edge along that side.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairStand<T> {
    /// The chart whose corner stands on the other's side.
    pub of: BoundaryChart,
    /// That corner.
    pub corner: ChartCorner,
    /// The other chart's side.
    pub side: ChartSide,
    /// Where along the side it stands, in the chart's coordinate. The
    /// reading takes how far the walls are apart there as it finds it, so a
    /// place that is off only widens what it must refuse.
    pub at: T,
}

impl PairStand<f64> {
    /// **Which corner on a side is listed before another**: by the chart
    /// whose corner it is, the corner, the side it stands on, then where
    /// along it.
    pub(crate) fn order(&self, other: &Self) -> core::cmp::Ordering {
        let key = |s: &Self| (s.of, s.corner, s.side);
        key(self)
            .cmp(&key(other))
            .then(self.at.total_cmp(&other.at))
    }
}

/// **A point where a side of one chart crosses a side of the other's**, handed
/// in as a known solution: where the caller decided that an edge along the
/// first meets an edge along the second, inside both.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PairMeet<T> {
    /// The first chart's side, then the second's.
    pub sides: [ChartSide; 2],
    /// Where along each side, in its chart's coordinate. The two places may
    /// stand a zero band apart: the reading takes how far the walls are apart
    /// there as it finds it.
    pub at: [T; 2],
}

impl PairMeet<f64> {
    /// **Which crossing of two sides is listed before another**: by the
    /// sides, then where along each.
    pub(crate) fn order(&self, other: &Self) -> core::cmp::Ordering {
        (self.sides.cmp(&other.sides))
            .then(self.at[0].total_cmp(&other.at[0]))
            .then(self.at[1].total_cmp(&other.at[1]))
    }
}

/// **What two charts share, admitted to the reading** ([`Section::of_known`]):
/// a caller's [`crate::KnownPair`], each of its rows, two certified images,
/// taken as a [`PairRow`].
#[derive(Clone, Debug, Default)]
pub struct AdmittedPair {
    /// The shared rows.
    pub rows: Vec<PairRow>,
    /// The shared corners.
    pub corners: Vec<PairCorner>,
    /// The corners the charts share where no vertex stands.
    pub cut_corners: Vec<PairCorner>,
    /// The corners of one that stand on a side of the other.
    pub stands: Vec<PairStand<f64>>,
    /// The points where a side of one crosses a side of the other.
    pub meets: Vec<PairMeet<f64>>,
}

/// A region of the product's boundary the reading certified from what
/// was handed in (module docs).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PairRegion {
    /// A handed-in row: the section in its cover is the row, on these
    /// sides of chart `a` and chart `b`.
    Side {
        /// Chart `a`'s side, then chart `b`'s.
        sides: [ChartSide; 2],
    },
    /// A handed-in corner where the section leaves the domain: every
    /// arc in its cell runs out of the domain along some coordinate.
    Corner {
        /// Chart `a`'s corner, then chart `b`'s.
        corners: [ChartCorner; 2],
    },
    /// A handed-in corner of one chart that stands on a side of the
    /// other's: the section in its cells is that point.
    Stand(PairStand<f64>),
    /// A handed-in crossing of two sides where no branch starts: the section
    /// in its cells is that point.
    Meet(PairMeet<f64>),
}

/// **The whole reading with its regions** ([`Section::read_all`]).
#[derive(Clone, Debug)]
pub struct PairReading {
    /// Every branch and the accounting.
    pub outcome: SsiOutcome,
    /// The regions of the handed-in rows and corners.
    pub regions: Vec<PairRegion>,
}

impl core::fmt::Debug for Section<'_> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            lane,
            pass,
            banked,
            known: _,
        } = self;
        f.debug_struct("Section")
            .field("domain", &lane.domain)
            .field("band", &lane.band)
            .field("speeds", &lane.boxes.speeds)
            .field("crossings", &pass.get().map(|p| p.crossings.len()))
            .field("branches", &banked.branches.len())
            .finish_non_exhaustive()
    }
}

/// The coordinate that `side` holds and the one along it, of the chart whose
/// first coordinate is `first`.
fn held_and_along(first: usize, side: ChartSide) -> (usize, usize) {
    match side.fixed {
        ChartAxis::U => (first, first + 1),
        ChartAxis::V => (first + 1, first),
    }
}

/// Coordinates held at a side of the domain, each with which end.
type Held<const N: usize> = [(usize, ChartEnd); N];

/// The two coordinates that `meet`'s sides hold, each with its end, and the
/// two along them, each with its place.
fn meet_axes(meet: PairMeet<f64>) -> (Held<2>, [(usize, f64); 2]) {
    let axes = [0, 1].map(|i| held_and_along(2 * i, meet.sides[i]));
    (
        [0, 1].map(|i| (axes[i].0, meet.sides[i].end)),
        [0, 1].map(|i| (axes[i].1, meet.at[i])),
    )
}

/// The control hull of a net, as a box.
fn net_box(s: &NurbsSurface<f64>) -> Option<Box3> {
    s.control()
        .iter()
        .map(|&p| Box3::between(p, p))
        .reduce(Box3::hull)
}

impl<'a> Section<'a> {
    /// **The section of `s1` and `s2`**: the operands checked and both
    /// charts' speeds minted; the boundary pass over the product of their
    /// knot rectangles runs once, at the first reading that needs it.
    /// `domain` names the feature extent and
    /// the accounting floor's scale; its centre and half-extent, a
    /// window a plane needs, bound nothing here: the rectangles do.
    ///
    /// # Errors
    ///
    /// [`SsiError::OperandNotFinite`], [`SsiError::DomainUnusable`],
    /// and [`SsiError::ChartSpeed`].
    pub fn of(
        s1: &'a NurbsSurface<f64>,
        s2: &'a NurbsSurface<f64>,
        domain: SsiDomain,
        band: Band,
    ) -> Result<Self, SsiError> {
        Self::of_known(s1, s2, domain, band, AdmittedPair::default())
    }

    /// **[`Section::of`] with what the charts share handed in as `known`**
    /// (module docs): taken at construction, so no reading runs the
    /// boundary pass without them.
    ///
    /// # Errors
    ///
    /// As [`Section::of`].
    pub fn of_known(
        s1: &'a NurbsSurface<f64>,
        s2: &'a NurbsSurface<f64>,
        domain: SsiDomain,
        band: Band,
        known: AdmittedPair,
    ) -> Result<Self, SsiError> {
        let mut section = Self::of_charted(
            (s1, ChartedNurbs::mint),
            (s2, ChartedNurbs::mint),
            domain,
            band,
        )?;
        section.known = known;
        Ok(section)
    }

    /// [`Section::of`] with each surface's chart had from `chart_1` and
    /// `chart_2`, called where [`Section::of`] mints them (after the
    /// operands and the domain are checked, so the refusals come in the
    /// same order): [`ChartedNurbs::mint`] itself, or a chart a caller
    /// minted once for the operation and hands to every section of that
    /// surface. **Each chart must be of the surface it is paired with**,
    /// as a mint of it is: the door checks that it is the very surface,
    /// in every build, and refuses otherwise.
    ///
    /// # Errors
    ///
    /// As [`Section::of`], with the charts' own refusals where they mint,
    /// and [`SsiError::WrongLane`] where a chart is of another surface.
    pub fn of_charted(
        (s1, chart_1): (
            &'a NurbsSurface<f64>,
            impl FnOnce(&'a NurbsSurface<f64>) -> Result<ChartedNurbs<'a, f64>, SsiError>,
        ),
        (s2, chart_2): (
            &'a NurbsSurface<f64>,
            impl FnOnce(&'a NurbsSurface<f64>) -> Result<ChartedNurbs<'a, f64>, SsiError>,
        ),
        domain: SsiDomain,
        band: Band,
    ) -> Result<Self, SsiError> {
        finite_net("first NURBS surface", s1)?;
        finite_net("second NURBS surface", s2)?;
        domain.check()?;
        let (a, b) = (chart_1(s1)?, chart_2(s2)?);
        if !(core::ptr::eq(a.surface(), s1) && core::ptr::eq(b.surface(), s2)) {
            return Err(SsiError::WrongLane {
                expected: "each surface paired with a chart minted from it (`Section::of_charted`)",
            });
        }
        let (sa, sb) = (a.speeds(), b.speeds());
        let speeds = [sa.u.get(), sa.v.get(), sb.u.get(), sb.v.get()];
        let r = Box4::of_charts(s1, s2);
        if net_box(s1).is_none() || net_box(s2).is_none() {
            return Err(SsiError::WrongLane {
                expected: "two NURBS surfaces with control points",
            });
        }
        let tol = MarchTol::of(band);
        let ctx = MarchContext::<4> {
            domain: r.0.map(|(lo, hi)| [lo, hi]),
            extent: domain.extent,
            tol,
            max_steps: SSI_MAX_STEPS,
            spent: Default::default(),
        };
        let sys = ParametricPairR4::new(Chart::Nurbs(s1), Chart::Nurbs(s2));
        let boxes = PairBoxes::new(&a, &b, speeds);
        Ok(Self {
            lane: PairLane {
                a,
                b,
                sys,
                ctx,
                domain,
                band,
                boxes,
            },
            pass: OnceCell::new(),
            banked: Banked::new(Self::tube_of),
            known: AdmittedPair::default(),
        })
    }
}

impl Section<'_> {
    /// The section with each fitted carrier put on the world's grid about
    /// `anchor`, the point its door read the pair about (`pose`, the
    /// write-back rule).
    pub(crate) fn on_grid(mut self, anchor: super::pose::Anchor) -> Self {
        self.lane.sys.grid = anchor;
        self
    }

    /// **The branch through `seed` of `s1` and `s2`, read about the
    /// pair's own point** (`pose`): where the anchor of the two nets is
    /// not the world's, the nets are re-posed exactly about it, each chart
    /// minted afresh from its re-posed net, the section read there at the
    /// re-posed seed ([`Section::branch_at`]), and the branch written back
    /// exactly; otherwise the section of the nets as they stand, its
    /// charts had from `chart_1` and `chart_2` ([`Section::of_charted`]).
    /// The seed only chooses the branch, so its re-posing need not be
    /// exact. The inner result is the reading's: [`Section::branch_at`]'s
    /// refusal.
    ///
    /// # Errors
    ///
    /// [`Section::of_charted`]'s.
    pub fn branch_about<'s>(
        (s1, chart_1): (
            &'s NurbsSurface<f64>,
            impl FnOnce(&'s NurbsSurface<f64>) -> Result<ChartedNurbs<'s, f64>, SsiError>,
        ),
        (s2, chart_2): (
            &'s NurbsSurface<f64>,
            impl FnOnce(&'s NurbsSurface<f64>) -> Result<ChartedNurbs<'s, f64>, SsiError>,
        ),
        domain: SsiDomain,
        band: Band,
        seed: Point3<f64>,
    ) -> Result<Result<SsiBranch, SsiError>, SsiError> {
        let anchor = super::pose::Anchor::of_net(&[s1, s2], None);
        if anchor.is_world() {
            let mut section = Section::of_charted((s1, chart_1), (s2, chart_2), domain, band)?;
            return Ok(section.branch_at(seed).cloned());
        }
        let (p1, p2) = (anchor.wall(s1), anchor.wall(s2));
        let domain = SsiDomain {
            center: anchor.about(domain.center),
            ..domain
        };
        let mut section = Section::of_charted(
            (&p1, ChartedNurbs::mint),
            (&p2, ChartedNurbs::mint),
            domain,
            band,
        )?
        .on_grid(anchor);
        Ok(section.branch_at(anchor.about(seed)).and_then(|b| {
            let world = [s1, s2].map(|s| Surface::Nurbs(std::sync::Arc::new(s.clone())));
            anchor.branch_written_back(b.clone(), world)
        }))
    }
}

impl PairLane<'_> {
    /// The ends' reader over this pair.
    fn ends(&self) -> Ends<'_, ParametricPairR4<'_>, 3, 4> {
        Ends::pair(
            &self.sys,
            self.ctx,
            (self.a.clone(), self.b.clone()),
            self.band,
        )
    }

    /// The boundary pass (module docs): every crossing, in face order
    /// and as each face's walk found them.
    fn boundary_pass(&self, known: &AdmittedPair) -> Result<Pass, SsiError> {
        let pair = &self.boxes;
        let r = Box4::of_charts(self.a.surface(), self.b.surface());
        let unresolved = |cause| SsiError::PairBoundaryUnresolved {
            pieces: PAIR_BOUNDARY_PIECES.left(),
            cause,
        };
        let rungs = self.cover_rungs(r)?;
        let mut pass = Pass::default();
        for row in &known.rows {
            pass.cells.extend(self.beside(row, &rungs)?);
            pass.regions.push(PairRegion::Side { sides: row.sides });
        }
        let covers = pass.cells.clone();
        for &corner in &known.corners {
            if !self.beside_corner(corner, r, &rungs, &covers, &mut pass)? {
                return Err(unresolved(PairBoundaryCause::CornerUnsigned));
            }
        }
        for &corner in &known.cut_corners {
            // One that starts a branch but settles on neither wall is left
            // to the walk too.
            let _ = self.beside_corner(corner, r, &rungs, &covers, &mut pass);
        }
        for &stand in &known.stands {
            if let Some(cells) = self.beside_stand(stand, r, &rungs) {
                pass.cells.extend(cells);
                pass.regions.push(PairRegion::Stand(stand));
            }
        }
        for &meet in &known.meets {
            self.read_meet(meet, (r, &rungs), &mut pass);
        }
        let roots =
            face_roots_outside(pair, r, PAIR_BOUNDARY_PIECES, &pass.cells).map_err(unresolved)?;
        for (q, k, high) in roots {
            let from = q.0.map(|(lo, hi)| geom::mid_param(lo, hi));
            pass.crossings
                .push(self.settle_crossing((q, from), k, high)?);
        }
        Ok(pass)
    }

    /// **A handed-in crossing of two sides, read into `pass`** (module docs):
    /// a branch's start, a region, or nothing, where its pieces are left to
    /// the walk.
    fn read_meet(&self, meet: PairMeet<f64>, (r, rungs): (Box4, &[[f64; 4]]), pass: &mut Pass) {
        let (held, along) = meet_axes(meet);
        let mut at = [0.0; 4];
        let mut up = [None; 4];
        for (k, end) in held {
            let low = end == ChartEnd::Low;
            at[k] = if low { r.0[k].0 } else { r.0[k].1 };
            up[k] = Some(low);
        }
        for (k, place) in along {
            at[k] = place;
        }
        // What is handed in already holds it.
        if covered(Box4::at(at), &pass.cells, 0) {
            return;
        }
        // The widest rung that reads the section running one way across both
        // sides, kept off every other side of the domain.
        let started = rungs.iter().find_map(|width| {
            let cell = Box4(core::array::from_fn(|k| {
                let (lo, hi) = r.0[k];
                match up[k] {
                    Some(true) => (lo, lo + width[k].min(0.5 * (hi - lo))),
                    Some(false) => (hi - width[k].min(0.5 * (hi - lo)), hi),
                    None => {
                        let w = width[k].min(0.5 * (at[k] - lo).min(hi - at[k]));
                        (at[k] - w, at[k] + w)
                    }
                }
            }));
            if !cell.0.iter().all(|(lo, hi)| lo < hi) {
                return None;
            }
            super::four::one_way_across(&self.boxes, cell, up)?
                .then(|| self.start_across(held, (cell, at)))?
                .map(|crossing| (cell, crossing))
        });
        if let Some((cell, crossing)) = started {
            pass.crossings.push(crossing);
            pass.cells.push(cell);
        } else if let Some(cells) = self.about(&held, &along, r, rungs) {
            pass.cells.extend(cells);
            pass.regions.push(PairRegion::Meet(meet));
        }
    }

    /// **Where the branch that runs across both sides `held` starts** in
    /// `cell`: on one side or the other, whichever its own solution lies on
    /// inside the domain. That solution is alone in the cell
    /// ([`super::four::one_way_across`]), so at most one side has one, and where it is as
    /// near both as the arithmetic tells either names it. `None` where
    /// neither settles in the cell.
    fn start_across(&self, held: Held<2>, (cell, at): (Box4, [f64; 4])) -> Option<Crossing> {
        let off = |c: &Crossing| super::march::worst(&self.sys.residual(&c.state));
        held.into_iter()
            .filter_map(|(k, end)| {
                let on = cell.holding(k, at[k]);
                self.settle_crossing((on, at), k, end == ChartEnd::High)
                    .ok()
            })
            .min_by(|x, y| off(x).total_cmp(&off(y)))
    }

    /// **A corner of both charts read over its cell** (module docs), its
    /// crossing or region and its cell put in `pass`; `false`, and nothing
    /// put in, where no rung reads it. One that the rows' `covers` hold is
    /// read.
    ///
    /// # Errors
    ///
    /// [`Self::corner_crossing`]'s, and nothing is put in.
    fn beside_corner(
        &self,
        PairCorner(corners): PairCorner,
        r: Box4,
        rungs: &[[f64; 4]],
        covers: &[Box4],
        pass: &mut Pass,
    ) -> Result<bool, SsiError> {
        let pair = &self.boxes;
        let at: [f64; 4] = core::array::from_fn(|k| {
            let end = match (k % 2, corners[k / 2]) {
                (0, c) => c.u,
                (_, c) => c.v,
            };
            match end {
                ChartEnd::Low => r.0[k].0,
                ChartEnd::High => r.0[k].1,
            }
        });
        // A corner a row's cover holds is that row's end. No box cuts a
        // point, so none is spent.
        if covered(Box4::at(at), covers, 0) {
            return Ok(true);
        }
        let inward: [bool; 4] = core::array::from_fn(|k| at[k] == r.0[k].0);
        let gap = {
            let [x, y, z] = self.sys.residual(&at);
            geom_core::Vec3::new(x, y, z).norm()
        };
        // The widest rung whose cell reads every component of the
        // section's direction one-signed, or the walls apart but for
        // the corner.
        let read = rungs.iter().find_map(|width| {
            let cell = Box4(core::array::from_fn(|k| {
                let (lo, hi) = r.0[k];
                if inward[k] {
                    (lo, (lo + width[k]).min(hi))
                } else {
                    ((hi - width[k]).max(lo), hi)
                }
            }));
            let signs = direction_over(pair, cell).map(super::section::sign);
            let signs: Option<Vec<bool>> = signs.into_iter().collect();
            if signs.is_some() {
                return Some((cell, signs));
            }
            super::apart::corner_reach(pair.jacobian_closed(cell), inward, gap)
                .is_some_and(|reach| self.on_the_shared(reach))
                .then_some((cell, None))
        });
        let Some((cell, signs)) = read else {
            return Ok(false);
        };
        // Walls apart but for the corner start no branch there.
        let starts = signs.is_some_and(|signs| {
            let along = |k: usize| signs[k] == inward[k];
            (0..4).all(along) || !(0..4).any(along)
        });
        if starts {
            pass.crossings.push(self.corner_crossing(at, corners[0])?);
        } else {
            pass.regions.push(PairRegion::Corner { corners });
        }
        pass.cells.push(cell);
        Ok(true)
    }

    /// **The widths a cover or a corner cell is tried at**, widest
    /// first, in chart units per coordinate: [`COVER_TOP_SHARE`] of the
    /// coordinate's domain, halved down to [`COVER_FLOOR_CELLS`]
    /// accounting-floor cells, which is the last rung (module docs). A
    /// wider cover lets the boundary pass's walk drop its pieces sooner;
    /// the floor's holds every cell beside it the accounting cannot
    /// exclude.
    fn cover_rungs(&self, r: Box4) -> Result<Vec<[f64; 4]>, SsiError> {
        let (root_cell, speed) = self.root_cell();
        let floor = SweepFloor::pair(
            root_cell,
            self.domain.floor(self.band),
            speed,
            FloorKind::Accounting,
        )?;
        let least: [f64; 4] =
            core::array::from_fn(|k| COVER_FLOOR_CELLS * floor.width() / root_cell.scale[k]);
        let mut rungs = Vec::new();
        let mut width: [f64; 4] = core::array::from_fn(|k| (r.0[k].1 - r.0[k].0) * COVER_TOP_SHARE);
        while (0..4).any(|k| width[k] > least[k]) {
            rungs.push(core::array::from_fn(|k| width[k].max(least[k])));
            width = width.map(|w| 0.5 * w);
        }
        rungs.push(least);
        Ok(rungs)
    }

    /// The cells a handed-in row answers for: its cover, and the cells past
    /// its ends.
    ///
    /// # Errors
    ///
    /// [`Self::row_cover`]'s.
    fn beside(&self, row: &PairRow, rungs: &[[f64; 4]]) -> Result<Vec<Box4>, SsiError> {
        let mut cells = self.row_cover(row, rungs)?;
        cells.extend(self.end_caps(row, rungs));
        Ok(cells)
    }

    /// **A handed-in row's cover** (module docs): the boxes
    /// [`row_cover`] reads along it at the widest of `rungs` it reads
    /// clear (each but the last given up at its first unread piece, the
    /// last read whole, where a turn is looked for), widened across it in chart `a`'s held coordinate, chart
    /// `b`'s held coordinate and chart `b`'s coordinate along it, read
    /// across chart `a`'s coordinate along it.
    ///
    /// # Errors
    ///
    /// [`SsiError::PairRowTangent`] where the walls' tangent planes
    /// coincide at a state of the row, and
    /// [`SsiError::PairBoundaryUnresolved`] where no rung reads every
    /// piece's sign.
    fn row_cover(&self, row: &PairRow, rungs: &[[f64; 4]]) -> Result<Vec<Box4>, SsiError> {
        let [(along_a, held_a), (along_b, held_b)] = row.axes();
        let (reaches, over) = self.side_ends(row);
        // Read across chart `a`'s coordinate along the row alone (module
        // docs): the chord's other components are dropped.
        let read = |lo: f64, hi: f64| {
            let ends = |i: usize, k: usize| {
                let at = |t: f64| {
                    let p = row.images[i].eval(t);
                    let c = if k == 0 { p.x } else { p.y };
                    let end = [row.span.0, row.span.1].iter().position(|&e| e == t);
                    match end.filter(|_| 2 * i + k == along_a) {
                        Some(n) => (c.min(reaches[n]), c.max(reaches[n])),
                        None => (c, c),
                    }
                };
                [at(lo), at(hi)]
            };
            let (state, chord) =
                super::four::row_piece([ends(0, 0), ends(0, 1), ends(1, 0), ends(1, 1)]);
            let mut along = [0.0; 4];
            along[along_a] = chord[along_a];
            (state, along)
        };
        // Both flags swapped read alike: that turns both inward columns
        // round, and `row_reach` takes the direction between them either way.
        let low = |i: usize| row.sides[i].end == ChartEnd::Low;
        let apart = |jacobian| {
            let held = [(held_a, low(0)), (held_b, low(1))];
            super::apart::row_reach(jacobian, held, along_b, row.gap + over)
                .is_some_and(|reach| self.on_the_shared(reach))
        };
        let walls = (self.a.surface(), self.b.surface());
        for (n, width) in rungs.iter().enumerate() {
            let unsigned = if n + 1 == rungs.len() {
                Unsigned::ReadOn
            } else {
                Unsigned::GiveUp
            };
            let mut wide = [0.0; 4];
            for k in [held_a, held_b, along_b] {
                wide[k] = width[k];
            }
            let (crossing, boxes) = row_cover(
                walls,
                row.span,
                wide,
                COVER_ROW_DEPTH,
                unsigned,
                read,
                apart,
            )
            .map_err(|super::four::RowUnreadable(_, refusal)| SsiError::ChartSpeed(refusal))?;
            match crossing {
                RowCrossing::Clear(_) => return Ok(boxes),
                RowCrossing::Turns => return Err(SsiError::PairRowTangent),
                RowCrossing::Unread => {}
            }
        }
        Err(SsiError::PairBoundaryUnresolved {
            pieces: PAIR_BOUNDARY_PIECES.left(),
            cause: PairBoundaryCause::CoverUnread,
        })
    }

    /// **Chart `a`'s coordinate along the row that its cover runs to**, at
    /// the start and the end of its span, and the most that carries it past
    /// the row, in metres: the side's own end where the row's is proved to
    /// be it, and the row's end otherwise. The caller adds the strip to the
    /// row's gap (`crates/geom-brep/README.md`, the interior-loop guard).
    /// Chart `b`'s coordinate needs none of this: the cover is widened along
    /// it.
    fn side_ends(&self, row: &PairRow) -> ([f64; 2], f64) {
        let [(along, _), _] = row.axes();
        let (lo, hi) = Box4::of_charts(self.a.surface(), self.b.surface()).0[along];
        let mut over = 0.0_f64;
        let reaches = [row.span.0, row.span.1].map(|t| {
            let p = row.images[0].eval(t);
            let c = if along == 0 { p.x } else { p.y };
            for end in [lo, hi] {
                let short = SupSpeed::new(self.boxes.speeds[along]).to_meters((end - c).abs());
                if proved(
                    BoundaryRead::RowEnd,
                    Margin::of(self.band.zero() - short),
                    "not proved: the cover stops where the image does, and what is past it is the walk's",
                ) {
                    over = over.max(short);
                    return end;
                }
            }
            c
        });
        (reaches, over)
    }

    /// **The cells past a row's ends** where one wall's side stops along
    /// the other's: there the first wall is met by the second's corner,
    /// a state all four coordinates of which leave one way, as at a
    /// shared corner ([`super::apart::corner_reach`]). Each end is asked
    /// with either chart as the one that stops, at the widest of `rungs`
    /// that reads; the gap is the residual there, so a chart that does not
    /// stop reads none. An end nothing reads leaves its pieces to the walk.
    fn end_caps(&self, row: &PairRow, rungs: &[[f64; 4]]) -> Vec<Box4> {
        let r = Box4::of_charts(self.a.surface(), self.b.surface());
        let axes = row.axes();
        let state = |t: f64| -> [f64; 4] {
            let [p, q] = [0, 1].map(|i| row.images[i].eval(t));
            [p.x, p.y, q.x, q.y]
        };
        let (first, last) = (state(row.span.0), state(row.span.1));
        let mut caps = Vec::new();
        for (from, end) in [(last, first), (first, last)] {
            for stops in [0, 1] {
                let (stop, _) = axes[stops];
                let (on, _) = axes[1 - stops];
                let mut at = end;
                for (i, (_, held)) in axes.into_iter().enumerate() {
                    at[held] = match row.sides[i].end {
                        ChartEnd::Low => r.0[held].0,
                        ChartEnd::High => r.0[held].1,
                    };
                }
                let ahead = |k: usize| end[k] > from[k];
                at[stop] = if ahead(stop) {
                    r.0[stop].1
                } else {
                    r.0[stop].0
                };
                // Whether each coordinate leaves the state upward.
                let up: [bool; 4] =
                    core::array::from_fn(|k| if k == on { ahead(k) } else { at[k] == r.0[k].0 });
                caps.extend(self.apart_cell(at, up, r, rungs));
            }
        }
        caps
    }

    /// **The cell from the state `at`**, each coordinate leaving it upward
    /// where `up`, at the widest of `rungs` over which the walls are read
    /// apart but for that state ([`super::apart::corner_reach`]). `None`
    /// where none reads, or where the cell has no width along a coordinate.
    fn apart_cell(&self, at: [f64; 4], up: [bool; 4], r: Box4, rungs: &[[f64; 4]]) -> Option<Box4> {
        let pair = &self.boxes;
        let [x, y, z] = self.sys.residual(&at);
        let gap = geom_core::Vec3::new(x, y, z).norm();
        rungs.iter().find_map(|width| {
            let cell = Box4(core::array::from_fn(|k| {
                let (lo, hi) = r.0[k];
                if up[k] {
                    (at[k], (at[k] + width[k]).min(hi))
                } else {
                    ((at[k] - width[k]).max(lo), at[k])
                }
            }));
            if !cell.0.iter().all(|(lo, hi)| lo < hi) {
                return None;
            }
            super::apart::corner_reach(pair.jacobian_closed(cell), up, gap)
                .is_some_and(|reach| self.on_the_shared(reach))
                .then_some(cell)
        })
    }

    /// The two cells beside a handed-in stand, one each way along the side
    /// it stands on (module docs), or `None` where either does not read.
    fn beside_stand(
        &self,
        stand: PairStand<f64>,
        r: Box4,
        rungs: &[[f64; 4]],
    ) -> Option<Vec<Box4>> {
        let (corner, side) = match stand.of {
            BoundaryChart::First => (0, 2),
            BoundaryChart::Second => (2, 0),
        };
        let (held, on) = held_and_along(side, stand.side);
        let ends = [
            (corner, stand.corner.u),
            (corner + 1, stand.corner.v),
            (held, stand.side.end),
        ];
        self.about(&ends, &[(on, stand.at)], r, rungs)
    }

    /// **The cells about a state on some of the domain's sides**, one for each
    /// choice of ways along the coordinates that run on past it: `held` each
    /// coordinate on a side, and which end, `along` each other, and its place.
    /// Each cell is read by the walls being apart ([`Self::apart_cell`]);
    /// `None` unless all of them read.
    fn about(
        &self,
        held: &[(usize, ChartEnd)],
        along: &[(usize, f64)],
        r: Box4,
        rungs: &[[f64; 4]],
    ) -> Option<Vec<Box4>> {
        let (mut at, mut up) = ([0.0; 4], [false; 4]);
        for &(k, end) in held {
            up[k] = end == ChartEnd::Low;
            at[k] = if up[k] { r.0[k].0 } else { r.0[k].1 };
        }
        for &(k, place) in along {
            at[k] = place;
        }
        (0..1_usize << along.len())
            .map(|ways| {
                for (i, &(k, _)) in along.iter().enumerate() {
                    up[k] = ways >> i & 1 == 1;
                }
                self.apart_cell(at, up, r, rungs)
            })
            .collect()
    }

    /// Whether `reach`, the farthest a solution beside a shared row or
    /// corner stands from it ([`super::apart`]), is proved within the band's
    /// zero.
    fn on_the_shared(&self, reach: f64) -> bool {
        proved(
            BoundaryRead::ApartReach,
            Margin::of(self.band.zero() - reach),
            "a narrower cell is asked, and at the last the cover or corner refuses, or an end's \
             pieces are the walk's",
        )
    }

    /// **The crossing at a handed-in corner** where a branch starts:
    /// the corner state itself, kept where its residual is within ε and
    /// otherwise refused on the band's arm for it.
    fn corner_crossing(&self, at: [f64; 4], corner: ChartCorner) -> Result<Crossing, SsiError> {
        let side = ChartSide {
            fixed: ChartAxis::U,
            end: corner.u,
        };
        let tol = self.ctx.tol;
        let residual = super::march::worst(&self.sys.residual(&at));
        if let Err(unsettled) = tol.keep(Settle {
            state: at,
            residual,
            stop: SettleStop::Given,
        }) {
            return Err(SsiError::EndNotOnLocus {
                side,
                bracket: (at[1], at[1]),
                unsettled,
            });
        }
        Ok(Crossing {
            at: BoundaryPoint {
                chart: BoundaryChart::First,
                side,
                t: at[1],
            },
            state: at,
        })
    }

    /// The crossing isolated in `q` on the face holding coordinate `k`
    /// at its `high` or low end: Newton on the three free coordinates,
    /// from `x`, settled within the march's tolerance and
    /// inside `q`, which holds exactly one solution.
    fn settle_crossing(
        &self,
        (q, x): (Box4, [f64; 4]),
        k: usize,
        high: bool,
    ) -> Result<Crossing, SsiError> {
        let free: Vec<usize> = (0..4).filter(|&i| i != k).collect();
        let tol = self.ctx.tol;
        let chart = if k < 2 {
            BoundaryChart::First
        } else {
            BoundaryChart::Second
        };
        let side = ChartSide {
            fixed: if k.is_multiple_of(2) {
                ChartAxis::U
            } else {
                ChartAxis::V
            },
            end: if high { ChartEnd::High } else { ChartEnd::Low },
        };
        let along = k ^ 1;
        // Newton on the free coordinates, through the march's settle.
        let worst = |x: &[f64; 4]| super::march::worst(&self.sys.residual(x));
        let settled = super::march::settle_with(
            |x| self.sys.residual(x),
            |x, f| {
                let j = self.sys.jacobian(x);
                let m: [[f64; 3]; 3] =
                    core::array::from_fn(|r| core::array::from_fn(|c| j[r][free[c]]));
                let step = Svd::<3, 3>::new(m).solve_min_norm(&f.map(|v| -v));
                let mut dx = [0.0; 4];
                for (c, &i) in free.iter().enumerate() {
                    dx[i] = step[c];
                }
                dx
            },
            |x| self.sys.coordinate_scale(x),
            x,
            tol,
        );
        let (best, stop) = (settled.state, settled.stop);
        // `q` holds the one solution, and its sides can be as thin as a
        // coordinate the two charts share exactly: the settled state is
        // read in it, and must still settle there.
        let mut x = best;
        for (c, (lo, hi)) in x.iter_mut().zip(q.0) {
            *c = c.clamp(lo, hi);
        }
        let kept = tol.keep(Settle {
            state: x,
            residual: worst(&x),
            stop,
        });
        if let Err(unsettled) = kept {
            return Err(SsiError::EndNotOnLocus {
                side,
                bracket: q.0[along],
                unsettled,
            });
        }
        Ok(Crossing {
            at: BoundaryPoint {
                chart,
                side,
                t: x[along],
            },
            state: x,
        })
    }
}

impl Section<'_> {
    /// The crossings the boundary pass found.
    ///
    /// # Errors
    ///
    /// The boundary pass's refusals: [`SsiError::PairBoundaryUnresolved`],
    /// and [`SsiError::EndNotOnLocus`] for a crossing that will not
    /// settle.
    pub fn crossings(&self) -> Result<Vec<BoundaryPoint>, SsiError> {
        let pass = self.pass()?;
        Ok(pass.crossings.iter().map(|c| c.at).collect())
    }

    /// The boundary pass, run once.
    fn pass(&self) -> Result<&Pass, SsiError> {
        passed(&self.pass, || self.lane.boundary_pass(&self.known))
    }

    /// The tube a certified branch proved, as ℝ⁴ boxes: the product of
    /// its two pcurves' padded span windows, as limb 3 read them.
    fn tube_of(branch: &SsiBranch) -> Vec<Box4> {
        let (Some(pa), Some(pb), SsiTube::TwoChart { pad_a, pad_b, .. }) = (
            &branch.pcurve_a,
            &branch.pcurve_b,
            branch.certificate().tube,
        ) else {
            return Vec::new();
        };
        super::certify::pair_tube_chain((pa, pb), (pad_a, pad_b))
            .map(|chain| chain.into_iter().map(|(b, _)| b).collect())
            .unwrap_or_default()
    }

    /// **The branch through `seed`** (module docs). The seed is a point
    /// in space; each chart's foot of it, settled onto the section by
    /// Newton, is the state the answer is selected by. The answer is the
    /// branch through that settled state, wherever Newton took it: that
    /// it is the component nearest the seed is not proved, and no
    /// distance from the seed is refused.
    ///
    /// # Errors
    ///
    /// [`SsiError::FootPointInconclusive`] when a foot will not
    /// converge, [`SsiError::SeedRefinementFailed`] when the state will
    /// not settle onto the section, [`SsiError::SeedOffDomain`] when it
    /// settles outside either rectangle (the section leaves the charts'
    /// windows there), the transversality decision at the settled state
    /// ([`SsiError::TransversalityBand`] where the two surfaces are
    /// tangent there), the boundary pass's ([`Section::crossings`]), any
    /// refusal of the trace, the fit or the
    /// certificate, and [`SsiError::SeedOutsideTube`] where the certified
    /// branch's tube does not hold the settled state (a trace or
    /// certificate fault; it does not detect a seed settled onto another
    /// component).
    pub fn branch_at(&mut self, seed: Point3<f64>) -> Result<&SsiBranch, SsiError> {
        let lane = &self.lane;
        let (fa, fb) = (
            foot(lane.a.surface(), seed, lane.band)?,
            foot(lane.b.surface(), seed, lane.band)?,
        );
        let x = lane.ends().settle([fa.0, fa.1, fb.0, fb.1])?;
        if let Some(i) = self.banked.holding(&x) {
            return Ok(&self.banked.branches[i]);
        }
        let crossings = passed(&self.pass, || lane.boundary_pass(&self.known))?;
        let i = self.banked.through(&lane.ends(), x, &crossings.crossings)?;
        Ok(&self.banked.branches[i])
    }

    /// **Every branch, and the proof they are all of them** (module
    /// docs). Branches [`Section::branch_at`] already certified are kept,
    /// and their crossings are not traced again.
    ///
    /// # Errors
    ///
    /// The boundary pass's ([`Section::crossings`]), any refusal of the
    /// trace, the fit or the certificate on a branch
    /// between crossings, of a closed loop's march where no tube holds
    /// its seed, and the accounting's ([`SsiError::ExhaustivenessInconclusive`],
    /// [`SsiError::CellBudget`], [`SsiError::FloorUnresolvable`]).
    pub fn all(self) -> Result<SsiOutcome, SsiError> {
        self.read_all().map(|reading| reading.outcome)
    }

    /// **[`Section::all`] with the regions of the rows and corners
    /// handed in** ([`Section::of_known`]): their covers and cells are
    /// contact cells in the accounting and hold no seed.
    ///
    /// # Errors
    ///
    /// As [`Section::all`], and a handed-in row's or corner's reading
    /// ([`SsiError::PairRowTangent`], [`SsiError::PairBoundaryUnresolved`],
    /// [`SsiError::EndNotOnLocus`]).
    pub fn read_all(mut self) -> Result<PairReading, SsiError> {
        let lane = &self.lane;
        let pair = &lane.boxes;
        let (root_cell, speed) = lane.root_cell();
        let seed_floor = SweepFloor::pair(
            root_cell,
            lane.domain.seed_floor(),
            speed,
            FloorKind::Seeding,
        )?;
        let ends = lane.ends();

        // ---- the open branches, between the crossings not yet ended ----
        let pass = passed(&self.pass, || lane.boundary_pass(&self.known))?.clone();
        for branch in ends.branches(&self.banked.open(&pass.crossings))? {
            self.banked.bank(branch);
        }

        // ---- the closed loops, from the subdivision's seeds ----
        let seeds = exhaust::seed_pair(pair, seed_floor)?;
        #[allow(clippy::cast_possible_truncation)]
        let seed_count = seeds.len() as u32;
        self.banked.closed_loops(&ends, seeds, &pass.cells, &[])?;

        let exhaustiveness = lane.account(&self.banked.tubes, &pass.cells)?;
        Ok(PairReading {
            outcome: SsiOutcome {
                branches: self.banked.branches,
                boundary: Vec::new(),
                exhaustiveness,
                seeds: seed_count,
            },
            regions: pass.regions,
        })
    }
}

/// The shared row of two test walls: the line `y = y`, `z = 0` over
/// `x ∈ span`, stated on `x`, with each wall's image of it, certified.
/// `None` where a certificate refuses it.
#[cfg(test)]
#[allow(clippy::unwrap_used)]
pub(super) fn line_row(
    walls: [(&NurbsSurface<f64>, crate::Pcurve<f64>); 2],
    span: (f64, f64),
    y: f64,
    band: Band,
) -> Option<PairRow> {
    let line = geom::Curve3::Line(geom::Line {
        origin: Point3::new(0.0, y, 0.0),
        dir: geom_core::UnitVec3::exact_x(),
    });
    let [a, b] = walls.map(|(wall, image)| {
        let on = geom::Surface::Nurbs(std::sync::Arc::new(wall.clone()));
        let cache = crate::PcurveCache::certify(image, span.0, span.1, &line, &on, band);
        cache.ok().map(|cache| (wall, cache))
    });
    let (a, b) = (a?, b?);
    Some(PairRow::new((a.0, &a.1), (b.0, &b.1)).unwrap())
}

#[cfg(test)]
impl Section<'_> {
    /// The cells the pass takes each shared row to answer for.
    pub(super) fn row_cells(&self) -> Result<Vec<Vec<Box4>>, SsiError> {
        let lane = &self.lane;
        let rungs = lane.cover_rungs(Box4::of_charts(lane.a.surface(), lane.b.surface()))?;
        self.known
            .rows
            .iter()
            .map(|r| lane.beside(r, &rungs))
            .collect()
    }
}

impl PairLane<'_> {
    /// The product of the two knot rectangles as the pair lane's root
    /// cell, and the fastest of the four chart speeds its floors are
    /// stated at.
    fn root_cell(&self) -> (PairCell, SupSpeed<f64>) {
        let fastest = self.boxes.speeds.iter().copied().fold(0.0, f64::max);
        let cell = PairCell {
            b: Box4::of_charts(self.a.surface(), self.b.surface()),
            scale: self.boxes.speeds.map(|s| s / fastest),
        };
        (cell, SupSpeed::new(fastest))
    }

    /// **The accounting**: every cell of the product excluded or inside
    /// one of `tubes`, at the domain's floor.
    fn account(
        &self,
        tubes: &[Vec<Box4>],
        regions: &[Box4],
    ) -> Result<super::Exhaustiveness, SsiError> {
        let (root_cell, speed) = self.root_cell();
        let floor = SweepFloor::pair(
            root_cell,
            self.domain.floor(self.band),
            speed,
            FloorKind::Accounting,
        )?;
        let cells: Vec<PairCell> = tubes
            .iter()
            .flatten()
            .map(|&b| PairCell {
                b,
                scale: root_cell.scale,
            })
            .collect();
        let regions: Vec<PairCell> = regions
            .iter()
            .map(|&b| PairCell {
                b,
                scale: root_cell.scale,
            })
            .collect();
        exhaust::account_pair(&self.boxes, &cells, &regions, floor)
    }
}

/// The most halvings [`branch_witness`] takes of a slice about the
/// branch's middle before it gives up. A cap: a branch with no witness is
/// one the pair's rule cannot place, which refuses.
// work-bound: cap — the branch has no witness, and the section's certificate refuses
const WITNESS_HALVINGS: u32 = 48;

/// **A point of a certified branch, and how far it may stand from it**,
/// in metres: the centre `q` of the first wall's enclosure over a root
/// the Krawczyk test isolates ([`super::four::slice_root`]) on a slice
/// through the fitted middle state, inside the limb-3 tube box that
/// holds it, and that enclosure's half-widths summed. Limb 3 proves the
/// section in the box one arc, the branch's, so the root is a point of
/// the branch, its image on the first wall in the enclosure, its centre
/// put on the world's grid about `grid` ([`Box3::centre_and_reach_on`]). The slice
/// is held at each coordinate in turn and halved about the middle state
/// from the box's own extent until one isolates a root. `None` where the
/// certificate is not a two-chart tube or no slice isolates one.
pub(crate) fn branch_witness(
    (a, b): (&NurbsSurface<f64>, &NurbsSurface<f64>),
    branch: &SsiBranch,
    grid: super::pose::Anchor,
) -> Option<(Point3<f64>, f64)> {
    let (Some(pa), Some(pb), super::SsiTube::TwoChart { pad_a, pad_b, .. }) = (
        &branch.pcurve_a,
        &branch.pcurve_b,
        branch.certificate().tube,
    ) else {
        return None;
    };
    let mid = geom::mid_param(branch.params().0, branch.params().1);
    let (at_a, at_b) = (pa.eval(mid), pb.eval(mid));
    let m = [at_a.x, at_a.y, at_b.x, at_b.y];
    let chain = super::certify::pair_tube_chain((pa, pb), (pad_a, pad_b))?;
    let (held, _) = chain.into_iter().find(|(x, _)| x.holds(&m))?;
    let (ca, cb) = (ChartedNurbs::mint(a).ok()?, ChartedNurbs::mint(b).ok()?);
    let (sa, sb) = (ca.speeds(), cb.speeds());
    let pair = PairBoxes::new(&ca, &cb, [sa.u.get(), sa.v.get(), sb.u.get(), sb.v.get()]);
    let mut half: [f64; 4] = core::array::from_fn(|k| held.0[k].1 - held.0[k].0);
    for _ in 0..WITNESS_HALVINGS {
        for k in 0..4 {
            let slice = Box4(core::array::from_fn(|i| {
                if i == k {
                    (m[i], m[i])
                } else {
                    (m[i] - half[i], m[i] + half[i])
                }
            }))
            .meet(held);
            let Some(root) = slice.and_then(|x| super::four::slice_root(&pair, x, k)) else {
                continue;
            };
            let [(u0, u1), (v0, v1), ..] = root.0;
            let s = super::enclose::NurbsBoxes::new(a)
                .rect_box(super::enclose::UvWindow::new(u0, u1, v0, v1)?);
            return s.centre_and_reach_on(grid);
        }
        half = half.map(|h| 0.5 * h);
    }
    None
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
pub(super) mod tests {
    use geom::NurbsSurface;
    use geom_core::spline::KnotVector;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Point3};

    use super::Section;
    use crate::ssi::enclose::Box3;
    use crate::ssi::{SsiDomain, SsiError};

    /// `z = (x − ½)²` over the unit square, and the plane `z = 0.04 +
    /// 0.05·y` over `[−0.2, 1.2]²` as a biquadratic: two branches.
    fn pair() -> (NurbsSurface<f64>, NurbsSurface<f64>) {
        let k = |(a, b): (f64, f64)| KnotVector::clamped(vec![a, a, a, b, b, b], 2).unwrap();
        let net = |(x0, x1): (f64, f64), z: &dyn Fn(usize, usize) -> f64| {
            let control = (0..9)
                .map(|n| {
                    let (i, j) = (n / 3, n % 3);
                    let at = |t: usize| x0 + 0.5 * (x1 - x0) * t as f64;
                    Point3::new(at(i), at(j), z(i, j))
                })
                .collect();
            NurbsSurface::new(k((x0, x1)), k((x0, x1)), control, vec![1.0; 9]).unwrap()
        };
        let trough = net((0.0, 1.0), &|i, _| [0.25, -0.25, 0.25][i]);
        let plane = net((-0.2, 1.2), &|_, j| 0.04 + 0.05 * (-0.2 + 0.7 * j as f64));
        (trough, plane)
    }

    /// The biquadratic standing over `xs × ys` on the unit square, `x`
    /// along `u` and `y` along `v`, its height `z(x, y)` at each control
    /// point, which a function bilinear in `x` and `y` reproduces.
    fn sheet(xs: (f64, f64), ys: (f64, f64), z: &dyn Fn(f64, f64) -> f64) -> NurbsSurface<f64> {
        let k = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let at = |(lo, hi): (f64, f64), i: usize| lo + 0.5 * (hi - lo) * i as f64;
        let control = (0..9)
            .map(|n| {
                let (x, y) = (at(xs, n / 3), at(ys, n % 3));
                Point3::new(x, y, z(x, y))
            })
            .collect();
        NurbsSurface::new(k(), k(), control, vec![1.0; 9]).unwrap()
    }

    /// The tube of topo's seam rows: a quadratic ring about the `z` axis
    /// through the square's corners, ruled in `z` over `[0, 1]`, its `u`
    /// row closed onto its start.
    fn closed_tube() -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0 / 3.0, 2.0 / 3.0, 1.0, 1.0, 1.0], 2)
            .unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let ring = [
            (1.0, -1.0),
            (1.0, 1.0),
            (-1.0, 1.0),
            (-1.0, -1.0),
            (1.0, -1.0),
        ];
        let control = ring
            .iter()
            .flat_map(|&(x, y)| [Point3::new(x, y, 0.0), Point3::new(x, y, 1.0)])
            .collect();
        NurbsSurface::new(ku, kv, control, vec![1.0; 10]).unwrap()
    }

    /// The unit tube about the `z` axis over `z ∈ [−1, 1]`: a rational
    /// quadratic circle from angle zero, its `u` row closed onto its start.
    pub(in crate::ssi) fn unit_tube() -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(
            vec![
                0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
            ],
            2,
        )
        .unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for i in 0..9 {
            let (sin, cos) = (f64::from(i % 8) * core::f64::consts::FRAC_PI_4).sin_cos();
            let (r, w) = if i % 2 == 0 {
                (1.0, 1.0)
            } else {
                (2.0_f64.sqrt(), 0.5_f64.sqrt())
            };
            for z in [-1.0, 1.0] {
                control.push(Point3::new(r * cos, r * sin, z));
                weights.push(w);
            }
        }
        NurbsSurface::new(ku, kv, control, weights).unwrap()
    }

    /// **`branches` is one lap of [`unit_tube`] from its seam back to it**:
    /// one open branch, whose carrier passes the tube's far side.
    fn assert_one_lap(branches: &[crate::SsiBranch]) {
        let [lap] = branches else {
            panic!("one branch: {}", branches.len());
        };
        let crate::ssi::BranchEnd::Rim { from, to } = lap.end else {
            panic!("a branch from side to side: {:?}", lap.end);
        };
        assert_ne!(from.side, to.side);
        let (t0, t1) = lap.params();
        let far = (0..=16)
            .map(|i| lap.carrier().eval(t0 + (t1 - t0) * f64::from(i) / 16.0).x)
            .fold(f64::INFINITY, f64::min);
        assert!(far < -0.9, "the lap passes x = -1: {far}");
    }

    /// **A plane across a closed wall is one branch from its seam back to
    /// it** (the wall's own two-coordinate lane). The branch ends at the
    /// point of space where it began, one lap on in the chart. Red where
    /// the march takes that point for a closure: it stops short of the
    /// seam, and the crossing there is unmatched.
    #[test]
    fn a_plane_across_a_closed_walls_seam_is_one_lap() {
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.1),
                geom_core::Vec3::unit_z(),
                geom_core::Vec3::unit_x(),
            ),
        };
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let section = crate::ImplicitSection::of(&plane, &unit_tube(), across_the_tube(), band)
            .and_then(|s| s.all())
            .expect("the lap");
        assert_one_lap(&section.branches);
    }

    /// A flat sheet across [`unit_tube`], bilinear and leaning along `x`.
    fn across() -> NurbsSurface<f64> {
        let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let control = [(-2.0, -2.1), (-2.0, 1.9), (2.0, -2.1), (2.0, 1.9)]
            .map(|(x, y)| Point3::new(x, y, 0.1 + 0.2 * x))
            .to_vec();
        NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap()
    }

    /// **The march round a closed wall leaves through the seam's other
    /// side** (`Ends::march_from`, the two charts' lane): the march alone
    /// of `a_sheet_across_a_closed_walls_seam_is_one_lap`, and red as it
    /// is.
    #[test]
    fn a_sheets_march_round_a_closed_wall_reaches_the_seam() {
        let (sheet, tube) = (across(), unit_tube());
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        let section = Section::of(&sheet, &tube, across_the_tube(), band).unwrap();
        let crossings = &section.pass().expect("the seam's two crossings").crossings;
        assert_eq!(crossings.len(), 2);
        let ended = section
            .lane
            .ends()
            .march_from(crossings[0], crossings, &[true, false]);
        assert!(
            matches!(ended, Ok((crate::ssi::ends::Far::Crossing(1), _))),
            "{ended:?}"
        );
    }

    /// **A spline sheet across a closed wall is one branch from its seam
    /// back to it**, as `a_plane_across_a_closed_walls_seam_is_one_lap`,
    /// on the two charts' lane and with either operand first.
    #[test]
    fn a_sheet_across_a_closed_walls_seam_is_one_lap() {
        let (sheet, tube) = (across(), unit_tube());
        let band = Band::linear(geom_core::Tol::witness()).unwrap();
        for (a, b) in [(&sheet, &tube), (&tube, &sheet)] {
            let section = Section::of(a, b, across_the_tube(), band)
                .and_then(|s| s.all())
                .expect("the lap");
            assert_one_lap(&section.branches);
        }
    }

    /// The search [`unit_tube`]'s rows share.
    pub(in crate::ssi) fn across_the_tube() -> SsiDomain {
        SsiDomain {
            center: Point3::new(0.0, 0.0, 0.0),
            half_extent: 3.0,
            extent: 1.0,
            floor_scale: 1.0,
        }
    }

    /// Wall `i` of a barrel, a square ring ruled along `u` and bulging
    /// quadratically along `v`, its points placed by `place`.
    fn barrel_wall(i: usize, place: &dyn Fn([f64; 3]) -> Point3<f64>) -> NurbsSurface<f64> {
        let ring = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        let control = [ring[i], ring[(i + 1) % 4]]
            .iter()
            .flat_map(|&(x, y)| {
                [(1.0, 0.0), (1.6, 0.5), (1.0, 1.0)].map(|(h, z)| place([x * h, y * h, z]))
            })
            .collect();
        let ku = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        NurbsSurface::new(ku, kv, control, vec![1.0; 6]).unwrap()
    }

    /// **A crossing on a side is isolated by the side's own slope.** Two
    /// barrel walls, one turned by 0.7 and moved, cross cleanly at one
    /// point of a side of each. The states are a separate Newton solve's.
    ///
    /// Red where a side's derivative is read over its wall's whole span
    /// (`enclose::inside` cutting no window of no width): the slope along
    /// `v` at `u = 1` then holds zero, no root on the side isolates, and
    /// the pass refuses `PairBoundaryUnresolved`.
    #[test]
    fn a_clean_crossing_on_a_side_is_isolated() {
        let (k, (sin, cos)) = ([0.6, 0.8, 0.0], 0.7_f64.sin_cos());
        let turned = |p: [f64; 3]| {
            let dot = k[0] * p[0] + k[1] * p[1] + k[2] * p[2];
            let cross = [
                k[1] * p[2] - k[2] * p[1],
                k[2] * p[0] - k[0] * p[2],
                k[0] * p[1] - k[1] * p[0],
            ];
            let by = [1.1, 0.3, 0.2];
            Point3::from_array(core::array::from_fn(|i| {
                p[i] * cos + cross[i] * sin + k[i] * dot * (1.0 - cos) + by[i]
            }))
        };
        let (a, b) = (barrel_wall(1, &Point3::from_array), barrel_wall(2, &turned));
        let domain = SsiDomain {
            center: Point3::new(0.0, 0.0, 0.0),
            half_extent: 8.0,
            extent: 16.0,
            floor_scale: 1.0,
        };
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            let section = Section::of(&a, &b, domain, band).unwrap();
            let pass = section
                .lane
                .boundary_pass(&section.known)
                .unwrap_or_else(|e| panic!("at {eps:e}: {e:?}"));
            let mut states: Vec<_> = pass.crossings.iter().map(|c| c.state).collect();
            states.sort_by(|x, y| x[0].total_cmp(&y[0]));
            let known = [
                [0.972_339_3, 0.534_542_7, 0.449_563_0, 0.0],
                [1.0, 0.675_482_8, 0.499_002_8, 0.075_452_4],
            ];
            assert_eq!(states.len(), known.len(), "at {eps:e}: {states:?}");
            for (x, y) in states.iter().zip(&known) {
                assert!(
                    x.iter().zip(y).all(|(x, y)| (x - y).abs() < 2e-7),
                    "at {eps:e}: {x:?} against {y:?}"
                );
            }
        }
    }

    /// **The Hermite candidate between a seam's two chart copies of one
    /// point is refused as no branch.** A level sheet across the closed
    /// tube meets it in one loop whose two crossings are the seam's two
    /// chart copies of one point of space. The candidate between them
    /// has no length, a point the certificate passes on either side of
    /// the seam; its wall image stands at one copy, not from one to the
    /// other.
    ///
    /// Red against `Ends::hermite` without its image-ends guard (the
    /// point is banked: a branch of no length).
    #[test]
    fn a_seams_two_copies_are_no_hermite_branch() {
        let level = sheet((-2.0, 2.0), (-2.0, 2.0), &|_, _| 0.5);
        let tube = closed_tube();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let domain = SsiDomain {
            center: Point3::new(0.0, 0.0, 0.5),
            half_extent: 4.0,
            extent: 1.0,
            floor_scale: 1.0,
        };
        let section = Section::of(&level, &tube, domain, band).unwrap();
        let lane = &section.lane;
        let pass = lane
            .boundary_pass(&section.known)
            .expect("the loop's two crossings are read");
        assert_eq!(pass.crossings.len(), 2, "{:?}", pass.crossings);
        let at = |i: usize| {
            let x = pass.crossings[i].state;
            tube.eval(x[2], x[3])
        };
        let apart = (at(0) - at(1)).norm();
        assert!(
            apart <= band.zero(),
            "the crossings are one point: {apart:e}"
        );
        let candidate = lane
            .ends()
            .hermite(pass.crossings[0], pass.crossings[1], apart);
        assert!(
            matches!(candidate, Err(SsiError::HermiteCandidate { .. })),
            "the point between the seam's two copies is no branch: {candidate:?}"
        );
    }

    /// **The loop [`a_seams_two_copies_are_no_hermite_branch`] refuses
    /// as a point is found by the march**: one branch, which runs round
    /// the tube.
    #[test]
    fn a_loop_from_a_seam_back_to_it_is_one_branch_round_the_tube() {
        let level = sheet((-2.0, 2.0), (-2.0, 2.0), &|_, _| 0.5);
        let tube = closed_tube();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let domain = SsiDomain {
            center: Point3::new(0.0, 0.0, 0.5),
            half_extent: 4.0,
            extent: 1.0,
            floor_scale: 1.0,
        };
        let section = Section::of(&level, &tube, domain, band).unwrap();
        let lane = &section.lane;
        let pass = lane
            .boundary_pass(&section.known)
            .expect("the loop's two crossings are read");
        let branches = lane.ends().branches(&pass.crossings).expect("the loop");
        assert_eq!(branches.len(), 1);
        let (t0, t1) = branches[0].params();
        let far = (0..=16)
            .map(|i| {
                let t = t0 + (t1 - t0) * f64::from(i) / 16.0;
                (branches[0].carrier().eval(t) - Point3::new(1.0, -1.0, 0.5)).norm()
            })
            .fold(0.0, f64::max);
        assert!(
            far > 1.0,
            "the branch runs round the tube: {far:e} m at most from the seam"
        );
    }

    /// **A corner where the section runs into both rectangles is a
    /// crossing, not a region.** The sheet `z = 0.2·x·y` and the plane
    /// `z = x − y/2` over `y ∈ [0, 1.5]` share the corner `(0, 0)` of both
    /// rectangles, and the section leaves it increasing in every
    /// coordinate: handed in, the corner is a crossing of the pass, and
    /// no region. Red against the corner's signs read as leaving.
    #[test]
    fn a_corner_a_branch_starts_at_is_a_crossing() {
        use crate::ssi::{BoundaryChart, ChartCorner, ChartEnd};
        let flat = sheet((0.0, 1.0), (0.0, 1.0), &|x, y| 0.2 * x * y);
        let enters = sheet((0.0, 1.0), (0.0, 1.5), &|x, y| x - 0.5 * y);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let domain = SsiDomain {
            center: Point3::new(0.5, 0.5, 0.0),
            half_extent: 4.0,
            extent: 2.0,
            floor_scale: 1.0,
        };
        let low = ChartCorner {
            u: ChartEnd::Low,
            v: ChartEnd::Low,
        };
        let section = Section::of_known(
            &flat,
            &enters,
            domain,
            band,
            super::AdmittedPair {
                corners: vec![super::PairCorner([low, low])],
                ..super::AdmittedPair::default()
            },
        )
        .unwrap();
        let pass = section.pass().expect("the pass reads the corner");
        assert!(pass.regions.is_empty(), "no region: {:?}", pass.regions);
        assert!(
            pass.crossings
                .iter()
                .any(|c| c.state == [0.0; 4] && c.at.chart == BoundaryChart::First),
            "the corner is a crossing: {:?}",
            pass.crossings
        );
    }

    /// **A row's end within the band's zero of its side's is the side's, and
    /// the strip is charged in metres on the first wall**, whose coordinate
    /// the cover runs along: two walls of unlike speeds, a row short of both
    /// at its start, in either order. Past the zero the end is the row's own
    /// and nothing is charged.
    #[test]
    fn a_rows_end_is_the_sides_to_the_zero_and_the_strip_is_charged_in_metres() {
        use crate::Pcurve;
        let band = Band::new(1e-9, 1e-8).unwrap();
        let domain = SsiDomain {
            center: Point3::new(2.0, 0.0, 0.0),
            half_extent: 8.0,
            extent: 16.0,
            floor_scale: 1.0,
        };
        let near = (sheet((0.0, 1.0), (0.0, -1.0), &|_, _| 0.0), 1.0);
        let far = (sheet((0.0, 4.0), (0.0, 1.0), &|_, y| 0.5 * y), 4.0);
        for (zeros, taken) in [(0.5, true), (1.5, false)] {
            let short = zeros * band.zero();
            let span = (short, 0.5);
            for [(a, la), (b, lb)] in [[&near, &far], [&far, &near]] {
                let image = |l: &f64| Pcurve::iso_row(0.0, (span.0 / l, span.1 / l), span);
                let row = super::line_row([(a, image(la)), (b, image(lb))], span, 0.0, band)
                    .expect("a side of each");
                let section = Section::of(a, b, domain, band).unwrap();
                let (reaches, over) = section.lane.side_ends(&row);
                let (start, charge) = if taken {
                    (0.0, short)
                } else {
                    (short / la, 0.0)
                };
                let what = format!("{zeros} zeros, length {la}: {reaches:?}, {over:e}");
                assert!((reaches[0] - start).abs() < 1e-3 * short, "{what}");
                assert!((reaches[1] - 0.5 / la).abs() < 1e-12, "{what}");
                assert!((over - charge).abs() < 1e-3 * short, "{what}");
            }
        }
    }

    /// **A witness's pad reaches every point of its enclosure.** Each
    /// corner of a lopsided box stands within the pad of its centre, and
    /// the farthest one more than half the pad off, so the pad is no
    /// looser than twice the half-diagonal. Red against the pad dropped
    /// and against the pad halved (the half-diagonal of a box exceeds half
    /// its half-widths' sum).
    #[test]
    fn a_witness_pad_reaches_its_whole_enclosure() {
        use geom_core::Interval;
        let s = Box3 {
            x: Interval::from_bounds(1.0, 1.0 + 3e-9),
            y: Interval::from_bounds(-2.0, -2.0 + 4e-9),
            z: Interval::from_bounds(0.5, 0.5 + 1e-9),
        };
        let (q, pad) = s
            .centre_and_reach_on(super::super::pose::Anchor::WORLD)
            .expect("a finite enclosure");
        let corners = [s.x.lo(), s.x.hi()].into_iter().flat_map(|x| {
            [s.y.lo(), s.y.hi()]
                .into_iter()
                .flat_map(move |y| [s.z.lo(), s.z.hi()].map(|z| Point3::new(x, y, z)))
        });
        let far = corners.map(|c| c.distance(q)).fold(0.0, f64::max);
        assert!(
            far <= pad && 0.5 * pad < far,
            "the farthest corner stands {far:e} from the centre, against the pad {pad:e}"
        );
    }

    /// **A section of charts minted once reads as one of fresh mints.**
    /// [`Section::of_charted`] handed one chart per surface, minted once
    /// and shared by two sections in turn (the second reads every cell
    /// the first formed), answers a seed with the same branch and tube as
    /// [`Section::of`], bit for bit (`Debug` prints each `f64` exactly).
    #[test]
    fn a_section_of_charts_minted_once_reads_as_fresh_mints() {
        let (s1, s2) = pair();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let domain = SsiDomain {
            center: Point3::new(0.5, 0.5, 0.5),
            half_extent: 2.0,
            extent: 1.0,
            floor_scale: 1.0,
        };
        let y = 0.4;
        let (z, r) = (0.04 + 0.05 * y, (0.04_f64 + 0.05 * y).sqrt());
        // One seed a section keeps the row inside the new-row time bar;
        // the second charted turn still reads every cell the first formed.
        let read = |mut section: Section<'_>| {
            section.branch_at(Point3::new(0.5 - r, y, z)).unwrap();
            format!("{:?} {:?}", section.banked.branches, section.banked.tubes)
        };
        let fresh = read(Section::of(&s1, &s2, domain, band).unwrap());
        let (a, b) = (
            super::ChartedNurbs::mint(&s1).unwrap(),
            super::ChartedNurbs::mint(&s2).unwrap(),
        );
        for turn in 0..2 {
            let charted = Section::of_charted(
                (&s1, |_| Ok(a.clone())),
                (&s2, |_| Ok(b.clone())),
                domain,
                band,
            )
            .unwrap();
            assert!(
                read(charted) == fresh,
                "turn {turn}: the charted section reads otherwise"
            );
        }
    }

    /// **A chart of another surface is refused.** [`Section::of_charted`]
    /// handed `s2`'s chart for `s1` (or `s1`'s for `s2`) refuses with
    /// [`SsiError::WrongLane`] in every build, before any reading:
    /// computing on with the other surface's chart would answer for the
    /// wrong wall silently.
    #[test]
    fn a_chart_of_another_surface_is_refused() {
        let (s1, s2) = pair();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let domain = SsiDomain {
            center: Point3::new(0.5, 0.5, 0.5),
            half_extent: 2.0,
            extent: 1.0,
            floor_scale: 1.0,
        };
        let (a, b) = (
            super::ChartedNurbs::mint(&s1).unwrap(),
            super::ChartedNurbs::mint(&s2).unwrap(),
        );
        for (first, second) in [(&b, &b), (&a, &a), (&b, &a)] {
            let got = Section::of_charted(
                (&s1, |_| Ok(first.clone())),
                (&s2, |_| Ok(second.clone())),
                domain,
                band,
            );
            assert!(
                matches!(got, Err(SsiError::WrongLane { .. })),
                "a mispaired chart came back {:?}",
                got.err()
            );
        }
    }

    /// **The exhaustiveness receipt is red if a branch is dropped.** The
    /// accounting `all` runs closes over both branches' tubes, and the
    /// same accounting over one of them refuses at the floor: the other
    /// branch's cells are neither excluded nor accounted.
    #[test]
    fn dropping_a_branch_reddens_the_accounting() {
        let (s1, s2) = pair();
        let band = Band::new(1e-9, 1e-8).unwrap();
        let domain = SsiDomain {
            center: Point3::new(0.5, 0.5, 0.5),
            half_extent: 2.0,
            extent: 1.0,
            floor_scale: 1.0,
        };
        let mut section = Section::of(&s1, &s2, domain, band).unwrap();
        let y = 0.4;
        let (z, r) = (0.04 + 0.05 * y, (0.04_f64 + 0.05 * y).sqrt());
        for x in [0.5 - r, 0.5 + r] {
            section.branch_at(Point3::new(x, y, z)).unwrap();
        }
        assert_eq!(section.banked.tubes.len(), 2, "both branches certified");
        let whole = section
            .lane
            .account(&section.banked.tubes, &[])
            .expect("both tubes close it");
        assert!(whole.accounted > 0, "{whole}");
        for dropped in 0..2 {
            let kept = vec![section.banked.tubes[1 - dropped].clone()];
            let e = section
                .lane
                .account(&kept, &[])
                .expect_err("one branch's cells are left unaccounted");
            assert!(
                matches!(e, SsiError::ExhaustivenessInconclusive(_)),
                "dropping branch {dropped}: {e:?}"
            );
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::needless_range_loop,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation
)]
mod r2_line_rows {
    use geom::NurbsSurface;
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3};

    use super::{AdmittedPair, Section, line_row};
    use crate::ssi::{BranchEnd, SsiDomain};

    /// `z = k·y·(y − δ)` over the unit square, a biquadratic (exact).
    fn wall(k: f64, delta: f64, (x0, x1): (f64, f64)) -> NurbsSurface<f64> {
        let kn = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        // Bernstein coefficients in y of k·(y² − δ·y): b0 = 0, b1 = −kδ/2, b2 = k(1 − δ).
        let b = [0.0, -0.5 * k * delta, k * (1.0 - delta)];
        let control = (0..9)
            .map(|n| {
                Point3::new(
                    x0 + (x1 - x0) * 0.5 * (n / 3) as f64,
                    0.5 * (n % 3) as f64,
                    b[n % 3],
                )
            })
            .collect();
        NurbsSurface::new(kn(), kn(), control, vec![1.0; 9]).unwrap()
    }

    /// **A second branch inside the widest rung's cover is traced, never
    /// covered.** `z = 0` and `z = 20·y·(y − δ)` share their `v = 0` row
    /// and meet again in the line `y = δ`, inside the first rungs' width
    /// (an eighth of the chart, then a sixteenth). Handed the row, the
    /// reading must still trace the line: one open branch.
    #[test]
    fn r2_a_second_branch_beside_a_shared_row_is_traced() {
        let zero = geom_core::Tol::witness().eps();
        let (a, b) = (wall(0.0, 0.0, (0.0, 1.0)), wall(20.0, 0.06, (-0.5, 1.5)));
        let image = crate::Pcurve::IsoLine {
            line: crate::ChartLine::row(0.0),
            at0: 0.0,
            rate: 1.0,
        };
        let image_b = crate::Pcurve::IsoLine {
            line: crate::ChartLine::row(0.0),
            at0: 0.25,
            rate: 0.5,
        };
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let row = line_row([(&a, image), (&b, image_b)], (0.0, 1.0), 0.0, band).unwrap();
        let domain = SsiDomain {
            center: Point3::new(0.5, 0.5, 0.0),
            half_extent: 40.0,
            extent: 80.0,
            floor_scale: 1.0,
        };
        let r = Section::of_known(
            &a,
            &b,
            domain,
            band,
            AdmittedPair {
                rows: vec![row],
                ..AdmittedPair::default()
            },
        )
        .unwrap()
        .read_all()
        .expect("the pair reads");
        let open = r
            .outcome
            .branches
            .iter()
            .filter(|b| matches!(b.end, BranchEnd::Rim { .. }))
            .count();
        assert_eq!(open, 1, "the line y = δ inside the cover is traced");
    }

    /// **A second branch within even the floor's cover refuses, never
    /// covered: the cover reads no piece's sign.** `z = 0` and
    /// `z = 20·y·(y − δ)`, `δ` a two-hundredth of a band, share their
    /// `v = 0` row and cross again along `y = δ`, inside the narrowest
    /// rung's cover all along the row (the floor is narrowest across the
    /// second wall's steep `v`). Every piece of every rung holds the second line, so
    /// none reads a sign: the given-up rungs give up, the last reads whole
    /// and unread, and the pair refuses as a cover read nowhere
    /// ([`PairBoundaryCause::CoverUnread`]), the reading's incapacity, not
    /// a tangency. Red against a piece with no sign read as signed, at
    /// depth on the last rung or on a given-up rung, with either sign:
    /// every piece then reads one sign, the cover reads clear, and the
    /// pass walks past the line's crossings inside it (it answers with
    /// none, and the reading would list one `Side` region and no branch).
    #[test]
    fn a_second_branch_within_the_floor_cover_refuses_as_unread() {
        let zero = geom_core::Tol::witness().eps();
        let (a, b) = (
            wall(0.0, 0.0, (0.0, 1.0)),
            wall(20.0, 0.005 * zero, (-0.5, 1.5)),
        );
        let image = crate::Pcurve::IsoLine {
            line: crate::ChartLine::row(0.0),
            at0: 0.0,
            rate: 1.0,
        };
        let image_b = crate::Pcurve::IsoLine {
            line: crate::ChartLine::row(0.0),
            at0: 0.25,
            rate: 0.5,
        };
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let row = line_row([(&a, image), (&b, image_b)], (0.0, 1.0), 0.0, band).unwrap();
        let domain = SsiDomain {
            center: Point3::new(0.5, 0.5, 0.0),
            half_extent: 40.0,
            extent: 80.0,
            floor_scale: 1.0,
        };
        // The boundary pass reads the covers before it walks a face, so
        // the pass alone answers.
        let pass = Section::of_known(
            &a,
            &b,
            domain,
            band,
            AdmittedPair {
                rows: vec![row],
                ..AdmittedPair::default()
            },
        )
        .unwrap()
        .crossings();
        assert!(
            matches!(
                pass,
                Err(crate::ssi::SsiError::PairBoundaryUnresolved {
                    cause: crate::ssi::PairBoundaryCause::CoverUnread,
                    ..
                })
            ),
            "the line within the floor's cover leaves every piece unread: {pass:?}"
        );
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::needless_range_loop,
    clippy::cast_precision_loss,
    clippy::cast_possible_wrap,
    clippy::cast_possible_truncation
)]
mod r2_ellipse_rows {
    use geom::NurbsSurface;
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3};

    use super::{Section, line_row};
    use crate::ssi::AdmittedPair;
    use crate::ssi::{BranchEnd, SsiDomain, SsiError};
    use geom_core::spline::pieces::binomial_rounded as binomial;

    /// `z = Σ c[m][n] u^m y^n` over `x = x0 + l·u`, `u ∈ [0, 1]`, and
    /// `y ∈ [0, s]` (`v = y / s`), exactly: a biquadratic in `u` by cubic
    /// in `v`.
    fn poly(c: [[f64; 4]; 3], (x0, l): (f64, f64), s: f64) -> NurbsSurface<f64> {
        let ku = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], 3).unwrap();
        let mut control = Vec::new();
        for i in 0..3 {
            for j in 0..4 {
                let mut b = 0.0;
                for m in 0..=i {
                    for n in 0..=j {
                        b += c[m][n] * s.powi(n as i32) * binomial(i, m) / binomial(2, m)
                            * binomial(j, n)
                            / binomial(3, n);
                    }
                }
                control.push(Point3::new(x0 + l * i as f64 / 2.0, s * j as f64 / 3.0, b));
            }
        }
        NurbsSurface::new(ku, kv, control, vec![1.0; 12]).unwrap()
    }

    /// **A loop inside the widest rung's cover is traced, never covered:
    /// the cover's claim (the section in it is the row) read where it
    /// would be false.** `z = 0` and `z = K·y·(((x − ½)/a)² + ((y − δ)/r)² − 1)`
    /// share their `v = 0` row and meet again in a thin ellipse inside the
    /// first rungs' width on both charts. The rungs whose cover holds the
    /// ellipse read pieces with no sign and are given up; the first that
    /// clears it covers the row alone, and the ellipse is traced. Limb 3
    /// does not yet prove so thin a loop's tube (and at a coarse ε the
    /// march reads its two long sides as one locus crossing itself), so
    /// the reading either lists one loop beside one `Side` region, or
    /// refuses that loop's tube or its march: either way the trace reached
    /// it. Red against a piece with no
    /// sign read as signed, at depth on the last rung or on a given-up
    /// rung, either sign: the cover reads clear and swallows the loop (no
    /// loop, no tube refusal), or reads a turn and refuses as a tangency
    /// along the row.
    #[test]
    fn r2_a_loop_inside_the_first_cover_is_traced() {
        let zero = geom_core::Tol::witness().eps();
        let (k, aa, d, r, s) = (0.25, 0.3, 0.008, 0.004, 0.125);
        let mut c = [[0.0; 4]; 3];
        c[2][1] = k / (aa * aa);
        c[1][1] = -k / (aa * aa);
        c[0][1] = k * (0.25 / (aa * aa) + d * d / (r * r) - 1.0);
        c[0][2] = -2.0 * k * d / (r * r);
        c[0][3] = k / (r * r);
        let (a, b) = (poly([[0.0; 4]; 3], (0.0, 1.0), 1.0), poly(c, (0.0, 1.0), s));
        let image = crate::Pcurve::IsoLine {
            line: crate::ChartLine::row(0.0),
            at0: 0.0,
            rate: 1.0,
        };
        let band = Band::new(zero, 10.0 * zero).unwrap();
        let row = line_row([(&a, image.clone()), (&b, image)], (0.0, 1.0), 0.0, band).unwrap();
        let domain = SsiDomain {
            center: Point3::new(0.5, 0.5, 0.0),
            half_extent: 40.0,
            extent: 80.0,
            floor_scale: 1.0,
        };
        let read = Section::of_known(
            &a,
            &b,
            domain,
            band,
            AdmittedPair {
                rows: vec![row],
                ..AdmittedPair::default()
            },
        )
        .unwrap()
        .read_all();
        match read {
            Ok(r) => {
                let loops = r
                    .outcome
                    .branches
                    .iter()
                    .filter(|b| b.end == BranchEnd::Closed)
                    .count();
                assert_eq!(loops, 1, "the ellipse inside the cover is traced: {r:?}");
                assert!(
                    matches!(r.regions.as_slice(), [super::PairRegion::Side { .. }]),
                    "the row is one Side region: {:?}",
                    r.regions
                );
            }
            Err(
                SsiError::TubeStraddles { .. }
                | SsiError::TubeNotOneArc { .. }
                | SsiError::SelfCrossingLocus { .. },
            ) => {}
            Err(ref e) if e.tube_enclosure_undecided() => {}
            Err(e) => panic!("the ellipse is traced, listed or its tube refused: {e:?}"),
        }
    }
}
