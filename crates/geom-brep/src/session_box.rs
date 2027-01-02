//! **The session box's decision** (`crates/geom-core/README.md`,
//! "The session box"): the one core every ask of the box
//! reaches, whatever region it is asked of. A region is read from
//! outside as its cover and from inside off points known to lie on it.
//! It is in the box only where its cover is; one with a point past it is
//! refused as past the box ([`BoxRefusal::Point`]); one whose cover alone
//! reaches past it is refused as a limit ([`BoxRefusal::Unshown`],
//! [`BoxRefusal::Uncovered`]).
//!
//! Two regions ask it: an edge's at its certification ([`edge_in_box`],
//! which `crate::certify`'s engine asks before any check), and a body's
//! faces at the finished-body gate (`topo::session_box`'s fold, which
//! reads the cover and the points toward each face of the box and hands
//! them to [`region_in_box`], so its refusal names the faces: its reach
//! is a [`BoxReach`] of its own).

use geom::Curve3;
use geom::cover::{BoxAxes, Cover, CoverSpan, ParamWindow};
use geom_core::{Band, Decide, Lever, Margin, MarginDiag, Point3, Sign};

geom_core::decisions! {
    /// Whether a model stays inside the session's box.
    pub enum SessionBoxRead {
        /// A region's cover stays inside the box.
        Reach,
        /// Points known to lie on a region stay inside the box.
        Point,
        /// A piece's carrier's stored extent against the box the run's
        /// rounding reach reads ([`stored_past_reach`]): the scaled box's
        /// half-extent less how far a stored point, with its radii,
        /// reaches along an axis.
        StoredReach,
    }
}

/// The stored extent's recourse where the point keeps radii about it: a
/// limit of the kernel at this tolerance (DESIGN `[tolerance.recourse]`),
/// so the geometry moves; a looser tolerance is named only as the last
/// resort.
pub const STORED_REACH_RECOURSE: &str = concat!(
    "Recourse: draw the piece nearer the origin, with shorter radii; or loosen the \
     tolerance, ",
    geom_core::kernel_limit_last_resort!()
);

/// [`STORED_REACH_RECOURSE`] where the point keeps no radii, so there are
/// none to shorten: a plane's or a line's origin, an arc-held ellipse's
/// anchor, a spiric's plane.
pub const STORED_POINT_RECOURSE: &str = concat!(
    "Recourse: draw the piece nearer the origin; or loosen the tolerance, ",
    geom_core::kernel_limit_last_resort!()
);

/// The stored extent's recourse where the point is a cone's apex, which
/// stands off by the cone's radius over its slope wherever the piece is drawn:
/// so the wall is opened, or is drawn with none.
pub const STORED_APEX_RECOURSE: &str = concat!(
    "Recourse: give the cone's wall more slope, or draw it as a cylinder; or loosen the \
     tolerance, ",
    geom_core::kernel_limit_last_resort!()
);

/// What to do about an arc whose radius or semi-axis is past by itself
/// ([`Kept`]): no placement shortens it, and that so flat an arc is refused is
/// the bound at work, so no bug is suspected.
const FLAT_ARC_RECOURSE: [&str; 2] = [
    "Recourse: draw the arc with a shorter radius, or as a straight line",
    "Recourse: draw the arc with shorter semi-axes, or as a straight line",
];

/// [`FLAT_ARC_RECOURSE`], where a looser tolerance would read the arc.
const FLAT_ARC_OR_TOLERANCE_RECOURSE: [&str; 2] = [
    "Recourse: draw the arc with a shorter radius, or as a straight line; or loosen the \
     tolerance, as a last resort",
    "Recourse: draw the arc with shorter semi-axes, or as a straight line; or loosen the \
     tolerance, as a last resort",
];

/// The box's one recourse: the box bounds the model, not the tolerance,
/// so the geometry moves.
pub const SESSION_BOX_RECOURSE: &str =
    "Recourse: place the geometry nearer the origin, or model it at a smaller size";

/// **Why a region is not shown in the session box.** `U` names what has
/// no cover and why: a face of a body with its cover's refusal, or an
/// edge's own refusal ([`EdgeUncovered`]). `P` is what the box reports of
/// a reach past it ([`BoxReach::Past`]): its margin, or topo's faces of
/// the box with the margin at each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum BoxRefusal<U, P = MarginDiag> {
    /// A point known to lie on the region is definitely past the box.
    Point {
        /// The box's extent less the points' reach, metres (negative).
        margin: P,
    },
    /// The region's cover reaches definitely past the box and no point
    /// known to lie on it does: a limit, not a finding.
    Unshown {
        /// The box's extent less the cover's reach, metres (negative).
        margin: P,
    },
    /// Part of the region has no cover, and no point read on it is
    /// definitely past the box. Its standing is `U`'s cause: a limit
    /// where the reading is not built, a defect where the data is not
    /// finite. A point that is not finite reads nothing, so a region one
    /// such point leaves uncovered is still refused as past the box by
    /// any other point of it that is.
    Uncovered(U),
}

/// **The margin of `reach` past the box, where it is definitely past**:
/// `name`'s decision on the box's extent less `reach`. Geometry within
/// the band of the box's edge is in it. Decided on `reach`'s value
/// ([`geom_core::Real::without_tangent`]): the number itself at a scalar
/// that carries no tangent, and at a dual its base's, so no derivative
/// enters the decision.
pub fn past_the_box_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    reach: T,
    band: Band,
) -> Option<MarginDiag> {
    match reach_against(name, reach, band) {
        Against::Past(margin) => Some(margin),
        Against::Within | Against::InBand | Against::Unshown(_) => None,
    }
}

/// **Whether `reach` is decided within the box, or on its edge**: the
/// decision of [`past_the_box_as`], `false` where it is left undecided,
/// for a caller that has another reading of the region to fall back on.
pub fn within_the_box_as<N: geom_core::decision::Names, T: Decide>(
    name: N,
    reach: T,
    band: Band,
) -> bool {
    matches!(reach_against(name, reach, band), Against::Within)
}

/// `name`'s decision on the box's extent less `reach`'s value.
fn reach_against<N: geom_core::decision::Names, T: Decide>(
    name: N,
    reach: T,
    band: Band,
) -> Against {
    let reach = reach.without_tangent();
    let margin = Margin::of(Lever::<T::Value>::session_box().length() - reach);
    against(name, margin, band)
}

/// **How a reach stands against a bound**, from the bound less the reach.
enum Against {
    /// Decided within it, or on it.
    Within,
    /// Undecided, and within the band of it.
    InBand,
    /// Definitely past it, by this margin (negative).
    Past(MarginDiag),
    /// Not shown on either side: an enclosure across the band's edge, or
    /// a margin that is no number.
    Unshown(MarginDiag),
}

/// **`name`'s decision on a bound less a reach**: the one place this
/// module reads an undecided margin. What an unshown reach means is the
/// caller's to say: the box takes it as in the box, the stored extent
/// refuses it.
fn against<N: geom_core::decision::Names, T: Decide, A: geom_core::MarginTerms>(
    name: N,
    margin: Margin<T, A>,
    band: Band,
) -> Against {
    match geom_core::k_stats::decide_reported(name, margin, band) {
        Ok(geom_core::Decided {
            sign: Sign::Negative,
            margin,
            ..
        }) => Against::Past(margin),
        Ok(_) => Against::Within,
        Err(undecided) => {
            let undecided = N::erase(undecided);
            if geom_core::ladder::in_band(&undecided) {
                Against::InBand
            } else {
                Against::Unshown(undecided.margin)
            }
        }
    }
}

/// **What a carrier keeps that is asked against the scaled box**: a stored
/// point with the radii about it, wherever that stands, or a length by itself,
/// where the carrier has no place in space yet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// A stored point, out to its radii.
    Extent(geom::StoredPoint),
    /// A circle's radius.
    Radius,
    /// An ellipse's longer semi-axis.
    SemiAxis,
}

impl core::fmt::Display for Kept {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Extent(point) => point.fmt(f),
            Self::Radius => f.write_str("a radius"),
            Self::SemiAxis => f.write_str("a semi-axis"),
        }
    }
}

