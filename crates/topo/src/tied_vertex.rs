//! **Tier 3's tied vertex** (`docs/DESIGN.md` `[topology.tiers]`): two
//! sides that leave a vertex along one ray, one face's two edges (a horn)
//! or two faces' corners, are legal only where their jets decide them
//! apart one order down, and each such pair is kept as a fact of the
//! vertex ([`crate::TiedVertex`]), the vertex analogue of an edge's
//! [`crate::EdgeClass::End`].
//!
//! **What is read.** Every pair of half-edges leaving a vertex on two
//! different edges (or on one closed edge's two ends) is a tie unless
//! the sine between their tangents, levered at the shorter one's extent
//! from below, is decided past the band, or their senses are decided
//! opposed ([`tied`]): an undecided pair is a tie. A tie is decided by
//! the size of the two curvature vectors' difference square to the ray,
//! as the sagitta it makes at the shorter side's extent, read at that
//! extent from below and from above and acted on only where the two
//! agree ([`read_tie`]). Where the two are one face's corner, the side
//! it turns to is then read about that face's outward normal by
//! [`geom_brep::tied_germ_turn`], the reading check 4's end and the
//! booleans' tied germs share, so the fact says which side of the ray
//! the face lies (the horn between them, or the whole turn but it).
//!
//! **A lune, read at its width.** Where a pair's two edges meet again
//! at their far ends, tied at the vertex or not, a face between them closes there, and a parting
//! levered at the arm reads the far end, four times the width of a lune
//! whose sides part at a constant rate; the sine between their rays,
//! levered at the arm, over-reads it alike. So such a pair is first read
//! at the height of one edge's span off the other's carrier
//! ([`geom_brep::span_height`], [`lune`]), tied or not, where their
//! curvatures differ, and only a width decided past the band goes on to
//! the ray and the tie.
//!
//! **Across two vertices** ([`ties_across`]): two on one point key, or that a
//! confirmed contact record ties, or a chain of both, are one point of the body, so a
//! side at one and a side at the other along one ray are a tie of it. Tier 3′
//! reads each such pair as it takes the records, the vertices' distance counted, and keeps
//! the decided ones with the records' own ties
//! (`rest_facts::RecordTies::across`), re-read at every finish.
//!
//! **At a vertex inside an edge** ([`ties_at_feet`]). Where a record ties a
//! vertex inside an edge, the edge has a side each way from the vertex's foot
//! on it, and each is read against the sides at the vertex's class, and against
//! those of any other edge the class rests inside. Each runs to the next point
//! the question cuts the edge at. Tier 3′ keeps the decided ones with the
//! record's ties (`rest_facts::RecordTies::feet`).
//!
//! **At a point inside both edges** ([`read_meeting`]). Where a record ties
//! two edges that meet inside both and are not shown to cross there, no
//! vertex holds a tie. The same reading is made of the two sides each way
//! along their tangent, each running from the meeting to its edge's end, and
//! the record's tie carries both ([`crate::rest_facts::MeetingPart`]).
//!
//! **What refuses** ([`TieRefused`]): a parting the band leaves
//! undecided at either bound, a corner normal whose reading escalated,
//! a curvature that does not read, a parting that reads Zero at both
//! bounds, and a lune whose width is not decided past the band. A Zero
//! is told by what the curvatures read at the vertex ([`zero_cause`]):
//! two that curve alike there part, if at all, past any order read here
//! ([`TieRefused::CurveAlike`]); two whose curvatures differ stand
//! within the band of each other along the shorter
//! ([`TieRefused::Narrow`]).
//!
//! **A coincidence is not a tie** ([`settle`]): two edges that leave a
//! vertex along one carrier, two lines the census reads overlapping
//! along a length ([`crate::census::line_overlap`]) or two arcs it reads
//! as one curve ([`crate::census::curved_overlap`]), are one locus over
//! the shorter.
//! Tier 3 keeps no fact of the pair and refuses nothing for it: it hands
//! the pair on ([`crate::rest_facts::SelfTouch`]), and the at-rest gate
//! refuses it where no record backs it, and reads the sides of one a
//! record backs as it confirms the record. Two arcs that curve alike on
//! two curves refuse [`TieRefused::CurveAlike`].
//!
//! **What is not read.** A side on an uncertified carrier (check 2's);
//! and a ray one side leaves along inside another face's corner rather
//! than along its edge, which is not a pair of sides
//! ([`crate::edge_in_corner`]).

use geom_core::decision::Escalation;
use geom_core::ladder::{FreeOf, Undecided, argmin_decided};
use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Point3, Sign, Vec3};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::rest_facts::{TiePoint, TiedVertex, Tier3Facts};
use std::collections::BTreeSet;

geom_core::decisions! {
    /// Whether two edges leave a vertex along one direction, and part one
    /// order down.
    pub enum TiedVertexRead {
        /// The two leave along one line.
        Ray,
        /// Two along one line leave the same way.
        Sense,
        /// Two curves bend by different amounts.
        Curved,
        /// Two curves are alike.
        Alike,
        /// The lune between two edges has a width.
        LuneWidth,
        /// That width's two readings disagree.
        LuneWidthStraddle,
        /// The two part at second order.
        Parting,
        /// That parting's two readings disagree.
        PartingStraddle,
        /// A tie parts its second side along a normal.
        ///
        /// How far a kept tie parts its second side from its first
        /// along a surface's normal at the vertex ([`parting_along`]),
        /// as a sagitta at the tie's arm, metres.
        Normal,
        /// Two vertices a record makes one lie at one place.
        Gap,
        /// Which of two points of one edge comes first along it.
        ///
        /// How far one stands past the other along the edge, by its speed at
        /// a tied vertex's foot ([`ties_at_feet`]), metres.
        Order,
    }
}

/// **One side leaving a vertex, to second order**: its half-edge and
/// edge, its unit tangent out of the vertex, its curvature vector there
/// ([`geom_brep::curvature_vector`]), its edge's extent from below
/// ([`geom_brep::edge_extent_inf`]) and from above
/// ([`geom_brep::edge_extent_sup`]), and whether its carrier is a line.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leaving<T: geom_core::Real> {
    pub(crate) he: HalfEdgeKey,
    pub(crate) edge: EdgeKey,
    /// `he` is the edge's positive half: it leaves the edge's start.
    plus: bool,
    pub(crate) dir: Vec3<T>,
    pub(crate) bend: Vec3<T>,
    pub(crate) extent: Lever<T>,
    pub(crate) reach: Lever<T>,
    straight: bool,
}

impl<T: geom_core::Real> Leaving<T> {
    /// Whether the side leaves its edge's start, else its end.
    pub(crate) fn leaves_edge_start(&self) -> bool {
        self.plus
    }

    /// Its curvature vector where it leaves.
    pub(crate) fn bend(&self) -> Vec3<T> {
        self.bend
    }
}

/// `he`'s side out of its start; `None` where a key does not resolve or
/// the edge's carrier is not certified.
pub(crate) fn leaving<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> Option<Leaving<T>> {
    leaving_from(body, he, None, None)
}

/// The side that leaves a point along `he`'s walk: its start's, or, at
/// `inside`, the point's at that parameter inside the edge. It runs to the end
/// `he` walks to, or, at `to`, to the point at that parameter, and no further.
fn leaving_from<T: Decide>(
    body: &Body<T>,
    he: HalfEdgeKey,
    inside: Option<T>,
    to: Option<T>,
) -> Option<Leaving<T>> {
    let h = body.half_edges.get(he)?;
    let view = body.edge(h.edge)?;
    let (record, curve) = (view.record(), view.certified()?);
    let plus = record.he_plus == he;
    let (carrier, (t0, t1)) = (curve.carrier(), curve.params());
    let [deriv, deriv2] = match inside {
        Some(t) if plus => [carrier.deriv(t), carrier.deriv2(t)],
        Some(t) => [-carrier.deriv(t), carrier.deriv2(t)],
        None => [
            curve.walk_tangents(plus).0,
            curve.walk_departure_deriv2(plus),
        ],
    };
    let at = inside.unwrap_or(if plus { t0 } else { t1 });
    let to = to.unwrap_or(if plus { t1 } else { t0 });
    let over = if plus { (at, to) } else { (to, at) };
    Some(Leaving {
        he,
        edge: h.edge,
        plus,
        dir: deriv.normalize(),
        bend: geom_brep::curvature_vector(deriv, deriv2),
        extent: geom_brep::edge_extent_inf(carrier, over.0, over.1),
        reach: geom_brep::edge_extent_sup(carrier, over.0, over.1),
        straight: matches!(carrier, geom::Curve3::Line(_)),
    })
}

/// The two sides out of a point inside `he`'s edge, at the carrier's
/// parameter `t`: `he`'s, the way it runs, and its mate's, each as
/// [`leaving`] reads one out of its start, over the part of the edge ahead
/// of it; with the carrier's derivative there along `he`. `None` as there.
pub(crate) fn leaving_inside<T: Decide>(
    body: &Body<T>,
    he: HalfEdgeKey,
    t: T,
) -> Option<([Leaving<T>; 2], Vec3<T>)> {
    let mate = crate::validate::mate(body, he)?;
    let ahead = leaving_from(body, he, Some(t), None)?;
    let behind = leaving_from(body, mate, Some(t), None)?;
    let along = body.edge(ahead.edge)?.certified()?.carrier().deriv(t);
    let deriv = if ahead.plus { along } else { -along };
    Some(([ahead, behind], deriv))
}

