//! **The row bundles of topo's funnels**: every bundle of decisions a
//! reader in this crate decides under, held here alone.
//!
//! The ray walk's ([`ParityRows`], [`SegmentRows`]), the pieced arc's
//! ([`ArcRows`]), a loop boundary's ([`BoundaryRows`]), the wedge
//! reading's ([`WedgeNames`]), the point-in-solid ray's ([`RayRows`]) and
//! a conic's ([`ConicRows`]). Each is generic over the family it names,
//! so a reader handed a caller's bundle refuses in that caller's
//! [`geom_core::Escalation`].
//!
//! - **The bundle types live here, their fields private to this
//!   module**, read through their accessors: no code outside this module
//!   builds one field by field.
//! - **Every reader's bundle is a `const` here**, named for its reader.
//!
//! The volume's sign (`props::role_walk`) is decided under one name its
//! caller passes as text, check 7's or point containment's: a plain site,
//! not a bundle.

use crate::census::{CensusRead, LineWedgeRead};
use crate::chart_region::ChartRegionRead;
use crate::contain::ContainRead;
use crate::containment::LoopRead;
use crate::cuts::CutRead;
use crate::ruled_region::RuledRegionRead;
use crate::side_reader::SideAtInfinityRead;
use crate::solid_contain::SolidPointRead;
use crate::sphere_region::SphereRegionRead;
use crate::tied_vertex::TiedVertexRead;
use crate::torus_region::TorusRegionRead;
use crate::validate::AtRestRead;

/// **A loop boundary's conic rows**: the turn row a conic arc's span is
/// read against a period under, and the straddle row an ellipse's span
/// escalation carries where its two readings straddle the band. Read as
/// a [`geom_core::period::TurnRows`] ([`Self::rows`]); minted only here.
/// The two are the attempt's of one question, whether the arc winds past a
/// whole turn, which has a row of its own ([`Self::wound`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct ConicRows<N> {
    turn: geom_core::period::TurnRows<N, N>,
    wound: N,
}

impl<N: geom_core::Decision> ConicRows<N> {
    /// The rows for the span's turn, its straddle and the question the two
    /// answer. Private: a reader names its rows at a const below.
    const fn bounded(turn: N, straddle: N, wound: N) -> Self {
        Self {
            turn: geom_core::period::TurnRows::straddling(turn, straddle),
            wound,
        }
    }
}

impl<N: Copy> ConicRows<N> {
    /// The rows, as the period door reads them.
    #[must_use]
    pub(crate) const fn rows(self) -> geom_core::period::TurnRows<N, N> {
        self.turn
    }

    /// The question's row: whether the arc winds past a whole turn.
    #[must_use]
    pub(crate) const fn wound(self) -> N {
        self.wound
    }
}

/// The four K rows one consumer meters its walk through. Distinct
/// names per consumer are the point: see the module docs.
///
/// **These name literals are the greppable K roster entry for the
/// walk.** A name passed as a parameter is invisible to a grep for a
/// literal at the funnel site, so this type is named explicitly in
/// `K-REPORT.md`'s inventory method. It is one of several such
/// carriers, not the only one — the restated method there enumerates
/// the classes and their measured residue. A new `ParityRows` value is
/// a roster change and belongs in that document.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ParityRows<N> {
    /// A segment's own length — the degeneracy gate. Zero ⇒ the
    /// segment is null scaffolding and the point distance is measured
    /// exactly (the foot division below would poison on it, `w·e/0`);
    /// a certified-short-but-nonzero segment is a genuine sliver and
    /// escalates like any in-band comparison.
    segment: N,
    /// The distance from `q` to a closed segment — perpendicular at
    /// an interior foot, endpoint otherwise. Zero ⇒ on the boundary.
    boundary: N,
    /// A vertex's signed offset from the ray line. Zero ⇒ grazing ⇒
    /// next ray.
    side: N,
    /// A straddling segment's crossing advance along the ray. Zero
    /// would be a crossing at `q` itself, contradicting the boundary
    /// pre-pass ⇒ next ray.
    advance: N,
}

