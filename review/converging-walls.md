# Review A: PR 8029, converging-walls (frozen head `08983c05b2`)

**Verdict: APPROVE-WITH-FIXES.** Every soundness claim I could execute held, the
three mutants the PR reports reproduce, and the tour reproduces line for line.
The one fix: three guards that carry soundness (the copies by whole turns in
both checks, and `wall_within`'s strictness) can be deleted with nothing in
the PR's suite going red.

**What I executed** (my branch `embedcorner/review-converging-walls-a`, commit
`ae99fc2544`. Mutants are switched by `REVIEW_MUTANT` so there is one build;
probe rows sit in `presentation_rows` as `probe_*`):
- 4 probe rows, 40 constructed cells, on the real code: all `MUST Local` cells refuse.
- 8 runs of the mutant matrix over `injective::` (264 tests). The four new
  mutants were then run together over the whole topo lib (3404 tests).
- Baseline topo lib, dev profile.
- Release `embed_walk` on a clean worktree of the head.
- CI logs of the head and the base.
- Not run: the sweep census rows, the census door. The PR's measure branch
  `embedcorner/converging-walls-measure` is **not on origin**, so the
  trace table cannot be replayed (see NOTE 1).

## Claims

1. **`beside_line` is sound: HOLDS.** `probe_beside_line`, on the ruling row's cell:
   - Two kinds of wall dip across `u = 1` between samples, and both are `Local`:
     a wavy wall peaking at 1.0005 (period 0.063 in v), and a cosine bump
     reaching 1.0001 only near v = .75. Their twins peaking at 0.995 and 0.9999
     read `Of`.
   - A wall exactly on the line (`u = 1.0`, the face side's edge, so tangent to
     R's inner side) is `Local`.
   - Copies at `1.02 ± 2π` are `Local`, and copies at `0.97 ± 2π` read the same
     as at 0.97.
   - By inspection: `ChartCurve::narrow` is image ∩ mean-value form, both
     valid enclosures. `inside` clamps to the cell and is strict on every side of
     R inside the cell. The D argument holds as built: R ⊆ cell, and a single
     clip is guaranteed because the alone-reading sees only S.
2. **`graph_beside` is sound: HOLDS.** `probe_graph_beside`, on the floor's quarter disc:
   - These walls are all `Local`: circles of radius .5, .2 and .05 crossing the
     arc twice inside the columns (u = .935 and .955); the secant through the
     same two points; a near-vertical run (columns are `v` near (1, 0)) crossed
     at v = .16; and circles about (ε, 0) for ε = 1e-2…1e-4 crossing at u = .945.
   - The inner chord, the row's r = .5 tangent, and the vertical-run tangent
     all read `Of`.
   - `probe_graph_beside_copies` (cylinder, column `u` periodic): walls shifted
     by ±2π read exactly as unshifted, in all four sense/side combinations.
   - By inspection: comparing ℓ = b − m·a is exact at a shared column for any
     finite `m`. `narrowed` is an outer bound, so the 16 strips cover R's
     columns. Each strip's copy on `other` is R's, because rb < a turn and holds g.
   - "No angle is read" is true of the argument, not of the reading. With
     STRIPS fixed and no refinement of the graph side, the slow tangents at
     ε = 1e-3 and 1e-4 refuse in this cell. That is completeness only (NOTE 4).
3. **Three-wall corner: HOLDS.** `probe_corner_beside` gives `Local` for a third wall
   at `u = 1.0` exactly and for one at `1.02 − 2π`. Copies on the face side read.
   - A slanted third wall that crosses the line's edge at v = .6, outside the
     hull, is read. I argued that sound: D1, plus the strip along the line's
     continuation up to the vertex, holds no boundary and meets the vertex's
     outside.
   - A third wall meeting the corner's *other* edge inside R is admitted. The
     PR's own positive row does this: the wall at u = .97 crosses
     `u = t, v = 1.5 − t` at (.97, .53), inside the cell. This is sound for the
     presentation, because D1's argument never uses W ∩ O = ∅. The fixture is
     an invalid face boundary, though (NOTE 2).
   - No vertex but the corner's is admitted (`corner_beside` reads both `near`
     and `piece.local`). The curve corner's RunOn branch still requires
     `beside` to be empty.
4. **Connectivity of D as built: HOLDS (by inspection).** `beside_line` keeps only a
   `Map::Chart` `Of` read over local \ {W}, and requires that no vertex is in reach.
   `graph_read`: R = the cell's columns × rb ⊇ the cell, and the graph is
   continuous over the columns. The case where R is widened through a corner,
   then grown along a run, still requires `beside` to be empty.
5. **Shared step-2 change: HOLDS.**
   - What I ran: the full topo lib at the head, with my probes and hooks inert.
     3401 passed. The 3 failures are not this PR's:
     - `face_normal::…no_source_file_folds_the_bit_by_hand` is my probe text tripping a source scan.
     - `square_search::the_square_wall_arm_agrees…` is a random fuzz seed, `0x09bd1998013c1517`.
     - `offer_rows::every_offered_tolerance_passes_just_below_it` fails here in the
       debug profile alone, without any mutant.
   - CI ran the sweep census rows (kernel job, green).
   - `beside_of(…)` returning empty is `alone`, verified by reading both.
6. **Mutants.** The three in the PR **reproduce**:
   - `beside_line_skip` → the ruling row goes red.
   - `graph_true` → the arc row and `an_edge_in_reach_of_the_widened_corner_refuses` go red.
   - `corner_skip` → the corner row goes red.

   Mine **FALSIFIED** the claim that a mutant admitting one ulp, or skipping
   copies, goes red somewhere:
   - `within_ulp` (`>`/`<` → `>=`/`<=`), `within_nocopies` (only `[0, 0]`) and
     `graph_nocopies` are red **only on my probes**.
   - Together with `graph_ulp` they leave the whole topo lib exactly as at
     baseline: the same 3 unrelated failures, 3401 passed.
   - `graph_ulp` is red nowhere. Interval strips never touch a wall box
     exactly, so it is probably equivalent in practice.
7. **Nothing certifies that should not: HOLDS where I could run it.**
   - Tour, release, on the head: `WALK TOTAL 82 of 85 hold`. `bench`, `bench60`
     and `bench90` are `Crosses (1v1, 8v1)`. The seven split counts match the
     body exactly: 10116, 1388, 651, 569, 106, 1146, 2279.
   - CI's demos job was *skipped* on this head, so this run is the only
     verification of the tour.
   - Re-pin `an_edge_in_reach_of_the_widened_corner_refuses`: right, not
     weakened. The 1.0065 line is outside R, so its admission is vacuous. The
     new 0.99995 line crosses the arc in R at y = ±.01 and refuses, and it is
     what `graph_true` turns red.
   - Tilted-slab f64 16→13: **UNSURE**. It is green on the gate's slow set at
     the head, but I did not trace which three cells changed.
   - Census verdicts: not replayed, because the measure branch is absent.
8. **Rows: HOLDS, with a NOTE.**
   - The three rows carry the residue the body names, and the unit row closes with pointers.
   - The body row is `f64` only, and its doc says why at the claim site
     ("the booleans build at the point scalar"). The program requires both
     scalars "or pinned refusing", so this is the brief's permitted "why not".
     The four poses are `FOUR_POSES` (a generic axis, a generic mirror plane,
     non-dyadic by a 0.4 rad turn).
   - Every row's *Evidence* cites the missing measure branch.
9. **CI on `08983c05b2`: HOLDS.**
   - kernel: success. app: success.
   - corrupt input: success; this run's seed did not panic.
   - lint: failure, only in `bit-identity-consumer.sh`, on `geom-brep/src/extent.rs`
     and `geom/src/cover/tests.rs`. The `##[error] slow-set …` lines are the
     selftest's fixtures. The base `2c713e9227` fails lint the same way.
   - The mesh budget job is not gating; not waited on.
   - The new sweep rows ran in the gate's slow set, all green:
     `a_cut_rod…stub…` in 12.5 s, and `…tilted_slab…curved_corners`.

## Findings

- **MAJOR (DEMONSTRATED): no row guards the copies by whole turns or the strictness
  of the two new checks.** Copies: `wall_within` at `injective.rs:4160`
  (`copies(…)`), and `graph_beside`'s `copies` loop. Strictness: `inside`'s
  `lo > r0` / `hi < r1`. Remove any of them and the whole topo lib stays green;
  `probe_beside_line`, `probe_corner_beside` and `probe_graph_beside_copies` go
  red. A wrong admission certifies a crossing, and these are the guards that
  stop it on a periodic chart and at a touch. The probes can be lifted as rows.
- **MINOR:** `past_read`'s argument (`injective.rs:~9021`, "Nothing of the shared cell but
  `E` and its ends is in `R`'s reach ([`alone`])") is now false where the conic
  `through` branch admits a **shared** wall beside. The conclusion still holds:
  `graph_beside` puts W strictly off the whole run, so W ∩ O = ∅ in R. The
  premise it cites needs re-stating, and the code is right. Confidence: likely.
- **NOTE 1:** `embedcorner/converging-walls-measure` does not exist on origin, though
  the PR body, the brief and all three filed rows cite it as evidence. The trace
  table and "52 in all" cannot be checked.
- **NOTE 2:** `a_rulings_corner_with_a_third_wall_is_read_only_where_the_wall_is_on_its_face_side`
  pins `Of` for a fixture whose third wall crosses the corner's other edge
  inside the cell. That is two edges of one face crossing with no vertex. The
  admission is sound, but the row's positive case is an invalid face.
- **NOTE 3:** `present_vertex_corner` and `present_wall` stay on `alone`/`reach_holds_only`.
  The §5 sweep discloses both and files neither; `present_plane_corner` is
  filed in (b).
- **NOTE 4:** `graph_beside` refines only the wall, never the 16 graph strips. Walls
  ~5e-5 apart at u ≈ .945 refuse in the row's cell (ε = 1e-3 probe). That is
  completeness, not soundness.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q8 was exercised only partly:
`injective.rs` is 27 850 lines, and I read every touched region and `graph_read`
whole, not the whole file. Q5 was not exercised.

- `injective.rs` (`pieces_n`, `pieces_of`). `pieces_n` is `pieces_of` with `n` for
  `PIECES` and tuples for `Interval`: one rule, spelled twice, written side by
  side. **sure**.
- `wall_within` and `graph_beside`. The halve-under-`WITHIN` loop, the `misses`
  closure (written identically twice), and the `pieces_of` → `reach_of` →
  `copies` preamble are copies. A third caller will make a third copy. Look also
  at `leaves_line`'s piece loop. **sure**.
- `only`, `beside_of`, `corner_beside` (lines ~7461, 8177, 8354). The seam-admission
  predicate `!piece.whole && …arc.is_some() && seam(r)` is now written three
  times. `beside_of` re-derives `only` instead of calling it, and `alone` /
  `beside_of` are an almost-parallel pair, one per reader (`present_wall` keeps
  `alone`). **sure**.
- `rebind` copies `Presented` field by field to change a lifetime. Any new field
  has to be added by hand. Nothing in the diff says so. **likely**.
- `graph_beside`: 8 arguments under `allow(too_many_arguments)`. The tuple-typed
  `rect`, `(ta, tb)` and the bool `above` invite swaps. **likely**.
- `graph_beside`: `let m = if m.is_finite() { m } else { 0.0 }` is a silent
  fallback. It is sound for any `m`, but it hides a non-finite slope the module
  otherwise refuses loudly. **unsure**.
- The rows (Q3): each pins one fixture per side, far from the decision (w = .97 / 1.02).
  None goes red as the guarantee degrades (touch, a turn away). That is the
  MAJOR's root. **sure**.
- `beside_line`'s doc: "(the cover)" names nothing I could find. The connectivity
  argument is longer than the 40 lines it defends, and the PR body repeats it a
  third time. **unsure**.
- `beside_wall`'s three-wall arm swallows `present_corner`'s typed `Err`
  (`and_then(Result::ok)`) into `Local`. A `Structural` corner becomes `Local`
  there. **unsure** whether any caller reads the difference.
