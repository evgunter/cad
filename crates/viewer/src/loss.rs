//! **What would be lost if the open document went away**: the one
//! answer ([`losses`]) that every question before it goes reads — a
//! chosen file about to replace it, a browser tab about to close — and
//! that the View pane says the document's standing from.
//!
//! The rule it serves: work is never lost without the person being
//! asked first. Three things are work here: changes no file holds, what
//! a live editor holds and has not landed, and text typed in a field
//! that nothing took, still in the field or sent back to it.
//!
//! Deliberately not among them:
//!
//! - work undone and not redone (`DocSession::kept`);
//! - the picks and numbers of a tool that has made nothing yet, which
//!   are picked again (what a tool holds, picks or changes, is
//!   [`Tools::leaving_loses`]'s one answer, read here);
//! - display state, a way of looking and not work: the camera, what is
//!   hidden, where things were moved to in the view, the display δ, and
//!   the text the graph is searched for.
//!
//! Module kind: **vocabulary** — it names no driver type and no
//! `app`-only crate (`crates/viewer/README.md`, Module boundaries).

use pncad::document::{Doc, ProfileProgram};

use crate::drafts::Drafts;
use crate::offer::Lost;
use crate::placement::PlaceAsk;
use crate::session::Kept;
use crate::tools::{Tools, Way};

/// **What is about to go**: the document alone, another taking its
/// place, or the document with the app around it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Goes {
    /// The document. What a create form holds stays for the next one.
    Document,
    /// Everything: the tab closes.
    Everything,
}

/// One thing that would be lost.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Loss {
    /// Changes to the document that no file holds.
    Changes,
    /// Nothing, if the download arrived: a file handed to the browser is
    /// all that holds the document, and nothing says that it did.
    Download,
    /// A mate begun in the placement editor, a seat of it still empty.
    Mate,
    /// Changes a live editor holds to the node said so, not in the
    /// document.
    Edits(String),
    /// Text typed in a field, not in the document.
    Text(String),
}

/// **What would be lost if `goes` went away**, `doc` being the
/// committed document, held as `kept` says, and `field` the text the
/// focused value field holds (`widgets::text_in_the_field`).
pub(crate) fn losses(
    goes: Goes,
    kept: Kept,
    drafts: &Drafts,
    tools: &Tools,
    field: Option<&str>,
    doc: &Doc<ProfileProgram>,
) -> Vec<Loss> {
    let document = match kept {
        Kept::Nowhere => Some(Loss::Changes),
        Kept::Handed => Some(Loss::Download),
        Kept::Untouched | Kept::File | Kept::Folder => None,
    };
    let placement = tools.placement();
    let begun = || {
        placement.is_some_and(|editor| {
            editor
                .rows()
                .iter()
                .enumerate()
                .any(|(row, mate)| editor.incomplete(row) && !mate.untouched())
        })
    };
    let placing = tools
        // The picks, which alone are said over a document, are not read.
        .leaving_loses(Way::Leave, None)
        .into_iter()
        .find_map(|lost| match lost {
            Lost::Changes { .. } if begun() => Some(Loss::Mate),
            Lost::Changes { said, .. } => Some(Loss::Edits(said)),
            // Picked again; said once they are gone (`offer::Dropped`).
            Lost::Picks { .. } => None,
        });
    let name = placement.and_then(|editor| match editor.asking()? {
        PlaceAsk::Name { text, .. } => Some(text.as_str()),
        _ => None,
    });
    let typed = drafts
        .typed_texts(goes, tools, doc)
        .into_iter()
        .chain(name)
        .chain(field)
        .map(str::trim)
        .filter(|text| !text.is_empty())
        .map(|text| Loss::Text(text.to_owned()));
    document
        .into_iter()
        .chain(
            drafts
                .held_profile()
                .map(|said| Loss::Edits(said.to_owned())),
        )
        .chain(placing)
        .chain(typed)
        .collect()
}

impl Loss {
    /// **The loss as a question says it**, one sentence or two, of the
    /// document called `here` whose file is `file`; `keeping` says how
    /// its changes are kept instead, where there is a way.
    pub(crate) fn said(&self, here: &str, file: &str, keeping: Option<&str>) -> String {
        match self {
            Self::Changes => {
                let lost = format!("{here} has changes that no file holds, and they are lost.");
                match keeping {
                    Some(keeping) => format!("{lost} {keeping}"),
                    None => lost,
                }
            }
            Self::Download => {
                format!("{file} was handed to the browser. Check that it is in your downloads.")
            }
            Self::Mate => "A mate you have not finished is lost.".to_owned(),
            Self::Edits(said) => {
                format!("Changes to {said} that are not in the document yet are lost.")
            }
            Self::Text(text) => {
                format!("“{text}”, typed in a field and not in the document, is lost.")
            }
        }
    }
}

/// **How a document with no path stands**, as the View pane says it:
/// `losses` of a document held as `kept` says.
pub(crate) fn standing(kept: Kept, losses: &[Loss]) -> &'static str {
    if losses.contains(&Loss::Download) {
        "handed to the browser as a download"
    } else if losses.is_empty() && kept == Kept::File {
        "no unsaved changes"
    } else {
        "unsaved document"
    }
}

