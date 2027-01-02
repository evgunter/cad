//! **The walk and the one joint decision**: [`walk_cycle`] visits a
//! cycle's joints and [`decide_joint`] decides each one's element.

use crate::wedge_reach::KeptBound;
use geom::Surface;
use geom_brep::ChartAxis;
use geom_brep::{
    BranchMiss, CertifyingDoor, ChartImage, Pcurve, PcurveCache, PcurveCertifyError, Period,
    WalkStop, first_within,
};
use geom_core::k_stats::decide;
use geom_core::predicate::Band;
use geom_core::{Decide, Held, Indeterminate, Margin, Real, Sign, SupSpeed};

use super::{
    ChartPeriods, DescribedChart, NetChannel, PcurveMintError, UndecidedPcurve, VPeriod,
    chart_u_arm, derive_image, entry_vertex, half_edge_record, is_plus, loop_rows, net_reach,
    sphere_twin, v_meter,
};
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey};
use crate::joint::{Deck, JointElement, Winding};
use crate::live::proven;
use crate::props::AtRestPolicy;

geom_core::decisions! {
    /// How consecutive edges' chart images join around a loop.
    pub enum PcurveJointRead {
        /// Which turn a pass through a singular point makes.
        SingularTurn,
        /// That turn's two readings disagree.
        SingularTurnStraddle,
        /// A joint is at a pole.
        PoleJoint,
        /// A joint is at a chart side's end.
        SideEnd,
        /// A pass through an apex changes sheet.
        SingularSheet,
        /// Which nappe an edge leaves an apex on.
        SingularNappe,
        /// Which turn of the chart joins two images.
        Branch,
        /// The chart's rows stretch by some length.
        VStretch,
        /// Two images near a pole meet.
        PoleGap,
        /// Two images on a spline chart meet.
        Continuity,
        /// A joint has room to be read on.
        JointRoom,
        /// Two images meet to within their fits' gaps.
        FitGap,
    }
}

/// One half-edge's minted chart curve, before certification: the
/// image, its carrier and the carrier interval, and the element of the
/// joint into it, keyed on whatever the walk names its half-edges by — a
/// [`HalfEdgeKey`] in the pass, a [`SiteHalf`] in an Euler operator's
/// plan.
///
/// [`SiteHalf`]: super::SiteHalf
pub(crate) struct Walked<T: Real, K = HalfEdgeKey> {
    pub(super) key: K,
    pub(super) carrier: geom::Curve3<T>,
    /// The image and its interval, with its certificate where the
    /// derivation's lane choice already read one.
    pub(super) image: ChartImage<T>,
    pub(super) element: Option<JointElement>,
}

impl<T: Real, K> Walked<T, K> {
    /// The chart image.
    pub(super) fn pcurve(&self) -> &Pcurve<T> {
        self.image.pcurve()
    }

    /// The certified row, where the derivation's lane choice already
    /// read the certificate; the walked row back otherwise.
    fn into_certified(self) -> Result<(K, PcurveCache<T>, Option<JointElement>), Box<Self>> {
        match self.image {
            ChartImage::Certified(cache) => Ok((self.key, cache, self.element)),
            image @ (ChartImage::Image { .. } | ChartImage::Stated { .. }) => {
                Err(Box::new(Self { image, ..self }))
            }
        }
    }

    /// The carrier interval the image is over.
    pub(super) fn window(&self) -> (T, T) {
        self.image.window()
    }
}

/// A half-edge's derived image with the carrier it was derived on: the
/// image a walk hands [`walk_cycle`] and gets back, the carrier riding
/// with it.
pub(super) type DerivedRow<T> = (geom::Curve3<T>, ChartImage<T>);

/// **What [`walk_cycle`] reads an item's image through.** It reads the
/// image's pcurve and hands the item's image back as it came, so the row
/// a walk pins is the row it derived, by type: no copy of it is made.
pub(crate) trait WalkImage<T: Real> {
    /// The image's pcurve.
    fn pcurve(&self) -> &Pcurve<T>;
    /// The carrier the image is of.
    fn carrier(&self) -> &geom::Curve3<T>;
}

impl<T: Real> WalkImage<T> for DerivedRow<T> {
    fn pcurve(&self) -> &Pcurve<T> {
        self.1.pcurve()
    }

    fn carrier(&self) -> &geom::Curve3<T> {
        &self.0
    }
}

/// A site mint's image of one half: the row it keeps, borrowed as it
/// stands, or a row it derives.
pub(crate) enum SiteImage<'a, T: Real> {
    /// A stored row the door leaves as found, with its edge's carrier.
    Kept(&'a Pcurve<T>, geom::Curve3<T>),
    /// A row derived for the site.
    Derived(DerivedRow<T>),
}

impl<T: Real> WalkImage<T> for SiteImage<'_, T> {
    fn pcurve(&self) -> &Pcurve<T> {
        match self {
            Self::Kept(pcurve, _) => pcurve,
            Self::Derived(row) => row.pcurve(),
        }
    }

    fn carrier(&self) -> &geom::Curve3<T> {
        match self {
            Self::Kept(_, carrier) => carrier,
            Self::Derived(row) => row.carrier(),
        }
    }
}

impl<T: Real, K> Walked<T, K> {
    /// The walked row of `key`: its derivation, and its joint's element.
    pub(super) fn pinned(
        key: K,
        (carrier, image): DerivedRow<T>,
        element: Option<JointElement>,
    ) -> Self {
        Self {
            key,
            carrier,
            image,
            element,
        }
    }
}

/// The [`WalkItem`] [`walk_cycle`] reads for a derived row.
pub(super) fn walk_item<T: Real>(
    row: DerivedRow<T>,
    plus: bool,
    vertex: geom_core::Point3<T>,
    edge: WalkEdge,
) -> WalkItem<T, DerivedRow<T>> {
    let (t0, t1) = row.1.window();
    WalkItem {
        image: row,
        t0,
        t1,
        plus,
        vertex,
        edge,
    }
}

/// The [`WalkEdge`] of a half-edge the body holds.
pub(super) fn stored_edge<T: Real>(body: &Body<T>, half_edge: HalfEdgeKey) -> WalkEdge {
    WalkEdge::Stored(half_edge_record(body, half_edge).edge)
}

/// One half-edge of a cycle as [`walk_cycle`] reads it: its chart
/// image on the chart's principal branch — derived, or borrowed from a
/// row that stands — its carrier interval, whether the loop traverses
/// it forward, and the 3-D point of the vertex it enters at — the joint
/// [`decide_joint`] reads the chart's singular set and the azimuth's
/// lever on.
pub(crate) struct WalkItem<T: Real, I> {
    pub(super) image: I,
    pub(super) t0: T,
    pub(super) t1: T,
    pub(super) plus: bool,
    pub(super) vertex: geom_core::Point3<T>,
    pub(super) edge: WalkEdge,
}

/// Which edge a walked half is a half of, as far as [`walk_cycle`]
/// reads it: whether two consecutive halves are one edge's two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WalkEdge {
    /// An edge the body holds.
    Stored(EdgeKey),
    /// The edge an Euler operator is minting ([`SiteHalf::NewPlus`],
    /// [`SiteHalf::NewMinus`]).
    ///
    /// [`SiteHalf::NewMinus`]: super::SiteHalf::NewMinus
    /// [`SiteHalf::NewPlus`]: super::SiteHalf::NewPlus
    New,
}

/// One edge at a joint, as the singular-set rule reads it
/// ([`singular_turn`]): its carrier, the carrier parameter at the
/// joint's vertex, and the parameter at its other end.
#[derive(Clone, Copy)]
pub(crate) struct EdgeEnd<'a, T: Real> {
    pub(crate) carrier: &'a geom::Curve3<T>,
    pub(crate) at: T,
    pub(crate) far: T,
}

/// One half-edge either side of a joint, as [`JointSides::of_halves`]
/// reads it: its edge's carrier, the carrier parameters the loop enters
/// and leaves it at, whether the loop traverses it forward, which edge
/// it is a half of, and its edge's reach ([`edge_reach`]).
#[derive(Clone, Copy)]
pub(crate) struct JointHalf<'a, T: Decide> {
    pub(crate) carrier: &'a geom::Curve3<T>,
    pub(crate) entry: T,
    pub(crate) exit: T,
    pub(crate) plus: bool,
    pub(crate) edge: WalkEdge,
    /// The extent of the faces the edge bounds, asked only at a joint
    /// on the singular set; `None` where it is not read.
    pub(crate) reach: &'a dyn Fn() -> Option<TurnReach<T>>,
}

/// **A face a door mints, as the door holds it**: its surface, and its
/// boundary's arcs, each a carrier over its span.
pub(super) type MintedFace<'f, T> = (&'f geom::Surface<T>, &'f [(geom::Curve3<T>, T, T)]);

/// **An edge's reach at a joint** ([`edge_reach`]): its bound from below,
/// and its bound from above where one is read ([`geom_brep::ReachBounds`]),
/// both read when a joint on the singular set asks for the edge's reach,
/// not only on a Zero: a joint asks for it only there. What the bound from
/// above left undecided is on the record of a turn that uses it, and of no
/// other.
#[derive(Clone)]
pub(crate) struct TurnReach<T: Decide> {
    below: geom_core::Lever<T>,
    above: KeptBound<geom_core::Lever<T>>,
}

impl<T: Decide> TurnReach<T> {
    /// A reach known exactly.
    #[cfg(test)]
    pub(crate) fn exact(length: geom_core::Lever<T>) -> Self {
        Self {
            below: length,
            above: KeptBound::apart(|| Some(length)),
        }
    }

    /// An edge the body holds, read through its faces.
    pub(crate) fn of(read: &crate::wedge_reach::EdgeReach<'_, '_, '_, T>) -> Self
    where
        T: geom_brep::ScalarLanes,
    {
        Self {
            below: read.below(),
            above: KeptBound::apart(|| read.above_now()),
        }
    }
}

/// **The nearer of a joint's two reaches** ([`JointSides::lever`]):
/// bounded from below by the nearer bound from below, and from above by
/// the nearer of the bounds from above there are: the lesser of two
/// lengths is at most either.
pub(crate) struct Nearer<T: Decide>([TurnReach<T>; 2]);

impl<T: Decide> Nearer<T> {
    /// The nearer bound from below.
    pub(crate) fn below(&self) -> geom_core::Lever<T> {
        let [a, b] = &self.0;
        a.below.min(b.below)
    }

    /// The nearer reach, bounded from both sides.
    pub(crate) fn bounds(&self) -> geom_brep::ReachBounds<'_, T> {
        geom_brep::ReachBounds::lazy(self.below(), self)
    }
}

impl<T: Decide> geom_brep::ReadAbove<T> for Nearer<T> {
    fn above(&self) -> Option<geom_core::Lever<T>> {
        let [a, b] = &self.0;
        match (a.above.read(), b.above.read()) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (Some(one), None) | (None, Some(one)) => Some(one),
            (None, None) => None,
        }
    }
}

/// **The face's side of a joint**: what [`decide_joint`] reads of a
/// joint beyond its two images, where the vertex is on the chart's
/// singular set ([`singular_turn`]). Built by [`JointSides::of_halves`]
/// alone, so what the two halves are to each other is read one way.
#[derive(Clone, Copy)]
pub(crate) struct JointSides<'a, T: Decide> {
    /// The sense of the face the loop bounds.
    sense: geom_brep::FaceSense,
    /// Whether the walk leaves the vertex along the edge it arrived on:
    /// the two halves are one edge's two.
    mates: bool,
    /// The edge the walk arrives on.
    arrived: EdgeEnd<'a, T>,
    /// The edge the walk leaves on.
    leaving: EdgeEnd<'a, T>,
    /// The two edges' reaches, the arriving edge's first.
    reaches: [&'a dyn Fn() -> Option<TurnReach<T>>; 2],
    /// **The rest of the loop**: its other joints' elements composed,
    /// where the loop is closed and every one of them is decided. Read
    /// only where two distinct edges leave the point along one
    /// direction ([`singular_turn`], the slit).
    rest: Option<Winding>,
}

impl<'a, T: Decide> JointSides<'a, T> {
    /// The joint from `arrived` into `leaving`, two consecutive halves
    /// of a loop of a face of sense `sense`, with the rest of that loop
    /// where it is known (`rest`).
    pub(crate) fn of_halves(
        sense: geom_brep::FaceSense,
        arrived: JointHalf<'a, T>,
        leaving: JointHalf<'a, T>,
        rest: Option<Winding>,
    ) -> Self {
        Self {
            sense,
            mates: arrived.edge == leaving.edge && arrived.plus != leaving.plus,
            arrived: EdgeEnd {
                carrier: arrived.carrier,
                at: arrived.exit,
                far: arrived.entry,
            },
            leaving: EdgeEnd {
                carrier: leaving.carrier,
                at: leaving.entry,
                far: leaving.exit,
            },
            reaches: [arrived.reach, leaving.reach],
            rest,
        }
    }

    /// **The lever of the turn between the two edges**: the extent of
    /// the faces they bound, the shorter of the two edges' reaches
    /// ([`edge_reach`]), bounded from both sides. `None` where either is
    /// not read.
    fn lever(&self) -> Option<Nearer<T>> {
        let [arrived, leaving] = self.reaches;
        Some(Nearer([arrived()?, leaving()?]))
    }
}

/// **An edge's reach, for the turn at a joint on the singular set**: the
/// extent of the faces it bounds, from below how far their boundary
/// vertices and the edge's own ends stand from the middle of its span
/// ([`mod@crate::wedge_reach`]). An angle between two edges on a face is
/// levered at that extent, not at how long either edge is.
///
/// **One reading, at rest and mid-door.** Tier 3 audits a stored element
/// with the reach of the finished body's edge, over both its faces. A
/// door decides before its faces are as it leaves them, so it reads the
/// same measure over points that are among the finished faces', save where a
/// later chord divides the face:
/// - the mint's walk, the decided lift, a kill's turn and tier 3 read
///   the edge the body holds ([`stored_reach`]);
/// - a split reads each child over its own span and its edge's faces,
///   which is the child's reach once the split lands (the faces gain
///   only the split vertex, a child's own end), and a neighbour as the
///   body holds it, whose faces only gain that vertex;
/// - a site mint reads the face it mints as the door leaves it, alone:
///   the vertices of its loops, less those of a loop that a null edge
///   holds open, whose section's chord may yet part them from the edge
///   ([`site_rows`]).
///
/// So a door's bound from below is the finished edge's or shorter, and a
/// turn a door decides on it is one tier 3 decides the same way: a
/// longer lever only moves a margin farther from its mark. Where a later
/// chord parts some of those points from the edge, or a hole is homed to the
/// other piece, the bound may have been longer than the finished edge's: tier 3
/// reads the turn again on the finished body, and refuses one that its own
/// lever does not decide. The bound
/// from above is the faces' covers' ([`crate::wedge_reach::WedgeReach`]);
/// the face a site mint walks is not in the body as the door leaves it,
/// so its cover is read off what the door holds of it, its surface and
/// its boundary's arcs ([`crate::cover::minted_face_cover`]).
///
/// [`site_rows`]: super::site_rows
pub(super) fn edge_reach<T: Decide>(
    carrier: &geom::Curve3<T>,
    (t0, t1): (T, T),
    face: MintedFace<'_, T>,
    points: impl IntoIterator<Item = geom_core::Point3<T>>,
    band: Band,
) -> TurnReach<T> {
    let points: Vec<_> = points.into_iter().collect();
    let below = crate::wedge_reach::reach_over(carrier, (t0, t1), points.iter().copied());
    let at = carrier.mid_point(t0, t1);
    let above = KeptBound::apart(|| {
        // cover-reader: refuses — the cover is the reach's bound from above (geom_brep::ReachBounds), read where the bound from below reads a Zero, and for a turn's reach wherever a joint on the singular set asks for it; the door reads it only on a Zero, and a reading's sign does not move with its lever, so a looser cover turns that Zero into a definite sign at the bound from above, a straddle the door refuses, never a different granted sign
        crate::cover::minted_face_cover(face.0, face.1, &points, band)
            .map(|cover| geom_brep::ExtentBall::of_cover_from(Some(&cover), at).lever())
    });
    TurnReach { below, above }
}

