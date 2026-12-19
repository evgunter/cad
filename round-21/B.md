DESIGNER B — corner fork, round 21 reply (brief `corner-r21.md` @ a63c6bf6c; lane's `round19-N-1744.md` and A's `round-20/A.md` read whole). Nothing run.

## For Ev

**The ulp-short turn is a soundness hole wherever the window does not start on a line, and I was wrong to confirm the pin against it. The inner end belongs only to a window that starts on a line. With that, A's key states the rule better than mine.**

**1. The ulp-short turn** (likely a hole; sure it must change).
- A window `[lo, lo + turn − ulp]` leaves a sliver of the face's turn that no copy of the window covers. Whether that matters depends on what is at `lo`.
- *Where the window starts on a line of the face* (a seam start): the sliver lies inside that line's own enclosure, a turn on. The line is read as the side of the cells on both sides of it, so a contact along it is read there. This is the concession the bullet names, and it is the case the inner end was built for.
- *Where the window starts anywhere else* (the two-poles face at `5π/4`, any window the walk chose for itself): the sliver is plain interior of the face. Something can lie wholly inside it: a plane through the axis meets a sphere or cone along one meridian, and this suite has such bodies (the bar on the meridian plane). A crossing there would be read by no cell. That is a hole in principle; I know of no leg that shows it.
- *So the end should be:* for a window that starts on a line, the near bound of that line's copy a turn on (the seam correction, as built). For every other whole-turn window, main's outward end, which covers the turn with at most an ulp read twice. Reading a strip twice is harmless unless a line sits in it, and then the window should have started on that line.
- *Under N:* the seam-started windows are already right. The fault is that N still applies the inner end to the windows it does not seam-start. That part comes out.
- *My round-20 confirmation of the pin:* I said a window an ulp short "holds" a turn. It does not, and the lane's pin was right to go red. The pin stands as "one turn wide: the start a turn on, as an enclosure, holds the end", and it now fails an ulp-short window on purpose.

**2. N or N′: A's key, if N′ passes the key legs** (likely).
- My key, "the window would have been the canonical fallback", names a code path. A's key names the reason: a line of the face holds a window end, read three ways. It is the same test the bullet makes everywhere else, and with point 1 it gives one rule: *a window end never lies inside a line's enclosure; where a line holds an end, the window starts at that line's near bound and ends at the near bound of its copy; otherwise the window is main's.*
- On the bodies measured the two keys should pick the same windows: all 30 cones, not the torus.
- *What would change my answer:* N′ refusing a leg that N holds. Then N lands with its key called the current means, and A's key is filed with that leg as its counterexample.

**3. The `sheets` end type: one cheap part must land here; the full form can be filed** (likely).
- The stand-in still treats a posed line's hull as one value. In `sheets` that makes a cell inside the hull read as missing the face, which is the unsafe direction, and posed boundaries are a production path.
- The part that must land: where the boundary is posed, or the end comes from a hull of many, the end is the plain outward bound and a cell meets the copy on any overlap. That is the bullet's type rule applied coarsely, and it errs toward presenting the face.
- The full form (each end's type carried from the row where `extent_of` found it) can be its own row, with row 3 pinning what is covered and saying what is not.
- `min_separation` reads windows without facts. The lane's fix reads the singular set from the surface, not from facts, so poles are covered there. Whether that walk reaches `sheets` at all should be answered before landing; it is one read of the code.

**4. The landing state, if the full list is green on it.**
- The bullet's three-way reading at the readers, on main's extent; the plain "holds" reader at a side; no near-end reader; no line cut.
- `sheets` reading a copy's end as an enclosure only where it is one value; plain bound at a pole, an apex and a posed line.
- Whole-turn windows: main's, except where a line of the face holds a window end; there, from that line's near bound to the near bound of its copy a turn on. No inner end anywhere else.
- Main's slack kept and named at two sites, the vacuous touch and the cover's want, each with the row that removes it.
- Pins: rows 2 and 3 with their mutants; the whole-turn pin as above; the old lune clause and `splits > 0` retired.
- Rows filed: the line cut with the corner on a held line and the equality near end; the turn held as a count; one value per line; the full `sheets` end type; the issue already filed on a face presented in no cell.
- Not yet measured on this state: anything. It differs from N by removing the inner end from non-seam-started windows, so it needs the full list, the eight bodies at four tolerances and the hosted set.

**Confidence.** Likely throughout. The one thing I would check first: with the inner end gone from the windows that are not seam-started, the revolved ball's lunes go back to main's window and should split again as on main.

## For the orchestrator

- For the lane, the state to run is N′ with one change: `CR_INNER` applies only inside the seam start. Key legs first: the cone top's 30, the mirrored vertex at both scalars, nodes, the two-poles face with its pin, the revolved ball, rows 2 and 3, the three ball guards.
- If a face has no line at either window end and a line stored just inside main's outward end (the cone top's step-1 shape without a seam), A's key should still fire through the line's copy at the start. If the lane finds a face where it does not, print it; that is the case neither key covers.
- I withdraw from round 20: "the pin holds on all three window forms".
