# Review: PR 8032 (drum-rounding), frozen head `d62a42548c`

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. Soundness held in every cell I built and
under every mutant I ran. The fixes owed are a stale step-1 comment in the changed function
and a body row that asks fewer poses and scalars than the program requires (MINOR 1–2).

## What I executed (dev profile, topo lib, this container)

- **Mutants** (script: `review/drum-rounding-mutants.py`), each run over all 260
  `injective::` rows of topo's lib:
  - M0: the old `find(inside)` choice.
  - M1: step 2 reads `piece.local`, not `R`'s ball.
  - M2: `apart` dropped.
  - M3 (mine): the *farthest* run chosen.
  - M4 (mine): ties broken last-first.
- **Probes**, committed on this branch in `crates/topo/src/injective.rs`, `presentation_rows::review_probe_*`:
  - (a) A side sweep. 5,736 cells, each wholly on one side of the radius-0.7 disk's rim: 97 azimuths
    × 2 sizes (1e−2, 7e−4) × 7 gaps (1e−15 … 0.1) × inside/outside × all four
    `(plus, sense)`. For every presented `Zero::Curve` side I checked it against the true face side.
  - (b) Tie cells at the disk's centre. Both runs lie at the same gap there, across either column axis.
  - (c) An inside cell with a line edge in the gap, one just past the rim, and one far past it.
- **CI read** for the frozen head, run 46901305641, all jobs on `d62a42548c`. I read the logs of
  lint, kernel and app.

## Claims

**1. Sound: HOLDS (DEMONSTRATED for the cells built, BY-INSPECTION for the proof).**
- **Probe (a):** all 5,736 cells were presented and **0 had the wrong side**. 3,104 of them were
  ≥ 0.02 off the rim, and that included cells on the far side of the curve from the face
  (outside cells of the disk, inside cells of the annulus). For each one the face's part of the cell
  came out empty or whole as it should.
- **Probe (c):**
  - The line in the gap reads `Local`.
  - The line just past the rim also reads `Local`. `R`'s ball reaches it, which is conservative.
  - The far line leaves the cell `Of`.
- **By inspection:** step 3's segment argument uses only `R` = columns × hull(cell, g). `apart`
  checks every other run's reach that can meet the columns, with copies ±1 on a periodic axis.
  The chosen run's own copies lie past `rb`, because `whole_turn` refuses `rb` ≥ T − ulps and `rb`
  holds `g`. That argument does not need the run to meet the cell.
- **Not built:** a periodic-chart cell beside a copy a turn away (I found no cylinder fixture for a
  curve graphed over `v`). I argue it from the `whole_turn`/`apart` bound above.

**2. "The nearest-run choice carries no soundness weight": HOLDS (DEMONSTRATED).**
- **M3, the farthest run:** 19 rows go red, every one a completeness red ("the rim is presented",
  "inside the circle: None", `Split` where the row expects a `Certified`/`Cusp` outcome). None
  certifies anything it should not.
- **M4, the last of ties:** 0 red.
- **Probe (b), ties:**
  - The centre cell `(−0.02,0.02)²` reads the top run with `YHi`.
  - Nudged to `(−0.02,0.0199)²` it reads the bottom run with `YLo`.
  - Both are correct, and both flip with `sense`.
  - The inside cell of (c) is itself a tie: it reads over `u` by the lower run, `R` = `(−0.247, 0.02)`,
    and the upper run lies outside `rb`.
- **By inspection, enclosure versus exact position:** `gap` ranks by each run's *whole-run* reach
  hull. Step 2 builds `rb` from the *narrowed* `g`. A run that is nearer by enclosure but truly
  farther gets chosen; the truly nearer run then lies between the cell and the chosen one, so it
  meets `rb` and `apart` refuses. That costs completeness (`Local`), never soundness.
- **NaN reach:** `gap` reads it as 0 (`f64::max` drops the NaN), so a poisoned run is now *preferred*.
  `is_bounded(g)` or `monotone_run` then refuses it. Before the change it was skipped and refused
  through `apart`. The outcome is the same (refusal).

