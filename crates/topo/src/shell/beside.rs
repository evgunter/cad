//! **The edges between two opened faces** (`crates/geom-brep/README.md`, O4
//! *Opened*): no wall stands along one, and it is gone from the opened body.
//!
//! The hollow reaches both faces there, so its own edge between them lies on
//! theirs, from where the inner side of one wall crosses it to where
//! another's does. The rim of the first of the two faces takes the outlines
//! as running along each other there ([`Stretch`]), which leaves one edge
//! between the second opened face and the hollow's face behind it. The
//! second's rim begins with that edge gone ([`super::outline::join`]).

use geom_core::{Band, Decide, Margin, Real, Sign, mid_param};

use super::{ShellError, ShellRead, decide, proven};
use crate::body::Body;
use crate::entity::{EdgeKey, EntityId, FaceKey, VertexKey};
use crate::moved_cells::{EdgeOrigin, MovedCells};
use crate::voids::VoidInserted;

const NONE_ALONG: &str = "it shares an edge with another open face, and the hollow behind them has \
                          an edge on the same line that does not run along it";
const PARTED: &str = "it shares an edge with another open face, and the seams of the hollow behind them \
                      part that edge otherwise";
/// Of two opened faces with an edge that goes all the way round between them.
pub(super) const ROUND: &str =
    "it shares an edge that goes all the way round with another open face";

/// **A stretch that the two outlines of an opened face share**, where the
/// hollow's edge runs along the operand's.
pub(super) struct Stretch<T: Real> {
    /// The hollow's edge.
    pub(super) mouth: EdgeKey,
    /// The operand's.
    pub(super) edge: EdgeKey,
    /// Its two ends, as the operand's edge runs.
    pub(super) ends: [StretchStop<T>; 2],
    /// Whether the hollow's edge runs as the operand's does.
    pub(super) alike: bool,
}

impl<T: Real> Stretch<T> {
    /// The same in the keys that the hollow has once `inserted`.
    pub(super) fn twin(&self, inserted: &VoidInserted) -> Self {
        let vertex = |key| {
            let twin = inserted.vertex(key);
            twin.unwrap_or_else(|| super::ungrafted(EntityId::Vertex(key)))
        };
        let mouth = inserted.edge(self.mouth);
        Self {
            mouth: mouth.unwrap_or_else(|| super::ungrafted(EntityId::Edge(self.mouth))),
            edge: self.edge,
            ends: self.ends.map(|stop| StretchStop {
                vertex: vertex(stop.vertex),
                ..stop
            }),
            alike: self.alike,
        }
    }
}

/// Where a [`Stretch`] ends.
#[derive(Clone, Copy)]
pub(super) struct StretchStop<T: Real> {
    /// The vertex of the hollow's edge at that end.
    pub(super) vertex: VertexKey,
    pub(super) at: StretchEnd<T>,
}

/// Where a [`Stretch`] ends.
#[derive(Clone, Copy)]
pub(super) enum StretchEnd<T: Real> {
    /// At the operand's vertex, where both edges end.
    Corner(VertexKey),
    /// Inside the operand's edge, at this parameter: a kept face goes down from
    /// the rest of it.
    Along(T),
    /// At the operand's vertex, which is inside the hollow's edge at this
    /// parameter: a kept face rises there, and its wall ends beside the rest.
    Past(VertexKey, T),
}

/// The faces on the two sides of `edge`.
pub(super) fn sides<T: Real>(body: &Body<T>, edge: EdgeKey) -> [FaceKey; 2] {
    let data = proven(&body.edges, edge, EntityId::Edge);
    [data.he_plus, data.he_minus].map(|he| body.face_of_linked(he))
}

/// The edges between two of `opened` that lie on different surfaces.
pub(super) fn edges<T: Real>(body: &Body<T>, opened: &[FaceKey]) -> Vec<EdgeKey> {
    let surface = |face| proven(&body.faces, face, EntityId::Face).surface;
    let all = body.edges().map(|(edge, _)| edge);
    all.filter(|&edge| {
        let [a, b] = sides(body, edge);
        opened.contains(&a) && opened.contains(&b) && surface(a) != surface(b)
    })
    .collect()
}

