//! **Reading a section's loops**: what the split's finish and the
//! plane-section query both need to know about the polygons the join
//! completes — the plane each side's section face wears, the in-plane
//! `u` axis, each loop's role (outline or hole), and which outline
//! encloses each hole. Neutral results: each consumer states a fault in
//! its own vocabulary.
//!
//! # The section normal of each side (derived from `geom_brep::EntersRead::Enters`, F3)
//!
//! A face's outward normal `m` points OUT of material: direction `d`
//! enters material iff `d·m < 0`. The above body's section face has
//! the above material on its `+n_SP` side, so `+n_SP` must ENTER ⇒
//! `n_SP·m < 0` ⇒ **m = −n_SP**; symmetrically the below body's
//! section face carries **m = +n_SP** ([`section_normal`]).

use geom_brep::curve_pair::Span;
use geom_core::{Decide, Point3, Real, RigidMotion, UnitVec3, Vec3};

use crate::PlaneSide;
use crate::body::Body;
use crate::chord_join::{JoinError, RingSide, ring_side, ring_side_agreed};
use crate::entity::{EntityId, LoopBoundary, LoopKey};
use crate::live::{CycleLoop, EdgeMember, NoCycle};
use crate::unresolved::Unresolved;
use crate::validate::{RingOuterVerdict, ring_outer_contact_about_as};

/// A traversal of a section loop met a dangling key, which it names:
/// the scratch body is torn (a kernel bug).
#[derive(Clone, Copy, Debug)]
pub(super) struct Torn(pub(super) Unresolved);

/// Whether `side`'s section faces face against the split plane's
/// normal: above (module docs). The one statement of the sign rule
/// [`section_normal`] and [`section_frame`] read.
fn faces_against_normal(side: PlaneSide) -> bool {
    matches!(side, PlaneSide::Above)
}

/// The outward normal of `side`'s section face, for the split plane's
/// normal `n`: `−n` above, `+n` below ([`faces_against_normal`]).
pub(super) fn section_normal<T: Real>(n: Vec3<T>, side: PlaneSide) -> Vec3<T> {
    if faces_against_normal(side) { -n } else { n }
}

/// The split plane `plane` (its frame, [`super::SplitPlane::frame`]) as
/// `side`'s section faces' plane, its axis their outward normal
/// ([`faces_against_normal`]).
///
/// [`crate::point_in_loop`] is blind to which of a plane's two frames it is
/// handed, so a containment read alone takes the split plane's frame as
/// it is. [`nest`] takes this one: it also runs the contact arms
/// ([`outlines_disjoint`]), whose `lines_meet` margin is signed along
/// the axis, and handing them the side's outward normal keeps the sign
/// they have always read.
pub(super) fn section_frame<T: Real>(plane: geom::Frame<T>, side: PlaneSide) -> geom::Frame<T> {
    if faces_against_normal(side) {
        plane.reversed()
    } else {
        plane
    }
}

/// The in-plane `u` axis a section loop `l` on a plane of normal `n` is
/// charted with: its first chord's component in the plane, normalized,
/// or for a loop of one corner the in-plane component of its section
/// conic's principal direction (the conic's `u_ref`). Either way it is a
/// direction the section already holds, so it moves with the inputs
/// under a rigid motion (D10 `[placement.frame]`). Which `n` it reads is
/// the caller's to state.
///
/// A corner is a vertex the split read ON, which lies within ε of the
/// plane but not necessarily in it, so the chord itself can lean out
/// of the plane; the axis is ⊥ `n` all the same, as a plane's frame
/// must be.
///
/// # Panics
///
/// On a loop of one corner whose edge is not a whole section conic,
/// which is a kernel bug. That edge is a self-loop chord, and
/// [`crate::chord_join`] mints one only as the whole conic or as a lone
/// site's self-loop with no carrier; the join refuses a loop of those
/// alone (`DegenerateSection`) before any frame is read.
pub(super) fn chord_u_ref<T: Decide>(
    body: &Body<T>,
    l: LoopKey,
    points: &[Point3<T>],
    n: UnitVec3<T>,
) -> Vec3<T> {
    chord_frame(body, l, points, n).linear().c0
}

/// **The section plane's frame**, standing at the world origin: `w` the
/// normal `n` as the split holds it, and `u` [`chord_u_ref`]'s
/// direction, the chord's part square to `n` normalized
/// ([`RigidMotion::squared_about_stated`], `n` kept as that door keeps
/// a held axis, its
/// stated-point read at an enclosure scalar kept). The split
/// plane is a point and a decided normal, with no frame of its own to
/// turn, so the section's frame is derived from its normal and its
/// chord, and nothing is decided.
pub(super) fn chord_frame<T: Decide>(
    body: &Body<T>,
    l: LoopKey,
    points: &[Point3<T>],
    n: UnitVec3<T>,
) -> RigidMotion<T> {
    RigidMotion::squared_about_stated(Point3::origin(), n, chord_direction(body, l, points))
}

/// The direction [`chord_u_ref`] reads before it is taken into the
/// plane: the loop's first chord, or a one-corner loop's conic
/// principal direction.
fn chord_direction<T: Real>(body: &Body<T>, l: LoopKey, points: &[Point3<T>]) -> Vec3<T> {
    if let [a, b, ..] = points {
        return *b - *a;
    }
    let first = match body.get_loop(l).map(|lp| lp.boundary) {
        Some(LoopBoundary::Cycle { first }) => first,
        other => unreachable!("section loop {l:?} has one corner and is no cycle: {other:?}"),
    };
    let Some(principal) = whole_conic_principal(body, first) else {
        unreachable!(
            "section loop {l:?} has one corner and no whole section conic: the join refuses a \
             loop of lone-site self-loops with no carrier before it is charted"
        )
    };
    principal
}

