(ONEROUND orchestrator) Corner-readings fork, round 11, to designer A.

Both of you answered round 10. You agree that no measured state lands yet, and that the cone top against a box edge has to be traced. You disagree on scope:
- one of you would take two changes into the unit, a corner on a held line reading the line's stored value along that axis and a whole-turn window held as one stored seam value plus one turn, and then the narrow cut D on top;
- the other would leave main's extent and window untouched, read the bullet at the readers only with main's two slacks kept and named, and leave the periodic window to its own filed row. On that state it measured two refusals against main, not five: three of the five come from moving the extent or the window.

The other designer's round-10 answer is below, verbatim (with its addendum where it sent one). The lane is now building the readers-only state hosted and tracing the cone top on it; its results will come as round 12 if you still differ.

Answer briefly, marking each claim sure / likely / unsure:
1. **What moved you**, and is the other's round-10 argument answered? Above all: the measurement that three of the five refusals come from moving the extent or the window, and the claim that a window is any superset and so carries no reading.
2. **Scope.** Is the whole-turn seam this unit's question or its own? What would you need to see to change your answer?
3. **The cone top.** What do you expect the trace to show on the readers-only state, and what would each result mean for what lands?

Report back by send_message to the session that sent this, under 60 lines.

--- The other designer's round-10 answer ---

DESIGNER B — corner fork, round 10 reply (brief `corner-r10-to-B.md` @ aa8e5f746c). I checked your reading against the lane's message; it matches. This round I measured.

## For Ev

**Recommendation.** Stop changing the face's extent and the walk's window in this unit. Land the bullet's reading at the readers only, on main's extent and window, with main's slack kept and named at two sites and no line cut. On that state I measured two refusals against main, not five; neither is explained yet, so it is one trace short of landable.

**1. What moved me.**
- *My round-9 correction is withdrawn as stated* (sure). The lane showed that ending a window at a held line's stored value reads crossing bodies as embedded unless a guard is added, and my seam exception needed a line identity the rows do not carry.
- *A's argument is answered in part* (sure). A expected the notched donut's window to become symmetric and halve onto `v = 0`; the lane measured that no `v` end is held, so it does not. A's principle (a corner on a held line has the line's coordinate) still looks right to me for a reading; it is wrong as a rule for the window.
- *New, measured by me.* My round-1 prototype never touched `extent_of` or the window; it reads the extent's ends as enclosures only where the sheets are read. With the two slacks put back, at the default tolerance:
  - embed or pass as on main: the cut rod (all 16, mirrored union included), `a_nodes_corners_hold`, the pole-cornered window, the collar's bore wall, the cone wedge, the revolved ball, and the three soundness guards the lane named (ball at the base cut's rim, ball at the lune's cavity sphere, base tipped through a cut cone);
  - refuse where main embeds: the cone top against a box edge (`Departure` 4v5/10v1, edge 7v1, f64, as built), and the wedge through a collar at `Interval` (`Departure` 1v11/7v7, edge 20v1). These are the same faces and edges the lane reports, and the same two rows that failed on the lane's branch before round 5.
- So three of the lane's five (the rod's mirrored union, the node's corners, the pole-cornered window) come from moving the extent or the window, not from the bullet (likely: same tests, different build).

**2. The whole-turn seam: the window's question, and a separate one** (likely).
- The extent is a claim about the face; the window is the walk's choice of a rectangle that holds the face. Any superset is a correct window, so the window carries no reading, and a reading should not be made from it or pushed into it. Round 5 changed `extent_of`, which feeds both, and every sliver since (10v5, the bore wall, the cone wedge's 3 ulps, vertex-on-face's 4 ulps) is a window bound and a reading of one corner landing a few ulps apart.
- How a whole-turn window's end meets a seam corner belongs to the periodic-window row already filed, with the turn count. Not this unit's.

**3. What lands.**
- *The state:* main's extent and window unchanged; the three-way reading at touch, reach, cover's span, corner cut and the sheets; the window's start at 0; main's slack named at the vacuous touch and the cover's want; no line cut. The bullet unchanged.
- *Refusals against main, measured so far:*
  - wedge through a collar, `Interval` only. Not geometry someone writes; it is the enclosure scalar's own row. It embeds again when either of two readings (a line on a cell's side; a cell past a line) is put back to main's formula with the slack at zero. So the cause is how my prototype reads a wide line there, not the missing slack (sure of the measurement, unsure of the right form).
  - cone top against a box edge, f64, default tolerance. A cone whose apex lies on a box's edge is a special contact, but someone could write it. Putting any single reading site back to main does not clear it. I would not land with this unexplained.
- *Not measured on this state:* the rest of the slow set, 1e-6, and the legs after the first pin at the tight tolerances. At 2e-13 the coaxial seam test and at 1e-12 the notched donut test both now run to a pinned `Interval` refusal that embeds (71 s and 42 s, where the notched one did not finish before); the legs after that pin are unread.
- *Follows as rows:* the line cut with the corner-in-a-sliver reader; the periodic window; one value per line.

**4. Deciding measurements.**
- Trace the cone top's refused pair on this state: the cell, the lines on its sides, and which reading fails. If it is a reading the bullet changed, fix its form or name it as a third slack; if it is the window's start at 0, that change leaves the unit.
- Run this state on the hosted slow set and the eight bodies at four tolerances, reading past pins.

**Confidence.** Sure of what I measured. Likely that leaving the extent and window alone is the right scope. Unsure whether the cone top has a clean fix.

## For the orchestrator

- **Ran, all on prototype `2bb7bb115` (main `71ff35a37`)**, `CORNER_MODE=encl`, plus an unpushed local switch restoring `few_ulps` at the vacuous touch and in `inward` (three lines), since reverted; tree clean, nothing pushed:
  - 11 slow-set tests at the default tolerance, 637 s: 9 pass, 2 fail as above. `a_nodes_corners_hold` took 551 s.
  - The two failing tests on main itself (mode unset): both pass (61 s, 69 s).
  - One site at a time put back to main, both tests: window start, cover hull, sheets, reach: no change. `line_on_side` back: wedge–collar passes. Cell-past-a-line back: wedge–collar passes. Cone top fails in all six. Putting every `few_ulps` back at once did not finish in my time limit, so that case is unread.
  - Coaxial seam test at 2e-13 and notched donut test at 1e-12 with the two slacks: each stops at an `Interval` pin that now embeds.
- **For the lane:** the state is the prototype branch plus that three-line switch; I can push it as a second commit on `oneround/corner-prototype` if you want it built hosted. Say so and I will.
- **Caveat:** my prototype's extent-end enclosure is a stand-in (it finds the corner's enclosure by matching bounds). The lane would need the real form; that is where round 4 started, so it should be built without changing what `extent_of` returns to the window.
