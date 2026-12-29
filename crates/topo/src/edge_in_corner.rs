//! **Tier 3's edge along a face at a vertex** (`docs/DESIGN.md`
//! `[topology.tiers]`, the body's tangency: "the edge leaves along a ray
//! in the face's tangent plane, inside its corner"): legal only where the
//! edge's bend off the face is decided one order down, and kept as a fact
//! of the vertex ([`crate::EdgeAlongFace`]).
//!
//! **What is read.** Each edge leaving a vertex against each face with a
//! corner there that the edge does not bound. The edge is along the face
//! unless the sine of its ray off the face's tangent plane, levered at the
//! edge's own extent, is decided past the band, or its ray is decided
//! outside the corner. The corner's sides do not shorten that lever: an
//! edge at a plain angle to a face is no tangency however short the
//! corner's side is. The edge's curvature toward the face's outward normal,
//! less the face's own along the ray, is then read as the sagitta it makes
//! at the arm, from below and from above, and acted on only where the two
//! agree. That arm is the shortest of the edge's extent and the corner's
//! two sides': past it the face or the edge may have ended.
//!
//! **The bend is the vertex's and says nothing of the edge further on**,
//! which its third order may bring back to the face. So the side is kept
//! only where a point of the edge on the arm is itself decided past the
//! band on that side ([`clears`]). An edge that leaves the face at a decided
//! angle and ends back on it is asked the same over its own extent: a lune
//! narrower than the band is refused, as one between two edges is
//! ([`crate::tied_vertex`]). Nothing is kept of one that clears.
//!
//! **Its order beside `order_two`.** [`crate::injective`]'s order-two
//! reading bounds a second derivative over a cell and proves a depth; this
//! one reads the jet at the vertex and proves a side, which that reading
//! is held to. Neither can stand for the other.
//!
//! **An edge along the corner's own rim** is two edges on one ray, and the
//! tied vertex's ([`crate::tied_vertex`]) says on which side of the rim it
//! runs: one that curves into the corner within the face's plane is read
//! here, one that parts from the rim out of that plane is off the face by
//! that tie. A rim the edge lies on is a coincidence of the two edges.
//!
//! **What refuses** ([`crate::ValidationError::EdgeAlongFaceUnread`], each
//! by its [`AlongRefused`]): a sagitta in band or read differently at the
//! two bounds, one within the band's zero, a curvature that does not read,
//! and an edge no point of which clears the face on the side it bends to.
//! An edge that leans off the face by an angle within the band and clears
//! it only on the other side, through a gap in the face, is among the last.
//!
//! **An edge lying on the face is no tangency** but a coincidence
//! ([`lies`]), as two edges along one carrier are: it is handed on
//! ([`crate::rest_facts::SelfTouch`]) and [`crate::finish()`] refuses it
//! where no edge–face record backs it. A `⊔`'s finish drops both: its census
//! refuses no coincidence, and reads no curved edge against a face.
//!
//! **An undecided place is read on.** Where the edge's order against a
//! bound of the corner is not decided it is taken as inside: a decided bend
//! is a fact wherever the ray runs, and one not decided refuses. A corner
//! whose two sides are one line is a slit's end, the face all round it.
//!
//! **An edge that is neither refused nor handed on leaves nothing on the
//! record.** A box that does not decide the place reads on where its nominal
//! value stops, so the two take different readings to one answer. What they
//! keep differs by a fact at most, and only the embedding question reads it,
//! whose own readings are on no record. An edge refused or handed on keeps its
//! whole record: the answer rests on it.
//!
//! **What is not read.** A face with no normal at the vertex (a cone at
//! its apex, or a normal in band); a spline face, which has no certified
//! bend; a corner or a rim whose tie tier 3 refused, whose refusal stands;
//! an edge with no certified carrier (check 2's); an edge of another
//! vertex on the same point, which is a tie of the solid with itself,
//! tier 3′'s; and a straight edge in band of a straight rim of the corner
//! that does not lie on it. None of these keeps a fact.
//!
//! **Why that last pair needs none.** Whether two straight sides leave
//! along one ray is their sine at the shorter of the two
//! ([`crate::tied_vertex::tied`]). Where it is not decided apart there, the
//! shorter's far end is within the band of the longer, so of the other's
//! face. That end is no vertex the two faces share, since two straight
//! edges between the same two points lie on one line, so it is a part off
//! what they share, and the embedding question asks each such part its
//! distance and refuses it by name (`crate::clearance::part_distance`;
//! `near_run_bodies::rows::a_plane_sliver_is_refused_by_its_far_part_by_name`).
//! One that leaves the band sooner is decided apart by that same sine, and
//! is read here like any other.

use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Sign};

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use crate::rest_facts::{Coincidences, EdgeAlongFace, SelfTouch, Tier3Facts};
use crate::tied_vertex::{Leaving, leaving};
use crate::validate::{InCorner, TieReads};

geom_core::decisions! {
    /// Whether an edge leaves a vertex along a face inside the face's
    /// corner there, and which way it bends off the face.
    pub enum EdgeAlongFaceRead {
        /// The edge leaves along the face.
        Ray,
        /// Which way it bends off the face.
        Bend,
        /// That bend read at its reach's two bounds disagrees.
        BendStraddle,
        /// A point of the edge is no farther from the vertex than the arm.
        OnArm,
        /// Which side of the face that point is on.
        Clear,
        /// The edge leaves the corner's first side inward.
        InCornerAfterLeaving,
        /// The edge is short of the corner's second side.
        InCornerBeforeArriving,
        /// The corner turns under or over a half turn.
        InCornerTurn,
        /// A corner of no turn is straight, or a cusp.
        InCornerStraight,
        /// A side read at its arm's two bounds disagrees.
        InCornerStraddle,
        /// An edge along a side of the corner leaves it to one side.
        InCornerBend,
        /// That side read at its arm's two bounds disagrees.
        InCornerBendStraddle,
    }
}