/// The principal direction (`u_ref`) of the section conic the cycle at
/// `first` is, when that cycle is one edge on a section conic (an edge
/// with no carrier has none).
fn whole_conic_principal<T: Real>(
    body: &Body<T>,
    first: crate::entity::HalfEdgeKey,
) -> Option<Vec3<T>> {
    let he = body.get_half_edge(first)?;
    let curve = body
        .linked_edge(he.edge, crate::entity::EntityId::HalfEdge(first), "edge")
        .certified()?;
    if he.next != first {
        return None;
    }
    curve.carrier().conic().map(|k| k.plane_basis().0)
}

/// Why a loop's role could not be read.
#[derive(Debug)]
pub(super) enum SenseFault {
    /// The turn does not read. `None` where there is none to read: a loop
    /// that encloses nothing, or one carrying an edge the winding does not
    /// read (`crate::loop_winding`).
    Undecided(Option<crate::LoopTurnUnread>),
}

/// A section loop's role about the outward `normal` of the face it
/// bounds: `true` for an outline, which winds counter-clockwise about
/// it (interior-left), `false` for a hole, which winds clockwise. Read
/// by the function tier 3's check 6 falsifies a face's sense bit with,
/// on the loop's own carriers.
///
/// # Errors
///
/// [`SenseFault`].
pub(super) fn loop_sense<T: crate::props::AtRestPolicy>(
    body: &Body<T>,
    l: LoopKey,
    normal: Vec3<T>,
    band: geom_core::Band,
) -> Result<bool, SenseFault> {
    use crate::loop_winding::LoopWinding;
    match body.planar_loop_winding(l, normal, band) {
        LoopWinding::Wound(turn) => turn
            .map(|turn| turn == geom_core::NonzeroSign::Positive)
            .map_err(|unread| SenseFault::Undecided(Some(unread))),
        LoopWinding::EnclosesNothing | LoopWinding::Unsupported(_) => {
            Err(SenseFault::Undecided(None))
        }
    }
}

/// The holes of a section, each placed in the outline that immediately
/// encloses it ([`nest`]).
pub(super) struct Nesting<O, H> {
    /// Every outline, in input order, with the holes placed in it, in
    /// input order.
    pub regions: Vec<(O, Vec<H>)>,
    /// The holes nothing decides an enclosing outline for, in input
    /// order. Each consumer says what it makes of one.
    pub unplaced: Vec<H>,
}

/// Why [`nest`] refused.
pub(super) enum NestFault<H> {
    /// [`Torn`], with the key that did not resolve.
    Torn(Unresolved),
    /// Two outlines each read as enclosing the other around this hole:
    /// their outlines were decided disjoint, and disjoint outlines
    /// cannot (a kernel bug).
    Contradiction(H),
}

impl<H> From<Torn> for NestFault<H> {
    fn from(Torn(unresolved): Torn) -> Self {
        Self::Torn(unresolved)
    }
}

/// **The section nesting rule**: places each hole loop in the outline
/// loop that immediately encloses it. Every loop lies in one section
/// plane and is read about `normal`; the `O` and `H` values ride along
/// with their loops.
///
/// An outline encloses the hole when the two are decided to meet nowhere
/// but at stored points that both pass ([`loops_meet`]) and the hole is
/// certified inside the outline on the loops' own carriers
/// ([`holds`]). Such outlines nest or are apart
/// (Jordan), so among several enclosing outlines — an island in a hole
/// in a face — exactly one is enclosed by all the others, and the hole
/// goes to it; two such would be two outlines each enclosing the other,
/// which they cannot be ([`NestFault::Contradiction`]).
///
/// An outline holds no hole of another of the operand's `solids`
/// ([`may_hold`]).
///
/// **A hole can touch its outline at a pinch**: the cones there are
/// several vertices on one stored point, and the section closes each
/// alone, so a gap between two of them that is a hole and the gap outside
/// them are two loops through the point. `section_cones` makes them one
/// after the hole is placed.
///
/// **What decides nothing leaves a hole [`Nesting::unplaced`]**: a
/// containment or contact reading in the band, or one no reader answers,
/// against any outline that may hold it. The outlines that do read then
/// say nothing, since the one that does not may lie inside them. A
/// clockwise polygon touching the outline around it anywhere but at such a
/// point lands here
/// too: that is what a chord run outside the face it divides makes, and
/// the join pairs a face's crossings along the face's own section line
/// or conic so that none does. A face the join leaves to the sweep's
/// order — a curved face whose section is straight, a planar face whose
/// line the band cannot certify — is not covered by that pairing.
///
/// # Errors
///
/// [`NestFault`].
pub(super) fn nest<T: geom_brep::ScalarLanes, O, H>(
    body: &Body<T>,
    outlines: Vec<(O, LoopKey)>,
    holes: Vec<(H, LoopKey)>,
    plane: geom::Frame<T>,
    band: geom_core::Band,
    solids: Option<&super::OperandSolids>,
) -> Result<Nesting<O, H>, NestFault<H>> {
    let encloses = |outer, inner| holds(body, solids, (outer, inner), plane, band);
    let loops: Vec<LoopKey> = outlines.iter().map(|&(_, l)| l).collect();
    let mut regions: Vec<(O, Vec<H>)> =
        outlines.into_iter().map(|(o, _)| (o, Vec::new())).collect();
    let mut unplaced = Vec::new();
    for (hole, hole_loop) in holes {
        let (mut enclosing, mut unread) = (Vec::new(), false);
        for (i, &outline) in loops.iter().enumerate() {
            match encloses(outline, hole_loop)? {
                Some(true) => enclosing.push(i),
                Some(false) => {}
                None => unread = true,
            }
        }
        if unread {
            unplaced.push(hole);
            continue;
        }
        let mut innermost = Vec::new();
        for &i in &enclosing {
            let mut inside_all = true;
            for &j in &enclosing {
                if j != i && encloses(loops[j], loops[i])? != Some(true) {
                    inside_all = false;
                }
            }
            if inside_all {
                innermost.push(i);
            }
        }
        match innermost[..] {
            [] => unplaced.push(hole),
            [parent] => regions[parent].1.push(hole),
            _ => return Err(NestFault::Contradiction(hole)),
        }
    }
    Ok(Nesting { regions, unplaced })
}