/// [`edge_reach`] of the edge of `half_edge` as the body holds it, over
/// its two faces. `None` where the edge has no certified curve.
pub(super) fn stored_reach<T: geom_brep::ScalarLanes>(
    wedges: &crate::wedge_reach::WedgeReach<'_, T>,
    body: &Body<T>,
    half_edge: HalfEdgeKey,
) -> Option<TurnReach<T>> {
    let read = wedges.edge(half_edge_record(body, half_edge).edge)?;
    Some(TurnReach::of(&read))
}

/// **The turn at a joint on the singular set, levered at its reach**
/// ([`geom_brep::decide_at_reach`]'s rule): the branch the gap is on,
/// decided at the bound from below, where a branch stands. A gap on a
/// half-period mark there is a Zero, which stands only where the bound
/// from above reads it on the mark too. Read on a branch there, the mark
/// straddles the band between the bounds, and it is refused under
/// `PcurveJointRead::SingularTurnStraddle`; with nothing bounding the reach
/// from above, the Zero is refused under `PcurveJointRead::SingularTurn`. The
/// walk's own Zero at the bound from below is the one read further
/// ([`geom_brep::decide_past_a_zero`]): the mark is decided there once.
fn turn_at_reach<T: Decide>(
    gap: T,
    lever: &Nearer<T>,
    band: Band,
) -> Result<i32, geom_brep::WalkStop> {
    let period = geom_brep::Period::angle();
    let walk = period.decide(
        SINGULAR_TURN.name,
        gap,
        |g| Margin::levered(g, lever.below()),
        band,
    );
    let (stop, zero) = match walk {
        Err(
            stop @ geom_brep::WalkStop {
                miss: BranchMiss::OnMark(zero),
                ..
            },
        ) => (stop, zero),
        read => return read,
    };
    // The mark the walk stopped on, half a period above the lower branch
    // astride it, and its Zero, read again at the bound from above.
    let Some([lower, _]) = stop.astride else {
        return Err(stop);
    };
    let mark = gap - (T::integer(lower) + T::from_f64(0.5)) * period.length();
    match geom_brep::decide_past_a_zero(
        SINGULAR_TURN,
        zero,
        geom_brep::Levered::first(mark),
        lever.bounds(),
        band,
    ) {
        // The mark's Zero, served at both bounds: a branch and the mark
        // are different turns, so every sign is its own (the answer is
        // the three-valued reading, not a sign acted on as a Zero).
        Ok(geom_core::Decided { .. }) => Err(stop),
        Err(cause) => Err(geom_brep::WalkStop {
            miss: BranchMiss::Undecided(cause.erased()),
            astride: stop.astride,
        }),
    }
}

/// The singular-set turn's rows at its reach ([`turn_at_reach`]): a
/// branch and the mark are different turns.
const SINGULAR_TURN: geom_brep::ReachRows<PcurveJointRead, geom_brep::EverySign> =
    geom_brep::ReachRows {
        name: PcurveJointRead::SingularTurn,
        straddle: PcurveJointRead::SingularTurnStraddle,
        acts: geom_brep::EverySign,
    };

/// Why the singular-set rule decided no turn ([`singular_turn`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SingularMiss {
    /// Two distinct edges leave the singular point along one direction,
    /// and the rest of their loop does not say the face wraps the point:
    /// an overlap or a cusp, a sector of no decided width.
    EdgesCoincide,
    /// The two edges leave the point on different sheets of the chart
    /// that no element joins: a cone's two nappes. The face crosses the
    /// point, and no one side of it is the face's.
    TwoNappes,
    /// An edge of the joint does not leave a cone's apex past the band,
    /// so the nappe it lies on is not read.
    NoNappe,
    /// The two edges reach a spindle sheet's apex from either side of it
    /// in `v`: on a horn, one at the cusp's copy `v = −π` and the other at
    /// `v = π`. The face crosses the cusp from one side to the other, and
    /// no one side of it is the face's.
    CuspCrossed,
    /// An edge of the joint reaches a spindle sheet's apex at a `v` that
    /// decides zero: the sheet's apexes lie on its centre's plane, so
    /// which side of the apex the face lies on is not read.
    CuspUnsided,
    /// An edge of the joint has no certified curve, so the faces' extent
    /// along it, the lever the angle at the point is metered at, is not
    /// read.
    NoLever,
    /// The joint runs round the corner of two collapsed sides of a spline
    /// net, one of them along a channel the net closes: it turns about the
    /// point along both, and the turn is read along one ([`singular_turn`]).
    ClosedSide,
}

impl SingularMiss {
    /// What to do about it.
    #[must_use]
    pub fn recourse(self) -> &'static str {
        match self {
            Self::EdgesCoincide => {
                "Recourse: open the face's corner at that point, so its two edges leave it \
                 along different directions, or merge the two edges into one"
            }
            Self::TwoNappes => {
                "Recourse: divide the face at that point, so each piece lies on one nappe"
            }
            Self::NoNappe => {
                "Recourse: lengthen that edge past the tolerance, or merge its two ends"
            }
            Self::CuspCrossed => {
                "Recourse: divide the face at that point, so each piece reaches it from one side"
            }
            Self::CuspUnsided => {
                "Recourse: describe the sheet so its apexes stand clear of its centre's plane by \
                 more than the tolerance"
            }
            Self::NoLever => {
                "Recourse: describe that edge's curve before the face's boundary is minted"
            }
            Self::ClosedSide => {
                "Recourse: describe the surface by a net whose sides at that point are not both \
                 collapsed, or open the net along the channel it closes in"
            }
        }
    }
}

impl core::fmt::Display for SingularMiss {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(match self {
            Self::EdgesCoincide => {
                "its two edges leave the point along one direction (an overlap or a cusp)"
            }
            Self::TwoNappes => "its two edges leave the point on different nappes",
            Self::NoNappe => "one of its edges does not leave the apex past the tolerance",
            Self::CuspCrossed => "its two edges reach the sheet's apex from either side of it",
            Self::CuspUnsided => {
                "one of its edges reaches the sheet's apex at a latitude that reads neither side \
                 of it"
            }
            Self::NoLever => {
                "one of its edges has no certified curve, and its angle at the point has no \
                 lever"
            }
            Self::ClosedSide => {
                "two collapsed sides of a spline net closed along one of them meet at the point, \
                 and the kernel reads no turn along both"
            }
        })
    }
}

/// One image [`walk_cycle`] placed: the image with its carrier
/// interval, and the element of the joint into it — `None` only for the
/// first item of an open run, which joins nothing.
type Pinned<T, I> = (I, T, T, Option<JointElement>);

/// Why [`decide_joint`] decided no element.
#[derive(Debug)]
pub(crate) enum PinMiss {
    /// The image meets the predecessor's exit on no lift: its gap sits
    /// on a mark, or a spline chart's gap is definite.
    Discontinuity,
    /// A spline chart's gap is not shown closed where an image the joint joins is
    /// a fit ([`Pcurve::Fitted`]), and within what the fits' checks
    /// bounded ([`spline_gap_closes`]): another fit its check
    /// admits could close it, so the gap is the drawn fits' and not shown
    /// the model's (DL5.2). The lane's frontier. A gap past that allowance
    /// is [`PinMiss::Discontinuity`].
    FitGap,
    /// A decision escalated, and what it passes on.
    Escalated(Indeterminate, UndecidedPcurve),
    /// The joint is on a spline net closed in `v` whose whole `v` sweep
    /// moves a point within the band (`PcurveJointRead::VStretch` undecided,
    /// [`net_reach`]), or whose `u` sweep does on a net closed in `u`
    /// (`PcurveJointRead::PoleJoint` undecided): that channel's periods are
    /// not decided, and the joint refuses under that name rather than
    /// writing an element.
    NetStretchUndecided(Indeterminate),
    /// The joint is on the chart's singular set and its turn on the
    /// face's side is decided by nothing ([`singular_turn`]).
    Singular(SingularMiss),
}

/// Why [`walk_cycle`] refused, with the index of the item it refused
/// at where there is one.
pub(crate) enum WalkFail<E> {
    /// The caller's item producer refused (a derivation that refused,
    /// or a half with no carrier).
    Item(E),
    /// No element joins item `index` to the item before it.
    Miss {
        /// The cycle position of the item.
        index: usize,
        /// Why.
        miss: PinMiss,
    },
    /// The loop does not close: its elements compose to a winding no
    /// loop has ([`Winding::closes`]).
    NotClosed,
}

/// **The one-branch walk, stated under `Decide`.** Walks `len` items in
/// cycle order, asking `item` for each in turn (so an item's refusal
/// is reported in cycle order, before any later item is read), decides
/// the element of each joint between consecutive images
/// ([`decide_joint`]) that `kept` does not hand it, and — when `closes`
/// — the closure joint into the first item and the loop's winding
/// ([`Winding::closes`]), kept elements among it; an open run of a loop
/// ([`walk_runs`]) has no closure. Returns each item's image with its
/// interval and the element into it.
///
/// Every joint is decided between two IMAGES, each a function of its
/// edge and the chart, so no element depends on where the walk starts:
/// the closure joint is decided exactly as every other, and the winding
/// is read off conjugation invariants.
///
/// This is the whole of the minting walk except the derivation, and
/// none of it needs the fitted lane: its callers — [`walk_loop`] and
/// [`walk_runs`], the pass's, and [`site_rows`], the Euler operators'
/// — hand it their own derivation through `item`. The pass keeps no
/// joint; the site mint keeps the element of every joint its door
/// leaves as found, between two images that stand.
///
/// [`site_rows`]: super::site_rows
#[allow(clippy::too_many_arguments)]
pub(super) fn walk_cycle<T: Decide, I: WalkImage<T>, E>(
    chart: DescribedChart<'_, T>,
    sense: geom_brep::FaceSense,
    len: usize,
    mut item: impl FnMut(usize) -> Result<WalkItem<T, I>, E>,
    kept: impl Fn(usize) -> Option<JointElement>,
    reach: &dyn Fn(usize) -> Option<TurnReach<T>>,
    band: Band,
    closes: bool,
) -> Result<Vec<Pinned<T, I>>, WalkFail<E>> {
    /// One placed item's traversal: its entry and exit parameters, its
    /// direction, its edge and its entry vertex.
    struct Traversed<T: Real> {
        entry: T,
        exit: T,
        plus: bool,
        edge: WalkEdge,
        vertex: geom_core::Point3<T>,
    }
    // The chart's own periods (`ChartPeriods::of`): in `u`, `τ` on an
    // analytic azimuth chart, the knot-domain length on a NURBS chart
    // closed in u, and NO shift at all on a chart that does not wrap;
    // in `v`, likewise for the second channel.
    let periods = ChartPeriods::of(chart.surface(), band);
    // The joint from the placed item `before` into `image`, traversed
    // as `this`, with the rest of the loop where it is known.
    let joint = |before: (&I, &Traversed<T>, usize),
                 image: &I,
                 this: &Traversed<T>,
                 index: usize,
                 rest: Option<Winding>| {
        let (arrived, prev, arrived_index) = before;
        let arrived_reach = || reach(arrived_index);
        let leaving_reach = || reach(index);
        decide_joint(
            chart,
            image.pcurve(),
            this.entry,
            Arrived::of(arrived.pcurve(), prev.exit),
            this.vertex,
            periods,
            band,
            JointSides::of_halves(
                sense,
                JointHalf {
                    carrier: arrived.carrier(),
                    entry: prev.entry,
                    exit: prev.exit,
                    plus: prev.plus,
                    edge: prev.edge,
                    reach: &arrived_reach,
                },
                JointHalf {
                    carrier: image.carrier(),
                    entry: this.entry,
                    exit: this.exit,
                    plus: this.plus,
                    edge: this.edge,
                    reach: &leaving_reach,
                },
                rest,
            ),
        )
    };
    let mut ends: Vec<Traversed<T>> = Vec::with_capacity(len);
    let mut out: Vec<Pinned<T, I>> = Vec::with_capacity(len);
    // The one joint of a closed loop where two distinct edges leave a
    // singular point along one direction: its decision reads the rest
    // of the loop ([`JointSides::rest`]), so it is asked again once
    // every other joint is decided.
    let mut slit: Option<usize> = None;
    for index in 0..len {
        let WalkItem {
            image,
            t0,
            t1,
            plus,
            vertex,
            edge,
        } = item(index).map_err(WalkFail::Item)?;
        let (entry, exit) = entry_exit(plus, t0, t1);
        let this = Traversed {
            entry,
            exit,
            plus,
            edge,
            vertex,
        };
        let element = match (out.last().zip(ends.last()), kept(index)) {
            (None, _) => None,
            (Some(_), Some(element)) => Some(element),
            (Some((placed, prev)), None) => {
                match joint((&placed.0, prev, index - 1), &image, &this, index, None) {
                    Ok(element) => Some(element),
                    Err(PinMiss::Singular(SingularMiss::EdgesCoincide))
                        if closes && slit.is_none() =>
                    {
                        slit = Some(index);
                        None
                    }
                    Err(miss) => return Err(WalkFail::Miss { index, miss }),
                }
            }
        };
        ends.push(this);
        out.push((image, t0, t1, element));
    }
    if closes && let (Some(placed), Some(prev)) = (out.last(), ends.last()) {
        // The closure joint: the first image's entry carried onto the
        // last image's exit, decided exactly as every other joint.
        let closure = match kept(0) {
            Some(element) => Some(element),
            None => match joint((&placed.0, prev, len - 1), &out[0].0, &ends[0], 0, None) {
                Ok(element) => Some(element),
                Err(PinMiss::Singular(SingularMiss::EdgesCoincide)) if slit.is_none() => {
                    slit = Some(0);
                    None
                }
                Err(miss) => return Err(WalkFail::Miss { index: 0, miss }),
            },
        };
        out[0].3 = closure;
        if let Some(index) = slit {
            // The other joints, in cycle order from the one after it.
            let rest = Winding::of(
                (1..len)
                    .map(|k| (index + k) % len)
                    .filter_map(|other| out[other].3),
            );
            let before = (index + len - 1) % len;
            let element = joint(
                (&out[before].0, &ends[before], before),
                &out[index].0,
                &ends[index],
                index,
                Some(rest),
            )
            .map_err(|miss| WalkFail::Miss { index, miss })?;
            out[index].3 = Some(element);
        }
        if !Winding::of(out.iter().filter_map(|pinned| pinned.3)).closes() {
            return Err(WalkFail::NotClosed);
        }
    }
    Ok(out)
}