/// Why the side an edge along a face goes to was not decided, and why
/// tier 3 refused it ([`crate::ValidationError::EdgeAlongFaceUnread`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph), for
/// [`crate::TieRefused`]'s reasons: `pncad` re-exports `topo` whole, so a
/// Rust caller can match it, and the prelude row and the Python word are
/// the façade crate's to write
/// (`work/bind/payload-rungs-behind-struct-payloads.md`).
///
/// **The falsifier is a Python caller who must tell the four apart**: the
/// first's recourse is the relative curvature's lever, the second's a
/// defect report, the last two's to move the edge or the face. When the
/// façade carries it, delete this paragraph and the disposition row with
/// it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AlongRefused {
    /// The bend's sagitta landed in the band, or the two bounds of its arm
    /// read it differently.
    InBand(Indeterminate),
    /// The edge's curvature, or the face's, did not read at the vertex.
    Unread,
    /// The bend's sagitta is within the band's zero: the edge curves with
    /// the face to second order, or leaves it too slowly to be told.
    Flat,
    /// The bend is decided at the vertex, and no point read of the edge
    /// along the arm is decided past the band on that side.
    NeverClear,
}

/// A face's corner at a vertex: the face, its leaving side and the side
/// its loop arrives along.
type Corner = (FaceKey, HalfEdgeKey, HalfEdgeKey);

/// What one edge is to one corner ([`along`]).
#[derive(Clone, Copy, Debug)]
enum Along {
    /// Its side decided.
    Bends(EdgeAlongFace),
    /// The edge lies on the face.
    Lies,
    /// Not decided.
    Refused(AlongRefused),
}

/// **Every edge along a face inside its corner at a vertex, decided**:
/// each decided one kept in `facts`, each lying on its face handed on in
/// `handed`, each other refused, in vertex-arena order. After the tied
/// vertices, whose kept order places an edge in a corner.
pub(crate) fn edge_in_corner_errors<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
    facts: &mut Tier3Facts<T>,
    handed: &mut Coincidences,
    errors: &mut Vec<crate::ValidationError>,
) {
    let mut fans: slotmap::SecondaryMap<VertexKey, (Vec<Leaving<T>>, Vec<Corner>)> =
        slotmap::SecondaryMap::new();
    for (he, h) in body.half_edges.iter() {
        if !fans.contains_key(h.start) {
            fans.insert(h.start, (Vec::new(), Vec::new()));
        }
        fans[h.start].0.extend(leaving(body, he));
        if let (Some(face), Some(back)) = (
            body.face_of_half_edge(he),
            crate::validate::mate(body, h.prev),
        ) {
            fans[h.start].1.push((face, he, back));
        }
    }
    let mut found = Vec::new();
    let ties = TieReads::of(body, facts, errors);
    for (vertex, (sides, corners)) in &fans {
        for &corner in corners {
            for side in sides {
                let read = geom_core::k_stats::step(
                    "an edge neither refused nor handed on leaves at most a fact, which the \
                     embedding question alone reads, on no record",
                    || along(body, &ties, handed, (vertex, corner), side, band),
                    |read| matches!(read, None | Some(Along::Bends(_))),
                );
                found.extend(read.map(|read| (vertex, corner.0, side.edge, read)));
            }
        }
    }
    for (vertex, face, edge, read) in found {
        match read {
            Along::Bends(fact) => facts.keep_edge_along(vertex, fact),
            Along::Lies => {
                let at = body.linked_vertex_point(vertex, crate::EntityId::Edge(edge), "end");
                handed.hand_on(SelfTouch {
                    contact: crate::CensusContact::EdgeFaceOverlap { edge, face },
                    witness: crate::census::witness(at),
                });
            }
            Along::Refused(cause) => errors.push(crate::ValidationError::EdgeAlongFaceUnread {
                vertex,
                edge,
                face,
                cause,
            }),
        }
    }
}

/// **`side` read against the corner**: `None` where it is not along the
/// face inside the corner, or is not read (module docs).
fn along<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    ties: &TieReads<'_, T>,
    handed: &Coincidences,
    (vertex, corner): (VertexKey, Corner),
    side: &Leaving<T>,
    band: Band,
) -> Option<Along> {
    let read = at_vertex(body, ties, handed, (vertex, corner), side, band)?;
    let record = body.face(corner.0)?;
    let surface = record.surface().ok()?;
    let at = crate::validate::vertex_point(body, vertex)?;
    let clear = |arm, outward| {
        let face = (surface, record.sense());
        clears(body, side, face, (at, None, arm), outward, band)
    };
    let read = match read {
        // It leaves the face, so nothing is kept of it: a lune is refused.
        AtVertex::Off { outward, normal } => {
            if !comes_back(body, side, corner.0)
                || !holds(body, ties, handed, corner, (side, normal), band)?
                || clear(side.extent, outward)
            {
                return None;
            }
            Err(AlongRefused::NeverClear)
        }
        AtVertex::Tangent { bend, arm } => bend.and_then(|fact| {
            clear(arm, fact.outward)
                .then_some(fact)
                .ok_or(AlongRefused::NeverClear)
        }),
    };
    Some(match read {
        Ok(fact) => Along::Bends(fact),
        Err(AlongRefused::Unread) => Along::Refused(AlongRefused::Unread),
        Err(_) if lies(body, side, surface, band) => Along::Lies,
        Err(cause) => Along::Refused(cause),
    })
}

