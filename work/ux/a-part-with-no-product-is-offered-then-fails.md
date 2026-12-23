---
id: a-part-with-no-product-is-offered-then-fails
kind: issue
title: Add part offers a saved document that has no product, and adding it fails 'the part has no product: the product slot reads nothing'
status: closed
opened: 2026-12-13
priority: P1
cost: M
pr: 9272
branch: ux/part-product
closed: 2026-12-23
---


## Finding

Driven (exploratory drive 2). `pin.pncad`: `New profile`,
`Add circle loop`, `Extrude…`, `save asm/pin.pncad`. Then a fresh
document: rectangle profile, Extrude, `save asm/plate.pncad`, and

```text
click "Assemble parts"
click "Add part…"
```

The window reads:

```
label  InstantiatePart 1
parts in /…/asm
  add  pin.pncad
       ff3adb716a3ec9127b8b904c8c5f0a92
  add  plate.pncad
       a92db11f256b433deb0d99acb15508b9
Rescan  Cancel
```

`click "add" 0` inserts the part, and at once the toolbar reads
`failed: "InstantiatePart 1"` and `checks: refused`; the node's
message is "instantiating the part: the part has no product: the
product slot reads nothing so the document has no product. Recourse:
set the product to a body in the world"
(`crates/editor-core/src/eval/parts.rs:484`). The fix is in the
other document: open the pin and press `Add to the product` before
saving. Nothing in the pin's own window said it was not a usable part
(its toolbar read `checks: 1 note`), and the Add part list offers it
like any other.

Also in the same window:

- `plate.pncad`, the document being edited, is offered as a part of
  itself.
- Each file is shown with its 32-hex document id under it.
- The label defaults to `InstantiatePart 1`, the node kind's code name.
- Before the document is first saved, the window says only "save the
  document first — references resolve against the file's directory",
  in red.

## Design question

Whether a document whose one body is not in the product is offered as
a part (its single body standing in for the product, or the list
saying "no product: open it and add one" and greying the row), and
whether "product" is the word the GUI uses at all. Smaller fixes: drop
the open document from its own list, drop the ids, and call the node
`Part 1` (or the file's name).

The failing node is on DOCTAIL/TALLY ground (`crates/editor-core/src/eval/parts.rs`); what the Add part list offers and says is the viewer's (`crates/viewer/src/pane/create.rs:828`).

## Design (PR 9149)

Weighed by three designers in two reconciliation rounds, who
converged. The product stays an explicit slot, and the fact that a
document is a part is said in both windows before the act. The rule is
the viewer README's paragraph "Whether a document is a part is said
before it matters". In short:
- a standing, quiet `product:` entry in the part's toolbar, beside
  `checks:`, which the red fault badge replaces only when the product
  is broken;
- the chooser lists other documents by file name, greys a
  no-product one with its reason in plain view and **Open**, and the
  pick and the accept refuse with the same refusal;
- the open document is not listed, and ids show on hover only;
- the label is `pin 1`, the kind word is **Instance**, and the host's
  recourse points at the part.

Rejected: a lone body standing in for an empty product (D10); the
first body joining the product (it writes a placement and a product
edit the author did not make, and the rule breaks at the second
body); the chooser setting the other document's product.

Notes for the build:
- The chooser reads each listed document's product slot (a parse,
  no evaluation), which rewords `StoreRead`'s "a head is read only for
  a referenced id".
- `PartFault::PartProduct`'s carried recourse
  (`crates/editor-core/src/eval/parts.rs`, `product_recourse` →
  `Carried`) is wrapped as its siblings are ("open the part and …")
  for every carried class: EmptyProduct, StrandedProduct,
  ProductOutsideWorld and ProductInvalid.
- `frame::badge_site`'s "the blank viewport is already the picture of
  such a document" has been false since unplaced bodies are drawn; it
  goes with the product line.
- `spoken::node_kind_noun` spells `InstantiatePart` and `HollowTube`
  as Rust identifiers.
