# Moving corner, round 3: designer C

**1. The candidate means: agreed, with one sentence tightened.**
- In (ii), replace "where the corner is presented from the separator's own carrier on a plane" with:
  > "where the corner is the plane's own projection (`segment`, through the face's frame) of the listed edge's carrier at a parameter inside the span check 5 read".
- Why: check 5 bounds `|P(L(t)) − L(t)|` only for `t ∈ [t0, t1]`, and only through an orthonormal frame (orthonormal by type). The allowlist should name that spelling, not just "own carrier".
- The vertex-alone arm stays by value. There `q` is the stored vertex, so the offset is the end residual (D4 ¶2) plus the drop (check 5), which is a sum.
- I agree that under the candidate a sum never reaches ε by the shortcut.

**2. Text: it must change, it lands with the code, and nothing here needs Ev.**
- **Why it must change.** Today's means says the value of the implicit is read at the presented corner. After the unit, it would describe a read the code no longer makes where the shortcut applies.
- **Which side of PR 9181.** This is the "current means" side. The principle, "reads it as on a separator through it where its offset is decided within ε", is untouched. What changes is how the offset is decided: from the verdict instead of over the cell. It is also an instance of a ratified sentence already on the books, "reads tier 3's facts from its verdict and never decides one again". So it is not a second decision.
- **The sentence:**
  > "Today's means: where the corner is presented from the carrier the separator is built through, the part along that carrier is zero by the separator's construction and the rest is that carrier's offset off the face, which tier 3 decided zero at the band; elsewhere, the value of the separator's implicit at the presented corner, over its gradient's length, decided zero at the band."
- **Nothing for Ev to decide.** The final state (the family certified, lanes at the pair) is E12 and PR 8421, both already ruled.
- **Ev might be told, not asked:**
  - `injective` is now crossed at width, so the lift row's parked line is live.
  - B's "within ε" against "at the band" is a pre-existing inconsistency in the principle and its means. It is not this fork's. File it as an issue, not as part of this PR.

**3. If ask 11's corner is presented from 13v1.**
- **The decomposition:** `ψ(c) = n·(P(L13_e) − L13_e) + n·(L13_e − L14_e) + n·(L14_e − L14_mid)`.
  - The last term is zero by construction.
  - The first is bounded by check 5 on 13v1.
  - The middle term is two carriers' ends against each other, about two D4 end residuals, and the three terms together are a sum. The shortcut does not apply, and by the candidate the read stays by value.
- **The unit is then, in my order of preference:**
  1. **(a) Present the corner from the listed edge.** Where the separator lists one of the two-line corner's edges, `two_edges` takes the frame's origin `o` from that edge's `segment` end instead of from the loop's first edge. The middle term then disappears and the check-5 shortcut applies.
     - This is a presentation choice, not a new reading. Both origins present one corner and differ only by end residuals.
     - The rectangle `R` must still hold the face's part. I believe the frame's existing slack absorbs a band-scale shift (unsure; I have not traced `two_edges`' hold argument). The rows that pin it are the cross-edge must-refuse row and the parity rows.
  2. **(b) If (a) cannot hold, the door at this read.** Carry `T` values for both carriers' ends into the walk (PR 9639's `pair_vertices` shape) and read `n·(c − q)` through E12's door. It cures only where the two carriers' end identities cancel by normal form (likely for an extrude whose top lines are spelled from one profile vertex). Otherwise the read refuses honestly. This is the larger unit, and it is PR 8421's lane at the pair, started on one read.
- The measurement already dispatched decides which of these applies. Add one item to it: log which edge `two_edges` took `o` from (13v1 or 14v1).

**4. Confidence now.**
- The candidate means is sound: likely.
- The decomposition, and that the along-part is exact: sure.
- That the text lands with the code without Ev: likely.
- That ask 11 takes the 14v1 route: unsure, pending the log.
- That (a) holds in the cross-edge case: unsure.

designer C