/// What [`along`] reads at the vertex alone ([`at_vertex`]).
#[derive(Clone, Copy, Debug)]
enum AtVertex<T: geom_core::Real> {
    /// The edge leaves the face at a decided angle, toward its outer side
    /// or not, `normal` the face's outward normal there. Where it leaves
    /// against the corner is not read.
    Off {
        outward: bool,
        normal: geom_core::Vec3<T>,
    },
    /// It leaves along the face: its bend, and the arm that was read at.
    Tangent {
        bend: Result<EdgeAlongFace, AlongRefused>,
        arm: Lever<T>,
    },
}

/// [`along`]'s reading at the vertex, before the edge is read past it;
/// `None` where the edge bounds the face, is along it outside the corner, or
/// is not read.
fn at_vertex<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    ties: &TieReads<'_, T>,
    handed: &Coincidences,
    (vertex, (face, out, back)): (VertexKey, Corner),
    side: &Leaving<T>,
    band: Band,
) -> Option<AtVertex<T>> {
    let bounds = |he| body.face_of_half_edge(he) == Some(face);
    if bounds(side.he) || crate::validate::mate(body, side.he).is_some_and(bounds) {
        return None;
    }
    let normal = crate::validate::corner_normal(body, face, vertex, band).ok()??;
    let off = crate::validate::decide(
        EdgeAlongFaceRead::Ray,
        Margin::levered(side.dir.dot(normal), side.extent),
        band,
    );

    if let Ok(sign @ (Sign::Positive | Sign::Negative)) = off {
        return Some(AtVertex::Off {
            outward: sign == Sign::Positive,
            normal,
        });
    }
    if !holds(body, ties, handed, (face, out, back), (side, normal), band)? {
        return None;
    }
    let (a, b) = (leaving(body, out)?, leaving(body, back)?);

    let record = body.face(face)?;
    let surface = record.surface().ok()?;
    let at = crate::validate::vertex_point(body, vertex)?;
    let section =
        crate::bound_side::FaceBend::at(surface, record.sense(), at).section(side.dir, normal)?;
    let arm = side.extent.min(a.extent).min(b.extent);
    let reach = side.reach.min(a.reach).min(b.reach);
    Some(AtVertex::Tangent {
        bend: bends(side, (face, normal, section), (arm, reach), band),
        arm,
    })
}

/// Whether the corner holds `side`, about its face's outward `normal`: an
/// undecided place is read on (module docs). `None` where a side of the
/// corner is not read.
fn holds<T: Decide>(
    body: &Body<T>,
    ties: &TieReads<'_, T>,
    handed: &Coincidences,
    (_, out, back): Corner,
    (side, normal): (&Leaving<T>, geom_core::Vec3<T>),
    band: Band,
) -> Option<bool> {
    let (a, b) = (leaving(body, out)?, leaving(body, back)?);
    let one_line = |x: EdgeKey, y: EdgeKey| handed.overlap(x, y);
    Some(
        match ties.corner_holds_side(normal, [&a, &b], side, one_line, band) {
            InCorner::Inside | InCorner::Undecided => true,
            InCorner::Outside | InCorner::Settled => false,
        },
    )
}

/// Whether `side`'s edge ends at a vertex of `face`: the edge and the face
/// then bound a lune between them, if the edge ever clears it.
fn comes_back<T: geom_core::Real>(body: &Body<T>, side: &Leaving<T>, face: FaceKey) -> bool {
    body.half_edge_end(side.he).is_some_and(|end| {
        body.face(face)
            .is_some_and(|f| f.boundary().any(|m| m.vertex() == end))
    })
}

/// **The edge's bend off the face at the vertex, decided** (module docs):
/// `section` the face's curvature toward `normal` along the edge's ray.
///
/// # Errors
///
/// Every [`AlongRefused`] but [`AlongRefused::NeverClear`], which reads the
/// edge past the vertex.
fn bends<T: Decide>(
    side: &Leaving<T>,
    (face, normal, section): (FaceKey, geom_core::Vec3<T>, T),
    (arm, reach): (Lever<T>, Lever<T>),
    band: Band,
) -> Result<EdgeAlongFace, AlongRefused> {
    let kappa_rel = side.bend.dot(normal) - section;
    if !geom_core::Real::is_bounded(kappa_rel) {
        return Err(AlongRefused::Unread);
    }
    let decided = geom_brep::decide_at_lever(
        (EdgeAlongFaceRead::Bend, EdgeAlongFaceRead::BendStraddle),
        geom_brep::LeverBounds::Between {
            below: arm,
            above: reach,
        },
        |lever| Margin::sagitta(kappa_rel, lever),
        band,
    );
    match decided.map(|d| d.sign) {
        Ok(sign @ (Sign::Positive | Sign::Negative)) => Ok(EdgeAlongFace {
            side: side.he,
            edge: side.edge,
            from_start: side.leaves_edge_start(),
            face,
            outward: sign == Sign::Positive,
        }),
        Ok(Sign::Zero) => Err(AlongRefused::Flat),
        Err(diag) => Err(AlongRefused::InBand(diag.erased())),
    }
}

/// The steps [`clears`] reads the arm in, as powers of two: eighths first,
/// each next pass halving the last, to 1024 points.
const HALVINGS: core::ops::RangeInclusive<u32> = 3..=10;