/// **Whether section outline `outer` holds loop `inner`**, each loop in
/// the section plane `plane`; `None` where that is not decided.
///
/// It does where the two meet nowhere but at stored points that both pass
/// ([`loops_meet`]), and a point of `inner` off `outer` lies inside it. It
/// does not where such a point lies outside it, however the two meet. Two
/// loops that meet nowhere are nested or apart, so one point says which
/// ([`ring_side`]); otherwise every point is asked, and they have to agree
/// ([`ring_side_agreed`]).
///
/// # Errors
///
/// [`Torn`] where a loop or its face does not resolve.
fn holds<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    solids: Option<&super::OperandSolids>,
    (outer, inner): (LoopKey, LoopKey),
    plane: geom::Frame<T>,
    band: geom_core::Band,
) -> Result<Option<bool>, Torn> {
    if !may_hold(body, solids, outer, inner)? {
        return Ok(Some(false));
    }
    let meet = loops_meet(body, outer, inner, plane.axis(), band)?;
    let side = match meet {
        LoopsMeet::Nowhere => ring_side(body, inner, outer, plane, band),
        LoopsMeet::AtSharedPoints | LoopsMeet::Elsewhere => {
            ring_side_agreed(body, inner, outer, plane, band)
        }
    };
    match side {
        Ok(RingSide::Out) => Ok(Some(false)),
        Ok(RingSide::In) if meet != LoopsMeet::Elsewhere => Ok(Some(true)),
        Ok(RingSide::In | RingSide::Unsaid | RingSide::Tied) => Ok(None),
        Err(JoinError::Corrupt(unresolved)) => Err(Torn(unresolved)),
        // A reading left open at every point that could say.
        Err(_) => Ok(None),
    }
}

/// **Whether section outline `outer` may hold loop `inner`**, a hole or
/// a slit of the section: not where they lie in two of the operand's
/// `solids` ([`super::OperandSolids::of_loop`]). The split's operand
/// solids are separate pieces, overlapping or not, so a loop of one is
/// never a ring of another's section, and two such loops need not be
/// disjoint. With no `solids`, any.
///
/// # Errors
///
/// [`Torn`] where a loop or its face does not resolve.
pub(super) fn may_hold<T: Real>(
    body: &Body<T>,
    solids: Option<&super::OperandSolids>,
    outer: LoopKey,
    inner: LoopKey,
) -> Result<bool, Torn> {
    let Some(solids) = solids else {
        return Ok(true);
    };
    let of = |l| solids.of_loop(body, l).map(Some).map_err(Torn);
    Ok(!crate::pieces::apart(of(outer)?, of(inner)?))
}

/// **A hole of a section with no place in it**: the section nesting rule
/// ([`nest`]) places it in no outline (`beside` `None`), or it is not
/// decided apart from a hole the outline around it already holds
/// (`beside`, that hole) — a contact between the loops too close to call,
/// or two holes that meet elsewhere than at a pinch ([`loops_meet`]). A region list cannot state such a hole, and a
/// hole left on a face of its own would lie over the face around it, two
/// faces of opposite sense on one area of the plane. `K` names a hole as
/// the refusing door does: the split by its section face, the section by
/// a corner.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnplacedHole<K> {
    /// The hole.
    pub hole: K,
    /// The hole it is not decided apart from.
    pub beside: Option<K>,
}

impl<K> UnplacedHole<K> {
    /// What every door refusing it says, before its recourse.
    pub(super) fn reason(&self) -> &'static str {
        match self.beside {
            None => {
                "no outline of the section can be shown to enclose one of its holes: a \
                 contact between them too close to call"
            }
            Some(_) => {
                "two holes of one outline of the section cannot be shown apart: they meet, \
                 or come too close to call"
            }
        }
    }
}

/// Where two loops of one section are decided to meet ([`loops_meet`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LoopsMeet {
    /// Nowhere.
    Nowhere,
    /// At stored points that both pass, and nowhere else.
    AtSharedPoints,
    /// Elsewhere, or it is not decided that they do not.
    Elsewhere,
}

