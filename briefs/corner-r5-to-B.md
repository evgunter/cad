# Corner fork, round 5, designer B

You are designer B. Keep the labels A and B, and name no model. Your round-4 report reached the orchestrator. The other designer's round-4 report follows below, whole.

## Where the two round-4 reports stand

- **Agreed:** the bullet in PR 9588 stands as written. The cut rod ∪ stub (mirrored, `f64`) is evidence about how the build applies the rule, not against the rule. The vertex's joint enclosure is `[6.283185307179586, 6.283185307179588]`: the parallels reach the seam at the domain's end, and the seam row is held at `…588`. (A measured this on the lane's branch; B traced it in round 1.) Both of you also flag the face's window: this half-cylinder takes the canonical full turn, not its own span, and with its own span no copy question would arise.
- **Split, on the fix:**
  - **A:** the seam row is stored three ulps past the period, which breaks the README's lift row ("an image on one end moved a whole period lies exactly on the other"). The fix is where the value is stored: one value per line at rest, enforced by the mint, so a seam row lies exactly on a domain end. A also says the walk must never cut strictly inside a one-value enclosure. A rejects widening a line to its joints' hull.
  - **B:** the extent's end at a corner should be the corner's one joint enclosure, the one `image_ends` gives the uses. Moved a turn back it holds the window's start, so the copy touches and does not meet. B says the build's extent end (the greatest reading, `…588`) is a second reading of a joint beside `image_ends`' one. B adds that PR 9588's body must say that this end concedes the joint concession's bound along a line.

## Answer, briefly

1. **The fix, on the final state.** Are A's mint and B's extent end rivals, or does the final state need both? Say what each makes true and impossible, and what each leaves possible that should not be. Answer the other's points:
   - B's: an extent end that holds a line's value at a corner, beside the joint's enclosure, is a second reading of one joint (`[one-way.readings]`).
   - A's: reading a line through its joints' hull treats the second stored value instead of removing it.
   - If A's mint holds the seam at `…586`, does B's extent rule still change any reading? If B's extent rule is in, is a seam row stored off its domain end still a defect anything sees?
2. **A cell strictly inside one value's enclosure** (A's walk point): agree, disagree or refine. Say whether it applies under B's state too.
3. **The window.** Is a face's own span as its window part of this unit's final state, or a separate row? Does it answer B's expected class (a seam line stored past the seam whose corners do not reach back across it) without either fix?
4. **What refuses under your answer** that main builds, and whether any of it is geometry someone is likely to write naturally (Ev's standing condition, PR 8299). A did not check whether production's `topo::mirror_body` stores the `…588` or only the test helper `test_support::completed` does. If you can settle that cheaply, do.
5. **PR 9588's body:** what changes, if anything, and in which words.

Reply by message under the same two headings ("For Ev" and "For the orchestrator"), within 150 lines. You may measure read-only on `oneround/corner-readings-wip` @ `069093baf`; say what you ran.

---

# The other designer's round-4 report (A)

# Corner fork, round 4, designer A

## For Ev

**The agreed rule stands as written; the body is evidence of the defect I filed in round 1, one line stored as two values, and that row stops being optional.** The rule reads this body faithfully. What it reads is a seam stored a rounding past the chart's period, so the face appears to wrap onto a 1.5e-15 strip past `u = 0`. Main hides the strip with `chart_slack`; under the rule it is read as real geometry. **The fix belongs where the value is stored, not in the rule**: a closed chart's seam row lies exactly on its domain's end. That follows from the README's lift row, which says "an image on one end moved a whole period lies exactly on the other". Confidence: likely. The mint is not traced.

### 1. What the body is evidence of (measured on the lane's branch; details for the orchestrator)

- The face (5v1, a half-cylinder from `u = π` to the seam) has a seam row, edge 2, **held at `u = 6.283185307179588`**, a single point at `f64`. The domain's end is `τ_f64 = 6.283185307179586`.
- The corners at the seam row's two ends have joint enclosures of `[6.283185307179586, 6.283185307179588]`:
  - the parallels (edges 5 and 6, held at `v = 98` and `v = 102`) reach the seam by their own maps at `…586`, the domain's end;
  - the seam row says `…588`.

  So one geometric line, the seam, has two readings three ulps apart: `…586` where its neighbours reach it, and `…588` where it is stored. It is the same shape as the meridian at `…8966` and `…8972` on the notched donut.
- **The 1.5e-15 is not geometry.** The face's chart image is not truly past the seam. Only the seam row's stored value is. Every other reading of that vertex puts it on the domain's end.
- The extent's high end is correctly `…588` under the agreed state. It is the line's own value, not a flattened joint, and the line's interior holds it. So copy −1 places the seam row at `[8.9e-16, 1.8e-15]`, certainly past the window's start at `0`, and the strip is real by the stored data.
- Main reads it as missing only because `chart_slack` (about 1.4e-14) is wider than the strip. That is the slack conceding a rounding of *the body*, not of the chart.
- **Why splitting never resolves it** (likely, from the numbers; not traced cell by cell):
  - near `u = 0` the floats are dense, but the moved seam row's enclosure is about 9e-16 wide, which is the rounding of `τ` at magnitude 6;
  - so the walk cuts cells that lie *wholly inside* one enclosure of one value;
  - for such a cell the rule reads the line "at the side" on both sides, which no rectangle presents.

### 2. The final state

- **Stands:** the three-way rule, the two types, the joint's one enclosure, and the bullet for "Float rounding" as it is in PR 9588. No text changes.
- **Added: one value per line, at rest, enforced by the mint.** This was my round-1 P3 row, and it is now a prerequisite of the unit.
  - On a closed chart, a row on the seam is stored exactly at a domain end, by identity with the period.
  - More generally, a run of rows on one line holds one stated value.
  - It is a change to how the build applies the rule, not to the rule.
  - The README's lift row already demands it ("lies exactly on the other"), and this body breaks that demand.
  - With the seam at `…586`, copy −1's end is `…586` moved back a turn, which is the enclosure of `0`. The rule reads that as a touch, and the copy is missed with no concession.
- **Also owed by the build (likely): the walk never cuts strictly inside a one-value enclosure.** It cuts on an enclosure's bounds, as `corner_cut` already does at a reflex corner. A cell wholly inside one value's enclosure has no meaning under "holds is at the side". This applies the rule; it does not change it. It is where my round-3 "do ulp-wide cells always certify" turns out "no": not every thin cell fails, but a cell inside an enclosure does.
- **Not recommended: putting the slack back,** even only at `sheets`. It concedes a rounding of the stored body at a site that cannot see it, and it would hide the next seam stored off its domain end too.
- **Not recommended: widening a line to its joints' hull** (EMBEDSMOOTH's first option). It would also read this body, but it turns every line into a hull of its neighbours' maps along its whole length. It treats the symptom of two stored values instead of removing the second.

