//! Corpus document **imported_cube**: a cube read out of a STEP file
//! through `Node::Import`, at the distance the file declares, with one of
//! its edges chamfered. The smallest document that holds an import.
//!
//! The bump moves the chamfer's distance, which mints and retires
//! nothing, and reuses the import's value.
//!
//! It sits beside [`super::documents`], as [`super::cup`] does and for
//! its reason: a dual has no import door.

use super::{CorpusDoc, PlacePart, Recorder};
use crate::fixture::len;
use editor_core::names::imported::{
    EdgeOrigin, EdgeSource, ImportedCell, ImportedOrigin, WholeEdge,
};
use editor_core::{
    DocEdit, EntityKind, ImportFile, ImportUncertainty, Node, Operand, RoleSeg, SlotId, StableName,
};

/// The committed export of a unit cube, whose solid and edge the entity
/// numbers below are.
const FILE: &[u8] = include_bytes!("../../../step-export/tests/fixtures/cube.step");
const SOLID: u64 = 150;
const EDGE: u64 = 14;

/// The document.
pub fn document() -> CorpusDoc {
    let mut r = Recorder::new();
    let import = r.insert(Node::Import {
        file: ImportFile::new(FILE),
        uncertainty: ImportUncertainty::Declared,
        id: None,
    });
    let file = r
        .doc
        .node(import)
        .and_then(Node::import_file_id)
        .flatten()
        .expect("the insert mints the file's id");
    let edge = StableName {
        kind: EntityKind::Edge,
        node: import,
        path: vec![RoleSeg::Imported(Box::new(ImportedCell {
            file,
            solid: SOLID,
            relationship: None,
            within: Vec::new(),
            of: ImportedOrigin::Edge(EdgeOrigin::Of(EdgeSource::Whole(WholeEdge::Stated(EDGE)))),
        }))],
    };
    let chamfer = r.insert(Node::Chamfer {
        distance: len(0.125),
        selection: Operand::select(Operand::output(import, 0), vec![edge]),
    });
    r.place_part(chamfer);

    CorpusDoc {
        name: "imported_cube",
        about: "a unit cube read out of a STEP file, with one edge chamfered",
        edits: Some(r.edits),
        doc: r.doc,
        result: Some(chamfer),
        pin: None,
        bump: DocEdit::SetParam {
            node: chamfer,
            slot: SlotId::ChamferDistance,
            value: len(0.25).into(),
            fresh: Vec::new(),
        },
        bump_root: chamfer,
    }
}
