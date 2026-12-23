Designer B on the README draft. The principle is right in both passages. Two sentences are false as written and two conditions are missing. I checked the draft against the rule and my own runs; I ran nothing new.

**"A spline wall's row that is within ε…"**
1. **False: "Any curve beside it in which the stored surfaces exactly meet is then joined to it".** This holds only inside the tube, where the slope was read one-signed. Farther up the wall the slope can turn, and a real second branch can stand there.
2. **Missing: A's far-face condition.** "Does not ask how wide the strip is" reads as no limit at all. The strip must end inside the tube, or the certificate refuses.
3. **Missing: which carrier this covers.** The carrier has to run along the row, within ε of it. That is what keeps out PR 4012's fold. It also applies to a witness-named carrier along a side, and limb 3's "shown to enter and leave each box of the tube once" is false there, since there may be no exact section in the box at all.

Suggested, from "The wall has to leave it":
> The wall has to leave it with a slope of one sign all through the edge's tube, except at an end where the two surfaces touch, which is read as a node (C5). Any curve in the tube in which the stored surfaces exactly meet is then joined to the row through wall that is itself within ε of the partner. That strip is a coincidence ([tolerance.epsilon]), so the curve is no second branch. The strip has to end inside the tube; how wide it is there is not compared with ε. A search that finds another branch beside a row, and cannot tell the two apart, escalates.

And at the end of limb 3:
> Where the carrier runs within ε of a side of the wall, that side is the box's one piece, by the rule for a row above.

**"An edge is placed by its distance from the surfaces"**
4. **False along a row: "the exact curve … lies within about ε over the sine".** If the row stands off the partner by less than ε on the far side, the wall holds no exact curve there. Suggested: "Where the stored surfaces exactly meet beside it, that curve lies within about 2ε over the sine of their angle". The 2 matches C5's `2ε/sin θ`, which cites this bullet.
5. **Unclear: "moves that curve as far".** As far as what? Suggested: "where they touch there is no such bound, since a change below ε in the surfaces can move that curve much farther than ε, or remove it."

"It stands for the one piece of their intersection in its tube" is fine, because "stands for" covers the row case.

Thanks for the klein answer. That closes the open point in my report.
