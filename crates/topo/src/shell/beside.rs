//! **The edges between two opened faces** (`crates/geom-brep/README.md`, O4
//! *Opened*): no wall stands along one, and it is gone from the opened body.
//!
//! The hollow reaches both faces there, so its own edge between them lies on
//! theirs, from where the inner side of one wall crosses it to where
//! another's does. The rim of the first of the two faces takes the outlines
//! as running along each other there ([`Stretch`]), which leaves one edge
//! between the second opened face and the hollow's face behind it. The
//! second's rim begins with that edge gone ([`super::outline::join`]).

use geom_core::{Band, Decide, Margin, Sign, mid_param};

use super::square::{Stretch, StretchEnd, StretchStop};
use super::{ShellError, ShellRead, decide, proven};
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};
use crate::moved_cells::{EdgeOrigin, MovedCells};

const PAST: &str = "it shares an edge with another open face, and the hollow behind them runs on \
                    past the end of that edge";

/// The faces on the two sides of `edge`.
fn sides<T: geom_core::Real>(body: &Body<T>, edge: EdgeKey) -> [FaceKey; 2] {
    let data = proven(&body.edges, edge, EntityId::Edge);
    [data.he_plus, data.he_minus].map(|he| body.face_of_linked(he))
}

/// The edges between two of `opened` that lie on different surfaces.
pub(super) fn edges<T: geom_core::Real>(body: &Body<T>, opened: &[FaceKey]) -> Vec<EdgeKey> {
    let surface = |face| proven(&body.faces, face, EntityId::Face).surface;
    let all = body.edges().map(|(edge, _)| edge);
    all.filter(|&edge| {
        let [a, b] = sides(body, edge);
        opened.contains(&a) && opened.contains(&b) && surface(a) != surface(b)
    })
    .collect()
}

/// The stretch of each of [`edges`] that the hollow's own edge there runs
/// along. An edge that the hollow does not come to has none.
///
/// # Errors
///
/// [`ShellError::OpenFaceRimNotExpressible`] where the hollow's edge runs on
/// past the operand's, and [`ShellError::Escalated`] where it is not decided
/// whether it ends there.
pub(super) fn stretches<T: Decide>(
    (operand, opened): (&Body<T>, &[FaceKey]),
    (hollow, cells): (&Body<T>, &MovedCells),
    band: Band,
) -> Result<Vec<Stretch<T>>, ShellError<T>> {
    let mut made = Vec::new();
    for edge in edges(operand, opened) {
        let [designated, _] = sides(operand, edge);
        let stored = operand
            .stored_curve(edge)
            .map_err(|error| ShellError::Rim {
                face: designated,
                error: error.from_driver(),
            })?;
        let (carrier, (t0, t1)) = (stored.carrier(), stored.params());
        let speed = geom::carrier_speed::speed_inf(carrier);
        let source = proven(&operand.edges, edge, EntityId::Edge);
        let corners = [source.he_plus, source.he_minus]
            .map(|he| proven(&operand.half_edges, he, EntityId::HalfEdge).start);
        let read = |length: T| {
            decide(
                ShellRead::OutlineCutOrder,
                Margin::metered(length, speed),
                band,
            )
            .map_err(|source| ShellError::Escalated {
                source: source.erased(),
            })
        };
        let place = |vertex: VertexKey| {
            let at = hollow.resolve_vertex_point(vertex, crate::live::Proven);
            let refused = || ShellError::OpenFaceRimNotExpressible {
                face: designated,
                what: PAST,
            };
            let t = carrier
                .param_near(at, mid_param(t0, t1))
                .ok_or_else(refused)?;
            let stop = match (read(t - t0)?, read(t1 - t)?) {
                (Sign::Zero, _) => StretchEnd::Corner(corners[0]),
                (_, Sign::Zero) => StretchEnd::Corner(corners[1]),
                (Sign::Positive, Sign::Positive) => StretchEnd::Along(t),
                _ => return Err(refused()),
            };
            Ok((t, StretchStop { vertex, at: stop }))
        };
        for (mouth, data) in hollow.edges() {
            if cells.edge(mouth) != EdgeOrigin::Edge(edge) {
                continue;
            }
            let ends = [data.he_plus, data.he_minus]
                .map(|he| proven(&hollow.half_edges, he, EntityId::HalfEdge).start);
            let (a, b) = (place(ends[0])?, place(ends[1])?);
            let ends = match read(b.0 - a.0)? {
                Sign::Positive => [a.1, b.1],
                Sign::Negative => [b.1, a.1],
                Sign::Zero => {
                    return Err(ShellError::OpenFaceRimNotExpressible {
                        face: designated,
                        what: PAST,
                    });
                }
            };
            made.push(Stretch {
                mouth,
                edge,
                ends,
                between_open: true,
            });
        }
    }
    Ok(made)
}

/// Puts first those of `rims` that are farthest from a kept face, each step
/// across an edge between two of them.
pub(super) fn inmost_first<T: Decide>(
    body: &Body<T>,
    rims: &mut Vec<Vec<FaceKey>>,
    opened: &[FaceKey],
) {
    let beside = |group: &[FaceKey]| -> Vec<FaceKey> {
        let faces = group.iter();
        faces
            .flat_map(|&face| super::face_neighbours(body, face))
            .collect()
    };
    let mut left = core::mem::take(rims);
    let mut reached: Vec<FaceKey> = Vec::new();
    while !left.is_empty() {
        let next = |group: &Vec<FaceKey>| {
            let mut near = beside(group).into_iter();
            near.any(|face| !opened.contains(&face) || reached.contains(&face))
        };
        let (near, far): (Vec<_>, Vec<_>) = left.into_iter().partition(next);
        if near.is_empty() {
            rims.splice(0..0, far);
            return;
        }
        reached.extend(near.iter().flatten());
        rims.splice(0..0, near);
        left = far;
    }
}

/// **What the rims made so far did along the edges between opened faces**, for
/// the rim of the next face beside one.
#[derive(Default)]
pub(super) struct Fused {
    /// Each operand's edge, with the one edge that is left of it and of the
    /// hollow's along their stretch.
    pub(super) edges: Vec<(EdgeKey, EdgeKey)>,
    /// Each vertex that became another, with that other.
    pub(super) vertices: Vec<(VertexKey, VertexKey)>,
    /// Each piece of an operand's edge, with that edge.
    pub(super) pieces: Vec<(EdgeKey, EdgeKey)>,
}

impl Fused {
    /// What `vertex` is now.
    pub(super) fn vertex(&self, mut vertex: VertexKey) -> VertexKey {
        while let Some(&(_, now)) = self.vertices.iter().find(|&&(was, _)| was == vertex) {
            vertex = now;
        }
        vertex
    }
}
