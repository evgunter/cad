A section that leaves a vertex along two opposite rays no longer leaves a refusal behind, so a box over it can certify.

## What was wrong

Where several sections leave one vertex, `star::order` puts their directions in order round it. It first reads which side of the first direction each other one is on, as a sine. It asked that sine to be nonzero. Where it is zero the two are on one line, and the code went on to ask whether they run the same way or opposite ways, which is the answer. But the zero had already gone on the record as an escalation, and stayed there. A leaf with an open escalation does not certify, so no box over such a vertex could, however thin. The nominal at `f64` left it open too.

The least case is an L cut by a plane that passes the edge at its inner corner and goes on into the solid on both sides.

## What changes

The sine is decided, and its zero stands on the record as the answer that it is, once, at `f64` and over a box alike. What is handed on is that reading (`OneLine`). It becomes a refusal, under the same name and margin as before, only where nothing orders the two: a tie rule that says nothing, reads zero or refuses, or two directions along the first that read opposite each other. There is one way out for every caller, `OneLine::ordered_by`, and it puts the refusal on the record once. A sine in the band refuses and stays open, as before.

The same holds for two directions that run the same way and are ordered by a tie rule (`Turn::OnOneLine`), which left a refusal behind too.

**No order changes.** The first three documents below record as many verdicts as before. What orders two germs on one line is the caller's:

- the split's, and the pierce ring's of one pierce's two directions: their bends (`tied_germ_turn`), on the record. A zero there refuses, and so does a face with no bend to read.
- the pierce ring's of two pierces: the partners' order, by the readings of `strut_order`.
- a strut's two directions: the order of their cuts, asked first, and else no rule, so it refuses.
- two cuts of one sector: the sides that they lie beside (`beside_order`).

**Three of these can answer with no reading of their own**, where main had an escalation behind them. `beside_order` answers zero unread where a cut runs beside no edge, or at a cone's apex. `tied_held` then goes on by which way each run leaves, or by its far end, and `end_before` by the struts' In and Out codes. They rest on codes, on places in the cycle and on which cell a cut is in. Each of those comes from a reading that is on the record already. By reading, no box can answer one of them otherwise than a member. The review looked for one too and found none, over 218 boxed scenes.

A box is decided zero where every member is, and not by a sample, so one that is opposite at some members only stays open.

## Measured

| Document | `Side` readings open at the nominal before | Now, over a box |
|---|---|---|
| The L | 2 | closes over ±1e-3, its members' whole records |
| Three wedges that touch on a line in a slab's top, met with the slab | 4 | closes over ±1e-6 and ±1e-3, its members' whole records |
| A slab less two of those wedges | 9 | closes over ±1e-6, its members' whole records; over ±1e-3 a different reading stays open, `LinkRead::Wedge`, a P2 row |
| A slab less a V-block and two wedges, through the driver (another branch's row, `a_ridge_between_two_grooves_certifies_whole` at 7c3e998d74d) | 10, as that branch counted them | certifies in one leaf over ±1e-6 and ±1e-3, with only this change put on that commit |

The review drew this against main besides: 1,392 operations at `f64`, with the same answers, volumes and verdicts; 200,000 drawn sets of 3 to 6 germs, none ordered wrong past the germs' own noise; and boxed scenes in which no member parts.

## Rows

- `a_cut_through_an_inner_corner_certifies_over_a_box` (slow set, 2.0 s) and `three_wedges_on_a_line_in_a_slabs_top_certify_over_a_box` (slow set, 8.1 s): the first two documents, box against three members, whole records.
- `a_line_flat_in_a_side_certifies_over_a_box` (slow set, 11.9 s): two bricks that touch along a line, united with a wedge that has the line flat in its side. It holds the half about two directions that run the same way: red with their refusal left on the record.
- `opposite_germs_order_with_nothing_left_open`: two pairs of opposite directions order with no escalation, and two along one direction that nothing orders refuse by the same zero, on the record once.
- `a_box_that_is_opposite_at_some_members_stays_open`.
- `germs_within_the_band_or_on_one_line_refuse_typed`: the split's refusal of two germs that coincide is on the record, once.

The slab less two wedges and the V-block have no row here. The first has one in `editor-core` for its names, and the second is another branch's.

**The same fault elsewhere.** The review named two other readers that take a rejected zero as an answer. A slit's tip is one, by run: 144 of the 211 splits and Booleans that build in the two slit suites leave its whole turn on the record as a refusal. It has a P2 row and is not cured here. The other, `zero_or` in `ring_path.rs`, was not run, and the row says so.

## Runs

On b6588982115, with main f563aab9b16 merged in:

- **Here**: the rows of `star`, `vtxfac`, both `insert`s, the two apex splits and the three boxed rows, the slow ones among them: 98 of 98 at ε 1e-9, at 1e-6 and at 1.37e-12. Clippy on `topo` with all targets, and the 87 gates, are clean.
- **Hosted, the fast sets at the default ε**: `geom-core`, `geom-brep` and `topo`, 14,831 of 14,831 (run 53326262247); `sweep`, `editor-core`, `mesh`, `pncad`, `step-export`, `step-import`, `stl` and `verbs`, 8,967 of 8,967 (run 53326291076).
- With main's refusal put back on two directions that run the same way, `a_line_flat_in_a_side_certifies_over_a_box` goes red. That was run before the merge.

## Tracker

- Closes `boxfinish/three-wedges-touching-on-a-line-in-a-slabs-top-leave-the-germs-side-open-over-a-box`.
- Opens `leafrecord/a-slab-less-two-wedges-that-touch-on-a-line-leaves-a-wedge-reading-open-over-a-millimetre` (P2) and `leafrecord/a-slits-tip-leaves-its-whole-turn-on-the-record-as-a-refusal` (P2).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_013QoYWWYY8tg9x7H9WHUaMx
