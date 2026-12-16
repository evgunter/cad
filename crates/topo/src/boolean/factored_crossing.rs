//! **An equal cylinder pair's crossing, read through its bisector
//! planes.** For two walls of one radius `r` whose axes `â₁`, `â₂` meet
//! at `p`, a point `x` on wall A has `|w|² − (w·â₁)² = r²` (`w = x − p`),
//! so wall B's residual there factors exactly:
//!
//! ```text
//! |w|² − (w·â₂)² − r² = (w·â₁)² − (w·â₂)² = (w·(â₁ − â₂))·(w·(â₁ + â₂))
//! ```
//!
//! An edge lying on one wall therefore meets the partner wall exactly
//! where it crosses one of the two bisector planes, each crossing a
//! first-order root of a line or a conic against a plane, read by
//! `geom_brep::curve_face::cross` against the plane, landing on the
//! ellipse that plane carries; and it lies on the partner wall where it
//! lies in a plane (C5): decided on the partner, as the conic's farthest
//! offset from the plane times the plane's lever `2|â₁×n̂|`
//! (`bool_factored_in_bisector`), and answered as the curved lane's
//! lying-on. Where the read cannot decide it refuses typed and never
//! hands the span back to the quadric door. Near a node, where the walls are tangent, the
//! quadric reads a seam `δ` off it through a discriminant of order `δ²`;
//! here its two crossings stand `2δ/sin θ` apart, linear in the offset,
//! so what refuses closes to one band about the node.
//!
//! What decides an edge through a node is the separation of its two
//! crossings, one on each plane. Zero apart they are one crossing, at the
//! node: the sweep splits the edge there once, on the point the section
//! value lists for the node, and tags the contact with the node
//! ([`node::NodeTag`]), which the node pass claims. In band it
//! escalates; definitely apart they are two crossings.

use geom_core::{Band, Decide, Margin, Point3, Sign};

use super::{
    CurvedEvent, Landing, Placement, edge_face_read, landing_held, vertex_on_curved_face_at,
};
use crate::body::Body;
use crate::boolean::{BooleanDecision, BooleanError, Coincide, Operand, node};
use crate::entity::{Edge, EdgeKey, FaceKey, VertexKey};
use crate::validate::decide;
use geom_core::Vec3;

/// The predicate a conic lying in a bisector plane is decided on the
/// partner wall by: its farthest point's distance from the plane, times the
/// plane's lever, in metres off the partner.
pub(in crate::boolean) const FACTORED_IN_BISECTOR: &str = "bool_factored_in_bisector";

/// The predicate an end's distance from a bisector plane is decided on:
/// whether the end lies on the partner wall, read through the planes.
pub(in crate::boolean) const FACTORED_PLANE_SIDE: &str = "bool_factored_plane_side";

