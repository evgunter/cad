# P0: a rest whose shared area is not read finishes with no finding

Common brief: `briefs/implementer-common.md`. Evidence: `briefs/reports/review-pr-10977.md`, findings 1 and 10; its probe is `briefs/reports/review-pr-10977-probe.rs` (`own` and `ref` for finding 1, `arcs` for 10), an example of `sweep`. A PR of its own, off main, in front of PR 10977's fix pass. File the P0 row first. Full review.

## The defect

Two bars at rest across each other, flush at a corner, each seat face of 67 segments. The pair's region door refuses at `WITNESS_SEGMENT_CAP` (128). `opposed_area` (`crates/topo/src/census.rs`) answers `Meeting` or `Unread`, and `planar_face_pairs` leaves the pair to the sweeps in both cases **without a finding**. The body finishes at `Tier3Prime` with eight lower cells recorded and no face pair. `Held::apart` (`boolean/ops.rs`) looks for the face pair's record alone, so a union that joins the bars elsewhere builds one solid with the seat left in it as a crack: 150 faces for 148, area 120.711 for 118.711. With 64 segments each it refuses, `TouchesItself`, as it should.

This is DESIGN `[failure]`, "A cap decides whether there is an answer, never which", broken by a reader that swallows the refusal. The aligned arm beside it does it right: `found.unread.push(…)`.

## What has to hold

**Two opposed faces on one decided carrier whose shared area the census does not read never finish in silence**: the pair is either recorded as the rest that it is, or it is a finding that carries the region door's own refusal.

Ask in this order, and send me the answer before you build past the first:

1. **Who refuses if every `Meeting` and `Unread` becomes a finding?** Count over the fast sets of `topo`, `sweep` and `editor-core`: the pairs, by the region door's refusal (the cap, an arc, a shared boundary, an escalation), and the bodies that finish at `Tier3Prime` on main and would not then. A pair that already has a finding gets no second one.
2. **`Meeting` is a decision**: the interiors meet, on one carrier, facing each other. Is that already enough for the face pair's record (`area_record`, the positive area of definite width that a rest asks)? If the reading holds a point clear of both outlines by more than the band, it is. Then the pair is recorded, a disc or a fluted plate at rest reads as one, and nothing refuses that need not. If it is not, say what is missing.
3. **What stays unread is a finding**, with the cap's own words where a cap is the cause (it names its factor since `WitnessSegmentCapExceeded` does). Do not raise 128 to make the row pass.

## The second half

`Held::apart` rests on the record alone. Finding 10: three tools with true arcs have findings at the census and no record, finish at `Tier3`, and a union still builds the cracked solid without a word. Does the mend above close it (a record where the interiors are decided to meet)? What is left of it, an operand with an unread contact between the two solids that the op joins, should refuse at the op, or be handed on as a finding of the result. Say which, by what the op does with an operand's findings today; if it is more than a few lines, it is a row (P1) and a second PR.

## Rows

The two bars at 64, 67 and 84 segments, at rest and united: the same answer on both sides of the bound, or a refusal that names it. The slab less the tool, which says "a kernel defect; report it" today. The arcs. A mutant for each arm of `OpposedArea`.

Before the merge: the fast sets of `topo`, `sweep` and `editor-core` at the final head, and `step-import`'s, whose door runs this census.