impl<N: Copy> ParityRows<N> {
    /// The `side` row.
    #[must_use]
    pub(crate) const fn side(&self) -> N {
        self.side
    }

    /// The `advance` row.
    #[must_use]
    pub(crate) const fn advance(&self) -> N {
        self.advance
    }

    /// The two rows of a segment's boundary reading.
    pub(crate) const fn segment_rows(&self) -> SegmentRows<N> {
        SegmentRows {
            segment: self.segment,
            boundary: self.boundary,
        }
    }
}

/// The two of a [`ParityRows`] that [`on_segment_margin`](crate::ray_walk::on_segment_margin) reads, for a caller
/// that reads a segment's boundary and casts no ray through it, so
/// mints no `side` or `advance`. A new value is a roster change, as a
/// [`ParityRows`] value is.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SegmentRows<N> {
    /// As [`ParityRows::segment`].
    segment: N,
    /// As [`ParityRows::boundary`].
    boundary: N,
}

impl<N: Copy> SegmentRows<N> {
    /// The `segment` row.
    #[must_use]
    pub(crate) const fn segment(&self) -> N {
        self.segment
    }

    /// The `boundary` row.
    #[must_use]
    pub(crate) const fn boundary(&self) -> N {
        self.boundary
    }
}

/// The rows a caller reads a pieced edge's boundary under — its own,
/// per carrier, so each population stays separable in the telemetry.
#[derive(Clone, Copy)]
pub(crate) struct ArcRows<N> {
    /// The distance from the point to either end of the arc.
    end: N,
    /// A piece's ball's clearance from the point.
    clear: N,
    /// The distance from the point to a point of the arc in the ball.
    on: N,
    /// A piece's ball's radius: within the band's coincidence threshold
    /// the piece is not halved again, unless it may hold a point at the
    /// query. That one is halved while its radius, read a second time as a
    /// multiple ([`crate::pieced_arc`]'s `FINEST`), is past the band.
    leaf: N,
}

impl<N: Copy> ArcRows<N> {
    /// The `end` row.
    #[must_use]
    pub(crate) const fn end(&self) -> N {
        self.end
    }

    /// The `clear` row.
    #[must_use]
    pub(crate) const fn clear(&self) -> N {
        self.clear
    }

    /// The `on` row.
    #[must_use]
    pub(crate) const fn on(&self) -> N {
        self.on
    }

    /// The `leaf` row.
    #[must_use]
    pub(crate) const fn leaf(&self) -> N {
        self.leaf
    }
}

/// The predicate names that one question of a direction against a wedge
/// decides its signs under, so each question's K samples stay its own: a
/// corner's ([`crate::validate::wedge_holds_named`],
/// [`crate::star::corner::corner_holds`]) and a line's
/// (`census::strictly_inside`).
#[derive(Clone, Copy, Debug)]
pub(crate) struct WedgeNames<N> {
    /// Whether the direction leaves the wedge's first bound inward.
    after_leaving: N,
    /// Whether it lies short of the second bound.
    before_arriving: N,
    /// Whether the wedge turns under or over a half turn.
    turn: N,
    /// Whether a wedge of no turn is straight or a cusp.
    straight: N,
    /// Where a sign read at both bounds of its arm straddles the band
    /// ([`geom_brep::decide_at_lever`]). Recorded only where an arm is
    /// known from both sides; a caller whose reaches are all exact names
    /// a row that never records, and says so at its site.
    straddle: N,
    /// A direction's side of a bound it leaves along, one order down
    /// ([`geom_brep::parting`]); recorded only where both carry a bend.
    bend: N,
    /// [`Self::bend`]'s straddle.
    bend_straddle: N,
}

impl<N: Copy> WedgeNames<N> {
    /// The `after_leaving` row.
    #[must_use]
    pub(crate) const fn after_leaving(&self) -> N {
        self.after_leaving
    }

    /// The `before_arriving` row.
    #[must_use]
    pub(crate) const fn before_arriving(&self) -> N {
        self.before_arriving
    }

    /// The `turn` row.
    #[must_use]
    pub(crate) const fn turn(&self) -> N {
        self.turn
    }

