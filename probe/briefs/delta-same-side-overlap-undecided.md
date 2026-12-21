# Delta read: an aligned pair whose area does not read is named (PR 9693), after its fix pass

You reviewed PR 9693 (`boxfinish/same-side-overlap-undecided`) at the frozen head `b27eb98244`. The fix pass is in. Read the delta to the frozen head **`187089470e043019ed4e88e58bafb0e618217235`**: hosted `gate ok` and closure are green on it.

Read the PR's body and comments first. The fix list it answered is `probe/briefs/fix-same-side-overlap-undecided.md` on `boxfinish/briefs` @ `66c541f5ca`; read it to see what was asked. `docs/prompts/reviewer-style-lane.md` still binds you.

## What the implementer reports

1. **One reading, and separation (M1).**
   - `aligned_area` is the one reading, shared by the census arm and `flush_pairs`.
   - Where the region door reads nothing, `faces_apart` (arm 1's reading) decides the pair is no overlap. Otherwise the area is unread, for its cause.
2. **A judgement call, made against the fix list's "every aligned pair whose area does not read is named".**
   - Two causes are named with no escalation to stand for them: an undecided meeting that may hide an overlap (`MayOverlap`), and a kernel fault.
   - Three causes are named only where a cell escalates, as an in-band pair is (`AreaUnread::named`): a thin meeting (`ThinInBand`), a reading not built, and a region search not made.
   - The reason given: naming those three regardless refused two honest bodies that pass on main, `split_through_an_apex::a_notch_floor_in_the_band_splits_sound` (`ThinInBand`) and `a_vertex_read_by_two_sector_passes::an_edge_through_two_blocks_glued_faces_builds_in_every_op` (`Unbuilt`).
3. **One classifier (M2).** `AreaUnread::of`, and one finding per cause (`area_unread_finding`), are shared with `flush_pairs`. A kernel fault keeps its own text, and a region refusal is `CensusUnsupported{ChartRegion}`. The meeting text now holds over a box and carries "Recourse:".
4. **One de-duplication.** `topo::with_flush_findings` serves both concatenation sites (`product.rs` and step-import's `gate3_findings`). It drops only a flush finding equal to one the census holds, with the faces in either order.
5. **Rows.** `row4_b` asserts its pairs, and its doc is fixed. Door 1 is read through one census `door_one`. Items 6, 7 and 8 are done: the opposed row is P1, and the README re-wording carries provenance `4bf43c91f0`. Item 9: no hit in `apart`, `held`, `opposed` or `same_side`.
6. **Measurement.**
   - The only bodies that gain a finding are your plug (2 pairs) and the same body in the step-import row. That held across topo census lib (631 rows), topo all (1122), step-import (451) and the editor-core at-rest/gather/census/flush slice (258).
   - Read apart by separation, so the unread record is lost and all pass: the brick in the hole, `separated_cubes` and `separated_edges`, `issue93_nested_islands`, `issue106` ×3, and four editor-core rows.
7. **Mutants.** All 9 in the body's table are caught.
8. **Filed.** `work/green/main-red-recourse-roster-reads-the-self-intersection-collapse-consts-as-undeclared-carriers.md` (P1). Item 10: both `coincidence_door` rows are red on main too, already held by GREEN's two-coaxial row.

## Claims to falsify

1. **The judgement call (item 2 above) leaves no route to "no overlap" for an undecided overlap.**
   - The unit's done-when is "no undecided overlap is read as no overlap".
   - A `ThinInBand`, `Unbuilt` or not-searched pair with no escalating cell is now unnamed, as on main.
   - Is each of the three causes one that cannot hide an overlap thicker than the band, or one that some other finding always names?
   - Build the body that defeats it if you can: an unread pair of one of those three causes, no escalating cell, with an overlap thicker than the band, that the census passes clean.
   - If the call holds only for some causes, say which.
2. **Separation is sound.** `faces_apart` deciding "no overlap" where the region door reads nothing never clears a pair that overlaps, at `f64`, `Interval` and `Sym` over a box. Check what "apart" means over a box that straddles contact.
3. **The classifier names the cause the arm read.** Each `Err` is read once, by cause, in both the arm and `flush_pairs`, and no cause falls into another's text. A kernel fault reads as a kernel fault.
4. **The de-duplication drops only an equal finding**: never arm 1's other findings on that pair, nor the only `MayOverlap` evidence `at_rest` reads.
5. **The measurement holds**, and the bodies "read apart by separation" are all truly apart.
6. **The mutant table holds.** Run what you need to believe it.
7. **Nothing the first review found is undone.**

## How to work and the report

As in your first review: frozen head, your own target dir, executed evidence where you can. Push any rows to the review branch you used (`boxfinish/review-ssov-weights-seal`), on this head. The report is:
- a verdict on the ladder;
- findings by severity, each marked DEMONSTRATED or BY-INSPECTION;
- what you executed;
- the rows you pushed.

Send it to the orchestrator `session_013QoYWYDafoXFXBkoDoWM5w` with the claude-code-remote `send_message` tool.
