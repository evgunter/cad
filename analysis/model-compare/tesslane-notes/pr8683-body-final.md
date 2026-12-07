**Answered (Ev, 2026-12-07): all three as proposed. "merging now and then looking to decrease N sounds good!"** N stays 8 here; the least workable N is its own row, `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`.

**Merged with its code (2026-12-07).** PR 8686 built it on this branch and merged here, so the README and the code land on main together. In the README clause the constant is `MAX_ANGULAR_TURNS` (9/64 of a turn, derived from N = 8) and the sentence on who reads it follows the code as built: it is applied once, in `sizing::turn_step`, and an edge's carrier and a face's row read it from there. That is wording moved by the code; what the clause decides is as approved. With the cap put back at π/4 on the merged code, 6 of `mesh`'s 600 rows go red, each on a count (three written to hold the fraction; unit 6's boss on a donut, a quarter-turn funnel and a revolved band); `sweep`'s half had not concluded at the merge and its count follows in the thread. My comments of 2026-12-07 have the detail, with one correction: two doors on main do store a quarter turn one ulp long.

What follows is the question as it was put.

---

**Three things to decide, all in `crates/mesh/README.md`. Two designers weighed it and agree on all three.**

**Corrected 2026-12-07.** This page first gave a boolean's hemisphere (40 sphere triangles against 26) as its main evidence, and said no read of a window can be exact. Both are wrong for that body. It stores its rim exactly, and the stray −2.2e-16 is the mesher's own: the chart lane reads a face's corners off the ends of its boundary images, where DESIGN `[one-way.places]` gives every corner one place, the lift. That is a defect in unit 6 (PR 8613), is being fixed there, and is not a question for you. Both designers were sent the correction and keep the recommendation, on the narrower evidence below. The mistake was mine: an untraced cause went into the problem statement.

**1. The angular cap moves off π/4, to 9/64 of a turn (50.625°).**
The mesher never cuts an angle into pieces wider than a cap, and the cap is exactly an eighth of a turn. Bodies are built in quarter, half and whole turns, so at any coarse δ those windows are a whole number of caps, and the count is the ceiling of exactly 2, 4 or 8: the window's last bit decides between 2 pieces and 3.
- *Measured, one case:* two builds of one fillet slit store an edge's span as π/2 and as π/2 + 5 ulp. The second takes 3 chords where 2 serve, while the face beside it lays 2 rows. That rounding is in the stored body (the builder computed the span), so no reader can remove it. *(Added 2026-12-07: this was measured on PROFILE's unmerged tree, PR 7454, on 2026-11-23, not on main. On main the implementer found no door that stores a long quarter turn; what main shows is the curved lane reading a fillet band's quarter turn a few ulps long, 3 rows against the slit's 2 chords. See the comment of 2026-12-07.)*
- *By structure:* a window the kernel computes rather than holds (a stored span, a solved section) carries its builder's rounding. The cap is the one step that is a constant, and it sits on the fraction of a turn bodies are built in. A step solved from δ meets a whole-multiple window only by coincidence.
- *Measured after the ruling (2026-12-07), on the merged code with unit 6's corner read fixed:* with the cap back at π/4, three bodies of the `mesh` suite still do (26 triangles against 24 on a boss's sphere face, 420 against 358 on a quarter-turn funnel, 3 rows against 2 chords on a revolved band), besides the three rows written to hold the fraction; the `sweep` suite's count follows in the thread.

The proposed cap is derived from "8 pieces a turn" as turn·(N + 1)/N²: among the widths that keep a whole turn at 8 pieces, it puts every whole eighth of a turn furthest from a count's edge (1/9 of a piece either way). The count rule itself does not change, no ε is read, and no cell is wider than its step.
*Cost:* a coarse arc between 45° and 50.6° takes one piece fewer than today.
*Rejected:* a rounding slack in the ceiling (its size has no derivation); snapping the window with ε (`[tolerance.chordal]` forbids it); rounding the cap's count to the nearest eighth (a rim split into six 60° edges becomes a hexagon).

**2. One new `[mesh.sizing]` bullet:** a count is the ceiling of a window over a step, with nothing added; two builds of one geometry whose stored spans differ by a rounding may differ by one piece where a window lands on a count's edge; a constant that a window is compared with sits off the round fractions of a turn.

**3. Does 8 pieces a turn stay?** Both designers note nothing on the page fixes it at 8. This PR keeps 8; a different density is now one number.
*Where 8 came from (asked in the thread, 2026-12-07):* the mesh crate's first commit capped the step at π/4 with no reason; a doc a month later gave two (angle unwrapping along the boundary walk, and a closed rim of at least 8 chords). The structure needs only 3 or 4 pieces a turn, as far as I have read; 8 is how coarse a round thing may get when δ asks for nothing. The least N the certificates tolerate is not measured. I recommend keeping 8 here and deciding N apart.

**Not yours, per both designers:**
- The cap is applied once, where an angular window is counted, and the step functions return only what their theorems give (today the cap is applied inside seven step sites, one of which turns a NaN into the cap). This is being built on a branch stacked on this one.
- The corner read (unit 6, above).

