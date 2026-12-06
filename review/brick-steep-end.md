# Review B: PR 8433 `embedcorner/brick-steep-end` at `e664974a24`

**Verdict: APPROVE-WITH-FIXES.** `past_line` implements (A) soundly. No MAJOR. The one fix is a row
that goes red when `R` stops holding the cell (M1). No row does today: two such mutants survive.

All runs: dev profile, private target, a worktree at the head.

## Claims

1. **Premise. HOLDS (sure).**
   - `present_quadrant`'s doc (`injective.rs:10641`) states the argument of `R`, not "of any
     rectangle". Its steps use only three things: `R ⊇ cell ∪ {V}`, `R` a rectangle in the affine
     frame (so `R` off `Q` is connected), and reads made over `R`. So it carries over to the mirror.
     The phrase "holds for any rectangle … that its reads pass" is `past_line`'s gloss (`:10797`),
     not a quotation.
   - Every read is of the mirrored `R`. `reach` is built from `x, y` after `past_line` (`:10715`).
     `footprint`, `wraps`, `copies` / `copy_misses`, `reach_holds_only` (via `reach.ball()`) and
     `leaves_line` (twice per leg) all read `reach`. The presented rectangle is `(0, x.1) × (0, y.1)`.
     Nothing still reads the old hull.
   - Probe: a ruling `u = w` added inside the cell past the line, `w ∈ {1.005, 1.01, 1.015, 1.019}`,
     on the row's cylinder at the "beyond" cell. `present_chart` refuses `Local` at all four.
2. **Superset step. HOLDS (likely).**
   - `R ∩ Q ⊇` the face's part at both legs and both leans, with `x.1 == 0` and with `y.1 == 0`:
     the eight presentations in the row pass.
   - The mirror can reach a wall or vertex the hull did not. `reach_holds_only` is then asked of the
     mirrored ball and refuses `Local`. That costs only liveness, never soundness.
   - The only cells this can change were refused before. `hi > 0` is unchanged, so no presentation
     that existed before is altered.
3. **Degenerate inputs. HOLDS (sure, by inspection).**
   - `lo == hi == 0` gives `(0, −0)`, and `x.1 > 0` refuses `Local`. It is reachable only if the
     affine image of a cell has no width, and it is safe.
   - `hi == −0.0`, from `max(−0.0, 0.0)`: the test is `> 0.0`, so it mirrors exactly as `+0`.
   - `hi` a rounding above `0`: the hull is kept and is thin.
     `a_quadrant_of_no_width_departs_at_its_arm` passes. It is a hand-built **plane** rectangle fed
     to `signed` / `sign_on`, so it supports the lever claim (the `Zero::Point` arm departs by
     `leaving(s)`, not by extent). It does not exercise `quadrant`'s thin path. The node-sector
     pair the lane measured has no row now (M2).
4. **`h` and the turn. HOLDS (sure).** `wraps(periodic, footprint)` is checked after the mirror, on
   the mirrored footprint, so a doubled `R` past a turn refuses. `h = −lo` gives exactly twice the
   hull's extent on that axis.
5. **Rows and mutants. Partly HOLDS (sure).** The four rows pass, including
   `a_cylinders_corner_at_a_vertex_alone_is_its_quadrant`. Mutants of `past_line`'s else-arm:

   | else-arm | line-corner row | pair row |
   |---|---|---|
   | `(lo, hi)` (hull kept) | red | red |
   | `(−hi, hi)` | red | red |
   | `(lo, lo)` | red | red |
   | `(lo, 1.0)` (wide) | red | red |
   | `(lo, −0.25·lo)` | red | pass |
   | `(0.0, −lo)` (**`R` misses the cell**) | **pass** | **pass** |
   | `(0.5·lo, −lo)` (**`R` holds half**) | **pass** | **pass** |

   - With the hull kept, the brick test is red again with the original refusal (26.5 s).
   - "Both leans": the loop breaks at the first `Ok` and otherwise returns the last `Err`, so
     `Local` means every rung refused. HOLDS.
   - The rows assert only `> 0.01`, never the extent or that `R` holds the cell. See M1.
6. **Sweep. HOLDS with two omissions (likely).** I grepped for `lo().min(0.0)` / `hi().max(0.0)` and
   for `hi() <= 0`.
   - Line clips and `present_line_corner`: `Zero::Side` of no width, levered at the arm. Agree.
   - `beside_line`: already widens. Agree.
   - `sign_on`: levers at the arm. Agree.
   - **Not in the PR's table:** `present_plane_corner` (`:10088`) builds the same hull
     `(lo.min(0), hi.max(0))`. It presents `y = (0, 0)` as `Zero::Side` and does not refuse, so it
     is outside this gap.
   - **Not in the PR's table:** `present_plane`'s line edge (`:6068`) and its cones (`:6318`)
     answer `Vacuous` / `None` at `hi <= 0` for this same shape (N1).
   - The 8 shared-Edge refusals cannot be `quadrant`'s: `present_quadrant` reads only a vertex the
     pair shares alone. I did not re-trace `graph_read`: UNSURE.
7. **Nothing certifies that should not.**
   - The brick's file, plus `a_ruling_through_a_box_corner_edge` and `parallel_cylinder_join`:
     28/28 pass. The brick took 142 s, run beside 27 others.
   - `topo` `presentation_rows` + `margin_rows`: 331/331. `mesh` `winding_rows`: 4/4.
   - **Census door: NOT re-run. UNSURE.** The lane's files are not in any branch I can read.
     `TMP_GATE` (`embed/both-stuck-probe`) calls an `embedded(&Side, …)` that no longer matches
     today's `embedded(&Geometric, faces, …)`, so porting it means rework. The "byte-identical,
     3159 asks" claim stands only on the lane's word.
