//! **geom-brep's row bundles**: the decisions one reader of a shared
//! ladder meters under, a bundle a reader.
//!
//! A shared door (the half-angle ladder, the quartic, the certified
//! subdivision, the first-harmonic roots, a pair section's gap) decides
//! several questions, each reader's under decisions of its own, so each
//! lane's samples stay apart in the `k_stats` stream and its ledger row.
//! A bundle names them, one decision a question, generic over the
//! reader's decision enum.
//!
//! - **The bundle types live here, their fields private to this
//!   module**, read through their accessors. No code outside this module
//!   can build one field by field, this crate's and its callers' alike.
//! - **Every reader's bundle is a `const` here**, named for its reader:
//!   this crate's lanes, and the readers in `topo` that call these doors
//!   (the conic × quadric ladder, the ray × torus quartic, the section
//!   ruling walk).
//!
//! A carrier of one row passed through from a decision declared elsewhere
//! (`half_angle::RootSlack`'s `row`) is a plain site in a wrapper, not a
//! bundle, and has no const here.

use crate::curve_face::{CircleTorusRead, ConicQuadricRead, EllipseTorusRead, LineQuadricRead};
use crate::curve_pair::{EdgePairPose, SpanRead};
use crate::pair_section::{ConeTorusRead, TorusPairRead};
use crate::props::ConeFaceRead;

/// The predicate names one caller of [`crate::quartic::depressed_quartic_roots`] meters
/// its ladder under, so each lane's rows stay its own in the verdict
/// log.
#[derive(Clone, Copy, Debug)]
pub struct QuarticRows<N> {
    /// The discriminant `Δ`'s sign.
    disc: N,
    /// `p`'s sign on the positive branch.
    shape: N,
    /// `D = 64s − 16p²`'s sign on the positive branch.
    depth: N,
    /// Whether `q̂` is in band (the biquadratic arm).
    odd: N,
    /// A quadratic factor's discriminant.
    split: N,
    /// The resolvent's largest root.
    split_lead: N,
}

impl<N: Copy> QuarticRows<N> {
    /// The `disc` row.
    #[must_use]
    pub const fn disc(&self) -> N {
        self.disc
    }

    /// The `shape` row.
    #[must_use]
    pub const fn shape(&self) -> N {
        self.shape
    }

    /// The `depth` row.
    #[must_use]
    pub const fn depth(&self) -> N {
        self.depth
    }

    /// The `odd` row.
    #[must_use]
    pub const fn odd(&self) -> N {
        self.odd
    }

    /// The `split` row.
    #[must_use]
    pub const fn split(&self) -> N {
        self.split
    }

    /// The `split_lead` row.
    #[must_use]
    pub const fn split_lead(&self) -> N {
        self.split_lead
    }
}

/// The predicate rows one caller of [`crate::half_angle::certified_subdivision`] meters
/// under, every one a residual in metres.
#[derive(Clone, Copy, Debug)]
pub struct SubdivisionRows<N> {
    /// A piece is definitely root-free: `|F(m)|` exceeds the most `F` can
    /// fall over the half-width.
    clear: N,
    /// A piece is definitely monotone: `|F′(m)|` exceeds the most `F′`
    /// can fall over the half-width, read as the rise it certifies.
    monotone: N,
    /// The residual's sign at a monotone piece's ends, and ON the surface
    /// at a located root.
    side: N,
    /// A piece is still wider, as arc length, than the zero band: below
    /// it a piece that is neither clear nor monotone holds a double root
    /// the band cannot resolve.
    width: N,
}

impl<N: Copy> SubdivisionRows<N> {
    /// The `clear` row.
    #[must_use]
    pub const fn clear(&self) -> N {
        self.clear
    }

    /// The `monotone` row.
    #[must_use]
    pub const fn monotone(&self) -> N {
        self.monotone
    }

    /// The `side` row.
    #[must_use]
    pub const fn side(&self) -> N {
        self.side
    }

    /// The `width` row.
    #[must_use]
    pub const fn width(&self) -> N {
        self.width
    }
}

/// **The rows a caller of [`crate::half_angle::certified_subdivision_touching`] places a
/// touch under**: where a piece neither clear nor monotone is convex
/// toward its ends' common side, the walk reads its extremum as a
/// touch ([`crate::half_angle::certified_subdivision_touching`]).
#[derive(Clone, Copy, Debug)]
pub struct TouchRows<N> {
    /// The least of `F″` toward the ends' side over the piece is
    /// positive, read exactly (a sign, not a length), and so are the
    /// slopes toward the extremum at the piece's ends.
    convex: N,
    /// The most residual, in metres, over the arc of the piece where `F`
    /// lies on the far side of zero from its ends: zero is one touch.
    /// Where `F` does not reach zero on the piece (no root: `G(θ*)` is
    /// past zero and the fall's first term clamps at zero), the arc is
    /// empty and the fall is the slope's share alone; the touch is then
    /// the extremum's near-miss, whose own residual reads in the zero
    /// band (`side`).
    stretch: N,
}