/// **The crossing of `face`, a wall of an equal cylinder pair with
/// meeting axes, by an edge of `x` lying on the pair's other wall**,
/// read through the two bisector planes (module docs). `Ok(None)` is no
/// such pair: the face and the edge's walls are not an equal cylinder
/// pair with meeting axes.
///
/// A conic lying in a bisector plane, decided on the partner wall in
/// metres ([`FACTORED_IN_BISECTOR`]: its farthest point from the plane
/// times the plane's lever, `2|â₁×n̂|`), lies on the partner wall, and is
/// answered as the curved lane answers an arc lying on a face's carrier
/// ([`lying_in_bisector`]). Otherwise the answer takes the quadric
/// route's arms. Of the crossings
/// strictly inside the span, taken in plane order (the `â₁ − â₂` plane's
/// first, then the other's, a crossing at a node with the first's), the
/// first the trim places in the face (on its boundary included) is a
/// pierce, which the sweep splits and re-queues; with none, each end on
/// a plane, so on the partner wall, is placed in the face (the endpoint
/// posture, [`vertex_on_curved_face_at`]), and the span is eventless
/// here when every such end is placed elsewhere. An end on both planes
/// is an operand vertex at a node, recorded by that posture and tagged
/// with the node where the face holds it. A node's tag names each face of
/// the edge that is a face of the wall.
///
/// # Errors
///
/// [`BooleanError::Escalated`]: two crossings whose distance is in band
/// (`VertexOnVertex`), a plane's pose or root in band, or a conic in band
/// of lying on the partner wall (`EdgeOnCurvedFace`); an end's plane
/// distance in band (`VertexOnCurvedFace`); a landing the containment
/// door escalates; the typed frontier where a landing or an end has no
/// verdict, or the carrier has no plane lane; [`node::node_at`]'s
/// desyncs.
#[allow(clippy::too_many_arguments)]
pub(super) fn factored_crossing<T: Decide + crate::props::AtRestPolicy>(
    (x, x_is): (&Body<T>, Operand),
    (edge_key, edge, carrier, (t0, t1)): (EdgeKey, &Edge, &geom::Curve3<T>, (T, T)),
    [(u, pu), (v, pv)]: [(VertexKey, Point3<T>); 2],
    (y, face): (&mut Body<T>, FaceKey),
    declared: &super::super::GluedPairs<T>,
    contacts: &mut super::ContactAcc,
    frontier: impl Fn() -> BooleanError,
    band: Band,
    tol: geom_core::Tol,
) -> Result<Option<CurvedEvent<T>>, BooleanError> {
    let walls = [edge.he_plus, edge.he_minus].map(|he| x.face_of_half_edge(he));
    // The edge's faces that are walls of the pair, the first's planes
    // read: two faces of one wall share its carrier.
    let mut found = None;
    let mut other_wall = None;
    for wall in walls.into_iter().flatten() {
        if let Some(p) = node::bisectors(&declared.sections, (x, x_is, wall), (y, face))? {
            match found {
                None => found = Some((wall, p)),
                Some((first, _)) if first != wall => other_wall = Some(wall),
                Some(_) => {}
            }
        }
    }
    let Some((wall, planes)) = found else {
        return Ok(None);
    };
    // The node `p` stands at, on both planes: its tag on each wall face of
    // the edge, and the point the section value lists for it.
    let node_at = |y: &Body<T>, p: Point3<T>| {
        let at = |wall| node::node_at(&declared.sections, (x, x_is, wall), (y, face), p, band);
        let (tag, point) = at(wall)?;
        let other = other_wall.map(at).transpose()?.map(|(tag, _)| tag);
        Ok::<_, BooleanError>(((tag, other), point))
    };
    let read = |which| edge_face_read(x, x_is, edge, face, declared, which);
    let on_face = on_face(read(Coincide::VertexOnCurvedFace));
    // The edge's own wall's axis: the planes' reference direction and the
    // lever's datum.
    let axis = wall_axis(x, wall)?;
    // A window of a plane's answer, as the planar lane reads one
    // ([`super::plane_refused`]): a rung in band is the edge's coincidence
    // with the curved face, a root the placement cannot place or order its
    // crossing decision, and what the band cannot part the frontier.
    let refused = |why| {
        Some(
            super::plane_refused::<T>(
                why,
                |diag| BooleanError::Escalated {
                    decision: BooleanDecision::Coincidence(
                        Coincide::EdgeOnCurvedFace,
                        read(Coincide::EdgeOnCurvedFace),
                    ),
                    diag,
                },
                &frontier,
            )
            .err()
            .unwrap_or_else(&frontier),
        )
    };
    // A carrier with no root lane against a plane (a spiric, a spline):
    // the factored read cannot read its crossings, and C5 hands no span
    // back to the quadric door, so it refuses typed, at the frontier.
    let Some(PlaneReads {
        ends,
        roots,
        at_node,
        merged,
        lies,
    }) = plane_reads(
        (carrier, (t0, t1)),
        [pu, pv],
        (planes, axis),
        (&on_face, &refused),
        band,
    )?
    else {
        return Err(frontier());
    };
    if let Some(i) = lies {
        return lying_in_bisector(
            (x, x_is, edge_key, edge, carrier),
            [(u, pu), (v, pv)],
            (y, face),
            (planes[i], axis),
            (&|which| read(which), &frontier),
            contacts,
            band,
            tol,
        )
        .map(Some);
    }
    let crossings = roots[0]
        .iter()
        .zip(&at_node)
        .map(|(&t, &node)| (t, (!node).then_some(0)))
        .chain(
            roots[1]
                .iter()
                .zip(&merged)
                .filter(|&(_, &merged)| !merged)
                .map(|(&t, _)| (t, Some(1))),
        )
        .collect::<Vec<_>>();
    for (t, plane) in crossings {
        // A crossing at a node lands at the point the section value lists
        // for it, on both walls to within the band.
        let (p, node, held) = match plane {
            Some(_) => {
                let p = carrier.eval(t);
                let on = "a crossing certified on the face's carrier";
                (p, None, crate::held::Held::constructed(p, on))
            }
            None => {
                let (tags, p) = node_at(y, carrier.eval(t))?;
                (p, Some(tags), crate::held::Held::in_band(p))
            }
        };
        let landed = match node {
            // question-mark: not-a-search — both parameters' landings are needed, a crossing's at a
            // node or off one.
            Some(_) => node_landing((&*y, x_is.other(), face), held, planes, band)?,
            // question-mark: not-a-search — both parameters' landings are needed, a crossing's at a
            // node or off one.
            None => landing_held(y, face, held, band)?,
        };
        match landed {
            Landing::At(at, on) => {
                return Ok(Some(CurvedEvent::Pierce {
                    t,
                    p,
                    at,
                    on,
                    plane,
                    chart: None,
                    on_edge: None,
                    node,
                }));
            }
            Landing::Out => {}
            Landing::Unplaced => return Err(frontier()),
        }
    }
    let mut placed = [None, None];
    for (k, (w, pw)) in [(u, pu), (v, pv)].into_iter().enumerate() {
        if k == 1 && v == u {
            break;
        }
        let on = ends[k]
            .into_iter()
            .enumerate()
            .find(|(_, d)| d.sign == Sign::Zero);
        let Some((i, on)) = on else {
            continue;
        };
        // An end on both planes is an operand vertex at a node: recorded
        // as the endpoint posture records an end, and tagged, where this
        // face holds it ([`node_landing`]).
        if ends[k][1 - i].sign == Sign::Zero {
            use crate::contain::FaceContainment;
            let held = crate::held::Held::decided(pw, on.margin);
            // question-mark: not-a-search — each end's node landing and posture; both ends are
            // read.
            placed[k] = Some(
                match node_landing((&*y, x_is.other(), face), held, planes, band)? {
                    Landing::At(at, landed) => {
                        let tags = node_at(y, pw)?.0;
                        let partner = match at {
                            FaceContainment::OnVertex(vy) => {
                                super::push_vv(contacts, x_is, w, vy, landed);
                                Some(vy)
                            }
                            FaceContainment::OnEdge(ey) => {
                                let wy = super::split_other_at_point(
                                    y,
                                    x_is.other(),
                                    ey,
                                    (pw, None),
                                    crate::boolean::Cell::Vertex(w),
                                    band,
                                    tol,
                                    contacts,
                                )?;
                                super::push_vv(contacts, x_is, w, wy, landed);
                                Some(wy)
                            }
                            FaceContainment::In | FaceContainment::Out => {
                                super::push_vf(contacts, x_is, w, face, Some(on.margin));
                                None
                            }
                        };
                        contacts.tag(x_is, w, partner, tags);
                        Placement::Recorded
                    }
                    Landing::Out => Placement::Elsewhere,
                    Landing::Unplaced => Placement::Undecided,
                },
            );
            continue;
        }
        // question-mark: not-a-search — each end's node landing and posture; both ends are read.
        let (placement, _) =
            vertex_on_curved_face_at(x_is, y, w, pw, face, Some(on.margin), contacts, band, tol)?;
        placed[k] = Some(placement);
        contacts.planes.insert((x_is, w), i);
    }
    if placed.iter().all(Option::is_none) {
        return Ok(Some(CurvedEvent::None));
    }
    Placement::undeclared_no_interior(placed)
        .map(Some)
        .ok_or_else(frontier)
}

