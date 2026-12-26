//! **The strips a blend takes from its supports**, kept for the carry of the
//! operand's contact records (`docs/DESIGN.md`, D1).
//!
//! Each carve first cuts a support along its trimline and then merges the
//! strip between the trimline and the blended edge away. So for a moment the
//! strip is a face of its own, in a body the blend cut it in: the part of the
//! support that a convex band takes off and a concave one covers. That body is
//! kept here, and the blend's lineage names the strip as a removed member of
//! the support's division ([`super::naming::BlendNaming::strips`]). A record
//! whose touch the carry reads on the strip is consumed there; under a band
//! that adds material, what touched the strip is then in that material.

use std::collections::BTreeSet;

use geom_core::{Decide, Real};
use topo::{Body, Cell, EdgeKey, FaceKey};

use super::naming::BlendNaming;

/// The bodies a request's carves cut their strips in, one for each carve.
pub(super) struct Strips<T: Real> {
    /// The blended edges, sorted.
    requested: Vec<EdgeKey>,
    /// The faces that stood before the carve under way.
    before: BTreeSet<FaceKey>,
    /// Each strip, by the blended edge that bounds it.
    creases: Vec<(FaceKey, EdgeKey)>,
    cut: Vec<Body<T>>,
    /// Whether the operand has a record to carry.
    wanted: bool,
}

impl<T: Decide> Strips<T> {
    /// None yet, of a request on the edges `requested`. Where the operand has
    /// no record, none is `wanted` and none is kept.
    pub(super) fn of(mut requested: Vec<EdgeKey>, wanted: bool) -> Self {
        requested.sort_unstable();
        Self {
            requested,
            before: BTreeSet::new(),
            creases: Vec::new(),
            cut: Vec::new(),
            wanted,
        }
    }

    /// A carve of `body` begins: what is a face now is no strip of it.
    pub(super) fn begin(&mut self, body: &Body<T>) {
        if self.wanted {
            self.before = body.faces().map(|(face, _)| face).collect();
        }
    }

    /// **The carve under way has cut its strips and merged none**: each face
    /// it minted is one, of the support across a trimline that lies on one
    /// surface with it. They are named in `rec`, and `body` is kept.
    pub(super) fn hold(&mut self, body: &Body<T>, rec: &mut BlendNaming) {
        if !self.wanted {
            return;
        }
        let on = |face: FaceKey| body.get_face(face).map(|f| f.surface);
        for (strip, _) in body.faces().filter(|(f, _)| !self.before.contains(f)) {
            let edges = edges_of(body, strip);
            let across = |&edge: &EdgeKey| {
                let sides = topo::edge_faces(body, edge);
                sides
                    .into_iter()
                    .find(|f| self.before.contains(f) && on(*f) == on(strip))
            };
            let Some(support) = edges.iter().find_map(across) else {
                continue;
            };
            rec.strips.push((strip, support));
            let blended = |e: &&EdgeKey| self.requested.binary_search(e).is_ok();
            if let Some(&crease) = edges.iter().find(blended) {
                self.creases.push((strip, crease));
            }
        }
        self.cut.push(body.clone());
    }

    /// The bodies the strips are faces of.
    pub(super) fn bodies(&self) -> impl Iterator<Item = &Body<T>> {
        self.cut.iter()
    }

    /// The blended edge that bounds the strip `cell`, where it is one.
    pub(super) fn crease(&self, cell: Cell) -> Option<EdgeKey> {
        let strip = |(face, _): &&(FaceKey, EdgeKey)| Cell::Face(*face) == cell;
        self.creases.iter().find(strip).map(|(_, crease)| *crease)
    }
}

/// The edges of `face`'s cycles.
fn edges_of<T: Real>(body: &Body<T>, face: FaceKey) -> Vec<EdgeKey> {
    let Some(face) = body.face(face) else {
        return Vec::new();
    };
    let cycle = |l: &topo::Loop| match l.boundary {
        topo::LoopBoundary::Cycle { first } => body.loop_cycle(first).unwrap_or_default(),
        topo::LoopBoundary::Empty { .. } => Vec::new(),
    };
    face.loops()
        .flat_map(|(_, l, _)| cycle(l))
        .filter_map(|he| body.get_half_edge(he).map(|h| h.edge))
        .collect()
}