    /// The `straight` row.
    #[must_use]
    pub(crate) const fn straight(&self) -> N {
        self.straight
    }

    /// The `straddle` row.
    #[must_use]
    pub(crate) const fn straddle(&self) -> N {
        self.straddle
    }

    /// The `bend` row.
    #[must_use]
    pub(crate) const fn bend(&self) -> N {
        self.bend
    }

    /// The `bend_straddle` row.
    #[must_use]
    pub(crate) const fn bend_straddle(&self) -> N {
        self.bend_straddle
    }
}

/// **The names a ray's planar crossings are decided under**: a schedule
/// ray's ([`SCHEDULE_RAY`]) or a ray aimed at the boundary from beyond
/// it ([`crate::side_reader::AIMED_ROWS`]), so the reader of the side at infinity, which
/// every at-rest gate runs, logs apart from point containment.
#[derive(Clone, Copy)]
pub(crate) struct RayRows<N> {
    advance: N,
    denom: N,
    clearance: N,
    beside: N,
    order: N,
    vertex: N,
    edge: N,
    edge_span: N,
    winding: N,
    represents: N,
    reaches: N,
}

impl<N: Copy> RayRows<N> {
    /// The `advance` row.
    #[must_use]
    pub(crate) const fn advance(&self) -> N {
        self.advance
    }

    /// The `denom` row.
    #[must_use]
    pub(crate) const fn denom(&self) -> N {
        self.denom
    }

    /// The `clearance` row.
    #[must_use]
    pub(crate) const fn clearance(&self) -> N {
        self.clearance
    }

    /// The `beside` row.
    #[must_use]
    pub(crate) const fn beside(&self) -> N {
        self.beside
    }

    /// The `order` row.
    #[must_use]
    pub(crate) const fn order(&self) -> N {
        self.order
    }

    /// The `vertex` row.
    #[must_use]
    pub(crate) const fn vertex(&self) -> N {
        self.vertex
    }

    /// The `edge` row.
    #[must_use]
    pub(crate) const fn edge(&self) -> N {
        self.edge
    }

    /// The `edge_span` row.
    #[must_use]
    pub(crate) const fn edge_span(&self) -> N {
        self.edge_span
    }

    /// The `winding` row.
    #[must_use]
    pub(crate) const fn winding(&self) -> N {
        self.winding
    }

    /// The `represents` row.
    #[must_use]
    pub(crate) const fn represents(&self) -> N {
        self.represents
    }

    /// The `reaches` row.
    #[must_use]
    pub(crate) const fn reaches(&self) -> N {
        self.reaches
    }
}

/// The rows a caller reads a loop's boundary under: a straight edge's
/// ([`ray_walk::on_segment_margin`](crate::ray_walk::on_segment_margin)'s two), a conic edge's, a spiric edge's and
/// a spline edge's.
#[derive(Clone, Copy)]
pub(crate) struct BoundaryRows<N: 'static> {
    /// A straight edge's rows.
    line: &'static ParityRows<N>,
    /// A conic edge's rows.
    conic: ConicRows<N>,
    /// A spiric edge's rows.
    spiric: ArcRows<N>,
    /// A spline edge's rows.
    spline: ArcRows<N>,
}

impl<N: Copy + 'static> BoundaryRows<N> {
    /// The `line` rows, a bundle registered on its own.
    #[must_use]
    pub(crate) const fn line(&self) -> &'static ParityRows<N> {
        self.line
    }

    /// The `conic` rows.
    #[must_use]
    pub(crate) const fn conic(&self) -> ConicRows<N> {
        self.conic
    }

    /// The `spiric` rows.
    #[must_use]
    pub(crate) const fn spiric(&self) -> ArcRows<N> {
        self.spiric
    }

    /// The `spline` rows.
    #[must_use]
    pub(crate) const fn spline(&self) -> ArcRows<N> {
        self.spline
    }
}

// ------------------------------------------------- the ray walk