**3. The mutants reproduce: HOLDS (DEMONSTRATED).**
- M0: the three new unit rows go red. I did not run the body rows under M0.
- M1: red on `a_cell_beside_the_rim_is_not_read_past_an_edge_in_the_gap`, with
  `left: Of((0.6997142273814356, 0.745), (-0.02, 0.02)) right: Local` ("the line in the gap").
  That is the presentation past the edge in the gap, the reason the row's name gives.
  - M1 also reds `another_edge_in_reach_of_the_widened_rectangle_refuses` and
    `an_edge_in_reach_of_the_widened_corner_refuses`. The PR does not report these; they are
    consistent with it.
- M2: red on `a_second_run_in_reach_of_the_widened_rectangle_refuses` only, as reported.

**4. Nothing certifies that should not: HOLDS (CI + measure files).**
- **Tour:** I diffed `drum-walk-before/after.txt`. 82/85 before and after, and the three `bench*`
  are `Crosses` both times. Only the four split counts the PR names moved
  (10149→10095, 713→709, 1187→1185, 2362→2355).
- **Pinned refusals:** they ride kernel CI, which is green (7838 + slow-set 81 passed).
- **NOTE:** the "census door" files cover only **4 tests** (two drum rows, the cavity, the
  collinear-cap drum), and none of them is a `Crosses` row. So "no verdict moved from `Crosses`"
  rests on CI and the tour, not on the door measurement. The PR body reads as if the door showed it.

**5. Diagnosis: HOLDS for the fix's placement; UNSURE (likely) for "children of near pairs".**
- `refused-before.txt` holds 312 `cert` and 168 `dist` exits.
- After the fix the door shows the drum `Embedded`, with discharged 6618 → 903 and no `dist` exit.
  So fixing the presentation removes the distance exits, which places the fix correctly.
- The trace prints no parent, and both kinds sit at d=40. I did not verify the ancestry by execution.
- **The EMBEDWALK row describes a real gap.** Two abutting rectangles (separation `[0, 3e−3]`), one
  of them an off-face cell that the ball-only `cell_region` keeps, cannot be parted by distance, and
  no certificate is asked. The fix leaves that walk path as it was (the distance and region tests are
  untouched); it only stops the drum reaching it. `work.py lint` passes.

**6. Rows: PARTLY FALSIFIED (MINOR 1).**
- The witness row asks `FOUR_POSES` × {f64, Interval} on non-dyadic coordinates, which meets the bar.
- The replacement is stronger than the pin: `Refused(Budget)` at f64 as built becomes `Embedded`
  in 4 poses × 2 scalars.
- Both slow-set names exist and ran in CI's slow set (PASS 4.7 s and 2.6 s). The real
  slow-set check is green in kernel (`1529 of 2819 … checked`, no dead entry).
- But `every_drum_of_the_ring_family_holds_as_built` asks only as built and only at f64.

**7. CI: HOLDS.**
- Run 46901305641 on `d62a42548c`: `test (kernel)` and `test (app)` succeeded.
- `lint` failed only at `scripts/gates/bit-identity-consumer.sh`, the same gate that fails on the
  base's run 46849770086, lint job 143355267236.
  - The `slow-set entry matches no test: b: n::z` errors in the lint log come from `--selftest` fixtures.
- Mesh-budget was still in progress; I did not wait for it.

## Findings

- **MINOR 1** (BY-INSPECTION): `crates/sweep/tests/self_intersection_proves_injectivity.rs`,
  `every_drum_of_the_ring_family_holds_as_built`, asks 8 drums as built at f64 only.
  - `work/embedcorner/program.md` (main) requires every body row in the poses at both scalars, or
    pinned.
  - Five of the eight (r = 0.7, 0.3, 1.1, 0.9, 1.3) are the ones this fix moves, and only r = 0.7
    is asked beyond f64/as-built.
  - The PR body does not disclose the narrowing, and nothing schedules it.
- **MINOR 2** (BY-INSPECTION, stale text at the changed site): `crates/topo/src/injective.rs:7401`
  still reads "Step 1: the ONE run in reach of the cell". After this change several runs can be in
  reach, and the one read is the nearest.
  - `present_curved`'s doc, step 1 (≈line 5250): "exactly one is in reach of the cell".
  - `apart`'s doc (≈7781): "its pieces running on from the curve over the columns to the cell".
    That sentence argues that the ±1 copies are only defence, and it rests on the run reaching the
    cell, which no longer holds. The ±1 copies are still checked, so this is not unsound.
  - The doc rotted; the code is right.