/// What an edge on one wall of an equal cylinder pair reads against the
/// pair's two bisector planes ([`plane_reads`]).
struct PlaneReads<T> {
    /// Each end's signed distance from each plane, decided: an end on
    /// either plane lies on the partner wall.
    ends: [[geom_core::Decided; 2]; 2],
    /// Each plane's crossings strictly inside the span.
    roots: [Vec<T>; 2],
    /// Each crossing of the first plane that is Zero apart from one of
    /// the second: one crossing, at a node, which the edge passes through.
    at_node: Vec<bool>,
    /// Each crossing of the second plane that is one with a crossing of
    /// the first.
    merged: Vec<bool>,
    /// The plane a conic lies in, by the plane's pose (`Lies`), which its
    /// reader decides on the partner wall.
    lies: Option<usize>,
}

/// **An edge on one wall of an equal cylinder pair, read against the
/// pair's two bisector planes** (module docs): its ends' distances from
/// each, its crossings of each by `cross` against the plane, which
/// crossings of the two are one, and the plane a conic lies in. `None`
/// where the carrier has no root lane against a plane (a spiric, a
/// spline), or where `refused` answers a refused window `None`.
///
/// `on_face` raises an end's plane distance in band, `refused` a window of
/// a plane's answer, and `axis` is an axis of the pair, the planes'
/// reference direction (no bisector plane holds an axis's normal, so the
/// two are never parallel: `|â₁·n̂| = |â₁ ∓ â₂|/2 < 1`).
///
/// # Errors
///
/// [`BooleanError::Escalated`]: two crossings whose distance is in band
/// (`VertexOnVertex`); `on_face`'s and `refused`'s;
/// [`BooleanError::ClassificationInvariant`] for a line whose ends
/// straddle a plane with no crossing strictly inside it.
#[allow(clippy::type_complexity)]
fn plane_reads<T: geom_brep::ScalarLanes>(
    (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    [pu, pv]: [Point3<T>; 2],
    (planes, axis): ([node::Bisector<T>; 2], Vec3<T>),
    (on_face, refused): (
        &dyn Fn(geom_core::Indeterminate) -> BooleanError,
        &dyn Fn(geom_brep::curve_face::CrossWhy) -> Option<BooleanError>,
    ),
    band: Band,
) -> Result<Option<PlaneReads<T>>, BooleanError> {
    use geom_brep::curve_face::{Crossings, OnSpan, Pose};
    let line = matches!(carrier, geom::Curve3::Line(_));
    if !line && carrier.conic().is_none() {
        return Ok(None);
    }
    let dist = |pw: Point3<T>, plane: node::Bisector<T>| plane_side(pw, plane, on_face, band);
    let ends = [
        [dist(pu, planes[0])?, dist(pu, planes[1])?],
        [dist(pv, planes[0])?, dist(pv, planes[1])?],
    ];
    let span = geom_brep::curve_pair::Span::new(carrier, (t0, t1));
    let mut roots: [Vec<T>; 2] = [Vec::new(), Vec::new()];
    let mut lies = None;
    for (i, (centre, normal)) in planes.into_iter().enumerate() {
        // The normal is the bisector's unit normal, held, and the seam
        // the wall axis less its part along it, square to the normal by
        // construction ([`geom_core::RigidMotion::squared_about_stated`]):
        // the axes meet at an angle, so the axis stands off each bisector
        // normal by `|â₁×n̂|`, `cos(θ/2)` or `sin(θ/2)`, and the reference
        // is no zero vector. Nothing is decided here.
        let plane = geom::Surface::Plane {
            frame: geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                centre,
                geom_core::UnitVec3::held(normal),
                axis - normal * axis.dot(normal),
            )),
        };
        let inside: Vec<T> = match geom_brep::curve_face::cross(&span, &plane, band) {
            Ok(Crossings {
                pose: Pose::Apart, ..
            }) => Vec::new(),
            // In the plane: a line's ends read `Zero` on it, and the
            // endpoint posture reads them; a conic's reader decides it on
            // the partner wall.
            Ok(Crossings {
                pose: Pose::Lies(_),
                ..
            }) => {
                if !line {
                    lies = Some(i);
                }
                Vec::new()
            }
            // A line's and a conic's plane crossings are closed forms: each
            // root is solved.
            Ok(Crossings { pose, meetings }) => {
                let solved = |place: &geom_brep::curve_face::Place<T>| {
                    place
                        .solved()
                        .map(|(t, _)| t)
                        .ok_or(BooleanError::ClassificationInvariant {
                            what: "the factored reading was handed a searched plane crossing",
                        })
                };
                let mut inside = Vec::with_capacity(meetings.len());
                for m in meetings {
                    match m.on_span {
                        OnSpan::Inside => inside.push(solved(&m.place)?),
                        // At an end by its chord: the endpoint posture
                        // reads it.
                        OnSpan::End(_) => {}
                        // An end's by a run on the bisector plane. This
                        // read holds each end to its own vertex's
                        // distance (`ends`), not to the run, so it reads
                        // the run's one root at its own place on the
                        // span, as with no run
                        // (`geom_brep::curve_face::own_place`).
                        OnSpan::Joined { several, .. } => {
                            use geom_brep::curve_face::{JoinedKind, OwnPlace, own_place};
                            use geom_brep::curve_pair::MeetFault;
                            let kind = JoinedKind::of(m.kind, Some(&pose));
                            let fault = match own_place(&span, &m.place, several, kind, band) {
                                OwnPlace::Inside(place) => {
                                    inside.push(solved(&place)?);
                                    continue;
                                }
                                OwnPlace::Past => continue,
                                // The plane is no face whose trim could
                                // set a window aside.
                                OwnPlace::Window(_, fault) => fault,
                                OwnPlace::Several => MeetFault::Unsupported {
                                    pose: "several roots joined to an edge's end by a run on a \
                                           bisector plane",
                                },
                            };
                            let why = geom_brep::curve_face::CrossWhy::Method {
                                door: geom_brep::curve_face::Door::PlaneCrossing,
                                fault,
                            };
                            match refused(why) {
                                Some(e) => return Err(e),
                                None => return Ok(None),
                            }
                        }
                    }
                }
                inside
            }
            // Every window refuses: the plane is no face whose trim could
            // set one aside.
            Err(refusal) => match refused(refusal.leading().why) {
                Some(e) => return Err(e),
                None => return Ok(None),
            },
        };
        roots[i] = if line {
            // **A line's ends decide its posture against the plane**, as on
            // the planar lane: a crossing strictly inside the span exactly
            // where they straddle it. An end the record puts on the plane
            // owns the meeting there, so a root just inside that end is the
            // end's, never a split beside it.
            let straddle = matches!(
                (ends[0][i].sign, ends[1][i].sign),
                (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive)
            );
            if !straddle {
                Vec::new()
            } else if inside.is_empty() {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a line whose ends straddle a bisector plane was answered with no \
                           crossing strictly inside it",
                });
            } else {
                inside
            }
        } else {
            inside
        };
    }
    let mut at_node = vec![false; roots[0].len()];
    let mut merged = vec![false; roots[1].len()];
    for (i, &t) in roots[0].iter().enumerate() {
        for (j, &s) in roots[1].iter().enumerate() {
            match decide(
                "bool_factored_crossings_apart",
                Margin::norm3(carrier.eval(t) - carrier.eval(s)),
                band,
            ) {
                Ok(Sign::Positive) => {}
                Ok(Sign::Zero | Sign::Negative) => {
                    at_node[i] = true;
                    merged[j] = true;
                }
                Err(diag) => {
                    return Err(BooleanError::Escalated {
                        decision: BooleanDecision::VertexOnVertex,
                        diag,
                    });
                }
            }
        }
    }
    Ok(Some(PlaneReads {
        ends,
        roots,
        at_node,
        merged,
        lies,
    }))
}

