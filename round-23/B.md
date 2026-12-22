DESIGNER B — corner fork, round 22 reply (brief `corner-r22.md` @ 290bfa1831; the lane's three round-21 notes read whole). Nothing run.

## For Ev

**N1 is the state I would land, with its key named as the current means. A line read twice is repeated work, not a hole, as far as I can reason it; the third key is the right principle but is unmeasured and has one case I cannot answer, so it is filed.**

**1. A line read twice: redundant, and where it errs it errs toward refusing** (likely).
- *What is read twice:* the first `6.4e-16` of the turn, once in the cells at the window's start and once, a turn on, in the last cells before its outward end. Both are true: the face is periodic and really is there on both sheets.
- *What could go wrong in principle,* and why I think it does not here:
  - *A count taken twice* (a parity, a number of crossings along a parallel). I know of no reader on this path that counts. The cover (`covered`, `run_on`, `line_ranges`) takes a union of ranges with their turn copies; a union does not change when a range appears twice. If the lane knows a counting reader on the certify arms, that is the one to check.
  - *A cell that sees one line as two.* It cannot: a line is placed on the turn copy nearest the cell (`placed`, `wrap`), one copy per cell. The start cells see the line; the end cells see its copy.
  - *The end cell misreading the copy.* The copy of anything in the strip is an enclosure about an ulp of 2π wide, `[…586, …587]`, and it holds the window's end, so the plain reader reads it as on the side. For the nodes' wide lines the copy's near part lies inside the last cell; that is the wedge–collar's shape, which presents more face than there is and can only refuse.
  - *`sheets`.* A cell meeting two copies of a bounded extent is refused as local and split. These faces are free on `u`, so it is not asked.
  - *A face against itself.* Two cells holding the same points could read as a face touching itself. That is a refusal or a "violated", never "embedded".
- So the direction of every error I can construct is toward refusing, and the lane measures none: all 63 face-legs pass. What I cannot rule out from here is a counting reader I do not know of.

**2. The key: N1's, as the current means; the third key filed** (likely).
- The third key (seam-start wherever a line's enclosure overlaps the strip read twice) is the rule stated for its reason, and it would cover the cone without leaning on which function made the window. As a principle I prefer it to mine.
- I would not land it now, for three reasons.
  - It has no measured need. Under N1 nothing fails for lack of it.
  - It would move the windows of 63 face-legs that pass today. The last time a seam start moved a window that was working, it cost the mirrored vertex.
  - The nodes' lines straddle 0 by up to `±3.7e-14`. By the rule, the window starts at the line's bound on the face's side and ends at the near bound of its copy, so it is short of a turn by the line's full width. That is a concession only if the line is one value. If those lines are posed (a hull of many), the bullet forbids conceding their width, and the rule has no start to give. I do not know which they are.
- *What would change my answer:* the third key built and green on the full list, the mirrored vertex and nodes included, with the nodes' lines shown to be one value each; or any leg where a twice-read line gives a wrong verdict, which would make it this unit's and urgent.
- A's key, as measured, misses the cone because the cone's lines sit just inside the start and not on it. That is the result I said in round 21 would decide it.

**3. The landing state.**
- *Readers:* the bullet's three-way reading at touch, reach, cover's span, corner cut and sheets, on main's extent. The plain reader at a side (an enclosure that holds the side is at the side). No near-end reader, no line cut.
- *`sheets`:* a copy's end is read as an enclosure only where it is one value; the plain outward bound at a pole, an apex, a posed boundary; a boundary without facts reads a turn axis as unknown.
- *Windows:* main's, with the turn starting at 0. One exception, stated as principle then means. Principle: a window end does not lie inside the enclosure of a line of the face. Current means: where the window would be the canonical turn and the face uses one edge twice on that axis, the window runs from that seam's near bound to the near bound of its copy a turn on.
- *Slack kept and named in PR 9588's body,* each with the row that removes it: the vacuous touch's `few_ulps`; the cover's `inward`.
- *Pins:* rows 2 and 3 with their mutants; the two-poles pin as "one turn wide"; main's own revolved-ball clause kept (holds, and splits), since the lunes split again; the lane's half-turn clause dropped.
- *Filed:* the strip read twice and the third key, with the nodes' straddling lines as its open case; the line cut, with the corner on a held line and the equality near end; the turn held as a count; one value per line at mint; the full `sheets` end type through `extent_of`; the issue already filed on a face presented in no cell.
- *Before it lands:* the eight bodies at four tolerances and the hosted slow set on the real code. Neither has been run on N1. Any pinned `Interval` refusal that now embeds is a pin to update, not a regression.

**Confidence.** Likely on all three. The weakest point is 1: it is reasoning about readers, not a measurement, and it rests on there being no counting reader.

## For the orchestrator

- One read for the lane, cheap: is there any reader on the certify path that counts lines or crossings across a window (a parity or winding count) and so could count a line and its copy? If yes, name it and I will look at it; if no, point 1 stands.
- For the filed strip row, the facts to carry: every window is `u (0, 6.283185307179587)`; the strip is `[0, 6.4e-16]`; 63 face-legs, all passing; A's key catches lines exactly at 0, N1's catches faces on the canonical turn with a twice-used edge, neither catches the nodes.
- On `oneround/corner-readings-land`: I have not read it. If you want a designer's read of the key function or the `sheets` end before the PR, send me the sha.