impl<N: Copy> TouchRows<N> {
    /// The `convex` row.
    #[must_use]
    pub const fn convex(&self) -> N {
        self.convex
    }

    /// The `stretch` row.
    #[must_use]
    pub const fn stretch(&self) -> N {
        self.stretch
    }
}

/// The predicate rows one caller of [`crate::half_angle::half_angle_roots_past`] meters under.
#[derive(Clone, Copy, Debug)]
pub struct HalfAngleRows<N> {
    /// The pole is definitely off the surface (a residual, metres).
    pole: N,
    /// The pole is well conditioned (module docs; metres).
    conditioning: N,
    /// The harmonics' rounding, as a residual, is past the band, and the
    /// ladder does not run (the noise meter; metres).
    noise: N,
    /// The quartic ladder's own rows.
    quartic: QuarticRows<N>,
    /// The certified subdivision's rows ([`crate::half_angle::certified_subdivision`]).
    verify: SubdivisionRows<N>,
}

impl<N: Copy> HalfAngleRows<N> {
    /// The `pole` row.
    #[must_use]
    pub const fn pole(&self) -> N {
        self.pole
    }

    /// The `conditioning` row.
    #[must_use]
    pub const fn conditioning(&self) -> N {
        self.conditioning
    }

    /// The `noise` row.
    #[must_use]
    pub const fn noise(&self) -> N {
        self.noise
    }

    /// The `quartic` rows.
    #[must_use]
    pub const fn quartic(&self) -> &QuarticRows<N> {
        &self.quartic
    }

    /// The `verify` rows.
    #[must_use]
    pub const fn verify(&self) -> &SubdivisionRows<N> {
        &self.verify
    }
}

/// The rows a sweep decides on, each a pair's own name.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GapRows<N> {
    /// The gap itself: a Zero verdict, and the floor's escalation.
    gap: N,
    /// A cell's branch stands past the band from both levels.
    clear: N,
    /// A cell's branch is monotone.
    monotone: N,
    /// A cell's branch is smooth: off the kinks.
    smooth: N,
    /// The sign of `D′` at a cell's or a window's end.
    turn: N,
    /// A cell at the floor.
    floor: N,
    /// The floor's two bounds on the gap straddling the band.
    straddle: N,
}

impl<N: Copy> GapRows<N> {
    /// The `gap` row.
    #[must_use]
    pub(crate) const fn gap(&self) -> N {
        self.gap
    }

    /// The `clear` row.
    #[must_use]
    pub(crate) const fn clear(&self) -> N {
        self.clear
    }

    /// The `monotone` row.
    #[must_use]
    pub(crate) const fn monotone(&self) -> N {
        self.monotone
    }

    /// The `smooth` row.
    #[must_use]
    pub(crate) const fn smooth(&self) -> N {
        self.smooth
    }

    /// The `turn` row.
    #[must_use]
    pub(crate) const fn turn(&self) -> N {
        self.turn
    }

    /// The `floor` row.
    #[must_use]
    pub(crate) const fn floor(&self) -> N {
        self.floor
    }

    /// The `straddle` row.
    #[must_use]
    pub(crate) const fn straddle(&self) -> N {
        self.straddle
    }
}

// ------------------------------------------------- this crate's readers

/// The circle × torus walk's subdivision rows (`curve_face::circle_torus`).
pub const CIRCLE_TORUS: SubdivisionRows<CircleTorusRead> = SubdivisionRows {
    clear: CircleTorusRead::SubClear,
    monotone: CircleTorusRead::SubMonotone,
    side: CircleTorusRead::SubSide,
    width: CircleTorusRead::SubWidth,
};

/// The ellipse × torus arm's subdivision rows (`curve_face::ellipse_torus`).
pub const ELLIPSE_TORUS: SubdivisionRows<EllipseTorusRead> = SubdivisionRows {
    clear: EllipseTorusRead::SubClear,
    monotone: EllipseTorusRead::SubMonotone,
    side: EllipseTorusRead::SubSide,
    width: EllipseTorusRead::SubWidth,
};

