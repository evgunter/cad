---
id: a-pair-of-placements-stated-the-other-way-round-is-read-as-its-inverse
kind: issue
title: step-import: an assembly transform whose first placement is the holder's and second the part's is read as its inverse, so the part lands on the wrong side unreported
status: open
opened: 2026-12-26
priority: P1
cost: E
---


## What

An `ITEM_DEFINED_TRANSFORMATION`'s first placement is an item of `rep_1`,
the representation placed, and its second of `rep_2`, the holder (ISO
10303-43). `Resolver::item_defined_transformation`
(`crates/step-import/src/entities.rs`) composes the pair in the order it
is stated. It reads each representation's items only where the two state
different length units, and there a pair whose placements are listed the
other way round refuses. In one unit it is read as stated, which is the
inverse of the motion that the two lists describe.

Run on 2026-12-26: a cube in `rep_1`, which lists the placement at the
origin; a holder that lists only the placement at `(5., 0., 0.)`, both in
millimetres; and the transform naming the holder's placement first. The
cube lands at `-5..-4` mm along x, where the lists put it at `5..6`.
Nothing refuses and nothing is on the ledger.

## What would close it

Refuse where each placement is listed by the other representation and not
by its own: the record and the lists contradict each other. A placement
that both list (a shared origin) or that neither lists says nothing, and
such files import today. Whether to turn a contradicting pair round and
report it, as other readers are said to do, is a choice about the file's
intent. No committed file does this as far as the suite shows: none has
been searched for.
