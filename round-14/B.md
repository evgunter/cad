DESIGNER B — corner fork, round 14 reply (brief `corner-r14-pin.md` @ 5914425f515; lane's `round13-build-1312.md` read whole). Nothing run. I read `sheets`' doc on main for question 2; I did not find which certificate fires at the root, so question 1 is conditional.

## For Ev

**My round-13 pin was wrong in one clause: I wrote "window" where the property is about the extent.** The lane is right that a lune's window is a whole turn on main. What is a half turn is the lune's extent, the copy `sheets` places it on.

**1. Is the root certificate sound?** Unsure, and it turns on one fact the lane can print.
- Both lunes' root cells are the whole turn, so nothing about the cells separates them. A root certificate must therefore rest on something else: either the two faces' extents (two half turns that, with the inner end, now meet only on the shared meridians), or a reading in space.
- If it rests on the extents compared across every turn copy, it is sound (likely): the faces lie on one sphere, on regions that share only their boundary.
- If it rests on extents compared on one sheet only, it could hold while a lune is read off its sheet: a lune placed a turn away is disjoint from everything. That would be the fault the pin guards, moved from the cells to the root.
- So: the lane prints which certificate arm certified the pair at the root and what it read (extents, on which copies; or a separation in space).

**2. Why the mutant reads the same** (likely).
- Two reasons, either enough. First, by the lane's own count no lune cell is presented, and `sheets` is called per cell, so the mutated code never runs on the root path.
- Second, even where it runs, a shift by a whole turn is no fault on a periodic axis: `sheets` tries every turn copy a cell can meet, so an extent moved a whole turn names the same set of copies. The mutant I implied was an equivalent one. That is my error, not a defect in the build.
- It is a defect only if the answer to question 1 is "one sheet only".

**3. The property the pin should hold** (likely).
- *The fault, stated without windows or splits:* a lune's extent is not where the lune is, so the lune is read as absent where it is present.
- *The pin:*
  - the verdict holds (as now);
  - for each lune, a point of its own face (its mid-meridian, at `u = π/2` and `3π/2` on the half turns as built) lies in that lune's extent on some turn copy, and lies in the other lune's extent on none;
  - drop `splits > 0`. It measured work, and the work is legitimately zero once the two extents meet only on their meridians.
- This reads the same on main and on round 13: the extent is a half turn on both, whatever the window is.
- *A mutant that kills it:* shift one lune's extent by half a turn, not a whole one (so it lands on the other lune's half). Clause two goes red at once. The verdict should go red too, since the two lunes are then read on one region; if the verdict still holds under that mutant, the root certificate is not reading extents across copies, which answers question 1 the bad way.
- *A second mutant, for the old symptom:* make one lune's extent empty. Clause two goes red; the verdict must not read "holds".

**Confidence.** Likely on 2 and 3. Unsure on 1 until the arm is printed; the half-turn mutant is also a direct test of it.

## For the orchestrator

- For the lane: (i) print the root certificate's arm and inputs for the lune pair on round 13; (ii) restate the pin on the extent as above and run the half-turn mutant on main and on round 13. Whether `face_extent` for a lune is a half turn on main is my reading of `sheets`' doc, not something I printed; if it is not, tell me what it is and I will restate the clause.
- Separately, the inverted pieces on the wedge's cylinder (a clip moving a side to the line at the cell's far end, width −1.57): the wedge passes, but an empty piece from a clip at the far end reads like a line taken on the wrong turn copy. Worth one line from the lane when the cone top's spin is traced, since that spin is on a turned cone and may be the same thing.
