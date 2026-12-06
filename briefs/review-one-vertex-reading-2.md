# EMBEDCORNER: review of the one vertex reading, second round (PR 8191; dual review; you are one of two)

Branch `embedcorner/closed-curve-vertex-alone`. **Your dispatch names the frozen head.** The base
is `embedcorner/two-shared-arcs` at `f597ffeaee` (PR 8195, which carries PR 8188 and main).

- **Ruling** (Ev, PR 8191, 2026-12-06): a tied vertex gets **one** reading. It is the general tie
  reading `tied_parted`, extended to read an open curve through the vertex, with the tie's edge on
  the curve's own conic (arm e′). The carrier outcome (i) does not land. Do not re-argue this.
- **What happened since the first round.** Two reviews of an earlier head (`8f12d1527d`) are on
  `origin/embedcorner/review-one-vertex-reading-a` (939cb1cc60) and `-b` (0fe051a66c). Read both in
  full. A demonstrated that the same-side case certified two crossing faces (probe P1: the slice
  direction is not `f` projected square to the ray when `f·r̂ ≠ 0`, and the sides were compared at
  different σ). B demonstrated missing rows (`mraw`, `mhull`, `mleanband`, `mends`, `mopp`).
- **The orchestrator's ruling on A's MAJOR-1: Option 2.** The same-side case reads only where each
  face leaves its tied side square to the ray to the band: `|f·r̂|/|f|`, levered at the tie's arm,
  decided zero. The residual is folded into the excess: `|off|·steep/sine` per face. Option 1 (a
  general bound) is filed P3. Review whether the code implements Option 2 soundly; do not argue
  for Option 1.
- Since then the lane merged its base (main's spellings; main's PR 8129 now reads the shared arcs).
  It re-measured, built Option 2, and took A's and B's items.
- **The other reviewer** reads the same head with this brief. Neither of you sees the other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md`, in full: the second half of this review.
- The PR body: the build section at the top.
- The diff against the base: `git diff origin/embedcorner/two-shared-arcs...<head>`.
- `tied_parted`'s doc in full, with its same-side argument, and `opening`, `TiedSide`, `tied_side`,
  `tied_curve` and `lean`.
- The measurements on `origin/embedcorner/closed-curve-vertex-alone-measure`.
- `work/embedcorner/log.md`, the 2026-12-06 entries from 03:08Z on.

**Why dual.** This is the certificate every tied vertex now goes through, and the first round
found a crossing certified. Assume it can still be wrong in a way its rows do not see.

Mark each claim HOLDS, FALSIFIED or UNSURE, with evidence and a confidence. Execute where you can.

1. **The f·r̂ = 0 argument.** Where every line of a face out of its tied side lies in its own tied
   point's slice, the face in slice `s` is the lines out of the one tied point at `s`.
   - Check each premise against the code: "each face is its lines out of its tied side", for a
     corner's side, a through side, and a curve (`present_curved`'s columns); and "every such
     line's velocity lies in `f`, enclosed over the whole rectangle".
   - Does "a face reaches no slice its tied side does not" hold at the arm's end, where the face's
     rectangle may extend past the last tied point along the ray? Build that cell.
2. **The η residual.** With η = the band bound on `|f·r̂|/|f|`, the doc bounds each face's error
   per unit depth by `η·max|g′|/σ`, and the code subtracts `|off|·steep/sine` per face.
   - Check the derivation term by term: the slice shift `η·L`, the place error `η·L·max|g′|`, depth
     at least `L·σ`, and the normaliser.
   - Is `steep` enclosed over every arm, and `off` and `sine` over the whole rectangle?
   - Build a pair whose lean excess lies inside the fold, and check that it refuses. Build one just
     outside it.
   - With η ≠ 0, does claim 1's arm-end question get worse?
3. **The guard.** `square`: `off · arm.length()` decided zero at the band, on both faces.
   - Is it an enclosure over the whole rectangle?
   - For a curve as the tied side, which `f` is enclosed, and over what set?
   - P1 (`review_probe_a`) and B's skewed-chart crossing must refuse. Run both on the head.
   - Mutants: the guard off (`mfr`), and the fold off (excess against 0). Each must red a row.
   - Build any other same-side input the guard admits that crosses.
4. **The opposite-side form** is unchanged, as "ψ separates globally". Check that nothing in the
   re-base or the Option 2 change altered it.
5. **B's rows.** `mhull` (the unit circle over ±0.9 rad, with the disclosure corrected to the
   velocity across the ray), `mraw`, `mleanband`, `mends`, `mopp`. Re-run each mutant at its use
   site, singly and in pairs. Any cover disclosed: build the input that reds it, or say what you
   tried.
6. **The join** against `past_read`'s `continues` premise: the lane said it would show or check
   it. Which did it do, and does it hold?
7. **The re-base.** The unit is re-applied in main's spellings (`OnShared::Alone` + `lens`, main's
   `corner_of`, the one-edge zero). Is there any second spelling left of something main reads?
   Is anything of 8188's or 8195's undone?
8. **Nothing certifies that should not.**
   - The census door on the merged base: re-tally before against after yourself. Crosses must be
     byte-identical, and no ask may move to a refusal.
   - The 16 cap × wall asks alone (the new slow row) go refused → Embedded. Check them, and check
     that main certifies none of them.
   - The tour walk is identical.
9. **The texts.** `tied_parted`'s doc, `opening`'s, `TiedSide`'s fields and the module's
   concession must say what the code does. The P3 rows filed (the general bound, the
   `one_curve_overlap` fork) must carry enough for a cold lane. The body must name the narrowing
   against the designers' `h_A`/`h_B`, and its cost.
10. **CI on the frozen head.** Kernel must be red only on the plate row
    (`a_solid_holding_a_tied_vertex_is_read_at_second_order`), which the base carries. App must be
    red only on the seat8 digests (main's, filed in `work/green/`).

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-one-vertex-reading-2-<a|b>`, as your dispatch names it. Never
  merge that branch.
- Use the dev profile, and a private `CARGO_TARGET_DIR` and scratch directory outside the
  worktree.
- You may reuse the lane's census runs of the three slowest tests if your re-tally of the others
  agrees with its.
- Foreground rule, both halves: never arm waiters or background chains for your own builds or
  tests, and never end your turn while one is unfinished. Run any job over 600 s
  `setsid`-detached, then poll it in the foreground.
- Commits use `git -c user.name=evgunter -c user.email=evgunter@gmail.com` and carry no
  Co-Authored-By trailer. No other email or personal identifier goes anywhere. Do not name your
  model.
- Commit and push your report before you send it.

**Report**, in at most 140 lines:
- the verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- each claim;
- the findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit it as `review/one-vertex-reading-2.md` on your branch, push, and send the orchestrator the
commit via send_message to `@parent`. End your turn there.