/// The chart region's polygon walk (`chart_region`): chart-space
/// margins, metered apart from the 3-D loop's, though the walk is one.
pub(crate) const CHART_REGION: ParityRows<ChartRegionRead> = ParityRows {
    segment: ChartRegionRead::Segment,
    boundary: ChartRegionRead::Boundary,
    side: ChartRegionRead::Side,
    advance: ChartRegionRead::Advance,
};

/// The point-in-loop walk (`containment`).
pub(crate) const POINT_IN_LOOP: ParityRows<LoopRead> = ParityRows {
    segment: LoopRead::PolygonSegment,
    boundary: LoopRead::PolygonBoundary,
    side: LoopRead::PolygonSide,
    advance: LoopRead::PolygonAdvance,
};

/// The point-in-arc-loop walk's line edges (`containment`).
pub(crate) const ARC_LOOP: ParityRows<LoopRead> = ParityRows {
    segment: LoopRead::Segment,
    boundary: LoopRead::Boundary,
    side: LoopRead::Side,
    advance: LoopRead::Advance,
};

/// The Boolean's contact pre-pass's line edges (`contain`): it
/// reads `segment` and `boundary` alone, so `side` and `advance` are
/// never minted.
pub(crate) const CONTACT_EDGE: ParityRows<ContainRead> = ParityRows {
    segment: ContainRead::EdgeLength,
    boundary: ContainRead::Edge,
    side: ContainRead::EdgeSide,
    advance: ContainRead::EdgeAdvance,
};

/// A ruled region's line edge (`ruled_region`).
pub(crate) const RULED_REGION_LINE: SegmentRows<RuledRegionRead> = SegmentRows {
    segment: RuledRegionRead::EdgeLength,
    boundary: RuledRegionRead::Edge,
};

// ------------------------------------------------- loop boundaries

/// The point-in-arc-loop walk's boundary rows (`containment`).
pub(crate) const ARC_LOOP_WALK: BoundaryRows<LoopRead> = BoundaryRows {
    line: &ARC_LOOP,
    conic: ConicRows::bounded(
        LoopRead::ConicSpan,
        LoopRead::ConicStraddle,
        LoopRead::ConicWound,
    ),
    spiric: ArcRows {
        end: LoopRead::SpiricEnd,
        clear: LoopRead::SpiricClear,
        on: LoopRead::SpiricOn,
        leaf: LoopRead::SpiricLeaf,
    },
    spline: ArcRows {
        end: LoopRead::SplineEnd,
        clear: LoopRead::SplineClear,
        on: LoopRead::SplineOn,
        leaf: LoopRead::SplineLeaf,
    },
};

/// The Boolean's contact pre-pass's boundary rows (`contain`).
pub(crate) const CONTACT: BoundaryRows<ContainRead> = BoundaryRows {
    line: &CONTACT_EDGE,
    conic: ConicRows::bounded(
        ContainRead::ArcSpan,
        ContainRead::ArcStraddle,
        ContainRead::ArcWound,
    ),
    spiric: ArcRows {
        end: ContainRead::SpiricEnd,
        clear: ContainRead::SpiricClear,
        on: ContainRead::SpiricOn,
        leaf: ContainRead::SpiricLeaf,
    },
    spline: ArcRows {
        end: ContainRead::SplineEnd,
        clear: ContainRead::SplineClear,
        on: ContainRead::SplineOn,
        leaf: ContainRead::SplineLeaf,
    },
};

/// A torus region's oval edge (`torus_region`).
pub(crate) const TORUS_REGION_SPIRIC: ArcRows<TorusRegionRead> = ArcRows {
    end: TorusRegionRead::SpiricEnd,
    clear: TorusRegionRead::SpiricClear,
    on: TorusRegionRead::SpiricOn,
    leaf: TorusRegionRead::SpiricLeaf,
};

/// A torus region's circle edge (`torus_region`).
pub(crate) const TORUS_REGION_CONIC: ConicRows<TorusRegionRead> = ConicRows::bounded(
    TorusRegionRead::ArcSpan,
    TorusRegionRead::ArcStraddle,
    TorusRegionRead::ArcWound,
);

