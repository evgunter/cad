DESIGNER B — corner fork, round 23 reply (brief `corner-r23.md` @ e27d87b648; lane's `wedge-cause-0103.md` read whole). Nothing run.

## For Ev

**The bullet's sentence "an enclosure that holds the value is read as the same value" is wrong as a general rule, and this body is the case that shows it. The rule should be: where the enclosure holds the value, a reader may claim only what is true of every value the enclosure holds.** For a cell's side that gives a definite reading, with no slack and no width test, and it is the one the lane's run Q already carried.

**1. What a side reads when it lies at or inside a line's enclosure** (likely).
- *What the exact value can be.* The line is one value `t` in `[a, b]`. Here the cell lies below the line and its side sits at `b`. So `t` is at the side or inside the cell, by anything up to the width (`1.1e-14` here).
- *What each reading claims.*
  - "On the side" claims `t` equals the side. That is true of one value in the enclosure, `t = b`. For every other value the line, and the corner it makes with the rim, lie inside the cell, and the corner is presented in the wrong place. The departure then cannot certify. It fails safe, but it refuses.
  - "A clip inside the cell" claims the face in this cell stops at a line somewhere in `[a, b]`. That is true of every value, `t = b` included (a clip that happens to lie on the side).
- *The rule for a side.* A line is on a cell's side only when no value of it lies inside the cell and it touches the side: its bound nearest the cell equals the side. If any value may lie inside the cell, it is a clip in the cell, read as its enclosure. If every value lies beyond the side, it is outside. "Past" reads the same end.
- *The bullet.* Three ways still: certainly before, certainly past, or the enclosure holds the value. But "holds" does not mean "equal". The bullet reads it as equal and calls the difference a concession of the enclosure's width. That is harmless when the width is a rounding and the reader's claim survives it; it is false when a reader builds a corner on it. The sentence should say that in the third case the reader takes the claim that holds for every value. For some readers that claim is "the same" (the reach's certain span and the cover's possible span are already this rule, one from each side). For the side reader it is not.
- *Against round 22's principle?* Beside it, and it shows that principle is a convenience and not the foundation. "A window end does not lie inside a line's enclosure" avoids the case by moving the side. The walk cannot always avoid it: a cut at a wide line's bound serves one child and leaves the other with the width inside it. So the reader has to be right when it happens.

**2. Where the fault sits** (likely).
- *The reading: this is the fault.* `line_on_side` and the departure's past reading both take the line's far end, each claiming something true of only some values. The lane's bisect agrees: putting either back to main clears the body.
- *The walk:* it puts the side at the line's far bound. A cut at the near bound would make this child right and the other child wrong. Not the place to fix it.
- *The presentation and the departure:* they refuse a corner they are shown in the wrong place. That is correct behaviour. Teaching them to certify it would mean accepting a corner known only to the line's width, which is the concession I would not make.
- *What the change costs:* the equality form is run Q's reader. The lane reported that Q differs from the plain reader at a few sites per leg (nodes 102, the wedge–collar 32, the cone top 7), all one ulp, with no verdict changed. But that report came from the probe where this test's assertions were prints, so every "no verdict changed" in it is open until the lane's re-read. The legs I would watch are those three and the notched half donut, where a line a rounding inside a side becomes a clip one ulp from the side.

**3. The landing state** (likely).
- N1 as listed in round 22, with one change: the side readers take the near end in equality form (on the side only if the line's bound nearest the cell equals the side; past only if no value of the line is short of the far side; posed lines as they are). I withdraw "the plain reader at a side" from that list.
- PR 9588's bullet changes as in point 1. That is ratified-text-in-waiting, so it is yours: the PR's diff and body should carry the new sentence and this body as the reason.
- *What would change my answer:*
  - if N1 with the equality reader, assertions restored, still refuses the wedge through the collar at `Interval`: then the clip presentation does not certify a wide clip near a side either, and the fault is deeper than the reader. I would then keep main's reading at that site as a third named slack and file the reader.
  - if the equality reader moves any leg that the plain reader holds (the cone top first): then the two readers conflict on natural bodies, and that is a question for you with both bodies named.
  - if the lane's re-read finds other legs that only passed on prints: each is a new case and the landing waits for all of them.

**Confidence.** Likely on the rule: it is the only reading here whose claim is true of every value. Unsure on the measurement, because the one run that carried this reader on this body was masked.

## For the orchestrator

- For the lane, in order: restore the two assertions; run N1 with the equality side readers on the wedge through the collar (five poses, both scalars); then the cone top, nodes, the notched half donut at the two tight tolerances, the mirrored vertex; then the full list. Report verdicts from assertions only.
- My own record on this point, so it is not lost: round 13 I proposed the near end; round 15 I withdrew it on a mechanism that round 18 showed was the lane's unbounded form, not the near end; round 19 I chose the plain reader because Q "changed no verdict". That last step rested on the masked test. The equality form I gave in round 18 is the reader I now recommend.
- A's cut for wide lines (round 15) is not needed for this: the line inside the cell is read as a clip, which the presentation already handles on main.
- I can read `oneround/corner-readings-land` at a sha if you want the side reader and the `corner_cut` doc sentence ("the presentation reads") checked against this.