/// The rows [`certify_walked`] certified, in walk order: each image's
/// certified row, with the element of the joint into it where the walk
/// decided one.
pub(super) type Certified<T, K> = Vec<(K, PcurveCache<T>, Option<JointElement>)>;

/// A fitted-grade certifier for an image whose door is the fitted one
/// ([`geom_brep::CertifyingDoor`], [`certify_walked`]).
type FittedDoor<'a, T, K> = &'a dyn Fn(&Walked<T, K>) -> Result<PcurveCache<T>, PcurveCertifyError>;

/// **Pass 2 of the minting walk, for one face**: every image the walk
/// derived certified against its carrier and chart, in walk order. The
/// one home of that pass, shared by `mint_face` (the minting pass)
/// and [`site_rows`] (the Euler operators' site mint), so the rows the
/// two write for one walk are one set of bits. A row's certificate
/// reads that row alone; the loop's facts (its branches and winding)
/// are the walk's ([`walk_cycle`]).
///
/// An image whose derivation's lane choice already read its
/// certificate ([`ChartImage::Certified`]) keeps that certificate and
/// is not certified again. Every other image goes to the door its kind
/// names ([`Pcurve::certifying_door`]): the `Decide`-scalar door,
/// [`PcurveCache::certify`], or `fitted` — the fitted door, which only
/// the pass holds. Without it an image only the fitted door certifies
/// ([`Pcurve::needs_fitted_door`]: a fitted or general one, a projected
/// net's) is refused unread, and a projected circle's or line's is read
/// at the closed-form door.
///
/// # Errors
///
/// Every half-edge whose certification refused, with its refusal, in
/// walk order.
///
/// [`site_rows`]: super::site_rows
pub(super) fn certify_walked<T: Decide, K: Copy>(
    walked: Vec<Walked<T, K>>,
    surface: &Surface<T>,
    band: Band,
    fitted: Option<FittedDoor<'_, T, K>>,
) -> Result<Certified<T, K>, Vec<(K, PcurveCertifyError)>> {
    let mut rows = Vec::with_capacity(walked.len());
    let mut refused = Vec::new();
    for w in walked {
        let w = match w.into_certified() {
            Ok(row) => {
                rows.push(row);
                continue;
            }
            Err(w) => *w,
        };
        let (t0, t1) = w.window();
        let cache = match (w.pcurve().certifying_door(), fitted) {
            (CertifyingDoor::Fitted | CertifyingDoor::Either, Some(fitted)) => fitted(&w),
            (_, None) if w.pcurve().needs_fitted_door() => {
                Err(PcurveCertifyError::FittedLaneUnsupported { scalar: T::NAME })
            }
            _ => PcurveCache::certify(w.pcurve().clone(), t0, t1, &w.carrier, surface, band),
        };
        // An image the walk derived, or a fit whoever holds it: a lane
        // choice's refusal of its own image is the lane's gap. A stated
        // one keeps its term (`ChartImage::refused`).
        match cache {
            Ok(cache) => rows.push((w.key, cache, w.element)),
            Err(error) => refused.push((w.key, w.image.refused(error, &w.carrier, surface))),
        }
    }
    if refused.is_empty() {
        Ok(rows)
    } else {
        Err(refused)
    }
}

/// The one-branch walk of a single loop (module docs). Appends the
/// branch-pinned chart curves to `out`.
///
/// The derivation is the one step that forks by chart: a SPLINE chart
/// derives from the edge's description (`nurbs_iso_derive`, the
/// fitted lane's), every analytic chart from the carrier's closed form
/// ([`chart_pcurve_over`]). Everything after the derivation — the branch
/// pin, the continuity margins, the closure — is [`walk_cycle`], which
/// is stated under `Decide`. An empty loop bounds nothing to chart and
/// appends nothing.
///
/// # Panics
///
/// [`loop_rows`]': `lp` is a loop of `face`'s record.
///
/// [`chart_pcurve_over`]: geom_brep::chart_pcurve_over
#[track_caller]
pub(crate) fn walk_loop<T: AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    lp: LoopKey,
    chart: DescribedChart<'_, T>,
    band: Band,
    out: &mut Vec<Walked<T>>,
) -> Result<(), PcurveMintError> {
    let cycle = loop_rows(body, lp);
    walk_halves(body, face, &cycle, chart, band, true, out)
}

/// **`halves` walked in `chart`**, consecutive members of one loop of
/// `face` in loop order: the whole cycle where `closes`, and otherwise
/// an open run of it, which decides no joint into its first member and
/// checks no closure. Each half's image is derived on the chart's
/// principal branch and every joint between two of them decided
/// ([`walk_cycle`]), at `band`, on the face's side (its stored sense).
/// The walked rows join `out`, uncertified.
///
/// # Errors
///
/// A derivation's refusal, or a joint's: as [`mint_pcurves`] reports
/// them, by half-edge.
///
/// # Panics
///
/// Where `face` or a member does not resolve.
///
/// [`mint_pcurves`]: super::mint_pcurves
#[track_caller]
pub(crate) fn walk_halves<T: AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    halves: &[HalfEdgeKey],
    chart: DescribedChart<'_, T>,
    band: Band,
    closes: bool,
    out: &mut Vec<Walked<T>>,
) -> Result<(), PcurveMintError> {
    let surface = chart.surface();
    let sense = proven(&body.faces, face, EntityId::Face).sense;
    let item = |i: usize| -> Result<WalkItem<T, DerivedRow<T>>, PcurveMintError> {
        let he = halves[i];
        let row = derive_image(body, he, surface, band)?;
        Ok(walk_item(
            row,
            is_plus(body, he),
            entry_vertex(body, he),
            stored_edge(body, he),
        ))
    };
    let wedges = crate::wedge_reach::WedgeReach::unlifted(body, band);
    let reach = |i: usize| stored_reach(&wedges, body, halves[i]);
    let walked = walk_cycle(
        chart,
        sense,
        halves.len(),
        item,
        |_| None,
        &reach,
        band,
        closes,
    )
    .map_err(|fail| match fail {
        WalkFail::Item(e) => e,
        WalkFail::Miss { index, miss } => joint_refusal(halves[index], miss),
        WalkFail::NotClosed => PcurveMintError::LoopNotClosed { face },
    })?;
    out.extend(
        halves
            .iter()
            .zip(walked)
            .map(|(&key, (row, .., element))| Walked::pinned(key, row, element)),
    );
    Ok(())
}

/// The refusal of the joint into `half_edge` that decided no element.
pub(super) fn joint_refusal(half_edge: HalfEdgeKey, miss: PinMiss) -> PcurveMintError {
    match miss {
        PinMiss::Discontinuity => PcurveMintError::LoopDiscontinuity { half_edge },
        PinMiss::FitGap => PcurveMintError::FitGap { half_edge },
        PinMiss::Escalated(cause, asks) => PcurveMintError::Escalated {
            half_edge,
            cause,
            asks,
        },
        PinMiss::NetStretchUndecided(cause) => {
            PcurveMintError::NetStretchUndecided { half_edge, cause }
        }
        PinMiss::Singular(miss) => PcurveMintError::SingularTurn { half_edge, miss },
    }
}

/// **The runs of covered edges in a loop the walk could not close**:
/// the loop read as the mint reads it, minus the edges it cannot image.
/// Each half-edge's image is derived ([`derive_image`]), and every
/// maximal run of consecutive derived images — cyclically, so a run may
/// cross the loop's start — is walked as an open chain ([`walk_cycle`]
/// without the closure), its joints pinned and checked exactly as the
/// loop's own walk would. The pinned images join `out` for
/// certification; a derivation's refusal or a joint's joins
/// `refused`.
pub(super) fn walk_runs<T: AtRestPolicy>(
    body: &Body<T>,
    chart: DescribedChart<'_, T>,
    sense: geom_brep::FaceSense,
    cycle: &[HalfEdgeKey],
    band: Band,
    out: &mut Vec<Walked<T>>,
    refused: &mut Vec<PcurveMintError>,
) {
    let surface = chart.surface();
    type Derived<T> = (HalfEdgeKey, WalkItem<T, DerivedRow<T>>);
    let mut items: Vec<Option<Derived<T>>> = cycle
        .iter()
        .map(|&he| {
            let derived = derive_image(body, he, surface, band).map(|row| {
                (
                    he,
                    walk_item(
                        row,
                        is_plus(body, he),
                        entry_vertex(body, he),
                        stored_edge(body, he),
                    ),
                )
            });
            derived.map_err(|e| refused.push(e)).ok()
        })
        .collect();
    let n = items.len();
    let start = items
        .iter()
        .position(Option::is_none)
        .map_or(0, |gap| (gap + 1) % n.max(1));
    let mut runs: Vec<Vec<Derived<T>>> = Vec::new();
    let mut run: Vec<Derived<T>> = Vec::new();
    for k in 0..n {
        match items[(start + k) % n].take() {
            Some(item) => run.push(item),
            None => runs.push(core::mem::take(&mut run)),
        }
    }
    runs.push(run);
    for run in runs.into_iter().filter(|run| !run.is_empty()) {
        let (keys, mut walk_items): (Vec<_>, Vec<_>) =
            run.into_iter().map(|(he, item)| (he, Some(item))).unzip();
        let item = |j: usize| -> Result<WalkItem<T, DerivedRow<T>>, core::convert::Infallible> {
            Ok(walk_items[j]
                .take()
                .unwrap_or_else(|| unreachable!("walk_cycle reads each item of a run once")))
        };
        let wedges = crate::wedge_reach::WedgeReach::unlifted(body, band);
        let reach = |i: usize| stored_reach(&wedges, body, keys[i]);
        match walk_cycle(
            chart,
            sense,
            keys.len(),
            item,
            |_| None,
            &reach,
            band,
            false,
        ) {
            Ok(pinned) => out.extend(
                keys.iter()
                    .zip(pinned)
                    .map(|(&key, (row, .., element))| Walked::pinned(key, row, element)),
            ),
            Err(WalkFail::Miss { index, miss }) => refused.push(joint_refusal(keys[index], miss)),
            Err(WalkFail::Item(never)) => match never {},
            Err(WalkFail::NotClosed) => unreachable!("an open run checks no closure"),
        }
    }
}

/// Where a joint's vertex sits against the chart's **singular set**:
/// the points where the first channel stops naming a point, so the
/// images either side of a joint there meet at no azimuth and the
/// element is the turn on the face's side ([`singular_turn`]). Read by
/// [`singular_at`].
#[derive(Clone, Copy, Debug)]
pub(super) enum Singular {
    /// Definitely off the set, or the chart has none.
    Off,
    /// On this singular point of an analytic chart.
    On(AnalyticPoint),
    /// On these collapsed sides of a spline net, in
    /// [`geom_brep::ssi::boundary::SIDES`] order: two sides meet at a
    /// corner, and both may be the vertex's one point. Which one a joint
    /// walks is read off its chart ends ([`side_walked`]).
    Sides([bool; 4]),
    /// A spline net whose vertex's incidence on a collapsed side is
    /// undecided at this width.
    SideUndecided(Indeterminate),
    /// A spline chart whose whole `u` knot domain moves a point under
    /// the band: every `u` lift names the same point.
    Collapsed,
    /// Undecided at this width.
    Undecided(Indeterminate),
}

/// **Which singular point of an analytic chart a vertex is on**, as the
/// point itself says it ([`singular_at`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum AnalyticPoint {
    /// A sphere's pole along its axis.
    North,
    /// A sphere's pole against its axis.
    South,
    /// A cone's apex: which nappe a face is on is read off its edges
    /// ([`apex_nappe`]).
    ConeApex,
    /// An apex of a spindle sheet. On a horn its two apexes are one cusp,
    /// so the point does not say which: a joint reads that off its chart
    /// ends ([`apex_side`]).
    SpindleApexes,
}

/// **Whether a joint's vertex lies on the chart's singular set**,
/// decided as 3-D incidence of the vertex on each singular point of the
/// one home ([`geom_brep::chart_singularity::singular_points`]: a
/// sphere's poles, a cone's apex, a sheet's apexes, a spline net's
/// collapsed sides) by the one reading of that incidence
/// ([`geom_brep::chart_singularity::vertex_at_singular_point`], which
/// places a singular point at a face's vertex at rest too), so the
/// distance decided is polynomial in the vertex and the chart's data,
/// never a chart coordinate read back through a lever: on the set where
/// on one of them, off where off every one, and otherwise the first
/// escalation. A cylinder, a plane and a ring torus have no singular
/// set, and decide nothing.
///
/// A spline chart off every collapsed side keeps the net-level form:
/// the metres its whole `u` knot domain moves a point at most
/// ([`net_reach`]: the domain's length times `sup |S_u|`,
/// [`chart_u_arm`]), under the band, reads as collapsed everywhere. That
/// is a property of the net, not of the vertex, and the chart-space gap
/// that spline joints still state ([`spline_gap_closes`]) is what keeps
/// its joints sound.
pub(super) fn singular_at<T: Decide>(
    chart: DescribedChart<'_, T>,
    vertex: geom_core::Point3<T>,
    band: Band,
) -> Singular {
    use geom_brep::chart_singularity::{Singularity, singular_points, vertex_at_singular_point};
    let mut undecided = None;
    let mut sides = [false; 4];
    for (which, point) in singular_points(chart.surface()) {
        match (which, vertex_at_singular_point(vertex, point, band)) {
            (Singularity::Side(side), Ok(true)) => sides[side_index(side)] = true,
            (_, Ok(true)) => {
                return Singular::On(match which {
                    Singularity::North => AnalyticPoint::North,
                    Singularity::South => AnalyticPoint::South,
                    Singularity::Apex => AnalyticPoint::ConeApex,
                    Singularity::SheetApexUp | Singularity::SheetApexDown => {
                        AnalyticPoint::SpindleApexes
                    }
                    Singularity::Side(_) => unreachable!("matched by the arm above"),
                });
            }
            (_, Ok(false)) => {}
            (_, Err(cause)) => {
                undecided.get_or_insert(cause);
            }
        }
    }
    let Some(payload) = chart.surface().spline_chart() else {
        return undecided.map_or(Singular::Off, Singular::Undecided);
    };
    if sides.contains(&true) {
        return Singular::Sides(sides);
    }
    if let Some(cause) = undecided {
        return Singular::SideUndecided(cause);
    }
    match decide(
        PcurveJointRead::PoleJoint,
        net_reach(chart.surface(), payload, NetChannel::U),
        band,
    ) {
        Ok(Sign::Zero) => Singular::Collapsed,
        Ok(Sign::Positive | Sign::Negative) => Singular::Off,
        Err(cause) => Singular::Undecided(cause.erased()),
    }
}