/// **Whether a point of the edge on the arm is decided past the band off
/// the face, on the side `outward` names**: the edge read at even steps of
/// the parameter its speed at the vertex takes over the arm, each point no
/// farther from the vertex than the arm, against the face's carrier. Such a
/// point is a certificate that the edge gets to that side. The steps are
/// halved until one is found ([`HALVINGS`]), the far end first, so an edge
/// that is clear along most of its arm is read at one point; one whose only
/// clear stretch is under a thousandth of the arm is not found clear, and is
/// refused for it. It bounds nothing between the points, nor how near the
/// vertex the edge leaves the band.
fn clears<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    side: &Leaving<T>,
    (surface, sense): (&geom::Surface<T>, geom_brep::FaceSense),
    (at, inside, arm): (geom_core::Point3<T>, Option<T>, Lever<T>),
    outward: bool,
    band: Band,
) -> bool {
    let Some(curve) = body.edge(side.edge).and_then(|e| e.certified()) else {
        return false;
    };
    let from_start = side.leaves_edge_start();
    let (t0, t1) = curve.params();
    let (from, end) = match (inside, from_start) {
        (Some(t), true) => (t, t1),
        (Some(t), false) => (t, t0),
        (None, true) => (t0, t1),
        (None, false) => (t1, t0),
    };
    let speed = curve.carrier().deriv(from).norm();
    let run = (arm.length() / speed).min((end - from).abs());
    let want = if outward {
        Sign::Positive
    } else {
        Sign::Negative
    };
    let points = HALVINGS.flat_map(|h| {
        let n = 1u32 << h;
        // The even points are the pass before's.
        (1..=n)
            .rev()
            .filter(move |k| h == *HALVINGS.start() || k % 2 == 1)
            .map(move |k| (k, n))
    });
    let end = if from_start { from + run } else { from - run };
    points.into_iter().any(|(k, n)| {
        let p = curve.carrier().eval(T::station(from, end, k, n));
        let past = crate::validate::decide(
            EdgeAlongFaceRead::OnArm,
            Margin::of(arm.length() - (p - at).norm()),
            band,
        );
        let height = crate::validate::decide(
            EdgeAlongFaceRead::Clear,
            Margin::of(sense.signed(geom_brep::implicit_residual(surface, p))),
            band,
        );
        !matches!(past, Ok(Sign::Negative)) && height.is_ok_and(|s| s == want)
    })
}

/// **An edge that touches a face at a point inside both, decided off it each
/// way along the edge** ([`crate::rest_facts::EdgeTouch`]): the two facts
/// tier 3 would keep of it were the point a vertex, by its two readings
/// ([`bends`], [`clears`]). The point is `at`, at the parameter `t` of the
/// edge's carrier.
///
/// Each fact certifies two things: which side the edge bends to at the
/// point, and one point of the edge that way decided clear of the face on
/// that side. It says nothing of the rest of the edge, near or far: an arc
/// that comes back through the face within the arm has both facts too. That
/// the edge stays off the face is the record's confirm (`census::point`, which
/// reads the two as touching at one point) and the question's own proof of
/// each pair of cells, which the facts are handed to.
///
/// The arm each way is as far as the clear point is looked for: the extent of
/// the edge's stretch from there that stays within the face's rim's distance
/// of the point ([`crate::census::rim_clearance`]), so that the face runs
/// under all of it. A circle of radius `r` tangent to a plane is decided off
/// it at `√(20 ε r)` from the point, so a touch nearer than that to the
/// face's rim is not decided.
///
/// # Errors
///
/// Why one of the two is not decided.
pub(crate) fn touch_sides<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    (edge, face): (EdgeKey, FaceKey),
    (at, t): (geom_core::Point3<T>, T),
    band: Band,
) -> Result<[EdgeAlongFace; 2], AlongRefused> {
    let unread = || AlongRefused::Unread;
    let record = body.edges.get(edge).ok_or_else(unread)?;
    let f = body.face(face).ok_or_else(unread)?;
    let surface = f.surface().map_err(|_| unread())?;
    let normal = crate::face_normal::face_outward_normal_at_foot(body, face, at, band)
        .ok()
        .flatten()
        .ok_or_else(unread)?
        .vec();
    let curve = body.edge(edge).and_then(|e| e.certified());
    let curve = curve.ok_or_else(unread)?;
    let (t0, t1) = curve.params();
    let clear = crate::census::rim_clearance(body, face, at).map_err(|_| unread())?;
    // The stretch each way is no longer than the clearance, so no point of it
    // is farther off.
    let speed = curve.carrier().deriv(t).norm();
    let short = |whole: T| clear.map_or(whole, |c| whole.min(c / speed));
    let read = |side: &Leaving<T>| {
        let section = crate::bound_side::FaceBend::at(surface, f.sense(), at)
            .section(side.dir, normal)
            .ok_or_else(unread)?;
        let (lo, hi) = if side.leaves_edge_start() {
            (t, t + short(t1 - t))
        } else {
            (t - short(t - t0), t)
        };
        let arm = geom_brep::edge_extent_inf(curve.carrier(), lo, hi);
        let reach = geom_brep::edge_extent_sup(curve.carrier(), lo, hi);
        let fact = bends(side, (face, normal, section), (arm, reach), band)?;
        let on = (surface, f.sense());
        clears(body, side, on, (at, Some(t), arm), fact.outward, band)
            .then_some(fact)
            .ok_or(AlongRefused::NeverClear)
    };
    let ([up, down], _) =
        crate::tied_vertex::leaving_inside(body, record.he_plus, t).ok_or_else(unread)?;
    Ok([read(&up)?, read(&down)?])
}

