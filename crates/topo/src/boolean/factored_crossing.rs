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
//! first-order root of a line or a conic against a plane, the planar
//! lanes' own (`geom_brep::curve_face::plane_crossing`), landing on the ellipse
//! that plane carries. Near a node, where the walls are tangent, the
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
use crate::entity::{Edge, FaceKey, VertexKey};
use crate::validate::decide;
use geom_brep::curve_face::plane_crossing::{ConicPlaneMeet, ConicRootFault, PlaneCrossingLane};

/// The predicate an end's distance from a bisector plane is decided on:
/// whether the end lies on the partner wall, read through the planes.
pub(in crate::boolean) const FACTORED_PLANE_SIDE: &str = "bool_factored_plane_side";

/// **The crossing of `face`, a wall of an equal cylinder pair with
/// meeting axes, by an edge of `x` lying on the pair's other wall**,
/// read through the two bisector planes (module docs). `Ok(None)` leaves
/// the pair to the quadric's route: no such pair, a conic lying in or in
/// band of a bisector plane (on a branch of the section), or a carrier no
/// planar lane takes.
///
/// Otherwise the answer takes the quadric route's arms. Of the crossings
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
/// (`VertexOnVertex`), or a planar lane's root in band; an end's plane
/// distance in band (`VertexOnCurvedFace`); a landing the containment
/// door escalates; the typed frontier where a landing or an end has no
/// verdict; [`node::node_at`]'s desyncs.
#[allow(clippy::too_many_arguments)]
pub(super) fn factored_crossing<T: Decide + crate::props::AtRestPolicy>(
    (x, x_is): (&Body<T>, Operand),
    (edge, carrier, (t0, t1)): (&Edge, &geom::Curve3<T>, (T, T)),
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
    let on_face = |diag| {
        let which = Coincide::VertexOnCurvedFace;
        BooleanError::coincidence(which, read(which), diag)
    };
    let Some(PlaneReads {
        ends,
        roots,
        at_node,
        merged,
    }) = plane_reads(
        (carrier, (t0, t1)),
        [pu, pv],
        planes,
        (&on_face, &|which| read(which)),
        band,
    )?
    else {
        return Ok(None);
    };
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
            Some(_) => node_landing((&*y, x_is.other(), face), held, planes, band)?,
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
}

impl<T> PlaneReads<T> {
    /// Whether the edge passes through a node of the section: two of its
    /// crossings are one, or an end stands on both planes.
    fn through_a_node(&self) -> bool {
        self.at_node.iter().any(|&at| at)
            || self
                .ends
                .iter()
                .any(|end| end.iter().all(|d| d.sign == Sign::Zero))
    }
}

/// **An edge on one wall of an equal cylinder pair, read against the
/// pair's two bisector planes** (module docs): its ends' distances from
/// each, its crossings of each, and which crossings of the two are one.
/// `None` where no planar lane reads the carrier against a plane: a
/// conic lying in or in band of one, or a carrier no lane takes.
///
/// `on_face` raises an end's plane distance in band, and `read` is what
/// a conic root's refusal reads of the declaration.
///
/// # Errors
///
/// [`BooleanError::Escalated`]: two crossings whose distance is in band
/// (`VertexOnVertex`), or a planar lane's root in band; `on_face`'s.
#[allow(clippy::type_complexity)]
fn plane_reads<T: Decide>(
    (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    [pu, pv]: [Point3<T>; 2],
    planes: [node::Bisector<T>; 2],
    (on_face, read): (
        &dyn Fn(geom_core::Indeterminate) -> BooleanError,
        &dyn Fn(Coincide) -> crate::boolean::DeclarationRead,
    ),
    band: Band,
) -> Result<Option<PlaneReads<T>>, BooleanError> {
    let dist = |pw: Point3<T>, (centre, normal): node::Bisector<T>| {
        geom_core::k_stats::decide_reported(
            FACTORED_PLANE_SIDE,
            Margin::of((pw - centre).dot(normal)),
            band,
        )
        .map_err(on_face)
    };
    let ends = [
        [dist(pu, planes[0])?, dist(pu, planes[1])?],
        [dist(pv, planes[0])?, dist(pv, planes[1])?],
    ];
    let mut roots: [Vec<T>; 2] = [Vec::new(), Vec::new()];
    for (i, (centre, normal)) in planes.into_iter().enumerate() {
        match geom_brep::curve_face::plane_crossing::plane_crossing_lane(
            carrier, t0, t1, centre, normal, band,
        ) {
            // Affine along a line: one root, strictly inside exactly
            // where the ends straddle the plane.
            PlaneCrossingLane::Line => {
                if matches!(
                    (ends[0][i].sign, ends[1][i].sign),
                    (Sign::Positive, Sign::Negative) | (Sign::Negative, Sign::Positive)
                ) {
                    // Read off the carrier, not interpolated between the
                    // ends: the ends' two distances share their rounding,
                    // which an enclosure would count twice.
                    let Some(geom::Line { origin, dir }) = carrier.as_line() else {
                        return Ok(None);
                    };
                    roots[i]
                        .push(geom::plane_offset(origin, normal, centre) / dir.get().dot(normal));
                }
            }
            PlaneCrossingLane::Conic(ConicPlaneMeet::Miss) => {}
            // In the plane, or parallel to it at an offset the pose cannot
            // call: no factored crossing.
            PlaneCrossingLane::Conic(
                ConicPlaneMeet::InPlane
                | ConicPlaneMeet::Roots(Err(ConicRootFault::PlaneParallel(_))),
            ) => return Ok(None),
            PlaneCrossingLane::Conic(ConicPlaneMeet::Roots(Ok(ts))) => roots[i] = ts,
            PlaneCrossingLane::Conic(ConicPlaneMeet::Roots(Err(fault))) => {
                return Err(BooleanError::Escalated {
                    decision: BooleanDecision::of_conic_root(
                        fault,
                        read(Coincide::EdgeOnCurvedFace),
                    ),
                    diag: fault.diag(),
                });
            }
            PlaneCrossingLane::Unlaned => return Ok(None),
        }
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
    }))
}

