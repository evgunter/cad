---
id: a-parts-run-is-counted-in-the-drives-total-once-per-leaf
kind: issue
title: A part's run is counted in the drive's total once per leaf
status: closed
opened: 2026-11-29
priority: P2
cost: E
pr: 9696
branch: boxfinish/drive-totals
closed: 2026-12-21
---

Left by the node-store unit (`boxfinish/node-store`). The drive's
`decisions` total counts each distinct node result once, by the key the
node store holds it under (`crates/editor-core/src/drive.rs`, `Total`),
but what a leaf's receipt holds beyond its node results is summed per
leaf (`Rests::beyond`, filled in `rests`): a part's run
(`Evaluation::parts_sym`) and a node that refused before its keys. A
part instanced by a document is run again in every leaf that replays
it, and the store does not serve it (it has no `StoreKey`), so a drive
of N leaves counts one part's run N times even where its box does not
move it.

So the total's "each distinct node result once" holds for node results
and not for parts' runs; a part-instancing document's total grows with
its leaf count.

**Done when** a part's run is keyed as a node result is (its content,
its naming, the brackets of what it reads) and counted once per key, or
the total states that parts' runs are counted per leaf and a row pins
it.
