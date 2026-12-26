//! **An import's names** (`names/README.md`, N1): each cell by the entities
//! of the file that state it, which the import answers for every cell
//! ([`step_import::CellOrigins`]). Nothing is matched by geometry.

use std::sync::Arc;

use step_import::{CellOrigins, PlacedInstance};
use topo::Body;

use super::ImportedCell;
use super::emit::{NamingError, ent, finish, name1};
use super::role::{EntityKind, RoleSeg};
use super::table::{EntityKey, NameTable};
use crate::import::FileId;
use crate::node::RecipeNodeId;

/// The names of the body `node` imports: the body, and each cell of
/// `instance`, the file's one solid, under `file`.
///
/// # Errors
///
/// [`NamingError`] where two cells have one name, which the import's
/// answers do not give.
pub(crate) fn name_import(
    node: RecipeNodeId,
    file: FileId,
    instance: &PlacedInstance,
    origins: &CellOrigins,
    body: &Body<f64>,
) -> Result<Arc<NameTable>, NamingError> {
    let mut t = NameTable::new();
    let mut put = |kind, seg, key| t.insert(name1(kind, node, seg), ent(0, key));
    let cell = |cell| RoleSeg::Imported(Box::new(cell));
    put(EntityKind::Body, RoleSeg::OutputBody, EntityKey::Body)?;
    for (key, placed) in origins.faces() {
        let name = ImportedCell::face(file, instance, &placed.origin);
        put(EntityKind::Face, cell(name), EntityKey::Face(key))?;
    }
    for (key, placed) in origins.edges() {
        let name = ImportedCell::edge(file, instance, &placed.origin);
        put(EntityKind::Edge, cell(name), EntityKey::Edge(key))?;
    }
    for (key, placed) in origins.vertices() {
        let name = ImportedCell::vertex(file, instance, &placed.origin);
        put(EntityKind::Vertex, cell(name), EntityKey::Vertex(key))?;
    }
    Ok(Arc::new(finish(t, body, 0)?))
}