/// A side's place in [`geom_brep::ssi::boundary::SIDES`].
fn side_index(side: geom_brep::ChartSide) -> usize {
    geom_brep::ssi::boundary::SIDES
        .iter()
        .position(|&s| s == side)
        .unwrap_or_else(|| unreachable!("SIDES lists every side"))
}

/// Which collapsed sides a joint walks, read off its two chart ends.
#[derive(Clone, Copy, Debug)]
enum SideWalk {
    /// Both ends on this one side: the boundary runs along it.
    Along(geom_brep::ChartSide),
    /// The arriving end on one side and the leaving end on the other of
    /// two sides meeting at a corner, both the vertex's one point: the
    /// boundary runs along the first to the corner and on along the
    /// second.
    Corner(geom_brep::ChartSide, geom_brep::ChartSide),
    /// Neither: an end off every side the vertex is on, so the joint is
    /// an ordinary one and its chart gap decides.
    Off,
}

/// **Which of the vertex's collapsed sides (`on`) the joint from `prev`
/// to `entry` walks**: an end lies on a side where its coordinate in the
/// side's held channel decides zero from the side's value, metred by the
/// chart's sup stretch in that channel as the joint's own gap is
/// ([`spline_gap_closes`]). Only the ends tell the sides apart: the
/// vertex is on each of them.
///
/// # Errors
///
/// [`PinMiss::Escalated`] where an end's place on a side is undecided.
fn side_walked<T: Decide>(
    chart: DescribedChart<'_, T>,
    on: [bool; 4],
    prev: geom_core::Point2<T>,
    entry: geom_core::Point2<T>,
    band: Band,
) -> Result<SideWalk, PinMiss> {
    let (Some(net), Some((sup_u, sup_v))) = (
        chart.surface().spline_chart(),
        geom_brep::chart_stretch_ends(chart.surface()),
    ) else {
        return Ok(SideWalk::Off);
    };
    let held = |side: geom_brep::ChartSide, p: geom_core::Point2<T>| {
        let (domain, at, arm) = match side.fixed {
            ChartAxis::U => (net.knot_values_u().domain(), p.x, sup_u),
            ChartAxis::V => (net.knot_values_v().domain(), p.y, sup_v),
        };
        let value = match side.end {
            geom_brep::ChartEnd::Low => domain.0,
            geom_brep::ChartEnd::High => domain.1,
        };
        match decide(
            PcurveJointRead::SideEnd,
            Margin::metered_sup_between(at - value, arm),
            band,
        ) {
            Ok(sign) => Ok(sign == Sign::Zero),
            Err(cause) => Err(PinMiss::Escalated(cause.erased(), UndecidedPcurve::Side)),
        }
    };
    let sides: Vec<geom_brep::ChartSide> = geom_brep::ssi::boundary::SIDES
        .into_iter()
        .zip(on)
        .filter_map(|(side, on)| on.then_some(side))
        .collect();
    let mut arriving = Vec::new();
    let mut leaving = Vec::new();
    for &side in &sides {
        if held(side, prev)? {
            arriving.push(side);
        }
        if held(side, entry)? {
            leaving.push(side);
        }
    }
    if let Some(&side) = arriving.iter().find(|s| leaving.contains(s)) {
        return Ok(SideWalk::Along(side));
    }
    Ok(
        match arriving
            .iter()
            .find_map(|&a| leaving.iter().find(|b| b.fixed != a.fixed).map(|&b| (a, b)))
        {
            Some((a, b)) => SideWalk::Corner(a, b),
            None => SideWalk::Off,
        },
    )
}