/// A sphere region's boundary reading (`sphere_region`).
pub(crate) const SPHERE_REGION_CONIC: ConicRows<SphereRegionRead> = ConicRows::bounded(
    SphereRegionRead::ArcSpan,
    SphereRegionRead::ArcStraddle,
    SphereRegionRead::ArcWound,
);

/// A sphere region's spline edge (`sphere_region`).
pub(crate) const SPHERE_REGION_SPLINE: ArcRows<SphereRegionRead> = ArcRows {
    end: SphereRegionRead::SplineEnd,
    clear: SphereRegionRead::SplineClear,
    on: SphereRegionRead::SplineOn,
    leaf: SphereRegionRead::SplineLeaf,
};

/// A torus region's spline edge (`torus_region`).
pub(crate) const TORUS_REGION_SPLINE: ArcRows<TorusRegionRead> = ArcRows {
    end: TorusRegionRead::SplineEnd,
    clear: TorusRegionRead::SplineClear,
    on: TorusRegionRead::SplineOn,
    leaf: TorusRegionRead::SplineLeaf,
};

/// A ruled region's spline edge (`ruled_region`).
pub(crate) const RULED_REGION_SPLINE: ArcRows<RuledRegionRead> = ArcRows {
    end: RuledRegionRead::SplineEnd,
    clear: RuledRegionRead::SplineClear,
    on: RuledRegionRead::SplineOn,
    leaf: RuledRegionRead::SplineLeaf,
};

/// A ruled region's conic edge (`ruled_region`).
pub(crate) const RULED_REGION_CONIC: ConicRows<RuledRegionRead> = ConicRows::bounded(
    RuledRegionRead::ArcSpan,
    RuledRegionRead::ArcStraddle,
    RuledRegionRead::ArcWound,
);

/// The census's edge-face crossing, a conic arc's span read by
/// `containment::carrier_loop` (`census`).
pub(crate) const EF_CROSS_CONIC: ConicRows<CensusRead> = ConicRows::bounded(
    CensusRead::CrossArcSpan,
    CensusRead::CrossArcStraddle,
    CensusRead::CrossArcWound,
);

// ------------------------------------------------- wedges

// What the engines decide a wedge under. An engine is a leaf
// (`[topo.homes]`, `crates/topo/README.md`), so the names its bundle
// here holds are declared here too.

geom_core::decisions! {
    /// Which side of the other solid a corner or a ring falls on.
    pub enum FateRead {
        /// Which side of the other solid a corner leaves to.
        Corner,
        /// That side's two readings disagree.
        CornerStraddle,
        /// The direction leaves the first bound inward.
        WedgeAfterLeaving,
        /// The direction is short of the second bound.
        WedgeBeforeArriving,
        /// The corner turns under or over a half turn.
        WedgeTurn,
        /// A corner of no turn is straight, or a spike.
        WedgeStraight,
        /// A side read at its arm's two bounds disagrees.
        WedgeStraddle,
        /// A direction along a bound leaves it to one side.
        WedgeBend,
        /// That side read at its arm's two bounds disagrees.
        WedgeBendStraddle,
        /// Which side of the cut that made a face a ring falls on, asked of
        /// the ring's vertices together.
        RingSide,
        /// Whether a point on a kept edge lies short of the edge's end, or of
        /// another point on it.
        RunEnd,
        /// Whether a point lies on a kept edge's line: another's end, or a
        /// vertex that its face's boundary turns back at.
        RunOn,
        /// Whether a point stands where it is asked for against a kept edge: on
        /// its line, and beside its ends as asked. Asked of all of these
        /// together.
        RunStands,
        /// Whether two kept vertices that touch a dropped face stand at one place.
        OnePlace,
    }
}

geom_core::decisions! {
    /// Which side of the split plane what no section touches is on.
    pub enum SplitFinishRead {
        /// Which side the edge's middle is on.
        EdgeSide,
        /// Which side of the plane a spline wall leaves an edge that lies in
        /// it.
        WallLeaves,
        /// Which side of the plane a shell that no section touches lies on,
        /// asked of its vertices and curved edges together.
        ShellSide,
    }
}