/// **Where a point at a node, held on `face`'s carrier, lands in the
/// face**, the face a wall of the pair whose planes are `planes`.
///
/// The containment door places it ([`landing_held`]). Where the door
/// reads it on an edge of the face, whether that edge passes through the
/// node is the edge's own reading, the separation of its two plane
/// crossings ([`plane_reads`]), and never the door's distance from it,
/// which stands to that separation as `δ` to `2δ/sin θ`: an edge that
/// passes lands the point on it; one whose crossings are definitely
/// apart has the node to one side, and the point lands by the door's
/// interior walk ([`crate::contain::interior_placement_on_carrier`]). An
/// edge no planar lane reads keeps the door's landing. Where the door
/// reads it on a vertex, the vertex stands at the node where it lies on
/// both planes.
///
/// # Errors
///
/// [`BooleanError::Escalated`]: `VertexOnVertex` for an edge whose
/// crossings stand in band of each other, `VertexOnCurvedFace` for a
/// vertex the door reads at the point whose plane distance is in band;
/// the door's refusals.
fn node_landing<T: Decide + crate::props::AtRestPolicy>(
    (y, y_is, face): (&Body<T>, Operand, FaceKey),
    held: crate::held::Held<T>,
    planes: [node::Bisector<T>; 2],
    band: Band,
) -> Result<Landing, BooleanError> {
    let on_face = |diag| {
        BooleanError::coincidence(
            Coincide::VertexOnCurvedFace,
            crate::boolean::DeclarationRead::Moot,
            diag,
        )
    };
    let moot = |_| crate::boolean::DeclarationRead::Moot;
    let p = held.point();
    match landing_held(y, face, held, band)? {
        Landing::At(crate::contain::FaceContainment::OnEdge(edge), on) => {
            let curve = super::certified(y.edge(edge).ok_or(
                BooleanError::ClassificationInvariant {
                    what: "an edge a node lands on does not resolve",
                },
            )?)?;
            let ((_, pu), (_, pv)) = super::edge_ends(y, edge)?;
            let reads = plane_reads(
                (curve.carrier(), curve.params()),
                [pu, pv],
                planes,
                (&on_face, &moot),
                band,
            )?;
            if reads.is_none_or(|reads| reads.through_a_node()) {
                return Ok(Landing::At(
                    crate::contain::FaceContainment::OnEdge(edge),
                    on,
                ));
            }
            let at = crate::contain::interior_placement_on_carrier(
                y,
                face,
                crate::held::Held::in_band(p),
                band,
            )
            .map_err(|e| super::esc(e, y_is, face))?;
            Ok(match at {
                crate::contain::CurvedPlacement::Trim(Some(
                    crate::contain::FaceContainment::In,
                )) => Landing::At(crate::contain::FaceContainment::In, None),
                crate::contain::CurvedPlacement::Trim(Some(
                    crate::contain::FaceContainment::Out,
                )) => Landing::Out,
                _ => Landing::Unplaced,
            })
        }
        Landing::At(crate::contain::FaceContainment::OnVertex(vertex), on) => {
            let at = y.resolve_vertex_point(vertex, crate::live::Proven);
            for (centre, normal) in planes {
                let d = geom_core::k_stats::decide_reported(
                    FACTORED_PLANE_SIDE,
                    Margin::of((at - centre).dot(normal)),
                    band,
                )
                .map_err(on_face)?;
                // Within the zero band of a point on the plane, it reads
                // on the plane or in band, never definitely off.
                if d.sign != Sign::Zero {
                    return Err(BooleanError::ClassificationInvariant {
                        what: "a vertex the door reads at a node lies definitely off a bisector \
                               plane",
                    });
                }
            }
            Ok(Landing::At(
                crate::contain::FaceContainment::OnVertex(vertex),
                on,
            ))
        }
        other => Ok(other),
    }
}
