---
id: the-offset-doors-pose-words-claim-more-than-their-arms-prove
kind: issue
title: the offset doors' pose words (parallel, grazes, share a line) claim more than their arms prove
status: open
opened: 2026-12-19
priority: P3
cost: M
---


Filed by the ONEROUND orchestrator from the design fork on the definite-sign scoping's §5 Q2 (`[ev]` PR 9594; the designers' reports are on `analysis/design-fork/oneround-sine-claim`). Under PR 9594's clause, an arm a reader acts on as where geometry stands is a claim over the extent it is used over. One that only lets a formula divide is a licence, and its refusal names no pose. Four places in `crates/topo/src/` read an arm as geometry that no claim proves, or word a licence's failure as a pose. None was seen on a natural body. They belong with the offset doors' unit (U5, its offset half).

1. **`offset_axial.rs` `meeting_lines_hold` (the `offset_axial_meeting_line` decision).**
   - What it does: the skip "parallel over the scope's reach, the pair meets in no line inside it" acts when `sine · reach` reads within ε.
   - What is wrong: where both caps lie within 2ε of one plane (|g| ≤ sine·reach ≤ ε, with g the caps' stand-off), the meeting line can lie inside the reach. The pair is not decided `AllZero` either. Nothing proves what the skip acts on, so by PR 7948's "Where none of the claims a verdict acts on is proved, the reading is in band" it is owed in band.
   - A second fault: the skip reads one sine for both poses while g moves with each cap's offset, so a pair outside the sliver at rest can enter it once moved, unread.
   - Fix (designers' form): if |g| − sine·reach is definite, no line lies inside, so skip. If |g| + sine·reach reads Zero, the pair is one plane to the band, so skip. Otherwise take the licence and the feet, or read in band.
   - Also here: the reach is the operand's, and an outward offset grows the region past it.
   - Exactly coplanar caps read g = 0 and sine 0, and still skip.
2. **`offset_together.rs` `solve_planar_corner`.**
   - It escalates on the first in-band triple of carriers, although a later triple may resolve the corner. A Zero triple moves on, and an in-band one should too.
   - Its final refusal says the carriers "share a line or a plane", which no claim proves: the determinant's failure is a licence's failure, and names no pose.
3. **`offset_derive.rs` `CornerVerdict::Graze`.**
   - Its Display words a tangency that is proved only from below (a licence that failed).
   - step-import's `root_along` reader "decides on it as on a graze".
   - The words go, or the graze is proved at the swing as a claim (as `cap_pair_corner` does).
4. **`offset_derive.rs` `analytic_root`.** The line × plane closed form escalates in band, while the Newton path serves an iterate's in-band or Zero read as a typed graze. One reading should hold for both, and an iterate's read is a selection, not a claim about the edge.

**Row.** For 1, two caps within 2ε of one plane, not decided `AllZero`, with their line inside the reach: in band on the head, skipped on the base. For 2, a corner whose first triple is in band and whose second resolves.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
