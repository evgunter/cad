# PR 9012 (`oneround/spline-drift`): fix pass 1

The review is APPROVE-WITH-FIXES: three MAJORs, all DEMONSTRATED, and no wrong definite verdict on head. The report is at `review/PR-9012/report.md` on `oneround/review-spline-drift-a08e5260` @ `26325e49c2`, reviewed at frozen head `18c112b21f`. Read it whole: its finding numbers are used below, and its probes and oracles are under `review/PR-9012/probes/`. Note: `zz_review_incidence_probe.rs` has a wrong import at line 8, left by the reviewer to keep one push.

Discipline: `docs/prompts/implementer-discipline.md`. Do not arm waiters; launch any job longer than 600 s `setsid`-detached and poll it in the foreground. The PR is `dirty` against main, so merge `origin/main` once at the start.

## Taken

1. **M1, with Style 1 and 16: at `Interval` the trim's boxes are enclosures again.** The `Channel = (f64, f64)` bare pair, stepped, divided and multiplied in round-to-nearest, is a third enclosure vocabulary, and it is where the escape lives: 208 of 1,920 boxes have a member point outside them. What must account for rounding is evaluated at `Interval`, whose enclosure is the bound (README "Float rounding", Ev's PR 8299). So at the enclosure scalar the four sites (`Piece::bbox`, `Piece::halves`, `Piece::shifted`, `image_pieces::hold`) compute in the scalar's own arithmetic, `Interval` at `Interval`. At `f64` they stay as-if-exact.
   - Do not hand-carry bracket ends.
   - Prefer one type over the pair if the scalar already serves it. If a pair must stay at `f64`, say why in its doc.
   - The row: lift the reviewer's `review_interval_box_probe` with its exact-rational oracle as an ordinary test, or an equivalent that goes red on head as frozen. Restore what `a_pieces_box_sides_round_outward` pinned, in the new shape.
   - Fix the false sentence at `spline_trim.rs:56-58` (Style 5).
2. **M2, with Style 6: the far-chart rows see a move that rounds.** Pose the fixture so that it moves in the far channel: an image not on `v = c`, a non-dyadic placement, non-dyadic weights. Take the reviewer's "row with no oracle" (the same sheet and image at `[c − 1, c + 1]` and at `[−1, 1]` read every query alike), or its oracle-judged probe. It must go red under the reviewer's mutant (`bezier_pieces`: controls weighted before they are moved). Make one shared fixture, not a third hand copy of `far_sheet`'s literals.
3. **M3: a row for "a weight not shown positive is the poison" on the cells,** at each of `Patch::floor`, `bezier_cells` and `Net::floor`. Deleting all three `structure_positive` checks must turn at least one row red per site. Plant that mutant and report it.
4. **m1:** the body's "Newly refuses" is corrected to the reviewer's measurement. The example point stands 1.0208ε from the exact chart, so head's refusal is right and base's `On` was rounding. The class also appears at ε 1e-11 and once at 1e-10, none at 1e-9. Say "truly" only of the oracle's distance.
5. **m2:** file the inherited red as a GREEN row: `node_rows::a_node_is_listed_and_carried_to_at_every_scale` at ε 1e-12, with the same panic and enclosure on base and head, held by no file. Name it in the body as inherited.
6. **m3 and Style 13:** the arc-rim row says by how little the reported `Off` margin may exceed the true distance. State a ceiling that names its reason (the hull floor's measured 1.00000008e-9 for a rim 1e-9 off), not `1.5 *`.
7. **m4, with Style 8:** `Patch::extent` propagates a NaN, so the leaf guard in `carrier_walk` is live, with a row (the reviewer's `review_nan_cell_probe`). Sweep the sibling folds Style 8 names (`bezier_cells`' centre fold, `shadow_box`). Fix each, or give a line on why it is harmless.
8. **m5 and Style 10:** retake the "What moved" table on the head you push, against its merge base, and say which commits those are. Where a claim rests on the side-branch battery, either give it a row (Style 9: the in-box far rational sheet, which the reviewer's probe shows passes today) or mark it in the body as a measurement with no guard.
9. **Notes:**
   - n1: `with_charge` has three callers; fix the body.
   - n4: the body says what "re-posed" means for the far chart (sound, and mostly refusals for a point read in space).
   - n6: strike `Carry` from SCALAR's row `work/scalar/the-pcurve-door-is-two-functions-and-a-dual-holds-no-proposal.md`, a one-name drive-by, and leave a line on SCALAR's log.
   - n5 stands as is.
10. **Style:**
    - Do 3 (sweep `charge|bound follows|tracked` across both crates' rows and docs) and 4.
    - Items 7, 11, 12, 14 and 15 are your call, with one line each in the body. Item 11, an origin handed twice to `Trim::from_pieces`: if you leave it, file a row.
    - Item 2: add the parallel edit as evidence on `work/splice/the-spline-chart-cell-walk-is-written-twice.md`, and M3's guard as a second copy that moved together.

## Push and report

- Run the spline rows of topo and geom-brep at the default ε and at 1e-12 and 1e-6, the slow set's rows the diff touches at the slow job's settings, and the reviewer's Interval box probe and far probe.
- Push once and wait for `gate ok`.
- Report: the head; `gate ok`; reds with attribution; each item's disposition; the mutants of items 2 and 3 with what went red.
- A newly refusing class goes to Ev only where it would refuse naturally written geometry (Ev, PR 8299). Say whether any does.