/// **How two edges that meet at one point inside both, not shown to cross
/// there at first order, part one order down** (`crate::census::self_ties`):
/// a tie each way along their tangent, first the way `edges[0]`'s parameter
/// rises, each read as a vertex's is, the distance between the two edges'
/// points at the meeting counted ([`read_tie_off`]). Each edge has a side
/// each way, from the meeting (`params`, its parameter on each) to that end
/// of the edge, so each tie has its own arm, the lesser of the two sides'
/// extents, each read from below: a meeting near one edge's end parts over a
/// short run that way, whatever it does the other way.
///
/// The side of `edges[1]` that goes with one of `edges[0]` is the one
/// decided to leave the same way ([`same_way`]).
///
/// **No lune is read** ([`lune`]): that is two edges that meet again at
/// their far ends, and the reading that names the meeting finds these two
/// at one point only (`crate::census::edges_meet`). It rests on the
/// edges being lines and circles, which are all the question cuts
/// (`crate::census::cut_carrier`).
///
/// `None` where a side or its sense does not read, or a parting is refused
/// ([`TieRefused`]) either way.
pub(crate) fn read_meeting<T: Decide>(
    body: &Body<T>,
    edges: [EdgeKey; 2],
    params: [T; 2],
    band: Band,
) -> Option<[TiedVertex<T>; 2]> {
    let sides = |k: usize| {
        let up = body.edges.get(edges[k])?.he_plus;
        Some(leaving_inside(body, up, params[k])?.0)
    };
    let at = |k: usize| {
        let edge = body.edge(edges[k])?;
        Some(edge.certified()?.carrier().eval(params[k]))
    };
    let gap = (at(1)? - at(0)?).norm();
    let (first, second) = (sides(0)?, sides(1)?);
    let way = |x: &Leaving<T>| {
        let y = second.iter().find(|y| same_way(x, y, band))?;
        read_tie_off(x, y, Some(gap), None, band).ok()
    };
    let [up, down] = &first;
    Some([way(up)?, way(down)?])
}

/// Whether `x` and `y` leave their vertex along one ray: `false` only
/// where their sine, levered at the shorter extent from below, is
/// decided past the band, or their senses are decided opposed. Every
/// other pair, an undecided one included, is a tie, and is decided or
/// refused one order down.
pub(crate) fn tied<T: Decide>(x: &Leaving<T>, y: &Leaving<T>, band: Band) -> bool {
    let arm = x.extent.min(y.extent).length();
    let apart = crate::validate::decide(
        TiedVertexRead::Ray,
        Margin::of(x.dir.cross(y.dir).norm() * arm),
        band,
    );
    !matches!(apart, Ok(Sign::Positive)) && !matches!(sense(x, y, band), Ok(Sign::Negative))
}

/// **Which way `x` and `y` leave their vertex, one relative to the
/// other**: the cosine between them, levered at the shorter extent from
/// below. Positive the same way ([`lune`]'s premise), Negative opposed
/// ([`tied`]'s exception).
fn sense<T: Decide>(x: &Leaving<T>, y: &Leaving<T>, band: Band) -> Result<Sign, Indeterminate> {
    let arm = x.extent.min(y.extent).length();
    crate::validate::decide(
        TiedVertexRead::Sense,
        Margin::of(x.dir.dot(y.dir) * arm),
        band,
    )
    .map_err(Escalation::erased)
}

/// Why a tie was not decided apart one order down, and why tier 3
/// refused it ([`crate::ValidationError::TiedVertexUnread`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph), as `WedgeCheck` is
/// not: `pncad` re-exports `topo` whole, so a Rust caller can match it,
/// and the prelude row and the Python word are the façade crate's to
/// write (`work/bind/payload-rungs-behind-struct-payloads.md`).
///
/// **The falsifier is a Python caller who must tell apart an in-band
/// tie, a curvature that did not read, two sides that curve alike, and
/// two that stand narrower than the band**: the first's recourse is the
/// relative curvature's lever, the second's a defect report, the third's
/// to part the edges at second order, the fourth's to move the operands
/// apart (unbuilt where it reads Zero, their ill-conditioning in band),
/// and today that caller reads which one out of the sentence. When the façade
/// carries it, delete this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TieRefused {
    /// The parting, a reading it needs (the face's normal at the vertex),
    /// or the arm it is read at, landed in the band, or the two bounds of
    /// the arm read it differently: whether the two part is not
    /// jet-determinate at this tolerance.
    InBand(Indeterminate),
    /// A curvature at the vertex did not read, or the face's two sides
    /// part out of its tangent plane there.
    Unread,
    /// The parting reads Zero at both bounds of the arm, and the two
    /// curvatures agree at the vertex ([`curve_alike`]): the two curve
    /// alike to second order there, and part, if at all, past it.
    CurveAlike,
    /// The two stand within the band of each other along the shorter,
    /// and their curvatures are not read alike ([`curve_alike`] not
    /// Zero, which an undecided reading is not): a face between them whose two
    /// edges meet at both ends, a lune or a lens, no wider than the band
    /// ([`lune`], read whether the two are tied or not), or a parting
    /// whose sagitta at the shorter's extent reads Zero.
    Narrow(TieGap),
}

impl TieRefused {
    /// **What this tie is to a caller of the door whose result it
    /// refuses**: the class of its one ending at rest
    /// ([`Self::end`](crate::TieRefused::end), which the finding's words
    /// render too): a parting or a width in band ranked by its margin, a
    /// curvature that did not read a defect, and two sides that curve
    /// alike or stay within the zero of each other unbuilt (row 2).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a curvature that did not read.
    pub fn refusal(&self) -> geom_brep::recourse::Standing {
        // reads-at: at_rest — a tied vertex is a finding of the body at rest
        self.end().standing(geom_brep::recourse::Reading::AtRest)
    }
}

/// How narrow a [`TieRefused::Narrow`] reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TieGap {
    /// Within the band's zero.
    Zero,
    /// In band, or its two bounds straddle it.
    InBand(Indeterminate),
}

/// The parting square to `x`'s ray: `y`'s curvature vector less `x`'s,
/// less its part along the ray.
fn parting<T: Decide>(x: &Leaving<T>, y: &Leaving<T>) -> Vec3<T> {
    let parting = y.bend - x.bend;
    parting - x.dir * parting.dot(x.dir)
}

/// **How far a kept tie parts its second side past its first along a
/// surface's unit `normal` at the vertex**: the tie's whole `parting`
/// ([`TiedVertex::parting`]) along it, as the sagitta it makes at the
/// tie's own `arm`. Its reader decides it, at `TiedVertexRead::Normal`.
///
/// A tie is two EDGES decided apart, in whatever direction. Where each
/// lies on a face and the two faces are tangent at the vertex, the part of
/// the parting along their common normal is the faces' relative curvature
/// along the tie's ray, and the rest is how the edges bend within the
/// faces: two edges bent apart within one tangent plane are tied and
/// parted, and say nothing of the faces, which may hug each other within
/// the band. A reader that needs the FACES apart asks this.
///
/// It is a stopgap for the faces' own fact, which tier 3 does not keep
/// (`work/embedcorner/tier-3-keeps-no-tie-at-a-lens-node.md`, ruled on in
/// PR 9909).
pub(crate) fn parting_along<T: Decide>(
    parting: Vec3<T>,
    arm: Lever<T>,
    normal: Vec3<T>,
) -> Margin<T> {
    Margin::sagitta(parting.dot(normal), arm)
}

/// **Whether `x` and `y` curve alike at their vertex**: both straight,
/// or the parting's `size` over the larger curvature `κ`, levered at that
/// curvature's radius (`½·size/κ²`, the parting's sagitta at `1/κ`),
/// reads Zero. A ratio, so it reads what the two curves are and not how
/// long their edges run; where neither side curves at the vertex the two
/// agree. `None` where the larger curvature does not read (a poisoned
/// bend), which [`zero_cause`] refuses [`TieRefused::Unread`], a defect,
/// so no poisoned reading stands unbuilt.
///
/// Two straight sides read alike here, and no tie of two lines stands
/// [`TieRefused::CurveAlike`]: [`settle`] hands them on as a coincidence
/// ([`Settled::Coincident`]), and [`lune`] reads no
/// pair of them (a pair alike is left to the vertex). A curvature in
/// band of zero, both sides near straight, reads alike as well: such a
/// pair's parting already read Zero, and nothing past second order tells
/// it apart.
fn curve_alike<T: Decide>(x: &Leaving<T>, y: &Leaving<T>, size: T, band: Band) -> Option<bool> {
    if x.straight && y.straight {
        return Some(true);
    }
    let most = x.bend.norm().max(y.bend.norm());
    if !geom_core::Real::is_bounded(most) {
        return None;
    }
    if !matches!(
        crate::validate::decide(
            TiedVertexRead::Curved,
            Margin::sign_of(most),
            Band::enclosure_sign()
        ),
        Ok(Sign::Positive)
    ) {
        return Some(true);
    }
    Some(matches!(
        crate::validate::decide(
            TiedVertexRead::Alike,
            Margin::levered_inv(size * T::from_f64(0.5) / most, most),
            band,
        ),
        Ok(Sign::Zero)
    ))
}

/// The cause of a tie whose parting, of `size`, leaves the two within
/// the band's zero along the shorter: [`TieRefused::CurveAlike`] where
/// they curve alike ([`curve_alike`]), [`TieRefused::Unread`] where a
/// curvature does not read, else [`TieRefused::Narrow`].
fn zero_cause<T: Decide>(x: &Leaving<T>, y: &Leaving<T>, size: T, band: Band) -> TieRefused {
    match curve_alike(x, y, size, band) {
        Some(true) => TieRefused::CurveAlike,
        Some(false) => TieRefused::Narrow(TieGap::Zero),
        None => TieRefused::Unread,
    }
}