**Order.** The corner read lands first, then the cap, so a moved cap cannot hide the read defect on the bodies that showed it. One designer had it the other way; I ruled it as sequencing. Nothing here merges until you answer.

The evidence, the reconciliation and the correction are in `work/tesslane/log.md` (the two 2026-12-07 entries on this branch) and in the unit's row, `work/tesslane/the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn.md`.

<details><summary>Designer A, reply to the correction (round 3), as written</summary>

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

</details>

<details><summary>Designer B, reply to the correction (round 3), as written</summary>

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

</details>

<details><summary>Designer A, the final state (round 2, before the correction), as written</summary>

**Decision: one state. The cap is a width, 9/64 of a turn, derived from 8 pieces per turn and rounded by the ceiling. It is applied once, in the one function that counts an angular window, not inside each step function.** On the rounding and the value the two of us now agree. On where the cap is applied we had not yet met when the other reply was written.

**(2) Rounding: the ceiling over `turn·(N + 1)/N²`. Plainly right, not yours to decide** (`likely`, close to `sure`). I withdraw my lean to the nearest eighth.
- I argued that the ceiling is the rounding of a bound and the cap bounds nothing. That was wrong. The structural claim is "a closed rim is a polygon of at least eight chords", and a rim is often several edges, each counted alone.
- Under the ceiling every edge takes at least `span/cap` chords, so a whole rim takes at least `2π/cap = 7.11`, hence 8, however it is divided. Under the nearest eighth six 60° edges make a hexagon.
- Only an upper bound on a piece's width survives being split, and the ceiling is what gives one.
- The other reply's reasons also stand: the only edge on a round fraction of a turn is at 202.5°, against every odd sixteenth from 67.5° up, and pieces stay under 50.6°, so the coarse picture stays close to today's.

**(1) Structure: the cap applied once, at the count. A plainly better final state, not yours to decide** (`likely`). The meshes are the same either way, because `ceil(span / min(h, cap))` is the same number wherever the `min` is taken. What differs is the code.
- Today the cap is applied inside the step functions, at about seven sites: `sagitta_step`'s vacuous branch, `ellipse_step`, `spiric_step`, three places in `sphere_grid_steps`, and `chart_table::lattice_steps`. The tree pays for that three times.
  - `torus_grid_steps` carries a long "Uncapped here, and the two consumers differ" argument, and a pin test (`torus_cap_regime_is_sagitta_capped`), only to show that a capped and an uncapped requirement coincide.
  - `cap_angular` turns a NaN step into the cap (`cap_angular_is_total`), a swallowed poison in a fail-loud kernel.
  - `sagitta_step` returns the cap where its own theorem says nothing, so a function named for a theorem answers with something no theorem gave.
- Applied once, a step function returns its theorem's step and nothing else, a NaN reaches `ceil_count` and refuses typed, and the torus argument and its pin are deleted, not re-derived.
- One consequence beyond renaming: the cone's row step reads the capped column step as a width today. It would read the realized column width instead, which is what its doc means by "square in 3-D". That moves cone-lattice bytes (`likely`).

**The final state.**
- *Code, `sizing.rs`.*
  - `PIECES_PER_TURN = 8` and `MAX_ANGULAR_STEP = TAU·(N + 1)/N²` (9π/32), with the margin derivation beside it.
  - One function, `turn_count(span, h)`: `ceil_count`'s refusals first, then `ceil(span / min(h, MAX_ANGULAR_STEP))`.
  - `cap_angular` goes. The step functions return theorem steps; a vacuous one is `+∞`.
  - Every angular count goes through `turn_count`: the sphere, torus and spindle rows; the column count; the circle, ellipse and spiric chord counts; `chords::tighten`.
  - NURBS counts and the rest keep `ceil_count`.
  - `torus_grid_steps`' capped-regime paragraph and its pin go.
- *Worked.* The hemisphere's window of π/2 + 1 ulp is 1.78 caps: 2 rows and 26 triangles, the same as a build that stores π/2 exactly.
- *Mesh README, the cap's line* (yours): "structural: `MAX_ANGULAR_STEP`, 9/64 of a turn, derived from `PIECES_PER_TURN` (8). No piece of an angular window is wider. So a closed rim, however its edges divide it, is a polygon of at least eight chords, and a vertex seen at both ends of a period has lattice lines between its copies. Among the widths that keep a whole turn at eight, it is the one that puts every whole eighth of a turn furthest from a count's edge."
- *`[mesh.sizing]`, one bullet* (yours): "A count is the ceiling of window over step, with nothing added. A constant that a window is compared with sits off the round fractions of a turn. Elsewhere two builds of one geometry may differ by one piece, and both keep the promise."
- *Unchanged:* `[tolerance.chordal]`, and unit 6's acceptance sentence.

**Yours to decide:** the two pieces of text above, and whether 8 pieces per turn stays. Nothing on the page fixes it at 8. Changing it is a density choice the code now takes as one number.

</details>

<details><summary>Designer B, the final state (round 2, before the correction), as written</summary>