/// **Which ends of `half_edge`'s edge lie on `surface`'s singular set**,
/// for the image of `carrier` that reads them
/// ([`geom_brep::reads_singular_ends`]: a conic's on a sphere, a
/// spline's on a sphere or a cone): each end's vertex decided on a pole or the apex
/// by [`singular_at`]'s reading,
/// [`geom_brep::chart_singularity::vertex_at_singular_point`], the one the
/// loop walk decides a joint there by. Every other pair decides nothing
/// and states no end. The image is derived wherever the edge's own joints
/// are read, by the mint, the lift and the site mint. An end undecided in
/// the band reads as off it: its image then takes the lane that reads no
/// pole end, and the joint's own reading refuses it.
pub(crate) fn singular_ends<T: Decide>(
    body: &Body<T>,
    half_edge: HalfEdgeKey,
    carrier: &geom::Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> geom_brep::SingularEnds {
    let ends = || super::mint::edge_vertex_points(body, half_edge);
    singular_ends_at(ends, carrier, surface, band)
}

/// [`singular_ends`] of an edge whose vertices' points are `ends`, in its
/// `he_plus` order, read only where the pair reads a stated end: for a
/// door that moves an end before the image is written.
pub(super) fn singular_ends_at<T: Decide>(
    ends: impl FnOnce() -> (geom_core::Point3<T>, geom_core::Point3<T>),
    carrier: &geom::Curve3<T>,
    surface: &Surface<T>,
    band: Band,
) -> geom_brep::SingularEnds {
    if !geom_brep::reads_singular_ends(carrier, surface) {
        return geom_brep::SingularEnds::default();
    }
    let (start, end) = ends();
    geom_brep::SingularEnds {
        start: on_a_pole(carrier, surface, start, band),
        end: on_a_pole(carrier, surface, end, band),
    }
}

/// Whether `point` is decided on one of `carrier`'s chart's singular
/// points (a sphere's poles, a cone's apex), where `carrier`'s image on
/// `surface` reads a stated end ([`geom_brep::reads_singular_ends`]: a
/// conic's on a sphere, a spline's on a sphere or a cone); `false`,
/// deciding nothing, for every other pair. The point is an end's vertex,
/// or for an edge an Euler operator has yet to mint, or a split's new
/// vertex, the carrier's point there: the point the site walk decides
/// that joint at ([`super::site::site_rows`]), so the end and its joint
/// read one point.
pub(crate) fn on_a_pole<T: Decide>(
    carrier: &geom::Curve3<T>,
    surface: &Surface<T>,
    point: geom_core::Point3<T>,
    band: Band,
) -> bool {
    use geom_brep::chart_singularity::{singular_points, vertex_at_singular_point};
    if !geom_brep::reads_singular_ends(carrier, surface) {
        return false;
    }
    singular_points(surface)
        .iter()
        .any(|&(_, p)| matches!(vertex_at_singular_point(point, p, band), Ok(true)))
}

/// Whether `surface`'s chart has a singular point at all, asked of the
/// chart's own list ([`geom_brep::chart_singularity::singular_points`])
/// rather than of a kind roster: a tip off every point of a non-empty
/// set is off it, and one on a chart with none has no set to be on.
pub(crate) fn has_singular_set<T: geom_core::Real>(surface: &Surface<T>) -> bool {
    !geom_brep::chart_singularity::singular_points(surface).is_empty()
}

/// The first channel's lever **at a joint**, read off the joint's
/// vertex: on an azimuth chart, the azimuth's rate at the vertex
/// ([`azimuth_rate_at`]), exact there and so a sup; on
/// a plane or a spline chart, [`chart_u_arm`]'s rate.
pub(crate) fn joint_arm<T: geom_core::SpanLocate>(
    chart: DescribedChart<'_, T>,
    vertex: geom_core::Point3<T>,
) -> SupSpeed<T> {
    azimuth_rate_at(chart, vertex).map_or_else(|| chart_u_arm(chart), SupSpeed::new)
}

/// The rate of an azimuth chart's `u` at a vertex, in metres per radian:
/// the vertex's distance from the chart's axis — cylinder `r`, sphere `r·|cos v|`, spheroid `a·|cos v|`, torus `R + r·cos v`, cone
/// `|r + v·sin α|`, each at
/// the vertex, but computed from the vertex point rather than from a
/// stored latitude — and on an elliptic cylinder, which turns about no
/// axis, the length of the section's semi-diameter conjugate to the one at
/// the vertex. `None` on a plane or a spline chart, which has no azimuth.
fn azimuth_rate_at<T: Real>(
    chart: DescribedChart<'_, T>,
    vertex: geom_core::Point3<T>,
) -> Option<T> {
    let off_axis = |origin: geom_core::Point3<T>, axis: geom_core::UnitVec3<T>| {
        geom::Line { origin, dir: axis }.distance(vertex)
    };
    match *chart.surface() {
        Surface::Cylinder { radius, .. } => Some(radius.get()),
        Surface::EllipticCylinder { .. } => {
            Some(geom_brep::curvature_lever_arm(chart.surface(), vertex).length())
        }
        Surface::Sphere { frame, .. }
        | Surface::Spheroid { frame, .. }
        | Surface::Torus { frame, .. }
        | Surface::Spindle { frame, .. } => {
            let (center, axis) = (frame.origin(), frame.axis_unit());
            Some(off_axis(center, axis))
        }
        Surface::Cone(cone) => Some(off_axis(cone.held_point(), cone.axis_unit())),
        Surface::Plane { .. } | Surface::Nurbs(_) | Surface::Approx(_) => None,
    }
}

/// How [`decide_joint`] reads a joint's first channel: the chart × the
/// vertex's [`Singular`] reading, as one value.
#[derive(Clone, Copy, Debug)]
enum AzimuthRule {
    /// No azimuth integer: the chart has no period, or it is a spline
    /// chart whose `u` knot domain moves a point under the band
    /// ([`Singular::Collapsed`]), where every `u` lift names the same
    /// point and the joint's chart-space gap decides
    /// ([`spline_gap_closes`]).
    Aperiodic,
    /// The vertex is decided ON this singular point of an analytic
    /// chart: the element is the turn on the face's side
    /// ([`singular_turn`]).
    OnSingularSet(AnalyticPoint),
    /// The joint walks a spline net's collapsed sides ([`side_walked`]):
    /// each side is the one point, so the channel along it is free and
    /// the element is an ordinary one, any channel not freed deciding its
    /// gap ([`spline_gap_closes`]). `free` is `[u, v]`.
    OnCollapsedSides { free: [bool; 2] },
    /// The joint walks this one collapsed side of a spline net, and the net
    /// closes the channel along it (a NURBS cone's apex, a revolved cap's
    /// pole): that channel's periods are the turn on the face's side
    /// ([`singular_turn`]), and the other channel decides its gap.
    OnClosedSide(geom_brep::ChartSide),
    /// A spline chart whose net-level `u` gate (on a net closed in `u`),
    /// or the vertex's incidence on a collapsed side, is UNDECIDED: the
    /// joint refuses ([`PinMiss::NetStretchUndecided`]), as its `v`
    /// gate's does.
    SplineUndecided(Indeterminate),
    /// The integer by the marks, and where they miss, an orbit point
    /// whose gap is decided within ε at the vertex's lever
    /// ([`lever_periods`]): a vertex decided off the singular set can
    /// still have a band-sized lever (near a narrow cone's apex, where
    /// the incidence reads `|p − apex|` and the lever is that times
    /// `sin α`). Where neither closes, the marks' own miss, so a gap on
    /// a mark is a decided discontinuity, except that the read's
    /// escalation answers where one of its offsets is in band.
    Marks,
    /// The same read as [`AzimuthRule::Marks`], with one difference: a
    /// miss is the incidence's escalation, never the marks' own. The
    /// vertex may be ON the set, where the whole latitude is one point,
    /// so no miss there is a decided discontinuity or a decided reach. The
    /// two differ in that error alone, and its readers read it: a
    /// discontinuity refuses as decided ([`turn_element`]'s `Err(None)`,
    /// [`PcurveMintError::LoopDiscontinuity`]), an escalation as
    /// undecided.
    ///
    /// [`PcurveMintError::LoopDiscontinuity`]: super::PcurveMintError::LoopDiscontinuity
    /// [`turn_element`]: super::turn_element
    MarksNearPole(Indeterminate),
}

impl AzimuthRule {
    /// The rule for a joint `singular` reads, where it walks no
    /// collapsed side ([`decide_joint`] reads those first).
    fn of(periodic: bool, singular: Singular, spline: bool) -> Self {
        match (periodic, singular) {
            (_, Singular::SideUndecided(cause)) => Self::SplineUndecided(cause),
            (true, Singular::Undecided(cause)) if spline => Self::SplineUndecided(cause),
            (false, _) | (true, Singular::Collapsed) => Self::Aperiodic,
            (true, Singular::On(which)) => Self::OnSingularSet(which),
            // A joint at a collapsed side's point that walks no side is an
            // ordinary one, its marks reading its integer.
            (true, Singular::Off | Singular::Sides(_)) => Self::Marks,
            (true, Singular::Undecided(cause)) => Self::MarksNearPole(cause),
        }
    }
}

/// **The turn at a joint on the singular set, on the face's side**: the
/// element's first-channel periods and its twin bit, which together put
/// the leaving image's entry the face's turn past the arriving image's
/// exit.
///
/// At a singular point the whole latitude is the one point, so the two
/// images' ends there are apart in the chart by the angle between the
/// edges, and the element is read off the two EDGES: the
/// angle about the chart's axis from the arriving edge's tangent at the
/// point to the leaving edge's, swept on the face's side.
///
/// **The directions are the carriers'.** Each edge's direction is read
/// off its certified curve where it leaves the vertex. An image's first
/// coordinate at the point is that direction's azimuth or half a turn
/// off it ([`half_turn_off`]): half a turn off
/// on a sheet whose points lie against their azimuth (a cone's negative
/// nappe), and on a sphere where the image runs on the chart's twin
/// sheet, past the pole. Two edges that differ in it are joined through
/// the twin where the chart has one, so the leaving image is read on
/// the sheet the arriving one is on; where it has none they lie on
/// different nappes ([`SingularMiss::TwoNappes`]).
///
/// **The face's side.** Walking a loop with its face on the left of the
/// chart normal turned by `sense`, the azimuth ADVANCES along a singular
/// latitude the face lies above in `v` (a sphere's south pole, a cone's
/// apex under its positive nappe, a sheet's lower apex), so the entry is
/// the one branch in `(exit, exit + τ)`, and RETURNS along one it lies
/// below (`(exit − τ, exit)`); the opposite sense swaps the two.
///
/// The interval is open, and its ends are where the two edges leave the
/// point along one direction. That is structure, never a number:
/// - the walk leaves along the edge it arrived on (`mates`), so the
///   face wraps the point: one whole turn, a literal at every scalar;
/// - two distinct edges: [`geom_brep::Period::decide`] of `gap ± τ/2`,
///   its marks at whole periods, levered at the faces' extent
///   ([`JointSides::lever`]); one in band escalates;
/// - **a slit**: a mark decided Zero is two distinct edges leaving along
///   one direction, a turn of none or of a whole one, which no value at
///   the joint tells apart. The rest of the loop does
///   ([`JointSides::rest`]): where its other joints wind the chart once
///   against the face's own whole turn, the face wraps the point, the
///   two edges are a slit in it, and the turn is the whole one, so the
///   chain closes on its start as the face's boundary through the
///   point. So a slit's element depends on its loop's winding, and on
///   nothing else beyond its two edges and the face's sense. Anywhere
///   else the sector has no decided width
///   ([`SingularMiss::EdgesCoincide`]).
///
/// Which side of the point the face lies on is [`face_above`]'s.
///
/// **A spline net's collapsed side, along a channel the net closes**, is read
/// the same way ([`TurnsAt::Side`]). The boundary runs along the side from the
/// one image's end to the other's, with the face on its left, so the side's
/// place in the chart says which way it runs, and the images' own ends say how
/// far: the edges' directions in space are not asked, since a net runs
/// about its point at no fixed rate. What sets a mark's band is the share of
/// the period between the two ends, as an angle, at the same reach. A net has
/// no twin sheet, and its element's twin bit is `false`.
fn singular_turn<T: Decide>(
    chart: DescribedChart<'_, T>,
    at: TurnsAt<T>,
    image: &Pcurve<T>,
    entry_t: T,
    prev: geom_core::Point2<T>,
    sides: JointSides<'_, T>,
    band: Band,
) -> Result<(i32, bool), PinMiss> {
    let entry = image.eval(entry_t);
    // The step of a face on the loop's left: it advances along a
    // latitude it lies above, and `v` runs back along a side it lies past
    // in `u`.
    let forward = match at {
        TurnsAt::Point(which) => face_above(chart, which, prev, entry, sides, band)?,
        TurnsAt::Side(side, _) => {
            (side.end == geom_brep::ChartEnd::Low) == (side.fixed == ChartAxis::V)
        }
    };
    let left = if forward { 1 } else { -1 };
    let step = geom_brep::PolygonOrientation::of_face(sides.sense).to_interior(left);
    if sides.mates {
        return Ok((step, false));
    }
    let Some(nearer) = sides.lever() else {
        return Err(PinMiss::Singular(SingularMiss::NoLever));
    };
    let (gap, twin) = match at {
        TurnsAt::Point(_) => {
            // The sheet claims a definite side (its Zero refuses), a gate that
            // passes only a definite sign, so it reads the bound from below
            // ([`geom_brep::gate_at_reach`]).
            let twin = half_turn_off(chart, sides.arrived, prev.x, nearer.below(), band)?
                != half_turn_off(chart, sides.leaving, entry.x, nearer.below(), band)?;
            let entry = if twin {
                let Some(sheet) = sphere_twin(chart.surface(), image) else {
                    return Err(PinMiss::Singular(SingularMiss::TwoNappes));
                };
                sheet.eval(entry_t)
            } else {
                entry
            };
            (prev.x - entry.x, twin)
        }
        TurnsAt::Side(side, period) => {
            let gap = match side.fixed.other() {
                ChartAxis::U => prev.x - entry.x,
                ChartAxis::V => prev.y - entry.y,
            };
            (gap / period.length() * T::tau(), false)
        }
    };
    let half = T::tau() * T::from_f64(0.5);
    let shifted = if step > 0 { gap + half } else { gap - half };
    match turn_at_reach(shifted, &nearer, band) {
        Ok(k) => Ok((k, twin)),
        Err(stop) => match stop.miss {
            BranchMiss::Undecided(cause) => Err(PinMiss::Escalated(cause, UndecidedPcurve::Side)),
            BranchMiss::OnMark(_) => {
                let (u, v) = match at {
                    TurnsAt::Side(side, _) if side.fixed == ChartAxis::U => (0, -step),
                    TurnsAt::Side(..) | TurnsAt::Point(_) => (-step, 0),
                };
                let wraps = Deck { u, v, twin: false };
                match sides.rest {
                    Some(rest) if !twin && rest.deck == wraps => Ok((step, false)),
                    _ => Err(PinMiss::Singular(SingularMiss::EdgesCoincide)),
                }
            }
        },
    }
}

/// Where a joint turns about a point ([`singular_turn`]).
#[derive(Clone, Copy, Debug)]
enum TurnsAt<T: Real> {
    /// At this singular point of an analytic chart, about its axis.
    Point(AnalyticPoint),
    /// Along this collapsed side of a spline net, whose channel along it the
    /// net closes by this period.
    Side(geom_brep::ChartSide, Period<T>),
}

/// **Whether the face lies above the joint's singular point in `v`**:
/// a sphere's south pole, a cone's apex under the nappe the face is on,
/// a spindle sheet's apex against its axis. A pole says it by itself.
/// A cone's apex and a sheet's apex do not: each side is read twice,
/// once off the arriving half and once off the leaving one, and the two
/// must agree, or the face crosses the point from one side to the other
/// and no one side of it is the face's.
/// - A cone's apex: the nappe each edge leaves on ([`apex_nappe`]); two
///   refuse [`SingularMiss::TwoNappes`].
/// - A spindle sheet's apex: the copy of `v` each chart end holds there
///   ([`apex_side`]), `prev` the arriving image's exit and `entry` the
///   leaving image's entry. On a horn the two apexes are one cusp, so
///   only the face's own ends tell; elsewhere they agree with the point.
///   Two refuse [`SingularMiss::CuspCrossed`].
fn face_above<T: Decide>(
    chart: DescribedChart<'_, T>,
    which: AnalyticPoint,
    prev: geom_core::Point2<T>,
    entry: geom_core::Point2<T>,
    sides: JointSides<'_, T>,
    band: Band,
) -> Result<bool, PinMiss> {
    let agree = |arrived: bool, leaving: bool, crossed: SingularMiss| {
        if arrived == leaving {
            Ok(arrived)
        } else {
            Err(PinMiss::Singular(crossed))
        }
    };
    match which {
        AnalyticPoint::South => Ok(true),
        AnalyticPoint::North => Ok(false),
        AnalyticPoint::ConeApex => agree(
            apex_nappe(chart, sides.arrived, band)?,
            apex_nappe(chart, sides.leaving, band)?,
            SingularMiss::TwoNappes,
        ),
        AnalyticPoint::SpindleApexes => agree(
            apex_side(chart, prev, band)?,
            apex_side(chart, entry, band)?,
            SingularMiss::CuspCrossed,
        ),
    }
}

/// **Whether a chart end at a spindle sheet's apex lies above it in
/// `v`**: the end is at the apex against the sheet's axis, `v = −v*`,
/// the copy its `v` names
/// ([`geom_brep::chart_singularity::sheet_apex_copy`]).
///
/// # Errors
///
/// [`SingularMiss::CuspUnsided`] where the end's `v` decides zero, and
/// [`PinMiss::Escalated`] where it is in band: a sheet whose apexes lie
/// within the band of its centre's plane.
fn apex_side<T: Decide>(
    chart: DescribedChart<'_, T>,
    end: geom_core::Point2<T>,
    band: Band,
) -> Result<bool, PinMiss> {
    match geom_brep::chart_singularity::sheet_apex_copy(end.y, v_meter(chart), band) {
        Ok(Some(geom_core::NonzeroSign::Positive)) => Ok(false),
        Ok(Some(geom_core::NonzeroSign::Negative)) => Ok(true),
        Ok(None) => Err(PinMiss::Singular(SingularMiss::CuspUnsided)),
        Err(cause) => Err(PinMiss::Escalated(cause, UndecidedPcurve::Side)),
    }
}

/// **Whether an image's first coordinate at a singular point is half a
/// turn off its edge's direction there**: `u`, the image's azimuth at
/// the point, against the direction `edge`'s carrier leaves the point
/// along, read about the chart's axis (`PcurveJointRead::SingularSheet`). The two
/// agree or oppose, so the reading is the side of a half turn, levered
/// as the turn is.
///
/// The direction is the carrier's chord from the point to an eighth of
/// the edge's span along. On a line it is the tangent; on a circle it
/// is within a sixteenth of the turn the edge sweeps of it, far inside
/// the quarter turn either side that the reading has; and it stands at
/// a cusp, where the tangent itself lies along the axis and has no
/// direction about it (a spindle's horn).
fn half_turn_off<T: Decide>(
    chart: DescribedChart<'_, T>,
    edge: EdgeEnd<'_, T>,
    u: T,
    lever: geom_core::Lever<T>,
    band: Band,
) -> Result<bool, PinMiss> {
    let Ok(inverse) = geom::ChartInverse::of(chart.surface()) else {
        unreachable!("a chart with a singular set has an azimuth frame")
    };
    let frame = inverse.frame();
    // The chord from the point to the carrier an eighth of the span
    // along, less its part along the axis.
    let near = edge.at + (edge.far - edge.at) * T::from_f64(0.125);
    let chord = edge.carrier.eval(near) - edge.carrier.eval(edge.at);
    let across = chord - frame.axis() * chord.dot(frame.axis());
    let (sin, cos) = u.sin_cos();
    let along = frame.u_ref() * cos + frame.v_ref() * sin;
    match decide(
        PcurveJointRead::SingularSheet,
        Margin::levered(across.dot(along) / across.norm(), lever),
        band,
    ) {
        Ok(Sign::Positive) => Ok(false),
        Ok(Sign::Negative) => Ok(true),
        Ok(Sign::Zero) => Err(PinMiss::Singular(SingularMiss::NoLever)),
        Err(cause) => Err(PinMiss::Escalated(cause.erased(), UndecidedPcurve::Side)),
    }
}

/// **Which nappe of a cone an edge leaves its apex on**: `true` for
/// the positive one (`v > 0`, along the axis), read as the side of the
/// apex's normal plane the edge lies on (`PcurveJointRead::SingularNappe`), at
/// its far end or the middle of its span, whichever stands farther off
/// that plane. A point of the cone at distance `ρ` from the axis stands
/// `ρ / tan α` off it, so the reading is zero only for an edge that
/// does not leave the apex.
fn apex_nappe<T: Decide>(
    chart: DescribedChart<'_, T>,
    edge: EdgeEnd<'_, T>,
    band: Band,
) -> Result<bool, PinMiss> {
    let Some(cone) = chart.surface().cone() else {
        unreachable!("only a cone's chart has an apex of two nappes")
    };
    let axis = cone.apex_frame().axis_line();
    let far = axis.height(edge.carrier.eval(edge.far));
    let mid = axis.height(edge.carrier.mid_point(edge.at, edge.far));
    let height = (mid.abs() - far.abs()).select_le_zero(far, mid);
    match decide(PcurveJointRead::SingularNappe, Margin::of(height), band) {
        Ok(Sign::Positive) => Ok(true),
        Ok(Sign::Negative) => Ok(false),
        Ok(Sign::Zero) => Err(PinMiss::Singular(SingularMiss::NoNappe)),
        Err(cause) => Err(PinMiss::Escalated(cause.erased(), UndecidedPcurve::Side)),
    }
}

/// **What arrives at a joint**: the predecessor's exit point in the
/// chart, and whether a fit placed it. Built from the arriving image
/// ([`Arrived::of`]), the one place a joint learns its predecessor is a
/// fit, or from a point no image placed (`Arrived::point`, a test's).
#[derive(Clone, Copy, Debug)]
pub(super) struct Arrived<T: Real> {
    exit: geom_core::Point2<T>,
    fit: bool,
}

impl<T: Decide> Arrived<T> {
    /// The exit of `image` at its parameter `t`, a fit's where `image` is
    /// one ([`Pcurve::Fitted`]).
    pub(super) fn of(image: &Pcurve<T>, t: T) -> Self {
        let fit = matches!(image, Pcurve::Fitted(_));
        #[cfg(test)]
        let fit = fit && !crate::fit_mutants::arrived_fit_dropped();
        Self {
            exit: image.eval(t),
            fit,
        }
    }

    /// A point a caller states, which no fit placed: a row's own
    /// predecessor point.
    #[cfg(test)]
    pub(super) fn point(exit: geom_core::Point2<T>) -> Self {
        Self { exit, fit: false }
    }
}

/// **The ONE decision of one joint**: the element ([`JointElement`])
/// that carries `image`'s entry (at `entry_t`) onto `prev`, the exit of
/// the image before it, at the joint's vertex `vertex`. Two chart
/// points with one 3-D image differ by a deck element of the chart: a
/// whole number of periods per periodic channel and, on a sphere,
/// possibly the involution `(u, v) ↦ (u + π, π − v)` ([`sphere_twin`]).
/// This decides which, as integers ([`geom_brep::Period::decide`]),
/// the azimuth's marks metered at the vertex's own lever
/// ([`joint_arm`]).
///
/// Both points are images' — a function of their edges and the chart —
/// and the vertex is the joint's, so the element is too, and a joint
/// reads the same from every walk of its loop.
///
/// **The margin of each decision.** On a cylinder, cone or torus the
/// orbit of a chart point steps a whole period in azimuth, so the
/// integer has half a period of room either side. On a sphere the orbit
/// steps half a period: the image and its twin sit at `kτ` and
/// `π + kτ` in azimuth. So the azimuth is decided once, as a whole
/// number `m` of HALF periods (marks at `±π/2`), and `m` names both the
/// sheet (`m` odd: the twin) and the period (`⌊m/2⌋`). Each orbit point
/// then has a quarter period of room, `(π/2)·d` in metres at the
/// vertex's distance `d` from the axis: half the separation of the two
/// nearest orbit points in the chart metric.
///
/// The integer counts the orbit's steps, so on a sphere it counts half
/// periods. The marks are read outward from zero with no cap, however
/// many steps out the gap lies ([`geom_brep::Period::decide`]).
///
/// **What that room buys, and where it is not enough.** Where it exceeds
/// the joint bound below (the chart ends `≤ 4ε` apart in metres), the
/// decided integer is the joint's true deck element. It does not exceed
/// it everywhere [`singular_at`] reads `Off`: `Off` only puts the vertex
/// `K·ε` from a pole, so near a pole at a small `K` the lever `d` is
/// about `K·ε`, and near a narrow cone's apex it is `p·sin α` at slant
/// `p`, small even at `K = 10`. There a mark may decide an orbit point
/// other than the true one, but only one equally near the joint: every
/// orbit point is a lift of the SAME 3-D point, and two that are both
/// within the joint bound are within it of each other, so the lift
/// stays continuous in metres to that bound. Where a mark misses there
/// (the gap on it, or in its band), the orbit point the gap meets within
/// ε at the vertex's lever is taken ([`lever_periods`]): at a sub-band
/// lever every mark reads Zero, and a continuous joint whose gap is
/// within ε of an offset the read tries decides a lift of its own
/// point. Where an offset the read tries is in band, the chart points
/// it would join may be one point, and the joint escalates; a gap on a
/// mark refuses only where the read decides its own nearest orbit
/// points off ([`lever_periods`]).
/// No branch is ever decided that names a different point. What such a
/// pick can move is the loop's winding by one orbit step, so a reader of
/// the winding as a region checks each joint's room first:
/// [`loop_windings`] refuses a joint whose room is not past the joint
/// bound ([`joint_has_room`]).
///
/// **The joint's 3-D coincidence is not decided again here**, and needs
/// no chart margin: it follows from two certified bounds. Each row's
/// envelope bounds `|S(P(t)) − C(t)| ≤ ε` over its whole span (check 4,
/// `geom_brep::PcurveCache`), and the edge certificate pins each
/// carrier's ends to its vertices within ε (`geom_brep::CertifyRead::EndpointStart` /
/// `_end`), so the two chart ends of a joint map within `4ε` of each
/// other. On the lift decided here (the image or its twin, `|Δu| ≤ π`),
/// `sin(x/2) ≥ x/π` turns that into `r·|Δu| ≤ 2π·ε` and `|Δv| ≤ 4ε` on
/// a cylinder of radius `r`; the sphere, cone and torus give the same
/// shape with the vertex's own lever away from their singular set. That
/// is a bound the joint's room is read against ([`joint_has_room`]),
/// not a decision.
///
/// **The first channel's rule** is [`AzimuthRule`]'s. On the singular
/// set the whole latitude is one point, so the two images' ends are
/// apart in the chart by the angle between their edges: the element is
/// the turn on the face's side ([`singular_turn`]), read off `sides`,
/// its twin bit set where the two images run on different sheets of a
/// sphere's chart. Two distinct edges leaving the point along one
/// direction are the one case that reads past the joint: their element
/// depends on the winding of the rest of their loop
/// ([`JointSides::rest`]). Where the incidence is UNDECIDED on an analytic chart the
/// integer is decided as at any other joint, which is sound either way
/// (a deck transformation moves no point), with the same near-pole read
/// where its marks miss ([`lever_periods`]), and any miss left
/// escalates with the incidence's cause. A spline chart has no
/// injectivity lemma (a net can fold, so a 3-D coincidence does not
/// name the sheet), and each of its joints states its chart-space gap
/// as well ([`spline_gap_closes`]); a net whose `u` gate is undecided
/// refuses, as one whose `v` gate is.
///
/// **Which writers decide, and which compose or copy.** The writers that
/// decide a joint call this and nothing else: the minting walk (the
/// closure joint read as every other), the site mint's new and missing
/// joints ([`site_rows`]), a split's joint between its children
/// ([`split_cache`]), a kill's turn across a closed carrier
/// ([`turn_element`]), and tier 3 ([`validate_pcurves`]). The rest write
/// elements by algebra or copy, as R's design has them: a kill's bridged
/// joint is the composition of the elements either side
/// ([`JointElement::then`]), a reversed loop's is the inverse
/// ([`JointElement::inverse`], `Body::revert`), a null edge's is the
/// identity (a point), and the site mint's kept elements, a split's
/// carried rows and the boolean graft copy elements between images that
/// stand unchanged on a face whose sense stands. Each is the element
/// this decision gives the same geometry, where its integer has room:
/// the composed path and the bridged joint carry the same image onto
/// the same point, and on the singular set a killed strut splits the
/// face's sector into the two turns summed. A door that moves a loop to
/// a face of the opposite sense on a chart with a singular set treats
/// the loop's rows as rows about another chart, and its band door
/// decides them again (`Body::sides_agree`). And tier 3
/// re-decides every stored element here, so a written element this
/// decision does not give reads as a [`PcurveMintError::LoopDiscontinuity`]
/// at rest — loud, never silent. Where the room is short (a pole at a
/// small `K`, a narrow cone's apex), a composition may name another lift
/// of the same point than a fresh decision does; that too is loud at
/// rest (`work/topo/a-kill-bridging-joints-that-straddle-the-pole-lever-band-writes-a-reset-the-pass-decides-a-shift`).
///
/// **Every element records a decision.** A joint that decides none
/// refuses: [`PinMiss::Singular`] on the singular set, and
/// [`PinMiss::NetStretchUndecided`] on a net whose gate in either
/// channel is undecided.
///
/// [`PcurveMintError::LoopDiscontinuity`]: super::PcurveMintError::LoopDiscontinuity
/// [`loop_windings`]: super::loop_windings
/// [`site_rows`]: super::site_rows
/// [`split_cache`]: super::split_cache
/// [`turn_element`]: super::turn_element
/// [`validate_pcurves`]: super::validate_pcurves
#[allow(clippy::too_many_arguments)]
pub(super) fn decide_joint<T: Decide>(
    chart: DescribedChart<'_, T>,
    image: &Pcurve<T>,
    entry_t: T,
    arrived: Arrived<T>,
    vertex: geom_core::Point3<T>,
    periods: ChartPeriods<T>,
    band: Band,
    sides: JointSides<'_, T>,
) -> Result<JointElement, PinMiss> {
    let prev = arrived.exit;
    let surface = chart.surface();
    let u_period = periods.u();
    let spline = surface.spline_chart().is_some();
    let singular = singular_at(chart, vertex, band);
    let ordinary = AzimuthRule::of(u_period.is_some(), singular, spline);
    // The element is made here, from the deck the rule decides: the one
    // place a deck becomes an element (`lift_agreement_rows`' census).
    let by = |rule| {
        Ok(JointElement(decide_joint_by(
            chart, image, entry_t, arrived, vertex, periods, band, sides, rule,
        )?))
    };
    let Singular::Sides(on) = singular else {
        return by(ordinary);
    };
    // The sides the joint walks free their channels, and one along a
    // channel the net closes is the joint's turn about the point.
    let walked = match side_walked(chart, on, prev, image.eval(entry_t), band)? {
        SideWalk::Along(a) => [Some(a), None],
        SideWalk::Corner(a, b) => [Some(a), Some(b)],
        SideWalk::Off => [None, None],
    };
    let closed = |side: geom_brep::ChartSide| match side.fixed.other() {
        ChartAxis::U => u_period.is_some(),
        ChartAxis::V => periods.v.is_some(),
    };
    let mut free = [false; 2];
    for side in walked.into_iter().flatten() {
        free[usize::from(side.fixed.other() == ChartAxis::V)] = true;
    }
    match walked {
        [None, _] => return by(ordinary),
        [Some(side), None] if closed(side) => return by(AzimuthRule::OnClosedSide(side)),
        _ => {}
    }
    if walked.into_iter().flatten().any(closed) {
        return Err(PinMiss::Singular(SingularMiss::ClosedSide));
    }
    by(AzimuthRule::OnCollapsedSides { free })
}

/// [`decide_joint`] under the rule its reading of the vertex chose: the
/// deck, which [`decide_joint`] makes the element.
#[allow(clippy::too_many_arguments)]
fn decide_joint_by<T: Decide>(
    chart: DescribedChart<'_, T>,
    image: &Pcurve<T>,
    entry_t: T,
    arrived: Arrived<T>,
    vertex: geom_core::Point3<T>,
    periods: ChartPeriods<T>,
    band: Band,
    sides: JointSides<'_, T>,
    rule: AzimuthRule,
) -> Result<Deck, PinMiss> {
    let Arrived {
        exit: prev,
        fit: arrived_fit,
    } = arrived;
    let surface = chart.surface();
    let u_period = periods.u();
    let spline = surface.spline_chart().is_some();
    let arm = joint_arm(chart, vertex);
    let twin = sphere_twin(surface, image);
    let orbit = Orbit::of(surface, image);
    let gap = prev.x - image.eval(entry_t).x;
    // The turn about a collapsed side's point along `axis`, where the joint
    // walks one along that channel, closed by `period`.
    let side_turn = |axis: ChartAxis, period: Period<T>| match rule {
        AzimuthRule::OnClosedSide(side) if side.fixed.other() == axis => {
            let at = TurnsAt::Side(side, period);
            Some(singular_turn(chart, at, image, entry_t, prev, sides, band).map(|(k, _)| k))
        }
        _ => None,
    };
    let marks = |p: Period<T>| lever_periods(PcurveJointRead::Branch, arm, gap, p, orbit, band);
    let m = match (rule, u_period) {
        (AzimuthRule::Marks, Some(p)) => marks(p).map_err(PinMiss::from)?,
        (AzimuthRule::MarksNearPole(cause), Some(p)) => {
            marks(p).map_err(|_| PinMiss::Escalated(cause, UndecidedPcurve::Side))?
        }
        // The turn's periods, and its twin bit as an odd step.
        (AzimuthRule::OnSingularSet(which), _) => {
            let at = TurnsAt::Point(which);
            let (periods, twin) = singular_turn(chart, at, image, entry_t, prev, sides, band)?;
            periods * orbit.steps() + i32::from(twin)
        }
        (AzimuthRule::SplineUndecided(cause), _) => {
            return Err(PinMiss::NetStretchUndecided(cause));
        }
        (AzimuthRule::OnClosedSide(_), Some(p)) => match side_turn(ChartAxis::U, p) {
            Some(turn) => turn?,
            None => marks(p).map_err(PinMiss::from)?,
        },
        // A held `u` on a net closed in `u` keeps its marks.
        (AzimuthRule::OnCollapsedSides { free: [false, _] }, Some(p)) => {
            marks(p).map_err(PinMiss::from)?
        }
        _ => 0,
    };
    // An odd step of a two-step orbit lands on the twin; the whole
    // periods are the steps over the orbit's count.
    let (is_twin, ku) = (
        m.rem_euclid(orbit.steps()) == 1,
        m.div_euclid(orbit.steps()),
    );
    let sheet = match twin {
        Some(t) if is_twin => t,
        _ => image.clone(),
    };
    // The second channel's periods, on the chosen sheet, in the period
    // the chart owns for it (C4): `τ` metered by the polar radius where
    // `v` is an angle, the knot length metred by the net's `sup |S_v|`
    // ([`v_meter`]) on a net closed in `v`. A shift of the first channel
    // moves no second-channel value.
    let gap_v = prev.y - sheet.eval(entry_t).y;
    let kv = match periods.v {
        // A mark decides the sign of `gap − mark`, which any positive
        // rate keeps, so the rate's direction only sizes the band about
        // the mark: the exact polar radius serves as both members, and
        // the net's sup as the escape side.
        Some(VPeriod::Angle { period, polar }) => period
            .decide(
                PcurveJointRead::Branch,
                gap_v,
                |g| Margin::metered_sup(g, polar),
                band,
            )
            .map_err(|stop| PinMiss::from(stop.miss))?,
        // A net's `v` periods are read by the marks only where its `v`
        // knot domain moves a point past the band ([`net_reach`]), as its
        // `u` periods are ([`singular_at`]). Decided under it, no `v`
        // displacement on the chart reaches ε, every lift names the same
        // point, and the joint is an ordinary one with `kv = 0`, its
        // chart-space gap deciding ([`spline_gap_closes`]). Undecided, the
        // joint refuses ([`PinMiss::NetStretchUndecided`]): a degenerate
        // net, one whose whole `v` sweep is within the band's sliver.
        Some(VPeriod::Net(period)) if let Some(turn) = side_turn(ChartAxis::V, period) => turn?,
        Some(VPeriod::Net(period)) => {
            let Some(payload) = surface.spline_chart() else {
                unreachable!("a net's period is a spline chart's")
            };
            match decide(
                PcurveJointRead::VStretch,
                net_reach(surface, payload, NetChannel::V),
                band,
            ) {
                Ok(Sign::Positive) => period
                    .decide(
                        PcurveJointRead::Branch,
                        gap_v,
                        |g| Margin::metered_sup(g, v_meter(chart)),
                        band,
                    )
                    .map_err(|stop| PinMiss::from(stop.miss))?,
                Ok(Sign::Zero | Sign::Negative) => 0,
                Err(cause) => return Err(PinMiss::NetStretchUndecided(cause.erased())),
            }
        }
        None => 0,
    };
    // A spline chart has no angular channel, so its lift is the sheet
    // moved by the periods of each channel it closes in, and the
    // joint's chart-space gap is read on that lift.
    if spline {
        // A fit is read beside its deck element (DL5.3: nothing maps it);
        // every other image is moved (`LiftedImage::shifted`).
        let lifted = geom_brep::LiftedImage::shifted(
            &sheet,
            u_period.map(|p| (ku, p)),
            periods.v().map(|p| (kv, p)),
        );
        let entry = lifted.eval(entry_t);
        // Each point read beside a fit rounds its sum once: the entry's
        // here, the predecessor's exit where a fit arrived.
        let rounding = lifted.sum_rounding(entry)
            + if arrived_fit {
                geom_brep::LiftedImage::beside_rounding(prev)
            } else {
                T::zero()
            };
        let free = match rule {
            AzimuthRule::OnCollapsedSides { free } => free,
            AzimuthRule::OnClosedSide(side) => {
                [ChartAxis::U, ChartAxis::V].map(|axis| side.fixed.other() == axis)
            }
            _ => [false; 2],
        };
        let fits = geom_brep::FitAllowance::together([
            arrived_fit.then(|| geom_brep::FitAllowance::of(band)),
            geom_brep::FitAllowance::of_image(image, band),
        ]);
        let Some(net) = surface.spline_chart() else {
            unreachable!("a chart-space gap is a spline chart's")
        };
        let step = JointStep {
            chart,
            net,
            exit: prev,
            entry,
            closed: [u_period.is_some(), periods.v.is_some()],
            free,
        };
        spline_gap_closes(&step, fits.map(|fits| (fits, rounding)), band)?;
    }
    Ok(Deck {
        u: ku,
        v: kv,
        twin: is_twin,
    })
}

/// [`decide_joint`] for a row that states a joint by its two images
/// alone, at sense `true`: the two edges are two lines through the
/// vertex, each leaving it along its image's azimuth there (the
/// principal sheet), or along `x` on a chart with no azimuth frame.
#[cfg(test)]
pub(super) fn decide_plain_joint<T: Decide>(
    chart: DescribedChart<'_, T>,
    image: &Pcurve<T>,
    entry_t: T,
    prev: geom_core::Point2<T>,
    vertex: geom_core::Point3<T>,
    periods: ChartPeriods<T>,
    band: Band,
) -> Result<JointElement, PinMiss> {
    decide_plain_joint_from(
        chart,
        image,
        entry_t,
        Arrived::point(prev),
        vertex,
        periods,
        band,
    )
}

/// [`decide_plain_joint`] with what arrives at the joint as an image
/// states it ([`Arrived`]).
#[cfg(test)]
pub(super) fn decide_plain_joint_from<T: Decide>(
    chart: DescribedChart<'_, T>,
    image: &Pcurve<T>,
    entry_t: T,
    before: Arrived<T>,
    vertex: geom_core::Point3<T>,
    periods: ChartPeriods<T>,
    band: Band,
) -> Result<JointElement, PinMiss> {
    let prev = before.exit;
    let along = |u: T| match geom::ChartInverse::of(chart.surface()) {
        Ok(inverse) => {
            let frame = inverse.frame();
            let (sin, cos) = u.sin_cos();
            frame.u_ref() * cos + frame.v_ref() * sin
        }
        Err(_) => geom_core::Vec3::unit_x(),
    };
    // `u_ref·cos + v_ref·sin` over the chart's orthonormal frame, or `x̂`:
    // unit over the reals.
    let arrived = geom::Curve3::line(vertex, geom_core::UnitVec3::along(along(prev.x)));
    let leaving = geom::Curve3::line(
        vertex,
        geom_core::UnitVec3::along(along(image.eval(entry_t).x)),
    );
    let reach = || {
        Some(TurnReach::exact(geom_core::Lever::curvature_radius(
            T::one(),
        )))
    };
    decide_joint(
        chart,
        image,
        entry_t,
        before,
        vertex,
        periods,
        band,
        JointSides::of_halves(
            geom_brep::FaceSense::ALONG,
            JointHalf {
                carrier: &arrived,
                entry: T::one(),
                exit: T::zero(),
                plus: true,
                edge: WalkEdge::New,
                reach: &reach,
            },
            JointHalf {
                carrier: &leaving,
                entry: T::zero(),
                exit: T::one(),
                plus: true,
                edge: WalkEdge::New,
                reach: &reach,
            },
            None,
        ),
    )
}

/// A half-edge's `(entry, exit)` carrier parameters in its loop's
/// direction, from its row's forward interval `(t0, t1)`: its own order
/// on a plus half, reversed on a minus one.
pub(super) fn entry_exit<T: Copy>(plus: bool, t0: T, t1: T) -> (T, T) {
    if plus { (t0, t1) } else { (t1, t0) }
}

impl From<BranchMiss> for PinMiss {
    fn from(miss: BranchMiss) -> Self {
        match miss {
            BranchMiss::Undecided(cause) => Self::Escalated(cause, UndecidedPcurve::Side),
            BranchMiss::OnMark(_) => Self::Discontinuity,
        }
    }
}

/// **A joint's orbit**: the step its marks count in, and the offsets
/// about the image the near-pole read tries first
/// ([`near_pole_gap_closes`]), in that step; the read then tries the
/// two branches astride the mark the walk stopped on. Both are read off
/// one fact, the steps in a period ([`Orbit::steps`]), so an offset is
/// never read in the other orbit's step.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Orbit {
    /// No twin: whole periods. The image itself, then the image one
    /// period either way round.
    Periods,
    /// A sphere twin half a period over: half periods. The image, the
    /// twin either way round, then the image one period either way
    /// round.
    HalfPeriodsWithTwin,
}

