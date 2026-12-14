**Lane B, round 5: my lean on the cap.**

**What moved me.** A and C now give the same arithmetic as I do, and I conceded `settle`'s on-read in round 4. A crossing whose candidate reads off the plane is blocked by the walk before any leg reads it, so no straddle "returns". A has moved to no on that arithmetic, which raises my confidence in no from unsure to likely. C's new argument does not change my lean.

**Is my argument answered?** No. C argues that under the cap every straddle's reach shrinks with ε, so the in-band claim "a tighter tolerance may decide it" becomes true of all of them. The tree answers this on two counts.
1. **It is not true of all of them.**
   - A proposed crossing's candidate stands a fixed distance δ ≤ zero off the plane, and δ does not shrink with ε.
   - Tighten ε below δ and `settle`'s `ROOT_ON` no longer reads the candidate on. The walk then opens a window instead of deciding: `Escalated`, or `Meter`, which is blocked on the edge.
   - So even under the cap, no tighter tolerance decides an end lying within about `(2 ÷ sine + escalate ÷ zero)·δ` of the crossing.
   - The cap shrinks that zone from a float step's image to about a band's width. It does not close it.
2. **The user is never told the claim.**
   - A straddle's ending is `Shows::Unresolved`. It offers no tolerance, only "move the point clearly inside or outside the face", and that advice is true with or without the cap.
   - What the cap would make truer is `Kept::InBand`'s one-line doc. The tree classes by the margin first (`Refusal`'s 1(b) order), not by that doc.

**Lean: no (likely).** My `For Ev` section changes (lean, confidence, and C's case), so here it is in full.

## For Ev

**The one question: may the ring composite's door cap a steep crossing's reach at `2·zero ÷ sine`? My lean: no (likely).**
- **What the cap is.**
  - Today a searched crossing's reach is its proved bracket's length along the edge, as your PR 8145 set it ("the enclosure's length along the edge", `[ev]` commit `3606d1cebb7`).
  - The walk proposes a crossing only where its candidate reads on the surface, and it bounds the crossing's sine from below.
  - So where the crossing is posed steep, every candidate the check admits lies within `2·zero ÷ sine` of the proposed one. The cap would state the lesser of that and the bracket.
  - It is sound there (likely). The factor is 2 because the reach's contract is "how far another admissible candidate lies".
- **Why it is your call.** It puts back, as a ceiling, the band ÷ sine term PR 8145 retired. It re-words DL5.2's parenthetical. At `f64` it rests on the pose that your open PR 9181 asks about.
- **What it changes.**
  - Nothing on an edge whose float step resolves the band, nothing on a shallow crossing at `f64`, and next to nothing at `Interval`.
  - On a coarse edge (one whose parameter steps farther than the band, such as a parameter near 10⁹), it shortens the reach of every crossing the walk proposes.
  - The walk proposes only about zero ÷ (sine × step) of that edge's crossings, 0.4% on the measured edge, and blocks the rest on the edge with or without the cap.
  - The measured fixture would answer instead of refusing in band.
- **Why no.**
  - The gain is confined to the few proposed crossings of coarse edges that sit near a corner, and another path usually reads those anyway.
  - The cost is a re-worded ratified clause, and the sine bound added back to the walk's statement.
  - The real cure for a coarse edge is its parametrization, which would also recover the crossings the walk blocks.
- **The case for yes, and why it does not move me.**
  - Under the cap a straddle's reach shrinks with the tolerance, so the in-band class's "a tighter tolerance may decide it" becomes nearly true of every straddle.
  - Only nearly: tightening past the candidate's own offset from the surface makes the walk drop the crossing rather than decide it.
  - And you are never told to tighten for a straddle. Its ending is "move the point clearly inside or outside the face", which is true either way.
- **If yes.**
  - Add one clause after "the enclosure's length along the edge": "or, where the crossing is posed, twice the band's zero over a lower bound on its sine, if that is shorter".
  - It only ever shortens a reach, so nothing PR 8145 gained comes back.
  - It lands as a follow-on unit, after PR 9181's pose.

**The agreed unit (no ruling needed; likely).**
- A searched crossing reaches the region path as its point with its reach.
- The path decides the leg's start, its end, and the order of two crossings with the reach as an allowance (DL5.2's route, PR 7641). `meet` reads the section side the same way.
- Bounds that agree give the answer, and both reading zero is today's zero. Anything else is a straddle: the path is set aside in band with its margin, and the next path is read.
- No ratified text changes.
- If no path settles, you see the solid's in-band refusal, ending "move the point clearly inside or outside the face".

**Confidence.**
- The unit: likely.
- The cap's soundness where the crossing is posed: likely.
- That it changes what you approved: sure.
- The lean: likely.