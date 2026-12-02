# Review B — PR 8029, converging-walls (frozen head `08983c05b2`)

**Verdict: APPROVE-WITH-FIXES.** No falsification of soundness. Two mutants
that make the new readings unsound by one ulp or by a turn (`graph_beside`)
are green on the whole topo suite. The evidence branch the PR and its three
rows cite is not on origin.

## Executed

- `cargo nextest run -p topo --lib -E 'test(/presentation_rows/)'` on the head: 206/206 green.
- Probe rows on this branch (`crates/topo/src/injective.rs`, `presentation_rows::probe_*`, never merged):
  `probe_beside_line_copies_a_turn_away`, `probe_beside_line_tangent_and_poke`,
  `probe_graph_beside_slow_crossing`. All green on the head.
- Seven mutants, each followed by `cargo nextest run --profile ci -p topo --lib` (3272 tests); results below.
- CI on the frozen head: I read the check runs and the job logs for the kernel and lint jobs (sha `08983c05b2`, merge ref `31bea55`).
- Not run: the tour walk (`embed_walk`), the census door, the sweep suites
  locally. I relied on CI's run of the slow-set rows instead (item 9).

## Claims

1. **`beside_line` sound — HOLDS** (execution + inspection).
   - A wall stored a turn away (`u = 1.02 ± τ`) is refused, and `0.97 ± τ` is read.
   - A wall exactly tangent to `u = 1` at `(1, ¾)` (`u = ¾ + ¼cos t`) is refused.
   - Walls that poke across by `1e-12` or by one ulp are refused.
   - `narrow` intersects the image enclosure with a mean-value form taken at
     `mid_param ∈ [p, q]`. That is valid, and NaN on either side falls back to
     the other bound or refuses.
   - The strict test `lo > r0` runs against `line.hi()`/`line.lo()`, both rounded toward the face.
   - Where `present_chart_in` widens `R` past the cell toward a line the cell
     stops short of, `D = cell∖R` is empty and the claim holds trivially.
2. **`graph_beside` sound — HOLDS** (execution + inspection).
   - A slow, shallow crossing inside the columns (circle about `(0.01, 0)` through
     `u = 0.95`) is refused. So are crossings at `u = 0.945`, `0.9299` and `0.9601`.
   - A non-meeting circle that converges slowly is read (`c = 0.01, r = 0.985`).
     The extreme case `c = 1e-4` refuses, which is conservative.
   - The shear `in_frame(·, 0, lin)` is linear and exact in intervals.
   - Strip columns come from `narrowed`, which rounds outward, so the union
     covers `A`; a piece meeting no strip is refused.
   - The per-strip copy `turns_toward(·, mid bo)` is unique because `rb` spans
     less than a turn (`clear` refuses `whole_turn`).
   - The vertical-ish run was not probed. A large `m` only widens `ℓ`, which errs toward refusing.
3. **Three-wall corner — HOLDS for the presentation's claim** (inspection + the PR's row).
   - The third wall's ends must be out of reach: `corner_beside` and `beside_of` refuse any other vertex.
   - A third wall that meets the corner's other edge `O` inside `R` does not
     touch the argument: `D` is the region across the read edge, and `O` and `W`
     are both decided off it. See MINOR 3: the PR's own positive fixture does exactly this.
4. **Connectivity — HOLDS, with a note.**
   - For the graph: `rb ⊇ hull(g)`, so every column of `D` reaches `R`'s far side.
   - For `beside_line`: when the sheet clips `R` inside the cell, `cell∖R` is an
     L-shape or two strips, not "a convex box across a line". The part beyond the
     extent is outside the face by the extent premise. `wall_within` also demands
     strictness on those sides, which is conservative. The doc
     (`injective.rs:4029-4046`) omits this case.
