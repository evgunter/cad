---
id: a-space-named-in-text-says-its-body-by-kind-alone
kind: issue
title: Six copies in spaces of their own are six rows of "The space of Place" in the View pane, where the graph numbers them
status: closed
opened: 2026-12-24
priority: P1
cost: E
closed: 2026-12-24
pr: 10594
---


Found by the review of PR 10401, on screen in the View pane. The same on
main before that PR.

Six copies of a tube, each in an unlabelled space of its own: the View
pane lists "The space of Place" six times. The graph, in the same frame,
says "the space of copy 4 of Tube". Nothing in the pane tells its six
toggles apart.

**Cause.** `spaces::name_of` (`crates/viewer/src/spaces.rs`) returns a
sentence that mentions the body, and it numbers a space where the
*document's* words for two bodies are the same (`nodes::name_of`: "copy 4
of Tube"). `Stands::name` beside it writes that sentence with
`nodes::said`, which has no document and says a body by its kind
("Place"). So the space is left without a number, because the name it is
not shown by is unique.

**Who reads `Stands::name`** (ten callers; only the View pane has been
seen on screen, the rest are read in the code):

- `pane/view.rs` `space_label`: the View pane's rows.
- `pane/create.rs`: "Place .. into ..", the target's button for the world,
  the held rows of a target that changed, "a datum in ..".
- `combine.rs`: the verb line "place .. into .. and ..".
- `display.rs`: a view move's space, where it is saved and where it could
  not be held.
- `relations.rs`: the world's row. It and the target's button only name
  the world, which reads the same either way.
- `spaces.rs` `remove_readers`.

**What would close it.** One spelling: `Stands::name` says its sentence
over the document, as `nodes::said_in` does, and every caller has the
document at hand. `placement.rs` already does this for
`Stands::target` and `Stands::within`. The sweep is any other text made
with `nodes::said` from a sentence that mentions a node of the document
on screen. `viewer-pane-lines-spell-their-nodes-as-text` is about the
same texts being no links, which is a different fault.

## Closed (2026-12-24)

PR 10594: a space is said in text as the graph says it ("The space of copy 2 of Tube 1"), and two that read alike are told further by what stands in them, in the View pane, the relations list, the editors' sentences and the viewer's own faults. The kernel says a space by one door too (`Speaker::space` is `SpokenSpace`). What is left is `a-kernel-refusal-names-two-spaces-alike`.