/// The decided distance of `p` from a bisector plane
/// ([`FACTORED_PLANE_SIDE`]); `on_face` raises one in band.
fn plane_side<T: Decide>(
    p: Point3<T>,
    (centre, normal): node::Bisector<T>,
    on_face: &dyn Fn(geom_core::Indeterminate) -> BooleanError,
    band: Band,
) -> Result<geom_core::Decided, BooleanError> {
    geom_core::k_stats::decide_reported(
        FACTORED_PLANE_SIDE,
        Margin::of((p - centre).dot(normal)),
        band,
    )
    .map_err(on_face)
}

/// What raises a plane distance in band: the end or vertex may lie on
/// the partner wall. `read` is what its reader reads of the declaration.
fn on_face(
    read: crate::boolean::DeclarationRead,
) -> impl Fn(geom_core::Indeterminate) -> BooleanError {
    move |diag| BooleanError::coincidence(Coincide::VertexOnCurvedFace, read, diag)
}

/// [`on_face`] for the node's landing, which reads no declaration.
fn landing_on_face(diag: geom_core::Indeterminate) -> BooleanError {
    on_face(crate::boolean::DeclarationRead::Moot)(diag)
}

/// How an edge of the partner wall stands to a node ([`passes`]).
enum Pass {
    /// It passes through the node strictly inside its span: two of its
    /// plane crossings are one, at the node.
    Through,
    /// An end of it stands at the node, on both planes.
    End,
    /// Neither.
    Clear,
}

