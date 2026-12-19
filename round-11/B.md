DESIGNER B — corner fork, round 11 reply (brief `corner-r11-to-B.md` @ 6f55146132). The state's sha was sent: `oneround/corner-prototype` @ `86914329a`, run as `CORNER_MODE=encl SLACK2=1`. Nothing new run this round.

## For Ev

A and I are closer than the brief's summary suggests. We agree on the form of the one window change that matters; we differ on how much else enters the unit with it.

**1. What moved me, and is A answered.**
- *A's turn window and mine are one proposal* (sure). A: a whole-turn window starts at the seam's stored value and runs exactly one turn. I proposed the same in my addendum, independently, for the cone top. I take A's reason for it over mine: one stored value plus one turn cannot collapse, where two stored ends can.
- *A's "corner on a held line" is what main's extent already does* (likely). Main's `extent_of` ends a moving row at the overlap with the held row, so the hull ends on the line. Round 5 removed that; A's change 1 puts it back. Leaving main's extent untouched and adopting A's change 1 are the same state for the extent. The cut rod, which first seemed to need the wider end, embeds in all 16 legs on my state because the sheets read a copy's end as an enclosure; the extent itself did not have to move.
- *A's condition 3 is met in part, and I should say so plainly* (sure). A wrote that if the cone top and the wedge–collar fail on main plus the bullet with no window change, the bullet itself refuses natural geometry. They do fail on my state. It is not quite "no window change": my state starts the turn window at 0 where main starts one step below 0. But putting that back alone did not clear the cone top, and both starts are above the seam's `−1.96e-17`. So the honest statement is: the bullet, on main's canonical turn window, refuses the cone top. Main's slack was covering a window that ignores where the seam is stored.
- *"A window is any superset and carries no reading"*: A does not dispute it and uses it (any start is sound where the face has no seam). It stands (likely).

**2. Scope.**
- *I change my answer in part* (likely). The cone top is natural geometry at the default tolerance and refuses on the readers-only state. So the unit cannot land on readers alone. The seam start (a whole-turn window begins at the seam line's stored value, one turn wide, its far end read as that line's copy enclosed a turn on) is this unit's, if it measures sound.
- *What stays its own row* (likely): holding a window as a count plus a value, a face's own span under a turn, and the row allowance that made the seam window's `3.01e-15`. None is needed for the far end to read "holds".
- *What stays out of the unit, against A* (likely): the narrow cut D. It fixes two bodies only at tolerances near the floor, it has refused natural bodies at the default tolerance in every build so far, and the two named slacks cover those bodies meanwhile. A would add it on top; I would land without it and file it.
- *What would change my answer:* if the seam start fails a soundness guard, or the cone top's trace shows a different cause, the window leaves the unit and a third named slack takes its place. If D on A's corrected state refuses nothing main builds across the slow set, I would take D in and drop both slacks.

**3. The cone top's trace on the readers-only state: what I expect, and what each result means.**
- *Expected* (likely): a cell whose side is the window's start at 0, with the seam line `−1.96e-17` read as certainly past it; and at the far end a strip one ulp wide between the line's copy and the window's end. Two readers, one at each end, which is why reverting one site at a time cleared nothing.
- *If so:* the seam start lands in the unit; rerun the 20 legs and the three ball guards on it.
- *If instead one reader has the wrong form for a line at a side* (as the wedge–collar does on my build: it embeds when either of two readings goes back to main's formula with zero slack): fix the form; no window change is needed for that body. I expect the lane's own types may not share my prototype's fault there (unsure).
- *If the mirrored leg alone still refuses* (the seam stored at one ulp past `−π` and at `π`): that is one line stored twice, the mint's; one leg, to pin and bring to you with the row that removes it.
- *If the cause is none of these:* then the bullet refuses a natural body for a reason neither of us has found, and the unit stays open until it is.

**Confidence.** Sure that readers-only is not landable as measured. Likely that readers plus the seam start plus two named slacks is the smallest state that is. Unsure until the lane's trace.

## For the orchestrator

- Round 12's one measurement, in order: the cone top's trace on `86914329a` (the pair 4v5/10v1 at edge 7v1, as built, f64: the cell, the seam line's value against each of the cell's `u` sides, and which reader refuses); then the seam start built on that state, on the cone top's 20 legs, the wedge–collar, and the three ball guards.
- The wedge–collar deserves its own print (which end of a wide line `line_on_side` and the cell-past-a-line reading take at `Interval`); it is likely my prototype's form and not a design question.
- My prototype's sheets reading uses a stand-in to find a copy end's enclosure. If the lane builds the readers-only state from its own types, the comparison that matters is that `extent_of` and `window_of` return what main returns.