5. **Shared step 2 — HOLDS.**
   - Each caller of `graph_read` keeps a guard:
     - The `RunOn` path refuses a non-empty `beside` on the grown `R` (`injective.rs:~7879`).
     - The conic path is checked by `graph_beside` against the same `R` it returns.
     - Vertices off `E` are still refused by `beside_of`.
   - Runs: the full topo lib (3272, ci profile) is green on the head, as the
     baseline of the mutant runs showed. CI kernel is green (7819 + 4281×2 + 81 slow).
6. **Mutants — PARTLY FALSIFIED** (the PR's suite is blind to two soundness mutants).
   - The PR's three mutants reproduce:
     - E (`wall_within` skipped) → ruling row red.
     - F (`graph_beside` → true) → arc row and widened-corner row red.
     - G (third-wall check skipped) → corner row red.
   - A (`wall_within` skips copies) and B (`wall_within` non-strict by an ulp)
     are red **only on my probes**. The PR's suite stays green.
   - C (`graph_beside` `>`→`>=`) and D (`graph_beside` skips copies) are **green
     on all 3272 topo tests, my probes included**. See MAJOR 1.
7. **Nothing certifies that should not — HOLDS (CI) / UNSURE (tour).**
   - CI kernel is green on the head. This includes the body row
     `a_cut_rod_and_a_right_angle_stub_are_embedded_in_every_pose` (12.5 s) and
     the re-pinned `a_rod_less_a_tilted_slab_holds_across_its_curved_corners`,
     both run in the slow-set step.
   - Re-pin 1 (`x = 1.0065` now read, `x = 0.99995` refused) is right: that edge
     lies outside `R` and goes through `graph_beside`, and the row still goes red under F.
   - Re-pin 2 (16 → 13 at `f64`) is a count; `Embedded` is still asserted. Not weakened.
   - I did not reproduce the tour walk; see MINOR 1.
8. **Rows filed — HOLDS, with MINOR 1.**
   - (a), (b) and (c) each name the residue and the readings that refuse it.
   - The unit's row closes with pointers to all three.
   - The body row runs at `f64` only. The reason is at the claim site
     ("the booleans build at the point scalar"), which `program.md` allows as a reason.
9. **CI — HOLDS.**
   - On `08983c05b2`: test (kernel) success, test (app) success.
   - lint fails only in `scripts/gates/bit-identity-consumer.sh`, on
     `geom-brep/src/extent.rs` and `geom/src/cover/tests.rs`, neither touched by the diff.
     The slow-set `##[error]` lines are selftest output.
   - corrupt input (release) is green on this run.
   - The mesh budget job is still in progress; it is not gating.

## Findings

**MAJOR 1 (DEMONSTRATED as a test gap, not as unsoundness): `graph_beside`'s strictness and its periodic copies are pinned by nothing.**
- Mutant C makes `injective.rs:8291` (`ell.0 > l.1`) non-strict, so a wall
  touching the graph is admitted. Mutant D drops the copy loop at `:8270`, so a
  wall a turn away whose copy crosses the run in `R` is admitted.
- Both are green on all 3272 topo tests. Either one certifies a touching or
  wrapped wall beside a curve.
- No row puts the curve reading on a periodic chart with the wall stored a turn
  off, and none puts a wall touching the graph.
- The equivalent for `wall_within` (mutants A and B) is caught only by the probes
  on this branch. The PR's ruling row does not catch it.
- Rows are owed for: copy-a-turn-away and tangent-touch, for both `wall_within` and `graph_beside`.

**MINOR 1: the evidence branch `embedcorner/converging-walls-measure` is not on origin.**
- The brief tells me to fetch it, and the PR body's trace table and all three new
  rows' Evidence sections cite it. `git ls-remote origin 'embedcorner/*'` lists no such ref.
- The "52 cells … every one read" claim and the tour numbers cannot be re-taken from the record.

**MINOR 2: stale citations of `alone` as step 2's guard.**
These say "the curve is the only boundary in R" or "alone refuses", which is no
longer what step 2 does:
- `injective.rs:5487`, `:5903`, `:5984`, `:7765` ("nothing in it but the curve"),
  `:6269`, `:6293` and `:9013`.
- `:8030` says the next edge at a run's interior end "alone finds in R and refuses".
  That edge now reaches `graph_beside`, and is refused only because it touches the graph.

The conclusions still hold, through `beside_of`'s vertex check and
`graph_beside`'s strictness. Those are exactly the two properties MAJOR 1 shows are unpinned.

**MINOR 3: the corner row's positive fixture is a self-crossing loop.**
- In `a_rulings_corner_with_a_third_wall_is_read_only_where_the_wall_is_on_its_face_side`,
  the other edge (`u = t, v = 1.5 − t`) and the third wall (`u = 0.97`) cross at
  `(0.97, 0.53)`, inside the cell `(0.95, 1.03) × (0.45, 0.55)`, with no vertex there.
- The presentation is still a valid superset. But the "on its face side" positive
  case is not a well-formed face, so it does not stand for the shape the unit reads.

**NOTE 1:** The tilted-slab re-pin comment credits `beside_line`. The PR body says
"a wall with the arc beside it", which reads like `graph_beside`. Unverified which
one it is, or why `Interval` stays at 16.

**NOTE 2:** `D`'s connectivity text for `beside_line` omits the sheet clip (item 4).

## Style

Questions exercised: Q1, Q2 (grep), Q3, Q4, Q5 (docs of touched fns), Q6, Q7.
Q8 not exercised: the file is 27.5k lines, and I read only the touched regions plus their callers.

- **Q1** `injective.rs:7452, 8168, 8344`: the "admitted analytic seam" predicate
  `!piece.whole && …seam(r)` is now written three times, in `corner_beside`,
  `beside_of` and `only`. `beside_of` and `corner_beside` are each "`alone` /
  `reach_holds_only` less the walls", and their docs say so. Two parallel census
  functions sit beside the originals they shadow. **sure**
- **Q1** `injective.rs:8312` vs `:7646`: `pieces_n` is `pieces_of` with `n` made
  a parameter, and its own copy of the bound ladder. **sure**
- **Q1** `injective.rs:4133-4179` vs `:8270-8300`: `wall_within` and
  `graph_beside` each carry the same halve-under-a-`WITHIN`-budget loop. Each has
  its own copy loop and its own `misses` closure (`:4152`, `:8280`). The `LEAVES`
  loop at `:7389` is a third instance of the same shape. **sure**
- **Q3** The ruling and corner rows' negative fixtures sit at `u = 1.02`, outside
  the face's own extent `(0, 1)` (`ruling_corner`). That is a geometry the sheet
  already clips, so the rows exercise `wall_within` only in a configuration that
  cannot occur on a valid face. **likely**
- **Q3** No row distinguishes the shear from no shear: `m = 0` was not mutated.
  The PR's claim that "the shear keeps two walls … as far apart" has no row
  that goes red without it. **unsure**
- **Q4** See MINOR 2: the code is right and the docs rotted, but the conclusions
  now rest on unpinned properties. The doc rot hides that. **likely**
- **Q6** The 52-cell and tour claims rest on a measurement with no register and a
  missing branch (MINOR 1). **sure**
- **Q7** `injective.rs:4092-4113`: `rebind` rebuilds a `Presented` field by field
  only to re-lifetime it. `Piece` has one lifetime that conflates the surface
  borrow with the `Local` borrow, and `rebind` is the workaround. **likely**
- **Q7** `graph_beside` takes eight arguments under
  `#[allow(clippy::too_many_arguments)]`, most of them unpacked pieces of
  `graph_read`'s state. **unsure**
- **Q2** The `beside_line` and `graph_beside` docs argue soundness at length.
  `beside_line`'s connectivity paragraph is wrong in the sheet-clipped case
  (NOTE 2). This is mild evidence that the length is not being re-read. **unsure**