/// **What a carrier keeps, past the box the run's rounding reach
/// reads** (the geom-core README, "Stored lengths"): which stored point or
/// length, the scaled box's half-extent less how far it
/// reaches along an axis (negative), that half-extent, and the least ε
/// whose box holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PastReach {
    /// What is past.
    pub what: Kept,
    /// The scaled box's half-extent less the point's reach along an axis
    /// with its radii, or less the length, metres (negative).
    pub margin: MarginDiag,
    /// The scaled box's half-extent, metres
    /// ([`geom_core::tolerance::stored_extent_bound`]).
    pub bound: f64,
    /// The least tolerance whose scaled box holds the extent, at the
    /// band's `K` ([`geom_core::tolerance::eps_admitting_extent`]). `None`
    /// where the piece itself is no longer read at that tolerance
    /// ([`PastReach::beside`]).
    pub admitted_from: Option<f64>,
}

impl PastReach {
    /// **The ε the sentence names**, to three digits rounded up, so that
    /// a run at the ε as printed reads the extent: a three-digit rounding
    /// moves a number by at most a part in 200.
    fn eps_named(from: f64) -> String {
        format!("{:.2e}", 1.005 * from)
    }

    /// **This refusal of a piece whose own shape is read off `margins`**, each
    /// definite at the run's tolerance, at the band's `k`: the tolerance that
    /// holds the extent is named only where every one of them is still
    /// definite there.
    #[must_use]
    pub fn beside(self, margins: impl IntoIterator<Item = MarginDiag>, k: f64) -> Self {
        // One part in a hundred past the ε as printed, which is rounded up.
        let still = |from: &f64| {
            let edge = 1.01 * k * from;
            margins.into_iter().all(|m| least_size(m) > edge)
        };
        Self {
            admitted_from: self.admitted_from.filter(still),
            ..self
        }
    }

    /// **What to do about it**, by what is past: radii are named only
    /// where the point keeps some, and a looser tolerance only where one
    /// would read the piece.
    #[must_use]
    pub const fn recourse(&self) -> &'static str {
        use geom::StoredPoint::{
            Anchor, Apex, AxisPoint, Centre, LineOrigin, PlaneOrigin, SpiricPlane,
        };
        let flat = match self.admitted_from {
            Some(_) => FLAT_ARC_OR_TOLERANCE_RECOURSE,
            None => FLAT_ARC_RECOURSE,
        };
        match self.what {
            Kept::Radius => flat[0],
            Kept::SemiAxis => flat[1],
            Kept::Extent(Centre | AxisPoint) => STORED_REACH_RECOURSE,
            Kept::Extent(Apex) => STORED_APEX_RECOURSE,
            Kept::Extent(PlaneOrigin | LineOrigin | Anchor | SpiricPlane) => STORED_POINT_RECOURSE,
        }
    }
}

impl core::fmt::Display for PastReach {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "its carrier stores {} reaching ", self.what)?;
        // One number format for the sentence: the overshoot as the bound.
        match past_the_bound(self.margin) {
            Some((near, far)) if near == far => write!(f, "{far:.4e}")?,
            // A box that the bound cuts: some of it is within.
            Some((near, far)) if near <= 0.0 => write!(f, "up to {far:.4e}")?,
            Some((near, far)) => write!(f, "[{near:.4e}, {far:.4e}]")?,
            None => write!(f, "{}", self.margin.readable_below_zero())?,
        }
        write!(
            f,
            " m past the {:.4e} m the kernel reads at this tolerance, a limit of the kernel",
            self.bound,
        )?;
        self.admitted_from.map_or(Ok(()), |from| {
            write!(f, "; eps = {} would read it", Self::eps_named(from))
        })
    }
}

/// **How far past the bound a decided `margin` (the bound less the extent)
/// reads the extent**, `(nearest, farthest)`, for the refusal's text:
/// `None` where the margin holds no number.
fn past_the_bound(margin: MarginDiag) -> Option<(f64, f64)> {
    use geom_core::ErrorTextReading;
    match margin.diagnostic_f64_for_error_text() {
        ErrorTextReading::Value(m) => Some((-m, -m)),
        ErrorTextReading::Enclosure { lo, hi } => Some((-hi, -lo)),
        ErrorTextReading::Invalid => None,
    }
}

/// **The least size that a decided `margin` reads**, metres, for the
/// refusal's text: not a number where the margin holds none.
fn least_size(margin: MarginDiag) -> f64 {
    use geom_core::ErrorTextReading;
    match margin.diagnostic_f64_for_error_text() {
        ErrorTextReading::Value(m) => m.abs(),
        ErrorTextReading::Enclosure { lo, hi } => lo.max(-hi),
        ErrorTextReading::Invalid => f64::NAN,
    }
}

/// **The least ε whose scaled box holds the extent a decided `margin`
/// (the bound less the extent) refused**, for the refusal's text, by the
/// farthest the margin reads it.
fn admitting(margin: MarginDiag, bound: f64, k: f64) -> f64 {
    let far = past_the_bound(margin).map_or(f64::NAN, |(_, far)| far);
    geom_core::tolerance::eps_admitting_extent(bound + far, k)
}

/// **The first of a carrier's stored points whose extent is definitely
/// past the box the run's rounding reach reads**: `None` where each
/// point, out to its radii along each axis, is within the session box
/// scaled by the reach over its diagonal, or within the band of it. The
/// bound is the one formula's
/// ([`geom_core::tolerance::stored_extent_bound`]) at the `(ε, K)` the
/// door's `band` is, which at the run's band (`Band::linear`) is the
/// run's; the door receives the run's tolerance through its band and
/// mints none. Every carrier kind answers through
/// [`geom::StoredExtent`], so this is the predicate's one home: a carrier
/// held about a point of the piece it serves lists only that point, and
/// a cone's apex is asked by its section's ruling sweep alone
/// (`geom::cover::stored`). An extent in the
/// band of the bound is within it. A finite extent the door cannot show
/// within the bound, at `Interval` one whose enclosure straddles the band's
/// edge, is refused as past it.
pub fn stored_past_reach<T: Decide>(
    extent: geom::StoredExtent<T>,
    band: Band,
) -> Option<PastReach> {
    extent
        .iter()
        .find_map(|stored| kept_past_reach(Kept::Extent(stored.what), stored.reach(), band))
}

/// **Whether what a carrier keeps reaches definitely past that box**
/// ([`stored_past_reach`]), of one stored length: `reach` is how far a stored
/// point's extent goes along an axis, or a radius or semi-axis by itself.
pub fn kept_past_reach<T: Decide>(what: Kept, reach: T, band: Band) -> Option<PastReach> {
    // A length that is no finite number is left to the checks that name
    // it. A body's: tier 3's check 1 refuses a poisoned datum
    // (`ValidationError::PoisonedSurfaceDatum`), and the box's cover a
    // carrier it cannot read (`geom::cover::Unknown::NonFinite`). A
    // profile's: the arc's consistency checks and its diameter's, none of
    // which reads one as definite.
    if !geom_core::is_finite_length(reach) {
        return None;
    }
    let width = band.stored_extent_width();
    let bound = width.get();
    // The bound is the band's own width, so it enters as the session
    // box does in `past_the_box_as`: a literal at `Sym`, where the
    // margin is a function of the extent and re-values with it.
    let margin = Margin::of(width.at::<T::Value>() - reach.without_tangent());
    match against(SessionBoxRead::StoredReach, margin, band) {
        Against::Within | Against::InBand => None,
        Against::Past(margin) | Against::Unshown(margin) => Some(PastReach {
            what,
            margin,
            bound,
            admitted_from: Some(admitting(margin, bound, band.k())),
        }),
    }
}

/// **Whether the door admits one stored point with the radii it keeps
/// about it**: [`stored_past_reach`] asked of that extent alone, the kind
/// of point left out because no admission reads it (it names a refusal,
/// and this answers none). The admission floor's family rows draw their
/// stored points by it, so a door that admits more widens their draws
/// (`test_utils::admission::Admits`).
#[must_use]
pub fn admits_stored<T: Decide>(point: Point3<T>, radii: T, band: Band) -> bool {
    stored_past_reach(
        geom::StoredExtent::one(geom::StoredPoint::Centre, point, radii),
        band,
    )
    .is_none()
}