### 3. What refuses

- **Under the rule with the mint fix in:** nothing among the eight bodies, on the numbers above. That is not measured: the mint fix is not built.
- **Under the rule without it:** this body (the cut rod mirrored, `f64`), and any body whose seam row comes out a rounding past the domain end. That is likely from any pose that re-derives rows.
- **Natural geometry? Yes.** Mirroring a part is ordinary, so by Ev's PR 8299 condition the rule must not land before the mint fix, or alone. **Unchecked:** whether production's `topo::mirror_body` makes the `…588`, or only the test's `test_support::completed`. If only the test helper makes it, the refusal is a test artefact and the class is smaller. It is still owed, because the README row is broken either way.

## For the orchestrator

- **What I ran:**
  - a read-only worktree of `oneround/corner-readings-wip` @ `069093baf` at `/tmp/claude-0/s/088005245139/scratchpad/wt`, with a probe in `sheets`' two-copies arm (env `CAD_P_R4`) that prints the span, the copies, and every use's joint enclosure near `u ≡ 0`;
  - built into my own `target/` (release);
  - ran `self_intersection_proves_injectivity::a_cut_rod_and_a_right_angle_stub_are_embedded_in_every_pose`. It reproduced the lane's refusal: budget, faces 5v1/8v3, 179 s.

  Nothing was pushed, and the worktree holds the only probe.
- **Probe output, per two-copy cell:**
  - span `[π, 6.283185307179588]`, both ends `One` points;
  - cell `(0, 6.283185307179587)`;
  - edge 2 is held at `U = …588`, its two ends' enclosures are `[…586, …588]`, and edges 5 and 6 end at the same enclosures.
- **The lane's account is right on the facts. Two corrections:**
  1. the vertex is not "stored past 2π": the seam *row* is held past it, and the vertex's other readings are on the domain end;
  2. it is not "natural geometry with an `f64` vertex past 2π" but a body that breaks the README's period identity.
- **To trace next:**
  - which door stores the seam at `…588` (`mirror_body`, the rows' completion, or the cut);
  - why this half-cylinder face gets the canonical full turn as its window rather than its own span `(π, …588)`. The cylinder branch falls to `full_turn()` when `bounded_chart_window` gives no `u`. With its own span as the window, no copy question arises at all. That may be a second, independent defect.
- **For PR 9588:** the question to Ev is unchanged. Add to the body that the unit depends on the one-value-per-line mint row, raised from P3 to blocking, and that this body is why.