/// Whether `x` and `y` are both straight.
pub(crate) fn both_straight<T: geom_core::Real>(x: &Leaving<T>, y: &Leaving<T>) -> bool {
    x.straight && y.straight
}

/// Whether `x` and `y` leave their vertex the same way ([`sense`]
/// decided Positive).
fn same_way<T: Decide>(x: &Leaving<T>, y: &Leaving<T>, band: Band) -> bool {
    matches!(sense(x, y, band), Ok(Sign::Positive))
}

/// **A pair whose two edges meet again at their far ends, read at its
/// width**: where the two leave both ends the same way ([`same_way`]),
/// so the face between them is the one beside both carriers' spans, and
/// curve differently at the vertex, the height of one edge's span off
/// the other's carrier ([`geom_brep::span_height`]), the straight side's
/// carrier first, decided at both bounds. Two that curve alike
/// ([`curve_alike`]) are left to the vertex: they nearly coincide along
/// the span, where the height's bound from above, the two bulges summed,
/// says nothing. `None` where the pair is not read here; `Some(Ok)` where
/// the width is definite.
///
/// # Errors
///
/// [`TieRefused::Narrow`]: [`TieGap::Zero`] where it reads Zero,
/// [`TieGap::InBand`] where in band or its bounds straddle it.
fn lune<T: Decide>(
    body: &Body<T>,
    x: &Leaving<T>,
    y: &Leaving<T>,
    band: Band,
) -> Option<Result<(), TieRefused>> {
    let ((a0, a1), (b0, b1)) = (body.edge_vertices(x.edge)?, body.edge_vertices(y.edge)?);
    if x.edge == y.edge || a0 == a1 || !((a0, a1) == (b0, b1) || (a0, a1) == (b1, b0)) {
        return None;
    }
    let back = |side: &Leaving<T>| leaving(body, crate::validate::mate(body, side.he)?);
    if !(same_way(x, y, band) && same_way(&back(x)?, &back(y)?, band))
        || curve_alike(x, y, parting(x, y).norm(), band) != Some(false)
    {
        return None;
    }
    let curve = |side: &Leaving<T>| body.edge(side.edge)?.certified();
    let (cx, cy) = (curve(x)?, curve(y)?);
    let ways = if x.straight {
        [(cy, cx), (cx, cy)]
    } else {
        [(cx, cy), (cy, cx)]
    };
    let height = ways.into_iter().find_map(|(span, carrier)| {
        geom_brep::span_height::span_height(span.carrier(), span.params(), carrier.carrier())
    })?;
    Some(
        match geom_brep::extent::decide_between(
            (TiedVertexRead::LuneWidth, TiedVertexRead::LuneWidthStraddle),
            height.lower,
            height.upper,
            band,
        )
        .map(|decided| decided.sign)
        {
            Ok(Sign::Positive) => Ok(()),
            Ok(Sign::Zero) => Err(TieRefused::Narrow(TieGap::Zero)),
            // A height is no less than zero, so a definite Negative is a
            // poisoned reading, which reads nothing.
            Ok(Sign::Negative) => Err(TieRefused::Unread),
            Err(diag) => Err(TieRefused::Narrow(TieGap::InBand(diag))),
        },
    )
}

/// **A tie decided**: the size of its parting first, then, where one
/// face's corner holds it (`horn`, the face and its outward normal
/// there), the side it turns to about that normal; `x` is the corner's
/// leaving side.
///
/// # Errors
///
/// [`TieRefused`]: a parting that does not read, reads in band or
/// differently at the arm's two bounds, or reads Zero at both; a horn
/// whose turn about the face's normal is not decided.
pub(crate) fn read_tie<T: Decide>(
    x: &Leaving<T>,
    y: &Leaving<T>,
    horn: Option<(FaceKey, Vec3<T>)>,
    band: Band,
) -> Result<TiedVertex<T>, TieRefused> {
    read_tie_off(x, y, None, horn, band)
}

/// [`read_tie`] of two sides whose starts stand up to `gap` apart (two
/// vertices a record ties, [`ties_across`], a vertex and its foot on an edge or
/// two such feet, [`ties_at_feet`], or the two edges' points at a
/// meeting, [`read_meeting`]): the parting's sagitta stands
/// only where it is decided the same way less the gap and with it, at each
/// bound of the arm ([`geom_brep::extent::decide_at_lever_off`]).
///
/// **What a kept tie says of the two sides is which side the second is on at
/// the arm**, and no more. There it stands off the first by the sagitta, by
/// the starts' offset, at most `gap` against it, and by the angle between the
/// two rays, which [`tied`] admits up to the band's escalation at the arm and
/// nothing here counts. The sagitta less the gap is past that escalation, so
/// the side is the tie's; the distance left over may be anything above zero.
/// Nearer the vertex the gap and the angle may put it on the other side. The
/// angle is as uncounted at one vertex ([`read_tie`]) and at a meeting; a reader decides what
/// it needs of both over its own cell.
fn read_tie_off<T: Decide>(
    x: &Leaving<T>,
    y: &Leaving<T>,
    gap: Option<T>,
    horn: Option<(FaceKey, Vec3<T>)>,
    band: Band,
) -> Result<TiedVertex<T>, TieRefused> {
    let square = parting(x, y);
    if ![square.x, square.y, square.z]
        .into_iter()
        .all(geom_core::Real::is_bounded)
    {
        return Err(TieRefused::Unread);
    }
    let (direction, size) = square.direction_and_length();
    let (arm, reach) = (x.extent.min(y.extent), x.reach.min(y.reach));
    match geom_brep::extent::decide_at_lever_off(
        (TiedVertexRead::Parting, TiedVertexRead::PartingStraddle),
        geom_brep::LeverBounds::Between {
            below: arm,
            above: reach,
        },
        gap,
        |lever| Margin::sagitta(size, lever),
        band,
    )
    .map(|decided| decided.sign)
    {
        Ok(Sign::Positive) => {}
        Ok(Sign::Zero) => return Err(zero_cause(x, y, size, band)),
        // A size is no less than zero, so a definite Negative is a
        // poisoned reading, which reads nothing.
        Ok(Sign::Negative) => return Err(TieRefused::Unread),
        Err(diag) => return Err(TieRefused::InBand(diag)),
    }
    let Some((face, normal)) = horn else {
        return Ok(TiedVertex {
            sides: [x.he, y.he],
            edges: [x.edge, y.edge],
            from_start: [x.plus, y.plus],
            ray: x.dir,
            kappa_rel: size,
            parting: square,
            parting_dir: direction,
            arm,
            horn: None,
        });
    };
    let left = normal.cross(x.dir);
    let sign = turn_about(normal, x.dir, square.dot(left), arm, band)?;
    let (across, end) = match sign {
        Sign::Negative => (-left.normalize(), geom_brep::WedgeEnd::Slit),
        _ => (left.normalize(), geom_brep::WedgeEnd::Cusp),
    };
    Ok(TiedVertex {
        sides: [x.he, y.he],
        edges: [x.edge, y.edge],
        from_start: [x.plus, y.plus],
        ray: x.dir,
        kappa_rel: square.dot(across),
        parting: square,
        parting_dir: direction,
        arm,
        horn: Some(crate::rest_facts::Horn { face, end, across }),
    })
}

/// **A parting's turn about `normal`**: Positive where a side leaving
/// along `ray` that parts from another by `bend` toward `normal × ray`
/// stands counterclockwise of it, read at `arm`
/// ([`geom_brep::tied_germ_turn`]). The one reading of a tie's side,
/// for tier 3's horn and for a reader of a kept tie.
///
/// # Errors
///
/// The reading's escalation; [`TieRefused::Unread`] where it reads Zero
/// (the parting stands square to that plane) or does not read.
fn turn_about<T: Decide>(
    normal: Vec3<T>,
    ray: Vec3<T>,
    bend: T,
    arm: Lever<T>,
    band: Band,
) -> Result<Sign, TieRefused> {
    match geom_brep::tied_germ_turn(normal, ray, [T::zero(), bend], arm, band) {
        Ok(Sign::Zero) | Err(geom_brep::TiedGermsError::Singular) => Err(TieRefused::Unread),
        Ok(sign) => Ok(sign),
        Err(geom_brep::TiedGermsError::Lever(escalation)) => {
            Err(TieRefused::InBand(escalation.diag()))
        }
    }
}

/// **A tie read at a face's corner**, `x` its leaving side: about the
/// outward normal the corner door reads there, or, where it gives none,
/// as two faces' sides are.
///
/// # Errors
///
/// As [`read_tie`], and [`TieRefused::InBand`] where the normal's
/// reading escalated.
pub(crate) fn read_at_corner<T: Decide>(
    normal: Result<Option<Vec3<T>>, Indeterminate>,
    face: FaceKey,
    x: &Leaving<T>,
    y: &Leaving<T>,
    band: Band,
) -> Result<TiedVertex<T>, TieRefused> {
    match normal {
        Ok(Some(n)) => read_tie(x, y, Some((face, n)), band),
        Ok(None) => read_tie(x, y, None, band),
        Err(diag) => Err(TieRefused::InBand(diag)),
    }
}

