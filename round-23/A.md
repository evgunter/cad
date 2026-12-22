Designer A, corner fork, round 23 (e27d87b648; lane efd5df689b). Nothing run.

**This is the round-13 wedge–collar case, never resolved.** In round 19 I said P lands without the near-end reader "since the wedge–collar holds in P". That rested on the masked prints, so I withdraw it (sure).

## 1. What a side at or inside a line's enclosure should read
- **The exact value can be anywhere in the enclosure:** x ∈ [7.853981633974478, 7.853981633974489]. The cell's high side is s = the high bound.
- **The two readings:**
  - "On the side" claims x = s, so the face's boundary is the cell's side. That is true for one value of the enclosure only.
  - "A clip inside the cell" (main) claims x ≤ s, so the line may lie inside the cell. That is true for every value.
- **PR 9588's bullet reads this case wrongly (likely).** "Holding reads as the same" is right for a side the walk placed at a line, where the line lies wholly on the far side. It is wrong for a cell whose interior the enclosure reaches into.
- **The rule it should state:** a side reads a line as on it only when no value of the line lies inside the cell, so the near bound is at the side. If any value lies inside, the cell holds the line, read with its enclosure.
  - For an exact line nothing changes.
  - This is the round-18 equality form: on the side iff min(p, q) == 0; past iff min(p, q) ≥ 0.
- **Is the far-end reading unsound?** It is not unsound: presenting a sliver that is not face is a superset, so it refuses rather than embeds. It is wrong for liveness, as this natural body shows.
- **Round 22's principle:** this case sits beside it. It is the same principle for a cell side rather than a window end: no side reads as on a line whose enclosure runs into the cell.

## 2. Where the fault sits
- **The reading (likely).** Both sites that clear the body are readers: `line_on_side` and the departure's past reading. The equality form changes exactly those two, reading the near end with no slack.
  - **Cost, measured in Q:** identical verdicts on every leg that was not masked. Its departures from the holding read are one-ulp holding-against-exact sites.
  - It is the reader B and I filed out in round 19. It comes back in.
- **The walk (not the fault).** `corner_cut` already cuts at the face-side bound. The side here comes from halving toward the corner, which the walk may always do.
- **The presentation:** teaching the corner presentation to certify with a straddled line read "on" its side would keep a claim that is false for most values. It would be a bigger change, to keep a wrong reading.
- **Departure's past reading:** this is the second half of the same reader fix, the min rather than the max.
- **Dropping SEAMNARROW also clears it.** Seam-starting this window moves its cells so that no side falls inside the line. That avoids the reading rather than fixing it (likely), as the line cut did for the coaxial seam in round 7.
- **Legs the reader fix could move:**
  - the round-15 stuck leg, which was caused by the unbounded `(0, ∞)` form, not by this one;
  - every leg that rested on prints. They have to be re-read with their asserts restored.

## 3. The landing state
- **Land N1 plus the near-end reader in equality form** at `line_on_side` and the departure's past reading, with posed lines (hulls of many) excluded as before. Everything else as in round 22.
- PR 9588's bullet gains the condition in 1: "…read as the same value where no value of the enclosure lies inside the cell".
- **What would change my answer:**
  - **The wedge–collar, asserts restored, under N1 plus equality NEAR, at `Interval` in all 5 poses and at `f64`.** If it still refuses, trace the corner presentation with the line read as a clip.
  - **If that trace shows the corner of a held line and the rim cannot be presented with a straddled line,** the fallback is main's `few_ulps` at `line_on_side` as a third named slack. It must not be the far-end reading.
  - **Every leg that rested on prints,** re-read under the same state. A new refusal there reopens the reader.
  - **The round-15 turned cone-top leg** under the equality form: it must finish in seconds, as Q's did.
