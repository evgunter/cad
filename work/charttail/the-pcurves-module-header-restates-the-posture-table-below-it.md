---
id: the-pcurves-module-header-restates-the-posture-table-below-it
kind: issue
title: pcurves.rs's header restates the postures that staleness_posture.rs states, and claims that a recycled slot can read another half-edge's row
status: closed
opened: 2026-09-14
refs: [pcurve-posture-guard-is-blind-to-body-producing-doors, 2594]
priority: P4
cost: E
branch: embedsmooth/quick-pcurvedocs
closed: 2026-12-26
pr: 11456
---


Filed by the fix pass of TOPO's
`set-face-surface-leaves-a-complete-face-certified-against-the-chart-it-left`
(PR 2594), on R1's style finding (Q8), on this slate because
`crates/topo/src/pcurves.rs` is TRIM's.

`pcurves.rs` opens with **264 doc lines before its first `use`**. The
accumulation is per-unit: each door class that changed its row posture
added a titled paragraph (revert; the loop-re-parenting doors; the
surface setter, in PR 2594), each individually reasonable. Below them,
`staleness_posture::DECLARED` states the same dispositions again as a
table with a note per door — which is the version a guard walks.

So one rule has two descriptions in one file, and they grow together:
PR 2594 edited both, in the same shapes, for one behaviour change. The
cost is not the length but the pairing — a future lane that edits one
and not the other leaves the file self-contradicting, and nothing
measures the agreement.

What would close it: decide which of the two is the record. The table
is the one with a mechanical reader
(`every_mutation_door_declares_its_pcurve_posture`) and the one a
per-door note belongs in; the header's job is then the MODEL (what a
row is, what a chart is, why absence is not a claim) and the pointer,
with the per-door paragraphs deleted rather than summarised. Sibling
rows on the same table: `pcurve-posture-guard-is-blind-to-body-producing-doors`.

## Now (2026-12-24)

The posture table is gone. The reasons live once in
`crates/topo/src/pcurves/staleness_posture.rs`'s module docs, each door names
its posture at its own site, and `scripts/gates/mutation-doors.sh` holds
that. The "Persistence and transfer posture" section of
`crates/topo/src/pcurves.rs`'s header still walks the same postures door by
door. Cut it to the model and a pointer.

## Merged from `pcurves-docs-claim-a-recycled-slot-can-read-another-half-edges-row`

The same section says that a stale row can be attached, "once a slot is
recycled, to a different half-edge entirely". It cannot: `Body::pcurves` is
a `SecondaryMap`, which compares the key's version on every read and
write. A dead row is reachable only through the dead key. The docs of
`mint_pcurves_of` in `pcurves/mint.rs` repeat the premise, and go with it.

## Closed

The header of `crates/topo/src/pcurves.rs` keeps the model ("Rows under
surgery") and points at `pcurves/staleness_posture.rs` for the postures.
The door-by-door paragraphs are deleted; PR 11456 lists where each claim
is stated. It and `mint_pcurves_of`'s docs
now say that a dead half-edge's row reaches no other half-edge.
