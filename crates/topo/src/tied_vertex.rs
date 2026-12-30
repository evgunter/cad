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
//! **An edge into a corner** ([`into_corner_errors`], Ev's ruling in
//! PR 9070): a side that leaves the vertex in another face's tangent
//! plane there, strictly inside that face's corner and tied to neither of
//! its sides, is no pair of sides, so no tie reads it. It is read as one
//! side against one face: the side it bends to off the face, one order
//! down (the edge's curvature vector along the face's outward normal,
//! less the face's own normal section along the ray, as a sagitta at the
//! shortest of the edge's and the corner's sides from below and from
//! above), decided past the band, is kept as a fact of the vertex
//! ([`crate::IntoCorner`]). A face of the edge that leaves it, at first
//! order, to the other side of the face's tangent plane than the edge
//! bends to passes through the face: a finding
//! ([`IntoCornerRefused::Cross`]), but for a face whose corner at the
//! vertex is a horn with the edge ([`horns`]), which runs off the edge
//! only one order down and is not read as crossing at first order: there
//! the edge keeps no fact and refuses nothing. A bend inside the band refuses naming
//! the edge and the face ([`IntoCornerRefused::InBand`]). No arm and no
//! run is kept.
//!
//! **What is not read.** A side on an uncertified carrier (check 2's);
//! an edge into the corner of a face whose normal at the vertex does not
//! read, or escalates, or of a spline face, whose normal section is not
//! read here: such an edge keeps no fact and refuses nothing, and the
//! embedding question refuses its pair naming the vertex, as before; and
//! an edge whose leaving, or whose lying inside the corner, the band
//! leaves undecided at first order, which keeps no fact either; and an
//! edge whose bend reads Zero at both bounds: it stays within the band of
//! the face along its arm, so it lies along the face rather than leaving
//! into its corner (a line on a plane, a ruling on a cylinder), and it
//! keeps no fact and refuses nothing, as before; so, without reading its
//! bend, does an edge one of whose faces reads one carrier with the
//! corner's face ([`on_the_faces_carrier`]): it lies on that carrier, and
//! whatever bend its own carrier reads off it (a fitted intersection
//! curve's) is that carrier's error, not a side.

use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Sign, Vec3};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, HalfEdgeKey, VertexKey};
use crate::rest_facts::{TiedVertex, Tier3Facts};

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
        /// A side leaves the vertex in a face's tangent plane.
        ///
        /// The sine of the side's unit tangent off the face's tangent
        /// plane at the vertex, levered at the side's extent from below,
        /// metres ([`into_corner_errors`]).
        IntoCornerRise,
        /// A side bends off the face whose corner it leaves into.
        ///
        /// The side's curvature vector along the face's outward normal,
        /// less the face's normal section along the side's ray (1/m), as
        /// its sagitta at the shortest of the side's and the corner's
        /// extents from below, metres.
        IntoCornerBend,
        /// That bend's two readings disagree.
        IntoCornerBendStraddle,
        /// A face of the side leaves it to one side of the face.
        ///
        /// The face's in-face direction off the side at the vertex along
        /// the corner face's outward normal, levered at the side's extent
        /// from below, metres.
        IntoCornerOff,
        /// Whether the side leaves the corner's first bound inward.
        IntoCornerAfterLeaving,
        /// Whether it lies short of the corner's second bound.
        IntoCornerBeforeArriving,
        /// Whether the corner turns under or over a half turn.
        IntoCornerTurn,
        /// Whether a corner of no turn is straight or a cusp.
        IntoCornerStraight,
        /// A corner sign's two readings disagree.
        IntoCornerStraddle,
        /// A side's order against a corner bound one order down.
        IntoCornerWedgeBend,
        /// That order's two readings disagree.
        IntoCornerWedgeBendStraddle,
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
    dir: Vec3<T>,
    bend: Vec3<T>,
    extent: Lever<T>,
    reach: Lever<T>,
    straight: bool,
}

/// `he`'s side out of its start; `None` where a key does not resolve or
/// the edge's carrier is not certified.
pub(crate) fn leaving<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> Option<Leaving<T>> {
    let h = body.half_edges.get(he)?;
    let view = body.edge(h.edge)?;
    let (record, curve) = (view.record(), view.certified()?);
    let plus = record.he_plus == he;
    let (deriv, _) = curve.walk_tangents(plus);
    Some(Leaving::out(
        (he, h.edge, plus),
        [deriv, curve.walk_departure_deriv2(plus)],
        (curve.carrier(), curve.params()),
    ))
}

