---
id: a-pair-of-placements-stated-the-other-way-round-is-read-as-its-inverse
kind: issue
title: step-import: an assembly transform whose first placement is the holder's and second the part's is read as its inverse, so the part lands on the wrong side unreported
status: closed
opened: 2026-12-26
closed: 2026-12-26
pr: 11408
priority: P0
cost: E
branch: importgate/assembly-placements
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

## Resolution

Such a pair refuses in any units as `StepImportError::PlacementsCrossed`,
which names both placements and both representations. A placement that both
representations list decides nothing by itself: the pair refuses where the
crosswise reading fits the lists and the stated one does not. Where neither
fits, the record is read as it stands.

**Whether an exporter writes this is not known.** In the committed files of
other tools, every placement pair has each placement listed by its own
representation. Open CASCADE's reader is said to detect and turn round such
a pair, which would mean that somebody met one. A web search did not confirm
that, and its source could not be reached from the session.