impl Orbit {
    /// The orbit of a joint into `image` on `surface`: half periods
    /// where the image has a sphere twin ([`sphere_twin`]), whole periods
    /// elsewhere. The one fact the walk ([`decide_joint`]) and the room
    /// fence ([`joint_has_room`]) both read.
    pub(crate) fn of<T: Real>(surface: &Surface<T>, image: &Pcurve<T>) -> Self {
        if sphere_twin(surface, image).is_some() {
            Self::HalfPeriodsWithTwin
        } else {
            Self::Periods
        }
    }

    /// The steps in one period: 1, or 2 where the twin sits half a
    /// period over.
    pub(crate) fn steps(self) -> i32 {
        match self {
            Self::Periods => 1,
            Self::HalfPeriodsWithTwin => 2,
        }
    }

    /// The offsets tried, first to last, in [`Orbit::step`]s: the image,
    /// then each step out to one period, either way round.
    pub(crate) fn offsets(self) -> impl Iterator<Item = i32> + Clone {
        core::iter::once(0).chain((1..=self.steps()).flat_map(|m| [m, -m]))
    }

    /// The step of `period` this orbit counts in, as the period its
    /// marks are read in.
    pub(crate) fn step<T: Real>(self, period: Period<T>) -> Period<T> {
        match self.steps() {
            1 => period,
            n => Period::new(period.length() / T::integer(n)),
        }
    }
}