/// **`tie`'s turn about `normal`**: Positive where its second side
/// stands counterclockwise of its first about `normal`, read one order
/// down from the kept parting, the whole of it ([`turn_about`] at the
/// tie's arm). For a reader of a kept tie in its own plane (check 9's
/// corner arm).
///
/// # Errors
///
/// [`turn_about`]'s two: its escalation, `Some`; `None` where it reads
/// Zero or does not read.
pub(crate) fn turn_of<T: Decide>(
    tie: &TiedVertex<T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<Sign, Option<Indeterminate>> {
    turn_about(
        normal,
        tie.ray,
        tie.parting.dot(normal.cross(tie.ray)),
        tie.arm,
        band,
    )
    .map_err(|refused| match refused {
        TieRefused::InBand(diag) => Some(diag),
        _ => None,
    })
}

/// What tier 3 does with a tie it read ([`settle`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Settled<T: geom_core::Real> {
    /// Decided: kept as a fact of the vertex.
    Kept(TiedVertex<T>),
    /// Two sides along one carrier: a coincidence, not a tie, handed on
    /// to the at-rest gate with no fact kept.
    Coincident,
    /// Two straight sides alike, at any arm, that are not read as one
    /// line: their sense, levered at the shorter arm, is not decided the
    /// same way ([`same_way`]), or the census reads no overlap along a
    /// length between them. Neither kept, nor refused, nor handed on.
    StraightNotOneLine,
    /// Refused, typed.
    Refused(TieRefused),
}

/// **What tier 3 does with a tie `x`, `y` read as `decided`**: keeps a
/// decided one; hands on a coincidence; refuses every other but a
/// straight pair alike that is not one line
/// ([`Settled::StraightNotOneLine`]). A coincidence is a
/// pair that curves alike ([`TieRefused::CurveAlike`]) and that
/// `one_carrier` reads as one carrier: two lines leaving the vertex
/// decided the same way and overlapping along a length, or two arcs of
/// one curve. It is asked only of two sides alike of one kind, both
/// straight or both curved. A curved coincidence is any one-curve
/// overlap of the two edges, whichever way each leaves the vertex.
pub(crate) fn settle<T: geom_core::Real>(
    x: &Leaving<T>,
    y: &Leaving<T>,
    decided: Result<TiedVertex<T>, TieRefused>,
    one_carrier: impl FnOnce() -> bool,
) -> Settled<T> {
    match decided {
        Ok(tie) => Settled::Kept(tie),
        Err(TieRefused::CurveAlike) if x.straight && y.straight => {
            if one_carrier() {
                Settled::Coincident
            } else {
                Settled::StraightNotOneLine
            }
        }
        Err(TieRefused::CurveAlike) if !x.straight && !y.straight && one_carrier() => {
            Settled::Coincident
        }
        Err(cause) => Settled::Refused(cause),
    }
}

/// **Every tie at every vertex, decided**: each decided one kept in
/// `facts`, each undecided one refused as
/// [`crate::ValidationError::TiedVertexUnread`], in vertex-arena order,
/// each coincidence handed on ([`settle`]), and each pair whose edges meet
/// again at their far ends refused where its width is not decided past
/// the band ([`lune`]). Where the
/// pair is the corner of more than one face, every corner is read, and
/// the horn kept is the face's that is the horn between them.
pub(crate) fn tied_vertex_errors<T: geom::StoresFoot>(
    body: &Body<T>,
    band: Band,
    facts: &mut Tier3Facts<T>,
    handed: &mut crate::rest_facts::Coincidences,
    errors: &mut Vec<crate::ValidationError>,
) {
    let mut sides: SecondaryMap<VertexKey, Vec<Leaving<T>>> = SecondaryMap::new();
    // A face's corner at a vertex: its leaving side and the side its
    // loop arrives along.
    let mut corners: SecondaryMap<VertexKey, Vec<(FaceKey, HalfEdgeKey, HalfEdgeKey)>> =
        SecondaryMap::new();
    for (he, h) in body.half_edges.iter() {
        let Some(side) = leaving(body, he) else {
            continue;
        };
        if !sides.contains_key(h.start) {
            sides.insert(h.start, Vec::new());
            corners.insert(h.start, Vec::new());
        }
        sides[h.start].push(side);
        if let (Some(face), Some(arriving)) = (
            body.face_of_half_edge(he),
            crate::validate::mate(body, h.prev),
        ) {
            corners[h.start].push((face, he, arriving));
        }
    }
    for (vertex, at) in sides.iter() {
        for (i, x) in at.iter().enumerate() {
            for y in &at[i + 1..] {
                // A lune's width, read before the ray: the angle its two
                // sides leave at, levered at the arm, over-reads it alike.
                if let Some(Err(cause)) = lune(body, x, y, band) {
                    errors.push(crate::ValidationError::TiedVertexUnread {
                        vertex,
                        edges: [x.edge, y.edge],
                        cause,
                    });
                    continue;
                }
                if !tied(x, y, band) {
                    continue;
                }
                let mut read = corners[vertex]
                    .iter()
                    .filter_map(|&(face, out, back)| {
                        let (out, back) = if (out, back) == (x.he, y.he) {
                            (x, y)
                        } else if (out, back) == (y.he, x.he) {
                            (y, x)
                        } else {
                            return None;
                        };
                        let normal = crate::validate::corner_normal(body, face, vertex, band);
                        Some(read_at_corner(normal, face, out, back, band))
                    })
                    .collect::<Vec<_>>();
                if read.is_empty() {
                    read.push(read_tie(x, y, None, band));
                }
                let decided = match read.iter().find(|r| r.is_err()) {
                    Some(refused) => *refused,
                    None => read
                        .iter()
                        .find(|r| {
                            matches!(r, Ok(t) if matches!(t.horn(), Some((_, geom_brep::WedgeEnd::Cusp))))
                        })
                        .map_or(read[0], |r| *r),
                };
                let one_carrier = || {
                    if x.straight {
                        same_way(x, y, band)
                            && crate::census::line_overlap(body, x.edge, y.edge, band).is_some()
                    } else {
                        crate::census::curved_overlap(body, x.edge, y.edge, band).is_some()
                    }
                };
                match settle(x, y, decided, one_carrier) {
                    Settled::Kept(tie) => facts.keep_tie(vertex, tie),
                    Settled::StraightNotOneLine => {}
                    Settled::Coincident => {
                        let [a, b] = crate::census::ordered(x.edge, y.edge);
                        let at = body.linked_vertex_point(vertex, EntityId::Edge(a), "end");
                        handed.hand_on(crate::rest_facts::SelfTouch {
                            contact: crate::CensusContact::EdgeEdgeOverlap { a, b },
                            witness: crate::census::witness(at),
                        });
                    }
                    Settled::Refused(cause) => {
                        errors.push(crate::ValidationError::TiedVertexUnread {
                            vertex,
                            edges: [x.edge, y.edge],
                            cause,
                        });
                    }
                }
            }
        }
    }
}

/// **Every tie between a side at one vertex and a side at another that is one
/// with it**, on its point key or by a contact record: a tie of the point both
/// stand at, kept under each of the two. [`tied_vertex_errors`] pairs the sides of one
/// vertex alone, so two bodies' rims united at a touch, tangent there and
/// each with its own vertex, are read here (`census::self_ties`).
///
/// **Which vertices are one** is the question's own rule
/// (`clearance::vertex_classes`): those the vertex pairs `recorded` join,
/// by a chain of them too, and those on one point key, a record there or not.
/// Every two of a class are read. A vertex a record ties inside a face is not
/// read against that face
/// (`work/embedgate/a-vertex-tied-inside-an-edge-or-a-face-keeps-no-tie-with-it.md`).
/// One tied inside an edge is read against that edge by [`ties_at_feet`].
///
/// **The two vertices' distance** is decided zero at the band, as a record's
/// is ([`one_place`]): a chain may stand further apart than any record of it.
/// It is then counted against every parting read here ([`read_tie_off`]). Two
/// on one point key stand no distance apart.
///
/// **Only a decided tie is kept, and nothing refuses here.** One the band
/// leaves undecided, or whose sides coincide, is no fact, and a reading of
/// the question that must be held to one refuses for want of it. The sides
/// at the point are the census's to refuse
/// (`census::sweep_self_touch_points`), as without this.
///
/// **A lune is not kept**: two open edges whose far ends are one vertex, or
/// two of one class, are owed their width and not the sagitta at the arm
/// ([`lune`]), which is read of two edges between the same two vertices
/// alone. The records say which far ends are one point, so this is read with
/// them in hand and not by tier 3, for two vertices on one point key too.
pub(crate) fn ties_across<T: Decide>(
    body: &Body<T>,
    recorded: &[[VertexKey; 2]],
    band: Band,
) -> SecondaryMap<VertexKey, Vec<TiedVertex<T>>> {
    let mut kept: SecondaryMap<VertexKey, Vec<TiedVertex<T>>> = SecondaryMap::new();
    let classes = crate::clearance::vertex_classes(body, recorded);
    if classes.is_empty() {
        return kept;
    }
    let mut sides: SecondaryMap<VertexKey, Vec<Leaving<T>>> = SecondaryMap::new();
    for &v in classes.iter().flatten() {
        sides.insert(v, Vec::new());
    }
    for (he, h) in body.half_edges.iter() {
        if let Some(at) = sides.get_mut(h.start) {
            at.extend(leaving(body, he));
        }
    }
    let far = |x: &Leaving<T>| {
        let mate = crate::validate::mate(body, x.he)?;
        Some(body.half_edges.get(mate)?.start)
    };
    let one = |v: VertexKey, w: VertexKey| {
        v == w || classes.iter().any(|c| c.contains(&v) && c.contains(&w))
    };
    for class in &classes {
        let class: Vec<VertexKey> = class.iter().copied().collect();
        for (i, &v) in class.iter().enumerate() {
            for &w in &class[i + 1..] {
                let Some(gap) = one_place(body, v, w, band) else {
                    continue;
                };
                for x in &sides[v] {
                    for y in &sides[w] {
                        let lune = far(x)
                            .zip(far(y))
                            .is_none_or(|(a, b)| close_a_lune(v, [a, b], one));
                        let tie = if lune {
                            None
                        } else {
                            kept_tie(x, y, gap, band)
                        };
                        let Some(tie) = tie else {
                            continue;
                        };
                        for at in [v, w] {
                            if !kept.contains_key(at) {
                                kept.insert(at, Vec::new());
                            }
                            kept[at].push(tie);
                        }
                    }
                }
            }
        }
    }
    kept
}