/// **A reach the box decides**: one largest `|coordinate|` (any
/// [`Decide`] scalar, read by [`past_the_box_as`]), or a reach toward
/// each face of the box (topo's, decided face by face, so its refusal
/// names the faces). [`region_in_box`] reads either the same way.
pub trait BoxReach: Copy {
    /// What a refusal reports of a reach past the box.
    type Past;
    /// `name`'s decision on the box's extent less the reach: what is
    /// definitely past the box, `None` where nothing is.
    fn past_the_box<N: geom_core::decision::Names>(self, name: N, band: Band)
    -> Option<Self::Past>;
    /// Whether every reading the reach holds is a finite number.
    fn reads_finite(&self) -> bool;
}

impl<T: Decide> BoxReach for T {
    type Past = MarginDiag;

    fn past_the_box<N: geom_core::decision::Names>(
        self,
        name: N,
        band: Band,
    ) -> Option<MarginDiag> {
        past_the_box_as(name, self, band)
    }

    fn reads_finite(&self) -> bool {
        self.is_bounded()
    }
}

/// **The decision core**: a region whose cover reaches `cover` (its
/// largest `|coordinate|` or its reach toward each face of the box, a
/// [`BoxReach`]; or what has no cover) is in the box where that is not
/// definitely past it; otherwise `inside`, the same reach of points known
/// to lie on the region, decides which refusal it is. `inside` is read only where the cover does not decide.
/// An `inside` that is no finite number is no point past the box: moving
/// the geometry is no way through it, so the cover's refusal stands (the
/// limit, or what has no cover and why). This is the one rule; it is
/// applied twice because a fold's `max` poisons on NaN: [`edge_points_reach`]
/// drops each non-finite point before its fold, so one such point never
/// hides a finite one past the box, and this guard catches an `inside`
/// that is still not finite (a caller's own fold, such as topo's over a
/// body, which can reach `+∞`).
///
/// # Errors
///
/// The [`BoxRefusal`].
pub fn region_in_box<R: BoxReach, U>(
    cover: Result<R, U>,
    inside: impl FnOnce() -> R,
    band: Band,
) -> Result<(), BoxRefusal<U, R::Past>> {
    let unshown = match cover {
        Ok(reach) => match reach.past_the_box(SessionBoxRead::Reach, band) {
            None => return Ok(()),
            Some(margin) => BoxRefusal::Unshown { margin },
        },
        Err(what) => BoxRefusal::Uncovered(what),
    };
    let inside = inside();
    if !inside.reads_finite() {
        return Err(unshown);
    }
    match inside.past_the_box(SessionBoxRead::Point, band) {
        Some(margin) => Err(BoxRefusal::Point { margin }),
        None => Err(unshown),
    }
}

/// The largest `|coordinate|` of a cover: of its box along the world
/// axes ([`geom::cover::box_reach`]).
#[must_use]
pub fn cover_reach<T: Decide>(cover: &Cover<T>) -> T {
    geom::cover::box_reach(cover.box_in(&BoxAxes::World))
}

/// **Why an edge's region has no cover** ([`edge_cover`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EdgeUncovered {
    /// The carrier's own reading over the span refused.
    Carrier(geom::cover::Uncovered),
    /// An end is not a finite point.
    Ends,
}

impl EdgeUncovered {
    /// The refusal's cause, as a value: what certification's refusal
    /// carries ([`crate::CertifyError::SessionBoxUncovered`]).
    #[must_use]
    pub fn cause(&self) -> EdgeUncoveredCause {
        use geom::cover::{Entity, Unknown};
        match self {
            Self::Carrier(why) => {
                let unknowns = why.unknowns();
                let kind = unknowns
                    .first()
                    .map_or("unknown", |(entity, _)| match entity {
                        Entity::Surface(kind) => kind.name(),
                        Entity::Curve(kind) => kind.name(),
                    });
                let what = unknowns
                    .first()
                    .map_or(Unknown::NonFinite, |&(_, what)| what);
                EdgeUncoveredCause::Carrier {
                    kind,
                    what,
                    unbounded_only: why.unbounded_only(),
                }
            }
            Self::Ends => EdgeUncoveredCause::Ends,
        }
    }

    /// **This refusal's standing, by its cause** ([`EdgeUncoveredCause::refusal`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a stored-data fault and a mixed
    /// carrier refusal.
    pub fn refusal(&self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        self.cause().refusal()
    }
}

impl core::fmt::Display for EdgeUncovered {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Carrier(why) => write!(f, "the edge's carrier has {why}"),
            Self::Ends => f.write_str("an end vertex of the edge is not a finite point"),
        }
    }
}

/// **Why an edge has no cover, as a value** ([`EdgeUncovered::cause`]):
/// the carrier's kind and the first thing not known of it, or an end
/// that is not a finite point. A carrier refusal can name several
/// unknowns; the value shows the first (its `kind` and `what`, which is
/// all the message names) and stands for all of them (`unbounded_only`
/// is read over every one, and decides [`EdgeUncoveredCause::refusal`]), so
/// a mixed refusal shows one cause and aborts as the mix it is. An
/// edge's cause; a face's is topo's `UncoveredCause`, which names what
/// of a face's surface, boundary or description has no cover.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeUncoveredCause {
    /// The carrier's reading over the span refused.
    Carrier {
        /// The kind of the first entity not known, by name.
        kind: &'static str,
        /// The first thing not known about it, the one shown.
        what: geom::cover::Unknown,
        /// Whether every unknown, not only the one shown, is an
        /// unbounded locus.
        unbounded_only: bool,
    },
    /// An end is not a finite point.
    Ends,
}

impl EdgeUncoveredCause {
    /// **The standing of an edge with no cover, by its cause**
    /// ([`geom_core::ladder::Refusal`]): a carrier whose every unknown is
    /// an unbounded locus is a reading not built (row 2), a limit; a
    /// control net carrying poison, a datum that is not a finite number
    /// and an end that is not a finite point are stored-data faults
    /// (row 4), and a carrier refusal that mixes the two classes aborts
    /// until it is split.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a stored-data fault and a mixed
    /// carrier refusal.
    pub fn refusal(self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        match self {
            Self::Carrier {
                unbounded_only: true,
                ..
            } => Ok(geom_core::ladder::Refusal::Limit),
            Self::Carrier { .. } | Self::Ends => Err(geom_core::ladder::Aborts),
        }
    }
}

impl core::fmt::Display for EdgeUncoveredCause {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        use geom::cover::Unknown;
        match self {
            Self::Carrier { kind, what, .. } => {
                let what = match what {
                    Unknown::Unbounded => "its locus is unbounded",
                    Unknown::PoisonedNet => "its control net bounds no region",
                    Unknown::NonFinite => "a datum of it is not a finite number",
                };
                write!(
                    f,
                    "the edge's {kind} carrier has no cover over its span: {what}"
                )
            }
            Self::Ends => f.write_str("an end vertex of the edge is not a finite point"),
        }
    }
}

/// **An edge's region, read from outside**: a straight edge's is the
/// segment between its two `ends`, and a curved one's is `carrier`'s cover
/// over `span` hulled with them. The one construction of an edge's cover:
/// certification's ask ([`edge_in_box`]) and topo's every reader of an
/// edge's cover (`topo::cover::edge_cover_over`) build it here. An edge's
/// span is [`crate::EdgeCurve::cover_span`], but for certification's ask,
/// which is put before the turn is stored and reads the window.
///
/// **A straight edge runs from vertex to vertex**, and its stored line is not
/// in its cover. That line passes the two to the band's zero, which
/// certification's endpoint check decides. Over a box the line's own far end,
/// a direction times a length that both hold the box, reads three times as
/// wide as the vertex it stands on.
///
/// # Errors
///
/// [`EdgeUncovered`]: the carrier's reading refused, or an end is not a
/// finite point.
pub fn edge_cover<T: geom_core::spline::SpanLocate>(
    carrier: &Curve3<T>,
    span: impl Into<CoverSpan<T>>,
    (a, b): (Point3<T>, Point3<T>),
) -> Result<Cover<T>, EdgeUncovered> {
    let arc = carrier.cover_over(span).map_err(EdgeUncovered::Carrier)?;
    if carrier.as_line().is_some() {
        return Cover::segment(a, b).ok_or(EdgeUncovered::Ends);
    }
    let ends = Cover::points(vec![a, b]).ok_or(EdgeUncovered::Ends)?;
    Ok(arc.hull(ends))
}