geom_core::decisions! {
    /// How an edge riding a face is cut into it.
    pub enum SlitRead {
        /// Which side of a pole a cut closes on.
        ClosePoleSide,
        /// Which side of a rider a wall leaves to.
        RiderWallSide,
        /// A wall is in the plane the rider rides.
        RiderWallCoplanar,
        /// A rider is on the curved face.
        RiderOnCurved,
        /// A spiric edge's plane stands off its torus's axis.
        RiderSpiricOffAxis,
        /// A spiric edge is one of two ovals: the margin's far row.
        RiderSpiricTwoOvals,
        /// That margin's floor row.
        RiderSpiricTwoOvalsFloor,
        /// The direction leaves the first bound inward.
        PassAfterLeaving,
        /// The direction is short of the second bound.
        PassBeforeArriving,
        /// The corner turns under or over a half turn.
        PassTurn,
        /// A corner of no turn is straight, or a spike.
        PassStraight,
        /// A side read at its arm's two bounds disagrees.
        PassStraddle,
        /// A direction along a bound leaves it to one side.
        PassBend,
        /// That side read at its arm's two bounds disagrees.
        PassBendStraddle,
        /// That side read at its reach's two bounds disagrees.
        RiderWallSideStraddle,
        /// Which way a wall tangent to a curved face bends off it
        /// across the line.
        RiderWallBendAcross,
        /// That bend read at its reach's two bounds disagrees.
        RiderWallBendAcrossStraddle,
        /// Which side of a closed edge's plane an outline point is
        /// on.
        ClosedDisc,
        /// Two crossings along one edge are in order.
        PartingOrder,
        /// Two crossings of undecided order are at one point.
        PartingOnePoint,
        /// The order's two bounds disagree.
        PartingStraddle,
        /// An edge on a face's surface lies in the face, asked of every piece
        /// of it together.
        EdgeInFace,
    }
}

geom_core::decisions! {
    /// What a split's rules read of a corner on the plane.
    pub enum SplitRuleRead {
        /// The corner's face has an extent.
        Extent,
        /// A tangent corner parts from the plane at second order.
        Osculation,
        /// Which side of the plane an edge that reads along it at its own
        /// length is on at its face's reach.
        Bearing,
        /// Which side of the plane a corner goes to past an edge that leaves
        /// along it.
        Sweep,
        /// The direction leaves the first bound inward.
        ConeCornerAfterLeaving,
        /// The direction is short of the second bound.
        ConeCornerBeforeArriving,
        /// The corner turns under or over a half turn.
        ConeCornerTurn,
        /// A corner of no turn is straight, or a spike.
        ConeCornerStraight,
        /// A side read at its arm's two bounds disagrees.
        ConeCornerStraddle,
        /// A direction along a bound leaves it to one side.
        ConeCornerBend,
        /// That side read at its arm's two bounds disagrees.
        ConeCornerBendStraddle,
    }
}

/// The split's cone-corner reading (`splitting::section_cones`).
pub(crate) const CONE_CORNER: WedgeNames<SplitRuleRead> = WedgeNames {
    after_leaving: SplitRuleRead::ConeCornerAfterLeaving,
    before_arriving: SplitRuleRead::ConeCornerBeforeArriving,
    turn: SplitRuleRead::ConeCornerTurn,
    straight: SplitRuleRead::ConeCornerStraight,
    straddle: SplitRuleRead::ConeCornerStraddle,
    bend: SplitRuleRead::ConeCornerBend,
    bend_straddle: SplitRuleRead::ConeCornerBendStraddle,
};

/// The census's line-wedge reading (`census::strictly_inside`), which asks
/// the pinch corner's questions of a line's wedges under names of its own,
/// so the K stream keeps the two apart. Its `straight` is a direction
/// against a bound that it may run beside. Its `straddle` records where a
/// sheet's run is known between two bounds (`wedge_reach::sheet_run`, a face
/// with a curved edge). Its two bends never record: a line's sheets have none.
pub(crate) const LINE_WEDGE: WedgeNames<LineWedgeRead> = WedgeNames {
    after_leaving: LineWedgeRead::AfterLeaving,
    before_arriving: LineWedgeRead::BeforeArriving,
    turn: LineWedgeRead::Turn,
    straight: LineWedgeRead::Straight,
    straddle: LineWedgeRead::Straddle,
    bend: LineWedgeRead::Bend,
    bend_straddle: LineWedgeRead::BendStraddle,
};