impl<T: Decide> Leaving<T> {
    /// `he`'s side, the half of its edge `plus` says, that leaves with the
    /// first two derivatives `jet` over the part `t0..t1` of `carrier`.
    fn out(
        (he, edge, plus): (HalfEdgeKey, EdgeKey, bool),
        [deriv, deriv2]: [Vec3<T>; 2],
        (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    ) -> Self {
        Self {
            he,
            edge,
            plus,
            dir: deriv.normalize(),
            bend: geom_brep::curvature_vector(deriv, deriv2),
            extent: geom_brep::edge_extent_inf(carrier, t0, t1),
            reach: geom_brep::edge_extent_sup(carrier, t0, t1),
            straight: matches!(carrier, geom::Curve3::Line(_)),
        }
    }

    /// Its curvature vector where it leaves.
    pub(crate) fn bend(&self) -> Vec3<T> {
        self.bend
    }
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
    let edge = body.half_edges.get(he)?.edge;
    let mate = crate::validate::mate(body, he)?;
    let view = body.edge(edge)?;
    let (record, curve) = (view.record(), view.certified()?);
    let (carrier, (t0, t1)) = (curve.carrier(), curve.params());
    let (deriv, deriv2) = (carrier.deriv(t), carrier.deriv2(t));
    let out = |he| {
        let plus = record.he_plus == he;
        let (deriv, ahead) = if plus {
            (deriv, (t, t1))
        } else {
            (-deriv, (t0, t))
        };
        (
            Leaving::out((he, edge, plus), [deriv, deriv2], (carrier, ahead)),
            deriv,
        )
    };
    let ((ahead, deriv), (behind, _)) = (out(he), out(mate));
    Some(([ahead, behind], deriv))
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
            Err(raised) => Err(TieRefused::Narrow(TieGap::InBand(raised.erased()))),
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
    let square = parting(x, y);
    if ![square.x, square.y, square.z]
        .into_iter()
        .all(geom_core::Real::is_bounded)
    {
        return Err(TieRefused::Unread);
    }
    let (direction, size) = square.direction_and_length();
    let (arm, reach) = (x.extent.min(y.extent), x.reach.min(y.reach));
    match geom_brep::decide_at_lever(
        (TiedVertexRead::Parting, TiedVertexRead::PartingStraddle),
        geom_brep::LeverBounds::Between {
            below: arm,
            above: reach,
        },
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
        Err(raised) => return Err(TieRefused::InBand(raised.erased())),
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

/// A face's corner at a vertex: the face, its leaving side and the side
/// its loop arrives along (the mate of the half-edge before it, which
/// leaves the vertex).
type CornerAt = (FaceKey, HalfEdgeKey, HalfEdgeKey);

/// Each vertex's leaving sides, and each vertex's faces' corners
/// ([`at_vertices`]).
type AtVertices<T> = (
    SecondaryMap<VertexKey, Vec<Leaving<T>>>,
    SecondaryMap<VertexKey, Vec<CornerAt>>,
);

/// **Every side leaving each vertex, and every face's corner there**, in
/// half-edge arena order: what [`tied_vertex_errors`] and
/// [`into_corner_errors`] read.
fn at_vertices<T: Decide>(body: &Body<T>) -> AtVertices<T> {
    let mut sides: SecondaryMap<VertexKey, Vec<Leaving<T>>> = SecondaryMap::new();
    let mut corners: SecondaryMap<VertexKey, Vec<CornerAt>> = SecondaryMap::new();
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
    (sides, corners)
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
    let (sides, corners) = at_vertices(body);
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
                {
                    let fit = |s: &Leaving<T>| body.edge(s.edge).and_then(|e| e.certified()).is_some_and(|c| matches!(c.carrier(), geom::Curve3::Nurbs(_)|geom::Curve3::Periodic(_)));
                    let kinds = |s: &Leaving<T>| { let k = |he| body.face_of_half_edge(he).and_then(|f| body.face_surface(f).ok()).map_or("?".to_owned(), |g| format!("{g:?}").chars().take_while(|c| c.is_alphanumeric()).collect::<String>()); let mut v = [k(s.he), crate::validate::mate(body, s.he).map_or("?".to_owned(), k)]; v.sort(); let line = s.straight; format!("{}[{}-{}]", if fit(s) {"fit"} else if line {"line"} else {"conic"}, v[0], v[1]) };
                    if fit(x) || fit(y) {
                        let is = tied(x, y, band);
                        let sine = x.dir.cross(y.dir).norm();
                        let near = matches!(crate::validate::decide(TiedVertexRead::Ray, Margin::of(sine - T::from_f64(1e-3)), band), Ok(Sign::Negative)) && matches!(sense(x, y, band), Ok(Sign::Positive));
                        if is || near { panic!("PROBE tied={is} {} {} same={} sine={sine:?}", kinds(x), kinds(y), x.edge == y.edge) }
                    }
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

/// Why an edge leaving a vertex tangent into another face's corner was
/// not kept as a fact of the vertex ([`into_corner_errors`]), and why tier
/// 3 refused it ([`crate::ValidationError::EdgeIntoCornerUnparted`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission**, as [`TieRefused`] is not, for the same
/// reason: `pncad` re-exports `topo` whole, so a Rust caller can match it,
/// and the prelude row and the Python word are the façade crate's to
/// write (`work/bind/payload-rungs-behind-struct-payloads.md`).
///
/// **The falsifier is a Python caller who must tell apart a face that
/// passes through the corner's face from an edge that stays within the
/// band of it**: the first is a defect of the body, the second's recourse
/// is to move the operands so the edge clearly bends off the face, and
/// today that caller reads which one out of the sentence. When the façade
/// carries it, delete this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum IntoCornerRefused {
    /// A face of the edge leaves it, at first order, to the other side of
    /// the corner's face than the edge bends to one order down: that face
    /// passes through the corner's face beside the vertex.
    Cross(FaceKey),
    /// The edge's bend off the face is in band at a bound of its arm, or
    /// reads differently at the two: whether it bends off the face, and
    /// to which side, is not jet-determinate at this tolerance.
    InBand(Indeterminate),
}

impl IntoCornerRefused {
    /// **What this refusal is to a caller of the door whose result it
    /// refuses**: the class of its one ending at rest
    /// ([`Self::end`](crate::IntoCornerRefused::end)): a crossing a
    /// defect, a bend in band ranked by its margin.
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a crossing.
    pub fn refusal(&self) -> geom_brep::recourse::Standing {
        // reads-at: at_rest — an edge into a corner is a finding of the body at rest
        self.end().standing(geom_brep::recourse::Reading::AtRest)
    }
}

/// **Every edge leaving a vertex tangent into another face's corner,
/// read** (module docs, "An edge into a corner"): each kept in `facts`
/// with the side it bends to, each whose bend the band leaves undecided,
/// and each a face of which crosses the corner's face, refused as
/// [`crate::ValidationError::EdgeIntoCornerUnparted`], in vertex-arena
/// order.
///
/// A side is read against a corner of face `F` at the vertex where:
/// - it is on an edge `F` does not bound;
/// - its tangent's rise off `F`'s tangent plane, levered at its extent,
///   reads Zero ([`TiedVertexRead::IntoCornerRise`]);
/// - it is tied to neither of the corner's two sides ([`tied`]);
/// - it lies strictly inside the corner at first order, about `F`'s
///   outward normal ([`crate::validate::wedge_holds_named`]);
/// - `F`'s normal at the vertex and its normal section along the ray read.
///
/// Any other side, and one whose reading of any of these escalates, keeps
/// no fact and refuses nothing; so does one whose only face read crossing
/// `F` is a horn with it at the vertex ([`horns`]), and one on an edge a
/// face of which reads one carrier with `F` ([`on_the_faces_carrier`]).
pub(crate) fn into_corner_errors<T: geom::StoresFoot + geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
    facts: &mut Tier3Facts<T>,
    errors: &mut Vec<crate::ValidationError>,
) {
    let (sides, corners) = at_vertices(body);
    for (vertex, at) in sides.iter() {
        let Some(p) = body
            .vertices
            .get(vertex)
            .and_then(|v| body.points.get(v.point))
            .copied()
        else {
            continue;
        };
        for &(face, out, back) in &corners[vertex] {
            let Some(read) = CornerFace::of(body, face, (out, back), vertex, p, band) else {
                continue;
            };
            for d in at {
                if read.bounds(body, d) {
                    continue;
                }
                let read = read.side_of(body, (at, &corners[vertex]), d, band);
                if read.is_some() && on_the_faces_carrier(body, d, face, band) {
                    continue;
                }
                match read {
                    Some(Ok(side)) => facts.keep_into_corner(
                        vertex,
                        crate::IntoCorner {
                            edge: d.edge,
                            from_start: d.plus,
                            face,
                            side,
                        },
                    ),
                    Some(Err(cause)) => {
                        errors.push(crate::ValidationError::EdgeIntoCornerUnparted {
                            vertex,
                            edge: d.edge,
                            face,
                            cause,
                        });
                    }
                    None => {}
                }
            }
        }
    }
}

/// **Whether `d`'s edge lies on `face`'s carrier**: a face of the edge,
/// other than `face`, reads one carrier with it
/// ([`crate::census::one_carrier()`]: one carrier by the ladder, either
/// orientation, or a coincidence within the band). Such an edge lies on
/// that carrier, so it bends off `face` by nothing (within the band): its
/// bend there is the edge carrier's error alone (a fitted intersection
/// curve's second derivative), never a side, and a face of the edge
/// leaving it to one side ends on `face`'s carrier along the edge without
/// passing through it. It is read as a bend reading Zero is
/// ([`bend_off`]): no fact, no refusal. This is the case where two faces
/// of one carrier meet at a vertex that a curve crosses, and one of them
/// takes the rest of the carrier: the curve's piece along the other leaves
/// into its corner, on its own carrier (two torus faces split by their
/// seam, a rod's or a plane's curve across the seam, the faces turned). A
/// pair read as two carriers, or not read, is not one carrier here, and
/// the side is read as before.
fn on_the_faces_carrier<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    d: &Leaving<T>,
    face: FaceKey,
    band: Band,
) -> bool {
    let halves = [Some(d.he), crate::validate::mate(body, d.he)];
    halves
        .into_iter()
        .flatten()
        .filter_map(|he| body.face_of_half_edge(he))
        .filter(|&g| g != face)
        .any(|g| {
            matches!(
                crate::census::one_carrier(body, g, face, band),
                crate::census::OneCarrier::Same { .. }
            )
        })
}

/// **A face's corner at a vertex, as an edge into it is read**
/// ([`into_corner_errors`]): the face, its outward unit normal at the
/// vertex, how it bends there, and its corner's two sides.
struct CornerFace<T: Decide> {
    face: FaceKey,
    normal: Vec3<T>,
    bend: crate::bound_side::FaceBend<T>,
    sides: [HalfEdgeKey; 2],
    wedge: [crate::validate::WedgeSide<T>; 2],
}

impl<T: Decide> CornerFace<T> {
    /// `face`'s corner `(out, back)` at `vertex`, standing at `p`; `None`
    /// where its normal does not read or escalates, its surface is not
    /// described, or a side of its corner has no departure.
    fn of(
        body: &Body<T>,
        face: FaceKey,
        (out, back): (HalfEdgeKey, HalfEdgeKey),
        vertex: VertexKey,
        p: geom_core::Point3<T>,
        band: Band,
    ) -> Option<Self> {
        let normal = crate::validate::corner_normal(body, face, vertex, band).ok()??;
        let view = body.face(face)?;
        let bend = crate::bound_side::FaceBend::at(view.surface().ok()?, view.sense(), p);
        let wedge = |he| {
            let (_, _, leaving) = crate::validate::side(body, he)?;
            Some(crate::validate::WedgeSide::of(&leaving?))
        };
        Some(Self {
            face,
            normal,
            bend,
            sides: [out, back],
            wedge: [wedge(out)?, wedge(back)?],
        })
    }

    /// Whether `d` is on an edge the face bounds: a side of this corner,
    /// or of another of the face's.
    fn bounds(&self, body: &Body<T>, d: &Leaving<T>) -> bool {
        let of = |he| body.face_of_half_edge(he) == Some(self.face);
        of(d.he) || crate::validate::mate(body, d.he).is_some_and(of)
    }

    /// **The side `d` bends to off the face, where it leaves into this
    /// corner** ([`into_corner_side`]), and a face of `d`'s edge that
    /// crosses the face beside the vertex ([`Self::crossing`]): `None`
    /// where `d` does not leave into the corner, where it lies along the
    /// face, where the face's normal section does not read, or where the
    /// only face of `d`'s edge read crossing is a horn at the vertex
    /// ([`horns`]).
    ///
    /// # Errors
    ///
    /// [`IntoCornerRefused`]: a bend in band, or at the two bounds apart;
    /// a face of `d`'s edge that leaves it to the other side.
    fn side_of(
        &self,
        body: &Body<T>,
        (at, corners): (&[Leaving<T>], &[CornerAt]),
        d: &Leaving<T>,
        band: Band,
    ) -> Option<Result<Sign, IntoCornerRefused>> {
        let bounds: Vec<&Leaving<T>> = at.iter().filter(|s| self.sides.contains(&s.he)).collect();
        let [a, b] = bounds.as_slice() else {
            return None;
        };
        let (_, _, leaving) = crate::validate::side(body, d.he)?;
        let into = crate::validate::WedgeSide::of(&leaving?);
        let side = match into_corner_side(
            (self.normal, self.bend),
            (self.wedge, [*a, *b]),
            (d, into),
            band,
        )? {
            Ok(side) => side,
            Err(refused) => return Some(Err(refused)),
        };
        match self.crossing(body, d, side, &horns(corners, at, d, band), band) {
            Some(Off::Through(through)) => Some(Err(IntoCornerRefused::Cross(through))),
            Some(Off::AtAHorn) => None,
            None => Some(Ok(side)),
        }
    }

    /// **A face of `d`'s edge that leaves it to the other side of the face
    /// than `side`**, read at first order ([`crossed_by`]): its in-face
    /// direction off the edge at the vertex, its outward normal there
    /// across the way its loop runs the edge (the face lies left of its
    /// loop), along the corner face's normal, levered at `d`'s extent. A
    /// face whose normal does not read, or whose reading is Zero or
    /// undecided, crosses nothing here: it leaves the edge in the corner
    /// face's tangent plane, or near it, and the edge's own bend is all
    /// that is read. A face in `horns` is read, and named a horn.
    fn crossing(
        &self,
        body: &Body<T>,
        d: &Leaving<T>,
        side: Sign,
        horns: &[FaceKey],
        band: Band,
    ) -> Option<Off> {
        let vertex = body.half_edges.get(d.he)?.start;
        let mate = crate::validate::mate(body, d.he)?;
        let faces = [(d.he, d.dir), (mate, -d.dir)]
            .into_iter()
            .filter_map(|(he, travel)| Some((body.face_of_half_edge(he)?, travel)))
            .filter(|&(g, _)| g != self.face)
            .filter_map(|(g, travel)| {
                let n_g = crate::validate::corner_normal(body, g, vertex, band).ok()??;
                Some((g, n_g, travel, horns.contains(&g)))
            });
        crossed_by(self.normal, side, d.extent, faces, band)
    }
}

/// **The side `d` bends to off a face whose corner it leaves into**, read
/// against the face's outward unit normal `n` and its bend there, the
/// corner's two sides `bounds` as wedge sides `wedge`, and `d` as the
/// wedge side `into`. `None` unless every one of these holds:
/// - `d`'s tangent's rise off the face's tangent plane, levered at its
///   extent, reads Zero ([`TiedVertexRead::IntoCornerRise`]);
/// - it is tied to neither of the corner's sides ([`tied`]): a side tied
///   to one, whose angle off it is decided past the band at no lever
///   short enough to hold it, is a tie's, read apart one order down by
///   [`read_tie`]; the wedge reading below levers each bound at its own
///   reach, so a short side within the band of a long bound's ray at its
///   own extent can read strictly inside it there;
/// - it lies strictly inside the corner at first order, about `n`
///   ([`crate::validate::wedge_holds_named`]);
/// - its bend off the face reads a side ([`bend_off`]).
///
/// # Errors
///
/// [`IntoCornerRefused::InBand`]: the bend in band, or at the two bounds
/// apart.
fn into_corner_side<T: Decide>(
    (n, bend): (Vec3<T>, crate::bound_side::FaceBend<T>),
    (wedge, bounds): ([crate::validate::WedgeSide<T>; 2], [&Leaving<T>; 2]),
    (d, into): (&Leaving<T>, crate::validate::WedgeSide<T>),
    band: Band,
) -> Option<Result<Sign, IntoCornerRefused>> {
    let rise = crate::validate::decide(
        TiedVertexRead::IntoCornerRise,
        Margin::of(d.dir.dot(n) * d.extent.length()),
        band,
    );
    if !matches!(rise, Ok(Sign::Zero)) || bounds.iter().any(|b| tied(d, b, band)) {
        return None;
    }
    let inside = crate::validate::wedge_holds_named(
        &crate::rows::INTO_CORNER,
        n,
        wedge[0],
        wedge[1],
        into,
        band,
    );
    if !matches!(inside, Ok(true)) {
        return None;
    }
    bend_off(n, bend, d, bounds, band)
}

/// **The faces of `d`'s edge whose corner at the vertex is a horn with
/// it**: each face among `corners` whose corner there holds `d`'s side
/// and another side tied to it ([`tied`]). Such a face runs off `d`'s
/// edge only one order down beside the vertex, as the edge leaves the
/// face it leaves into one order down, so its first-order direction off
/// the edge says nothing of which side of that face it lies
/// ([`crossed_by`]).
fn horns<T: Decide>(
    corners: &[CornerAt],
    at: &[Leaving<T>],
    d: &Leaving<T>,
    band: Band,
) -> Vec<FaceKey> {
    corners
        .iter()
        .filter_map(|&(g, out, back)| {
            let other = if out == d.he {
                back
            } else if back == d.he {
                out
            } else {
                return None;
            };
            let other = at.iter().find(|s| s.he == other)?;
            tied(d, other, band).then_some(g)
        })
        .collect()
}

/// **What [`crossed_by`] read of the faces of an edge into a corner.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Off {
    /// This face leaves the edge, at first order, to the other side of
    /// the corner's face than the edge bends to, and is no horn there: it
    /// passes through the corner's face beside the vertex.
    Through(FaceKey),
    /// Only a face that is a horn at the vertex reads so: no side is kept
    /// and nothing is refused, the reading main's.
    AtAHorn,
}

/// **The side `d` bends to off a face whose corner it leaves into, one
/// order down**: its curvature vector along the face's outward unit
/// normal `n`, less the face's normal section along `d`'s ray (`bend`),
/// as the sagitta it makes at the shortest of `d`'s and the corner's
/// `bounds`' extents from below and their reaches from above, acted on
/// only where the two agree ([`geom_brep::decide_at_lever`]). `Positive`
/// away from the face's material, `Negative` into it. `None` where the
/// face's normal section does not read (a spline face), and where the
/// bend reads Zero at both bounds: the edge stays within the band of the
/// face along its arm, lying along it, and no side is read.
///
/// # Errors
///
/// [`IntoCornerRefused::InBand`]: in band, or the two bounds apart.
fn bend_off<T: Decide>(
    n: Vec3<T>,
    bend: crate::bound_side::FaceBend<T>,
    d: &Leaving<T>,
    bounds: [&Leaving<T>; 2],
    band: Band,
) -> Option<Result<Sign, IntoCornerRefused>> {
    let k = d.bend.dot(n) - bend.section(d.dir, n)?;
    let (below, above) = bounds.iter().fold((d.extent, d.reach), |(lo, hi), b| {
        (lo.min(b.extent), hi.min(b.reach))
    });
    match geom_brep::decide_at_lever(
        (
            TiedVertexRead::IntoCornerBend,
            TiedVertexRead::IntoCornerBendStraddle,
        ),
        geom_brep::LeverBounds::Between { below, above },
        |lever| Margin::sagitta(k, lever),
        band,
    )
    .map(|decided| decided.sign)
    {
        Ok(Sign::Zero) => None,
        Ok(side) => Some(Ok(side)),
        Err(raised) => Some(Err(IntoCornerRefused::InBand(raised.erased()))),
    }
}

/// **The first of `faces` that leaves the edge to the other side of the
/// corner's face than the edge bends to** (`side`), read at first order:
/// each face's in-face direction off the edge at the vertex, its outward
/// normal `n_g` across the way its loop runs the edge (`travel`; the face
/// lies left of its loop), along the corner face's normal `n`, levered at
/// the edge's `extent`. A face whose reading is Zero or undecided crosses
/// nothing here: it leaves the edge in the corner face's tangent plane, or
/// near it, and the edge's own bend is all that is read.
///
/// A face flagged a horn at the vertex ([`horns`]) is not read as
/// crossing from that direction alone: it runs off the edge one order
/// down, as the edge runs off the corner's face, so whether it reaches
/// that face is a race at second order this reading does not run.
/// [`Off::Through`] where a face that is no horn reads so, whatever the
/// horns read; else [`Off::AtAHorn`] where a horn reads so.
fn crossed_by<T: Decide>(
    n: Vec3<T>,
    side: Sign,
    extent: Lever<T>,
    faces: impl IntoIterator<Item = (FaceKey, Vec3<T>, Vec3<T>, bool)>,
    band: Band,
) -> Option<Off> {
    let mut at_a_horn = false;
    for (g, n_g, travel, horn) in faces {
        let off = crate::validate::decide(
            TiedVertexRead::IntoCornerOff,
            Margin::of(n_g.cross(travel).dot(n) * extent.length()),
            band,
        );
        if matches!(off, Ok(s @ (Sign::Positive | Sign::Negative)) if s != side) {
            if !horn {
                return Some(Off::Through(g));
            }
            at_a_horn = true;
        }
    }
    at_a_horn.then_some(Off::AtAHorn)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod rows {
    use super::{Leaving, Settled, TieGap, TieRefused, read_at_corner, read_tie, settle, tied};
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

/// Rows of an edge into a face's corner ([`bend_off`], [`crossed_by`]):
/// an edge leaving the vertex along a face's tangent plane, the face a
/// ball, a hollow or a plane, read in the program's poses (as built,
/// turned about a generic axis, 100 units out, mirrored across a generic
/// plane), on non-dyadic directions, at both scalars. Every input is a
/// direction, a curvature or a length, so the move out reads as built: it
/// is in the rows to show that no point enters them.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod into_corner_rows {
    use super::{IntoCornerRefused, Leaving, Off, bend_off, crossed_by, horns, into_corner_side};
    use crate::bound_side::FaceBend;
    use crate::entity::FaceKey;
    use geom_core::interval::Interval;
    use geom_core::{Affine3, Band, Decide, Mat3, Point3, Sign, Tol, Vec3};
    use slotmap::KeyData;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A lever of exactly `length`.
    fn lever<T: Decide>(length: f64) -> geom_core::Lever<T> {
        let o = geom_core::Point3::origin();
        geom_brep::ExtentBall::point(o + Vec3::new(length, 0.0, 0.0).map(T::from_f64)).lever_from(o)
    }

    /// A pose of the program's: a map of directions, and whether it
    /// reflects.
    type Pose = (&'static str, fn(Vec3<f64>) -> Vec3<f64>);

    fn poses() -> [Pose; 4] {
        fn built(v: Vec3<f64>) -> Vec3<f64> {
            v
        }
        fn turned(v: Vec3<f64>) -> Vec3<f64> {
            Affine3::rotation_about_axis(
                Point3::new(0.3, -0.7, 0.1),
                Vec3::new(0.37, -0.61, 0.7).normalize(),
                1.1,
            )
            .transform_vec(v)
        }
        fn out(v: Vec3<f64>) -> Vec3<f64> {
            Affine3::translation(Vec3::new(100.0, 100.0, 100.0)).transform_vec(v)
        }
        fn mirrored(v: Vec3<f64>) -> Vec3<f64> {
            let m = Vec3::new(0.29, 0.83, -0.47).normalize();
            v - m * (2.0 * v.dot(m))
        }
        [
            ("as built", built),
            ("turned", turned),
            ("100 out", out),
            ("mirrored", mirrored),
        ]
    }

    /// The frame the rows are stated in: the edge's ray `d`, the face's
    /// outward normal `n`, non-dyadic and square to each other.
    fn frame() -> (Vec3<f64>, Vec3<f64>) {
        let d = Vec3::new(0.3, 0.7, 0.1).normalize();
        let raw = Vec3::new(-0.6, 0.2, 0.9);
        let n = (raw - d * raw.dot(d)).normalize();
        (d, n)
    }

    fn side<T: Decide>(k: u64, dir: Vec3<f64>, bend: Vec3<f64>, extent: f64) -> Leaving<T> {
        Leaving {
            he: KeyData::from_ffi(k | 1 << 32).into(),
            edge: KeyData::from_ffi(k | 1 << 32).into(),
            plus: true,
            dir: dir.map(T::from_f64).normalize(),
            bend: bend.map(T::from_f64),
            extent: lever(extent),
            reach: lever(extent),
            straight: bend.norm() == 0.0,
        }
    }

    /// A sphere's jet of `radius` at the vertex, its implicit gradient the
    /// unit `gradient`: read about an outward normal along it, a ball;
    /// against it, a hollow ([`FaceBend::ball`], at either scalar).
    fn sphere<T: Decide>(gradient: Vec3<f64>, radius: f64) -> FaceBend<T> {
        let k = T::from_f64(1.0 / radius);
        let z = T::zero();
        FaceBend::Implicit {
            gradient: gradient.map(T::from_f64),
            hessian: Mat3::from_cols(Vec3::new(k, z, z), Vec3::new(z, k, z), Vec3::new(z, z, k)),
            radius: T::from_f64(radius),
            round: None,
        }
    }

    /// The edge's bend off the face, read in `pose` at the scalar `T`: a
    /// straight edge `d` (with `bend` its curvature vector) and the
    /// corner's two sides, all `0.83` long, against `face` whose outward
    /// normal is `n`.
    fn read<T: Decide>(
        pose: fn(Vec3<f64>) -> Vec3<f64>,
        face: impl Fn(fn(Vec3<f64>) -> Vec3<f64>) -> FaceBend<T>,
        bend: Vec3<f64>,
    ) -> Option<Result<Sign, IntoCornerRefused>> {
        read_beside::<T>(pose, face, bend, 0.83)
    }

    /// As [`read`], the corner's two sides `sides` long.
    fn read_beside<T: Decide>(
        pose: fn(Vec3<f64>) -> Vec3<f64>,
        face: impl Fn(fn(Vec3<f64>) -> Vec3<f64>) -> FaceBend<T>,
        bend: Vec3<f64>,
        sides: f64,
    ) -> Option<Result<Sign, IntoCornerRefused>> {
        let (d, n) = frame();
        let across = n.cross(d);
        let edge = side::<T>(1, pose(d), pose(bend), 0.83);
        let a = side::<T>(2, pose(d * 0.5 + across), Vec3::zero(), sides);
        let b = side::<T>(3, pose(d * 0.5 - across), Vec3::zero(), sides);
        bend_off(
            pose(n).map(T::from_f64),
            face(pose),
            &edge,
            [&a, &b],
            band(),
        )
    }

    /// **A straight edge into a hollow's corner bends into the material;
    /// into a ball's, away from it.** A line leaving the vertex along the
    /// face's tangent plane, the face a sphere of radius `0.37` whose
    /// material is outside it (a hollow, the face curving toward its
    /// outward normal), reads `Negative`; inside it (a ball, curving away
    /// from it), `Positive`; in every pose, at both scalars. Red if the
    /// face's normal section is added rather than taken off, or the side
    /// is read against the normal turned over in a pose.
    #[test]
    fn an_edge_into_a_hollow_bends_into_its_material_and_into_a_ball_away() {
        fn at<T: Decide>(what: &str) {
            for (pose, map) in poses() {
                let (_, n) = frame();
                let hollow = read::<T>(map, |p| sphere(p(-n), 0.37), Vec3::zero());
                assert_eq!(hollow, Some(Ok(Sign::Negative)), "{what}, {pose}: hollow");
                let ball = read::<T>(map, |p| sphere(p(n), 0.37), Vec3::zero());
                assert_eq!(ball, Some(Ok(Sign::Positive)), "{what}, {pose}: ball");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **An edge bending off a plane is read by its own bend.** An arc of
    /// curvature `2.9` leaving a plane face's corner, its curvature vector
    /// along the face's outward normal, bends away from the material;
    /// against it, into it. Red if the edge's own bend is dropped.
    #[test]
    fn an_edge_bending_off_a_plane_reads_its_own_bend() {
        fn at<T: Decide>(what: &str) {
            for (pose, map) in poses() {
                let (_, n) = frame();
                let up = read::<T>(map, |_| FaceBend::Plane, n * 2.9);
                assert_eq!(up, Some(Ok(Sign::Positive)), "{what}, {pose}: up");
                let down = read::<T>(map, |_| FaceBend::Plane, n * -2.9);
                assert_eq!(down, Some(Ok(Sign::Negative)), "{what}, {pose}: down");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **A bend inside the band refuses, naming the contact; none at all
    /// is no side.** A line along a plane face's corner reads Zero, lies
    /// along the face, and keeps no fact and refuses nothing (`None`); an
    /// arc whose sagitta over the corner's `0.83` is at the band's
    /// midpoint is refused in band; an arc that hugs a hollow, its
    /// curvature the hollow's to within the band, likewise. Red if an
    /// in-band bend is read as a side, or a line on a plane is refused.
    #[test]
    fn a_bend_inside_the_band_refuses() {
        fn at<T: Decide>(what: &str) {
            let mid = 0.5 * (band().zero() + band().escalate());
            // A sagitta `k·l²/2` at the band's midpoint over `l = 0.83`.
            let k = 2.0 * mid / (0.83 * 0.83);
            for (pose, map) in poses() {
                let (_, n) = frame();
                let flat = read::<T>(map, |_| FaceBend::Plane, Vec3::zero());
                assert_eq!(flat, None, "{what}, {pose}: a line on a plane");
                let faint = read::<T>(map, |_| FaceBend::Plane, n * k);
                assert!(
                    matches!(faint, Some(Err(IntoCornerRefused::InBand(_)))),
                    "{what}, {pose}: {faint:?}"
                );
                let hugging = read::<T>(map, |p| sphere(p(-n), 0.37), n * (1.0 / 0.37 + k));
                assert!(
                    matches!(hugging, Some(Err(IntoCornerRefused::InBand(_)))),
                    "{what}, {pose}: {hugging:?}"
                );
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **A bend is levered at the corner's shorter sides.** An arc off a
    /// plane face whose sagitta at `0.01` is the band's midpoint reads its
    /// side where the corner's sides are as long as the edge, `0.83`, and
    /// refuses in band where they are `0.01`: the face is not known to
    /// run past its corner's sides. Red if the bend is levered at the
    /// edge's own extent alone.
    #[test]
    fn a_bend_is_levered_at_the_corners_shorter_sides() {
        fn at<T: Decide>(what: &str) {
            let mid = 0.5 * (band().zero() + band().escalate());
            let k = 2.0 * mid / (0.01 * 0.01);
            for (pose, map) in poses() {
                let (_, n) = frame();
                assert_eq!(
                    read_beside::<T>(map, |_| FaceBend::Plane, n * k, 0.83),
                    Some(Ok(Sign::Positive)),
                    "{what}, {pose}: long sides"
                );
                let short = read_beside::<T>(map, |_| FaceBend::Plane, n * k, 0.01);
                assert!(
                    matches!(short, Some(Err(IntoCornerRefused::InBand(_)))),
                    "{what}, {pose}: short sides, {short:?}"
                );
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **A spline face's corner is not read**: its normal section does
    /// not read, so the edge keeps no fact and refuses nothing.
    #[test]
    fn a_spline_faces_corner_is_not_read() {
        assert_eq!(read::<f64>(|v| v, |_| FaceBend::Fitted, Vec3::zero()), None);
    }

    /// **A face of the edge leaving it to the other side crosses the
    /// corner's face.** The edge bends into the material (`Negative`); a
    /// face of it whose in-face direction off the edge rises along the
    /// corner face's normal passes through that face (a finding naming
    /// it), one whose direction falls does not, and one leaving the edge
    /// in the corner face's tangent plane is not read as crossing. In
    /// every pose, at both scalars: under the mirror the face's normal and
    /// its loop's travel both turn, and so does the corner's normal. Red
    /// if the face's in-face direction is read off the travel's other
    /// side.
    #[test]
    fn a_face_leaving_the_edge_to_the_other_side_crosses() {
        fn at<T: Decide>(what: &str) {
            let g: FaceKey = KeyData::from_ffi(9 | 1 << 32).into();
            for (pose, map) in poses() {
                let (d, n) = frame();
                let across = n.cross(d);
                // A face along the edge whose loop runs out along `d`: its
                // in-face direction is `n_g × d`.
                let reflects = map(n).dot(map(d).cross(map(across))) < 0.0;
                let v = |x: Vec3<f64>| map(x).map(T::from_f64);
                let n_g = |x: Vec3<f64>| {
                    // A mirror turns the image's loops: the in-face
                    // direction is the image of the one as built.
                    if reflects { -v(x) } else { v(x) }
                };
                let faces = |rise: Vec3<f64>| {
                    // `n_g × d = rise`: `n_g = d × rise`.
                    [(g, n_g(d.cross(rise)), v(d), false)]
                };
                let arm = lever::<T>(0.83);
                let read =
                    |rise: Vec3<f64>| crossed_by(v(n), Sign::Negative, arm, faces(rise), band());
                assert_eq!(
                    read(n),
                    Some(Off::Through(g)),
                    "{what}, {pose}: rising crosses"
                );
                assert_eq!(read(-n), None, "{what}, {pose}: falling does not");
                assert_eq!(read(across), None, "{what}, {pose}: in the plane");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **A horn is not read as crossing from its first-order direction.**
    /// The edge bends into the material (`Negative`), and a face of it
    /// leaves it rising along the corner face's normal; where that face is
    /// a horn at the vertex, no crossing is read, and the reading stands
    /// down ([`Off::AtAHorn`]). With a second face of the edge, no horn,
    /// rising too, that one crosses, whichever order the two come in. In
    /// every pose, at both scalars. Red if a horn is read as crossing.
    #[test]
    fn a_horn_rising_off_the_edge_is_not_read_as_crossing() {
        fn at<T: Decide>(what: &str) {
            let (g, h): (FaceKey, FaceKey) = (
                KeyData::from_ffi(9 | 1 << 32).into(),
                KeyData::from_ffi(10 | 1 << 32).into(),
            );
            for (pose, map) in poses() {
                let (d, n) = frame();
                let reflects = map(n).dot(map(d).cross(map(n.cross(d)))) < 0.0;
                let v = |x: Vec3<f64>| map(x).map(T::from_f64);
                let rising = if reflects {
                    -v(d.cross(n))
                } else {
                    v(d.cross(n))
                };
                let arm = lever::<T>(0.83);
                let read = |faces: &[(FaceKey, bool)]| {
                    let faces = faces.iter().map(|&(k, horn)| (k, rising, v(d), horn));
                    crossed_by(v(n), Sign::Negative, arm, faces, band())
                };
                assert_eq!(
                    read(&[(g, true)]),
                    Some(Off::AtAHorn),
                    "{what}, {pose}: a horn"
                );
                assert_eq!(
                    read(&[(g, false)]),
                    Some(Off::Through(g)),
                    "{what}, {pose}: no horn"
                );
                for faces in [[(g, true), (h, false)], [(h, false), (g, true)]] {
                    assert_eq!(
                        read(&faces),
                        Some(Off::Through(h)),
                        "{what}, {pose}: {faces:?}"
                    );
                }
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **A face is a horn with the edge where its corner at the vertex
    /// holds the edge's side and another side tied to it.** The edge's
    /// side `d` leaves along the ray; face `g`'s corner there holds `d`
    /// and a side leaving along the same ray (an arc tangent to it), so
    /// `g` is a horn, whichever of the corner's two sides `d` is; face
    /// `h`'s corner holds `d` and a side leaving at right angles, and is
    /// none; a corner that does not hold `d` names no face. Red if the
    /// corner's other side is not read, or is read untied.
    #[test]
    fn a_face_whose_corner_ties_the_edge_is_a_horn() {
        let (d, n) = frame();
        let g: FaceKey = KeyData::from_ffi(9 | 1 << 32).into();
        let h: FaceKey = KeyData::from_ffi(10 | 1 << 32).into();
        let edge = side::<f64>(1, d, Vec3::zero(), 0.83);
        let arc = side::<f64>(2, d, n * 2.9, 0.83);
        let square = side::<f64>(3, n.cross(d), Vec3::zero(), 0.83);
        let far = side::<f64>(4, -d, Vec3::zero(), 0.83);
        let at = [edge, arc, square, far];
        for (out, back) in [(edge.he, arc.he), (arc.he, edge.he)] {
            let corners = [
                (g, out, back),
                (h, square.he, edge.he),
                (h, far.he, square.he),
            ];
            assert_eq!(
                horns(&corners, &at, &edge, band()),
                vec![g],
                "{out:?} then {back:?}"
            );
        }
    }

    /// **`d`'s side off a face's corner** ([`into_corner_side`]): the
    /// corner of a plane face whose outward normal is `n`, running from
    /// its side along `sides[0]` to its side along `sides[1]` about `n`,
    /// each `0.83` long, and the edge `d` along `dir`, `length` long, its
    /// curvature vector `bend`; read in `pose` at the scalar `T`. A mirror
    /// turns the face's loop, so the image's corner runs from the image of
    /// `sides[1]` to that of `sides[0]`.
    fn corner_side<T: Decide>(
        pose: fn(Vec3<f64>) -> Vec3<f64>,
        (dir, bend, length): (Vec3<f64>, Vec3<f64>, f64),
        sides: [Vec3<f64>; 2],
    ) -> Option<Result<Sign, IntoCornerRefused>> {
        let (d, n) = frame();
        let reflects = pose(n).dot(pose(d).cross(pose(n.cross(d)))) < 0.0;
        let sides = if reflects {
            [sides[1], sides[0]]
        } else {
            sides
        };
        let wedge = |v: Vec3<f64>, l: f64| {
            crate::validate::WedgeSide::along(
                geom_core::UnitVec3::along(pose(v.normalize()).map(T::from_f64)),
                geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::from_f64(
                    l,
                ))),
            )
        };
        let a = side::<T>(2, pose(sides[0]), Vec3::zero(), 0.83);
        let b = side::<T>(3, pose(sides[1]), Vec3::zero(), 0.83);
        let d = side::<T>(1, pose(dir), pose(bend), length);
        into_corner_side(
            (pose(n).map(T::from_f64), FaceBend::Plane),
            ([wedge(sides[0], 0.83), wedge(sides[1], 0.83)], [&a, &b]),
            (&d, wedge(dir, length)),
            band(),
        )
    }

    /// **An edge into a plane face's corner is read where it leaves into
    /// it, and nowhere else.** The corner's sides lie along `d ± across`;
    /// an arc of curvature `2.9` bending off the face:
    /// - leaving along `d`, strictly inside, reads its bend's side;
    /// - leaving `0.2` up off the tangent plane reads nothing;
    /// - leaving along a side of the corner reads nothing (a tie's);
    /// - leaving outside the corner, along `−d`, reads nothing.
    ///
    /// In every pose, at both scalars. Red if any of the rise, tie or
    /// inside readings is dropped.
    #[test]
    fn an_edge_is_read_only_where_it_leaves_into_the_corner() {
        fn at<T: Decide>(what: &str) {
            let (d, n) = frame();
            let across = n.cross(d);
            let sides = [d * 0.5 - across, d * 0.5 + across];
            for (pose, map) in poses() {
                let read = |dir: Vec3<f64>| corner_side::<T>(map, (dir, n * 2.9, 0.83), sides);
                assert_eq!(read(d), Some(Ok(Sign::Positive)), "{what}, {pose}: inside");
                assert_eq!(
                    read(d + n * 0.2),
                    None,
                    "{what}, {pose}: rising off the plane"
                );
                assert_eq!(read(sides[0]), None, "{what}, {pose}: along a side");
                assert_eq!(read(-d), None, "{what}, {pose}: outside");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **A short side tied to a long side of the corner is not read
    /// against the corner.** The edge `d` leaves `4·escalate` off the
    /// corner's side along the ray, inside the corner, and is `0.1·zero/θ`
    /// long: at its own extent its angle off that side is within the band,
    /// so it is tied to it ([`tied`]). The wedge reading levers `d`
    /// against the corner's arriving side at that side's own `0.83`, and
    /// so reads `d` strictly inside where that side is the near one. The
    /// near side is the leaving one in the first corner and the arriving
    /// one in the second, and a mirror swaps the two, so in every pose one
    /// of the two corners reads `d` inside. Each reads nothing, in every
    /// pose at both scalars. Red without the tie guard: that corner reads
    /// a side.
    #[test]
    fn a_short_side_tied_to_a_long_bound_is_not_read() {
        fn at<T: Decide>(what: &str) {
            let (d, n) = frame();
            let across = n.cross(d);
            let theta = 4.0 * band().escalate();
            let length = 0.1 * band().zero() / theta;
            let off = |turn: f64| d * theta.cos() + across * (turn * theta.sin());
            let corners = [
                ("near its leaving side", off(1.0), [d, d + across * 2.0]),
                ("near its arriving side", off(-1.0), [d - across * 2.0, d]),
            ];
            for (pose, map) in poses() {
                for (near, dir, sides) in corners {
                    let got = corner_side::<T>(map, (dir, n * 2.9, length), sides);
                    assert_eq!(got, None, "{what}, {pose}, {near}");
                }
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }
}
