A section that leaves a vertex along two opposite rays no longer leaves a refusal behind, so a box over it can certify.

## What was wrong

Where several sections leave one vertex, `star::order` puts their directions in order round it. It first reads which side of the first direction each other one is on, as a sine. It asked that sine to be nonzero. Where it is zero the two are on one line, and the code went on to ask whether they run the same way or opposite ways, which is the answer. But the zero had already gone on the record as an escalation, and stayed there. A leaf with an open escalation does not certify, so no box over such a vertex could, however thin. The nominal at `f64` left it open too.

The least case is an L cut by a plane that passes the edge at its inner corner and goes on into the solid on both sides.

## What changes

The sine is decided, and its zero stands on the record as the answer that it is, once, at `f64` and over a box alike. What is handed on is that reading (`OneLine`). It becomes a refusal, under the same name and margin as before, only where nothing orders the two: a tie rule that says nothing, or two directions along the first that read opposite each other. A sine in the band refuses and stays open, as before.

The same holds for two directions that run the same way and are ordered by a tie rule (`Turn::Along`), which left a refusal behind too.

**No order changes.** The first three documents below record as many verdicts as before. Every tie rule that the order is handed answers by a reading that is on the record, or refuses:

- the split's, and the pierce ring's of one pierce's two directions: by their bends, `tied_germ_turn`. A zero there refuses, and so does a face with no bend to read.
- the pierce ring's of two pierces: by the partners' order, the readings of `strut_order`.
- a strut's two directions: no tie rule, so it refuses.
- two cuts of one sector: by the sides that they lie beside (`beside_order`), which reads each by name.

A box is decided zero where every member is, and not by a sample, so one that is opposite at some members only stays open.

## Measured

| Document | `Side` readings open at the nominal before | Now, over a box |
|---|---|---|
| The L | 2 | closes over ±1e-3, its members' whole records |
| Three wedges that touch on a line in a slab's top, met with the slab | 4 | closes over ±1e-6 and ±1e-3, its members' whole records |
| A slab less two of those wedges | 9 | closes over ±1e-6, its members' whole records; over ±1e-3 a different reading stays open, `LinkRead::Wedge` |
| A slab less a V-block and two wedges, through the driver (another branch's row, `a_ridge_between_two_grooves_certifies_whole` at 7c3e998d74d) | 10, as that branch counted them | certifies in one leaf over ±1e-6 and ±1e-3, with only this change put on that commit |

## Rows

- `a_cut_through_an_inner_corner_certifies_over_a_box` (slow set, 2.0 s) and `three_wedges_on_a_line_in_a_slabs_top_certify_over_a_box` (slow set, 8.1 s): the first two documents, box against three members, whole records.
- `opposite_germs_order_with_nothing_left_open`: two pairs of opposite directions order with no escalation, and two along one direction that nothing orders refuse by the same zero, on the record once.
- `a_box_that_is_opposite_at_some_members_stays_open`.

## Runs

Hosted, fast sets, on this head, main 070f3ba4009 in it:
- `geom-core` + `geom-brep` + `topo`, 13,930 tests: no red at the default ε, at 1e-6 and at the least.
- `sweep`, `editor-core`, `mesh`, `pncad`, `step-export`, `step-import`, `stl`, `verbs`, 8,651 tests, and `viewer` + `pncad-py`, 1,833: no red at the default. Not run at the other two.

Here: the five rows at 1e-9, 1e-6 and 1.37e-12, and clippy on `topo`, pass. The two document rows are red with the cure taken out.

**Not run**: the slow sets.

## Tracker

Closes `boxfinish/three-wedges-touching-on-a-line-in-a-slabs-top-leave-the-germs-side-open-over-a-box`.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWYY8tg9x7H9WHUaMx
