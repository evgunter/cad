---
id: a-parts-names-read-at-a-colliding-id-attribute-to-a-host-feature
kind: issue
title: A part copy's faces, at a host-colliding id, are attributed to the host's feature by tree::feature_of and lit by marks::focus
status: closed
opened: 2026-11-25
priority: P2
cost: M
closed: 2026-12-24
pr: 10107
---


A mint chain starts empty in every document (`crates/editor-core/src/mint.rs`,
`Mint::empty`), so a part and a host whose first edits are byte-identical
(both open with the same profile and extrude) mint the same node and
step ids. An instance's copy carries its part's names verbatim, and a
host union of that copy names its faces `From { read: <the instance>,
of: <the part's name> }`. `tree::feature_of` (`crates/viewer/src/nodes.rs`)
reads the feature off `role_leaf(name).node`, which for such a face is
the part's extrude id, equal to the host's extrude id. So:

- a click on the part copy's wall reports, selects and offers to delete
  the host's extrude (`FaceSelection::feature`, the property header, the
  tree highlight);
- `marks::focus` (`crates/viewer/src/marks.rs`) for the host extrude
  lights the part copy's faces with its own.

Measured on the fixture of
`crates/viewer/tests/focus_highlight.rs`'s
`a_parts_wall_is_no_wall_of_the_hosts_step_whatever_its_ids`: the union
draws 10 faces, 4 of them read through the instance's copy.
`marks::focus(Selection::Node(host extrude))` lit 8, and `feature_of`
attributed the same 8 to the host extrude: the host block's 4 and all 4
of the part copy's. Only the 2 faces the union minted itself were told
apart.

`marks::step_focus` does not have this fault: it reads each carried level
at its site (`swept_by` / `spelled_at` in `marks.rs`), and a level reached
through an instance is the part's. `feature_of` takes a name alone, so the
same cure needs the drawn site at every caller: a signature change across
the viewer's pick surface, which is why it is filed rather than made
there. The editor-core doors' side of the same fact (`Doc::part_spelled`
and `resolve::part_name` ask the mint log, which a colliding id passes) is
`work/refs/a-part-name-in-the-host-is-spelled-in-the-parts-ids.md`.

**The everyday case is a copied document.** Duplicating a document into
a variant part (Save As, then edit) keeps every id minted before the
fork, so a host that instances the variant collides on every one of its
own early nodes. The worst symptom is the property header's Delete: a
click on the part copy's wall offers to delete the host's extrude
(`feature_of` is the node that Delete deletes, `tree.rs`'s doc on it). Read
from the code; not driven through the chrome. This row is P2 as filed; it is P1 if that workflow is
common.

## Met by a drive of assemblies (2026-12-23)

Driven at 1280×800 on main `42c927aa7`. **No colliding id is needed for the
second symptom.** Two copies of one part carry the same names, so a click on
a face of one copy lights both copies whole: `marks::focus` marks every patch
whose `feature_of` is the clicked face's, and both copies' faces answer the
part's one node. Selecting a copy in the graph lights that copy alone.

In a part of several bodies it goes the other way too: with a bracket and its
pin as one part, a click on the bracket lights both brackets and neither pin.
So the light says "these two brackets", where the person clicked one copy.

With the two files made by
`work/ux/the-offer-to-move-an-added-part-into-the-world-raises-an-alarm.md`:

```text
window 1280 800
open a1/plate.pncad
settle
click "Assemble"
click "Add part…"
settle
click "add" 0
settle
click "Assemble"
click "Add part…"
settle
click "add" 0
settle
click "Zoom to fit"
settle
picture two.png                  # pin 2 selected: it alone is lit
clickat 655 452                  # pin 2's top
settle
picture face.png                 # both pins lit
```

This makes the row an everyday one: any part used twice. The words that the
same click puts in the pane are
`work/ux/a-clicked-face-of-an-added-part-is-said-as-not-in-this-document.md`.

## Closed (2026-12-24)

PR 10107. A pick's feature is asked of where its name is read, so a copy's face marks, lights and offers no feature of the host. What a delete in the host does to such a name is refs' `a-part-name-in-the-host-is-spelled-in-the-parts-ids`.
