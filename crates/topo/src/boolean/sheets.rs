//! **The sheets of edges that lie on one run are paired as the material
//! decides** (`crates/topo/README.md`, tier 3: where more than two sheets meet
//! along a line, the material says what the edges are).
//!
//! The zip joins what the join paired: each operand's own sheets, or one
//! operand's with the other's along a seam. Where an edge of the one lies
//! along an edge of the other, four sheets or more meet there, and the
//! operation can keep them paired so that two edges' wedges of material
//! overlap. The volume comes out right, and every face is right. Only the
//! edges are wrong. So the pairing is put right on the body that the zip
//! leaves, before the output stage, and by one rule for a line and a curve
//! ([`crate::census::sheet_pairs`]).
//!
//! **An exchange is a gluing** ([`super::zip::reglue`]). Beside each of the
//! two half-edges that change places a face of two edges is parted off, its
//! outline that half-edge and a new one back, so each of the two edges has for
//! a moment a coincident twin, and a face between them. The two faces are then
//! glued to each other, as the zip glues two section faces, and each half-edge
//! comes to lie where the other did. Their keys stay, and the new edges go
//! with the faces.
//!
//! **The vertices follow the faces round them.** A vertex that both edges
//! end at, whose faces the exchange leaves as two cones, is one vertex for each
//! of them, on one point key. Two vertices at one point whose faces it makes
//! one cone of are one vertex. So two edges of a slit part where another
//! solid's edge ends inside it, and meet there.
//!
//! What the exchange leaves that is no edge goes with the output stage after
//! it: a face on both sides of an edge is closed across it, and two faces on
//! one plane are merged.

use geom_core::{Band, Bounds, Tol};

use super::BooleanError;
use crate::body::Body;
use crate::census::sheet_pairs::Runs;
use crate::entity::{EdgeKey, EntityId, HalfEdgeKey, VertexKey};
use crate::euler::NewCurve;
use crate::lineage::{Fusions, LineageRows};
use crate::live::proven;

/// What [`pair_by_material`] did to the body.
#[derive(Debug)]
pub(super) struct Paired {
    /// Each edge that took another face, once for each exchange.
    pub(super) edges: Vec<EdgeKey>,
    /// Every edge of the run that each exchange was on. They pass one point,
    /// so every two of them touch along it.
    pub(super) runs: Vec<Vec<EdgeKey>>,
    /// Each vertex parted per cone, `(copy, vertex)`, with how many of
    /// [`Self::fused`] came before it.
    pub(super) copies: Vec<((VertexKey, VertexKey), usize)>,
    /// Each vertex fused into another, `(dead, kept)`.
    pub(super) fused: Fusions,
}

/// **Exchanges half-edges until every run holds the edges that its sheets
/// make** (module docs), and gives each connected piece of a shell that this
/// leaves a shell of its own. A run whose sheets make no boundary, or are not
/// read, is left as it is, and the result gate refuses it.
///
/// # Errors
///
/// [`super::zip::reglue`]'s; the Euler operators'.
// bounds: driver — 2026-07-29 (M5 PR 8), the driver amendment: forwards to the overlap passes
pub(super) fn pair_by_material<T>(
    body: &mut Body<T>,
    band: Band,
    tol: Tol,
) -> Result<Paired, BooleanError>
where
    T: crate::props::AtRestPolicy + geom::StoresFoot + Bounds,
{
    let mut made = Paired {
        edges: Vec::new(),
        runs: Vec::new(),
        copies: Vec::new(),
        fused: Fusions::new(LineageRows::Fusions),
    };
    let runs = Runs::of(body, band);
    // An exchange gives one edge the wedge that it keeps, so there are fewer
    // than there are edges, except where two stretches of one run ask an edge
    // for different sheets. That has no end, and its overlap is the gate's.
    for _ in 0..body.edges().count() {
        let Some(asked) = runs.exchange(body, band) else {
            break;
        };
        exchange(body, asked.halves, &mut made, tol)?;
        made.runs.push(asked.run);
    }
    if !made.edges.is_empty() {
        let shells: Vec<_> = (body.solids())
            .flat_map(|(_, solid)| solid.shells.clone())
            .collect();
        for shell in shells {
            body.movefac(shell)?;
        }
    }
    Ok(made)
}

/// **Puts each of `halves` where the other is** (module docs): two
/// half-edges of two edges that run one way between the same two points.
fn exchange<T: geom_core::Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    halves: [HalfEdgeKey; 2],
    made: &mut Paired,
    tol: Tol,
) -> Result<(), BooleanError> {
    let edges = halves.map(|h| proven(&body.half_edges, h, EntityId::HalfEdge).edge);
    let mut back = [HalfEdgeKey::default(); 2];
    let mut faces = Vec::new();
    for (k, &h) in halves.iter().enumerate() {
        let twin = super::slit::two_edge_face(body, h, beside(body, h)?, tol)?;
        back[k] = twin.he_minus;
        faces.push(twin.face);
    }
    let pairs = [(halves[0], back[1]), (halves[1], back[0])];
    let glued = super::zip::reglue(body, &pairs, faces, tol)?;
    let before = made.fused.rows().len();
    made.copies
        .extend(glued.splits.rows().iter().map(|&row| (row, before)));
    made.fused.extend(&glued.fused)?;
    made.edges.extend(edges);
    Ok(())
}

/// The curve of an edge that runs along `half` from its start to its end.
fn beside<T: geom_core::Decide>(
    body: &Body<T>,
    half: HalfEdgeKey,
) -> Result<NewCurve<T>, BooleanError> {
    let desync = |what| BooleanError::JoinDesync { what };
    let edge = proven(&body.half_edges, half, EntityId::HalfEdge).edge;
    let data = body.proven_edge(edge);
    let own = data
        .certified()
        .ok_or_else(|| desync("an edge whose sheets are exchanged has no certified curve"))?
        .restated_spec();
    if data.record().he_plus == half {
        return Ok(NewCurve::Along(own.description, half));
    }
    let face = body
        .face_of_half_edge(half)
        .ok_or_else(|| desync("an edge whose sheets are exchanged has no face"))?;
    crate::chord_join::along_backwards(body, &own, face)
        .map(NewCurve::Given)
        .map_err(Into::into)
}