/// **`edge` of the partner wall, read against the pair's planes at the
/// node `p`** ([`Pass`]); `None` where no planar lane reads it.
///
/// # Errors
///
/// [`plane_reads`]'s, among them `VertexOnVertex` for crossings in band
/// of each other; `VertexOnVertex` for a node crossing, or an end on
/// both planes, in band of `p`.
fn passes<T: geom_brep::ScalarLanes>(
    y: &Body<T>,
    edge: crate::entity::EdgeKey,
    p: Point3<T>,
    (planes, face_axis): ([node::Bisector<T>; 2], Vec3<T>),
    band: Band,
) -> Result<Option<Pass>, BooleanError> {
    let curve = super::certified(y.edge(edge).ok_or(BooleanError::ClassificationInvariant {
        what: "an edge a node lands on does not resolve",
    })?)?;
    let ((_, pu), (_, pv)) = super::edge_ends(y, edge)?;
    let carrier = curve.carrier();
    // A window of a plane's answer: a rung or a root in band refuses as the
    // planar lane reads one, reading no declaration; what the band cannot
    // part leaves the edge unread.
    let refused = |why| {
        super::plane_refusal(why, |diag| BooleanError::Escalated {
            decision: BooleanDecision::Coincidence(
                Coincide::EdgeOnCurvedFace,
                crate::boolean::DeclarationRead::Moot,
            ),
            diag,
        })
    };
    let Some(reads) = plane_reads(
        (carrier, curve.params()),
        [pu, pv],
        (planes, face_axis),
        (&landing_on_face, &refused),
        band,
    )?
    else {
        return Ok(None);
    };
    // An edge of the partner wall lying in a bisector plane (one of the
    // section's ellipses) is no plane crossing this read places.
    if reads.lies.is_some() {
        return Ok(None);
    }
    // The pair's two nodes stand a diameter apart: a point at a node is
    // at `p` or definitely at the other.
    let at_p =
        |q: Point3<T>| match decide("bool_factored_crossings_apart", Margin::norm3(q - p), band) {
            Ok(sign) => Ok(sign != Sign::Positive),
            Err(diag) => Err(BooleanError::Escalated {
                decision: BooleanDecision::VertexOnVertex,
                diag,
            }),
        };
    for (&t, &at) in reads.roots[0].iter().zip(&reads.at_node) {
        if at && at_p(carrier.eval(t))? {
            return Ok(Some(Pass::Through));
        }
    }
    for (end, q) in reads.ends.iter().zip([pu, pv]) {
        if end.iter().all(|d| d.sign == Sign::Zero) && at_p(q)? {
            return Ok(Some(Pass::End));
        }
    }
    Ok(Some(Pass::Clear))
}