/// The coplanar conic pair's subdivision rows (`curve_pair::pose`).
pub const COPLANAR: SubdivisionRows<EdgePairPose> = SubdivisionRows {
    clear: EdgePairPose::CoplanarSubClear,
    monotone: EdgePairPose::CoplanarSubMonotone,
    side: EdgePairPose::CoplanarSubSide,
    width: EdgePairPose::CoplanarSubWidth,
};

/// The coplanar subdivision's touch rows (`curve_pair::pose`, module docs,
/// "A touch in the subdivision").
pub const COPLANAR_TOUCH: TouchRows<EdgePairPose> = TouchRows {
    convex: EdgePairPose::CoplanarSubConvex,
    stretch: EdgePairPose::CoplanarSubTouch,
};

/// The cylinder × torus gap's rows (`pair_section::torus`).
pub(crate) const CT_GAP: GapRows<TorusPairRead> = GapRows {
    gap: TorusPairRead::CylinderGap,
    clear: TorusPairRead::CylinderGapClear,
    monotone: TorusPairRead::CylinderGapMonotone,
    smooth: TorusPairRead::CylinderGapSmooth,
    turn: TorusPairRead::CylinderGapTurn,
    floor: TorusPairRead::CylinderGapFloor,
    straddle: TorusPairRead::CylinderGapStraddle,
};

/// The torus × torus gap's rows (`pair_section::torus`).
pub(crate) const TT_GAP: GapRows<TorusPairRead> = GapRows {
    gap: TorusPairRead::ToriGap,
    clear: TorusPairRead::ToriGapClear,
    monotone: TorusPairRead::ToriGapMonotone,
    smooth: TorusPairRead::ToriGapSmooth,
    turn: TorusPairRead::ToriGapTurn,
    floor: TorusPairRead::ToriGapFloor,
    straddle: TorusPairRead::ToriGapStraddle,
};

/// The cone × torus gap's rows (`pair_section::cone_torus`).
pub(crate) const KT_GAP: GapRows<ConeTorusRead> = GapRows {
    gap: ConeTorusRead::Gap,
    clear: ConeTorusRead::GapClear,
    monotone: ConeTorusRead::GapMonotone,
    smooth: ConeTorusRead::GapSmooth,
    turn: ConeTorusRead::GapTurn,
    floor: ConeTorusRead::GapFloor,
    straddle: ConeTorusRead::GapStraddle,
};

/// A span's whole turn, as the end rule reads it (`curve_pair::Span`'s
/// `place_root`): its extent against its carrier's period, and the
/// straddle of a bounded channel's two readings.
pub const CURVE_PAIR_SPAN_WHOLE_TURN: geom_core::period::TurnRows<SpanRead, SpanRead> =
    geom_core::period::TurnRows::straddling(SpanRead::WholeTurn, SpanRead::WholeTurnStraddle);

/// A cone face's ellipse rim's span winding (`props::curved`).
pub const PROPS_CONE_ELLIPSE_SPAN_WINDING: geom_core::period::TurnRows<ConeFaceRead, ConeFaceRead> =
    geom_core::period::TurnRows::straddling(
        ConeFaceRead::EllipseSpanWinding,
        ConeFaceRead::EllipseSpanWindingStraddle,
    );

// ------------------------------------------------- topo's readers

/// The conic × quadric ladder's rows
/// (`curve_face::conic_quadric`); its noise row is also the arm
/// switch's ladder meter there.
pub const CONIC_QUADRIC_LADDER: HalfAngleRows<ConicQuadricRead> = HalfAngleRows {
    pole: ConicQuadricRead::Pole,
    conditioning: ConicQuadricRead::PoleConditioning,
    noise: ConicQuadricRead::LadderNoise,
    quartic: QuarticRows {
        disc: ConicQuadricRead::Disc,
        shape: ConicQuadricRead::Shape,
        depth: ConicQuadricRead::Depth,
        odd: ConicQuadricRead::Odd,
        split: ConicQuadricRead::Split,
        split_lead: ConicQuadricRead::SplitLead,
    },
    verify: SubdivisionRows {
        clear: ConicQuadricRead::SubClear,
        monotone: ConicQuadricRead::SubMonotone,
        side: ConicQuadricRead::SubSide,
        width: ConicQuadricRead::SubWidth,
    },
};

/// The line × torus quartic rows (`curve_face::line_quadric`).
pub const LINE_TORUS: QuarticRows<LineQuadricRead> = QuarticRows {
    disc: LineQuadricRead::TorusDisc,
    shape: LineQuadricRead::TorusShape,
    depth: LineQuadricRead::TorusDepth,
    odd: LineQuadricRead::TorusOdd,
    split: LineQuadricRead::TorusSplit,
    split_lead: LineQuadricRead::TorusSplitLead,
};
