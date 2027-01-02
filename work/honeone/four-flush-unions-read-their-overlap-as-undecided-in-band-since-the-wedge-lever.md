---
id: four-flush-unions-read-their-overlap-as-undecided-in-band-since-the-wedge-lever
kind: issue
title: Three flush-onto-edge unions refuse their overlap as undecided in band, since PR 12311
status: open
opened: 2026-12-30
priority: P2
cost: M
---


Four rows of `crates/topo/tests/union_flush_onto_edge_contact.rs` turned red at
every ε since **HONEONE PR 12311** ("two faces that meet along a line are weighed
over how far they run", merge `4b0252e0855`). They were bisected over main's
first-parent merges between the 12-29 and 12-30 nightlies: the merge before it
(`8d954d7c6d6`) passes, and the merge fails. Main `286141ec3fb` (2026-12-30) reads
the same.

- `a_dangling_null_edge_inside_another_along_one_end_builds_in_every_op`
- `two_dangling_null_edges_with_one_segment_ending_in_the_cubes_face_build_in_every_op`
- `three_pieces_two_of_whose_cuts_tie_build_in_every_op`
- `every_tied_strut_witness_holds_with_its_vertex_pairs_reversed`: red on main
  `286141ec3fb` at 1e-6, it passes at all three ε on main `5334776a989`. The only
  kernel changes between are SPEED PRs 12397 (a cover is shared, not copied) and
  12396 (a wall's overrun is metered off its net); which one settled it is not
  bisected. It carries no pin.

```
y ∪ cube (y = cut ∪ lens): Err(ResultInvalid { findings: NotFinished { findings: [CoincidentWedgesOverlapUndecided { edges: [EdgeKey(42v3), EdgeKey(47v1)], unread: None, witness: "(0.25, 0.07500000000000001, 0.0)", why: InBand }] } }), not the overlap's refusal
cutter ∖ pinch: Err(ResultInvalid { findings: NotFinished { findings: [CoincidentWedgesOverlapUndecided { edges: [EdgeKey(40v3), EdgeKey(68v1)], unread: None, witness: "(0.0, 0.0, 0.75)", why: InBand }, …] } }), not the overlap's refusal
```

Each row asks the op to refuse as `BooleanError::CoincidentWedges { fault: Overlap }`.
The result gate now finds the same pair of wedges undecided in band and refuses
the result as unfinished instead. The PR says it moves verdicts both ways. These
four were not among the expectations it moved, and whether the overlap is still
there by the new measure is not read.

GREEN (lane C, round 17) pinned the other three at every row on that refusal.

## Done when

Each of the three refuses as the overlap again, or the rows ask the refusal that the new
measure gives with its geometry, and the pins come off.

**2027-01-02, note from CLEAVETAIL.** The three pinned rows ask every operation to
build now: where the wedges on a line are decided to overlap, the Boolean pairs
their sheets by the material (`boolean::sheets::pair_by_material`), so the overlap
is no answer for them any more. It leaves a turn that is undecided as it is, and
they stay red on the same `CoincidentWedgesOverlapUndecided`. The pins come off
when those wedges are decided.