/// What the near-pole read decided of a joint's orbit
/// ([`near_pole_gap_closes`]).
#[derive(Clone, Debug)]
pub(super) enum NearRead {
    /// The gap meets the offset `m` within ε at the vertex's lever.
    Closes(i32),
    /// Every offset tried is decided farther than ε off.
    Off,
    /// No offset closes, and one is in band (its cause): the chart
    /// points it would join may be within ε in metres, so whether the
    /// joint is continuous is undecided.
    InBand(Indeterminate),
}

/// The branch of a joint whose orbit's marks missed at a band-sized
/// lever `arm` ([`lever_periods`]): the vertex sits within the band of
/// a pole or an apex (its incidence undecided), or off a narrow cone's
/// apex by more than the band while its lever `|p − apex|·sin α` is not,
/// so no mark reads definitely. The offsets tried are `orbit`'s
/// ([`Orbit::offsets`]), then the branches `astride` the mark the
/// marks' walk stopped on, in `orbit`'s steps of `period`; the first
/// whose gap, metered at that lever, is decided within ε
/// (`PcurveJointRead::PoleGap`) is taken ([`first_within`]).
/// The two chart points then agree in metres at the vertex, and no
/// branch is asserted that a margin did not see. Every offset tried is
/// a lift of the one point: a whole period is a deck transformation of
/// the chart, and a half step lands on the twin, which names the point
/// once the caller's second-channel count on it decides. Where none
/// closes, [`NearRead::InBand`] with the first in-band offset's cause,
/// else [`NearRead::Off`].
///
/// A vertex ON the axis but off the surface (within the band of a pole)
/// has lever 0, so any gap decides Zero there and the image itself is
/// taken. That is sound in 3-D: every chart end of the joint then lies
/// within a few ε of the pole, where no azimuth names a point; and
/// [`loop_windings`] reports such a joint's loop singular and reads no
/// winding of it.
///
/// [`loop_windings`]: super::loop_windings
pub(super) fn near_pole_gap_closes<T: Decide>(
    arm: SupSpeed<T>,
    gap: T,
    period: Period<T>,
    orbit: Orbit,
    astride: Option<[i32; 2]>,
    band: Band,
) -> NearRead {
    let step = orbit.step(period);
    let bracket = astride
        .into_iter()
        .flatten()
        .filter(|m| !orbit.offsets().any(|o| o == *m));
    let tried = orbit.offsets().chain(bracket);
    match first_within(PcurveJointRead::PoleGap, tried, band, |&m| {
        Margin::metered_sup(gap - step.times(m), arm)
    }) {
        Ok(Some(m)) => NearRead::Closes(m),
        Ok(None) => NearRead::Off,
        Err(cause) => NearRead::InBand(cause),
    }
}

/// **A joint's whole orbit steps by the marks, with the near-pole
/// read**: [`geom_brep::Period::decide`] of `gap` in `orbit`'s
/// steps of `period`, metered at the vertex's lever `arm`. Where a mark
/// misses (undecided, or the gap on it), an orbit point whose gap is
/// decided within ε at that lever is taken ([`near_pole_gap_closes`],
/// trying `orbit`'s offsets in order). A band-sized lever reads every
/// mark as Zero: a vertex near a pole, and a vertex near a narrow
/// cone's apex, whose incidence decides it OFF the apex ([`singular_at`]
/// reads `|p − apex|`) while its lever `|p − apex|·sin α` is under the
/// band. The two chart points then agree in metres at the vertex. A
/// whole-period offset is a lift of the joint's own point; an odd
/// offset of [`Orbit::HalfPeriodsWithTwin`] is a half step onto the
/// twin, which names the joint's point only once the caller's
/// second-channel count on the twin decides ([`decide_joint`]).
///
/// **Where no offset closes, the read's own verdict stands over the
/// marks'.** A mark decides Zero at a band-sized lever because every
/// azimuth there is within the band in metres, so the marks' `OnMark`
/// says only that the gap is half a step off an orbit point, not that
/// the two chart points are apart. Where an offset is in band, they may
/// be one point, and the answer is an escalation.
///
/// **A decided miss stands only where no orbit point is within the
/// band.** Besides the orbit's offsets about the image, the read tries
/// the two branches astride the mark the walk stopped on
/// ([`geom_brep::WalkStop`]). Where the marks miss as `OnMark`, that
/// mark decided Zero, so the gap is within the band's zero of it; where
/// the read then decides both branches astride it off, the gap lies
/// between them (past either, that branch would be within ε), so
/// `π·lever ≥ escalate`, and every other orbit point is at least
/// `3π·lever − ε` off, past the band too, at any `K > 1`.
///
/// At a lever with room nothing moves: the read is asked only where a
/// mark missed, so where the gap is within the band of a mark, and a
/// gap within ε of an orbit point is that near a mark only where half a
/// step at the lever is itself band-sized, whichever orbit point it is.
/// Likewise an offset in band needs the gap within the band of it.
///
/// # Errors
///
/// The marks' [`BranchMiss`] where the read does not close, except
/// that a decided `OnMark` is the read's [`BranchMiss::Undecided`]
/// where an offset is in band. An undecided mark keeps its own cause.
pub(crate) fn lever_periods<N: geom_core::decision::Names, T: Decide>(
    name: N,
    arm: SupSpeed<T>,
    gap: T,
    period: Period<T>,
    orbit: Orbit,
    band: Band,
) -> Result<i32, BranchMiss> {
    // A mark decides the sign of `gap − mark`, which any positive rate
    // keeps; the exact vertex lever serves as both members, the spline
    // chart's sup as the escape side.
    match orbit
        .step(period)
        .decide(name, gap, |g| Margin::metered_sup(g, arm), band)
    {
        Ok(k) => Ok(k),
        Err(WalkStop {
            miss: miss @ (BranchMiss::Undecided(_) | BranchMiss::OnMark(_)),
            astride,
        }) => match near_pole_gap_closes(arm, gap, period, orbit, astride, band) {
            NearRead::Closes(m) => Ok(m),
            NearRead::InBand(cause) => match miss {
                BranchMiss::OnMark(_) => Err(BranchMiss::Undecided(cause)),
                undecided => Err(undecided),
            },
            NearRead::Off => Err(miss),
        },
    }
}

/// **The two branches astride a half-period mark**: where `gap` sits on
/// or near the mark between `j` and `j + 1` periods, `[j, j + 1]`, with
/// `j` decided by the marks of `gap` less half a period, which then sits
/// near `j` periods, half a period from either of its own marks. A caller
/// whose marks missed asks its question on both and keeps an answer only
/// where the two agree.
///
/// # Errors
///
/// [`BranchMiss`] where `j`'s own marks miss.
pub(crate) fn branches_astride_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    gap: T,
    period: Period<T>,
    meter: impl Fn(T) -> Margin<T>,
    band: Band,
) -> Result<[i32; 2], BranchMiss> {
    let j = period
        .decide(name, gap - period.half(), meter, band)
        .map_err(|stop| stop.miss)?;
    Ok([j, j + 1])
}

/// **The straight chart step of a spline chart's joint**, from the
/// predecessor's exit to the entry. The joint meets where the step is
/// short in the model.
///
/// **Its length is held from both sides.** The chart's sup stretch times
/// the gap on a channel bounds that channel's share from above, and can
/// show it within ε, never past it: where the chart is slow beside the
/// joint, or its channels run nearly along each other, a gap past the band
/// there can be a step far within it. The distance between two points of the
/// step, evaluated on the chart, bounds the length from below, as a path is
/// no shorter than its chord. The two are one decision
/// ([`geom_core::k_stats::decide_measured`]).
///
/// A free channel is held at the exit's value: its share is not asked, and
/// its gap does not enter the length measured.
pub(super) struct JointStep<'c, T: Real> {
    pub(super) chart: DescribedChart<'c, T>,
    /// The chart's net.
    pub(super) net: &'c geom::NurbsSurface<T>,
    pub(super) exit: geom_core::Point2<T>,
    pub(super) entry: geom_core::Point2<T>,
    /// The channels (`[u, v]`) that the net closes in.
    pub(super) closed: [bool; 2],
    /// The channels along the collapsed sides that the joint walks
    /// ([`side_walked`]), where every value names the one point.
    pub(super) free: [bool; 2],
}

/// The least share of the whole net's stretch that a step's own box is read
/// at ([`JointStep::near`]). **A loop's step may stand open in the chart by
/// no more than 16 times what the whole chart's stretch allows**, because the
/// chart's readers (the winding, a point's side, the trim, the area) take the
/// loop as closed. It is a choice about the chart's shape, below which the
/// chart is nearer to collapsing there than to being uneven, and pads no
/// rounding. What those readers make of a loop open by the most it lets
/// through is held by `spline_region_rows`.
const LEAST_OF_WHOLE: f64 = 1.0 / 16.0;

