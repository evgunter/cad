# EMBEDCORNER: review of the one vertex reading, third round: the same-side delta (PR 8191; dual review; you are one of two)

Branch `embedcorner/closed-curve-vertex-alone`. **Your dispatch names the frozen head.** This
round reviews the **delta** from `0d8f3fc5cd` (the head round 2 read) to the frozen head:
`git diff 0d8f3fc5cd <head>`. The rest of the PR was read in rounds 1 and 2 and is not re-opened,
except where the delta touches it.

- **Ruling** (Ev, PR 8191, 2026-12-06): a tied vertex gets **one** reading, `tied_parted`
  extended. Settled; do not re-argue it.
- **Round 2** (on `0d8f3fc5cd`): read both reports in full.
  - A: `origin/embedcorner/review-one-vertex-reading-2-a` (00c7097843).
  - B: `origin/embedcorner/review-one-vertex-reading-2-b` (a0a3111c70).
  - B demonstrated a crossing certified at an arm's end. The guard was levered at the tie's arm,
    and the per-face fold `|off|·steep/sine` missed lines past a side's last tied point, where the
    other side's slope enters.
- **The orchestrator's ruling on B's MAJOR-1** (2026-12-06 11:50Z):
  - **The fold.** The same-side excess is decided less `S·(|offₓ|/σₓ + |off_y|/σ_y)`, where
    `S = max(steepₓ, steep_y)`. The argument is a bridge. Both tied sides' s-ranges hold 0, so
    some `s*` between the two faces' starting slices lies in both. Only each side's own span is
    used. The cotangent ratio `(f·â)/(f·n̂)` is exact whatever `f·r̂` is.
  - **The guard is kept as a narrowing (b).** It is `off·reach` decided zero on both faces, where
    `reach` is `|f|` times the rectangle's width across the side. The argument does not need it.
    A P3 row says to drop it once the bridge has witnesses past it.
  - Review whether the code implements this soundly. Do not argue for another design.
- **The other reviewer** reads the same head with this brief. Neither of you sees the other's work.

**Read:**
- `docs/prompts/reviewer-style-lane.md`, in full: the second half of this review.
- The PR body's build section (above the first `---`), and the lane's measurements on
  `origin/embedcorner/closed-curve-vertex-alone-measure` (6a8597c11c), with the mutant patch
  `final2-mutants.patch`.
- In `crates/topo/src/injective.rs`, in full:
  - `tied_parted`'s doc (the bridge);
  - `opening`, `TiedSide` (`steep`, `reach`, `off`, `sine`), `tied_side`, `tied_curve`, `lean`;
  - the rows the delta adds.
- The re-scoped P3 row
  `work/embedcorner/a-crease-whose-face-leaves-its-tied-side-off-square-to-the-ray-is-read-by-no-bound.md`.
- `work/embedcorner/log.md`, the 2026-12-06 entries from 09:48Z on.

**Why dual.** Every tied vertex goes through this certificate, and each of the last two rounds
found a crossing certified. Assume the bridge can still be wrong in a way its rows do not see.

Mark each claim HOLDS, FALSIFIED or UNSURE, with evidence and a confidence. Execute where you can.

1. **The bridge, without the guard.** The guard is a narrowing, so the bridge must be sound on
   its own.
   - Check the doc's derivation term by term against the code. Cover the exact cotangent ratio,
     the slice shift, both of the bridge's cases, the existence of `s*`, and why only each side's
     own span is used.
   - Is the fold's form the one the derivation gives? Check `S` against each `σ`, the sum, the
     normaliser, and the strictness of the decide.
   - Apply `mnoguard` and build same-side crossings:
     - B's arm-end crossing;
     - round 1's P1 and B's skewed crossing;
     - faces leaning hard along the ray (large `|off|`);
     - a side much shorter than the other;
     - one side a curve.
     Any crossing that certifies under `mnoguard` is a MAJOR, even though the guard catches it at
     head: the doc claims the guard is not needed.
2. **`steep`.** Is it enclosed over the side's whole span: both arms of a through side, a
   corner's side, and a curve's (`tied_curve`, `present_curved`'s columns)? Does an unbounded or
   non-finite `steep` refuse, and is there a row for that? Is `σ` (the sine) enclosed over the
   whole rectangle?
3. **The guard at reach.**
   - Is `reach` (`|f|` × the rectangle's width across the side) an enclosure over every point the
     face's part reaches in the cell?
   - Check the k=10 skewed control row and the long-reach row (unit arm, 1000 m): what each pins,
     and that `mreach` and `mnoguard` red them at their use site.
   - The lane says A's round-2 corollary ("guard + `parts` give η < excess/K") held for the guard
     at the arm and does not carry over to the guard at reach. Check that. Does anything in the
     code or docs still rely on it?
4. **`mraw`'s algebra** in `lean`'s doc: the gap is at most η²/2. A raw crossing certifies only
   if that reaches K·zero/arm, which under the reach guard needs a cell shorter than
   √(zero·arm/2K). Check the algebra. Check whether such a cell is reachable in the presenter; if
   it is, build it.
5. **Mutants.** There are 21 single mutants and 210 pairs. Re-run every one of them at its real
   use site, singly and in pairs.
   - `mS` alone does not red B's arm-end crossing, because the guard refuses it first. It reds
     only the bridge row. Is one row enough? Is there an input where the guard admits and
     per-face steep is wrong?
   - The join's `mends`, `mopp` and `mjconic` share one row with three assertions. Is each
     assertion independent?
6. **The ε rows.** All 475 `injective::` rows are said to pass at 1e-6, 1e-9 and 1e-12.
   - B's arm-end control is now asserted only where the band passes its excess at its 1e-6 arm.
     Is that a weakened row, or the right statement?
   - Does the crossing refuse at every ε?
   - Re-run the ε rows yourself.
7. **Nothing certifies that should not.**
   - The lane re-ran the census door on `fe1584b839` against the merged base: 2926/97/2/70/64,
     Crosses byte-identical.
     - Check that `fe1584b839..<head>` touches no code a census test reaches.
     - Re-tally the lane's files yourself.
     - Re-run a subset on the head, including the 16 cap × wall asks alone, which must be
       Embedded.
   - Main certifies none of the 16.
8. **The texts.** Check that each says what the code does:
   - `tied_parted`'s doc (the bridge written once);
   - `lean`'s doc;
   - the module concession (naming the crease);
   - the P3 row's re-scope;
   - the body's account of round 2, including P1 "attempted, not reachable", with its three
     constructions.
9. **CI on the frozen head.** Kernel must be red only on the plate row
   (`a_solid_holding_a_tied_vertex_is_read_at_second_order`), which the base carries. App must be
   green. The lane says an earlier head's corrupt-input red was a varying fuzz seed,
   `0x2d05bfe7eae550c3` (`split_reduce`, "member of its own loop"), which:
   - replays red on the base;
   - is owned by main's P2 charttail row.
   Replay the seed on the base and on the head, and find the row.

**Mechanics:**
- Use your own session. Push nothing to the PR's branch.
- Probes go on `embedcorner/review-one-vertex-reading-3-<a|b>`, as your dispatch names it. Never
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

**Report**, in at most 120 lines:
- the verdict: APPROVE, APPROVE-WITH-FIXES or NOT-MERGEABLE-AS-IS;
- each claim;
- the findings, each MAJOR marked DEMONSTRATED or BY-INSPECTION;
- a `## Style` section.

Commit it as `review/one-vertex-reading-3.md` on your branch, push, and send the orchestrator the
commit via send_message to `@parent`. End your turn there.
