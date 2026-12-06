# EMBEDCORNER: review of the one vertex reading (PR 8191; dual review; you are one of two)

Branch `embedcorner/closed-curve-vertex-alone`. **Your dispatch names the frozen head.** The base
is `embedcorner/two-shared-arcs` (PR 8195, which stacks on PR 8188). Main is not merged into this
branch; it comes in through those two lanes.

- **Ruling** (Ev, PR 8191, 2026-12-06): a tied vertex gets **one** reading. That reading is the
  general tie reading `tied_parted`, extended to read an open curve that runs through the vertex,
  with the tie's edge read on the curve's own conic (arm e′). The carrier outcome (i) does not land.
  The ruling is settled; do not re-argue it. Review whether this code implements it soundly.
- **The other reviewer** reads the same head with this brief. Neither of you sees the other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md`, in full. It is the second half of this review, and its
  output section is owed.
- The PR body: the build section at the top, then the earlier record (the question, both
  designers' `For Ev` sections, the interim measurements and Ev's answer).
- The diff: `git diff $(git merge-base origin/embedcorner/two-shared-arcs <head>)...<head>`.
  The revert of (i)'s four commits is part of it; check that the revert is whole.
- `docs/DESIGN-FORK-LOG.md`, row 8191, on this branch: the reversal and the (e′) census.
- The designers' finals: `design/closed-curve-crease.md` on
  `origin/embedcorner/design-closed-curve-crease-a` and `-b`, and their later rounds on the same
  branches. They define `h_A` and `h_B`.
- The measurements: `measure/closed-curve-vertex-alone/` on
  `origin/embedcorner/closed-curve-vertex-alone-measure` (`dbb26ae5ad`), with the probe patch and
  its README.
- `work/embedcorner/log.md`, the class entries of 2026-12-04 to 06:
  - a sufficient condition coded as a reading's definition;
  - a relaxed refusal guarding a downstream door (8189);
  - false cover disclosures (8159, 8188, 8190, 8195);
  - a reversal's PR body must say which agreement it reverses.

**Why dual.** This widens the certificate that every tied vertex now goes through. A wrong one
certifies a self-intersection. Assume it can be wrong in a way its rows do not see.

Falsify each claim below, by execution where you can (constructed cells, probes, mutants). Mark
each HOLDS, FALSIFIED or UNSURE, with evidence and a confidence.

1. **The slice argument.** `tied_parted`'s doc argues that the two faces part near the vertex.
   - Check it against the code, term by term: which rate, over which set, at which lever (the
     tie's arm), against which band, with which strictness.
   - Find a cell where the code's premises hold and the faces still meet.
2. **The curve as a tied side** (`tied_side`'s `Zero::Curve` arm, `tied_curve`).
   - The curve is read only on a harmonic form (`Trig`). Is every premise the doc names checked:
     the curve on `ψ` at the band, the face leaving `ψ` at a decided sine, the place `q` checked
     at the band?
   - Its jets are "the image's own, exact on the form". Is anything read from the image that the
     form does not make exact (a reparametrised edge, a reversed edge, a trimmed arc)?
   - It splits into two arms at `q`, as 8190 reads a side through the vertex. Hold each arm to
     8190's per-arm discipline.
3. **The tie on the curve's own conic** (`on_its_tie`, `one_conic`).
   - The guard accepts the tie's own edge or any arc of that edge's conic. Build an arc of the
     same conic that is *not* adjacent to the tie and runs through the vertex. Is reading it sound?
   - Build a lookalike: a different conic tangent to the tie's edge at the vertex, with equal
     curvature to the band, and one off by one band. Is each refused?
   - `one_conic` is a shared spelling with 8195. Is its tolerance the right one for this use?
   - The PR says `one_curve_overlap` (main only) is to become one spelling with it after main.
     Is that owed somewhere a cold lane will find it (a row or a filed issue)?
4. **The same-side case** (`opening`, step 2; `lean`).
   - The leans are the leaving directions projected square to the tie's ray, made unit, and read
     against the parting. Check this against the designers' `h_A` and `h_B`. The PR says the raw
     3D component gives a different sign. Build a cell where it does, and confirm the projected
     form reads it right and the raw form wrong.
   - The bend's sign is load-bearing: it is decided toward `toward` in step 4, and the lean order
     is read against it. Build a cell where the bend is toward the other side. Is it refused?
   - Can the projection's norm be zero or in band (a leaving direction along the ray)? What then?
5. **The join** (`join_of`, `join_smooth`, `through_of`'s join branch). A closed edge whose one
   vertex is the shared cell alone is read as a corner with itself.
   - The join must be G1 to the band. `mg1` is green at body level because every closed edge in
     the bodies is harmonic. Build a non-G1 join that reaches this branch end to end, if any
     construction can; if none can, say what stops it.
6. **The near misses.** Each must be refused, or read only when the true sign holds past the
   band. Build each yourself; do not rely only on the PR's rows.
   - The wall's edge bent toward the cap.
   - The cap's edge bent into the bore against a rising wall.
   - The curvatures one band apart, both ways.
   - The leans crossing.
   - Each mirrored, reversed, and with A and B swapped.
7. **Guards and mutants.** The PR's table names 12 mutants. Re-run them at their real use sites,
   singly and in pairs.
   - `mhull` (arms read whole) is disclosed green as completeness only: "on every fixture the
     curve's run along the ray keeps one sign across the vertex". **Build the input that reds
     `mhull`:** a curve whose run along the ray changes sign at the vertex. If it reaches the
     reading and certifies wrongly under `mhull`, that is a missing row. If you cannot build it,
     say what you tried. Four cover disclosures were false this sitting.
   - Check that each mutant is applied where the guard is used, not at a copy.
8. **What (i)'s removal and the extension change downstream.** Find every reader of
   `tied_parted`, `tied_side` and the join corner: presentation, `sharing`, the composed exits,
   `curved_walls`, `through_of`. Does any of them rely on a refusal that now becomes a reading?
   This is the 8189 class: a relaxed refusal guarding a downstream door.
9. **Through sides.** `Zero::Through` on a curve is not built and is filed P3. Build a tied
   vertex with a curve passing through it as a Through side. What does the code return: a
   refusal, or something worse? The row must say enough for a cold lane.
10. **Nothing certifies that should not.**
    - No `Crosses` body and no pinned refusal moves to `Embedded`, across the census door's
      90-test set and the tour walk.
    - Every one of the 38 moves is explained by the reading.
    - Re-tally the before and after files yourself; do not take the PR's totals. The 82 asks
      `tied_parted` read before must stay certified.
    - The PR says this build equals (e′) ask for ask on 8195's four tests. Check it.
11. **The texts.** `tied_parted`'s doc, `opening`'s doc, the module's concession, the
    predicate-dimension-audit row and the fork-log row must say what the code does. The revert
    must leave no doc, audit row or lever count describing (i).
12. **CI on the frozen head.** Kernel must be red only on the cone-legs row
    (`ruled_region_rows::a_cones_circle_legs_read_no_chart_frame_at_the_escalation`), which this
    base carries. Any other red is the PR's.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-one-vertex-reading-<a|b>`, as your dispatch names it. Never
  merge that branch.
- Use the dev profile, and a private `CARGO_TARGET_DIR` and scratch directory outside the
  worktree. The session scratchpad is shared.
- The census's three slowest tests take about 15 minutes each. You may reuse the lane's runs of
  those three if your re-tally of the others agrees with its.
- Foreground rule, both halves: never arm waiters or background chains for your own builds or
  tests, and never end your turn while one is unfinished. Run any job over 600 s
  `setsid`-detached, then poll it in the foreground.
- Commits use `git -c user.name=evgunter -c user.email=evgunter@gmail.com` and carry no
  Co-Authored-By trailer. No other email or personal identifier goes anywhere. Do not name your
  model.
- Messages between sessions have been lost this sitting. Commit and push your report before you
  send it.

**Report**, in at most 140 lines:
- the verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- each claim;
- the findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit it as `review/one-vertex-reading.md` on your branch, push, and send the orchestrator the
commit via send_message to `@parent`. End your turn there.
