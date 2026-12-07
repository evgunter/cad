## For Ev

**Decision: the agreed sizing change stands unchanged.** The cap is a width, turn·(N + 1)/N², rounded up and applied once. The correction adds a second change that is not a question: the chart lane must read a face's corners and window from the loop's lift, as `[one-way.places]` already requires. That is unit 6's own work, not something to put to you. Confidence: `likely` on both.

**(1) The correction is right in substance (`likely`).**
- I read three things in the tree:
  - `trimmed::trim_polygon` → `loop_polygon` evaluates each stored image at its chord parameters, ends included. The lattice window in `tessellate_trimmed` is the min and max of those points.
  - `topo::pcurves::Lift::joint_point` states that a corner where a row meets a column is "the meet of the two lines they hold fixed … no end of either image is read".
  - DESIGN `[one-way.places]` names the lift as the one place for "every window, hull and winding … and every joint's chart point", and adds "a second place for any of them is a defect".
- `crates/mesh/src` calls neither `joint_point` nor `Lift::window`.
- So on the hemisphere the −2.2e-16 is the mesher's own second statement of where the loop sits, not the builder's rounding. Both first reports' premise ("no read can be exact; the rounding is the builder's") is wrong for this body. I did not see the debug print, so the stored `ChartLine { V, 0.0 }` is the reviewer's report. `sure` on the code path, `likely` on the body.
- **One part of the correction I doubt:** that `Lift::window` would answer exactly today (`unsure`). It boxes each row through `Pcurve::closed_form_span_box`, which answers only for `Harmonic` and `FocalSection`, so it returns `None` for this face, whose rim is a `ChartLine`. On a harmonic row it boxes the map over the span, so the seam meridian's end may well bring the same dust. `joint_point` is exact at the held-line meets. The window the lift owes has to be built from those meets.
- **What the hemisphere is evidence of:** a `[one-way.places]` defect in the chart lane, in addition to the cap. It is not a counterexample to the cap diagnosis.

**(2) The agreed final state does not move. It now rests on different evidence.**
- **What still shows it:**
  - The filed edge row: two builds of one fillet slit whose *stored* spans are π/2 and π/2 + 5 ulp. That rounding really is the builder's, and no reader can undo it.
  - The retired curved lane's read of a quarter turn plus 5.6e-14.
  - The structural argument, which needs no measurement. Any window the kernel computes rather than holds (a solved intersection, a non-iso image, a ring) carries rounding. A constant sitting at the round fractions of a turn puts the commonest designed windows on a count's edge.
- **What no longer shows it:** the hemisphere. The donut is untraced, so it counts for neither change.
- The cap change and the lift read each fix the hemisphere alone. Each is still needed for cases the other misses. `likely`

**(3) A second final-state change: one reader of a face's place in its chart.**
- **The chart lane takes its corners and window from the lift.**
  - Polygon corners come from `Lift::joint_point` and `exit_point`, not from an image evaluated at its end.
  - The lattice box comes from a lift method for the window that is exact at held lines. Either `Lift::window` is made total over held-line rows, or the box is the hull of the joint points plus each image's interior extent.
  - `trimmed::on_their_rows` re-decides a singular point's chart `v` on the mesh side. That is the same kind of second place, and it likely retires into the lift's joint decision (`likely`; I did not trace its every case).
- **Whose it is: unit 6's own, and not a question.**
  - The unit's scope already reads "a loop's place in its chart … after this unit each is stated once" and "every boundary reads its stored row".
  - `[one-way.places]` is ratified.
  - Reading corners off image ends leaves the unit's own claim unmet.
- **Order of work:** land the cap row first, then the lift read inside unit 6. After that, re-run the base-against-head table on the hemisphere boss and the donut to see which change accounts for which difference.

**(4) The text put to you: no change in substance.**
- The README's cap line, the `[mesh.sizing]` bullet and "8 pieces a turn" stand as proposed.
- One word in the bullet sharpens: two builds may differ by one piece where their **stored** geometry differs by a rounding, not where a reader re-derives what the body holds.
- Nothing else is now yours: the lift read is required by text you already ratified.
- The decision document should drop the earlier sentence that no read of a window can be exact.

## For the orchestrator

- **Correct the premise in the `[ev]` PR body:** the hemisphere is the chart lane's own read, and the stored-span edge row is the evidence that carries the cap change.
- **To check before unit 6 builds on the reviewer's claim:**
  - `Lift::window` answers `None` for any row that is not `Harmonic` or `FocalSection` (`Pcurve::closed_form_span_box`). The window the unit needs does not exist yet as a lift method.
  - Whether `harmonic_span_box` evaluates the map at the span's ends. I did not read it.
- **Possible topo work:** whether a total, exact `Lift::window` (held lines exact, other rows from their maps) is a topo change belonging in unit 6 or its own row.
- **Untraced:**
  - The donut's (−π/2, +2.2e-16) window. If it is the same end evaluation, it goes to the lift read too.
  - The spindle totals.
  - The lemon wedge, which stays with unit 6.
