## For Ev

**Decision: the correction is right, and it splits the work in two. The hemisphere is a defect in how the chart lane reads a face's corners. That fix is unit 6's own and is not a question for you. The cap change stands as agreed, but on narrower evidence and as its own row after that fix.** Confidence: `sure` on the read defect as far as reading the code allows; `likely` on still moving the cap.

**(1) The correction, checked by reading.**
- My first report said, marked `sure`, that no read of a window can be exact and that the rounding belongs to whoever built the body, with the hemisphere as its example. On that body this was wrong, and I had not traced it.
- `trimmed::loop_polygon` evaluates each stored image at every chord parameter, both ends included (`image.eval(ts[idx])`), and the lattice window is the box of those points. So a corner is read off an image's end, through its map.
- `topo::pcurves::Lift::joint_point` answers a corner where a row meets a column as the meet of the two values those images hold fixed (`Lift::corner`), reading no end. Its doc names itself as the place "every reader of a corner reads it".
- DESIGN `[one-way.places]` gives a loop's position in its chart one place, the lift, "and every joint's chart point", and says a second place is a defect. `crates/mesh/src` calls `joint_point` nowhere.
- Not checked by me: that the stored rim holds exactly 0 and that the dust comes from a seam meridian's end (the reviewer's print), and that `Lift::window` is exact. It is a hull of enclosure boxes, and I did not read their arithmetic.
- **What the hemisphere is then evidence of:** a second statement of a joint's chart point, in the lane unit 6 makes the only one. It says nothing about the count rule.

**(2) The agreed final state: unchanged in content, changed in standing.**
- What it rests on now:
  - The filed edge row. Two builds of one fillet slit store edge spans of π/2 and π/2 + 5 ulp, and an edge's own chord count reads that stored span. The lift cannot make it exact: the span is the carrier's parameter interval, which the builder computed. I read the row's table and did not re-measure it.
  - The structure. The cap is the one constant step, and it divides the windows designs produce.
  - The tree's three costs of a cap applied inside the step functions. These never depended on the hemisphere.
- It is still needed after the read is fixed (`likely`). On that slit the face would read a window of exactly π/2 and lay 2 rows, while its edge chords 3 under a cap of π/4. That is the filed row's symptom, face and edge disagreeing. Under the moved cap both give 2.
- It no longer carries unit 6's acceptance. If the donut traces to the same read, which its window (−π/2, +2.2e-16) suggests (`unsure`), no measured face case is left behind the cap change. Only the edge case remains.
- Order matters. The read fix lands first and the table is re-measured. Landed first, the moved cap would hide the read defect on exactly these bodies.

**(3) The second change: a face's corners are read from the lift.**
- Final state: the chart lane's polygon takes each traversal's end point from `Lift::joint_point` and `Lift::exit_point`, and evaluates images only at interior chord parameters. The window is read from those corners.
- It is unit 6's own, and plainly right. The unit's row says it reads "the face's place in its chart from the stored lift" so that each thing is "stated once"; its 2026-11-14 note is this same defect on a seam column ("the stored lift has exactly and the walk re-derives as dust"); and `[one-way.places]` already decides it.
- It will not make every window exact. Where two images meet on one line, or an image holds no line, the lift's answer is the image's value there. That is why the cap change is not made redundant.

**(4) The text put to you.**
- The README's cap line, the `[mesh.sizing]` bullet and "8 pieces a turn" are unchanged.
- The cap line has to change whichever way the value goes: its stated reason, angle unwrapping, belongs to the walk unit 6 deletes.
- What must change is the case made for them. The claim "no read can be exact" comes out. The evidence stated is the filed edge row, one measured stored case, plus the structural argument. You may reasonably want the table re-measured after the read fix before ruling on the value.
- Nothing else becomes yours from this, with one possible exception I could not settle. `trimmed::on_their_rows` moves a pole vertex's chart points onto the pole's row by a band decision, where `[one-way.places]` says a joint's chart point is the image's value there. If that is a second statement, the cure may be a third case in that clause, which would be yours. It belongs on unit 6's row, not here (`unsure`).

## For the orchestrator

- **Provenance.** The `[one-way.places]` sentence ("An image stores the line it holds and its map along it, never its ends") was written by `0af698df45c` (2026-11-15, "the IsoLine representation, weighed (fork 271) … a corner is the lift's"). It came from a weighed fork, not passing text. I read no PR thread.
- **What I verified and what I did not.** Verified by reading: `loop_polygon`'s end evaluation; `Lift::corner`, `joint_point` and `exit_point`; the DESIGN row; no call from `mesh`. Not verified: the body's stored values on the hemisphere, the donut's cause, `harmonic_span_box`'s exactness at ends.
- **For the read fix's implementer.**
  - `flatten_traversals` drops each traversal's last point, so only entry points enter the polygon, except at a singular vertex, where the last is kept. `joint_point(i)` is the entry of row `i`, so the change is small but touches the singular case.
  - A ring's lift is re-read in a moved gauge (`Lift::read_from`); corners must come from the placed lift, not the stored rows.
  - A spline chart's crease snap (`Creases::snap`) runs on evaluated points today. Check it still sees the corner.
- **Sequencing.**
  - Read fix in unit 6, then re-run base against head.
  - Trace the donut and the untraced sphere, torus and spindle totals against the fixed read.
  - Then the cap as its own row, measured on the filed slit pair, with the cap moved on both sides of any lane comparison.
- **The two designers.** I have not seen the other designer's reply to this addendum. My position on the two points that were open is unchanged by it: ceiling over `turn·(N + 1)/N²`, applied once in the angular count.
- **Rows.**
  - `a-quarter-arcs-chord-count-sits-on-the-capped-steps-ceiling-edge` is now the cap change's whole measured basis; its P3 is about right.
  - `trimmed::reach_graded`'s `span <= FRAC_PI_2` reads the same polygon box. The read fix removes the dust on a held-line window there too, but the threshold still sits on a designed window for a stored span. Its own row stands.
- **My error, for the record.** I gave `sure` to a claim whose supporting case I had flagged as untraced in this section. The confidence should have been `unsure`.