/// **A tie at a point a record puts inside an edge** ([`ties_at_feet`]): a
/// vertex of the class the point is one with, the tie, and which of its two
/// sides leave a point inside their edge, each then a piece of that edge and
/// not the edge.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FootTie<T: geom_core::Real> {
    pub(crate) at: VertexKey,
    pub(crate) tie: TiedVertex<T>,
    pub(crate) inside: [bool; 2],
}

/// One point of a class, with the sides that leave it: a vertex, or a
/// vertex's foot inside an edge.
struct Stand<T: geom_core::Real> {
    at: Point3<T>,
    foot: bool,
    sides: Vec<(Leaving<T>, TiePoint)>,
}

/// **Whether two sides that leave `here` close a lune**: they run to one point,
/// `one`'s reading, that is not this one. Two that both come back here, as a
/// closed edge does, close none.
fn close_a_lune<P: Copy>(here: P, far: [P; 2], one: impl Fn(P, P) -> bool) -> bool {
    one(far[0], far[1]) && !one(far[0], here)
}

/// **Every tie between a side at a vertex and a way along an edge a record
/// ties that vertex inside**, and between the ways along two edges tied so at
/// one point. An edge has two ways there, each a side as a vertex's are, with
/// its own tangent, curvature and arm. They are read against every side at
/// every vertex of the class, as [`ties_across`] reads two vertices': one ray
/// ([`tied`]), then the parting at the shorter arm less the distance between
/// the two points ([`read_tie_off`]). Nothing refuses here, and a tie not
/// decided is not kept.
///
/// **The foot is a point of the edge, and the tie is read at that point.** It
/// is the edge's point nearest the vertex as it is computed, and the side is
/// the edge's own there. The distance to the vertex is measured from it by
/// value, decided zero at the band, and counted once against the parting. So
/// whatever a foot is off by is in the distance: no rate stands in for it.
/// The side's ray, curvature and arm are all the edge's at that one point, and
/// a tie carries those alone and no point: its reader stands at the vertex, as
/// it does at either vertex of a tie across two.
///
/// **The angle between the two rays is the reader's**, not given up by the
/// sagitta here and not decided zero. A vertex `δ` along the edge from where
/// the two truly touch leaves its foot's ray turned off its own by `δ` times
/// their relative curvature, `2δ/arm` of the sagitta at the arm, which
/// [`tied`] admits as it admits any angle below the band there. The question
/// takes the first derivative it finds at the vertex as a depth and holds that
/// within ε (`injective::bent`), at a foot as at a vertex.
///
/// Between the feet on two edges the distance is foot to foot, so two that
/// stand within the band of the vertex on two sides of it are read at the
/// sum. A foot's own two ways leave opposite ways and are no pair.
///
/// **A side runs to the next cut**, as the question reads the edge in pieces
/// ([`crate::clearance::PointTies::cut_points`], which both ask): the next tied
/// vertex's foot or meeting on it, or its end, at a vertex of the class as at a foot. Which cut
/// is next is decided at the band along the edge ([`TiedVertexRead::Order`]),
/// and where it is not, no tie is read of that side. An edge two vertices of
/// one class rest inside is cut there once, at the first one's foot.
///
/// **A lune is not kept** ([`ties_across`]): two sides whose far ends are one
/// point other than this one. The two ways along a closed edge end at one
/// vertex. Each is held to its own pair's far ends, so one way may close a
/// lune with a side and the other not ([`close_a_lune`]).
pub(crate) fn ties_at_feet<T: Decide>(
    body: &Body<T>,
    records: &crate::rest_facts::RecordTies<T>,
    band: Band,
) -> Vec<FootTie<T>> {
    let mut kept = Vec::new();
    if records.on_edges.is_empty() {
        return kept;
    }
    let ties = crate::clearance::PointTies::of_tied(body, records);
    let point = |v: VertexKey| body.points.get(body.vertices.get(v)?.point).copied();
    let foot = |v: VertexKey, e: EdgeKey| {
        let curve = body.edge(e)?.certified()?;
        let (t0, t1) = curve.params();
        curve
            .carrier()
            .param_near(point(v)?, geom_core::mid_param(t0, t1))
    };
    // Each edge's cuts as the question takes them, each with its parameter;
    // `None` for an edge one of whose feet does not read.
    let cuts = |e: EdgeKey| -> Option<Vec<(TiePoint, T)>> {
        let read = |(at, t): (TiePoint, Option<T>)| {
            let t = match at {
                TiePoint::Vertex(v) => foot(v, e)?,
                TiePoint::Meeting(_) => t?,
            };
            Some((at, t))
        };
        ties.cut_points(e).into_iter().map(read).collect()
    };
    // The side along `he` from its start, or from the cut `from` inside its
    // edge, to the next cut or the end.
    let side = |he: HalfEdgeKey, from: Option<TiePoint>| -> Option<(Leaving<T>, TiePoint)> {
        let e = body.half_edges.get(he)?.edge;
        let view = body.edge(e)?;
        let (plus, curve) = (view.record().he_plus == he, view.certified()?);
        let (t0, t1) = curve.params();
        let mate = crate::validate::mate(body, he)?;
        let end = TiePoint::Vertex(body.half_edges.get(mate)?.start);
        let cuts = cuts(e)?;
        if cuts.is_empty() {
            return Some((leaving(body, he)?, end));
        }
        let at = match from {
            Some(from) => cuts.iter().find(|&&(c, _)| ties.one_point(c, from))?.1,
            None if plus => t0,
            None => t1,
        };
        let speed = curve.carrier().deriv(at).norm();
        // How `t` lies past `from` the way `he` runs.
        let order = |t: T, from: T| {
            let on = if plus { t - from } else { from - t };
            crate::validate::decide(TiedVertexRead::Order, Margin::of(on * speed), band)
                .map_err(|e| Undecided::of(e.erased()))
        };
        // The points past this one that way, and the nearest of them. A side
        // whose cuts are not decided in order is not read: no tie of it is kept,
        // and the question refuses for want of one.
        let mut ahead = Vec::new();
        for (to, t) in core::iter::once((end, if plus { t1 } else { t0 })).chain(cuts) {
            if from.is_some_and(|from| to != end && ties.one_point(to, from)) {
                continue;
            }
            match order(t, at).ok()? {
                Sign::Positive => ahead.push((to, t)),
                Sign::Negative => {}
                Sign::Zero => return None,
            }
        }
        let next = argmin_decided(ahead, |a, b| order(a.1, b.1), FreeOf::Nothing).ok()?;
        let to = next?;
        let inside = from.is_some().then_some(at);
        Some((leaving_from(body, he, inside, Some(to.1))?, to.0))
    };
    let tied_inside: BTreeSet<VertexKey> = (records.on_edges.iter())
        .map(|&(v, _)| ties.class(v))
        .collect();
    for at in tied_inside {
        let here = TiePoint::Vertex(at);
        let of_class = |v: &VertexKey| ties.class(*v) == at;
        let mut stands: Vec<Stand<T>> = Vec::new();
        for v in body.vertices.keys().filter(of_class) {
            let sides = body.half_edges.iter().filter(|(_, h)| h.start == v);
            stands.extend(point(v).map(|at| Stand {
                at,
                foot: false,
                sides: sides.filter_map(|(he, _)| side(he, None)).collect(),
            }));
        }
        // Each edge the class rests inside, once: at the point it is cut.
        let edges: BTreeSet<EdgeKey> = (records.on_edges.iter())
            .filter(|(v, _)| of_class(v))
            .map(|&(_, e)| e)
            .collect();
        let feet = edges.into_iter().filter_map(|e| {
            let mut cuts = ties.cut_points(e).into_iter().map(|(at, _)| at);
            match cuts.find(|&cut| ties.one_point(cut, here))? {
                TiePoint::Vertex(v) => Some((v, e)),
                TiePoint::Meeting(_) => None,
            }
        });
        for (v, e) in feet {
            let read = || {
                let edge = body.edges.get(e)?;
                let from = TiePoint::Vertex(v);
                Some(Stand {
                    at: body.edge(e)?.certified()?.carrier().eval(foot(v, e)?),
                    foot: true,
                    sides: [edge.he_plus, edge.he_minus]
                        .into_iter()
                        .filter_map(|he| side(he, Some(from)))
                        .collect(),
                })
            };
            stands.extend(read());
        }
        for (i, a) in stands.iter().enumerate() {
            // Two vertices' sides are [`ties_across`]'s.
            for b in stands[i + 1..].iter().filter(|b| a.foot || b.foot) {
                let Some(gap) = apart(a.at, b.at, band) else {
                    continue;
                };
                for (x, x_far) in &a.sides {
                    for (y, y_far) in &b.sides {
                        let far = [*x_far, *y_far];
                        let lune = close_a_lune(here, far, |a, b| ties.one_point(a, b));
                        if lune {
                            continue;
                        }
                        if let Some(tie) = kept_tie(x, y, gap, band) {
                            kept.push(FootTie {
                                at,
                                tie,
                                inside: [a.foot, b.foot],
                            });
                        }
                    }
                }
            }
        }
    }
    kept
}

