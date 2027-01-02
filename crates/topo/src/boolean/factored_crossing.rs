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
//! offset from the plane times the plane's lever, `2|â₁×n̂|` for round
//! walls (`FactoredCrossingRead::InBisector`), and answered as the curved
//! lane's lying-on. Where the read cannot decide it refuses typed and never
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
//!
//! **With an elliptic wall among the two** the residual factors alike, by two
//! planes that bisect nothing (`geom_brep::CylinderCylinderPose::node_planes`):
//! the walls then are of one width along the axes' common perpendicular. A
//! plane may be square to an axis, so its lever and its reference direction
//! are the value's own ([`geom_brep::NodePlane`]), and never read off the axis
//! here.

use geom_core::{Band, Decide, Margin, Point3, Sign};

use super::{CurvedEvent, Landing, Placement, edge_face_read, landing, vertex_on_curved_face_at};
use crate::body::Body;
use crate::boolean::refusal_routes::AskedReading;
use crate::boolean::{BooleanDecision, BooleanError, Coincide, Operand, node};
use crate::entity::{Edge, EdgeKey, FaceKey, VertexKey};
use crate::validate::decide;

geom_core::decisions! {
    /// What a crossing read through bisector planes is decided on.
    pub enum FactoredCrossingRead {
        /// A conic lies in the bisector plane.
        InBisector,
        /// An end is on the partner wall, read through the planes.
        PlaneSide,
        /// An end on the bisector plane is on the partner wall.
        EndOnPartner,
    }
}

impl crate::boolean::refusal_routes::CoincidenceQuestion for FactoredCrossingRead {
    fn coincidence(self) -> Coincide {
        match self {
            Self::InBisector => Coincide::EdgeOnCurvedFace,
            // A plane distance in band: the end or vertex may lie on the
            // partner wall.
            Self::PlaneSide | Self::EndOnPartner => Coincide::VertexOnCurvedFace,
        }
    }
}

geom_core::decisions! {
    /// Whether two crossings read through the bisector planes are one.
    pub enum CrossingsApartRead {
        /// Two crossings, or a crossing and the node, stand apart.
        CrossingsApart,
    }
}

impl crate::boolean::refusal_routes::OneQuestion for CrossingsApartRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::CrossingsApart => BooleanDecision::VertexOnVertex,
        }
    }
}