/// Where a vertex of the hollow's is on an edge of the operand's: at one of its
/// ends, inside it, or past one of them.
enum Stop {
    Corner(usize),
    Along,
    Past(usize),
}

/// The stretch of each of [`edges`] that the hollow's own edge there runs
/// along. An edge that the hollow does not come to has none, and stays.
///
/// # Errors
///
/// [`ShellError::OpenFaceRimNotExpressible`] where the edge is closed, where the
/// hollow's has no stretch of it, or where the hollow's is not of it alone, and
/// [`ShellError::Escalated`] where it is not decided which of the two ends
/// first.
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
        let refused = |what| ShellError::OpenFaceRimNotExpressible {
            face: designated,
            what,
        };
        let points = corners.map(|v| operand.resolve_vertex_point(v, crate::live::Proven));
        // Where `vertex` is on the edge, held to its ends.
        let place = |vertex: VertexKey| -> Result<(T, Stop), ShellError<T>> {
            let at = hollow.resolve_vertex_point(vertex, crate::live::Proven);
            let t = carrier.param_near(at, mid_param(t0, t1));
            let t = t.ok_or_else(|| refused(NONE_ALONG))?;
            Ok(match (read(t - t0)?, read(t1 - t)?) {
                (Sign::Zero, _) => (t0, Stop::Corner(0)),
                (_, Sign::Zero) => (t1, Stop::Corner(1)),
                (Sign::Negative, _) => (t0, Stop::Past(0)),
                (_, Sign::Negative) => (t1, Stop::Past(1)),
                (Sign::Positive, Sign::Positive) => (t, Stop::Along),
            })
        };
        for (mouth, data) in hollow.edges() {
            match cells.edge(mouth) {
                EdgeOrigin::Edge(of) if of == edge => {}
                origin if origin.edges().contains(&edge) => return Err(refused(PARTED)),
                _ => continue,
            }
            if corners[0] == corners[1] {
                return Err(refused(ROUND));
            }
            let own = hollow
                .stored_curve(mouth)
                .map_err(|error| ShellError::Rim {
                    face: designated,
                    error: error.from_driver(),
                })?;
            let ends = [data.he_plus, data.he_minus]
                .map(|he| proven(&hollow.half_edges, he, EntityId::HalfEdge).start);
            let stop = |vertex: VertexKey| -> Result<(T, StretchStop<T>), ShellError<T>> {
                let (t, stop) = place(vertex)?;
                let at = match stop {
                    Stop::Corner(end) => StretchEnd::Corner(corners[end]),
                    Stop::Along => StretchEnd::Along(t),
                    Stop::Past(end) => {
                        let (a, b) = own.params();
                        let cut = own.carrier().param_near(points[end], mid_param(a, b));
                        StretchEnd::Past(corners[end], cut.ok_or_else(|| refused(NONE_ALONG))?)
                    }
                };
                Ok((t, StretchStop { vertex, at }))
            };
            let (a, b) = (stop(ends[0])?, stop(ends[1])?);
            let alike = match read(b.0 - a.0)? {
                Sign::Positive => true,
                Sign::Negative => false,
                Sign::Zero => return Err(refused(NONE_ALONG)),
            };
            made.push(Stretch {
                mouth,
                edge,
                ends: if alike { [a.1, b.1] } else { [b.1, a.1] },
                alike,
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
    /// The one edge that is left of the operand's `edge`, once the first of the
    /// two faces beside it is opened.
    pub(super) fn left(&self, edge: EdgeKey) -> Option<EdgeKey> {
        let mut edges = self.edges.iter();
        edges.find(|row| row.0 == edge).map(|row| row.1)
    }

    /// What `vertex` is now.
    pub(super) fn vertex(&self, mut vertex: VertexKey) -> VertexKey {
        while let Some(&(_, now)) = self.vertices.iter().find(|&&(was, _)| was == vertex) {
            vertex = now;
        }
        vertex
    }
}
