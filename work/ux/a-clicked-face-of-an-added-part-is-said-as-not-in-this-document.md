---
id: a-clicked-face-of-an-added-part-is-said-as-not-in-this-document
kind: issue
title: a click on a face of an added part titles the pane "the side wall over a profile step not in this document of a node not in this document, through a read at a node not in this document …"
status: closed
opened: 2026-12-23
priority: P2
cost: M
refs: [a-parts-names-read-at-a-colliding-id-attribute-to-a-host-feature]
branch: ux/part-version
closed: 2026-12-24
pr: 10107
---

## Finding

Driven at 1280×800 on main `42c927aa7` (exploratory drive 3, things made of several bodies), from a fresh start each time.

Click a face of an added part. The pane's title is, for a bracket with a
hole and a pin:

> the side wall over a profile step not in this document of a node not in
> this document, through a read at a node not in this document, through a
> read at a node not in this document, on bracketpin 2

and for a plain pin "the end cap of a node not in this document, on pin 2".
Under it stand a greyed `Delete node` and "this feature carries no
parameters". The copy's own slides and spins, which show when it is
selected in the graph, do not. It reads as an error on a sound part. What
the person clicked, bracketpin 2, is the last word.

The two files are made by the scripts in `the-offer-to-move-an-added-part-into-the-world-raises-an-alarm`.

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
clickat 655 452
settle
dump
```

## Where it comes from

The face's name carries the part's own ids, and it is said by the document
that holds the copy, which does not hold them (`by_tag_text`,
`crates/viewer/src/nodes.rs`). `feature_of` in the same file answers the
part's node, so the pane looks for a feature that is not there.
`work/chrome/a-parts-names-read-at-a-colliding-id-attribute-to-a-host-feature.md`
is the same reading where the ids happen to exist in this document.

## What would close it

The title is the copy ("bracketpin 2, a side wall"), the pane shows the
copy's own rows and its Delete, and the name inside the part is said in the
part's words or left out.

## Band

P2: it is met at every click on an added part. The way on (`edit placement`)
is there.

## Closed (2026-12-24)

PR 10107. A name is said by where it is read: a copy's face in the words of its part.