/// Whether the edge lies on the face's carrier over its whole span, by the
/// curve × surface reading the census takes. A reading that refuses is
/// `false`: the edge is then refused for the bend that was not decided,
/// which is true of it whether it lies on the face or not.
fn lies<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    side: &Leaving<T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> bool {
    crate::census::edge_lies_on(body, side.edge, surface, band)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::{AlongRefused, AtVertex, at_vertex, clears, edge_in_corner_errors};
    use crate::rest_facts::Coincidences;
    use crate::tied_vertex::{Leaving, leaving};
    use crate::validate::TieReads;
    use crate::{Body, EdgeAlongFace, Tier3Facts};
    use geom_core::interval::Interval;
    use geom_core::{Band, Lever, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A length whose sagitta reading lies between the band's zero and its
    /// escalation.
    fn in_band() -> f64 {
        0.5 * (band().zero() + band().escalate())
    }

    fn v<T: geom_core::Decide>(a: [f64; 3]) -> Vec3<T> {
        Vec3::new(a[0], a[1], a[2]).map(T::from_f64)
    }

    fn lever<T: geom_core::Decide>(length: f64) -> Lever<T> {
        let o = Point3::origin();
        geom_brep::ExtentBall::point(o + v([length, 0.0, 0.0])).lever_from(o)
    }

    /// **The box `[0, x] × [0, 1] × [0, 1]`'s upright edge at the origin,
    /// stated to leave along `dir` bending by `bend`, `extent` long**, read
    /// against the floor's corner there, the quadrant `x, y ≥ 0` of
    /// `z = 0`, whose outward normal is `−z`. The box itself is not changed:
    /// the reading takes the side it is handed.
    fn read<T: crate::props::AtRestPolicy>(
        x: f64,
        dir: [f64; 3],
        bend: [f64; 3],
        extent: f64,
    ) -> Option<Result<EdgeAlongFace, AlongRefused>> {
        read_reaching::<T>(x, dir, bend, (extent, extent))
    }

    /// [`read`], the side's extent from below and from above apart.
    fn read_reaching<T: crate::props::AtRestPolicy>(
        x: f64,
        dir: [f64; 3],
        bend: [f64; 3],
        reaches: (f64, f64),
    ) -> Option<Result<EdgeAlongFace, AlongRefused>> {
        read_beside::<T>(x, dir, bend, reaches, |_| Vec::new())
    }

    /// [`read_reaching`], with the pairs of edges `one_line` picks of the
    /// corner's leaving edge, its arriving one and the side's found along one
    /// carrier.
    fn read_beside<T: crate::props::AtRestPolicy>(
        x: f64,
        dir: [f64; 3],
        bend: [f64; 3],
        (extent, reach): (f64, f64),
        one_line: impl Fn([crate::EdgeKey; 3]) -> Vec<[crate::EdgeKey; 2]>,
    ) -> Option<Result<EdgeAlongFace, AlongRefused>> {
        fn built<T: crate::props::AtRestPolicy>(x: f64) -> Body<T> {
            crate::test_support_fixtures::brick::<T>(
                (0.0, x),
                (0.0, 1.0),
                (0.0, 1.0),
                Tol::witness(),
            )
        }
        // The corner's entities by their place on the f64 body, which the
        // same operators build with the same keys.
        let placed = built::<f64>(x);
        let origin = placed
            .vertex_points()
            .find(|(_, p)| (*p - Point3::origin()).norm() < 1e-12)
            .unwrap()
            .0;
        let up = placed
            .half_edges()
            .filter(|(_, h)| h.start == origin)
            .find(|&(he, _)| leaving(&placed, he).unwrap().dir.z > 0.5)
            .unwrap()
            .0;
        let body = built::<T>(x);
        let at: Vec<Leaving<T>> = body
            .half_edges()
            .filter(|(_, h)| h.start == origin)
            .map(|(he, _)| leaving(&body, he).unwrap())
            .collect();
        let up = at.iter().find(|l| l.he == up).unwrap();
        let mate = |he| crate::validate::mate(&body, he).unwrap();
        let (out, face) = at
            .iter()
            .filter(|l| l.he != up.he)
            .find_map(|l| {
                let f = body.face_of_half_edge(l.he)?;
                let up_on = |he| body.face_of_half_edge(he) == Some(f);
                (!up_on(up.he) && !up_on(mate(up.he))).then_some((l.he, f))
            })
            .unwrap();
        let back = mate(body.get_half_edge(out).unwrap().prev);
        let mut side = *up;
        side.dir = v(dir).normalize();
        side.bend = v(bend);
        (side.extent, side.reach) = (lever(extent), lever(reach));
        // The rims' ties, as the tied vertices are read before this.
        let mut facts = Tier3Facts::default();
        for rim in at.iter().filter(|l| l.he == out || l.he == back) {
            if crate::tied_vertex::tied(rim, &side, band())
                && let Ok(tie) = crate::tied_vertex::read_tie(rim, &side, None, band())
            {
                facts.keep_tie(origin, tie);
            }
        }
        let mut handed = Coincidences::default();
        let edge = |he| body.get_half_edge(he).unwrap().edge;
        for edges in one_line([edge(out), edge(back), side.edge]) {
            let [a, b] = crate::census::ordered(edges[0], edges[1]);
            handed.hand_on(crate::rest_facts::SelfTouch {
                contact: crate::CensusContact::EdgeEdgeOverlap { a, b },
                witness: String::new(),
            });
        }
        let read = at_vertex(
            &body,
            &TieReads::of(&body, &facts, &[]),
            &handed,
            (origin, (face, out, back)),
            &side,
            band(),
        );
        match read? {
            AtVertex::Tangent { bend, .. } => Some(bend),
            AtVertex::Off { .. } => None,
        }
    }

    /// The diagonal of the floor's corner.
    const INSIDE: [f64; 3] = [1.0, 1.0, 0.0];

    /// **An edge along the floor inside its corner is decided off it,
    /// whichever side it bends to**: kept with its side, about the floor's
    /// outward normal `−z`. At both scalars. Red if the reading drops the
    /// sign or reads about another normal.
    #[test]
    fn an_edge_bending_clear_of_the_face_is_kept_with_its_side() {
        fn at<T: crate::props::AtRestPolicy>(what: &str) {
            for up in [2.0, -2.0] {
                let got = read::<T>(1.0, INSIDE, [0.0, 0.0, up], 1.0);
                let Some(Ok(fact)) = got else {
                    panic!("{what}, bend {up}: {got:?}");
                };
                assert_eq!(fact.outward(), up < 0.0, "{what}, bend {up}");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **An edge off the face, outside the corner, or along its rim is not
    /// along the face**: a ray leaning off the floor by twice the band's
    /// escalation over the edge; one in the floor's plane past the corner;
    /// one along the corner's own edge that bends up off it, the tied
    /// vertex's. A lean in band is along it. Red if any of the three exits is dropped, or a lean in band
    /// is read as off.
    #[test]
    fn an_edge_off_the_face_or_its_corner_is_not_along_it() {
        let bend = [0.0, 0.0, 2.0];
        let lean = |s: f64| [1.0, 1.0, s * core::f64::consts::SQRT_2];
        for (what, dir) in [
            ("off the floor", lean(2.0 * band().escalate())),
            ("past the corner", [1.0, -1.0, 0.0]),
            ("opposite it", [-1.0, -1.0, 0.0]),
            ("along its rim", [1.0, 0.0, 0.0]),
        ] {
            let got = read::<f64>(1.0, dir, bend, 1.0);
            assert!(got.is_none(), "{what}: {got:?}");
        }
        let got = read::<f64>(1.0, lean(in_band()), bend, 1.0);
        assert!(matches!(got, Some(Ok(_))), "a lean in band: {got:?}");
    }

    /// **A bend not decided refuses**: the edge's sagitta off the floor
    /// within the band's zero, and in band. At both scalars. Red if a bend is
    /// kept on its sign alone.
    #[test]
    fn an_edge_that_hugs_the_face_refuses() {
        fn at<T: crate::props::AtRestPolicy>(what: &str) {
            let hug = |s: f64| read::<T>(1.0, INSIDE, [0.0, 0.0, 2.0 * s], 1.0);
            let zero = hug(0.3 * band().zero());
            assert!(
                matches!(zero, Some(Err(AlongRefused::Flat))),
                "{what}: {zero:?}"
            );
            let gap = hug(in_band());
            assert!(
                matches!(gap, Some(Err(AlongRefused::InBand(_)))),
                "{what}: {gap:?}"
            );
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **A bend within the face's plane is not a bend off it**: an edge
    /// curving at 2 per metre along the floor and flat off it refuses. Red if
    /// the whole curvature is read for the part off the face.
    #[test]
    fn an_edge_curving_only_within_the_faces_plane_refuses() {
        let got = read::<f64>(1.0, INSIDE, [2.0, -2.0, 0.0], 1.0);
        assert!(matches!(got, Some(Err(AlongRefused::Flat))), "{got:?}");
    }

    /// **An edge along the corner's rim that curves into the corner is read
    /// against the face.** It curves at 2 per metre off the rim within the
    /// floor's plane, and off the floor by nothing, or by 0.3 of the zero
    /// over the metre: the tie says which side of the rim it runs, and the
    /// floor still has no side for it, so both are flat. Curving out of the
    /// corner it is none of the face's; bending clear of the floor as it
    /// curves in, its side is kept. Red if a tie with the rim ends the
    /// reading.
    #[test]
    fn an_edge_that_curves_off_the_rim_into_the_corner_is_read_against_the_face() {
        let along = |bend| read::<f64>(1.0, [1.0, 0.0, 0.0], bend, 1.0);
        for lift in [0.0, 0.6 * band().zero()] {
            let got = along([0.0, 2.0, lift]);
            assert!(
                matches!(got, Some(Err(AlongRefused::Flat))),
                "{lift}: {got:?}"
            );
        }
        let got = along([0.0, -2.0, 0.0]);
        assert!(got.is_none(), "out of the corner: {got:?}");
        let got = along([0.0, 2.0, 2.0]);
        assert!(
            matches!(got, Some(Ok(f)) if !f.outward()),
            "in and up: {got:?}"
        );
    }

    /// **A straight edge in band of a straight rim is left to the
    /// question.** It leaves 5 zeros inside the rim over a metre, in the
    /// floor's plane: no tie is kept and no coincidence found. It never
    /// leaves the band of the rim, and the question's distances name it. Red
    /// if tier 3 refuses it first, by a bend that says less.
    #[test]
    fn a_straight_edge_in_band_of_the_rim_is_left_to_the_question() {
        let dir = [1.0, 5.0 * band().zero(), 0.0];
        let got = read::<f64>(1.0, dir, [0.0; 3], 1.0);
        assert!(got.is_none(), "{got:?}");
    }

    /// **A slit's end has the face all round it.** The corner's two sides
    /// found along one line: an edge along the floor is read whichever way it
    /// leaves, between the two sides or past them. One that lies along the
    /// slit is a coincidence with it, whichever of the two sides it is found
    /// along, and is not read against the face. No body reaches this: the
    /// corner is a cube's, told that its two sides are one line. Red if a
    /// slit's corner is read as outside, or an edge on it is read twice.
    #[test]
    fn an_edge_at_a_slits_end_is_read_all_round_it_and_not_along_it() {
        let along = |dir, one_line: &dyn Fn([crate::EdgeKey; 3]) -> Vec<[crate::EdgeKey; 2]>| {
            read_beside::<f64>(1.0, dir, [0.0, 0.0, 2.0], (1.0, 1.0), one_line)
        };
        for dir in [INSIDE, [-1.0, -1.0, 0.0], [1.0, -1.0, 0.0]] {
            let got = along(dir, &|[out, back, _]| vec![[out, back]]);
            assert!(matches!(got, Some(Ok(_))), "{dir:?}: {got:?}");
        }
        for side in [0, 1] {
            let got = along([1.0, 0.0, 0.0], &|e| vec![[e[0], e[1]], [e[side], e[2]]]);
            assert!(got.is_none(), "along the slit, side {side}: {got:?}");
        }
    }

    /// **A point past the band on the side asked is what clears**: a unit
    /// cube's upright edge against its floor, whose outward normal is down.
    /// It clears behind the floor, not outside it, and an arm within the
    /// band of the vertex reaches no such point. At both scalars. Red if the side is dropped,
    /// or the reach is the edge's whatever the arm.
    #[test]
    fn an_edge_clears_on_its_own_side_within_its_arm() {
        fn cube<T: crate::props::AtRestPolicy>() -> Body<T> {
            let unit = (0.0, 1.0);
            crate::test_support_fixtures::brick::<T>(unit, unit, unit, Tol::witness())
        }
        fn at<T: crate::props::AtRestPolicy + geom_brep::ScalarLanes>(what: &str) {
            // The entities by their place on the f64 cube, which the same
            // operators build with the same keys.
            let placed = cube::<f64>();
            let on = |v| crate::validate::vertex_point(&placed, v).unwrap().z == 0.0;
            let floor = placed
                .faces()
                .map(|(f, _)| f)
                .find(|&f| placed.face(f).unwrap().boundary().all(|m| on(m.vertex())))
                .unwrap();
            let upright: Vec<_> = placed
                .half_edges()
                .filter(|(_, h)| on(h.start))
                .filter(|&(he, _)| leaving(&placed, he).unwrap().dir.z > 0.5)
                .map(|(he, h)| (he, h.start))
                .collect();
            assert_eq!(upright.len(), 4, "the cube's upright edges");
            let body = cube::<T>();
            let record = body.face(floor).unwrap();
            let face = (record.surface().unwrap(), record.sense());
            for (he, start) in upright {
                let at = crate::validate::vertex_point(&body, start).unwrap();
                let side = leaving(&body, he).unwrap();
                let clear = |arm: f64, outward| {
                    clears(&body, &side, face, (at, None, lever(arm)), outward, band())
                };
                assert!(clear(1.0, false), "{what}: behind the floor");
                assert!(!clear(1.0, true), "{what}: outside it");
                assert!(!clear(band().zero(), false), "{what}: within the band");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **The arm is the shorter of the edge and the corner.** An edge a
    /// metre long whose sagitta over the metre is far past the band, against
    /// a corner one of whose sides is a thousandth long: over the corner it
    /// never leaves the band, so it refuses. Red if the arm is the edge's
    /// alone.
    #[test]
    fn a_bend_clear_only_past_the_corners_side_refuses() {
        let x = 1e-3;
        // Half the band's zero over `x`, 5e5 times the zero over a metre.
        let kappa = band().zero() / (x * x);
        let bend = [0.0, 0.0, kappa];
        assert!(matches!(read::<f64>(1.0, INSIDE, bend, 1.0), Some(Ok(_))));
        let got = read::<f64>(x, INSIDE, bend, 1.0);
        assert!(matches!(got, Some(Err(AlongRefused::Flat))), "{got:?}");
    }

    /// **The arm is the edge's where the edge is the shorter**: a bend
    /// within the zero over an edge a thousandth long, and far past the band
    /// over the corner's metre, refuses. Red if the arm is the corner's
    /// alone.
    #[test]
    fn a_bend_clear_only_past_the_edges_end_refuses() {
        let extent = 1e-3;
        let bend = [0.0, 0.0, band().zero() / (extent * extent)];
        let got = read::<f64>(1.0, INSIDE, bend, extent);
        assert!(matches!(got, Some(Err(AlongRefused::Flat))), "{got:?}");
        assert!(matches!(read::<f64>(1.0, INSIDE, bend, 1.0), Some(Ok(_))));
    }

    /// **The two bounds of the arm must agree**: a bend within the zero over
    /// the edge's extent from below and past the band over its extent from
    /// above straddles, and refuses as undecided. Red if one bound is read
    /// for both.
    #[test]
    fn a_bend_the_two_bounds_read_apart_refuses() {
        let extent = 1e-3;
        let bend = [0.0, 0.0, band().zero() / (extent * extent)];
        let got = read_reaching::<f64>(1.0, INSIDE, bend, (extent, 1.0));
        assert!(matches!(got, Some(Err(AlongRefused::InBand(_)))), "{got:?}");
    }

    /// **The face's own bend is taken off the edge's.** At every corner of a
    /// sheet of the unit cylinder, a ray at 45° to its rulings, on which the
    /// cylinder curves at 1/2 toward its axis: a straight edge goes outside
    /// the cylinder, an arc curving at 1 toward the axis inside it, and one
    /// curving with the cylinder is flat. The side is the outward normal's,
    /// so it turns with the face's sense. Red if the face's bend is dropped
    /// (the line reads flat) or taken with its sign turned (the line reads
    /// inside).
    #[test]
    fn an_edge_along_a_curved_face_is_read_against_the_faces_own_bend() {
        use crate::test_support_fixtures::{CylFrame, brick, cyl_wall_sheet, set_sheet_sense};
        let tol = Tol::witness();
        let mut read = 0;
        for sense in [geom_brep::FaceSense::ALONG, geom_brep::FaceSense::AGAINST] {
            // Beside a cube, whose edges bound no face of the sheet: one of
            // them is restated at the sheet's corners.
            let mut body = brick::<f64>((5.0, 6.0), (0.0, 1.0), (0.0, 1.0), tol);
            let wall = cyl_wall_sheet(
                &mut body,
                CylFrame::canonical(1.0),
                (0.2, 1.4),
                (0.0, 1.0),
                tol,
            );
            set_sheet_sense(&mut body, wall, sense, tol);

            let away = body
                .half_edges()
                .map(|(he, _)| he)
                .find(|&he| {
                    let at = body.get_half_edge(he).unwrap().start;
                    body.vertex_points().any(|(v, p)| v == at && p.x > 2.0)
                })
                .unwrap();
            let corners: Vec<_> = body
                .half_edges()
                .filter(|&(he, _)| body.face_of_half_edge(he) == Some(wall))
                .map(|(he, h)| {
                    (
                        h.start,
                        (wall, he, crate::validate::mate(&body, h.prev).unwrap()),
                    )
                })
                .collect();
            assert_eq!(corners.len(), 4);
            for (vertex, corner) in corners {
                let p = crate::validate::vertex_point(&body, vertex).unwrap();
                let out = Vec3::new(p.x, p.y, 0.0);
                for (around, up) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                    let dir =
                        (Vec3::unit_z().cross(out) * around + Vec3::unit_z() * up).normalize();
                    for (toward_axis, outside) in
                        [(0.0, Some(true)), (1.0, Some(false)), (0.5, None)]
                    {
                        let mut side = leaving(&body, away).unwrap();
                        (side.dir, side.bend) = (dir, out * -toward_axis);
                        (side.extent, side.reach) = (lever(1.0), lever(1.0));
                        let facts = Tier3Facts::default();
                        let got = at_vertex(
                            &body,
                            &TieReads::of(&body, &facts, &[]),
                            &Coincidences::default(),
                            (vertex, corner),
                            &side,
                            band(),
                        );
                        let Some(AtVertex::Tangent { bend: got, .. }) = got else {
                            continue;
                        };
                        read += 1;
                        let normal = crate::validate::corner_normal(&body, wall, vertex, band())
                            .unwrap()
                            .unwrap();
                        let want = outside.map(|o| o == (normal.dot(out) > 0.0));
                        assert_eq!(
                            got.ok().map(|f| f.outward()),
                            want,
                            "sense {sense:?}, curving {toward_axis} toward the axis: {got:?}"
                        );
                    }
                }
            }
        }
        assert!(read >= 24, "the four corners at both senses: {read} read");
    }

    /// **A corner's short side does not make a leaning edge a tangency.** A
    /// straight edge a metre long leaning off the floor past the band, whose
    /// lean over the corner's millimetre side is within the band's zero: it
    /// is off the floor. Red if the lean is levered at the corner's side,
    /// which refuses every edge beside a face a band high.
    #[test]
    fn an_edge_leaning_off_the_face_is_off_it_beside_a_short_side() {
        let lean = 2.0 * band().escalate();
        let x = 1e-3;
        assert!(lean * x < band().zero());
        let dir = [1.0, 1.0, lean * core::f64::consts::SQRT_2];
        let got = read::<f64>(x, dir, [0.0; 3], 1.0);
        assert!(got.is_none(), "{got:?}");
    }

    /// **An edge lying on a face is told from one that hugs it**: a box's
    /// edge lies on the plane of a face it bounds and not on the opposite
    /// face's.
    #[test]
    fn an_edge_lying_on_a_face_is_told() {
        let body = crate::test_support_fixtures::brick::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            Tol::witness(),
        );
        let (edge, record) = body.edges().next().unwrap();
        let own = body.face_of_half_edge(record.he_plus).unwrap();
        let other = body.face_of_half_edge(record.he_minus).unwrap();
        for (face, _) in body.faces() {
            let on = super::lies(
                &body,
                &leaving(&body, record.he_plus).unwrap(),
                body.face(face).unwrap().surface().unwrap(),
                band(),
            );
            assert_eq!(on, face == own || face == other, "{edge:?} on {face:?}");
        }
    }

    /// A box has no edge along a face: nothing kept, handed on or refused.
    #[test]
    fn a_box_keeps_no_edge_along_a_face() {
        let body: Body<f64> =
            crate::test_support_fixtures::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
        let (mut facts, mut errors) = (Tier3Facts::default(), Vec::new());
        let mut handed = Coincidences::default();
        edge_in_corner_errors(&body, band(), &mut facts, &mut handed, &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(handed.into_touches().is_empty());
        assert!(
            body.vertices()
                .all(|(v, _)| facts.edges_along(v).is_empty())
        );
    }
}