/// The distance between `v` and `w`: zero on one point key, whatever the
/// scalar makes of a point less itself; else theirs where it is decided zero at
/// the band, as the census decides a recorded pair's, and `None` otherwise.
fn one_place<T: Decide>(body: &Body<T>, v: VertexKey, w: VertexKey, band: Band) -> Option<T> {
    let on = [v, w].map(|v| Some(body.vertices.get(v)?.point));
    let [v, w] = [on[0]?, on[1]?];
    if v == w {
        return Some(T::zero());
    }
    apart(*body.points.get(v)?, *body.points.get(w)?, band)
}

/// The distance between two points a record puts at one place, where it is
/// decided zero at the band; `None` otherwise.
fn apart<T: Decide>(p: Point3<T>, q: Point3<T>, band: Band) -> Option<T> {
    let gap = (q - p).norm();
    let decided = crate::validate::decide(TiedVertexRead::Gap, Margin::of(gap), band);
    (decided == Ok(Sign::Zero)).then_some(gap)
}

/// **The tie of two sides whose starts stand `gap` apart**, where they leave
/// along one ray ([`tied`]) and part decidedly ([`read_tie_off`]); `None`
/// where they do not, or that is not decided.
fn kept_tie<T: Decide>(
    x: &Leaving<T>,
    y: &Leaving<T>,
    gap: T,
    band: Band,
) -> Option<TiedVertex<T>> {
    if !tied(x, y, band) {
        return None;
    }
    read_tie_off(x, y, Some(gap), None, band).ok()
}

#[cfg(test)]
mod across_rows;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod rows {
    use super::{
        Leaving, Settled, TieGap, TieRefused, leaving_inside, read_at_corner, read_tie, settle,
        tied,
    };
    use crate::entity::FaceKey;
    use geom_brep::WedgeEnd;
    use geom_core::interval::Interval;
    use geom_core::{Band, Decide, Margin, Tol, Vec3};
    use slotmap::KeyData;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A lever of exactly `length`, read as a reach is.
    fn lever<T: Decide>(length: f64) -> geom_core::Lever<T> {
        let o = geom_core::Point3::origin();
        geom_brep::ExtentBall::point(o + Vec3::new(length, 0.0, 0.0).map(T::from_f64)).lever_from(o)
    }

    /// A side leaving the origin along the unit `dir`, bending by `bend`,
    /// its edge's extent `inf` from below and `sup` from above.
    fn side_between<T: Decide>(
        k: u64,
        dir: Vec3<T>,
        bend: Vec3<T>,
        inf: f64,
        sup: f64,
    ) -> Leaving<T> {
        Leaving {
            he: KeyData::from_ffi(k | 1 << 32).into(),
            edge: KeyData::from_ffi(k | 1 << 32).into(),
            plus: true,
            dir: dir.normalize(),
            bend,
            extent: lever(inf),
            reach: lever(sup),
            straight: false,
        }
    }

    /// [`side_between`] with one extent.
    fn side<T: Decide>(k: u64, dir: [f64; 3], bend: [f64; 3], extent: f64) -> Leaving<T> {
        let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
        side_between(k, v(dir), v(bend), extent, extent)
    }

    fn face() -> FaceKey {
        KeyData::from_ffi(7 | 1 << 32).into()
    }

    /// The band's midpoint, between its zero and its escalation: a
    /// margin there is in band.
    fn in_band() -> f64 {
        0.5 * (band().zero() + band().escalate())
    }

    /// **At a point inside an edge each half's side runs to the end that
    /// half walks to**, the half asked for first and the rest of the edge
    /// behind it, whichever of the two is asked: a point a short way on
    /// lies along the side's direction, and its extent is that part's, a
    /// third of the edge or the two thirds left. On a brick's lines and a
    /// sphere cap's rim. Red if a side of the reversed half runs the
    /// carrier's way, or is levered over the other part.
    #[test]
    fn a_point_inside_an_edge_has_a_side_out_to_each_end_whichever_half_is_asked() {
        use crate::test_support_fixtures::{brick, sphere_cap};
        let one = (0.0, 1.0);
        let block: crate::Body<f64> = brick(one, one, one, Tol::witness());
        let (cap, _) = sphere_cap(0.5, Tol::witness());
        let mut kinds = [0, 0];
        for body in [&block, &cap] {
            for (key, edge) in body.edges() {
                let view = body.edge(key).unwrap();
                let curve = view.certified().unwrap();
                let (carrier, (t0, t1)) = (curve.carrier(), curve.params());
                kinds[usize::from(carrier.is_curved())] += 1;
                let t = t0 + (t1 - t0) / 3.0;
                let halves = [(edge.he_plus, t1), (edge.he_minus, t0)];
                for [asked, other] in [halves, [halves[1], halves[0]]] {
                    let (sides, deriv) = leaving_inside(body, asked.0, t).unwrap();
                    assert!(
                        sides[0].dir.dot(deriv) > 0.0,
                        "{key:?}: along the half asked"
                    );
                    for (side, (he, end)) in sides.iter().zip([asked, other]) {
                        assert_eq!((side.he, side.edge), (he, key));
                        assert_eq!(side.leaves_edge_start(), he == edge.he_plus);
                        let on = carrier.eval(t + (end - t) * 1e-3) - carrier.eval(t);
                        assert!(
                            on.dot(side.dir) > 0.999 * on.norm(),
                            "{key:?}, {he:?}: runs to its own end"
                        );
                        let part = geom_brep::edge_extent_inf(carrier, t.min(end), t.max(end));
                        assert_eq!(side.extent.length(), part.length(), "{key:?}, {he:?}");
                    }
                    assert_ne!(sides[0].extent.length(), sides[1].extent.length());
                }
            }
        }
        assert!(kinds[0] > 0 && kinds[1] > 0, "lines and arcs: {kinds:?}");
    }