/// The parting's pass of a face's loops an edge ending at a vertex they
/// pass more than once leaves into (`boolean::slit::pass_into`).
pub(crate) const RIDER_PASS: WedgeNames<SlitRead> = WedgeNames {
    after_leaving: SlitRead::PassAfterLeaving,
    before_arriving: SlitRead::PassBeforeArriving,
    turn: SlitRead::PassTurn,
    straight: SlitRead::PassStraight,
    straddle: SlitRead::PassStraddle,
    bend: SlitRead::PassBend,
    bend_straddle: SlitRead::PassBendStraddle,
};

/// The cut's fate corners (`boolean::fate`, `boolean::overlap`).
pub(crate) const FATE_CORNER: WedgeNames<FateRead> = WedgeNames {
    after_leaving: FateRead::WedgeAfterLeaving,
    before_arriving: FateRead::WedgeBeforeArriving,
    turn: FateRead::WedgeTurn,
    straight: FateRead::WedgeStraight,
    straddle: FateRead::WedgeStraddle,
    bend: FateRead::WedgeBend,
    bend_straddle: FateRead::WedgeBendStraddle,
};

/// Which corner of a moved round wall a straight cut leaves by
/// (`cuts::corner_holding`).
pub(crate) const CUT_CORNER: WedgeNames<CutRead> = WedgeNames {
    after_leaving: CutRead::AfterLeaving,
    before_arriving: CutRead::BeforeArriving,
    turn: CutRead::Turn,
    straight: CutRead::Straight,
    straddle: CutRead::Straddle,
    bend: CutRead::Bend,
    bend_straddle: CutRead::BendStraddle,
};

/// Tier 3's reading of an edge into a face's corner
/// (`tied_vertex::into_corner_errors`).
pub(crate) const INTO_CORNER: WedgeNames<TiedVertexRead> = WedgeNames {
    after_leaving: TiedVertexRead::IntoCornerAfterLeaving,
    before_arriving: TiedVertexRead::IntoCornerBeforeArriving,
    turn: TiedVertexRead::IntoCornerTurn,
    straight: TiedVertexRead::IntoCornerStraight,
    straddle: TiedVertexRead::IntoCornerStraddle,
    bend: TiedVertexRead::IntoCornerWedgeBend,
    bend_straddle: TiedVertexRead::IntoCornerWedgeBendStraddle,
};

/// Tier 3's pinch-corner reading (`validate::wedge_holds_tied`).
pub(crate) const PINCH_CORNER: WedgeNames<AtRestRead> = WedgeNames {
    after_leaving: AtRestRead::PinchCornerAfterLeaving,
    before_arriving: AtRestRead::PinchCornerBeforeArriving,
    turn: AtRestRead::PinchCornerTurn,
    straight: AtRestRead::PinchCornerStraight,
    straddle: AtRestRead::PinchCornerStraddle,
    bend: AtRestRead::PinchCornerBend,
    bend_straddle: AtRestRead::PinchCornerBendStraddle,
};

// ------------------------------------------------- rays through a solid

/// A schedule ray through a solid (`solid_contain`).
pub(crate) const SCHEDULE_RAY: RayRows<SolidPointRead> = RayRows {
    advance: SolidPointRead::Advance,
    denom: SolidPointRead::Denom,
    clearance: SolidPointRead::Clearance,
    beside: SolidPointRead::Beside,
    order: SolidPointRead::Order,
    vertex: SolidPointRead::Vertex,
    edge: SolidPointRead::Edge,
    edge_span: SolidPointRead::EdgeSpan,
    winding: SolidPointRead::Winding,
    represents: SolidPointRead::MetEdgeRepresents,
    reaches: SolidPointRead::MetEdgeReaches,
};

