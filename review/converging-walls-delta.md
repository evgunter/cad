# Review A, fix-pass delta: PR 8029 `08983c05b2` → `a7d416c8f3`

**Verdict: APPROVE.** Every fix asked for has landed, and each was checked by running it.
The one undisclosed change is a work budget, not soundness (NOTE 1).

**Executed:** a worktree of `a7d416c8f3` with my env-switched mutant hooks (`REVIEW_MUTANT`), my
probes (`probe_*` from `ae99fc2544`) and B's 5 probes (`a6ef0f03a8`). One dev build of the topo lib;
all probes; `injective:: --skip probe_` (suite rows only, 262 tests) with no mutant and per mutant;
CI logs of the new head.

## (1) Probes: 0 wrong admissions
34 probe tests pass. Mine: every `MUST Local` cell still refuses (exact touch, ±2π copies, waves
and dips past the line, two-crossing circles and secant, the near-vertical crossing, slow crossings
ε = 1e-2…1e-4), and the cylinder graph probe reads shifted walls exactly as unshifted. B's five
(`beside_line_copies_a_turn_away`, `tangent_and_poke`, `probe_floor_circle`,
`graph_beside_slow_crossing`, `probe_ruling_beside`) pass.

## (2) Mutants, red on **suite rows** (my probes skipped)
| mutant | red |
|---|---|
| M1 `beside_line` skips `wall_within` | ruling row |
| M2 `graph_beside` → `true` | cylinder graph row, arc row, widened-corner row |
| M3 third-wall check skipped | corner row |
| M4 / my `within_nocopies` (`periodic` → `[false; 2]`) | ruling row, corner row |
| M5 / my `within_ulp` (`>=`/`<=`) | ruling row, corner row |
| M6 / my `graph_nocopies` | cylinder graph row |
| M7 / my `graph_ulp` | cylinder graph row (slope exactly 0) |
| M8 no shear (`m = 0`) | shear row |

No mutant: nothing red. The lane's table reproduces in full, and all four of my mutants (red only
on my probes at `08983c05b2`) now go red on suite rows. **The first review's MAJOR is closed.**

## (3) `wall_told` and `walls_beside`
- **`wall_within` path, same computation:** `pieces_of(span, PIECES)`, reach, `copies(…, r)` with
  `r` the cell or hull as before, `narrow` boxes, `misses` then the predicate, halving, one `WITHIN`
  over all copies.
- **`graph_beside` path, same enclosures:** the same `hs.narrow` ℓ box and turn shift;
  `pieces_of(g.t, STRIPS)` equals `pieces_n` bit for bit (same `t0 + w·i/n`); `meeting` stays
  non-empty-required, now via `peek`.
- **NOTE 1, budget, undisclosed:** `graph_beside` used to share one `WITHIN` across a wall's chart
  uses; it now gives `WITHIN` to each use (`paths.iter().all(… wall_told …)`). It only bounds work,
  so it cannot make a verdict unsound, but it can turn a budget refusal into a read for a multi-use
  (seam) wall. The PR body's "one home" bullet does not mention it.
- **`walls_beside`:** `None` iff a local vertex is not in `vertices`, else the local edges in neither
  `edges` nor the seams. So `Some(empty)` is exactly `only`, which is now defined so. `beside_of` =
  `walls_beside(ei ∪ other, e.ends)`, the old filter; `corner_beside` reads near and local apart with
  `[vertex]`, then concatenates, sorts and dedups — the old chained filter.

## (4) Restated premises: true of the code (by inspection)
- **`past_read`, past curve:** walls beside are strictly on the run's face side, so they meet neither
  E nor O in R.
- **`past_read`, RunOn:** "step 2 admits no wall beside on a run's R" — the `beside.is_empty()`
  guard at `graph_read`'s RunOn branch (new l. 7902).
- **`present_corner` step 1 and the run argument, `present_curved` doc, `line_onward`, `Leaving`:**
  each cites `beside_of`'s vertex check and `graph_beside`'s strictness; both exist as described.
- **`monotone_run`:** the edge running on at a vertex in R is admitted by `beside_of` and refused by
  `graph_beside`. True: it meets the run at the vertex, so no piece near it is strictly on the face side.
- **`beside_line` doc:** its `[sheets]` and `[covered]` exist (l. 2488, 1965).
- **Corner fixture now valid:** the dip arc clears `v = 1.5 − u` by ≥ 0.08 − √0.005 ≈ 0.009 and
  keeps `u` ≤ 0.99. This closes my NOTE 2.

## Other
- **Measure branch:** on origin at `48be22377e`; the body now reads 54 records. Census not replayed.
- **Tilted-slab comment:** rewritten. I did not re-run it; it passes in the gate's slow set at
  `a7d416c8f3`, which proves the count, not the trace.
- **CI at `a7d416c8f3`:** kernel, app and corrupt input succeed; lint fails only on the inherited
  `bit-identity-consumer.sh`; mesh budget in progress, not gating.
- **Style:** resolved — one home `wall_told`, `pieces_of(span, n)`, `walls_beside`, `GraphRun`, a
  loud non-finite slope, `rebind`'s by-name note. `copy_misses` kept apart, as argued: accepted, **likely**.