    /// **A small decided angle is no tie; one inside the band is.** Two
    /// lines a metre long leaving one point: at an angle whose sine over
    /// the metre is twice the band's escalation they are two rays; at
    /// one whose sine is in band, and at one whose sine reads zero, they
    /// leave along one. Read at both scalars. Red if the first order's
    /// strictness is dropped (an in-band sine read as apart).
    #[test]
    fn a_small_decided_angle_is_no_tie_and_one_in_band_is() {
        fn at<T: Decide>(what: &str) {
            let ray = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let escalate = band().escalate();
            for (theta, want) in [(2.0 * escalate, false), (in_band(), true), (0.0, true)] {
                let other = side::<T>(2, [theta.cos(), theta.sin(), 0.0], [0.0; 3], 1.0);
                assert_eq!(tied(&ray, &other, band()), want, "{what}: θ = {theta:e}");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **The detection's sine at the band's edge.** Two unit tangents,
    /// the second levered at an arm placed so their sine times it is
    /// exactly the band's escalation, read as apart, and one ulp of arm
    /// shorter, tied: the boundary is the decision's own, read by
    /// nothing else. Red if the sine or the arm is moved by an ulp.
    #[test]
    fn the_detections_sine_at_the_bands_edge() {
        let escalate = band().escalate();
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 1e-3, 0.0));
        let sine = x.normalize().cross(y.normalize()).norm();
        // The least arm whose margin reaches the escalation.
        let mut arm = escalate / sine;
        while sine * arm < escalate {
            arm = arm.next_up();
        }
        while sine * arm.next_down() >= escalate {
            arm = arm.next_down();
        }
        let at = |arm: f64| {
            let a = side_between::<f64>(1, x, Vec3::zero(), arm, arm);
            let b = side_between::<f64>(2, y, Vec3::zero(), 1.0, 1.0);
            tied(&a, &b, band())
        };
        assert!(!at(arm), "at the escalation: two rays (arm {arm:e})");
        assert!(at(arm.next_down()), "an ulp short: one ray");
    }

    /// **Two sides along one line the opposite ways are no tie**: a
    /// line running on through the vertex, or a line running tangent
    /// into an arc. Red if the sense is not asked.
    #[test]
    fn opposite_rays_are_no_tie() {
        let out = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let back = side::<f64>(2, [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
        assert!(!tied(&out, &back, band()));
    }

    /// **An undecided sense is a tie.** Two sides along one ray whose
    /// shorter edge is shorter than the band's zero: neither their sine
    /// nor their sense decides at that arm, and the pair is a tie, to be
    /// decided or refused one order down; so are two along opposite
    /// rays there. Red if "not tied" is read off a sense not decided
    /// opposed.
    #[test]
    fn an_undecided_sense_on_a_short_arm_is_a_tie() {
        fn at<T: Decide>(what: &str) {
            let short = 0.5 * band().zero();
            let a = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], short);
            let b = side::<T>(2, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
            let c = side::<T>(3, [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
            assert!(tied(&a, &b, band()), "{what}: one ray");
            assert!(tied(&a, &c, band()), "{what}: opposed, undecided");
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **Which side a horn turns to.** About `+z`, a line along `x`
    /// leaving and an arc of curvature 1 bending toward `+y` arriving:
    /// the face is the horn between them (`Cusp`, κ_rel 1, `across` +y);
    /// read the other way round it is the whole turn but the horn
    /// (`Slit`); with no face, the same tie, no horn. At both scalars.
    /// Red if the reading's normal or its order is reversed.
    #[test]
    fn a_tie_turns_to_the_side_its_curvatures_part() {
        fn at<T: Decide>(what: &str) -> [crate::TiedVertex<T>; 3] {
            let n = Vec3::new(0.0, 0.0, 1.0).map(T::from_f64);
            let line = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let arc = side::<T>(2, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
            let horn = read_tie(&line, &arc, Some((face(), n)), band()).unwrap();
            assert_eq!(horn.horn(), Some((face(), WedgeEnd::Cusp)), "{what}");
            let whole = read_tie(&arc, &line, Some((face(), n)), band()).unwrap();
            assert_eq!(whole.horn(), Some((face(), WedgeEnd::Slit)), "{what}");
            let alone = read_tie(&line, &arc, None, band()).unwrap();
            assert_eq!(alone.horn(), None, "{what}");
            [horn, whole, alone]
        }
        at::<Interval>("interval");
        for tie in at::<f64>("f64") {
            assert!(
                (tie.kappa_rel - 1.0).abs() < 1e-12,
                "κ_rel {}",
                tie.kappa_rel
            );
            assert!(tie.across().dot(tie.ray).abs() < 1e-12, "across ⊥ ray");
        }
        let [horn, whole, _] = at::<f64>("f64");
        assert!(
            (horn.across() - Vec3::new(0.0, 1.0, 0.0)).norm() < 1e-12,
            "the horn parts toward +y"
        );
        assert!(
            (whole.across() - Vec3::new(0.0, -1.0, 0.0)).norm() < 1e-12,
            "read back, toward −y"
        );
    }

    /// **A tie keeps each side's end in that side's slot**
    /// ([`crate::TiedVertex::from_start`] beside
    /// [`crate::TiedVertex::edges`]): a line leaving the vertex from its
    /// edge's start and an arc leaving it from its edge's end, read in
    /// either order, with a horn and without, keep the line's end with
    /// the line and the arc's with the arc. A reader asking a tie by an
    /// edge's end ([`crate::injective`]'s lens and horn readings) finds
    /// no tie, or the other end's, where the slots are swapped. Red if
    /// either construction writes the ends out of the sides' order.
    #[test]
    fn a_tie_keeps_each_sides_end_in_its_slot() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let line = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let arc = Leaving {
            plus: false,
            ..side::<f64>(2, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0)
        };
        for horn in [Some((face(), n)), None] {
            let tie = read_tie(&line, &arc, horn, band()).unwrap();
            assert_eq!(
                (tie.edges(), tie.from_start()),
                ([line.edge, arc.edge], [true, false]),
                "the line first, horn {horn:?}"
            );
            let tie = read_tie(&arc, &line, horn, band()).unwrap();
            assert_eq!(
                (tie.edges(), tie.from_start()),
                ([arc.edge, line.edge], [false, true]),
                "the arc first, horn {horn:?}"
            );
        }
    }

    /// **Curvatures alike within the band refuse in band, at the shorter
    /// arm.** A line a metre long and an arc a kilometre long, tangent,
    /// their curvatures apart by twice the band's midpoint: the sagitta
    /// that makes over the metre is in band, so the tie is refused in
    /// band, with a horn and without; over the kilometre it would read a
    /// million times that, past it. Red if the arm is the longer side's,
    /// or an in-band parting is read as a side.
    #[test]
    fn curvatures_alike_within_the_band_refuse_in_band() {
        fn at<T: Decide>(what: &str) {
            let n = Vec3::new(0.0, 0.0, 1.0).map(T::from_f64);
            let line = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let arc = side::<T>(2, [1.0, 0.0, 0.0], [0.0, 2.0 * in_band(), 0.0], 1e3);
            for horn in [Some((face(), n)), None] {
                let got = read_tie(&line, &arc, horn, band());
                assert!(matches!(got, Err(TieRefused::InBand(_))), "{what}: {got:?}");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **The parting's sagitta at the band's edge.** A line and an arc
    /// tangent, both a metre long: at the least curvature whose sagitta
    /// over the metre, `κ·1²/2`, reaches the band's escalation the tie
    /// is decided; an ulp of curvature less, it is refused in band. The
    /// boundary is computed from the margin's own formula, apart from
    /// the reading. Red if the bend or the arm is moved by an ulp.
    #[test]
    fn the_partings_sagitta_at_the_bands_edge() {
        let escalate = band().escalate();
        let mut kappa = 2.0 * escalate;
        while Margin::sagitta(kappa, lever::<f64>(1.0)).value() < escalate {
            kappa = kappa.next_up();
        }
        while Margin::sagitta(kappa.next_down(), lever::<f64>(1.0)).value() >= escalate {
            kappa = kappa.next_down();
        }
        let n = Vec3::new(0.0, 0.0, 1.0);
        let at = |k: f64, horn| {
            let line = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let arc = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, k, 0.0], 1.0);
            read_tie(&line, &arc, horn, band())
        };
        for horn in [Some((face(), n)), None] {
            assert!(
                at(kappa, horn).is_ok(),
                "at the escalation: decided (κ {kappa:e})"
            );
            assert!(
                matches!(at(kappa.next_down(), horn), Err(TieRefused::InBand(_))),
                "an ulp less: in band"
            );
        }
    }

    /// **Two that curve alike refuse as alike**: two lines along
    /// one ray, and an ellipse at the end of its major axis against its
    /// osculating circle (`a = 2, b = 1` against `r = 1/2`, both of
    /// curvature 2: four-point contact, parting at fourth order), whose
    /// parting reads Zero at both bounds of the arm.
    /// Red if a Zero parting is read as a side, or passed.
    #[test]
    fn two_that_curve_alike_refuse_as_alike() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let a = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let b = side::<f64>(2, [1.0, 0.0, 0.0], [0.0; 3], 2.0);
        assert_eq!(
            read_tie(&a, &b, None, band()).err(),
            Some(TieRefused::CurveAlike)
        );
        let ellipse = side::<f64>(3, [1.0, 0.0, 0.0], [0.0, 2.0, 0.0], 1.0);
        let circle = side::<f64>(4, [1.0, 0.0, 0.0], [0.0, 2.0, 0.0], 1.0);
        for horn in [Some((face(), n)), None] {
            assert_eq!(
                read_tie(&ellipse, &circle, horn, band()).err(),
                Some(TieRefused::CurveAlike)
            );
        }
    }

    /// **A Zero is told by the curvatures at the vertex.** A line and an
    /// arc of curvature 1 along one ray, the shorter `a` long: past
    /// `√(2·escalate)` the tie is kept; under `√(2·zero)` it reads Zero,
    /// and since the two curve apart at a rate of one it is narrow, not
    /// alike. Two arcs of curvature 1 and `1 + 1e-12` on the same short
    /// arm are alike. Red if the cause is chosen without reading the
    /// curvatures, either way.
    #[test]
    fn a_short_arm_whose_curvatures_differ_is_narrow_not_alike() {
        let zero = band().zero();
        let line = |a: f64| side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], a);
        let arc = |a: f64, k: f64| side::<f64>(2, [1.0, 0.0, 0.0], [0.0, k, 0.0], a);
        let long = 2.0 * band().escalate().sqrt();
        assert!(read_tie(&line(long), &arc(long, 1.0), None, band()).is_ok());
        let short = 0.5 * (2.0 * zero).sqrt();
        assert_eq!(
            read_tie(&line(short), &arc(short, 1.0), None, band()).err(),
            Some(TieRefused::Narrow(TieGap::Zero)),
            "a line and an arc on a short arm"
        );
        assert_eq!(
            read_tie(&arc(short, 1.0), &arc(short, 1.0 + 1e-12), None, band()).err(),
            Some(TieRefused::CurveAlike),
            "two arcs alike on the same arm"
        );
    }

    /// The two sides leaving the start of an arc cap's arc
    /// ([`crate::test_support_fixtures::arc_cap`]): the unit circle's arc
    /// over `±half`, closed by its chord, a face of two edges that meet at
    /// both ends.
    fn cap_sides(half: f64) -> (crate::Body<f64>, [Leaving<f64>; 2]) {
        let tol = geom_core::Tol::witness();
        let circle = geom::Curve3::circle(
            geom_core::Point3::origin(),
            Vec3::unit_z(),
            geom_core::Size::fixture(1.0),
            Vec3::unit_x(),
        );
        let (body, _) =
            crate::test_support_fixtures::arc_cap(circle, (-half, half), Vec3::zero(), tol);
        let start = circle_start(&body, half);
        let sides: Vec<_> = body
            .half_edges
            .iter()
            .filter(|(_, h)| h.start == start)
            .filter_map(|(he, _)| super::leaving(&body, he))
            .collect();
        let [x, y] = sides.try_into().expect("two sides leave the arc's start");
        (body, [x, y])
    }

    /// The vertex at the arc's start, `(cos half, −sin half)`.
    fn circle_start(body: &crate::Body<f64>, half: f64) -> crate::entity::VertexKey {
        let p = geom_core::Point3::new(half.cos(), -half.sin(), 0.0);
        body.vertex_points()
            .find(|(_, q)| (*q - p).norm() < 1e-12)
            .map(|(v, _)| v)
            .expect("the arc's start is a vertex")
    }

    /// **A lune is read at its width, tied or not.** An arc cap over
    /// `±half` is `half²/2` wide, near enough. Past the band's
    /// escalation it reads definite, in band it refuses in band, inside
    /// the zero it refuses Zero, from whichever side the pair is read
    /// first; a half disc's two sides leave their ends square, not the
    /// same way, and are no lune. Red if the width is not read, or the
    /// half disc is (its height off the diameter is 1, which would pass).
    #[test]
    fn a_lune_is_read_at_its_width_and_a_half_disc_is_no_lune() {
        let band = band();
        let width = |w: f64| (2.0 * w).sqrt();
        for (half, want) in [
            (width(3.0 * band.escalate()), "definite"),
            (width(3.0 * band.zero()), "in band"),
            (width(0.3 * band.zero()), "zero"),
        ] {
            let (body, [x, y]) = cap_sides(half);
            for (a, b) in [(&x, &y), (&y, &x)] {
                let got = super::lune(&body, a, b, band);
                assert!(
                    match want {
                        "definite" => matches!(got, Some(Ok(()))),
                        "in band" => {
                            matches!(got, Some(Err(TieRefused::Narrow(TieGap::InBand(_)))))
                        }
                        _ => got == Some(Err(TieRefused::Narrow(TieGap::Zero))),
                    },
                    "half {half:e}, {want}: {got:?}"
                );
            }
        }
        let (body, [x, y]) = cap_sides(core::f64::consts::FRAC_PI_2);
        assert_eq!(super::lune(&body, &x, &y, band), None, "a half disc");
    }

    /// **The both-bounds guard at the band's edge.** A line and an arc
    /// whose shorter side's extent is 1 from below and 2 from above, their
    /// curvatures apart by one ulp less than the escalation's over a
    /// metre: the sagitta over the lower bound is an ulp short of
    /// deciding, over the upper bound four times past it, so the two
    /// disagree and the tie refuses in band. Red if the lower bound alone
    /// is moved by an ulp, or one bound is read without the other.
    #[test]
    fn the_lower_bound_at_the_edge_with_a_wider_upper_refuses_in_band() {
        let escalate = band().escalate();
        let mut kappa = 2.0 * escalate;
        while Margin::sagitta(kappa, lever::<f64>(1.0)).value() < escalate {
            kappa = kappa.next_up();
        }
        while Margin::sagitta(kappa.next_down(), lever::<f64>(1.0)).value() >= escalate {
            kappa = kappa.next_down();
        }
        let k = kappa.next_down();
        let x = Vec3::new(1.0, 0.0, 0.0);
        let line = side_between::<f64>(1, x, Vec3::zero(), 1.0, 2.0);
        let arc = side_between::<f64>(2, x, Vec3::new(0.0, k, 0.0), 1.0, 2.0);
        let got = read_tie(&line, &arc, None, band()).map(|_| ());
        assert!(matches!(got, Err(TieRefused::InBand(_))), "{got:?}");
    }

    /// **A Zero is acted on only where the arm's two bounds agree.** A
    /// parting whose sagitta reads Zero at the shorter side's extent
    /// from below but in band at its extent from above is refused in
    /// band, not refused as a Zero. Red if the Zero is levered at
    /// the extent from below alone.
    #[test]
    fn a_zero_at_the_lower_bound_alone_refuses_in_band() {
        let (inf, sup) = (1.0_f64, 3.0);
        let k = 2.0 * 0.5 * band().zero() / inf.powi(2);
        let x = side_between::<f64>(1, Vec3::new(1.0, 0.0, 0.0), Vec3::zero(), inf, sup);
        let y = side_between::<f64>(
            2,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, k, 0.0),
            5.0,
            5.0,
        );
        assert!(matches!(
            read_tie(&x, &y, None, band()),
            Err(TieRefused::InBand(_))
        ));
    }

    /// **A poisoned curvature reads no likeness**: where the larger
    /// curvature does not read, [`curve_alike`] answers `None` and the
    /// Zero's cause is [`TieRefused::Unread`], which aborts, not
    /// [`TieRefused::CurveAlike`], which stands unbuilt. Red if a NaN or
    /// infinite bend is read as two sides alike.
    #[test]
    fn a_poisoned_curvature_is_no_likeness() {
        let line = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        for bad in [f64::INFINITY, f64::NAN] {
            let arc = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, bad, 0.0], 1.0);
            assert_eq!(super::curve_alike(&line, &arc, 0.0, band()), None, "{bad}");
            assert_eq!(
                super::zero_cause(&line, &arc, 0.0, band()),
                TieRefused::Unread
            );
            assert!(
                super::zero_cause(&line, &arc, 0.0, band())
                    .refusal()
                    .is_err()
            );
        }
    }

    /// **A parting that does not read refuses, with a horn and without**:
    /// an infinite or NaN curvature reads `Unread`; at the interval
    /// scalar, a parting whose enclosure straddles zero far past the band
    /// reads in band. Red if either is laundered into a pass.
    #[test]
    fn a_parting_that_does_not_read_refuses_on_every_path() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let line = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        for bad in [f64::INFINITY, f64::NAN] {
            let arc = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, bad, 0.0], 1.0);
            for horn in [Some((face(), n)), None] {
                assert_eq!(
                    read_tie(&line, &arc, horn, band()).err(),
                    Some(TieRefused::Unread),
                    "{bad}"
                );
            }
        }
        let i = |x: f64| Interval::from_bounds(x, x);
        let x =
            side_between::<Interval>(1, Vec3::new(i(1.0), i(0.0), i(0.0)), Vec3::zero(), 1.0, 1.0);
        let y = side_between::<Interval>(
            2,
            Vec3::new(i(1.0), i(0.0), i(0.0)),
            Vec3::new(i(0.0), Interval::from_bounds(-1e-2, 1e-2), i(0.0)),
            1.0,
            1.0,
        );
        let ni = n.map(i);
        for horn in [Some((face(), ni)), None] {
            let got = read_tie(&x, &y, horn, band());
            assert!(matches!(got, Err(TieRefused::InBand(_))), "{got:?}");
        }
    }

    /// **`settle`'s arms, given the one-carrier reading.** Two
    /// straight sides alike are handed on where the reading says one
    /// carrier, and pass as [`Settled::StraightNotOneLine`] where it
    /// does not; two arcs alike are handed on, or refuse `CurveAlike`;
    /// a line and an arc that part decide and are kept. The closure
    /// stands in for the reading, so this row pins the arms and not what
    /// `tied_vertex_errors` composes into it: the keel, K-probe and
    /// sliver-corner rows pin that. Red if an arm is swapped.
    #[test]
    fn a_pair_along_one_carrier_is_handed_on_and_two_curves_refuse() {
        let straight = |mut s: Leaving<f64>| {
            s.straight = true;
            s
        };
        let (a, b) = (
            straight(side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0)),
            straight(side::<f64>(2, [1.0, 0.0, 0.0], [0.0; 3], 2.0)),
        );
        assert!(matches!(
            settle(&a, &b, read_tie(&a, &b, None, band()), || true),
            Settled::Coincident
        ));
        assert!(matches!(
            settle(&a, &b, read_tie(&a, &b, None, band()), || false),
            Settled::StraightNotOneLine
        ));
        let (c, d) = (
            side::<f64>(3, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0),
            side::<f64>(4, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0),
        );
        assert!(matches!(
            settle(&c, &d, read_tie(&c, &d, None, band()), || true),
            Settled::Coincident
        ));
        assert!(matches!(
            settle(&c, &d, read_tie(&c, &d, None, band()), || false),
            Settled::Refused(TieRefused::CurveAlike)
        ));
        assert!(matches!(
            settle(&a, &c, read_tie(&a, &c, None, band()), || true),
            Settled::Kept(_)
        ));
    }

    /// **An ellipse and its osculating circle tie at higher order**: the
    /// ellipse `a = 2`, `b = 1` and its osculating circle at `θ = π/4`, off
    /// its vertices, leaving that point together. Their curvature vectors
    /// there are one, so the tie reads `CurveAlike`, and `settle` refuses
    /// it where the census reads them as no overlap along one curve
    /// (`census::curved::tests::a_meeting_of_two_curves_that_are_not_one_is_no_overlap`).
    /// Red if the parting is read past second order here.
    #[test]
    fn an_ellipse_and_its_osculating_circle_tie_at_higher_order() {
        let e = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(geom_core::Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
        ));
        let theta = core::f64::consts::FRAC_PI_4;
        let (d1, d2) = (e.deriv(theta), e.deriv2(theta));
        let bend = geom_brep::curvature_vector(d1, d2);
        let ellipse = side_between::<f64>(1, d1, bend, 1.0, 1.0);
        let circle = side_between::<f64>(2, d1, bend, 1.0, 1.0);
        let read = read_tie(&ellipse, &circle, None, band());
        assert_eq!(read.err(), Some(TieRefused::CurveAlike));
        assert!(matches!(
            settle(
                &ellipse,
                &circle,
                read_tie(&ellipse, &circle, None, band()),
                || false
            ),
            Settled::Refused(TieRefused::CurveAlike)
        ));
    }

    /// **A corner normal whose reading escalated refuses the tie in
    /// band**, never read as two faces' sides; one the door does not give
    /// is. Red if the escalation is dropped to `None`.
    #[test]
    fn an_escalated_corner_normal_refuses_the_tie() {
        let line = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let arc = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
        let diag = crate::validate::decide(
            crate::tied_vertex::TiedVertexRead::Ray,
            Margin::of(in_band()),
            band(),
        )
        .expect_err("in band");
        assert!(matches!(
            read_at_corner(Err(diag.erased()), face(), &line, &arc, band()),
            Err(TieRefused::InBand(_))
        ));
        let alone = read_at_corner(Ok(None), face(), &line, &arc, band()).unwrap();
        assert_eq!(alone.horn(), None);
    }
}