/// An aimed ray to infinity (`side_reader::side_at_infinity`).
pub(crate) const AIMED_RAY: RayRows<SideAtInfinityRead> = RayRows {
    advance: SideAtInfinityRead::Advance,
    denom: SideAtInfinityRead::Denom,
    clearance: SideAtInfinityRead::Clearance,
    beside: SideAtInfinityRead::Beside,
    order: SideAtInfinityRead::Order,
    vertex: SideAtInfinityRead::Vertex,
    edge: SideAtInfinityRead::Edge,
    edge_span: SideAtInfinityRead::EdgeSpan,
    winding: SideAtInfinityRead::Winding,
    represents: SideAtInfinityRead::MetEdgeRepresents,
    reaches: SideAtInfinityRead::MetEdgeReaches,
};

#[cfg(test)]
geom_core::decisions! {
    /// What the test-only readers of a boundary decide under.
    pub(crate) enum TestRead {
        /// A test reading.
        RayWalkOn,
        /// A test reading.
        RayWalkRead,
        /// A test reading.
        RayWalkSegment,
        /// A test reading.
        RayWalkBoundary,
        /// A test reading.
        RayWalkSide,
        /// A test reading.
        RayWalkAdvance,
        /// A test reading.
        SplineEnd,
        /// A test reading.
        SplineClear,
        /// A test reading.
        SplineOn,
        /// A test reading.
        SplineLeaf,
        /// A test reading.
        SpiricEnd,
        /// A test reading.
        SpiricClear,
        /// A test reading.
        SpiricOn,
        /// A test reading.
        SpiricLeaf,
        /// A test reading.
        FuzzSplineEnd,
        /// A test reading.
        FuzzSplineClear,
        /// A test reading.
        FuzzSplineOn,
        /// A test reading.
        FuzzSplineLeaf,
        /// A test reading.
        FuzzSpiricEnd,
        /// A test reading.
        FuzzSpiricClear,
        /// A test reading.
        FuzzSpiricOn,
        /// A test reading.
        FuzzSpiricLeaf,
    }
}

// ------------------------------------------------- test-only readers

/// The ray walk's own rows (`ray_walk`'s tests).
#[cfg(test)]
pub(crate) const TEST_RAY_WALK: ParityRows<TestRead> = ParityRows {
    segment: TestRead::RayWalkSegment,
    boundary: TestRead::RayWalkBoundary,
    side: TestRead::RayWalkSide,
    advance: TestRead::RayWalkAdvance,
};

/// The spline arc's own rows (`spline_arc`'s tests).
#[cfg(test)]
pub(crate) const TEST_SPLINE_ARC: ArcRows<TestRead> = ArcRows {
    end: TestRead::SplineEnd,
    clear: TestRead::SplineClear,
    on: TestRead::SplineOn,
    leaf: TestRead::SplineLeaf,
};

/// The spiric arc's own rows (`spiric_arc`'s tests).
#[cfg(test)]
pub(crate) const TEST_SPIRIC_ARC: ArcRows<TestRead> = ArcRows {
    end: TestRead::SpiricEnd,
    clear: TestRead::SpiricClear,
    on: TestRead::SpiricOn,
    leaf: TestRead::SpiricLeaf,
};

/// The spline arc fuzz's rows (`spline_arc::fuzz`).
#[cfg(test)]
pub(crate) const FUZZ_SPLINE_ARC: ArcRows<TestRead> = ArcRows {
    end: TestRead::FuzzSplineEnd,
    clear: TestRead::FuzzSplineClear,
    on: TestRead::FuzzSplineOn,
    leaf: TestRead::FuzzSplineLeaf,
};

/// The spiric arc fuzz's rows (`spiric_arc::fuzz`).
#[cfg(test)]
pub(crate) const FUZZ_SPIRIC_ARC: ArcRows<TestRead> = ArcRows {
    end: TestRead::FuzzSpiricEnd,
    clear: TestRead::FuzzSpiricClear,
    on: TestRead::FuzzSpiricOn,
    leaf: TestRead::FuzzSpiricLeaf,
};
