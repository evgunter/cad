---
id: the-slivers-merge-runs-after-the-output-merge
kind: issue
title: The output stage merges slivers after its coplanar merge, so two faces a sliver parted can be left mergeable
status: open
opened: 2026-12-07
priority: P3
cost: M
---


Filed by HELDRECORDS' `output-merge` lane, from its sweep for stages
that change faces after a door's final merge.

## What

`boolean/ops.rs` `finish_output` runs the coplanar merge
(`merge_coplanar_faces_unjoined`), then `slit::merge_slivers`, which
`kef`s each sliver away with one of its two edges and leaves the other
edge between the two faces the sliver parted. Where those two faces
continue one another (one plane, one sense), the merge has already run
and they are left a mergeable pair, which tier 3's check 12
(`MergeableFacesAtRest`) refuses at the gate: loud, not shipped.

No row is known to reach it: a sliver lies between two faces meeting
along its line, and none of the suite's slivers has them on one
carrier. It is the same shape as the parting's
(`a-boolean-parting-after-the-output-merge-leaves-a-mergeable-pair`),
which the merge after the parting (`ops.rs` `merge_after_parting`)
now closes for the parting alone.

## Owed

A witness or an argument that the sliver's two faces never continue
one another. With a witness, run the slivers' merge before the
coplanar merge, or fold it into the merge after the parting.