impl<T: Decide> JointStep<'_, T> {
    /// The gap on each channel.
    fn gaps(&self) -> [T; 2] {
        [self.entry.x - self.exit.x, self.entry.y - self.exit.y]
    }

    /// A lower bound on the step's length: the greatest distance between
    /// two of its points on one lap of the chart ([`geom_brep::by_lap`]).
    /// The step's ends are points of it like the others, so an exit past a
    /// seam is read past it, and the parts between show a step that comes
    /// back to where it began. Where no two points are on one lap nothing is
    /// measured, and the gap stays open.
    pub(super) fn reach(&self) -> T {
        let from = self.exit;
        #[cfg(test)]
        let from = if super::mint::mutants::joint_exit_held() {
            let (u, v) = (
                self.net.knot_values_u().domain(),
                self.net.knot_values_v().domain(),
            );
            geom_core::Point2::new(from.x.max(u.0).min(u.1), from.y.max(v.0).min(v.1))
        } else {
            from
        };
        let to = geom_core::Point2::new(
            if self.free[0] { from.x } else { self.entry.x },
            if self.free[1] { from.y } else { self.entry.y },
        );
        // The step's ends as they are stated: a sum could carry one a
        // rounding past a seam.
        let path: Vec<_> = (0..=geom_brep::MEASURED_PARTS)
            .map(|k| {
                if k == geom_brep::MEASURED_PARTS {
                    return to;
                }
                let share = T::integer(k) / T::integer(geom_brep::MEASURED_PARTS);
                from + (to - from) * share
            })
            .collect();
        let mut reach = T::zero();
        for points in geom_brep::by_lap(self.net, self.closed, &path) {
            for (i, p) in points.iter().enumerate() {
                for q in &points[i + 1..] {
                    reach = reach.max(p.distance(*q));
                }
            }
        }
        reach
    }

    /// Whether the step is within `band`, each gap less the `rounding` it
    /// may hold, a chart length: `Zero` where every channel's share is
    /// shown so, `Positive` where the step is measured past it.
    ///
    /// **One decision a channel, over two quantities**: from above the
    /// channel's own share of the step, from below the whole step. A share
    /// alone is never measured, and the whole step past the band is a gap
    /// whichever channel makes it. The shares are not summed, so a step
    /// closes where each is within the band. A margin printed can so be less
    /// than the step, where the step is longer than the share.
    ///
    /// **The chart's stretch is read over the whole net first, and over the
    /// step's own box where that leaves the step open** ([`Self::near`]).
    /// Both are upper bounds, and a definite gap is measured without either,
    /// so the second read can only close a step that the first left open:
    /// which is read first changes no answer.
    pub(super) fn decide(
        &self,
        name: PcurveJointRead,
        rounding: T,
        band: Band,
    ) -> Result<Sign, Indeterminate> {
        let Some(whole) = geom_brep::chart_stretch_ends(self.chart.surface()) else {
            unreachable!("a net's step is on a spline chart")
        };
        let read = self.decide_by(name, rounding, band, whole);
        #[cfg(test)]
        if super::mint::mutants::joint_box_unread() {
            return read;
        }
        match read {
            Ok(sign) => Ok(sign),
            Err(open) => match self.near(whole) {
                Some(near) => self.decide_by(name, rounding, band, near),
                None => Err(open),
            },
        }
    }

    /// The chart's stretch over the box that the exit and the entry span,
    /// which holds the way between them, `whole` being the net's.
    ///
    /// **No less than [`LEAST_OF_WHOLE`] of the whole net's on a channel**,
    /// so the gap that closes in the chart is at most so many times the one
    /// that the whole net's stretch closes. Beside a side that has nearly
    /// collapsed the chart has next to no speed, and a step across all of it
    /// is within the band in the model while the loop stands open in the
    /// chart, where its readers walk it: that joint stays undecided.
    ///
    /// A channel the net does not close in is held to the net's side, as an
    /// evaluation past it is. `None`, and the whole net's stretch stands, for
    /// a step past a seam, which runs on more than one lap of the chart, and
    /// where a bound is not read over the net or over the box
    /// ([`geom::NurbsSurface::stretch_sup_over`]).
    fn near(
        &self,
        whole: (geom_core::SupSpeedEnds, geom_core::SupSpeedEnds),
    ) -> Option<(geom_core::SupSpeedEnds, geom_core::SupSpeedEnds)> {
        let side = |axis: usize, (exit, entry): (T, T), (lo, hi): (T, T)| {
            let ends = |x: T| x.structure_ends().map(geom_core::Ends::pair);
            let ((a0, a1), (b0, b1)) = (ends(exit)?, ends(entry)?);
            let ((_, lo), (hi, _)) = (ends(lo)?, ends(hi)?);
            let (from, to) = (a0.min(b0), a1.max(b1));
            if self.closed[axis] && !(lo <= from && to <= hi) {
                return None;
            }
            #[cfg(test)]
            let to = if super::mint::mutants::joint_box_at_its_foot() {
                from
            } else {
                to
            };
            Some((from.clamp(lo, hi), to.clamp(lo, hi)))
        };
        let (exit, entry) = (self.exit, self.entry);
        let u = side(0, (exit.x, entry.x), self.net.knot_values_u().domain())?;
        let v = side(1, (exit.y, entry.y), self.net.knot_values_v().domain())?;
        let (near_u, near_v) = self.net.stretch_sup_over(u, v)?;
        let held = |near: geom_core::SupSpeedEnds, whole: geom_core::SupSpeedEnds| {
            let least = whole.greatest().get() * LEAST_OF_WHOLE;
            least
                .is_finite()
                .then(|| geom_core::SupSpeed::new(near.greatest().get().max(least)).into())
        };
        Some((held(near_u, whole.0)?, held(near_v, whole.1)?))
    }

    /// [`Self::decide`] at one pair of upper bounds on the chart's stretch
    /// along the step.
    fn decide_by(
        &self,
        name: PcurveJointRead,
        rounding: T,
        band: Band,
        (sup_u, sup_v): (geom_core::SupSpeedEnds, geom_core::SupSpeedEnds),
    ) -> Result<Sign, Indeterminate> {
        let mut open = None;
        for (axis, sup) in [sup_u, sup_v].into_iter().enumerate() {
            if self.free[axis] {
                continue;
            }
            let metres = |span: T| Held::read(span) * Held::bound(sup.greatest().get());
            let within = metres((self.gaps()[axis].abs() - rounding).max(T::zero()));
            let decided = geom_core::k_stats::decide_measured(
                name,
                Margin::held(within).upper_bound(),
                || {
                    #[cfg(test)]
                    if super::mint::mutants::joint_step_unmeasured() {
                        return T::zero().without_tangent();
                    }
                    // Both channels' roundings move an end of the step.
                    let moved = [chart_u_arm(self.chart), v_meter(self.chart)]
                        .into_iter()
                        .fold(T::zero(), |moved, sup| moved + sup.to_meters(rounding));
                    (self.reach() - moved).without_tangent()
                },
                band,
            );
            match decided {
                Ok(read) if read.sign == Sign::Zero => {}
                Ok(_) => return Ok(Sign::Positive),
                Err(cause) => {
                    open.get_or_insert(cause.erased());
                }
            }
        }
        open.map_or(Ok(Sign::Zero), Err)
    }
}

/// **A spline chart's joint gap**: the entry and the predecessor's exit
/// agree within ε along the joint's step ([`JointStep`]). A net
/// can fold, so on a spline chart a 3-D coincidence does not name the
/// sheet, and the joint states its chart-space gap ([`decide_joint`]).
///
/// **Where a fit stands on the joint** (`fits`, the allowance of the ones
/// on it, [`geom_brep::FitAllowance::together`], beside the `rounding` of
/// the sums the gap was read at) a gap not shown closed is read again
/// against what the fits' checks bounded (DL5.2): each fit's end is within
/// its envelope of its carrier's, and its check decided that envelope
/// within the stored band's zero threshold. A step shown past that and the
/// band is the body's gap ([`PinMiss::Discontinuity`]); one shown within it
/// is the drawn fits', the lane's frontier ([`PinMiss::FitGap`]).
///
/// The fits' answer stands wherever they give one. Where they give none, the
/// refusal carries the first question left open: the joint's own, or, where
/// that one showed a gap, the fits'.
///
/// # Errors
///
/// [`PinMiss::Discontinuity`] and [`PinMiss::FitGap`] as above,
/// [`PinMiss::Escalated`] for a gap shown neither way.
fn spline_gap_closes<T: Decide>(
    step: &JointStep<'_, T>,
    fits: Option<(geom_brep::FitAllowance, T)>,
    band: Band,
) -> Result<(), PinMiss> {
    let open = |cause| PinMiss::Escalated(cause, UndecidedPcurve::Gap);
    let own = match step.decide(PcurveJointRead::Continuity, T::zero(), band) {
        Ok(Sign::Zero) => return Ok(()),
        Ok(_) => None,
        Err(cause) => Some(cause),
    };
    #[cfg(test)]
    let fits = fits.filter(|_| own.is_none() || !super::mint::mutants::open_gap_skips_the_fits());
    let Some((fits, rounding)) = fits else {
        return Err(own.map_or(PinMiss::Discontinuity, open));
    };
    #[cfg(test)]
    if super::mint::mutants::every_fit_gap_is_fit_gap() {
        return Err(PinMiss::FitGap);
    }
    // The band moved out by the fits' allowance: a gap is the body's only
    // past both, and past the sums' rounding.
    let padded = fits.clearance_band(band);
    Err(
        match step.decide(PcurveJointRead::FitGap, rounding, padded) {
            #[cfg(test)]
            Ok(Sign::Zero) if super::mint::mutants::fit_gap_as_defect() => PinMiss::Discontinuity,
            Ok(Sign::Zero) => PinMiss::FitGap,
            Ok(_) => PinMiss::Discontinuity,
            Err(cause) => open(own.unwrap_or(cause)),
        },
    )
}

/// **Whether a joint's azimuth integer was decided with room** past the
/// joint bound ([`loop_windings`]' room fence). The walk decides the
/// integer against marks half the step to the next orbit point away
/// ([`decide_joint`]): half a period on a cylinder, cone or torus, a
/// quarter on a sphere. A mark can name another orbit point than the
/// joint's own only where the joint's two chart ends lie at least that
/// half step apart in azimuth. Two points of the vertex's parallel,
/// radius `d`, half a step apart are the chord `2·d·sin(step/4)` apart;
/// where that chord exceeds the joint bound `4ε` no such pair exists, and
/// the integer is the joint's own. So the fence decides the chord in the
/// same quantity as the bound: a quarter of it, `d·sin(step/4)/2`, a
/// length (the step is a fixed half or whole period, so the sine is a
/// constant factor, not a turn), must decide definitely past the band's
/// escalation (`PcurveJointRead::JointRoom`), which puts
/// the chord past `4·K·ε > 4ε` at every admitted K. The ends are
/// each within `2ε` of the vertex in 3-D (its row's envelope and the edge
/// certificate's pin), which moves their parallel's radius by as much and
/// the quarter chord, whose factor is at most `1/2`, by at most `ε`: the
/// band is read padded by that `ε`. Anything else refuses — the
/// conservative side. On a sphere that admits `d > 2√2·(K + 1)·ε`; on a
/// cylinder, cone or torus, `d > 2·(K + 1)·ε`, `d` an elliptic cylinder's
/// shorter semi-axis.
///
/// A chart with no period decides no integer. A spline chart is exempt:
/// each of its joints already decided its lifted chart-space gap within
/// the band through the net's sup stretch ([`spline_gap_closes`]), which
/// pins the lift itself rather than the room of its integer.
///
/// [`loop_windings`]: super::loop_windings
pub(super) fn joint_has_room<T: Decide>(
    chart: DescribedChart<'_, T>,
    vertex: geom_core::Point3<T>,
    u_period: Option<Period<T>>,
    orbit: Orbit,
    band: Band,
) -> bool {
    let Some(period) = u_period else {
        return true;
    };
    // A periodic chart with no azimuth is a spline chart, exempt above.
    let distance = match *chart.surface() {
        // Two points of an ellipse a quarter or half turn apart are at
        // least the chord apart that its shorter semi-axis's circle has.
        Surface::EllipticCylinder { section, .. } => section.least(),
        _ => match azimuth_rate_at(chart, vertex) {
            Some(distance) => distance,
            None => return true,
        },
    };
    // The step the walk decided this joint's integer in.
    let step = orbit.step(period).length();
    let quarter_chord = distance * ((step * T::from_f64(0.25)).sin() * T::from_f64(0.5));
    let ends = band
        .padded(band.zero())
        .unwrap_or_else(|e| unreachable!("a band's own ε pads it: {e:?}"));
    matches!(
        decide(PcurveJointRead::JointRoom, Margin::of(quarter_chord), ends),
        Ok(Sign::Positive)
    )
}

#[cfg(test)]
mod azimuth_rate_rows {
    use super::{DescribedChart, azimuth_rate_at};
    use geom_core::{Point3, Tol, Vec3};

    /// **A vertex's azimuth rate is its chart's `|∂S/∂u|` there**: on a
    /// spheroid its parallel's radius, and not its equator's; on an elliptic
    /// cylinder neither semi-axis nor its distance from the axis.
    #[test]
    fn a_vertex_reads_its_charts_azimuth_rate() {
        let frame = geom::Frame::new(Point3::new(1.0, 0.0, 2.0), Vec3::unit_z(), Vec3::unit_x());
        let spheroid: geom::Surface<f64> = geom::Surface::Spheroid {
            frame,
            radii: geom::SpheroidRadii::fixture(2.0, 0.5, Tol::witness()),
        };
        let oval = geom::Surface::EllipticCylinder {
            frame,
            section: geom::SectionAxes::fixture(2.0, 0.2, Tol::witness()),
        };
        for s in [spheroid, oval] {
            for (u, v) in [(0.0, 0.0), (0.6, 0.8), (1.5, -1.4)] {
                let got = azimuth_rate_at(DescribedChart::of(&s), s.eval(u, v));
                let want = s.deriv_u(u, v).norm();
                assert!(
                    got.is_some_and(|d| (d - want).abs() < 1e-14),
                    "{:?} at ({u}, {v}): {got:?}, {want}",
                    s.kind()
                );
            }
        }
    }
}

/// **The turn's reach, between its two edges' reaches**: the rows that
/// hold the turn on the mark to both bounds, and the nearer of two
/// reaches to the nearer of the two bounds from above.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod turn_reach_rows {
    use geom_brep::ReadAbove;
    use geom_core::test_support::fixture_lever;
    use geom_core::{Band, Lever, Tol};

    use super::{BranchMiss, KeptBound, Nearer, TurnReach, turn_at_reach};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn reach(below: f64, above: Option<f64>) -> TurnReach<f64> {
        TurnReach {
            below: fixture_lever(below),
            above: KeptBound::apart(|| above.map(fixture_lever)),
        }
    }

    /// **The nearer of two reaches is bounded from above by the nearer
    /// bound from above**, or by the one there is: the lesser of two
    /// lengths is at most either.
    #[test]
    fn the_nearer_reach_takes_the_nearer_bound_from_above() {
        let nearer = Nearer([reach(1.0, Some(2.0)), reach(3.0, Some(10.0))]);
        assert_eq!(nearer.below().length(), 1.0);
        assert_eq!(nearer.above().map(Lever::length), Some(2.0));
        let one = Nearer([reach(1.0, None), reach(3.0, Some(10.0))]);
        assert_eq!(one.above().map(Lever::length), Some(10.0));
        let none = Nearer([reach(1.0, None), reach(3.0, None)]);
        assert_eq!(none.above().map(Lever::length), None);
    }

    /// **What a bound from above left undecided is on the record of a turn
    /// that uses it**, and of no other: a definite turn is decided at the bound
    /// from below. Red where the bound records as it is read, and where it is
    /// used in silence.
    #[test]
    fn an_open_bound_from_above_stands_on_the_turn_that_uses_it() {
        use geom_core::k_stats::{decide, detached};
        let open = || {
            let gap = f64::midpoint(band().zero(), band().escalate());
            let holds = crate::cover::CoverRead::HoldsPoint;
            decide(holds, geom_core::Margin::of(gap), band()).unwrap_err();
            Some(fixture_lever(2.0))
        };
        for (off, left) in [(1.0, 0), (0.0, 2)] {
            let (_, log) = detached(|| {
                let [a, b] = [1.0, 1.0].map(|below| TurnReach {
                    below: fixture_lever(below),
                    above: KeptBound::apart(open),
                });
                let turn = turn_at_reach(core::f64::consts::PI + off, &Nearer([a, b]), band());
                assert_eq!(turn.is_ok(), off != 0.0, "{off}");
            });
            assert_eq!(log.recorded().escalations.len(), left, "{off}");
        }
    }

    /// **A turn on the mark stands only where the bound from above reads
    /// it on the mark too**: a gap a tenth of ε past half a turn reads
    /// on the mark at a reach of 1, and past it at 1000, a straddle; at 2
    /// it reads on the mark at both bounds.
    #[test]
    fn a_turn_on_the_mark_straddles_where_the_bound_from_above_reads_off_it() {
        let gap = core::f64::consts::PI + Tol::witness().eps() / 10.0;
        let near = Nearer([reach(1.0, Some(2.0)), reach(1.0, Some(2.0))]);
        assert!(
            matches!(
                turn_at_reach(gap, &near, band()),
                Err(geom_brep::WalkStop {
                    miss: BranchMiss::OnMark(_),
                    ..
                })
            ),
            "on the mark at both bounds"
        );
        let far = Nearer([reach(1.0, Some(1e3)), reach(1.0, Some(1e3))]);
        match turn_at_reach(gap, &far, band()) {
            Err(geom_brep::WalkStop {
                miss: BranchMiss::Undecided(cause),
                ..
            }) => assert_eq!(
                cause.predicate,
                crate::pcurves::decision::PcurveJointRead::SingularTurnStraddle.erased()
            ),
            other => panic!("a straddle of the mark, got {other:?}"),
        }
        let unbounded = Nearer([reach(1.0, None), reach(1.0, None)]);
        match turn_at_reach(gap, &unbounded, band()) {
            Err(geom_brep::WalkStop {
                miss: BranchMiss::Undecided(cause),
                ..
            }) => assert_eq!(
                cause.predicate,
                crate::pcurves::decision::PcurveJointRead::SingularTurn.erased()
            ),
            other => panic!("a Zero no bound from above stands behind, got {other:?}"),
        }
    }
}
