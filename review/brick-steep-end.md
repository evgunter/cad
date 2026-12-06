# Review A: PR 8433 `embedcorner/brick-steep-end` at `e664974a24` (dual FULL)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The mirror is sound: every read `quadrant` makes is of the
mirrored `R`, and `Departure` only signs separators, never claims `Crosses`, so a superset `R ∩ Q` can
only cost certification. Two MINOR text fixes: one comment and one doc sentence that the mirror made untrue.
Probes and switches are on this branch (`e04250c28`, `2d22380aa`; `QPROBE`, `MUT_PAST_OFF`, `TMP_GATE`). Dev profile, private target directory.

## Claims
1. **Premise. HOLDS (sure).**
   - `present_quadrant`'s argument (`injective.rs:10641`) is stated of "`R`", which its doc defines
     (now with the mirror), not "for any rectangle". The phrase "any rectangle holding the cell and `V` that its reads
     pass" (`:10791`) is `past_line`'s paraphrase. The paraphrase is right, though: the steps use only that `R` is a
     rectangle holding the cell and `V` (so `R` off `Q` is a connected L meeting `V`) and that the reads pass on `R`.
   - Each read uses the mirrored `x`/`y`:
     - the no-width gate (`:10717`);
     - `reach` → `footprint` → `wraps` (`:10740`);
     - `copies`/`copy_misses` on that footprint;
     - `reach_holds_only(…, &reach, …)`;
     - `leaves_line(…, &reach, …)` per leg per axis;
     - the presented `(0, x.1)×(0, y.1)`.
     Nothing reads the old hull. The probe shows each refusal firing on the mirrored `R` (next items).
   - Face off the line inside a `hi == 0` cell: a weave that crosses back over the ruling inside the cell beyond
     it is refused at `leaves_line`, both leans. The reflex corner from beyond is `Structural`. Below the crossing
     it presents, and is sound: the leg stays in `Q` within `R`.
2. **Superset. HOLDS (sure, DEMONSTRATED for reach and turn).**
   - Both legs × both leans × `x.1 == 0` and `y.1 == 0`: all 8 row presentations, plus the probe's.
   - A cell beyond the ruling `(1, 1.55)×(.48, .52)` whose mirror alone reaches the parallel's far end `(½, ½)`:
     `reach_holds_only` refuses at both leans. The same at `(1, 1.3)` presents.
   - A cell 0.6 turn wide: the mirror doubles it past a turn, and `wraps` refuses. That is after the mirror.
3. **Degenerate inputs. HOLDS (sure).**
   - A segment or point cell on the line answers `Vacuous` upstream (probe), so `past_line(0, 0)` is not
     reached from these. If it were, `(0, 0)` hits the gate and refuses `Local`.
   - `hi` a rounding positive (1e-15, 1e-12, 1e-9): thin `R`, presented; the pair against the diagonal corner
     certifies (probe). `a_quadrant_of_no_width_departs_at_its_arm` passes: `Zero::Point` reads `departs` at each
     side, not a width.
   - `-0.0`: `hi` is never `> 0.0`, so it mirrors; `lo == -0.0` gives `x.1 == 0.0` and refuses.
4. **`h` and turns. HOLDS (sure).** `R`'s extent ≤ 2|lo|, and the turn check reads the mirrored footprint.
   A cell 0.6 turn wide is refused at `wraps` (probe).
5. **Rows and mutants. HOLDS, with a gap (sure).**
   - Both rows pass. Hull kept: all 8 `Local` and the pair is uncertified.
   - With the hull kept, the gate fires 16 times, 8 × 2 leans, so `Local` is both leans'.
   - `(lo, lo)`, `(−hi, hi)`, `(lo, 1.0)` and `(lo, −lo·1e-3)`: the rows go red.
   - But `(lo, −3·lo)` passes every row: the rows pin "wider than 0.01", not the extent (Style S1).
     The pair row passes under `(lo, −lo·1e-3)`, so it reds only on the exact-zero gate.
6. **Sweep. HOLDS, with one omission (likely).**
   - Line clips, `present_line_corner`, `beside_line`, `sign_on`: as stated.
   - My grep for a hull widened to hold `0` also finds `present_plane_corner`'s `y` (`:10088`), missing from the
     PR's table. It presents a zero-width `Zero::Side` with no width gate, so it is not this gap, but the table
     omits it.
   - Also `:6186-6188`: the plane triangle corner answers `Vacuous` when `x.hi() <= 0 || y.hi() <= 0`, the
     shape of the declined (B), already live (S3).
   - Third census arm: I did not re-trace the `graph` refusals (UNSURE on the trace). But on the two named
     modules, past_line on vs off is byte-identical (claim 7), so that path does not move with the fix.