**Decision (`likely`): make the cap a count applied once, and round it up, not to the nearest.**
- Every angular count is `max(ceil(span / h), ceil(span / PIECE), 1)`.
  - `h` is the theorem's own step, uncapped.
  - `PIECE = turn · (N + 1) / N²` with `PIECES_PER_TURN` N = 8, which is 9π/32 or 50.625°.
- One rounding rule then covers the whole crate: a count is the ceiling of window over width.

**(1) Structure: the cap as a count applied once. This has a plainly right answer, so it is not a question for you.** The other report's three sites settle it; I checked them in the tree.
- `cap_angular` turns a NaN step into the cap. In a kernel meant to fail loudly, that swallows a defect, and `torus_grid_steps`' own doc warns about it.
- `sagitta_step` answers with the cap where its theorem is vacuous, so a function named for a theorem returns a number no theorem gave.
- `torus_grid_steps` carries a whole argument, with a pin test (`torus_cap_regime_is_sagitta_capped`), only to show that the capped and uncapped requirements coincide.

Applied once, at the count, all three go:
- A vacuous step becomes `+∞`, which `ceil_count` already reads as one piece.
- A NaN reaches `ceil_count` and refuses with a typed error.
- The step functions return theorem steps only, which is what `sizing.rs`'s own vocabulary says a step is.

The identity `ceil(span/min(h, c)) = max(ceil(span/h), ceil(span/c))` means the two forms count the same on ordinary values. They differ in what the code claims, and in where poisoned values go. `sure` that applying it once is the better final state.

**(2) Rounding the structural term: the ceiling over `PIECE`.** This one is close to plainly right. What stays yours is only the density, N = 8.
- **The dependents read a width per piece, not a total per turn.**
  - `join`'s foot read needs every side under half a turn.
  - `repeat_columns` needs columns between seam copies.
  - The cone's row step and the sphere's aspect lemma both read the width of the cells actually laid.
  - The ceiling gives one invariant: no piece is wider than 50.6°, so any rim, however it is split into edges, has at least 7.1 pieces per turn.
  - Rounding to the nearest gives only "at most 3/16 of a turn per piece" (67.5°). A rim split into edges of about 67° falls to 5.3 pieces per turn. The other report found nothing that breaks there today. Even so, the invariant has to be stated per window, which is a weaker thing for the next reader to rely on. `likely`
- **The ceiling leaves fewer edges on windows people design.**
  - With the ceiling, a whole-number multiple of 50.625° lands on a round fraction of a turn only at 202.5°.
  - With the nearest, every odd sixteenth is an edge: 67.5°, 112.5°, 157.5° and so on. `sure`
- **One rounding rule instead of two.** The `[mesh.sizing]` bullet then reads as one sentence, not as a rule for theorems plus a rule for densities. `sure`
- **The nearest is coarser,** and that is its real advantage: a 60° arc at a coarse δ takes one chord instead of two. But `PIECES_PER_TURN` is a structural density, not a sizing step, so "as coarse as possible" binds the theorem term, not this one. If you want it coarser, lower N; do not change the rounding.

**Final state.**
- **Code.**
  - `sizing.rs` gets `PIECES_PER_TURN = 8`, a derived `PIECE = TAU * (N + 1) / (N * N)`, and `turn_count(span, h) = ceil_count(span, h)?.max(ceil_count(span, PIECE)?)`.
  - `MAX_ANGULAR_STEP` and `cap_angular` go.
  - `sagitta_step`, `ellipse_step`, `spiric_step`, `sphere_grid_steps` and `chart_table::lattice_steps` return theorem steps only.
  - Every angular count goes through `turn_count`: the rows, the columns, the circle, ellipse and spiric chord arms, and `chords::tighten`.
  - NURBS counts keep `ceil_count`.
  - The cone's row step reads the width of the realized column. With an infinite `hu`, the present `lever * hu` would be NaN.
  - `torus_grid_steps`' capped-regime paragraph and its pin go.
- **Mesh README, the constants list.** Proposed line: "structural: `PIECES_PER_TURN` (8). An angle's window is cut into at least ⌈window / piece⌉ pieces, the piece being turn·(N + 1)/N², and more where δ asks. A whole turn is eight, so a closed rim is a polygon and a vertex seen at both ends of a period has lattice lines between its copies. The piece is derived to keep every whole eighth of a turn furthest from its count's edge."
- **`[mesh.sizing]`, one new bullet.** Proposed text: "A count is the ceiling of a window over a width, with nothing added. A constant that a window is compared with sits off the round fractions of a turn. Elsewhere two builds of one geometry may differ by one piece, and both keep the promise."
- **Unchanged:** `[tolerance.chordal]`, and unit 6's acceptance sentence.
- **Yours to decide:** the README line, the bullet, and N.

</details>

The two first reports differed (A: move the constant, keep the rule; B: make the cap a count per turn rounded to the nearest), crossed in round 1, and met in round 2. Round 3 was the correction: neither moved on the final state, and both moved what it rests on. Where the replies differ in spelling (the constant's name, `min` inside one ceiling or the `max` of two), it is the same number.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