/// **Where loops `a` and `b` of the section plane, with `normal`, meet.**
/// Two loops share a point where a vertex of each stands on one point key
/// (a pinch, one vertex per cone): the body states it, and no distance is
/// read. Two loops that share none are read by [`outlines_disjoint`]. Two
/// that share one are read edge by edge, by the reader that tells a
/// meeting at a stored point both edges end on from any other
/// ([`crate::census::meet_off_joints`]).
///
/// # Errors
///
/// [`Torn`] where a loop does not resolve.
pub(super) fn loops_meet<T: geom::StoresFoot>(
    body: &Body<T>,
    a: LoopKey,
    b: LoopKey,
    normal: Vec3<T>,
    band: geom_core::Band,
) -> Result<LoopsMeet, Torn> {
    let points = |l: LoopKey| {
        let vertices = body
            .loop_vertices(l)
            .ok_or(Torn(Unresolved::Walk(EntityId::Loop(l))))?;
        Ok(vertices
            .into_iter()
            .filter_map(|v| body.get_vertex(v).map(|v| v.point))
            .collect::<std::collections::BTreeSet<_>>())
    };
    if points(a)?.is_disjoint(&points(b)?) {
        return Ok(if outlines_disjoint(body, a, b, normal, band)? {
            LoopsMeet::Nowhere
        } else {
            LoopsMeet::Elsewhere
        });
    }
    let (Some(a), Some(b)) = (section_cycle(body, a)?, section_cycle(body, b)?) else {
        return Ok(LoopsMeet::Elsewhere);
    };
    for x in a.edges() {
        for y in b.edges() {
            let read = x.edge.certified().is_some()
                && y.edge.certified().is_some()
                && matches!(
                    crate::census::meet_off_joints(
                        body,
                        x.half.edge,
                        y.half.edge,
                        Some(normal),
                        band
                    ),
                    crate::census::OffJoints::OnlyJoined
                );
            if !read {
                return Ok(LoopsMeet::Elsewhere);
            }
        }
    }
    Ok(LoopsMeet::AtSharedPoints)
}

/// The cycle of section loop `l`; `None` of a lone vertex, which bounds
/// nothing.
fn section_cycle<T: Real>(body: &Body<T>, l: LoopKey) -> Result<Option<CycleLoop<'_, T>>, Torn> {
    match body.cycle_loop(l) {
        Ok(lp) => Ok(Some(lp)),
        Err(NoCycle::Lone(_)) => Ok(None),
        Err(NoCycle::Stale) => Err(Torn(Unresolved::Record(EntityId::Loop(l)))),
        Err(NoCycle::Torn) => Err(Torn(Unresolved::Walk(EntityId::Loop(l)))),
    }
}

/// Whether two loops in the section plane, with `normal`, are DECIDED
/// disjoint: `true` only where every pair of their edges is.
///
/// - **Every pair of edges**: tier 3's check 9 contact reading
///   ([`ring_outer_contact_about_as`]), which on loops in one plane reads
///   every shared point — at a vertex of either loop, along an arc, or
///   where two edges cross.
/// - **A pair with an edge that is no line or circle**, once more
///   (`work/restfront/the-split-reads-two-section-loops-ellipse-pairs-twice.md`): the curve-pair meeting
///   reader over the two edges' spans ([`edges_clear`]).
/// - **An edge with no certified curve**: nothing decides it, so
///   `false`.
///
/// A margin in the band is `false` too: an undecided pair is not a
/// disjoint one.
fn outlines_disjoint<T: geom::StoresFoot>(
    body: &Body<T>,
    a: LoopKey,
    b: LoopKey,
    normal: Vec3<T>,
    band: geom_core::Band,
) -> Result<bool, Torn> {
    if !matches!(
        ring_outer_contact_about_as(body, a, b, Some(normal), band),
        RingOuterVerdict::Disjoint
    ) {
        return Ok(false);
    }
    // A lone-vertex loop bounds nothing a contact reading could clear.
    let (Some(a), Some(b)) = (section_cycle(body, a)?, section_cycle(body, b)?) else {
        return Ok(false);
    };
    let (ea, eb) = (loop_edges(a), loop_edges(b));
    for x in &ea {
        for y in &eb {
            let separated = match (x, y) {
                (OutlineEdge::Undecided, _) | (_, OutlineEdge::Undecided) => return Ok(false),
                (OutlineEdge::Read(x), OutlineEdge::Read(y)) if !x.checked || !y.checked => {
                    edges_clear(x, y, band)
                }
                // Lines and circles: check 9 decided them above.
                _ => true,
            };
            if !separated {
                return Ok(false);
            }
        }
    }
    Ok(true)
}

/// One outline edge, as [`outlines_disjoint`] reads it: its carrier and
/// parameter window, or null scaffolding, which nothing decides.
enum OutlineEdge<T: Real> {
    Read(Edge<T>),
    Undecided,
}

/// An edge with a carrier: the carrier, its parameter window, and whether
/// check 9's contact reading decides a pair of its kind (a line or a
/// circle), read once where the edge is.
struct Edge<T: Real> {
    carrier: geom::Curve3<T>,
    params: (T, T),
    checked: bool,
}

