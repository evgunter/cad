---
id: an-edge-that-runs-past-anothers-end-keeps-its-sheets-there
kind: issue
title: Where an edge of one operand runs past the end of the other's along one line, their sheets are not exchanged, and the result refuses CoincidentWedges Overlap
status: open
opened: 2027-01-02
priority: P1
cost: H
refs: [a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges]
---

`boolean::sheets::pair_by_material` exchanges two half-edges that run one way
and end together. Where the material asks an exchange of two edges and one runs
on past the other's end, `census::sheet_pairs` (`end_together`) makes none, and
the result gate refuses `CoincidentWedges { fault: Overlap }`. It is a typed
refusal of an answer that is defined, and no wrong body.

Two wedges touch along `x = y = 2`, one over `z ∈ [0, 1]` and one over
`z ∈ [0, 2]`, and a box that holds both is cut by them. Along the lower half four
sheets meet, and along the upper half two. Pinned by
`a_keel_on_the_floor_subtracts_as_a_slit::a_wedge_that_runs_past_its_neighbours_end_refuses_typed`.
Of 1,000 random pairs of unions and differences of lattice prisms (5,828 ops),
2 differences stand so, both on a line, beside 27 that the exchange builds. None
was found on a curve.

It takes only two blocks of different heights that touch along an edge, cut out
of a third together. These rows pin the same refusal:

- `topo` `records_cite_their_decision::cutting_a_touching_pair_out_of_a_slab_refuses_its_revert`:
  the blocks end at `z = 2` and `z = 1.73` inside the slab.
- `editor-core` `union_pinch_member_order`:
  `a_slab_holding_the_contact_refuses_to_be_cut` (the same pair) and
  `the_plate_against_the_joined_blocks_builds_in_every_op` (they begin at `0.3`
  and `0.27` inside the plate).
- `editor-core` `name_invariance`, the two history cases that `COINCIDENT_WEDGES`
  lists.

There is a way through today: cut by one block and then by the other. The second
cut meets one body, whose edge its own corner divides, and it builds
(`pierce_strut_at_a_pinch::the_staircase_and_the_plate_build_in_every_op`).

Why the long edge comes undivided: the reduction records the shorter edge's end
on it, a vertex–edge record, and does not split it there.

## Owed

Divide the longer edge at the other's end first, then exchange. The division is
of the result, before its records are carried, and the carry reads an input
edge's pieces in the operand's clone only (`Descendants`, `edge_pieces`): one of
the two has to change. Either the carry reads the divisions of the result's
edges, or the reduction splits the edge where the record puts the end.
