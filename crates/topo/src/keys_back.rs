//! **A body's keys read back to another's**, for an answer about a body that an
//! op built on the way to its own.

use crate::cell::Cell;
use crate::entity::{
    EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, ShellKey, SolidKey, VertexKey,
};

/// A read-back of one body's keys to another's, per kind of cell: the key
/// of the one cell of the second a cell of the first is, or the null key
/// where it is several or none.
pub(crate) trait KeysBack {
    /// A face's key.
    fn back_face(&self, f: FaceKey) -> FaceKey;
    /// An edge's key.
    fn back_edge(&self, e: EdgeKey) -> EdgeKey;
    /// A vertex's key.
    fn back_vertex(&self, v: VertexKey) -> VertexKey;
    /// A solid's key.
    fn back_solid(&self, s: SolidKey) -> SolidKey;
    /// A shell's key.
    fn back_shell(&self, s: ShellKey) -> ShellKey;
    /// A loop's key.
    fn back_loop(&self, l: LoopKey) -> LoopKey;
    /// A half-edge's key.
    fn back_half_edge(&self, h: HalfEdgeKey) -> HalfEdgeKey;

    /// A cell's key.
    fn back_cell(&self, cell: Cell) -> Cell {
        match cell {
            Cell::Face(f) => Cell::Face(self.back_face(f)),
            Cell::Edge(e) => Cell::Edge(self.back_edge(e)),
            Cell::Vertex(v) => Cell::Vertex(self.back_vertex(v)),
        }
    }

    /// An entity's key.
    fn back_entity(&self, entity: EntityId) -> EntityId {
        match entity {
            EntityId::Solid(s) => EntityId::Solid(self.back_solid(s)),
            EntityId::Shell(s) => EntityId::Shell(self.back_shell(s)),
            EntityId::Face(f) => EntityId::Face(self.back_face(f)),
            EntityId::Loop(l) => EntityId::Loop(self.back_loop(l)),
            EntityId::HalfEdge(h) => EntityId::HalfEdge(self.back_half_edge(h)),
            EntityId::Edge(e) => EntityId::Edge(self.back_edge(e)),
            EntityId::Vertex(v) => EntityId::Vertex(self.back_vertex(v)),
        }
    }
}