#[cfg(test)]
mod tests {
    // Panicking is a test's failure mechanism (workspace lint note).
    #![allow(clippy::expect_used)]

    use pncad::document::{Coord, TargetAxis};

    use super::{Goes, Kept, Loss, standing};
    use crate::drafts::Drafts;
    use crate::placement::{PlacementEditor, typed_value};
    use crate::tools::{ToolKind, Tools};

    /// [`super::losses`] of the document, no value field holding text.
    fn losses(
        kept: Kept,
        drafts: &Drafts,
        tools: &Tools,
        doc: &pncad::document::Doc<pncad::document::ProfileProgram>,
    ) -> Vec<Loss> {
        super::losses(Goes::Document, kept, drafts, tools, None, doc)
    }

    /// **The placement editor's own losses**: nothing while it shows a
    /// bundle as written, a number typed over it by the placement's
    /// words, a mate with an empty seat as a mate, and a name typed for a
    /// Place not made as text.
    #[test]
    fn what_the_placement_editor_holds_would_be_lost() {
        let tol = pncad::tolerance::witness();
        let (doc, _) = crate::scene::plate_with_hole(tol).expect("the plate authors");
        let placement = *doc.placements().first().expect("the plate is placed");
        let held = |editor: PlacementEditor| {
            let mut tools = Tools::new();
            tools.open_placement(editor);
            losses(Kept::File, &Drafts::default(), &tools, &doc)
        };
        let opened = || PlacementEditor::edit(&doc, placement).expect("it opens");
        assert_eq!(held(opened()), []);

        let mut typed = opened();
        let along = Coord::slide(TargetAxis::X);
        let by = typed_value(&doc, along.clone(), "5 mm").expect("a length");
        typed.type_value(along, by);
        let said = crate::nodes::name_of(&doc, placement);
        assert_eq!(held(typed), [Loss::Edits(said)]);

        let mut begun = opened();
        begun.add_mate(begun.active_kind());
        assert_eq!(held(begun.clone()), [], "a row nothing was put in");
        let offset = crate::placement::typed_offset(&doc, "5 mm").expect("a length");
        begun.set_offset(begun.rows().len() - 1, offset);
        assert_eq!(held(begun), [Loss::Mate]);

        let mut asked = PlacementEditor::new();
        let body = crate::world::original_of(&doc, placement);
        assert!(asked.pick_node(&doc, body).is_none(), "a body to place");
        assert!(asked.take_place(&doc).is_none(), "its name is asked first");
        asked
            .name_text_mut()
            .expect("the field")
            .push_str("bracket");
        assert_eq!(held(asked), [Loss::Text("bracket".to_owned())]);
    }

    /// **Changes the profile editor holds are lost with it**, by the
    /// profile's words.
    #[test]
    fn what_the_profile_editor_holds_would_be_lost() {
        let tol = pncad::tolerance::witness();
        let (doc, _) = crate::scene::plate_with_hole(tol).expect("the plate authors");
        let profile = doc
            .ids()
            .iter()
            .copied()
            .find(|&id| matches!(doc.node(id), Some(pncad::document::Node::Profile(_))))
            .expect("the plate is drawn");
        let mut drafts = Drafts::default();
        let edit = drafts.profile_edit(&doc, profile).expect("held");
        edit.remove_loop(0);
        edit.changed();
        let said = crate::nodes::spelled(&doc.spoken(profile));
        assert_eq!(
            losses(Kept::File, &drafts, &Tools::new(), &doc),
            [Loss::Edits(said)]
        );
    }

    /// **The document's own standing** comes first, and a blank text is
    /// nothing; the View pane calls a document with anything to lose
    /// unsaved, but for a download, which it names.
    #[test]
    fn the_documents_standing_is_read_off_its_losses() {
        let tol = pncad::tolerance::witness();
        let doc = pncad::document::Doc::empty_derived("loss", tol);
        let mut tools = Tools::new();
        tools.open(ToolKind::Place);
        let mut drafts = Drafts::default();
        let mut read = |kept, text: &str| {
            drafts.label_text = Some((pncad::document::RecipeNodeId::new(0, 1), text.to_owned()));
            let losses = losses(kept, &drafts, &tools, &doc);
            let said = standing(kept, &losses);
            (losses, said)
        };
        for (kept, own, said) in [
            (Kept::Untouched, None, "unsaved document"),
            (Kept::File, None, "no unsaved changes"),
            (
                Kept::Handed,
                Some(Loss::Download),
                "handed to the browser as a download",
            ),
            (Kept::Nowhere, Some(Loss::Changes), "unsaved document"),
        ] {
            let own: Vec<Loss> = own.into_iter().collect();
            assert_eq!(read(kept, "  "), (own.clone(), said), "{kept:?}");
            let typed = [own, vec![Loss::Text("post".to_owned())]].concat();
            assert_eq!(read(kept, " post ").0, typed, "{kept:?}");
        }
        assert_eq!(read(Kept::File, "post").1, "unsaved document");
    }
}