/// A cycle's edges in walk order, as [`outlines_disjoint`] reads them:
/// null scaffolding reads [`OutlineEdge::Undecided`]. The walk is the [`CycleLoop`]'s proven
/// one; an edge's curve is a link ([`crate::live::OPERATORS_KEEP_LINKS`]).
fn loop_edges<T: Decide>(lp: CycleLoop<'_, T>) -> Vec<OutlineEdge<T>> {
    lp.edges()
        .iter()
        .map(|&EdgeMember { edge, .. }| {
            let Some(curve) = edge.certified() else {
                return OutlineEdge::Undecided;
            };
            let checked = matches!(
                curve.carrier(),
                geom::Curve3::Line(_) | geom::Curve3::Circle(_)
            );
            OutlineEdge::Read(Edge {
                carrier: curve.carrier().clone(),
                params: curve.params(),
                checked,
            })
        })
        .collect()
}

/// **Two edges of loops in one plane are decided apart**: the curve-pair meeting reader
/// ([`geom_brep::curve_pair::meet`]) over the two spans reads no point of both
/// ([`geom_brep::curve_pair::Meetings::meets`]) and leaves no end undecided. Two
/// arcs of one ellipse can be apart.
fn edges_clear<T: geom::StoresFoot>(x: &Edge<T>, y: &Edge<T>, band: geom_core::Band) -> bool {
    matches!(
        geom_brep::curve_pair::meet(
            &Span::new(&x.carrier, x.params),
            &Span::new(&y.carrier, y.params),
            band
        ),
        Ok(met) if !met.meets() && met.undecided.is_none()
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod spline_loop_row {
    use geom_core::{Band, Point3, Tol, Vec3};

    /// **A loop with a spline edge has a role, by its bulge**: the
    /// crescent whose chord triangle is clockwise about `+z`, and which
    /// its rational arc's bulge makes counter-clockwise, is an outline
    /// about `+z` and a hole about `−z`.
    #[test]
    fn a_loop_wound_by_its_spline_edge_reads_its_role() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let (body, l, _) = crate::merge_faces::winding_arm_tests::spline_crescent(tol);
        for (normal, outline) in [(Vec3::unit_z(), true), (-Vec3::unit_z(), false)] {
            let read = super::loop_sense(&body, l, normal, band);
            assert!(
                matches!(read, Ok(role) if role == outline),
                "about {normal:?}: {read:?}"
            );
        }
    }

    /// **Outlines that meet on a spline edge are not disjoint**: a triangle
    /// across the crescent's rational arc, clear of its two lines, is not
    /// apart from it, and one between the arc and the lines is. Red where a
    /// pair with a spline edge is taken as decided by the reading of lines
    /// and circles.
    #[test]
    fn outlines_that_meet_on_a_spline_edge_are_not_disjoint() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        for (what, corners, apart) in [
            (
                "across the arc",
                [(1.35, 1.35), (1.6, 1.5), (1.5, 1.6)],
                false,
            ),
            ("inside it", [(1.3, 1.3), (1.33, 1.3), (1.3, 1.33)], true),
        ] {
            let (mut body, crescent, _) =
                crate::merge_faces::winding_arm_tests::spline_crescent(tol);
            let corners = corners.map(|(x, y)| Point3::new(x, y, 0.0));
            let (triangle, _, _) =
                crate::merge_faces::winding_arm_tests::tri_into(&mut body, corners, tol);
            for (a, b) in [(crescent, triangle), (triangle, crescent)] {
                let read = super::outlines_disjoint(&body, a, b, Vec3::unit_z(), band);
                assert!(
                    matches!(read, Ok(disjoint) if disjoint == apart),
                    "{what}: {}",
                    read.is_ok()
                );
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod zero_winding_row {
    use geom_core::{Band, Point3, Sign, Tol, Vec3};

    use super::SenseFault;

    /// **An unread turn refuses with its two edges and their distance**:
    /// the triangle `(0,0) → (2,0) → (1,h)` with `h` half of ε could be
    /// turned over by moving its apex, and the refusal says how near its
    /// edges come rather than reading as a loop with no winding. A loop
    /// with no winding is the only `None`.
    #[test]
    fn an_unread_turn_refuses_with_its_two_edges() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let h = 0.5 * band.zero();
        let t = crate::merge_faces::winding_arm_tests::tri(
            Point3::new(0.0, 0.0, 0.0),
            Point3::new(2.0, 0.0, 0.0),
            Point3::new(1.0, h, 0.0),
            tol,
        );
        let read = super::loop_sense(&t.body, t.r#loop, Vec3::unit_z(), band);
        assert!(
            matches!(
                read,
                Err(SenseFault::Undecided(Some(ref d)))
                    if d.gap.margin.rejected_sign() == Some(Sign::Zero)
                        && matches!(d.why, crate::LoopTurnWhy::Together([a, b]) if a != b)
            ),
            "an unread turn's refusal states its two edges: {read:?}"
        );
    }
}

/// **A torn ring curve panics before the outlines are answered**: on a
/// holed block's top face, whose ring lies clear inside its outer loop,
/// a torn curve on the ring panics naming the link. Check 9
/// (`ring_outer_contact_about_as`), which [`outlines_disjoint`] asks first,
/// reads every curve of both loops as a link and panics there, so the
/// outline reading's own read of the same link is never reached.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod torn_hop_rows {
    use geom_core::{Band, Tol, Vec3};

    use crate::entity::{EntityId, GeomRef};
    use crate::live::OPERATORS_KEEP_LINKS;
    use crate::review_d18::{ROW_FOUR, assert_torn_op_panics};

    #[test]
    fn the_ring_contact_check_panics_on_a_torn_curve() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = crate::test_support_fixtures::holed_block::<f64>(2.0, &[1.0], tol);
        let (outer, ring) = body
            .faces()
            .find(|(_, f)| f.rings.len() == 1)
            .map(|(_, f)| (f.outer, f.rings[0]))
            .unwrap();
        let disjoint = |b: &crate::body::Body<f64>| {
            super::outlines_disjoint(b, outer, ring, Vec3::unit_z(), band).map_err(|_| "torn")
        };
        assert_eq!(
            disjoint(&body),
            Ok(true),
            "the sound ring lies clear inside the outer loop"
        );
        let first = match body.get_loop(ring).unwrap().boundary {
            crate::entity::LoopBoundary::Cycle { first } => first,
            crate::entity::LoopBoundary::Empty { .. } => panic!("the ring is a cycle"),
        };
        let edge = body.get_half_edge(first).unwrap().edge;
        let curve = body.get_edge(edge).unwrap().curve;
        body.curves.remove(curve);
        let named = format!(
            "{}'s curve names {}",
            EntityId::Edge(edge),
            GeomRef::Curve(curve)
        );
        assert_torn_op_panics(
            "outlines_disjoint",
            &mut body,
            &[&named, ROW_FOUR, OPERATORS_KEEP_LINKS],
            |b| disjoint(b),
        );
    }
}

#[cfg(test)]
#[allow(clippy::panic, clippy::unwrap_used)]
mod edge_pair_rows {
    //! [`super::edges_clear`]: two edges, one of them elliptic, decided
    //! apart or not.
    use super::{Edge, edges_clear};
    use core::f64::consts::PI;
    use geom::{Curve3, Ellipse, Frame, Line};
    use geom_core::{Band, Point3, Vec3};

    fn band() -> Band {
        Band::linear(geom_core::Tol::witness()).unwrap()
    }

    /// The arc of the ellipse of semi-axes `a` along x and `b` along y
    /// over `params`.
    fn arc(a: f64, b: f64, params: (f64, f64)) -> Edge<f64> {
        Edge {
            carrier: Curve3::Ellipse(Ellipse::new(
                Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(a),
                geom_core::Size::fixture(b),
            )),
            params,
            checked: false,
        }
    }

    /// The segment from `p` to `q` ([`Line::chord`]).
    fn segment(p: Point3<f64>, q: Point3<f64>) -> Edge<f64> {
        let (line, length) = Line::chord(p, q);
        Edge {
            carrier: Curve3::Line(line),
            params: (0.0, length),
            checked: true,
        }
    }

    fn clear(x: &Edge<f64>, y: &Edge<f64>) -> bool {
        edges_clear(x, y, band())
    }

    /// **An ellipse arc against a segment**: decided apart where they are
    /// apart, and not where they touch, share an end, cross, or come within
    /// the band.
    #[test]
    fn a_segment_reads_apart_from_an_arc_only_where_it_is() {
        // A segment inside the ellipse whose line crosses the carrier.
        let e = arc(3.0, 2.0, (0.0, 2.0 * PI));
        let inside = segment(Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.5, 0.0));
        assert!(clear(&e, &inside), "a segment inside the ellipse");
        // Segments parallel to the major axis above the minor vertex, from
        // a circle to a flat ellipse: tangent, within the band, and past it.
        for (a, b) in [(1.0, 1.0), (1.0, 0.5), (5.0, 0.05), (10.0, 1.0)] {
            let e = arc(a, b, (0.3, 2.8));
            let above = |gap: f64| {
                segment(
                    Point3::new(-0.5 * a, b + gap, 0.0),
                    Point3::new(0.5 * a, b + gap, 0.0),
                )
            };
            assert!(!clear(&e, &above(0.0)), "{a} × {b}: a tangent segment");
            assert!(
                !clear(&e, &above(band().zero() * 0.5)),
                "{a} × {b}: a segment within the band"
            );
            assert!(
                clear(&e, &above(band().escalate() * 4.0)),
                "{a} × {b}: a segment past the band"
            );
        }
        let flat = arc(5.0, 0.05, (0.3, 2.8));
        // A segment from the arc's start point outward.
        let p0 = Point3::new(5.0 * 0.3f64.cos(), 0.05 * 0.3f64.sin(), 0.0);
        let out = segment(p0, p0 + Vec3::new(1.0, 1.0, 0.0));
        assert!(!clear(&flat, &out), "a segment sharing the arc's end");
        // A chord across an arc of more than half a turn, and the same
        // chord where that arc leaves out both of its crossings (at
        // θ = 1.25 and 1.89).
        let chord = segment(Point3::new(-0.5, 0.95, 0.0), Point3::new(0.5, 0.95, 0.0));
        let over = arc(1.2, 1.0, (1.0, 5.0));
        assert!(!clear(&over, &chord), "a chord across the arc");
        let missed = arc(1.2, 1.0, (2.0, 6.0));
        assert!(clear(&missed, &chord), "a chord the arc leaves out");
    }

    /// **Two conic arcs**: concentric carriers apart; crossing carriers
    /// apart where the arcs miss the crossings,
    /// and not where they hold one (at `(±0.894, ±0.894)`).
    #[test]
    fn two_arcs_read_apart_only_where_they_are() {
        let inner = arc(1.5, 1.0, (0.0, 2.0 * PI));
        let outer = arc(3.0, 2.0, (0.0, 2.0 * PI));
        assert!(clear(&outer, &inner), "concentric ellipses");
        assert!(
            clear(&arc(2.0, 1.0, (-0.3, 0.3)), &arc(1.0, 2.0, (-0.3, 0.3))),
            "arcs clear of the crossings"
        );
        assert!(
            !clear(&arc(2.0, 1.0, (0.9, 1.3)), &arc(1.0, 2.0, (0.3, 0.6))),
            "arcs through one crossing"
        );
    }

    /// **Two arcs of one ellipse** are apart where a part of it lies between them
    /// at both ends, and not where they end together or run along each other.
    #[test]
    fn two_arcs_of_one_ellipse_read_apart_where_they_are() {
        let of = |x, y| clear(&arc(1.5, 1.0, x), &arc(1.5, 1.0, y));
        assert!(of((0.2, 1.4), (1.8, 6.0)), "apart at both ends");
        assert!(!of((0.2, 1.4), (1.4, 6.0)), "one end on one point");
        assert!(!of((0.2, 1.4), (1.2, 6.0)), "along each other");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod far_clear_rows {
    use geom::{Curve3, Line};
    use geom_core::test_support::stored_belly;
    use geom_core::{Band, Point3, StoredHarmonic, Vec3};

    use super::{Edge, edges_clear};

    /// `(wrong, placed, clears)` over 2000 segments in the plane of an
    /// ellipse held at its centre, semi-axes `far` and `far/3`, both in the
    /// plane `z = 0` exactly. Each runs
    /// ten metres along the tangent at a point at any angle round the turn,
    /// that point in the box and inside the segment's run, set off it by a
    /// gap within twice the band's escalation.
    /// - **The judge.** A clear ([`edges_clear`]: the meeting reader finds
    ///   no meeting and no run) is judged exactly on the stored data,
    ///   across the plane through the segment's start along the reader's
    ///   in-plane normal `m`. It is wrong unless the belly is definitely
    ///   negative.
    /// - **`placed`.** Among the wrong clears, `placed` counts those whose
    ///   exact belly lies within the band's zero: there the touch is
    ///   dropped by the carrier walk
    ///   (`work/curve/a-centre-held-far-conics-touch-is-dropped-by-a-carrier-walk-on-points-evaluated-about-its-centre.md`),
    ///   not by the belly.
    fn far_segment_clears(far: f64) -> (usize, usize, usize) {
        let band = Band::linear_at(geom_core::Tol::witness(), 1e-12).unwrap();
        let mut rng = test_utils::fuzz::start("section_loops::far_segment_clears");
        let (mut wrong, mut placed, mut clears) = (0, 0, 0);
        for _ in 0..test_utils::fuzz::scaled(2000) {
            // In the plane `z = 0` exactly: the axis is `z`, and every
            // point and direction below has `z = 0`, so the segment lies
            // in the ellipse's stored plane and the in-plane belly is the
            // whole question.
            let axis = Vec3::unit_z();
            let turn = rng.range(0.0, core::f64::consts::TAU);
            let u = Vec3::new(turn.cos(), turn.sin(), 0.0);
            let v = axis.cross(u);
            let (a, b) = (far, far / 3.0);
            let theta = rng.range(0.0, core::f64::consts::TAU);
            let crest = Point3::new(rng.range(-500.0, 500.0), rng.range(-500.0, 500.0), 0.0);
            let centre = crest - (u * (a * theta.cos()) + v * (b * theta.sin()));
            let outward = (u * (b * theta.cos()) + v * (a * theta.sin())).normalize();
            let along = axis.cross(outward);
            let frame = geom::Frame::new(centre, axis, u);
            let ellipse = Edge {
                carrier: Curve3::Ellipse(geom::Ellipse::new(
                    frame,
                    geom_core::Size::fixture(a),
                    geom_core::Size::fixture(b),
                )),
                params: (0.0, core::f64::consts::TAU),
                checked: false,
            };
            let gap = rng.range(-2.0, 2.0) * band.escalate();
            let by = crest + outward * gap;
            let p = by - along * rng.range(2.0, 8.0);
            let q = p + along * 10.0;
            let (line, length) = Line::chord(p, q);
            let segment = Edge {
                carrier: Curve3::Line(line),
                params: (0.0, length),
                checked: true,
            };
            if !edges_clear(&segment, &ellipse, band) {
                continue;
            }
            clears += 1;
            let arr = |w: Vec3<f64>| [w.x, w.y, w.z];
            let at = frame.origin();
            let stored = StoredHarmonic {
                at: [at.x, at.y, at.z],
                axis: arr(frame.axis()),
                u_ref: arr(frame.u_ref()),
                semi: (a, b),
                phase: (0.0, 0.0),
            };
            let (o, n) = ([p.x, p.y, p.z], arr(frame.axis().cross(line.dir.get())));
            let threshold = band.escalate() * (1.0 - 64.0 * f64::EPSILON);
            if !stored_belly::below(stored, o, n, -threshold) {
                wrong += 1;
                let zero = band.zero() * (1.0 + 64.0 * f64::EPSILON);
                let touch = !stored_belly::exceeds(stored, o, n, zero)
                    && !stored_belly::below(stored, o, n, -zero);
                placed += usize::from(touch);
            }
        }
        (wrong, placed, clears)
    }

    /// **A segment clears a far-centred conic only where it is clear, past
    /// the touch's placement** ([`edges_clear`]): no clear where the exact
    /// belly is not definitely negative, but for a touch the carrier walk
    /// drops ([`far_segment_clears`]'s `placed`).
    #[test]
    fn a_segment_clears_a_far_centred_conic_only_where_it_is_clear() {
        let got: Vec<_> = [1e4, 1e5, 1e6]
            .map(|far| (far, far_segment_clears(far)))
            .to_vec();
        println!("(far, (wrong, placed, clears)): {got:?}");
        assert!(
            got.iter().all(|g| g.1.0 == g.1.1),
            "cleared wrongly past the touch's placement: {got:?}; {}",
            test_utils::fuzz::replay()
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod operand_solids_row {
    use geom_core::{Band, Point3, Tol, Vec3};

    use super::nest;
    use crate::body::Body;
    use crate::entity::{LoopBoundary, LoopKey, SolidKey};
    use crate::splitting::OperandSolids;
    use crate::test_support_fixtures::brick;

    /// The outer loop of `solid`'s face on the plane z = `z`.
    fn top(body: &Body<f64>, solid: SolidKey, z: f64) -> LoopKey {
        body.faces_of_solid(solid)
            .unwrap()
            .into_iter()
            .map(|f| body.get_face(f).unwrap().outer)
            .find(|&l| {
                let LoopBoundary::Cycle { first } = body.get_loop(l).unwrap().boundary else {
                    return false;
                };
                body.loop_cycle(first).unwrap().into_iter().all(|he| {
                    let v = body.get_half_edge(he).unwrap().start;
                    let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
                    p.z == z
                })
            })
            .unwrap()
    }

    /// **An outline holds no loop of another operand solid**: two
    /// bricks, the second's top square inside the first's on z = 4. Read
    /// as one solid's section the inner square nests in the outer; with
    /// the two bricks' solids named apart it has no place, and each
    /// square may hold only a loop of its own brick.
    #[test]
    fn an_outline_never_holds_a_loop_of_another_operand_solid() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let mut body = Body::<f64>::new();
        for [x, y] in [[(0.0, 4.0), (0.0, 4.0)], [(1.0, 3.0), (1.0, 3.0)]] {
            crate::graft_disjoint_all_keyed(&mut body, &brick(x, y, (0.0, 4.0), tol)).unwrap();
        }
        let solids = OperandSolids::of(&body).expect("two solids");
        let keys: Vec<SolidKey> = body.solids().map(|(k, _)| k).collect();
        let (outer, inner) = (top(&body, keys[0], 4.0), top(&body, keys[1], 4.0));
        let plane = geom::Frame::new(Point3::new(0.0, 0.0, 4.0), Vec3::unit_z(), Vec3::unit_x());
        let read = |solids| {
            let nesting = nest(
                &body,
                vec![(0, outer)],
                vec![(1, inner)],
                plane,
                band,
                solids,
            )
            .unwrap_or_else(|_| panic!("the nesting reads"));
            (nesting.regions, nesting.unplaced)
        };
        assert_eq!(read(None), (vec![(0, vec![1])], vec![]), "one solid's");
        assert_eq!(
            read(Some(&solids)),
            (vec![(0, vec![])], vec![1]),
            "two solids'"
        );
        for (a, b, held) in [
            (outer, outer, true),
            (outer, inner, false),
            (inner, outer, false),
        ] {
            assert_eq!(
                super::may_hold(&body, Some(&solids), a, b).ok(),
                Some(held),
                "{a:?} holding {b:?}"
            );
        }
        assert!(super::may_hold(&body, None, outer, inner).ok().unwrap());
    }

    /// **A hole whose reading against one outline is refused has no place**,
    /// though another outline holds it: the tops of three bricks, `b` in `a`
    /// and `h` in `b`, with a side of `h` in the band of a side of `b`. With
    /// `h` clear of `b` its place is `b`. Red where the refused reading counts
    /// as `b` not holding `h`, which puts `h` in `a`.
    #[test]
    fn a_hole_not_read_against_the_inner_outline_is_not_placed_in_the_outer() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let in_band = 0.5 * (band.zero() + band.escalate());
        for (gap, want) in [
            (1.0, (vec![('a', vec![]), ('b', vec!['h'])], vec![])),
            (in_band, (vec![('a', vec![]), ('b', vec![])], vec!['h'])),
        ] {
            let mut body = Body::<f64>::new();
            for [x, y] in [
                [(0.0, 9.0), (0.0, 9.0)],
                [(1.0, 8.0), (1.0, 8.0)],
                [(1.0 + gap, 4.0), (3.0, 4.0)],
            ] {
                crate::graft_disjoint_all_keyed(&mut body, &brick(x, y, (0.0, 4.0), tol)).unwrap();
            }
            let tops: Vec<LoopKey> = body.solids().map(|(k, _)| top(&body, k, 4.0)).collect();
            let plane =
                geom::Frame::new(Point3::new(0.0, 0.0, 4.0), Vec3::unit_z(), Vec3::unit_x());
            let outlines = vec![('a', tops[0]), ('b', tops[1])];
            let nesting = nest(&body, outlines, vec![('h', tops[2])], plane, band, None)
                .unwrap_or_else(|_| panic!("the nesting reads"));
            assert_eq!((nesting.regions, nesting.unplaced), want, "{gap:e} m apart");
        }
    }
}