- **NOTE 1:** a presentation is now unbounded in distance. The disk's centre cell presents by a
  run 0.68 away, `R` = `(−0.02,0.02)×(−0.02,0.7)`. It is sound, but `R`'s ball and the separator's
  monotonicity are then read over large rectangles. The walk asks only near cells, and the tour's
  splits fell, so I measured no cost.
- **NOTE 2:** the unit's `What a fix needs` (main) asked for "an amount the band decides". The fix
  needs no band, because the proof does not depend on distance. That is better than the letter of
  the unit.
- **NOTE 3:** `work/embed/a-cell-whose-side-…md:60` on this base still names the retired pin
  `a_drum_of_radius_0_7_runs_out_of_depth_off_its_half_circle`. Main moved the unit to
  `work/embedcorner/`, so the merge should resolve it; check after the merge.

## Style

Questions exercised: Q1 (prose and constants greps over `graph_read`/`latitude_seam`), Q2, Q3
(mutants), Q4, Q6, Q8 (partly: `injective.rs` is ~25.9k lines, and I read `graph_read`, `apart`,
`alone`, `present_curved`'s doc and the new rows, not the whole file). Not exercised: Q5 beyond
those docs, and Q7.

- `crates/topo/src/injective.rs:7423` `gap`, `:1433` `Params::nearest`'s `over`, and
  `crates/topo/src/chain_parity.rs:87` `gap`: one formula, the distance from an interval to a range,
  written three times.
  - The new closure adds a third copy beside an existing `pub(crate)` helper.
  - I would also look for other `(lo - b).max(a - hi).max(0.0)` shapes in `clearance.rs` and
    `cell_region.rs`.
  - Confidence: sure.
- `crates/sweep/tests/common/latitude_seam.rs:119` `chart_line` is now dead. Its only caller was
  the old `ring_on_cap`. `#![allow(dead_code)]` in `common/mod.rs:143` hides it.
  - `ring_on_cap_at` re-inlines `vertex_at` (`:71`, `q.distance(p) <= 1e-12`) and `leaving` (`:79`)
    with its own `near` tolerance check.
  - The two `1e-12` tolerances are near-parallel spellings of one lookup.
  - Confidence: sure (dead code), likely (duplication).
- `crates/topo/src/injective.rs:7401`, `:5250` and `:7781` are the stale "one run in reach" and
  "running … to the cell" premises from MINOR 2.
  - This is a class: any prose in `injective.rs` that says a graph run "meets" or "is held by" the
    cell is now a premise this PR moved.
  - Sweep `rg -n 'meets the cell|held by the cell|in reach of the cell' crates/topo/src/injective.rs`.
  - Confidence: likely.
- `crates/topo/src/injective.rs` `the_drums_disc_and_annulus_certify_across_the_ring_at_the_windows_tangent`
  hard-codes three cells (`ANNULUS_CELL`, `CROSSED_CELL`, `BESIDE_CELL`) taken from one tree's
  halving.
  - The constants are fine as fixtures. But a row that goes red only at those exact bounds does not
    follow the drum if the windows move again, which they did twice (unit file, 11-18 and 11-21).
  - The body row is the real guard.
  - Confidence: unsure.
- `a_cell_the_rim_passes_beside_is_read_by_the_rim_over_its_columns` checks that `R` reaches the
  ring at `v.1` only, and does not check the side. Under M3 it went red only because the cell went
  unread.
  - A wrong-side presentation of these two cells would pass it, so the row cannot go red on the
    soundness question its neighbours ask.
  - Probe (a) shows the side is right today.
  - Confidence: likely.
- The PR body's "Sweep (§5)" names its pattern (`find(.. inside ..)` and closed-range tests). It is
  blind to doc prose that encodes the old premise, which is MINOR 2's class.
  - Confidence: sure.
- The new `graph_read` comment (`:7417–7422`) is longer than the three lines of code it defends. It
  is accurate, and it is the right place for the argument.
  - Confidence: unsure that this is an issue at all.
