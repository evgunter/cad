# PR 11174 at `38a672ecf`, against `e3f2b080819`

**NOT CONFIRMED.** Everything I reported as lost before builds again. Three things that `e3f2b080819` builds are still refused. No volume is wrong.

**What was lost, first, as you asked:** all mended. The 8 degree scene in 24 orders at the three ε; the sheared scenes at 0.15 and 0.19 (0 lost of 636 at each ε); the short edges (0 lost of 2,682; I did not repeat the 20ε ones, where nothing builds on either commit); my row at the three ε.

## Findings

**A. MAJOR. The extra record makes the next operation refuse.** As in my early word: two adjoining 5 degree ramps, a bar and a prism on a block, then one more operation with a plain block.
- **Correction to that message:** 20 orders reach this step, not 24: the 8 with the extra record and 12 without. In the 8, 48 of 224 operations are lost, 6 of 28 in each. In the other 12, all 336 answer alike.
- **Row:** `an_edge_that_ends_on_a_faces_corner_leaves_no_record_that_it_lies_there`, branch `splice/review2-11174-extra-record-row` (`96d1e512f`). Red at your head, green at `e3f2b080819`, at the three ε.
- **How often:** 20 of the 3,785 ordinary results at 1e-9 hold a record more than the old commit's: 5 degree ramps in two scenes, 3 degree ramps in one. I tried the further operation on one of the three scenes.

**B. MAJOR. An edge that crosses the plane at a side, and runs at a small angle to that side, still refuses the carry.** I sheared the scenes along the seam as well, so that the edge meets the side at any angle. At 3 degrees to it, 1e-9: 16 lost of 1,768, at sines of 0.05, 0.1, 0.15 and 0.19. At 0.15 it refuses at 1e-6 and 1.37e-12 too.
- **Traced, at 0.15:** `dives_in` asks for the cell's place before anything has asked whether a part of the edge rests on the plane. The cell is the 73ε from the side to where the edge is decided off the plane; at 3 degrees its middle is 1.8ε from the side, in band. Yet no part rests here (6.7ε each).
- **A suggestion:** ask `rests` of each part first, and `dives_in` only where one does.

**C. MAJOR. The same crossing at a sine of 0.1 or less is held, and the result is then refused as interference.** `ResultInvalid { TouchInterference { Edge, Face } }`, or `FaceThroughEdgeWedge`.
- At 18 degrees to the side: 6 lost of 1,768, at 0.05 and 0.1, 1e-9. One more at 3 degrees comes under this, 2 operations. It holds at 1e-6; at 1.37e-12 at 0.05, and not at 0.1.
- **Traced, at 0.05:** the edge's 20ε on the one side of the side are long enough to rest, so the carry lands a record there. The gate then reads its sides, and the edge goes through. The old commit had no such record.
- A and C are one matter: a touch at a slight angle becomes a record that nobody made. As long as the carry makes records by that rule, some later step refuses on them. It might ask more than the gate does: land a record on a pair only where the edge has an end decided on the plane at both ends of the stretch, or where the old pair had the same carrier. I have not tried either.

With the walls leaning along the seam by half as much as across it (63 degrees to the side): 0 lost of 1,768.

## Your other questions
- **2. The half-way point: held.** In 50,638 single touches over the three ε, many with a second side crossed within some ε of the plane, no record was held whose run misses the face. Eleven draws at 1e-9 and 1e-6, and three at 1.37e-12, came up as true rests called stale, with the counts per sine that I had before at 1e-9. I looked at those earlier: they graze a side or end beneath the face, and the old commit says stale too. I did not sort out by hand which touches the half-way point itself answered.
- **Unread touches** that the old commit calls stale: none left at a sine of 0.195 or more, 25 of about 1,400 at 0.18, 229 at 0.1, 381 at 0.06 (1e-9).
- **3. A silent "stale": none found.** The whole census found nothing in any of 5,725 ordinary results. A record on two edges: yes, A.
- **4. Held at the three ε:** no dive held, the 18 and the older dives refused, true records as before with the same two in band, thin plates 0 lost.
- **5. `VertexReadTwice` is the old commit's.** At 0.15 and 0.19 the 32 are the same operations on both. In the scenes sheared along the seam your head has none that the old commit has not; 16 of the old ones now end as B or C instead.
- **Ordinary scenes:** 6,480 operations over three draws and the three ε, 0 lost. Twelve disagreed with my volume on both commits: my sum stopped at x = 3.5 and a ramp reaches 3.6. The gap is exactly that piece.

## What I did not run
The full suites, `editor-core`, `sweep`, `clippy`, the two slow rows, the bars. The angled crossings ran whole at 1e-9 only, with single poses at the other two ε. The extra record's further operations ran at 1e-9 only, besides the row.

Started 20:17 UTC, ended 21:24 UTC, 2026-12-25. Tokens, from my own transcript up to a minute before this message: 19,027 output, 48,216 cache writes, 8,649,850 cache reads, 26 uncached input. Nothing was posted on GitHub but the branch.
