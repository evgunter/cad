# Review B: PR 8433 `embedcorner/brick-steep-end` at `e664974a24`

**Verdict: APPROVE-WITH-FIXES.** `past_line` implements (A) soundly; no MAJOR. The fix owed is a row
red when `R` stops holding the cell (M1): two such mutants survive. Runs: dev, private target, head.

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
   - Probe: a ruling `u = w`, `w ∈ {1.005 … 1.019}`, added in the row's "beyond" cell past the line:
     `present_chart` refuses `Local` at all four.
2. **Superset step. HOLDS (likely).**
   - `R ∩ Q ⊇` the face's part at both legs and both leans, with `x.1 == 0` and with `y.1 == 0`:
     the eight presentations in the row pass.
   - The mirror can reach a wall or vertex the hull did not. `reach_holds_only` is then asked of the
     mirrored ball and refuses `Local`. That costs only liveness, never soundness.
3. **Degenerate inputs. HOLDS (sure, by inspection).**
   - `lo == hi == 0` gives `(0, −0)`; `x.1 > 0` refuses `Local`. Reachable only for a zero-width image; safe.
   - `hi == −0.0` (from `max(−0.0, 0.0)`) fails `> 0.0` and mirrors exactly as `+0` does.
   - `hi` a rounding above `0`: the hull is kept and is thin.
     `a_quadrant_of_no_width_departs_at_its_arm` passes. It is a hand-built **plane** rectangle fed
     to `signed` / `sign_on`, so it supports the lever claim (the `Zero::Point` arm departs by
     `leaving(s)`, not by extent). It does not exercise `quadrant`'s thin path. The node-sector
     pair the lane measured has no row now (M2).
4. **`h` and the turn. HOLDS (sure).** `wraps` reads the mirrored footprint, after the mirror, so a
   doubled `R` past a turn refuses. `h = −lo` exactly doubles the hull on that axis.
5. **Rows and mutants. Partly HOLDS (sure).** The four rows pass, including
   `a_cylinders_corner_at_a_vertex_alone_is_its_quadrant`. Mutants of `past_line`'s else-arm:

   - Both rows red: `(lo, hi)` (hull kept), `(−hi, hi)`, `(lo, lo)`, `(lo, 1.0)`.
   - Line-corner row only: `(lo, −0.25·lo)`.
   - **Both rows pass:** `(0.0, −lo)` (`R` misses the cell) and `(0.5·lo, −lo)` (`R` holds half).

   - With the hull kept, the brick test is red again with the original refusal (26.5 s).
   - "Both leans" HOLDS: the loop returns the last `Err` only when every rung refused.
   - The rows assert only `> 0.01`, never the extent or that `R` holds the cell. See M1.
6. **Sweep. HOLDS with two omissions (likely).** I grepped for `lo().min(0.0)` / `hi().max(0.0)` and
   for `hi() <= 0`.
   - Agree on line clips and `present_line_corner` (a zero-width `Zero::Side` levered at the arm),
     on `beside_line` (already widens) and on `sign_on` (levers at the arm).
   - **Not in the PR's table:** `present_plane_corner` (`:10088`), the same hull, presenting
     `y = (0, 0)` as `Zero::Side` without refusing; and `present_plane`'s line edge (`:6068`) and
     cones (`:6318`), which answer `Vacuous` / `None` at `hi <= 0` for this shape (N1).
   - The 8 shared-Edge refusals cannot be `quadrant`'s: `present_quadrant` reads only a vertex the
     pair shares alone. I did not re-trace `graph_read`: UNSURE.
7. **Nothing certifies that should not.**
   - Pass: the brick's file with `a_ruling_through_a_box_corner_edge` and `parallel_cylinder_join`
     (28/28; the brick 142 s beside 27 others); topo's two modules (331/331); mesh's (4/4).
   - **Census door: NOT re-run. UNSURE.** The lane's files are not in any branch I can read.
     `TMP_GATE` (`embed/both-stuck-probe`) calls an `embedded(&Side, …)` that no longer matches
     today's signature. "Byte-identical, 3159 asks" stands on the lane's word.
8. **Cross-program edit. HOLDS (likely).** It appends a dated evidence section only, with no
   frontmatter or status change. It is consistent with the trace and with the unit's row. Its own
   "not checked" note is honest.
9. **Texts. HOLDS, with nits (S1, S2).** The argument is at `past_line`, reached from `quadrant`'s doc.
10. **CI.** Hosted jobs all `skipped` (draft). Locally: `run-gates.sh` rc 0 (base `f6f1dd25ae`),
    `work.py lint` ok, `cargo fmt --check -p topo` clean.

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
    describes the planar corner reading's `Vacuous` at `≤ 0`.
  (A) is still sound and the ruling stands, but the logged reason is not accurate. The same shape
  now gets two answers: `Vacuous` on a plane, the mirrored `R` on a cylinder.

## Style

Exercised: Q1, Q2, Q3, Q4, Q6, Q7. Not: Q5, and Q8 (`injective.rs` is ~40k lines; I read the
functions named above and the rows, not the whole file).

- **S1** `injective.rs:10796–10798`. `past_line`'s doc attributes to `present_quadrant` an argument
  "for any rectangle holding the cell and `V`", which that doc does not state: it states it of `R`
  as defined. The generalisation is the PR's own step and should read as one. Q2, likely.
- **S2** `injective.rs:10786–10810`. 22 doc lines for a one-line function, partly restating
  `present_quadrant`'s "Why …" instead of pointing to it; "which [`quadrant`] does not read" is
  hard to parse. Q2, unsure.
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
- **S7** Unit row, "Measured": the census tallies, the PR's evidence that nothing newly certifies,
  live only in prose, with no guard or register. Q6, unsure.
- **S8** (off-target, main) `topo/src/census.rs:24276`: review-probe modules merged? Unsure.
