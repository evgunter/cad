# Review A, fix-pass delta: PR 8029 `08983c05b2` → `a7d416c8f3`

**Verdict: APPROVE.** Every fix I asked for has landed, and each was checked by
running it. The one undisclosed change is a work budget, not a soundness change (NOTE 1).

**What I executed.** I took a worktree of `a7d416c8f3` and added the same
env-switched mutant hooks (`REVIEW_MUTANT`). I added my probes (`probe_*` from
`ae99fc2544`) and B's 5 probes (from `a6ef0f03a8`). One dev build of the topo
lib, then:
- every probe;
- `injective:: --skip probe_` (suite rows only, 262 tests), once without a mutant
  and once per mutant;
- CI on the new head.

## (1) Probes on the new head: 0 wrong admissions
34 probe tests pass. Mine are unchanged from the first review:
- every `MUST Local` cell refuses: exact touch, copies at ±2π, waves and dips past
  the line, circles and secants crossing twice inside the columns, the
  near-vertical crossing, the slow crossings at ε = 1e-2…1e-4;
- the cylinder graph probe reads shifted walls exactly as unshifted.

B's five probes pass:
- `beside_line_copies_a_turn_away`
- `tangent_and_poke`
- `probe_floor_circle`
- `graph_beside_slow_crossing`
- `probe_ruling_beside`

## (2) Mutants, red on **suite rows**, with my probes skipped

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

With no mutant, nothing is red. The lane's table reproduces in full. All four
of my mutants, which were red only on my probes at `08983c05b2`, now go red on
suite rows. **The first review's MAJOR is closed.**

## (3) `wall_told` and `walls_beside`
- **`wall_within` path:** the same computation. Pieces (`pieces_of(span, PIECES)`),
  reach, `copies(…, r)` with `r` the cell or hull exactly as before, boxes by
  `narrow`, `misses` then the told predicate, halving, and one `WITHIN` budget
  over all copies are all unchanged.
- **`graph_beside` path:** the same enclosures. The ℓ box comes from the same
  `hs.narrow` with the same turn shift. The strip bounds come from
  `pieces_of(g.t, STRIPS)`, which equal `pieces_n`'s bit for bit (the same
  `t0 + w·i/n` formula). `meeting` keeps its non-empty requirement, now via `peek`.
- **NOTE 1 — budget, undisclosed:** `graph_beside` used to share one `WITHIN`
  across all of a wall's chart uses. It now gives `WITHIN` to each use
  (`paths.iter().all(… wall_told …)`). This only bounds work, so verdicts
  cannot become unsound. It can turn a budget refusal into a read for a
  multi-use wall, such as a seam edge. The PR body's "one home" bullet does not
  mention it.
- **`walls_beside`:**
  - it returns `None` iff some local vertex is not in `vertices`, else the local
    edges that are neither in `edges` nor a seam. So it returns `Some(empty)`
    exactly when `only` held, and `only` is now defined as that;
  - `beside_of` is `walls_beside(ei ∪ other, e.ends)`, the old filter exactly;
  - `corner_beside` checks near and local separately with `[vertex]`, then
    concatenates, sorts and dedups, which is the old chained filter.

## (4) Restated premises: true of the code (by inspection)
- **`past_read`, past curve:** walls beside are strictly on the run's face side
  (`graph_beside`), so they meet neither E nor O in R. True.
- **`past_read`, RunOn:** "step 2 admits no wall beside on a run's R". True: the
  `beside.is_empty()` guard is at `graph_read`'s RunOn branch (new l. 7902).
- **`present_corner` step 1 / the run argument, `present_curved` doc,
  `line_onward`, `Leaving`:** each now cites `beside_of`'s vertex check and
  `graph_beside`'s strictness. Both checks exist as described.
- **`monotone_run`'s claim** that the edge running on at a vertex in R is
  admitted by `beside_of` and refused by `graph_beside`: holds. It meets the
  run at the vertex, so no piece of it near the vertex is strictly on the
  face's side.
- **`beside_line`'s doc** cites `[sheets]` and `[covered]`; both exist (l. 2488, 1965).
- **The new corner fixture is valid.** The dip arc's clearance above
  `v = 1.5 − u` is at least 0.08 − √0.005 ≈ 0.009 > 0, and its `u` stays ≤ 0.99.
  It no longer crosses the other edge, which closes my NOTE 2.

## Other
- **Measure branch:** `embedcorner/converging-walls-measure` is on origin at
  `48be22377e`. The body now reads 54 records. I did not replay the census.
- **Tilted-slab comment:** rewritten (one coarse cell read by the three-wall arm).
  I did not re-run it. It passes in the gate's slow set at `a7d416c8f3`, which proves the count, not the trace.
- **CI on `a7d416c8f3`:**
  - kernel: success. app: success. corrupt input: success.
  - lint: failure, only in `bit-identity-consumer.sh`, which is inherited.
  - mesh budget: in progress, not gating.
- **Style:** the duplications I raised are resolved: one home `wall_told`,
  `pieces_of(span, n)`, `walls_beside`, `GraphRun`, a loud non-finite slope, and
  `rebind`'s by-name note. `copy_misses` stays apart, as argued; I accept that,
  **likely**.