/// **An edge's region, read from inside**: the largest `|coordinate|`
/// of points known to lie on it, its two `ends` and its carrier's own
/// points over `span` ([`crate::edge_coordinate_along_below`] toward
/// each of the box's six faces, which reads `cover`'s box where it is the
/// edge's own coordinate range). A point that is not
/// finite reads nothing, so it never hides another point past the box;
/// with none finite the reach is zero, past nothing. That is
/// [`region_in_box`]'s rule (no non-finite read is a point past the box)
/// applied point by point, which the core cannot do on the folded value.
/// Certification's ask reads it, through [`edge_in_box`], its one
/// caller. The finished-body fold (`topo::session_box`) reads an edge's
/// own points toward each face of the box itself (its `edge_walls`, over
/// [`crate::edge_coordinate_along_below`] as here), its ends as the body's
/// vertices.
#[must_use]
pub fn edge_points_reach<T: Decide>(
    carrier: &Curve3<T>,
    span: (T, T),
    (a, b): (Point3<T>, Point3<T>),
    cover: Option<&Cover<T>>,
) -> T {
    let origin = Point3::origin();
    let on_it = crate::edge_coordinate_along_below(
        carrier,
        span,
        cover.map(|c| c.box_in(&BoxAxes::World)),
        [
            &|p: Point3<T>| p.x,
            &|p| -p.x,
            &|p| p.y,
            &|p| -p.y,
            &|p| p.z,
            &|p| -p.z,
        ],
    )
    .into_iter()
    .fold(T::zero(), T::max);
    [on_it, (a - origin).norm_inf(), (b - origin).norm_inf()]
        .into_iter()
        .filter(|&x| geom_core::is_finite_length(x))
        .fold(T::zero(), T::max)
}