/// **Where a point at a node, held on `face`'s carrier, lands in the
/// face**, the face a wall of the pair whose planes are `planes`.
///
/// Whether an edge of the face passes through the node is the edge's
/// own reading, the separation of its two plane crossings
/// ([`plane_reads`]), and never the containment door's distance from
/// it, which stands to that separation as `δ` to `2δ/sin θ`. So:
///
/// - where the door ([`landing_held`]) reads the point on an edge, an
///   edge that passes lands the point on it, and so does one no planar
///   lane reads; one whose crossings are definitely apart has the node to
///   one side, and the point lands by the door's interior walk
///   ([`crate::contain::interior_placement_on_carrier`]);
/// - where the door escalates, in band of the boundary, every edge of
///   the face is read: one that passes lands the point on it, one in
///   band escalates as its own sweep does, and with none the point lands
///   by the interior walk;
/// - where the door reads it on a vertex, the vertex stands at the node
///   where it lies on both planes.
///
/// # Errors
///
/// [`BooleanError::Escalated`]: `VertexOnVertex` for an edge whose
/// crossings stand in band of each other, `VertexOnCurvedFace` for a
/// vertex the door reads at the point whose plane distance is in band;
/// the door's refusals where no edge's reading answers them.
fn node_landing<T: Decide + crate::props::AtRestPolicy>(
    (y, y_is, face): (&Body<T>, Operand, FaceKey),
    held: crate::held::Held<T>,
    planes: [node::Bisector<T>; 2],
    band: Band,
) -> Result<Landing, BooleanError> {
    use crate::contain::{CurvedPlacement, FaceContainment};
    let p = held.point();
    let face_axis = wall_axis(y, face)?;
    let interior = || {
        let at = crate::contain::interior_placement_on_carrier(
            y,
            face,
            crate::held::Held::in_band(p),
            band,
        )
        .map_err(|e| super::esc(e, y_is, face))?;
        Ok(match at {
            CurvedPlacement::Trim(Some(FaceContainment::In)) => {
                Landing::At(FaceContainment::In, None)
            }
            CurvedPlacement::Trim(Some(FaceContainment::Out)) => Landing::Out,
            _ => Landing::Unplaced,
        })
    };
    match landing_held(y, face, held, band) {
        Ok(Landing::At(FaceContainment::OnEdge(edge), on)) => {
            match passes(y, edge, p, (planes, face_axis), band)? {
                Some(Pass::Clear) => interior(),
                Some(Pass::Through | Pass::End) | None => {
                    Ok(Landing::At(FaceContainment::OnEdge(edge), on))
                }
            }
        }
        Ok(Landing::At(FaceContainment::OnVertex(vertex), on)) => {
            let at = y.resolve_vertex_point(vertex, crate::live::Proven);
            for plane in planes {
                // Within the zero band of a point on the plane, it reads
                // on the plane or in band, never definitely off.
                if plane_side(at, plane, &landing_on_face, band)?.sign != Sign::Zero {
                    return Err(BooleanError::ClassificationInvariant {
                        what: "a vertex the door reads at a node lies definitely off a bisector \
                               plane",
                    });
                }
            }
            Ok(Landing::At(FaceContainment::OnVertex(vertex), on))
        }
        Err(BooleanError::Escalated {
            decision: decision @ BooleanDecision::Containment { .. },
            diag,
        }) => {
            let view = y.face(face).ok_or(BooleanError::ClassificationInvariant {
                what: "a face a node lands in does not resolve",
            })?;
            let mut edges = std::collections::BTreeSet::new();
            for he in view.cycles().flat_map(|(_, cycle)| cycle) {
                edges.extend(y.get_half_edge(he).map(|he| he.edge));
            }
            let mut unread = false;
            for edge in edges {
                // question-mark: not-a-search — the pass leaves at the first edge through the node,
                // but an edge in band there refuses the Boolean in its own sweep whichever is read
                // first: a premise of every later reading.
                match passes(y, edge, p, (planes, face_axis), band)? {
                    Some(Pass::Through) => {
                        return Ok(Landing::At(FaceContainment::OnEdge(edge), None));
                    }
                    Some(Pass::Clear) => {}
                    Some(Pass::End) | None => unread = true,
                }
            }
            // An edge no planar lane reads, or one ending at the node, may
            // be what the door stands in band of: its escalation is kept.
            if unread {
                return Err(BooleanError::Escalated { decision, diag });
            }
            interior()
        }
        other => other,
    }
}