7. **Nothing new certifies. HOLDS (sure).**
   - Census door ported from `grid-on-line-measure` onto the head, with `past_line` switched on/off by env.
     Over `parallel_cylinder_join` and `a_ruling_through_a_box_corner_edge` (17 tests): **1034 asks,
     byte-identical** (935 Embedded, 99 Refused).
   - The lane's files were not reachable, so I did not re-tally the full 3159.
   - The brick's file: 11/11 pass. The brick took 204 s here, against the lane's 46.6 s: a loaded box.
   - With `past_line` off it fails with the row's exact refusal, `10v1/12v1 @ 18v1`, `refused: 1`.
   - topo `presentation_rows` + `margin_rows`: 331 pass. mesh `winding_rows`: 4 pass.
8. **Cross-program edit. HOLDS (likely).** The "More witnesses" section is append-only evidence and changes
   neither status nor frontmatter. Its claims match the PR's trace and my subset census. Its "Not checked" is
   honestly labelled.
9. **Texts. FALSIFIED in part (sure).** See MINOR 1–2.
10. **CI.** Hosted runs exist on `e664974a24`: `gate ok`, `test (kernel)`, `lint`, `test (app)` and the meters
    all succeed.

## Findings
- **MINOR 1 (BY-INSPECTION, sure).** The `wraps` comment (`injective.rs:10735-10739`) says "No row reaches it
  alone … `R`'s footprint along a coordinate line's held axis is the hull of the cell and `V`". With the mirror,
  the footprint is up to twice the hull. The probe's 0.6-turn cell now reaches `wraps` first (sheets does not
  refuse it). With `wraps` switched off, `reach_holds_only` still refuses there, so this is a stale reason, not
  a hole.
- **MINOR 2 (DEMONSTRATED, sure).** `past_line`'s doc (`:10791`) says "the face's part of such a cell is on the
  line". The mirror also fires on cells wholly past the line (`hi` clamps to `0`). The probe's "short" cell
  reads `x ∈ [−4.1e-2, −8.8e-3]`: the face's part there is empty, presented over `[0, 4.1e-2]`. Sound, but the
  premise as written covers only the touching case.
- **NOTE.** `present_vertex_corner`'s doc (`:10241`) still defines "`R` is the cell's affine hull widened to
  hold `V`". The PR updated `present_quadrant`'s definition but not this second one (S2).

## Style
Questions exercised: Q1 (prose and constants grep: `min(0.0)/max(0.0)` hulls, width gates), Q2, Q3 (mutants),
Q4 (who cites "hull"), Q5, Q7. Q8 not exercised: `injective.rs` is ~40k lines; I read `present_vertex_corner`
through `past_line` end to end.
- **S1 (Q3, sure)** `:28802`, `:28824`. The rows' `> 0.01` check is monotone the easy way: a tripled mirror
  passes everything. No row asserts `R`'s extent equals the cell's reach, so a drift to a wider `R` (more
  reads, fewer certificates) would land silently.
- **S2 (Q1/Q4, sure)** `:10241` vs `:10641`/`:10259`. `R` is defined, and the "why the face lies in `Q`"
  argument stated, in both `present_vertex_corner` and `present_quadrant` (which calls itself "the one home").
  The PR edited one definition, which is the drift this shape produces. Look also at `present_curves_corner`'s
  doc.
- **S3 (Q1, likely)** `:6186-6188`. The triangle corner answers `Vacuous` for a cell reaching its wedge no
  further than a line. That is the (B) the PR declines because it "changes what `Vacuous` means". Two readings
  answer one shape two ways. Either (B) is already in the tree, or that site deserves the same scrutiny.
- **S4 (Q7, likely)** `:10810`. The mirror keys on an exact float: `hi == 0` gets `R` 2|lo| wide, while `hi = 1e-15`
  gets `R` 1e-15 wide (both certify on the fixture). A cliff between neighbouring inputs, keyed on a
  rounding, is not how I'd shape it. Widening whenever `R ∩ Q` is thin would remove the cliff.
- **S5 (Q2, unsure)** `:10786-10809`. A one-line function carries a 24-line soundness argument restated in the
  row, the unit's row and the PR body. The site version is the canonical one and findable, so this is taste.
- **S6 (Q6, likely)** The sweep's census arm covered 90 tests "as of main"; bodies outside it are acknowledged
  unseen, with no schedule to re-run it. The census door is a measurement branch, not a register.
- **S7 (Q5, unsure)** `:10641`'s "of whose sides only the corner `V` is on the shared cell": with a mirrored
  `R`, `R ∩ Q`'s sides can lie past the cell. I believe the sentence is still about `Q`'s sides through `V`, but
  I could not tell from the text alone.