/// **The crossing of `face`, a wall of an equal cylinder pair with
/// meeting axes, by an edge of `x` lying on the pair's other wall**,
/// read through the two bisector planes (module docs). `Ok(None)` is no
/// such pair: the face and the edge's walls are not an equal cylinder
/// pair with meeting axes.
///
/// A conic lying in a bisector plane, decided on the partner wall in
/// metres (`FactoredCrossingRead::InBisector`: its farthest point from the plane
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
    let end_read = Some(read(Coincide::VertexOnCurvedFace));
    // A window of a plane's answer, as the planar lane reads one
    // ([`super::plane_refused`]): a rung in band is the edge's coincidence
    // with the curved face, a root the placement cannot place or order its
    // crossing decision, and what the band cannot part the frontier.
    let refused = |why| {
        Some(
            super::plane_refused::<T>(
                why,
                super::EdgeEnds::of(x_is, (face, super::VertexFaceRead::Curved), [u, v]),
                |margin| AskedReading::of_node_plane_pose(margin, read(Coincide::EdgeOnCurvedFace)),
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
        (planes, x_is),
        (end_read, &refused),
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
            (planes[i], [Some(wall), other_wall]),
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
        // for it, on both walls to within the band. The value lists the nodes
        // in the region of the two faces, and the walls may have one past it:
        // a crossing there is off the partner face, and asks for no node.
        let (p, node) = match plane {
            Some(_) => (carrier.eval(t), None),
            None => {
                let p = carrier.eval(t);
                // question-mark: not-a-search — a landing that is not decided off the face is asked
                // again at the node's own point, which answers or refuses for it.
                if matches!(landing(y, face, p, band), Ok(Landing::Out)) {
                    continue;
                }
                let (tags, p) = node_at(y, p)?;
                (p, Some(tags))
            }
        };
        let landed = match node {
            // question-mark: not-a-search — both parameters' landings are needed, a crossing's at a
            // node or off one.
            Some(_) => node_landing((&*y, x_is.other(), face), wall, p, planes, band)?,
            // question-mark: not-a-search — both parameters' landings are needed, a crossing's at a
            // node or off one.
            None => landing(y, face, p, band)?,
        };
        match landed {
            Landing::At(at, on) => {
                // At a node the two walls share their tangent plane, which
                // the edge lies in: it touches the partner there, and
                // passes through it anywhere else.
                let by = match node {
                    Some(_) => super::MintedBy::Touch,
                    None => super::MintedBy::Crossing,
                };
                return Ok(Some(CurvedEvent::Pierce {
                    t,
                    p,
                    at: super::StandsOn::landed(at, on, by)?,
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
        let Some((i, _)) = on else {
            continue;
        };
        // The end on the partner wall: its distance from the plane times
        // the plane's lever, the partner's distance per metre off the plane,
        // as a conic lying in it is read. Round walls' lever is at most 2, so
        // an end on the plane is on the partner or in its gap; an elliptic
        // wall's is past it by up to the ratio of the semi-axes, and an end
        // that reads definitely off the partner there has no reading here.
        let on = {
            let plane = planes[i];
            geom_core::k_stats::decide_reported(
                FactoredCrossingRead::EndOnPartner,
                Margin::of((pw - plane.origin).dot(plane.normal) * plane.lever[x_is.index()]),
                band,
            )
            .map_err(|undecided| BooleanError::with_read(undecided, end_read))?
        };
        if on.sign != Sign::Zero {
            return Err(frontier());
        }
        // An end on both planes is an operand vertex at a node: recorded
        // as the endpoint posture records an end, and tagged, where this
        // face holds it ([`node_landing`]).
        if ends[k][1 - i].sign == Sign::Zero {
            use crate::contain::FaceContainment;
            // question-mark: not-a-search — each end's node landing and posture; both ends are
            // read.
            placed[k] = Some(
                match node_landing((&*y, x_is.other(), face), wall, pw, planes, band)? {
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
                                    (pw, None, landed.and_then(|on| on.near)),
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
        // The margin decided the end's levered distance from the plane, not
        // its offset from the wall.
        let held = crate::held::Held::settled_by(pw, on.margin);
        // question-mark: not-a-search — each end's node landing and posture; both ends are read.
        let (placement, _) = vertex_on_curved_face_at(x_is, y, w, held, face, contacts, band, tol)?;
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
/// `read` is what the caller read of the declaration, for an end's plane
/// distance in band; `refused` raises a window of a plane's answer; and
/// `lies_on` is the operand whose wall the edge lies on, by which each plane
/// has its reference direction, never its normal's (`NodePlane::along`).
///
/// # Errors
///
/// [`BooleanError::Escalated`]: two crossings whose distance is in band
/// (`VertexOnVertex`); an end's plane distance in band; `refused`'s,
/// among them an end's meeting and its vertex's distance disagreeing
/// ([`geom_brep::curve_face::ends_agree`]);
/// [`BooleanError::ClassificationInvariant`] for a line whose ends
/// straddle a plane exactly where its reading has no crossing strictly
/// inside it.
#[allow(clippy::type_complexity)]
fn plane_reads<T: geom_brep::ScalarLanes>(
    (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    [pu, pv]: [Point3<T>; 2],
    (planes, lies_on): ([node::Bisector<T>; 2], Operand),
    (read, refused): (
        Option<crate::boolean::DeclarationRead>,
        &dyn Fn(geom_brep::curve_face::CrossWhy) -> Option<BooleanError>,
    ),
    band: Band,
) -> Result<Option<PlaneReads<T>>, BooleanError> {
    use geom_brep::curve_face::{Crossings, OnSpan, Pose};
    let line = matches!(carrier, geom::Curve3::Line(_));
    if !line && carrier.conic().is_none() {
        return Ok(None);
    }
    let dist = |pw: Point3<T>, plane: node::Bisector<T>| plane_side(pw, plane, read, band);
    let ends = [
        [dist(pu, planes[0])?, dist(pu, planes[1])?],
        [dist(pv, planes[0])?, dist(pv, planes[1])?],
    ];
    let span = geom_brep::curve_pair::Span::new(carrier, (t0, t1));
    let mut roots: [Vec<T>; 2] = [Vec::new(), Vec::new()];
    let mut lies = None;
    for (i, at) in planes.into_iter().enumerate() {
        let along = at.along[lies_on.index()];
        // The normal is the plane's unit normal, held, and the seam the
        // direction the value gives with it less its part along it, square to
        // the normal by construction
        // ([`geom_core::RigidMotion::squared_about_stated`]).
        // It is no zero vector: round walls' axis stands off each bisector
        // normal by `|â₁×n̂|`, `cos(θ/2)` or `sin(θ/2)`, as the axes meet at
        // an angle, and the way to a node lies in the plane. Nothing is
        // decided here.
        let plane = geom::Surface::Plane {
            frame: geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
                at.origin,
                geom_core::UnitVec3::along(at.normal),
                along - at.normal * along.dot(at.normal),
            )),
        };
        let answer = geom_brep::curve_face::cross(&span, &plane, band);
        // What an end owns is `cross`'s answer, and whether its vertex is
        // off the plane is `ends`' reading: a meeting at an end stands on
        // a vertex not decided off, or the read refuses.
        let vertex_off = |end: usize| ends[end][i].sign != Sign::Zero;
        if let Err(why) = geom_brep::curve_face::ends_agree(
            &span,
            &plane,
            &answer,
            ([vertex_off(0), vertex_off(1)], false),
            band,
        ) {
            return match refused(why) {
                Some(e) => Err(e),
                None => Ok(None),
            };
        }
        roots[i] = match answer {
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
            // root is solved. A meeting at an end, by its chord or by its
            // run, is that end's, and the endpoint posture reads it.
            Ok(Crossings { meetings, .. }) => meetings
                .iter()
                .filter(|m| matches!(m.on_span, OnSpan::Inside))
                .map(|m| {
                    m.place
                        .solved()
                        .map(|(t, _)| t)
                        .ok_or(BooleanError::ClassificationInvariant {
                            what: "the factored reading was handed a searched plane crossing",
                        })
                })
                .collect::<Result<_, _>>()?,
            // Every window refuses: the plane is no face whose trim could
            // set one aside.
            Err(refusal) => match refused(refusal.leading().why) {
                Some(e) => return Err(e),
                None => return Ok(None),
            },
        };
        // A line's offset is affine: it crosses the plane strictly inside
        // the span exactly where its ends straddle it.
        if line {
            let straddle = matches!(
                (ends[0][i].sign, ends[1][i].sign),
                (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive)
            );
            if straddle == roots[i].is_empty() {
                return Err(BooleanError::ClassificationInvariant {
                    what: "a line's ends straddle a bisector plane exactly where its crossing \
                           reading has no crossing strictly inside it",
                });
            }
        }
    }
    let mut at_node = vec![false; roots[0].len()];
    let mut merged = vec![false; roots[1].len()];
    for (i, &t) in roots[0].iter().enumerate() {
        for (j, &s) in roots[1].iter().enumerate() {
            match decide(
                CrossingsApartRead::CrossingsApart,
                Margin::norm3(carrier.eval(t) - carrier.eval(s)),
                band,
            )? {
                Sign::Positive => {}
                Sign::Zero | Sign::Negative => {
                    at_node[i] = true;
                    merged[j] = true;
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
/// (`FactoredCrossingRead::PlaneSide`); one in band raises with `read`, what
/// the caller read of the declaration.
fn plane_side<T: Decide>(
    p: Point3<T>,
    plane: node::Bisector<T>,
    read: Option<crate::boolean::DeclarationRead>,
    band: Band,
) -> Result<geom_core::Decided, BooleanError> {
    geom_core::k_stats::decide_reported(
        FactoredCrossingRead::PlaneSide,
        Margin::of((p - plane.origin).dot(plane.normal)),
        band,
    )
    .map_err(|undecided| BooleanError::with_read(undecided, read))
}

/// How an edge of the partner wall stands to a node ([`passes`]).
pub(super) enum Pass {
    /// It passes through the node strictly inside its span: two of its
    /// plane crossings are one, at the node.
    Through,
    /// An end of it stands at the node, on both planes.
    End,
    /// Neither.
    Clear,
}

/// **`edge` of the partner wall, read against the pair's planes at the
/// node `p`** ([`Pass`]); `None` where no planar lane reads it. `wall` is
/// the pair's other wall, which an end of the edge on a plane lies on.
///
/// # Errors
///
/// [`plane_reads`]'s, among them `VertexOnVertex` for crossings in band
/// of each other; `VertexOnVertex` for a node crossing, or an end on
/// both planes, in band of `p`.
pub(super) fn passes<T: geom_brep::ScalarLanes>(
    (y, y_is, wall): (&Body<T>, Operand, FaceKey),
    edge: crate::entity::EdgeKey,
    p: Point3<T>,
    planes: [node::Bisector<T>; 2],
    band: Band,
) -> Result<Option<Pass>, BooleanError> {
    let curve = super::certified(y.edge(edge).ok_or(BooleanError::ClassificationInvariant {
        what: "an edge a node lands on does not resolve",
    })?)?;
    let ((u, pu), (v, pv)) = super::edge_ends(y, edge)?;
    let carrier = curve.carrier();
    // A window of a plane's answer: a rung or a root in band refuses as the
    // planar lane reads one, reading no declaration; what the band cannot
    // part leaves the edge unread.
    let refused = |why| {
        let named = super::EdgeEnds::of(y_is, (wall, super::VertexFaceRead::Curved), [u, v]);
        super::plane_refusal(why, named, |margin| {
            AskedReading::of_node_plane_pose(margin, crate::boolean::DeclarationRead::Moot)
        })
    };
    let Some(reads) = plane_reads(
        (carrier, curve.params()),
        [pu, pv],
        (planes, y_is),
        // The node's landing takes no declaration.
        (None, &refused),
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
    let at_p = |q: Point3<T>| match decide(
        CrossingsApartRead::CrossingsApart,
        Margin::norm3(q - p),
        band,
    ) {
        Ok(sign) => Ok::<_, BooleanError>(sign != Sign::Positive),
        Err(undecided) => Err(undecided.into()),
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

/// **Where a point `p` at a node lands in `face`**, a wall of the pair
/// whose planes are `planes`, `wall` the pair's other: within the band of
/// the wall by those planes' reading.
///
/// Whether an edge of the face passes through the node is the edge's
/// own reading, the separation of its two plane crossings
/// ([`plane_reads`]), and never the containment door's distance from
/// it, which stands to that separation as `δ` to `2δ/sin θ`. So:
///
/// - where the door ([`landing`]) reads the point on an edge, an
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
    wall: FaceKey,
    p: Point3<T>,
    planes: [node::Bisector<T>; 2],
    band: Band,
) -> Result<Landing, BooleanError> {
    use crate::contain::{CurvedPlacement, FaceContainment};
    let interior = || {
        let at = crate::contain::interior_placement_on_carrier(
            y,
            face,
            crate::held::Held::settled(p),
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
    match landing(y, face, p, band) {
        Ok(Landing::At(FaceContainment::OnEdge(edge), on)) => {
            match passes((y, y_is, wall), edge, p, planes, band)? {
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
                if plane_side(at, plane, None, band)?.sign != Sign::Zero {
                    return Err(BooleanError::ClassificationInvariant {
                        what: "a vertex the door reads at a node lies definitely off a bisector \
                               plane",
                    });
                }
            }
            Ok(Landing::At(FaceContainment::OnVertex(vertex), on))
        }
        Err(in_band)
            if matches!(
                in_band.escalated(),
                Some((BooleanDecision::Containment { .. }, _))
            ) =>
        {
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
                match passes((y, y_is, wall), edge, p, planes, band)? {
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
                return Err(in_band);
            }
            interior()
        }
        other => other,
    }
}

/// **A conic of `x` that the bisector plane `(centre, n̂)`'s pose reads lying
/// in it, against the partner wall `face`** ([`factored_crossing`]; C5).
///
/// "In the plane" is decided on the partner, in metres
/// (`FactoredCrossingRead::InBisector`): the conic's farthest point from the plane,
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
/// at most `h · |â₁ ± â₂| = 2h|â₁×n̂|`, to first order. With an elliptic wall
/// the lever is the value's own bound (`geom_brep::NodePlane::lever`). In the
/// zero band the conic lies on the partner wall, and is answered as the curved
/// lane answers an arc lying on a face's carrier ([`super::lying_on`]), its
/// parents decided distinct from the face first
/// ([`super::parents_distinct_from`]; `walls` are the edge's faces that the
/// pair was read on); its ends lie on the plane by the span's verdict, and
/// carry no margin of their own. In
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
    (plane, walls): (node::Bisector<T>, [Option<FaceKey>; 2]),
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
    let (cp, sp) = conic.along(plane.normal);
    let r = (cp.powi(2) + sp.powi(2)).sqrt();
    let far = r + (r - conic.belly_along(plane.origin, plane.normal));
    let lever = plane.lever[x_is.index()];
    match geom_core::k_stats::decide_reported(
        FactoredCrossingRead::InBisector,
        Margin::of(far * lever),
        band,
    ) {
        Ok(d) if d.sign == Sign::Zero => {}
        // Past the band: the plane's pose read the conic within its zero band
        // `ζ` of the plane, so `far · lever ≤ 2ζ`, definitely past the
        // escalation threshold `K·ζ` only at `K < 2`, which no run admits.
        // There the plane and the partner would disagree, and the frontier
        // stands.
        Ok(_) => return Err(frontier()),
        Err(undecided) => {
            return Err(BooleanError::with_read(
                undecided,
                Some(read(Coincide::EdgeOnCurvedFace)),
            ));
        }
    }
    // The ladder has no description of an elliptic wall. The pair's own walls
    // are two surfaces by the pose that gave the plane, and a plane is no wall.
    let known = |parent| {
        walls.contains(&Some(parent))
            || matches!(
                x.proven_face(parent).expect_described(),
                geom::Surface::Plane { .. }
            )
    };
    if !super::parents_distinct_from(x, edge, y, face, &known, band) {
        return Err(frontier());
    }
    let arc = super::ArcOnCarrier {
        x,
        x_is,
        edge_key,
        ends: super::ends_of_a_lying_curve([(u, pu), (v, pv)]),
        face,
        side: super::VertexFaceRead::Curved,
        band,
        tol,
    };
    super::lying_on(&arc, y, contacts)?.ok_or_else(frontier)
}