/// The axis direction of `wall`, a cylinder face of `body`: a pair's
/// planes' reference direction, and the lever's datum.
///
/// # Errors
///
/// [`BooleanError::ClassificationInvariant`] for a face with no axis.
fn wall_axis<T: Decide>(body: &Body<T>, wall: FaceKey) -> Result<Vec3<T>, BooleanError> {
    Ok(body
        .proven_face(wall)
        .expect_described()
        .axis_line()
        .ok_or(BooleanError::ClassificationInvariant {
            what: "a wall of an equal cylinder pair has no axis",
        })?
        .dir
        .get())
}

/// **A conic of `x` that the bisector plane `(centre, n̂)`'s pose reads lying
/// in it, against the partner wall `face`** ([`factored_crossing`]; C5).
///
/// "In the plane" is decided on the partner, in metres
/// ([`FACTORED_IN_BISECTOR`]): the conic's farthest point from the plane,
/// `|d₀| + r` over its whole turn (`d₀` its centre's offset, `r` the
/// amplitude of its height along the normal, `|d₀| = r − belly` read
/// through the conic), times the plane's lever, the partner's distance per
/// metre off the plane, the other factor's `|â₁ ± â₂| = 2|â₁×n̂|`
/// (`2cos(θ/2)` on the `â₁ − â₂` plane, `2sin(θ/2)` on the `â₁ + â₂`
/// plane, `θ` the axes' angle). A point of the conic `h` off the plane
/// makes the plane's own factor `h · |â₁ ∓ â₂| = 2h|â₁·n̂|`; the other
/// factor is at most `ρ · |â₁ ± â₂| / |â₁·n̂|` (`ρ` the walls' radius),
/// its length along the conic's semi-axis `ρ / |â₁·n̂|` in the plane; and
/// the partner's residual over its gradient `2ρ`, the distance off it, is
/// at most `h · |â₁ ± â₂| = 2h|â₁×n̂|`, to first order. In the zero band
/// the conic lies on the partner wall, and is answered as the curved lane
/// answers an arc lying on a face's carrier ([`super::lying_on`]), its
/// parents decided distinct
/// from the face first ([`super::parents_distinct_from`]); its ends lie on
/// the plane by the span's verdict, and carry no margin of their own. In
/// the gap the edge's coincidence with the curved face escalates; past the
/// band the plane's pose and the partner disagree, and the frontier stands.
/// A node on the lying arc is the node pass's: an untagged node on an edge
/// refuses there ([`node`]).
///
/// # Errors
///
/// [`BooleanError::Escalated`] for the lever's reading in the gap; the
/// arc's own reading's; the frontier where the parents are not decided
/// distinct, the reading disagrees, or the lying arc has no reading.
#[allow(clippy::too_many_arguments)] // one parameter per named duty
fn lying_in_bisector<T: Decide + crate::props::AtRestPolicy>(
    (x, x_is, edge_key, edge, carrier): (&Body<T>, Operand, EdgeKey, &Edge, &geom::Curve3<T>),
    [(u, pu), (v, pv)]: [(VertexKey, Point3<T>); 2],
    (y, face): (&mut Body<T>, FaceKey),
    ((centre, normal), axis): (node::Bisector<T>, Vec3<T>),
    (read, frontier): (
        &dyn Fn(Coincide) -> crate::boolean::DeclarationRead,
        &impl Fn() -> BooleanError,
    ),
    contacts: &mut super::ContactAcc,
    band: Band,
    tol: geom_core::Tol,
) -> Result<CurvedEvent<T>, BooleanError> {
    let conic = carrier
        .conic()
        .ok_or(BooleanError::ClassificationInvariant {
            what: "a carrier lying in a bisector plane is not a conic",
        })?;
    let (cp, sp) = conic.along(normal);
    let r = (cp.powi(2) + sp.powi(2)).sqrt();
    let far = r + (r - conic.belly_along(centre, normal));
    let lever = axis.cross(normal).norm() * T::from_f64(2.0);
    match geom_core::k_stats::decide_reported(FACTORED_IN_BISECTOR, Margin::of(far * lever), band) {
        Ok(d) if d.sign == Sign::Zero => {}
        // Past the band: the plane's pose read the conic within its zero band
        // `ζ` of the plane, so `far · lever ≤ 2ζ`, definitely past the
        // escalation threshold `K·ζ` only at a run's `K < 2`
        // (`CAD_AMBIGUITY_K` admits any `K > 1`). There the plane and the
        // partner disagree, and the frontier stands. No row reaches it: the
        // suites run at the default `K`, and `K` is the run's, read once.
        Ok(_) => return Err(frontier()),
        Err(diag) => {
            return Err(BooleanError::Escalated {
                decision: BooleanDecision::Coincidence(
                    Coincide::EdgeOnCurvedFace,
                    read(Coincide::EdgeOnCurvedFace),
                ),
                diag,
            });
        }
    }
    if !super::parents_distinct_from(x, edge, y, face, band) {
        return Err(frontier());
    }
    let arc = super::ArcOnCarrier {
        x,
        x_is,
        edge_key,
        ends: [(u, pu, None), (v, pv, None)],
        face,
        side: Coincide::VertexOnCurvedFace,
        band,
        tol,
    };
    super::lying_on(&arc, y, contacts)?.ok_or_else(frontier)
}