8. **Cross-program edit. HOLDS (likely).** It appends a dated evidence section only, with no
   frontmatter or status change. It is consistent with the trace and with the unit's row. Its own
   "not checked" note is honest.
9. **Texts. HOLDS, with nits (S1, S2).** The argument is at `past_line`, and `quadrant`'s doc points
   to it. A stranger finds it from `quadrant`.
10. **CI.** Draft: every hosted job is `skipped`. Locally on the head: `scripts/run-gates.sh` rc 0
    (GATE_BASE `f6f1dd25ae`), `work.py lint` ok, `cargo fmt --check -p topo` clean.

## Findings

- **M1 (MINOR, DEMONSTRATED as a surviving mutant).** No row guards the step soundness rests on,
  `R ⊇ cell`. The mutants `(0, −lo)` and `(lo/2, −lo)` pass every row while dropping the cell's
  reach below the line from every read (`reach_holds_only`, `leaves_line`, `copies`). The rows
  check only that `R ∩ Q` is presented and wide. My wall probe did not separate the mutants from
  the code: both refused, I think because the ball's slack or the extra local edge refuses first.
  So whether the mutants are actually unsound is not demonstrated. What is owed is a row where a
  boundary lies in the cell below the line, within the hull but outside the mutant `R`, which must
  refuse.
- **M2 (MINOR, BY-INSPECTION).** "A cell that reaches `Q` by only a rounding needs nothing" rests on
  a measurement (the node-sector pair at `5.2e-16`) whose row was removed with the touch
  (`4fc335b74`). The row cited in its place, `a_quadrant_of_no_width_departs_at_its_arm`, is a
  plane rectangle built by hand and fed to `sign_on`, not `quadrant`'s path. So nothing goes red if
  the thin path stops certifying. Unguarded and unscheduled.
- **N1 (NOTE, likely).** The reason given for declining (B) ("it changes what `Vacuous` means at the
  walk level") is contradicted in the tree:
  - `vacuous` (`present_chart`'s doc, `:4228`) already answers a cell touched along its whole side
    by a non-face line as holding none of the face;
  - `present_plane`'s line edge (`:6068`, `y.hi() <= 0.0` → `Vacuous`) and its cone pieces
    (`:6318`) do the same for exactly this shape;
  - the closed row `a-vertex-alone-quadrant-a-cell-holds-along-one-edge-has-no-width-to-depart-across`
    describes the planar corner reading returning `Vacuous` at `≤ 0`.

  (A) is still sound, and the ruling is the orchestrator's. But the decline's logged reason is not
  accurate. The same shape now gets two answers: `Vacuous` on a plane, the mirrored `R` on a
  cylinder.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Not exercised: Q5 (module doc) and Q8. `injective.rs` is about 40k
lines, and I read `present_quadrant`, `quadrant`, `past_line`, `sign_on`, `present_plane`,
`present_plane_corner` and the rows, not the whole file.

- **S1** `injective.rs:10796–10798`. `past_line`'s doc attributes to `present_quadrant` an argument
  "for any rectangle holding the cell and `V`", which that doc does not state: it states it of `R`
  as defined. The generalisation is the PR's own step and should read as one. Q2, likely.
- **S2** `injective.rs:10786–10810`. 22 lines of doc for a one-line function. The soundness half
  partly restates `present_quadrant`'s "Why the face's part of the cell lies in `Q`" rather than
  pointing to it. The phrase "which [`quadrant`] does not read" is hard to parse. Q2, unsure.
- **S3** `injective.rs:10715–10716`. The name `past_line` reads like a predicate or a position, not
  "`R`'s range on an axis". It also takes the hull already widened by its caller, so the
  widen-to-`V` and the mirror are split across two places. I would have one helper take the cell's
  interval. Q7, unsure.
- **S4** `injective.rs:6068, 6318, 10717`. Two spellings of one rule. A cell whose face part is on
  its side is `Vacuous` in the planar readings and `Local` (now mirrored) in the quadrant. No
  sentence reconciles them. Q1, likely; same root as N1. Look also at `present_line_corner` and
  `present_plane_corner`, which present a zero-width `Zero::Side` instead: a third answer.
- **S5** `injective.rs:10088`. The same hull construction as `quadrant`'s, missing from the PR's
  sweep table. The table says its grep was for width gates, and this site has no gate, so the grep
  was blind to hull constructions as such. Q1 / Q4, sure that it was omitted, unsure that it
  matters.
- **S6** `injective.rs:28802`. The row's assertion `q.x.1 > 0.01 && q.y.1 > 0.01` is monotone in
  the easy direction: a wider or misplaced `R` passes it (M1). Q3, sure.
- **S7** Unit row, "Measured". The brick's time (46.6 s) and the census tallies are measurements
  with no guard or register. The time is incidental. The tallies are the PR's evidence that nothing
  certifies newly, and they live only in prose. Q6, unsure.
- **S8** (off-target, pre-existing on main) `crates/topo/src/census.rs:24276` and
  `crates/topo/src/splitting/rules.rs:1328`: modules named `edge_view_review_probes` sit on main.
  Review probes look to have merged. Not this PR. Unsure.