/// **An edge's region in the box**: `carrier` over `span` with its two
/// `ends`, read from outside as its cover ([`edge_cover`]) and from
/// inside off the points known to lie on it ([`edge_points_reach`]).
///
/// # Errors
///
/// The [`BoxRefusal`]: [`BoxRefusal::Point`] where a finite point of the
/// edge is past the box, whether or not the edge has a cover;
/// [`BoxRefusal::Uncovered`] with its cause where it has none and no
/// finite point of it is past the box.
pub fn edge_in_box<T: Decide>(
    carrier: &Curve3<T>,
    span: (T, T),
    ends: (Point3<T>, Point3<T>),
    band: Band,
) -> Result<(), BoxRefusal<EdgeUncovered>> {
    // cover-reader: refuses — the edge's own cover, the session box's outside read at its certification: a looser one refuses as a limit (SessionBoxUnshown) an edge that lies in the box, never as past it, since past the box is read off points on the edge (edge_points_reach)
    let cover = edge_cover(carrier, ParamWindow::new(span.0, span.1), ends);
    region_in_box(
        cover.as_ref().map(cover_reach).map_err(Clone::clone),
        || edge_points_reach(carrier, span, ends, cover.as_ref().ok()),
        band,
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::{Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The half-extent of the box the run's stored extents are asked
    /// against, at the run's band.
    fn bound() -> f64 {
        geom_core::tolerance::stored_extent_bound(band().zero(), band().k())
    }

    /// A point whose largest `|coordinate|` is `d`, on `x`, with the other
    /// two inside it.
    fn out(d: f64) -> Point3<f64> {
        Point3::new(d, -0.5 * d, 0.25 * d)
    }

    fn frame(o: Point3<f64>) -> geom::Frame<f64> {
        geom::Frame::new(o, Vec3::unit_z(), Vec3::unit_x())
    }

    fn size(x: f64) -> geom_core::Size<f64> {
        geom_core::Size::new(x).unwrap()
    }

    /// What the door refuses of `extent`, by which stored point.
    fn past<T: Decide>(extent: geom::StoredExtent<T>) -> Option<geom::StoredPoint> {
        stored_past_reach(extent, band()).map(|p| match p.what {
            Kept::Extent(what) => what,
            what @ (Kept::Radius | Kept::SemiAxis) => panic!("an extent, not {what:?}"),
        })
    }

    /// **Every carrier kind's stored extent is asked against the scaled
    /// box** (the geom-core README, "Stored lengths"): each kind whose
    /// stored point, out to its radii along an axis, reaches 1% past the
    /// bound is refused, naming that point, and at 1% inside it is not;
    /// the radii are each kind's own (a cylinder's, a spheroid's greater, a torus's major and
    /// minor summed, a spindle's, an ellipse's larger semi-axis, a
    /// spiric's torus's), and a spiric's plane is asked at its stand-off.
    /// A line's origin is stood farthest out along each axis in turn, either
    /// way. *Breaks if* a coordinate goes unread, if a kind's point or one
    /// of its radii does (the refusal is gone, or names another point), if the radii are read
    /// along the diagonal or one at a time rather than summed along an
    /// axis, or if the door's bound is not the scaled box's by 1% or more.
    #[test]
    fn every_carrier_kinds_stored_extent_is_asked_against_the_scaled_box() {
        use geom::StoredPoint::{AxisPoint, Centre, LineOrigin, PlaneOrigin, SpiricPlane};
        let tol = Tol::witness();
        let (far, near) = (1.01 * bound(), 0.99 * bound());
        let at = move |d: f64| frame(out(d));
        let r = move |x: f64| geom::Radius::fixture(x, tol);
        type Kind = (
            &'static str,
            geom::StoredPoint,
            Box<dyn Fn(f64) -> geom::StoredExtent<f64>>,
        );
        let line_from = |p: fn(f64) -> Point3<f64>| {
            Box::new(move |d| {
                Curve3::Line(geom::Line {
                    origin: p(d),
                    dir: geom_core::UnitVec3::exact_x(),
                })
                .stored_extent()
            })
        };
        let kinds: Vec<Kind> = vec![
            (
                "line origin farthest along -x",
                LineOrigin,
                line_from(|d| Point3::new(-d, 0.25 * d, 0.5 * d)),
            ),
            (
                "line origin farthest along y",
                LineOrigin,
                line_from(|d| Point3::new(0.25 * d, d, -0.5 * d)),
            ),
            (
                "line origin farthest along -y",
                LineOrigin,
                line_from(|d| Point3::new(0.5 * d, -d, 0.25 * d)),
            ),
            (
                "line origin farthest along z",
                LineOrigin,
                line_from(|d| Point3::new(-0.5 * d, 0.25 * d, d)),
            ),
            (
                "line origin farthest along -z",
                LineOrigin,
                line_from(|d| Point3::new(0.25 * d, -0.5 * d, -d)),
            ),
            (
                "plane origin",
                PlaneOrigin,
                Box::new(move |d| geom::Surface::Plane { frame: at(d) }.stored_extent()),
            ),
            (
                "cylinder axis point with its radius",
                AxisPoint,
                Box::new(move |d| {
                    geom::Surface::Cylinder {
                        frame: at(0.5 * d),
                        radius: r(0.5 * d),
                    }
                    .stored_extent()
                }),
            ),
            (
                "sphere centre with its radius",
                Centre,
                Box::new(move |d| {
                    geom::Surface::Sphere {
                        frame: at(0.75 * d),
                        radius: r(0.25 * d),
                    }
                    .stored_extent()
                }),
            ),
            (
                "spheroid centre with its equatorial radius",
                Centre,
                Box::new(move |d| {
                    geom::Surface::Spheroid {
                        frame: at(0.5 * d),
                        radii: geom::SpheroidRadii::fixture(0.5 * d, 1.0, tol),
                    }
                    .stored_extent()
                }),
            ),
            (
                "spheroid centre with its polar radius",
                Centre,
                Box::new(move |d| {
                    geom::Surface::Spheroid {
                        frame: at(0.5 * d),
                        radii: geom::SpheroidRadii::fixture(1.0, 0.5 * d, tol),
                    }
                    .stored_extent()
                }),
            ),
            (
                "torus centre with both radii",
                Centre,
                Box::new(move |d| {
                    geom::Surface::Torus {
                        frame: at(0.5 * d),
                        ring: geom::RingTorus::fixture(0.3 * d, 0.2 * d, tol),
                    }
                    .stored_extent()
                }),
            ),
            (
                "spindle centre with both radii",
                Centre,
                Box::new(move |d| {
                    geom::Surface::Spindle {
                        frame: at(0.5 * d),
                        sheet: geom::SpindleSheet::fixture(0.2 * d, 0.3 * d, tol),
                    }
                    .stored_extent()
                }),
            ),
            (
                "line origin",
                LineOrigin,
                Box::new(move |d| {
                    Curve3::Line(geom::Line {
                        origin: out(d),
                        dir: geom_core::UnitVec3::exact_x(),
                    })
                    .stored_extent()
                }),
            ),
            (
                "circle centre with its radius",
                Centre,
                Box::new(move |d| {
                    Curve3::Circle(geom::Circle::new(at(0.5 * d), size(0.5 * d))).stored_extent()
                }),
            ),
            (
                "ellipse centre with its first semi-axis",
                Centre,
                Box::new(move |d| {
                    Curve3::Ellipse(geom::Ellipse::new(at(0.5 * d), size(0.5 * d), size(1.0)))
                        .stored_extent()
                }),
            ),
            (
                "ellipse centre with its second semi-axis",
                Centre,
                Box::new(move |d| {
                    Curve3::Ellipse(geom::Ellipse::new(at(0.5 * d), size(1.0), size(0.5 * d)))
                        .stored_extent()
                }),
            ),
            (
                "spiric centre with its torus's radii",
                Centre,
                Box::new(move |d| {
                    Curve3::Spiric {
                        frame: at(0.5 * d),
                        ring: geom::RingTorus::fixture(0.3 * d, 0.2 * d, tol),
                        offset: 0.0,
                    }
                    .stored_extent()
                }),
            ),
            (
                "spiric plane at its stand-off",
                SpiricPlane,
                Box::new(move |d| {
                    Curve3::Spiric {
                        frame: frame(Point3::origin()),
                        ring: geom::RingTorus::fixture(3.0, 1.0, tol),
                        offset: d,
                    }
                    .stored_extent()
                }),
            ),
        ];
        for (what, point, kind) in &kinds {
            assert_eq!(
                past(kind(far)),
                Some(*point),
                "{what} reaching 1% past the bound ({far:e} m): refused naming {point:?}"
            );
            assert_eq!(
                past(kind(near)),
                None,
                "{what} reaching 1% inside the bound ({near:e} m) is read"
            );
        }
    }

    /// **The recourse follows the point refused**: radii to shorten are
    /// named for a point that keeps some, and not for a plane's or a line's
    /// origin; the overshoot and the bound print in one format. *Breaks
    /// if* one recourse serves every kind.
    #[test]
    fn the_recourse_names_radii_only_where_the_point_keeps_some() {
        let far = out(2.0 * bound());
        let refused = |e| stored_past_reach(e, band()).unwrap();
        let line = refused(
            Curve3::Line(geom::Line {
                origin: far,
                dir: geom_core::UnitVec3::exact_x(),
            })
            .stored_extent(),
        );
        let circle =
            refused(Curve3::Circle(geom::Circle::new(frame(far), size(1.0))).stored_extent());
        assert!(!line.recourse().contains("radii"), "{}", line.recourse());
        assert!(circle.recourse().contains("shorter radii"));
        for r in [line, circle] {
            assert!(r.recourse().contains("last resort"), "{}", r.recourse());
        }
        let said = line.to_string();
        let number = format!("{:.4e}", bound());
        assert_eq!(said.matches(&number).count(), 2, "{number} twice: {said}");
    }

    /// **A cone's apex is not asked** (the geom-core README, "Stored
    /// lengths"): a cone whose apex stands ten times the bound out is
    /// read. *Breaks if* the door asks the apex.
    #[test]
    fn a_cones_apex_is_not_asked() {
        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            frame(out(10.0 * bound())),
            geom::ConeSlope::fixture_half_angle(0.3),
        ));
        assert_eq!(past(cone.stored_extent()), None);
    }

    /// **A carrier held about a point of its piece is asked that point
    /// alone; one held about its centre, with its radii**: an ellipse
    /// held on its arc at the origin with semi-axes twice the bound is
    /// read, and the same ellipse held at its centre is refused by its
    /// centre's extent. Held on its arc with the anchor itself past the
    /// bound, it is refused by the anchor. *Breaks if* a carrier held
    /// about a point of its piece is refused by the lengths it holds about
    /// that point, or if the held point goes unread.
    #[test]
    fn a_carrier_held_about_a_point_of_its_piece_is_asked_that_point_alone() {
        use geom::StoredPoint::{Anchor, Centre};
        let far = 2.0 * bound();
        let anchored = |o: Point3<f64>| {
            Curve3::ellipse_anchored(
                o,
                Vec3::unit_z(),
                Vec3::unit_x(),
                (size(far), size(far / 2.0)),
            )
            .unwrap()
        };
        assert_eq!(
            past(anchored(Point3::origin()).stored_extent()),
            None,
            "held on its arc at the origin"
        );
        let centred = Curve3::Ellipse(geom::Ellipse::new(
            frame(Point3::origin()),
            size(far),
            size(far / 2.0),
        ));
        assert_eq!(
            past(centred.stored_extent()),
            Some(Centre),
            "held at its centre"
        );
        assert_eq!(
            past(anchored(out(far)).stored_extent()),
            Some(Anchor),
            "its anchor past the bound"
        );
    }

    fn line(a: Point3<f64>, b: Point3<f64>) -> (Curve3<f64>, (f64, f64)) {
        let (line, len) = geom::Line::chord(a, b);
        (Curve3::Line(line), (0.0, len))
    }

    /// **A straight edge's cover is no wider than its vertices**: an edge a
    /// metre and a half long, along no axis, whose far end is a box 1e-4 wide,
    /// read at a point 3e-5 past that box, is clear of the point. Red with the
    /// stored line's own far end in the cover, twice as wide as the vertex.
    /// `kitchen_sink#v18` is the document that needs it.
    #[test]
    fn a_straight_edges_cover_is_no_wider_than_its_vertices() {
        use geom_core::{Interval, Real as _, test_support::RawEnds as _};
        let at = |x, y| Point3::new(x, y, Interval::from_f64(0.0));
        let ends = (
            at(Interval::from_f64(0.0), Interval::from_f64(0.0)),
            at(
                Interval::from_bounds(0.9 - 3e-5, 0.9 + 3e-5),
                Interval::from_bounds(1.2 - 4e-5, 1.2 + 4e-5),
            ),
        );
        let (line, length) = geom::Line::chord(ends.0, ends.1);
        let past = at(
            Interval::from_f64(0.9 + 5.5e-5),
            Interval::from_f64(1.2 + 6e-5),
        );
        assert!(
            (line.at(length) - past).norm().lo() == 0.0,
            "the premise: the line's own far end reaches the point"
        );
        let cover = edge_cover(
            &Curve3::Line(line),
            ParamWindow::new(Interval::from_f64(0.0), length),
            ends,
        )
        .unwrap();
        let (near, _) = cover.distance_range(&geom::cover::Site::Point(past));
        assert!(near.lo() > 3e-5, "{near:?}");
    }

    /// **An edge is read with its ends, its carrier over its span, and
    /// nothing else.** A segment from the origin to 1001 m is past the
    /// box by a point (its end), by 1 m; one to 999 m is in it. A short
    /// segment whose carrier's origin is stored 1e5 m out but whose span
    /// stands at the origin is in it: the box reads the region, never a
    /// carrier's stored terms. *Breaks if* the stored origin is read, or
    /// if the box's edge moves (the ends are pinned by the next row).
    #[test]
    fn an_edge_is_read_over_its_span_with_its_ends() {
        let o = Point3::origin();
        let (far, span) = line(o, Point3::new(1001.0, 0.0, 0.0));
        let Err(BoxRefusal::Point { margin }) =
            edge_in_box(&far, span, (o, Point3::new(1001.0, 0.0, 0.0)), band())
        else {
            panic!("an end 1 m past the box is a point past it");
        };
        assert!(margin.readable_below_zero().to_string().starts_with('1'));
        let (near, span) = line(o, Point3::new(999.0, 0.0, 0.0));
        assert_eq!(
            edge_in_box(&near, span, (o, Point3::new(999.0, 0.0, 0.0)), band()),
            Ok(())
        );
        let stored = Curve3::line(Point3::new(1e5, 0.0, 0.0), geom_core::UnitVec3::exact_x());
        let ends = (Point3::origin(), Point3::new(1.0, 0.0, 0.0));
        assert_eq!(
            edge_in_box(&stored, (-1e5, -1e5 + 1.0), ends, band()),
            Ok(())
        );
    }

    /// **An end alone past the box refuses**: a segment in the box whose
    /// stated end vertex stands 2 km out (no residual has yet been read
    /// that would refuse the pair) is past the box by that point. *Breaks
    /// if* the ends are left out of the edge's region.
    #[test]
    fn an_end_past_the_box_refuses() {
        let o = Point3::origin();
        let (carrier, span) = line(o, Point3::new(1.0, 0.0, 0.0));
        let far_end = Point3::new(2e3, 0.0, 0.0);
        assert!(matches!(
            edge_in_box(&carrier, span, (o, far_end), band()),
            Err(BoxRefusal::Point { .. })
        ));
    }

    /// **A cover alone past the box is a limit, not a finding**: the
    /// core given a cover past the box and points inside it refuses as
    /// [`BoxRefusal::Unshown`]; given points past it too, as
    /// [`BoxRefusal::Point`]; and given no cover and points inside, as
    /// [`BoxRefusal::Uncovered`]. *Breaks if* the limit is refused as
    /// past the box, or the cover's verdict is skipped.
    #[test]
    fn a_cover_alone_past_the_box_is_a_limit() {
        let b = band();
        assert!(matches!(
            region_in_box::<f64, ()>(Ok(1.5e3), || 900.0, b),
            Err(BoxRefusal::Unshown { .. })
        ));
        assert!(matches!(
            region_in_box::<f64, ()>(Ok(1.5e3), || 1.2e3, b),
            Err(BoxRefusal::Point { .. })
        ));
        assert_eq!(
            region_in_box::<f64, &str>(Err("face"), || 900.0, b),
            Err(BoxRefusal::Uncovered("face"))
        );
        let mut read = false;
        assert_eq!(
            region_in_box::<f64, ()>(
                Ok(999.0),
                || {
                    read = true;
                    2e3
                },
                b
            ),
            Ok(())
        );
        assert!(!read, "a cover in the box decides alone");
    }

    /// **A circle arc's far side is read, not only its ends**: a half
    /// circle of radius 600 m centred 500 m out, from (500, 600) to
    /// (500, −600) through (1100, 0), has both ends in the box and its
    /// middle 100 m past it. *Breaks if* the inside read takes the ends
    /// alone.
    #[test]
    fn an_arcs_bulge_past_the_box_is_a_point_past_it() {
        let c = Point3::new(500.0, 0.0, 0.0);
        let arc = Curve3::circle(
            c,
            Vec3::unit_z(),
            geom_core::Size::fixture(600.0),
            Vec3::unit_x(),
        );
        let span = (-core::f64::consts::FRAC_PI_2, core::f64::consts::FRAC_PI_2);
        let ends = (arc.eval(span.0), arc.eval(span.1));
        let Err(BoxRefusal::Point { margin }) = edge_in_box(&arc, span, ends, band()) else {
            panic!("the arc's middle is 100 m past the box");
        };
        assert!(margin.readable_below_zero().to_string().starts_with("100"));
    }

    /// The five certification doors on one spec and its ends: `certify`,
    /// `certify_stated`, `attach`, and `recertify`,
    /// `recertify_stated` of `held`.
    fn every_door(
        spec: &crate::EdgeCurveSpec<f64>,
        held: &crate::EdgeCurve<f64>,
        (a, b): (Point3<f64>, Point3<f64>),
    ) -> [Result<(), crate::CertifyError>; 5] {
        use crate::{EdgeCurve, NurbsLane};
        let lever = || crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0));
        let lane = NurbsLane::certified;
        [
            EdgeCurve::certify(
                spec.clone(),
                a,
                b,
                |_| Err(crate::SurfaceMiss::Stale),
                lever(),
                band(),
                lane(),
            )
            .map(drop),
            EdgeCurve::certify_stated(
                spec.clone(),
                a,
                b,
                |_| Err(crate::SurfaceMiss::Stale),
                lever(),
                band(),
                lane(),
                None,
            )
            .map(drop),
            EdgeCurve::attach(
                spec.clone(),
                a,
                b,
                |_| Err(crate::SurfaceMiss::Stale),
                lever(),
                band(),
                None,
                &[],
            )
            .map(drop),
            held.recertify(
                a,
                b,
                |_| Err(crate::SurfaceMiss::Stale),
                lever(),
                band(),
                lane(),
            )
            .map(drop),
            held.recertify_stated(
                a,
                b,
                |_| Err(crate::SurfaceMiss::Stale),
                lever(),
                band(),
                lane(),
                None,
            )
            .map(drop),
        ]
    }

    /// **Every certification door asks the box first, of the edge with its
    /// ends.** A line edge 2 km out whose stated end misses its carrier by
    /// a metre: each of the five doors (`certify`, `certify_stated`,
    /// `attach`, `recertify`, `recertify_stated`) refuses it as
    /// [`crate::CertifyError::OutsideSessionBox`], not as the endpoint
    /// residual a check after the box would read. The same edge moved home
    /// (by `EdgeCurve::carried`, the image a move holds) certifies at each
    /// door with its true ends, and with an end 2 km out refuses as past
    /// the box: the ends are read, not only the carrier. *Breaks if* the
    /// ask is dropped at one door, moved after the residuals, or reads the
    /// carrier without its ends.
    #[test]
    fn every_certification_door_asks_the_box_before_any_residual() {
        use crate::{CertifyError, EdgeCurve, EdgeCurveSpec};
        let (p, q) = (Point3::new(2e3, 0.0, 0.0), Point3::new(2e3 + 1.0, 0.0, 0.0));
        let home = EdgeCurve::certify(
            EdgeCurveSpec::line_between(Point3::origin(), Point3::new(1.0, 0.0, 0.0)),
            Point3::origin(),
            Point3::new(1.0, 0.0, 0.0),
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            crate::NurbsLane::certified(),
        )
        .unwrap();
        let far = home.carried(
            crate::StatedCurve::new(Curve3::line(
                Point3::new(2e3, 0.0, 0.0),
                geom_core::UnitVec3::exact_x(),
            )),
            home.description().clone(),
            home.authority(),
        );
        let missed = Point3::new(2e3 + 1.0, 1.0, 0.0);
        for (door, got) in every_door(&EdgeCurveSpec::line_between(p, q), &far, (p, missed))
            .into_iter()
            .enumerate()
        {
            assert!(
                matches!(got, Err(CertifyError::OutsideSessionBox { .. })),
                "door {door}: the box's refusal before the endpoint residual: {got:?}"
            );
        }
        let (o, x) = (Point3::origin(), Point3::new(1.0, 0.0, 0.0));
        let spec = EdgeCurveSpec::line_between(o, x);
        for (door, got) in every_door(&spec, &home, (o, x)).into_iter().enumerate() {
            assert!(
                got.is_ok(),
                "door {door}: an edge at home certifies: {got:?}"
            );
        }
        for (door, got) in every_door(&spec, &home, (o, Point3::new(2e3, 0.0, 0.0)))
            .into_iter()
            .enumerate()
        {
            assert!(
                matches!(got, Err(CertifyError::OutsideSessionBox { .. })),
                "door {door}: an end 2 km out is past the box: {got:?}"
            );
        }
    }

    /// The degree-2 spline through `p0`, `p1` (its middle control) and
    /// `p2` over `[0, 1]`.
    fn quadratic(p0: Point3<f64>, p1: Point3<f64>, p2: Point3<f64>) -> Curve3<f64> {
        let knots =
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(knots, vec![p0, p1, p2], vec![1.0; 3]).unwrap(),
        ))
    }

    /// **An end alone past the box is read from inside, whatever the
    /// carrier**: a spline in the box (its cover not the edge's own, so
    /// the inside read is its samples) with a stated end 2 km out is past
    /// the box by that end, not a limit. *Breaks if* the inside read drops
    /// the ends (on a line or an arc the cover's box already holds them).
    #[test]
    fn a_splines_end_alone_past_the_box_is_a_point_past_it() {
        let o = Point3::origin();
        let carrier = quadratic(o, Point3::new(0.5, 0.5, 0.0), Point3::new(1.0, 0.0, 0.0));
        let got = edge_in_box(
            &carrier,
            (0.0, 1.0),
            (o, Point3::new(2e3, 0.0, 0.0)),
            band(),
        );
        assert!(matches!(got, Err(BoxRefusal::Point { .. })), "{got:?}");
    }

    /// **An inside read that is no finite number is no point past the
    /// box**: a cover reaching 2 km is the limit, and one with no cover
    /// says why, when the points read `+∞` or NaN, never past the box by
    /// them. *Breaks if* a non-finite inside read is decided against the
    /// box, so an infinite vertex reads as geometry a move could bring in.
    #[test]
    fn an_inside_read_past_every_number_leaves_the_covers_refusal() {
        for inside in [f64::INFINITY, f64::NAN] {
            let got = region_in_box::<f64, ()>(Ok(2e3), || inside, band());
            assert!(
                matches!(got, Err(BoxRefusal::Unshown { .. })),
                "{inside}: {got:?}"
            );
            let got = region_in_box::<f64, ()>(Err(()), || inside, band());
            assert_eq!(got, Err(BoxRefusal::Uncovered(())), "{inside}");
        }
    }

    /// **A point that is not finite hides no other point past the box**:
    /// a line over 5 km from the origin, its start stated as NaN, has no
    /// cover (by its ends), and its inside read skips the NaN end and
    /// finds the far one, so it is past the box by it, about 4 km, not an
    /// edge with no cover. *Breaks if* a non-finite point poisons the
    /// inside read ([`Real::max`](geom_core::Real::max) propagates NaN).
    #[test]
    fn a_nan_end_beside_an_end_5_km_out_is_past_the_box_by_the_far_end() {
        let far = Point3::new(5e3, 0.0, 0.0);
        let (line, span) = line(Point3::origin(), far);
        let nan = Point3::new(f64::NAN, 0.0, 0.0);
        let got = edge_in_box(&line, span, (nan, far), band());
        let Err(BoxRefusal::Point { margin }) = got else {
            panic!("the far end is past the box: {got:?}");
        };
        assert!(
            margin.readable_below_zero().to_string().starts_with('4'),
            "{got:?}"
        );
    }

    /// **Geometry within the band of the box's edge is in it, and past
    /// the band is past it**: a segment ending half a band's zero beyond
    /// 1 km, or as far short of it, is in the box; one ending ten band
    /// widths beyond it is past it, by that end. *Breaks if* a margin the
    /// band reads as zero refuses.
    #[test]
    fn the_boxs_edge_is_read_in_the_band() {
        let o = Point3::origin();
        let band = band();
        let at = |x: f64| {
            let (carrier, span) = line(o, Point3::new(x, 0.0, 0.0));
            edge_in_box(&carrier, span, (o, Point3::new(x, 0.0, 0.0)), band)
        };
        for x in [1e3 - 0.5 * band.zero(), 1e3 + 0.5 * band.zero()] {
            assert_eq!(
                at(x),
                Ok(()),
                "an end at {x} m is within the band of the box's edge"
            );
        }
        let past = 1e3 + 10.0 * band.escalate();
        assert!(
            matches!(at(past), Err(BoxRefusal::Point { .. })),
            "an end at {past} m is past the box: {:?}",
            at(past)
        );
    }

    /// **An ellipse arc whose crest alone is past the box is a point past
    /// it**: an arc of semi-axis `1000.003 m` about the origin whose span
    /// straddles its crest between two of its sixteen samples (each short
    /// of the box) reads its cover's box, which is the arc's own coordinate
    /// range (its support along each axis is the arc's exact extent), so
    /// its crest is 3 mm past the box. *Breaks if* the inside read of an
    /// ellipse is its samples alone, which call the arc a limit.
    #[test]
    fn an_ellipses_crest_between_its_samples_is_a_point_past_the_box() {
        let carrier = Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(1000.003),
            geom_core::Size::fixture(1.0),
        ));
        let span = (-0.03, 0.037);
        let ends = (carrier.eval(span.0), carrier.eval(span.1));
        let got = edge_in_box(&carrier, span, ends, band());
        let Err(BoxRefusal::Point { margin }) = got else {
            panic!("the crest is past the box: {got:?}");
        };
        let past = margin.readable_below_zero().to_string();
        assert!(past.starts_with("0.003"), "3 mm past the box: {past}");
    }

    /// **A limit at certification ends as the gate's does, at the three
    /// minting doors**: a quadratic spline whose curve peaks 995 m out
    /// while the net of the piece about its peak reaches past 1 km (the
    /// cover is the net met with the pieces' nets, four to a window) is
    /// the box's limit, [`crate::CertifyError::SessionBoxUnshown`], at
    /// `certify`, `certify_stated` and `attach`, before any
    /// check, and ends in the box's one recourse. The two recertifying
    /// doors are not asked here: they read a held edge, and a spline
    /// carrier on a line's description certifies nowhere (`Unimplemented`),
    /// so no held spline edge can be minted in this crate's rows; they run
    /// the same check 0, which
    /// `every_certification_door_asks_the_box_before_any_residual` pins
    /// at all five. *Breaks if* the limit is admitted at a minting door,
    /// or ends otherwise.
    #[test]
    fn a_splines_cover_alone_past_the_box_is_the_limit_at_the_three_minting_doors() {
        use crate::{CertifyError, EdgeCurveSpec};
        let o = Point3::origin();
        let carrier = quadratic(o, Point3::new(1990.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0));
        let (t0, t1) = (0.0, 0.9);
        let (a, b) = (carrier.eval(t0), carrier.eval(t1));
        let spec = EdgeCurveSpec {
            carrier: crate::StatedCurve::new(carrier.clone()),
            param_start: t0,
            param_end: t1,
            ..EdgeCurveSpec::line_between(a, b)
        };
        let held = crate::EdgeCurve::certify(
            EdgeCurveSpec::line_between(o, Point3::new(1.0, 0.0, 0.0)),
            o,
            Point3::new(1.0, 0.0, 0.0),
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            band(),
            crate::NurbsLane::certified(),
        )
        .unwrap();
        let minting = 3;
        for (door, got) in every_door(&spec, &held, (a, b))
            .into_iter()
            .enumerate()
            .take(minting)
        {
            let Err(e @ CertifyError::SessionBoxUnshown { .. }) = got else {
                panic!("door {door}: the box's limit: {got:?}");
            };
            assert_eq!(
                e.ending(crate::recourse::Reading::Build),
                Some(SESSION_BOX_RECOURSE.to_owned()),
                "door {door}"
            );
        }
    }

    /// **The scaled box is read at its edge, in its band and just past
    /// it**: a circle at the origin whose radius is two escalation widths
    /// inside the bound is read, half a width past it is in the band and
    /// read, and two widths past it is refused naming the centre. *Breaks
    /// if* the door's bound moves by more than about a width either way,
    /// or if an extent in the band of the bound is refused.
    #[test]
    fn the_scaled_box_is_read_at_its_edge_and_in_its_band() {
        let (r, w) = (bound(), band().escalate());
        assert!(
            r + 0.5 * w > r && r - 2.0 * w < r,
            "the band's width ({w:e} m) is representable at the bound ({r:e} m)"
        );
        let circle = |radius: f64| {
            Curve3::Circle(geom::Circle::new(frame(Point3::origin()), size(radius))).stored_extent()
        };
        assert_eq!(
            past(circle(r - 2.0 * w)),
            None,
            "two widths inside the bound"
        );
        assert_eq!(past(circle(r + 0.5 * w)), None, "in the band of the bound");
        assert_eq!(
            past(circle(r + 2.0 * w)),
            Some(geom::StoredPoint::Centre),
            "two widths past the bound"
        );
    }

    /// **A finite extent the door cannot show within the bound is refused
    /// as past it, named**: at `Interval`, a sphere at the origin whose
    /// radius encloses the bound two band widths either side of it (an
    /// enclosure across the band's edge). A plane whose stored origin is
    /// no finite number is left to the datum checks, which name it (tier
    /// 3's check 1, `check_1_names_the_analytic_datum_that_describes_no_locus`).
    /// *Breaks if* the door admits a straddle, or takes a poisoned datum
    /// from the check that names it.
    #[test]
    fn an_extent_not_shown_within_the_bound_is_refused_as_past_it() {
        for bad in [f64::NAN, f64::INFINITY] {
            let plane = geom::Surface::Plane {
                frame: frame(Point3::new(bad, 0.0, 0.0)),
            };
            assert_eq!(
                past(plane.stored_extent()),
                None,
                "a plane whose origin is {bad} is the datum check's to name"
            );
        }
        let (r, w) = (bound(), band().escalate());
        let sphere = geom::Surface::Sphere {
            frame: frame(Point3::origin()),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        let wide = |x: f64| {
            let spread = if x == r { 2.0 * w } else { 0.0 };
            geom_core::Interval::from_bounds(x - spread, x + spread)
        };
        let lifted: geom::Surface<geom_core::Interval> =
            sphere.fixture_at(geom_core::lift::Stated(wide));
        assert_eq!(
            past(lifted.stored_extent()),
            Some(geom::StoredPoint::Centre),
            "a radius enclosing the bound ±2 band widths"
        );
    }

    /// **The ε a refusal names reads what it refused**, by the farthest its
    /// enclosure reaches: a sphere at the origin of radius twice the bound,
    /// at `f64`, and at `Interval` a radius enclosing the bound out to
    /// three times it, whose nearest end is inside the box already. Each is
    /// refused, admitted at the ε its sentence names, and refused at nine
    /// tenths of it; and so is a sphere a part in 1000 past the bound, whose
    /// ε a rounding to the nearest would print as the run's own. *Breaks if*
    /// the refusal reads its margin's sign or its nearer end for the farther,
    /// or prints an ε that does not read the extent.
    #[test]
    fn the_eps_a_refusal_names_reads_the_whole_extent() {
        let at = |eps: f64| Band::new(eps, band().k() * eps).unwrap();
        let r = bound();
        let sphere = |radius: f64| geom::Surface::Sphere {
            frame: frame(Point3::origin()),
            radius: geom::Radius::fixture(radius, Tol::witness()),
        };
        let refused = |stored: &dyn Fn(Band) -> Option<PastReach>, want: f64| {
            let past = stored(band()).unwrap();
            let named = past.admitted_from.unwrap();
            let printed = PastReach::eps_named(named).parse().unwrap();
            assert_eq!(stored(at(printed)), None, "admitted at {printed:e}");
            assert!(
                stored(at(0.9 * named)).is_some(),
                "refused below {named:e}, the ε whose box holds {want:e}"
            );
        };
        let just = sphere(1.001 * r);
        refused(&|b| stored_past_reach(just.stored_extent(), b), 1.001 * r);
        let twice = sphere(2.0 * r);
        refused(&|b| stored_past_reach(twice.stored_extent(), b), 2.0 * r);
        let wide = |x: f64| {
            let near = if x == 3.0 * r { 0.5 * r } else { x };
            geom_core::Interval::from_bounds(near, x)
        };
        let lifted: geom::Surface<geom_core::Interval> =
            sphere(3.0 * r).fixture_at(geom_core::lift::Stated(wide));
        refused(&|b| stored_past_reach(lifted.stored_extent(), b), 3.0 * r);
    }

    /// **The refusal is a limit of the kernel, by the recourse of one**
    /// (DESIGN `[tolerance.recourse]`): it says which stored point and by
    /// how much, names the looser ε that would read it only as the last
    /// resort, and says the refusal may indicate a kernel bug. *Breaks if*
    /// the text offers a looser ε as the remedy, drops the amount, or
    /// drops the kernel-bug clause.
    #[test]
    fn the_refusal_is_a_kernel_limit_naming_a_looser_eps_last() {
        let sphere = geom::Surface::Sphere {
            frame: frame(Point3::origin()),
            radius: geom::Radius::fixture(2.0 * bound(), Tol::witness()),
        };
        let p = stored_past_reach(sphere.stored_extent(), band()).unwrap();
        let text = format!("{p}. {STORED_REACH_RECOURSE}");
        assert!(text.contains("a centre"), "{text}");
        assert!(text.contains("a limit of the kernel"), "{text}");
        let named = PastReach::eps_named(p.admitted_from.unwrap());
        assert!(text.contains(&format!("eps = {named} would")), "{text}");
        let lever = text.find("nearer the origin").unwrap();
        let loosen = text.find("loosen the tolerance").unwrap();
        assert!(lever < loosen, "the geometry's lever first: {text}");
        assert!(
            text.ends_with(geom_core::kernel_limit_last_resort!()),
            "{text}"
        );
    }

    /// **The edge doors ask the stored extent of a carrier in the box,
    /// after the box**: an arc of a circle twice the bound in radius, its
    /// ends and its span at the origin, is refused at each of the five
    /// certification doors as [`crate::CertifyError::PastRoundingReach`]
    /// naming the circle's centre; with an end 2 km out the box refuses it
    /// first. *Breaks if* a door's extent ask is dropped, or asked before
    /// the box.
    #[test]
    fn every_certification_door_asks_the_reach_after_the_box() {
        use crate::{CertifyError, EdgeCurve, EdgeCurveSpec};
        let radius = 2.0 * bound();
        let centre = Point3::new(0.0, -radius, 0.0);
        // The circle's parameter 0 at the origin, so the arc (0, 1/radius)
        // is the held edge's own span.
        let circle = Curve3::Circle(geom::Circle::new(
            geom::Frame::new(centre, Vec3::unit_z(), Vec3::unit_y()),
            size(radius),
        ));
        let o = Point3::origin();
        let turn = 1.0 / radius;
        let (t0, t1) = (0.0, turn);
        let (a, b) = (circle.eval(t0), circle.eval(t1));
        // Certified at a band of its own: at a coarse ε the arc's span, read
        // as this line's length, is within the run's band of zero.
        let home = EdgeCurve::certify(
            EdgeCurveSpec::line_between(o, Point3::new(turn, 0.0, 0.0)),
            o,
            Point3::new(turn, 0.0, 0.0),
            |_| Err(crate::SurfaceMiss::Stale),
            crate::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0)),
            geom_core::test_support::default_k_band(turn / 100.0),
            crate::NurbsLane::certified(),
        )
        .unwrap();
        let held = home.carried(
            crate::StatedCurve::new(circle.clone()),
            home.description().clone(),
            home.authority(),
        );
        let spec = |end: Point3<f64>| EdgeCurveSpec {
            carrier: crate::StatedCurve::new(circle.clone()),
            param_start: t0,
            param_end: t1,
            ..EdgeCurveSpec::line_between(a, end)
        };
        assert!(
            a.x.abs().max(a.y.abs()).max(b.x.abs()).max(b.y.abs()) < 2.0,
            "the arc's ends stand at the origin: {a:?} {b:?}"
        );
        for (door, got) in every_door(&spec(b), &held, (a, b)).into_iter().enumerate() {
            assert!(
                matches!(
                    got,
                    Err(CertifyError::PastRoundingReach {
                        past: PastReach {
                            what: Kept::Extent(geom::StoredPoint::Centre),
                            ..
                        }
                    })
                ),
                "door {door}: the reach's refusal, naming the centre: {got:?}"
            );
        }
        let far = Point3::new(2e3, 0.0, 0.0);
        for (door, got) in every_door(&spec(far), &held, (a, far))
            .into_iter()
            .enumerate()
        {
            assert!(
                matches!(got, Err(CertifyError::OutsideSessionBox { .. })),
                "door {door}: an end 2 km out is the box's to refuse, first: {got:?}"
            );
        }
    }
}
